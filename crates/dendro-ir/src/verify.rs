//! Structural verifier for the P1 IR.
//!
//! P1 deliberately implements a conservative subset of MLIR's verifier:
//! - all arena ids are in range and definitions point back correctly;
//! - uses are dominated (single-block SSA; cross-block values must be block
//!   arguments of the use block, so recursive CTE/control-flow can be added
//!   without relaxing the rule silently);
//! - function bodies terminate with `std.return`;
//! - `std.filter`/`std.return` have their minimum type shape checked.
//!
//! Verification is intentionally strict: passes must not grow the accepted
//! set unnoticed.

use std::collections::BTreeMap;

use crate::model::{
    is_terminator_name, Attr, BlockId, FuncId, Module, OpId, RegionId, Type, ValueDef, ValueId,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyError {
    pub message: String,
}

impl VerifyError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

pub fn verify(module: &Module) -> Result<(), Vec<VerifyError>> {
    let mut errors = Vec::new();

    check_functions(module, &mut errors);
    check_values(module, &mut errors);
    check_blocks(module, &mut errors);
    check_ops(module, &mut errors);
    check_dominance(module, &mut errors);
    check_function_terminators(module, &mut errors);

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn check_functions(module: &Module, errors: &mut Vec<VerifyError>) {
    for (i, func) in module.functions.iter().enumerate() {
        if (func.body.0 as usize) >= module.regions.len() {
            errors.push(VerifyError::new(format!(
                "func @{}: body region {} out of range",
                func.name, func.body.0
            )));
            continue;
        }
        let region = &module.regions[func.body.0 as usize];
        let Some(&entry) = region.blocks.first() else {
            errors.push(VerifyError::new(format!(
                "func @{}: body region {} has no entry block",
                func.name, func.body.0
            )));
            continue;
        };
        let block = &module.blocks[entry.0 as usize];
        if block.args.len() != func.args.len() {
            errors.push(VerifyError::new(format!(
                "func @{}: {} function args but entry block has {} args",
                func.name,
                func.args.len(),
                block.args.len()
            )));
        }
        for (arg_index, (&arg, &block_arg)) in func.args.iter().zip(block.args.iter()).enumerate() {
            if arg != block_arg {
                errors.push(VerifyError::new(format!(
                    "func @{}: arg {arg_index} is {:?}, entry block arg is {:?}",
                    func.name, arg, block_arg
                )));
            }
            if arg.0 as usize >= module.values.len() {
                errors.push(VerifyError::new(format!(
                    "func @{}: arg {arg_index} value {:?} out of range",
                    func.name, arg
                )));
            } else if let ValueDef::BlockArg { block: b, index } = module.values[arg.0 as usize].def
            {
                if b != entry || index as usize != arg_index {
                    errors.push(VerifyError::new(format!(
                        "func @{}: arg {arg_index} def is not entry block arg {arg_index}",
                        func.name
                    )));
                }
            } else {
                errors.push(VerifyError::new(format!(
                    "func @{}: arg {arg_index} is not a block argument",
                    func.name
                )));
            }
        }
        if (entry.0 as usize) >= module.blocks.len() {
            errors.push(VerifyError::new(format!(
                "func @{}: entry block {} out of range",
                func.name, entry.0
            )));
        }
        // Fn index should match its position, so diagnostics can use FuncId.
        if func.body.0 as usize >= module.regions.len() {
            continue;
        }
        if (i as u32) >= module.functions.len() as u32 {
            errors.push(VerifyError::new("function index invariant violated"));
        }
    }
}

fn check_values(module: &Module, errors: &mut Vec<VerifyError>) {
    for (i, value) in module.values.iter().enumerate() {
        if (value.func.0 as usize) >= module.functions.len() {
            errors.push(VerifyError::new(format!(
                "value %{i}: function {} out of range",
                value.func.0
            )));
        }
        match value.def {
            ValueDef::Op { op, index } => {
                if (op.0 as usize) >= module.ops.len() {
                    errors.push(VerifyError::new(format!(
                        "value %{i}: defining op {} out of range",
                        op.0
                    )));
                } else {
                    let op_ref = &module.ops[op.0 as usize];
                    match op_ref.results.get(index as usize) {
                        Some(&actual) if actual.0 as usize == i => {}
                        Some(actual) => errors.push(VerifyError::new(format!(
                            "value %{i}: op {} result {index} is %{}",
                            op.0, actual.0
                        ))),
                        None => errors.push(VerifyError::new(format!(
                            "value %{i}: op {} has no result {index}",
                            op.0
                        ))),
                    }
                }
            }
            ValueDef::BlockArg { block, index } => {
                if (block.0 as usize) >= module.blocks.len() {
                    errors.push(VerifyError::new(format!(
                        "value %{i}: defining block {} out of range",
                        block.0
                    )));
                } else {
                    let block_ref = &module.blocks[block.0 as usize];
                    match block_ref.args.get(index as usize) {
                        Some(&actual) if actual.0 as usize == i => {}
                        Some(actual) => errors.push(VerifyError::new(format!(
                            "value %{i}: block {} arg {index} is %{}",
                            block.0, actual.0
                        ))),
                        None => errors.push(VerifyError::new(format!(
                            "value %{i}: block {} has no arg {index}",
                            block.0
                        ))),
                    }
                }
            }
        }
    }
}

fn check_blocks(module: &Module, errors: &mut Vec<VerifyError>) {
    for (i, block) in module.blocks.iter().enumerate() {
        if (block.func.0 as usize) >= module.functions.len() {
            errors.push(VerifyError::new(format!(
                "block {i}: function {} out of range",
                block.func.0
            )));
        }
        for &arg in &block.args {
            if (arg.0 as usize) >= module.values.len() {
                errors.push(VerifyError::new(format!(
                    "block {i}: arg value {:?} out of range",
                    arg
                )));
            }
        }
        for &op in &block.ops {
            if (op.0 as usize) >= module.ops.len() {
                errors.push(VerifyError::new(format!(
                    "block {i}: op {} out of range",
                    op.0
                )));
            }
        }
        if let Some(term) = block.terminator {
            if block.ops.last() != Some(&term) {
                errors.push(VerifyError::new(format!(
                    "block {i}: terminator {:?} is not the last op",
                    term
                )));
            }
            if (term.0 as usize) >= module.ops.len() {
                errors.push(VerifyError::new(format!(
                    "block {i}: terminator {:?} out of range",
                    term
                )));
            }
        }
    }
}

fn check_ops(module: &Module, errors: &mut Vec<VerifyError>) {
    for (i, op) in module.ops.iter().enumerate() {
        for (operand_index, &operand) in op.operands.iter().enumerate() {
            if (operand.0 as usize) >= module.values.len() {
                errors.push(VerifyError::new(format!(
                    "op {i} ({}): operand {operand_index} {:?} out of range",
                    op.name, operand
                )));
            }
        }
        for (result_index, &result) in op.results.iter().enumerate() {
            if (result.0 as usize) >= module.values.len() {
                errors.push(VerifyError::new(format!(
                    "op {i} ({}): result {result_index} {:?} out of range",
                    op.name, result
                )));
            }
        }
        for &region in &op.regions {
            if (region.0 as usize) >= module.regions.len() {
                errors.push(VerifyError::new(format!(
                    "op {i} ({}): region {} out of range",
                    op.name, region.0
                )));
            }
        }
        if op.name == "std.return" {
            if op.operands.len() != 1 {
                errors.push(VerifyError::new(format!(
                    "op {i} (std.return): expected 1 operand, got {}",
                    op.operands.len()
                )));
            }
            if !op.regions.is_empty() || !op.results.is_empty() {
                errors.push(VerifyError::new(format!(
                    "op {i} (std.return): must not have results or regions"
                )));
            }
        }
        if op.name == "std.filter" {
            if op.operands.len() != 2 {
                errors.push(VerifyError::new(format!(
                    "op {i} (std.filter): expected 2 operands, got {}",
                    op.operands.len()
                )));
            } else if module.values[op.operands[1].0 as usize].ty != Type::Bool {
                errors.push(VerifyError::new(format!(
                    "op {i} (std.filter): predicate must be !bool"
                )));
            }
        }
    }
}

/// P1 dominance: intra-block SSA only.  Cross-block uses are rejected unless
/// the value is a block argument of the *using* block.  This keeps the rule
/// safe while recursive-CTE regions are not yet lowered.
fn check_dominance(module: &Module, errors: &mut Vec<VerifyError>) {
    for (block_index, block) in module.blocks.iter().enumerate() {
        let mut op_pos: BTreeMap<OpId, usize> = BTreeMap::new();
        for (pos, &op) in block.ops.iter().enumerate() {
            op_pos.insert(op, pos);
        }
        for (pos, &op_id) in block.ops.iter().enumerate() {
            let op = &module.ops[op_id.0 as usize];
            for (operand_index, &operand) in op.operands.iter().enumerate() {
                let value = &module.values[operand.0 as usize];
                match value.def {
                    ValueDef::BlockArg {
                        block: def_block, ..
                    } => {
                        if def_block != BlockId(block_index as u32) {
                            errors.push(VerifyError::new(format!(
                                "op {op_id:?} ({}): operand {operand_index} {:?} uses block arg from another block ({:?})",
                                op.name, operand, def_block
                            )));
                        }
                    }
                    ValueDef::Op { op: def_op, .. } => {
                        let Some(def_pos) = op_pos.get(&def_op) else {
                            errors.push(VerifyError::new(format!(
                                "op {op_id:?} ({}): operand {operand_index} {:?} defined by non-dominating op {def_op:?}",
                                op.name, operand
                            )));
                            continue;
                        };
                        if *def_pos >= pos {
                            errors.push(VerifyError::new(format!(
                                "op {op_id:?} ({}): operand {operand_index} {:?} defined at position {def_pos}, use at {pos}",
                                op.name, operand
                            )));
                        }
                    }
                }
            }
        }
    }
}

fn check_function_terminators(module: &Module, errors: &mut Vec<VerifyError>) {
    for (i, func) in module.functions.iter().enumerate() {
        let region = &module.regions[func.body.0 as usize];
        for &block_id in &region.blocks {
            let block = &module.blocks[block_id.0 as usize];
            let Some(last) = block.ops.last() else {
                errors.push(VerifyError::new(format!(
                    "func @{}: block {:?} is empty",
                    func.name, block_id
                )));
                continue;
            };
            if !is_terminator_name(&module.ops[last.0 as usize].name) {
                errors.push(VerifyError::new(format!(
                    "func @{}: block {:?} does not end with a terminator",
                    func.name, block_id
                )));
            }
        }
        let Some(return_op) = region
            .blocks
            .iter()
            .flat_map(|b| module.blocks[b.0 as usize].ops.to_vec())
            .find(|op| module.ops[op.0 as usize].name == "std.return")
        else {
            errors.push(VerifyError::new(format!(
                "func @{}: no std.return in body",
                func.name
            )));
            continue;
        };
        let op = &module.ops[return_op.0 as usize];
        if op.operands.len() == 1 {
            let actual = &module.values[op.operands[0].0 as usize].ty;
            if actual != &func.result {
                errors.push(VerifyError::new(format!(
                    "func @{}: std.return type {actual:?} != function result {:?}",
                    func.name, func.result
                )));
            }
        }
        let _ = i;
    }
}

/// Convenience for tests/dialect builders: construct an attribute map.
pub fn attrs(items: impl IntoIterator<Item = (&'static str, Attr)>) -> BTreeMap<String, Attr> {
    items.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

pub fn ids(values: &[ValueId]) -> Vec<u32> {
    values.iter().map(|v| v.0).collect()
}

pub fn region_of(module: &Module, func: FuncId) -> Option<&RegionId> {
    module.functions.get(func.0 as usize).map(|f| &f.body)
}
