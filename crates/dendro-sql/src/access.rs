//! 语句访问模式分类与连接级只读门（网关模式·读写分离的输入侧闸口）。
//!
//! 网关对后台数据库维持多个连接，连接携带访问模式属性（[`AccessMode`]：
//! 只读 / 读写）。只读连接的输入侧在本 crate 完成**静态只读门**：
//! 解析后的语句批在任何校验/改写/发射之前过 [`check_access`]，写语句
//! 在触达后端之前被 25006 拒绝——逻辑读写分离（读批路由副本池、写批
//! 路由主库池）与"允许脏读"的部署形态因此成立。
//!
//! 分类合同（**fail-closed**）：
//! - 只有可静态证明只读的形态归 [`StmtClass::ReadOnly`]；`Utility`
//!   （管理/物理/脚本/未识别变体）在只读连接一律拒绝；
//! - **分类出事实，策略定放行**：`session_local` 标志（`CREATE TEMP
//!   TABLE` 等会话本地写）+ [`GatePolicy`] 旋钮——同一形态两种后端
//!   语义：MySQL 只读副本允许 temp DDL（binlog 忽略临时表），PG 连
//!   只读事务都拒绝 temp DDL。放行与否不能烘焙进类别；目标级判定
//!   （`INSERT INTO <临时表>`、temp 表上的 DDL）需会话 catalog，属
//!   G1 MetaProvider 的 Phase B；
//! - **可写 CTE**（`WITH w AS (INSERT ...) SELECT`）与嵌套任意深度的
//!   子查询 DML（`SetExpr::Insert/Update/Delete/Merge`）经 AST 全树
//!   走查判写——`SELECT` 形态不等于只读；
//! - `SELECT ... INTO` 判写、`COPY FROM` 判写、`COPY TO` 判读；
//!   `CALL`/存储过程副作用静态不可知，fail-closed 判写；
//! - `FOR UPDATE/SHARE`（锁读）保持 ReadOnly 类但置
//!   [`StatementClass::locking`]：只读门按 PG 语义拒绝（25006），
//!   路由侧据此固定到主库（副本无效）；
//! - `EXPLAIN`（无 ANALYZE）只规划不执行 → 只读；`EXPLAIN ANALYZE`
//!   实际执行内层语句 → 按内层语句分类。
//!
//! 事务与批语义：
//! - `TxnControl`（BEGIN/COMMIT/…）与 `SessionControl`（SET/…）不写
//!   数据，只读连接放行（对齐 PG：SET 允许出现在只读事务中）；PRAGMA
//!   同理（SQLite 驱动连接期探测的常用读形态）；
//! - **整批同门**：一个含写的批在只读连接整体拒绝；
//! - 读批路由谓词 [`is_read_only`] 比 [`check_access`] 更严：严格全
//!   ReadOnly 且无锁读——TxnControl/SessionControl 虽被门放行，但它们
//!   改变后端连接的会话/事务状态，混入读批会破坏副本路由的无状态性。
//!
//! 纵深防御：静态门是**快速失败与路由正确性**的闸口，不是安全边界
//! 本身——UDF 副作用、PRAGMA 物理形态等静态不可知面由后端兜底
//! （PG `default_transaction_read_only` / MySQL 只读账号 / dendro
//! `--read-only` 打开模式）。

use std::ops::ControlFlow;

use sqlparser::ast::{Query, SetExpr, Statement, Visit, Visitor};

use crate::error::{Result, SqlError};

/// 连接访问模式属性（网关连接层持有；本 crate 只定义判别口径）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessMode {
    /// 只读连接：仅放行 ReadOnly（非锁读）/ TxnControl / SessionControl
    ReadOnly,
    /// 读写连接：全部语句放行
    ReadWrite,
}

