//! SQLite frontend lowering: `dendro-parse` sltAST → `dendro-ir` SSA.
//!
//! This is IR v2 P3a/P3b (see `docs/PLAN-ir-v2-p1b-p4.md`): a **direct**
//! lowering of the grammar-owned SQLite AST into SSA.  It deliberately does not
//! go through `sqlparser`; the legacy `parse_batch` + [`crate::plan::build_plan`]
//! path stays the default and is only used by differential tests.
//!
//! Supported subset (single `SELECT` statement):
//!
//! - one or more `FROM` items (name and/or alias) combined left-deep into
//!   `std.join`; comma / `CROSS` / `INNER` / bare `JOIN` and `LEFT [OUTER]`
//!   are supported.  `ON` lowers through the expression subset below; joins
//!   without an `ON` constraint (comma, `CROSS`, plain `JOIN`) use a
//!   `std.const true : !bool` predicate.  No subqueries, table-valued
//!   functions, `INDEXED BY` / `NOT INDEXED` or database qualifiers;
//! - `SELECT [DISTINCT]` (`ALL` is the same as no quantifier) lowering to
//!   `std.distinct` above the projection, matching the v1 `build_plan` order;
//! - `SELECT *`, plain columns, `AS` aliases and simple expression
//!   projections;
//! - `GROUP BY` keys and aggregate calls (`count` / `sum` / `avg` / `min` /
//!   `max`, including `count(*)` and `DISTINCT` arguments) from the projection
//!   and `HAVING`; `HAVING` lowers to `std.filter` above `std.aggregate`.
//!   Aggregate keys/arguments are SSA operands (`expr_layout = "ssa"`);
//! - `WHERE` with columns (optionally table-qualified), integer/float/string/
//!   `NULL`/`TRUE`/`FALSE` literals, comparisons, `AND`/`OR`/`NOT`,
//!   arithmetic, `IS [NOT] NULL`, `IN` lists, `BETWEEN` and simple scalar
//!   function calls;
//! - `ORDER BY … [ASC|DESC]` and integer `LIMIT`/`OFFSET`;
//! - `SELECT` without `FROM` (constant query) lowers to `std.values`.
//!
//! Everything else (`RIGHT`/`FULL`/`NATURAL` joins, `JOIN … USING`, window
//! functions, `WINDOW`, aggregate `FILTER`/`WITHIN GROUP`, `GROUP BY ALL`,
//! compound selects, CTEs, subqueries, DML/DDL, `CASE`, `CAST`, bind
//! parameters, `LIKE`/`GLOB`/…, `NULLS FIRST/LAST`) is an explicit
//! `Unsupported` error with source position — never a silent approximation.
//! Aggregate functions outside the v1 set (`total`, `group_concat`,
//! `string_agg`) are rejected explicitly instead of being lowered as scalar
//! calls.
//!
//! Note on `FROM` items: `sltAST` stores `jointype` on the *left* item of each
//! join edge (`items[k].jointype` describes how `k` joins to `k + 1`), while
//! the `ON` / `USING` constraint is attached to the right item.  The lowering
//! below follows that layout; see `crates/dendro-parse/tests/roundtrip.rs`.
//!
//! Known AST limitations (inherited from sltAST, not introduced here):
//! identifier quote style is not represented (tokens carry dequoted text), so
//! `"name"` and `name` lower identically; an unqualified `TRUE`/`FALSE`
//! identifier is treated as the SQLite boolean literal.

use std::collections::BTreeMap;

use crate::agg::AggCall;
use dendro_ir::{Attr, BlockId, Module, Type, ValueId};
use dendro_parse::dialect::slt;
use dendro_parse::dialect::slt::ast::{
    EOp, Expr, ExprList, JoinFlags, Select, SltCmd, SortDir, SrcItem, SrcList,
};
use dendro_parse::Span;

type Attrs = BTreeMap<String, Attr>;

fn plan_type() -> Type {
    Type::Other("plan".to_string())
}

fn expr_type(predicate: bool) -> Type {
    if predicate {
        Type::Bool
    } else {
        Type::Other("expr".to_string())
    }
}

fn unsupported(span: Span, what: impl AsRef<str>) -> String {
    format!("unsupported SQLite SQL: {} at {span}", what.as_ref())
}

fn malformed(expr: &Expr, what: &str) -> String {
    format!("malformed SQLite AST: {what} at {}", expr.span)
}

/// Lower one SQLite `SELECT` statement to a verified SSA module.
///
/// The returned [`ValueId`] is the `!plan` root of the query.  The module
/// contains one function (`@query`) terminated by `std.return`; `dendro_ir`
/// verification runs before returning, so callers can rely on a well-formed
/// module.  Any unsupported construct returns `Err` with the reason and the
/// source span.
pub fn parse_sqlite_to_ssa(sql: &str) -> Result<(Module, ValueId), String> {
    let batch = slt::parse(sql).map_err(|err| {
        // sltAST has no `GROUP BY ALL` node: the grammar rejects it before
        // lowering.  Surface the intended construct (with the parse span)
        // instead of a bare "near ALL" syntax error.
        if mentions_group_by_all(sql) {
            return unsupported(err.span(), "GROUP BY ALL");
        }
        format!("SQLite parse error: {err}")
    })?;
    let stmt = match batch.stmts.len() {
        1 => &batch.stmts[0],
        0 => {
            return Err(
                "unsupported SQLite batch: expected exactly one statement, got none".to_string(),
            )
        }
        n => {
            return Err(format!(
                "unsupported SQLite batch: expected exactly one statement, got {n}"
            ))
        }
    };
    let select = match stmt {
        SltCmd::Select(select) => select,
        other => {
            return Err(format!(
                "unsupported SQLite statement `{}`: the SQLite frontend only lowers a single SELECT",
                command_kind(other)
            ))
        }
    };

    let mut module = Module::new();
    let (_func, block) = module.add_function("query", Vec::new(), plan_type());
    let root = lower_select(&mut module, block, select)?;
    module.add_op(
        block,
        "std.return",
        vec![root],
        Vec::new(),
        Attrs::new(),
        Vec::new(),
    );
    if let Err(errors) = dendro_ir::verify(&module) {
        let messages: Vec<String> = errors.into_iter().map(|error| error.message).collect();
        return Err(format!(
            "internal error: lowered SSA module does not verify: {}",
            messages.join("; ")
        ));
    }
    Ok((module, root))
}

