//! SQLite 方言（P0 试点）：
//! - 词法器：tokenize.c 语义移植（含 WINDOW/OVER/FILTER 上下文分析、QNUMBER）
//! - 引擎：lempar.c 查表语义移植（SHIFTREDUCE/fallback/wildcard/EOF 注入）
//! - 表：上游 lemon 本体对 parse.y 生成的数据（tables_gen.rs，与上游逐值同构）
//! - AST：sltAST（镜像 sqlite3 Expr/Select 链），动作 = 上游 C 动作逐条直译
//!
//! 再生成：cargo run -p dendro-parse --bin regen -- sqlite

#[allow(dead_code, non_upper_case_globals, non_camel_case_types)]
pub mod actions;
pub mod ast;
pub mod engine;
#[allow(non_upper_case_globals)]
pub mod keywords_gen;
pub mod lexer;
#[allow(non_upper_case_globals)]
pub mod rules_gen;
#[allow(non_upper_case_globals)]
pub mod tables_gen;

use crate::error::ParseError;
use crate::span::Span;
use engine::{Engine, Token, Val};
use lexer::{Lexer, LEX_ILLEGAL};

/// 解析一段 SQLite SQL（可含多语句批），产出 sltAST。
///
/// 铁律：词法非法 token / 语法错误 / 未翻译动作（Unsupported）全部响亮返回，
/// 带源码位置；绝不静默错译。
pub fn parse(src: &str) -> Result<ast::Batch, ParseError> {
    let mut lx = Lexer::new(src);
    let mut toks: Vec<Token> = Vec::new();
    while let Some(t) = lx.next_token() {
        if t.sym == LEX_ILLEGAL {
            return Err(ParseError::syntax(
                Span::from_offsets(src, t.start, t.end),
                format!("unrecognized token: \"{}\"", &src[t.start..t.end]),
            ));
        }
        toks.push(Token { sym: t.sym, start: t.start, end: t.end });
    }
    match Engine::new(src).run(&toks)? {
        Val::Batch(b) => Ok(b),
        Val::Cmd(c) => {
            let mut b = ast::Batch::default();
            b.stmts.push(*c);
            Ok(b)
        }
        Val::Select(s) => {
            let mut b = ast::Batch::default();
            b.stmts.push(ast::SltCmd::Select(s));
            Ok(b)
        }
        other => Err(ParseError::syntax(
            Span::from_offsets(src, src.len(), src.len()),
            format!("解析根值形态异常: {other:?}"),
        )),
    }
}
