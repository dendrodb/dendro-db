//! SQL 层：sqlparser 解析（PG/MySQL 双方言）→ 分发执行（SPEC 07）。
//! v1 执行器为行式（SqlValue），列式 AP 扫描在 dendro-columnar。
#![allow(clippy::type_complexity)]

pub mod agg;
pub mod ddl;
pub use ddl::in_open_quote;
pub mod expr;
pub mod optimize;
pub mod scan;
pub mod shapecache;

use crate::engine::{commit_tx, Database, Prepared, Session};
use crate::error::{Result, SqlError};
use crate::types::{ColType, ColumnMeta, Output, RecordSet, SqlValue};
use sqlparser::ast::{Statement, Value as PV};
use std::sync::Arc;

/// 方言访问口（档案分派见 [`dialect::SqlDialect::profile`]）
impl Session {
    pub fn dialect(&self) -> SqlDialect {
        self.dialect
    }
}

// Session 增加字段（通过在 engine.rs 定义处扩展）；这里用独立实现块无法加字段，
// 因此字段直接在 engine.rs 的 Session 定义里（见 engine.rs）。

/// 投影列名兜底（聚合等表达式的紧凑文本）
pub fn agg_display(e: &sqlparser::ast::Expr) -> String {
    e.to_string()
}

/// 计划缓存总上限（每库）；分 16 桶后每桶 256——S-3 有界性不变
const PLAN_CACHE_CAP: usize = 4096;
const PLAN_CACHE_SHARD_CAP: usize = PLAN_CACHE_CAP / 16;

pub use dendro_sql::{parse_batch, parse_only, split_statements};

/// v2b B1：标量层步列表（编译 + eval_row）。compile-or-fallback 合同。
pub mod dialect;
/// v2c-1：coverage 派发器（扫描路径选择的纯函数化 + force_source）。
pub mod dispatch;
pub mod privs;
pub mod scalar;
pub mod stats;

pub use dialect::{DialectProfile, SqlDialect};

/// 多语句批量执行
pub(crate) fn exec_batch(db: &Database, sess: &mut Session, sql: &str) -> Result<Vec<Output>> {
    // PG 语义：失败事务内只允许 ROLLBACK（25P02）
    if sess.failed_txn {
        let up = sql.trim_start().to_ascii_uppercase();
        if !up.starts_with("ROLLBACK") && !up.starts_with("COMMIT") {
            return Err(SqlError::new(
                "25P02",
                "current transaction is aborted, commands ignored until end of transaction block",
            ));
        }
    }
    let mut outs = Vec::new();
    // 语句级 resolve 记忆化（perf 框架实测 8 次/点查 → 1 次）
    let _resolve_memo = scan::resolve_memo_guard();
    let _t_split = crate::perf::enter(crate::perf::Stage::BatchSplit);
    let stmts_split = split_statements(sql);
    crate::perf::exit(crate::perf::Stage::BatchSplit, _t_split);
    for raw in stmts_split {
        if branch_sql_kind(&raw).is_some() {
            let out = exec_branch_statement(db, sess, &raw)?;
            outs.extend(out);
            continue;
        }
        // SAP 式扩展层语句（同 branch 的字符串拦截模式——sqlparser 无
        // 此方言形态）
        if let Some(op) = ddl::extension_sql_kind(&raw) {
            let out = ddl::exec_extension_statement(db, sess, op)?;
            outs.extend(out);
            continue;
        }
        if let Some(out) = exec_cursor_statement(db, sess, &raw)? {
            outs.extend(out);
            continue;
        }
        let _t_plan_cache = crate::perf::enter(crate::perf::Stage::PlanCache);
        // P2-6 v2a 计划缓存：hash(SQL)+dialect → 已解析 AST。
        // 命中时 clone（Statement 结构性拷贝 << tokenize+parse 微秒级开销）。
        // 注意：guard 必须显式落语句——if-let 审视位的临时 guard 活到
        // 整个 if/else 结束，miss 分支里再 lock() 就是自死锁（已复现）。
        let stmts = {
            let key = xxhash_rust::xxh3::xxh3_64(raw.as_bytes())
                ^ (sess.dialect as usize as u64).rotate_left(32);
            crate::perf::exit(crate::perf::Stage::PlanCache, _t_plan_cache);
            let _t_parse = crate::perf::enter(crate::perf::Stage::Parse);
            let shard = db.plan_shard(key);
            let hit = shard.lock().get(&key).cloned();
            match hit {
                Some(cached) => {
                    drop(_t_parse);
                    cached.as_ref().clone()
                }
                None => {
                    // 形状缓存（literal 模板化自动 prepare）：唯一文本
                    // 的模板命中免 tokenize+parse，走 prepare 同一
                    // 代入机制。模板不适用/解析失败 → fail-open 全量
                    if let Some((key, tmpl, lits)) =
                        crate::sql::shapecache::parse_or_get(&raw, sess.dialect)?
                    {
                        drop(_t_parse);
                        // 会话工作副本：免每执行一次 AST 深克隆。
                        // 借用冲突解法：先克隆工作副本接管（HashMap
                        // move 出来，执行后放回——单语句内无重入）
                        let mut working = std::mem::take(&mut sess.shape_working);
                        let r = crate::sql::shapecache::exec_shape(
                            key, &tmpl, &lits, &mut working, |stmt| {
                                let _t_exec = crate::perf::enter(crate::perf::Stage::Exec);
                                let r = exec_statement(db, sess, stmt);
                                crate::perf::exit(crate::perf::Stage::Exec, _t_exec);
                                r
                            },
                        );
                        sess.shape_working = working;
                        let out = r?;
                        if let Some(o) = out {
                            outs.push(o);
                        }
                        continue;
                    }
                    let parsed = {
                        let _g = crate::perf::scope(crate::perf::Stage::Parse);
                        parse_batch(&raw, sess.dialect)?
                    };
                    drop(_t_parse);
                    let mut cache = shard.lock();
                    // 有界缓存（S-3 同源，分桶后按桶清）：拼接字面量的海量
                    // 唯一 SQL（未参数化客户端）只冲垮自己的桶（Q15——
                    // 全局 clear 会连带清空全体会话的计划）。
                    if cache.len() >= PLAN_CACHE_SHARD_CAP {
                        cache.clear();
                    }
                    cache.insert(key, Arc::new(parsed.clone()));
                    parsed
                }
            }
        };
        if stmts.is_empty() {
            continue;
        }
        for stmt in stmts {
            let _t_exec = crate::perf::enter(crate::perf::Stage::Exec);
            let r = exec_statement(db, sess, &stmt);
            crate::perf::exit(crate::perf::Stage::Exec, _t_exec);
            let out = r?;
            if let Some(o) = out {
                outs.push(o);
            }
        }
    }
    Ok(outs)
}

/// 粗分割（sqlparser 也可做，但分支语句要先拦截；sqlparser 分割对自定义语法报错）


#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum BranchKind {
    Create,
    Drop,
    Use,
    Show,
    Merge,
    Checkpoint,
    /// REOPEN BRANCH <name>——毒化写者的 SQL 级恢复入口（第六轮 P1：
    /// reopen_branch 此前零调用方，40003 指引的操作对 SQL 客户端不存在）
    Reopen,
}

pub(crate) fn kind_name(k: BranchKind) -> &'static str {
    match k {
        BranchKind::Create => "CREATE BRANCH",
        BranchKind::Drop => "DROP BRANCH",
        BranchKind::Use => "USE BRANCH",
        BranchKind::Show => "SHOW BRANCHES",
        BranchKind::Merge => "MERGE BRANCH",
        BranchKind::Checkpoint => "CHECKPOINT",
        BranchKind::Reopen => "REOPEN BRANCH",
    }
}

