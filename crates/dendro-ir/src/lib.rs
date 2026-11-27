//! Dendro IR v2: MLIR/LLVM-style SSA core for SQL.
//!
//! Independent, IO-free crate.  It does not depend on dendro-sql, dendro-core,
//! dendro-parse or sqlparser; the dependency arrow is
//! `dialect AST -> dendro-sql lowering -> dendro-ir`.
//!
//! Design and migration plan: `docs/DESIGN-ir-v2-ssa.md`.

pub mod caps;
mod caps_gen;
pub mod legalize;
pub mod model;
pub mod ops;
mod ops_gen;
pub mod pass;
pub mod text;
pub mod verify;

pub use caps::{lookup_target, LossKind, Support, TargetProfile};
pub use legalize::{
    legalize, legalize_apply, HintDisposition, HintFallback, LegalizeError, MigrationError,
    MigrationPolicy, MigrationReport, MigrationStep, OnIncompatible,
};
pub use model::{
    Attr, Block, BlockId, ColumnType, FuncId, Function, Module, OpId, Operation, Region, RegionId,
    RelType, Span, Type, Value, ValueDef, ValueId,
};
pub use ops::{lookup_op, ops, Constraint, OpInfo, Port, Portability, Trait};
pub use pass::{Pass, PassManager, PassManagerError};
pub use verify::{verify, VerifyError};

/// Convenience type used by builders/parsers; not a stable wire format.
pub type Result<T> = std::result::Result<T, String>;
