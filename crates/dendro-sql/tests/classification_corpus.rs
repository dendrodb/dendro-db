//! G0 差分语料 harness（docs/DESIGN-catalog-statement-ir.md §6）。
//!
//! 语料每行跑完整前端前段：parse → classify → 只读门 → required_privs，
//! 产物与 `tests/golden/classification.ir` 基线比对。任何新阶段（IR 门、
//! validate、发射）落地前先以本基线做 shadow 比对，零差异再切 enforce。
//! 再生成：`UPDATE_GOLDEN=1 cargo test -p dendro-sql --test classification_corpus`，
//! golden diff 必须逐行人工审阅（同 plans.ir 纪律）。

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use dendro_sql::access::{classify_statement, check_access, is_read_only, AccessMode, StmtClass};
use dendro_sql::parse_batch;
use dendro_sql::privs::required_privs;
use dendro_sql::SqlDialect;

const CORPUS: &str = include_str!("corpus/statements.txt");

fn class_name(c: StmtClass) -> &'static str {
    match c {
        StmtClass::ReadOnly => "ro",
        StmtClass::Write => "write",
        StmtClass::Schema => "schema",
        StmtClass::TxnControl => "txn",
        StmtClass::SessionControl => "session",
        StmtClass::Utility => "utility",
    }
}

/// 权限位按表合并（OR），稳定排序输出 `table:bits[,table:bits…]`
fn privs_label(all: &[(String, u8)]) -> String {
    let mut merged: BTreeMap<String, u8> = BTreeMap::new();
    for (t, b) in all {
        *merged.entry(t.clone()).or_insert(0) |= *b;
    }
    merged
        .iter()
        .map(|(t, b)| format!("{t}:{b}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn render(dialect: &str, sql: &str, stmts: &[sqlparser::ast::Statement]) -> String {
    let classes: Vec<String> = stmts
        .iter()
        .map(|s| {
            let c = classify_statement(s);
            format!(
                "{}{}{}",
                class_name(c.class),
                if c.locking { "+l" } else { "" },
                if c.session_local { "+s" } else { "" }
            )
        })
        .collect();
    let any_locking = stmts.iter().any(|s| classify_statement(s).locking);
    let gate = if check_access(stmts, AccessMode::ReadOnly).is_ok() {
        "allow"
    } else {
        "deny"
    };
    let routing = if is_read_only(stmts) { "ro" } else { "rw" };
    let mut privs = Vec::new();
    for s in stmts {
        privs.extend(required_privs(s));
    }
    format!(
        "{dialect}\t{}\t{}\t{gate}\t{routing}\t{}\t{sql}",
        classes.join(","),
        if any_locking { "l" } else { "-" },
        privs_label(&privs)
    )
}

#[test]
fn classification_corpus_matches_baseline() {
    let golden_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/classification.ir");
    let mut actual = String::new();
    for line in CORPUS.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (d, sql) = line.split_once('\t').unwrap_or_else(|| {
            panic!("corpus line must be <dialect>\\t<sql>: {line:?}")
        });
        let dialect = match d {
            "pg" => SqlDialect::Pg,
            "mysql" => SqlDialect::MySql,
            "sqlite" => SqlDialect::Sqlite,
            other => panic!("unknown dialect {other:?}"),
        };
        let stmts = parse_batch(sql, dialect).unwrap_or_else(|e| panic!("{sql}: {e}"));
        actual.push_str(&render(d, sql, &stmts));
        actual.push('\n');
    }

    if std::env::var("UPDATE_GOLDEN").is_ok() {
        fs::create_dir_all(golden_path.parent().unwrap()).unwrap();
        fs::write(&golden_path, &actual).unwrap();
        return;
    }
    let baseline = fs::read_to_string(&golden_path).unwrap_or_else(|e| {
        panic!(
            "golden 基线缺失（{}）：先 UPDATE_GOLDEN=1 生成并人工审阅 diff——{e}",
            golden_path.display()
        )
    });
    assert!(
        actual == baseline,
        "分类基线漂移——行为零变化（R6）被破坏，或是有意变更（逐行审阅后 UPDATE_GOLDEN=1 再生成）。\n\
         --- 基线 ---\n{baseline}\n--- 当前 ---\n{actual}"
    );
}
