//! Statement IR：写/DDL 入 IR（G1.5-lite，DESIGN-catalog-statement-ir.md §2/§3）。
//!
//! 现有 [`crate::plan::Plan`] 是纯读计划；本模块把**语句级**事实纳入 IR：
//! 写目标及其**作用域证据三分**（语法 / 会话登记 / catalog）、`Effects`
//! 面（读/写/建 temp/改模式/锁读/回行）、以及消费 Effects 的 **IR 门**。
//!
//! 分工合同（设计 §3）：
//! - **AST 快门只拒不放**（`access::check_access`）：只做语法能判定的事，
//!   看不见 scope 就不能授予例外；
//! - **IR 门**（[`check_ir_access`]）对已建模语句负责，权威事实在 IR：
//!   CREATE 的 scope 由**语法**决定（TEMPORARY / `pg_temp.` / `temp.`，
//!   不需要 catalog）；后续引用走**会话登记**（[`SessionTemps`]，网关
//!   overlay，DDL 成功后才登记）或 **catalog**；解析失败用三态
//!   [`ScopeRef::Unknown`]——"不在 catalog" ≠ "不存在"。catalog 不可用
//!   （MetaError）向上响亮传播，绝不静默当 Unknown——那是 fail-open。
//! - **建模失败回退快门结论**：任何降级失败 → `Other { class }` +
//!   classify 事实（保守），门裁决与快门保持同向（fail-closed）。
//!
//! 安全不变量：**SessionLocal 只放宽 DDL 门，永不放宽 RowPolicy**（本
//! 模块不注入策略——策略注入在 policy.rs；temp 遮蔽受保护表的拒绝需要
//! 受保护表清单，待 G1.5-full 接 policy provider）。
//!
//! 已知 lite 侧行（诚实记录）：
//! - 写语句的 temp 放行按 GatePolicy 两格：数据面 temp 写
//!   （`allow_temp_dml`——仅 IR 门消费，AST 快门看不见作用域）与建表
//!   语义（`allow_temp_ddl`，SELECT INTO TEMP 同归此格）；Shared/
//!   Unknown 目标写永不放行（快门同向）；
//! - MERGE/COPY/PREPARE/游标未建模（`Other` 面，门裁决仍与快门同向）；
//!   `session_state` 亲和延后；
//! - `captures_query=true` 打标 + CreateView/CTAS 的 RowPolicy 体注入
//!   已覆盖（policy.rs），网关侧派发接线待接。

use sqlparser::ast::{ObjectName, Query, SetExpr, Statement, TableObject};

use crate::access::{classify_statement, AccessMode, GatePolicy, StatementClass, StmtClass};
use crate::catalog::{MetaProvider, ScopeRef, TableName};
use crate::error::{Result, SqlError};
use crate::plan::{build_plan, Plan};

// ---------------------------------------------------------------------------
// 事实类型
// ---------------------------------------------------------------------------

/// 表引用（名字 + 作用域三态）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRef {
    pub name: TableName,
    pub scope: ScopeRef,
}

/// 作用域证据来源（三分之一：语法 / 会话登记 / catalog；Unknown 无证据）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeEvidence {
    /// TEMPORARY 关键字或 `pg_temp.` / `temp.` 前缀——不需要 catalog
    Syntax,
    /// 会话登记（本连接此前放行过的 temp DDL）
    SessionRegistry,
    /// 共享 catalog 命中
    Catalog,
}

/// 写目标（DML/DDL 的作用对象）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteTarget {
    pub name: TableName,
    pub scope: ScopeRef,
    pub evidence: Option<ScopeEvidence>,
}

/// 语句会话状态（lite：仅 Other 面携带；游标/预处理亲和延后）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SessionState {
    #[default]
    None,
    TxnControl,
    SessionSet,
}

/// 语句效果面——IR 门与路由的公共口径（设计 §2）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Effects {
    pub reads: Vec<TableRef>,
    pub writes: Vec<WriteTarget>,
    /// 有语法证据即成立（CREATE TEMP / SELECT INTO TEMP）——不依赖 catalog
    pub creates_session_local: bool,
    /// 共享 schema 变更（temp DDL 也置位——计划缓存/会话登记要失效）
    pub mutates_schema: bool,
    /// FOR UPDATE/SHARE（含嵌套）——只读门拒绝（PG 语义）、路由固定主库
    pub locking: bool,
    /// RETURNING / SELECT 返回行——路由需知（副本连接取数面）
    pub returns_rows: bool,
    pub session_state: SessionState,
}

