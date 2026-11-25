//! LALR 引擎：lempar.c 运行时语义的 Rust 移植（表来自 tables_gen.rs）。
//!
//! 忠实度要点：
//! - 查表三件套 `yy_find_shift_action` / `yy_find_reduce_action` / 主循环逐行对齐
//!   lempar.c@3.50.4：SHIFTREDUCE 编码（栈上"待归约"状态 = act + MIN_REDUCE -
//!   MIN_SHIFTREDUCE）、`%fallback` 查表失败重试、`%wildcard` 兜底移进；
//! - 归约语义：弹 |rhs| 个栈项、按规则号分派动作、goto 后压 LHS
//!   （yymsp[yysize] / yymsp += yysize+1 的等价实现）；
//! - 错误：无错误恢复（SQLite 构建定义 YYNOERRORRECOVERY），语法错误立即响亮
//!   返回，位置锚在当前 lookahead token（与上游 `near "X": syntax error` /
//!   `incomplete input` 诊断一致）。
//!
//! 语义动作在 [`super::actions`]（上游 C 动作逐条直译）；值栈模型 Val 镜像
//! 上游 union STMT/EXPR 的形态集合。

use super::actions;
use super::ast::*;
use super::tables_gen as t;
use crate::error::ParseError;
use crate::span::Span;

/// 词法 token（符号号 + 字节区间）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub sym: i32,
    pub start: usize,
    pub end: usize,
}

impl Token {
    pub fn span(&self, src: &str) -> Span {
        Span::from_offsets(src, self.start, self.end)
    }
}

/// 动作/引擎共享的解析上下文（对应 C 侧 zSql 指针 + yyLookaheadToken + pParse）。
pub struct Aux<'a> {
    pub src: &'a str,
    /// 当前 lookahead token（归约时 scanpt/scantok 读取其起点）
    pub look: Token,
    /// pParse->u1.cr.constraintName：列/表约束的 CONSTRAINT nm 待用名
    pub pending_constraint_name: Option<SStr>,
    /// pParse->pReturning：RETURNING 子句待挂接
    pub pending_returning: Option<ExprList>,
    /// sqlite3DeferForeignKey 的挂起标志（挂到最近一个 REFERENCES 约束）
    pub pending_fk_defer: Option<i64>,
}

/// 值栈条目（lemon yyStackEntry：stateno + minor）。
#[derive(Debug, Clone)]
pub struct StkEnt {
    pub stateno: i32,
    pub val: Val,
}

/// 值模型：镜像上游动作使用的类型集合。
#[derive(Debug, Clone)]
pub enum Val {
    None,
    /// 原始 token（Token{z,n} 形态；text 由 aux.src 切片）
    Tok(Token),
    /// scanpt 产物：byte 偏移
    Pos(u32),
    Int(i64),
    /// 去引号后的字符串（sqlite3Dequote 产物）
    SStr(SStr),
    /// 原始文本串（typetoken 等拼接产物）
    Text(String),
    Expr(Box<Expr>),
    ExprList(ExprList),
    SrcList(SrcList),
    IdList(IdList),
    Select(Box<Select>),
    With(Box<With>),
    Upsert(Box<Upsert>),
    Cmd(Box<SltCmd>),
    ColumnDef(ColumnDef),
    TableConstraint(TableConstraint),
    ColumnConstraint(ColumnConstraint),
    FkClause(FkClause),
    FkAction(FkAction),
    TypeName(TypeName),
    WindowDef(Box<WindowDef>),
    Frame(Frame),
    FrameBound(FrameBound),
    TriggerStep(TriggerStep),
    Cte(Cte),
    OrderTerm(Elem),
    /// 语句批（cmdlist）
    Batch(Batch),
    /// CREATE TABLE 体（列 + 表约束）
    TableElemList(Vec<TableElem>),
    /// INDEXED BY nm / NOT INDEXED
    IndexedBy(Option<SStr>, bool),
    /// ON expr / USING (idlist) 的挂起约束
    OnUsing(Option<Box<Expr>>, Option<IdList>),
    /// LIMIT expr [OFFSET expr] / LIMIT a COMMA b
    LimitPair(Option<Box<Expr>>, Option<Box<Expr>>),
    /// 表约束列表（conslist）
    TableConstraintList(Vec<TableConstraint>),
    /// 列约束列表（carglist）
    ConstraintList(Vec<ColumnConstraint>),
    /// 触发器 decl 头部
    TriggerHead(Box<TriggerHead>),
    /// 触发器事件（delete, insert, UPDATE OF …）
    TriggerEvent(bool, bool, Option<IdList>),
    /// 命名窗口定义列表（windowdefn_list）
    WindowDefList(Vec<WindowDef>),
    /// 单个窗口定义（windowdefn / window / frame_opt）
    Window(Box<WindowDef>),
    /// FILTER/OVER 组合（filter_over）
    FilterOver(Option<Box<Expr>>, Option<Box<WindowDef>>),
    /// 触发器体（trigger_cmd_list）
    TriggerStepList(Vec<TriggerStep>),
    /// create_table_args 组装包：(columnlist, conslist, table_option bits)
    CreateArgs(Option<Vec<TableElem>>, Option<Vec<TableConstraint>>, Option<i64>),
    /// CREATE TABLE … AS SELECT 的组装包
    CreateTableAs(Box<Select>, Option<Vec<TableElem>>, Option<Vec<TableConstraint>>, Option<i64>),
}

