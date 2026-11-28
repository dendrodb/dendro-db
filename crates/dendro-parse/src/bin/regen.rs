//! regen：上游语法 → LALR 表 Rust 数据（committed 产物）。
//!
//! 用法：`cargo run -p dendro-parse --bin regen -- sqlite`
//!
//! 机制（2026-11-26 定案）：SQLite 的解析器表**由上游 lemon 本体生成**——
//! 把 `grammar/sqlite/lemon.c` 用 cc 编译后对 parse.y 跑表，再从生成的
//! parse.c 机械提取表数组。这保证表与上游逐值同构（583 状态 / 0 冲突，
//! 与 `lemon -s` 报告一致），冲突消解语义与上游完全相同。
//!
//! 为什么不用 bison：实测同一语法 bison 的 LALR 状态合并与 lemon 不同
//! （微型 IS NOT 歧义语法：bison 16 状态 3 冲突 vs lemon 10 状态 0 冲突），
//! 且 bison 的 reduce/reduce 裁决（取靠前规则）在 BETWEEN/AND 家族上会
//! 选出与 SQLite 语义相反的解析树（`a BETWEEN b AND c AND d` 被解析为
//! `a BETWEEN (b AND c) AND d`），而 lemon 按规则优先级裁决且无冲突。
//! bison 提取路线保留给 P1（PG）/P2（MySQL）——它们的上游本就由 bison 生成。
//!
//! 流程：
//! 1. `cc grammar/sqlite/lemon.c` 编译 lemon（中间产物在 /tmp，不入库）；
//! 2. `lemon -q -s -T lempar.c parse.y` 生成 parse.c（默认宏集=全功能 build）；
//! 3. `lemon -E parse.y` 取预处理后文本，扫描出规则/动作元数据（对齐 lemon 规则编号：
//!    有动作规则在前、无动作规则在后，各自保持出现顺序）；
//! 4. 提取 parse.c 的 yy_action/yy_lookahead/yy_*_ofst/yy_default/yyFallback/
//!    yyTokenName/yyRuleName/yyRuleInfo* 与 YY_* 常量；
//! 5. 交叉校验（规则数、规则文本 1:1、关键字↔符号名）后写出
//!    `src/dialect/slt/{tables_gen.rs, rules_gen.rs, keywords_gen.rs}`。
#![allow(clippy::too_many_lines)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

type Result<T> = std::result::Result<T, String>;

fn main() {
    let what = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("用法: cargo run -p dendro-parse --bin regen -- sqlite");
        std::process::exit(2);
    });
    let res = match what.as_str() {
        "sqlite" => regen_sqlite(),
        "pg" => regen_pg(),
        other => Err(format!("未知方言 {other}（支持：sqlite、pg；my 随 P2 接入）")),
    };
    if let Err(e) = res {
        eprintln!("regen 失败: {e}");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------------------
// 语法元数据中间表示（只服务于规则编号/文本/C 动作参考；表全部来自 lemon 产物）
// ---------------------------------------------------------------------------

/// 规则右部槽位：单符号，或 Lemon MULTITERMINAL（相邻 `A|B|C` 组）。
#[derive(Debug, Clone)]
enum Slot {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Clone)]
struct ScanRule {
    lhs: String,
    /// 规则文本（lemon yyRuleName 风格："lhs ::= a b|c d"）
    text: String,
    /// 上游 C 语义动作原文（lemon 以 rp->code 非空判定"有动作规则"；
    /// `{NEVER-REDUCE}` 同样按动作记录，与 lemon 判定一致）
    action: String,
}

#[derive(Debug, Default)]
struct Grammar {
    fallback: Vec<(String, String)>, // token -> fallback target（文档性元数据）
    wildcard: Option<String>,
    classes: BTreeMap<String, Vec<String>>, // token_class 名 -> 成员（lemon 的命名 MULTITERMINAL）
    rules: Vec<ScanRule>,
}

// ---------------------------------------------------------------------------
// 扫描器（brace/comment/string 感知）
// ---------------------------------------------------------------------------

struct Scanner {
    s: Vec<u8>,
    pos: usize,
    line: usize,
}

impl Scanner {
    fn new(text: &str) -> Scanner {
        Scanner { s: text.as_bytes().to_vec(), pos: 0, line: 1 }
    }

    fn err<T>(&self, msg: &str) -> Result<T> {
        Err(format!("parse.y(预处理后) 第 {} 行附近: {msg}", self.line))
    }

