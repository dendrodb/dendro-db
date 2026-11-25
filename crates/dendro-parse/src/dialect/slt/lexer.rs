//! SQLite 词法器：tokenize.c（@version-3.50.4）的语义移植。
//!
//! 忠实度要点：
//! - aiClass 字符类表与 IdChar 谓词逐字节对齐 ASCII 表（≥0x80 可入标识符）；
//! - `->` 与 `->>` 都产出 PTR（长度不同）；`||` CONCAT、`<<`/`>>`、`!=`、`<>`；
//! - 三种引号 `'`/`"`/`` ` ``（成对转义），`[...]` 引用标识符；
//! - 数字字面量：0x 十六进制、小数/指数、数字分隔符 `_`（SQLITE_DIGIT_SEPARATOR）
//!   产出 QNUMBER；数字后跟标识符字符 → ILLEGAL；
//! - x'ABCD' BLOB（十六进制配对校验）；
//! - 关键字表来自 mkkeywordhash.c（大小写不敏感，未命中 → ID）；
//! - WINDOW/OVER/FILTER 上下文判定（analyzeWindowKeyword 家族）按上游
//!   getToken/回看规则移植——这是 lemon %fallback 表达不了的上下文敏感点；
//! - EOF 注入协议（无尾分号 → 注入 SEMI → 注入 EOF $）与 sqlite3RunParser 一致。

use super::keywords_gen::KEYWORDS;
use super::tables_gen::{YY_TOKEN_NAME, YY_FALLBACK};
use std::collections::HashMap;
use std::sync::OnceLock;

/// 词法内部标记（非语法符号，取负值避开符号编号空间）。
pub const LEX_SPACE: i32 = -1;
pub const LEX_COMMENT: i32 = -2;
pub const LEX_ILLEGAL: i32 = -3;

/// 词法产物：语法符号号（≥0）或内部标记（<0）+ 字节区间。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawTok {
    pub sym: i32,
    pub start: usize,
    pub end: usize,
}

impl RawTok {
    pub fn is_trivia(&self) -> bool {
        self.sym == LEX_SPACE || self.sym == LEX_COMMENT
    }
}

fn keyword_map() -> &'static HashMap<&'static str, i32> {
    static KW: OnceLock<HashMap<&'static str, i32>> = OnceLock::new();
    KW.get_or_init(|| {
        let name2sym: HashMap<&str, i32> =
            YY_TOKEN_NAME.iter().enumerate().map(|(i, n)| (*n, i as i32)).collect();
        let mut m = HashMap::new();
        for (word, tk) in KEYWORDS {
            let Some(&sym) = name2sym.get(*tk) else {
                panic!("关键字 {word} 的 token 名 {tk} 不在 yyTokenName 中（regen 校验应已拦截）");
            };
            m.insert(*word, sym);
        }
        m
    })
}

fn sym_by_name(name: &str) -> i32 {
    let m = keyword_map(); // 借道同一个 OnceLock 初始化路径
    let _ = m;
    static NAME2SYM: OnceLock<HashMap<&'static str, i32>> = OnceLock::new();
    NAME2SYM
        .get_or_init(|| YY_TOKEN_NAME.iter().enumerate().map(|(i, n)| (*n, i as i32)).collect())
        .get(name)
        .copied()
        .expect("符号名必须在 yyTokenName 中")
}

fn fallback_of(sym: i32) -> i32 {
    if sym < 0 {
        return 0;
    }
    YY_FALLBACK.get(sym as usize).copied().unwrap_or(0)
}

