//! PG 词法器：scan.l（@REL_16_STABLE）的语义移植。
//!
//! 忠实度要点（对照 scan.l 规则序与 flex 最长匹配语义）：
//! - 11 个排他状态：xb/xc/xd/xh/xq/xqs/xe/xdolq/xui/xus/xeu（字符串族状态机）；
//! - dollar-quote（$tag$ 原样）、E'' 转义族（\\'、\\ooo、\\xHH、\\uXXXX 含 UTF-16
//!   代理对）、quotecontinue（换行续接）、标准符合串（backslash 即普通字符）；
//! - 位/十六进制串前缀 b/x 进 literalbuf；N'..' 按上游 yyless(1) 产出 NCHAR + 串；
//! - 操作符自解析：最长 op_chars 匹配后检查内嵌 /* 与 --（截断）、SQL 兼容的
//!   尾部 +/- 剥离、单字符回退 self、双字符回退 5 个组合 token；
//! - 数字族：dec/hex/oct/bin integer（i32 溢出→FCONST，与 process_integer_literal
//!   一致）、numeric/real、`1..10` 的 numericfail 回退、junk 族错误；
//! - 关键字：ScanKeywordLookup 语义（ASCII 大小写不敏感整词匹配）；
//!   IDENT 做 ASCII 折叠 + NAMEDATALEN 截断；
//! - GUC 默认值与上游一致（standard_conforming_strings=true、backslash_quote=
//!   SAFE_ENCODING——E'' 中 \' 合法；警告不拦解析）。
//!
//! base_yylex（parser.c）的前瞻包装在 [`PgLexer::next_token`] 内实现：
//! FORMAT/NOT/NULLS_P/WITH/WITHOUT 后随特定 token 时替换为 *_LA；
//! UIDENT/USCONST 后随 UESCAPE + SCONST 时记录 escape 字符。

use super::keywords_gen::KEYWORDS;
use super::tables_gen::{TOKEN_CODES, YYTNAME};
use crate::error::ParseError;
use crate::span::Span;
use std::collections::HashMap;
use std::sync::OnceLock;

/// 词法非法标记（err 字段挂起时占位）。
pub const LEX_ILLEGAL: i32 = -3;

/// 词法产物：符号号（yytname 索引或单字符 ASCII 码）+ 区间 + yylval 载荷。
#[derive(Debug, Clone, PartialEq)]
pub struct PgToken {
    pub sym: i32,
    pub start: usize,
    pub end: usize,
    /// yylval.str：IDENT（已折叠）/SCONST（已解转义）/BCONST/XCONST/USCONST/
    /// FCONST（原文）/Op（原文）
    pub sval: Option<String>,
    /// yylval.ival：ICONST / PARAM
    pub ival: Option<i64>,
}

impl PgToken {
    pub fn span(&self, src: &str) -> Span {
        Span::from_offsets(src, self.start, self.end)
    }
}

/// token 名 → yylex 外部码（bison 枚举值；单字符 token 由调用方用 ASCII）。
fn sym_by_name(name: &str) -> i32 {
    static MAP: OnceLock<HashMap<&'static str, i32>> = OnceLock::new();
    MAP.get_or_init(|| TOKEN_CODES.iter().map(|(n, v)| (*n, *v)).collect())
        .get(name)
        .copied()
        .unwrap_or_else(|| panic!("token 名 {name} 不在 yytokentype 中"))
}

fn keyword_map() -> &'static HashMap<&'static str, i32> {
    static KW: OnceLock<HashMap<&'static str, i32>> = OnceLock::new();
    KW.get_or_init(|| {
        let mut m = HashMap::new();
        for (word, tk, _, _) in KEYWORDS {
            m.insert(*word, sym_by_name(tk));
        }
        m
    })
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_' || c >= 0x80
}

fn is_ident_cont(c: u8) -> bool {
    is_ident_start(c) || c.is_ascii_digit() || c == b'$'
}

fn is_op_char(c: u8) -> bool {
    matches!(
        c,
        b'~' | b'!'
            | b'@'
            | b'#'
            | b'^'
            | b'&'
            | b'|'
            | b'`'
            | b'?'
            | b'+'
            | b'-'
            | b'*'
            | b'/'
            | b'%'
            | b'<'
            | b'>'
            | b'='
    )
}

/// 排他状态（对应 scan.l 的 %x）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum St {
    Initial,
    Xb,
    Xc,
    Xd,
    Xh,
    Xq,
    Xqs,
    Xe,
    Xeu,
    Xdolq,
    Xui,
    Xus,
}

/// scan.l 词法器移植。
pub struct PgLexer<'a> {
    src: &'a [u8],
    src_str: &'a str,
    pos: usize,
    st: St,
    /// state_before_str_stop（xqs 用）
    st_before_str: St,
    /// 串 token 起点（SET_YYLLOC 语义）
    tok_start: usize,
    /// literalbuf
    lit: Vec<u8>,
    /// dolqstart
    dolq: Vec<u8>,
    /// xe 的 UTF-16 代理对首半
    utf16_first: Option<u32>,
    /// base_yylex 前瞻 token
    lookahead: Option<PgToken>,
    /// UIDENT/USCONST+UESCAPE 情形：前瞻 token 已消费（不回吐）
    swallow_lookahead: bool,
    /// UIDENT/USCONST + UESCAPE 的 escape 字符
    pub uescape: Option<char>,
    /// 词法错误（挂起一次，随下一个 token 传递）
    err: Option<ParseError>,
}

