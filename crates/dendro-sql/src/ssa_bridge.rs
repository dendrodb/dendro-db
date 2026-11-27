//! Structural bridge between the v1 [`Plan`] IR and the v2 `dendro-ir` SSA.
//!
//! Scope (P1b structure + P1c-2 expression SSA).  Every [`Plan`] variant lowers
//! to a `std.*` operation and can be rebuilt into an equal `Plan`:
//!
//! - relation values use `!plan` (`Type::Other("plan")`);
//! - core expressions are **typed SSA** values: `std.column`, `std.literal`,
//!   `std.binary`, `std.unary`, `std.cast`, `std.function`, `std.case`,
//!   `std.is_null`, `std.in_list`, `std.between`, `std.like`, `std.nested`.
//!   Predicates yield `!bool`; other scalar expressions yield
//!   `Type::Other("expr")`.
//!
//! Positions that are typed in this pass (P1c-2 core + P1c-3 aggregate/window):
//!
//! - `Plan::Filter.pred`, `Plan::Join.on`, `Plan::SemiJoin.key`
//! - `Plan::Project.exprs`, `Plan::Sort.keys`
//! - `Plan::Aggregate.keys`, every `AggCall.arg`
//! - `Plan::Window` call `arg`, `partition_by`, `order_by`
//!
//! Unsupported `sqlparser::ast::Expr` variants in those positions are an
//! explicit [`Unsupported`](plan_to_ssa) error; lowering never falls back to the
//! opaque `std.expr` op.  `std.expr` remains *readable* by [`ssa_to_plan`] so
//! modules produced by P1b stay decodable.
//!
//! Aggregate/window operands hold the expressions; attributes only encode
//! grouping metadata and expression indexes (`expr_layout = "ssa"` marks this
//! layout).  Attribute-encoded P1b/P1c-2 aggregate/window modules stay readable.
//!
//! Text reconstruction for the legacy opaque form is fail-closed: an expression
//! that cannot be parsed back from `SELECT <text>` with a stable display form is
//! reported as an explicit error, never silently approximated.

use std::collections::{BTreeMap, BTreeSet};

use dendro_ir::{Attr, BlockId, Module, Operation, Type, ValueDef, ValueId};
use sqlparser::ast::helpers::attached_token::AttachedToken;
use sqlparser::ast::{
    BinaryOperator, CaseWhen, CastKind, DataType, DuplicateTreatment, Expr, Function, FunctionArg,
    FunctionArgExpr, FunctionArgumentList, FunctionArguments, Ident, ObjectName, ObjectNamePart,
    SelectItem, SetExpr, Statement, UnaryOperator, Value, ValueWithSpan,
};
use sqlparser::tokenizer::{Span, Token};

use crate::agg::AggCall;
use crate::dialect::SqlDialect;
use crate::plan::{Plan, ScanVersion, WindowCall};

const PLAN_TYPE: &str = "plan";
const EXPR_TYPE: &str = "expr";
/// Marker attribute for typed expression operands on `std.aggregate`/`std.window`.
/// Its absence means a P1b/P1c-2 module whose expressions live in attributes.
const SSA_EXPR_LAYOUT: &str = "ssa";

type Attrs = BTreeMap<String, Attr>;

fn plan_type() -> Type {
    Type::Other(PLAN_TYPE.to_string())
}

fn expr_type(predicate: bool) -> Type {
    if predicate {
        Type::Bool
    } else {
        Type::Other(EXPR_TYPE.to_string())
    }
}

/// Lower a plan tree to a single-function SSA module.
///
/// The returned [`ValueId`] is the plan root.  Lowering is **strict**: an
/// expression variant without typed SSA support in a core position returns an
/// explicit `Unsupported` error instead of a lossy `std.expr` fallback.
///
/// Losslessness is also checked on the reverse direction ([`ssa_to_plan`]).
pub fn plan_to_ssa(plan: &Plan) -> Result<(Module, ValueId), String> {
    let mut module = Module::new();
    let (_func, entry) = module.add_function("plan", Vec::new(), plan_type());
    let root = lower_plan(&mut module, entry, plan)?;
    module.add_op(
        entry,
        "std.return",
        vec![root],
        Vec::new(),
        Attrs::new(),
        Vec::new(),
    );
    Ok((module, root))
}

/// Decode one typed scalar expression value back to the legacy AST.
///
/// This is the single-value counterpart of [`ssa_to_plan`], used by the SSA
/// rewrite passes when they must report the same `(key, conjuncts)` contract as
/// the legacy `Plan` chains.  `predicate` enforces the `!bool` type when set.
pub fn expr_from_ssa(module: &Module, value: ValueId, predicate: bool) -> Result<Expr, String> {
    decode_expr_operand(module, value, predicate)
}

/// Rebuild a plan tree from the value `root` in `module`.
///
/// This is intentionally strict: unknown ops/attributes, malformed typed
/// attributes, cyclic value graphs, and expression texts that do not parse back
/// losslessly all return `Err(String)`.  Legacy P1b `std.expr` operands and
/// attribute-encoded project/sort expressions are still accepted.
pub fn ssa_to_plan(module: &Module, root: ValueId) -> Result<Plan, String> {
    let ty = &module
        .values
        .get(root.0 as usize)
        .ok_or_else(|| format!("root value %{} is out of range", root.0))?
        .ty;
    if ty != &plan_type() {
        return Err(format!(
            "unsupported root type {ty:?}: expected !{PLAN_TYPE}"
        ));
    }
    let mut visiting = BTreeSet::new();
    decode_plan(module, root, &mut visiting)
}

// ---------------------------------------------------------------------------
// Lowering: Plan -> SSA
// ---------------------------------------------------------------------------

fn add_plan_op(
    module: &mut Module,
    block: BlockId,
    name: &str,
    operands: Vec<ValueId>,
    attrs: Attrs,
) -> ValueId {
    let (_op, mut results) =
        module.add_op(block, name, operands, vec![plan_type()], attrs, Vec::new());
    results.remove(0)
}

fn add_expr_op(
    module: &mut Module,
    block: BlockId,
    name: &str,
    operands: Vec<ValueId>,
    attrs: Attrs,
    ty: Type,
) -> ValueId {
    let (_op, mut results) = module.add_op(block, name, operands, vec![ty], attrs, Vec::new());
    results.remove(0)
}

fn unsupported_expr(expr: &Expr) -> String {
    format!("unsupported expression `{expr}`: no typed SSA lowering in P1c-2")
}