// ---------------------------------------------------------------------------
// 字符类（tokenize.c aiClass 的 ASCII 表）
// ---------------------------------------------------------------------------
const CC_X: u8 = 0;
const CC_KYWD0: u8 = 1;
const CC_KYWD: u8 = 2;
const CC_DIGIT: u8 = 3;
const CC_DOLLAR: u8 = 4;
const CC_VARALPHA: u8 = 5;
const CC_VARNUM: u8 = 6;
const CC_SPACE: u8 = 7;
const CC_QUOTE: u8 = 8;
const CC_QUOTE2: u8 = 9;
const CC_PIPE: u8 = 10;
const CC_MINUS: u8 = 11;
const CC_LT: u8 = 12;
const CC_GT: u8 = 13;
const CC_EQ: u8 = 14;
const CC_BANG: u8 = 15;
const CC_SLASH: u8 = 16;
const CC_LP: u8 = 17;
const CC_RP: u8 = 18;
const CC_SEMI: u8 = 19;
const CC_PLUS: u8 = 20;
const CC_STAR: u8 = 21;
const CC_PERCENT: u8 = 22;
const CC_COMMA: u8 = 23;
const CC_AND: u8 = 24;
const CC_TILDA: u8 = 25;
const CC_DOT: u8 = 26;
const CC_ID: u8 = 27;
#[allow(dead_code)]
const CC_ILLEGAL: u8 = 28;
const CC_NUL: u8 = 29;
const CC_BOM: u8 = 30;

/// aiClass ASCII 表（逐行转录自 tokenize.c；≥0x80 全部 CC_ID，0xEF 为 BOM 首字节）。
static AI_CLASS: [u8; 256] = {
    let mut t = [CC_ID; 256]; // 0x80-0xFF：CC_ID
    let head: [u8; 128] = [
        29, 28, 28, 28, 28, 28, 28, 28, 28, 7, 7, 28, 7, 7, 28, 28, // 0x
        28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, // 1x
        7, 15, 8, 5, 4, 22, 24, 8, 17, 18, 21, 20, 23, 11, 26, 16, // 2x
        3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 5, 19, 12, 14, 13, 6, // 3x
        5, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 4x
        1, 1, 1, 1, 1, 1, 1, 1, 0, 2, 2, 9, 28, 28, 28, 2, // 5x
        8, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 6x
        1, 1, 1, 1, 1, 1, 1, 1, 0, 2, 2, 28, 10, 28, 25, 28, // 7x
    ];
    let mut i = 0usize;
    while i < 128 {
        t[i] = head[i];
        i += 1;
    }
    t[0xEF] = CC_BOM;
    t
};

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn is_xdigit(c: u8) -> bool {
    c.is_ascii_hexdigit()
}

/// tokenize.c IdChar：字母/数字/`_`/≥0x80（0x7f 不算）。
fn id_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80
}

const DIGIT_SEPARATOR: u8 = b'_'; // SQLITE_DIGIT_SEPARATOR

// ---------------------------------------------------------------------------
// sqlite3GetToken 移植：返回 (token 长度, token 类型)
// ---------------------------------------------------------------------------

