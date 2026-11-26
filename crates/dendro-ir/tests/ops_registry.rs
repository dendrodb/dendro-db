//! Registry <-> verifier contract: op names, arity and port constraints come
//! from `ops/*.td` (via the generated table), and unregistered ops are rejected.

use std::collections::BTreeMap;

use dendro_ir::ops::{lookup_op, ops, Constraint};
use dendro_ir::{verify, Module, OpInfo, Portability, Type};

fn plan() -> Type {
    Type::Other("plan".to_string())
}

/// P1b/P1c-2/P1c-3 (`dendro-sql/src/ssa_bridge.rs`) op names and arity.
///
/// `usize::MAX` marks a variadic port: project expressions, sort keys,
/// aggregate keys/arguments and window arguments/partition/order expressions
/// are SSA operands after the input since P1c-2/P1c-3, so only their minimum is
/// fixed.
#[test]
fn registry_covers_p1b_ops_with_expected_arity() {
    let expected: [(&str, usize, usize, usize); 16] = [
        ("std.values", 0, 0, 1),
        ("std.filter", 2, 2, 1),
        ("std.join", 3, 3, 1),
        ("std.semi_join", 3, 3, 1),
        ("std.aggregate", 1, usize::MAX, 1),
        ("std.distinct", 1, 1, 1),
        ("std.window", 1, usize::MAX, 1),
        ("std.cte", 2, 2, 1),
        ("std.subquery_scan", 1, 1, 1),
        ("std.iterative_scan", 2, 2, 1),
        ("std.project", 1, usize::MAX, 1),
        ("std.sort", 1, usize::MAX, 1),
        ("std.limit", 1, 1, 1),
        ("std.setop", 2, 2, 1),
        ("std.expr", 0, 0, 1),
        ("std.return", 1, 1, 0),
    ];
    for (name, min_operands, max_operands, results) in expected {
        let info = lookup_op(name).unwrap_or_else(|| panic!("`{name}` is not registered"));
        assert_eq!(
            OpInfo::arity(info.operands),
            (min_operands, max_operands),
            "{name}"
        );
        assert_eq!(OpInfo::arity(info.results), (results, results), "{name}");
    }
    // std.scan additionally accepts the typed `!table` operand.
    assert_eq!(
        OpInfo::arity(lookup_op("std.scan").expect("std.scan").operands),
        (0, 1)
    );
}

/// P1c-2 expression ops are registered, pure and standard/portable, and every
/// one produces a scalar (`!expr` / `!bool`) result.
#[test]
fn registry_covers_p1c2_expression_ops() {
    let names = [
        "std.column",
        "std.literal",
        "std.binary",
        "std.unary",
        "std.cast",
        "std.function",
        "std.case",
        "std.is_null",
        "std.in_list",
        "std.between",
        "std.like",
        "std.nested",
    ];
    for name in names {
        let info = lookup_op(name).unwrap_or_else(|| panic!("`{name}` is not registered"));
        assert!(info.is_pure(), "{name} must be pure");
        assert!(
            matches!(
                info.portability,
                Portability::Standard | Portability::Portable
            ),
            "{name} has unexpected portability {:?}",
            info.portability
        );
        assert_eq!(OpInfo::arity(info.results), (1, 1), "{name}");
        for port in info.results {
            let scalar = Constraint::AnyOf(&[Constraint::Expr, Constraint::Bool]);
            assert!(
                port.constraint == Constraint::Bool || port.constraint == scalar,
                "{name} result port `{}` is not scalar: {:?}",
                port.name,
                port.constraint
            );
        }
    }
    // Predicate-only ops must return `!bool` rather than a free-form scalar.
    for name in ["std.is_null", "std.in_list", "std.between", "std.like"] {
        let info = lookup_op(name).expect("predicate op");
        assert_eq!(info.results[0].constraint, Constraint::Bool, "{name}");
    }
}

#[test]
fn registry_is_sorted_unique_and_has_a_source_hash() {
    let names: Vec<&str> = ops().iter().map(|op| op.name).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(names, sorted, "generated table must be sorted and unique");
    assert_ne!(dendro_ir::ops::source_hash(), 0);
    assert!(lookup_op("std.filter").expect("std.filter").is_pure());
    assert!(lookup_op("std.return").expect("std.return").is_terminator());
    assert!(!lookup_op("std.filter").expect("std.filter").is_terminator());
}

