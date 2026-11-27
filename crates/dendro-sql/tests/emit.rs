//! IR v2 P4b2: target SQL emission and `EXPLAIN MIGRATION` reports.
//!
//! The query subset is produced by the SQLite frontend (P3), legalized for each
//! target and rendered with the shared `plan_to_sql`.  Every emitted statement
//! is re-parsed with the corresponding `sqlparser` dialect to prove the text is
//! syntactically valid there.

use std::collections::BTreeMap;

use dendro_ir::legalize::{
    HintDisposition, HintFallback, LegalizeError, MigrationPolicy, MigrationReport,
};
use dendro_ir::verify;
use dendro_ir::{Attr, FuncId, Module, ValueId};
use dendro_sql::emit::{emit_target_sql, render_migration_report, EmitError, EmitOutput};
use dendro_sql::plan::Plan;
use dendro_sql::sqlite_frontend::parse_sqlite_to_ssa;
use dendro_sql::ssa_bridge::plan_to_ssa;
use sqlparser::dialect::{Dialect, MySqlDialect, PostgreSqlDialect, SQLiteDialect};
use sqlparser::parser::Parser;

const TARGETS: [&str; 3] = ["pg-16", "mysql-8.0", "sqlite-3.50"];

fn target_dialect(target: &str) -> &'static dyn Dialect {
    match target {
        "pg-16" => &PostgreSqlDialect {},
        "mysql-8.0" => &MySqlDialect {},
        "sqlite-3.50" => &SQLiteDialect {},
        other => panic!("unexpected test target `{other}`"),
    }
}

fn lower(sql: &str) -> (Module, ValueId) {
    let (module, root) = parse_sqlite_to_ssa(sql)
        .unwrap_or_else(|err| panic!("parse_sqlite_to_ssa failed for `{sql}`: {err}"));
    verify(&module)
        .unwrap_or_else(|errors| panic!("lowered SSA for `{sql}` does not verify: {errors:?}"));
    (module, root)
}

fn emit(module: &Module, root: ValueId, target: &str) -> EmitOutput {
    emit_target_sql(module, root, target, MigrationPolicy::default())
        .unwrap_or_else(|err| panic!("emit to `{target}` failed: {err}"))
}

fn reparse(sql: &str, target: &str) {
    Parser::parse_sql(target_dialect(target), sql)
        .unwrap_or_else(|err| panic!("emitted SQL for `{target}` does not reparse: {err}\n{sql}"));
}

/// Emit one SQLite query to all three targets; assert expected fragments and
/// that every target dialect re-parses the result.
fn emit_all(sql: &str, expected: &[&str]) -> Vec<EmitOutput> {
    let (module, root) = lower(sql);
    TARGETS
        .iter()
        .map(|target| {
            let out = emit(&module, root, target);
            for fragment in expected {
                assert!(
                    out.sql.contains(fragment),
                    "emitted SQL for `{target}` is missing `{fragment}`:\n{}",
                    out.sql
                );
            }
            reparse(&out.sql, target);
            out
        })
        .collect()
}

/// Add `op` as a wrapper over `root`: the op is placed before `std.return`,
/// consumes `root` and becomes the returned value.
fn wrap_root(
    module: &mut Module,
    root: ValueId,
    op_name: &str,
    attrs: BTreeMap<String, Attr>,
) -> ValueId {
    let block = module.entry_block(FuncId(0));
    let return_op = module.blocks[block.0 as usize]
        .terminator
        .unwrap_or_else(|| panic!("module has no terminator for `{op_name}`"));
    let ty = module.value_type(root).clone();
    let (hint_op, results) = module.add_op(block, op_name, vec![root], vec![ty], attrs, Vec::new());
    // `add_op` appends after the existing terminator; move it before so the
    // terminator stays last and dominance holds.
    let block_ref = &mut module.blocks[block.0 as usize];
    block_ref.ops.retain(|id| *id != hint_op);
    let return_index = block_ref
        .ops
        .iter()
        .position(|id| *id == return_op)
        .unwrap_or_else(|| panic!("terminator missing from its block for `{op_name}`"));
    block_ref.ops.insert(return_index, hint_op);
    module.ops[return_op.0 as usize].operands[0] = results[0];
    verify(module)
        .unwrap_or_else(|errors| panic!("module with `{op_name}` does not verify: {errors:?}"));
    results[0]
}

