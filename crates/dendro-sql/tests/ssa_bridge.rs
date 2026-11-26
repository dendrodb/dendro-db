//! P1b structural bridge tests: every `Plan` variant must survive
//! `Plan -> SSA -> Plan` and produce a verifier-clean module.

use dendro_ir::{verify, Attr};
use dendro_sql::agg::AggCall;
use dendro_sql::plan::{Plan, ScanVersion, WindowCall};
use dendro_sql::ssa_bridge::{plan_to_ssa, ssa_to_plan};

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

fn roundtrip(plan: &Plan) {
    let (module, root) = plan_to_ssa(plan);
    verify(&module).unwrap_or_else(|errors| {
        panic!("plan_to_ssa produced an invalid module: {errors:?}")
    });
    let back = ssa_to_plan(&module, root)
        .unwrap_or_else(|err| panic!("ssa_to_plan failed for {plan:?}: {err}"));
    assert_eq!(&back, plan);
}

#[test]
fn values_round_trips() {
    roundtrip(&Plan::Values);
}

#[test]
fn scan_round_trips_table_alias_and_versions() {
    roundtrip(&scan("users"));
    roundtrip(&Plan::Scan {
        table: "users".into(),
        alias: Some("u".into()),
        version: None,
    });
    roundtrip(&Plan::Scan {
        table: "users".into(),
        alias: Some("u".into()),
        version: Some(ScanVersion::AsOfTime(1_700_000_000_000)),
    });
    roundtrip(&Plan::Scan {
        table: "users".into(),
        alias: None,
        version: Some(ScanVersion::AsOfHash("abc123".into())),
    });
}

#[test]
fn filter_round_trips() {
    roundtrip(&Plan::Filter {
        pred: e("u.id > 10 AND u.name IS NOT NULL"),
        input: Box::new(Plan::Scan {
            table: "users".into(),
            alias: Some("u".into()),
            version: None,
        }),
    });
}

#[test]
fn join_round_trips_both_kinds() {
    for kind in ["inner", "left"] {
        roundtrip(&Plan::Join {
            kind,
            on: e("l.id = r.id"),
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
        });
    }
}

#[test]
fn semijoin_round_trips_both_polarities() {
    for negated in [false, true] {
        roundtrip(&Plan::SemiJoin {
            key: e("u.id"),
            negated,
            sub: Box::new(Plan::Project {
                exprs: vec![e("o.user_id")],
                names: vec!["user_id".into()],
                wildcard: false,
                prefixes: vec![],
                input: Box::new(scan("orders")),
            }),
            input: Box::new(Plan::Scan {
                table: "users".into(),
                alias: Some("u".into()),
                version: None,
            }),
        });
    }
}

#[test]
fn aggregate_round_trips_keys_and_agg_calls() {
    roundtrip(&Plan::Aggregate {
        keys: vec![e("dept"), e("region")],
        aggs: vec![
            AggCall {
                func: "count".into(),
                arg: None,
                distinct: false,
                is_star: true,
                display: "COUNT(*)".into(),
            },
            AggCall {
                func: "sum".into(),
                arg: Some(e("amount")),
                distinct: true,
                is_star: false,
                display: "SUM(DISTINCT amount)".into(),
            },
            AggCall {
                func: "avg".into(),
                arg: Some(e("price * qty")),
                distinct: false,
                is_star: false,
                display: "AVG(price * qty)".into(),
            },
        ],
        input: Box::new(scan("sales")),
    });
}

#[test]
fn distinct_round_trips() {
    roundtrip(&Plan::Distinct {
        input: Box::new(Plan::Project {
            exprs: vec![e("dept")],
            names: vec!["dept".into()],
            wildcard: false,
            prefixes: vec![],
            input: Box::new(scan("employees")),
        }),
    });
}

#[test]
fn window_round_trips_calls_and_frames() {
    roundtrip(&Plan::Window {
        calls: vec![
            WindowCall {
                func: "row_number".into(),
                arg: None,
                partition_by: vec![e("dept")],
                order_by: vec![(e("salary"), false), (e("id"), true)],
                synth_col: "__w0".into(),
                display: "ROW_NUMBER() OVER (PARTITION BY dept ORDER BY salary DESC, id ASC)"
                    .into(),
            },
            WindowCall {
                func: "sum".into(),
                arg: Some(e("amount")),
                partition_by: vec![],
                order_by: vec![],
                synth_col: "__w1".into(),
                display: "SUM(amount) OVER ()".into(),
            },
        ],
        input: Box::new(scan("payroll")),
    });
}

