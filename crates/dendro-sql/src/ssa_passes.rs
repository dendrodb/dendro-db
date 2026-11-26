//! P2a SSA rewrite: filter conjunct ordering.
//!
//! This is the SSA counterpart of [`crate::optimize::rewrite_filter_order`].
//! For every `std.filter` it flattens the `AND` tree (`std.binary` with
//! `op = "AND"`, looking through `std.nested` parentheses exactly like
//! `split_conjuncts`), ranks the conjuncts by cost, and rebuilds a
//! left-associative `AND` chain with new `std.binary` ops:
//!
//! | rank | conjunct shape |
//! |---|---|
//! | 0 | equality (`std.binary` `op = "="`) |
//! | 1 | range (`>`, `>=`, `<`, `<=`) |
//! | 2 | `std.is_null` (`IS NULL` / `IS NOT NULL`) |
//! | 3 | everything else |
//!
//! Equal ranks keep their original relative order.  Conjunct values themselves
//! are reused; only the `AND` spine is rebuilt.  The old expression ops remain
//! in the arena as dead code until P2b adds DCE.  New ops are inserted before
//! the filter in the block op list so SSA dominance (including the verifier's
//! intra-block rule) still holds.
//!
//! P2b adds [`InListRewritePass`], the SSA counterpart of
//! [`crate::optimize::rewrite_in_list`]:
//!
//! - `x IN (v)` with one numeric constant becomes `x = v`;
//! - a short run of consecutive integers becomes `x >= lo AND x <= hi`;
//! - everything else (non-numeric, empty, non-consecutive, `NOT IN`,
//!   negative literals, parenthesized list items) is left untouched.
//!
//! The expression graph is a DAG: a shared value is rewritten once and all of
//! its uses are redirected to the replacement.  New ops are inserted in front
//! of the replaced `std.in_list` op (which stays behind as dead code until DCE)
//! so every new use is dominated; existing `std.binary`/`std.nested` ops are
//! updated in place.
//!
//! P2c adds [`EqCopyPass`], the SSA counterpart of
//! [`crate::optimize::rewrite_eq_copy`]:
//!
//! - only `std.join` with `kind = "inner"` is considered;
//! - equality keys are the `col = col` conjuncts of the `on` `AND` tree whose
//!   first identifier on each side is a dotted compound identifier;
//! - copyable predicates are `col >= / <= / = <i64>` conjuncts of a leaf
//!   `Filter{Scan}` (reverse constants such as `5 <= a.x` flip the operator);
//! - each predicate is copied to the other join side (l→r then r→l per key),
//!   rewriting the column to the last segment of the other side's identifier;
//!   a target filter gets the predicate `AND`ed onto its existing predicate,
//!   a bare `std.scan` target is wrapped in a new `std.filter`;
//! - every other shape is a no-op, exactly like the defensive legacy arms.
//!
//! The legacy `Plan` rewrite in [`crate::optimize`] stays the default path; these
//! passes are exercised side-by-side by the differential tests.

use std::collections::{BTreeMap, BTreeSet};

use dendro_ir::{Attr, BlockId, Module, OpId, Operation, Pass, Type, ValueDef, ValueId};
use sqlparser::ast::Expr;

use crate::ssa_bridge::expr_from_ssa;

const FILTER_OP: &str = "std.filter";
const BINARY_OP: &str = "std.binary";
const NESTED_OP: &str = "std.nested";
const IS_NULL_OP: &str = "std.is_null";
const AND: &str = "AND";

const IN_LIST_OP: &str = "std.in_list";
const LITERAL_OP: &str = "std.literal";
const COLUMN_OP: &str = "std.column";
const SCAN_OP: &str = "std.scan";
const PROJECT_OP: &str = "std.project";
const SORT_OP: &str = "std.sort";
const JOIN_OP: &str = "std.join";
const SEMI_JOIN_OP: &str = "std.semi_join";
const AGGREGATE_OP: &str = "std.aggregate";
/// Marker attribute for typed expression operands on `std.aggregate`; see
/// `dendro_sql::ssa_bridge`.
const SSA_EXPR_LAYOUT: &str = "ssa";
/// Type of a non-boolean scalar expression value (`!expr`).
const EXPR_TYPE: &str = "expr";
/// Type of a relational plan value (`!plan`).
const PLAN_TYPE: &str = "plan";

/// SSA pass that reorders conjuncts inside every `std.filter`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FilterOrderPass;

impl FilterOrderPass {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for FilterOrderPass {
    fn name(&self) -> &str {
        "std.filter-order"
    }

