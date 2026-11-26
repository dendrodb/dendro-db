//! P2c differential tests: legacy `rewrite_eq_copy(&mut Plan)` versus
//! `Plan -> SSA -> EqCopyPass -> Plan`.
//!
//! The SSA pass must reproduce the legacy plan structure exactly for every
//! supported shape (l→r, r→l, both directions, reversed constants, `=`), and
//! must keep the legacy defensive no-ops (non-inner joins, non-equality `on`,
//! bare identifiers, non-leaf filters, non-i64 literals).  The pass manager has
//! to leave the module verifier-clean.
//!
//! One deliberate boundary is tested separately: the legacy chain walks a
//! `Plan` **tree**, so a filter can never be shared by two joins.  In the SSA
//! DAG the same filter value can be referenced twice; the pass then folds the
//! identical comparison into that filter only once instead of AND-ing it twice.

use dendro_ir::{verify, FuncId, PassManager, Type};
use dendro_sql::optimize::rewrite_eq_copy;
use dendro_sql::plan::Plan;
use dendro_sql::ssa_bridge::{plan_to_ssa, ssa_to_plan};
use dendro_sql::ssa_passes::EqCopyPass;

fn e(text: &str) -> sqlparser::ast::Expr {
    dendro_sql::plan::parse_expr_text_pub(text)
        .unwrap_or_else(|| panic!("test expression should parse: {text}"))
}

fn scan(table: &str, alias: &str) -> Plan {
    Plan::Scan {
        table: table.to_string(),
        alias: Some(alias.to_string()),
        version: None,
    }
}

fn filtered(pred: &str, input: Plan) -> Plan {
    Plan::Filter {
        pred: e(pred),
        input: Box::new(input),
    }
}