#[test]
fn cte_round_trips_names_and_body() {
    roundtrip(&Plan::Cte {
        name: "recent".into(),
        names: Some(vec!["id".into(), "at".into()]),
        plan: Box::new(Plan::Project {
            exprs: vec![e("id"), e("at")],
            names: vec!["id".into(), "at".into()],
            wildcard: false,
            prefixes: vec![],
            input: Box::new(scan("events")),
        }),
        body: Box::new(Plan::Scan {
            table: "recent".into(),
            alias: Some("r".into()),
            version: None,
        }),
    });
    roundtrip(&Plan::Cte {
        name: "plain".into(),
        names: None,
        plan: Box::new(scan("t")),
        body: Box::new(scan("plain")),
    });
}

#[test]
fn subquery_scan_round_trips() {
    roundtrip(&Plan::SubqueryScan {
        key: "sq".into(),
        plan: Box::new(Plan::Project {
            exprs: vec![e("id")],
            names: vec!["id".into()],
            wildcard: false,
            prefixes: vec![],
            input: Box::new(scan("t")),
        }),
    });
}

#[test]
fn iterative_scan_round_trips_options() {
    roundtrip(&Plan::IterativeScan {
        name: "r".into(),
        distinct: true,
        names: Some(vec!["n".into()]),
        base: Box::new(Plan::Values),
        recursive: Box::new(Plan::Filter {
            pred: e("n < 10"),
            input: Box::new(Plan::Scan {
                table: "r".into(),
                alias: None,
                version: None,
            }),
        }),
    });
    roundtrip(&Plan::IterativeScan {
        name: "all_rows".into(),
        distinct: false,
        names: None,
        base: Box::new(scan("seed")),
        recursive: Box::new(scan("step")),
    });
}

#[test]
fn project_round_trips_all_shapes() {
    let input = Box::new(scan("t"));
    roundtrip(&Plan::Project {
        exprs: vec![e("id"), e("a + b"), e("CASE WHEN c > 0 THEN 'x' ELSE 'y' END")],
        names: vec!["id".into(), "sum".into(), "label".into()],
        wildcard: false,
        prefixes: vec![],
        input: input.clone(),
    });
    roundtrip(&Plan::Project {
        exprs: vec![],
        names: vec![],
        wildcard: true,
        prefixes: vec![],
        input: input.clone(),
    });
    roundtrip(&Plan::Project {
        exprs: vec![],
        names: vec![],
        wildcard: false,
        prefixes: vec!["o".into(), "c".into()],
        input,
    });
}

#[test]
fn sort_round_trips_key_directions() {
    roundtrip(&Plan::Sort {
        keys: vec![(e("a"), true), (e("b"), false)],
        input: Box::new(scan("t")),
    });
}

#[test]
fn limit_round_trips_with_and_without_limit() {
    roundtrip(&Plan::Limit {
        limit: Some(5),
        offset: 2,
        input: Box::new(scan("t")),
    });
    roundtrip(&Plan::Limit {
        limit: None,
        offset: 7,
        input: Box::new(scan("t")),
    });
}

#[test]
fn setop_round_trips_all_operators() {
    for op in ["union", "except", "intersect"] {
        for all in [false, true] {
            roundtrip(&Plan::SetOp {
                op,
                all,
                left: Box::new(scan("a")),
                right: Box::new(scan("b")),
            });
        }
    }
}

#[test]
fn unreconstructible_expression_is_an_explicit_error() {
    let plan = Plan::Filter {
        pred: e("id > 1"),
        input: Box::new(scan("t")),
    };
    let (mut module, root) = plan_to_ssa(&plan);
    let expr_op = module
        .ops
        .iter_mut()
        .find(|op| op.name == "std.expr")
        .expect("filter lowers a std.expr op");
    expr_op
        .attrs
        .insert("text".into(), Attr::Str("id >".into()));
    let err = ssa_to_plan(&module, root).expect_err("invalid expression must fail");
    assert!(
        err.contains("unsupported expression"),
        "unexpected error: {err}"
    );
}

#[test]
fn wrong_predicate_type_is_an_explicit_error() {
    let plan = Plan::Filter {
        pred: e("id > 1"),
        input: Box::new(scan("t")),
    };
    let (mut module, root) = plan_to_ssa(&plan);
    for value in &mut module.values {
        if value.ty == dendro_ir::Type::Bool {
            value.ty = dendro_ir::Type::Other("expr".into());
        }
    }
    let err = ssa_to_plan(&module, root).expect_err("non-bool predicate must fail");
    assert!(err.contains("expected !bool"), "unexpected error: {err}");
}