    fn eof(&self) -> bool {
        self.pos >= self.s.len()
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.pos).copied()
    }

    fn peek2(&self) -> Option<u8> {
        self.s.get(self.pos + 1).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let c = self.peek()?;
        self.pos += 1;
        if c == b'\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn eat(&mut self, kw: &str) -> bool {
        if self.s[self.pos..].starts_with(kw.as_bytes()) {
            for _ in 0..kw.len() {
                self.bump();
            }
            true
        } else {
            false
        }
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.peek() {
                Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') => {
                    self.bump();
                }
                Some(b'/') if self.peek2() == Some(b'/') => {
                    while let Some(c) = self.peek() {
                        if c == b'\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                Some(b'/') if self.peek2() == Some(b'*') => {
                    self.bump();
                    self.bump();
                    loop {
                        match self.peek() {
                            None => break,
                            Some(b'*') if self.peek2() == Some(b'/') => {
                                self.bump();
                                self.bump();
                                break;
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                _ => break,
            }
        }
    }

    fn read_ident(&mut self) -> Option<String> {
        self.skip_trivia();
        let start = self.pos;
        match self.peek() {
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => {}
            _ => return None,
        }
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == b'_' {
                self.bump();
            } else {
                break;
            }
        }
        Some(String::from_utf8_lossy(&self.s[start..self.pos]).into_owned())
    }

    /// 紧贴读取标识符（不跳过空白；用于 MULTITERMINAL 组 `|B` 成员）。
    fn read_ident_glued(&mut self) -> Option<String> {
        let start = self.pos;
        match self.peek() {
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => {}
            _ => return None,
        }
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == b'_' {
                self.bump();
            } else {
                break;
            }
        }
        Some(String::from_utf8_lossy(&self.s[start..self.pos]).into_owned())
    }

    fn skip_line(&mut self) {
        while let Some(c) = self.peek() {
            if c == b'\n' {
                break;
            }
            self.bump();
        }
    }

    /// 跳过 `{...}` 块（平衡；感知字符串/字符/注释），返回块内文本。
    fn capture_block(&mut self) -> Result<String> {
        self.skip_trivia();
        if self.peek() != Some(b'{') {
            return self.err("期望 '{'");
        }
        self.bump();
        let start = self.pos;
        let mut depth = 1usize;
        let mut last = start;
        loop {
            match self.peek() {
                None => return self.err("块未闭合（EOF）"),
                Some(b'"') => {
                    self.bump();
                    while let Some(c) = self.peek() {
                        if c == b'\\' {
                            self.bump();
                            self.bump();
                        } else {
                            self.bump();
                            if c == b'"' {
                                break;
                            }
                        }
                    }
                    last = self.pos;
                }
                Some(b'\'') => {
                    self.bump();
                    while let Some(c) = self.peek() {
                        if c == b'\\' {
                            self.bump();
                            self.bump();
                        } else {
                            self.bump();
                            if c == b'\'' {
                                break;
                            }
                        }
                    }
                    last = self.pos;
                }
                Some(b'/') if self.peek2() == Some(b'*') => {
                    self.bump();
                    self.bump();
                    loop {
                        match self.peek() {
                            None => return self.err("注释未闭合"),
                            Some(b'*') if self.peek2() == Some(b'/') => {
                                self.bump();
                                self.bump();
                                break;
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                    last = self.pos;
                }
                Some(b'/') if self.peek2() == Some(b'/') => {
                    while let Some(c) = self.peek() {
                        if c == b'\n' {
                            break;
                        }
                        self.bump();
                    }
                    last = self.pos;
                }
                Some(b'{') => {
                    self.bump();
                    depth += 1;
                    last = self.pos;
                }
                Some(b'}') => {
                    self.bump();
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    last = self.pos;
                }
                Some(_) => {
                    self.bump();
                    last = self.pos;
                }
            }
        }
        Ok(String::from_utf8_lossy(&self.s[start..last]).into_owned())
    }

    /// 读符号列表直到 '.'（成员间允许 '|'）。
    fn read_sym_list_until_dot(&mut self) -> Result<Vec<String>> {
        let mut out = Vec::new();
        loop {
            self.skip_trivia();
            match self.peek() {
                Some(b'.') => {
                    self.bump();
                    return Ok(out);
                }
                Some(b'|') => {
                    self.bump();
                }
                Some(_) => match self.read_ident() {
                    Some(id) => out.push(id),
                    None => return self.err("期望符号名 / '.'"),
                },
                None => return self.err("EOF：期望 '.' 结束符号列表"),
            }
        }
    }

    fn skip_annot_parens(&mut self) -> Result<()> {
        let save = self.pos;
        let save_line = self.line;
        self.skip_trivia();
        if self.peek() == Some(b'(') {
            self.bump();
            loop {
                match self.peek() {
                    Some(b')') => {
                        self.bump();
                        return Ok(());
                    }
                    None => return self.err("注解括号未闭合"),
                    _ => {
                        self.bump();
                    }
                }
            }
        }
        self.pos = save;
        self.line = save_line;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// 扫描 lemon -E 预处理输出 → 规则/动作元数据
// ---------------------------------------------------------------------------

fn scan_rules(text: &str) -> Result<Grammar> {
    let mut g = Grammar::default();
    let mut sc = Scanner::new(text);
    while !sc.eof() {
        sc.skip_trivia();
        if sc.eof() {
            break;
        }
        if sc.peek() == Some(b'%') {
            sc.bump();
            let d = match sc.read_ident() {
                Some(d) => d,
                None => return sc.err("期望指令名"),
            };
            match d.as_str() {
                "token" | "left" | "right" | "nonassoc" => {
                    sc.read_sym_list_until_dot()?;
                }
                "token_class" => {
                    let name = sc.read_ident().ok_or("期望 token_class 名")?;
                    let members = sc.read_sym_list_until_dot()?;
                    g.classes.insert(name, members);
                }
                "fallback" => {
                    let target = sc.read_ident().ok_or("期望 fallback 目标符号")?;
                    for t in sc.read_sym_list_until_dot()? {
                        g.fallback.push((t, target.clone()));
                    }
                }
                "wildcard" => {
                    let mut it = sc.read_sym_list_until_dot()?.into_iter();
                    g.wildcard = it.next();
                }
                "type" | "destructor" => {
                    while let Some(_) = sc.read_ident() {
                        sc.skip_trivia();
                        if sc.peek() == Some(b'{') {
                            sc.capture_block()?;
                            break;
                        }
                    }
                }
                "include" | "syntax_error" | "stack_overflow" | "token_type" | "default_type"
                | "extra_context" | "token_destructor" | "code" => {
                    sc.capture_block()?;
                }
                "name" | "token_prefix" | "stack_size" | "stack_size_limit" | "realloc"
                | "free" | "line_width" => {
                    sc.skip_line();
                }
                "endif" | "else" => {}
                other => {
                    // -E 预处理输出不应再保留条件指令
                    return Err(format!("parse.y(-E): 未预期的指令 %{other}（响亮失败）"));
                }
            }
            continue;
        }
        // 规则：lhs [annot] ::= rhs . [ [SYM] ] [ {action} ]
        let lhs = match sc.read_ident() {
            Some(l) => l,
            None => return sc.err("期望规则左部符号"),
        };
        sc.skip_annot_parens()?;
        sc.skip_trivia();
        if !sc.eat("::=") {
            return Err(format!("第 {} 行: 规则 {lhs} 缺 ::=", sc.line));
        }
        let mut slots: Vec<Slot> = Vec::new();
        loop {
            sc.skip_trivia();
            match sc.peek() {
                None => return Err("规则扫描中 EOF".to_string()),
                Some(b'{') => break, // 动作块在 '.' 后统一捕获
                Some(b'.') => {
                    sc.bump();
                    // 规则级优先级 [SYM]（已由 lemon 表消解；跳过）
                    loop {
                        sc.skip_trivia();
                        if sc.peek() == Some(b'[') {
                            sc.bump();
                            sc.read_ident().ok_or("期望优先级符号")?;
                            sc.skip_trivia();
                            if sc.peek() != Some(b']') {
                                return sc.err("期望 ']'");
                            }
                            sc.bump();
                        } else {
                            break;
                        }
                    }
                    break;
                }
                Some(_) => {
                    let sym = match sc.read_ident() {
                        Some(s) => s,
                        None => return sc.err("规则右部期望符号"),
                    };
                    sc.skip_annot_parens()?;
                    let mut members = vec![sym];
                    loop {
                        if sc.peek() == Some(b'|')
                            && sc
                                .peek2()
                                .map(|c| c.is_ascii_alphabetic() || c == b'_')
                                .unwrap_or(false)
                        {
                            sc.bump();
                            let m = match sc.read_ident_glued() {
                                Some(s) => s,
                                None => return sc.err("MULTITERMINAL 组内期望符号"),
                            };
                            sc.skip_annot_parens()?;
                            members.push(m);
                        } else {
                            break;
                        }
                    }
                    slots.push(if members.len() > 1 {
                        Slot::Many(members)
                    } else {
                        Slot::One(members.remove(0))
                    });
                }
            }
        }
        // 动作块（'.' 之后）。注意：{NEVER-REDUCE} 在 lemon 中是 neverReduce 标记、
        // 不计入 rp->code（不参与"有动作规则"编号分组），此处同样视为无动作。
        sc.skip_trivia();
        let mut action = if sc.peek() == Some(b'{') {
            sc.capture_block()?.trim().to_string()
        } else {
            String::new()
        };
        if action == "NEVER-REDUCE" {
            action = String::new();
        }
        // 规则文本（lemon yyRuleName 风格：%token_class 渲染为成员列表）
        let mut t = format!("{lhs} ::=");
        for s in &slots {
            match s {
                Slot::One(name) => match g.classes.get(name) {
                    Some(m) => {
                        t.push(' ');
                        t.push_str(&m.join("|"));
                    }
                    None => t.push_str(&format!(" {name}")),
                },
                Slot::Many(members) => {
                    t.push(' ');
                    t.push_str(&members.join("|"));
                }
            }
        }
        g.rules.push(ScanRule { lhs, text: t, action });
    }
    Ok(g)
}

/// lemon 规则编号：有动作规则在前（出现序），无动作规则在后（出现序）。
fn lemon_rule_order(rules: &[ScanRule]) -> Vec<usize> {
    let mut with: Vec<usize> = Vec::new();
    let mut without: Vec<usize> = Vec::new();
    for (i, r) in rules.iter().enumerate() {
        if r.action.is_empty() {
            without.push(i);
        } else {
            with.push(i);
        }
    }
    with.extend(without);
    with
}

// ---------------------------------------------------------------------------
// lemon 生成 parse.c 的提取
// ---------------------------------------------------------------------------

fn extract_const(c: &str, name: &str) -> Option<i64> {
    let pat = format!("#define {name} ");
    let idx = c.find(&pat)?;
    let rest = &c[idx + pat.len()..];
    let end = rest.find('\n').unwrap_or(rest.len());
    let v = rest[..end].trim();
    let v = v.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(v);
    v.trim().trim_end_matches('U').parse::<i64>().ok()
}

/// 定位 `name[]` 数组体：要求 `name[]` 与 '=' 之间只有空白（排除注释中的
/// 同名引用），'=' 与 '{' 之间同样只有空白（兼容 `= {` 与 `=\n{` 排版）。
fn find_array_body<'a>(c: &'a str, name: &str) -> Option<&'a str> {
    let decl = format!("{name}[]");
    let mut from = 0usize;
    loop {
        let at = c[from..].find(&decl)? + from;
        let after = &c[at + decl.len()..];
        let ws_to_eq = after.len() - after.trim_start().len();
        let after_ws = &after[ws_to_eq..];
        if let Some(rest) = after_ws.strip_prefix('=') {
            let brace_rel = rest.find('{')?;
            if rest[..brace_rel].trim().is_empty() {
                let body_start = at + decl.len() + ws_to_eq + 1 + brace_rel + 1;
                let body_end = c[body_start..].find("};")? + body_start;
                return Some(&c[body_start..body_end]);
            }
        }
        from = at + decl.len();
    }
}

fn extract_int_array(c: &str, name: &str) -> Result<Vec<i64>> {
    let raw = find_array_body(c, name).ok_or_else(|| format!("未找到数组 {name}"))?;
    // 先剥离 C 注释（lemon 数组带 `/* n */` 索引注释），再按逗号切分
    let mut body = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            body.push(' ');
        } else {
            body.push(bytes[i] as char);
            i += 1;
        }
    }
    let mut out = Vec::new();
    for tok in body.split(',') {
        let t = tok.trim();
        if t.is_empty() {
            continue;
        }
        out.push(t.parse::<i64>().map_err(|_| format!("数组 {name} 含非整数字面量: {t}"))?);
    }
    Ok(out)
}

fn extract_str_array(c: &str, name: &str) -> Result<Vec<String>> {
    let body = find_array_body(c, name).ok_or_else(|| format!("未找到字符串数组 {name}"))?;
    let mut out = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                let mut s = String::new();
                loop {
                    if i >= bytes.len() {
                        return Err(format!("字符串数组 {name} 未闭合"));
                    }
                    if bytes[i] == b'"' {
                        i += 1;
                        break;
                    }
                    if bytes[i] == b'\\' {
                        i += 1;
                        match bytes.get(i) {
                            Some(b'n') => s.push('\n'),
                            Some(b't') => s.push('\t'),
                            Some(&o) => s.push(o as char),
                            None => break,
                        }
                    } else {
                        s.push(bytes[i] as char);
                    }
                    i += 1;
                }
                out.push(s);
            }
            _ => i += 1,
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// mkkeywordhash.c 关键字表提取
// ---------------------------------------------------------------------------

fn extract_keywords(src: &str) -> Result<Vec<(String, String)>> {
    // 表项形如 { "ABORT", "TK_ABORT", CONFLICT|TRIGGER, 0 },
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim_start();
        if !t.starts_with("{ \"") {
            continue;
        }
        let parts: Vec<&str> = t.split('"').collect();
        if parts.len() < 5 {
            continue;
        }
        let word = parts[1];
        let tk = parts[3];
        let after = parts.get(4).copied().unwrap_or("");
        let mask_part = after.split(',').nth(1).unwrap_or("");
        // 默认全功能 build：仅 ORDERSET 恒为 0（ENABLE_ORDERED_SET_AGGREGATES 未定义）
        if mask_part.split('|').all(|a| a.trim() == "ORDERSET" || a.trim() == "0") {
            continue;
        }
        let bare = tk.strip_prefix("TK_").ok_or_else(|| format!("关键字 {word} 的 token 名 {tk} 缺 TK_ 前缀"))?;
        out.push((word.to_ascii_lowercase(), bare.to_string()));
    }
    if out.is_empty() {
        return Err("mkkeywordhash.c 未提取到关键字".into());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Rust 数据产出
// ---------------------------------------------------------------------------

fn fmt_ints(name: &str, ty: &str, v: &[i64]) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "pub static {name}: &[{ty}] = &[");
    for chunk in v.chunks(20) {
        o.push_str("    ");
        for n in chunk {
            let _ = write!(o, "{n},");
        }
        o.push('\n');
    }
    o.push_str("];\n\n");
    o
}

