//! P1b structural bridge tests plus P1c-2 expression SSA coverage: every
//! `Plan` variant and every supported core expression must survive
//! `Plan -> SSA -> Plan` and produce a verifier-clean module.

use dendro_ir::{verify, Attr};
use dendro_sql::agg::AggCall;
use dendro_sql::plan::{Plan, ScanVersion, WindowCall};
use dendro_sql::ssa_bridge::{plan_to_ssa, ssa_to_plan};
use sqlparser::ast::Expr;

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

fn ssa(plan: &Plan) -> (dendro_ir::Module, dendro_ir::ValueId) {
    plan_to_ssa(plan).unwrap_or_else(|err| panic!("plan_to_ssa failed for {plan:?}: {err}"))
}

fn roundtrip(plan: &Plan) {
    let (module, root) = ssa(plan);
    verify(&module)
        .unwrap_or_else(|errors| panic!("plan_to_ssa produced an invalid module: {errors:?}"));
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
        exprs: vec![
            e("id"),
            e("a + b"),
            e("CASE WHEN c > 0 THEN 'x' ELSE 'y' END"),
        ],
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
    let (mut module, root) = ssa(&plan);
    let literal = module
        .ops
        .iter_mut()
        .find(|op| op.name == "std.literal")
        .expect("typed lowering emits std.literal");
    literal
        .attrs
        .insert("kind".into(), Attr::Str("bogus".into()));
    let err = ssa_to_plan(&module, root).expect_err("invalid expression must fail");
    assert!(
        err.contains("unsupported literal kind"),
        "unexpected error: {err}"
    );
}

#[test]
fn wrong_predicate_type_is_an_explicit_error() {
    let plan = Plan::Filter {
        pred: e("id > 1"),
        input: Box::new(scan("t")),
    };
    let (mut module, root) = ssa(&plan);
    for value in &mut module.values {
        if value.ty == dendro_ir::Type::Bool {
            value.ty = dendro_ir::Type::Other("expr".into());
        }
    }
    let err = ssa_to_plan(&module, root).expect_err("non-bool predicate must fail");
    assert!(err.contains("expected !bool"), "unexpected error: {err}");
}

// ---------------------------------------------------------------------------
// P1c-2: expression SSA coverage
// ---------------------------------------------------------------------------

fn project_expr_roundtrip(text: &str) -> Expr {
    let plan = Plan::Project {
        exprs: vec![e(text)],
        names: vec!["x".into()],
        wildcard: false,
        prefixes: vec![],
        input: Box::new(scan("t")),
    };
    let (module, root) = ssa(&plan);
    verify(&module).unwrap_or_else(|errors| {
        panic!("expression `{text}` produced an invalid module: {errors:?}")
    });
    let back = ssa_to_plan(&module, root)
        .unwrap_or_else(|err| panic!("ssa_to_plan failed for `{text}`: {err}"));
    assert_eq!(back, plan, "expression `{text}` did not round-trip");
    let Plan::Project { exprs, .. } = back else {
        unreachable!()
    };
    exprs.into_iter().next().expect("one projection expression")
}

#[test]
fn expression_roundtrip_covers_core_variants() {
    let cases = [
        "id",
        "u.id",
        "\"Mixed\".id",
        "42",
        "3.14",
        "'hello'",
        "TRUE",
        "FALSE",
        "NULL",
        "$1",
        "a + b * 2",
        "a - 1",
        "a / 2",
        "a % 2",
        "a || 'x'",
        "a = 1",
        "a <> 1",
        "a < 1",
        "a >= 1",
        "a AND b",
        "a OR b",
        "-a",
        "+a",
        "NOT a",
        "(a + 1)",
        "a IS NULL",
        "a IS NOT NULL",
        "a IN (1, 2, 3)",
        "a NOT IN (1, 2)",
        "a BETWEEN 1 AND 2",
        "a NOT BETWEEN 1 AND 2",
        "CAST(a AS INTEGER)",
        "CAST(a AS VARCHAR(10))",
        "f(a, 1)",
        "f()",
        "COUNT(*)",
        "CURRENT_TIMESTAMP",
        "CASE WHEN a > 0 THEN 'x' ELSE 'y' END",
        "CASE a WHEN 1 THEN 'x' END",
        "a LIKE 'x%'",
        "a NOT LIKE 'x%'",
    ];
    for text in cases {
        let expr = project_expr_roundtrip(text);
        assert_eq!(expr.to_string(), e(text).to_string(), "display {text}");
    }
}

