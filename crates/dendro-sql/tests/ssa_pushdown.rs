//! P2d differential tests: legacy `rewrite_pushdown(&mut Plan)` versus
//! `Plan -> SSA -> PushdownPass -> Plan`.
//!
//! The SSA pass must reproduce both the rewritten plan structure and the
//! `(factor key, conjuncts)` report of the legacy chain.  It must also keep the
//! legacy decision boundaries: only `Filter{Join}` is considered, factor keys
//! follow `Plan::scan_keys`, cross/bare conjuncts stay residual, and a `LEFT`
//! join keeps its right-side predicate above the join as well as pushing the
//! pre-filter copy.

use dendro_ir::{verify, Attr, OpId, PassManager, ValueDef, ValueId};
use dendro_sql::plan::{build_plan, parse_expr_text_pub, rewrite_pushdown, Plan};
use dendro_sql::ssa_bridge::{plan_to_ssa, ssa_to_plan};
use dendro_sql::ssa_passes::PushdownPass;

use sqlparser::ast::{Expr, Statement};

fn e(text: &str) -> Expr {
    parse_expr_text_pub(text).unwrap_or_else(|| panic!("test expression should parse: {text}"))
}

fn plan_of(sql: &str) -> Plan {
    let stmts = dendro_sql::parse_batch(sql, dendro_sql::SqlDialect::Pg)
        .unwrap_or_else(|err| panic!("parse failed for `{sql}`: {err}"));
    match &stmts[0] {
        Statement::Query(query) => {
            build_plan(query).unwrap_or_else(|err| panic!("plan failed: {err}"))
        }
        other => panic!("expected a query, got {other:?}"),
    }
}

fn scan(table: &str, alias: Option<&str>) -> Plan {
    Plan::Scan {
        table: table.to_string(),
        alias: alias.map(str::to_string),
        version: None,
    }
}

fn filtered(pred: &str, input: Plan) -> Plan {
    Plan::Filter {
        pred: e(pred),
        input: Box::new(input),
    }
}