/// True when the SQL text contains the three words `GROUP BY ALL`.
///
/// Only consulted after `slt::parse` failed, because `GROUP BY ALL` has no
/// sltAST representation.  Comments/strings could contain the phrase, but the
/// statement is already unparseable at that point; the diagnostic only names
/// the construct more precisely.
fn mentions_group_by_all(sql: &str) -> bool {
    let lower = sql.to_ascii_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|word| !word.is_empty())
        .collect();
    words.windows(3).any(|window| window == ["group", "by", "all"])
}

fn command_kind(cmd: &SltCmd) -> &'static str {
    match cmd {
        SltCmd::Select(_) => "SELECT",
        SltCmd::Insert(_) => "INSERT",
        SltCmd::Update(_) => "UPDATE",
        SltCmd::Delete(_) => "DELETE",
        SltCmd::CreateTable(_) | SltCmd::CreateIndex(_) => "CREATE",
        SltCmd::CreateView(_) | SltCmd::CreateTrigger(_) => "CREATE",
        SltCmd::Drop(_) => "DROP",
        SltCmd::Pragma(_) => "PRAGMA",
        SltCmd::Begin { .. } => "BEGIN",
        SltCmd::Commit { .. } => "COMMIT",
        SltCmd::Rollback { .. } => "ROLLBACK",
        SltCmd::Savepoint(_) => "SAVEPOINT",
        SltCmd::Release { .. } => "RELEASE",
        SltCmd::Attach { .. } => "ATTACH",
        SltCmd::Detach { .. } => "DETACH",
        SltCmd::Analyze { .. } => "ANALYZE",
        SltCmd::Vacuum { .. } => "VACUUM",
        SltCmd::Reindex { .. } => "REINDEX",
        SltCmd::Explain { .. } => "EXPLAIN",
        SltCmd::AlterRenameTable { .. } => "ALTER",
        SltCmd::AlterAddColumn { .. } => "ALTER",
        SltCmd::AlterDropColumn { .. } => "ALTER",
        SltCmd::AlterRenameColumn { .. } => "ALTER",
        SltCmd::Nop => "empty statement",
    }
}

// ---------------------------------------------------------------------------
// SELECT lowering
// ---------------------------------------------------------------------------

fn lower_select(module: &mut Module, block: BlockId, select: &Select) -> Result<ValueId, String> {
    reject_unsupported_clauses(select)?;

    let mut input = match &select.from {
        None => add_plan_op(module, block, "std.values", Vec::new(), Attrs::new()),
        Some(src) => lower_from(module, block, src)?,
    };

    if let Some(pred) = &select.where_ {
        let pred = lower_expr(module, block, pred, true)?;
        input = add_plan_op(module, block, "std.filter", vec![input, pred], Attrs::new());
    }

    // GROUP BY / HAVING / aggregate calls.  Order matches `build_plan`:
    // Aggregate (GROUP BY keys + aggregate args) → HAVING filter → Project.
    let keys = lower_group_keys(module, block, select)?;
    let aggs = collect_aggregate_calls(module, block, select)?;
    if let Some(having) = &select.having {
        // `build_plan` silently drops HAVING when there is no aggregation
        // context; that is not a plan shape we reproduce.
        if keys.is_empty() && aggs.is_empty() {
            return Err(unsupported(
                having.span,
                "HAVING without GROUP BY or aggregate",
            ));
        }
    }
    if !keys.is_empty() || !aggs.is_empty() {
        input = add_aggregate_op(module, block, input, &keys, &aggs);
        if let Some(having) = &select.having {
            let pred = lower_expr(module, block, having, true)?;
            input = add_plan_op(module, block, "std.filter", vec![input, pred], Attrs::new());
        }
    }

    // Projection.  `SELECT *` keeps the v1 representation: wildcard = true
    // and no explicit expressions; mixed `SELECT *, a` keeps `a` only.
    let mut operands = vec![input];
    let mut names: Vec<String> = Vec::new();
    let mut wildcard = false;
    for elem in &select.cols.items {
        if is_plain_wildcard(&elem.expr) {
            wildcard = true;
            continue;
        }
        if is_qualified_wildcard(&elem.expr) {
            return Err(unsupported(
                elem.expr.span,
                "qualified wildcard `table.*` (P3a)",
            ));
        }
        let value = lower_expr(module, block, &elem.expr, false)?;
        let name = match &elem.name {
            Some(name) => name.text.clone(),
            None => {
                let decoded = crate::ssa_bridge::expr_from_ssa(module, value, false)?;
                crate::scan::short_str(&decoded)
            }
        };
        operands.push(value);
        names.push(name);
    }
    let mut attrs = Attrs::new();
    put_strings(&mut attrs, "names", &names);
    put_bool(&mut attrs, "wildcard", wildcard);
    put_len(&mut attrs, "prefixes_len", 0);
    input = add_plan_op(module, block, "std.project", operands, attrs);

    // SELECT DISTINCT sits above the projection in the v1 plan
    // (`build_plan`); `ALL` carries no quantifier in the plan.
    if select.distinct == Some(true) {
        input = add_plan_op(module, block, "std.distinct", vec![input], Attrs::new());
    }

    // ORDER BY.  `NULLS FIRST/LAST` is rejected instead of silently dropped
    // (the v1 `Plan::Sort` shape has no slot for it).
    if let Some(order) = &select.order_by {
        if !order.items.is_empty() {
            let mut operands = vec![input];
            let mut attrs = Attrs::new();
            for (index, item) in order.items.iter().enumerate() {
                if item.sorter_ref {
                    return Err(unsupported(
                        item.expr.span,
                        "ORDER BY inside a function call",
                    ));
                }
                if item.sort_nulls.is_some() {
                    return Err(unsupported(
                        item.expr.span,
                        "ORDER BY NULLS FIRST/LAST (not representable in the v1 plan)",
                    ));
                }
                let asc = !matches!(item.sort_order, Some(SortDir::Desc));
                operands.push(lower_expr(module, block, &item.expr, false)?);
                put_bool(&mut attrs, &format!("sort_keys.{index}.asc"), asc);
            }
            input = add_plan_op(module, block, "std.sort", operands, attrs);
        }
    }

    // LIMIT/OFFSET (integer constants only).
    let limit = match &select.limit {
        Some(expr) => Some(non_negative_constant(expr, "LIMIT")?),
        None => None,
    };
    let offset = match &select.offset {
        Some(expr) => non_negative_constant(expr, "OFFSET")?,
        None => 0,
    };
    if limit.is_some() || offset > 0 {
        let mut attrs = Attrs::new();
        let limit = match limit {
            Some(limit) => Some(i64::try_from(limit).map_err(|_| {
                unsupported(
                    select.limit.as_ref().map(|e| e.span).unwrap_or(select.span),
                    "LIMIT larger than i64::MAX",
                )
            })?),
            None => None,
        };
        if let Some(limit) = limit {
            attrs.insert("limit".to_string(), Attr::Int(limit));
        }
        let offset = i64::try_from(offset).map_err(|_| {
            unsupported(
                select
                    .offset
                    .as_ref()
                    .map(|e| e.span)
                    .unwrap_or(select.span),
                "OFFSET larger than i64::MAX",
            )
        })?;
        attrs.insert("offset".to_string(), Attr::Int(offset));
        input = add_plan_op(module, block, "std.limit", vec![input], attrs);
    }

    Ok(input)
}

