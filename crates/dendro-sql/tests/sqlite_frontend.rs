//! IR v2 P3a: SQLite sltAST → SSA lowering, verified against the v1 plan.
//!
//! Differential policy: for every sample the legacy
//! `parse_batch(Sqlite)` + `build_plan` path supports, the decoded SSA plan
//! must be structurally equal.  Samples the legacy path rejects are not
//! asserted equal (there is nothing to compare against); the supported ones
//! are covered by the tests below.

use dendro_ir::verify;
use dendro_sql::dialect::SqlDialect;
use dendro_sql::parse::parse_batch;
use dendro_sql::plan::{build_plan, Plan};
use dendro_sql::sqlite_frontend::parse_sqlite_to_ssa;
use dendro_sql::ssa_bridge::ssa_to_plan;
use sqlparser::ast::Statement;

fn legacy_plan(sql: &str) -> Option<Plan> {
    let statements = parse_batch(sql, SqlDialect::Sqlite).ok()?;
    if statements.len() != 1 {
        return None;
    }
    let Statement::Query(query) = &statements[0] else {
        return None;
    };
    build_plan(query).ok()
}

fn lower(sql: &str) -> (dendro_ir::Module, dendro_ir::ValueId) {
    let (module, root) = parse_sqlite_to_ssa(sql)
        .unwrap_or_else(|err| panic!("parse_sqlite_to_ssa failed for `{sql}`: {err}"));
    verify(&module)
        .unwrap_or_else(|errors| panic!("lowered SSA for `{sql}` does not verify: {errors:?}"));
    (module, root)
}

/// Lower, verify, decode back to a v1 plan and require structural equality
/// with the sqlparser path.
fn assert_matches_legacy(sql: &str) -> Plan {
    let (module, root) = lower(sql);
    let new_plan = ssa_to_plan(&module, root)
        .unwrap_or_else(|err| panic!("ssa_to_plan failed for `{sql}`: {err}"));
    let old_plan = legacy_plan(sql)
        .unwrap_or_else(|| panic!("legacy path unexpectedly rejects `{sql}`; audit the sample"));
    assert_eq!(new_plan, old_plan, "plan mismatch for `{sql}`");
    new_plan
}

fn assert_unsupported(sql: &str, needle: &str) {
    let err = parse_sqlite_to_ssa(sql)
        .err()
        .unwrap_or_else(|| panic!("expected `{sql}` to be unsupported"));
    assert!(
        err.contains(needle),
        "error for `{sql}` should mention `{needle}`, got: {err}"
    );
}

#[test]
fn select_star_matches_legacy() {
    let plan = assert_matches_legacy("SELECT * FROM t");
    match plan {
        Plan::Project {
            wildcard,
            names,
            exprs,
            ..
        } => {
            assert!(wildcard);
            assert!(names.is_empty());
            assert!(exprs.is_empty());
        }
        other => panic!("expected a projection root, got {other:?}"),
    }
}

#[test]
fn column_projection_and_alias_match_legacy() {
    assert_matches_legacy("SELECT id, name AS n FROM users");
    assert_matches_legacy("SELECT t.id, t.name FROM t");
    assert_matches_legacy("SELECT abs(x) FROM t");
}

#[test]
fn where_comparison_logic_and_null_tests_match_legacy() {
    assert_matches_legacy("SELECT * FROM t WHERE id = 1");
    assert_matches_legacy("SELECT * FROM t WHERE id = 1 AND name IS NULL");
    assert_matches_legacy("SELECT * FROM t WHERE name IS NOT NULL");
    assert_matches_legacy("SELECT * FROM t WHERE x = 1 OR y < 2");
    assert_matches_legacy("SELECT * FROM t WHERE NOT active");
    assert_matches_legacy("SELECT * FROM t WHERE x = -1");
    assert_matches_legacy("SELECT * FROM t WHERE x = 1.5 AND s <> 'text' AND n = NULL");
    assert_matches_legacy("SELECT * FROM t WHERE flag = TRUE");
    assert_matches_legacy("SELECT * FROM t WHERE flag = FALSE");
}