fn get_token(z: &[u8]) -> (usize, i32) {
    let class = AI_CLASS[z[0] as usize];
    match class {
        CC_SPACE => {
            let mut i = 1;
            while i < z.len() && is_space(z[i]) {
                i += 1;
            }
            (i, LEX_SPACE)
        }
        CC_MINUS => {
            if z.get(1) == Some(&b'-') {
                let mut i = 2;
                while let Some(&c) = z.get(i) {
                    if c == 0 || c == b'\n' {
                        break;
                    }
                    i += 1;
                }
                (i, LEX_COMMENT)
            } else if z.get(1) == Some(&b'>') {
                // PTR：'->' 或 '->>' 同符号不同长度
                (2 + usize::from(z.get(2) == Some(&b'>')), sym_by_name("PTR"))
            } else {
                (1, sym_by_name("MINUS"))
            }
        }
        CC_LP => (1, sym_by_name("LP")),
        CC_RP => (1, sym_by_name("RP")),
        CC_SEMI => (1, sym_by_name("SEMI")),
        CC_PLUS => (1, sym_by_name("PLUS")),
        CC_STAR => (1, sym_by_name("STAR")),
        CC_SLASH => {
            if z.get(1) != Some(&b'*') || z.get(2) == Some(&0) || z.len() < 3 {
                (1, sym_by_name("SLASH"))
            } else {
                // C: for(i=3, c=z[2]; (c!='*' || z[i]!='/') && (c=z[i])!=0; i++){}
                let mut i = 3usize;
                let mut c = z[2];
                loop {
                    if c == b'*' && z.get(i).copied() == Some(b'/') {
                        break;
                    }
                    match z.get(i) {
                        None | Some(0) => {
                            c = 0;
                            break;
                        }
                        Some(&v) => {
                            c = v;
                            i += 1;
                        }
                    }
                }
                if c != 0 {
                    i += 1;
                }
                (i, LEX_COMMENT)
            }
        }
        CC_PERCENT => (1, sym_by_name("REM")),
        CC_EQ => (1 + usize::from(z.get(1) == Some(&b'=')), sym_by_name("EQ")),
        CC_LT => {
            let c = *z.get(1).unwrap_or(&0);
            if c == b'=' {
                (2, sym_by_name("LE"))
            } else if c == b'>' {
                (2, sym_by_name("NE"))
            } else if c == b'<' {
                (2, sym_by_name("LSHIFT"))
            } else {
                (1, sym_by_name("LT"))
            }
        }
        CC_GT => {
            let c = *z.get(1).unwrap_or(&0);
            if c == b'=' {
                (2, sym_by_name("GE"))
            } else if c == b'>' {
                (2, sym_by_name("RSHIFT"))
            } else {
                (1, sym_by_name("GT"))
            }
        }
        CC_BANG => {
            if z.get(1) != Some(&b'=') {
                (1, LEX_ILLEGAL)
            } else {
                (2, sym_by_name("NE"))
            }
        }
        CC_PIPE => {
            if z.get(1) != Some(&b'|') {
                (1, sym_by_name("BITOR"))
            } else {
                (2, sym_by_name("CONCAT"))
            }
        }
        CC_COMMA => (1, sym_by_name("COMMA")),
        CC_AND => (1, sym_by_name("BITAND")),
        CC_TILDA => (1, sym_by_name("BITNOT")),
        CC_QUOTE => {
            let delim = z[0];
            let mut i = 1usize;
            let mut c;
            while {
                c = z.get(i).copied().unwrap_or(0);
                c != 0
            } {
                if c == delim {
                    if z.get(i + 1) == Some(&delim) {
                        i += 1;
                    } else {
                        break;
                    }
                }
                i += 1;
            }
            // C 语义：c=='\'' 且界定符不是引号家族的另一种 → 字符串；
            // 其余闭合 → 引用标识符。原码按 c 与 delim 判断：
            // （delim 为 `'` 时闭合得到 STRING；`"`/`` ` `` 闭合得到 ID）
            if c != 0 && c == delim {
                if delim == b'\'' {
                    (i + 1, sym_by_name("STRING"))
                } else {
                    (i + 1, sym_by_name("ID"))
                }
            } else if c != 0 {
                // C 原码：c=='\'' → STRING（无法达）；c!=0 → ID
                (i + 1, sym_by_name("ID"))
            } else {
                (i, LEX_ILLEGAL)
            }
        }
        CC_DOT => {
            if !z.get(1).copied().map(is_digit).unwrap_or(false) {
                (1, sym_by_name("DOT"))
            } else {
                number_token(z) // 浮点 `.5`：落入数字分支
            }
        }
        CC_DIGIT => number_token(z),
        CC_QUOTE2 => {
            // [...]
            let mut i = 1usize;
            let mut c = z[0];
            loop {
                if c == b']' {
                    break;
                }
                c = z.get(i).copied().unwrap_or(0);
                if c == 0 {
                    break;
                }
                i += 1;
            }
            // 上游：`for(i=1, c=z[0]; c!=']' && (c=z[i])!=0; i++){}`
            // 重新按 C 语义实现：c 在循环条件第一步是 z[0]（不是 ']'），随后 c=z[i]，
            // 停止时若 c==']' 则 i 指向 ']' 的下一位（已含 ']'）。
            let mut i2 = 1usize;
            let mut c2 = z[0];
            loop {
                if c2 == b']' {
                    break;
                }
                let v = z.get(i2).copied().unwrap_or(0);
                c2 = v;
                if v == 0 {
                    break;
                }
                i2 += 1;
            }
            let _ = i;
            let ty = if c2 == b']' { sym_by_name("ID") } else { LEX_ILLEGAL };
            (i2, ty)
        }
        CC_VARNUM => {
            // ?123
            let mut i = 1usize;
            while z.get(i).copied().map(is_digit).unwrap_or(false) {
                i += 1;
            }
            (i, sym_by_name("VARIABLE"))
        }
        CC_DOLLAR | CC_VARALPHA => {
            // $name @name :name #name（含 TCL 形态 $name(arr) 与 ::）
            let mut n = 0usize;
            let mut ty = sym_by_name("VARIABLE");
            let mut i = 1usize;
            loop {
                let c = z.get(i).copied().unwrap_or(0);
                if c == 0 {
                    break;
                }
                if id_char(c) {
                    n += 1;
                    i += 1;
                } else if c == b'(' && n > 0 {
                    // TCL 变量：跳到 ')' 或空白
                    loop {
                        i += 1;
                        let v = z.get(i).copied().unwrap_or(0);
                        if v == 0 || is_space(v) || v == b')' {
                            break;
                        }
                    }
                    let c2 = z.get(i).copied().unwrap_or(0);
                    if c2 == b')' {
                        i += 1;
                    } else {
                        ty = LEX_ILLEGAL;
                    }
                    break;
                } else if c == b':' && z.get(i + 1) == Some(&b':') {
                    i += 2;
                } else {
                    break;
                }
            }
            if n == 0 {
                ty = LEX_ILLEGAL;
            }
            (i, ty)
        }
        CC_KYWD0 => {
            if AI_CLASS[z.get(1).copied().unwrap_or(0) as usize] > CC_KYWD {
                id_run(z, 1)
            } else {
                let mut i = 2usize;
                while AI_CLASS[z.get(i).copied().unwrap_or(0) as usize] <= CC_KYWD {
                    i += 1;
                }
                if id_char(z.get(i).copied().unwrap_or(0)) {
                    id_run(z, i + 1)
                } else {
                    // 词边界成立：查关键字表（大小写不敏感），未命中 → ID
                    let word = &z[..i];
                    let lower: String =
                        word.iter().map(|b| b.to_ascii_lowercase() as char).collect();
                    let ty = keyword_map().get(lower.as_str()).copied().unwrap_or(sym_by_name("ID"));
                    (i, ty)
                }
            }
        }
        CC_X => {
            if z.get(1) == Some(&b'\'') {
                // BLOB 字面量 x'ABCD'
                let mut i = 2usize;
                while z.get(i).copied().map(is_xdigit).unwrap_or(false) {
                    i += 1;
                }
                let mut ty = sym_by_name("BLOB");
                if z.get(i) != Some(&b'\'') || i % 2 != 0 {
                    ty = LEX_ILLEGAL;
                    while let Some(&c) = z.get(i) {
                        if c == 0 || c == b'\'' {
                            break;
                        }
                        i += 1;
                    }
                }
                if z.get(i).copied().unwrap_or(0) != 0 {
                    i += 1;
                }
                (i, ty)
            } else {
                id_run(z, 1)
            }
        }
        CC_KYWD | CC_ID => id_run(z, 1),
        CC_BOM => {
            if z.get(1) == Some(&0xbb) && z.get(2) == Some(&0xbf) {
                (3, LEX_SPACE)
            } else {
                id_run(z, 1)
            }
        }
        CC_NUL => (0, LEX_ILLEGAL),
        _ => (1, LEX_ILLEGAL),
    }
}

