//! 文本 IR（dendro.ir，spec 09）：v1 标量方言（printer/parser/verifier
//! 同文件，防漂移）。逻辑方言随执行层管线化落地。
//!
//! 逻辑计划 IR（plan/canonical/unparse）已迁移到 `dendro-sql`，此处
//! 仅做路径兼容导出，core 内既有 `crate::ir::plan::*` 调用点零改动。
pub mod text;

pub use dendro_sql::ir::{canonical, plan, unparse};

use crate::engine::{Database, Session};

/// 从 Database 解析的打印 lookup（EXPLAIN 用）
pub fn db_schema_lookup<'a>(
    db: &'a Database,
    sess: &'a Session,
) -> impl Fn(&str) -> Option<(Vec<String>, Vec<u16>)> + 'a {
    move |t: &str| {
        crate::sql::scan::resolve_table(db, &sess.branch, t)
            .ok()
            .map(|rc| {
                (
                    rc.0.columns.iter().map(|c| c.name.clone()).collect(),
                    rc.0.pk.clone(),
                )
            })
    }
}