fn branch_sql_kind(sql: &str) -> Option<BranchKind> {
    let up = top_keyword(sql);
    match up.as_str() {
        "CREATE BRANCH" => Some(BranchKind::Create),
        "DROP BRANCH" => Some(BranchKind::Drop),
        "USE BRANCH" => Some(BranchKind::Use),
        "SHOW BRANCHES" => Some(BranchKind::Show),
        "MERGE BRANCH" => Some(BranchKind::Merge),
        "CHECKPOINT" => Some(BranchKind::Checkpoint),
        "REOPEN BRANCH" => Some(BranchKind::Reopen),
        _ => None,
    }
}

/// 提取语句前两个大写关键词（忽略注释/空白）
fn top_keyword(sql: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    for tok in sql.split(|c: char| c.is_whitespace()) {
        let t = tok.trim_matches(|c: char| c == '(' || c == ')' || c == ';');
        if t.is_empty() {
            continue;
        }
        words.push(t.to_ascii_uppercase());
        if words.len() == 2 {
            break;
        }
    }
    words.join(" ")
}

fn exec_branch_statement(db: &Database, sess: &mut Session, sql: &str) -> Result<Vec<Output>> {
    // 事务内拒绝会自伤/破坏隔离的分支语句（第九轮 R9-2）：CHECKPOINT 推进
    // covered_min → 本事务提交撞 Q-9 40001；CREATE/DROP/MERGE/REOPEN 是
    // catalog 写且不可回滚（Q-10 事务化前的保守口径）
    if sess.txn.is_some() {
        if let Some(kind) = branch_sql_kind(sql) {
            // SHOW BRANCHES 只读，事务内放行（第十一轮收口：第十轮声称已做
            // 实际未落地——回归 sql_semantics::r10_show_branches_allowed_and_snapshot_lifecycle）
            if !matches!(kind, BranchKind::Show) {
                return Err(SqlError::new(
                    "25001",
                    format!("cannot execute {} inside a transaction", kind_name(kind)),
                ));
            }
        }
    }
    let kind = branch_sql_kind(sql).unwrap();
    let ddl = crate::versioned::Versioned::new(db.store.clone());
    match kind {
        BranchKind::Use => {
            if sess.txn.is_some() {
                return Err(SqlError::new(
                    "25001",
                    "cannot switch branch inside a transaction",
                ));
            }
            let name = parse_ident_after(sql, "USE BRANCH")?;
            // 确认存在
            db.branch(&name)?;
            sess.branch = name;
            Ok(vec![Output::Command {
                tag: "USE".into(),
                affected: 0,
            }])
        }
        BranchKind::Create => {
            // CREATE BRANCH [IF NOT EXISTS] name [FROM src]（SPEC 03 §5）
            let text = skip_keyword(sql, "CREATE BRANCH");
            let upper = text.trim_start().to_ascii_uppercase();
            let if_not_exists = upper.starts_with("IF NOT EXISTS");
            let text = if if_not_exists {
                text.trim_start()[13..].to_string()
            } else {
                text
            };
            let (name, rest) = split_ident(&text);
            let src = match rest.trim_start().strip_prefix("FROM") {
                Some(after) => split_ident(after).0,
                None => "main".to_string(),
            };
            if db.branch_exists(&name) {
                if if_not_exists {
                    return Ok(vec![Output::Command {
                        tag: "CREATE BRANCH".into(),
                        affected: 0,
                    }]);
                }
                return Err(SqlError::duplicate_table(format!(
                    "branch \"{name}\" already exists"
                )));
            }
            db.create_branch(&name, &src)?;
            Ok(vec![Output::Command {
                tag: "CREATE BRANCH".into(),
                affected: 0,
            }])
        }
        BranchKind::Drop => {
            let text = skip_keyword(sql, "DROP BRANCH");
            let if_exists = text
                .trim_start()
                .to_ascii_uppercase()
                .starts_with("IF EXISTS");
            let text = if if_exists {
                text.trim_start()[9..].to_string()
            } else {
                text
            };
            let (name, _) = split_ident(&text);
            if name == "main" {
                return Err(SqlError::not_supported("cannot drop branch \"main\""));
            }
            let exists = db.manifest().manifest.refs.contains_key(&name);
            if !exists {
                if if_exists {
                    return Ok(vec![Output::Command {
                        tag: "DROP BRANCH".into(),
                        affected: 0,
                    }]);
                }
                return Err(SqlError::undefined_branch(format!(
                    "branch \"{name}\" does not exist"
                )));
            }
            let b = db.branch(&name)?;
            b.wal.close();
            // 分支私有对象墓碑化（S-2：此前 DROP 永久泄漏 WAL 段与 fence 对象）。
            // 树 chunk 为跨分支共享内容寻址，不可删（GC 定案 §4.4）。
            db.update_manifest(|m| {
                m.refs.remove(&name);
                let now = crate::engine::now_ms();
                // WAL：全部 epoch 的现存段（低频路径，允许 LIST）
                let mut paths = db
                    .obj
                    .list_prefix(&format!("wal/{name}/"))
                    .unwrap_or_default();
                paths.extend(
                    db.obj
                        .list_prefix(&format!("fence/{name}/"))
                        .unwrap_or_default(),
                );
                for p in paths {
                    if !m.tombstones.iter().any(|t| t.path == p) {
                        m.tombstones.push(crate::objstore::manifest::Tombstone {
                            path: p,
                            at_ms: now,
                        });
                    }
                }
                Ok(true)
            })?;
            db.remove_branch_runtime(&name);
            db.gc_sweep().ok();
            Ok(vec![Output::Command {
                tag: "DROP BRANCH".into(),
                affected: 0,
            }])
        }
        BranchKind::Show => {
            let names: Vec<String> = db.manifest().manifest.refs.keys().cloned().collect();
            let mut rows = Vec::new();
            for n in names {
                let h = db.manifest().manifest.refs[&n].clone();
                rows.push(vec![
                    SqlValue::Utf8(n),
                    SqlValue::Utf8(h.commit.clone().unwrap_or_default()),
                    h.parent.map(SqlValue::Utf8).unwrap_or(SqlValue::Null),
                ]);
            }
            Ok(vec![Output::Rows(make_record_set(
                &["branch", "commit", "parent"],
                &[ColType::Utf8, ColType::Utf8, ColType::Utf8],
                rows,
            ))])
        }
        BranchKind::Merge => {
            // MERGE BRANCH src INTO dst
            let text = skip_keyword(sql, "MERGE BRANCH");
            let (src, rest) = split_ident(&text);
            let after = match rest.trim_start().strip_prefix("INTO") {
                Some(a) => a,
                None => return Err(SqlError::syntax("expected INTO in MERGE BRANCH")),
            };
            let (dst, _) = split_ident(after);
            let summary = db.merge_branches(&src, &dst)?;
            Ok(vec![Output::Command {
                tag: format!("MERGE {summary}"),
                affected: 0,
            }])
        }
        BranchKind::Checkpoint => {
            let name = sess.branch.clone();
            db.checkpoint_branch(&name)?;
            Ok(vec![Output::Command {
                tag: "CHECKPOINT".into(),
                affected: 0,
            }])
        }
        BranchKind::Reopen => {
            // REOPEN BRANCH [name]：缺省 = 当前分支
            let text = skip_keyword(sql, "REOPEN BRANCH");
            let name = text
                .split(|c: char| c.is_whitespace() || c == ';')
                .find(|t| !t.is_empty())
                .map(|t| t.to_string())
                .unwrap_or_else(|| sess.branch.clone());
            db.reopen_branch(&name)?;
            Ok(vec![Output::Command {
                tag: "REOPEN".into(),
                affected: 0,
            }])
        }
    }
    .inspect(|_outs| {
        let _ = &ddl;
    })
}