impl Val {
    /// CreateArgs 附带 AS select。
    #[allow(non_snake_case)]
    pub fn with_select(self, sel: Box<Select>) -> Val {
        match self {
            Val::CreateArgs(cols, cons, bits) => Val::CreateTableAs(sel, cols, cons, bits),
            other => other,
        }
    }
}

impl Val {
    pub fn take(&mut self) -> Val {
        std::mem::replace(self, Val::None)
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Val::None)
    }

    pub fn as_int(&self) -> i64 {
        match self {
            Val::Int(v) => *v,
            other => panic!("动作取值类型错误：期望 Int，得到 {other:?}（翻译缺陷，必须响亮）"),
        }
    }

    pub fn as_opt_int(&self) -> Option<i64> {
        match self {
            Val::None => None,
            Val::Int(v) => Some(*v),
            other => panic!("动作取值类型错误：期望 Option<Int>，得到 {other:?}"),
        }
    }

    pub fn as_expr(&self) -> &Expr {
        match self {
            Val::Expr(e) => e,
            other => panic!("动作取值类型错误：期望 Expr，得到 {other:?}"),
        }
    }

    pub fn take_expr(&mut self) -> Box<Expr> {
        match self.take() {
            Val::Expr(e) => e,
            other => panic!("动作取值类型错误：期望 Expr，得到 {other:?}"),
        }
    }

    pub fn take_opt_expr(&mut self) -> Option<Box<Expr>> {
        match self.take() {
            Val::None => None,
            Val::Expr(e) => Some(e),
            other => panic!("动作取值类型错误：期望 Option<Expr>，得到 {other:?}"),
        }
    }

    pub fn as_expr_list(&self) -> &ExprList {
        match self {
            Val::ExprList(l) => l,
            other => panic!("动作取值类型错误：期望 ExprList，得到 {other:?}"),
        }
    }

    pub fn take_expr_list(&mut self) -> ExprList {
        match self.take() {
            Val::ExprList(l) => l,
            Val::None => ExprList::new(),
            other => panic!("动作取值类型错误：期望 ExprList，得到 {other:?}"),
        }
    }

    pub fn take_opt_expr_list(&mut self) -> Option<ExprList> {
        match self.take() {
            Val::None => None,
            Val::ExprList(l) => Some(l),
            other => panic!("动作取值类型错误：期望 Option<ExprList>，得到 {other:?}"),
        }
    }

    pub fn take_src_list(&mut self) -> SrcList {
        match self.take() {
            Val::SrcList(s) => s,
            other => panic!("动作取值类型错误：期望 SrcList，得到 {other:?}"),
        }
    }

    pub fn take_opt_src_list(&mut self) -> Option<SrcList> {
        match self.take() {
            Val::None => None,
            Val::SrcList(s) => Some(s),
            other => panic!("动作取值类型错误：期望 Option<SrcList>，得到 {other:?}"),
        }
    }

    pub fn take_id_list(&mut self) -> IdList {
        match self.take() {
            Val::IdList(l) => l,
            Val::None => IdList::default(),
            other => panic!("动作取值类型错误：期望 IdList，得到 {other:?}"),
        }
    }

    pub fn take_opt_id_list(&mut self) -> Option<IdList> {
        match self.take() {
            Val::None => None,
            Val::IdList(l) => Some(l),
            other => panic!("动作取值类型错误：期望 Option<IdList>，得到 {other:?}"),
        }
    }

    pub fn take_window_def_list(self) -> Vec<WindowDef> {
        match self {
            Val::WindowDefList(l) => l,
            other => panic!("windowdefn_list 取值错误 {other:?}"),
        }
    }

    pub fn take_opt_upsert(&mut self) -> Option<Box<Upsert>> {
        match self.take() {
            Val::None => None,
            Val::Upsert(u) => Some(u),
            other => panic!("upsert 取值错误 {other:?}"),
        }
    }

    pub fn take_select(&mut self) -> Box<Select> {
        match self.take() {
            Val::Select(s) => s,
            other => panic!("动作取值类型错误：期望 Select，得到 {other:?}"),
        }
    }

    pub fn take_tok(&mut self) -> Token {
        match self.take() {
            Val::Tok(t) => t,
            other => panic!("动作取值类型错误：期望 Tok，得到 {other:?}"),
        }
    }

    /// Token → 去引号 SStr（tokenExpr/sqlite3Dequote 语义）。
    pub fn take_sstr(&mut self, aux: &Aux) -> SStr {
        let t = self.take_tok();
        sstr_of(&t, aux)
    }

    pub fn as_str(&self, aux: &Aux) -> String {
        match self {
            Val::Tok(t) => t.text(aux.src).to_string(),
            Val::SStr(s) => s.text.clone(),
            Val::Text(s) => s.clone(),
            other => panic!("动作取值类型错误：期望文本，得到 {other:?}"),
        }
    }
}

