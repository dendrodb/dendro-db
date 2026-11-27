//! IR v2 P3a/P3b: SQLite sltAST → SSA lowering, verified against the v1 plan.
//!
//! Differential policy: for every sample the legacy
//! `parse_batch(Sqlite)` + `build_plan` path supports, the decoded SSA plan
//! must be structurally equal.  Samples the legacy path rejects (or mishandles,
//! such as comma joins or `SELECT ALL`) are not asserted equal; they are
//! covered by shape/verify assertions instead.

use dendro_ir::{verify, Module, Operation, ValueDef, ValueId};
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

fn attr_str<'a>(op: &'a Operation, key: &str) -> &'a str {
    match op.attrs.get(key) {
        Some(dendro_ir::Attr::Str(value)) => value,
        other => panic!("expected string attribute `{key}`, got {other:?}"),
    }
}

fn attr_int(op: &Operation, key: &str) -> i64 {
    match op.attrs.get(key) {
        Some(dendro_ir::Attr::Int(value)) => *value,
        other => panic!("expected int attribute `{key}`, got {other:?}"),
    }
}

fn attr_bool(op: &Operation, key: &str) -> bool {
    match op.attrs.get(key) {
        Some(dendro_ir::Attr::Bool(value)) => *value,
        other => panic!("expected bool attribute `{key}`, got {other:?}"),
    }
}

fn aggregate_op(module: &Module) -> &Operation {
    module
        .ops
        .iter()
        .find(|op| op.name == "std.aggregate")
        .expect("expected a std.aggregate op")
}

fn defining_op(module: &Module, value: ValueId) -> &Operation {
    match module.values[value.0 as usize].def {
        ValueDef::Op { op, .. } => &module.ops[op.0 as usize],
        other => panic!("expected an op-defined value, got {other:?}"),
    }
}

fn join_ops(module: &Module) -> Vec<&Operation> {
    module
        .ops
        .iter()
        .filter(|op| op.name == "std.join")
        .collect()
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
fn inner_and_left_join_on_match_legacy() {
    let plan = assert_matches_legacy("SELECT * FROM a JOIN b ON a.id = b.id");
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Join {
                kind, left, right, ..
            } => {
                assert_eq!(kind, "inner");
                assert!(matches!(*left, Plan::Scan { .. }));
                assert!(matches!(*right, Plan::Scan { .. }));
            }
            other => panic!("expected a join under the projection, got {other:?}"),
        },
        other => panic!("expected a projection root, got {other:?}"),
    }
    assert_matches_legacy("SELECT * FROM a INNER JOIN b ON a.id = b.id");

    let plan = assert_matches_legacy("SELECT a.id FROM a LEFT JOIN b ON a.id = b.id");
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Join { kind, .. } => assert_eq!(kind, "left"),
            other => panic!("expected a left join under the projection, got {other:?}"),
        },
        other => panic!("expected a projection root, got {other:?}"),
    }
}

#[test]
fn three_table_chain_is_left_deep_and_matches_legacy() {
    let plan = assert_matches_legacy(
        "SELECT * FROM a JOIN b ON a.id = b.id JOIN c ON b.id = c.id",
    );
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Join { right, left, .. } => {
                assert!(matches!(*right, Plan::Scan { .. }));
                assert!(matches!(*left, Plan::Join { .. }));
            }
            other => panic!("expected a join root, got {other:?}"),
        },
        other => panic!("expected a projection root, got {other:?}"),
    }
}

#[test]
fn join_aliases_match_legacy() {
    let plan =
        assert_matches_legacy("SELECT x.id FROM a AS x JOIN b AS y ON x.id = y.id WHERE y.v > 0");
    // Plan: Project -> Filter -> Join -> (Scan a/x, Scan b/y)
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Filter { input, .. } => match *input {
                Plan::Join { left, right, .. } => {
                    match *left {
                        Plan::Scan { table, alias, .. } => {
                            assert_eq!(table, "a");
                            assert_eq!(alias.as_deref(), Some("x"));
                        }
                        other => panic!("expected scan a under the join, got {other:?}"),
                    }
                    match *right {
                        Plan::Scan { table, alias, .. } => {
                            assert_eq!(table, "b");
                            assert_eq!(alias.as_deref(), Some("y"));
                        }
                        other => panic!("expected scan b under the join, got {other:?}"),
                    }
                }
                other => panic!("expected a join under the filter, got {other:?}"),
            },
            other => panic!("expected a filter under the projection, got {other:?}"),
        },
        other => panic!("expected a projection root, got {other:?}"),
    }
}