fn skip_keyword(sql: &str, kw: &str) -> String {
    let idx = sql
        .to_ascii_uppercase()
        .find(kw)
        .map(|i| i + kw.len())
        .unwrap_or(0);
    sql[idx..].to_string()
}

fn parse_ident_after(sql: &str, kw: &str) -> Result<String> {
    let text = skip_keyword(sql, kw);
    Ok(split_ident(&text).0)
}

/// 取第一个标识符（引号感知），返回 (标识符, 余下文本)
fn split_ident(s: &str) -> (String, String) {
    let t = s.trim_start();
    if let Some(rest) = t.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return (rest[..end].to_string(), rest[end + 1..].to_string());
        }
    }
    if let Some(rest) = t.strip_prefix('`') {
        if let Some(end) = rest.find('`') {
            return (rest[..end].to_string(), rest[end + 1..].to_string());
        }
    }
    let end = t
        .find(|c: char| c.is_whitespace() || c == ';' || c == '(')
        .unwrap_or(t.len());
    (t[..end].to_string(), t[end..].to_string())
}

/// 统一结果集构造
pub(crate) fn make_record_set(
    names: &[&str],
    tys: &[ColType],
    rows: Vec<Vec<SqlValue>>,
) -> RecordSet {
    let columns: Vec<ColumnMeta> = names
        .iter()
        .zip(tys)
        .map(|(n, t)| ColumnMeta {
            name: n.to_string(),
            ty: *t,
        })
        .collect();
    scan::rows_to_record_set(&columns, rows)
}

/// DDL 判定（Q-10：显式事务内拒绝的 catalog 写集合）
fn is_ddl(stmt: &Statement) -> bool {
    matches!(
        stmt,
        Statement::CreateTable { .. }
            | Statement::CreateIndex { .. }
            | Statement::AlterTable { .. }
            | Statement::Drop { .. }
            | Statement::Truncate { .. } // 第二十轮 R20-1：truncate_impl 同样 catalog_commit
            | Statement::Analyze { .. } // ANALYZE 写 catalog（stats_addr）
            | Statement::CreateView { .. } // 第二十一轮 R21-16：CREATE VIEW 也是 catalog 写
            | Statement::Grant { .. } // S-4：GRANT 也是 catalog 写（同 Q-10 口径）
            | Statement::Revoke { .. }
    )
}

