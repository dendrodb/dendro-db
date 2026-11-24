//! Pure scan/plan helpers lifted out of `dendro-core::sql::scan`.
//! Only structural AST work lives here; row evaluation stays in core.

use sqlparser::ast::{
    Expr, Function, FunctionArg, FunctionArgExpr, Select, SelectItem, UnaryOperator, Value,
};

use crate::agg::AggCall;
use crate::error::{Result, SqlError};
use crate::plan::WindowCall;

pub fn fn_args(f: &Function) -> &[FunctionArg] {
    match &f.args {
        sqlparser::ast::FunctionArguments::List(l) => &l.args,
        _ => &[],
    }
}

pub fn fn_args_mut(f: &mut Function) -> &mut [FunctionArg] {
    match &mut f.args {
        sqlparser::ast::FunctionArguments::List(l) => &mut l.args,
        _ => &mut [],
    }
}

pub fn fn_distinct(f: &Function) -> bool {
    match &f.args {
        sqlparser::ast::FunctionArguments::List(l) => matches!(
            l.duplicate_treatment,
            Some(sqlparser::ast::DuplicateTreatment::Distinct)
        ),
        _ => false,
    }
}

pub fn short_str_pub(s: &impl std::fmt::Display) -> String {
    short_str(s)
}

pub fn short_str(s: &impl std::fmt::Display) -> String {
    s.to_string().chars().take(40).collect()
}

/// Constant folding for LIMIT/OFFSET and similar integer positions.
/// The execution layer used a full scalar evaluator; the frontend only needs
/// literal arithmetic and deliberately rejects anything else.
pub fn eval_const(v: &Expr) -> Result<i64> {
    match v {
        Expr::Value(vws) => match &vws.value {
            Value::Number(n, _) => n
                .parse::<i64>()
                .map_err(|_| SqlError::syntax(format!("non-integer constant {n}"))),
            _ => Err(SqlError::not_supported("non-numeric LIMIT/OFFSET constant")),
        },
        Expr::UnaryOp {
            op: UnaryOperator::Minus,
            expr,
        } => Ok(-eval_const(expr)?),
        Expr::UnaryOp {
            op: UnaryOperator::Plus,
            expr,
        } => eval_const(expr),
        Expr::Nested(inner) => eval_const(inner),
        Expr::BinaryOp { left, op, right } => {
            let (l, r) = (eval_const(left)?, eval_const(right)?);
            use sqlparser::ast::BinaryOperator as BO;
            match op {
                BO::Plus => l.checked_add(r),
                BO::Minus => l.checked_sub(r),
                BO::Multiply => l.checked_mul(r),
                BO::Divide if r != 0 => l.checked_div(r),
                _ => None,
            }
            .ok_or_else(|| SqlError::syntax("invalid LIMIT/OFFSET constant expression"))
        }
        _ => Err(SqlError::not_supported("non-constant LIMIT/OFFSET")),
    }
}

pub fn expr_has_window(e: &Expr) -> bool {
    match e {
        Expr::Function(f) => {
            f.over.is_some()
                || fn_args(f).iter().any(|a| {
                    matches!(a, FunctionArg::Unnamed(FunctionArgExpr::Expr(inner)) if expr_has_window(inner))
                })
        }
        Expr::BinaryOp { left, right, .. } => expr_has_window(left) || expr_has_window(right),
        Expr::UnaryOp { expr, .. } => expr_has_window(expr),
        Expr::Nested(i) => expr_has_window(i),
        Expr::Cast { expr, .. } => expr_has_window(expr),
        Expr::Case {
            conditions,
            else_result,
            ..
        } => {
            conditions
                .iter()
                .any(|cw| expr_has_window(&cw.condition) || expr_has_window(&cw.result))
                || else_result.as_ref().is_some_and(|e| expr_has_window(e))
        }
        _ => false,
    }
}

pub fn collect_window_calls(select: &Select) -> Result<Vec<WindowCall>> {
    let mut out = Vec::new();
    for item in &select.projection {
        let e = match item {
            SelectItem::UnnamedExpr(e) => e,
            SelectItem::ExprWithAlias { expr, .. } => expr,
            _ => continue,
        };
        collect_in_expr(e, &mut out)?;
    }
    Ok(out)
}

