//! P4b1: module-level legalization application (`legalize_apply`).
//!
//! These tests pin the boundary between *analysis* (`legalize`, P4a) and the
//! structural rewrite this stage actually performs: known exact renames,
//! droppable-op removal with use redirection, and hint preservation metadata.
//! SQL emission remains P4b2 and is asserted to be an explicit error.

use std::collections::BTreeMap;

use dendro_ir::legalize::{
    legalize, legalize_apply, HintDisposition, HintFallback, LegalizeError, MigrationPolicy,
    OnIncompatible,
};
use dendro_ir::{verify, Attr, BlockId, Module, OpId, Type, ValueId};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn plan() -> Type {
    Type::Other("plan".to_string())
}

fn start(name: &str) -> (Module, BlockId) {
    let mut module = Module::new();
    let (_func, entry) = module.add_function(name, Vec::new(), plan());
    (module, entry)
}

fn add_attr(
    module: &mut Module,
    block: BlockId,
    name: &str,
    operands: Vec<ValueId>,
    attrs: BTreeMap<String, Attr>,
) -> ValueId {
    let (_op, results) = module.add_op(block, name, operands, vec![plan()], attrs, vec![]);
    results[0]
}

fn add(module: &mut Module, block: BlockId, name: &str, operands: Vec<ValueId>) -> ValueId {
    add_attr(module, block, name, operands, BTreeMap::new())
}

fn finish(module: &mut Module, block: BlockId, value: ValueId) {
    module.add_op(
        block,
        "std.return",
        vec![value],
        vec![],
        BTreeMap::new(),
        vec![],
    );
}

fn block_ops(module: &Module, block: BlockId) -> Vec<OpId> {
    module.blocks[block.0 as usize].ops.clone()
}

fn op_named(module: &Module, block: BlockId, name: &str) -> OpId {
    block_ops(module, block)
        .into_iter()
        .find(|op| module.ops[op.0 as usize].name == name)
        .unwrap_or_else(|| panic!("no `{name}` op in block"))
}

fn silent_drop() -> MigrationPolicy {
    MigrationPolicy {
        on_incompatible: OnIncompatible::Silent,
        hint_fallback: HintFallback::Drop,
        ..MigrationPolicy::default()
    }
}

// ---------------------------------------------------------------------------
// Droppable hint: removal + use redirection
// ---------------------------------------------------------------------------

#[test]
fn silent_drop_removes_hint_and_redirects_live_uses() {
    let (mut module, entry) = start("indexed_by");
    let values = add(&mut module, entry, "std.values", vec![]);
    let mut attrs = BTreeMap::new();
    attrs.insert(
        "text".to_string(),
        Attr::Str("INDEXED BY idx_users_name".to_string()),
    );
    let hinted = add_attr(&mut module, entry, "sqlite.indexed_by", vec![values], attrs);
    let limited = add(&mut module, entry, "std.limit", vec![hinted]);
    finish(&mut module, entry, limited);

    let report = legalize_apply(&mut module, "pg-16", silent_drop())
        .expect("a droppable performance hint may be dropped under Silent");

    // Report: the drop is visible in both places (telemetry + hint path).
    assert_eq!(report.dropped.len(), 1);
    assert_eq!(report.dropped[0].op, "sqlite.indexed_by");
    assert_eq!(
        report.dropped[0].loss,
        Some(dendro_ir::LossKind::PerformanceOnly)
    );
    assert_eq!(report.hints.len(), 1);
    assert_eq!(report.hints[0].disposition, HintDisposition::Dropped);
    assert_eq!(
        report.hints[0].text.as_deref(),
        Some("INDEXED BY idx_users_name")
    );

    // Module: the op is gone from the block, uses point at the input.
    let names: Vec<&str> = block_ops(&module, entry)
        .iter()
        .map(|op| module.ops[op.0 as usize].name.as_str())
        .collect();
    assert_eq!(names, vec!["std.values", "std.limit", "std.return"]);
    let limit = op_named(&module, entry, "std.limit");
    assert_eq!(module.ops[limit.0 as usize].operands, vec![values]);
    verify(&module).expect("redirected module verifies");

    // A second apply must not re-legalize the dead arena entry.
    let second =
        legalize_apply(&mut module, "pg-16", silent_drop()).expect("already-legalized module");
    assert!(second.dropped.is_empty());
    assert!(second.hints.is_empty());
    verify(&module).expect("module still verifies");
}