#[test]
fn join_projection_filter_order_limit_match_legacy() {
    let plan = assert_matches_legacy(
        "SELECT a.id FROM a JOIN b ON a.id = b.id WHERE b.v > 0 ORDER BY a.id DESC LIMIT 5 OFFSET 1",
    );
    // v1 order: Limit -> Sort -> Project -> Filter -> Join.
    match plan {
        Plan::Limit {
            limit,
            offset,
            input,
        } => {
            assert_eq!(limit, Some(5));
            assert_eq!(offset, 1);
            match *input {
                Plan::Sort { keys, input } => {
                    assert_eq!(keys.len(), 1);
                    assert!(!keys[0].1);
                    match *input {
                        Plan::Project { input, .. } => {
                            assert!(matches!(*input, Plan::Filter { .. }));
                        }
                        other => panic!("expected the projection under sort, got {other:?}"),
                    }
                }
                other => panic!("expected sort under limit, got {other:?}"),
            }
        }
        other => panic!("expected a limit root, got {other:?}"),
    }
}

#[test]
fn comma_cross_and_bare_join_use_true_predicate() {
    for (sql, kind) in [
        ("SELECT * FROM a, b WHERE a.id = b.id", "inner"),
        ("SELECT * FROM a CROSS JOIN b", "inner"),
        ("SELECT * FROM a JOIN b", "inner"),
        ("SELECT * FROM a LEFT JOIN b", "left"),
    ] {
        let (module, _root) = lower(sql);
        let joins = join_ops(&module);
        assert_eq!(joins.len(), 1, "expected one join for `{sql}`");
        let join = joins[0];
        assert_eq!(join.operands.len(), 3);
        assert_eq!(attr_str(join, "kind"), kind);
        let on = defining_op(&module, join.operands[2]);
        assert_eq!(on.name, "std.const", "ON should be std.const for `{sql}`");
        assert_eq!(attr_str(on, "kind"), "bool");
        assert_eq!(attr_str(on, "value"), "true");
    }
}

#[test]
fn comma_join_filter_sits_above_the_join() {
    // The v1 plan ignores the second FROM item, so only the SSA order is
    // asserted: WHERE filters the joined relation, it is not pushed below it.
    let (module, _root) = lower("SELECT * FROM a, b WHERE a.id = b.id");
    let filter = module
        .ops
        .iter()
        .find(|op| op.name == "std.filter")
        .expect("WHERE should lower to std.filter");
    let input = defining_op(&module, filter.operands[0]);
    assert_eq!(input.name, "std.join");
}

#[test]
fn mixed_comma_then_left_join_shape_is_available() {
    // The v1 plan drops everything after the first comma-separated item, so
    // there is no differential baseline; only the SSA shape is asserted.
    let (module, _root) = lower("SELECT * FROM a, b LEFT JOIN c ON b.id = c.id");
    let joins = join_ops(&module);
    assert_eq!(joins.len(), 2);
    assert_eq!(attr_str(joins[0], "kind"), "inner");
    assert_eq!(attr_str(joins[1], "kind"), "left");
}

#[test]
fn distinct_matches_legacy_and_all_is_plain() {
    let plan = assert_matches_legacy("SELECT DISTINCT a FROM t");
    assert!(matches!(plan, Plan::Distinct { .. }));
    let plan = assert_matches_legacy("SELECT DISTINCT a FROM t ORDER BY a LIMIT 2");
    match plan {
        Plan::Limit { input, .. } => {
            assert!(matches!(*input, Plan::Sort { .. }));
        }
        other => panic!("expected limit root, got {other:?}"),
    }
    assert_matches_legacy("SELECT DISTINCT a.id FROM a JOIN b ON a.id = b.id");

    // v1 `build_plan` treats `ALL` as DISTINCT (`distinct.is_some()`); v2
    // deliberately models `ALL` as no quantifier, so only the SSA is checked.
    let (module, root) = lower("SELECT ALL a FROM t");
    let plan = ssa_to_plan(&module, root).expect("ALL query should decode");
    assert!(matches!(plan, Plan::Project { .. }));
}

