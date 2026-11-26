//! Structural bridge between the v1 [`Plan`] IR and the v2 `dendro-ir` SSA.
//!
//! Scope (P1b): **structure only**.  Every [`Plan`] variant lowers to a
//! `std.*` operation and can be rebuilt into an equal `Plan`.  The bridge
//! deliberately does not model relational schemas or expression semantics:
//!
//! - relation values use `!plan` (`Type::Other("plan")`);
//! - SQL expressions are **opaque** `std.expr` operations/attributes holding
//!   `sqlparser::ast::Expr::to_string()`; predicates (`std.filter` input,
//!   `std.join` condition) yield `!bool`, all other opaque expressions yield
//!   `Type::Other("expr")`.
//!
//! `std.expr` is a placeholder.  P1c replaces it with real expression SSA
//! (const/column/binary/unary/cast/function/case/...); do not mistake the
//! structural round-trip for expression lowering.
//!
//! Text reconstruction is fail-closed: an expression that cannot be parsed
//! back from `SELECT <text>` with a stable display form is reported as an
//! explicit `Unsupported` error, never silently approximated.

use std::collections::{BTreeMap, BTreeSet};

use dendro_ir::{Attr, BlockId, Module, Operation, Type, ValueDef, ValueId};
use sqlparser::ast::{Expr, SetExpr, Statement};

use crate::agg::AggCall;
use crate::dialect::SqlDialect;
use crate::plan::{Plan, ScanVersion, WindowCall};

const PLAN_TYPE: &str = "plan";
const EXPR_TYPE: &str = "expr";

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
/// The returned [`ValueId`] is the plan root.  Lowering is always total: an
/// `Expr` always has a textual display form.  Losslessness is checked on the
/// reverse direction ([`ssa_to_plan`]), where an unreconstructible expression
/// returns an explicit `Unsupported` error.
pub fn plan_to_ssa(plan: &Plan) -> (Module, ValueId) {
    let mut module = Module::new();
    let (_func, entry) = module.add_function("plan", Vec::new(), plan_type());
    let root = lower_plan(&mut module, entry, plan);
    module.add_op(
        entry,
        "std.return",
        vec![root],
        Vec::new(),
        Attrs::new(),
        Vec::new(),
    );
    (module, root)
}

/// Rebuild a plan tree from the value `root` in `module`.
///
/// This is intentionally strict: unknown ops/attributes, malformed typed
/// attributes, cyclic value graphs, and expression texts that do not parse
/// back losslessly all return `Err(String)`.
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
    let (_op, mut results) = module.add_op(
        block,
        name,
        operands,
        vec![plan_type()],
        attrs,
        Vec::new(),
    );
    results.remove(0)
}

/// Opaque expression op.  P1c replaces this with real expression SSA.
fn lower_expr(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    predicate: bool,
) -> ValueId {
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "text", expr.to_string());
    let (_op, results) = module.add_op(
        block,
        "std.expr",
        Vec::new(),
        vec![expr_type(predicate)],
        attrs,
        Vec::new(),
    );
    results[0]
}

