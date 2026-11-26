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
//! The legacy `Plan` rewrite in [`crate::optimize`] stays the default path; this
//! pass is exercised side-by-side by the differential tests.

use std::collections::{BTreeMap, BTreeSet};

use dendro_ir::{Attr, BlockId, Module, OpId, Operation, Pass, Type, ValueDef, ValueId};

const FILTER_OP: &str = "std.filter";
const BINARY_OP: &str = "std.binary";
const NESTED_OP: &str = "std.nested";
const IS_NULL_OP: &str = "std.is_null";
const AND: &str = "AND";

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