#[test]
fn chained_hint_drops_redirect_through_every_layer() {
    let (mut module, entry) = start("chained_hints");
    let values = add(&mut module, entry, "std.values", vec![]);
    let inner = add(&mut module, entry, "sqlite.indexed_by", vec![values]);
    let outer = add(&mut module, entry, "sqlite.indexed_by", vec![inner]);
    let limited = add(&mut module, entry, "std.limit", vec![outer]);
    finish(&mut module, entry, limited);

    legalize_apply(&mut module, "pg-16", silent_drop()).expect("both hints are droppable");
    let limit = op_named(&module, entry, "std.limit");
    assert_eq!(
        module.ops[limit.0 as usize].operands,
        vec![values],
        "the surviving use must walk through the whole dropped chain"
    );
    verify(&module).expect("chained redirects verify");
}

#[test]
fn dropping_a_hint_without_input_but_live_result_is_an_explicit_error() {
    let (mut module, entry) = start("index_hint_no_input");
    let mut attrs = BTreeMap::new();
    attrs.insert(
        "hint".to_string(),
        Attr::Str("USE INDEX (idx_a)".to_string()),
    );
    let hinted = add_attr(&mut module, entry, "mysql.index_hint", vec![], attrs);
    let limited = add(&mut module, entry, "std.limit", vec![hinted]);
    finish(&mut module, entry, limited);
    let before = module.clone();

    let error = legalize_apply(&mut module, "pg-16", silent_drop())
        .expect_err("a used hint result without a pass-through input cannot be redirected");
    match error {
        LegalizeError::CannotDrop { op, target, reason } => {
            assert_eq!(op, "mysql.index_hint");
            assert_eq!(target, "pg-16");
            assert!(reason.contains("no pass-through input"), "{reason}");
        }
        other => panic!("expected CannotDrop, got {other:?}"),
    }
    assert_eq!(
        module, before,
        "preflight failure must not mutate the module"
    );
}

#[test]
fn hint_fallback_error_rejects_instead_of_mutating() {
    let (mut module, entry) = start("hint_error");
    let values = add(&mut module, entry, "std.values", vec![]);
    let hinted = add(&mut module, entry, "sqlite.indexed_by", vec![values]);
    finish(&mut module, entry, hinted);
    let before = module.clone();

    let policy = MigrationPolicy {
        hint_fallback: HintFallback::Error,
        ..MigrationPolicy::default()
    };
    let error = legalize_apply(&mut module, "pg-16", policy)
        .expect_err("hint_fallback=Error must reject the hint");
    match error {
        LegalizeError::Rejected { report, .. } => {
            assert_eq!(report.errors.len(), 1);
            assert_eq!(report.errors[0].op, "sqlite.indexed_by");
        }
        other => panic!("expected Rejected, got {other:?}"),
    }
    assert_eq!(
        module, before,
        "analysis rejection must not mutate the module"
    );
}

#[test]
fn preserve_as_comment_keeps_the_op_and_records_its_text() {
    let (mut module, entry) = start("hint_comment");
    let values = add(&mut module, entry, "std.values", vec![]);
    let hinted = add(&mut module, entry, "sqlite.indexed_by", vec![values]);
    let limited = add(&mut module, entry, "std.limit", vec![hinted]);
    finish(&mut module, entry, limited);
    let before = module.clone();

    let report = legalize_apply(&mut module, "pg-16", MigrationPolicy::default())
        .expect("hints default to PreserveAsComment");
    assert_eq!(
        report.hints[0].disposition,
        HintDisposition::PreserveAsComment
    );
    // No `text` attr on this op: the op name is the comment payload fallback.
    assert_eq!(report.hints[0].text.as_deref(), Some("sqlite.indexed_by"));
    assert!(report.dropped.is_empty());
    assert_eq!(module, before, "PreserveAsComment leaves the op in place");
    verify(&module).expect("module verifies");
}

// ---------------------------------------------------------------------------
// Exact recipes: lossless op renames
// ---------------------------------------------------------------------------