/// 语句类别（数据访问面的粗分类——门禁与路由的公共口径）
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StmtClass {
    /// 数据只读：SELECT/SHOW/EXPLAIN（无 ANALYZE）/COPY TO/FETCH 等
    ReadOnly,
    /// 数据写：INSERT/UPDATE/DELETE/MERGE/TRUNCATE/COPY FROM/可写 CTE/
    /// SELECT INTO/CALL（副作用不可知，fail-closed）
    Write,
    /// 模式写：CREATE*/ALTER*/DROP*/GRANT/REVOKE/COMMENT——只读连接拒绝
    Schema,
    /// 事务控制：BEGIN/COMMIT/ROLLBACK/SAVEPOINT/RELEASE——只读连接放行
    TxnControl,
    /// 会话控制：SET/RESET/USE/DISCARD/PRAGMA——改会话状态不写数据
    SessionControl,
    /// 管理/物理/脚本/未识别变体：ANALYZE/VACUUM/KILL/LOCK/NOTIFY/
    /// PREPARE/EXECUTE/脚本控制流等——fail-closed，只读连接拒绝
    Utility,
}

/// 分类结果：类别 + 事实标志。**分类只出事实，放行与否是策略**
/// （[`GatePolicy`]）——同一形态在不同后端语义不同：MySQL 只读副本
/// 允许临时表 DDL（binlog 忽略临时表），PG 连只读事务都拒绝 temp
/// DDL；"只读下 temp 是否放行"因此不能烘焙进类别，只能作旋钮。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatementClass {
    pub class: StmtClass,
    /// 含 `FOR UPDATE/SHARE`（`Query.locks` 非空，含嵌套子查询）：
    /// ReadOnly 类但只读门拒绝（PG 语义 25006）、路由须固定主库
    pub locking: bool,
    /// 写目标为会话本地（语法可判面：`CREATE TEMP TABLE`、MySQL
    /// `DROP TEMPORARY TABLE`）。**语法盲区（诚实记录）**：
    /// `INSERT/UPDATE/DELETE INTO <临时表>`、临时表上的 DDL/索引、
    /// SQLite `CREATE TEMP VIEW` 等目标级判定需要会话级 catalog，
    /// 属 G1 MetaProvider 的 Phase B——届时对目标表名解析后升级
    /// 此标志，门代码路径不变
    pub session_local: bool,
}

const READ_ONLY: StatementClass = StatementClass {
    class: StmtClass::ReadOnly,
    locking: false,
    session_local: false,
};
const WRITE: StatementClass = StatementClass {
    class: StmtClass::Write,
    locking: false,
    session_local: false,
};
const SCHEMA: StatementClass = StatementClass {
    class: StmtClass::Schema,
    locking: false,
    session_local: false,
};
const TXN: StatementClass = StatementClass {
    class: StmtClass::TxnControl,
    locking: false,
    session_local: false,
};
const SESSION: StatementClass = StatementClass {
    class: StmtClass::SessionControl,
    locking: false,
    session_local: false,
};
const UTILITY: StatementClass = StatementClass {
    class: StmtClass::Utility,
    locking: false,
    session_local: false,
};

fn schema_session_local() -> StatementClass {
    StatementClass {
        class: StmtClass::Schema,
        locking: false,
        session_local: true,
    }
}

/// 只读门的放行策略旋钮。分类出事实（[`StatementClass`]），策略定放行
/// ——两个标志位对应两种真实部署语义的**拆分**（PG 对二者的态度相反）：
///
/// - **PG 只读事务**：拒绝 temp DDL（`CREATE TEMP TABLE` → 25006），
///   但**允许写已存在的 temp 表**——`postgres()` = `{temp_ddl: false,
///   temp_dml: true}`；
/// - **MySQL 只读副本**：两者皆可（binlog 忽略临时表，副本数据面不变）
///   ——`mysql_replica()` = 全 true；
/// - 默认（全 false）= 最严合同：当前快门行为，零变化。
///
/// `allow_temp_dml` 只被 IR 门消费——AST 快门看不见目标作用域，**只拒
/// 不放**（快门合同不变）；IR 门凭 WriteTarget 的 SessionLocal 事实放行。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GatePolicy {
    /// Schema 类 temp 写（CREATE TEMP TABLE / DROP TEMPORARY TABLE /
    /// SELECT INTO TEMP——建表语义归此格）
    pub allow_temp_ddl: bool,
    /// 数据面 temp 写（INSERT/UPDATE/DELETE 已存在的 temp 表）——
    /// 仅 IR 门消费（需要 scope 事实）
    pub allow_temp_dml: bool,
}