fn joined(kind: &'static str, on: &str, left: Plan, right: Plan) -> Plan {
    Plan::Join {
        kind,
        on: e(on),
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn project(input: Plan) -> Plan {
    Plan::Project {
        exprs: vec![e("u.id")],
        names: vec!["id".to_string()],
        wildcard: false,
        prefixes: Vec::new(),
        input: Box::new(input),
    }
}

fn strip_project(plan: Plan) -> Plan {
    match plan {
        Plan::Project { input, .. } => *input,
        other => other,
    }
}

fn run_legacy(plan: &Plan) -> (Plan, Vec<(String, Vec<Expr>)>) {
    let mut legacy = plan.clone();
    let report = rewrite_pushdown(&mut legacy);
    (legacy, report)
}

fn run_ssa(plan: &Plan) -> (Plan, Vec<(String, Vec<Expr>)>) {
    let (mut module, root) =
        plan_to_ssa(plan).unwrap_or_else(|err| panic!("plan_to_ssa failed for {plan:?}: {err}"));
    let mut pass = PushdownPass::new();
    let report = pass
        .run_with_report(&mut module)
        .unwrap_or_else(|err| panic!("SSA pushdown pass failed for {plan:?}: {err}"));
    verify(&module).expect("SSA pushdown must leave the module verifier-clean");
    let rewritten = ssa_to_plan(&module, root)
        .unwrap_or_else(|err| panic!("ssa_to_plan failed for {plan:?}: {err}"));
    (rewritten, report)
}

fn assert_matches_legacy(plan: &Plan) {
    let (legacy_plan, legacy_report) = run_legacy(plan);
    let (ssa_plan, ssa_report) = run_ssa(plan);
    assert_eq!(
        ssa_report, legacy_report,
        "SSA pushdown report differs from legacy for {plan:?}"
    );
    assert_eq!(
        ssa_plan, legacy_plan,
        "SSA pushdown plan differs from legacy for {plan:?}"
    );
}

#[test]
fn differential_single_source_conjunct() {
    assert_matches_legacy(&plan_of(
        "SELECT o.id FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE o.total > 60",
    ));
}

#[test]
fn differential_two_sources_and_multiple_conjuncts() {
    let plan = plan_of(
        "SELECT o.id FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE o.total > 60 AND o.id < 100 AND c.region = 'EU' AND lower(c.region) = 'eu'",
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert_eq!(report.len(), 2, "{report:?}");
    assert_eq!(report[0].0, "o");
    assert_eq!(report[0].1.len(), 2);
    assert_eq!(report[1].0, "c");
    assert_eq!(report[1].1.len(), 2);
    let Plan::Join { left, right, .. } = strip_project(rewritten) else {
        panic!("filter should be fully pushed below the join");
    };
    assert!(matches!(left.as_ref(), Plan::Filter { .. }));
    assert!(matches!(right.as_ref(), Plan::Filter { .. }));
}

#[test]
fn differential_cross_table_residual_stays_above_join() {
    let plan = plan_of(
        "SELECT o.id FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE o.total > 60 AND o.cid > c.id",
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert_eq!(report.len(), 1, "{report:?}");
    assert_eq!(report[0].0, "o");
    let Plan::Filter { input, .. } = strip_project(rewritten) else {
        panic!("residual filter must remain above the join");
    };
    assert!(matches!(input.as_ref(), Plan::Join { .. }));
}

#[test]
fn differential_left_join_right_conjunct_keeps_residual() {
    let plan = plan_of(
        "SELECT o.id FROM orders o LEFT JOIN customers c ON o.cid = c.id \
         WHERE c.region = 'EU' AND o.total > 10",
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert_eq!(report.len(), 2, "{report:?}");
    // Both the pushed copy and the residual must reference the right factor.
    let Plan::Filter { pred, input } = strip_project(rewritten) else {
        panic!("LEFT right-side conjunct must leave a residual filter");
    };
    assert_eq!(pred.to_string(), "c.region = 'EU'");
    assert!(matches!(input.as_ref(), Plan::Join { .. }));
}

#[test]
fn differential_table_names_when_alias_is_absent() {
    let plan = plan_of(
        "SELECT orders.id FROM orders JOIN customers ON orders.cid = customers.id \
         WHERE orders.total > 60 AND customers.region = 'EU'",
    );
    assert_matches_legacy(&plan);
    let (_, report) = run_ssa(&plan);
    assert_eq!(report.len(), 2, "{report:?}");
    assert_eq!(report[0].0, "orders");
    assert_eq!(report[1].0, "customers");
}

#[test]
fn differential_uppercase_alias_does_not_match_lowercased_columns() {
    // `scan_keys` keeps the alias verbatim while expression paths are
    // lowercased, so neither side targets a factor and nothing is pushed.
    let plan = plan_of(
        "SELECT O.id FROM orders O JOIN customers C ON O.cid = C.id \
         WHERE O.total > 60 AND C.region = 'EU'",
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert!(report.is_empty(), "{report:?}");
    assert_eq!(rewritten, plan);
}

#[test]
fn differential_left_join_left_only_conjunct() {
    let plan = plan_of(
        "SELECT o.id FROM orders o LEFT JOIN customers c ON o.cid = c.id \
         WHERE o.total > 10",
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert_eq!(report.len(), 1, "{report:?}");
    assert!(matches!(strip_project(rewritten), Plan::Join { .. }));
}

#[test]
fn differential_parenthesized_conjunct_is_flattened() {
    let plan = plan_of(
        "SELECT o.id FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE (o.total > 60) AND ((c.region = 'EU'))",
    );
    assert_matches_legacy(&plan);
    let (_, report) = run_ssa(&plan);
    assert_eq!(report[0].1[0].to_string(), "o.total > 60");
    assert_eq!(report[1].1[0].to_string(), "c.region = 'EU'");
}

#[test]
fn differential_bare_column_and_constant_are_not_pushed() {
    assert_matches_legacy(&plan_of(
        "SELECT o.id FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE total > 60 AND 1 = 1",
    ));
}

#[test]
fn differential_or_disjunct_is_not_pushed() {
    assert_matches_legacy(&plan_of(
        "SELECT o.id FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE o.total > 60 OR c.region = 'EU'",
    ));
}

#[test]
fn differential_nested_filter_fully_pushed_exposes_outer_filter() {
    // The inner filter disappears, so the outer filter becomes a direct
    // `Filter{Join}` and the legacy post-order walk pushes it too.
    let plan = filtered(
        "l.v > 10",
        filtered(
            "l.v > 5",
            joined(
                "inner",
                "l.id = r.id",
                scan("l", Some("l")),
                scan("r", Some("r")),
            ),
        ),
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert_eq!(report.len(), 2, "both filters push onto `l`: {report:?}");
    let Plan::Join { left, .. } = rewritten else {
        panic!("both filters should be fully pushed: {rewritten:?}");
    };
    let Plan::Filter { pred, input } = left.as_ref() else {
        panic!("expected a pushed filter on the left scan: {left:?}");
    };
    assert_eq!(pred.to_string(), "l.v > 5");
    assert!(matches!(input.as_ref(), Plan::Filter { .. }));
}

#[test]
fn differential_inner_residual_blocks_outer_filter() {
    let plan = filtered(
        "r.w > 0",
        filtered(
            "l.v > 5 AND l.id > r.id",
            joined(
                "inner",
                "l.id = r.id",
                scan("l", Some("l")),
                scan("r", Some("r")),
            ),
        ),
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert_eq!(
        report.len(),
        1,
        "only the inner pushable conjunct: {report:?}"
    );
    assert!(
        matches!(rewritten, Plan::Filter { .. }),
        "outer filter has a Filter input, so it must not push: {rewritten:?}"
    );
}

#[test]
fn filter_over_non_join_is_untouched() {
    let plan = filtered("u.id = 1", project(scan("users", Some("u"))));
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert!(report.is_empty());
    assert_eq!(rewritten, plan);
}

#[test]
fn single_factor_join_has_no_pushdown_target() {
    // Two scans with the same key collapse to one factor key, exactly like
    // `Plan::scan_keys`; the legacy chain therefore leaves the filter alone.
    let plan = filtered(
        "x.v > 0",
        joined(
            "inner",
            "x.id = x.id",
            scan("x", Some("x")),
            scan("x", Some("x")),
        ),
    );
    assert_matches_legacy(&plan);
    let (rewritten, report) = run_ssa(&plan);
    assert!(report.is_empty());
    assert_eq!(rewritten, plan);
}

#[test]
fn pass_manager_runs_pushdown_and_verifies() {
    let plan = plan_of(
        "SELECT o.id FROM orders o JOIN customers c ON o.cid = c.id \
         WHERE o.total > 60 AND c.region = 'EU'",
    );
    let (mut module, root) = plan_to_ssa(&plan).expect("plan_to_ssa");
    let mut manager = PassManager::new();
    manager.add(PushdownPass::new());
    assert_eq!(manager.len(), 1);
    manager.run(&mut module).expect("manager run");
    verify(&module).expect("verifier clean");
    let rewritten = ssa_to_plan(&module, root).expect("ssa_to_plan");
    let (legacy, _) = run_legacy(&plan);
    assert_eq!(rewritten, legacy);
}

fn def_op(module: &dendro_ir::Module, value: ValueId) -> OpId {
    match module.values[value.0 as usize].def {
        ValueDef::Op { op, .. } => op,
        ValueDef::BlockArg { .. } => panic!("expected an op-defined value"),
    }
}

#[test]
fn shared_dag_scan_is_wrapped_once() {
    // A Plan cannot share a scan between two joins, but the SSA DAG can.  The
    // outer join's left scan is also the inner join's left input; both pushed
    // paths must reuse one wrapper instead of AND-ing the filter twice.
    let plan = filtered(
        "l.v > 0 AND c.v > 0",
        joined(
            "inner",
            "l.id = c.id",
            scan("l", Some("l")),
            joined(
                "inner",
                "l.id = c.id",
                scan("l", Some("l")),
                scan("c", Some("c")),
            ),
        ),
    );
    let (mut module, root) = plan_to_ssa(&plan).expect("plan_to_ssa");

    let scan_l: Vec<ValueId> = module
        .ops
        .iter()
        .filter(|op| {
            op.name == "std.scan"
                && matches!(op.attrs.get("alias"), Some(Attr::Str(alias)) if alias == "l")
        })
        .map(|op| op.results[0])
        .collect();
    assert_eq!(scan_l.len(), 2, "outer and inner `l` scans");
    let joins: Vec<OpId> = module
        .ops
        .iter()
        .enumerate()
        .filter(|(_, op)| op.name == "std.join")
        .map(|(index, _)| OpId(index as u32))
        .collect();
    assert_eq!(joins.len(), 2, "inner then outer join");
    // Make the inner join reuse the outer join's left scan value.
    module.ops[joins[0].0 as usize].operands[0] = scan_l[0];

    let mut pass = PushdownPass::new();
    let report = pass.run_with_report(&mut module).expect("pushdown");
    verify(&module).expect("shared DAG module stays verifier-clean");
    assert_eq!(report.len(), 2, "{report:?}");

    let filters = module
        .ops
        .iter()
        .filter(|op| op.name == "std.filter")
        .count();
    assert_eq!(filters, 2, "one wrapper for `l`, one for `c`");

    let root_op = def_op(&module, root);
    assert_eq!(module.ops[root_op.0 as usize].name, "std.join");
    let left = module.ops[root_op.0 as usize].operands[0];
    let right = module.ops[root_op.0 as usize].operands[1];
    let right_op = def_op(&module, right);
    assert_eq!(module.ops[right_op.0 as usize].name, "std.join");
    assert_eq!(
        module.ops[right_op.0 as usize].operands[0], left,
        "shared scan wrapper must be reused inside the nested join"
    );
}
