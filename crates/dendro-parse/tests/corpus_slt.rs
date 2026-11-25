//! slt 语料验收（P0）：tests/slt/dendro/*.slt 的全部 statement 与 python sqlite3
//! oracle 的分类基线（tests/corpus/slt_oracle.json，sqlite3 3.46.1 生成）逐条对齐：
//! - oracle 可接受（SQLite 语法）→ 本解析器必须解析成功；
//! - oracle 语法拒绝（dendro 扩展：BRANCH/USE/CHECKPOINT/MERGE/GRANT 等）→
//!   本解析器必须响亮失败（带位置），且不得 panic。
//! oracle 版本差（3.46 vs 3.50 的新语法）若出现，在 ORACLE_VERSION_GAPS 中显式豁免。

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn corpus_statements() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/slt/dendro");
    let mut out = Vec::new();
    let mut files: Vec<_> = fs::read_dir(&root)
        .expect("slt 语料目录存在")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "slt").unwrap_or(false))
        .collect();
    files.sort();
    for f in files {
        let lines = fs::read_to_string(&f).unwrap();
        let lines: Vec<&str> = lines.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            if lines[i].starts_with("statement") {
                let mut body: Vec<&str> = Vec::new();
                i += 1;
                while i < lines.len() && !lines[i].is_empty() && !lines[i].starts_with("----") {
                    body.push(lines[i]);
                    i += 1;
                }
                let sql = body.join(" ").trim().to_string();
                if !sql.is_empty() {
                    out.push((f.file_name().unwrap().to_string_lossy().into_owned(), sql));
                }
            }
            i += 1;
        }
    }
    out
}

#[test]
fn slt_corpus_matches_oracle() {
    let oracle: BTreeMap<u32, serde_json::Value> = serde_json::from_str(
        &fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/slt_oracle.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let stmts = corpus_statements();
    assert_eq!(stmts.len(), oracle.len(), "语料条数与 oracle 基线不一致（语料变更须重新生成基线）");

    let mut mismatches: Vec<String> = Vec::new();
    let mut n_ok = 0;
    let mut n_rej = 0;
    for (i, (file, sql)) in stmts.iter().enumerate() {
        let expect_ok = oracle
            .get(&(i as u32))
            .map(|v| v["ok"].as_bool().unwrap_or(false))
            .unwrap_or(false);
        //（调试期曾在此逐条打印）
        match dendro_parse::slt::parse(sql) {
            Ok(_) => {
                n_ok += 1;
                if !expect_ok {
                    mismatches.push(format!(
                        "[{file}#{i}] oracle 语法拒绝但我们接受了: {sql}"
                    ));
                }
            }
            Err(e) => {
                n_rej += 1;
                if expect_ok {
                    mismatches.push(format!("[{file}#{i}] oracle 可解析但我们失败: {sql} => {e}"));
                }
                // 响亮失败必须带位置信息
                let msg = format!("{e}");
                assert!(
                    msg.contains("at ") || matches!(e, dendro_parse::ParseError::Unsupported { .. }),
                    "错误缺少位置信息: {msg}"
                );
            }
        }
    }
    println!(
        "slt 语料：解析成功 {n_ok}，响亮拒绝 {n_rej}（oracle 基线 231/43），错位 {} 条",
        mismatches.len()
    );
    for m in &mismatches {
        println!("MISMATCH {m}");
    }
    assert!(mismatches.is_empty(), "{} 条与 oracle 基线错位", mismatches.len());
}