fn fmt_strs(name: &str, v: &[String]) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "pub static {name}: &[&str] = &[");
    for chunk in v.chunks(8) {
        o.push_str("    ");
        for s in chunk {
            let _ = write!(o, "{s:?},");
        }
        o.push('\n');
    }
    o.push_str("];\n\n");
    o
}

fn rust_ident(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

// ---------------------------------------------------------------------------
// sqlite 主流程
// ---------------------------------------------------------------------------

fn regen_sqlite() -> Result<()> {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let gram = crate_dir.join("grammar/sqlite");
    let out_dir = std::env::temp_dir().join("dendro-parse-regen/sqlite");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    // 1. 编译 lemon。每次重编而不是复用 /tmp 里的旧二进制：lemon.c 会随上游
    //    版本更新，旧二进制会静默生成与源码不匹配的表（升级流程的隐性坑）。
    let lemon_bin = out_dir.join("lemon");
    {
        let status = Command::new("cc")
            .arg("-O2")
            .arg("-o")
            .arg(&lemon_bin)
            .arg(gram.join("lemon.c"))
            .status()
            .map_err(|e| format!("调用 cc 编译 lemon 失败: {e}"))?;
        if !status.success() {
            return Err("cc 编译 lemon.c 失败".into());
        }
    }

    // 2. 运行 lemon 生成 parse.c（默认宏集 = 全功能 build）
    let parse_y = out_dir.join("parse.y");
    fs::copy(gram.join("parse.y"), &parse_y).map_err(|e| e.to_string())?;
    let lemon_run = Command::new(&lemon_bin)
        .arg("-q")
        .arg("-s")
        .arg(format!("-T{}", gram.join("lempar.c").display()))
        .arg(format!("-d{}", out_dir.display()))
        .arg(&parse_y)
        .output()
        .map_err(|e| format!("运行 lemon 失败: {e}"))?;
    let stderr = String::from_utf8_lossy(&lemon_run.stderr).into_owned();
    print!("{stderr}");
    if !lemon_run.status.success() {
        return Err(format!("lemon 失败（exit {:?}）", lemon_run.status.code()));
    }
    let parse_c = fs::read_to_string(out_dir.join("parse.c")).map_err(|e| e.to_string())?;

    // 3. lemon -E 预处理输出 → 规则元数据
    let pp = Command::new(&lemon_bin)
        .arg("-E")
        .arg(&parse_y)
        .output()
        .map_err(|e| format!("运行 lemon -E 失败: {e}"))?;
    if !pp.status.success() {
        return Err("lemon -E 失败".into());
    }
    let pp_text = String::from_utf8_lossy(&pp.stdout).into_owned();
    let g = scan_rules(&pp_text)?;

    // lemon 规则编号：有动作在前、无动作在后（各保持出现序）
    let order = lemon_rule_order(&g.rules);
    let rules: Vec<&ScanRule> = order.iter().map(|&i| &g.rules[i]).collect();

    // 4. 提取表
    let act = extract_int_array(&parse_c, "yy_action")?;
    let look = extract_int_array(&parse_c, "yy_lookahead")?;
    let shift_ofst = extract_int_array(&parse_c, "yy_shift_ofst")?;
    let reduce_ofst = extract_int_array(&parse_c, "yy_reduce_ofst")?;
    let default = extract_int_array(&parse_c, "yy_default")?;
    let fallback_tbl = extract_int_array(&parse_c, "yyFallback").unwrap_or_default();
    let token_name = extract_str_array(&parse_c, "yyTokenName")?;
    let rule_name = extract_str_array(&parse_c, "yyRuleName")?;
    let rule_lhs = extract_int_array(&parse_c, "yyRuleInfoLhs")?;
    let rule_nrhs = extract_int_array(&parse_c, "yyRuleInfoNRhs")?;

    let acttab_count =
        extract_const(&parse_c, "YY_ACTTAB_COUNT").ok_or("提取 YY_ACTTAB_COUNT 失败")?;
    let yynstate = extract_const(&parse_c, "YYNSTATE").ok_or("提取 YYNSTATE 失败")?;
    let yynrule = extract_const(&parse_c, "YYNRULE").ok_or("提取 YYNRULE 失败")?;
    let yynrule_with_action =
        extract_const(&parse_c, "YYNRULE_WITH_ACTION").ok_or("提取 YYNRULE_WITH_ACTION 失败")?;
    let yyntoken = extract_const(&parse_c, "YYNTOKEN").ok_or("提取 YYNTOKEN 失败")?;
    let yy_max_shift = extract_const(&parse_c, "YY_MAX_SHIFT").ok_or("提取 YY_MAX_SHIFT 失败")?;
    let yy_min_sr =
        extract_const(&parse_c, "YY_MIN_SHIFTREDUCE").ok_or("提取 YY_MIN_SHIFTREDUCE 失败")?;
    let yy_max_sr =
        extract_const(&parse_c, "YY_MAX_SHIFTREDUCE").ok_or("提取 YY_MAX_SHIFTREDUCE 失败")?;
    let yy_error_action =
        extract_const(&parse_c, "YY_ERROR_ACTION").ok_or("提取 YY_ERROR_ACTION 失败")?;
    let yy_accept_action =
        extract_const(&parse_c, "YY_ACCEPT_ACTION").ok_or("提取 YY_ACCEPT_ACTION 失败")?;
    let yy_no_action = extract_const(&parse_c, "YY_NO_ACTION").ok_or("提取 YY_NO_ACTION 失败")?;
    let yy_min_reduce =
        extract_const(&parse_c, "YY_MIN_REDUCE").ok_or("提取 YY_MIN_REDUCE 失败")?;
    let yynocode = extract_const(&parse_c, "YYNOCODE").ok_or("提取 YYNOCODE 失败")?;
    let yy_reduce_count = extract_const(&parse_c, "YY_REDUCE_COUNT").unwrap_or(yynstate - 1);
    let yywildcard = extract_const(&parse_c, "YYWILDCARD");

    // 5. 交叉校验
    if rule_name.len() != rules.len() {
        return Err(format!(
            "lemon 规则数 {} != 扫描规则数 {}（规则编号对齐失败，拒绝产出）",
            rule_name.len(),
            rules.len()
        ));
    }
    for (i, r) in rules.iter().enumerate() {
        if rule_name[i] != r.text {
            return Err(format!(
                "规则 {i} 文本不一致:\n  lemon: {:?}\n  ours : {:?}",
                rule_name[i], r.text
            ));
        }
    }
    if act.len() as i64 != acttab_count {
        return Err(format!("yy_action 长度 {} != YY_ACTTAB_COUNT {acttab_count}", act.len()));
    }

    // 关键字表
    let kw_src = fs::read_to_string(gram.join("mkkeywordhash.c")).map_err(|e| e.to_string())?;
    let keywords = extract_keywords(&kw_src)?;
    let mut sym_of: BTreeMap<&str, i64> = BTreeMap::new();
    for (i, n) in token_name.iter().enumerate() {
        sym_of.insert(n.as_str(), i as i64);
    }
    for (w, tk) in &keywords {
        if !sym_of.contains_key(tk.as_str()) {
            return Err(format!("关键字 {w} 的 token 名 {tk} 不在 yyTokenName 中"));
        }
    }

    // 6. 产出 tables_gen.rs
    let mut tg = String::new();
    tg.push_str("//! LALR 表数据（由上游 lemon 本体对 parse.y 生成，regen 工具机械提取，勿手改）。\n");
    tg.push_str("//! 来源：grammar/sqlite/parse.y @ version-3.50.4；与上游逐值同构\n");
    tg.push_str("//! （lemon -s 报告：583 状态 / 0 冲突）。查表语义见 src/dialect/slt/engine.rs。\n");
    tg.push_str("//! 再生成：cargo run -p dendro-parse --bin regen -- sqlite\n\n");
    tg.push_str("// clang-format off\n");
    tg.push_str("#![allow(clippy::all)]\n\n");
    tg.push_str(&fmt_strs("YY_TOKEN_NAME", &token_name));
    tg.push_str(&fmt_strs("YY_RULE_NAME", &rule_name));
    tg.push_str(&fmt_ints("YY_ACTION", "i32", &act));
    tg.push_str(&fmt_ints("YY_LOOKAHEAD", "i32", &look));
    tg.push_str(&fmt_ints("YY_SHIFT_OFST", "i32", &shift_ofst));
    tg.push_str(&fmt_ints("YY_REDUCE_OFST", "i32", &reduce_ofst));
    tg.push_str(&fmt_ints("YY_DEFAULT", "i32", &default));
    if !fallback_tbl.is_empty() {
        tg.push_str("/// lemon yyFallback[]：token → fallback token（0=无）。\n");
        tg.push_str(&fmt_ints("YY_FALLBACK", "i32", &fallback_tbl));
    }
    tg.push_str(&fmt_ints("YY_RULE_LHS", "i32", &rule_lhs));
    tg.push_str(&fmt_ints("YY_RULE_NRHS", "i32", &rule_nrhs));
    for (nm, v) in [
        ("YY_ACTTAB_COUNT", acttab_count),
        ("YYNSTATE", yynstate),
        ("YYNRULE", yynrule),
        ("YYNRULE_WITH_ACTION", yynrule_with_action),
        ("YYNTOKEN", yyntoken),
        ("YY_MAX_SHIFT", yy_max_shift),
        ("YY_MIN_SHIFTREDUCE", yy_min_sr),
        ("YY_MAX_SHIFTREDUCE", yy_max_sr),
        ("YY_ERROR_ACTION", yy_error_action),
        ("YY_ACCEPT_ACTION", yy_accept_action),
        ("YY_NO_ACTION", yy_no_action),
        ("YY_MIN_REDUCE", yy_min_reduce),
        ("YYNOCODE", yynocode),
        ("YY_REDUCE_COUNT", yy_reduce_count),
    ] {
        let _ = writeln!(tg, "pub const {nm}: i32 = {v};");
    }
    if let Some(w) = yywildcard {
        let _ = writeln!(tg, "pub const YYWILDCARD: i32 = {w};");
    }
    // 词法器需要的符号号常量（按名查 yyTokenName）
    for (nm, ty) in [
        ("SYM_EOF", "$"),
        ("SYM_ID", "ID"),
        ("SYM_STRING", "STRING"),
        ("SYM_INTEGER", "INTEGER"),
        ("SYM_FLOAT", "FLOAT"),
        ("SYM_BLOB", "BLOB"),
        ("SYM_VARIABLE", "VARIABLE"),
        ("SYM_QNUMBER", "QNUMBER"),
        ("SYM_ILLEGAL", "ILLEGAL"),
        ("SYM_JOIN_KW", "JOIN_KW"),
        ("SYM_AS", "AS"),
        ("SYM_WINDOW", "WINDOW"),
        ("SYM_OVER", "OVER"),
        ("SYM_FILTER", "FILTER"),
        ("SYM_SEMI", "SEMI"),
        ("SYM_LP", "LP"),
        ("SYM_RP", "RP"),
    ] {
        let idx = sym_of.get(ty).ok_or_else(|| format!("符号 {ty} 未找到"))?;
        let _ = writeln!(tg, "pub const {nm}: i32 = {idx};");
    }
    fs::write(crate_dir.join("src/dialect/slt/tables_gen.rs"), tg).map_err(|e| e.to_string())?;

    // 7. 产出 rules_gen.rs（规则号常量 + C 动作参考）
    let mut rg = String::new();
    rg.push_str("//! 规则元数据（regen 工具生成，勿手改）：规则号常量、规则文本、上游 C 动作。\n");
    rg.push_str("//! 编号 = lemon 的 iRule：有动作规则在前、无动作规则在后（各保持出现序），\n");
    rg.push_str("//! 已与 yyRuleName[] 1:1 校验。\n\n");
    rg.push_str("#![allow(clippy::all)]\n\n");
    let mut per_lhs: BTreeMap<&str, usize> = BTreeMap::new();
    let mut names = Vec::new();
    for r in &rules {
        let e = per_lhs.entry(r.lhs.as_str()).or_insert(0);
        *e += 1;
        names.push(format!("R_{}_{}", rust_ident(&r.lhs), e));
    }
    for (i, n) in names.iter().enumerate() {
        let _ = writeln!(rg, "pub const {}: i32 = {};", n, i);
    }
    rg.push('\n');
    let texts: Vec<String> = rules.iter().map(|r| r.text.clone()).collect();
    let acts: Vec<String> = rules.iter().map(|r| r.action.clone()).collect();
    rg.push_str(&fmt_strs("RULE_TEXT", &texts));
    rg.push_str(&fmt_strs("RULE_C_ACTION", &acts));
    fs::write(crate_dir.join("src/dialect/slt/rules_gen.rs"), rg).map_err(|e| e.to_string())?;

    // 8. 产出 keywords_gen.rs
    let mut kg = String::new();
    kg.push_str("//! 关键字表（从 grammar/sqlite/mkkeywordhash.c 机械提取，勿手改）。\n");
    kg.push_str("//! (小写关键字, 词法终端名)；大小写不敏感匹配，未命中 → ID。\n\n");
    kg.push_str("#![allow(clippy::all)]\n\n");
    kg.push_str("pub static KEYWORDS: &[(&str, &str)] = &[\n");
    for chunk in keywords
        .iter()
        .map(|(w, tk)| format!("({w:?}, {tk:?}),"))
        .collect::<Vec<_>>()
        .chunks(4)
    {
        kg.push_str("    ");
        for k in chunk {
            kg.push_str(k);
            kg.push(' ');
        }
        kg.push('\n');
    }
    kg.push_str("];\n");
    fs::write(crate_dir.join("src/dialect/slt/keywords_gen.rs"), kg).map_err(|e| e.to_string())?;

    // 报告
    let n_conflict = stderr.matches("conflict").count();
    println!(
        "lemon 表提取完成：{} 终端 / {} 符号 / {} 状态 / {} 规则（{} 有动作）/ acttab {}",
        yyntoken, yynocode, yynstate, yynrule, yynrule_with_action, acttab_count
    );
    println!("lemon 冲突字样出现次数（应为 0）: {n_conflict}");
    println!(
        "关键字 {} 条；fallback {} 条；wildcard {:?}",
        keywords.len(),
        g.fallback.len(),
        g.wildcard
    );
    Ok(())
}

// ===========================================================================
// pg 子流程：bison 直跑 gram.y → 提取表 + kwlist 关键字 + 规则元数据
// ===========================================================================

/// kwlist.h 的 PG_KEYWORD 提取：(小写关键字, token 名, 分类, bare-label)。
fn extract_pg_keywords(src: &str) -> Result<Vec<(String, String, String, String)>> {
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        if !t.starts_with("PG_KEYWORD(\"") {
            continue;
        }
        // 行形如 PG_KEYWORD("abort", ABORT_P, UNRESERVED_KEYWORD, BARE_LABEL)
        let parts: Vec<&str> = t.split('"').collect();
        // [0]=PG_KEYWORD( [1]=word [2]=, TOKEN, CAT, LABEL)
        if parts.len() < 3 {
            continue;
        }
        let word = parts[1];
        let rest: Vec<&str> = parts[2].split(',').collect();
        // rest[0]="", [1]=TOKEN, [2]=CAT, [3]=LABEL)
        if rest.len() < 4 {
            continue;
        }
        let tok = rest[1].trim();
        let cat = rest[2].trim();
        let label = rest[3].trim().trim_end_matches(')').trim();
        out.push((word.to_string(), tok.to_string(), cat.to_string(), label.to_string()));
    }
    if out.is_empty() {
        return Err("kwlist.h 未提取到关键字".into());
    }
    Ok(out)
}