    fn run(&mut self, module: &mut Module) -> Result<(), String> {
        reorder_filter_conjuncts(module)
    }
}

/// Reorder every `std.filter` predicate in `module`.
///
/// Returns an explicit error for malformed binary/nested/filter ops instead of
/// guessing.  The caller is expected to run the SSA verifier afterwards
/// ([`dendro_ir::PassManager`] does this automatically).
pub fn reorder_filter_conjuncts(module: &mut Module) -> Result<(), String> {
    let mut filters = Vec::new();
    for (block_index, block) in module.blocks.iter().enumerate() {
        for &op_id in &block.ops {
            let op = module
                .ops
                .get(op_id.0 as usize)
                .ok_or_else(|| format!("block {block_index}: op {} is out of range", op_id.0))?;
            if op.name == FILTER_OP {
                filters.push((BlockId(block_index as u32), op_id));
            }
        }
    }
    for (block, filter) in filters {
        reorder_one_filter(module, block, filter)?;
    }
    Ok(())
}

fn reorder_one_filter(module: &mut Module, block: BlockId, filter: OpId) -> Result<(), String> {
    let filter_op = module
        .ops
        .get(filter.0 as usize)
        .ok_or_else(|| format!("`{FILTER_OP}` op {} is out of range", filter.0))?;
    if filter_op.operands.len() != 2 {
        return Err(format!(
            "`{FILTER_OP}` op {} has {} operands; expected 2 (input, predicate)",
            filter.0,
            filter_op.operands.len()
        ));
    }
    let predicate = filter_op.operands[1];

    let mut conjuncts = Vec::new();
    let mut visiting = BTreeSet::new();
    split_conjuncts(module, predicate, &mut conjuncts, &mut visiting)?;
    if conjuncts.len() < 2 {
        // Matches the legacy pass: a single conjunct (including a parenthesized
        // one) is left untouched, so `Nested(x)` is not silently unwrapped.
        return Ok(());
    }

    let mut ranked: Vec<(u8, usize, ValueId)> = conjuncts
        .into_iter()
        .enumerate()
        .map(|(index, value)| Ok((rank(module, value)?, index, value)))
        .collect::<Result<_, String>>()?;
    ranked.sort_by_key(|(rank, index, _)| (*rank, *index));

    let mut new_ops = Vec::with_capacity(ranked.len().saturating_sub(1));
    let mut acc = ranked[0].2;
    for (_, _, conjunct) in ranked.into_iter().skip(1) {
        let (op, results) = module.add_op(
            block,
            BINARY_OP,
            vec![acc, conjunct],
            vec![Type::Bool],
            and_attrs(),
            Vec::new(),
        );
        new_ops.push(op);
        acc = results[0];
    }

    module
        .ops
        .get_mut(filter.0 as usize)
        .ok_or_else(|| format!("`{FILTER_OP}` op {} is out of range", filter.0))?
        .operands[1] = acc;
    insert_ops_before(module, block, filter, &new_ops)
}

/// Flatten a conjunction into leaf values.  Mirrors `split_conjuncts`: `AND`
/// is associative here and `Nested` parentheses are transparent; `OR` and every
/// other op stay atomic.
fn split_conjuncts(
    module: &Module,
    value: ValueId,
    out: &mut Vec<ValueId>,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<(), String> {
    if !visiting.insert(value) {
        return Err(format!(
            "cycle while splitting conjuncts at value %{}",
            value.0
        ));
    }
    let result = split_conjuncts_inner(module, value, out, visiting);
    visiting.remove(&value);
    result
}

fn split_conjuncts_inner(
    module: &Module,
    value: ValueId,
    out: &mut Vec<ValueId>,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<(), String> {
    let Some(op) = defining_op(module, value)? else {
        out.push(value);
        return Ok(());
    };
    match op.name.as_str() {
        BINARY_OP if is_and(op)? => {
            let left = operand(op, 0)?;
            let right = operand(op, 1)?;
            split_conjuncts(module, left, out, visiting)?;
            split_conjuncts(module, right, out, visiting)?;
            Ok(())
        }
        NESTED_OP => {
            let inner = operand(op, 0)?;
            split_conjuncts(module, inner, out, visiting)
        }
        _ => {
            out.push(value);
            Ok(())
        }
    }
}

fn rank(module: &Module, value: ValueId) -> Result<u8, String> {
    let Some(op) = defining_op(module, value)? else {
        return Ok(3);
    };
    match op.name.as_str() {
        BINARY_OP => match binary_op_text(op)? {
            "=" => Ok(0),
            ">" | ">=" | "<" | "<=" => Ok(1),
            _ => Ok(3),
        },
        IS_NULL_OP => Ok(2),
        NESTED_OP => rank(module, operand(op, 0)?),
        _ => Ok(3),
    }
}

fn is_and(op: &Operation) -> Result<bool, String> {
    Ok(binary_op_text(op)? == AND)
}

fn binary_op_text(op: &Operation) -> Result<&str, String> {
    match op.attrs.get("op") {
        Some(Attr::Str(text)) => Ok(text),
        Some(other) => Err(format!(
            "`{BINARY_OP}` op has a non-string `op` attribute: {other:?}"
        )),
        None => Err(format!("`{BINARY_OP}` op is missing the `op` attribute")),
    }
}

fn operand(op: &Operation, index: usize) -> Result<ValueId, String> {
    op.operands.get(index).copied().ok_or_else(|| {
        format!(
            "`{}` op has {} operands but operand {index} is required",
            op.name,
            op.operands.len()
        )
    })
}

fn defining_op(module: &Module, value: ValueId) -> Result<Option<&Operation>, String> {
    let value_ref = module
        .values
        .get(value.0 as usize)
        .ok_or_else(|| format!("value %{} is out of range", value.0))?;
    match value_ref.def {
        ValueDef::Op { op, .. } => module
            .ops
            .get(op.0 as usize)
            .map(Some)
            .ok_or_else(|| format!("value %{} references op {} out of range", value.0, op.0)),
        // Block arguments are valid leaves (the filter may be in a future
        // multi-block function); they simply cannot be split or ranked.
        ValueDef::BlockArg { .. } => Ok(None),
    }
}

fn and_attrs() -> BTreeMap<String, Attr> {
    BTreeMap::from([("op".to_string(), Attr::Str(AND.to_string()))])
}

/// `Module::add_op` appends to the block; move the newly built `AND` spine in
/// front of the filter so its operands dominate the use under the verifier's
/// intra-block rule.  The block terminator stays last.
fn insert_ops_before(
    module: &mut Module,
    block: BlockId,
    target: OpId,
    new_ops: &[OpId],
) -> Result<(), String> {
    let block_ref = module
        .blocks
        .get_mut(block.0 as usize)
        .ok_or_else(|| format!("block {} is out of range", block.0))?;
    block_ref
        .ops
        .retain(|op| !new_ops.iter().any(|new_op| new_op == op));
    let position = block_ref
        .ops
        .iter()
        .position(|op| *op == target)
        .ok_or_else(|| format!("op {:?} is not in block {}", target, block.0))?;
    block_ref
        .ops
        .splice(position..position, new_ops.iter().copied());
    Ok(())
}

// ---------------------------------------------------------------------------
// P2b: IN-list rewrite
// ---------------------------------------------------------------------------

/// SSA pass that rewrites/keeps `IN` lists in every plan expression position.
#[derive(Clone, Copy, Debug, Default)]
pub struct InListRewritePass;

impl InListRewritePass {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for InListRewritePass {
    fn name(&self) -> &str {
        "std.in-list"
    }

    fn run(&mut self, module: &mut Module) -> Result<(), String> {
        rewrite_in_lists(module)
    }
}

/// Rewrite `std.in_list` operands in the same positions the legacy
/// `rewrite_in_list_walk` visits: filter predicate, project expressions, join
/// `on`, semi-join key, aggregate group keys and sort keys.
///
/// As in v1, aggregate call arguments and window call expressions are not
/// touched (the legacy walk only rewrites aggregate `keys` and ignores window
/// expressions).  Attribute-encoded P1b aggregate modules have no expression
/// operands and are skipped.
///
/// Malformed ops (wrong arity, missing/non-bool `negated`, missing numeric
/// literal attributes) are an explicit error rather than a silent keep.
pub fn rewrite_in_lists(module: &mut Module) -> Result<(), String> {
    let mut slots = Vec::new();
    for (block_index, block) in module.blocks.iter().enumerate() {
        let block_id = BlockId(block_index as u32);
        for &op_id in &block.ops {
            let op = module
                .ops
                .get(op_id.0 as usize)
                .ok_or_else(|| format!("block {block_index}: op {} is out of range", op_id.0))?;
            for slot in expression_slots(op)? {
                slots.push((block_id, op_id, slot));
            }
        }
    }

    let mut rewriter = InListRewriter {
        module,
        memo: BTreeMap::new(),
        visiting: BTreeSet::new(),
    };
    for (block, op_id, slot) in slots {
        let value = rewriter
            .module
            .ops
            .get(op_id.0 as usize)
            .and_then(|op| op.operands.get(slot).copied())
            .ok_or_else(|| format!("op {} operand slot {slot} is out of range", op_id.0))?;
        let rewritten = rewriter.rewrite_value(block, value)?;
        if rewritten != value {
            rewriter.set_operand(op_id, slot, rewritten)?;
        }
    }
    Ok(())
}

/// Operand indexes that hold scalar expressions for one plan op.
fn expression_slots(op: &Operation) -> Result<Vec<usize>, String> {
    match op.name.as_str() {
        FILTER_OP => {
            require_operand_count(op, 2)?;
            Ok(vec![1])
        }
        JOIN_OP | SEMI_JOIN_OP => {
            require_operand_count(op, 3)?;
            Ok(vec![2])
        }
        PROJECT_OP | SORT_OP => Ok((1..op.operands.len()).collect()),
        AGGREGATE_OP => match op.attrs.get("expr_layout") {
            None => Ok(Vec::new()),
            Some(Attr::Str(layout)) if layout == SSA_EXPR_LAYOUT => {
                let keys_len = match op.attrs.get("keys_len") {
                    Some(Attr::Int(raw)) if *raw >= 0 => *raw as usize,
                    Some(other) => {
                        return Err(format!(
                            "`{AGGREGATE_OP}` op has a non-negative-integer `keys_len` \
                             attribute expected, got {other:?}"
                        ));
                    }
                    None => {
                        return Err(format!(
                            "`{AGGREGATE_OP}` op with expression SSA layout is missing `keys_len`"
                        ));
                    }
                };
                if 1 + keys_len > op.operands.len() {
                    return Err(format!(
                        "`{AGGREGATE_OP}` op declares {keys_len} group key(s) but has only \
                         {} operand(s) after the input",
                        op.operands.len() - 1
                    ));
                }
                Ok((1..1 + keys_len).collect())
            }
            Some(other) => Err(format!(
                "`{AGGREGATE_OP}` op has an unsupported `expr_layout` attribute: {other:?}"
            )),
        },
        _ => Ok(Vec::new()),
    }
}

fn require_operand_count(op: &Operation, count: usize) -> Result<(), String> {
    if op.operands.len() == count {
        Ok(())
    } else {
        Err(format!(
            "`{}` op has {} operands; expected {count}",
            op.name,
            op.operands.len()
        ))
    }
}

/// Per-run rewrite state: memoized values (a shared DAG node is handled once)
/// and the cycle guard used while descending into binary/nested ops.
struct InListRewriter<'a> {
    module: &'a mut Module,
    memo: BTreeMap<ValueId, ValueId>,
    visiting: BTreeSet<ValueId>,
}

impl InListRewriter<'_> {
    /// Rewrite the expression graph rooted at `value` and return the value that
    /// should replace it.  Mirrors `rewrite_in_expr` exactly:
    ///
    /// - `std.binary` (any operator, including `AND`/`OR`) and `std.nested`
    ///   recurse into their operands and are updated in place;
    /// - `std.in_list` is matched only when not negated, and its operands are
    ///   **not** recursed into (the legacy arm clones `expr` and `list`);
    /// - every other op is an atomic leaf.
    fn rewrite_value(&mut self, block: BlockId, value: ValueId) -> Result<ValueId, String> {
        if let Some(&rewritten) = self.memo.get(&value) {
            return Ok(rewritten);
        }
        let Some((op_id, name, operands)) = self.def_of(value)? else {
            // Block arguments are leaves; they cannot be an IN list.
            return Ok(value);
        };
        match name.as_str() {
            BINARY_OP => {
                self.require_arity(op_id, 2)?;
                self.rewrite_children(block, op_id, value, &operands)?;
                Ok(value)
            }
            NESTED_OP => {
                self.require_arity(op_id, 1)?;
                self.rewrite_children(block, op_id, value, &operands)?;
                Ok(value)
            }
            IN_LIST_OP => self.rewrite_in_list(value),
            _ => {
                self.memo.insert(value, value);
                Ok(value)
            }
        }
    }

    /// Recurse into every operand of a binary/nested op, updating the operands
    /// in place.  The op's own result value is unchanged, so all existing uses
    /// keep dominating correctly.
    fn rewrite_children(
        &mut self,
        block: BlockId,
        op_id: OpId,
        value: ValueId,
        operands: &[ValueId],
    ) -> Result<(), String> {
        if !self.visiting.insert(value) {
            return Err(format!(
                "cycle while rewriting IN list at value %{}",
                value.0
            ));
        }
        let result: Result<(), String> = (|| {
            for (index, &operand) in operands.iter().enumerate() {
                let new_value = self.rewrite_value(block, operand)?;
                if new_value != operand {
                    self.module
                        .ops
                        .get_mut(op_id.0 as usize)
                        .ok_or_else(|| format!("op {} is out of range", op_id.0))?
                        .operands[index] = new_value;
                }
            }
            Ok(())
        })();
        self.visiting.remove(&value);
        result?;
        self.memo.insert(value, value);
        Ok(())
    }

    fn rewrite_in_list(&mut self, value: ValueId) -> Result<ValueId, String> {
        let Some((op_id, _, operands)) = self.def_of(value)? else {
            return Ok(value);
        };
        let op = self
            .module
            .ops
            .get(op_id.0 as usize)
            .ok_or_else(|| format!("op {} is out of range", op_id.0))?;
        let negated = match op.attrs.get("negated") {
            Some(Attr::Bool(negated)) => *negated,
            Some(other) => {
                return Err(format!(
                    "`{IN_LIST_OP}` op has a non-bool `negated` attribute: {other:?}"
                ));
            }
            None => {
                return Err(format!(
                    "`{IN_LIST_OP}` op is missing the `negated` attribute"
                ));
            }
        };
        if negated {
            // Matches the legacy arm, which only rewrites positive lists and
            // does not descend into the target expression or list items.
            self.memo.insert(value, value);
            return Ok(value);
        }
        let Some((&expr, items)) = operands.split_first() else {
            return Err(format!(
                "`{IN_LIST_OP}` op {} has no expression operand",
                op_id.0
            ));
        };

        let mut consts = Vec::with_capacity(items.len());
        for &item in items {
            match self.numeric_literal(item)? {
                Some(number) => consts.push(number),
                None => {
                    // Non-numeric list item: keep the whole IN list unchanged.
                    self.memo.insert(value, value);
                    return Ok(value);
                }
            }
        }
        if consts.is_empty() {
            self.memo.insert(value, value);
            return Ok(value);
        }

        let replacement = if consts.len() == 1 {
            let block = self.block_of_op(op_id)?;
            let (literal_op, literal) = self.add_literal(block, consts[0])?;
            let (eq_op, eq) = self.add_binary(block, expr, "=", literal)?;
            insert_ops_before(self.module, block, op_id, &[literal_op, eq_op])?;
            eq
        } else {
            let mut sorted = consts;
            sorted.sort_unstable();
            let consecutive = sorted
                .windows(2)
                .all(|pair| pair[0].checked_add(1) == Some(pair[1]));
            if !consecutive {
                self.memo.insert(value, value);
                return Ok(value);
            }
            let (lo, hi) = (sorted[0], sorted[sorted.len() - 1]);
            let block = self.block_of_op(op_id)?;
            let (lo_op, lo_value) = self.add_literal(block, lo)?;
            let (hi_op, hi_value) = self.add_literal(block, hi)?;
            let (ge_op, ge) = self.add_binary(block, expr, ">=", lo_value)?;
            let (le_op, le) = self.add_binary(block, expr, "<=", hi_value)?;
            let (and_op, and) = self.add_binary(block, ge, AND, le)?;
            insert_ops_before(
                self.module,
                block,
                op_id,
                &[lo_op, hi_op, ge_op, le_op, and_op],
            )?;
            and
        };

        // The IN value is a pure expression definition: redirect every use to
        // the replacement.  New ops were inserted before the (now dead)
        // `std.in_list`, so the replacement dominates all of its uses.
        self.replace_uses(value, replacement);
        self.memo.insert(value, replacement);
        Ok(replacement)
    }

    /// A list item counts as a constant only when it is a plain numeric
    /// `std.literal` whose text parses as `i64` — the same filter the legacy
    /// code applies to `Value::Number` items (negation, parentheses and
    /// non-integer numbers therefore disable the rewrite).
    fn numeric_literal(&self, value: ValueId) -> Result<Option<i64>, String> {
        let Some((op_id, name, _)) = self.def_of(value)? else {
            return Ok(None);
        };
        if name != LITERAL_OP {
            return Ok(None);
        }
        let op = self
            .module
            .ops
            .get(op_id.0 as usize)
            .ok_or_else(|| format!("op {} is out of range", op_id.0))?;
        let kind = match op.attrs.get("kind") {
            Some(Attr::Str(kind)) => kind,
            Some(other) => {
                return Err(format!(
                    "`{LITERAL_OP}` op has a non-string `kind` attribute: {other:?}"
                ));
            }
            None => return Err(format!("`{LITERAL_OP}` op is missing the `kind` attribute")),
        };
        if kind != "number" {
            return Ok(None);
        }
        let text = match op.attrs.get("value") {
            Some(Attr::Str(text)) => text,
            Some(other) => {
                return Err(format!(
                    "`{LITERAL_OP}` op has a non-string `value` attribute: {other:?}"
                ));
            }
            None => {
                return Err(format!(
                    "`{LITERAL_OP}` op is missing the `value` attribute"
                ));
            }
        };
        Ok(text.parse::<i64>().ok())
    }

    fn add_literal(&mut self, block: BlockId, number: i64) -> Result<(OpId, ValueId), String> {
        let attrs = BTreeMap::from([
            ("kind".to_string(), Attr::Str("number".to_string())),
            ("value".to_string(), Attr::Str(number.to_string())),
            ("long".to_string(), Attr::Bool(false)),
        ]);
        let (op_id, results) = self.module.add_op(
            block,
            LITERAL_OP,
            Vec::new(),
            vec![Type::Other(EXPR_TYPE.to_string())],
            attrs,
            Vec::new(),
        );
        let value = single_result(op_id, results)?;
        self.memo.insert(value, value);
        Ok((op_id, value))
    }

    fn add_binary(
        &mut self,
        block: BlockId,
        lhs: ValueId,
        op_text: &str,
        rhs: ValueId,
    ) -> Result<(OpId, ValueId), String> {
        let attrs = BTreeMap::from([("op".to_string(), Attr::Str(op_text.to_string()))]);
        let (op_id, results) = self.module.add_op(
            block,
            BINARY_OP,
            vec![lhs, rhs],
            vec![Type::Bool],
            attrs,
            Vec::new(),
        );
        let value = single_result(op_id, results)?;
        self.memo.insert(value, value);
        Ok((op_id, value))
    }

    fn replace_uses(&mut self, from: ValueId, to: ValueId) {
        for op in &mut self.module.ops {
            for operand in &mut op.operands {
                if *operand == from {
                    *operand = to;
                }
            }
        }
    }

    fn set_operand(&mut self, op_id: OpId, slot: usize, value: ValueId) -> Result<(), String> {
        let operand = self
            .module
            .ops
            .get_mut(op_id.0 as usize)
            .and_then(|op| op.operands.get_mut(slot))
            .ok_or_else(|| format!("op {} operand slot {slot} is out of range", op_id.0))?;
        *operand = value;
        Ok(())
    }

    fn require_arity(&self, op_id: OpId, count: usize) -> Result<(), String> {
        let op = self
            .module
            .ops
            .get(op_id.0 as usize)
            .ok_or_else(|| format!("op {} is out of range", op_id.0))?;
        require_operand_count(op, count)
    }

    fn block_of_op(&self, op_id: OpId) -> Result<BlockId, String> {
        self.module
            .blocks
            .iter()
            .position(|block| block.ops.contains(&op_id))
            .map(|index| BlockId(index as u32))
            .ok_or_else(|| format!("op {} does not belong to any block", op_id.0))
    }

    /// Value definition as owned parts, so recursive calls can take `&mut self`.
    fn def_of(&self, value: ValueId) -> Result<Option<(OpId, String, Vec<ValueId>)>, String> {
        let value_ref = self
            .module
            .values
            .get(value.0 as usize)
            .ok_or_else(|| format!("value %{} is out of range", value.0))?;
        match value_ref.def {
            ValueDef::Op { op, .. } => {
                let operation = self.module.ops.get(op.0 as usize).ok_or_else(|| {
                    format!("value %{} references op {} out of range", value.0, op.0)
                })?;
                Ok(Some((
                    op,
                    operation.name.clone(),
                    operation.operands.clone(),
                )))
            }
            ValueDef::BlockArg { .. } => Ok(None),
        }
    }
}

fn single_result(op_id: OpId, mut results: Vec<ValueId>) -> Result<ValueId, String> {
    if results.len() != 1 {
        return Err(format!(
            "newly built op {} produced {} results; expected 1",
            op_id.0,
            results.len()
        ));
    }
    Ok(results.remove(0))
}

// ---------------------------------------------------------------------------
// P2c: equality-join predicate copy
// ---------------------------------------------------------------------------

/// SSA pass that copies single-table range/equality predicates across the
/// equality keys of an inner join.
#[derive(Clone, Copy, Debug, Default)]
pub struct EqCopyPass;

impl EqCopyPass {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for EqCopyPass {
    fn name(&self) -> &str {
        "std.eq-copy"
    }

    fn run(&mut self, module: &mut Module) -> Result<(), String> {
        copy_eq_predicates(module)
    }
}

/// One `(qualified column, operator, i64 constant)` predicate extracted from a
/// leaf `Filter{Scan}`, mirroring the legacy `CopyablePred`.
#[derive(Debug, Clone)]
struct CopyablePred {
    /// Lowercased `table.column` path, exactly like the legacy collector.
    col: String,
    /// `">="`, `"<="` or `"="` only.
    op: &'static str,
    val: i64,
}

/// Identity of one injected comparison: target filter, rewritten column,
/// operator and constant.  The stored join lets a repeated conjunct from the
/// *same* join through (the legacy code injects every matching source row) while
/// suppressing the same comparison arriving from a second join that shares the
/// target filter in the DAG (legacy `Plan` trees never share, so they cannot
/// express this case).
type InjectedKey = (OpId, String, &'static str, i64);

/// Copy equality-join predicates in every block.  Joins are visited in block
/// order, which is a topological (children-before-parents) order for both the
/// tree-shaped lowering and general DAGs, matching the legacy post-order walk.
///
/// Malformed join/binary/column/literal ops are explicit errors; shapes the
/// legacy pass treats defensively as no-ops (non-inner joins, non-equality
/// `on`, bare identifiers, non-leaf filters, non-i64 literals) are no-ops here
/// too.
pub fn copy_eq_predicates(module: &mut Module) -> Result<(), String> {
    let mut joins = Vec::new();
    for (block_index, block) in module.blocks.iter().enumerate() {
        for &op_id in &block.ops {
            let op = module
                .ops
                .get(op_id.0 as usize)
                .ok_or_else(|| format!("block {block_index}: op {} is out of range", op_id.0))?;
            if op.name == JOIN_OP {
                joins.push(op_id);
            }
        }
    }

    let mut injected: BTreeMap<InjectedKey, OpId> = BTreeMap::new();
    for join in joins {
        copy_one_join(module, join, &mut injected)?;
    }
    Ok(())
}

fn copy_one_join(
    module: &mut Module,
    join: OpId,
    injected: &mut BTreeMap<InjectedKey, OpId>,
) -> Result<(), String> {
    let (kind, on, mut left, mut right) = {
        let op = module
            .ops
            .get(join.0 as usize)
            .ok_or_else(|| format!("`{JOIN_OP}` op {} is out of range", join.0))?;
        require_operand_count(op, 3)?;
        let kind = match op.attrs.get("kind") {
            Some(Attr::Str(kind)) => kind.clone(),
            Some(other) => {
                return Err(format!(
                    "`{JOIN_OP}` op {} has a non-string `kind` attribute: {other:?}",
                    join.0
                ));
            }
            None => {
                return Err(format!(
                    "`{JOIN_OP}` op {} is missing the `kind` attribute",
                    join.0
                ));
            }
        };
        (kind, op.operands[2], op.operands[0], op.operands[1])
    };
    if kind != "inner" {
        return Ok(());
    }

    let pairs = extract_eq_pairs(module, on)?;
    if pairs.is_empty() {
        return Ok(());
    }
    // Both sides are sampled once, before any injection, exactly like the
    // legacy `try_eq_copy` (an injected predicate never feeds the other
    // direction of the same join).
    let left_preds = extract_copyable(module, left)?;
    let right_preds = extract_copyable(module, right)?;

    for (left_id, right_id) in &pairs {
        for pred in &left_preds {
            if pred.col != *left_id {
                continue;
            }
            let next = inject_copy(module, right, right_id, pred, join, injected)?;
            if next != right {
                set_operand(module, join, 1, next)?;
                right = next;
            }
        }
        for pred in &right_preds {
            if pred.col != *right_id {
                continue;
            }
            let next = inject_copy(module, left, left_id, pred, join, injected)?;
            if next != left {
                set_operand(module, join, 0, next)?;
                left = next;
            }
        }
    }
    Ok(())
}

/// Equality keys of the `on` expression.  Mirrors the legacy walk: only `AND`
/// nodes are traversed (parentheses and `OR` are opaque) and only `=` nodes
/// contribute a pair.  For each side the **first** column reference is used,
/// and the pair is kept only when both first references are dotted
/// (qualified) names.
fn extract_eq_pairs(module: &Module, on: ValueId) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    let mut visiting = BTreeSet::new();
    walk_eq_pairs(module, on, &mut out, &mut visiting)?;
    Ok(out)
}

fn walk_eq_pairs(
    module: &Module,
    value: ValueId,
    out: &mut Vec<(String, String)>,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<(), String> {
    if !visiting.insert(value) {
        return Err(format!(
            "cycle while collecting equality-join keys at value %{}",
            value.0
        ));
    }
    let result = (|| {
        let Some(op) = defining_op(module, value)? else {
            return Ok(());
        };
        if op.name != BINARY_OP {
            return Ok(());
        }
        match binary_op_text(op)? {
            AND => {
                let left = operand(op, 0)?;
                let right = operand(op, 1)?;
                walk_eq_pairs(module, left, out, visiting)?;
                walk_eq_pairs(module, right, out, visiting)?;
            }
            "=" => {
                let left = operand(op, 0)?;
                let right = operand(op, 1)?;
                let left = first_column(module, left, &mut BTreeSet::new())?;
                let right = first_column(module, right, &mut BTreeSet::new())?;
                if let (Some(left), Some(right)) = (left, right) {
                    if left.contains('.') && right.contains('.') {
                        out.push((left, right));
                    }
                }
            }
            _ => {}
        }
        Ok(())
    })();
    visiting.remove(&value);
    result
}

/// First column reference in expression pre-order, lowercased and dot-joined.
/// The operand order of every P1c-2 expression op matches the `sqlparser::ast`
/// field order, so this reproduces `expr_idents_pub`'s first element.
fn first_column(
    module: &Module,
    value: ValueId,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<Option<String>, String> {
    if !visiting.insert(value) {
        return Err(format!(
            "cycle while scanning expression columns at value %{}",
            value.0
        ));
    }
    let result = (|| {
        let Some(op) = defining_op(module, value)? else {
            return Ok(None);
        };
        if op.name == COLUMN_OP {
            return Ok(Some(column_path(op)?));
        }
        for &operand_value in &op.operands {
            if let Some(path) = first_column(module, operand_value, visiting)? {
                return Ok(Some(path));
            }
        }
        Ok(None)
    })();
    visiting.remove(&value);
    result
}

/// Lowercased `part.0.value.part.1.value...` path of a `std.column` op.
fn column_path(op: &Operation) -> Result<String, String> {
    let len = match op.attrs.get("part_len") {
        Some(Attr::Int(raw)) if *raw >= 0 => *raw as usize,
        Some(other) => {
            return Err(format!(
                "`{COLUMN_OP}` op has a non-negative-integer `part_len` attribute expected, got {other:?}"
            ));
        }
        None => {
            return Err(format!(
                "`{COLUMN_OP}` op is missing the `part_len` attribute"
            ));
        }
    };
    let mut parts = Vec::with_capacity(len);
    for index in 0..len {
        let attr = format!("part.{index}.value");
        match op.attrs.get(&attr) {
            Some(Attr::Str(value)) => parts.push(value.to_ascii_lowercase()),
            Some(other) => {
                return Err(format!(
                    "`{COLUMN_OP}` op has a non-string `{attr}` attribute: {other:?}"
                ));
            }
            None => {
                return Err(format!(
                    "`{COLUMN_OP}` op is missing the `{attr}` attribute"
                ));
            }
        }
    }
    Ok(parts.join("."))
}

/// Extract copyable conjuncts from a leaf `Filter{Scan}`.  A bare `std.scan`
/// (or any other shape) yields nothing, exactly like `extract_copyable`.
fn extract_copyable(module: &Module, value: ValueId) -> Result<Vec<CopyablePred>, String> {
    let Some(filter_op) = defining_op(module, value)? else {
        return Ok(Vec::new());
    };
    if filter_op.name != FILTER_OP {
        return Ok(Vec::new());
    }
    require_operand_count(filter_op, 2)?;
    let input = filter_op.operands[0];
    let pred = filter_op.operands[1];
    let Some(input_op) = defining_op(module, input)? else {
        return Ok(Vec::new());
    };
    if input_op.name != SCAN_OP {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    collect_copyable(module, pred, &mut out, &mut BTreeSet::new())?;
    Ok(out)
}

fn collect_copyable(
    module: &Module,
    value: ValueId,
    out: &mut Vec<CopyablePred>,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<(), String> {
    if !visiting.insert(value) {
        return Err(format!(
            "cycle while collecting copyable predicates at value %{}",
            value.0
        ));
    }
    let result = (|| {
        let Some(op) = defining_op(module, value)? else {
            return Ok(());
        };
        if op.name != BINARY_OP {
            return Ok(());
        }
        let op_text = binary_op_text(op)?;
        if op_text == AND {
            let left = operand(op, 0)?;
            let right = operand(op, 1)?;
            collect_copyable(module, left, out, visiting)?;
            collect_copyable(module, right, out, visiting)?;
            return Ok(());
        }
        let flip = match op_text {
            ">=" => "<=",
            "<=" => ">=",
            "=" => "=",
            // `>`, `<`, `<>` and every non-comparison binary op are ignored.
            _ => return Ok(()),
        };
        let injected_op: &'static str = match op_text {
            ">=" => ">=",
            "<=" => "<=",
            "=" => "=",
            _ => unreachable!("comparison operator was checked above"),
        };
        let left = operand(op, 0)?;
        let right = operand(op, 1)?;
        for (column, constant, predicate_op) in [(left, right, injected_op), (right, left, flip)] {
            let Some(col) = compound_column(module, column)? else {
                continue;
            };
            let Some(val) = numeric_literal(module, constant)? else {
                continue;
            };
            out.push(CopyablePred {
                col,
                op: predicate_op,
                val,
            });
        }
        Ok(())
    })();
    visiting.remove(&value);
    result
}

/// A `std.column` with exactly two parts, lowercased and dot-joined.  The
/// legacy collector requires `Expr::CompoundIdentifier(parts)` with
/// `parts.len() == 2`, so three-part names and parenthesized columns do not
/// match (a `std.nested` op is not a `std.column`).
fn compound_column(module: &Module, value: ValueId) -> Result<Option<String>, String> {
    let Some(op) = defining_op(module, value)? else {
        return Ok(None);
    };
    if op.name != COLUMN_OP {
        return Ok(None);
    }
    match op.attrs.get("part_len") {
        Some(Attr::Int(2)) => Ok(Some(column_path(op)?)),
        Some(Attr::Int(_)) => Ok(None),
        Some(other) => Err(format!(
            "`{COLUMN_OP}` op has a non-integer `part_len` attribute: {other:?}"
        )),
        None => Err(format!(
            "`{COLUMN_OP}` op is missing the `part_len` attribute"
        )),
    }
}

/// Plain numeric literal text that parses as `i64`; `std.nested`/`std.unary`
/// wrappers do not match, mirroring the legacy `Expr::Value` requirement.
fn numeric_literal(module: &Module, value: ValueId) -> Result<Option<i64>, String> {
    let Some(op) = defining_op(module, value)? else {
        return Ok(None);
    };
    if op.name != LITERAL_OP {
        return Ok(None);
    }
    let kind = match op.attrs.get("kind") {
        Some(Attr::Str(kind)) => kind,
        Some(other) => {
            return Err(format!(
                "`{LITERAL_OP}` op has a non-string `kind` attribute: {other:?}"
            ));
        }
        None => return Err(format!("`{LITERAL_OP}` op is missing the `kind` attribute")),
    };
    if kind != "number" {
        return Ok(None);
    }
    let text = match op.attrs.get("value") {
        Some(Attr::Str(text)) => text,
        Some(other) => {
            return Err(format!(
                "`{LITERAL_OP}` op has a non-string `value` attribute: {other:?}"
            ));
        }
        None => {
            return Err(format!(
                "`{LITERAL_OP}` op is missing the `value` attribute"
            ))
        }
    };
    Ok(text.parse::<i64>().ok())
}

/// Inject one predicate into `target`, returning the value the caller should
/// use for that join side (the target itself for a filter, or the new wrapping
/// filter for a bare scan).
fn inject_copy(
    module: &mut Module,
    target: ValueId,
    target_id: &str,
    pred: &CopyablePred,
    join: OpId,
    injected: &mut BTreeMap<InjectedKey, OpId>,
) -> Result<ValueId, String> {
    let Some(target_op_id) = defining_op_id(module, target)? else {
        return Ok(target);
    };
    let target_name = module
        .ops
        .get(target_op_id.0 as usize)
        .ok_or_else(|| format!("op {} is out of range", target_op_id.0))?
        .name
        .clone();
    let target_col = target_id
        .rsplit('.')
        .next()
        .unwrap_or(target_id)
        .to_string();

    match target_name.as_str() {
        FILTER_OP => {
            let (input, old_pred) = {
                let op = module
                    .ops
                    .get(target_op_id.0 as usize)
                    .ok_or_else(|| format!("op {} is out of range", target_op_id.0))?;
                require_operand_count(op, 2)?;
                (op.operands[0], op.operands[1])
            };
            let input_is_scan = defining_op(module, input)?.is_some_and(|op| op.name == SCAN_OP);
            if !input_is_scan {
                return Ok(target);
            }

            let key = (target_op_id, target_col.clone(), pred.op, pred.val);
            if let Some(previous) = injected.get(&key) {
                if *previous != join {
                    // The same comparison was already copied into this shared
                    // filter by another join; do not AND it twice.
                    return Ok(target);
                }
            }

            let block = block_containing(module, target_op_id)?;
            let (column_op, column) = add_column(module, block, &target_col)?;
            let (literal_op, literal) = add_number_literal(module, block, pred.val)?;
            let (compare_op, compare) = add_binary(module, block, column, pred.op, literal)?;
            let (and_op, and) = add_binary(module, block, old_pred, AND, compare)?;
            module
                .ops
                .get_mut(target_op_id.0 as usize)
                .ok_or_else(|| format!("op {} is out of range", target_op_id.0))?
                .operands[1] = and;
            insert_ops_before(
                module,
                block,
                target_op_id,
                &[column_op, literal_op, compare_op, and_op],
            )?;
            injected.insert(key, join);
            Ok(target)
        }
        SCAN_OP => {
            let block = block_containing(module, join)?;
            let (column_op, column) = add_column(module, block, &target_col)?;
            let (literal_op, literal) = add_number_literal(module, block, pred.val)?;
            let (compare_op, compare) = add_binary(module, block, column, pred.op, literal)?;
            let (filter_op, results) = module.add_op(
                block,
                FILTER_OP,
                vec![target, compare],
                vec![Type::Other("plan".to_string())],
                BTreeMap::new(),
                Vec::new(),
            );
            let filter = single_result(filter_op, results)?;
            insert_ops_before(
                module,
                block,
                join,
                &[column_op, literal_op, compare_op, filter_op],
            )?;
            Ok(filter)
        }
        // Non-leaf target (project/aggregate/join/...): defensive no-op.
        _ => Ok(target),
    }
}

fn add_column(
    module: &mut Module,
    block: BlockId,
    column: &str,
) -> Result<(OpId, ValueId), String> {
    let attrs = BTreeMap::from([
        ("part_len".to_string(), Attr::Int(1)),
        ("part.0.value".to_string(), Attr::Str(column.to_string())),
    ]);
    let (op_id, results) = module.add_op(
        block,
        COLUMN_OP,
        Vec::new(),
        vec![Type::Other(EXPR_TYPE.to_string())],
        attrs,
        Vec::new(),
    );
    let value = single_result(op_id, results)?;
    Ok((op_id, value))
}

fn add_number_literal(
    module: &mut Module,
    block: BlockId,
    number: i64,
) -> Result<(OpId, ValueId), String> {
    let attrs = BTreeMap::from([
        ("kind".to_string(), Attr::Str("number".to_string())),
        ("value".to_string(), Attr::Str(number.to_string())),
        ("long".to_string(), Attr::Bool(false)),
    ]);
    let (op_id, results) = module.add_op(
        block,
        LITERAL_OP,
        Vec::new(),
        vec![Type::Other(EXPR_TYPE.to_string())],
        attrs,
        Vec::new(),
    );
    let value = single_result(op_id, results)?;
    Ok((op_id, value))
}

fn add_binary(
    module: &mut Module,
    block: BlockId,
    lhs: ValueId,
    op_text: &str,
    rhs: ValueId,
) -> Result<(OpId, ValueId), String> {
    let attrs = BTreeMap::from([("op".to_string(), Attr::Str(op_text.to_string()))]);
    let (op_id, results) = module.add_op(
        block,
        BINARY_OP,
        vec![lhs, rhs],
        vec![Type::Bool],
        attrs,
        Vec::new(),
    );
    let value = single_result(op_id, results)?;
    Ok((op_id, value))
}

fn defining_op_id(module: &Module, value: ValueId) -> Result<Option<OpId>, String> {
    let value_ref = module
        .values
        .get(value.0 as usize)
        .ok_or_else(|| format!("value %{} is out of range", value.0))?;
    match value_ref.def {
        ValueDef::Op { op, .. } => Ok(Some(op)),
        ValueDef::BlockArg { .. } => Ok(None),
    }
}

fn block_containing(module: &Module, op_id: OpId) -> Result<BlockId, String> {
    module
        .blocks
        .iter()
        .position(|block| block.ops.contains(&op_id))
        .map(|index| BlockId(index as u32))
        .ok_or_else(|| format!("op {} does not belong to any block", op_id.0))
}

fn set_operand(
    module: &mut Module,
    op_id: OpId,
    index: usize,
    value: ValueId,
) -> Result<(), String> {
    let operand = module
        .ops
        .get_mut(op_id.0 as usize)
        .and_then(|op| op.operands.get_mut(index))
        .ok_or_else(|| format!("op {} operand slot {index} is out of range", op_id.0))?;
    *operand = value;
    Ok(())
}

// ---------------------------------------------------------------------------
// P2d: join filter pushdown
// ---------------------------------------------------------------------------

/// SSA pass that pushes single-factor conjuncts from `Filter{Join}` onto the
/// matching scans, mirroring [`crate::plan::rewrite_pushdown`].
///
/// The pass keeps the legacy decision structure exactly:
///
/// - only a `std.filter` whose current input is directly defined by a
///   `std.join` is considered (processing filters in block order reproduces the
///   legacy post-order walk, including an outer filter becoming direct after an
///   inner filter is fully pushed);
/// - factor keys come from the join subtree with `Plan::scan_keys` semantics
///   (alias verbatim, otherwise the lowercased short table name);
/// - a conjunct is pushed only when every column reference is qualified with
///   the same factor key;
/// - on a `LEFT` join, conjuncts targeting the right factor are also kept as a
///   residual predicate on top of the join (the pushed copy is only a
///   pre-filter);
/// - fully pushed filters become the join value in place; otherwise the
///   residual is rebuilt as a left-associative `AND` and the filter stays.
///
/// Newly built filters/joins/`AND` spines are inserted immediately before the
/// rewritten filter, so every new value dominates its uses under the verifier's
/// intra-block rule.  Original join/filter ops may remain as dead code.  Within
/// one processed join subtree a shared DAG node is hoisted at most once
/// (memoized), so a shared scan never accumulates duplicate pushed filters.
#[derive(Clone, Copy, Debug, Default)]
pub struct PushdownPass;

impl PushdownPass {
    pub fn new() -> Self {
        Self
    }

    /// Run the pass and return the same `(factor key, conjuncts)` report as the
    /// legacy [`crate::plan::rewrite_pushdown`].  [`Pass::run`] ignores it.
    pub fn run_with_report(
        &mut self,
        module: &mut Module,
    ) -> Result<Vec<(String, Vec<Expr>)>, String> {
        pushdown_with_report(module)
    }
}

impl Pass for PushdownPass {
    fn name(&self) -> &str {
        "std.pushdown"
    }

    fn run(&mut self, module: &mut Module) -> Result<(), String> {
        pushdown_with_report(module).map(|_| ())
    }
}

/// Push join filters down in every block and return the legacy report shape.
pub fn pushdown_with_report(module: &mut Module) -> Result<Vec<(String, Vec<Expr>)>, String> {
    let mut filters = Vec::new();
    for (block_index, block) in module.blocks.iter().enumerate() {
        for &op_id in &block.ops {
            let op = module
                .ops
                .get(op_id.0 as usize)
                .ok_or_else(|| format!("block {block_index}: op {} is out of range", op_id.0))?;
            if op.name == FILTER_OP {
                filters.push((BlockId(block_index as u32), op_id));
            }
        }
    }

    let mut report = Vec::new();
    for (block, filter) in filters {
        let still_filter = module
            .ops
            .get(filter.0 as usize)
            .is_some_and(|op| op.name == FILTER_OP);
        if !still_filter {
            continue;
        }
        let mut rewriter = PushdownRewriter {
            module,
            block,
            new_ops: Vec::new(),
            memo: BTreeMap::new(),
            visiting: BTreeSet::new(),
        };
        rewriter.process_filter(filter, &mut report)?;
    }
    Ok(report)
}

/// Snapshot of an op's mutable fields, taken so recursion can borrow the module
/// mutably without holding an arena reference.
struct OpSnapshot {
    name: String,
    operands: Vec<ValueId>,
    attrs: BTreeMap<String, Attr>,
}

struct PushdownRewriter<'a> {
    module: &'a mut Module,
    block: BlockId,
    new_ops: Vec<OpId>,
    memo: BTreeMap<ValueId, Option<ValueId>>,
    visiting: BTreeSet<ValueId>,
}

impl PushdownRewriter<'_> {
    fn process_filter(
        &mut self,
        filter: OpId,
        report: &mut Vec<(String, Vec<Expr>)>,
    ) -> Result<(), String> {
        let filter_snap = self.snapshot_op(filter)?;
        if filter_snap.name != FILTER_OP {
            return Ok(());
        }
        if filter_snap.operands.len() != 2 {
            return Err(format!(
                "`{FILTER_OP}` op {} has {} operands; expected 2 (input, predicate)",
                filter.0,
                filter_snap.operands.len()
            ));
        }
        let input = filter_snap.operands[0];
        let predicate = filter_snap.operands[1];

        // Only a filter whose *current* input is a join qualifies.  After an
        // inner fully pushed filter is rewritten to a join in place, an outer
        // filter on the same value becomes direct and is processed later,
        // exactly like the legacy post-order walk.
        let Some(join_id) = self.defining_op_id(input)? else {
            return Ok(());
        };
        let join = self.snapshot_op(join_id)?;
        if join.name != JOIN_OP {
            return Ok(());
        }
        require_arity(&join.name, &join.operands, 3)?;

        let keys = collect_plan_keys(self.module, input)?;
        if keys.len() < 2 {
            // Same guard as the legacy chain: a single-factor "join" has no
            // valid pushdown target.
            return Ok(());
        }
        let left = join.operands[0];
        let right = join.operands[1];
        let on = join.operands[2];
        let right_keys = collect_plan_keys(self.module, right)?;
        let kind = attr_str(&join.attrs, "kind", &join.name)?;
        let keep_right = kind == "left";

        let mut conjuncts = Vec::new();
        split_conjuncts(self.module, predicate, &mut conjuncts, &mut BTreeSet::new())?;

        let mut residual: Vec<ValueId> = Vec::new();
        let mut pushed: Vec<(String, Vec<ValueId>)> = Vec::new();
        for conjunct in conjuncts {
            match conjunct_target(self.module, conjunct, &keys)? {
                Some(key) => {
                    if keep_right && right_keys.contains(&key) {
                        // LEFT join: the right-side predicate must still run
                        // after the join to reject NULL-extended rows; the
                        // pushed filter is only a pre-filter.
                        residual.push(conjunct);
                    }
                    match pushed.iter_mut().find(|(existing, _)| *existing == key) {
                        Some(slot) => slot.1.push(conjunct),
                        None => pushed.push((key, vec![conjunct])),
                    }
                }
                None => residual.push(conjunct),
            }
        }
        if pushed.is_empty() {
            return Ok(());
        }

        // Preserve the legacy report order: one entry per key in first-seen
        // conjunct order, conjuncts in original order.
        let report_entries = {
            let module: &Module = self.module;
            pushed
                .iter()
                .map(|(key, values)| {
                    let exprs = values
                        .iter()
                        .map(|&value| expr_from_ssa(module, value, true))
                        .collect::<Result<Vec<_>, String>>()?;
                    Ok((key.clone(), exprs))
                })
                .collect::<Result<Vec<_>, String>>()?
        };

        let new_left = self.hoist(left, &pushed)?;
        let new_right = self.hoist(right, &pushed)?;
        let join_changed = new_left.is_some() || new_right.is_some();
        let new_left = new_left.unwrap_or(left);
        let new_right = new_right.unwrap_or(right);

        let residual_value = if residual.is_empty() {
            None
        } else {
            Some(self.build_and(&residual)?)
        };

        match residual_value {
            None => {
                // Full pushdown: the filter value becomes the join value in
                // place.  The original join stays behind as dead code; all
                // existing uses of `filter` now decode as the join.
                let op = self
                    .module
                    .ops
                    .get_mut(filter.0 as usize)
                    .ok_or_else(|| format!("`{FILTER_OP}` op {} is out of range", filter.0))?;
                op.name = JOIN_OP.to_string();
                op.operands = vec![new_left, new_right, on];
                op.attrs = join.attrs.clone();
            }
            Some(residual) => {
                let new_join = if join_changed {
                    Some(self.add_join(new_left, new_right, on, join.attrs.clone())?)
                } else {
                    None
                };
                let op = self
                    .module
                    .ops
                    .get_mut(filter.0 as usize)
                    .ok_or_else(|| format!("`{FILTER_OP}` op {} is out of range", filter.0))?;
                op.operands[0] = new_join.unwrap_or(input);
                op.operands[1] = residual;
            }
        }

        self.flush_before(filter)?;
        report.extend(report_entries);
        Ok(())
    }

    /// Clone the reachable join/filter spine and wrap matching scans, exactly
    /// like `hoist_filters` (which traverses only `Join`, `Filter` and `Scan`).
    /// Returns `Some(new value)` when this subtree changed.
    fn hoist(
        &mut self,
        value: ValueId,
        pushed: &[(String, Vec<ValueId>)],
    ) -> Result<Option<ValueId>, String> {
        if let Some(cached) = self.memo.get(&value) {
            return Ok(*cached);
        }
        if !self.visiting.insert(value) {
            return Err(format!(
                "cycle while hoisting pushdown at value %{}",
                value.0
            ));
        }
        let result = self.hoist_inner(value, pushed);
        self.visiting.remove(&value);
        let result = result?;
        self.memo.insert(value, result);
        Ok(result)
    }

    fn hoist_inner(
        &mut self,
        value: ValueId,
        pushed: &[(String, Vec<ValueId>)],
    ) -> Result<Option<ValueId>, String> {
        let Some(snapshot) = self.snapshot_value(value)? else {
            return Ok(None);
        };
        match snapshot.name.as_str() {
            SCAN_OP => {
                let key = scan_key(&snapshot.attrs)?;
                let Some((_, conjuncts)) = pushed.iter().find(|(candidate, _)| *candidate == key)
                else {
                    return Ok(None);
                };
                let predicate = self.build_and(conjuncts)?;
                Ok(Some(self.add_filter(value, predicate, BTreeMap::new())?))
            }
            FILTER_OP => {
                require_arity(&snapshot.name, &snapshot.operands, 2)?;
                let Some(new_input) = self.hoist(snapshot.operands[0], pushed)? else {
                    return Ok(None);
                };
                Ok(Some(self.add_filter(
                    new_input,
                    snapshot.operands[1],
                    snapshot.attrs.clone(),
                )?))
            }
            JOIN_OP => {
                require_arity(&snapshot.name, &snapshot.operands, 3)?;
                let new_left = self.hoist(snapshot.operands[0], pushed)?;
                let new_right = self.hoist(snapshot.operands[1], pushed)?;
                if new_left.is_none() && new_right.is_none() {
                    return Ok(None);
                }
                let left = new_left.unwrap_or(snapshot.operands[0]);
                let right = new_right.unwrap_or(snapshot.operands[1]);
                Ok(Some(self.add_join(
                    left,
                    right,
                    snapshot.operands[2],
                    snapshot.attrs.clone(),
                )?))
            }
            // Matches `hoist_filters`: every other plan shape is opaque.
            _ => Ok(None),
        }
    }

    /// Build a left-associative `AND` chain; a single value is returned as-is
    /// (the SSA equivalent of `optimize::and_all`).
    fn build_and(&mut self, values: &[ValueId]) -> Result<ValueId, String> {
        let Some((&first, rest)) = values.split_first() else {
            return Err("cannot build an empty `AND` chain".to_string());
        };
        let mut acc = first;
        for &value in rest {
            let (op_id, result) = add_binary(self.module, self.block, acc, AND, value)?;
            self.new_ops.push(op_id);
            acc = result;
        }
        Ok(acc)
    }

    fn add_filter(
        &mut self,
        input: ValueId,
        predicate: ValueId,
        attrs: BTreeMap<String, Attr>,
    ) -> Result<ValueId, String> {
        let (op_id, results) = self.module.add_op(
            self.block,
            FILTER_OP,
            vec![input, predicate],
            vec![Type::Other(PLAN_TYPE.to_string())],
            attrs,
            Vec::new(),
        );
        let value = single_result(op_id, results)?;
        self.new_ops.push(op_id);
        Ok(value)
    }

    fn add_join(
        &mut self,
        left: ValueId,
        right: ValueId,
        on: ValueId,
        attrs: BTreeMap<String, Attr>,
    ) -> Result<ValueId, String> {
        let (op_id, results) = self.module.add_op(
            self.block,
            JOIN_OP,
            vec![left, right, on],
            vec![Type::Other(PLAN_TYPE.to_string())],
            attrs,
            Vec::new(),
        );
        let value = single_result(op_id, results)?;
        self.new_ops.push(op_id);
        Ok(value)
    }

    fn flush_before(&mut self, target: OpId) -> Result<(), String> {
        if self.new_ops.is_empty() {
            return Ok(());
        }
        insert_ops_before(self.module, self.block, target, &self.new_ops)?;
        self.new_ops.clear();
        Ok(())
    }

    fn snapshot_value(&self, value: ValueId) -> Result<Option<OpSnapshot>, String> {
        let Some(op_id) = self.defining_op_id(value)? else {
            return Ok(None);
        };
        self.snapshot_op(op_id).map(Some)
    }

    fn snapshot_op(&self, op_id: OpId) -> Result<OpSnapshot, String> {
        let op = self
            .module
            .ops
            .get(op_id.0 as usize)
            .ok_or_else(|| format!("op {} is out of range", op_id.0))?;
        Ok(OpSnapshot {
            name: op.name.clone(),
            operands: op.operands.clone(),
            attrs: op.attrs.clone(),
        })
    }

    fn defining_op_id(&self, value: ValueId) -> Result<Option<OpId>, String> {
        defining_op_id(self.module, value)
    }
}

fn require_arity(name: &str, operands: &[ValueId], count: usize) -> Result<(), String> {
    if operands.len() == count {
        Ok(())
    } else {
        Err(format!(
            "`{name}` op has {} operands; expected {count}",
            operands.len()
        ))
    }
}

fn attr_str(attrs: &BTreeMap<String, Attr>, key: &str, op_name: &str) -> Result<String, String> {
    match attrs.get(key) {
        Some(Attr::Str(value)) => Ok(value.clone()),
        Some(other) => Err(format!(
            "`{op_name}` op has a non-string `{key}` attribute: {other:?}"
        )),
        None => Err(format!("`{op_name}` op is missing the `{key}` attribute")),
    }
}

/// Factor key of a `std.scan`: alias verbatim (as `Plan::scan_keys` does),
/// otherwise the table short name lowercased.
fn scan_key(attrs: &BTreeMap<String, Attr>) -> Result<String, String> {
    if let Some(alias) = attrs.get("alias") {
        return match alias {
            Attr::Str(alias) => Ok(alias.clone()),
            other => Err(format!(
                "`{SCAN_OP}` op has a non-string `alias` attribute: {other:?}"
            )),
        };
    }
    match attrs.get("table") {
        Some(Attr::Str(table)) => Ok(table.to_ascii_lowercase()),
        Some(other) => Err(format!(
            "`{SCAN_OP}` op has a non-string `table` attribute: {other:?}"
        )),
        None => Err(format!("`{SCAN_OP}` op is missing the `table` attribute")),
    }
}

/// Collect the plan-subtree factor keys in the same order as
/// `Plan::scan_keys`: scans, subquery keys, and recursively project/filter/join/
/// CTE/etc. inputs.  Expression operands are never traversed.
fn collect_plan_keys(module: &Module, root: ValueId) -> Result<Vec<String>, String> {
    let mut keys = Vec::new();
    let mut seen = BTreeSet::new();
    let mut visiting = BTreeSet::new();
    collect_plan_keys_inner(module, root, &mut keys, &mut seen, &mut visiting)?;
    Ok(keys)
}

fn collect_plan_keys_inner(
    module: &Module,
    value: ValueId,
    keys: &mut Vec<String>,
    seen: &mut BTreeSet<ValueId>,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<(), String> {
    if seen.contains(&value) {
        return Ok(());
    }
    if !visiting.insert(value) {
        return Err(format!(
            "cycle while collecting plan factor keys at value %{}",
            value.0
        ));
    }
    let result: Result<(), String> = (|| {
        let Some(op) = defining_op(module, value)? else {
            return Ok(());
        };
        match op.name.as_str() {
            "std.values" => {}
            SCAN_OP => {
                let key = scan_key(&op.attrs)?;
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
            FILTER_OP | AGGREGATE_OP | PROJECT_OP | SORT_OP | "std.limit" | "std.distinct"
            | "std.window" => {
                collect_plan_keys_inner(module, operand(op, 0)?, keys, seen, visiting)?;
            }
            "std.cte" | "std.iterative_scan" => {
                collect_plan_keys_inner(module, operand(op, 0)?, keys, seen, visiting)?;
                collect_plan_keys_inner(module, operand(op, 1)?, keys, seen, visiting)?;
            }
            "std.subquery_scan" => {
                let key = attr_str(&op.attrs, "key", &op.name)?;
                if !keys.contains(&key) {
                    keys.push(key);
                }
                collect_plan_keys_inner(module, operand(op, 0)?, keys, seen, visiting)?;
            }
            SEMI_JOIN_OP | JOIN_OP | "std.setop" => {
                collect_plan_keys_inner(module, operand(op, 0)?, keys, seen, visiting)?;
                collect_plan_keys_inner(module, operand(op, 1)?, keys, seen, visiting)?;
            }
            other => {
                return Err(format!(
                    "`{other}` op is not a plan node; cannot collect factor keys"
                ));
            }
        }
        Ok(())
    })();
    visiting.remove(&value);
    result?;
    seen.insert(value);
    Ok(())
}

/// SSA equivalent of `optimize::conjunct_target`: every column reference must
/// be qualified and share one prefix present in `factor_keys`.
fn conjunct_target(
    module: &Module,
    conjunct: ValueId,
    factor_keys: &[String],
) -> Result<Option<String>, String> {
    let mut columns = Vec::new();
    let mut seen = BTreeSet::new();
    let mut visiting = BTreeSet::new();
    collect_columns(module, conjunct, &mut columns, &mut seen, &mut visiting)?;

    if columns.is_empty() {
        return Ok(None);
    }
    let mut target: Option<String> = None;
    for column in columns {
        let Some((prefix, _column)) = column.split_once('.') else {
            return Ok(None);
        };
        if !factor_keys.iter().any(|key| key == prefix) {
            return Ok(None);
        }
        match &target {
            None => target = Some(prefix.to_string()),
            Some(existing) if existing == prefix => {}
            Some(_) => return Ok(None),
        }
    }
    Ok(target)
}

/// Collect every `std.column` path in expression pre-order.  Subqueries are not
/// representable in the P1c-2 typed expression subset, so this matches the
/// legacy visitor's "own scope only" behavior.
fn collect_columns(
    module: &Module,
    value: ValueId,
    columns: &mut Vec<String>,
    seen: &mut BTreeSet<ValueId>,
    visiting: &mut BTreeSet<ValueId>,
) -> Result<(), String> {
    if seen.contains(&value) {
        return Ok(());
    }
    if !visiting.insert(value) {
        return Err(format!(
            "cycle while collecting expression columns at value %{}",
            value.0
        ));
    }
    let result: Result<(), String> = (|| {
        let Some(op) = defining_op(module, value)? else {
            return Ok(());
        };
        if op.name == COLUMN_OP {
            columns.push(column_path(op)?);
            return Ok(());
        }
        for &operand_value in &op.operands {
            collect_columns(module, operand_value, columns, seen, visiting)?;
        }
        Ok(())
    })();
    visiting.remove(&value);
    result?;
    seen.insert(value);
    Ok(())
}