#[test]
fn plan_and_rel_are_distinct_constraints() {
    let rel = Type::Rel(dendro_ir::RelType::new([]));
    assert!(Constraint::Plan.accepts(&plan()));
    assert!(!Constraint::Plan.accepts(&rel));
    assert!(Constraint::Rel.accepts(&rel));
    assert!(!Constraint::Rel.accepts(&plan()));
    assert!(Constraint::AnyOf(&[Constraint::Plan, Constraint::Rel]).accepts(&rel));
    assert!(!Constraint::Bool.accepts(&plan()));
}

#[test]
fn verifier_rejects_unregistered_op() {
    let mut module = Module::new();
    let (_func, entry) = module.add_function("f", vec![], Type::Bool);
    let (_op, results) = module.add_op(
        entry,
        "std.not_registered",
        vec![],
        vec![Type::Bool],
        BTreeMap::new(),
        vec![],
    );
    module.add_op(
        entry,
        "std.return",
        vec![results[0]],
        vec![],
        BTreeMap::new(),
        vec![],
    );
    let errors = verify(&module).expect_err("unregistered op must be rejected");
    assert!(
        errors.iter().any(|error| {
            error.message.contains("std.not_registered")
                && error.message.contains("not registered in ops/*.td")
        }),
        "missing registration diagnostic: {errors:?}"
    );
}

#[test]
fn verifier_rejects_wrong_operand_arity() {
    let mut module = Module::new();
    let (_func, entry) = module.add_function("f", vec![], plan());
    let (_values, input) = module.add_op(
        entry,
        "std.values",
        vec![],
        vec![plan()],
        BTreeMap::new(),
        vec![],
    );
    // std.filter declares exactly two operands (input, pred).
    module.add_op(
        entry,
        "std.filter",
        vec![input[0]],
        vec![plan()],
        BTreeMap::new(),
        vec![],
    );
    module.add_op(
        entry,
        "std.return",
        vec![input[0]],
        vec![],
        BTreeMap::new(),
        vec![],
    );
    let errors = verify(&module).expect_err("arity mismatch must be rejected");
    assert!(
        errors.iter().any(|error| {
            error.message.contains("std.filter") && error.message.contains("operands declared as 2")
        }),
        "missing arity diagnostic: {errors:?}"
    );
}

#[test]
fn verifier_rejects_port_constraint_mismatch() {
    let mut module = Module::new();
    let (_func, entry) = module.add_function("f", vec![], plan());
    let (_values, input) = module.add_op(
        entry,
        "std.values",
        vec![],
        vec![plan()],
        BTreeMap::new(),
        vec![],
    );
    // Predicate must be !bool; a plain !i64 constant is rejected.
    let (_const, number) = module.add_op(
        entry,
        "std.const",
        vec![],
        vec![Type::I64],
        BTreeMap::new(),
        vec![],
    );
    module.add_op(
        entry,
        "std.filter",
        vec![input[0], number[0]],
        vec![plan()],
        BTreeMap::new(),
        vec![],
    );
    module.add_op(
        entry,
        "std.return",
        vec![input[0]],
        vec![],
        BTreeMap::new(),
        vec![],
    );
    let errors = verify(&module).expect_err("constraint mismatch must be rejected");
    assert!(
        errors.iter().any(|error| {
            error.message.contains("std.filter")
                && error.message.contains("`pred`")
                && error.message.contains("must be !bool")
        }),
        "missing constraint diagnostic: {errors:?}"
    );
}

#[test]
fn verifier_accepts_optional_scan_table_and_typed_rel() {
    // The typed form passes a `!table` operand and produces `!rel`; the
    // structural P1b form passes none and produces `!plan`.  Both are declared
    // in the port constraints (`Optional<Table>` / `AnyOf<Plan, Rel>`).
    let rel = Type::Rel(dendro_ir::RelType::new([]));
    let mut module = Module::new();
    let (_func, entry) = module.add_function("f", vec![Type::Table("users".into())], rel.clone());
    let table = module.functions[0].args[0];
    let (_scan, scanned) = module.add_op(
        entry,
        "std.scan",
        vec![table],
        vec![rel.clone()],
        BTreeMap::new(),
        vec![],
    );
    module.add_op(
        entry,
        "std.return",
        vec![scanned[0]],
        vec![],
        BTreeMap::new(),
        vec![],
    );
    verify(&module).expect("typed scan form must verify");
}