/// gram.y 规则区扫描：产出 (lhs, rhs 符号名列表, C 动作原文) 顺序列表。
/// 语义：`lhs: alt | alt ;`；`/* EMPTY */` 为空备选；`{...}` 为动作（平衡、
/// 感知字符串/注释）；字符字面量 `'('` 保留原样为一个符号。
fn scan_gram_rules(text: &str) -> Result<Vec<(String, Vec<String>, String)>> {
    struct G {
        s: Vec<u8>,
        pos: usize,
        line: usize,
    }
    impl G {
        fn peek(&self) -> Option<u8> {
            self.s.get(self.pos).copied()
        }
        fn peek2(&self) -> Option<u8> {
            self.s.get(self.pos + 1).copied()
        }
        fn bump(&mut self) -> Option<u8> {
            let c = self.peek()?;
            self.pos += 1;
            if c == b'\n' {
                self.line += 1;
            }
            Some(c)
        }
        fn skip_trivia(&mut self) {
            loop {
                match self.peek() {
                    Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n') => {
                        self.bump();
                    }
                    Some(b'/') if self.peek2() == Some(b'*') => {
                        self.bump();
                        self.bump();
                        loop {
                            match self.peek() {
                                None => break,
                                Some(b'*') if self.peek2() == Some(b'/') => {
                                    self.bump();
                                    self.bump();
                                    break;
                                }
                                _ => {
                                    self.bump();
                                }
                            }
                        }
                    }
                    // 行注释（gram.y 规则区偶有 //）
                    Some(b'/') if self.peek2() == Some(b'/') => {
                        while let Some(c) = self.peek() {
                            if c == b'\n' {
                                break;
                            }
                            self.bump();
                        }
                    }
                    _ => break,
                }
            }
        }
        fn ident(&mut self) -> Option<String> {
            self.skip_trivia();
            let start = self.pos;
            match self.peek() {
                Some(c) if c.is_ascii_alphabetic() || c == b'_' => {}
                _ => return None,
            }
            while let Some(c) = self.peek() {
                if c.is_ascii_alphanumeric() || c == b'_' {
                    self.bump();
                } else {
                    break;
                }
            }
            Some(String::from_utf8_lossy(&self.s[start..self.pos]).into_owned())
        }
        fn quoted_char(&mut self) -> Option<String> {
            self.skip_trivia();
            if self.peek() != Some(b'\'') {
                return None;
            }
            let start = self.pos;
            self.bump();
            while let Some(c) = self.peek() {
                self.bump();
                if c == b'\'' {
                    break;
                }
            }
            Some(String::from_utf8_lossy(&self.s[start..self.pos]).into_owned())
        }
        fn skip_block(&mut self) -> Result<String> {
            self.skip_trivia();
            if self.peek() != Some(b'{') {
                return Err(format!("第 {} 行: 期望 '{{'", self.line));
            }
            self.bump();
            let start = self.pos;
            let mut depth = 1usize;
            let mut last = start;
            loop {
                match self.peek() {
                    None => return Err("动作块未闭合".into()),
                    Some(b'"') => {
                        self.bump();
                        while let Some(c) = self.peek() {
                            if c == b'\\' {
                                self.bump();
                                self.bump();
                            } else {
                                self.bump();
                                if c == b'"' {
                                    break;
                                }
                            }
                        }
                        last = self.pos;
                    }
                    Some(b'\'') => {
                        self.bump();
                        while let Some(c) = self.peek() {
                            if c == b'\\' {
                                self.bump();
                                self.bump();
                            } else {
                                self.bump();
                                if c == b'\'' {
                                    break;
                                }
                            }
                        }
                        last = self.pos;
                    }
                    Some(b'/') if self.peek2() == Some(b'*') => {
                        self.bump();
                        self.bump();
                        loop {
                            match self.peek() {
                                None => break,
                                Some(b'*') if self.peek2() == Some(b'/') => {
                                    self.bump();
                                    self.bump();
                                    break;
                                }
                                _ => {
                                    self.bump();
                                }
                            }
                        }
                        last = self.pos;
                    }
                    Some(b'{') => {
                        self.bump();
                        depth += 1;
                        last = self.pos;
                    }
                    Some(b'}') => {
                        self.bump();
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                        last = self.pos;
                    }
                    Some(_) => {
                        self.bump();
                        last = self.pos;
                    }
                }
            }
            Ok(String::from_utf8_lossy(&self.s[start..last]).into_owned())
        }
    }
    // 定位规则区：第二个行首 `%%`
    let mut marks = Vec::new();
    for (i, l) in text.lines().enumerate() {
        if l.trim() == "%%" {
            marks.push(i);
        }
    }
    if marks.len() < 2 {
        return Err("gram.y 缺少 %% 分隔".into());
    }
    // 规则区 = 第一个 %% 之后、第二个 %% 之前
    let head: usize = text.lines().take(marks[0] + 1).map(|l| l.len() + 1).sum();
    let tail: usize = head + text.lines().skip(marks[0] + 1).take(marks[1] - marks[0]).map(|l| l.len() + 1).sum::<usize>();
    let body = &text[head..tail];
    let mut g = G { s: body.as_bytes().to_vec(), pos: 0, line: marks[0] + 2 };
    let mut out: Vec<(String, Vec<String>, String)> = Vec::new();
    // 状态机：expect_lhs 后为 lhs；`|` 冲刷备选并保留 lhs；`;` 冲刷并复位
    let mut lhs = String::new();
    let mut have_lhs = false;
    let mut cur_rhs: Vec<String> = Vec::new();
    let mut cur_action = String::new();
    macro_rules! flush {
        () => {
            if have_lhs {
                out.push((lhs.clone(), std::mem::take(&mut cur_rhs), std::mem::take(&mut cur_action)));
            }
        };
    }
    loop {
        g.skip_trivia();
        // 规则区结束：行首 %%（其后是 C 尾部）
        let at_line_start = g.pos == 0 || g.s[g.pos - 1] == b'\n';
        if at_line_start && g.s[g.pos..].starts_with(b"%%") {
            break;
        }
        match g.peek() {
            None => {
                flush!(); // 末条规则可能无分号结尾
                break;
            }
            Some(b'%') => {
                // %prec/%empty 等行内指令：读到行尾
                while let Some(c) = g.peek() {
                    if c == b'\n' {
                        break;
                    }
                    g.bump();
                }
            }
            // 字符字面量 ';'（字节 0x27 0x3B 0x27 = 引号-分号-引号）
            // 与规则结束的裸分号 ';'(0x3B) 区分
            Some(b';') if g.s[g.pos..].starts_with(b"\x27\x3b\x27") => {
                let q = g.quoted_char().expect("';'");
                if have_lhs {
                    cur_rhs.push(q);
                } else {
                    lhs = q;
                    have_lhs = true;
                }
            }
            Some(b':') if g.s[g.pos..].starts_with(b"\x27\x3a\x27") => {
                let q = g.quoted_char().expect("':'");
                if have_lhs {
                    cur_rhs.push(q);
                } else {
                    lhs = q;
                    have_lhs = true;
                }
            }
            Some(b';') => {
                g.bump();
                flush!();
                lhs.clear();
                have_lhs = false;
            }
            Some(b'|') => {
                g.bump();
                flush!();
            }
            Some(b':') => {
                g.bump(); // lhs 之后的冒号
            }
            Some(b'{') => {
                let a = g.skip_block()?.trim().to_string();
                cur_action = a;
            }
            Some(_) => {
                // 注意：顺序求值（先 ident 后 quoted_char）——历史上元组同时求值
                // 出现过行为分歧，顺序版本经 3285 条规则交叉校验
                let sym = if let Some(i) = g.ident() {
                    i
                } else if let Some(q) = g.quoted_char() {
                    q
                } else {
                    return Err(format!(
                        "第 {} 行: 规则区无法解析的符号（上下文 {:?}）",
                        g.line,
                        String::from_utf8_lossy(
                            &g.s[g.pos..(g.pos + 24).min(g.s.len())]
                        )
                    ));
                };
                if have_lhs {
                    cur_rhs.push(sym);
                } else {
                    lhs = sym;
                    have_lhs = true;
                }
            }
        }
    }
    flush!();
    Ok(out)
}

