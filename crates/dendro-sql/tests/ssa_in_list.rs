//! P2b differential tests: legacy `rewrite_in_list(&mut Plan)` versus
//! `Plan -> SSA -> InListRewritePass -> Plan`.
//!
//! Every stage must reproduce the legacy plan structure exactly, including the
//! boundaries where v1 deliberately keeps the `IN` list (negation, strings,
//! negative literals, parentheses, non-consecutive runs) and the positions the
//! legacy walk covers.  The pass manager must leave the module verifier-clean.

use dendro_ir::{PassManager, verify};
use dendro_sql::agg::AggCall;
use dendro_sql::optimize::rewrite_in_list;
use dendro_sql::plan::Plan;
use dendro_sql::ssa_bridge::{plan_to_ssa, ssa_to_plan};
use dendro_sql::ssa_passes::InListRewritePass;

fn e(text: &str) -> sqlparser::ast::Expr {
    dendro_sql::plan::parse_expr_text_pub(text)
        .unwrap_or_else(|| panic!("test expression should parse: {text}"))
}

fn scan(table: &str) -> Plan {
    Plan::Scan {
        table: table.to_string(),
        alias: None,
        version: None,
    }
}

fn filtered(pred: &str) -> Plan {
    Plan::Filter {
        pred: e(pred),
        input: Box::new(Plan::Scan {
            table: "users".into(),
            alias: Some("u".into()),
            version: None,
        }),
    }
}

fn run_legacy(plan: &Plan) -> Plan {
    let mut legacy = plan.clone();
    rewrite_in_list(&mut legacy);
    legacy
}

fn run_ssa_on(plan: &Plan) -> Plan {
    let (mut module, root) =
        plan_to_ssa(plan).unwrap_or_else(|err| panic!("plan_to_ssa failed for {plan:?}: {err}"));
    let mut manager = PassManager::new();
    manager.add(InListRewritePass::new());
    assert_eq!(manager.len(), 1);
    manager
        .run(&mut module)
        .unwrap_or_else(|err| panic!("SSA IN-list pass failed for {plan:?}: {err}"));
    verify(&module).expect("pass manager must leave the module verifier-clean");
    ssa_to_plan(&module, root)
        .unwrap_or_else(|err| panic!("ssa_to_plan failed for {plan:?}: {err}"))
}

fn assert_matches_legacy(plan: &Plan) {
    let legacy = run_legacy(plan);
    let ssa = run_ssa_on(plan);
    assert_eq!(
        ssa, legacy,
        "SSA IN-list result differs from legacy rewrite for {plan:?}"
    );
}

#[test]
fn single_value_in_becomes_equality() {
    let plan = filtered("u.id IN (7)");
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Filter { pred, .. } = rewritten else {
        panic!("expected a filter")
    };
    assert_eq!(pred.to_string(), "u.id = 7");
}

#[test]
fn consecutive_run_becomes_range_and_sorts_input() {
    // Legacy sorts the constants before taking lo/hi, so `3, 1, 2` still
    // becomes `>= 1 AND <= 3`.
    let plan = filtered("u.id IN (3, 1, 2)");
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Filter { pred, .. } = rewritten else {
        panic!("expected a filter")
    };
    assert_eq!(pred.to_string(), "u.id >= 1 AND u.id <= 3");
}