fn collect_in_expr(e: &Expr, out: &mut Vec<WindowCall>) -> Result<()> {
    match e {
        Expr::Function(f) => {
            if f.over.is_some() {
                let display = f.to_string();
                out.push(window_call_from_fn(
                    &display,
                    f,
                    format!("__w{}", out.len()),
                )?);
            } else {
                for a in fn_args(f) {
                    if let FunctionArg::Unnamed(FunctionArgExpr::Expr(inner)) = a {
                        collect_in_expr(inner, out)?;
                    }
                }
            }
        }
        Expr::BinaryOp { left, right, .. } => {
            collect_in_expr(left, out)?;
            collect_in_expr(right, out)?;
        }
        Expr::UnaryOp { expr, .. } => collect_in_expr(expr, out)?,
        Expr::Nested(i) => collect_in_expr(i, out)?,
        Expr::Cast { expr, .. } => collect_in_expr(expr, out)?,
        Expr::Case {
            conditions,
            else_result,
            ..
        } => {
            for cw in conditions {
                collect_in_expr(&cw.condition, out)?;
                collect_in_expr(&cw.result, out)?;
            }
            if let Some(el) = else_result {
                collect_in_expr(el, out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

pub fn window_call_from_fn(display: &str, f: &Function, synth_col: String) -> Result<WindowCall> {
    let over = f
        .over
        .as_ref()
        .ok_or_else(|| SqlError::internal("window_call_from_fn: no OVER"))?;
    let sqlparser::ast::WindowType::WindowSpec(spec) = over else {
        return Err(SqlError::not_supported("named window (WINDOW clause)"));
    };
    if spec.window_frame.is_some() {
        return Err(SqlError::not_supported("window frame (ROWS/RANGE)"));
    }
    let name = f.name.to_string().to_ascii_lowercase();
    if !matches!(
        name.as_str(),
        "row_number" | "rank" | "dense_rank" | "sum" | "count" | "min" | "max" | "avg"
    ) {
        return Err(SqlError::not_supported(format!("window function {name}")));
    }
    let arg = match fn_args(f).first() {
        Some(FunctionArg::Unnamed(FunctionArgExpr::Expr(e))) => Some(e.clone()),
        Some(FunctionArg::Unnamed(FunctionArgExpr::Wildcard)) => None,
        None => None,
        _ => return Err(SqlError::not_supported("window function arg form")),
    };
    if matches!(name.as_str(), "row_number" | "rank" | "dense_rank") && arg.is_some() {
        return Err(SqlError::syntax("ranking function takes no argument"));
    }
    if matches!(name.as_str(), "sum" | "min" | "max" | "avg") && arg.is_none() {
        return Err(SqlError::syntax(
            "aggregate window function requires argument",
        ));
    }
    let order_by = spec
        .order_by
        .iter()
        .map(|o| (o.expr.clone(), o.options.asc.unwrap_or(true)))
        .collect();
    Ok(WindowCall {
        func: name,
        arg,
        partition_by: spec.partition_by.clone(),
        order_by,
        synth_col,
        display: display.to_string(),
    })
}

pub fn rewrite_window_calls(e: &mut Expr, calls: &[WindowCall], idx: &mut usize) {
    match e {
        Expr::Function(f) => {
            if f.over.is_some() {
                if let Some(wc) = calls.get(*idx) {
                    *e = Expr::Identifier(sqlparser::ast::Ident::new(wc.synth_col.clone()));
                    *idx += 1;
                }
            } else {
                for a in fn_args_mut(f) {
                    if let FunctionArg::Unnamed(FunctionArgExpr::Expr(inner)) = a {
                        rewrite_window_calls(inner, calls, idx);
                    }
                }
            }
        }
        Expr::BinaryOp { left, right, .. } => {
            rewrite_window_calls(left, calls, idx);
            rewrite_window_calls(right, calls, idx);
        }
        Expr::UnaryOp { expr, .. } => rewrite_window_calls(expr, calls, idx),
        Expr::Nested(i) => rewrite_window_calls(i, calls, idx),
        Expr::Cast { expr, .. } => rewrite_window_calls(expr, calls, idx),
        Expr::Case {
            conditions,
            else_result,
            ..
        } => {
            for cw in conditions.iter_mut() {
                rewrite_window_calls(&mut cw.condition, calls, idx);
                rewrite_window_calls(&mut cw.result, calls, idx);
            }
            if let Some(el) = else_result {
                rewrite_window_calls(el, calls, idx);
            }
        }
        _ => {}
    }
}

pub fn projection_aggregates(p: &[SelectItem]) -> Option<()> {
    p.iter()
        .any(|item| {
            let e = match item {
                SelectItem::UnnamedExpr(e) => e,
                SelectItem::ExprWithAlias { expr, .. } => expr,
                _ => return false,
            };
            has_agg_expr(e)
        })
        .then_some(())
}

pub fn has_agg_expr(e: &Expr) -> bool {
    match e {
        Expr::Function(f) => {
            if f.over.is_some() {
                return false;
            }
            let n = f.name.to_string().to_ascii_lowercase();
            if matches!(n.as_str(), "count" | "sum" | "avg" | "min" | "max") {
                return true;
            }
            fn_args(f).iter().any(|a| match a {
                FunctionArg::Unnamed(FunctionArgExpr::Expr(e)) => has_agg_expr(e),
                _ => false,
            })
        }
        Expr::BinaryOp { left, right, .. } => has_agg_expr(left) || has_agg_expr(right),
        Expr::Nested(i) => has_agg_expr(i),
        Expr::Cast { expr, .. } => has_agg_expr(expr),
        _ => false,
    }
}

pub fn agg_call_from_fn(display: &str, f: &Function) -> Result<AggCall> {
    let n = f.name.to_string().to_ascii_lowercase();
    if !matches!(n.as_str(), "count" | "sum" | "avg" | "min" | "max") {
        return Err(SqlError::internal(format!("plan agg fn: {display}")));
    }
    let (arg, is_star) = match fn_args(f).first() {
        Some(FunctionArg::Unnamed(FunctionArgExpr::Expr(e))) => (Some(e.clone()), false),
        Some(FunctionArg::Unnamed(FunctionArgExpr::Wildcard)) => (None, true),
        _ => (None, false),
    };
    Ok(AggCall {
        func: n,
        arg,
        distinct: fn_distinct(f),
        is_star,
        display: display.to_string(),
    })
}

pub fn agg_call_from_display(display: &str) -> Result<AggCall> {
    let e = crate::plan::parse_expr_text_pub(display)
        .ok_or_else(|| SqlError::internal(format!("plan agg parse: {display}")))?;
    match e {
        Expr::Function(f) => agg_call_from_fn(display, &f),
        other => Err(SqlError::internal(format!(
            "plan agg not a function: {other}"
        ))),
    }
}