fn lower_plan(module: &mut Module, block: BlockId, plan: &Plan) -> Result<ValueId, String> {
    match plan {
        Plan::Values => Ok(add_plan_op(
            module,
            block,
            "std.values",
            Vec::new(),
            Attrs::new(),
        )),
        Plan::Scan {
            table,
            alias,
            version,
        } => {
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "table", table);
            if let Some(alias) = alias {
                put_str(&mut attrs, "alias", alias);
            }
            if let Some(version) = version {
                match version {
                    ScanVersion::AsOfTime(ms) => {
                        put_str(&mut attrs, "version_kind", "time");
                        put_str(&mut attrs, "version_value", ms.to_string());
                    }
                    ScanVersion::AsOfHash(hash) => {
                        put_str(&mut attrs, "version_kind", "hash");
                        put_str(&mut attrs, "version_value", hash);
                    }
                }
            }
            Ok(add_plan_op(module, block, "std.scan", Vec::new(), attrs))
        }
        Plan::Filter { pred, input } => {
            let input = lower_plan(module, block, input)?;
            let pred = lower_expr(module, block, pred, true)?;
            Ok(add_plan_op(
                module,
                block,
                "std.filter",
                vec![input, pred],
                Attrs::new(),
            ))
        }
        Plan::Join {
            kind,
            on,
            left,
            right,
        } => {
            let left = lower_plan(module, block, left)?;
            let right = lower_plan(module, block, right)?;
            let on = lower_expr(module, block, on, true)?;
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "kind", *kind);
            Ok(add_plan_op(
                module,
                block,
                "std.join",
                vec![left, right, on],
                attrs,
            ))
        }
        Plan::SemiJoin {
            key,
            negated,
            sub,
            input,
        } => {
            let input = lower_plan(module, block, input)?;
            let sub = lower_plan(module, block, sub)?;
            let key = lower_expr(module, block, key, false)?;
            let mut attrs = Attrs::new();
            put_bool(&mut attrs, "negated", *negated);
            Ok(add_plan_op(
                module,
                block,
                "std.semi_join",
                vec![input, sub, key],
                attrs,
            ))
        }
        Plan::Aggregate { keys, aggs, input } => {
            let input = lower_plan(module, block, input)?;
            // Operand order: input, group keys, then one argument per aggregate
            // that has one.  Attributes record the group boundary and argument
            // indexes; no expression text is stored.
            let arg_count = aggs.iter().filter(|agg| agg.arg.is_some()).count();
            let mut operands = Vec::with_capacity(1 + keys.len() + arg_count);
            operands.push(input);
            for key in keys {
                operands.push(lower_expr(module, block, key, false)?);
            }
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "expr_layout", SSA_EXPR_LAYOUT);
            put_len(&mut attrs, "keys_len", keys.len());
            put_len(&mut attrs, "aggs_len", aggs.len());
            for (index, agg) in aggs.iter().enumerate() {
                let prefix = format!("aggs.{index}");
                put_str(&mut attrs, &format!("{prefix}.func"), &agg.func);
                if let Some(arg) = &agg.arg {
                    // Index into the variadic expression list (`operands[1..]`).
                    let arg_index = operands.len() - 1;
                    operands.push(lower_expr(module, block, arg, false)?);
                    attrs.insert(format!("{prefix}.arg_index"), Attr::Int(arg_index as i64));
                }
                put_bool(&mut attrs, &format!("{prefix}.distinct"), agg.distinct);
                put_bool(&mut attrs, &format!("{prefix}.is_star"), agg.is_star);
                put_str(&mut attrs, &format!("{prefix}.display"), &agg.display);
            }
            Ok(add_plan_op(module, block, "std.aggregate", operands, attrs))
        }
        Plan::Distinct { input } => {
            let input = lower_plan(module, block, input)?;
            Ok(add_plan_op(
                module,
                block,
                "std.distinct",
                vec![input],
                Attrs::new(),
            ))
        }
        Plan::Window { calls, input } => {
            let input = lower_plan(module, block, input)?;
            // Operand order per call: optional argument, PARTITION BY
            // expressions, then ORDER BY expressions.  Attributes record the
            // per-call counts, argument indexes and ascending flags.
            let mut operands = vec![input];
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "expr_layout", SSA_EXPR_LAYOUT);
            put_len(&mut attrs, "calls_len", calls.len());
            for (index, call) in calls.iter().enumerate() {
                let prefix = format!("calls.{index}");
                put_str(&mut attrs, &format!("{prefix}.func"), &call.func);
                if let Some(arg) = &call.arg {
                    // Index into the variadic expression list (`operands[1..]`).
                    let arg_index = operands.len() - 1;
                    operands.push(lower_expr(module, block, arg, false)?);
                    attrs.insert(format!("{prefix}.arg_index"), Attr::Int(arg_index as i64));
                }
                put_len(
                    &mut attrs,
                    &format!("{prefix}.partition_len"),
                    call.partition_by.len(),
                );
                for expr in &call.partition_by {
                    operands.push(lower_expr(module, block, expr, false)?);
                }
                put_len(
                    &mut attrs,
                    &format!("{prefix}.order_len"),
                    call.order_by.len(),
                );
                for (j, (expr, asc)) in call.order_by.iter().enumerate() {
                    operands.push(lower_expr(module, block, expr, false)?);
                    put_bool(&mut attrs, &format!("{prefix}.order.{j}.asc"), *asc);
                }
                put_str(&mut attrs, &format!("{prefix}.synth_col"), &call.synth_col);
                put_str(&mut attrs, &format!("{prefix}.display"), &call.display);
            }
            Ok(add_plan_op(module, block, "std.window", operands, attrs))
        }
        Plan::Cte {
            name,
            names,
            plan,
            body,
        } => {
            let plan = lower_plan(module, block, plan)?;
            let body = lower_plan(module, block, body)?;
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "name", name);
            put_opt_strings(&mut attrs, "names", names.as_deref());
            Ok(add_plan_op(
                module,
                block,
                "std.cte",
                vec![plan, body],
                attrs,
            ))
        }
        Plan::SubqueryScan { key, plan } => {
            let plan = lower_plan(module, block, plan)?;
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "key", key);
            Ok(add_plan_op(
                module,
                block,
                "std.subquery_scan",
                vec![plan],
                attrs,
            ))
        }
        Plan::IterativeScan {
            name,
            distinct,
            names,
            base,
            recursive,
        } => {
            let base = lower_plan(module, block, base)?;
            let recursive = lower_plan(module, block, recursive)?;
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "name", name);
            put_bool(&mut attrs, "distinct", *distinct);
            put_opt_strings(&mut attrs, "names", names.as_deref());
            Ok(add_plan_op(
                module,
                block,
                "std.iterative_scan",
                vec![base, recursive],
                attrs,
            ))
        }
        Plan::Project {
            exprs,
            names,
            wildcard,
            prefixes,
            input,
        } => {
            let input = lower_plan(module, block, input)?;
            let mut operands = Vec::with_capacity(exprs.len() + 1);
            operands.push(input);
            for expr in exprs {
                operands.push(lower_expr(module, block, expr, false)?);
            }
            let mut attrs = Attrs::new();
            put_strings(&mut attrs, "names", names);
            put_bool(&mut attrs, "wildcard", *wildcard);
            put_strings(&mut attrs, "prefixes", prefixes);
            Ok(add_plan_op(module, block, "std.project", operands, attrs))
        }
        Plan::Sort { keys, input } => {
            let input = lower_plan(module, block, input)?;
            let mut operands = Vec::with_capacity(keys.len() + 1);
            operands.push(input);
            for (expr, _) in keys {
                operands.push(lower_expr(module, block, expr, false)?);
            }
            let mut attrs = Attrs::new();
            for (index, (_, asc)) in keys.iter().enumerate() {
                put_bool(&mut attrs, &format!("sort_keys.{index}.asc"), *asc);
            }
            Ok(add_plan_op(module, block, "std.sort", operands, attrs))
        }
        Plan::Limit {
            limit,
            offset,
            input,
        } => {
            let input = lower_plan(module, block, input)?;
            let mut attrs = Attrs::new();
            if let Some(limit) = limit {
                attrs.insert("limit".to_string(), Attr::Int(*limit as i64));
            }
            attrs.insert("offset".to_string(), Attr::Int(*offset as i64));
            Ok(add_plan_op(module, block, "std.limit", vec![input], attrs))
        }
        Plan::SetOp {
            op,
            all,
            left,
            right,
        } => {
            let left = lower_plan(module, block, left)?;
            let right = lower_plan(module, block, right)?;
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "op", *op);
            put_bool(&mut attrs, "all", *all);
            Ok(add_plan_op(
                module,
                block,
                "std.setop",
                vec![left, right],
                attrs,
            ))
        }
    }
}

// ---------------------------------------------------------------------------
// Expression lowering: sqlparser::ast::Expr -> typed SSA
// ---------------------------------------------------------------------------

fn lower_expr(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    predicate: bool,
) -> Result<ValueId, String> {
    match expr {
        Expr::Identifier(ident) => {
            lower_column(module, block, std::slice::from_ref(ident), predicate)
        }
        Expr::CompoundIdentifier(idents) => lower_column(module, block, idents, predicate),
        Expr::Value(value) => lower_literal(module, block, value, predicate, expr),
        Expr::Nested(inner) => {
            let inner = lower_expr(module, block, inner, predicate)?;
            let ty = module.value_type(inner).clone();
            Ok(add_expr_op(
                module,
                block,
                "std.nested",
                vec![inner],
                Attrs::new(),
                ty,
            ))
        }
        Expr::BinaryOp { left, op, right } => {
            lower_binary(module, block, left, op, right, predicate, expr)
        }
        Expr::UnaryOp { op, expr: inner } => lower_unary(module, block, op, inner, predicate, expr),
        Expr::Cast {
            kind,
            expr: inner,
            data_type,
            array,
            format,
        } => lower_cast(
            module,
            block,
            kind,
            inner,
            data_type,
            *array,
            format.is_some(),
            predicate,
            expr,
        ),
        Expr::Function(function) => lower_function(module, block, function, predicate, expr),
        Expr::Case {
            operand,
            conditions,
            else_result,
            ..
        } => lower_case(
            module,
            block,
            operand.as_deref(),
            conditions,
            else_result.as_deref(),
            predicate,
        ),
        Expr::IsNull(inner) => lower_is_null(module, block, inner, false),
        Expr::IsNotNull(inner) => lower_is_null(module, block, inner, true),
        Expr::InList {
            expr: inner,
            list,
            negated,
        } => lower_in_list(module, block, inner, list, *negated),
        Expr::Between {
            expr: inner,
            negated,
            low,
            high,
        } => lower_between(module, block, inner, low, high, *negated),
        Expr::Like {
            negated,
            any,
            expr: inner,
            pattern,
            escape_char,
        } => lower_like(
            module,
            block,
            inner,
            pattern,
            escape_char,
            *negated,
            *any,
            expr,
        ),
        _ => Err(unsupported_expr(expr)),
    }
}

