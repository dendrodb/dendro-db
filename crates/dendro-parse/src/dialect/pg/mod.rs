//! PG 方言（P1）：scan.l 词法移植 + gram.y 动作直译 pgAST。

#[allow(non_upper_case_globals)]
pub mod keywords_gen;
pub mod lexer;
#[allow(non_upper_case_globals)]
pub mod rules_gen;
#[allow(non_upper_case_globals)]
pub mod tables_gen;
