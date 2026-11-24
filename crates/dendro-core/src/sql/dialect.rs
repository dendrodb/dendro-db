//! 方言档案的兼容导出：实现已迁移到 `dendro-sql`。
//! 保留 `crate::sql::dialect::*` 路径，core 内既有调用点零改动。
pub use dendro_sql::dialect::*;