#[test]
fn count_star_global_aggregate_matches_legacy() {
    let plan = assert_matches_legacy("SELECT count(*) FROM t");
    match plan {
        Plan::Project {
            exprs, names, input, ..
        } => {
            assert_eq!(names, vec!["count(*)".to_string()]);
            assert_eq!(exprs.len(), 1);
            match *input {
                Plan::Aggregate { keys, aggs, input } => {
                    assert!(keys.is_empty(), "global aggregate has no keys");
                    assert!(matches!(*input, Plan::Scan { .. }));
                    assert_eq!(aggs.len(), 1);
                    let agg = &aggs[0];
                    assert_eq!(agg.func, "count");
                    assert_eq!(agg.arg, None, "COUNT(*) has no argument expression");
                    assert!(agg.is_star);
                    assert!(!agg.distinct);
                    assert_eq!(agg.display, "count(*)");
                }
                other => panic!("expected an aggregate under the projection, got {other:?}"),
            }
        }
        other => panic!("expected a projection root, got {other:?}"),
    }

    // P1c-3 typed layout: the aggregate has only the input operand; no
    // expression text is stored in attributes.
    let (module, _root) = lower("SELECT count(*) FROM t");
    let aggregate = aggregate_op(&module);
    assert_eq!(aggregate.operands.len(), 1);
    assert_eq!(attr_str(aggregate, "expr_layout"), "ssa");
    assert_eq!(attr_int(aggregate, "keys_len"), 0);
    assert_eq!(attr_int(aggregate, "aggs_len"), 1);
    assert_eq!(attr_str(aggregate, "aggs.0.func"), "count");
    assert!(attr_bool(aggregate, "aggs.0.is_star"));
    assert!(!aggregate.attrs.contains_key("aggs.0.arg"));
    assert!(module.ops.iter().all(|op| op.name != "std.expr"));
}

#[test]
fn count_star_with_group_by_matches_legacy() {
    let plan = assert_matches_legacy("SELECT a, count(*) FROM t GROUP BY a");
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Aggregate { keys, aggs, input } => {
                assert_eq!(keys.len(), 1);
                assert_eq!(keys[0].to_string(), "a");
                assert!(matches!(*input, Plan::Scan { .. }));
                assert_eq!(aggs.len(), 1);
                assert_eq!(aggs[0].func, "count");
                assert!(aggs[0].is_star);
                assert_eq!(aggs[0].arg, None);
            }
            other => panic!("expected aggregate under project, got {other:?}"),
        },
        other => panic!("expected projection root, got {other:?}"),
    }
    assert_matches_legacy("SELECT a, count(*) FROM t GROUP BY 1");
    assert_matches_legacy("SELECT c.region, count(*) FROM orders o JOIN customers c ON o.cid = c.id GROUP BY c.region");
}

#[test]
fn sum_avg_min_max_aggregates_match_legacy() {
    let plan = assert_matches_legacy("SELECT sum(x), avg(y), min(z), max(w) FROM t");
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Aggregate { aggs, .. } => {
                let funcs: Vec<&str> = aggs.iter().map(|agg| agg.func.as_str()).collect();
                assert_eq!(funcs, vec!["sum", "avg", "min", "max"]);
                for agg in &aggs {
                    assert!(!agg.is_star);
                    assert!(!agg.distinct);
                    assert!(agg.arg.is_some());
                }
            }
            other => panic!("expected aggregate under project, got {other:?}"),
        },
        other => panic!("expected projection root, got {other:?}"),
    }
    assert_matches_legacy("SELECT abs(count(x)) FROM t");
    assert_matches_legacy("SELECT sum(x + 1) FROM t");
    assert_matches_legacy("SELECT sum(*) FROM t");
}

#[test]
fn distinct_aggregate_arguments_match_legacy() {
    let plan = assert_matches_legacy("SELECT count(DISTINCT x) FROM t");
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Aggregate { aggs, .. } => {
                assert_eq!(aggs.len(), 1);
                assert_eq!(aggs[0].func, "count");
                assert!(aggs[0].distinct);
                assert!(!aggs[0].is_star);
                assert_eq!(
                    aggs[0].arg.as_ref().map(|arg| arg.to_string()),
                    Some("x".to_string())
                );
                assert_eq!(aggs[0].display, "count(DISTINCT x)");
            }
            other => panic!("expected aggregate under project, got {other:?}"),
        },
        other => panic!("expected projection root, got {other:?}"),
    }
    assert_matches_legacy("SELECT sum(DISTINCT x) FROM t");
}

#[test]
fn having_lowers_to_filter_above_aggregate() {
    // HAVING aggregate calls are collected after the projection calls, and the
    // predicate sits above the aggregate.
    let plan = assert_matches_legacy("SELECT count(x) FROM t HAVING sum(y) > 1");
    match plan {
        Plan::Project { input, .. } => match *input {
            Plan::Filter { pred, input } => {
                assert_eq!(pred.to_string(), "sum(y) > 1");
                match *input {
                    Plan::Aggregate { keys, aggs, .. } => {
                        assert!(keys.is_empty());
                        let funcs: Vec<&str> = aggs.iter().map(|agg| agg.func.as_str()).collect();
                        assert_eq!(funcs, vec!["count", "sum"]);
                    }
                    other => panic!("expected aggregate under HAVING filter, got {other:?}"),
                }
            }
            other => panic!("expected HAVING filter under project, got {other:?}"),
        },
        other => panic!("expected projection root, got {other:?}"),
    }
    assert_matches_legacy("SELECT count(*) FROM t HAVING count(*) > 1");
    assert_matches_legacy("SELECT sum(x) AS s FROM t HAVING s > 1");
}

