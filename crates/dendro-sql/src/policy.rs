//! Row-predicate injection hook (REQ R4).
//!
//! The frontend is the only place that can safely add a mandatory predicate
//! before the execution layer sees the plan.  Injection happens **before**
//! rewrite chains, so the injected conjunct participates in pushdown like any
//! user predicate.

use sqlparser::ast::{
    BinaryOperator, Delete, Expr, Ident, Query, Select, SetExpr, Statement, TableFactor, Update,
    Value, ValueWithSpan,
};
use sqlparser::tokenizer::Span;

use crate::error::Result;
use crate::optimize::optimize;

/// A mandatory row predicate, e.g. tenant isolation or soft-delete.
#[derive(Clone, Debug, PartialEq)]
pub struct RowPolicy {
    pub predicate: Expr,
}

impl RowPolicy {
    pub fn new(predicate: Expr) -> Self {
        Self { predicate }
    }

    pub fn from_sql(sql: &str, dialect: crate::dialect::SqlDialect) -> Result<Self> {
        Ok(Self::new(parse_expression(sql, dialect)?))
    }

    /// `column = value` convenience.
    pub fn eq(column: &str, value: impl Into<SqlLiteral>) -> Self {
        Self::new(binary(
            Expr::Identifier(Ident::new(column)),
            BinaryOperator::Eq,
            value.into().expr(),
        ))
    }
}

/// Small literal helper for policy builders (avoids exposing sqlparser's
/// span-carrying value wrappers to every caller).
#[derive(Clone, Debug)]
pub enum SqlLiteral {
    Null,
    Bool(bool),
    Int(i64),
    Text(String),
}

impl SqlLiteral {
    pub fn expr(&self) -> Expr {
        let value = match self {
            SqlLiteral::Null => Value::Null,
            SqlLiteral::Bool(b) => Value::Boolean(*b),
            SqlLiteral::Int(i) => Value::Number(i.to_string(), false),
            SqlLiteral::Text(s) => Value::SingleQuotedString(s.clone()),
        };
        Expr::Value(ValueWithSpan {
            value,
            span: Span::empty(),
        })
    }
}

impl From<bool> for SqlLiteral {
    fn from(v: bool) -> Self {
        SqlLiteral::Bool(v)
    }
}
impl From<i64> for SqlLiteral {
    fn from(v: i64) -> Self {
        SqlLiteral::Int(v)
    }
}
impl From<i32> for SqlLiteral {
    fn from(v: i32) -> Self {
        SqlLiteral::Int(v as i64)
    }
}
impl From<&str> for SqlLiteral {
    fn from(v: &str) -> Self {
        SqlLiteral::Text(v.to_string())
    }
}
impl From<String> for SqlLiteral {
    fn from(v: String) -> Self {
        SqlLiteral::Text(v)
    }
}

/// Inject a mandatory predicate into a statement.
///
/// Covered shapes: SELECT (including both sides of UNION/EXCEPT/INTERSECT and
/// parenthesised queries), UPDATE, DELETE, plus **capture-query DDL** —
/// CREATE VIEW and CREATE TABLE AS.  Their wrapped queries execute later by
/// other means; without injection the base tables never appear in a later
/// statement's text, which is exactly the bypass the plan-level contract
/// exists to prevent (DESIGN-catalog-statement-ir.md §3).  INSERT is
/// intentionally not rewritten: a row policy on writes belongs in the
/// execution layer's column population, not in a WHERE clause.  Unsupported
/// shapes return an error rather than silently passing through.
pub fn inject_statement(stmt: &mut Statement, policy: &RowPolicy) -> Result<()> {
    match stmt {
        Statement::Query(q) => {
            inject_query(q, &policy.predicate)?;
            Ok(())
        }
        Statement::Update(u) => {
            inject_update(u, &policy.predicate);
            Ok(())
        }
        Statement::Delete(d) => {
            inject_delete(d, &policy.predicate);
            Ok(())
        }
        Statement::CreateView(cv) => {
            inject_query(&mut cv.query, &policy.predicate)?;
            Ok(())
        }
        Statement::CreateTable(ct) => {
            if let Some(q) = &mut ct.query {
                inject_query(q, &policy.predicate)?;
            }
            Ok(())
        }
        Statement::Explain { statement, .. } => inject_statement(statement, policy),
        other => Err(crate::error::SqlError::not_supported(format!(
            "policy injection for {}",
            other
        ))),
    }
}

