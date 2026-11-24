//! Aggregate call shape carried by the plan IR.  Evaluation stays in the
//! execution layer; the frontend only needs the structural form.

use sqlparser::ast::Expr;

#[derive(Debug, Clone, PartialEq)]
pub struct AggCall {
    pub func: String,
    pub arg: Option<Expr>,
    pub distinct: bool,
    pub is_star: bool,
    /// Original SQL text (output name / stable display).
    pub display: String,
}
