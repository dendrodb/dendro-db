//! Capability tables: per-target (`dialect`, `version`) op support.
//!
//! Source of truth is `capabilities/*.toml`; [`crate::caps_gen`] is generated
//! by `cargo run -p dendro-ir --bin regen-caps` and committed.  Runtime code
//! only reads the static table — no file IO, no configuration lookup
//! (DESIGN-ir-v2-ssa §6.1).
//!
//! The table is keyed by *registered* op name: the generator rejects entries
//! whose op is not in `ops/*.td`, so capability drift cannot outlive a
//! `regen-ops` change.

use crate::caps_gen::{SOURCE_HASH, TARGETS};

/// How much a rewrite/drop loses relative to the source op.
///
/// The variants are ordered: `MetadataOnly < PerformanceOnly <
/// SemanticsChanged < DataLoss`.  `max_loss` in [`crate::legalize::MigrationPolicy`]
/// is an inclusive upper bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LossKind {
    /// Comments, storage engine, algorithm and other non-semantic metadata.
    MetadataOnly,
    /// Hints/index choices: same results, possibly slower.
    PerformanceOnly,
    /// Results may differ.  Rejected by default; needs `allow_semantic_loss`.
    SemanticsChanged,
    /// Data may be lost.  Rejected by default; needs `allow_semantic_loss`.
    DataLoss,
}

impl LossKind {
    /// Stable spelling used by the TOML capability tables.
    pub const fn as_str(self) -> &'static str {
        match self {
            LossKind::MetadataOnly => "metadata",
            LossKind::PerformanceOnly => "performance",
            LossKind::SemanticsChanged => "semantics",
            LossKind::DataLoss => "data",
        }
    }

    /// Parse the capability-table spelling.  Unknown names are rejected.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "metadata" => Some(LossKind::MetadataOnly),
            "performance" => Some(LossKind::PerformanceOnly),
            "semantics" => Some(LossKind::SemanticsChanged),
            "data" => Some(LossKind::DataLoss),
            _ => None,
        }
    }

    /// Semantic losses are behind the explicit `allow_semantic_loss` switch;
    /// metadata/performance losses are only bounded by `max_loss`.
    pub const fn is_semantic(self) -> bool {
        matches!(self, LossKind::SemanticsChanged | LossKind::DataLoss)
    }
}

impl std::fmt::Display for LossKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What a target can do with one op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    /// Emitted as-is by the target.
    Native,
    /// Rewritten exactly; the payload names the lowering recipe.
    Exact(&'static str),
    /// Rewritten with a declared loss; the payload names the recipe.
    Lossy(&'static str, LossKind),
    /// Deliberately omitted on this target; only valid for `Droppable` ops
    /// (hints reach this point through the hint path, not as a silent drop).
    Drop(LossKind),
    /// No representation on this target.
    Unsupported,
}

impl Support {
    pub const fn is_native(self) -> bool {
        matches!(self, Support::Native)
    }
}

/// One capability row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capability {
    pub op: &'static str,
    pub support: Support,
}

/// One target + version, e.g. PostgreSQL 16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetProfile {
    pub dialect: &'static str,
    pub version: &'static str,
    pub caps: &'static [Capability],
}

impl TargetProfile {
    /// `"pg-16"` / `"mysql-8.0"` / `"sqlite-3.50"`.
    pub fn id(&self) -> String {
        format!("{}-{}", self.dialect, self.version)
    }

    /// Look up one op.  `None` means the matrix has no entry — legalization
    /// treats that as a hard error (a target profile must be explicit).
    pub fn capability(&self, op: &str) -> Option<Support> {
        self.caps
            .iter()
            .find(|cap| cap.op == op)
            .map(|cap| cap.support)
    }
}

impl std::fmt::Display for TargetProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.dialect, self.version)
    }
}

/// All generated target profiles, sorted by `dialect-version`.
pub fn targets() -> &'static [TargetProfile] {
    TARGETS
}

/// FNV-1a hash over the `capabilities/*.toml` sources.
pub fn source_hash() -> u32 {
    SOURCE_HASH
}

/// Look up a target by its `"<dialect>-<version>"` id.
pub fn lookup_target(id: &str) -> Option<&'static TargetProfile> {
    TARGETS.iter().find(|target| target.id() == id)
}

/// Look up a target by dialect and version separately.
pub fn lookup_target_parts(dialect: &str, version: &str) -> Option<&'static TargetProfile> {
    TARGETS
        .iter()
        .find(|target| target.dialect == dialect && target.version == version)
}

#[cfg(test)]
mod tests {
    use super::{lookup_target, lookup_target_parts, targets, LossKind, Support};

    #[test]
    fn loss_kind_order_is_strict() {
        assert!(LossKind::MetadataOnly < LossKind::PerformanceOnly);
        assert!(LossKind::PerformanceOnly < LossKind::SemanticsChanged);
        assert!(LossKind::SemanticsChanged < LossKind::DataLoss);
        assert!(!LossKind::MetadataOnly.is_semantic());
        assert!(!LossKind::PerformanceOnly.is_semantic());
        assert!(LossKind::SemanticsChanged.is_semantic());
        assert!(LossKind::DataLoss.is_semantic());
    }

    #[test]
    fn loss_kind_round_trips_through_the_table_spelling() {
        for loss in [
            LossKind::MetadataOnly,
            LossKind::PerformanceOnly,
            LossKind::SemanticsChanged,
            LossKind::DataLoss,
        ] {
            assert_eq!(LossKind::parse(loss.as_str()), Some(loss));
        }
        assert_eq!(LossKind::parse("unknown"), None);
    }

    #[test]
    fn generated_targets_are_lookupable_and_unique() {
        assert!(targets().len() >= 3);
        assert_ne!(super::source_hash(), 0);
        for target in targets() {
            let id = target.id();
            assert!(lookup_target(&id).is_some(), "{id}");
            assert!(lookup_target_parts(target.dialect, target.version).is_some());
            let mut ops: Vec<&str> = target.caps.iter().map(|cap| cap.op).collect();
            let count = ops.len();
            ops.sort_unstable();
            ops.dedup();
            assert_eq!(ops.len(), count, "{id} has duplicate capability rows");
        }
    }

    #[test]
    fn representative_rows_have_the_expected_support() {
        let pg = lookup_target("pg-16").expect("pg-16");
        let mysql = lookup_target("mysql-8.0").expect("mysql-8.0");
        assert_eq!(pg.capability("pg.returning"), Some(Support::Native));
        assert_eq!(mysql.capability("pg.returning"), Some(Support::Unsupported));
        assert_eq!(
            mysql.capability("pg.distinct_on"),
            Some(Support::Lossy(
                "mysql.row_number",
                LossKind::SemanticsChanged
            ))
        );
        assert_eq!(
            pg.capability("sqlite.indexed_by"),
            Some(Support::Drop(LossKind::PerformanceOnly))
        );
    }
}
