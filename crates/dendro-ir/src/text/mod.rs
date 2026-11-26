//! Textual forms for the IR.
//!
//! Both forms parse to the same [`crate::Module`] and are expected to
//! round-trip structurally.  They deliberately share one lexer/type syntax
//! vocabulary so dialect/op names cannot drift between formats.

pub mod lex;
pub mod pretty;
pub mod sexp;

pub use pretty::{parse as parse_pretty, print as print_pretty};
pub use sexp::{parse as parse_sexp, print as print_sexp};