fn inject_query(q: &mut Query, pred: &Expr) -> Result<()> {
    inject_setexpr(&mut q.body, pred)?;
    // CTE bodies are part of the same statement: a policy must not be
    // bypassable through a CTE.  Inject into every CTE body as well —
    // including data-modifying CTEs (`WITH w AS (INSERT ... ) SELECT`),
    // whose source query is a separate row origin.
    if let Some(with) = &mut q.with {
        for cte in &mut with.cte_tables {
            inject_query(&mut cte.query, pred)?;
        }
    }
    Ok(())
}

fn inject_setexpr(se: &mut SetExpr, pred: &Expr) -> Result<()> {
    match se {
        SetExpr::Select(sel) => inject_select(sel, pred),
        SetExpr::Query(q) => inject_query(q, pred),
        SetExpr::SetOperation { left, right, .. } => {
            inject_setexpr(left, pred)?;
            inject_setexpr(right, pred)
        }
        // Data-modifying statements in query position (PG writable CTEs):
        // injecting only the outer SELECT would leave the DML source rows
        // unfiltered — a bypass, not an unsupported shape.
        SetExpr::Insert(stmt) => match stmt {
            Statement::Insert(i) => match &mut i.source {
                Some(src) => inject_query(src, pred),
                // VALUES literal rows carry no source relation; write-side
                // column population is the execution layer's contract.
                None => Ok(()),
            },
            other => Err(crate::error::SqlError::not_supported(format!(
                "policy injection for {other} in query position"
            ))),
        },
        SetExpr::Update(stmt) => match stmt {
            Statement::Update(u) => {
                inject_update(u, pred);
                Ok(())
            }
            other => Err(crate::error::SqlError::not_supported(format!(
                "policy injection for {other} in query position"
            ))),
        },
        SetExpr::Delete(stmt) => match stmt {
            Statement::Delete(d) => {
                inject_delete(d, pred);
                Ok(())
            }
            other => Err(crate::error::SqlError::not_supported(format!(
                "policy injection for {other} in query position"
            ))),
        },
        SetExpr::Merge(_) => Err(crate::error::SqlError::not_supported(
            "policy injection for MERGE in query position",
        )),
        _ => Ok(()),
    }
}

fn inject_select(sel: &mut Select, pred: &Expr) -> Result<()> {
    let combined = match sel.selection.take() {
        Some(existing) => binary(existing, BinaryOperator::And, pred.clone()),
        None => pred.clone(),
    };
    sel.selection = Some(optimize(&combined));
    // Derived tables in FROM are separate query scopes.  Inject there too;
    // a caller that references outer columns in the policy is rejected by
    // the executor's normal name resolution rather than silently bypassed.
    for twj in &mut sel.from {
        inject_table_factor(&mut twj.relation, pred)?;
        for join in &mut twj.joins {
            inject_table_factor(&mut join.relation, pred)?;
        }
    }
    Ok(())
}

fn inject_table_factor(tf: &mut TableFactor, pred: &Expr) -> Result<()> {
    if let TableFactor::Derived { subquery, .. } = tf {
        inject_query(subquery, pred)?;
    }
    Ok(())
}

fn inject_update(u: &mut Update, pred: &Expr) {
    u.selection = Some(match u.selection.take() {
        Some(existing) => optimize(&binary(existing, BinaryOperator::And, pred.clone())),
        None => pred.clone(),
    });
}

fn inject_delete(d: &mut Delete, pred: &Expr) {
    d.selection = Some(match d.selection.take() {
        Some(existing) => optimize(&binary(existing, BinaryOperator::And, pred.clone())),
        None => pred.clone(),
    });
}

fn binary(left: Expr, op: BinaryOperator, right: Expr) -> Expr {
    Expr::BinaryOp {
        left: Box::new(left),
        op,
        right: Box::new(right),
    }
}

