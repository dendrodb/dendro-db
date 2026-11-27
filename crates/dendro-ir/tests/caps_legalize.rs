//! P4a: capability table queries, legalization policy/report semantics and
//! regen-caps schema validation.
//!
//! These tests depend only on `dendro-ir`; no `dendro-sql` engine is involved.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use dendro_ir::caps::{lookup_target, targets, LossKind, Support};
use dendro_ir::legalize::{
    legalize, HintDisposition, HintFallback, LegalizeError, MigrationPolicy, MigrationReport,
    OnIncompatible,
};
use dendro_ir::{BlockId, Module, Type};

// ---------------------------------------------------------------------------
// Module builders
// ---------------------------------------------------------------------------

fn plan() -> Type {
    Type::Other("plan".to_string())
}

fn add(
    module: &mut Module,
    block: BlockId,
    name: &str,
    operands: Vec<dendro_ir::ValueId>,
) -> dendro_ir::ValueId {
    let (_op, results) =
        module.add_op(block, name, operands, vec![plan()], BTreeMap::new(), vec![]);
    results[0]
}

fn finish(module: &mut Module, block: BlockId, value: dendro_ir::ValueId) {
    module.add_op(
        block,
        "std.return",
        vec![value],
        vec![],
        BTreeMap::new(),
        vec![],
    );
}

fn start(name: &str) -> (Module, BlockId) {
    let mut module = Module::new();
    let (_func, entry) = module.add_function(name, Vec::new(), plan());
    (module, entry)
}

/// One op of every baseline op except `std.return`/`std.values`.
fn baseline_module() -> Module {
    let (mut module, entry) = start("baseline");
    let values = add(&mut module, entry, "std.values", vec![]);
    let (_expr_op, bools) = module.add_op(
        entry,
        "std.expr",
        vec![],
        vec![Type::Bool],
        BTreeMap::new(),
        vec![],
    );
    let pred = bools[0];
    let filtered = add(&mut module, entry, "std.filter", vec![values, pred]);
    let projected = add(&mut module, entry, "std.project", vec![filtered]);
    let sorted = add(&mut module, entry, "std.sort", vec![projected]);
    let limited = add(&mut module, entry, "std.limit", vec![sorted]);
    let distinct = add(&mut module, entry, "std.distinct", vec![limited]);
    let aggregated = add(&mut module, entry, "std.aggregate", vec![distinct]);
    let joined = add(
        &mut module,
        entry,
        "std.join",
        vec![aggregated, aggregated, pred],
    );
    let unioned = add(&mut module, entry, "std.setop", vec![joined, joined]);
    finish(&mut module, entry, unioned);
    module
}

fn returning_module() -> Module {
    let (mut module, entry) = start("returning");
    let values = add(&mut module, entry, "std.values", vec![]);
    let returned = add(&mut module, entry, "pg.returning", vec![values]);
    finish(&mut module, entry, returned);
    module
}

fn indexed_by_module() -> Module {
    let (mut module, entry) = start("indexed_by");
    let values = add(&mut module, entry, "std.values", vec![]);
    let hinted = add(&mut module, entry, "sqlite.indexed_by", vec![values]);
    finish(&mut module, entry, hinted);
    module
}

fn index_hint_module() -> Module {
    let (mut module, entry) = start("index_hint");
    let values = add(&mut module, entry, "std.values", vec![]);
    let hinted = add(&mut module, entry, "mysql.index_hint", vec![values]);
    finish(&mut module, entry, hinted);
    module
}

fn distinct_on_module() -> Module {
    let (mut module, entry) = start("distinct_on");
    let values = add(&mut module, entry, "std.values", vec![]);
    let distinct = add(&mut module, entry, "pg.distinct_on", vec![values]);
    finish(&mut module, entry, distinct);
    module
}