impl GatePolicy {
    /// PG 只读事务语义：拒 temp DDL、允许写已有 temp 表
    pub fn postgres() -> Self {
        Self {
            allow_temp_ddl: false,
            allow_temp_dml: true,
        }
    }

    /// MySQL 只读副本语义：temp DDL/DML 皆可（binlog 忽略临时表）
    pub fn mysql_replica() -> Self {
        Self {
            allow_temp_ddl: true,
            allow_temp_dml: true,
        }
    }
}

/// Query 全树只读性走查。DML 只出现在两处 Query 内形态：body 的
/// `SetExpr::{Insert,Update,Delete,Merge}` 与 CTE body 的同款（PG
/// 语法仅允许 DML 入 WITH，不入 FROM——sqlparser 的 SetExpr 变体
/// 两者都建模，此处一律判写）。派生走查保证任意深度（派生表/
/// LATERAL/表达式子查询）的 Query 触发 [`Visitor::pre_visit_query`]，
/// 每个 Query 显式检查 body 与 CTE，不依赖 SetExpr 内层 Statement
/// 是否被派生走查覆盖。pipe 语法（`|>`）的读/写形态未建模，
/// fail-closed 判写。
#[derive(Default)]
struct Mutations {
    dml: bool,
    locking: bool,
}