#[test]
fn where_in_between_and_like_match_legacy() {
    assert_matches_legacy("SELECT * FROM t WHERE a IN (1, 2)");
    assert_matches_legacy("SELECT * FROM t WHERE a NOT IN (1, 2)");
    assert_matches_legacy("SELECT * FROM t WHERE a BETWEEN 1 AND 10");
    assert_matches_legacy("SELECT * FROM t WHERE a NOT BETWEEN 1 AND 10");
    assert_matches_legacy("SELECT * FROM t WHERE s LIKE 'a%'");
}

#[test]
fn order_limit_offset_match_legacy() {
    assert_matches_legacy("SELECT a FROM t ORDER BY a DESC, b LIMIT 10 OFFSET 2");
    assert_matches_legacy("SELECT a FROM t ORDER BY a");
    assert_matches_legacy("SELECT a FROM t LIMIT 3");
}

#[test]
fn constant_select_without_from_matches_legacy() {
    assert_matches_legacy("SELECT 1");
    assert_matches_legacy("SELECT 1 AS one");
    assert_matches_legacy("SELECT 'x'");
}

#[test]
fn mixed_wildcard_and_expressions_match_legacy() {
    assert_matches_legacy("SELECT *, id FROM t");
}

#[test]
fn unsupported_constructs_fail_loudly() {
    assert_unsupported("SELECT * FROM a JOIN b ON a.id = b.id", "JOIN");
    assert_unsupported("SELECT count(*) FROM t", "aggregate function");
    assert_unsupported("SELECT sum(v) FROM t", "aggregate function");
    assert_unsupported("SELECT a FROM t GROUP BY a", "GROUP BY");
    assert_unsupported("SELECT a FROM t HAVING a > 1", "HAVING");
    assert_unsupported("SELECT DISTINCT a FROM t", "DISTINCT");
    assert_unsupported("SELECT * FROM (SELECT 1) AS s", "subquery in FROM");
    assert_unsupported("SELECT (SELECT 1) FROM t", "expression operator TK_SELECT");
    assert_unsupported("WITH w AS (SELECT 1) SELECT * FROM w", "WITH/CTE");
    assert_unsupported("SELECT 1 UNION SELECT 2", "compound SELECT");
    assert_unsupported("SELECT t.* FROM t", "qualified wildcard");
    assert_unsupported("SELECT a FROM t ORDER BY a NULLS FIRST", "NULLS FIRST");
    assert_unsupported("SELECT * FROM t WHERE a IN (SELECT b FROM u)", "IN (SELECT");
    assert_unsupported("SELECT * FROM t WHERE a LIKE 'x' ESCAPE 1", "LIKE ESCAPE");
    assert_unsupported("SELECT * FROM t WHERE a = ?", "TK_VARIABLE");
    assert_unsupported("INSERT INTO t VALUES (1)", "INSERT");
    assert_unsupported("UPDATE t SET a = 1", "UPDATE");
    assert_unsupported("DELETE FROM t", "DELETE");
    assert_unsupported("CREATE TABLE t (a INT)", "CREATE");
    assert_unsupported("SELECT 1; SELECT 2", "exactly one statement");
    assert_unsupported("", "empty statement");
}

#[test]
fn identifiers_are_lowercased_only_for_table_names() {
    // v1 `Plan::Scan` lowercases the short table name but preserves the alias;
    // the differential test above already compares the plan, this pins the
    // attribute shape through the decoded plan.
    let plan = assert_matches_legacy("SELECT * FROM Users AS U");
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Scan { table, alias, .. } => {
                assert_eq!(table, "users");
                assert_eq!(alias.as_deref(), Some("U"));
            }
            other => panic!("expected scan under project, got {other:?}"),
        },
        other => panic!("expected projection root, got {other:?}"),
    }
}