#[test]
fn mysql_upsert_renames_to_std_upsert_for_pg() {
    let (mut module, entry) = start("odku_to_pg");
    let values = add(&mut module, entry, "std.values", vec![]);
    let mut attrs = BTreeMap::new();
    attrs.insert("assignments".to_string(), Attr::Int(2));
    let upsert = add_attr(
        &mut module,
        entry,
        "mysql.on_duplicate_key_update",
        vec![values],
        attrs,
    );
    let limited = add(&mut module, entry, "std.limit", vec![upsert]);
    finish(&mut module, entry, limited);

    let report = legalize_apply(&mut module, "pg-16", MigrationPolicy::default())
        .expect("Exact(std.upsert) is a lossless rename");
    assert_eq!(report.exact.len(), 1);
    assert_eq!(report.exact[0].op, "mysql.on_duplicate_key_update");
    assert_eq!(report.exact[0].recipe, Some("std.upsert"));
    assert!(report.dropped.is_empty());

    let renamed = op_named(&module, entry, "std.upsert");
    let operation = &module.ops[renamed.0 as usize];
    assert_eq!(operation.operands, vec![values]);
    assert_eq!(operation.attrs.get("assignments"), Some(&Attr::Int(2)));
    // Origin is retained for diagnostics (policy.keep_origin defaults to true).
    assert_eq!(
        operation.attrs.get("origin"),
        Some(&Attr::Str("mysql.on_duplicate_key_update".to_string()))
    );
    verify(&module).expect("renamed module verifies");
}

#[test]
fn std_upsert_renames_to_mysql_on_duplicate_key_update() {
    let (mut module, entry) = start("upsert_to_mysql");
    let values = add(&mut module, entry, "std.values", vec![]);
    let upsert = add(&mut module, entry, "std.upsert", vec![values]);
    finish(&mut module, entry, upsert);

    let report = legalize_apply(&mut module, "mysql-8.0", MigrationPolicy::default())
        .expect("Exact(mysql.on_duplicate_key_update) is a lossless rename");
    assert_eq!(report.exact.len(), 1);
    assert_eq!(
        report.exact[0].recipe,
        Some("mysql.on_duplicate_key_update")
    );

    let renamed = op_named(&module, entry, "mysql.on_duplicate_key_update");
    assert_eq!(module.ops[renamed.0 as usize].operands, vec![values]);
    assert_eq!(
        module.ops[renamed.0 as usize].attrs.get("origin"),
        Some(&Attr::Str("std.upsert".to_string()))
    );
    verify(&module).expect("renamed module verifies");
}

#[test]
fn pg_returning_to_mysql_is_still_a_hard_error_in_apply() {
    let (mut module, entry) = start("returning");
    let values = add(&mut module, entry, "std.values", vec![]);
    let returned = add(&mut module, entry, "pg.returning", vec![values]);
    finish(&mut module, entry, returned);
    let before = module.clone();

    let error = legalize_apply(&mut module, "mysql-8.0", MigrationPolicy::default())
        .expect_err("MySQL has no RETURNING representation");
    match error {
        LegalizeError::Rejected { report, .. } => {
            assert_eq!(report.errors[0].op, "pg.returning");
        }
        other => panic!("expected Rejected, got {other:?}"),
    }

    let silent = MigrationPolicy {
        on_incompatible: OnIncompatible::Silent,
        ..MigrationPolicy::default()
    };
    let error = legalize_apply(&mut module, "mysql-8.0", silent)
        .expect_err("Silent alone must not drop a semantic op");
    assert!(matches!(error, LegalizeError::Rejected { .. }));
    assert_eq!(module, before);
}

// ---------------------------------------------------------------------------
// Unimplemented recipes are explicit errors (never silent no-ops)
// ---------------------------------------------------------------------------

