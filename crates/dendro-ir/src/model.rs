//! Dendro IR v2 core: MLIR/LLVM-style SSA module for SQL.
//!
//! This crate is deliberately dependency-free and IO-free.  It owns only the
//! structural IR (values, operations, blocks, regions, types, attributes);
//! SQL dialects, capability tables and lowering live above it.
//!
//! Design: `docs/DESIGN-ir-v2-ssa.md`.
//!
//! P1 subset: functions with blocks, SSA values, op attributes and nested
//! regions.  Control-flow terminators / recursive CTE regions are represented
//! structurally now; the verifier's dominance checks are conservative until
//! the first control-flow consumer lands.

use std::collections::BTreeMap;

/// Arena index of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ValueId(pub u32);

/// Arena index of an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpId(pub u32);

/// Arena index of a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(pub u32);

/// Arena index of a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionId(pub u32);

/// Arena index of a function.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FuncId(pub u32);

/// Source range carried for diagnostics.  The IR never re-parses SQL text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

/// IR type.  P1 covers the scalar/relational shapes needed by the core tests;
/// `Other` is the escape hatch for catalog types that are not modelled yet.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Type {
    I64,
    I32,
    Bool,
    Text,
    Decimal {
        precision: Option<u8>,
        scale: Option<i8>,
    },
    Rel(RelType),
    Col(Box<Type>),
    Table(String),
    Token,
    Tuple(Vec<Type>),
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RelType {
    pub columns: Vec<ColumnType>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ColumnType {
    pub name: String,
    pub ty: Type,
    pub nullable: bool,
}

impl RelType {
    pub fn new(columns: impl IntoIterator<Item = ColumnType>) -> Self {
        Self {
            columns: columns.into_iter().collect(),
        }
    }
}

impl ColumnType {
    pub fn required(name: impl Into<String>, ty: Type) -> Self {
        Self {
            name: name.into(),
            ty,
            nullable: false,
        }
    }

    pub fn nullable(name: impl Into<String>, ty: Type) -> Self {
        Self {
            name: name.into(),
            ty,
            nullable: true,
        }
    }
}

/// Operation attribute.  P1 keeps the value model small; richer attributes
/// (arrays, dictionaries, symbol refs) can be added without changing the
/// operation/region structure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attr {
    Str(String),
    Int(i64),
    Bool(bool),
}

/// Where a value is defined: an operation result or a block argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueDef {
    Op { op: OpId, index: u32 },
    BlockArg { block: BlockId, index: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub func: FuncId,
    pub ty: Type,
    pub def: ValueDef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    pub name: String,
    pub operands: Vec<ValueId>,
    pub results: Vec<ValueId>,
    pub attrs: BTreeMap<String, Attr>,
    pub regions: Vec<RegionId>,
    pub span: Option<Span>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub func: FuncId,
    /// Values defined as block arguments (MLIR's replacement for phi nodes).
    pub args: Vec<ValueId>,
    pub ops: Vec<OpId>,
    pub terminator: Option<OpId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub blocks: Vec<BlockId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub args: Vec<ValueId>,
    pub result: Type,
    pub body: RegionId,
}

/// The module owns all arenas.  IDs are stable for the lifetime of the module;
/// rewriting is expected to reuse values where possible and build new ops.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Module {
    pub functions: Vec<Function>,
    pub ops: Vec<Operation>,
    pub values: Vec<Value>,
    pub blocks: Vec<Block>,
    pub regions: Vec<Region>,
}

impl Module {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_region(&mut self) -> RegionId {
        let id = RegionId(self.regions.len() as u32);
        self.regions.push(Region { blocks: Vec::new() });
        id
    }