#[test]
fn nested_arithmetic_and_boolean_typing_round_trips() {
    let cases = [
        "NOT (a > 1 AND b < 2)",
        "(a + b) * (c - 1)",
        "CASE WHEN (a IN (1, 2) OR b IS NULL) THEN 0 ELSE 1 END",
        "CAST((a + 1) AS BIGINT) = 2",
        "f(CASE WHEN a THEN 1 END, b || 'x')",
    ];
    for text in cases {
        project_expr_roundtrip(text);
    }
}

#[test]
fn core_plan_positions_use_typed_ops_and_never_std_expr() {
    let plan = Plan::Sort {
        keys: vec![(e("u.id"), false), (e("u.name"), true)],
        input: Box::new(Plan::Project {
            exprs: vec![e("u.id + 1"), e("CASE WHEN u.age >= 18 THEN 1 ELSE 0 END")],
            names: vec!["id".into(), "adult".into()],
            wildcard: false,
            prefixes: vec![],
            input: Box::new(Plan::Join {
                kind: "inner",
                on: e("u.dept = d.id"),
                left: Box::new(Plan::Filter {
                    pred: e("u.active = TRUE"),
                    input: Box::new(scan("users")),
                }),
                right: Box::new(Plan::SemiJoin {
                    key: e("u.id"),
                    negated: false,
                    sub: Box::new(Plan::Project {
                        exprs: vec![e("d.id")],
                        names: vec!["id".into()],
                        wildcard: false,
                        prefixes: vec![],
                        input: Box::new(scan("depts")),
                    }),
                    input: Box::new(Plan::Distinct {
                        input: Box::new(Plan::Scan {
                            table: "members".into(),
                            alias: Some("u".into()),
                            version: None,
                        }),
                    }),
                }),
            }),
        }),
    };
    let (module, root) = ssa(&plan);
    verify(&module).expect("typed core plan must verify");
    assert!(
        module.ops.iter().all(|op| op.name != "std.expr"),
        "core positions must not fall back to std.expr"
    );
    let op_names: std::collections::BTreeSet<&str> =
        module.ops.iter().map(|op| op.name.as_str()).collect();
    for expected in [
        "std.filter",
        "std.join",
        "std.semi_join",
        "std.project",
        "std.sort",
        "std.column",
        "std.binary",
        "std.literal",
        "std.case",
    ] {
        assert!(
            op_names.contains(expected),
            "missing `{expected}` in {op_names:?}"
        );
    }
    let back = ssa_to_plan(&module, root).expect("typed core plan decodes");
    assert_eq!(back, plan);
}

#[test]
fn unsupported_core_expression_is_an_explicit_error() {
    for text in ["a IS DISTINCT FROM b", "a SIMILAR TO 'x%'"] {
        let plan = Plan::Project {
            exprs: vec![e(text)],
            names: vec!["x".into()],
            wildcard: false,
            prefixes: vec![],
            input: Box::new(scan("t")),
        };
        let err = plan_to_ssa(&plan).expect_err("unsupported expression must fail");
        assert!(
            err.contains("unsupported expression"),
            "unexpected error for `{text}`: {err}"
        );
    }
    let plan = Plan::Filter {
        pred: e("a IN (SELECT x FROM t)"),
        input: Box::new(scan("t")),
    };
    let err = plan_to_ssa(&plan).expect_err("InSubquery must not fall back to text");
    assert!(
        err.contains("unsupported expression"),
        "unexpected error: {err}"
    );
}

#[test]
fn legacy_std_expr_module_still_decodes() {
    use std::collections::BTreeMap;

    let plan_ty = dendro_ir::Type::Other("plan".into());
    let mut module = dendro_ir::Module::new();
    let (_func, entry) = module.add_function("plan", vec![], plan_ty.clone());
    let (_values, values) = module.add_op(
        entry,
        "std.values",
        vec![],
        vec![plan_ty.clone()],
        BTreeMap::new(),
        vec![],
    );
    let mut attrs = BTreeMap::new();
    attrs.insert("text".into(), Attr::Str("id > 1".into()));
    let (_expr, pred) = module.add_op(
        entry,
        "std.expr",
        vec![],
        vec![dendro_ir::Type::Bool],
        attrs,
        vec![],
    );
    let (_filter, filtered) = module.add_op(
        entry,
        "std.filter",
        vec![values[0], pred[0]],
        vec![plan_ty],
        BTreeMap::new(),
        vec![],
    );
    module.add_op(
        entry,
        "std.return",
        vec![filtered[0]],
        vec![],
        BTreeMap::new(),
        vec![],
    );

    let plan = ssa_to_plan(&module, filtered[0]).expect("legacy std.expr module decodes");
    assert_eq!(
        plan,
        Plan::Filter {
            pred: e("id > 1"),
            input: Box::new(Plan::Values),
        }
    );
}