/// Parse a standalone expression by wrapping it in `SELECT <expr>`.
pub fn parse_expression(sql: &str, dialect: crate::dialect::SqlDialect) -> Result<Expr> {
    let text = format!("SELECT {sql}");
    let stmts = crate::parse::parse_batch(&text, dialect)?;
    let Some(Statement::Query(q)) = stmts.into_iter().next() else {
        return Err(crate::error::SqlError::syntax("predicate is not a query"));
    };
    let SetExpr::Select(sel) = *q.body else {
        return Err(crate::error::SqlError::syntax("predicate is not a select"));
    };
    match sel.projection.into_iter().next() {
        Some(sqlparser::ast::SelectItem::UnnamedExpr(expr)) => Ok(expr),
        Some(sqlparser::ast::SelectItem::ExprWithAlias { expr, .. }) => Ok(expr),
        _ => Err(crate::error::SqlError::syntax("empty predicate")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::SqlDialect;

    fn select_where(sql: &str) -> String {
        let mut stmts = crate::parse::parse_batch(sql, SqlDialect::Sqlite).unwrap();
        inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).unwrap();
        stmts[0].to_string()
    }

    #[test]
    fn injects_into_select_and_union() {
        let out = select_where("SELECT id FROM orders WHERE total > 10");
        assert!(out.contains("tenant_id = 'acme'"), "{out}");
        let out = select_where("SELECT id FROM a UNION SELECT id FROM b");
        assert_eq!(out.matches("tenant_id = 'acme'").count(), 2, "{out}");
    }

    #[test]
    fn injects_into_update_and_delete() {
        let mut stmts = crate::parse::parse_batch(
            "UPDATE orders SET total = 1 WHERE id = 2",
            SqlDialect::Sqlite,
        )
        .unwrap();
        inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).unwrap();
        let out = stmts[0].to_string();
        assert!(out.contains("tenant_id = 'acme'"), "{out}");

        let mut stmts =
            crate::parse::parse_batch("DELETE FROM orders WHERE id = 2", SqlDialect::Sqlite)
                .unwrap();
        inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).unwrap();
        let out = stmts[0].to_string();
        assert!(out.contains("tenant_id = 'acme'"), "{out}");
    }

    /// 捕获查询的 DDL 是策略边界：视图体/CTAS 的包装查询会被换一种方式
    /// 执行，语句文本里没有基表名——不注入即绕过（DESIGN §3）
    #[test]
    fn injects_into_capture_query_ddl() {
        let mut stmts = crate::parse::parse_batch(
            "CREATE VIEW v AS SELECT * FROM orders WHERE region = 'cn'",
            SqlDialect::Pg,
        )
        .unwrap();
        inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).unwrap();
        let out = stmts[0].to_string();
        // 视图体内既有 WHERE 与策略谓词同时存在（AND 合取）
        assert!(out.contains("tenant_id = 'acme'"), "{out}");
        assert!(out.contains("region = 'cn'"), "{out}");

        // CTAS：包装查询同样注入
        let mut stmts = crate::parse::parse_batch(
            "CREATE TABLE t2 AS SELECT id FROM orders",
            SqlDialect::Pg,
        )
        .unwrap();
        inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).unwrap();
        let out = stmts[0].to_string();
        assert!(out.contains("tenant_id = 'acme'"), "{out}");

        // 视图体内的 UNION/CTE 全覆盖（与 SELECT 同一走查链）
        let mut stmts = crate::parse::parse_batch(
            "CREATE VIEW v AS WITH w AS (SELECT * FROM orders) SELECT * FROM w UNION SELECT * FROM orders",
            SqlDialect::Pg,
        )
        .unwrap();
        inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).unwrap();
        let out = stmts[0].to_string();
        assert!(out.matches("tenant_id = 'acme'").count() >= 3, "{out}");
    }

    #[test]
    fn rejects_insert_policy_silently_passing() {
        let mut stmts =
            crate::parse::parse_batch("INSERT INTO orders (id) VALUES (1)", SqlDialect::Sqlite)
                .unwrap();
        assert!(inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).is_err());
    }

    /// 可写 CTE 的 DML 源行也是行来源：`WITH w AS (INSERT INTO t SELECT
    /// .. FROM s) SELECT .. FROM w` 的 SELECT 侧注入之外，INSERT 的
    /// source 查询必须同样注入——否则绕过（回归：`_ => {}` 静默跳过面）
    #[test]
    fn injects_into_writable_cte_source() {
        let mut stmts = crate::parse::parse_batch(
            "WITH w AS (INSERT INTO orders SELECT id, total FROM s WHERE total > 10) \
             SELECT * FROM w",
            SqlDialect::Pg,
        )
        .unwrap();
        inject_statement(&mut stmts[0], &RowPolicy::eq("tenant_id", "acme")).unwrap();
        let out = stmts[0].to_string();
        assert_eq!(out.matches("tenant_id").count(), 2, "{out}");
    }
}