/// 提取 gram.tab.c 的 yytokentype 枚举：(token 名, 外部码)。
fn extract_token_enum(c: &str) -> Result<Vec<(String, i32)>> {
    let start = c.find("enum yytokentype").ok_or("未找到 yytokentype 枚举")?;
    let body_start = c[start..].find('{').ok_or("枚举缺 {")? + start + 1;
    let body_end = c[body_start..].find("};").ok_or("枚举缺 };")? + body_start;
    let body = &c[body_start..body_end];
    let mut out = Vec::new();
    for line in body.lines() {
        let t = line.trim().trim_end_matches(',');
        if t.is_empty() || t.starts_with("/*") {
            continue;
        }
        // 形如 `IDENT = 258,  /* IDENT  */` 或 `YYEOF = 0,`
        let mut it = t.split('=');
        let name = match it.next() {
            Some(n) => n.trim(),
            None => continue,
        };
        let code_raw = match it.next() {
            Some(v) => v.trim(),
            None => continue,
        };
        if name.is_empty() {
            continue;
        }
        let end = code_raw
            .find(|ch: char| !ch.is_ascii_digit() && ch != '-')
            .unwrap_or(code_raw.len());
        let code = code_raw[..end]
            .parse::<i32>()
            .map_err(|_| format!("枚举值解析失败: {name} = {code_raw}"))?;
        out.push((name.to_string(), code));
    }
    if out.len() < 100 {
        return Err(format!("yytokentype 枚举提取过少: {}", out.len()));
    }
    Ok(out)
}

