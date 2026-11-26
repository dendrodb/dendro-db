//! P2a differential tests: legacy `rewrite_filter_order(&mut Plan)` versus
//! `Plan -> SSA -> FilterOrderPass -> Plan`.
//!
//! The SSA path must reproduce the legacy plan structure exactly, and the pass
//! manager must leave the module verifier-clean.

use dendro_ir::{verify, PassManager};
use dendro_sql::optimize::rewrite_filter_order;
use dendro_sql::plan::Plan;
use dendro_sql::ssa_bridge::{plan_to_ssa, ssa_to_plan};
use dendro_sql::ssa_passes::FilterOrderPass;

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
    rewrite_filter_order(&mut legacy);
    legacy
}

fn run_ssa(plan: &Plan) -> Plan {
    let (mut module, root) =
        plan_to_ssa(plan).unwrap_or_else(|err| panic!("plan_to_ssa failed for {plan:?}: {err}"));
    let mut manager = PassManager::new();
    manager.add(FilterOrderPass::new());
    manager
        .run(&mut module)
        .unwrap_or_else(|err| panic!("SSA filter-order pass failed for {plan:?}: {err}"));
    verify(&module).expect("pass manager must leave the module verifier-clean");
    ssa_to_plan(&module, root)
        .unwrap_or_else(|err| panic!("ssa_to_plan failed for {plan:?}: {err}"))
}

fn assert_matches_legacy(plan: &Plan) {
    let legacy = run_legacy(plan);
    let ssa = run_ssa(plan);
    assert_eq!(
        ssa, legacy,
        "SSA filter-order result differs from legacy rewrite for {plan:?}"
    );
}

#[test]
fn differential_rank_zero_to_three() {
    // Already in rank order: Eq(0), range(1), IsNull(2), other(3).
    assert_matches_legacy(&filtered(
        "u.id = 7 AND u.age >= 18 AND u.name IS NOT NULL AND u.name LIKE 'a%'",
    ));
}

#[test]
fn differential_shuffled_ranks_with_stable_duplicates() {
    // Original ranks: 3, 2, 1, 0, 1, 3.  The two rank-1 and two rank-3
    // conjuncts must keep their relative order.
    assert_matches_legacy(&filtered(
        "u.name LIKE 'a%' AND u.name IS NOT NULL AND u.age >= 18 AND u.id = 7 \
         AND u.age <= 90 AND lower(u.name) LIKE 'b%'",
    ));
}

#[test]
fn differential_parenthesized_conjunction_is_flattened() {
    // `split_conjuncts` looks through parentheses; the SSA pass must see through
    // `std.nested` and rebuild the same left-associative chain.
    assert_matches_legacy(&filtered(
        "(u.id = 7 AND u.age >= 18) AND u.name IS NOT NULL AND u.name LIKE 'a%'",
    ));
}

#[test]
fn differential_right_nested_conjunction() {
    assert_matches_legacy(&filtered(
        "u.id = 7 AND (u.age >= 18 AND (u.name IS NOT NULL AND u.name LIKE 'a%'))",
    ));
}

#[test]
fn single_parenthesized_conjunct_is_untouched() {
    // Legacy `reorder_conjuncts` returns early when there is one conjunct, so
    // the parentheses stay.  The SSA pass must not silently unwrap them.
    let plan = filtered("(u.id = 7)");
    let legacy = run_legacy(&plan);
    assert_eq!(legacy, plan);
    assert_eq!(run_ssa(&plan), legacy);
}

#[test]
fn differential_filters_inside_a_plan_tree() {
    let plan = Plan::Project {
        exprs: vec![e("u.id")],
        names: vec!["id".into()],
        wildcard: false,
        prefixes: vec![],
        input: Box::new(Plan::Filter {
            pred: e("u.name LIKE 'a%' AND u.id = 7"),
            input: Box::new(Plan::Filter {
                pred: e("u.age <= 90 AND u.age >= 18"),
                input: Box::new(scan("users")),
            }),
        }),
    };
    assert_matches_legacy(&plan);
}
