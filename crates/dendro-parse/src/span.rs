//! 源码位置与区间（字节偏移 + 行列）。全 crate 统一使用；解析失败必须带此信息。

use std::fmt;

/// 文本内位置（字节偏移，行/列从 1 计，按 `\n` 推进，列按字节计——与上游一致）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos {
    pub offset: usize,
    pub line: u32,
    pub col: u32,
}

impl Pos {
    pub const START: Pos = Pos { offset: 0, line: 1, col: 1 };

    /// 由字节偏移与原始文本构造（行/列按 `\n` 计数；错误报告用，避免维护增量状态）。
    pub fn from_offset(text: &str, offset: usize) -> Pos {
        let offset = offset.min(text.len());
        let mut line = 1u32;
        let mut line_start = 0usize;
        for (i, b) in text.as_bytes()[..offset].iter().enumerate() {
            if *b == b'\n' {
                line += 1;
                line_start = i + 1;
            }
        }
        Pos { offset, line, col: (offset - line_start + 1) as u32 }
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// 半开区间 `[start, end)`。空产生式的 span 为 `end == start`（锚在下一个 token 起点或 EOF）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: Pos,
    pub end: Pos,
}

impl Span {
    /// 未知区间的哨兵（仅用于上游动作也未取区间的字段）。
    pub const START: Span = Span { start: Pos::START, end: Pos::START };

    pub fn new(start: Pos, end: Pos) -> Span {
        Span { start, end }
    }

    /// 覆盖两个 span 的最小区间（含中间）。
    pub fn merge(a: Span, b: Span) -> Span {
        Span { start: a.start.min(b.start), end: a.end.max(b.end) }
    }

    /// 覆盖从 `start_off` 到 `end_off` 的区间（行/列由 `text` 重算，供词法器就地构造）。
    pub fn from_offsets(text: &str, start_off: usize, end_off: usize) -> Span {
        Span { start: Pos::from_offset(text, start_off), end: Pos::from_offset(text, end_off) }
    }

    pub fn slice<'t>(&self, text: &'t str) -> &'t str {
        let (s, e) = (self.start.offset.min(text.len()), self.end.offset.min(text.len()));
        &text[s..e.max(s)]
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start.line == self.end.line {
            write!(f, "{}:{}-{}", self.start.line, self.start.col, self.end.col)
        } else {
            write!(f, "{}-{}", self.start, self.end)
        }
    }
}