    /// Add a block with SSA block arguments to an existing region.
    pub fn add_block(&mut self, region: RegionId, func: FuncId, arg_types: Vec<Type>) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        let mut args = Vec::with_capacity(arg_types.len());
        for (index, ty) in arg_types.into_iter().enumerate() {
            let vid = ValueId(self.values.len() as u32);
            self.values.push(Value {
                func,
                ty,
                def: ValueDef::BlockArg {
                    block: id,
                    index: index as u32,
                },
            });
            args.push(vid);
        }
        self.blocks.push(Block {
            func,
            args: args.clone(),
            ops: Vec::new(),
            terminator: None,
        });
        self.regions[region.0 as usize].blocks.push(id);
        id
    }

    /// Create a function and its entry block.  Its arguments are the entry
    /// block's block arguments.
    pub fn add_function(
        &mut self,
        name: impl Into<String>,
        arg_types: Vec<Type>,
        result: Type,
    ) -> (FuncId, BlockId) {
        let func = FuncId(self.functions.len() as u32);
        let body = self.add_region();
        let entry = self.add_block(body, func, arg_types);
        let args = self.blocks[entry.0 as usize].args.clone();
        self.functions.push(Function {
            name: name.into(),
            args,
            result,
            body,
        });
        (func, entry)
    }

    /// Append an operation to `block`, creating result values.  Returns the op
    /// id and the result value ids in order.
    #[allow(clippy::too_many_arguments)]
    pub fn add_op(
        &mut self,
        block: BlockId,
        name: impl Into<String>,
        operands: Vec<ValueId>,
        result_types: Vec<Type>,
        attrs: BTreeMap<String, Attr>,
        regions: Vec<RegionId>,
    ) -> (OpId, Vec<ValueId>) {
        let op_id = OpId(self.ops.len() as u32);
        let func = self.blocks[block.0 as usize].func;
        let mut results = Vec::with_capacity(result_types.len());
        for (index, ty) in result_types.into_iter().enumerate() {
            let vid = ValueId(self.values.len() as u32);
            self.values.push(Value {
                func,
                ty,
                def: ValueDef::Op {
                    op: op_id,
                    index: index as u32,
                },
            });
            results.push(vid);
        }
        let name = name.into();
        let is_terminator = is_terminator_name(&name);
        self.ops.push(Operation {
            name,
            operands,
            results: results.clone(),
            attrs,
            regions,
            span: None,
        });
        let b = &mut self.blocks[block.0 as usize];
        b.ops.push(op_id);
        if is_terminator {
            b.terminator = Some(op_id);
        }
        (op_id, results)
    }

    pub fn value_type(&self, v: ValueId) -> &Type {
        &self.values[v.0 as usize].ty
    }

    pub fn function_of_value(&self, v: ValueId) -> FuncId {
        self.values[v.0 as usize].func
    }

    pub fn entry_block(&self, func: FuncId) -> BlockId {
        let f = &self.functions[func.0 as usize];
        self.regions[f.body.0 as usize].blocks[0]
    }

    pub fn region_of_block(&self, block: BlockId) -> Option<RegionId> {
        let block = block.0 as usize;
        self.regions
            .iter()
            .enumerate()
            .find(|(_, r)| r.blocks.iter().any(|b| b.0 as usize == block))
            .map(|(i, _)| RegionId(i as u32))
    }

    /// Ops reachable from function bodies, in deterministic order: functions
    /// in arena order, then region blocks, block positions, and finally each
    /// op's nested regions depth-first.
    ///
    /// Ops left in the arena by a rewrite (see [`Self::erase_op`]) are *not*
    /// reachable and therefore not returned.  Analyses that want to see only
    /// live operations must iterate this list, not [`Self::ops`].
    pub fn ops_in_order(&self) -> Vec<OpId> {
        let mut result = Vec::new();
        let mut seen_regions = vec![false; self.regions.len()];
        for func in &self.functions {
            self.collect_region_ops(func.body, &mut seen_regions, &mut result);
        }
        result
    }

    fn collect_region_ops(&self, region: RegionId, seen: &mut [bool], out: &mut Vec<OpId>) {
        let index = region.0 as usize;
        if seen[index] {
            return;
        }
        seen[index] = true;
        for &block in &self.regions[index].blocks {
            for &op in &self.blocks[block.0 as usize].ops {
                out.push(op);
                for &nested in &self.ops[op.0 as usize].regions {
                    self.collect_region_ops(nested, seen, out);
                }
            }
        }
    }

    /// Is `value` used by any operation operand?
    pub fn is_used(&self, value: ValueId) -> bool {
        self.ops.iter().any(|op| op.operands.contains(&value))
    }

    /// Rewrite every SSA use of `from` to `to`.
    ///
    /// Uses are operation operands, including terminators and ops in nested
    /// regions.  Block arguments are *definitions*, not uses: there is no
    /// operand slot to rewrite there, and changing the `Block.args` list would
    /// invalidate every `Value.def`, so it is intentionally left untouched.
    /// This keeps the verifier green after legalization removes an op.
    pub fn replace_all_uses(&mut self, from: ValueId, to: ValueId) {
        if from == to {
            return;
        }
        for op in &mut self.ops {
            for operand in &mut op.operands {
                if *operand == from {
                    *operand = to;
                }
            }
        }
    }

    /// Which block (if any) currently lists `op` in its body?
    pub fn block_of_op(&self, op: OpId) -> Option<BlockId> {
        self.blocks
            .iter()
            .enumerate()
            .find(|(_, block)| block.ops.contains(&op))
            .map(|(index, _)| BlockId(index as u32))
    }

    /// Remove `op` from its block without reordering the arena.  The operation
    /// and its result values stay allocated as dead entries: their definitions
    /// remain internally consistent so [`crate::verify`] does not misreport the
    /// module.  Returns whether a block listed the op.
    ///
    /// Removing a terminator would break the block invariant; callers must not
    /// erase terminators (legalization only removes droppable/hint ops).
    pub fn remove_op_from_block(&mut self, op: OpId) -> bool {
        for block in &mut self.blocks {
            if let Some(position) = block.ops.iter().position(|id| *id == op) {
                block.ops.remove(position);
                if block.terminator == Some(op) {
                    block.terminator = None;
                }
                return true;
            }
        }
        false
    }

    /// Erase `op` from its block, keeping a dead arena entry.
    ///
    /// This is the legalization-facing name for [`Self::remove_op_from_block`];
    /// callers must have redirected or removed every use of the op's results
    /// first (see [`Self::replace_all_uses`]).
    pub fn erase_op(&mut self, op: OpId) -> bool {
        self.remove_op_from_block(op)
    }
}

/// A name is a terminator iff the op definition declares the `Terminator`
/// trait.  The registry (`ops/*.td` -> `ops_gen.rs`) is the single source of
/// truth; an unregistered name is never treated as a terminator.
pub fn is_terminator_name(name: &str) -> bool {
    crate::ops::lookup_op(name).is_some_and(|op| op.is_terminator())
}