fn hint_attrs(text: &str) -> BTreeMap<String, Attr> {
    let mut attrs = BTreeMap::new();
    attrs.insert("text".to_string(), Attr::Str(text.to_string()));
    attrs
}

#[test]
fn single_table_select_emits_to_every_target() {
    let outputs = emit_all("SELECT * FROM t", &["SELECT", "FROM"]);
    for out in &outputs {
        assert!(out.sql.starts_with("SELECT "), "{}", out.sql);
        assert!(
            !out.sql.contains("/*"),
            "unexpected hint comment: {}",
            out.sql
        );
        assert!(out.report.hints.is_empty());
    }
    // Identifier quoting is localized per target.
    assert!(outputs[0].sql.contains("\"t\""));
    assert!(outputs[1].sql.contains("`t`"));
    assert!(outputs[2].sql.contains("\"t\""));
}

#[test]
fn where_and_null_tests_emit() {
    emit_all(
        "SELECT id, name FROM users WHERE age > 18 AND name IS NOT NULL",
        &["WHERE", "age > 18", "IS NOT NULL", "users"],
    );
}

#[test]
fn order_and_limit_emit() {
    emit_all(
        "SELECT id FROM t ORDER BY id DESC LIMIT 5",
        &["ORDER BY id DESC", "LIMIT 5"],
    );
}

#[test]
fn join_emits() {
    let outputs = emit_all(
        "SELECT u.id, o.total FROM users AS u JOIN orders AS o ON u.id = o.user_id",
        &["JOIN", "ON u.id = o.user_id", "users", "orders"],
    );
    assert!(
        outputs[1].sql.contains("`users` AS `u`"),
        "{}",
        outputs[1].sql
    );
}

#[test]
fn group_by_and_having_emit() {
    emit_all(
        "SELECT dept, count(*) FROM emp GROUP BY dept HAVING count(*) > 1",
        &["GROUP BY dept", "HAVING count(*) > 1", "count(*)"],
    );
}

#[test]
fn preserve_as_comment_hint_is_prepended() {
    let (mut module, root) = lower("SELECT * FROM t");
    let root = wrap_root(
        &mut module,
        root,
        "sqlite.indexed_by",
        hint_attrs("INDEXED BY idx_t"),
    );
    let original = module.clone();

    // PG drops the SQLite hint through the hint path; the default policy keeps
    // it as an SQL comment instead of losing it.
    let out = emit(&module, root, "pg-16");
    assert_eq!(out.report.hints.len(), 1);
    assert_eq!(
        out.report.hints[0].disposition,
        HintDisposition::PreserveAsComment
    );
    assert!(
        out.sql
            .starts_with("/* sqlite.indexed_by: INDEXED BY idx_t */\nSELECT "),
        "hint comment must precede the statement:\n{}",
        out.sql
    );
    reparse(&out.sql, "pg-16");
    // Emission legalizes a clone; the caller's module is untouched.
    assert_eq!(module, original);
    verify(&module).expect("caller module stays valid");
}

#[test]
fn hint_drop_policy_emits_plain_sql_and_reports_drop() {
    let (mut module, root) = lower("SELECT * FROM t");
    let root = wrap_root(
        &mut module,
        root,
        "sqlite.indexed_by",
        hint_attrs("INDEXED BY idx_t"),
    );
    let policy = MigrationPolicy {
        hint_fallback: HintFallback::Drop,
        ..MigrationPolicy::default()
    };
    let out = emit_target_sql(&module, root, "pg-16", policy).expect("drop policy is legal");
    assert!(!out.sql.contains("/*"), "{}", out.sql);
    assert_eq!(out.report.hints[0].disposition, HintDisposition::Dropped);
    assert_eq!(out.report.dropped.len(), 1);
}