fn lower_column(
    module: &mut Module,
    block: BlockId,
    idents: &[Ident],
    predicate: bool,
) -> Result<ValueId, String> {
    let mut attrs = Attrs::new();
    put_ident_parts(&mut attrs, "part", idents);
    Ok(add_expr_op(
        module,
        block,
        "std.column",
        Vec::new(),
        attrs,
        expr_type(predicate),
    ))
}

fn lower_literal(
    module: &mut Module,
    block: BlockId,
    value: &ValueWithSpan,
    predicate: bool,
    original: &Expr,
) -> Result<ValueId, String> {
    let mut attrs = Attrs::new();
    match &value.value {
        Value::Number(text, long) => {
            put_str(&mut attrs, "kind", "number");
            put_str(&mut attrs, "value", text);
            put_bool(&mut attrs, "long", *long);
        }
        Value::SingleQuotedString(text) => {
            put_str(&mut attrs, "kind", "string");
            put_str(&mut attrs, "value", text);
        }
        Value::Boolean(value) => {
            put_str(&mut attrs, "kind", "bool");
            put_str(&mut attrs, "value", value.to_string());
        }
        Value::Null => {
            put_str(&mut attrs, "kind", "null");
        }
        Value::Placeholder(name) => {
            put_str(&mut attrs, "kind", "placeholder");
            put_str(&mut attrs, "value", name);
        }
        _ => return Err(unsupported_expr(original)),
    }
    Ok(add_expr_op(
        module,
        block,
        "std.literal",
        Vec::new(),
        attrs,
        expr_type(predicate),
    ))
}

fn lower_binary(
    module: &mut Module,
    block: BlockId,
    left: &Expr,
    op: &BinaryOperator,
    right: &Expr,
    predicate: bool,
    original: &Expr,
) -> Result<ValueId, String> {
    let op_text = binary_op_text(op).ok_or_else(|| unsupported_expr(original))?;
    let left = lower_expr(module, block, left, false)?;
    let right = lower_expr(module, block, right, false)?;
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "op", op_text);
    let ty = expr_type(predicate || is_predicate_binary(op));
    Ok(add_expr_op(
        module,
        block,
        "std.binary",
        vec![left, right],
        attrs,
        ty,
    ))
}

fn lower_unary(
    module: &mut Module,
    block: BlockId,
    op: &UnaryOperator,
    inner: &Expr,
    predicate: bool,
    original: &Expr,
) -> Result<ValueId, String> {
    let op_text = unary_op_text(op).ok_or_else(|| unsupported_expr(original))?;
    let inner = lower_expr(module, block, inner, false)?;
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "op", op_text);
    let ty = expr_type(predicate || matches!(op, UnaryOperator::Not));
    Ok(add_expr_op(
        module,
        block,
        "std.unary",
        vec![inner],
        attrs,
        ty,
    ))
}

#[allow(clippy::too_many_arguments)]
fn lower_cast(
    module: &mut Module,
    block: BlockId,
    kind: &CastKind,
    inner: &Expr,
    data_type: &DataType,
    array: bool,
    has_format: bool,
    predicate: bool,
    original: &Expr,
) -> Result<ValueId, String> {
    if array || has_format {
        return Err(unsupported_expr(original));
    }
    let kind_text = cast_kind_text(kind).ok_or_else(|| unsupported_expr(original))?;
    let inner = lower_expr(module, block, inner, false)?;
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "kind", kind_text);
    put_str(&mut attrs, "data_type", data_type.to_string());
    Ok(add_expr_op(
        module,
        block,
        "std.cast",
        vec![inner],
        attrs,
        expr_type(predicate),
    ))
}

fn lower_function(
    module: &mut Module,
    block: BlockId,
    function: &Function,
    predicate: bool,
    original: &Expr,
) -> Result<ValueId, String> {
    if function.uses_odbc_syntax
        || function.filter.is_some()
        || function.null_treatment.is_some()
        || function.over.is_some()
        || !function.within_group.is_empty()
        || !matches!(&function.parameters, FunctionArguments::None)
    {
        return Err(unsupported_expr(original));
    }
    let name =
        ident_parts_of_object_name(&function.name).ok_or_else(|| unsupported_expr(original))?;
    let mut duplicate_treatment = None;
    let (args_style, args) = match &function.args {
        FunctionArguments::None => ("none", &[][..]),
        FunctionArguments::List(list) => {
            if !list.clauses.is_empty() {
                return Err(unsupported_expr(original));
            }
            // P3c: `DISTINCT` aggregate arguments (`count(DISTINCT x)`) are
            // preserved as an attribute; `ALL` stays unencoded (same shape as
            // no quantifier).
            duplicate_treatment = match &list.duplicate_treatment {
                None => None,
                Some(DuplicateTreatment::Distinct) => Some("distinct"),
                Some(_) => return Err(unsupported_expr(original)),
            };
            ("list", list.args.as_slice())
        }
        FunctionArguments::Subquery(_) => return Err(unsupported_expr(original)),
    };

    let mut attrs = Attrs::new();
    put_ident_parts(&mut attrs, "name", &name);
    put_str(&mut attrs, "args_style", args_style);
    if let Some(treatment) = duplicate_treatment {
        put_str(&mut attrs, "duplicate_treatment", treatment);
    }
    put_len(&mut attrs, "args_len", args.len());
    let mut operands = Vec::with_capacity(args.len());
    for (index, arg) in args.iter().enumerate() {
        match arg {
            FunctionArg::Unnamed(FunctionArgExpr::Expr(expr)) => {
                put_str(&mut attrs, &format!("args.{index}.kind"), "expr");
                operands.push(lower_expr(module, block, expr, false)?);
            }
            FunctionArg::Unnamed(FunctionArgExpr::Wildcard) => {
                put_str(&mut attrs, &format!("args.{index}.kind"), "wildcard");
            }
            _ => return Err(unsupported_expr(original)),
        }
    }
    Ok(add_expr_op(
        module,
        block,
        "std.function",
        operands,
        attrs,
        expr_type(predicate),
    ))
}

fn lower_case(
    module: &mut Module,
    block: BlockId,
    operand: Option<&Expr>,
    conditions: &[CaseWhen],
    else_result: Option<&Expr>,
    predicate: bool,
) -> Result<ValueId, String> {
    let mut attrs = Attrs::new();
    put_bool(&mut attrs, "operand", operand.is_some());
    put_len(&mut attrs, "when_count", conditions.len());
    put_bool(&mut attrs, "has_else", else_result.is_some());
    let mut operands = Vec::with_capacity(1 + conditions.len() * 2 + 1);
    if let Some(operand) = operand {
        operands.push(lower_expr(module, block, operand, false)?);
    }
    for condition in conditions {
        operands.push(lower_expr(module, block, &condition.condition, false)?);
        operands.push(lower_expr(module, block, &condition.result, false)?);
    }
    if let Some(else_result) = else_result {
        operands.push(lower_expr(module, block, else_result, false)?);
    }
    Ok(add_expr_op(
        module,
        block,
        "std.case",
        operands,
        attrs,
        expr_type(predicate),
    ))
}

fn lower_is_null(
    module: &mut Module,
    block: BlockId,
    inner: &Expr,
    negated: bool,
) -> Result<ValueId, String> {
    let inner = lower_expr(module, block, inner, false)?;
    let mut attrs = Attrs::new();
    put_bool(&mut attrs, "negated", negated);
    Ok(add_expr_op(
        module,
        block,
        "std.is_null",
        vec![inner],
        attrs,
        Type::Bool,
    ))
}