// ---------------------------------------------------------------------------
// P1c-3: aggregate/window expression SSA
// ---------------------------------------------------------------------------

#[test]
fn aggregate_and_window_expressions_are_ssa_operands() {
    let plan = Plan::Aggregate {
        keys: vec![e("dept")],
        aggs: vec![AggCall {
            func: "sum".into(),
            arg: Some(e("amount")),
            distinct: false,
            is_star: false,
            display: "SUM(amount)".into(),
        }],
        input: Box::new(Plan::Window {
            calls: vec![WindowCall {
                func: "row_number".into(),
                arg: None,
                partition_by: vec![e("dept")],
                order_by: vec![(e("id"), true)],
                synth_col: "__w0".into(),
                display: "ROW_NUMBER() OVER (PARTITION BY dept ORDER BY id ASC)".into(),
            }],
            input: Box::new(scan("payroll")),
        }),
    };
    let (module, root) = ssa(&plan);
    verify(&module).expect("typed aggregate/window must verify");
    let aggregate = module
        .ops
        .iter()
        .find(|op| op.name == "std.aggregate")
        .expect("std.aggregate");
    // input + one key + one aggregate argument
    assert_eq!(aggregate.operands.len(), 3);
    assert_eq!(
        aggregate.attrs.get("expr_layout"),
        Some(&Attr::Str("ssa".into()))
    );
    assert_eq!(aggregate.attrs.get("keys_len"), Some(&Attr::Int(1)));
    assert_eq!(aggregate.attrs.get("aggs.0.arg_index"), Some(&Attr::Int(1)));
    assert!(
        !aggregate.attrs.contains_key("keys.0") && !aggregate.attrs.contains_key("aggs.0.arg"),
        "typed aggregate must not carry expression text: {:?}",
        aggregate.attrs
    );
    let window = module
        .ops
        .iter()
        .find(|op| op.name == "std.window")
        .expect("std.window");
    // input + no call argument + one partition key + one order key
    assert_eq!(window.operands.len(), 3);
    assert_eq!(
        window.attrs.get("calls.0.partition_len"),
        Some(&Attr::Int(1))
    );
    assert_eq!(window.attrs.get("calls.0.order_len"), Some(&Attr::Int(1)));
    assert_eq!(
        window.attrs.get("calls.0.order.0.asc"),
        Some(&Attr::Bool(true))
    );
    assert!(
        !window.attrs.contains_key("calls.0.arg")
            && !window.attrs.contains_key("calls.0.partition.0")
            && !window.attrs.contains_key("calls.0.order.0.expr"),
        "typed window must not carry expression text: {:?}",
        window.attrs
    );
    assert!(
        module.ops.iter().all(|op| op.name != "std.expr"),
        "aggregate/window must not fall back to std.expr"
    );
    assert_eq!(ssa_to_plan(&module, root).expect("decodes"), plan);
}

#[test]
fn aggregate_and_window_typed_layout_covers_all_call_shapes() {
    let plan = Plan::Aggregate {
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
        ],
        input: Box::new(Plan::Window {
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
        }),
    };
    let (module, root) = ssa(&plan);
    verify(&module).expect("typed aggregate/window must verify");
    let aggregate = module
        .ops
        .iter()
        .find(|op| op.name == "std.aggregate")
        .expect("std.aggregate");
    // input + 2 keys + 1 SUM argument (COUNT(*) has none)
    assert_eq!(aggregate.operands.len(), 4);
    assert_eq!(aggregate.attrs.get("aggs.1.arg_index"), Some(&Attr::Int(2)));
    assert!(
        !aggregate.attrs.contains_key("aggs.0.arg_index"),
        "COUNT(*) must not consume an expression operand"
    );
    let window = module
        .ops
        .iter()
        .find(|op| op.name == "std.window")
        .expect("std.window");
    // input + (0 arg + 1 partition + 2 order) + (1 arg + 0 + 0)
    assert_eq!(window.operands.len(), 5);
    assert_eq!(
        window.attrs.get("calls.0.order.0.asc"),
        Some(&Attr::Bool(false))
    );
    assert_eq!(
        window.attrs.get("calls.0.order.1.asc"),
        Some(&Attr::Bool(true))
    );
    assert_eq!(window.attrs.get("calls.1.arg_index"), Some(&Attr::Int(3)));
    assert!(module.ops.iter().all(|op| op.name != "std.expr"));
    assert_eq!(ssa_to_plan(&module, root).expect("decodes"), plan);
}

