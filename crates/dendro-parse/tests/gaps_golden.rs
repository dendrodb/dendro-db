//! P0 缺口形态 golden：sqlparser 实测缺口中 SQLite 侧的 5 个形态
//! （SHOW VARIABLES LIKE / SET @a:=1 属 MySQL，随 P2 落地；见 PROGRESS.md）。
//! golden = sltAST 紧凑渲染（render_compact），人工核对后入库。

use dendro_parse::slt::{ast::Batch, parse};

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/gaps").join(name)
}

#[test]
fn sqlite_gap_forms_match_golden() {
    let cases: &[(&str, &str)] = &[
        ("glob.txt", "SELECT 'abc' GLOB 'a*';"),
        ("pragma_table_info.txt", "PRAGMA table_info(t);"),
        ("pragma_journal_mode.txt", "PRAGMA journal_mode = WAL;"),
        ("indexed_by.txt", "SELECT * FROM t INDEXED BY i WHERE x > 0;"),
        ("not_indexed.txt", "SELECT * FROM t NOT INDEXED;"),
        ("window_exclude.txt", "SELECT sum(v) OVER (ROWS BETWEEN 1 PRECEDING AND CURRENT ROW EXCLUDE CURRENT ROW) FROM wt;"),
        ("upsert.txt", "INSERT INTO t VALUES (1) ON CONFLICT (k) WHERE k > 0 DO UPDATE SET v = v + 1 WHERE t.v < 100;"),
        ("returning.txt", "DELETE FROM t WHERE id = 1 RETURNING id, id * 2 AS double_id;"),
    ];
    for (name, sql) in cases {
        let got = match parse(sql) {
            Ok(b) => b.render(),
            Err(e) => format!("ERROR: {e}"),
        };
        let want = std::fs::read_to_string(golden_path(name)).unwrap_or_default();
        if want.is_empty() || std::env::var("UPDATE_GOLDEN").is_ok() {
            std::fs::write(golden_path(name), &got).unwrap();
            continue;
        }
        assert_eq!(got, want, "golden 不匹配：{name}\n--- got ---\n{got}\n--- want ---\n{want}");
    }
}
use std::path::PathBuf;