fn lower_in_list(
    module: &mut Module,
    block: BlockId,
    inner: &Expr,
    list: &[Expr],
    negated: bool,
) -> Result<ValueId, String> {
    let mut operands = Vec::with_capacity(list.len() + 1);
    operands.push(lower_expr(module, block, inner, false)?);
    for item in list {
        operands.push(lower_expr(module, block, item, false)?);
    }
    let mut attrs = Attrs::new();
    put_bool(&mut attrs, "negated", negated);
    Ok(add_expr_op(
        module,
        block,
        "std.in_list",
        operands,
        attrs,
        Type::Bool,
    ))
}

fn lower_between(
    module: &mut Module,
    block: BlockId,
    inner: &Expr,
    low: &Expr,
    high: &Expr,
    negated: bool,
) -> Result<ValueId, String> {
    let inner = lower_expr(module, block, inner, false)?;
    let low = lower_expr(module, block, low, false)?;
    let high = lower_expr(module, block, high, false)?;
    let mut attrs = Attrs::new();
    put_bool(&mut attrs, "negated", negated);
    Ok(add_expr_op(
        module,
        block,
        "std.between",
        vec![inner, low, high],
        attrs,
        Type::Bool,
    ))
}

#[allow(clippy::too_many_arguments)]
fn lower_like(
    module: &mut Module,
    block: BlockId,
    inner: &Expr,
    pattern: &Expr,
    escape_char: &Option<ValueWithSpan>,
    negated: bool,
    any: bool,
    original: &Expr,
) -> Result<ValueId, String> {
    let inner = lower_expr(module, block, inner, false)?;
    let pattern = lower_expr(module, block, pattern, false)?;
    let mut attrs = Attrs::new();
    put_bool(&mut attrs, "negated", negated);
    put_bool(&mut attrs, "any", any);
    if let Some(escape) = escape_char {
        match &escape.value {
            Value::SingleQuotedString(text) => put_str(&mut attrs, "escape", text),
            _ => return Err(unsupported_expr(original)),
        }
    }
    Ok(add_expr_op(
        module,
        block,
        "std.like",
        vec![inner, pattern],
        attrs,
        Type::Bool,
    ))
}

/// Binary operators with typed SSA support; the key is the SQL operator text.
fn binary_op_text(op: &BinaryOperator) -> Option<&'static str> {
    match op {
        BinaryOperator::Plus => Some("+"),
        BinaryOperator::Minus => Some("-"),
        BinaryOperator::Multiply => Some("*"),
        BinaryOperator::Divide => Some("/"),
        BinaryOperator::Modulo => Some("%"),
        BinaryOperator::StringConcat => Some("||"),
        BinaryOperator::Gt => Some(">"),
        BinaryOperator::GtEq => Some(">="),
        BinaryOperator::Lt => Some("<"),
        BinaryOperator::LtEq => Some("<="),
        BinaryOperator::Eq => Some("="),
        BinaryOperator::NotEq => Some("<>"),
        BinaryOperator::And => Some("AND"),
        BinaryOperator::Or => Some("OR"),
        _ => None,
    }
}

fn binary_op_from_text(text: &str) -> Option<BinaryOperator> {
    match text {
        "+" => Some(BinaryOperator::Plus),
        "-" => Some(BinaryOperator::Minus),
        "*" => Some(BinaryOperator::Multiply),
        "/" => Some(BinaryOperator::Divide),
        "%" => Some(BinaryOperator::Modulo),
        "||" => Some(BinaryOperator::StringConcat),
        ">" => Some(BinaryOperator::Gt),
        ">=" => Some(BinaryOperator::GtEq),
        "<" => Some(BinaryOperator::Lt),
        "<=" => Some(BinaryOperator::LtEq),
        "=" => Some(BinaryOperator::Eq),
        "<>" => Some(BinaryOperator::NotEq),
        "AND" => Some(BinaryOperator::And),
        "OR" => Some(BinaryOperator::Or),
        _ => None,
    }
}

fn is_predicate_binary(op: &BinaryOperator) -> bool {
    matches!(
        op,
        BinaryOperator::And
            | BinaryOperator::Or
            | BinaryOperator::Eq
            | BinaryOperator::NotEq
            | BinaryOperator::Gt
            | BinaryOperator::GtEq
            | BinaryOperator::Lt
            | BinaryOperator::LtEq
    )
}

fn unary_op_text(op: &UnaryOperator) -> Option<&'static str> {
    match op {
        UnaryOperator::Not => Some("NOT"),
        UnaryOperator::Plus => Some("+"),
        UnaryOperator::Minus => Some("-"),
        _ => None,
    }
}

fn unary_op_from_text(text: &str) -> Option<UnaryOperator> {
    match text {
        "NOT" => Some(UnaryOperator::Not),
        "+" => Some(UnaryOperator::Plus),
        "-" => Some(UnaryOperator::Minus),
        _ => None,
    }
}

fn cast_kind_text(kind: &CastKind) -> Option<&'static str> {
    match kind {
        CastKind::Cast => Some("cast"),
        CastKind::TryCast => Some("try_cast"),
        CastKind::SafeCast => Some("safe_cast"),
        CastKind::DoubleColon => Some("double_colon"),
    }
}

fn cast_kind_from_text(text: &str) -> Option<CastKind> {
    match text {
        "cast" => Some(CastKind::Cast),
        "try_cast" => Some(CastKind::TryCast),
        "safe_cast" => Some(CastKind::SafeCast),
        "double_colon" => Some(CastKind::DoubleColon),
        _ => None,
    }
}

fn ident_parts_of_object_name(name: &ObjectName) -> Option<Vec<Ident>> {
    let mut parts = Vec::with_capacity(name.0.len());
    for part in &name.0 {
        match part {
            ObjectNamePart::Identifier(ident) => parts.push(ident.clone()),
            ObjectNamePart::Function(_) => return None,
        }
    }
    Some(parts)
}

// ---------------------------------------------------------------------------
// Attribute helpers (lowering side)
// ---------------------------------------------------------------------------

fn put_ident_parts(attrs: &mut Attrs, prefix: &str, idents: &[Ident]) {
    put_len(attrs, &format!("{prefix}_len"), idents.len());
    for (index, ident) in idents.iter().enumerate() {
        put_str(attrs, &format!("{prefix}.{index}.value"), &ident.value);
        if let Some(quote) = ident.quote_style {
            put_str(attrs, &format!("{prefix}.{index}.quote"), quote.to_string());
        }
    }
}

fn put_strings(attrs: &mut Attrs, prefix: &str, values: &[String]) {
    put_len(attrs, &format!("{prefix}_len"), values.len());
    for (index, value) in values.iter().enumerate() {
        put_str(attrs, &format!("{prefix}.{index}"), value);
    }
}

fn put_opt_strings(attrs: &mut Attrs, prefix: &str, values: Option<&[String]>) {
    if let Some(values) = values {
        put_strings(attrs, prefix, values);
    }
}

fn put_len(attrs: &mut Attrs, key: &str, len: usize) {
    attrs.insert(key.to_string(), Attr::Int(len as i64));
}

fn put_str(attrs: &mut Attrs, key: &str, value: impl AsRef<str>) {
    attrs.insert(key.to_string(), Attr::Str(value.as_ref().to_string()));
}

fn put_bool(attrs: &mut Attrs, key: &str, value: bool) {
    attrs.insert(key.to_string(), Attr::Bool(value));
}

// ---------------------------------------------------------------------------
// Decoding: SSA -> Plan
// ---------------------------------------------------------------------------