/// 一般标识符：从 `start` 起连续 IdChar。
fn id_run(z: &[u8], start: usize) -> (usize, i32) {
    let mut i = start;
    while id_char(z.get(i).copied().unwrap_or(0)) {
        i += 1;
    }
    (i, sym_by_name("ID"))
}

/// 数字字面量（CC_DIGIT 与 `.5` 落入）：INTEGER/FLOAT/QNUMBER/ILLEGAL。
fn number_token(z: &[u8]) -> (usize, i32) {
    let mut ty = sym_by_name("INTEGER");
    let mut i;
    if z[0] == b'0' && matches!(z.get(1), Some(b'x') | Some(b'X')) && z.get(2).copied().map(is_xdigit).unwrap_or(false) {
        i = 3usize;
        loop {
            let c = z.get(i).copied().unwrap_or(0);
            if !is_xdigit(c) {
                if c == DIGIT_SEPARATOR {
                    ty = sym_by_name("QNUMBER");
                } else {
                    break;
                }
            }
            i += 1;
        }
    } else {
        i = 0usize;
        loop {
            let c = z.get(i).copied().unwrap_or(0);
            if !is_digit(c) {
                if c == DIGIT_SEPARATOR {
                    ty = sym_by_name("QNUMBER");
                } else {
                    break;
                }
            }
            i += 1;
        }
        if z.get(i) == Some(&b'.') {
            if ty == sym_by_name("INTEGER") {
                ty = sym_by_name("FLOAT");
            }
            i += 1;
            loop {
                let c = z.get(i).copied().unwrap_or(0);
                if !is_digit(c) {
                    if c == DIGIT_SEPARATOR {
                        ty = sym_by_name("QNUMBER");
                    } else {
                        break;
                    }
                }
                i += 1;
            }
        }
        let c = z.get(i).copied().unwrap_or(0);
        let c1 = z.get(i + 1).copied().unwrap_or(0);
        let c2 = z.get(i + 2).copied().unwrap_or(0);
        if (c == b'e' || c == b'E')
            && (is_digit(c1) || ((c1 == b'+' || c1 == b'-') && is_digit(c2)))
        {
            if ty == sym_by_name("INTEGER") {
                ty = sym_by_name("FLOAT");
            }
            i += 2;
            loop {
                let d = z.get(i).copied().unwrap_or(0);
                if !is_digit(d) {
                    if d == DIGIT_SEPARATOR {
                        ty = sym_by_name("QNUMBER");
                    } else {
                        break;
                    }
                }
                i += 1;
            }
        }
    }
    // 数字后接标识符字符 → ILLEGAL（吞并到 id 边界）
    while id_char(z.get(i).copied().unwrap_or(0)) {
        ty = LEX_ILLEGAL;
        i += 1;
    }
    (i, ty)
}