/// 单语句执行；None = 无输出（如空事务语句内部处理）
pub(crate) fn exec_statement(
    db: &Database,
    sess: &mut Session,
    stmt: &Statement,
) -> Result<Option<Output>> {
    // Q-10（保守口径）：显式事务内拒绝 DDL——catalog 写不经事务写集，
    // 立即生效且 ROLLBACK 不可撤销（第十八轮 R18-2 实证可见性漂移）。
    // v2 事务化 catalog 后放开。
    if sess.txn.is_some() && is_ddl(&stmt) {
        return Err(SqlError::new(
            "25001",
            "transactional DDL not supported: run DDL outside explicit transactions",
        ));
    }
    // S-4（方向4）：语句权限门——单点走查（超户/owner 直通，ACL 位判定）
    privs::enforce(db, sess, &stmt)?;
    match stmt {
        Statement::StartTransaction { .. } => {
            if sess.txn.is_some() {
                return Err(SqlError::new("25001", "transaction already active"));
            }
            let b = db.branch(&sess.branch)?;
            // 持 commit_mu 完成"取快照 + 注册"（第十轮 P10-3 竞态修复）：
            // 否则 checkpoint 可能在两步之间判空并截断，冻结读被击穿
            let _g = b.commit_mu.lock();
            let snapshot = b.snapshot();
            // 注册活跃快照（第九轮 R9-1）：checkpoint 的截断水位尊重本事务
            b.active_snaps
                .lock()
                .entry(snapshot)
                .and_modify(|c| *c += 1)
                .or_insert(1);
            let mut txn = crate::memtx::Txn::new(snapshot);
            // 冻结 catalog 根（第七轮 R7-3）：显式事务内的树读以 BEGIN 时的
            // 根为准——否则 overlay 按 BEGIN 快照、树按当前 head，同一 count(*)
            // 会随 checkpoint 推进在事务内翻转
            txn.head_root = b.head.load_full().as_ref().as_ref().map(|c| c.root);
            txn.explicit = true;
            sess.txn = Some(txn);
            drop(_g);
            Ok(Some(Output::Command {
                tag: "BEGIN".into(),
                affected: 0,
            }))
        }
        Statement::Commit { .. } => {
            // PG 语义：aborted 事务上的 COMMIT = 丢弃并回报 ROLLBACK
            //（否则 25P02 门可被绕过：失败后 COMMIT 私运半截写集）
            if sess.failed_txn {
                if let Some(t) = sess.txn.take() {
                    sess.unregister_snapshot(&t.snapshot);
                }
                sess.failed_txn = false;
                return Ok(Some(Output::Command {
                    tag: "ROLLBACK".into(),
                    affected: 0,
                }));
            }
            let t = sess
                .txn
                .take()
                .ok_or_else(|| SqlError::new("25P01", "no transaction"))?;
            sess.unregister_snapshot(&t.snapshot); // COMMIT 必须注销（第十轮 R10-1：此前缺失 → 截断永久跳过/memtx 无界）
            if !t.writes.is_empty() {
                commit_tx(db, &sess.branch, &t)?;
            }
            sess.failed_txn = false;
            Ok(Some(Output::Command {
                tag: "COMMIT".into(),
                affected: 0,
            }))
        }
        Statement::Rollback { .. } => {
            if let Some(t) = sess.txn.take() {
                sess.unregister_snapshot(&t.snapshot); // 第十轮 R10-1：此前缺失
            }
            sess.failed_txn = false;
            Ok(Some(Output::Command {
                tag: "ROLLBACK".into(),
                affected: 0,
            }))
        }
        Statement::Grant(g) => privs::exec_grant(db, sess, &g),
        Statement::Revoke(r) => privs::exec_revoke(db, sess, &r),
        Statement::Query(q) => {
            // CTE 在 eval_query 内展开（expand_ctes）——此处不再拒绝
            let snap_tx = sess.implicit_snapshot(db)?;
            let out = scan::exec_query(db, sess, q.as_ref().clone(), snap_tx)?;
            Ok(Some(out))
        }
        Statement::Insert(insert) => ddl::exec_insert(db, sess, insert.clone()),
        Statement::Update(upd) => {
            let name = match &upd.table.relation {
                sqlparser::ast::TableFactor::Table { name, .. } => name
                    .0
                    .iter()
                    .map(|p| p.as_ident().map(|i| i.value.clone()).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join("."),
                other => other.to_string(),
            };
            let assignments: Vec<(sqlparser::ast::Ident, sqlparser::ast::Expr)> = upd
                .assignments
                .iter()
                .map(|a| match a {
                    sqlparser::ast::Assignment {
                        target: sqlparser::ast::AssignmentTarget::ColumnName(col),
                        value,
                        ..
                    } => {
                        let id = col
                            .0
                            .last()
                            .and_then(|p| p.as_ident())
                            .cloned()
                            .unwrap_or_else(|| sqlparser::ast::Ident::new(String::new()));
                        Ok((id, value.clone()))
                    }
                    _ => Err(SqlError::not_supported("tuple assignment")),
                })
                .collect::<Result<Vec<_>>>()?;
            ddl::update_impl(db, sess, &name, assignments, upd.selection.clone())
        }
        Statement::Delete(delete) => ddl::exec_delete(db, sess, delete.clone()),
        Statement::CreateView(cv) => {
            let name = cv
                .name
                .0
                .iter()
                .map(|p| p.as_ident().map(|i| i.value.clone()).unwrap_or_default())
                .collect::<Vec<_>>()
                .join(".");
            if name.is_empty() {
                return Err(SqlError::syntax("empty view name"));
            }
            let query_text = cv.query.to_string();
            db.update_manifest(|m| {
                m.schema_version += 1; // DDL 白名单（B3）
                if m.views.contains_key(&name) && !cv.or_replace {
                    return Err(SqlError::duplicate_table(format!(
                        "view \"{name}\" already exists"
                    )));
                }
                m.views.insert(name.clone(), query_text.clone());
                Ok(true)
            })?;
            Ok(Some(Output::Command {
                tag: "CREATE VIEW".into(),
                affected: 0,
            }))
        }
        Statement::Drop {
            object_type: sqlparser::ast::ObjectType::View,
            names,
            if_exists,
            ..
        } => {
            for name_obj in names.iter() {
                let name = name_obj
                    .0
                    .iter()
                    .map(|p| p.as_ident().map(|i| i.value.clone()).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join(".");
                let exists = db.manifest().manifest.views.contains_key(&name);
                if !exists {
                    if *if_exists {
                        continue;
                    }
                    return Err(SqlError::undefined_table(format!(
                        "view \"{name}\" does not exist"
                    )));
                }
                db.update_manifest(|m| {
                    m.schema_version += 1; // DDL 白名单（B3）
                    m.views.remove(&name);
                    Ok(true)
                })?;
            }
            Ok(Some(Output::Command {
                tag: "DROP VIEW".into(),
                affected: 0,
            }))
        }
        Statement::CreateTable(create) => ddl::exec_create_table(db, sess, create.clone()),
        Statement::CreateIndex(ci) => ddl::exec_create_index(db, sess, ci.clone()),
        Statement::Drop {
            object_type: sqlparser::ast::ObjectType::Index,
            names,
            if_exists,
            ..
        } => ddl::exec_drop_index(db, sess, names, *if_exists),
        Statement::Drop {
            object_type: sqlparser::ast::ObjectType::Table,
            names,
            if_exists,
            ..
        } => ddl::drop_table_impl(db, sess, names.clone(), *if_exists),
        Statement::AlterTable(alt) => {
            if let [op] = alt.operations.as_slice() {
                ddl::alter_table_impl(db, sess, alt.name.clone(), op.clone())
            } else {
                Err(SqlError::not_supported("multiple ALTER TABLE operations"))
            }
        }
        Statement::Truncate(tr) => ddl::truncate_impl(db, sess, tr.table_names.clone()),
        Statement::Copy {
            source,
            to: false,
            target,
            ..
        } => ddl::exec_copy_from(db, sess, &source, &target),
        Statement::Copy { to: true, .. } => Err(SqlError::not_supported("COPY TO")),
        Statement::Analyze(a) => {
            let Some(tn) = &a.table_name else {
                return Err(SqlError::not_supported(
                    "ANALYZE requires a table name (database-wide not supported)",
                ));
            };
            let name =
                tn.0.iter()
                    .filter_map(|p| p.as_ident().map(|i| i.value.clone()))
                    .collect::<Vec<_>>()
                    .join(".");
            stats::analyze_impl(db, sess, &name)
        }
        Statement::Explain {
            analyze, statement, ..
        } => {
            // EXPLAIN ANALYZE（spec 09 §5.5 / 04 §2 D7）：执行 + 逐节点
            // 实际行数/子树墙钟（`!` 注解通道）。SELECT 且计划覆盖形态；
            // 其余诚实拒绝。时间量纲微秒（机器相关——slt 不固化，Rust
            // 断言 rows 精确 + 标签序列）
            if *analyze {
                let inner = statement.as_ref().clone();
                let sqlparser::ast::Statement::Query(q) = inner else {
                    return Err(SqlError::not_supported(
                        "EXPLAIN ANALYZE: SELECT statements only",
                    ));
                };
                // 执行前置守卫（eval_query 同口径——逗号多 FROM 等
                // lowering 期拒绝形状不得静默执行残缺计划）
                if let sqlparser::ast::SetExpr::Select(sel) = &*q.body {
                    crate::sql::scan::reject_multi_from(sel)?
                }
                crate::sql::scan::reject_offset_comma(&q)?;
                let mut plan = crate::ir::plan::build_plan(&q)?;
                crate::sql::optimize::rewrite_in_list(&mut plan);
                let pushed = crate::ir::plan::rewrite_pushdown(&mut plan);
                crate::sql::optimize::rewrite_stat_prop(&mut plan, db, sess);
                crate::sql::optimize::rewrite_eq_copy(&mut plan);
                crate::sql::optimize::rewrite_join_order(&mut plan, db, sess);
                crate::sql::optimize::rewrite_filter_order(&mut plan);
                // 阶段5：求值唯一路径 = 计划——结构侧可执行性即唯一门
                //（覆盖判定函数随 AST 回落退役删除）
                if !crate::sql::scan::plan_nodes_exec_ok_pub(&plan) {
                    return Err(SqlError::not_supported(
                        "EXPLAIN ANALYZE: plan-covered shapes only",
                    ));
                }
                let snapshot = sess.implicit_snapshot(db)?;
                let masks = crate::sql::scan::plan_scan_masks(db, sess, &plan);
                let mut metrics: Vec<crate::sql::scan::NodeMetric> = Vec::new();
                let mut cx = crate::sql::scan::ExecCx {
                    masks: &masks,
                    sort_hint: None,
                    metrics: Some(&mut metrics),
                    depth: 0,
                    bindings: Default::default(),
                };
                let (_tv, _layout) =
                    crate::sql::scan::exec_plan_pub(db, sess, &plan, snapshot, &mut cx)?;
                let mut lines: Vec<String> = Vec::new();
                let desc = crate::ir::plan::pushdown_desc(&pushed);
                if !desc.is_empty() {
                    lines.push(desc);
                }
                for m in &metrics {
                    let est = m.est.map(|e| format!(" est={e}")).unwrap_or_default();
                    lines.push(format!(
                        "{}! actual: {} rows={} time={}us{}",
                        "  ".repeat(m.depth),
                        m.label,
                        m.rows,
                        m.elapsed_us,
                        est
                    ));
                }
                return Ok(Some(Output::Rows(make_record_set(
                    &["QUERY PLAN"],
                    &[ColType::Utf8],
                    lines.into_iter().map(|l| vec![SqlValue::Utf8(l)]).collect(),
                ))));
            }
            // L4（遗留项收口）：EXPLAIN 统一为 dendro.ir v1 计划方言
            // 输出（原单表形态的 "Seq Scan" + dispatch + 标量块退役——
            // 与 join/集合操作形态同一输出面；派发/标量可观测面由
            // EXPLAIN ANALYZE 的 est/actual 与 force 轴差分承接）
            let inner = statement.as_ref().clone();
            let mut lines: Vec<String> = Vec::new();
            let mut described = false;
            if let sqlparser::ast::Statement::Query(q) = &inner {
                // 执行前置守卫（eval_query 同口径）：逗号多 FROM 等在
                // lowering 期拒绝的形状不得在 EXPLAIN 里静默建残缺计划
                let guard_ok = crate::sql::scan::reject_offset_comma(q).is_ok()
                    && match &*q.body {
                        sqlparser::ast::SetExpr::Select(sel) => {
                            crate::sql::scan::reject_multi_from(sel).is_ok()
                        }
                        _ => true,
                    };
                if guard_ok {
                    if let Ok(mut plan) = crate::ir::plan::build_plan(q) {
                        // 与执行路径同一重写链（EXPLAIN = 执行计划的镜像）
                        crate::sql::optimize::rewrite_in_list(&mut plan);
                        let pushed = crate::ir::plan::rewrite_pushdown(&mut plan);
                        crate::sql::optimize::rewrite_stat_prop(&mut plan, db, sess);
                        crate::sql::optimize::rewrite_eq_copy(&mut plan);
                        crate::sql::optimize::rewrite_join_order(&mut plan, db, sess);
                        crate::sql::optimize::rewrite_filter_order(&mut plan);
                        let desc = crate::ir::plan::pushdown_desc(&pushed);
                        if !desc.is_empty() {
                            lines.push(desc);
                        }
                        let lookup = crate::ir::db_schema_lookup(db, sess);
                        // 逐行成行（slt/sqllogictest 的行=记录约定；多行
                        // 单元格不参与比较协议）
                        lines.extend(
                            crate::ir::plan::print_plan("q0", &plan, &lookup)
                                .trim_end()
                                .lines()
                                .map(String::from),
                        );
                        described = true;
                    }
                }
            }
            if !described {
                lines.push(format!(
                    "{} (plan build not supported for this shape)",
                    stmt_kind_label(&inner)
                ));
            }
            Ok(Some(Output::Rows(make_record_set(
                &["QUERY PLAN"],
                &[ColType::Utf8],
                lines.into_iter().map(|l| vec![SqlValue::Utf8(l)]).collect(),
            ))))
        }
        Statement::Set(set) => {
            // S-3：`SET statement_timeout = <毫秒>` 是唯一实语义的会话参数
            //（0 = 关闭）；其余 SET 维持宽松放行（SPEC 07）
            if let sqlparser::ast::Set::SingleAssignment {
                variable, values, ..
            } = set
            {
                let name = variable
                    .0
                    .iter()
                    .map(|p| p.as_ident().map(|i| i.value.clone()).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join(".")
                    .to_ascii_lowercase();
                // v2c-1（ADR-5）：`SET dendro.force_source = '…'`。
                // 与 dendro.optimize/force_agg 同族：A/B 强制旋钮在
                // release 生效（dispatch_differential 的"强制形态必须
                // 诚实报错"合同测试跑 release，静默忽略会失真）
                if name == "dendro.force_source" {
                    {
                        let v = match values.first() {
                            Some(sqlparser::ast::Expr::Value(v)) => match &v.value.clone() {
                                PV::SingleQuotedString(sv) => sv.clone(),
                                PV::DoubleQuotedString(sv) => sv.clone(),
                                other => other.to_string(),
                            },
                            Some(other) => other.to_string(),
                            None => String::new(),
                        };
                        sess.force_source = crate::sql::dispatch::parse_force(&v)?;
                        return Ok(Some(Output::Command {
                            tag: "SET".into(),
                            affected: 0,
                        }));
                    }
                }
                // v2c-3：`SET dendro.force_agg = 'auto|pipeline|row'`
                //（A/B 旋钮族，release 生效——同上）
                if name == "dendro.optimize" {
                    {
                        let v = match values.first() {
                            Some(sqlparser::ast::Expr::Value(v)) => match &v.value.clone() {
                                PV::SingleQuotedString(sv) => sv.clone(),
                                PV::DoubleQuotedString(sv) => sv.clone(),
                                other => other.to_string(),
                            },
                            Some(other) => other.to_string(),
                            None => String::new(),
                        };
                        sess.optimize_enabled = match v.to_ascii_lowercase().as_str() {
                            "on" | "true" => true,
                            "off" | "false" => false,
                            other => {
                                return Err(SqlError::syntax(format!(
                                    "unknown dendro.optimize value: {other} (on|off)"
                                )))
                            }
                        };
                        return Ok(Some(Output::Command {
                            tag: "SET".into(),
                            affected: 0,
                        }));
                    }
                }
                if name == "dendro.force_agg" {
                    // 同 dendro.optimize：A/B 强制旋钮在 release 生效
                    // （agg_pipeline 合同测试在 release 下跑，静默忽略
                    // 会让"force pipeline 必须报错"的断言失真）
                    {
                        let v = match values.first() {
                            Some(sqlparser::ast::Expr::Value(v)) => match &v.value.clone() {
                                PV::SingleQuotedString(sv) => sv.clone(),
                                PV::DoubleQuotedString(sv) => sv.clone(),
                                other => other.to_string(),
                            },
                            Some(other) => other.to_string(),
                            None => String::new(),
                        };
                        sess.force_agg = crate::sql::dispatch::parse_force_agg(&v)?;
                        return Ok(Some(Output::Command {
                            tag: "SET".into(),
                            affected: 0,
                        }));
                    }
                }
                // S-3：`SET statement_timeout = <毫秒>` 是唯一实语义的会话参数
                if name == "statement_timeout" {
                    let ms = values.first().and_then(|e| match e {
                        sqlparser::ast::Expr::Value(vws) => match &vws.value {
                            sqlparser::ast::Value::Number(n, _) => n.parse::<u64>().ok(),
                            _ => None,
                        },
                        _ => None,
                    });
                    match ms {
                        Some(v) => sess.statement_timeout_ms = v,
                        None => {
                            return Err(SqlError::new(
                                "22023",
                                "statement_timeout expects a non-negative integer (milliseconds)",
                            ))
                        }
                    }
                }
            }
            Ok(Some(Output::Command {
                tag: "SET".into(),
                affected: 0,
            }))
        }
        Statement::ShowVariable { variable } => {
            let name = variable
                .iter()
                .map(|i| i.value.clone())
                .collect::<Vec<_>>()
                .join(".")
                .to_ascii_lowercase();
            let v = match name.as_str() {
                "server_version" => "17.2 (dendro 0.1)".to_string(),
                "transaction_isolation" | "transaction isolation level" => {
                    "read committed".to_string()
                }
                "search_path" => "public".to_string(),
                "databasename" | "database" => "cambium".to_string(),
                "max_rows" => "0".to_string(),
                _ => "unset".to_string(),
            };
            Ok(Some(Output::Rows(make_record_set(
                &[&name],
                &[ColType::Utf8],
                vec![vec![SqlValue::Utf8(v)]],
            ))))
        }
        Statement::ShowTables { .. } => {
            let b = db.branch(&sess.branch)?;
            let head = b.head.load_full();
            let catalog = crate::versioned::Versioned::new(db.store.clone());
            let entries =
                catalog.catalog_entries(head.as_ref().as_ref().map(|c| c.root).as_ref())?;
            let rows = entries
                .into_iter()
                .map(|(n, _)| vec![SqlValue::Utf8(n)])
                .collect();
            Ok(Some(Output::Rows(make_record_set(
                &["Tables_in_cambium"],
                &[ColType::Utf8],
                rows,
            ))))
        }
        Statement::ShowDatabases { .. } | Statement::ShowSchemas { .. } => {
            Ok(Some(Output::Rows(make_record_set(
                &["Name"],
                &[ColType::Utf8],
                vec![vec![SqlValue::Utf8("cambium".into())]],
            ))))
        }
        Statement::Flush { .. } => Ok(Some(Output::Command {
            tag: "OK".into(),
            affected: 0,
        })),
        other => Err(SqlError::syntax(format!(
            "unsupported statement: {}",
            stmt_kind(&other)
        ))),
    }
}

fn stmt_kind(s: &Statement) -> String {
    let full = s.to_string();
    full.split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ")
}

impl Session {
    /// 隐式快照：无显式事务时每语句新快照（READ COMMITTED）
    pub(crate) fn implicit_snapshot(&self, db: &Database) -> Result<u64> {
        if let Some(t) = &self.txn {
            return Ok(t.snapshot);
        }
        let b = db.branch(&self.branch)?;
        Ok(b.snapshot())
    }
}

// —— 预编译（PG extended / MySQL 二进制 v2）——
pub(crate) fn prepare(
    db: &Database,
    sess: &mut Session,
    name: &str,
    sql: &str,
    hint: &[ColType],
) -> Result<crate::engine::PrepareMeta> {
    // 分支语句也可 prepared：包装为文本透传
    let (is_branch, branch_sql) = {
        let k = branch_sql_kind(sql);
        (k.is_some(), sql.to_string())
    };
    let (stmt, params): (Statement, usize) = if is_branch {
        (dummy_branch_statement(), 0)
    } else {
        let mut stmts = parse_batch(sql, sess.dialect)?;
        if stmts.len() != 1 {
            return Err(SqlError::syntax(
                "prepared statement must be a single statement",
            ));
        }
        let params = count_placeholders(&mut stmts[0]);
        (stmts.into_iter().next().unwrap(), params)
    };
    // S-4：prepared 语句同受权限门（否则 DESCRIBE/describe_result 泄漏
    // 未授权表的列信息）；执行期 exec_prepared → exec_statement 二道门
    privs::enforce(db, sess, &stmt)?;
    // 参数类型：wire hint 优先；否则按语句上下文推断（INSERT 列/UPDATE SET/WHERE 比较）
    let param_types: Vec<ColType> = {
        let inferred = infer_param_types(db, sess, &stmt, params);
        match (hint.len() >= params && !hint.is_empty(), inferred) {
            (true, _) => hint[..params].to_vec(),
            (_, Some(v)) => v,
            (_, None) => vec![ColType::Utf8; params],
        }
    };
    // 结果列推断：SELECT 尝试执行 describe（用空结果路径）
    let result_columns = describe_result(db, sess, &stmt)?;
    let meta = crate::engine::PrepareMeta {
        param_types,
        result_columns,
    };
    // 会话配额（S-3）：prepared 数量；0 = 不限。超限 54000
    let max_prep = db.opts.max_prepared_per_session;
    if max_prep > 0 && sess.prepared.len() >= max_prep && !sess.prepared.contains_key(name) {
        return Err(SqlError::new(
            "54000",
            format!("too many prepared statements (max {max_prep} per session); close one first"),
        ));
    }
    sess.prepared.insert(
        name.to_string(),
        Prepared {
            sql: branch_sql,
            bound_schema_version: db.schema_version(),
            bound_branch: sess.branch.clone(),
            stmt,
            param_types: meta.param_types.clone(),
            result_columns: meta.result_columns.clone(),
        },
    );
    Ok(meta)
}

/// EXPLAIN 兜底行：语句种类标签（未覆盖形状的诚实输出）
fn stmt_kind_label(s: &Statement) -> &'static str {
    match s {
        Statement::Query(_) => "Query",
        Statement::Insert { .. } => "Insert",
        Statement::Update { .. } => "Update",
        Statement::Delete { .. } => "Delete",
        Statement::CreateTable { .. } => "CreateTable",
        _ => "Statement",
    }
}

fn dummy_branch_statement() -> Statement {
    // 分支语句不进 sqlparser；prepared 时以 Flush 占位，执行时按原文走 branch 路径
    sqlparser::ast::Statement::Flush {
        object_type: sqlparser::ast::FlushType::BinaryLogs,
        location: None,
        channel: None,
        read_lock: false,
        export: false,
        tables: vec![],
    }
}

fn count_placeholders(stmt: &mut Statement) -> usize {
    use sqlparser::ast::visit_expressions_mut;
    use sqlparser::ast::Expr;
    use std::ops::ControlFlow;
    let mut max = 0usize;
    let _ = visit_expressions_mut(stmt, |e: &mut Expr| {
        if let Expr::Value(vws) = e {
            if let PV::Placeholder(id) = &vws.value {
                let n = id
                    .trim_start_matches('$')
                    .trim_start_matches('?')
                    .parse::<usize>()
                    .unwrap_or(0);
                max = max.max(n);
            }
        }
        ControlFlow::<()>::Continue(())
    });
    max
}

/// 按语句上下文推断 $n 的类型（真实 PG 的 unknown 参数解析行为）
fn infer_param_types(
    db: &Database,
    sess: &Session,
    stmt: &Statement,
    n: usize,
) -> Option<Vec<ColType>> {
    use sqlparser::ast::Expr;
    let mut out: Vec<Option<ColType>> = vec![None; n];

    let mut set = |idx: usize, ty: ColType| {
        if idx >= 1 && idx <= n {
            out[idx - 1] = Some(ty);
        }
    };
    // 表达式侧：col <op> $n 或 $n <op> col
    fn from_binary(
        e: &Expr,
        col_of: &dyn Fn(&str) -> Option<ColType>,
        set: &mut dyn FnMut(usize, ColType),
    ) {
        match e {
            Expr::BinaryOp {
                left,
                op: sqlparser::ast::BinaryOperator::Or,
                right,
            } => {
                from_binary(left, col_of, set);
                from_binary(right, col_of, set);
            }
            Expr::BinaryOp { left, right, .. } => {
                let ph = |x: &Expr| -> Option<usize> {
                    if let Expr::Value(vws) = x {
                        if let sqlparser::ast::Value::Placeholder(id) = &vws.value {
                            return id
                                .trim_start_matches('$')
                                .trim_start_matches('?')
                                .parse::<usize>()
                                .ok();
                        }
                    }
                    None
                };
                if let Some(i) = ph(left) {
                    if let Expr::Identifier(id) = right.as_ref() {
                        if let Some(t) = col_of(&id.value) {
                            set(i, t);
                        }
                    }
                }
                if let Some(i) = ph(right) {
                    if let Expr::Identifier(id) = left.as_ref() {
                        if let Some(t) = col_of(&id.value) {
                            set(i, t);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let _ = &mut set;
    match stmt {
        Statement::Insert(ins) => {
            let name = match &ins.table {
                sqlparser::ast::TableObject::TableName(n) => {
                    n.0.iter()
                        .filter_map(|p| p.as_ident())
                        .map(|i| i.value.clone())
                        .collect::<Vec<_>>()
                        .join(".")
                }
                _ => return None,
            };
            let schema = &scan::resolve_table(db, &sess.branch, &name).ok()?.0;
            let col_idx: Vec<usize> = if ins.columns.is_empty() {
                (0..schema.columns.len()).collect()
            } else {
                ins.columns
                    .iter()
                    .filter_map(|i| i.0.first().and_then(|p| p.as_ident()))
                    .filter_map(|i| schema.col_index(&i.value))
                    .collect()
            };
            if let Some(src) = ins.source.as_ref() {
                if let sqlparser::ast::SetExpr::Values(values) = src.body.as_ref() {
                    if let Some(first) = values.rows.first() {
                        for (vi, item) in first.iter().enumerate() {
                            if let Expr::Value(vws) = item {
                                if let sqlparser::ast::Value::Placeholder(id) = &vws.value {
                                    if let Ok(i) = id
                                        .trim_start_matches('$')
                                        .trim_start_matches('?')
                                        .parse::<usize>()
                                    {
                                        if let Some(&ci) = col_idx.get(vi) {
                                            set(i, schema.columns[ci].ty);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Statement::Update(upd) => {
            let name = match &upd.table.relation {
                sqlparser::ast::TableFactor::Table { name, .. } => name
                    .0
                    .iter()
                    .filter_map(|p| p.as_ident())
                    .map(|i| i.value.clone())
                    .collect::<Vec<_>>()
                    .join("."),
                _ => return None,
            };
            let schema = &scan::resolve_table(db, &sess.branch, &name).ok()?.0;
            let col_of = |c: &str| schema.col_index(c).map(|i| schema.columns[i].ty);
            for a in &upd.assignments {
                if let sqlparser::ast::AssignmentTarget::ColumnName(col) = &a.target {
                    let cname = col
                        .0
                        .last()
                        .and_then(|p| p.as_ident())
                        .map(|i| i.value.clone())
                        .unwrap_or_default();
                    from_binary(&a.value, &col_of, &mut set);
                    let _ = cname;
                }
            }
            if let Some(sel) = &upd.selection {
                from_binary(sel, &col_of, &mut set);
            }
        }
        Statement::Query(q) => {
            if let sqlparser::ast::SetExpr::Select(sel) = q.body.as_ref() {
                let tables = &sel.from;
                if let Some(twj) = tables.first() {
                    if let sqlparser::ast::TableFactor::Table { name, .. } = &twj.relation {
                        let full = name
                            .0
                            .iter()
                            .filter_map(|p| p.as_ident())
                            .map(|i| i.value.clone())
                            .collect::<Vec<_>>()
                            .join(".");
                        if let Ok(rc) = scan::resolve_table(db, &sess.branch, &full) {
                            let schema = &rc.0;
                            let col_of =
                                |c: &str| schema.col_index(c).map(|i| schema.columns[i].ty);
                            if let Some(w) = &sel.selection {
                                from_binary(w, &col_of, &mut set);
                            }
                        }
                    }
                }
            }
        }
        _ => return None,
    }
    if out.iter().all(|o| o.is_none()) {
        None
    } else {
        Some(
            out.into_iter()
                .map(|o| o.unwrap_or(ColType::Utf8))
                .collect(),
        )
    }
}

fn describe_result(
    _db: &Database,
    _sess: &mut Session,
    stmt: &Statement,
) -> Result<Vec<ColumnMeta>> {
    match stmt {
        Statement::Query(q) => scan::describe_query(_db, _sess, q.as_ref()),
        _ => Ok(vec![]),
    }
}

pub(crate) fn exec_prepared(
    db: &Database,
    sess: &mut Session,
    name: &str,
    params: &[SqlValue],
) -> Result<Output> {
    // B3/评审 M1——执行期重校验：模板化绑定产物的失效义务。schema DDL 或
    // 分支切换后旧绑定（列偏移/表存在性）可能陈旧 = 串列/错表。不等即从
    // p.sql 透明重编译（SQLite prepare_v2 自动重编译同语义）；重编译失败
    // （如表已删）按错误如实上抛。
    {
        let cur_sv = db.schema_version();
        let need_rebuild = {
            let Some(stored) = sess.prepared.get(name) else {
                return Err(SqlError::new("26000", "prepared statement does not exist"));
            };
            stored.bound_schema_version != cur_sv || stored.bound_branch != sess.branch
        };
        if need_rebuild {
            let Some(stored) = sess.prepared.get_mut(name) else {
                return Err(SqlError::new("26000", "prepared statement does not exist"));
            };
            if branch_sql_kind(&stored.sql).is_none() {
                let mut stmts = parse_batch(&stored.sql, sess.dialect)?;
                let stmt = stmts.remove(0);
                // param_types/result_columns 是展示层元数据，重建只换 AST 绑定
                stored.stmt = stmt;
            }
            stored.bound_schema_version = cur_sv;
            stored.bound_branch = sess.branch.clone();
        }
    }
    let p = sess
        .prepared
        .get(name)
        .ok_or_else(|| SqlError::new("26000", "prepared statement does not exist"))?
        .clone();
    if params.len() != p.param_types.len() {
        return Err(SqlError::new(
            "08P01",
            format!(
                "bind parameter mismatch: {}/{}",
                params.len(),
                p.param_types.len()
            ),
        ));
    }
    if branch_sql_kind(&p.sql).is_some() {
        let outs = exec_branch_statement(db, sess, &p.sql)?;
        return outs
            .into_iter()
            .next()
            .ok_or_else(|| SqlError::internal("empty branch output"));
    }
    // P0 免克隆（LeanStore 预算论）：原位代入 + Drop 守卫还原——
    // 执行器视角即参数槽。安全闸门：语句的 Value 节点数必须等于
    // 占位符数（即除占位符外无其他字面量——还原时按序对应不错位）；
    // 不满足则退回克隆路径（保守正确）
    let ph_count = count_value_nodes(&p.stmt);
    if ph_count == p.param_types.len() && ph_count > 0 {
        let mut owned = p.stmt;
        let snapshot = {
            let mut guard = ParamSwapGuard::new(&mut owned, params);
            guard.with_snapshot(|o| o.clone())
        };
        // 守卫已 Drop（还原完成）——快照是代入后的形态
        if let Some(o) = exec_statement(db, sess, &snapshot)? {
            return Ok(o);
        }
    } else {
        let stmt = substitute_params(p.stmt, params)?;
        if let Some(o) = exec_statement(db, sess, &stmt)? {
            return Ok(o);
        }
    }
    Ok(Output::Command {
        tag: "OK".into(),
        affected: 0,
    })
}

/// 语句中 Value 节点数（占位符 + 字面量——原位路径的安全闸门：
/// 仅当 == 占位符数时可按序还原）
fn count_value_nodes(stmt: &Statement) -> usize {
    use sqlparser::ast::{visit_expressions, Expr};
    use std::ops::ControlFlow;
    let mut n = 0;
    let _ = visit_expressions(stmt, |e: &Expr| {
        if matches!(e, Expr::Value(_)) {
            n += 1;
        }
        ControlFlow::<()>::Continue(())
    });
    n
}

/// 原位代入守卫：构造时把模板 AST 的 Placeholder 换为参数值，
/// Drop 时按序还原。执行期 panic/错误路径亦还原（AST 是缓存
/// 共享物，不可带值残留）
struct ParamSwapGuard<'a> {
    stmt: &'a mut Statement,
    restore: Vec<String>,
}

impl<'a> ParamSwapGuard<'a> {
    fn new(stmt: &'a mut Statement, params: &[SqlValue]) -> Self {
        use sqlparser::ast::{visit_expressions_mut, Expr};
        use std::ops::ControlFlow;
        let mut restore = Vec::new();
        let _ = visit_expressions_mut(stmt, |e: &mut Expr| {
            if let Expr::Value(vws) = e {
                if let PV::Placeholder(id) = &vws.value {
                    let n = id
                        .trim_start_matches('$')
                        .trim_start_matches('?')
                        .parse::<usize>()
                        .unwrap_or(1);
                    let v = params.get(n - 1).cloned().unwrap_or(SqlValue::Null);
                    let lit = expr::value_to_value_expr(&v);
                    restore.push(id.clone());
                    vws.value = lit;
                    vws.span = sqlparser::tokenizer::Span::empty();
                }
            }
            ControlFlow::<()>::Continue(())
        });
        ParamSwapGuard { stmt, restore }
    }
}

impl<'a> ParamSwapGuard<'a> {
    /// 守卫存活期内取代入后 AST 的快照（执行物）——Drop 时还原模板
    fn with_snapshot<R>(&mut self, f: impl FnOnce(&Statement) -> R) -> R {
        f(self.stmt)
    }
}

impl Drop for ParamSwapGuard<'_> {
    fn drop(&mut self) {
        use sqlparser::ast::{visit_expressions_mut, Expr};
        use std::ops::ControlFlow;
        let params: Vec<String> = self.restore.clone();
        let mut idx = 0usize;
        let _ = visit_expressions_mut(self.stmt, |e: &mut Expr| {
            if let Expr::Value(_) = e {
                if idx < params.len() {
                    if let Expr::Value(vws) = e {
                        vws.value = PV::Placeholder(params[idx].clone());
                    }
                    idx += 1;
                }
            }
            ControlFlow::<()>::Continue(())
        });
    }
}

/// Placeholder("$1"/"?" ) → 参数字面量（copy 语句级 AST）
pub(crate) fn substitute_params(mut stmt: Statement, params: &[SqlValue]) -> Result<Statement> {
    use sqlparser::ast::visit_expressions_mut;
    use sqlparser::ast::Expr;
    use std::ops::ControlFlow;
    let _ = visit_expressions_mut(&mut stmt, |e: &mut Expr| {
        if let Expr::Value(vws) = e {
            if let PV::Placeholder(id) = &vws.value {
                let n = id
                    .trim_start_matches('$')
                    .trim_start_matches('?')
                    .parse::<usize>()
                    .unwrap_or(1);
                let v = params.get(n - 1).cloned().unwrap_or(SqlValue::Null);
                let lit = expr::value_to_value_expr(&v);
                vws.value = lit;
                vws.span = sqlparser::tokenizer::Span::empty();
            }
        }
        ControlFlow::<()>::Continue(())
    });
    Ok(stmt)
}

// ---------------------------------------------------------------------------
// 游标（Q-1b v1：INSENSITIVE / READ ONLY / 会话级——DECLARE 时物化结果集）
// ---------------------------------------------------------------------------

/// 在原文中定位第 `n` 个 token（0-based，按空白切分与 toks 一致）的
/// 字节起始处；越界返回空串
fn locate_token_slice<'a>(sql: &'a str, toks: &[String], n: usize) -> &'a str {
    // 与 toks 相同的切分方式前进，记第 n 个 token 的字节起点
    let mut offset = 0usize;
    for (idx, tok) in sql.split_whitespace().enumerate() {
        let start = offset + sql[offset..].find(tok).unwrap_or(0);
        if idx == n {
            return &sql[start..];
        }
        offset = start + tok.len();
    }
    let _ = toks;
    ""
}

/// 识别游标语句；返回 None = 非游标语句
fn cursor_sql_kind(sql: &str) -> Option<CursorStmt> {
    let toks: Vec<String> = sql
        .split_whitespace()
        .map(|t| t.trim_matches(';').to_string())
        .collect();
    if toks.is_empty() {
        return None;
    }
    if toks[0].eq_ignore_ascii_case("DECLARE")
        && toks.len() >= 4
        && toks[2].eq_ignore_ascii_case("CURSOR")
    {
        let name = toks[1].clone();
        // DECLARE name CURSOR FOR <query>（"FOR" 可选，PG 兼容）。
        // query 提取按 token 起始字节定位（第十/十八轮：splitn 逐字符切分
        // 在连续空白/多空格下错位）
        let rest_start = if toks[3].eq_ignore_ascii_case("FOR") {
            4
        } else {
            3
        };
        let query = locate_token_slice(sql, &toks, rest_start)
            .trim()
            .trim_end_matches(';')
            .to_string();
        return Some(CursorStmt::Declare(name, query));
    }
    if toks[0].eq_ignore_ascii_case("FETCH") && toks.len() >= 2 {
        // FETCH ALL FROM name | FETCH n [FROM] name | FETCH NEXT [FROM] name
        let mut i = 1;
        let mut n: Option<usize> = None;
        if let Ok(v) = toks[i].parse::<usize>() {
            n = Some(v);
            i += 1;
        } else if toks[i].eq_ignore_ascii_case("NEXT") {
            n = Some(1);
            i += 1;
        } else if toks[i].eq_ignore_ascii_case("ALL") {
            n = None;
            i += 1;
        }
        if toks
            .get(i)
            .map(|t| t.eq_ignore_ascii_case("FROM"))
            .unwrap_or(false)
        {
            i += 1;
        }
        let name = toks.get(i)?.clone();
        return Some(CursorStmt::Fetch(name, n));
    }
    if toks[0].eq_ignore_ascii_case("CLOSE") && toks.len() >= 2 {
        return Some(CursorStmt::Close(toks[1].clone()));
    }
    None
}

pub(crate) enum CursorStmt {
    /// DECLARE name CURSOR [FOR] query
    Declare(String, String),
    /// FETCH [n|ALL|NEXT] [FROM] name
    Fetch(String, Option<usize>),
    /// CLOSE name
    Close(String),
}

/// 执行游标语句；None = 非游标语句
pub(crate) fn exec_cursor_statement(
    db: &Database,
    sess: &mut Session,
    sql: &str,
) -> Result<Option<Vec<Output>>> {
    let Some(kind) = cursor_sql_kind(sql) else {
        return Ok(None);
    };
    match kind {
        CursorStmt::Declare(name, query) => {
            // 只接受查询（第十八轮 R18-4：先执行后报错会有 DML 副作用）
            if !query
                .trim_start()
                .to_ascii_uppercase()
                .starts_with("SELECT")
            {
                return Err(SqlError::not_supported(
                    "DECLARE CURSOR requires a SELECT query",
                ));
            }
            let outs = exec_batch(db, sess, &query)?;
            let mut record_set = None;
            for o in outs {
                if let Output::Rows(rs) = o {
                    record_set = Some(rs);
                }
            }
            match record_set {
                Some(rs) => {
                    // Q-1 上界护栏：游标数上限 255（PG 风格），防会话级
                    // 物化结果集无界累积
                    if sess.cursors.len() >= 255
                        && !sess.cursors.contains_key(&name.to_ascii_lowercase())
                    {
                        return Err(SqlError::new(
                            "53310",
                            "too many cursors (max 255 per session); close one first",
                        ));
                    }
                    // 会话配额（S-3）：单游标物化字节；0 = 不限。INSENSITIVE
                    // 设计下结果集在 DECLARE 时已物化——本守卫限定**保留**
                    // （峰值 inherent；真流式 = 执行器惰性化，已入差距清单）
                    let max_cb = db.opts.max_cursor_bytes;
                    if max_cb > 0 && rs.memory_bytes() > max_cb {
                        return Err(SqlError::new(
                            "54000",
                            format!(
                                "cursor result too large: {} bytes (max {max_cb}); narrow the query",
                                rs.memory_bytes()
                            ),
                        ));
                    }
                    sess.cursors.insert(name.to_ascii_lowercase(), (rs, 0));
                    Ok(Some(vec![Output::Command {
                        tag: "DECLARE CURSOR".into(),
                        affected: 0,
                    }]))
                }
                None => Err(SqlError::not_supported(
                    "DECLARE CURSOR requires a query returning rows",
                )),
            }
        }
        CursorStmt::Fetch(name, count) => {
            let key = name.to_ascii_lowercase();
            let Some((rs, pos)) = sess.cursors.get_mut(&key) else {
                return Err(SqlError::new(
                    "34000",
                    format!("cursor \"{name}\" does not exist"),
                ));
            };
            let total = rs.total_rows();
            let take = count.unwrap_or(total);
            let take = take.min(total - (*pos).min(total));
            let start = (*pos).min(total);
            // 抽取 [start, start+take) 行（text 行再转 SqlValue）
            let text_rows = rs.text_rows();
            let rows: Vec<Vec<SqlValue>> = text_rows[start..start + take]
                .iter()
                .map(|r| {
                    r.iter()
                        .map(|c| match c {
                            Some(s) => SqlValue::Utf8(s.clone()),
                            None => SqlValue::Null,
                        })
                        .collect()
                })
                .collect();
            let out = crate::sql::scan::rows_to_record_set(&rs.columns, rows);
            *pos += take;
            if *pos >= total {
                // 读完：PG 语义 cursor 仍存在直到 CLOSE，但为免悬挂状态这里保留
            }
            Ok(Some(vec![Output::Rows(out)]))
        }
        CursorStmt::Close(name) => {
            let key = name.to_ascii_lowercase();
            if sess.cursors.remove(&key).is_none() {
                return Err(SqlError::new(
                    "34000",
                    format!("cursor \"{name}\" does not exist"),
                ));
            }
            Ok(Some(vec![Output::Command {
                tag: "CLOSE CURSOR".into(),
                affected: 0,
            }]))
        }
    }
}