impl Token {
    pub fn text<'s>(&self, src: &'s str) -> &'s str {
        &src[self.start.min(src.len())..self.end.max(self.start).min(src.len())]
    }

    /// sqlite3Dequote 语义：去引号并处理成对转义；非引号 token 原样。
    pub fn dequote<'s>(&self, src: &'s str) -> String {
        let raw = self.text(src);
        let b = raw.as_bytes();
        let q0 = b.first().copied().unwrap_or(0);
        if b.len() >= 2 && (q0 == b'\'' || q0 == b'"' || q0 == b'`' || q0 == b'[') {
            let close = if q0 == b'[' { b']' } else { q0 };
            let mut out = String::with_capacity(raw.len());
            let mut i = 1usize;
            while i < b.len() {
                let c = b[i];
                if c == close {
                    if b.get(i + 1) == Some(&close) {
                        out.push(close as char);
                        i += 2;
                        continue;
                    }
                    break;
                }
                // 保留原字节（UTF-8 直通：非 ASCII 走 char 推进）
                let ch_len = utf8_len(c);
                match std::str::from_utf8(&b[i..i + ch_len.min(b.len() - i)]) {
                    Ok(s) => out.push_str(s),
                    Err(_) => out.push(c as char),
                }
                i += ch_len;
            }
            out
        } else {
            raw.to_string()
        }
    }
}

fn utf8_len(c: u8) -> usize {
    if c < 0x80 {
        1
    } else if c >> 5 == 0b110 {
        2
    } else if c >> 4 == 0b1110 {
        3
    } else if c >> 3 == 0b11110 {
        4
    } else {
        1
    }
}

/// Token → SStr（去引号文本 + 源区间）。
pub fn sstr_of(t: &Token, aux: &Aux) -> SStr {
    SStr { text: t.dequote(aux.src), span: t.span(aux.src) }
}

// ---------------------------------------------------------------------------
// 引擎
// ---------------------------------------------------------------------------

pub struct Engine<'a> {
    stack: Vec<StkEnt>,
    aux: Aux<'a>,
}