// ---------------------------------------------------------------------------
// WINDOW / OVER / FILTER 上下文分析（tokenize.c analyze* 家族）
// ---------------------------------------------------------------------------

/// tokenize.c getToken：跳过空白/注释后取下一 token；ID 形态关键词归一为 ID。
fn lookahead_get_token(z: &[u8]) -> (i32, usize) {
    let mut pos = 0usize;
    let mut t;
    loop {
        let (n, ty) = get_token(&z[pos..]);
        pos += n;
        t = ty;
        if t != LEX_SPACE && t != LEX_COMMENT {
            break;
        }
        if n == 0 {
            break;
        }
    }
    let id = sym_by_name("ID");
    if t == id
        || t == sym_by_name("STRING")
        || t == sym_by_name("JOIN_KW")
        || t == sym_by_name("WINDOW")
        || t == sym_by_name("OVER")
        || fallback_of(t) == id && t >= 0
    {
        t = id;
    }
    (t, pos)
}

/// WINDOW 是关键字 iff 后面是（可回退为 ID 的）标识符 + AS。
fn analyze_window_keyword(z: &[u8]) -> i32 {
    let (t, mut pos) = lookahead_get_token(z);
    if t != sym_by_name("ID") {
        return sym_by_name("ID");
    }
    let (t2, _) = lookahead_get_token(&z[pos..]);
    let _ = pos;
    pos = 0;
    let _ = pos;
    if t2 != sym_by_name("AS") {
        return sym_by_name("ID");
    }
    sym_by_name("WINDOW")
}