#[test]
fn non_consecutive_run_is_kept() {
    let plan = filtered("u.id IN (1, 3, 5)");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn duplicate_values_are_not_consecutive() {
    // Sorted `1, 1, 2` fails the strict `w[1] == w[0] + 1` check in v1.
    let plan = filtered("u.id IN (1, 1, 2)");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn string_list_is_kept() {
    let plan = filtered("u.name IN ('a', 'b')");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn mixed_numeric_and_string_list_is_kept() {
    let plan = filtered("u.id IN (1, 'a')");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn non_integer_number_is_kept() {
    let plan = filtered("u.id IN (1, 2.5)");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn negative_literals_are_kept() {
    // `-1` lowers to `std.unary`, not a `std.literal`, exactly like the legacy
    // `Value::Number` filter; the whole list stays.
    let plan = filtered("u.id IN (-1, 0, 1)");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn parenthesized_items_are_kept() {
    // `(1)` lowers to `std.nested(std.literal)`, so the item is not a plain
    // numeric literal.
    let plan = filtered("u.id IN ((1), (2))");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn negated_in_list_is_kept() {
    let plan = filtered("u.id NOT IN (1, 2, 3)");
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn parenthesized_target_is_kept_in_the_replacement() {
    let plan = filtered("(u.id) IN (1)");
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Filter { pred, .. } = rewritten else {
        panic!("expected a filter")
    };
    // The legacy arm clones the target expression, so the parentheses survive:
    // `(u.id) = 1`.
    assert_eq!(pred.to_string(), "(u.id) = 1");
}

#[test]
fn parenthesized_in_list_is_rewritten_inside_the_nested_node() {
    let plan = filtered("(u.id IN (1, 2, 3))");
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Filter { pred, .. } = rewritten else {
        panic!("expected a filter")
    };
    assert_eq!(pred.to_string(), "(u.id >= 1 AND u.id <= 3)");
}

#[test]
fn multiple_conjuncts_and_or_are_traversed() {
    assert_matches_legacy(&filtered(
        "u.age >= 18 AND (u.id IN (1, 2, 3)) AND u.name = 'a'",
    ));
    assert_matches_legacy(&filtered("u.id IN (1) OR u.age > 90"));
    assert_matches_legacy(&filtered(
        "(u.id IN (3, 4)) AND (u.age IN (10, 11, 12) OR u.name = 'z')",
    ));
}

#[test]
fn project_expressions_are_rewritten() {
    let plan = Plan::Project {
        exprs: vec![e("u.id IN (1)"), e("u.name"), e("u.age IN (5, 6)")],
        names: vec!["a".into(), "b".into(), "c".into()],
        wildcard: false,
        prefixes: vec![],
        input: Box::new(scan("users")),
    };
    assert_matches_legacy(&plan);
}

#[test]
fn join_on_is_rewritten() {
    let plan = Plan::Join {
        kind: "inner",
        on: e("l.id = r.id AND l.kind IN (1, 2, 3)"),
        left: Box::new(Plan::Scan {
            table: "l".into(),
            alias: None,
            version: None,
        }),
        right: Box::new(Plan::Scan {
            table: "r".into(),
            alias: None,
            version: None,
        }),
    };
    assert_matches_legacy(&plan);
}

#[test]
fn semi_join_key_is_rewritten() {
    let plan = Plan::SemiJoin {
        key: e("u.role IN (1, 2)"),
        negated: false,
        sub: Box::new(scan("roles")),
        input: Box::new(scan("users")),
    };
    assert_matches_legacy(&plan);
}

#[test]
fn aggregate_keys_are_rewritten_but_arguments_are_not() {
    let plan = Plan::Aggregate {
        keys: vec![e("u.id IN (1, 2, 3)")],
        aggs: vec![AggCall {
            func: "count".into(),
            // Legacy `rewrite_in_list_walk` only rewrites `keys`, so the
            // aggregate argument must stay untouched in both paths.
            arg: Some(e("u.score IN (7)")),
            distinct: false,
            is_star: false,
            display: "count(u.score IN (7))".into(),
        }],
        input: Box::new(scan("users")),
    };
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Aggregate { keys, aggs, .. } = rewritten else {
        panic!("expected an aggregate")
    };
    assert_eq!(keys[0].to_string(), "u.id >= 1 AND u.id <= 3");
    assert_eq!(aggs[0].arg.as_ref().unwrap().to_string(), "u.score IN (7)");
}

#[test]
fn sort_keys_are_rewritten() {
    let plan = Plan::Sort {
        keys: vec![(e("u.id IN (3, 2, 1)"), true), (e("u.name"), false)],
        input: Box::new(scan("users")),
    };
    assert_matches_legacy(&plan);
}

#[test]
fn tree_with_filters_projects_and_sort() {
    let plan = Plan::Sort {
        keys: vec![(e("u.id IN (1)"), true)],
        input: Box::new(Plan::Project {
            exprs: vec![e("u.id"), e("u.age IN (18, 19, 20)")],
            names: vec!["id".into(), "age".into()],
            wildcard: false,
            prefixes: vec![],
            input: Box::new(filtered("u.id IN (3, 1, 2) AND u.name = 'a'")),
        }),
    };
    assert_matches_legacy(&plan);
}

#[test]
fn shared_in_value_is_rewritten_once_for_all_uses() {
    let in_expr = e("u.id IN (1, 2, 3)");
    let plan = Plan::Project {
        exprs: vec![in_expr.clone(), in_expr],
        names: vec!["a".into(), "b".into()],
        wildcard: false,
        prefixes: vec![],
        input: Box::new(scan("users")),
    };
    let legacy = run_legacy(&plan);

    let (mut module, root) = plan_to_ssa(&plan).expect("plan_to_ssa");
    // plan_to_ssa builds distinct ops per occurrence; make both projection
    // slots share one `std.in_list` value to exercise the DAG case.
    let project = module
        .ops
        .iter()
        .position(|op| op.name == "std.project")
        .expect("project op");
    let shared = module.ops[project].operands[1];
    assert_ne!(module.ops[project].operands[2], shared);
    module.ops[project].operands[2] = shared;
    let op_count_before = module.ops.len();

    let mut manager = PassManager::new();
    manager.add(InListRewritePass::new());
    manager.run(&mut module).expect("IN-list pass");
    verify(&module).expect("verifier");

    // A range rewrite builds exactly two literals, two comparisons and one
    // AND; the shared value must not be rewritten a second time.
    assert_eq!(module.ops.len(), op_count_before + 5);
    assert_eq!(
        module.ops[project].operands[1], module.ops[project].operands[2],
        "all uses of a shared IN value must be redirected together"
    );
    assert_ne!(module.ops[project].operands[1], shared);

    let rewritten = ssa_to_plan(&module, root).expect("ssa_to_plan");
    assert_eq!(rewritten, legacy);
    let Plan::Project { exprs, .. } = rewritten else {
        panic!("expected a project")
    };
    assert_eq!(exprs[0].to_string(), "u.id >= 1 AND u.id <= 3");
    assert_eq!(exprs[0], exprs[1]);
}

#[test]
fn pass_reports_a_stable_name() {
    use dendro_ir::Pass;
    assert_eq!(InListRewritePass::new().name(), "std.in-list");
}
