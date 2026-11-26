use std::collections::BTreeMap;

use dendro_ir::text::{parse_pretty, parse_sexp, print_pretty, print_sexp};
use dendro_ir::{verify, Attr, ColumnType, Module, RelType, Type};

fn sample() -> Module {
    let mut m = Module::new();
    let rel = Type::Rel(RelType::new([
        ColumnType::required("id", Type::I64),
        ColumnType::nullable("name", Type::Text),
    ]));
    let (_func, entry) = m.add_function("q", vec![Type::Table("users".into())], rel.clone());
    let table = m.functions[0].args[0];

    let (_scan_op, scan) = m.add_op(
        entry,
        "std.scan",
        vec![table],
        vec![rel.clone()],
        BTreeMap::new(),
        Vec::new(),
    );
    let (_const_op, konst) = m.add_op(
        entry,
        "std.const",
        Vec::new(),
        vec![Type::Bool],
        BTreeMap::from([("value".to_string(), Attr::Bool(true))]),
        Vec::new(),
    );
    let (_filter_op, filtered) = m.add_op(
        entry,
        "std.filter",
        vec![scan[0], konst[0]],
        vec![rel],
        BTreeMap::new(),
        Vec::new(),
    );
    m.add_op(
        entry,
        "std.return",
        vec![filtered[0]],
        Vec::new(),
        BTreeMap::new(),
        Vec::new(),
    );
    m
}

#[test]
fn verifies_well_formed_module() {
    let m = sample();
    verify(&m).expect("sample must verify");
}

#[test]
fn pretty_round_trips() {
    let m = sample();
    let text = print_pretty(&m);
    let parsed = parse_pretty(&text).unwrap_or_else(|e| panic!("parse failed: {e}\n{text}"));
    assert_eq!(parsed, m, "pretty round-trip mismatch:\n{text}");
    verify(&parsed).expect("parsed module must verify");
}

#[test]
fn sexp_round_trips() {
    let m = sample();
    let text = print_sexp(&m);
    let parsed = parse_sexp(&text).unwrap_or_else(|e| panic!("parse failed: {e}\n{text}"));
    assert_eq!(parsed, m, "sexp round-trip mismatch:\n{text}");
    verify(&parsed).expect("parsed module must verify");
}

#[test]
fn verifier_rejects_bad_filter_predicate() {
    let mut m = Module::new();
    let rel = Type::Rel(RelType::new([ColumnType::required("id", Type::I64)]));
    let (_f, entry) = m.add_function("bad", vec![], rel.clone());
    let (_scan, scan) = m.add_op(
        entry,
        "std.scan",
        vec![],
        vec![rel.clone()],
        BTreeMap::new(),
        vec![],
    );
    let (_num, num) = m.add_op(
        entry,
        "std.const",
        vec![],
        vec![Type::I64],
        BTreeMap::new(),
        vec![],
    );
    m.add_op(
        entry,
        "std.filter",
        vec![scan[0], num[0]],
        vec![rel],
        BTreeMap::new(),
        vec![],
    );
    m.add_op(
        entry,
        "std.return",
        vec![scan[0]],
        vec![],
        BTreeMap::new(),
        vec![],
    );
    let errors = verify(&m).expect_err("non-bool predicate must be rejected");
    assert!(
        errors
            .iter()
            .any(|e| { e.message.contains("std.filter") && e.message.contains("must be !bool") }),
        "missing predicate diagnostic: {errors:?}"
    );
}