/// OVER 是关键字 iff 前一 token 是 RP 且后面是 LP 或标识符。
fn analyze_over_keyword(z: &[u8], last_token: i32) -> i32 {
    if last_token == sym_by_name("RP") {
        let (t, _) = lookahead_get_token(z);
        if t == sym_by_name("LP") || t == sym_by_name("ID") {
            return sym_by_name("OVER");
        }
    }
    sym_by_name("ID")
}

/// FILTER 是关键字 iff 前一 token 是 RP 且后面是 LP。
fn analyze_filter_keyword(z: &[u8], last_token: i32) -> i32 {
    if last_token == sym_by_name("RP") {
        let (t, _) = lookahead_get_token(z);
        if t == sym_by_name("LP") {
            return sym_by_name("FILTER");
        }
    }
    sym_by_name("ID")
}

// ---------------------------------------------------------------------------
// 词法驱动（sqlite3RunParser 的取 token 循环 + EOF 注入协议）
// ---------------------------------------------------------------------------

pub struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
    /// 上一产出 token 的符号号（EOF 注入协议用；-1=尚未产出）
    last: i32,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Lexer<'a> {
        Lexer { src: src.as_bytes(), pos: 0, last: -1 }
    }

    /// 下一有效 token（跳过空白/注释，应用 WINDOW/OVER/FILTER 分析与 EOF 注入）。
    /// 返回 None 表示输入结束（EOF $ 已产出）。
    pub fn next_token(&mut self) -> Option<RawTok> {
        loop {
            if self.pos >= self.src.len() || self.src[self.pos] == 0 {
                // EOF 注入协议（sqlite3RunParser 直译）：
                // last==SEMI → 产出 EOF $；last==EOF → 结束；否则 → 产出注入 SEMI
                let semi = sym_by_name("SEMI");
                if self.last == semi {
                    self.last = 0;
                    return Some(RawTok { sym: 0, start: self.pos, end: self.pos });
                } else if self.last == 0 {
                    return None;
                }
                self.last = semi;
                return Some(RawTok { sym: semi, start: self.pos, end: self.pos });
            }
            let (n, mut ty) = get_token(&self.src[self.pos..]);
            if ty == LEX_SPACE || ty == LEX_COMMENT {
                self.pos += n;
                continue;
            }
            let start = self.pos;
            let end = start + n;
            if ty == LEX_ILLEGAL {
                self.pos = end.max(start + 1);
                self.last = LEX_ILLEGAL;
                return Some(RawTok { sym: LEX_ILLEGAL, start, end });
            }
            // WINDOW/OVER/FILTER 上下文判定
            if ty == sym_by_name("WINDOW") {
                ty = analyze_window_keyword(&self.src[end..]);
            } else if ty == sym_by_name("OVER") {
                ty = analyze_over_keyword(&self.src[end..], self.last);
            } else if ty == sym_by_name("FILTER") {
                ty = analyze_filter_keyword(&self.src[end..], self.last);
            }
            self.pos = end;
            self.last = ty;
            return Some(RawTok { sym: ty, start, end });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::span::Pos;

    fn lex(src: &str) -> Vec<(i32, String)> {
        let mut lx = Lexer::new(src);
        let mut out = Vec::new();
        while let Some(t) = lx.next_token() {
            out.push((t.sym, src[t.start..t.end].to_string()));
        }
        out
    }

    fn syms(src: &str) -> Vec<i32> {
        lex(src).into_iter().map(|(s, _)| s).collect()
    }

    fn name(sym: i32) -> String {
        match sym {
            LEX_SPACE => "SPACE".to_string(),
            LEX_COMMENT => "COMMENT".to_string(),
            LEX_ILLEGAL => "ILLEGAL".to_string(),
            s => YY_TOKEN_NAME[s as usize].to_string(),
        }
    }

    #[test]
    fn tokens_basic_select() {
        let toks = lex("SELECT 1 AS x;");
        let names: Vec<String> = toks.iter().map(|(s, _)| name(*s)).collect();
        assert_eq!(names, vec!["SELECT", "INTEGER", "AS", "ID", "SEMI", "$"]);
        assert_eq!(toks[1].1, "1");
        // 无尾分号：末尾注入空文本 SEMI + $
        let toks = lex("SELECT 1 AS x");
        let names: Vec<String> = toks.iter().map(|(s, _)| name(*s)).collect();
        assert_eq!(names, vec!["SELECT", "INTEGER", "AS", "ID", "SEMI", "$"]);
        assert_eq!(toks[4].1, ""); // 注入的 SEMI 无文本
    }

    #[test]
    fn operators() {
        let names: Vec<String> = syms("a || b << 1 >> 2 -> x ->> y != z <> w <= >= == !")
            .iter()
            .map(|s| name(*s))
            .collect();
        assert_eq!(
            names,
            vec![
                "ID", "CONCAT", "ID", "LSHIFT", "INTEGER", "RSHIFT", "INTEGER", "PTR", "ID",
                "PTR", "ID", "NE", "ID", "NE", "ID", "LE", "GE", "EQ", "ILLEGAL", "SEMI", "$"
            ]
        );
    }

    #[test]
    fn strings_quotes_blob() {
        let toks = lex("'it''s' \"q id\" [brk] `bt` x'4142' x'4' x");
        let names: Vec<String> = toks.iter().map(|(s, _)| name(*s)).collect();
        assert_eq!(names, vec!["STRING", "ID", "ID", "ID", "BLOB", "ILLEGAL", "ID", "SEMI", "$"]);
        assert_eq!(toks[0].1, "'it''s'");
        assert_eq!(toks[1].1, "\"q id\"");
        assert_eq!(toks[2].1, "[brk]");
        assert_eq!(toks[3].1, "`bt`");
        assert_eq!(toks[4].1, "x'4142'");
        // x'4'（奇数个十六进制位）非法
        assert_eq!(toks[5].1, "x'4'");
    }

    #[test]
    fn numbers() {
        let names: Vec<String> = syms("1 1.5 .5 0x1f 1_000 1e3 1e+3 12abc")
            .iter()
            .map(|s| name(*s))
            .collect();
        assert_eq!(
            names,
            vec!["INTEGER", "FLOAT", "FLOAT", "INTEGER", "QNUMBER", "FLOAT", "FLOAT", "ILLEGAL", "SEMI", "$"]
        );
    }

    #[test]
    fn variables() {
        let names: Vec<String> = syms("? ?12 :nm @v $s #h :a::b $bad( ) ?a")
            .iter()
            .map(|s| name(*s))
            .collect();
        assert_eq!(
            names,
            vec![
                "VARIABLE", "VARIABLE", "VARIABLE", "VARIABLE", "VARIABLE", "VARIABLE",
                "VARIABLE", "ILLEGAL", "RP", "VARIABLE", "ID", "SEMI", "$"
            ]
        );
        // 注：$bad( ) 产 ILLEGAL("$bad(") 后接 RP；?a 产 VARIABLE("?")+ID("a")——
        // 与上游逐字节一致。
    }

    #[test]
    fn keywords_case_insensitive_and_fallback() {
        // 大小写不敏感
        let names: Vec<String> = syms("sElEcT SeLeCt").iter().map(|s| name(*s)).collect();
        assert_eq!(names, vec!["SELECT", "SELECT", "SEMI", "$"]);
        // fallback 关键字可作 ID 场景由引擎回退；词法层面仍是关键字符号
        let names: Vec<String> = syms("row rows current_time").iter().map(|s| name(*s)).collect();
        assert_eq!(names, vec!["ROW", "ROWS", "CTIME_KW", "SEMI", "$"]);
        // 非关键字
        let names: Vec<String> = syms("tablename").iter().map(|s| name(*s)).collect();
        assert_eq!(names, vec!["ID", "SEMI", "$"]);
    }

    #[test]
    fn window_over_filter_context() {
        // WINDOW: 后跟 ID + AS → 关键词；否则 ID
        let names: Vec<String> = syms("SELECT x OVER w AS a")
            .iter()
            .map(|s| name(*s))
            .collect();
        // OVER 前非 RP（是 ID x）→ ID
        assert_eq!(names, vec!["SELECT", "ID", "ID", "ID", "AS", "ID", "SEMI", "$"]);
        let names: Vec<String> = syms("SELECT sum(x) OVER (PARTITION BY y) FILTER (WHERE z) FROM t")
            .iter()
            .map(|s| name(*s))
            .collect();
        assert_eq!(
            names,
            vec![
                "SELECT", "ID", "LP", "ID", "RP", "OVER", "LP", "PARTITION", "BY", "ID", "RP",
                "FILTER", "LP", "WHERE", "ID", "RP", "FROM", "ID", "SEMI", "$"
            ]
        );
        // WINDOW w AS 定义形态
        let names: Vec<String> = syms("SELECT * FROM t WINDOW w AS (PARTITION BY x)")
            .iter()
            .map(|s| name(*s))
            .collect();
        assert_eq!(
            names,
            vec![
                "SELECT", "STAR", "FROM", "ID", "WINDOW", "ID", "AS", "LP", "PARTITION", "BY",
                "ID", "RP", "SEMI", "$"
            ]
        );
        // "OVER" 作别名
        let names: Vec<String> = syms("SELECT 1 OVER").iter().map(|s| name(*s)).collect();
        assert_eq!(names, vec!["SELECT", "INTEGER", "ID", "SEMI", "$"]);
    }

    #[test]
    fn comments_and_bom_skipped() {
        let names: Vec<String> = syms("-- line\n/* block */ SELECT /*x*/ 1")
            .iter()
            .map(|s| name(*s))
            .collect();
        assert_eq!(names, vec!["SELECT", "INTEGER", "SEMI", "$"]);
        let names: Vec<String> = syms("﻿SELECT 1").iter().map(|s| name(*s)).collect();
        assert_eq!(names, vec!["SELECT", "INTEGER", "SEMI", "$"]);
    }

    #[test]
    fn eof_injection_protocols() {
        // 无尾分号：注入 SEMI + $
        assert_eq!(syms("SELECT 1"), vec![sym_by_name("SELECT"), sym_by_name("INTEGER"), 1, 0]);
        // 有尾分号：只注入 $
        assert_eq!(syms("SELECT 1;"), vec![sym_by_name("SELECT"), sym_by_name("INTEGER"), 1, 0]);
        // 空输入：注入 SEMI + $
        assert_eq!(syms(""), vec![1, 0]);
        // 只有一个分号
        assert_eq!(syms(";"), vec![1, 0]);
    }

    #[test]
    fn unicode_identifiers() {
        let names: Vec<String> = syms("表名_1").iter().map(|s| name(*s)).collect();
        assert_eq!(names, vec!["ID", "SEMI", "$"]);
    }

    #[test]
    fn error_position() {
        let mut lx = Lexer::new("SELECT ÿx");
        // ÿ 是 0xC3 0xBF —— 两字节都是 CC_ID（≥0x80），是合法 ID 的一部分
        let mut t = lx.next_token().unwrap(); // SELECT
        assert_eq!(name(t.sym), "SELECT");
        t = lx.next_token().unwrap();
        assert_eq!(name(t.sym), "ID");
        assert_eq!(t.start, 7);
        let _ = Pos::from_offset("SELECT ÿx", t.start);
    }

    #[test]
    fn illegal_token_position() {
        let mut lx = Lexer::new("SELECT 1 ! 2");
        while let Some(t) = lx.next_token() {
            if t.sym == LEX_ILLEGAL {
                assert_eq!(t.start, 9);
                assert_eq!(t.end, 10);
                return;
            }
        }
        panic!("未发现 ILLEGAL");
    }
}