impl Effects {
    /// 纯读批路由谓词的语句级判定（与 `access::is_read_only` 的批语义对齐：
    /// txn/session 控制混入即破坏副本无状态性。returns_rows 不参与——
    /// SELECT 回行可路由副本，它只影响取数面）
    fn is_pure_read(&self, class: Option<StmtClass>) -> bool {
        self.writes.is_empty()
            && !self.mutates_schema
            && !self.creates_session_local
            && !self.locking
            && self.session_state == SessionState::None
            && class == Some(StmtClass::ReadOnly)
    }
}

/// 语句 IR：计划形态 + 效果面 + 首关键字（错误消息）。
/// IR 不持有 sqlparser AST——原 AST 在管线上层与 IR 并列。
#[derive(Debug, Clone)]
pub struct StatementIr {
    pub plan: StatementPlan,
    pub effects: Effects,
    /// 首个关键字（"INSERT"/"CREATE"/…），错误消息用
    pub kind: String,
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum StatementPlan {
    /// 纯读查询（SELECT INTO 的写语义在 effects：writes + creates_session_local）
    Query(Plan),
    Insert {
        target: WriteTarget,
        /// 目标列名（内嵌执行器接入时解析为下标——需 catalog 命中；
        /// Unknown 目标保持名字）
        columns: Vec<String>,
        source: Option<Plan>,
        returning: bool,
    },
    Update {
        targets: Vec<WriteTarget>,
        assignments: Vec<(String, sqlparser::ast::Expr)>,
        /// 目标表+连接的读面与 WHERE（RowPolicy 注入点——as_plan/apply_plan 可逆）
        selection: Selection,
        returning: bool,
    },
    Delete {
        targets: Vec<WriteTarget>,
        selection: Selection,
        returning: bool,
    },
    /// 建模的对象创建（CTAS 带 source；其余 CREATE 走 Ddl 信封）
    Create {
        object: WriteTarget,
        source: Option<Plan>,
    },
    /// DDL 信封：只记类别/对象/captures_query，不解释三方言 DDL 细节
    Ddl {
        kind: DdlKind,
        object: Option<WriteTarget>,
        /// 包装查询的 DDL（CREATE VIEW / CTAS）——**策略边界**：视图体
        /// 可绕过 RowPolicy 注入，G1.5-full 必做体注入
        captures_query: bool,
    },
    /// 未建模面：AST 快门分类事实直通（门裁决与其同向）
    Other { class: StatementClass },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DdlKind {
    Create,
    Alter,
    Drop,
    Grant,
    Other,
}

/// 写语句的读面选择子：目标表保持叶子在外侧。`as_plan()` 把 WHERE 合入
/// 进重写链；`apply_plan()` 形状不再是"目标在外侧的 Filter"→ Err →
/// IR 门拒绝（重写链改形后拼不回 SQL 的诚实边界）。
#[derive(Debug, Clone)]
pub struct Selection {
    pub from: Plan,
    pub predicate: Option<sqlparser::ast::Expr>,
}

impl Selection {
    pub fn as_plan(&self) -> Plan {
        match &self.predicate {
            Some(p) => Plan::Filter {
                pred: p.clone(),
                input: Box::new(self.from.clone()),
            },
            None => self.from.clone(),
        }
    }

    pub fn apply_plan(p: Plan) -> Result<Self> {
        match p {
            Plan::Filter { pred, input } => Ok(Self {
                from: *input,
                predicate: Some(pred),
            }),
            other => Ok(Self {
                from: other,
                predicate: None,
            }),
        }
    }
}

// ---------------------------------------------------------------------------
// 会话 temp 登记（网关 overlay 持有；DDL 成功后调用 register）
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct SessionTemps {
    keys: std::collections::BTreeSet<String>,
    fold: bool,
}

impl SessionTemps {
    pub fn new(fold: bool) -> Self {
        Self {
            fold,
            ..Self::default()
        }
    }

    /// 登记一个会话 temp 表（DDL 执行成功后才调用——登记即放行后续引用）
    pub fn register(&mut self, name: &TableName) {
        self.keys.insert(name.fold_key(self.fold));
    }

    pub fn unregister(&mut self, name: &TableName) {
        self.keys.remove(&name.fold_key(self.fold));
    }

    pub fn contains(&self, name: &TableName) -> bool {
        self.keys.contains(&name.fold_key(self.fold))
    }
}

// ---------------------------------------------------------------------------
// scope 解析（证据三分）
// ---------------------------------------------------------------------------

const TEMP_SCHEMAS: [&str; 2] = ["pg_temp", "temp"];

/// 名字字符串 → TableName（dotted；保留原大小写，fold 由 provider 决定）
pub fn parse_table_name(raw: &str) -> TableName {
    let parts: Vec<&str> = raw.split('.').collect();
    match parts.as_slice() {
        [name] => TableName::simple(name.to_string()),
        _ => TableName::qualified(
            parts[parts.len() - 2].to_string(),
            parts[parts.len() - 1].to_string(),
        ),
    }
}

pub fn syntax_temp(name: &TableName) -> bool {
    name.schema
        .as_deref()
        .map(|s| TEMP_SCHEMAS.contains(&s.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

/// 证据三分：语法 → 会话登记 → catalog。catalog Err 向上响亮传播
///（不可用 ≠ 不存在——静默当 Unknown 是 fail-open）
fn resolve_scope(
    name: &TableName,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> Result<(ScopeRef, Option<ScopeEvidence>)> {
    if syntax_temp(name) {
        return Ok((ScopeRef::SessionLocal, Some(ScopeEvidence::Syntax)));
    }
    if temps.contains(name) {
        return Ok((ScopeRef::SessionLocal, Some(ScopeEvidence::SessionRegistry)));
    }
    match meta
        .table(name)
        .map_err(|e| SqlError::io(format!("catalog unavailable: {e}")))?
    {
        Some(_) => Ok((ScopeRef::Shared, Some(ScopeEvidence::Catalog))),
        None => Ok((ScopeRef::Unknown, None)),
    }
}

fn write_target(raw: &str, meta: &dyn MetaProvider, temps: &SessionTemps) -> Result<WriteTarget> {
    let name = parse_table_name(raw);
    let (scope, evidence) = resolve_scope(&name, meta, temps)?;
    Ok(WriteTarget {
        name,
        scope,
        evidence,
    })
}

/// 写语句降级失败的统一回退分类（快门同向：Write 恒拒）
fn write_fallback() -> StatementClass {
    StatementClass {
        class: StmtClass::Write,
        locking: false,
        session_local: false,
    }
}

// ---------------------------------------------------------------------------
// 读计划表走查（CTE/子查询别名绑定感知）——穷举 match，新增 Plan 变体时
// 此处编译失败即检测点（fail-closed 的静态形态）
// ---------------------------------------------------------------------------

fn plan_reads(
    p: &Plan,
    bound: &std::collections::BTreeSet<String>,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
    out: &mut Vec<TableRef>,
) -> Result<()> {
    match p {
        Plan::Values => {}
        Plan::Scan { table, .. } => {
            let lower = table.to_ascii_lowercase();
            if !bound.contains(&lower) {
                let name = parse_table_name(table);
                let (scope, _) = resolve_scope(&name, meta, temps)?;
                out.push(TableRef { name, scope });
            }
        }
        Plan::Filter { input, .. }
        | Plan::Aggregate { input, .. }
        | Plan::Distinct { input }
        | Plan::Window { input, .. }
        | Plan::Project { input, .. }
        | Plan::Sort { input, .. }
        | Plan::Limit { input, .. } => {
            plan_reads(input, bound, meta, temps, out)?;
        }
        Plan::Join { left, right, .. } | Plan::SetOp { left, right, .. } => {
            plan_reads(left, bound, meta, temps, out)?;
            plan_reads(right, bound, meta, temps, out)?;
        }
        Plan::SemiJoin { sub, input, .. } => {
            plan_reads(input, bound, meta, temps, out)?;
            plan_reads(sub, bound, meta, temps, out)?;
        }
        Plan::Cte { name, plan, body, .. } => {
            let mut inner = bound.clone();
            inner.insert(name.to_ascii_lowercase());
            plan_reads(plan, bound, meta, temps, out)?;
            plan_reads(body, &inner, meta, temps, out)?;
        }
        Plan::SubqueryScan { key, plan } => {
            let mut inner = bound.clone();
            inner.insert(key.to_ascii_lowercase());
            plan_reads(plan, &inner, meta, temps, out)?;
        }
        Plan::IterativeScan {
            name,
            base,
            recursive,
            ..
        } => {
            let mut inner = bound.clone();
            inner.insert(name.to_ascii_lowercase());
            plan_reads(base, bound, meta, temps, out)?;
            plan_reads(recursive, &inner, meta, temps, out)?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 构建
// ---------------------------------------------------------------------------

/// 语句 → IR。**永不返回 Err**：建模失败回退快门分类事实（`Other` 面），
/// 门裁决与快门同向——失败路径也是 fail-closed 的。
pub fn build_statement_ir(
    stmt: &Statement,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> StatementIr {
    let kind = first_keyword(stmt);
    build_inner(stmt, meta, temps).unwrap_or_else(|fallback| StatementIr {
        plan: StatementPlan::Other { class: fallback },
        effects: Effects {
            locking: fallback.locking,
            session_state: session_state_of(fallback.class),
            ..Effects::default()
        },
        kind,
    })
}

/// Ok = IR；Err = 回退的快门分类（保守面）
fn build_inner(
    stmt: &Statement,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> std::result::Result<StatementIr, StatementClass> {
    match stmt {
        Statement::Query(q) => query_ir(stmt, q, meta, temps),
        Statement::Insert(ins) => insert_ir(ins, meta, temps),
        Statement::Update(upd) => update_ir(upd, meta, temps),
        Statement::Delete(del) => delete_ir(del, meta, temps),
        Statement::CreateTable(ct) => {
            let fb = StatementClass {
                class: StmtClass::Schema,
                locking: false,
                session_local: ct.temporary,
            };
            let raw = obj_path(&ct.name);
            let target = WriteTarget {
                name: parse_table_name(&raw),
                scope: if ct.temporary {
                    ScopeRef::SessionLocal
                } else {
                    ScopeRef::Shared
                },
                evidence: if ct.temporary {
                    Some(ScopeEvidence::Syntax)
                } else {
                    None
                },
            };
            let source = ct
                .query
                .as_ref()
                .map(|q| build_plan(q))
                .transpose()
                .map_err(|_| fb)?;
            let mut reads = Vec::new();
            if let Some(sp) = &source {
                plan_reads(sp, &Default::default(), meta, temps, &mut reads).map_err(|_| fb)?;
            }
            Ok(StatementIr {
                plan: StatementPlan::Create {
                    object: target,
                    source,
                },
                effects: Effects {
                    reads,
                    creates_session_local: ct.temporary,
                    mutates_schema: true,
                    ..Effects::default()
                },
                kind: "CREATE".into(),
            })
        }
        Statement::CreateView(_) => Ok(StatementIr {
            plan: StatementPlan::Ddl {
                kind: DdlKind::Create,
                object: None,
                captures_query: true,
            },
            effects: Effects {
                mutates_schema: true,
                ..Effects::default()
            },
            kind: "CREATE VIEW".into(),
        }),
        other => {
            // 未建模面：快门分类直通。Schema 家族（Alter/Drop/Grant/…）
            // → Ddl 信封（captures_query=false——已知包装查询形态在
            // CreateView/CTAS，PREPARE/游标本就走 Other 拒绝面）；
            // 其余（Set/Show/Copy/Merge/…）→ Other。
            let class = classify_statement(other);
            match class.class {
                StmtClass::Schema => Ok(StatementIr {
                    plan: StatementPlan::Ddl {
                        kind: DdlKind::Other,
                        object: None,
                        captures_query: false,
                    },
                    effects: Effects {
                        mutates_schema: true,
                        // Drop TEMPORARY 等语法 temp 形态：事实随快门走
                        creates_session_local: class.session_local,
                        ..Effects::default()
                    },
                    kind: first_keyword(other),
                }),
                _ => Ok(StatementIr {
                    plan: StatementPlan::Other { class },
                    effects: Effects {
                        locking: class.locking,
                        session_state: session_state_of(class.class),
                        ..Effects::default()
                    },
                    kind: first_keyword(other),
                }),
            }
        }
    }
}

/// Query 面：纯读 / SELECT INTO（写语义进 effects，plan 仍是读形态——
/// 发射层按 effects 分派）。可写 CTE 等含 DML 的 Query → 快门 Write 回退。
fn query_ir(
    stmt: &Statement,
    q: &Query,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> std::result::Result<StatementIr, StatementClass> {
    let class = classify_statement(stmt);
    // SELECT INTO：Query 形态、写语义（SELECT * INTO [TEMP] TABLE t）——
    // 先提取目标（classify=Write 早退之前），写事实必须进 IR
    let into = match &*q.body {
        SetExpr::Select(sel) => sel
            .into
            .as_ref()
            .map(|i| (i.temporary, obj_path(&i.name))),
        _ => None,
    };
    if class.class != StmtClass::ReadOnly && into.is_none() {
        return Err(class);
    }
    let plan = build_plan(q).ok();
    let mut reads = Vec::new();
    if let Some(p) = &plan {
        plan_reads(p, &Default::default(), meta, temps, &mut reads).map_err(|_| class)?;
    }
    let mut effects = Effects {
        reads,
        locking: class.locking,
        returns_rows: into.is_none(), // SELECT INTO 回行是命令计数，不是行集
        ..Effects::default()
    };
    if let Some((temporary, raw)) = into {
        let name = parse_table_name(&raw);
        let syntax = temporary || syntax_temp(&name);
        let (scope, evidence) = if syntax {
            (ScopeRef::SessionLocal, Some(ScopeEvidence::Syntax))
        } else {
            resolve_scope(&name, meta, temps).map_err(|_| class)?
        };
        effects.writes.push(WriteTarget {
            name,
            scope,
            evidence,
        });
        effects.creates_session_local = syntax;
    } else if class.class != StmtClass::ReadOnly {
        return Err(class);
    }
    let plan = match plan {
        Some(p) => StatementPlan::Query(p),
        None => StatementPlan::Other { class },
    };
    Ok(StatementIr {
        plan,
        effects,
        kind: "SELECT".into(),
    })
}

fn insert_ir(
    ins: &sqlparser::ast::Insert,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> std::result::Result<StatementIr, StatementClass> {
    let TableObject::TableName(name) = &ins.table else {
        return Err(write_fallback());
    };
    let target = write_target(&obj_path(name), meta, temps).map_err(|_| write_fallback())?;
    // VALUES 插入：sqlparser 把 `VALUES (…)` 建模为 source Query——行面无
    // 表引用，降为 None（写侧列填充是执行层合同，与 policy.rs VALUES 立场
    // 一致）。派生表内嵌 VALUES 的 build_plan 失败 → 快门回退（诚实）。
    let source = match ins.source.as_ref() {
        None => None,
        Some(q) if matches!(&*q.body, SetExpr::Values(_)) => None,
        Some(q) => Some(build_plan(q).map_err(|_| write_fallback())?),
    };
    let mut reads = Vec::new();
    if let Some(sp) = &source {
        plan_reads(sp, &Default::default(), meta, temps, &mut reads)
            .map_err(|_| write_fallback())?;
    }
    let columns = ins.columns.iter().map(obj_path).collect();
    Ok(StatementIr {
        plan: StatementPlan::Insert {
            target: target.clone(),
            columns,
            source,
            returning: ins.returning.is_some(),
        },
        effects: Effects {
            reads,
            writes: vec![target],
            returns_rows: ins.returning.is_some(),
            ..Effects::default()
        },
        kind: "INSERT".into(),
    })
}

/// Update/Delete 读面降级：表因子经 Display 重parse 走 build_plan（零
/// AST 结构耦合；奇异因子失败 → 回退快门面，诚实）。
fn lower_selection_from(
    parts: &[&dyn std::fmt::Display],
    predicate: Option<&sqlparser::ast::Expr>,
) -> std::result::Result<Selection, StatementClass> {
    let rendered = parts
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!("SELECT * FROM {rendered}");
    let stmts = crate::parse::parse_batch(&sql, crate::dialect::SqlDialect::Pg)
        .map_err(|_| write_fallback())?;
    let Some(Statement::Query(q)) = stmts.into_iter().next() else {
        return Err(write_fallback());
    };
    let from = build_plan(&q).map_err(|_| write_fallback())?;
    Ok(Selection {
        from,
        predicate: predicate.cloned(),
    })
}

fn update_ir(
    upd: &sqlparser::ast::Update,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> std::result::Result<StatementIr, StatementClass> {
    let target = write_target(&table_with_joins_name(&upd.table), meta, temps)
        .map_err(|_| write_fallback())?;
    let mut parts: Vec<&dyn std::fmt::Display> = vec![&upd.table];
    // MySQL 多表 UPDATE 的附加 FROM（各表因子并入读面）
    if let Some(fk) = &upd.from {
        let extra = match fk {
            sqlparser::ast::UpdateTableFromKind::BeforeSet(v)
            | sqlparser::ast::UpdateTableFromKind::AfterSet(v) => v,
        };
        for twj in extra {
            parts.push(twj);
        }
    }
    let selection =
        lower_selection_from(&parts, upd.selection.as_ref()).map_err(|_| write_fallback())?;
    let mut reads = Vec::new();
    plan_reads(&selection.from, &Default::default(), meta, temps, &mut reads)
        .map_err(|_| write_fallback())?;
    let assignments = upd
        .assignments
        .iter()
        .map(|a| (a.target.to_string(), a.value.clone()))
        .collect();
    Ok(StatementIr {
        plan: StatementPlan::Update {
            targets: vec![target.clone()],
            assignments,
            selection,
            returning: upd.returning.is_some(),
        },
        effects: Effects {
            reads,
            writes: vec![target],
            returns_rows: upd.returning.is_some(),
            ..Effects::default()
        },
        kind: "UPDATE".into(),
    })
}

fn delete_ir(
    del: &sqlparser::ast::Delete,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> std::result::Result<StatementIr, StatementClass> {
    let from_parts: &[sqlparser::ast::TableWithJoins] = match &del.from {
        sqlparser::ast::FromTable::WithFromKeyword(v)
        | sqlparser::ast::FromTable::WithoutKeyword(v) => v,
    };
    // 写目标：`del.tables` 只承载 MySQL 多表形态；标准 `DELETE FROM t` 的
    // 目标在 from 首因子——两者合并去重，取不到名字 → 快门回退（保守）
    let mut target_names: Vec<String> =
        del.tables.iter().map(obj_path).collect();
    if target_names.is_empty() {
        for twj in from_parts {
            let n = table_with_joins_name(twj);
            if !n.is_empty() && !target_names.contains(&n) {
                target_names.push(n);
            }
        }
    }
    if target_names.is_empty() {
        return Err(write_fallback());
    }
    let mut targets = Vec::new();
    for n in &target_names {
        targets.push(write_target(n, meta, temps).map_err(|_| write_fallback())?);
    }
    let displays: Vec<&dyn std::fmt::Display> =
        from_parts.iter().map(|t| t as &dyn std::fmt::Display).collect();
    let selection =
        lower_selection_from(&displays, del.selection.as_ref()).map_err(|_| write_fallback())?;
    let mut reads = Vec::new();
    plan_reads(&selection.from, &Default::default(), meta, temps, &mut reads)
        .map_err(|_| write_fallback())?;
    Ok(StatementIr {
        plan: StatementPlan::Delete {
            targets: targets.clone(),
            selection,
            returning: del.returning.is_some(),
        },
        effects: Effects {
            reads,
            writes: targets,
            returns_rows: del.returning.is_some(),
            ..Effects::default()
        },
        kind: "DELETE".into(),
    })
}

fn table_with_joins_name(twj: &sqlparser::ast::TableWithJoins) -> String {
    match &twj.relation {
        sqlparser::ast::TableFactor::Table { name, .. } => obj_path(name),
        _ => String::new(),
    }
}

/// ObjectName → 点路径（保留原大小写；非 ident 段过滤）
fn obj_path(n: &ObjectName) -> String {
    n.0.iter()
        .filter_map(|p| p.as_ident().map(|i| i.value.clone()))
        .collect::<Vec<_>>()
        .join(".")
}

fn session_state_of(class: StmtClass) -> SessionState {
    match class {
        StmtClass::TxnControl => SessionState::TxnControl,
        StmtClass::SessionControl => SessionState::SessionSet,
        _ => SessionState::None,
    }
}

fn first_keyword(stmt: &Statement) -> String {
    stmt.to_string()
        .split_whitespace()
        .next()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphabetic())
                .to_ascii_uppercase()
        })
        .filter(|w| !w.is_empty())
        .unwrap_or_else(|| "STATEMENT".to_string())
}

// ---------------------------------------------------------------------------
// IR 门
// ---------------------------------------------------------------------------

/// IR 门：消费 [`StatementIr::effects`]（权威事实），只读端点裁决。
/// **整批同门**由调用方逐语句循环保证。
///
/// 合同（默认策略下与 AST 快门同向；旋钮放行是 IR 独有事实的授权，
/// 见模块头"已知 lite 侧行"）：
/// - 写目标非空：数据面 temp 写（全部目标 SessionLocal——语法/会话
///   登记事实）由 `allow_temp_dml` 放行（PG 只读事务允许写已有 temp
///   表）；建表语义（SELECT INTO TEMP，creates_session_local 语法证据）
///   归 `allow_temp_ddl`；**Shared/Unknown 目标写永不放行**（快门同向）；
/// - schema 变更 → 拒绝，除非 creates_session_local（语法证据）+
///   `allow_temp_ddl`（MySQL 只读副本的 temp DDL 语义）；
/// - 锁读 → 拒绝（PG 语义）；
/// - `Other` 面只拒不放：ReadOnly/TxnControl/SessionControl 放行，其余拒绝。
pub fn check_ir_access(ir: &StatementIr, mode: AccessMode, policy: &GatePolicy) -> Result<()> {
    if mode == AccessMode::ReadWrite {
        return Ok(());
    }
    let deny = |what: &str| -> Result<()> {
        Err(SqlError::new(
            "25006",
            format!("cannot execute {what} in a read-only connection"),
        ))
    };
    let e = &ir.effects;
    if !e.writes.is_empty() {
        let all_session_local = e.writes.iter().all(|w| w.scope == ScopeRef::SessionLocal);
        let allowed = (if e.creates_session_local {
            policy.allow_temp_ddl
        } else {
            policy.allow_temp_dml
        }) && all_session_local;
        if !allowed {
            return deny(ir.kind.as_str());
        }
    }
    if e.mutates_schema && !(e.creates_session_local && policy.allow_temp_ddl) {
        return deny(ir.kind.as_str());
    }
    if e.locking {
        return deny("SELECT FOR UPDATE");
    }
    if let StatementPlan::Other { class } = &ir.plan {
        if !matches!(
            class.class,
            StmtClass::ReadOnly | StmtClass::TxnControl | StmtClass::SessionControl
        ) {
            return deny(ir.kind.as_str());
        }
    }
    Ok(())
}

/// IR 面的读批路由谓词（对齐 `access::is_read_only` 的批语义）
pub fn is_ir_read_only(irs: &[StatementIr]) -> bool {
    irs.iter().all(|ir| {
        let class = match &ir.plan {
            StatementPlan::Query(_) => Some(StmtClass::ReadOnly),
            StatementPlan::Other { class } => Some(class.class),
            _ => None,
        };
        ir.effects.is_pure_read(class)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::InMemoryCatalog;

    fn empty_meta() -> InMemoryCatalog {
        InMemoryCatalog::new(true)
    }

    fn build(sql: &str, meta: &InMemoryCatalog, temps: &SessionTemps) -> StatementIr {
        let stmts = crate::parse::parse_batch(sql, crate::dialect::SqlDialect::Pg).unwrap();
        build_statement_ir(&stmts[0], meta, temps)
    }

    /// 证据三分：语法不需要 catalog；会话登记次之；catalog 未命中 → Unknown
    #[test]
    fn scope_evidence_triad() {
        let meta = empty_meta();
        let temps = SessionTemps::default();

        // 语法：CREATE TEMP——scope 事实不查 catalog（meta 是空 catalog）
        let ir = build("CREATE TEMP TABLE scratch (id INT)", &meta, &temps);
        assert!(ir.effects.creates_session_local);
        assert!(ir.effects.mutates_schema);

        // 语法前缀：pg_temp.x 引用（INSERT 目标）——空 catalog 也判 SessionLocal
        let ir = build("INSERT INTO pg_temp.scratch VALUES (1)", &meta, &temps);
        let StatementPlan::Insert { target, .. } = &ir.plan else {
            panic!("{ir:?}");
        };
        assert_eq!(target.scope, ScopeRef::SessionLocal);
        assert_eq!(target.evidence, Some(ScopeEvidence::Syntax));

        // 会话登记：引用已登记的 temp 表（无前缀）
        let mut temps = SessionTemps::new(true);
        temps.register(&TableName::simple("scratch"));
        let ir = build("INSERT INTO scratch VALUES (1)", &meta, &temps);
        let StatementPlan::Insert { target, .. } = &ir.plan else {
            panic!("{ir:?}");
        };
        assert_eq!(target.scope, ScopeRef::SessionLocal);
        assert_eq!(target.evidence, Some(ScopeEvidence::SessionRegistry));

        // catalog 命中 → Shared；未命中 → Unknown
        let mut meta = empty_meta();
        meta.put_table(catalog_table());
        let ir = build("INSERT INTO orders VALUES (1)", &meta, &temps);
        let StatementPlan::Insert { target, .. } = &ir.plan else {
            panic!("{ir:?}");
        };
        assert_eq!(target.scope, ScopeRef::Shared);
        assert_eq!(target.evidence, Some(ScopeEvidence::Catalog));
        let ir = build("INSERT INTO ghost VALUES (1)", &meta, &temps);
        let StatementPlan::Insert { target, .. } = &ir.plan else {
            panic!("{ir:?}");
        };
        assert_eq!(target.scope, ScopeRef::Unknown);
        assert_eq!(target.evidence, None);
    }

    /// SELECT INTO TEMP：Query 形态、写语义（writes + creates_session_local）
    #[test]
    fn select_into_temp_is_write_with_syntax_scope() {
        let meta = empty_meta();
        let temps = SessionTemps::default();
        let ir = build("SELECT * INTO TEMP TABLE t2 FROM t", &meta, &temps);
        assert_eq!(ir.effects.writes.len(), 1);
        assert_eq!(ir.effects.writes[0].scope, ScopeRef::SessionLocal);
        assert!(ir.effects.creates_session_local);
        // 读面照常收集
        assert_eq!(ir.effects.reads.len(), 1);
        // 门：写恒拒（lite 合同）
        assert!(check_ir_access(&ir, AccessMode::ReadOnly, &GatePolicy::default()).is_err());
    }

    /// CTAS temp：Create 面 + source 读面收集
    #[test]
    fn create_temp_as_select() {
        let meta = empty_meta();
        let temps = SessionTemps::default();
        let ir = build("CREATE TEMP TABLE t2 AS SELECT * FROM t", &meta, &temps);
        let StatementPlan::Create { source, .. } = &ir.plan else {
            panic!("{ir:?}");
        };
        assert!(source.is_some());
        assert!(ir.effects.creates_session_local);
        assert_eq!(ir.effects.reads.len(), 1);
    }

    /// INSERT..SELECT 的读面：CTE 绑定名不是 catalog 表（CTE 体引用的 s
    /// 照常收集；派生别名与 w 均不出现）
    #[test]
    fn cte_bound_names_are_not_reads() {
        let meta = empty_meta();
        let temps = SessionTemps::default();
        let ir = build(
            "INSERT INTO t WITH w AS (SELECT id FROM s) SELECT * FROM w JOIN other ON w.id = other.id",
            &meta,
            &temps,
        );
        let names: Vec<&str> = ir
            .effects
            .reads
            .iter()
            .map(|r| r.name.name.as_str())
            .collect();
        assert_eq!(names, ["s", "other"], "w 必须被绑定排除: {names:?}");
        assert_eq!(ir.effects.writes.len(), 1);
    }

    /// Selection as_plan/apply_plan 可逆（WHERE 进出重写链）
    #[test]
    fn selection_roundtrip() {
        let meta = empty_meta();
        let temps = SessionTemps::default();
        let ir = build("UPDATE t SET v = 1 WHERE id = 2", &meta, &temps);
        let StatementPlan::Update { selection, .. } = &ir.plan else {
            panic!("{ir:?}");
        };
        let p = selection.as_plan();
        let back = Selection::apply_plan(p).unwrap();
        assert_eq!(back.from, selection.from);
        assert_eq!(back.predicate, selection.predicate);
        // 合成读面：SELECT * → 通配投影盖 Scan；WHERE → Filter 盖投影
        assert!(matches!(back.from, Plan::Project { wildcard: true, .. }));
    }

    /// IR 门与路由：共享 catalog 命中的读批可路由，写/锁读不可
    #[test]
    fn gate_and_routing() {
        let mut meta = empty_meta();
        meta.put_table(catalog_table());
        let temps = SessionTemps::default();
        let ro = build("SELECT id FROM orders WHERE total > 10", &meta, &temps);
        assert!(check_ir_access(&ro, AccessMode::ReadOnly, &GatePolicy::default()).is_ok());

        let lock = build("SELECT * FROM orders FOR UPDATE", &meta, &temps);
        assert!(check_ir_access(&lock, AccessMode::ReadOnly, &GatePolicy::default()).is_err());

        let ins = build("INSERT INTO orders VALUES (1)", &meta, &temps);
        assert!(check_ir_access(&ins, AccessMode::ReadOnly, &GatePolicy::default()).is_err());
        assert!(check_ir_access(&ins, AccessMode::ReadWrite, &GatePolicy::default()).is_ok());

        // temp DDL：默认拒绝 / 副本策略放行
        let tmp = build("CREATE TEMP TABLE scratch (id INT)", &meta, &temps);
        assert!(check_ir_access(&tmp, AccessMode::ReadOnly, &GatePolicy::default()).is_err());
        assert!(check_ir_access(&tmp, AccessMode::ReadOnly, &GatePolicy::mysql_replica()).is_ok());

        // PG 语义两格拆分：拒 temp DDL、允许写已存在的 temp 表
        //（会话登记提供 scope 事实——AST 快门看不见，故此放行是 IR 权威）
        let mut pg_temps = SessionTemps::new(true);
        pg_temps.register(&TableName::simple("scratch"));
        let pg_policy = GatePolicy::postgres();
        let ins_tmp = build("INSERT INTO scratch VALUES (1)", &meta, &pg_temps);
        assert!(check_ir_access(&ins_tmp, AccessMode::ReadOnly, &GatePolicy::default()).is_err());
        assert!(check_ir_access(&ins_tmp, AccessMode::ReadOnly, &pg_policy).is_ok());
        // SELECT INTO TEMP 是建表语义：PG 语义下仍拒绝（temp_ddl 格）
        let into_tmp = build("SELECT * INTO TEMP TABLE t3 FROM orders", &meta, &pg_temps);
        assert!(check_ir_access(&into_tmp, AccessMode::ReadOnly, &pg_policy).is_err());
        assert!(check_ir_access(&into_tmp, AccessMode::ReadOnly, &GatePolicy::mysql_replica()).is_ok());
        // Shared 目标写在任何旋钮下都不放行
        let ins_shared = build("INSERT INTO orders VALUES (1)", &meta, &pg_temps);
        assert!(check_ir_access(&ins_shared, AccessMode::ReadOnly, &pg_policy).is_err());

        // 路由：纯读批 ro；session 控制混入即 rw（与 access::is_read_only 对齐）
        let mut irs = Vec::new();
        for sql in ["SELECT 1", "SELECT 2"] {
            irs.push(build(sql, &meta, &temps));
        }
        assert!(is_ir_read_only(&irs));
        irs.push(build("SET statement_timeout = '5s'", &meta, &temps));
        assert!(!is_ir_read_only(&irs));
    }
/// 测试辅助：共享 orders 表（放 catalog.rs 外避免测试依赖环）
fn catalog_table() -> crate::catalog::TableDef {
    use crate::catalog as c;
    c::TableDef {
        name: TableName::simple("orders"),
        scope: c::Scope::Shared,
        columns: vec![c::ColumnDef {
            name: "id".into(),
            ty: c::SqlType::Int {
                bits: 64,
                signed: true,
            },
            raw: Some("bigint".into()),
            nullable: c::Nullable::No,
            default: None,
            generated: false,
            collation: None,
        }],
        primary_key: vec!["id".into()],
        indexes: vec![],
        value_types: vec![],
        ext_fields: vec![],
        checks: vec![],
        sources: vec![],
    }
}
}