fn lower_plan(module: &mut Module, block: BlockId, plan: &Plan) -> ValueId {
    match plan {
        Plan::Values => add_plan_op(module, block, "std.values", Vec::new(), Attrs::new()),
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
            add_plan_op(module, block, "std.scan", Vec::new(), attrs)
        }
        Plan::Filter { pred, input } => {
            let input = lower_plan(module, block, input);
            let pred = lower_expr(module, block, pred, true);
            add_plan_op(
                module,
                block,
                "std.filter",
                vec![input, pred],
                Attrs::new(),
            )
        }
        Plan::Join {
            kind,
            on,
            left,
            right,
        } => {
            let left = lower_plan(module, block, left);
            let right = lower_plan(module, block, right);
            let on = lower_expr(module, block, on, true);
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "kind", *kind);
            add_plan_op(module, block, "std.join", vec![left, right, on], attrs)
        }
        Plan::SemiJoin {
            key,
            negated,
            sub,
            input,
        } => {
            let input = lower_plan(module, block, input);
            let sub = lower_plan(module, block, sub);
            let key = lower_expr(module, block, key, false);
            let mut attrs = Attrs::new();
            put_bool(&mut attrs, "negated", *negated);
            add_plan_op(
                module,
                block,
                "std.semi_join",
                vec![input, sub, key],
                attrs,
            )
        }
        Plan::Aggregate { keys, aggs, input } => {
            let input = lower_plan(module, block, input);
            let mut attrs = Attrs::new();
            put_exprs(&mut attrs, "keys", keys);
            put_aggs(&mut attrs, aggs);
            add_plan_op(module, block, "std.aggregate", vec![input], attrs)
        }
        Plan::Distinct { input } => {
            let input = lower_plan(module, block, input);
            add_plan_op(module, block, "std.distinct", vec![input], Attrs::new())
        }
        Plan::Window { calls, input } => {
            let input = lower_plan(module, block, input);
            let mut attrs = Attrs::new();
            put_calls(&mut attrs, calls);
            add_plan_op(module, block, "std.window", vec![input], attrs)
        }
        Plan::Cte {
            name,
            names,
            plan,
            body,
        } => {
            let plan = lower_plan(module, block, plan);
            let body = lower_plan(module, block, body);
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "name", name);
            put_opt_strings(&mut attrs, "names", names.as_deref());
            add_plan_op(module, block, "std.cte", vec![plan, body], attrs)
        }
        Plan::SubqueryScan { key, plan } => {
            let plan = lower_plan(module, block, plan);
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "key", key);
            add_plan_op(module, block, "std.subquery_scan", vec![plan], attrs)
        }
        Plan::IterativeScan {
            name,
            distinct,
            names,
            base,
            recursive,
        } => {
            let base = lower_plan(module, block, base);
            let recursive = lower_plan(module, block, recursive);
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "name", name);
            put_bool(&mut attrs, "distinct", *distinct);
            put_opt_strings(&mut attrs, "names", names.as_deref());
            add_plan_op(
                module,
                block,
                "std.iterative_scan",
                vec![base, recursive],
                attrs,
            )
        }
        Plan::Project {
            exprs,
            names,
            wildcard,
            prefixes,
            input,
        } => {
            let input = lower_plan(module, block, input);
            let mut attrs = Attrs::new();
            put_exprs(&mut attrs, "exprs", exprs);
            put_strings(&mut attrs, "names", names);
            put_bool(&mut attrs, "wildcard", *wildcard);
            put_strings(&mut attrs, "prefixes", prefixes);
            add_plan_op(module, block, "std.project", vec![input], attrs)
        }
        Plan::Sort { keys, input } => {
            let input = lower_plan(module, block, input);
            let mut attrs = Attrs::new();
            put_sort_keys(&mut attrs, keys);
            add_plan_op(module, block, "std.sort", vec![input], attrs)
        }
        Plan::Limit {
            limit,
            offset,
            input,
        } => {
            let input = lower_plan(module, block, input);
            let mut attrs = Attrs::new();
            if let Some(limit) = limit {
                attrs.insert("limit".to_string(), Attr::Int(*limit as i64));
            }
            attrs.insert("offset".to_string(), Attr::Int(*offset as i64));
            add_plan_op(module, block, "std.limit", vec![input], attrs)
        }
        Plan::SetOp {
            op,
            all,
            left,
            right,
        } => {
            let left = lower_plan(module, block, left);
            let right = lower_plan(module, block, right);
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "op", *op);
            put_bool(&mut attrs, "all", *all);
            add_plan_op(module, block, "std.setop", vec![left, right], attrs)
        }
    }
}

fn put_aggs(attrs: &mut Attrs, aggs: &[AggCall]) {
    put_len(attrs, "aggs_len", aggs.len());
    for (index, agg) in aggs.iter().enumerate() {
        let prefix = format!("aggs.{index}");
        put_str(attrs, &format!("{prefix}.func"), &agg.func);
        if let Some(arg) = &agg.arg {
            put_str(attrs, &format!("{prefix}.arg"), arg.to_string());
        }
        put_bool(attrs, &format!("{prefix}.distinct"), agg.distinct);
        put_bool(attrs, &format!("{prefix}.is_star"), agg.is_star);
        put_str(attrs, &format!("{prefix}.display"), &agg.display);
    }
}

