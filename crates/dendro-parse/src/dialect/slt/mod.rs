//! SQLite 方言（P0 试点）：
//! - 词法器：tokenize.c 语义移植（含 WINDOW/OVER/FILTER 上下文分析、QNUMBER）
//! - 引擎：lempar.c 查表语义移植（SHIFTREDUCE/fallback/wildcard/EOF 注入）
//! - 表：上游 lemon 本体对 parse.y 生成的数据（tables_gen.rs，与上游逐值同构）
//! - AST：sltAST（镜像 sqlite3 Expr/Select 链），动作 = 上游 C 动作逐条直译
//!
//! 再生成：cargo run -p dendro-parse --bin regen -- sqlite

pub mod keywords_gen;
pub mod rules_gen;
pub mod tables_gen;