#[test]
fn native_hint_without_placement_fails_closed() {
    let (mut module, root) = lower("SELECT * FROM t");
    let root = wrap_root(
        &mut module,
        root,
        "sqlite.indexed_by",
        hint_attrs("INDEXED BY idx_t"),
    );
    // SQLite supports INDEXED BY natively, but P4b2 has no placement support.
    // This must be an explicit Unsupported error, not a silent drop.
    let err = emit_target_sql(&module, root, "sqlite-3.50", MigrationPolicy::default())
        .expect_err("native hint placement is not implemented yet");
    match err {
        EmitError::Unsupported { target, detail } => {
            assert_eq!(target, "sqlite-3.50");
            assert!(detail.contains("sqlite.indexed_by"), "{detail}");
            assert!(detail.contains("native"), "{detail}");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

#[test]
fn pg_returning_to_mysql_is_a_hard_legalize_error() {
    let (mut module, root) = lower("SELECT * FROM t");
    let root = wrap_root(&mut module, root, "pg.returning", BTreeMap::new());

    let err = emit_target_sql(&module, root, "mysql-8.0", MigrationPolicy::default())
        .expect_err("MySQL 8.0 has no RETURNING");
    match err {
        EmitError::Legalize(LegalizeError::Rejected { target, report }) => {
            assert_eq!(target, "mysql-8.0");
            assert_eq!(report.errors.len(), 1);
            assert_eq!(report.errors[0].op, "pg.returning");
        }
        other => panic!("expected Rejected, got {other:?}"),
    }
}

#[test]
fn std_upsert_has_no_emission_and_fails_explicitly() {
    let (mut module, root) = lower("SELECT * FROM t");
    let root = wrap_root(&mut module, root, "std.upsert", BTreeMap::new());

    for target in ["pg-16", "sqlite-3.50"] {
        let err = emit_target_sql(&module, root, target, MigrationPolicy::default())
            .expect_err("upsert DML emission is P4b2 out of scope");
        // The capability recipe is not a registered op yet, so P4b1 refuses it
        // as an explicit UnsupportedRecipe instead of silently emitting SELECT.
        match err {
            EmitError::Legalize(LegalizeError::UnsupportedRecipe { op, .. }) => {
                assert_eq!(op, "std.upsert");
            }
            other => panic!("expected UnsupportedRecipe for `{target}`, got {other:?}"),
        }
    }
}

#[test]
fn undecodable_join_shape_is_unsupported() {
    let plan = Plan::Join {
        kind: "right",
        on: dendro_sql::plan::parse_expr_text_pub("a.id = b.id").expect("test expression"),
        left: Box::new(Plan::Scan {
            table: "a".to_string(),
            alias: None,
            version: None,
        }),
        right: Box::new(Plan::Scan {
            table: "b".to_string(),
            alias: None,
            version: None,
        }),
    };
    let (module, root) = plan_to_ssa(&plan).expect("join lowers to SSA");
    let err = emit_target_sql(&module, root, "pg-16", MigrationPolicy::default())
        .expect_err("`right` join has no decode/emit path");
    match err {
        EmitError::Unsupported { detail, .. } => {
            assert!(detail.contains("unsupported join kind `right`"), "{detail}");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

#[test]
fn unrenderable_values_plan_is_unsupported() {
    let (module, root) = plan_to_ssa(&Plan::Values).expect("values lowers to SSA");
    let err = emit_target_sql(&module, root, "pg-16", MigrationPolicy::default())
        .expect_err("standalone VALUES has no FROM emission");
    match err {
        EmitError::Unsupported { detail, .. } => {
            assert!(detail.contains("Values"), "{detail}");
        }
        other => panic!("expected Unsupported, got {other:?}"),
    }
}

#[test]
fn explain_migration_report_is_readable_and_stable() {
    let (mut module, root) = lower("SELECT * FROM t WHERE id > 1");
    let root = wrap_root(
        &mut module,
        root,
        "sqlite.indexed_by",
        hint_attrs("INDEXED BY idx_t"),
    );
    let out = emit(&module, root, "pg-16");
    let report: &MigrationReport = &out.report;
    let text = render_migration_report(report);

    assert!(text.starts_with("EXPLAIN MIGRATION\n"));
    assert!(text.contains("native ("));
    assert!(text.contains("exact (0)"));
    assert!(text.contains("lossy (0)"));
    assert!(text.contains("dropped (0)"));
    assert!(text.contains("hints (1)"));
    assert!(text.contains("errors (0)"));
    assert!(text.contains("std.filter | loss=none | native"));
    assert!(text
        .contains("sqlite.indexed_by | disposition=preserve_as_comment | text=INDEXED BY idx_t"));
    assert_eq!(text, render_migration_report(report));
}

#[test]
fn unknown_target_is_a_legalize_error() {
    let (module, root) = lower("SELECT * FROM t");
    let err = emit_target_sql(&module, root, "oracle-19", MigrationPolicy::default())
        .expect_err("unknown target");
    match err {
        EmitError::Legalize(LegalizeError::UnknownTarget { target }) => {
            assert_eq!(target, "oracle-19");
        }
        other => panic!("expected UnknownTarget, got {other:?}"),
    }
}