fn regen_pg() -> Result<()> {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let gram_dir = crate_dir.join("grammar/pg");
    let out_dir = std::env::temp_dir().join("dendro-parse-regen/pg");
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    // 1. bison 直跑 gram.y
    let gram_y = out_dir.join("gram.y");
    fs::copy(gram_dir.join("gram.y"), &gram_y).map_err(|e| e.to_string())?;
    let tab_c = out_dir.join("gram.tab.c");
    let output = Command::new("bison")
        .arg("-o")
        .arg(&tab_c)
        .arg(&gram_y)
        .output()
        .map_err(|e| format!("调用 bison 失败: {e}"))?;
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    print!("{stderr}");
    if !output.status.success() {
        return Err(format!("bison 失败（exit {:?}）", output.status.code()));
    }
    if stderr.contains("conflict") {
        return Err("bison 报告冲突（gram.y 声明 %expect 0，出现冲突即上游变化）".into());
    }
    let c = fs::read_to_string(&tab_c).map_err(|e| e.to_string())?;

    // 2. 提取表
    let yytname = extract_str_array(&c, "yytname")?;
    let yydefact = extract_int_array(&c, "yydefact")?;
    let yydefgoto = extract_int_array(&c, "yydefgoto")?;
    let yypact = extract_int_array(&c, "yypact")?;
    let yypgoto = extract_int_array(&c, "yypgoto")?;
    let yytable = extract_int_array(&c, "yytable")?;
    let yycheck = extract_int_array(&c, "yycheck")?;
    let yyr1 = extract_int_array(&c, "yyr1")?;
    let yyr2 = extract_int_array(&c, "yyr2")?;
    let yytranslate = extract_int_array(&c, "yytranslate")?;

    let yypact_ninf = extract_const(&c, "YYPACT_NINF").ok_or("提取 YYPACT_NINF 失败")?;
    let yytable_ninf = extract_const(&c, "YYTABLE_NINF").unwrap_or(0);
    let yyntokens = extract_const(&c, "YYNTOKENS").ok_or("提取 YYNTOKENS 失败")?;
    let yynrules = extract_const(&c, "YYNRULES").ok_or("提取 YYNRULES 失败")?;
    let yynnnts = extract_const(&c, "YYNNTS").ok_or("提取 YYNNTS 失败")?;
    let yynstates = extract_const(&c, "YYNSTATES").ok_or("提取 YYNSTATES 失败")?;
    let yylast = extract_const(&c, "YYLAST").ok_or("提取 YYLAST 失败")?;
    let yymaxutok = extract_const(&c, "YYMAXUTOK").ok_or("提取 YYMAXUTOK 失败")?;
    let yyundeftok = extract_const(&c, "YYUNDEFTOK").unwrap_or(2);
    let yyterror = extract_const(&c, "YYTERROR").unwrap_or(1);

    // token 外部码（yylex 返回值/枚举值）：bison 3.8 用户 token 从 258 起，
    // 与符号号（yytname 索引）不同——经 yytranslate 桥接
    let token_codes = extract_token_enum(&c)?;

    // 3. kwlist 关键字
    let kw_src = fs::read_to_string(gram_dir.join("kwlist.h")).map_err(|e| e.to_string())?;
    let keywords = extract_pg_keywords(&kw_src)?;
    for (_, tok, _, _) in &keywords {
        if !yytname.iter().any(|n| n == tok) {
            return Err(format!("关键字 token {tok} 不在 yytname 中"));
        }
    }

    // 4. 规则元数据（gram.y 规则区）
    let gram_src = fs::read_to_string(gram_dir.join("gram.y")).map_err(|e| e.to_string())?;
    let rules = scan_gram_rules(&gram_src)?;
    // bison 3.8.2 规则编号：规则 1 = $accept（yyr2[1]=2 个符号），用户规则 2..N。
    // 用户规则 i（0-based，共 YYNRULES-1 条）对应 bison 规则 i+2、yyr1[i+2]。
    if rules.len() as i64 != yynrules - 1 {
        return Err(format!(
            "gram.y 扫描规则数 {} != bison 用户规则数 {}（YYNRULES-1，漂移拒绝）",
            rules.len(),
            yynrules - 1
        ));
    }
    for (i, (lhs, rhs, _)) in rules.iter().enumerate() {
        let r = i + 2;
        let lhs_sym = yyr1[r] as usize;
        let name = yytname.get(lhs_sym).map(|x| x.as_str()).unwrap_or("?");
        if name != lhs {
            return Err(format!("规则 {r} LHS 不一致: bison={name} ours={lhs}"));
        }
        if yyr2[r] as usize != rhs.len() {
            let mine = format!("{} ::= {}", lhs, rhs.join(" "));
            return Err(format!(
                "规则 {r} RHS 长度不一致: bison={} ours={} | ours-text: {mine}",
                yyr2[r],
                rhs.len()
            ));
        }
    }

    // ---- tables_gen.rs ----
    let mut tg = String::new();
    tg.push_str("//! bison 3.8.2 生成的 LALR 表数据（gram.y @ REL_16_STABLE，机械提取，勿手改）。\n");
    tg.push_str("//! 查表语义见 src/dialect/pg/engine.rs（bison 风格：yytranslate 外部码→符号号）。\n");
    tg.push_str("//! 再生成：cargo run -p dendro-parse --bin regen -- pg\n\n");
    tg.push_str("// clang-format off\n");
    tg.push_str("#![allow(clippy::all)]\n\n");
    tg.push_str(&fmt_strs("YYTNAME", &yytname));
    // 外部码表：(token 名, yylex 外部码)——词法器按此产出，经 YYTRANSLATE 映符号号
    {
        let mut tc = String::new();
        let _ = writeln!(tc, "pub static TOKEN_CODES: &[(&str, i32)] = &[");
        for chunk in token_codes.iter().map(|(n, v)| format!("({n:?}, {v}),")).collect::<Vec<_>>().chunks(6) {
            tc.push_str("    ");
            for k in chunk {
                tc.push_str(k);
                tc.push(' ');
            }
            tc.push('\n');
        }
        tc.push_str("];\n\n");
        tg.push_str(&tc);
    }
    // PG 的 yypact 声明为 int（值域超 i16），统一用 i32 承载
    tg.push_str(&fmt_ints(
        "YYTRANSLATE",
        "i32",
        &yytranslate.iter().map(|&v| v as i64).collect::<Vec<_>>(),
    ));
    tg.push_str(&fmt_ints("YYDEFACT", "i32", &yydefact));
    tg.push_str(&fmt_ints("YYDEFGOTO", "i32", &yydefgoto));
    tg.push_str(&fmt_ints("YYPACT", "i32", &yypact));
    tg.push_str(&fmt_ints("YYPGOTO", "i32", &yypgoto));
    tg.push_str(&fmt_ints("YYTABLE", "i32", &yytable));
    tg.push_str(&fmt_ints("YYCHECK", "i32", &yycheck));
    tg.push_str(&fmt_ints(
        "YYR1",
        "u16",
        &yyr1.iter().map(|&v| v as i64).collect::<Vec<_>>(),
    ));
    tg.push_str(&fmt_ints(
        "YYR2",
        "u8",
        &yyr2.iter().map(|&v| v as i64).collect::<Vec<_>>(),
    ));
    for (nm, v) in [
        ("YYPACT_NINF", yypact_ninf),
        ("YYTABLE_NINF", yytable_ninf),
        ("YYNTOKENS", yyntokens),
        ("YYNNTS", yynnnts),
        ("YYNRULES", yynrules),
        ("YYNSTATES", yynstates),
        ("YYLAST", yylast),
        ("YYMAXUTOK", yymaxutok),
        ("YYUNDEFTOK", yyundeftok),
        ("YYTERROR", yyterror),
    ] {
        let _ = writeln!(tg, "pub const {nm}: i32 = {v};");
    }
    fs::write(crate_dir.join("src/dialect/pg/tables_gen.rs"), tg).map_err(|e| e.to_string())?;

    // ---- keywords_gen.rs ----
    let mut kg = String::new();
    kg.push_str("//! 关键字表（从 grammar/pg/kwlist.h 机械提取，勿手改）。\n");
    kg.push_str("//! (小写关键字, token 名, 分类, bare-label)；ScanKeywordLookup 语义：\n");
    kg.push_str("//! ASCII 大小写不敏感整词匹配，未命中 → IDENT。\n\n");
    kg.push_str("#![allow(clippy::all)]\n\n");
    kg.push_str("pub static KEYWORDS: &[(&str, &str, &str, &str)] = &[\n");
    for chunk in keywords
        .iter()
        .map(|(w, tk, c, l)| format!("({w:?}, {tk:?}, {c:?}, {l:?}),"))
        .collect::<Vec<_>>()
        .chunks(3)
    {
        kg.push_str("    ");
        for k in chunk {
            kg.push_str(k);
            kg.push(' ');
        }
        kg.push('\n');
    }
    kg.push_str("];\n");
    fs::write(crate_dir.join("src/dialect/pg/keywords_gen.rs"), kg).map_err(|e| e.to_string())?;

    // ---- rules_gen.rs ----
    let mut rg = String::new();
    rg.push_str("//! 规则元数据（gram.y 规则区机械提取，勿手改）：规则号常量、规则文本、C 动作。\n");
    rg.push_str("//! 编号 = bison 用户规则号 1..YYNRULES（yyr1[1..] 交叉校验）。\n\n");
    rg.push_str("#![allow(clippy::all)]\n\n");
    let mut per_lhs: BTreeMap<&str, usize> = BTreeMap::new();
    let mut names = Vec::new();
    for (lhs, _, _) in &rules {
        let e = per_lhs.entry(lhs.as_str()).or_insert(0);
        *e += 1;
        names.push(format!("R_{}_{}", rust_ident(lhs), e));
    }
    for (i, n) in names.iter().enumerate() {
        let _ = writeln!(rg, "pub const {}: i32 = {};", n, i + 1);
    }
    rg.push('\n');
    let mut texts = Vec::new();
    let mut acts = Vec::new();
    for (lhs, rhs, act) in &rules {
        let mut t = format!("{lhs}:");
        for (i, sym) in rhs.iter().enumerate() {
            if i > 0 {
                t.push(' ');
            }
            t.push_str(sym);
        }
        if rhs.is_empty() {
            t.push_str(" /* EMPTY */");
        }
        texts.push(t);
        acts.push(act.trim().to_string());
    }
    rg.push_str(&fmt_strs("RULE_TEXT", &texts));
    rg.push_str(&fmt_strs("RULE_C_ACTION", &acts));
    fs::write(crate_dir.join("src/dialect/pg/rules_gen.rs"), rg).map_err(|e| e.to_string())?;

    println!(
        "pg 表提取完成：{} 终端（yytname）/ {} 规则 / {} 状态 / 关键字 {} 条 / acttab {}",
        yyntokens, yynrules, yynstates, keywords.len(), yytable.len()
    );
    Ok(())
}