fn put_calls(attrs: &mut Attrs, calls: &[WindowCall]) {
    put_len(attrs, "calls_len", calls.len());
    for (index, call) in calls.iter().enumerate() {
        let prefix = format!("calls.{index}");
        put_str(attrs, &format!("{prefix}.func"), &call.func);
        if let Some(arg) = &call.arg {
            put_str(attrs, &format!("{prefix}.arg"), arg.to_string());
        }
        let partition = format!("{prefix}.partition");
        put_len(attrs, &format!("{partition}_len"), call.partition_by.len());
        for (j, expr) in call.partition_by.iter().enumerate() {
            put_str(attrs, &format!("{partition}.{j}"), expr.to_string());
        }
        let order = format!("{prefix}.order");
        put_len(attrs, &format!("{order}_len"), call.order_by.len());
        for (j, (expr, asc)) in call.order_by.iter().enumerate() {
            put_str(attrs, &format!("{order}.{j}.expr"), expr.to_string());
            put_bool(attrs, &format!("{order}.{j}.asc"), *asc);
        }
        put_str(attrs, &format!("{prefix}.synth_col"), &call.synth_col);
        put_str(attrs, &format!("{prefix}.display"), &call.display);
    }
}

fn put_exprs(attrs: &mut Attrs, prefix: &str, exprs: &[Expr]) {
    put_len(attrs, &format!("{prefix}_len"), exprs.len());
    for (index, expr) in exprs.iter().enumerate() {
        put_str(attrs, &format!("{prefix}.{index}"), expr.to_string());
    }
}

fn put_sort_keys(attrs: &mut Attrs, keys: &[(Expr, bool)]) {
    put_len(attrs, "sort_keys_len", keys.len());
    for (index, (expr, asc)) in keys.iter().enumerate() {
        put_str(attrs, &format!("sort_keys.{index}.expr"), expr.to_string());
        put_bool(attrs, &format!("sort_keys.{index}.asc"), *asc);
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
                    let ms = raw.parse::<i64>().map_err(|_| {
                        format!("unsupported scan version timestamp `{raw}`")
                    })?;
                    Some(ScanVersion::AsOfTime(ms))
                }
                Some("hash") => Some(ScanVersion::AsOfHash(
                    get_str(op, "version_value")?.to_string(),
                )),
                Some(other) => {
                    return Err(format!("unsupported scan version kind `{other}`"))
                }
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
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let keys = decode_exprs(op, "keys")?;
            let aggs = decode_aggs(op)?;
            Ok(Plan::Aggregate { keys, aggs, input })
        }
        "std.distinct" => {
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            Ok(Plan::Distinct { input })
        }
        "std.window" => {
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let calls = decode_calls(op)?;
            Ok(Plan::Window { calls, input })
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
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let exprs = decode_exprs(op, "exprs")?;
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
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let keys = decode_sort_keys(op)?;
            Ok(Plan::Sort { keys, input })
        }
        "std.limit" => {
            expect_operands(op, 1)?;
            let input = Box::new(decode_plan(module, op.operands[0], visiting)?);
            let limit = get_opt_int(op, "limit")?
                .map(|n| {
                    usize::try_from(n)
                        .map_err(|_| format!("unsupported negative LIMIT {n}"))
                })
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
            partition_by.push(expr_from_text(get_str(
                op,
                &format!("{partition}.{j}"),
            )?)?);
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

fn decode_exprs(op: &Operation, prefix: &str) -> Result<Vec<Expr>, String> {
    let len = get_len(op, &format!("{prefix}_len"))?;
    let mut exprs = Vec::with_capacity(len);
    for index in 0..len {
        exprs.push(expr_from_text(get_str(
            op,
            &format!("{prefix}.{index}"),
        )?)?);
    }
    Ok(exprs)
}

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

fn decode_expr_operand(
    module: &Module,
    value: ValueId,
    predicate: bool,
) -> Result<Expr, String> {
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
    let (op, _) = defining_op(module, value)?;
    if op.name != "std.expr" {
        return Err(format!(
            "unsupported expression operand: expected std.expr, got `{}`",
            op.name
        ));
    }
    expr_from_text(get_str(op, "text")?)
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
// Expression text reconstruction
// ---------------------------------------------------------------------------

/// Parse an opaque expression text back into `sqlparser::ast::Expr`.
///
/// The display form is re-checked after parsing: if sqlparser would render the
/// reparsed AST differently, the text is not a lossless representation of the
/// expression and an explicit `Unsupported` error is returned.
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
        Some(sqlparser::ast::SelectItem::UnnamedExpr(expr))
        | Some(sqlparser::ast::SelectItem::ExprWithAlias { expr, .. }) => expr,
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