#[test]
fn legacy_aggregate_and_window_attribute_modules_still_decode() {
    use std::collections::BTreeMap;

    let plan_ty = dendro_ir::Type::Other("plan".into());
    let mut module = dendro_ir::Module::new();
    let (_func, entry) = module.add_function("plan", vec![], plan_ty.clone());

    let (_, values) = module.add_op(
        entry,
        "std.values",
        vec![],
        vec![plan_ty.clone()],
        BTreeMap::new(),
        vec![],
    );
    let mut aggregate_attrs = BTreeMap::new();
    aggregate_attrs.insert("keys_len".into(), Attr::Int(1));
    aggregate_attrs.insert("keys.0".into(), Attr::Str("dept".into()));
    aggregate_attrs.insert("aggs_len".into(), Attr::Int(2));
    aggregate_attrs.insert("aggs.0.func".into(), Attr::Str("count".into()));
    aggregate_attrs.insert("aggs.0.distinct".into(), Attr::Bool(false));
    aggregate_attrs.insert("aggs.0.is_star".into(), Attr::Bool(true));
    aggregate_attrs.insert("aggs.0.display".into(), Attr::Str("COUNT(*)".into()));
    aggregate_attrs.insert("aggs.1.func".into(), Attr::Str("sum".into()));
    aggregate_attrs.insert("aggs.1.arg".into(), Attr::Str("amount".into()));
    aggregate_attrs.insert("aggs.1.distinct".into(), Attr::Bool(true));
    aggregate_attrs.insert("aggs.1.is_star".into(), Attr::Bool(false));
    aggregate_attrs.insert(
        "aggs.1.display".into(),
        Attr::Str("SUM(DISTINCT amount)".into()),
    );
    let (_, aggregated) = module.add_op(
        entry,
        "std.aggregate",
        vec![values[0]],
        vec![plan_ty.clone()],
        aggregate_attrs,
        vec![],
    );

    let mut window_attrs = BTreeMap::new();
    window_attrs.insert("calls_len".into(), Attr::Int(1));
    window_attrs.insert("calls.0.func".into(), Attr::Str("row_number".into()));
    window_attrs.insert("calls.0.partition_len".into(), Attr::Int(1));
    window_attrs.insert("calls.0.partition.0".into(), Attr::Str("dept".into()));
    window_attrs.insert("calls.0.order_len".into(), Attr::Int(1));
    window_attrs.insert("calls.0.order.0.expr".into(), Attr::Str("id".into()));
    window_attrs.insert("calls.0.order.0.asc".into(), Attr::Bool(true));
    window_attrs.insert("calls.0.synth_col".into(), Attr::Str("__w0".into()));
    window_attrs.insert(
        "calls.0.display".into(),
        Attr::Str("ROW_NUMBER() OVER (PARTITION BY dept ORDER BY id ASC)".into()),
    );
    let (_, windowed) = module.add_op(
        entry,
        "std.window",
        vec![aggregated[0]],
        vec![plan_ty],
        window_attrs,
        vec![],
    );
    module.add_op(
        entry,
        "std.return",
        vec![windowed[0]],
        vec![],
        BTreeMap::new(),
        vec![],
    );

    let plan = ssa_to_plan(&module, windowed[0]).expect("legacy aggregate/window module decodes");
    assert_eq!(
        plan,
        Plan::Window {
            calls: vec![WindowCall {
                func: "row_number".into(),
                arg: None,
                partition_by: vec![e("dept")],
                order_by: vec![(e("id"), true)],
                synth_col: "__w0".into(),
                display: "ROW_NUMBER() OVER (PARTITION BY dept ORDER BY id ASC)".into(),
            }],
            input: Box::new(Plan::Aggregate {
                keys: vec![e("dept")],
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
                ],
                input: Box::new(Plan::Values),
            }),
        }
    );
}
