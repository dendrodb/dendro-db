//! Dendro SQL frontend: parse / plan IR / rewrite / text IR.
//!
//! This crate is the extraction boundary described in
//! `docs/REQ-sql-frontend-standalone.md`.  It has **no** engine, object-store,
//! WAL, wire-protocol or IO dependency: the execution layer supplies schema,
//! statistics and subquery values through the traits in [`host`].
//!
//! Phase 1 (this crate): dialect profiles, parsing, logical plan IR, pure
//! rewrite chains, permission-table walk, text IR helpers and plan printing.
//! Phase 2: statistics/join-order rewrites and the scalar text IR, which still
//! need their host callbacks moved behind [`host`].

pub mod access;
pub mod agg;
pub mod catalog;
pub mod dialect;
pub mod emit;
pub mod error;
pub mod host;
pub mod optimize;
pub mod parse;
pub mod plan;
pub mod policy;
pub mod privs;
pub mod scan;
pub mod sqlite_frontend;
pub mod ssa_bridge;
pub mod ssa_passes;
pub mod stmtir;
pub mod text_util;
pub mod validate;

pub mod canonical;
pub mod unparse;

pub mod ir {
    pub use crate::{canonical, plan, unparse};
}

pub use access::{
    classify_statement, check_access, check_access_policy, is_read_only, AccessMode, GatePolicy,
    StmtClass,
};
pub use catalog::{
    ColumnDef, ExtFieldBinding, ExtStrategy, CheckDef, DefaultSpec, InMemoryCatalog, IndexDef,
    IndexMethod, Literal, MetaError, MetaProvider, MetaResult, Nullable, Scope, ScopeRef, SlotRef,
    SqlType, TableName, TableDef, TableStats, ValueConstraint, ValueField, ValueType,
    ValueTypeBinding, VectorElem,
};
pub use dialect::{DialectProfile, SqlDialect};
pub use emit::{emit_target_sql, render_migration_report, EmitError, EmitOutput};
pub use error::{Result, SqlError};
pub use parse::{parse_batch, parse_only, split_statements};
pub use plan::{print_plan, Plan, SchemaLookup};
pub use sqlite_frontend::parse_sqlite_to_ssa;
pub use policy::{inject_statement, RowPolicy, SqlLiteral};
pub use stmtir::{
    build_statement_ir, check_ir_access, is_ir_read_only, DdlKind, Effects, ScopeEvidence,
    SessionState, SessionTemps, Selection, StatementIr, StatementPlan, TableRef, WriteTarget,
};
pub use validate::{
    validate_statement, CatalogStats, Diagnostic as ValidationDiagnostic, Severity as ValidationSeverity,
    Validation,
};