impl<'a> PgLexer<'a> {
    pub fn new(src: &'a str) -> PgLexer<'a> {
        PgLexer {
            src: src.as_bytes(),
            src_str: src,
            pos: 0,
            st: St::Initial,
            st_before_str: St::Initial,
            tok_start: 0,
            lit: Vec::new(),
            dolq: Vec::new(),
            utf16_first: None,
            lookahead: None,
            swallow_lookahead: false,
            uescape: None,
            err: None,
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn b(&self, i: usize) -> u8 {
        self.src.get(i).copied().unwrap_or(0)
    }

    fn tok(&self, sym: i32, start: usize, end: usize) -> PgToken {
        PgToken { sym, start, end, sval: None, ival: None }
    }

    fn tok_s(&self, sym: i32, start: usize, end: usize, s: String) -> PgToken {
        PgToken { sym, start, end, sval: Some(s), ival: None }
    }

    fn err_tok(&mut self, start: usize, end: usize, msg: &str) -> PgToken {
        self.pos = end;
        self.err = Some(ParseError::syntax(
            Span::from_offsets(self.src_str, start, end),
            msg,
        ));
        self.tok(LEX_ILLEGAL, start, end)
    }

    /// 下一个 token（含 base_yylex 前瞻包装）。None = 输入结束。
    /// 词法错误通过 `err` 字段 + LEX_ILLEGAL 占位 token 传递。
    #[allow(clippy::too_many_lines)]
    pub fn next_token(&mut self) -> Option<PgToken> {
        if self.swallow_lookahead {
            self.swallow_lookahead = false;
            self.lookahead = None;
        }
        if let Some(t) = self.lookahead.take() {
            return Some(t);
        }
        let cur = self.core_next()?;
        if cur.sym == LEX_ILLEGAL {
            return Some(cur); // err 已挂起
        }
        // ---- base_yylex（parser.c）前瞻包装 ----
        let cur_name = |sym: i32| -> &'static str {
            if sym >= 0 && (sym as usize) < YYTNAME.len() {
                YYTNAME[sym as usize]
            } else {
                "?"
            }
        };
        let needs_lookahead = matches!(
            cur_name(cur.sym),
            "FORMAT" | "NOT" | "NULLS_P" | "WITH" | "WITHOUT" | "UIDENT" | "USCONST"
        );
        if !needs_lookahead {
            return Some(cur);
        }
        let nxt = self.core_next()?;
        let nxt_name = cur_name(nxt.sym);
        let la = match cur_name(cur.sym) {
            "FORMAT" if nxt_name == "JSON" => Some("FORMAT_LA"),
            "NOT" if matches!(nxt_name, "BETWEEN" | "IN_P" | "LIKE" | "ILIKE" | "SIMILAR") => {
                Some("NOT_LA")
            }
            "NULLS_P" if matches!(nxt_name, "FIRST_P" | "LAST_P") => Some("NULLS_LA"),
            "WITH" if matches!(nxt_name, "TIME" | "ORDINALITY") => Some("WITH_LA"),
            "WITHOUT" if nxt_name == "TIME" => Some("WITHOUT_LA"),
            "UIDENT" | "USCONST" if nxt_name == "UESCAPE" => {
                // 三 token 合一：UESCAPE 与随后的 SCONST 均不回吐
                self.swallow_lookahead = true;
                // 第三个 token 必须是 SCONST 且单字符合法转义符
                let third = self.core_next();
                match third {
                    Some(t) if YYTNAME.get(t.sym as usize) == Some(&"SCONST") => {
                        let esc = t.sval.clone().unwrap_or_default();
                        let mut cs = esc.chars();
                        let c0 = cs.next();
                        let ok = matches!(c0, Some(c) if c.is_ascii_graphic() || c == ' ')
                            && cs.count() == 0;
                        if !ok {
                            self.err = Some(ParseError::syntax(
                                t.span(self.src_str),
                                "invalid Unicode escape character",
                            ));
                        }
                        self.uescape = c0;
                    }
                    Some(t) => {
                        self.err = Some(ParseError::syntax(
                            t.span(self.src_str),
                            "UESCAPE must be followed by a simple string literal",
                        ));
                    }
                    None => {
                        self.err = Some(ParseError::syntax(
                            cur.span(self.src_str),
                            "UESCAPE must be followed by a simple string literal",
                        ));
                    }
                }
                None
            }
            _ => None,
        };
        if let Some(la) = la {
            let mut c = cur;
            c.sym = sym_by_name(la);
            self.lookahead = Some(nxt);
            return Some(c);
        }
        self.lookahead = Some(nxt);
        Some(cur)
    }

    /// core_yylex：主循环（状态机分派）。
    fn core_next(&mut self) -> Option<PgToken> {
        loop {
            match self.st {
                St::Initial => {
                    let t = self.scan_initial();
                    if let Some(t) = t {
                        if t.sym == LEX_ILLEGAL {
                            return Some(t);
                        }
                        return Some(t);
                    }
                    if self.eof() {
                        return None;
                    }
                }
                St::Xc => self.scan_comment_body(),
                St::Xqs => {
                    if let Some(t) = self.scan_xqs() {
                        if t.sym == LEX_ILLEGAL {
                            return Some(t);
                        }
                        return Some(t);
                    }
                }
                other => {
                    let t = self.scan_string_state(other);
                    if let Some(t) = t {
                        return Some(t);
                    }
                }
            }
        }
    }

    /// INITIAL 状态：产出 token 或 None（仅跳过空白/注释/进入串状态）。
    #[allow(clippy::too_many_lines)]
    fn scan_initial(&mut self) -> Option<PgToken> {
        if self.eof() {
            return None;
        }
        let start = self.pos;
        let c = self.b(start);
        // 空白
        if matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0c) {
            self.pos += 1;
            while matches!(self.b(self.pos), b' ' | b'\t' | b'\n' | b'\r' | 0x0c) {
                self.pos += 1;
            }
            return None;
        }
        // -- 行注释
        if c == b'-' && self.b(start + 1) == b'-' {
            self.pos += 2;
            while let Some(&b) = self.src.get(self.pos) {
                if b == b'\n' || b == b'\r' {
                    break;
                }
                self.pos += 1;
            }
            return None;
        }
        // /* 块注释（xcstart：/* + op_chars* 后回退 2）
        if c == b'/' && self.b(start + 1) == b'*' {
            self.st = St::Xc;
            self.pos += 2;
            return None;
        }
        // B'..'
        if (c == b'b' || c == b'B') && self.b(start + 1) == b'\'' {
            self.st = St::Xb;
            self.tok_start = start;
            self.lit.clear();
            self.lit.push(b'b');
            self.pos += 2;
            return None;
        }
        // X'..'
        if (c == b'x' || c == b'X') && self.b(start + 1) == b'\'' {
            self.st = St::Xh;
            self.tok_start = start;
            self.lit.clear();
            self.lit.push(b'x');
            self.pos += 2;
            return None;
        }
        // N'..'：yyless(1) → NCHAR 关键字 / IDENT "n"
        if (c == b'n' || c == b'N') && self.b(start + 1) == b'\'' {
            self.pos += 1;
            return Some(match keyword_map().get("nchar").copied() {
                Some(sym) => self.tok(sym, start, start + 1),
                None => self.tok_s(sym_by_name("IDENT"), start, start + 1, "n".into()),
            });
        }
        // E'..'
        if (c == b'e' || c == b'E') && self.b(start + 1) == b'\'' {
            self.st = St::Xe;
            self.tok_start = start;
            self.lit.clear();
            self.pos += 2;
            return None;
        }
        // U&'..' / U&".."
        if (c == b'u' || c == b'U') && self.b(start + 1) == b'&' {
            let q = self.b(start + 2);
            if q == b'\'' {
                self.st = St::Xus;
                self.tok_start = start;
                self.lit.clear();
                self.pos += 3;
                return None;
            }
            if q == b'"' {
                self.st = St::Xui;
                self.tok_start = start;
                self.lit.clear();
                self.pos += 3;
                return None;
            }
            // xufailed：yyless(1) → IDENT "u"
            self.pos += 1;
            let ident = self.downcase_truncate(&self.src[start..start + 1]);
            return Some(self.tok_s(sym_by_name("IDENT"), start, start + 1, ident));
        }
        // '...'（standard_conforming_strings=true → xq）
        if c == b'\'' {
            self.st = St::Xq;
            self.tok_start = start;
            self.lit.clear();
            self.pos += 1;
            return None;
        }
        // param（$digit+；junk 报错）优先于 dollar-quote——flex 最长匹配：
        // $1x 的 param_junk 比 dolqfailed 更长，上游报 trailing junk after parameter
        if c == b'$' && self.b(start + 1).is_ascii_digit() {
            let mut end = start + 1;
            while self.b(end).is_ascii_digit() {
                end += 1;
            }
            if is_ident_start(self.b(end)) {
                return Some(self.err_tok(start, end + 1, "trailing junk after parameter"));
            }
            let ival: i64 = self
                .src_str
                .get(start + 1..end)
                .and_then(|x| x.parse::<i64>().ok())
                .unwrap_or(i64::MAX);
            return Some(PgToken {
                sym: sym_by_name("PARAM"),
                start,
                end,
                sval: None,
                ival: Some(ival),
            });
        }
        // dollar-quote
        if c == b'$' {
            if let Some(d) = self.scan_dolq_delim(start) {
                self.dolq = d.as_bytes().to_vec();
                self.st = St::Xdolq;
                self.tok_start = start;
                self.lit.clear();
                self.pos += d.len();
                return None;
            }
            // dolqfailed：yyless(1) → '$'
            self.pos += 1;
            return Some(self.tok(b'$' as i32, start, start + 1));
        }
        // "..." 标识符
        if c == b'"' {
            self.st = St::Xd;
            self.tok_start = start;
            self.lit.clear();
            self.pos += 1;
            return None;
        }
        // 数字（先于 self 的 '.'：.5 形态）
        if c.is_ascii_digit() || (c == b'.' && self.b(start + 1).is_ascii_digit()) {
            return Some(self.scan_number(start));
        }
        // 复合 token 组合（长匹配优先；内嵌注释起始时交给 operator 截断）
        let two_tok = match (c, self.b(start + 1)) {
            (b'=', b'>') => Some("EQUALS_GREATER"),
            (b'>', b'=') => Some("GREATER_EQUALS"),
            (b'<', b'=') => Some("LESS_EQUALS"),
            (b'<', b'>') | (b'!', b'=') => Some("NOT_EQUALS"),
            _ => None,
        };
        if let Some(name) = two_tok {
            let mut end = start + 2;
            while is_op_char(self.b(end)) {
                end += 1;
            }
            let extendable = end > start + 2 && self.contains_comment_start(start, end);
            if !extendable {
                self.pos += 2;
                return Some(self.tok(sym_by_name(name), start, start + 2));
            }
            return Some(self.scan_operator(start));
        }
        // :=
        if c == b':' && self.b(start + 1) == b'=' {
            self.pos += 2;
            return Some(self.tok(sym_by_name("COLON_EQUALS"), start, start + 2));
        }
        // :: 与 ..
        if c == b':' && self.b(start + 1) == b':' {
            self.pos += 2;
            return Some(self.tok(sym_by_name("TYPECAST"), start, start + 2));
        }
        if c == b'.' && self.b(start + 1) == b'.' {
            self.pos += 2;
            return Some(self.tok(sym_by_name("DOT_DOT"), start, start + 2));
        }
        // self 单字符（下一字符 ∈ op_chars 时须走 operator 长匹配）
        if matches!(
            c,
            b',' | b'('
                | b')'
                | b'['
                | b']'
                | b'.'
                | b';'
                | b':'
                | b'+'
                | b'-'
                | b'*'
                | b'/'
                | b'%'
                | b'^'
                | b'<'
                | b'>'
                | b'='
        ) && !is_op_char(self.b(start + 1))
        {
            self.pos += 1;
            return Some(self.tok(c as i32, start, start + 1));
        }
        // 标识符/关键字
        if is_ident_start(c) {
            let mut end = start + 1;
            while is_ident_cont(self.b(end)) {
                end += 1;
            }
            let word_bytes = self.src[start..end].to_vec();
            let word = String::from_utf8_lossy(&word_bytes).into_owned();
            let lower = word.to_ascii_lowercase();
            if let Some(&sym) = keyword_map().get(lower.as_str()) {
                self.pos = end;
                return Some(self.tok(sym, start, end));
            }
            self.pos = end;
            let ident = self.downcase_truncate(&word_bytes);
            return Some(self.tok_s(sym_by_name("IDENT"), start, end, ident));
        }
        // operator（op_chars+，含自解析）
        if is_op_char(c) {
            return Some(self.scan_operator(start));
        }
        // other：单字节字符 token
        self.pos += 1;
        Some(self.tok(c as i32, start, start + 1))
    }

    /// operator 规则移植。
    fn scan_operator(&mut self, start: usize) -> PgToken {
        let mut end = start;
        while is_op_char(self.b(end)) {
            end += 1;
        }
        let full_len = end - start;
        // 内嵌注释起始截断
        let mut cut = full_len;
        for i in 0..full_len {
            let w = (self.b(start + i), self.b(start + i + 1));
            if w == (b'/', b'*') || w == (b'-', b'-') {
                cut = i;
                break;
            }
        }
        let mut nchars = cut;
        // SQL 兼容：多字符 operator 尾部 +/- 剥离（除非含 ~!@#^&|`?% 之一）
        if nchars > 1 {
            let last = self.src[start + nchars - 1];
            if last == b'+' || last == b'-' {
                let mut has_special = false;
                for i in (0..nchars - 1).rev() {
                    if matches!(
                        self.src[start + i],
                        b'~' | b'!' | b'@' | b'#' | b'^' | b'&' | b'|' | b'`' | b'?' | b'%'
                    ) {
                        has_special = true;
                        break;
                    }
                }
                if !has_special {
                    while nchars > 1
                        && matches!(self.src[start + nchars - 1], b'+' | b'-')
                    {
                        nchars -= 1;
                    }
                }
            }
        }
        self.pos = start + nchars;
        let text = &self.src[start..start + nchars];
        // 单字符 ∈ self → 字符 token
        if nchars == 1 {
            let c0 = text[0];
            if matches!(
                c0,
                b',' | b'('
                    | b')'
                    | b'['
                    | b']'
                    | b'.'
                    | b';'
                    | b':'
                    | b'+'
                    | b'-'
                    | b'*'
                    | b'/'
                    | b'%'
                    | b'^'
                    | b'<'
                    | b'>'
                    | b'='
            ) {
                return self.tok(c0 as i32, start, start + 1);
            }
        }
        // 双字符组合
        if nchars == 2 {
            let name = match (text[0], text[1]) {
                (b'=', b'>') => Some("EQUALS_GREATER"),
                (b'>', b'=') => Some("GREATER_EQUALS"),
                (b'<', b'=') => Some("LESS_EQUALS"),
                (b'<', b'>') | (b'!', b'=') => Some("NOT_EQUALS"),
                _ => None,
            };
            if let Some(name) = name {
                return self.tok(sym_by_name(name), start, start + 2);
            }
        }
        if nchars >= 64 {
            return self.err_tok(start, start + nchars, "operator too long");
        }
        let s = String::from_utf8_lossy(text).into_owned();
        self.tok_s(sym_by_name("Op"), start, start + nchars, s)
    }

    fn contains_comment_start(&self, start: usize, end: usize) -> bool {
        (start..end.saturating_sub(1)).any(|i| {
            (self.b(i) == b'/' && self.b(i + 1) == b'*')
                || (self.b(i) == b'-' && self.b(i + 1) == b'-')
        })
    }

    /// 数字族扫描。
    #[allow(clippy::too_many_lines)]
    fn scan_number(&mut self, start: usize) -> PgToken {
        // 0x / 0o / 0b 整数（含 _ 分隔；junk 报错）
        let pfx = (self.b(start), self.b(start + 1));
        let radix_info = match pfx {
            (b'0', b'x' | b'X') => Some((16u32, "invalid hexadecimal integer")),
            (b'0', b'o' | b'O') => Some((8u32, "invalid octal integer")),
            (b'0', b'b' | b'B') => Some((2u32, "invalid binary integer")),
            _ => None,
        };
        if let Some((base, failmsg)) = radix_info {
            let valid = |c: u8| match base {
                16 => c.is_ascii_hexdigit(),
                8 => matches!(c, b'0'..=b'7'),
                _ => matches!(c, b'0' | b'1'),
            };
            let valid_next = |i: usize| valid(self.b(i));
            if !valid_next(start + 2) {
                return self.err_tok(start, start + 2, failmsg);
            }
            let mut end = start + 2;
            while valid_next(end) || (self.b(end) == b'_' && valid_next(end + 1)) {
                end += 1;
            }
            if is_ident_start(self.b(end)) {
                return self.err_tok(start, end + 1, "trailing junk after numeric literal");
            }
            return self.int_literal(start, end, base);
        }
        // decinteger / numeric / real
        // real 指数前视：`e` 是 ident_start，但有效指数时归 real 规则（最长匹配）
        let looks_exp = |p: usize, lx: &Self| {
            matches!(lx.b(p), b'e' | b'E')
                && (lx.b(p + 1).is_ascii_digit()
                    || (matches!(lx.b(p + 1), b'+' | b'-') && lx.b(p + 2).is_ascii_digit()))
        };
        let mut end = start;
        if self.b(end).is_ascii_digit() {
            while self.b(end).is_ascii_digit()
                || (self.b(end) == b'_' && self.b(end + 1).is_ascii_digit())
            {
                end += 1;
            }
            // integer_junk（有效指数除外——归 real 规则）
            if is_ident_start(self.b(end)) && !looks_exp(end, self) {
                return self.err_tok(start, end + 1, "trailing junk after numeric literal");
            }
        }
        // numeric：int.frac 或 .frac（前导 '.' 由调用方保证 digit）
        let mut has_dot = false;
        if self.b(end) == b'.' {
            // numericfail：1.. → 回退整数
            if self.b(end + 1) == b'.' {
                self.pos = end;
                return self.int_literal(start, end, 10);
            }
            has_dot = true;
            end += 1;
            while self.b(end).is_ascii_digit()
                || (self.b(end) == b'_' && self.b(end + 1).is_ascii_digit())
            {
                end += 1;
            }
            if is_ident_start(self.b(end)) && !looks_exp(end, self) {
                return self.err_tok(start, end + 1, "trailing junk after numeric literal");
            }
        } else if !has_dot && self.b(start) == b'.' {
            // 纯 .frac
            has_dot = true;
            end = start + 1;
            while self.b(end).is_ascii_digit() {
                end += 1;
            }
        }
        // real：指数
        if matches!(self.b(end), b'e' | b'E') {
            let mut rend = end + 1;
            if matches!(self.b(rend), b'+' | b'-') {
                rend += 1;
            }
            if self.b(rend).is_ascii_digit() {
                while self.b(rend).is_ascii_digit()
                    || (self.b(rend) == b'_' && self.b(rend + 1).is_ascii_digit())
                {
                    rend += 1;
                }
                if is_ident_start(self.b(rend)) {
                    return self.err_tok(start, rend + 1, "trailing junk after numeric literal");
                }
                self.pos = rend;
                let sval = String::from_utf8_lossy(&self.src[start..rend]).into_owned();
                return self.tok_s(sym_by_name("FCONST"), start, rend, sval);
            }
            // realfail
            return self.err_tok(start, end + 2, "trailing junk after numeric literal");
        }
        if is_int_fallback(start, end, self) {
            self.pos = end;
            return self.int_literal(start, end, 10);
        }
        self.pos = end;
        let sval = String::from_utf8_lossy(&self.src[start..end]).into_owned();
        self.tok_s(sym_by_name("FCONST"), start, end, sval)
    }

    /// process_integer_literal：i32 可容纳 → ICONST，否则 FCONST。
    fn int_literal(&mut self, start: usize, end: usize, base: u32) -> PgToken {
        let text = String::from_utf8_lossy(&self.src[start..end]).replace('_', "");
        let digits = if base == 10 { text.as_str() } else { &text[2..] };
        let v = i32::from_str_radix(digits, base).ok();
        self.pos = end;
        match v {
            Some(i) => PgToken { sym: sym_by_name("ICONST"), start, end, sval: None, ival: Some(i as i64) },
            None => self.tok_s(sym_by_name("FCONST"), start, end, text),
        }
    }

    /// dolqdelim：$tag$ 返回定界文本。
    fn scan_dolq_delim(&self, start: usize) -> Option<String> {
        let mut end = start + 1;
        if self.b(end) == b'$' {
            return Some(String::from_utf8_lossy(&self.src[start..end + 1]).into_owned());
        }
        if !(self.b(end) == b'_' || self.b(end) >= 0x80 || self.b(end).is_ascii_alphabetic()) {
            return None;
        }
        end += 1;
        loop {
            let c = self.b(end);
            if c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric() {
                end += 1;
            } else {
                break;
            }
        }
        if self.b(end) != b'$' {
            return None;
        }
        Some(String::from_utf8_lossy(&self.src[start..end + 1]).into_owned())
    }

    /// ASCII 折叠 + 63 字节截断（downcase_truncate_identifier）。
    fn downcase_truncate(&self, raw: &[u8]) -> String {
        let mut v: Vec<u8> = raw.iter().map(|c| c.to_ascii_lowercase()).collect();
        if v.len() >= 64 {
            v.truncate(63);
        }
        String::from_utf8_lossy(&v).into_owned()
    }

    /// <xc> 注释体：嵌套 /* */，EOF 报错。
    fn scan_comment_body(&mut self) {
        loop {
            if self.eof() {
                self.err = Some(ParseError::syntax(
                    Span::from_offsets(self.src_str, self.pos, self.pos),
                    "unterminated /* comment",
                ));
                return;
            }
            if self.b(self.pos) == b'/' && self.b(self.pos + 1) == b'*' {
                // 嵌套开始（必须先于 */ 检查：/* 的第二字节会被误判为 */）
                self.pos += 2;
                continue;
            }
            if self.b(self.pos) == b'*' && self.b(self.pos + 1) == b'/' {
                self.pos += 2;
                self.st = St::Initial;
                return;
            }
            self.pos += 1;
        }
    }

    /// <xqs>：串尾引号后看 quotecontinue；失败则按 state_before_str_stop 产出。
    fn scan_xqs(&mut self) -> Option<PgToken> {
        let qpos = self.pos; // 位于串尾引号
        if self.b(qpos) == b'\'' {
            let mut p = qpos + 1;
            // horiz_whitespace*（含 -- 注释）
            loop {
                let c = self.b(p);
                if matches!(c, b' ' | b'\t' | 0x0c) {
                    p += 1;
                } else if c == b'-' && self.b(p + 1) == b'-' {
                    while let Some(&b) = self.src.get(p) {
                        if b == b'\n' || b == b'\r' {
                            break;
                        }
                        p += 1;
                    }
                } else {
                    break;
                }
            }
            // newline
            if matches!(self.b(p), b'\n' | b'\r') {
                p += 1;
                // special_whitespace*
                loop {
                    let c = self.b(p);
                    if matches!(c, b' ' | b'\t' | 0x0c) {
                        p += 1;
                    } else if c == b'-' && self.b(p + 1) == b'-' {
                        while let Some(&b) = self.src.get(p) {
                            if b == b'\n' || b == b'\r' {
                                break;
                            }
                            p += 1;
                        }
                    } else {
                        break;
                    }
                }
                // 引号续接
                if self.b(p) == b'\'' {
                    self.pos = p + 1;
                    self.st = self.st_before_str;
                    return None;
                }
            }
        }
        // 非续接：按 state_before_str_stop 产出 token（回退 pos 到引号）
        self.pos = qpos;
        let st = self.st_before_str;
        self.st = St::Initial;
        let sym = match st {
            St::Xb => sym_by_name("BCONST"),
            St::Xh => sym_by_name("XCONST"),
            St::Xq | St::Xe => sym_by_name("SCONST"),
            St::Xus => sym_by_name("USCONST"),
            _ => sym_by_name("SCONST"),
        };
        let text = String::from_utf8_lossy(&self.lit).into_owned();
        Some(self.tok_s(sym, self.tok_start, qpos + 1, text))
    }

    /// 字符串/标识符内部状态：消费到 token 终点产出，或切换状态（None）。
    #[allow(clippy::too_many_lines)]
    fn scan_string_state(&mut self, st: St) -> Option<PgToken> {
        match st {
            St::Xb | St::Xh => {
                // inside = [^']*：遇引号即串尾（xb/xh 无 '' 转义）
                while !self.eof() {
                    if self.b(self.pos) == b'\'' {
                        self.st_before_str = st;
                        self.st = St::Xqs;
                        self.pos += 1;
                        return None;
                    }
                    self.lit.push(self.b(self.pos));
                    self.pos += 1;
                }
                self.err = Some(ParseError::syntax(
                    Span::from_offsets(self.src_str, self.pos, self.pos),
                    if st == St::Xb {
                        "unterminated bit string literal"
                    } else {
                        "unterminated hexadecimal string literal"
                    },
                ));
                Some(self.tok(LEX_ILLEGAL, self.pos, self.pos))
            }
            St::Xq | St::Xus => {
                // xqdouble（''）→ 引号入内容；单引号 → xqs；其余原样
                loop {
                    if self.eof() {
                        self.err = Some(ParseError::syntax(
                            Span::from_offsets(self.src_str, self.pos, self.pos),
                            "unterminated quoted string",
                        ));
                        return Some(self.tok(LEX_ILLEGAL, self.pos, self.pos));
                    }
                    let c = self.b(self.pos);
                    if c == b'\'' {
                        if self.b(self.pos + 1) == b'\'' {
                            self.lit.push(b'\'');
                            self.pos += 2;
                            continue;
                        }
                        self.st_before_str = st;
                        self.st = St::Xqs;
                        self.pos += 1;
                        return None;
                    }
                    self.lit.push(c);
                    self.pos += 1;
                }
            }
            St::Xe => {
                loop {
                    if self.eof() {
                        self.err = Some(ParseError::syntax(
                            Span::from_offsets(self.src_str, self.pos, self.pos),
                            "unterminated quoted string",
                        ));
                        return Some(self.tok(LEX_ILLEGAL, self.pos, self.pos));
                    }
                    let c = self.b(self.pos);
                    if c == b'\'' {
                        self.st_before_str = St::Xe;
                        self.st = St::Xqs;
                        self.pos += 1;
                        return None;
                    }
                    if c != b'\\' {
                        self.lit.push(c);
                        self.pos += 1;
                        continue;
                    }
                    // 转义族
                    let e1 = self.b(self.pos + 1);
                    if e1 == b'\'' {
                        // \' → '（转义引号）
                        self.lit.push(b'\'');
                        self.pos += 2;
                        continue;
                    }
                    if matches!(e1, b'0'..=b'7') {
                        // \ooo
                        let mut v = 0u32;
                        let mut n = 0;
                        let mut p = self.pos + 1;
                        while n < 3 && matches!(self.b(p), b'0'..=b'7') {
                            v = v * 8 + (self.b(p) - b'0') as u32;
                            p += 1;
                            n += 1;
                        }
                        self.lit.push(v as u8);
                        self.pos = p;
                        continue;
                    }
                    if e1 == b'x' || e1 == b'X' {
                        // \xHH
                        let mut v = 0u32;
                        let mut n = 0;
                        let mut p = self.pos + 2;
                        while n < 2 && self.b(p).is_ascii_hexdigit() {
                            v = v * 16 + (self.b(p) as char).to_digit(16).unwrap();
                            p += 1;
                            n += 1;
                        }
                        if n == 0 {
                            return Some(self.err_tok(
                                self.pos,
                                p.max(self.pos + 1),
                                "invalid Unicode escape",
                            ));
                        }
                        self.lit.push(v as u8);
                        self.pos = p;
                        continue;
                    }
                    if e1 == b'u' || e1 == b'U' {
                        // \uXXXX / \UXXXXXXXX
                        let want = if e1 == b'u' { 4usize } else { 8usize };
                        let p0 = self.pos + 2;
                        let mut v = 0u32;
                        let mut n = 0usize;
                        let mut p = p0;
                        while n < want && self.b(p).is_ascii_hexdigit() {
                            v = v * 16 + (self.b(p) as char).to_digit(16).unwrap();
                            p += 1;
                            n += 1;
                        }
                        if n != want {
                            return Some(self.err_tok(
                                self.pos,
                                p.max(self.pos + 1),
                                "invalid Unicode escape",
                            ));
                        }
                        if (0xD800..=0xDBFF).contains(&v) {
                            self.utf16_first = Some(v);
                            self.st = St::Xeu;
                            self.pos = p;
                            return None;
                        }
                        if (0xDC00..=0xDFFF).contains(&v) {
                            return Some(self.err_tok(
                                self.pos,
                                p,
                                "invalid Unicode surrogate pair",
                            ));
                        }
                        let mut buf = [0u8; 4];
                        let bytes = char::from_u32(v).unwrap_or('\u{FFFD}').encode_utf8(&mut buf);
                        self.lit.extend_from_slice(bytes.as_bytes());
                        self.pos = p;
                        continue;
                    }
                    if e1 == 0 && self.eof() {
                        // 仅 \ 在 EOF 前
                        self.lit.push(b'\\');
                        self.pos += 1;
                        continue;
                    }
                    // xeescape \c → unescape_single_char
                    let u = match e1 {
                        b'b' => 0x08u8,
                        b'f' => 0x0c,
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        other => other,
                    };
                    self.lit.push(u);
                    self.pos += 2;
                }
            }
            St::Xeu => {
                // 代理对后半：\uXXXX / \UXXXXXXXX
                let c = self.b(self.pos);
                if c == b'\\' && matches!(self.b(self.pos + 1), b'u' | b'U') {
                    let want = if self.b(self.pos + 1) == b'u' { 4usize } else { 8usize };
                    let p0 = self.pos + 2;
                    let mut lo = 0u32;
                    let mut n = 0usize;
                    let mut p = p0;
                    while n < want && self.b(p).is_ascii_hexdigit() {
                        lo = lo * 16 + (self.b(p) as char).to_digit(16).unwrap();
                        p += 1;
                        n += 1;
                    }
                    let hi = self.utf16_first.take().unwrap_or(0xD800);
                    if n != want || !(0xDC00..=0xDFFF).contains(&lo) {
                        return Some(self.err_tok(
                            self.pos,
                            p.max(self.pos + 1),
                            "invalid Unicode surrogate pair",
                        ));
                    }
                    let cp = 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00);
                    let mut buf = [0u8; 4];
                    let bytes = char::from_u32(cp).unwrap_or('\u{FFFD}').encode_utf8(&mut buf);
                    self.lit.extend_from_slice(bytes.as_bytes());
                    self.pos = p;
                    self.st = St::Xe;
                    return None;
                }
                self.err = Some(ParseError::syntax(
                    Span::from_offsets(self.src_str, self.pos, self.pos),
                    "invalid Unicode surrogate pair",
                ));
                Some(self.tok(LEX_ILLEGAL, self.pos, self.pos))
            }
            St::Xdolq => {
                loop {
                    if self.eof() {
                        self.err = Some(ParseError::syntax(
                            Span::from_offsets(self.src_str, self.pos, self.pos),
                            "unterminated dollar-quoted string",
                        ));
                        return Some(self.tok(LEX_ILLEGAL, self.pos, self.pos));
                    }
                    let c = self.b(self.pos);
                    if c == b'$' {
                        if let Some(d) = self.scan_dolq_delim(self.pos) {
                            if d.as_bytes() == self.dolq.as_slice() {
                                self.pos += d.len();
                                self.st = St::Initial;
                                let text = String::from_utf8_lossy(&self.lit).into_owned();
                                return Some(self.tok_s(
                                    sym_by_name("SCONST"),
                                    self.tok_start,
                                    self.pos,
                                    text,
                                ));
                            }
                            // $junk：转移除尾 $ 外的部分
                            let n = d.len() - 1;
                            self.lit
                                .extend_from_slice(&self.src[self.pos..self.pos + n]);
                            self.pos += n;
                            continue;
                        }
                    }
                    self.lit.push(c);
                    self.pos += 1;
                }
            }
            St::Xd | St::Xui => {
                loop {
                    if self.eof() {
                        self.err = Some(ParseError::syntax(
                            Span::from_offsets(self.src_str, self.pos, self.pos),
                            "unterminated quoted identifier",
                        ));
                        return Some(self.tok(LEX_ILLEGAL, self.pos, self.pos));
                    }
                    let c = self.b(self.pos);
                    if c == b'"' {
                        if self.b(self.pos + 1) == b'"' {
                            // xddouble
                            self.lit.push(b'"');
                            self.pos += 2;
                            continue;
                        }
                        // xdstop / UIDENT 结束
                        self.pos += 1;
                        if self.lit.is_empty() {
                            self.err = Some(ParseError::syntax(
                                Span::from_offsets(self.src_str, self.pos, self.pos),
                                "zero-length delimited identifier",
                            ));
                            return Some(self.tok(LEX_ILLEGAL, self.pos, self.pos));
                        }
                        self.st = St::Initial;
                        if st == St::Xd {
                            let folded = self.downcase_truncate(&self.lit);
                            return Some(self.tok_s(
                                sym_by_name("IDENT"),
                                self.tok_start,
                                self.pos,
                                folded,
                            ));
                        }
                        let text = String::from_utf8_lossy(&self.lit).into_owned();
                        return Some(self.tok_s(sym_by_name("UIDENT"), self.tok_start, self.pos, text));
                    }
                    self.lit.push(c);
                    self.pos += 1;
                }
            }
            _ => None,
        }
    }
}

/// decinteger 形态判定（numeric 分支回退 ICONST 用）。
fn is_int_fallback(start: usize, end: usize, lx: &PgLexer) -> bool {
    lx.b(start).is_ascii_digit()
        && !(start..end).any(|i| lx.b(i) == b'.')
        && !matches!(lx.b(end), b'e' | b'E')
}

/// 便捷包装：产出全 token 流（错误作为 Err 返回）。
pub fn tokenize(src: &str) -> Result<Vec<PgToken>, ParseError> {
    let mut lx = PgLexer::new(src);
    let mut out = Vec::new();
    while let Some(t) = lx.next_token() {
        if let Some(e) = lx.err.take() {
            return Err(e);
        }
        out.push(t);
    }
    Ok(out)
}