impl Visitor for Mutations {
    type Break = ();
    fn pre_visit_query(&mut self, q: &Query) -> ControlFlow<()> {
        if !q.locks.is_empty() {
            self.locking = true;
        }
        if body_or_cte_mutates(q) || !q.pipe_operators.is_empty() {
            self.dml = true;
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }
}

/// 单条 Query 的 body/CTE 是否直接承载 DML（嵌套 Query 由走查递归）。
/// 0.62 的 [`Visitor`] 无语句级钩子，也不需要：DML 入树只经 Query
/// body 的 SetExpr 变体，每个被走查到的 Query 显式检查 body/CTE 即
/// 全覆盖。`Select.into`（SELECT ... INTO 建表）同在此列——只检查
/// 外层 SELECT 会漏掉派生表内的 SELECT INTO。
fn body_or_cte_mutates(q: &Query) -> bool {
    if q.with.as_ref().is_some_and(|w| {
        w.cte_tables.iter().any(|c| body_or_cte_mutates(&c.query))
    }) {
        return true;
    }
    match &*q.body {
        SetExpr::Select(sel) => sel.into.is_some(),
        SetExpr::Insert(_) | SetExpr::Update(_) | SetExpr::Delete(_) | SetExpr::Merge(_) => true,
        _ => false,
    }
}

/// 只读分类的 Query 路径：全树走查 DML/锁读
fn classify_query(q: &Query) -> StatementClass {
    let mut m = Mutations::default();
    let _ = q.visit(&mut m);
    if m.dml {
        return WRITE;
    }
    StatementClass {
        class: StmtClass::ReadOnly,
        locking: m.locking,
        session_local: false,
    }
}

/// 单语句分类。fail-closed：未识别变体归 [`StmtClass::Utility`]。
pub fn classify_statement(stmt: &Statement) -> StatementClass {
    match stmt {
        // 数据只读
        Statement::Query(_) | Statement::ExplainTable { .. } => match stmt {
            Statement::Query(q) => classify_query(q),
            _ => READ_ONLY,
        },
        Statement::Explain { analyze, statement, .. } => {
            // 无 ANALYZE 只规划不执行 → 只读；ANALYZE 实际执行 → 按内层
            if *analyze {
                classify_statement(statement)
            } else {
                READ_ONLY
            }
        }
        Statement::Copy { to, .. } => {
            if *to {
                READ_ONLY
            } else {
                WRITE
            }
        }
        // SHOW 族（MySQL/SQLite 元数据探测）
        Statement::ShowVariable { .. }
        | Statement::ShowVariables { .. }
        | Statement::ShowStatus { .. }
        | Statement::ShowColumns { .. }
        | Statement::ShowTables { .. }
        | Statement::ShowViews { .. }
        | Statement::ShowCreate { .. }
        | Statement::ShowFunctions { .. }
        | Statement::ShowProcessList { .. }
        | Statement::ShowSchemas { .. }
        | Statement::ShowDatabases { .. }
        | Statement::ShowCatalogs { .. }
        | Statement::ShowCharset { .. }
        | Statement::ShowObjects { .. }
        | Statement::ShowCollation { .. } => READ_ONLY,
        // 游标读生命周期（声明/打开/关闭/取数——数据面只读）
        Statement::Fetch { .. } | Statement::Open { .. } | Statement::Close { .. } => READ_ONLY,
        // 数据写
        Statement::Insert { .. }
        | Statement::Update { .. }
        | Statement::Delete(_)
        | Statement::Merge { .. }
        | Statement::Truncate { .. }
        | Statement::Call { .. }
        | Statement::LoadData { .. }
        | Statement::CopyIntoSnowflake { .. } => WRITE,
        // 事务控制
        Statement::StartTransaction { .. }
        | Statement::Commit { .. }
        | Statement::Rollback { .. }
        | Statement::Savepoint { .. }
        | Statement::ReleaseSavepoint { .. } => TXN,
        // 会话控制
        Statement::Set { .. }
        | Statement::Reset { .. }
        | Statement::Use { .. }
        | Statement::Discard { .. }
        | Statement::Pragma { .. }
        | Statement::AttachDatabase { .. }
        | Statement::AttachDuckDBDatabase { .. }
        | Statement::DetachDuckDBDatabase { .. }
        | Statement::AlterSession { .. } => SESSION,
        // 模式写（DDL/权限/用户/注释）；temp 形态单独出 session_local
        // 事实标志（放行与否归 GatePolicy——PG 拒绝 / MySQL 副本允许）
        Statement::CreateTable(ct) => {
            if ct.temporary {
                schema_session_local()
            } else {
                SCHEMA
            }
        }
        Statement::Drop { temporary, .. } => {
            if *temporary {
                // MySQL `DROP TEMPORARY TABLE`（非 MySQL 方言恒 false）
                schema_session_local()
            } else {
                SCHEMA
            }
        }
        Statement::CreateView { .. }
        | Statement::CreateVirtualTable { .. }
        | Statement::CreateIndex { .. }
        | Statement::CreateSchema { .. }
        | Statement::CreateDatabase { .. }
        | Statement::CreateRole { .. }
        | Statement::CreateUser { .. }
        | Statement::CreateFunction { .. }
        | Statement::CreateProcedure { .. }
        | Statement::CreateTrigger { .. }
        | Statement::CreateMacro { .. }
        | Statement::CreateStage { .. }
        | Statement::CreateSequence { .. }
        | Statement::CreateDomain { .. }
        | Statement::CreateType { .. }
        | Statement::CreatePolicy { .. }
        | Statement::CreateSecret { .. }
        | Statement::CreateServer { .. }
        | Statement::CreateConnector { .. }
        | Statement::CreateCollation { .. }
        | Statement::CreateExtension { .. }
        | Statement::CreateOperator { .. }
        | Statement::CreateOperatorFamily { .. }
        | Statement::CreateOperatorClass { .. }
        | Statement::AlterTable { .. }
        | Statement::AlterSchema { .. }
        | Statement::AlterIndex { .. }
        | Statement::AlterView { .. }
        | Statement::AlterFunction { .. }
        | Statement::AlterType { .. }
        | Statement::AlterCollation { .. }
        | Statement::AlterOperator { .. }
        | Statement::AlterOperatorFamily { .. }
        | Statement::AlterOperatorClass { .. }
        | Statement::AlterRole { .. }
        | Statement::AlterPolicy { .. }
        | Statement::AlterConnector { .. }
        | Statement::AlterUser { .. }
        | Statement::DropFunction { .. }
        | Statement::DropDomain { .. }
        | Statement::DropProcedure { .. }
        | Statement::DropSecret { .. }
        | Statement::DropPolicy { .. }
        | Statement::DropConnector { .. }
        | Statement::DropExtension { .. }
        | Statement::DropOperator { .. }
        | Statement::DropOperatorFamily { .. }
        | Statement::DropOperatorClass { .. }
        | Statement::DropTrigger { .. }
        | Statement::RenameTable { .. }
        | Statement::Comment { .. }
        | Statement::Grant { .. }
        | Statement::Deny { .. }
        | Statement::Revoke { .. } => SCHEMA,
        // 其余：管理/物理/脚本/未识别——fail-closed
        _ => UTILITY,
    }
}

/// 连接访问模式门：**整批同门**，默认 [`GatePolicy`]（PG 语义）。
/// 只读模式放行 ReadOnly（非锁读）/ TxnControl / SessionControl；
/// 其余 25006 拒绝（对齐 PG "cannot execute … in a read-only
/// transaction"）。
pub fn check_access(stmts: &[Statement], mode: AccessMode) -> Result<()> {
    check_access_policy(stmts, mode, &GatePolicy::default())
}

/// 同 [`check_access`]，显式携带放行策略（MySQL 只读副本语义等）。
pub fn check_access_policy(
    stmts: &[Statement],
    mode: AccessMode,
    policy: &GatePolicy,
) -> Result<()> {
    if mode == AccessMode::ReadWrite {
        return Ok(());
    }
    for stmt in stmts {
        let c = classify_statement(stmt);
        let allowed = !c.locking
            && match c.class {
                StmtClass::ReadOnly | StmtClass::TxnControl | StmtClass::SessionControl => true,
                StmtClass::Schema => c.session_local && policy.allow_temp_ddl,
                StmtClass::Write | StmtClass::Utility => false,
            };
        if !allowed {
            let kind = if c.locking {
                "SELECT FOR UPDATE".to_string()
            } else {
                first_keyword(stmt)
            };
            return Err(SqlError::new(
                "25006",
                format!("cannot execute {kind} in a read-only connection"),
            ));
        }
    }
    Ok(())
}

/// 读批路由谓词（读写分离）：**严格全 ReadOnly 且无锁读**才可发往
/// 副本池。比 [`check_access`] 更严——TxnControl/SessionControl 虽被
/// 门放行，但改变后端连接的会话/事务状态，混入读批会破坏副本路由的
/// 无状态性。
pub fn is_read_only(stmts: &[Statement]) -> bool {
    stmts.iter().all(|s| {
        let c = classify_statement(s);
        c.class == StmtClass::ReadOnly && !c.locking
    })
}

/// 错误消息用的语句首个关键字（"INSERT"/"CREATE"/…）
fn first_keyword(stmt: &Statement) -> String {
    stmt.to_string()
        .split_whitespace()
        .next()
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphabetic()).to_ascii_uppercase())
        .filter(|w| !w.is_empty())
        .unwrap_or_else(|| "STATEMENT".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialect::SqlDialect;
    use crate::parse::parse_batch;

    fn parse(sql: &str, d: SqlDialect) -> Vec<Statement> {
        parse_batch(sql, d).unwrap()
    }

    #[test]
    fn plain_reads_are_read_only() {
        for sql in [
            "SELECT id FROM orders WHERE total > 10",
            "SELECT id FROM a UNION SELECT id FROM b",
            "SHOW TABLES",
            "SHOW VARIABLES",
            "EXPLAIN SELECT * FROM t",
            "EXPLAIN t",
            "COPY t TO '/tmp/x.csv' (FORMAT csv)",
            "FETCH 10 FROM c",
        ] {
            let d = match sql {
                // ExplainTable（EXPLAIN tbl_name）是 MySQL 形态
                "EXPLAIN t" | "SHOW TABLES" | "SHOW VARIABLES" => SqlDialect::MySql,
                _ => SqlDialect::Pg,
            };
            assert!(is_read_only(&parse(sql, d)), "{sql}");
            assert!(check_access(&parse(sql, d), AccessMode::ReadOnly).is_ok(), "{sql}");
        }
        // PRAGMA：会话控制面——只读门放行（SQLite 驱动连接期探测的常用
        // 形态），但不作读批路由（与 SET 同组）
        let stmts = parse("PRAGMA journal_mode", SqlDialect::Sqlite);
        assert!(check_access(&stmts, AccessMode::ReadOnly).is_ok());
        assert!(!is_read_only(&stmts));
    }

    #[test]
    fn writes_rejected_on_read_only() {
        for sql in [
            "INSERT INTO t VALUES (1)",
            "UPDATE t SET v = 2",
            "DELETE FROM t WHERE id = 1",
            "TRUNCATE TABLE t",
            "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN UPDATE SET v = 1",
            "COPY t FROM '/tmp/x.csv'",
            "CALL do_stuff()",
        ] {
            let stmts = parse(sql, SqlDialect::Pg);
            assert_eq!(classify_statement(&stmts[0]).class, StmtClass::Write, "{sql}");
            let err = check_access(&stmts, AccessMode::ReadOnly).unwrap_err();
            assert_eq!(err.state, "25006", "{sql}: {err}");
            assert!(check_access(&stmts, AccessMode::ReadWrite).is_ok(), "{sql}");
        }
    }

    #[test]
    fn schema_rejected_on_read_only() {
        for sql in [
            "CREATE TABLE t (id INT)",
            "CREATE INDEX i ON t (v)",
            "DROP TABLE t",
            "ALTER TABLE t ADD COLUMN x INT",
            "GRANT SELECT ON t TO role1",
        ] {
            let stmts = parse(sql, SqlDialect::Pg);
            assert_eq!(classify_statement(&stmts[0]).class, StmtClass::Schema, "{sql}");
            assert!(check_access(&stmts, AccessMode::ReadOnly).is_err(), "{sql}");
        }
    }

    /// 可写 CTE：SELECT 形态 ≠ 只读（PG 语法，DML 只入 WITH）
    #[test]
    fn writable_cte_is_write() {
        let stmts = parse(
            "WITH w AS (INSERT INTO t SELECT id FROM s RETURNING id) SELECT * FROM w",
            SqlDialect::Pg,
        );
        assert_eq!(classify_statement(&stmts[0]).class, StmtClass::Write);
        assert!(check_access(&stmts, AccessMode::ReadOnly).is_err());
    }

    /// 嵌套任意深度：表达式子查询里的可写 CTE 同样判写
    #[test]
    fn nested_writable_cte_is_write() {
        let stmts = parse(
            "SELECT * FROM t WHERE EXISTS (WITH w AS (DELETE FROM s RETURNING 1) SELECT 1 FROM w)",
            SqlDialect::Pg,
        );
        assert_eq!(classify_statement(&stmts[0]).class, StmtClass::Write);
    }

    /// SELECT INTO 建新表 = 写；SELECT FOR UPDATE = 只读但锁读
    #[test]
    fn select_into_writes_and_for_update_locks() {
        let stmts = parse("SELECT * INTO t2 FROM t", SqlDialect::Pg);
        assert_eq!(classify_statement(&stmts[0]).class, StmtClass::Write);

        let stmts = parse("SELECT * FROM t FOR UPDATE", SqlDialect::Pg);
        let c = classify_statement(&stmts[0]);
        assert_eq!(c.class, StmtClass::ReadOnly);
        assert!(c.locking);
        assert!(!is_read_only(&stmts));
        let err = check_access(&stmts, AccessMode::ReadOnly).unwrap_err();
        assert!(err.message.contains("SELECT FOR UPDATE"), "{err}");
    }

    /// EXPLAIN（无 ANALYZE）只读；EXPLAIN ANALYZE 按内层语句分类
    #[test]
    fn explain_follows_inner_statement() {
        let stmts = parse("EXPLAIN INSERT INTO t VALUES (1)", SqlDialect::Pg);
        assert_eq!(classify_statement(&stmts[0]).class, StmtClass::ReadOnly);

        let stmts = parse("EXPLAIN ANALYZE INSERT INTO t VALUES (1)", SqlDialect::Pg);
        assert_eq!(classify_statement(&stmts[0]).class, StmtClass::Write);
    }

    /// 整批同门 + 混合批拒绝；txn/session 控制语句门放行但不作读批路由
    #[test]
    fn batch_gate_and_routing_predicate() {
        let stmts = parse("SELECT 1; DROP TABLE t", SqlDialect::Pg);
        assert!(check_access(&stmts, AccessMode::ReadOnly).is_err());
        assert!(!is_read_only(&stmts));

        let stmts = parse("BEGIN; SELECT 1; COMMIT", SqlDialect::Pg);
        assert!(check_access(&stmts, AccessMode::ReadOnly).is_ok());
        assert!(!is_read_only(&stmts), "txn 控制混入 → 不作读批路由");

        let stmts = parse("SET statement_timeout = '5s'; SELECT 1", SqlDialect::Pg);
        assert!(check_access(&stmts, AccessMode::ReadOnly).is_ok());
        assert!(!is_read_only(&stmts));

        let stmts = parse("SELECT 1; SELECT 2", SqlDialect::Pg);
        assert!(is_read_only(&stmts));
    }

    /// temp DDL：分类出 session_local 事实标志，放行与否是策略——
    /// 默认最严合同拒绝；mysql_replica() 语义（allow_temp_ddl）放行
    #[test]
    fn session_local_ddl_is_policy_decided() {
        let stmts = parse("CREATE TEMP TABLE scratch (id INT)", SqlDialect::Pg);
        let c = classify_statement(&stmts[0]);
        assert_eq!(c.class, StmtClass::Schema);
        assert!(c.session_local, "{c:?}");
        // 默认（PG 语义）：拒绝
        assert!(check_access(&stmts, AccessMode::ReadOnly).is_err());
        // MySQL 副本语义：放行——但仍不作读批路由（它仍是写）
        let policy = GatePolicy {
            allow_temp_ddl: true,
            allow_temp_dml: true,
        };
        assert!(check_access_policy(&stmts, AccessMode::ReadOnly, &policy).is_ok());
        assert!(!is_read_only(&stmts));

        // 非 temp 建表：任何策略下都拒绝
        let stmts = parse("CREATE TABLE t (id INT)", SqlDialect::Pg);
        assert!(!classify_statement(&stmts[0]).session_local);
        assert!(check_access_policy(&stmts, AccessMode::ReadOnly, &policy).is_err());

        // MySQL `DROP TEMPORARY TABLE`：session_local
        let stmts = parse("DROP TEMPORARY TABLE scratch", SqlDialect::MySql);
        assert!(classify_statement(&stmts[0]).session_local, "{:?}", classify_statement(&stmts[0]));
        assert!(check_access_policy(&stmts, AccessMode::ReadOnly, &policy).is_ok());
    }

    /// 未识别/管理变体 fail-closed：Utility 只读拒绝
    #[test]
    fn utility_is_fail_closed() {
        for sql in ["VACUUM t", "ANALYZE t", "LISTEN ch", "PREPARE p AS SELECT 1"] {
            let stmts = parse(sql, SqlDialect::Pg);
            assert_eq!(classify_statement(&stmts[0]).class, StmtClass::Utility, "{sql}");
            assert!(check_access(&stmts, AccessMode::ReadOnly).is_err(), "{sql}");
        }
    }
}