fn reject_unsupported_clauses(select: &Select) -> Result<(), String> {
    if select.with.is_some() {
        return Err(unsupported(select.span, "WITH/CTE"));
    }
    if select.prior.is_some() || select.op.is_some() {
        return Err(unsupported(
            select.span,
            "compound SELECT (UNION/EXCEPT/INTERSECT)",
        ));
    }
    if select.values.is_some() {
        return Err(unsupported(select.span, "VALUES query"));
    }
    if !select.window_defs.is_empty() {
        return Err(unsupported(select.span, "WINDOW clause"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// GROUP BY / aggregate calls
// ---------------------------------------------------------------------------

/// One aggregate call plus the SSA value of its argument (if any).
///
/// `AggCall` itself carries the decoded `sqlparser` expression because that is
/// the v1 shape; the SSA value is reused when building `std.aggregate` so the
/// argument is lowered once and stays a first-class operand.
struct AggSpec {
    call: AggCall,
    arg_value: Option<ValueId>,
}

/// SQLite aggregate functions the v1 aggregate plan models
/// (`scan::has_agg_expr` / `plan::collect_agg_calls_plan`).
fn is_supported_aggregate(name: &str) -> bool {
    matches!(name, "count" | "sum" | "avg" | "min" | "max")
}

/// Aggregate names SQLite knows but the v1 plan does not model.  Falling back
/// to a scalar `std.function` would silently change the query, so they are an
/// explicit `Unsupported`.
fn is_unmodelled_aggregate(name: &str) -> bool {
    matches!(name, "total" | "group_concat" | "string_agg")
}

/// Lower `GROUP BY` keys to SSA operands, resolving projection aliases the way
/// `build_plan` does (bare identifier matching a projection alias by
/// case-insensitive name).
fn lower_group_keys(
    module: &mut Module,
    block: BlockId,
    select: &Select,
) -> Result<Vec<ValueId>, String> {
    let Some(group) = &select.group_by else {
        return Ok(Vec::new());
    };
    let aliases: Vec<(String, &Expr)> = select
        .cols
        .items
        .iter()
        .filter_map(|elem| {
            elem.name
                .as_ref()
                .map(|name| (name.text.to_ascii_lowercase(), &elem.expr))
        })
        .collect();
    let mut keys = Vec::with_capacity(group.items.len());
    for elem in &group.items {
        if elem.sorter_ref {
            return Err(unsupported(
                elem.expr.span,
                "ORDER BY inside GROUP BY",
            ));
        }
        let expr = resolve_group_alias(&elem.expr, &aliases);
        keys.push(lower_expr(module, block, expr, false)?);
    }
    Ok(keys)
}

fn resolve_group_alias<'a>(expr: &'a Expr, aliases: &[(String, &'a Expr)]) -> &'a Expr {
    if expr.op != EOp::Id || expr.table.is_some() {
        return expr;
    }
    let Some(tok) = &expr.tok else {
        return expr;
    };
    let key = tok.text.to_ascii_lowercase();
    aliases
        .iter()
        .find(|(alias, _)| *alias == key)
        .map(|(_, projected)| *projected)
        .unwrap_or(expr)
}

/// Collect aggregate calls from the projection and `HAVING` in `build_plan`'s
/// traversal order, deduplicated by display text.
fn collect_aggregate_calls(
    module: &mut Module,
    block: BlockId,
    select: &Select,
) -> Result<Vec<AggSpec>, String> {
    let mut out: Vec<AggSpec> = Vec::new();
    for elem in &select.cols.items {
        if is_plain_wildcard(&elem.expr) || is_qualified_wildcard(&elem.expr) {
            continue;
        }
        collect_aggregates(module, block, &elem.expr, &mut out)?;
    }
    if let Some(having) = &select.having {
        collect_aggregates(module, block, having, &mut out)?;
    }
    Ok(out)
}

fn collect_aggregates(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    out: &mut Vec<AggSpec>,
) -> Result<(), String> {
    if expr.op == EOp::Function {
        let name = expr
            .tok
            .as_ref()
            .ok_or_else(|| malformed(expr, "function call without a name"))?;
        let lower = name.text.to_ascii_lowercase();
        if is_supported_aggregate(&lower) {
            let spec = build_aggregate_call(module, block, expr, name)?;
            if !out.iter().any(|existing| existing.call.display == spec.call.display) {
                out.push(spec);
            }
        } else if is_unmodelled_aggregate(&lower) {
            return Err(unsupported(
                expr.span,
                format!(
                    "aggregate function `{}` (not modelled by the v1 aggregate plan)",
                    name.text
                ),
            ));
        }
        // `collect_agg_calls_plan` also descends into function arguments.
        if let Some(args) = &expr.args {
            for arg in &args.items {
                collect_aggregates(module, block, &arg.expr, out)?;
            }
        }
        return Ok(());
    }
    if is_binary_expr(expr.op) {
        for side in [&expr.left, &expr.right].into_iter().flatten() {
            collect_aggregates(module, block, side, out)?;
        }
        return Ok(());
    }
    if expr.op == EOp::Cast {
        if let Some(inner) = &expr.left {
            collect_aggregates(module, block, inner, out)?;
        }
    }
    Ok(())
}

/// Binary nodes traversed by `plan::collect_agg_calls_plan` (`Expr::BinaryOp`).
fn is_binary_expr(op: EOp) -> bool {
    matches!(
        op,
        EOp::And
            | EOp::Or
            | EOp::Is
            | EOp::Isnot
            | EOp::Eq
            | EOp::Ne
            | EOp::Gt
            | EOp::Ge
            | EOp::Lt
            | EOp::Le
            | EOp::Bitand
            | EOp::Bitor
            | EOp::Lshift
            | EOp::Rshift
            | EOp::Plus
            | EOp::Minus
            | EOp::Star
            | EOp::Slash
            | EOp::Rem
            | EOp::Concat
            | EOp::Ptr
    )
}

fn build_aggregate_call(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    name: &dendro_parse::dialect::slt::ast::SStr,
) -> Result<AggSpec, String> {
    if expr.window.is_some() {
        return Err(unsupported(expr.span, "window function (OVER)"));
    }
    if expr.filter.is_some() {
        return Err(unsupported(expr.span, "aggregate FILTER (WHERE ...)"));
    }
    let empty = ExprList::default();
    let items = expr
        .args
        .as_ref()
        .unwrap_or(&empty)
        .items
        .as_slice();
    if items.iter().any(|arg| arg.sorter_ref) {
        return Err(unsupported(expr.span, "aggregate ORDER BY / WITHIN GROUP"));
    }
    // sltAST records `f(*)` as an empty argument list plus the star flag; the
    // `*` argument shape is also accepted defensively.
    let star = expr.num == Some(1)
        || (items.len() == 1 && items[0].expr.op == EOp::Asterisk);
    if star {
        if expr.distinct {
            return Err(unsupported(expr.span, "DISTINCT with `*` aggregate argument"));
        }
        if items.iter().any(|arg| arg.expr.op != EOp::Asterisk) {
            return Err(unsupported(expr.span, "`*` mixed with other aggregate arguments"));
        }
    }
    let mut arg_value = None;
    let mut arg_expr = None;
    let mut rendered = Vec::with_capacity(items.len());
    if !star {
        for (index, item) in items.iter().enumerate() {
            let value = lower_expr(module, block, &item.expr, false)?;
            let decoded = crate::ssa_bridge::expr_from_ssa(module, value, false)?;
            if index == 0 {
                arg_expr = Some(decoded.clone());
                arg_value = Some(value);
            }
            rendered.push(decoded.to_string());
        }
    }
    let args = if star {
        "*".to_string()
    } else {
        rendered.join(", ")
    };
    let display = format!(
        "{}({}{})",
        name.text,
        if expr.distinct { "DISTINCT " } else { "" },
        args
    );
    Ok(AggSpec {
        call: AggCall {
            func: name.text.to_ascii_lowercase(),
            arg: arg_expr,
            distinct: expr.distinct,
            is_star: star,
            display,
        },
        arg_value,
    })
}

/// Build `std.aggregate` with the P1c-3 typed layout: input, GROUP BY keys,
/// then aggregate arguments as SSA operands (`expr_layout = "ssa"`).
fn add_aggregate_op(
    module: &mut Module,
    block: BlockId,
    input: ValueId,
    keys: &[ValueId],
    aggs: &[AggSpec],
) -> ValueId {
    let arg_count = aggs.iter().filter(|agg| agg.arg_value.is_some()).count();
    let mut operands = Vec::with_capacity(1 + keys.len() + arg_count);
    operands.push(input);
    operands.extend_from_slice(keys);
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "expr_layout", "ssa");
    put_len(&mut attrs, "keys_len", keys.len());
    put_len(&mut attrs, "aggs_len", aggs.len());
    for (index, agg) in aggs.iter().enumerate() {
        let prefix = format!("aggs.{index}");
        put_str(&mut attrs, &format!("{prefix}.func"), &agg.call.func);
        if let Some(arg) = agg.arg_value {
            let arg_index = operands.len() - 1;
            operands.push(arg);
            attrs.insert(format!("{prefix}.arg_index"), Attr::Int(arg_index as i64));
        }
        put_bool(&mut attrs, &format!("{prefix}.distinct"), agg.call.distinct);
        put_bool(&mut attrs, &format!("{prefix}.is_star"), agg.call.is_star);
        put_str(&mut attrs, &format!("{prefix}.display"), &agg.call.display);
    }
    add_plan_op(module, block, "std.aggregate", operands, attrs)
}


/// Build the `FROM` subtree as a left-deep join chain.
///
/// `sltAST` stores the join kind on the left item of each edge and the
/// `ON`/`USING` constraint on the right item, so edge `k -> k + 1` is
/// described by `items[k].jointype` and `items[k + 1].on/using`.
fn lower_from(module: &mut Module, block: BlockId, src: &SrcList) -> Result<ValueId, String> {
    let mut items = src.items.iter();
    let first = items
        .next()
        .ok_or_else(|| "malformed SQLite AST: empty FROM list".to_string())?;
    let mut input = lower_scan(module, block, first)?;
    let mut previous = first;
    for item in items {
        let (kind, on) = lower_join(module, block, previous, item)?;
        let right = lower_scan(module, block, item)?;
        let mut attrs = Attrs::new();
        put_str(&mut attrs, "kind", kind);
        input = add_plan_op(
            module,
            block,
            "std.join",
            vec![input, right, on],
            attrs,
        );
        previous = item;
    }
    Ok(input)
}

/// Lower one join edge. Returns the v1 `Plan::Join` kind (`inner`/`left`) and
/// the `ON` predicate value.
fn lower_join(
    module: &mut Module,
    block: BlockId,
    left: &SrcItem,
    right: &SrcItem,
) -> Result<(&'static str, ValueId), String> {
    let flags = left.jointype.0;
    let span = right
        .table
        .as_ref()
        .map(|table| table.span)
        .unwrap_or(Span::START);

    if flags & JoinFlags::NATURAL != 0 {
        return Err(unsupported(span, "NATURAL JOIN"));
    }
    if flags & JoinFlags::RIGHT != 0 {
        return Err(unsupported(span, "RIGHT/FULL OUTER JOIN"));
    }
    if flags & JoinFlags::OUTER != 0 && flags & JoinFlags::LEFT == 0 {
        return Err(unsupported(span, "OUTER JOIN without LEFT"));
    }
    let known = JoinFlags::INNER | JoinFlags::CROSS | JoinFlags::LEFT | JoinFlags::OUTER;
    if flags & !known != 0 {
        return Err(unsupported(
            span,
            format!("unrecognized JOIN flags 0x{flags:x}"),
        ));
    }
    if right.on.is_some() && right.using.is_some() {
        return Err(format!(
            "malformed SQLite AST: join with both ON and USING at {span}"
        ));
    }
    if let Some(using) = &right.using {
        let span = using.items.first().map(|id| id.span).unwrap_or(span);
        return Err(unsupported(
            span,
            "JOIN ... USING (not aligned with the v1 Plan shape)",
        ));
    }

    let kind = if flags & JoinFlags::LEFT != 0 {
        "left"
    } else {
        "inner"
    };
    let on = match &right.on {
        Some(expr) => lower_expr(module, block, expr, true)?,
        // Comma / CROSS / bare JOIN: every row pair matches.
        None => add_bool_const(module, block, true),
    };
    Ok((kind, on))
}

fn lower_scan(module: &mut Module, block: BlockId, item: &SrcItem) -> Result<ValueId, String> {
    if item.select.is_some() {
        let span = item
            .select
            .as_ref()
            .map(|select| select.span)
            .unwrap_or(Span::START);
        return Err(unsupported(span, "subquery in FROM"));
    }
    if item.func_args.is_some() {
        return Err(unsupported(
            item.table
                .as_ref()
                .map(|table| table.span)
                .unwrap_or(Span::START),
            "table-valued function in FROM",
        ));
    }
    if item.not_indexed || item.indexed_by.is_some() {
        return Err(unsupported(
            item.table
                .as_ref()
                .map(|table| table.span)
                .unwrap_or(Span::START),
            "INDEXED BY / NOT INDEXED",
        ));
    }
    if item.db.is_some() {
        return Err(unsupported(
            item.db.as_ref().map(|db| db.span).unwrap_or(Span::START),
            "database-qualified table name",
        ));
    }
    let table = item
        .table
        .as_ref()
        .ok_or_else(|| "malformed SQLite AST: FROM item without a table".to_string())?;
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "table", table.text.to_ascii_lowercase());
    if let Some(alias) = &item.alias {
        put_str(&mut attrs, "alias", &alias.text);
    }
    Ok(add_plan_op(module, block, "std.scan", Vec::new(), attrs))
}

fn is_plain_wildcard(expr: &Expr) -> bool {
    expr.op == EOp::Asterisk
        && expr.left.is_none()
        && expr.right.is_none()
        && expr.args.is_none()
        && expr.select.is_none()
}

fn is_qualified_wildcard(expr: &Expr) -> bool {
    if expr.op != EOp::Dot {
        return false;
    }
    expr.left
        .as_deref()
        .is_some_and(|left| left.op == EOp::Asterisk)
        || expr
            .right
            .as_deref()
            .is_some_and(|right| right.op == EOp::Asterisk)
}

fn non_negative_constant(expr: &Expr, what: &str) -> Result<usize, String> {
    if expr.op != EOp::Integer {
        return Err(unsupported(
            expr.span,
            format!("{what} with a non-integer constant (P3a requires an integer literal)"),
        ));
    }
    let text = expr
        .tok
        .as_ref()
        .ok_or_else(|| malformed(expr, "integer literal without a token"))?;
    text.text.parse::<usize>().map_err(|_| {
        unsupported(
            expr.span,
            format!(
                "{what} integer `{}` is not a non-negative machine integer",
                text.text
            ),
        )
    })
}

// ---------------------------------------------------------------------------
// Expression lowering
// ---------------------------------------------------------------------------

fn lower_expr(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    predicate: bool,
) -> Result<ValueId, String> {
    match expr.op {
        EOp::Id => {
            let tok = expr
                .tok
                .as_ref()
                .ok_or_else(|| malformed(expr, "identifier without a token"))?;
            // SQLite resolves unquoted TRUE/FALSE identifiers as boolean
            // literals when no column shadows them; sltAST does not record
            // quoting, so this is the documented P3a approximation.
            if expr.table.is_none() {
                if tok.text.eq_ignore_ascii_case("true") {
                    return Ok(add_literal(
                        module,
                        block,
                        "bool",
                        Some("true"),
                        expr_type(predicate),
                    ));
                }
                if tok.text.eq_ignore_ascii_case("false") {
                    return Ok(add_literal(
                        module,
                        block,
                        "bool",
                        Some("false"),
                        expr_type(predicate),
                    ));
                }
            }
            lower_column(module, block, std::slice::from_ref(&tok.text), predicate)
        }
        EOp::Column => {
            let tok = expr
                .tok
                .as_ref()
                .ok_or_else(|| malformed(expr, "column reference without a token"))?;
            let mut parts = Vec::with_capacity(2);
            if let Some(table) = &expr.table {
                parts.push(table.text.clone());
            }
            parts.push(tok.text.clone());
            lower_column(module, block, &parts, predicate)
        }
        EOp::Dot => {
            let parts = column_parts(expr)?;
            lower_column(module, block, &parts, predicate)
        }
        EOp::Integer | EOp::Float => {
            let tok = expr
                .tok
                .as_ref()
                .ok_or_else(|| malformed(expr, "numeric literal without a token"))?;
            let mut attrs = Attrs::new();
            put_str(&mut attrs, "kind", "number");
            put_str(&mut attrs, "value", &tok.text);
            put_bool(&mut attrs, "long", false);
            Ok(add_expr_op(
                module,
                block,
                "std.literal",
                Vec::new(),
                attrs,
                expr_type(predicate),
            ))
        }
        EOp::String => {
            let tok = expr
                .tok
                .as_ref()
                .ok_or_else(|| malformed(expr, "string literal without a token"))?;
            Ok(add_literal(
                module,
                block,
                "string",
                Some(&tok.text),
                expr_type(predicate),
            ))
        }
        EOp::Null => Ok(add_literal(
            module,
            block,
            "null",
            None,
            expr_type(predicate),
        )),
        EOp::TrueFalse => {
            let tok = expr
                .tok
                .as_ref()
                .ok_or_else(|| malformed(expr, "boolean literal without a token"))?;
            let value = if tok.text.eq_ignore_ascii_case("true") {
                "true"
            } else if tok.text.eq_ignore_ascii_case("false") {
                "false"
            } else {
                return Err(unsupported(
                    expr.span,
                    format!("boolean literal `{}`", tok.text),
                ));
            };
            Ok(add_literal(
                module,
                block,
                "bool",
                Some(value),
                expr_type(predicate),
            ))
        }
        EOp::Uminus | EOp::Uplus => {
            let inner = expr
                .left
                .as_deref()
                .ok_or_else(|| malformed(expr, "unary operator without an operand"))?;
            let inner = lower_expr(module, block, inner, false)?;
            let mut attrs = Attrs::new();
            put_str(
                &mut attrs,
                "op",
                if expr.op == EOp::Uminus { "-" } else { "+" },
            );
            Ok(add_expr_op(
                module,
                block,
                "std.unary",
                vec![inner],
                attrs,
                expr_type(predicate),
            ))
        }
        EOp::Not => lower_not(module, block, expr),
        EOp::Isnull | EOp::Notnull => {
            let inner = expr
                .left
                .as_deref()
                .ok_or_else(|| malformed(expr, "IS NULL without an operand"))?;
            let inner = lower_expr(module, block, inner, false)?;
            let mut attrs = Attrs::new();
            put_bool(&mut attrs, "negated", expr.op == EOp::Notnull);
            Ok(add_expr_op(
                module,
                block,
                "std.is_null",
                vec![inner],
                attrs,
                Type::Bool,
            ))
        }
        EOp::Eq | EOp::Ne | EOp::Gt | EOp::Ge | EOp::Lt | EOp::Le => {
            lower_binary(module, block, expr, predicate)
        }
        EOp::Plus | EOp::Minus | EOp::Star | EOp::Slash | EOp::Rem | EOp::Concat => {
            lower_binary(module, block, expr, predicate)
        }
        EOp::And | EOp::Or => lower_binary(module, block, expr, predicate),
        EOp::In => lower_in(module, block, expr, false),
        EOp::Between => lower_between(module, block, expr, false),
        EOp::LikeKw => lower_like(module, block, expr, false),
        EOp::Function => lower_function(module, block, expr, predicate),
        other => Err(unsupported(
            expr.span,
            format!("expression operator {} in P3a", other.name()),
        )),
    }
}

fn lower_column(
    module: &mut Module,
    block: BlockId,
    parts: &[String],
    predicate: bool,
) -> Result<ValueId, String> {
    if parts.is_empty() {
        return Err("malformed SQLite AST: empty column reference".to_string());
    }
    let mut attrs = Attrs::new();
    put_len(&mut attrs, "part_len", parts.len());
    for (index, part) in parts.iter().enumerate() {
        put_str(&mut attrs, &format!("part.{index}.value"), part);
    }
    Ok(add_expr_op(
        module,
        block,
        "std.column",
        Vec::new(),
        attrs,
        expr_type(predicate),
    ))
}

fn column_parts(expr: &Expr) -> Result<Vec<String>, String> {
    match expr.op {
        EOp::Id => {
            let tok = expr
                .tok
                .as_ref()
                .ok_or_else(|| malformed(expr, "identifier without a token"))?;
            Ok(vec![tok.text.clone()])
        }
        EOp::Column => {
            let tok = expr
                .tok
                .as_ref()
                .ok_or_else(|| malformed(expr, "column reference without a token"))?;
            let mut parts = Vec::with_capacity(2);
            if let Some(table) = &expr.table {
                parts.push(table.text.clone());
            }
            parts.push(tok.text.clone());
            Ok(parts)
        }
        EOp::Dot => {
            if is_qualified_wildcard(expr) {
                return Err(unsupported(expr.span, "qualified wildcard `table.*` (P3a)"));
            }
            let left = expr
                .left
                .as_deref()
                .ok_or_else(|| malformed(expr, "qualified name without a left part"))?;
            let right = expr
                .right
                .as_deref()
                .ok_or_else(|| malformed(expr, "qualified name without a right part"))?;
            let mut parts = column_parts(left)?;
            parts.extend(column_parts(right)?);
            Ok(parts)
        }
        other => Err(unsupported(
            expr.span,
            format!("{} is not a column reference", other.name()),
        )),
    }
}

fn lower_not(module: &mut Module, block: BlockId, expr: &Expr) -> Result<ValueId, String> {
    let inner = expr
        .left
        .as_deref()
        .ok_or_else(|| malformed(expr, "NOT without an operand"))?;
    // The SQLite grammar wraps `NOT IN`, `NOT BETWEEN` and `NOT LIKE` in a
    // `NOT` node.  Fold it into the operator's `negated` attribute so the
    // lowered expression matches the v1 AST node shape (`InList{negated}` …).
    match inner.op {
        EOp::In => return lower_in(module, block, inner, true),
        EOp::Between => return lower_between(module, block, inner, true),
        EOp::LikeKw => return lower_like(module, block, inner, true),
        _ => {}
    }
    let inner = lower_expr(module, block, inner, false)?;
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "op", "NOT");
    Ok(add_expr_op(
        module,
        block,
        "std.unary",
        vec![inner],
        attrs,
        Type::Bool,
    ))
}

fn lower_binary(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    predicate: bool,
) -> Result<ValueId, String> {
    if matches!(expr.op, EOp::And | EOp::Or) {
        // SQL `AND`/`OR` are associative.  Fold the chain to the right so the
        // lowered SSA matches the v1 plan shape (and stays deterministic)
        // regardless of how the left-recursive SQLite grammar grouped it.
        let mut chain = Vec::new();
        flatten_logic(expr, expr.op, &mut chain);
        return lower_logic_chain(module, block, expr.op, &chain);
    }
    let op = binary_op(expr.op)
        .ok_or_else(|| unsupported(expr.span, format!("binary operator {}", expr.op.name())))?;
    let left = expr
        .left
        .as_deref()
        .ok_or_else(|| malformed(expr, "binary operator without a left operand"))?;
    let right = expr
        .right
        .as_deref()
        .ok_or_else(|| malformed(expr, "binary operator without a right operand"))?;
    let left = lower_expr(module, block, left, false)?;
    let right = lower_expr(module, block, right, false)?;
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "op", op);
    let ty = expr_type(predicate || is_predicate_binary(expr.op));
    Ok(add_expr_op(
        module,
        block,
        "std.binary",
        vec![left, right],
        attrs,
        ty,
    ))
}

fn flatten_logic<'a>(expr: &'a Expr, op: EOp, out: &mut Vec<&'a Expr>) {
    if expr.op == op {
        if let Some(left) = expr.left.as_deref() {
            flatten_logic(left, op, out);
        }
        if let Some(right) = expr.right.as_deref() {
            flatten_logic(right, op, out);
        }
        return;
    }
    out.push(expr);
}

fn lower_logic_chain(
    module: &mut Module,
    block: BlockId,
    op: EOp,
    chain: &[&Expr],
) -> Result<ValueId, String> {
    let text = binary_op(op).expect("AND/OR have registered operator text");
    let mut iter = chain.iter().rev();
    let first = iter
        .next()
        .ok_or_else(|| "malformed SQLite AST: empty boolean chain".to_string())?;
    let mut value = lower_expr(module, block, first, false)?;
    for expr in iter {
        let left = lower_expr(module, block, expr, false)?;
        let mut attrs = Attrs::new();
        put_str(&mut attrs, "op", text);
        value = add_expr_op(
            module,
            block,
            "std.binary",
            vec![left, value],
            attrs,
            Type::Bool,
        );
    }
    Ok(value)
}

fn lower_in(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    negated: bool,
) -> Result<ValueId, String> {
    if expr.select.is_some() {
        return Err(unsupported(expr.span, "IN (SELECT ...) subquery"));
    }
    let inner = expr
        .left
        .as_deref()
        .ok_or_else(|| malformed(expr, "IN without a left operand"))?;
    let list = expr
        .args
        .as_ref()
        .ok_or_else(|| malformed(expr, "IN without a value list"))?;
    if list.items.is_empty() {
        return Err(unsupported(expr.span, "empty IN () list"));
    }
    let mut operands = Vec::with_capacity(list.items.len() + 1);
    operands.push(lower_expr(module, block, inner, false)?);
    for item in &list.items {
        operands.push(lower_expr(module, block, &item.expr, false)?);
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
    expr: &Expr,
    negated: bool,
) -> Result<ValueId, String> {
    let inner = expr
        .left
        .as_deref()
        .ok_or_else(|| malformed(expr, "BETWEEN without a left operand"))?;
    let list = expr
        .args
        .as_ref()
        .ok_or_else(|| malformed(expr, "BETWEEN without bounds"))?;
    if list.items.len() != 2 {
        return Err(malformed(expr, "BETWEEN needs exactly two bounds"));
    }
    let inner = lower_expr(module, block, inner, false)?;
    let low = lower_expr(module, block, &list.items[0].expr, false)?;
    let high = lower_expr(module, block, &list.items[1].expr, false)?;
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

fn lower_like(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    negated: bool,
) -> Result<ValueId, String> {
    // SQLite stores LIKE as an infix function with args [pattern, expr, escape?].
    let list = expr
        .args
        .as_ref()
        .ok_or_else(|| malformed(expr, "LIKE without arguments"))?;
    if list.items.len() != 2 && list.items.len() != 3 {
        return Err(malformed(expr, "LIKE needs a pattern and an expression"));
    }
    let inner = lower_expr(module, block, &list.items[1].expr, false)?;
    let pattern = lower_expr(module, block, &list.items[0].expr, false)?;
    let mut attrs = Attrs::new();
    put_bool(&mut attrs, "negated", negated);
    put_bool(&mut attrs, "any", false);
    if let Some(escape) = list.items.get(2) {
        let tok = escape
            .expr
            .tok
            .as_ref()
            .ok_or_else(|| malformed(&escape.expr, "LIKE ESCAPE without a token"))?;
        if escape.expr.op != EOp::String {
            return Err(unsupported(
                escape.expr.span,
                "LIKE ESCAPE with a non-string constant",
            ));
        }
        put_str(&mut attrs, "escape", &tok.text);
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

fn lower_function(
    module: &mut Module,
    block: BlockId,
    expr: &Expr,
    predicate: bool,
) -> Result<ValueId, String> {
    if expr.window.is_some() {
        return Err(unsupported(expr.span, "window function (OVER)"));
    }
    if expr.filter.is_some() {
        return Err(unsupported(expr.span, "aggregate FILTER (WHERE ...)"));
    }
    let name = expr
        .tok
        .as_ref()
        .ok_or_else(|| malformed(expr, "function call without a name"))?;
    let lower = name.text.to_ascii_lowercase();
    let aggregate = is_supported_aggregate(&lower);
    if !aggregate {
        if is_unmodelled_aggregate(&lower) {
            return Err(unsupported(
                expr.span,
                format!(
                    "aggregate function `{}` (not modelled by the v1 aggregate plan)",
                    name.text
                ),
            ));
        }
        if expr.distinct {
            return Err(unsupported(expr.span, "DISTINCT function arguments"));
        }
    }
    let empty = ExprList::default();
    let args = expr.args.as_ref().unwrap_or(&empty);

    let mut attrs = Attrs::new();
    put_len(&mut attrs, "name_len", 1);
    put_str(&mut attrs, "name.0.value", &name.text);
    put_str(&mut attrs, "args_style", "list");
    if expr.distinct {
        put_str(&mut attrs, "duplicate_treatment", "distinct");
    }
    // `f(*)` is an empty argument list in sltAST; the marker lowers to the
    // typed `wildcard` argument kind that `ssa_bridge` decodes back to
    // `FunctionArgExpr::Wildcard` (so the projection keeps `count(*)`).
    let star = aggregate
        && (expr.num == Some(1)
            || (args.items.len() == 1 && args.items[0].expr.op == EOp::Asterisk));
    put_len(&mut attrs, "args_len", if star { 1 } else { args.items.len() });
    let mut operands = Vec::with_capacity(args.items.len());
    if star {
        if expr.distinct {
            return Err(unsupported(expr.span, "DISTINCT with `*` aggregate argument"));
        }
        put_str(&mut attrs, "args.0.kind", "wildcard");
    } else {
        for (index, arg) in args.items.iter().enumerate() {
            if arg.sorter_ref {
                return Err(unsupported(
                    arg.expr.span,
                    "ORDER BY inside a function call",
                ));
            }
            if arg.expr.op == EOp::Asterisk {
                return Err(unsupported(
                    arg.expr.span,
                    format!("`*` argument to function `{}`", name.text),
                ));
            }
            put_str(&mut attrs, &format!("args.{index}.kind"), "expr");
            operands.push(lower_expr(module, block, &arg.expr, false)?);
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

fn binary_op(op: EOp) -> Option<&'static str> {
    Some(match op {
        EOp::Eq => "=",
        EOp::Ne => "<>",
        EOp::Gt => ">",
        EOp::Ge => ">=",
        EOp::Lt => "<",
        EOp::Le => "<=",
        EOp::Plus => "+",
        EOp::Minus => "-",
        EOp::Star => "*",
        EOp::Slash => "/",
        EOp::Rem => "%",
        EOp::Concat => "||",
        EOp::And => "AND",
        EOp::Or => "OR",
        _ => return None,
    })
}

fn is_predicate_binary(op: EOp) -> bool {
    matches!(
        op,
        EOp::Eq | EOp::Ne | EOp::Gt | EOp::Ge | EOp::Lt | EOp::Le | EOp::And | EOp::Or
    )
}

// ---------------------------------------------------------------------------
// SSA construction helpers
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

fn add_literal(
    module: &mut Module,
    block: BlockId,
    kind: &str,
    value: Option<&str>,
    ty: Type,
) -> ValueId {
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "kind", kind);
    if let Some(value) = value {
        put_str(&mut attrs, "value", value);
    }
    add_expr_op(module, block, "std.literal", Vec::new(), attrs, ty)
}

/// Boolean true constant used as the `ON` predicate of unconstrained joins
/// (comma, `CROSS JOIN`, bare `JOIN`).  Lowered as `std.const` because there is
/// no SQL text behind it (unlike `std.literal`).
fn add_bool_const(module: &mut Module, block: BlockId, value: bool) -> ValueId {
    let mut attrs = Attrs::new();
    put_str(&mut attrs, "kind", "bool");
    put_str(&mut attrs, "value", if value { "true" } else { "false" });
    add_expr_op(module, block, "std.const", Vec::new(), attrs, Type::Bool)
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

fn put_strings(attrs: &mut Attrs, prefix: &str, values: &[String]) {
    put_len(attrs, &format!("{prefix}_len"), values.len());
    for (index, value) in values.iter().enumerate() {
        put_str(attrs, &format!("{prefix}.{index}"), value);
    }
}
