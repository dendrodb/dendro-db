//! 错误类型兼容层：SQL 前端错误已迁移到 `dendro-sql`。
//! 存储/IO 的 `From` 实现仍留在 core（`ObjError` 是本地类型）。
pub use dendro_sql::{Result, SqlError};

impl From<crate::objstore::ObjError> for SqlError {
    fn from(e: crate::objstore::ObjError) -> Self {
        SqlError::io(e.to_string())
    }
}