fn decode_plan(
    module: &Module,
    value: ValueId,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<Plan, String> {
    if !visiting.insert(value) {
        return Err(format!("unsupported cyclic SSA value %{}", value.0));
    }
    let result = decode_plan_inner(module, value, visiting);
    visiting.remove(&value);
    result
}

fn decode_plan_inner(
    module: &Module,
    value: ValueId,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<Plan, String> {
    let (op, _result_index) = defining_op(module, value)?;
    match op.name.as_str() {
        "std.values" => {
            expect_operands(op, 0)?;
            Ok(Plan::Values)
        }
        "std.scan" => {
            expect_operands(op, 0)?;
            let table = get_str(op, "table")?.to_string();
            let alias = get_opt_str(op, "alias")?.map(str::to_string);
            let version = match get_opt_str(op, "version_kind")? {
                None => None,
                Some("time") => {
                    let raw = get_str(op, "version_value")?;
                    let ms = raw
                        .parse::<i64>()
                        .map_err(|_| format!("unsupported scan version timestamp `{raw}`"))?;
                    Some(ScanVersion::AsOfTime(ms))
                }
                Some("hash") => Some(ScanVersion::AsOfHash(
                    get_str(op, "version_value")?.to_string(),
                )),
                Some(other) => return Err(format!("unsupported scan version kind `{other}`")),
            };
            Ok(Plan::Scan {
                table,
                alias,
                version,
            })
        }
        "std.filter" => {
            expect_operands(op, 2)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let pred = decode_expr_operand(module, op.operands[1], true)?;
            Ok(Plan::Filter { pred, input })
        }
        "std.join" => {
            expect_operands(op, 3)?;
            let kind = match get_str(op, "kind")? {
                "inner" => "inner",
                "left" => "left",
                other => return Err(format!("unsupported join kind `{other}`")),
            };
            let left = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let right = Box::new(decode_plan(module, op.operands[1], visiting)?);
            let on = decode_expr_operand(module, op.operands[2], true)?;
            Ok(Plan::Join {
                kind,
                on,
                left,
                right,
            })
        }
        "std.semi_join" => {
            expect_operands(op, 3)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let sub = Box::new(decode_plan(module, op.operands[1], visiting)?);
            let key = decode_expr_operand(module, op.operands[2], false)?;
            let negated = get_bool(op, "negated")?;
            Ok(Plan::SemiJoin {
                key,
                negated,
                sub,
                input,
            })
        }
        "std.aggregate" => {
            if op.operands.is_empty() {
                return Err("unsupported `std.aggregate`: missing input operand".to_string());
            }
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            if has_ssa_expr_layout(op)? {
                let (keys, aggs) = decode_typed_aggregate(module, op)?;
                Ok(Plan::Aggregate { keys, aggs, input })
            } else {
                // P1b/P1c-2 modules stored keys and aggregate arguments as text.
                expect_operands(op, 1)?;
                let keys = decode_exprs(op, "keys")?;
                let aggs = decode_aggs(op)?;
                Ok(Plan::Aggregate { keys, aggs, input })
            }
        }
        "std.distinct" => {
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            Ok(Plan::Distinct { input })
        }
        "std.window" => {
            if op.operands.is_empty() {
                return Err("unsupported `std.window`: missing input operand".to_string());
            }
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            if has_ssa_expr_layout(op)? {
                let calls = decode_typed_window(module, op)?;
                Ok(Plan::Window { calls, input })
            } else {
                // P1b/P1c-2 modules stored window expressions as text.
                expect_operands(op, 1)?;
                let calls = decode_calls(op)?;
                Ok(Plan::Window { calls, input })
            }
        }
        "std.cte" => {
            expect_operands(op, 2)?;
            let plan = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let body = Box::new(decode_plan(module, op.operands[1], visiting)?);
            let name = get_str(op, "name")?.to_string();
            let names = get_opt_strings(op, "names")?;
            Ok(Plan::Cte {
                name,
                names,
                plan,
                body,
            })
        }
        "std.subquery_scan" => {
            expect_operands(op, 1)?;
            let plan = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let key = get_str(op, "key")?.to_string();
            Ok(Plan::SubqueryScan { key, plan })
        }
        "std.iterative_scan" => {
            expect_operands(op, 2)?;
            let base = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let recursive = Box::new(decode_plan(module, op.operands[1], visiting)?);
            let name = get_str(op, "name")?.to_string();
            let distinct = get_bool(op, "distinct")?;
            let names = get_opt_strings(op, "names")?;
            Ok(Plan::IterativeScan {
                name,
                distinct,
                names,
                base,
                recursive,
            })
        }
        "std.project" => {
            if op.operands.is_empty() {
                return Err("unsupported `std.project`: missing input operand".to_string());
            }
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            // P1b modules stored projection text in `exprs.*` attributes.
            let exprs = if op.attrs.contains_key("exprs_len") {
                decode_exprs(op, "exprs")?
            } else {
                let mut exprs = Vec::with_capacity(op.operands.len() - 1);
                for &value in &op.operands[1..] {
                    exprs.push(decode_expr_operand(module, value, false)?);
                }
                exprs
            };
            let names = get_strings(op, "names")?;
            let wildcard = get_bool(op, "wildcard")?;
            let prefixes = get_strings(op, "prefixes")?;
            Ok(Plan::Project {
                exprs,
                names,
                wildcard,
                prefixes,
                input,
            })
        }
        "std.sort" => {
            if op.operands.is_empty() {
                return Err("unsupported `std.sort`: missing input operand".to_string());
            }
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            // P1b modules stored sort-key text in `sort_keys.*` attributes.
            let keys = if op.attrs.contains_key("sort_keys_len") {
                decode_sort_keys(op)?
            } else {
                let mut keys = Vec::with_capacity(op.operands.len() - 1);
                for index in 0..op.operands.len() - 1 {
                    let expr = decode_expr_operand(module, op.operands[index + 1], false)?;
                    let asc = get_bool(op, &format!("sort_keys.{index}.asc"))?;
                    keys.push((expr, asc));
                }
                keys
            };
            Ok(Plan::Sort { keys, input })
        }
        "std.limit" => {
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let limit = get_opt_int(op, "limit")?
                .map(|n| usize::try_from(n).map_err(|_| format!("unsupported negative LIMIT {n}")))
                .transpose()?;
            let offset = usize::try_from(get_int(op, "offset")?)
                .map_err(|n| format!("unsupported negative OFFSET {n}"))?;
            Ok(Plan::Limit {
                limit,
                offset,
                input,
            })
        }
        "std.setop" => {
            expect_operands(op, 2)?;
            let set_op = match get_str(op, "op")? {
                "union" => "union",
                "except" => "except",
                "intersect" => "intersect",
                other => return Err(format!("unsupported set operation `{other}`")),
            };
            let all = get_bool(op, "all")?;
            let left = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let right = Box::new(decode_plan(module, op.operands[1], visiting)?);
            Ok(Plan::SetOp {
                op: set_op,
                all,
                left,
                right,
            })
        }
        other => Err(format!("unsupported plan op `{other}`")),
    }
}

fn decode_aggs(op: &Operation) -> Result<Vec<AggCall>, String> {
    let len = get_len(op, "aggs_len")?;
    let mut aggs = Vec::with_capacity(len);
    for index in 0..len {
        let prefix = format!("aggs.{index}");
        let func = get_str(op, &format!("{prefix}.func"))?.to_string();
        let arg = get_opt_str(op, &format!("{prefix}.arg"))?
            .map(expr_from_text)
            .transpose()?;
        let distinct = get_bool(op, &format!("{prefix}.distinct"))?;
        let is_star = get_bool(op, &format!("{prefix}.is_star"))?;
        let display = get_str(op, &format!("{prefix}.display"))?.to_string();
        aggs.push(AggCall {
            func,
            arg,
            distinct,
            is_star,
            display,
        });
    }
    Ok(aggs)
}

fn decode_calls(op: &Operation) -> Result<Vec<WindowCall>, String> {
    let len = get_len(op, "calls_len")?;
    let mut calls = Vec::with_capacity(len);
    for index in 0..len {
        let prefix = format!("calls.{index}");
        let func = get_str(op, &format!("{prefix}.func"))?.to_string();
        let arg = get_opt_str(op, &format!("{prefix}.arg"))?
            .map(expr_from_text)
            .transpose()?;
        let partition = format!("{prefix}.partition");
        let partition_len = get_len(op, &format!("{partition}_len"))?;
        let mut partition_by = Vec::with_capacity(partition_len);
        for j in 0..partition_len {
            partition_by.push(expr_from_text(get_str(op, &format!("{partition}.{j}"))?)?);
        }
        let order = format!("{prefix}.order");
        let order_len = get_len(op, &format!("{order}_len"))?;
        let mut order_by = Vec::with_capacity(order_len);
        for j in 0..order_len {
            let expr = expr_from_text(get_str(op, &format!("{order}.{j}.expr"))?)?;
            let asc = get_bool(op, &format!("{order}.{j}.asc"))?;
            order_by.push((expr, asc));
        }
        let synth_col = get_str(op, &format!("{prefix}.synth_col"))?.to_string();
        let display = get_str(op, &format!("{prefix}.display"))?.to_string();
        calls.push(WindowCall {
            func,
            arg,
            partition_by,
            order_by,
            synth_col,
            display,
        });
    }
    Ok(calls)
}

/// Decode a typed `std.aggregate` (P1c-3): keys then aggregate arguments are
/// SSA operands; `aggs.<i>.arg_index` locates each argument in that list.
fn decode_typed_aggregate(
    module: &Module,
    op: &Operation,
) -> Result<(Vec<Expr>, Vec<AggCall>), String> {
    let keys_len = get_len(op, "keys_len")?;
    let aggs_len = get_len(op, "aggs_len")?;
    let mut keys = Vec::with_capacity(keys_len);
    for index in 0..keys_len {
        keys.push(decode_expr_operand(
            module,
            operand_at(op, 1 + index)?,
            false,
        )?);
    }
    let mut next_index = keys_len;
    let mut aggs = Vec::with_capacity(aggs_len);
    for index in 0..aggs_len {
        let prefix = format!("aggs.{index}");
        let func = get_str(op, &format!("{prefix}.func"))?.to_string();
        let arg = match get_opt_int(op, &format!("{prefix}.arg_index"))? {
            None => None,
            Some(raw) => {
                let arg_index = relative_index(op, raw)?;
                if arg_index != next_index {
                    return Err(format!(
                        "unsupported `std.aggregate`: argument index {arg_index} for \
                         `{prefix}` is out of order (expected {next_index})"
                    ));
                }
                next_index += 1;
                Some(decode_expr_operand(
                    module,
                    operand_at(op, 1 + arg_index)?,
                    false,
                )?)
            }
        };
        let distinct = get_bool(op, &format!("{prefix}.distinct"))?;
        let is_star = get_bool(op, &format!("{prefix}.is_star"))?;
        let display = get_str(op, &format!("{prefix}.display"))?.to_string();
        aggs.push(AggCall {
            func,
            arg,
            distinct,
            is_star,
            display,
        });
    }
    let expected = 1 + next_index;
    if op.operands.len() != expected {
        return Err(format!(
            "unsupported `std.aggregate`: {} operands but typed layout uses {expected}",
            op.operands.len()
        ));
    }
    Ok((keys, aggs))
}

/// Decode a typed `std.window` (P1c-3): per call the optional argument,
/// PARTITION BY expressions and ORDER BY expressions are SSA operands.
fn decode_typed_window(module: &Module, op: &Operation) -> Result<Vec<WindowCall>, String> {
    let calls_len = get_len(op, "calls_len")?;
    let mut next_index = 0usize;
    let mut calls = Vec::with_capacity(calls_len);
    for index in 0..calls_len {
        let prefix = format!("calls.{index}");
        let func = get_str(op, &format!("{prefix}.func"))?.to_string();
        let arg = match get_opt_int(op, &format!("{prefix}.arg_index"))? {
            None => None,
            Some(raw) => {
                let arg_index = relative_index(op, raw)?;
                if arg_index != next_index {
                    return Err(format!(
                        "unsupported `std.window`: argument index {arg_index} for \
                         `{prefix}` is out of order (expected {next_index})"
                    ));
                }
                next_index += 1;
                Some(decode_expr_operand(
                    module,
                    operand_at(op, 1 + arg_index)?,
                    false,
                )?)
            }
        };
        let partition_len = get_len(op, &format!("{prefix}.partition_len"))?;
        let mut partition_by = Vec::with_capacity(partition_len);
        for _ in 0..partition_len {
            partition_by.push(decode_expr_operand(
                module,
                operand_at(op, 1 + next_index)?,
                false,
            )?);
            next_index += 1;
        }
        let order_len = get_len(op, &format!("{prefix}.order_len"))?;
        let mut order_by = Vec::with_capacity(order_len);
        for j in 0..order_len {
            let expr = decode_expr_operand(module, operand_at(op, 1 + next_index)?, false)?;
            next_index += 1;
            let asc = get_bool(op, &format!("{prefix}.order.{j}.asc"))?;
            order_by.push((expr, asc));
        }
        let synth_col = get_str(op, &format!("{prefix}.synth_col"))?.to_string();
        let display = get_str(op, &format!("{prefix}.display"))?.to_string();
        calls.push(WindowCall {
            func,
            arg,
            partition_by,
            order_by,
            synth_col,
            display,
        });
    }
    let expected = 1 + next_index;
    if op.operands.len() != expected {
        return Err(format!(
            "unsupported `std.window`: {} operands but typed layout uses {expected}",
            op.operands.len()
        ));
    }
    Ok(calls)
}

/// Typed expression layout marker (`expr_layout = "ssa"`).  Its absence selects
/// the attribute-encoded P1b/P1c-2 decoding path.
fn has_ssa_expr_layout(op: &Operation) -> Result<bool, String> {
    match op.attrs.get("expr_layout") {
        None => Ok(false),
        Some(Attr::Str(value)) if value == SSA_EXPR_LAYOUT => Ok(true),
        Some(other) => Err(format!(
            "unsupported attribute `expr_layout` on `{}`: expected \"{SSA_EXPR_LAYOUT}\", got {other:?}",
            op.name
        )),
    }
}

/// Operand at `index`, with a uniform error for truncated typed layouts.
fn operand_at(op: &Operation, index: usize) -> Result<ValueId, String> {
    op.operands.get(index).copied().ok_or_else(|| {
        format!(
            "unsupported `{}`: missing operand {index} (has {})",
            op.name,
            op.operands.len()
        )
    })
}

/// Non-negative expression index into an operation's variadic operand list.
fn relative_index(op: &Operation, raw: i64) -> Result<usize, String> {
    usize::try_from(raw).map_err(|_| {
        format!(
            "unsupported negative expression index {raw} on `{}`",
            op.name
        )
    })
}

/// Legacy P1b helper: decode a `prefix.<i>` list of expression display texts.
fn decode_exprs(op: &Operation, prefix: &str) -> Result<Vec<Expr>, String> {
    let len = get_len(op, &format!("{prefix}_len"))?;
    let mut exprs = Vec::with_capacity(len);
    for index in 0..len {
        exprs.push(expr_from_text(get_str(op, &format!("{prefix}.{index}"))?)?);
    }
    Ok(exprs)
}

/// Legacy P1b helper: decode `sort_keys.<i>.expr` + `.asc` attributes.
fn decode_sort_keys(op: &Operation) -> Result<Vec<(Expr, bool)>, String> {
    let len = get_len(op, "sort_keys_len")?;
    let mut keys = Vec::with_capacity(len);
    for index in 0..len {
        let expr = expr_from_text(get_str(op, &format!("sort_keys.{index}.expr"))?)?;
        let asc = get_bool(op, &format!("sort_keys.{index}.asc"))?;
        keys.push((expr, asc));
    }
    Ok(keys)
}

fn decode_expr_operand(module: &Module, value: ValueId, predicate: bool) -> Result<Expr, String> {
    let actual = &module
        .values
        .get(value.0 as usize)
        .ok_or_else(|| format!("expression value %{} is out of range", value.0))?
        .ty;
    if predicate && actual != &Type::Bool {
        return Err(format!(
            "unsupported predicate type {actual:?}: expected !bool"
        ));
    }
    let mut visiting = BTreeSet::new();
    decode_expr(module, value, &mut visiting)
}

// ---------------------------------------------------------------------------
// Expression decoding: typed SSA -> sqlparser::ast::Expr
// ---------------------------------------------------------------------------

fn decode_expr(
    module: &Module,
    value: ValueId,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<Expr, String> {
    if !visiting.insert(value) {
        return Err(format!("unsupported cyclic expression value %{}", value.0));
    }
    let result = decode_expr_inner(module, value, visiting);
    visiting.remove(&value);
    result
}

fn decode_expr_inner(
    module: &Module,
    value: ValueId,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<Expr, String> {
    let (op, _) = defining_op(module, value)?;
    match op.name.as_str() {
        "std.expr" => {
            // P1b compatibility: opaque display text is still readable.
            expect_operands(op, 0)?;
            expr_from_text(get_str(op, "text")?)
        }
        "std.column" => {
            expect_operands(op, 0)?;
            let idents = decode_ident_parts(op, "part")?;
            match idents.len() {
                1 => Ok(Expr::Identifier(idents.into_iter().next().unwrap())),
                0 => Err("unsupported `std.column`: empty identifier".to_string()),
                _ => Ok(Expr::CompoundIdentifier(idents)),
            }
        }
        "std.literal" => decode_literal(op),
        "std.binary" => {
            expect_operands(op, 2)?;
            let op_text = get_str(op, "op")?;
            let operator = binary_op_from_text(op_text)
                .ok_or_else(|| format!("unsupported binary operator `{op_text}`"))?;
            let left = decode_expr(module, op.operands[0], visiting)?;
            let right = decode_expr(module, op.operands[1], visiting)?;
            Ok(Expr::BinaryOp {
                left: Box::new(left),
                op: operator,
                right: Box::new(right),
            })
        }
        "std.unary" => {
            expect_operands(op, 1)?;
            let op_text = get_str(op, "op")?;
            let operator = unary_op_from_text(op_text)
                .ok_or_else(|| format!("unsupported unary operator `{op_text}`"))?;
            let inner = decode_expr(module, op.operands[0], visiting)?;
            Ok(Expr::UnaryOp {
                op: operator,
                expr: Box::new(inner),
            })
        }
        "std.cast" => {
            expect_operands(op, 1)?;
            let kind_text = get_str(op, "kind")?;
            let kind = cast_kind_from_text(kind_text)
                .ok_or_else(|| format!("unsupported cast kind `{kind_text}`"))?;
            let data_type = decode_data_type(get_str(op, "data_type")?)?;
            let inner = decode_expr(module, op.operands[0], visiting)?;
            Ok(Expr::Cast {
                kind,
                expr: Box::new(inner),
                data_type,
                array: false,
                format: None,
            })
        }
        "std.function" => decode_function(module, op, visiting),
        "std.case" => decode_case(module, op, visiting),
        "std.is_null" => {
            expect_operands(op, 1)?;
            let inner = decode_expr(module, op.operands[0], visiting)?;
            if get_bool(op, "negated")? {
                Ok(Expr::IsNotNull(Box::new(inner)))
            } else {
                Ok(Expr::IsNull(Box::new(inner)))
            }
        }
        "std.in_list" => {
            if op.operands.is_empty() {
                return Err("unsupported `std.in_list`: missing expression operand".to_string());
            }
            let inner = decode_expr(module, op.operands[0], visiting)?;
            let mut list = Vec::with_capacity(op.operands.len() - 1);
            for &item in &op.operands[1..] {
                list.push(decode_expr(module, item, visiting)?);
            }
            Ok(Expr::InList {
                expr: Box::new(inner),
                list,
                negated: get_bool(op, "negated")?,
            })
        }
        "std.between" => {
            expect_operands(op, 3)?;
            let inner = decode_expr(module, op.operands[0], visiting)?;
            let low = decode_expr(module, op.operands[1], visiting)?;
            let high = decode_expr(module, op.operands[2], visiting)?;
            Ok(Expr::Between {
                expr: Box::new(inner),
                negated: get_bool(op, "negated")?,
                low: Box::new(low),
                high: Box::new(high),
            })
        }
        "std.like" => {
            expect_operands(op, 2)?;
            let inner = decode_expr(module, op.operands[0], visiting)?;
            let pattern = decode_expr(module, op.operands[1], visiting)?;
            let escape_char = get_opt_str(op, "escape")?.map(|text| ValueWithSpan {
                value: Value::SingleQuotedString(text.to_string()),
                span: Span::empty(),
            });
            Ok(Expr::Like {
                negated: get_bool(op, "negated")?,
                any: get_bool(op, "any")?,
                expr: Box::new(inner),
                pattern: Box::new(pattern),
                escape_char,
            })
        }
        "std.nested" => {
            expect_operands(op, 1)?;
            let inner = decode_expr(module, op.operands[0], visiting)?;
            Ok(Expr::Nested(Box::new(inner)))
        }
        other => Err(format!(
            "unsupported expression op `{other}`: expected a P1c-2 expression op or legacy std.expr"
        )),
    }
}

fn decode_duplicate_treatment(op: &Operation) -> Result<Option<DuplicateTreatment>, String> {
    match get_opt_str(op, "duplicate_treatment")? {
        None => Ok(None),
        Some("distinct") => Ok(Some(DuplicateTreatment::Distinct)),
        Some(other) => Err(format!(
            "unsupported `std.function` duplicate treatment `{other}`"
        )),
    }
}

fn decode_literal(op: &Operation) -> Result<Expr, String> {
    expect_operands(op, 0)?;
    let kind = get_str(op, "kind")?;
    let value = match kind {
        "number" => Value::Number(get_str(op, "value")?.to_string(), get_bool(op, "long")?),
        "string" => Value::SingleQuotedString(get_str(op, "value")?.to_string()),
        "bool" => match get_str(op, "value")? {
            "true" => Value::Boolean(true),
            "false" => Value::Boolean(false),
            other => return Err(format!("unsupported bool literal `{other}`")),
        },
        "null" => Value::Null,
        "placeholder" => Value::Placeholder(get_str(op, "value")?.to_string()),
        other => return Err(format!("unsupported literal kind `{other}`")),
    };
    Ok(Expr::Value(ValueWithSpan {
        value,
        span: Span::empty(),
    }))
}

fn decode_function(
    module: &Module,
    op: &Operation,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<Expr, String> {
    let name = ObjectName(
        decode_ident_parts(op, "name")?
            .into_iter()
            .map(ObjectNamePart::Identifier)
            .collect(),
    );
    let args_style = get_str(op, "args_style")?;
    let args_len = get_len(op, "args_len")?;
    let mut next_operand = 0usize;
    let mut args = Vec::with_capacity(args_len);
    for index in 0..args_len {
        let kind = get_str(op, &format!("args.{index}.kind"))?;
        match kind {
            "expr" => {
                let value = *op.operands.get(next_operand).ok_or_else(|| {
                    format!("unsupported `std.function`: missing operand for arg {index}")
                })?;
                next_operand += 1;
                args.push(FunctionArg::Unnamed(FunctionArgExpr::Expr(decode_expr(
                    module, value, visiting,
                )?)));
            }
            "wildcard" => args.push(FunctionArg::Unnamed(FunctionArgExpr::Wildcard)),
            other => return Err(format!("unsupported function argument kind `{other}`")),
        }
    }
    if next_operand != op.operands.len() {
        return Err(format!(
            "unsupported `std.function`: {} operands but {next_operand} used by args",
            op.operands.len()
        ));
    }
    let arguments = match args_style {
        "none" => {
            if !args.is_empty() {
                return Err("unsupported `std.function`: args_style=none with args".to_string());
            }
            FunctionArguments::None
        }
        "list" => FunctionArguments::List(FunctionArgumentList {
            duplicate_treatment: decode_duplicate_treatment(op)?,
            args,
            clauses: Vec::new(),
        }),
        other => return Err(format!("unsupported function args style `{other}`")),
    };
    Ok(Expr::Function(Function {
        name,
        uses_odbc_syntax: false,
        parameters: FunctionArguments::None,
        args: arguments,
        filter: None,
        null_treatment: None,
        over: None,
        within_group: Vec::new(),
    }))
}

fn decode_case(
    module: &Module,
    op: &Operation,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<Expr, String> {
    let has_operand = get_bool(op, "operand")?;
    let when_count = get_len(op, "when_count")?;
    let has_else = get_bool(op, "has_else")?;
    let expected = usize::from(has_operand) + when_count * 2 + usize::from(has_else);
    if op.operands.len() != expected {
        return Err(format!(
            "unsupported `std.case`: {} operands but shape needs {expected}",
            op.operands.len()
        ));
    }
    let mut operands = op.operands.iter().copied();
    let operand = if has_operand {
        Some(Box::new(decode_expr(
            module,
            operands.next().expect("shape checked above"),
            visiting,
        )?))
    } else {
        None
    };
    let mut conditions = Vec::with_capacity(when_count);
    for _ in 0..when_count {
        let condition = decode_expr(
            module,
            operands.next().expect("shape checked above"),
            visiting,
        )?;
        let result = decode_expr(
            module,
            operands.next().expect("shape checked above"),
            visiting,
        )?;
        conditions.push(CaseWhen { condition, result });
    }
    let else_result = if has_else {
        Some(Box::new(decode_expr(
            module,
            operands.next().expect("shape checked above"),
            visiting,
        )?))
    } else {
        None
    };
    Ok(Expr::Case {
        // Token attachments only affect formatting; equality ignores them.
        case_token: AttachedToken::empty(),
        end_token: AttachedToken::empty(),
        operand,
        conditions,
        else_result,
    })
}

fn decode_ident_parts(op: &Operation, prefix: &str) -> Result<Vec<Ident>, String> {
    let len = get_len(op, &format!("{prefix}_len"))?;
    let mut idents = Vec::with_capacity(len);
    for index in 0..len {
        let value = get_str(op, &format!("{prefix}.{index}.value"))?;
        let quote_style = match get_opt_str(op, &format!("{prefix}.{index}.quote"))? {
            None => None,
            Some(quote) => {
                let mut chars = quote.chars();
                let first = chars.next().ok_or_else(|| {
                    format!("unsupported empty quote style for `{prefix}.{index}`")
                })?;
                if chars.next().is_some() {
                    return Err(format!(
                        "unsupported multi-character quote style `{quote}` for `{prefix}.{index}`"
                    ));
                }
                Some(first)
            }
        };
        idents.push(Ident {
            value: value.to_string(),
            quote_style,
            span: Span::empty(),
        });
    }
    Ok(idents)
}

/// Re-parse a data-type attribute text with the PG dialect profile.
///
/// `DataType` has no span-bearing equality to rely on, so the text must parse
/// back to an equal type; otherwise the operation is rejected (fail-closed).
fn decode_data_type(text: &str) -> Result<DataType, String> {
    use sqlparser::parser::Parser;

    let dialect = SqlDialect::Pg.profile().parser();
    let mut parser = Parser::new(dialect)
        .try_with_sql(text)
        .map_err(|err| format!("unsupported cast data type `{text}`: {err}"))?;
    let data_type = parser
        .parse_data_type()
        .map_err(|err| format!("unsupported cast data type `{text}`: {err}"))?;
    if parser.peek_token().token != Token::EOF {
        return Err(format!(
            "unsupported cast data type `{text}`: trailing tokens"
        ));
    }
    if data_type.to_string() != text {
        return Err(format!(
            "unsupported cast data type `{text}`: re-renders as `{data_type}`"
        ));
    }
    Ok(data_type)
}

fn defining_op(module: &Module, value: ValueId) -> Result<(&Operation, u32), String> {
    let v = module
        .values
        .get(value.0 as usize)
        .ok_or_else(|| format!("value %{} is out of range", value.0))?;
    match v.def {
        ValueDef::Op { op, index } => module
            .ops
            .get(op.0 as usize)
            .map(|operation| (operation, index))
            .ok_or_else(|| format!("value %{} references op {} out of range", value.0, op.0)),
        ValueDef::BlockArg { block, .. } => Err(format!(
            "unsupported value %{}: block argument of block {} is not a plan op",
            value.0, block.0
        )),
    }
}

// ---------------------------------------------------------------------------
// Typed attribute access (strict, fail-closed)
// ---------------------------------------------------------------------------

fn get_str<'a>(op: &'a Operation, key: &str) -> Result<&'a str, String> {
    match op.attrs.get(key) {
        Some(Attr::Str(value)) => Ok(value),
        Some(other) => Err(format!(
            "unsupported attribute `{key}` on `{}`: expected string, got {other:?}",
            op.name
        )),
        None => Err(format!(
            "unsupported `{}`: missing attribute `{key}`",
            op.name
        )),
    }
}

fn get_opt_str<'a>(op: &'a Operation, key: &str) -> Result<Option<&'a str>, String> {
    match op.attrs.get(key) {
        None => Ok(None),
        Some(Attr::Str(value)) => Ok(Some(value)),
        Some(other) => Err(format!(
            "unsupported attribute `{key}` on `{}`: expected string, got {other:?}",
            op.name
        )),
    }
}

fn get_bool(op: &Operation, key: &str) -> Result<bool, String> {
    match op.attrs.get(key) {
        Some(Attr::Bool(value)) => Ok(*value),
        Some(other) => Err(format!(
            "unsupported attribute `{key}` on `{}`: expected bool, got {other:?}",
            op.name
        )),
        None => Err(format!(
            "unsupported `{}`: missing attribute `{key}`",
            op.name
        )),
    }
}

fn get_int(op: &Operation, key: &str) -> Result<i64, String> {
    match op.attrs.get(key) {
        Some(Attr::Int(value)) => Ok(*value),
        Some(other) => Err(format!(
            "unsupported attribute `{key}` on `{}`: expected int, got {other:?}",
            op.name
        )),
        None => Err(format!(
            "unsupported `{}`: missing attribute `{key}`",
            op.name
        )),
    }
}

fn get_opt_int(op: &Operation, key: &str) -> Result<Option<i64>, String> {
    match op.attrs.get(key) {
        None => Ok(None),
        Some(Attr::Int(value)) => Ok(Some(*value)),
        Some(other) => Err(format!(
            "unsupported attribute `{key}` on `{}`: expected int, got {other:?}",
            op.name
        )),
    }
}

fn get_len(op: &Operation, key: &str) -> Result<usize, String> {
    let raw = get_int(op, key)?;
    usize::try_from(raw).map_err(|_| format!("unsupported negative length `{key}` = {raw}"))
}

fn get_strings(op: &Operation, prefix: &str) -> Result<Vec<String>, String> {
    let len = get_len(op, &format!("{prefix}_len"))?;
    let mut values = Vec::with_capacity(len);
    for index in 0..len {
        values.push(get_str(op, &format!("{prefix}.{index}"))?.to_string());
    }
    Ok(values)
}

fn get_opt_strings(op: &Operation, prefix: &str) -> Result<Option<Vec<String>>, String> {
    if op.attrs.contains_key(&format!("{prefix}_len")) {
        get_strings(op, prefix).map(Some)
    } else {
        Ok(None)
    }
}

fn expect_operands(op: &Operation, count: usize) -> Result<(), String> {
    if op.operands.len() == count {
        Ok(())
    } else {
        Err(format!(
            "unsupported `{}`: expected {count} operand(s), got {}",
            op.name,
            op.operands.len()
        ))
    }
}

// ---------------------------------------------------------------------------
// Legacy expression text reconstruction (P1b/P1c-2 modules)
// ---------------------------------------------------------------------------

/// Parse an opaque expression text back into `sqlparser::ast::Expr`.
///
/// Used only for legacy `std.expr` operands and attribute-encoded P1b/P1c-2
/// aggregate/window modules.  The display form is re-checked after parsing: if
/// sqlparser would render the reparsed AST differently, the text is not a
/// lossless representation and an explicit error is returned.
pub fn expr_from_text(text: &str) -> Result<Expr, String> {
    let sql = format!("SELECT {text}");
    let mut statements = crate::parse_batch(&sql, SqlDialect::Pg).map_err(|e| {
        format!("unsupported expression `{text}`: not parseable as SELECT item: {e}")
    })?;
    let statement = if statements.len() == 1 {
        statements.remove(0)
    } else {
        return Err(format!(
            "unsupported expression `{text}`: expected one SELECT, got {} statement(s)",
            statements.len()
        ));
    };
    let Statement::Query(query) = statement else {
        return Err(format!(
            "unsupported expression `{text}`: expected a query statement"
        ));
    };
    let SetExpr::Select(select) = *query.body else {
        return Err(format!(
            "unsupported expression `{text}`: expected a simple SELECT body"
        ));
    };
    let expr = match select.projection.into_iter().next() {
        Some(SelectItem::UnnamedExpr(expr)) | Some(SelectItem::ExprWithAlias { expr, .. }) => expr,
        _ => {
            return Err(format!(
                "unsupported expression `{text}`: no expression projection"
            ))
        }
    };
    let rendered = expr.to_string();
    if rendered != text {
        return Err(format!(
            "unsupported expression `{text}`: re-renders as `{rendered}`"
        ));
    }
    Ok(expr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expression_text_round_trips_and_rejects_garbage() {
        let expr = expr_from_text("a + 1").expect("simple expression");
        assert_eq!(expr.to_string(), "a + 1");
        assert!(expr_from_text("a +").is_err());
        assert!(expr_from_text("(SELECT 1); SELECT 2").is_err());
    }
}