#[test]
fn exact_recipe_without_a_registered_target_op_is_unsupported() {
    let (mut module, entry) = start("upsert_to_pg");
    let values = add(&mut module, entry, "std.values", vec![]);
    let upsert = add(&mut module, entry, "std.upsert", vec![values]);
    finish(&mut module, entry, upsert);
    let before = module.clone();

    // Analysis accepts Exact("pg.insert_on_conflict") ...
    let report = legalize(&module, "pg-16", MigrationPolicy::default())
        .expect("capability table declares an exact recipe");
    assert_eq!(report.exact[0].recipe, Some("pg.insert_on_conflict"));

    // ... but P4b1 has no op rename for it and must not silently leave it.
    let error = legalize_apply(&mut module, "pg-16", MigrationPolicy::default())
        .expect_err("pg.insert_on_conflict is not a registered op");
    match error {
        LegalizeError::UnsupportedRecipe {
            op,
            recipe,
            target,
            reason,
        } => {
            assert_eq!(op, "std.upsert");
            assert_eq!(recipe.as_deref(), Some("pg.insert_on_conflict"));
            assert_eq!(target, "pg-16");
            assert!(reason.contains("not a registered op"), "{reason}");
        }
        other => panic!("expected UnsupportedRecipe, got {other:?}"),
    }
    assert_eq!(module, before);
}

#[test]
fn lossy_rewrite_is_not_applied_in_p4b1() {
    let (mut module, entry) = start("distinct_on");
    let values = add(&mut module, entry, "std.values", vec![]);
    let distinct = add(&mut module, entry, "pg.distinct_on", vec![values]);
    finish(&mut module, entry, distinct);
    let before = module.clone();

    let policy = MigrationPolicy {
        allow_semantic_loss: true,
        ..MigrationPolicy::default()
    };
    let report = legalize(&module, "mysql-8.0", policy)
        .expect("analysis accepts the declared semantic loss");
    assert_eq!(report.lossy[0].recipe, Some("mysql.row_number"));

    let error = legalize_apply(&mut module, "mysql-8.0", policy)
        .expect_err("P4b1 does not implement the ROW_NUMBER rewrite");
    match error {
        LegalizeError::UnsupportedRecipe {
            op, recipe, reason, ..
        } => {
            assert_eq!(op, "pg.distinct_on");
            assert_eq!(recipe.as_deref(), Some("mysql.row_number"));
            assert!(reason.contains("lossy"), "{reason}");
        }
        other => panic!("expected UnsupportedRecipe, got {other:?}"),
    }
    assert_eq!(module, before);
}

#[test]
fn unsupported_semantic_op_accepted_by_analysis_is_not_dropped_by_apply() {
    // `allow_semantic_loss` makes analysis report a lossy disposition, but that
    // is a permission to *report* a loss, not a licence for P4b1 to delete the
    // op.  Apply must still refuse until a real lowering exists.
    let (mut module, entry) = start("returning_semantic");
    let values = add(&mut module, entry, "std.values", vec![]);
    let returned = add(&mut module, entry, "pg.returning", vec![values]);
    finish(&mut module, entry, returned);
    let before = module.clone();

    let policy = MigrationPolicy {
        on_incompatible: OnIncompatible::Silent,
        allow_semantic_loss: true,
        ..MigrationPolicy::default()
    };
    legalize(&module, "mysql-8.0", policy).expect("analysis accepts the explicit loss");
    let error = legalize_apply(&mut module, "mysql-8.0", policy)
        .expect_err("P4b1 has no lowering for RETURNING");
    assert!(matches!(error, LegalizeError::UnsupportedRecipe { .. }));
    assert_eq!(module, before);
}

// ---------------------------------------------------------------------------
// Analysis-only behavior is unchanged
// ---------------------------------------------------------------------------

#[test]
fn analysis_report_is_identical_to_apply_report_for_native_modules() {
    let (mut module, entry) = start("native");
    let values = add(&mut module, entry, "std.values", vec![]);
    let (_expr_op, bools) = module.add_op(
        entry,
        "std.expr",
        vec![],
        vec![Type::Bool],
        BTreeMap::new(),
        vec![],
    );
    let filtered = add(&mut module, entry, "std.filter", vec![values, bools[0]]);
    let projected = add(&mut module, entry, "std.project", vec![filtered]);
    finish(&mut module, entry, projected);
    let before = module.clone();

    let analysis = legalize(&module, "pg-16", MigrationPolicy::default()).expect("native");
    let applied = legalize_apply(&mut module, "pg-16", MigrationPolicy::default())
        .expect("native module needs no rewrites");
    assert_eq!(analysis, applied);
    assert_eq!(module, before, "Native ops are not touched");
}
