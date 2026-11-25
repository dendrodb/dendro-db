//! 两段门奇偶性影子比对（DESIGN-catalog-statement-ir.md §3，G0 语料复用）。
//!
//! 合同：对 G0 语料的每一条语句批，AST 快门（`access::check_access`，
//! 只做语法判定、只拒不放）与 IR 门（`stmtir::check_ir_access`，权威
//! scope 事实）的只读裁决**必须一致**；`is_read_only` 与 `is_ir_read_only`
//! 的路由谓词同样必须一致。快门建模不了的语句（`Other` 面）在 IR 门走
//! 同向拒绝——缝隙由此机器可查。
//!
//! 语料中的目标表不在 catalog（空 catalog → ScopeRef::Unknown）：按设计
//! §2 的分阶段语义，Unknown 读放行、Unknown 写拒绝——与快门裁决一致。

use dendro_sql::access::{check_access, check_access_policy, is_read_only, AccessMode, GatePolicy};
use dendro_sql::catalog::InMemoryCatalog;
use dendro_sql::parse_batch;
use dendro_sql::stmtir::{build_statement_ir, check_ir_access, is_ir_read_only, SessionTemps};
use dendro_sql::SqlDialect;

const CORPUS: &str = include_str!("corpus/statements.txt");

#[test]
fn ir_gate_matches_ast_gate_on_corpus() {
    let meta = InMemoryCatalog::new(true);
    let temps = SessionTemps::default();
    let policy = GatePolicy::default();
    let mut checked = 0usize;

    for line in CORPUS.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (d, sql) = line
            .split_once('\t')
            .unwrap_or_else(|| panic!("corpus line: {line:?}"));
        let dialect = match d {
            "pg" => SqlDialect::Pg,
            "mysql" => SqlDialect::MySql,
            "sqlite" => SqlDialect::Sqlite,
            other => panic!("unknown dialect {other:?}"),
        };
        let stmts = parse_batch(sql, dialect).unwrap_or_else(|e| panic!("{sql}: {e}"));

        // AST 快门（语法面）
        let ast_gate = check_access(&stmts, AccessMode::ReadOnly, );
        let ast_allow = ast_gate.is_ok();
        let ast_route = is_read_only(&stmts);

        // IR 门（事实面）
        let irs: Vec<_> = stmts
            .iter()
            .map(|s| build_statement_ir(s, &meta, &temps))
            .collect();
        let ir_allow = irs
            .iter()
            .all(|ir| check_ir_access(ir, AccessMode::ReadOnly, &policy).is_ok());
        let ir_route = is_ir_read_only(&irs);

        assert!(
            ast_allow == ir_allow,
            "只读门裁决分叉：ast_allow={ast_allow} ir_allow={ir_allow}\n{d}: {sql}"
        );
        assert!(
            ast_route == ir_route,
            "路由谓词分叉：ast={ast_route} ir={ir_route}\n{d}: {sql}"
        );
        checked += 1;
    }
    assert!(checked >= 40, "语料覆盖不足：仅 {checked} 行");
}

/// 策略放行下（MySQL 只读副本语义）：temp DDL 两门一致放行
#[test]
fn session_local_knob_keeps_parity() {
    let meta = InMemoryCatalog::new(true);
    let temps = SessionTemps::default();
    let policy = GatePolicy {
        allow_session_local: true,
    };
    for sql in [
        "CREATE TEMP TABLE scratch (id INT)",
        "CREATE TEMP TABLE t2 AS SELECT * FROM t",
    ] {
        let stmts = parse_batch(sql, SqlDialect::Pg).unwrap();
        assert!(
            check_access_policy(&stmts, AccessMode::ReadOnly, &policy).is_ok(),
            "AST 快门应放行: {sql}"
        );
        let irs: Vec<_> = stmts
            .iter()
            .map(|s| build_statement_ir(s, &meta, &temps))
            .collect();
        assert!(
            irs.iter()
                .all(|ir| check_ir_access(ir, AccessMode::ReadOnly, &policy).is_ok()),
            "IR 门应放行: {sql}"
        );
    }
}

/// 建模失败的回退路径：IR 门与快门同向（fail-closed）
#[test]
fn fallback_keeps_direction() {
    let meta = InMemoryCatalog::new(true);
    let temps = SessionTemps::default();
    // build_plan 不支持的形态（派生表内嵌 VALUES）→ 回退快门分类
    let stmts = parse_batch(
        "SELECT * FROM (VALUES (1)) v",
        SqlDialect::Pg,
    )
    .unwrap();
    let ir = build_statement_ir(&stmts[0], &meta, &temps);
    assert!(check_ir_access(&ir, AccessMode::ReadOnly, &GatePolicy::default()).is_ok());
    // 写形态（UPDATE 走奇异表因子）回退 Write → 拒
    let stmts = parse_batch("UPDATE t SET v = 1", SqlDialect::Pg).unwrap();
    let ir = build_statement_ir(&stmts[0], &meta, &temps);
    assert!(check_ir_access(&ir, AccessMode::ReadOnly, &GatePolicy::default()).is_err());
    assert!(!is_ir_read_only(&[ir]));
}
