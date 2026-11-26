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
//! The legacy `Plan` rewrite in [`crate::optimize`] stays the default path; these
//! passes are exercised side-by-side by the differential tests.

use std::collections::{BTreeMap, BTreeSet};

use dendro_ir::{Attr, BlockId, Module, OpId, Operation, Pass, Type, ValueDef, ValueId};

const FILTER_OP: &str = "std.filter";
const BINARY_OP: &str = "std.binary";
const NESTED_OP: &str = "std.nested";
const IS_NULL_OP: &str = "std.is_null";
const AND: &str = "AND";

const IN_LIST_OP: &str = "std.in_list";
const LITERAL_OP: &str = "std.literal";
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
