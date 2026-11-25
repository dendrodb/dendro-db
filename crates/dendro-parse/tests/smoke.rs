use dendro_parse::slt::parse;

#[test]
fn smoke() {
    for sql in [
        "SELECT 1",
        "SELECT 1;",
        "SELECT a, b.c FROM t WHERE x > 1",
        "SELECT * FROM a JOIN b ON a.x = b.y",
        "SELECT 1 AS for",                      // fallback：FOR 作别名
        "INSERT INTO t VALUES (1, 'a') ON CONFLICT DO NOTHING",
        "UPDATE t SET v = 2 WHERE id = 1",
        "DELETE FROM t WHERE id = 1",
        "CREATE TABLE users (id BIGINT PRIMARY KEY, name TEXT NOT NULL)",
        "PRAGMA table_info(t)",
        "PRAGMA journal_mode = WAL",
        "SELECT 'x' GLOB 'y'",
        "SELECT * FROM t INDEXED BY i",
        "SELECT sum(v) OVER (ROWS BETWEEN 1 PRECEDING AND CURRENT ROW EXCLUDE CURRENT ROW) FROM wt",
        "BEGIN; SELECT 1; COMMIT",
        "WITH w AS (SELECT 1) SELECT * FROM w",
    ] {
        match parse(sql) {
            Ok(b) => println!("OK   {sql}\n     => {}", b.render_compact()),
            Err(e) => println!("FAIL {sql}\n     => {e}"),
        }
    }
}