fn rejected(err: LegalizeError) -> MigrationReport {
    match err {
        LegalizeError::Rejected { report, .. } => *report,
        other => panic!("expected a rejected report, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// Capability table
// ---------------------------------------------------------------------------

const BASELINE_OPS: [&str; 12] = [
    "std.values",
    "std.scan",
    "std.filter",
    "std.project",
    "std.join",
    "std.aggregate",
    "std.distinct",
    "std.sort",
    "std.limit",
    "std.setop",
    "std.return",
    "std.expr",
];

const REPRESENTATIVE_OPS: [&str; 7] = [
    "std.upsert",
    "pg.distinct_on",
    "pg.returning",
    "mysql.on_duplicate_key_update",
    "mysql.index_hint",
    "mysql.optimizer_hint",
    "sqlite.indexed_by",
];

#[test]
fn every_target_has_the_mandatory_capability_rows() {
    let ids: Vec<String> = targets().iter().map(|target| target.id()).collect();
    assert_eq!(ids, vec!["mysql-8.0", "pg-16", "sqlite-3.50"]);
    for target in targets() {
        for op in BASELINE_OPS.iter().chain(REPRESENTATIVE_OPS.iter()) {
            assert!(
                target.capability(op).is_some(),
                "{} is missing `{op}`",
                target.id()
            );
        }
        for op in BASELINE_OPS {
            assert_eq!(
                target.capability(op),
                Some(Support::Native),
                "{}/{}",
                target.id(),
                op
            );
        }
    }
}

#[test]
fn representative_matrix_matches_the_design() {
    let pg = lookup_target("pg-16").expect("pg-16");
    let mysql = lookup_target("mysql-8.0").expect("mysql-8.0");
    let sqlite = lookup_target("sqlite-3.50").expect("sqlite-3.50");

    assert_eq!(pg.capability("pg.returning"), Some(Support::Native));
    assert_eq!(mysql.capability("pg.returning"), Some(Support::Unsupported));
    assert_eq!(sqlite.capability("pg.returning"), Some(Support::Native));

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
    assert_eq!(
        mysql.capability("sqlite.indexed_by"),
        Some(Support::Lossy(
            "mysql.index_hint",
            LossKind::PerformanceOnly
        ))
    );
    assert_eq!(
        pg.capability("std.upsert"),
        Some(Support::Exact("pg.insert_on_conflict"))
    );
}

// ---------------------------------------------------------------------------
// Legalization
// ---------------------------------------------------------------------------

#[test]
fn native_modules_are_clean_on_every_target() {
    for target in targets() {
        let report = legalize(&baseline_module(), &target.id(), MigrationPolicy::default())
            .unwrap_or_else(|err| panic!("{}: {err}", target.id()));
        assert!(report.errors.is_empty());
        assert!(!report.native.is_empty());
        assert!(report.exact.is_empty());
        assert!(report.lossy.is_empty());
        assert!(report.dropped.is_empty());
        assert!(report.hints.is_empty());
        assert!(!report.has_loss());
    }
}

#[test]
fn returning_to_mysql_is_a_hard_error_even_when_silent() {
    let error = legalize(&returning_module(), "mysql-8.0", MigrationPolicy::default())
        .expect_err("pg.returning has no MySQL representation");
    let report = rejected(error);
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].op, "pg.returning");
    assert_eq!(report.errors[0].target, "mysql-8.0");
    assert!(report.errors[0].message.contains("allow_semantic_loss"));

    let silent = MigrationPolicy {
        on_incompatible: OnIncompatible::Silent,
        ..MigrationPolicy::default()
    };
    let report = rejected(
        legalize(&returning_module(), "mysql-8.0", silent)
            .expect_err("Silent alone must not accept a semantic unsupported op"),
    );
    assert_eq!(report.errors[0].op, "pg.returning");
}

#[test]
fn allow_semantic_loss_is_the_explicit_switch() {
    let policy = MigrationPolicy {
        on_incompatible: OnIncompatible::Silent,
        allow_semantic_loss: true,
        ..MigrationPolicy::default()
    };
    let report = legalize(&returning_module(), "mysql-8.0", policy)
        .expect("explicit semantic loss must be accepted");
    assert!(report.errors.is_empty());
    assert!(report.has_loss());
    assert_eq!(report.lossy.len(), 1);
    assert_eq!(report.lossy[0].op, "pg.returning");
    assert_eq!(report.lossy[0].loss, Some(LossKind::SemanticsChanged));
}

#[test]
fn semantic_lossy_rewrite_needs_allow_semantic_loss() {
    let error = legalize(
        &distinct_on_module(),
        "mysql-8.0",
        MigrationPolicy::default(),
    )
    .expect_err("DISTINCT ON rewrite changes semantics by default");
    let report = rejected(error);
    assert_eq!(report.errors[0].op, "pg.distinct_on");

    let policy = MigrationPolicy {
        allow_semantic_loss: true,
        ..MigrationPolicy::default()
    };
    let report = legalize(&distinct_on_module(), "mysql-8.0", policy)
        .expect("allow_semantic_loss accepts the declared lossy rewrite");
    assert_eq!(report.lossy.len(), 1);
    assert_eq!(report.lossy[0].loss, Some(LossKind::SemanticsChanged));
    assert_eq!(report.lossy[0].recipe, Some("mysql.row_number"));
}

#[test]
fn indexed_by_to_pg_is_dropped_under_silent_and_can_error() {
    // Silent + hint_fallback=Drop: the hint disappears, but is reported.
    let silent_drop = MigrationPolicy {
        on_incompatible: OnIncompatible::Silent,
        hint_fallback: HintFallback::Drop,
        ..MigrationPolicy::default()
    };
    let report = legalize(&indexed_by_module(), "pg-16", silent_drop)
        .expect("droppable hint may be dropped under Silent");
    assert_eq!(report.dropped.len(), 1);
    assert_eq!(report.dropped[0].op, "sqlite.indexed_by");
    assert_eq!(
        report.dropped[0].loss,
        Some(LossKind::PerformanceOnly),
        "an index hint is only a performance loss"
    );
    assert_eq!(report.hints.len(), 1);
    assert_eq!(report.hints[0].disposition, HintDisposition::Dropped);

    // Default: preserve as a comment rather than drop/error.
    let report = legalize(&indexed_by_module(), "pg-16", MigrationPolicy::default())
        .expect("hints default to PreserveAsComment");
    assert!(report.dropped.is_empty());
    assert_eq!(
        report.hints[0].disposition,
        HintDisposition::PreserveAsComment
    );

    // Explicit fallback=Error is a hard failure even though the op is droppable.
    let error_policy = MigrationPolicy {
        hint_fallback: HintFallback::Error,
        ..MigrationPolicy::default()
    };
    let report = rejected(
        legalize(&indexed_by_module(), "pg-16", error_policy)
            .expect_err("hint_fallback=Error must reject the hint"),
    );
    assert_eq!(report.errors[0].op, "sqlite.indexed_by");
}

#[test]
fn hint_dispositions_are_fully_reported() {
    // Native.
    let report = legalize(
        &indexed_by_module(),
        "sqlite-3.50",
        MigrationPolicy::default(),
    )
    .expect("SQLite supports INDEXED BY");
    assert_eq!(report.hints[0].disposition, HintDisposition::Native);

    // Translated (performance-only loss, allowed on the hint path even though
    // max_loss defaults to MetadataOnly).
    let report = legalize(
        &indexed_by_module(),
        "mysql-8.0",
        MigrationPolicy::default(),
    )
    .expect("indexed_by -> MySQL index hint is a performance translation");
    assert_eq!(report.hints[0].disposition, HintDisposition::Translated);
    assert!(report.hints[0].detail.contains("mysql.index_hint"));
    assert!(report.dropped.is_empty());

    // PreserveAsComment (a hint with no target translation).
    let report = legalize(&index_hint_module(), "pg-16", MigrationPolicy::default())
        .expect("unsupported hint is preserved as a comment");
    assert_eq!(
        report.hints[0].disposition,
        HintDisposition::PreserveAsComment
    );
    assert!(report.dropped.is_empty());
}

#[test]
fn missing_capability_row_is_an_explicit_error() {
    // std.window is registered but deliberately absent from the P4a matrix.
    let (mut module, entry) = start("window");
    let values = add(&mut module, entry, "std.values", vec![]);
    let windowed = add(&mut module, entry, "std.window", vec![values]);
    finish(&mut module, entry, windowed);

    let report = rejected(
        legalize(&module, "pg-16", MigrationPolicy::default())
            .expect_err("a target profile must be explicit about every op"),
    );
    assert_eq!(report.errors[0].op, "std.window");
    assert!(report.errors[0].message.contains("no capability entry"));
}

#[test]
fn unknown_target_is_rejected() {
    let error = legalize(&baseline_module(), "oracle-19", MigrationPolicy::default())
        .expect_err("unknown target");
    assert_eq!(
        error,
        LegalizeError::UnknownTarget {
            target: "oracle-19".to_string()
        }
    );
}

#[test]
fn invalid_module_is_rejected_before_capability_lookup() {
    let mut module = Module::new();
    let (_func, entry) = module.add_function("empty", Vec::new(), plan());
    let _ = entry;
    let error = legalize(&module, "pg-16", MigrationPolicy::default())
        .expect_err("a module without a terminator cannot be legalized");
    assert!(matches!(error, LegalizeError::InvalidModule { .. }));
}

// ---------------------------------------------------------------------------
// regen-caps conformance
// ---------------------------------------------------------------------------

fn regen_caps() -> Command {
    Command::new(env!("CARGO_BIN_EXE_regen-caps"))
}

fn temp_caps(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("dendro-ir-caps-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp caps dir");
    dir
}

fn run_check(dir: &Path) -> Output {
    regen_caps()
        .args(["--check", "--caps-dir"])
        .arg(dir)
        .output()
        .expect("run regen-caps --check")
}

fn assert_schema_error(dir: &Path, needle: &str) {
    let output = run_check(dir);
    assert!(
        !output.status.success(),
        "expected a schema failure, got success:\n{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(needle),
        "expected stderr to contain `{needle}`, got:\n{stderr}"
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn committed_table_is_up_to_date() {
    let output = regen_caps()
        .arg("--check")
        .output()
        .expect("run regen-caps --check");
    assert!(
        output.status.success(),
        "caps_gen.rs is stale. stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn generated_output_is_deterministic() {
    let first = regen_caps()
        .arg("--stdout")
        .output()
        .expect("run regen-caps");
    let second = regen_caps()
        .arg("--stdout")
        .output()
        .expect("run regen-caps");
    assert!(first.status.success(), "{:?}", first.status);
    assert!(second.status.success(), "{:?}", second.status);
    assert!(!first.stdout.is_empty());
    assert_eq!(
        first.stdout, second.stdout,
        "same capability tables must generate identical bytes"
    );
    let text = String::from_utf8_lossy(&first.stdout);
    assert!(text.contains("source_hash:"));
    assert!(text.contains("pub static TARGETS: &[TargetProfile]"));
}

#[test]
fn unknown_op_is_rejected() {
    let dir = temp_caps("unknown-op");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.pg-16]\n\"std.not_registered\" = \"native\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "unknown op");
}

#[test]
fn regen_caps_rejects_unknown_target() {
    let dir = temp_caps("unknown-target");
    fs::write(
        dir.join("oracle-19.toml"),
        "[target.oracle-19]\n\"std.filter\" = \"native\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "unknown target dialect");

    let dir = temp_caps("unknown-version");
    fs::write(
        dir.join("pg-99.toml"),
        "[target.pg-99]\n\"std.filter\" = \"native\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "unknown target `pg-99`");
}

#[test]
fn unknown_support_and_loss_are_rejected() {
    let dir = temp_caps("bad-support");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.pg-16]\n\"std.filter\" = \"maybe\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "unknown support");

    let dir = temp_caps("bad-loss");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.pg-16]\n\"std.filter\" = \"lossy:std.filter:unknown\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "unknown loss");
}

#[test]
fn malformed_rows_and_section_mismatch_are_rejected() {
    let dir = temp_caps("unquoted-key");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.pg-16]\nstd.filter = \"native\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "expected a quoted string");

    let dir = temp_caps("wrong-file");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.mysql-8.0]\n\"std.filter\" = \"native\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "section targets");
}

#[test]
fn duplicate_rows_are_rejected() {
    let dir = temp_caps("duplicate");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.pg-16]\n\"std.filter\" = \"native\"\n\"std.filter\" = \"native\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "duplicate capability row");
}

#[test]
fn drop_and_hint_losses_are_schema_checked() {
    let dir = temp_caps("drop-non-droppable");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.pg-16]\n\"std.filter\" = \"drop:performance\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "requires the `Droppable` trait");

    let dir = temp_caps("hint-semantic");
    fs::write(
        dir.join("pg-16.toml"),
        "[target.pg-16]\n\"sqlite.indexed_by\" = \"drop:semantics\"\n",
    )
    .expect("write table");
    assert_schema_error(&dir, "cannot declare a semantic/data loss");
}