impl<'a> Engine<'a> {
    pub fn new(src: &'a str) -> Engine<'a> {
        Engine {
            stack: vec![StkEnt { stateno: 0, val: Val::None }],
            aux: Aux {
                src,
                look: Token { sym: 0, start: 0, end: 0 },
                pending_constraint_name: None,
                pending_returning: None,
                pending_fk_defer: None,
            },
        }
    }

    /// 运行整个 token 流（以 EOF(sym=0) 结尾），返回归约树根值。
    pub fn run(mut self, tokens: &[Token]) -> Result<Val, ParseError> {
        let mut steps: u64 = 0;
        for (i, tok) in tokens.iter().enumerate() {
            self.aux.look = *tok;
            let major = tok.sym;
            let mut act = self.stack.last().unwrap().stateno;
            loop {
                steps += 1;
                if steps > 4_000_000 {
                    // 防御护栏（上游不变式下不可达）：死循环要响亮而非挂死
                    return Err(ParseError::syntax(
                        tok.span(self.aux.src),
                        format!(
                            "parser step limit exceeded at token {} (state {act})",
                            t::YY_TOKEN_NAME.get(major as usize).copied().unwrap_or("?")
                        ),
                    ));
                }
                act = find_shift_action(major, act);
                if act >= t::YY_MIN_REDUCE {
                    let ruleno = (act - t::YY_MIN_REDUCE) as usize;
                    act = self.reduce(ruleno)?;
                } else if act <= t::YY_MAX_SHIFTREDUCE {
                    // 移进（SHIFTREDUCE 编码转换为栈上"待归约"态）
                    let st = if act > t::YY_MAX_SHIFT {
                        act + (t::YY_MIN_REDUCE - t::YY_MIN_SHIFTREDUCE)
                    } else {
                        act
                    };
                    self.stack.push(StkEnt { stateno: st, val: Val::Tok(*tok) });
                    break;
                } else if act == t::YY_ACCEPT_ACTION {
                    // 接受：栈顶条目持有最终归约值（yytos-- 后 accept）
                    return Ok(self.stack.pop().unwrap_or(StkEnt { stateno: 0, val: Val::None }).val);
                } else {
                    debug_assert_eq!(act, t::YY_ERROR_ACTION);
                    return Err(syntax_error(tok, self.aux.src));
                }
            }
            let _ = i;
        }
        // token 流耗尽仍未接受：流必须以 EOF(sym=0) 结尾且 lemon 在 EOF 上要么
        // 接受要么报错——此分支理论不可达，响亮失败。
        let end = self.aux.look;
        Err(ParseError::syntax(end.span(self.aux.src), "incomplete input"))
    }

    /// yy_reduce 移植：弹 |rhs|、分派动作、goto 压 LHS。
    fn reduce(&mut self, ruleno: usize) -> Result<i32, ParseError> {
        let nrhs = (-t::YY_RULE_NRHS[ruleno]) as usize;
        let len = self.stack.len();
        let vals_start = len - nrhs;
        let mut vals: Vec<Val> = self.stack[vals_start..].iter().map(|e| e.val.clone()).collect();
        let val = actions::apply(ruleno as i32, &mut vals, &mut self.aux)?;
        let goto_sym = t::YY_RULE_LHS[ruleno];
        // C：yymsp = 栈顶(len-1)，yymsp[yysize]（yysize=-nrhs）→ 栈顶下 nrhs 项
        let below = self.stack[len - 1 - nrhs].stateno;
        let act = find_reduce_action(below, goto_sym);
        self.stack.truncate(len - nrhs);
        self.stack.push(StkEnt { stateno: act, val });
        Ok(act)
    }
}

/// lempar.c yy_find_shift_action 移植（fallback + wildcard + default）。
fn find_shift_action(mut ila: i32, stateno: i32) -> i32 {
    if stateno > t::YY_MAX_SHIFT {
        return stateno; // 栈上"待归约"态直接返回
    }
    loop {
        let i = t::YY_SHIFT_OFST[stateno as usize] + ila;
        match t::YY_LOOKAHEAD.get(i as usize) {
            Some(&la) if la == ila => return t::YY_ACTION[i as usize],
            _ => {
                // 查表失败：%fallback 重试（lemon yyFallback 语义）
                let fb = t::YY_FALLBACK.get(ila as usize).copied().unwrap_or(0);
                if fb != 0 {
                    ila = fb;
                    continue;
                }
                // %wildcard 兜底移进（行内 ANY 条目）
                {
                    let w = t::YYWILDCARD;
                    let j = i - ila + w;
                    if t::YY_LOOKAHEAD.get(j as usize).copied() == Some(w) && ila > 0 {
                        return t::YY_ACTION[j as usize];
                    }
                }
                return t::YY_DEFAULT[stateno as usize];
            }
        }
    }
}

/// lempar.c yy_find_reduce_action 移植。
fn find_reduce_action(stateno: i32, ila: i32) -> i32 {
    if stateno > t::YY_REDUCE_COUNT {
        return t::YY_DEFAULT[stateno as usize];
    }
    let i = t::YY_REDUCE_OFST[stateno as usize] + ila;
    if i < 0 || i as usize >= t::YY_ACTTAB_COUNT as usize || t::YY_LOOKAHEAD[i as usize] != ila {
        return t::YY_DEFAULT[stateno as usize];
    }
    t::YY_ACTION[i as usize]
}

/// 上游诊断风格：`near "X": syntax error` / EOF 处 `incomplete input`。
fn syntax_error(tok: &Token, src: &str) -> ParseError {
    // 上游 %syntax_error：TOKEN.z[0]==0（EOF 或注入的空 token）→ incomplete input
    if tok.sym == 0 || tok.start >= src.len() {
        ParseError::syntax(tok.span(src), "incomplete input")
    } else {
        let text = tok.text(src);
        ParseError::syntax(tok.span(src), format!("near \"{text}\": syntax error"))
    }
}
