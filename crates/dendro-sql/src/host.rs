//! Host callbacks for the parts of the frontend that must not depend on the
//! engine.  Phase 1 uses only [`SchemaResolver`]; later phases add statistics
//! and subquery evaluation without changing the public plan API.

/// Resolve a table's column names (display/print path).
pub trait SchemaResolver {
    fn columns(&self, table: &str) -> Option<Vec<String>>;
    fn primary_key(&self, table: &str) -> Option<Vec<u16>>;
}