fn join(kind: &'static str, on: &str, left: Plan, right: Plan) -> Plan {
    Plan::Join {
        kind,
        on: e(on),
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn filter_pred(plan: &Plan) -> String {
    match plan {
        Plan::Filter { pred, .. } => pred.to_string(),
        other => panic!("expected a filter, got {other:?}"),
    }
}

fn run_legacy(plan: &Plan) -> Plan {
    let mut legacy = plan.clone();
    rewrite_eq_copy(&mut legacy);
    legacy
}

fn run_ssa_on(plan: &Plan) -> Plan {
    let (mut module, root) =
        plan_to_ssa(plan).unwrap_or_else(|err| panic!("plan_to_ssa failed for {plan:?}: {err}"));
    let mut manager = PassManager::new();
    manager.add(EqCopyPass::new());
    assert_eq!(manager.len(), 1);
    manager
        .run(&mut module)
        .unwrap_or_else(|err| panic!("SSA eq-copy pass failed for {plan:?}: {err}"));
    verify(&module).expect("pass manager must leave the module verifier-clean");
    ssa_to_plan(&module, root)
        .unwrap_or_else(|err| panic!("ssa_to_plan failed for {plan:?}: {err}"))
}

fn assert_matches_legacy(plan: &Plan) {
    let legacy = run_legacy(plan);
    let ssa = run_ssa_on(plan);
    assert_eq!(
        ssa, legacy,
        "SSA eq-copy result differs from legacy rewrite for {plan:?}"
    );
}

#[test]
fn left_filter_copies_to_bare_scan() {
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("l.id >= 5", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Join { right, .. } = rewritten else {
        panic!("expected a join")
    };
    // The target column is the last segment of the other side's key, and a
    // bare scan target is wrapped in a new filter.
    assert_eq!(filter_pred(&right), "id >= 5");
    let Plan::Filter { input, .. } = right.as_ref() else {
        panic!("expected the right side to be wrapped in a filter")
    };
    assert!(matches!(input.as_ref(), Plan::Scan { .. }));
}

#[test]
fn right_filter_copies_to_bare_scan() {
    let plan = join(
        "inner",
        "l.id = r.id",
        scan("l", "l"),
        filtered("r.id <= 9", scan("r", "r")),
    );
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Join { left, .. } = rewritten else {
        panic!("expected a join")
    };
    assert_eq!(filter_pred(&left), "id <= 9");
}

#[test]
fn both_leaf_filters_copy_in_both_directions() {
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("l.id >= 5", scan("l", "l")),
        filtered("r.id <= 9", scan("r", "r")),
    );
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Join { left, right, .. } = rewritten else {
        panic!("expected a join")
    };
    // Existing predicates are ANDed on the left, exactly like `inject_copy`.
    assert_eq!(filter_pred(&left), "l.id >= 5 AND id <= 9");
    assert_eq!(filter_pred(&right), "r.id <= 9 AND id >= 5");
}

#[test]
fn reversed_constant_comparisons_flip_the_operator() {
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("5 <= l.id", scan("l", "l")),
        filtered("9 >= r.id", scan("r", "r")),
    );
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Join { left, right, .. } = rewritten else {
        panic!("expected a join")
    };
    // `5 <= l.id` is `l.id >= 5`; `9 >= r.id` is `r.id <= 9`.
    assert_eq!(filter_pred(&left), "5 <= l.id AND id <= 9");
    assert_eq!(filter_pred(&right), "9 >= r.id AND id >= 5");
}

#[test]
fn equality_predicates_are_copied() {
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("l.id = 7", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Join { right, .. } = rewritten else {
        panic!("expected a join")
    };
    assert_eq!(filter_pred(&right), "id = 7");
}

#[test]
fn multiple_keys_and_predicates_accumulate_on_one_wrapped_filter() {
    let plan = join(
        "inner",
        "l.a = r.a AND l.b = r.b",
        filtered("l.a >= 1 AND l.b <= 2", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Join { right, .. } = rewritten else {
        panic!("expected a join")
    };
    // The first copy wraps the scan, the second ANDs onto that new filter.
    assert_eq!(filter_pred(&right), "a >= 1 AND b <= 2");
}

#[test]
fn non_inner_join_is_untouched() {
    let plan = join(
        "left",
        "l.id = r.id",
        filtered("l.id >= 5", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn non_equality_on_produces_no_copy() {
    for on in [
        "l.id > r.id",
        "l.id = r.id OR l.k = r.k",
        "(l.id = r.id)",
        "l.id <> r.id",
    ] {
        let plan = join(
            "inner",
            on,
            filtered("l.id >= 5", scan("l", "l")),
            scan("r", "r"),
        );
        assert_matches_legacy(&plan);
        assert_eq!(run_ssa_on(&plan), plan, "on = {on}");
    }
}

#[test]
fn bare_identifier_keys_produce_no_copy() {
    let plan = join(
        "inner",
        "l.id = id",
        filtered("l.id >= 5", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn bare_scan_sources_have_no_predicates() {
    let plan = join(
        "inner",
        "l.id = r.id",
        scan("l", "l"),
        filtered("r.x = 1", scan("r", "r")),
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn filter_over_non_scan_is_not_a_source() {
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("l.id >= 5", filtered("l.x = 1", scan("l", "l"))),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn non_leaf_target_is_not_injected() {
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("l.id >= 5", scan("l", "l")),
        Plan::Project {
            exprs: vec![e("r.x")],
            names: vec!["x".into()],
            wildcard: false,
            prefixes: vec![],
            input: Box::new(scan("r", "r")),
        },
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn non_i64_literals_are_not_copied() {
    for pred in [
        "l.id >= 5.5",
        "l.id >= 99999999999999999999",
        "l.id >= 'x'",
        "l.id >= TRUE",
    ] {
        let plan = join(
            "inner",
            "l.id = r.id",
            filtered(pred, scan("l", "l")),
            scan("r", "r"),
        );
        assert_matches_legacy(&plan);
        assert_eq!(run_ssa_on(&plan), plan, "pred = {pred}");
    }
}

#[test]
fn three_part_columns_are_not_copied_and_not_keys() {
    let plan = join(
        "inner",
        "db.l.id = r.id",
        filtered("l.id >= 5", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);

    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("db.l.id >= 5", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);
}

#[test]
fn parenthesized_predicates_are_not_collected() {
    // The legacy collector only descends `AND`, so a `Nested` predicate is
    // opaque even when it contains a copyable comparison.
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("(l.id >= 5)", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
    assert_eq!(run_ssa_on(&plan), plan);

    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("(l.id >= 5) AND l.x = 1", scan("l", "l")),
        scan("r", "r"),
    );
    assert_matches_legacy(&plan);
}

#[test]
fn nested_joins_are_processed_bottom_up() {
    // The inner join copies within its own subtree; the outer join only sees
    // joins (not leaf filters) on both sides, so it adds nothing.
    let inner = join(
        "inner",
        "a.id = b.id",
        filtered("a.id >= 5", scan("a", "a")),
        filtered("b.id <= 9", scan("b", "b")),
    );
    let plan = join(
        "inner",
        "j.id = c.id",
        inner,
        filtered("c.id = 3", scan("c", "c")),
    );
    assert_matches_legacy(&plan);
    let rewritten = run_ssa_on(&plan);
    let Plan::Join { left, right, .. } = rewritten else {
        panic!("expected a join")
    };
    let Plan::Join {
        left: inner_left,
        right: inner_right,
        ..
    } = left.as_ref()
    else {
        panic!("expected the nested join on the left")
    };
    assert_eq!(filter_pred(inner_left), "a.id >= 5 AND id <= 9");
    assert_eq!(filter_pred(inner_right), "b.id <= 9 AND id >= 5");
    assert_eq!(filter_pred(&right), "c.id = 3");
}

#[test]
fn pass_reports_a_stable_name() {
    use dendro_ir::Pass;
    assert_eq!(EqCopyPass::new().name(), "std.eq-copy");
}

#[test]
fn shared_target_filter_does_not_gain_a_duplicate_conjunct() {
    // Build the DAG by hand: two joins share the same left/right filter values.
    // This cannot be expressed by a `Plan` tree, so it has no legacy counterpart;
    // the pass must keep the shared filter verifier-clean and inject `id >= 5`
    // only once.
    let plan = join(
        "inner",
        "l.id = r.id",
        filtered("l.id >= 5", scan("l", "l")),
        filtered("r.x = 1", scan("r", "r")),
    );
    let (mut module, root) = plan_to_ssa(&plan).expect("plan_to_ssa");
    let join_index = module
        .ops
        .iter()
        .position(|op| op.name == "std.join")
        .expect("join op");
    let (operands, attrs) = {
        let join = &module.ops[join_index];
        (join.operands.clone(), join.attrs.clone())
    };
    let entry = module.entry_block(FuncId(0));
    let return_op = module.blocks[entry.0 as usize]
        .terminator
        .expect("return terminator");
    let (second_join, _) = module.add_op(
        entry,
        "std.join",
        operands,
        vec![Type::Other("plan".to_string())],
        attrs,
        Vec::new(),
    );
    // `add_op` appends after the terminator; move the second join in front of
    // the return so dominance (and the terminator rule) still holds.
    let ops = &mut module.blocks[entry.0 as usize].ops;
    ops.retain(|op| *op != second_join);
    let return_pos = ops
        .iter()
        .position(|op| *op == return_op)
        .expect("return op in block");
    ops.insert(return_pos, second_join);

    let mut manager = PassManager::new();
    manager.add(EqCopyPass::new());
    manager.run(&mut module).expect("eq-copy pass");
    verify(&module).expect("verifier");

    let rewritten = ssa_to_plan(&module, root).expect("ssa_to_plan");
    let Plan::Join { left, right, .. } = rewritten else {
        panic!("expected a join")
    };
    assert_eq!(filter_pred(&left), "l.id >= 5");
    assert_eq!(filter_pred(&right), "r.x = 1 AND id >= 5");
}
