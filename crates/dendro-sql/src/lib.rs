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

pub mod agg;
pub mod dialect;
pub mod error;
pub mod host;
pub mod optimize;
pub mod parse;
pub mod plan;
pub mod policy;
pub mod privs;
pub mod scan;
pub mod text_util;

pub mod canonical;
pub mod unparse;

pub mod ir {
    pub use crate::{canonical, plan, unparse};
}

pub use dialect::{DialectProfile, SqlDialect};
pub use error::{Result, SqlError};
pub use parse::{parse_batch, parse_only, split_statements};
pub use policy::{inject_statement, RowPolicy, SqlLiteral};
pub use plan::{print_plan, Plan, SchemaLookup};