#[test]
fn aggregate_join_where_order_limit_matches_legacy() {
    let plan = assert_matches_legacy(
        "SELECT c.region, count(*), sum(o.total) FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE o.total >= 50 GROUP BY c.region HAVING sum(o.total) > 10 ORDER BY c.region",
    );
    // v1 order: Sort -> Project -> Filter(HAVING) -> Aggregate -> Filter(WHERE) -> Join.
    match plan {
        Plan::Sort { input, .. } => match *input {
            Plan::Project { input, .. } => match *input {
                Plan::Filter { input, .. } => match *input {
                    Plan::Aggregate { keys, aggs, input } => {
                        assert_eq!(keys.len(), 1);
                        assert_eq!(aggs.len(), 2);
                        assert!(matches!(*input, Plan::Filter { .. }));
                    }
                    other => panic!("expected aggregate under HAVING, got {other:?}"),
                },
                other => panic!("expected HAVING filter under project, got {other:?}"),
            },
            other => panic!("expected projection under sort, got {other:?}"),
        },
        other => panic!("expected sort root, got {other:?}"),
    }
    assert_matches_legacy(
        "SELECT count(x) FROM t GROUP BY a HAVING sum(y) > 1 ORDER BY count(x) LIMIT 2",
    );
}

#[test]
fn group_by_alias_matches_legacy() {
    // `build_plan` resolves a bare GROUP BY identifier to the projection
    // expression when it matches an alias (case-insensitive).
    for sql in [
        "SELECT a AS k, count(*) FROM t GROUP BY k",
        "SELECT a AS k, count(*) FROM t GROUP BY K",
    ] {
        let plan = assert_matches_legacy(sql);
        match plan {
            Plan::Project { input, .. } => match *input {
                Plan::Aggregate { keys, .. } => {
                    assert_eq!(keys.len(), 1);
                    assert_eq!(keys[0].to_string(), "a");
                }
                other => panic!("expected aggregate for `{sql}`, got {other:?}"),
            },
            other => panic!("expected projection for `{sql}`, got {other:?}"),
        }
    }
}

#[test]
fn aggregate_unsupported_constructs_fail_loudly() {
    assert_unsupported(
        "SELECT group_concat(x) FROM t",
        "aggregate function `group_concat`",
    );
    assert_unsupported("SELECT total(x) FROM t", "aggregate function `total`");
    assert_unsupported(
        "SELECT string_agg(x) FROM t",
        "aggregate function `string_agg`",
    );
    assert_unsupported(
        "SELECT sum(x) FILTER (WHERE y > 0) FROM t",
        "aggregate FILTER",
    );
    assert_unsupported("SELECT count(*) FILTER (WHERE y) FROM t", "aggregate FILTER");
    assert_unsupported("SELECT sum(x) OVER () FROM t", "window function");
    assert_unsupported(
        "SELECT sum(x) OVER (PARTITION BY a) FROM t",
        "window function",
    );
    assert_unsupported(
        "SELECT count((SELECT 1)) FROM t",
        "expression operator TK_SELECT",
    );
    assert_unsupported(
        "SELECT sum(x ORDER BY y) FROM t",
        "aggregate ORDER BY / WITHIN GROUP",
    );
}

#[test]
fn unsupported_constructs_fail_loudly() {
    assert_unsupported(
        "SELECT * FROM a RIGHT JOIN b ON a.id = b.id",
        "RIGHT/FULL OUTER JOIN",
    );
    assert_unsupported(
        "SELECT * FROM a FULL JOIN b ON a.id = b.id",
        "RIGHT/FULL OUTER JOIN",
    );
    assert_unsupported("SELECT * FROM a NATURAL JOIN b", "NATURAL JOIN");
    assert_unsupported("SELECT * FROM a NATURAL LEFT JOIN b", "NATURAL JOIN");
    assert_unsupported("SELECT * FROM a JOIN b USING (id)", "USING");
    assert_unsupported("SELECT a FROM t HAVING a > 1", "HAVING without GROUP BY");
    assert_unsupported("SELECT * FROM t GROUP BY ALL", "GROUP BY ALL");
    assert_unsupported("SELECT * FROM (SELECT 1) AS s", "subquery in FROM");
    assert_unsupported("SELECT * FROM json_each('x')", "table-valued function");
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
