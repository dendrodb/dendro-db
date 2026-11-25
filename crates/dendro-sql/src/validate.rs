//! 语义校验——影子版（G1 后半，DESIGN-catalog-statement-ir.md §6）。
//!
//! 只记不拦：[`validate_statement`] 返回诊断与 catalog 命中率，**永不
//! 失败**——enforce 版落地前，它是网关可观测性（名字解析错误、歧义、
//! catalog 覆盖缺口）的数据源。诊断分级（设计 §2）：
//!
//! - `Error`：已知 schema 上的确定性错误（本期不产出——留给 enforce 版）；
//! - `Warning`：作用域内可判定的疑点（未知列、歧义列）；
//! - `Info`：不可判定面（catalog 未命中——"不在 catalog ≠ 不存在"、
//!   未知源的列引用、嵌套作用域跳过计数）。
//!
//! 作用域与诚实边界：
//! - FROM 表解析经证据三分（语法 temp / 会话登记 / catalog）；CTE 名与
//!   派生表别名绑定本地作用域，不是 catalog 表；
//! - **嵌套作用域跳过**：子查询（标量/EXISTS/IN）/派生表体/CTE 体内的
//!   列引用归属各自作用域，v1 一律跳过并计数——宁漏不误报；
//! - CTE 绑定列未知（输出列要等投影解析，v1 不做）→ 引用 CTE 别名的
//!   列降级 Info；
//! - catalog 不可用（MetaError）→ Warning 诊断 + 按未命中计（影子版
//!   不中断；enforce 版会 Err）；
//! - 集合操作两臂各自作用域递归，集合级 ORDER BY v1 跳过。
//!
//! 校验面 v1：单层 SELECT 的投影/WHERE/GROUP BY/HAVING/ORDER BY（ORDER
//! BY 另含投影别名）；INSERT..SELECT 源、UPDATE/DELETE 读面待续。

use std::collections::{BTreeSet, HashSet};

use sqlparser::ast::{
    Expr, GroupByExpr, ObjectName, Query, Select, SelectItem, SetExpr, Statement,
    TableFactor, Visit, Visitor,
};

use sqlparser::tokenizer::Span;

use crate::catalog::MetaProvider;
use crate::stmtir::{parse_table_name, syntax_temp, SessionTemps};

// ---------------------------------------------------------------------------
// 诊断与产出
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

impl Severity {
    fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    /// SQLSTATE 风格码（42703 未定义列 / 42P01 未定义表 / 42702 歧义 /
    /// 01000 观测面）
    pub code: &'static str,
    pub message: String,
    /// 原文定位（列引用首 ident 的 span）
    pub span: Option<Span>,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "[{} {}] {}",
            self.severity.as_str(),
            self.code,
            self.message
        )
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CatalogStats {
    /// FROM 表在 catalog 命中
    pub hits: usize,
    /// catalog 面未命中（本地 temp/CTE 不计入——它们不是覆盖缺口）
    pub misses: usize,
    /// 语法/会话登记的本地表
    pub resolved_local: usize,
}

impl CatalogStats {
    /// catalog 命中率（本地表不计入分母）
    pub fn hit_rate(&self) -> Option<f64> {
        let total = self.hits + self.misses;
        (total > 0).then(|| self.hits as f64 / total as f64)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Validation {
    pub diagnostics: Vec<Diagnostic>,
    pub stats: CatalogStats,
}

impl Validation {
    fn merge(&mut self, other: Validation) {
        self.diagnostics.extend(other.diagnostics);
        self.stats.hits += other.stats.hits;
        self.stats.misses += other.stats.misses;
        self.stats.resolved_local += other.stats.resolved_local;
    }

    fn diag(&mut self, severity: Severity, code: &'static str, message: String, span: Option<Span>) {
        self.diagnostics.push(Diagnostic {
            severity,
            code,
            message,
            span,
        });
    }
}

// ---------------------------------------------------------------------------
// 作用域
// ---------------------------------------------------------------------------

/// 作用域内的一个源：别名键（小写）→ 可知的列集合。`columns = None`
/// 表示列不可知（CTE/派生表/本地 temp——引用其列时降级 Info）。
#[derive(Debug, Clone)]
struct ScopeSource {
    key: String,
    display: String,
    columns: Option<HashSet<String>>,
}

#[derive(Debug, Default)]
struct Scope {
    sources: Vec<ScopeSource>,
    /// 存在不可知源 → 非限定列未命中时降级 Info（可能来自不可知源）
    has_unknown: bool,
}

impl Scope {
    fn find(&self, key: &str) -> Option<&ScopeSource> {
        self.sources.iter().find(|s| s.key == key)
    }
}

fn push_local(scope: &mut Scope, key: String, display: String) {
    if scope.find(&key).is_none() {
        scope.sources.push(ScopeSource {
            key,
            display,
            columns: None,
        });
        scope.has_unknown = true;
    }
}

// ---------------------------------------------------------------------------
// 列引用收集（Visit + 嵌套深度跟踪）
// ---------------------------------------------------------------------------

/// 收集一层作用域的列引用；任何 Query 节点（子查询/派生表体/CTE 体）
/// 之下都属于嵌套作用域——跳过并计数（宁漏不误报）。
#[derive(Default)]
struct RefCollector {
    nested: usize,
    skipped_scopes: usize,
    /// (限定路径或单名, 首 ident span)
    refs: Vec<(Vec<String>, Span)>,
}

impl Visitor for RefCollector {
    type Break = ();
    fn pre_visit_query(&mut self, _q: &Query) -> std::ops::ControlFlow<()> {
        self.nested += 1;
        self.skipped_scopes += 1;
        std::ops::ControlFlow::Continue(())
    }
    fn post_visit_query(&mut self, _q: &Query) -> std::ops::ControlFlow<()> {
        self.nested = self.nested.saturating_sub(1);
        std::ops::ControlFlow::Continue(())
    }
    fn pre_visit_expr(&mut self, e: &Expr) -> std::ops::ControlFlow<()> {
        if self.nested > 0 {
            return std::ops::ControlFlow::Continue(());
        }
        match e {
            Expr::Identifier(i) => self.refs.push((vec![i.value.clone()], i.span)),
            Expr::CompoundIdentifier(parts) => {
                let span = parts.first().map(|p| p.span).unwrap_or_else(Span::empty);
                self.refs
                    .push((parts.iter().map(|p| p.value.clone()).collect(), span));
            }
            _ => {}
        }
        std::ops::ControlFlow::Continue(())
    }
}

fn collect_columns(exprs: &[&Expr]) -> RefCollector {
    let mut c = RefCollector::default();
    for e in exprs {
        let _ = e.visit(&mut c);
    }
    c
}

// ---------------------------------------------------------------------------
// 作用域构建与引用解析
// ---------------------------------------------------------------------------

fn push_table(
    scope: &mut Scope,
    raw: String,
    alias: Option<&str>,
    bound: &BTreeSet<String>,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
    v: &mut Validation,
) {
    if raw.is_empty() {
        return;
    }
    let name = parse_table_name(&raw);
    let key = alias
        .map(|a| a.to_ascii_lowercase())
        .unwrap_or_else(|| name.name.to_ascii_lowercase());
    if scope.find(&key).is_some() {
        return;
    }
    // 证据三分：语法 temp / 会话登记 / CTE 绑定 → 本地源（非 catalog 面）
    if syntax_temp(&name) || temps.contains(&name) || bound.contains(&key) {
        push_local(scope, key, raw);
        v.stats.resolved_local += 1;
        return;
    }
    match meta.table(&name) {
        Ok(Some(def)) => {
            v.stats.hits += 1;
            scope.sources.push(ScopeSource {
                key,
                display: raw,
                columns: Some(def.columns.iter().map(|c| c.name.clone()).collect()),
            });
        }
        Ok(None) => {
            v.stats.misses += 1;
            v.diag(
                Severity::Info,
                "42P01",
                format!("表 {raw:?} 不在 catalog（Shadow：不计错误——可能为 search_path/扩展/晚建）"),
                None,
            );
            push_local(scope, key, raw);
        }
        Err(e) => {
            v.stats.misses += 1;
            v.diag(
                Severity::Warning,
                "01000",
                format!("catalog 不可用：{e}（Shadow：按未命中计）"),
                None,
            );
            push_local(scope, key, raw);
        }
    }
}

fn push_factor(
    scope: &mut Scope,
    tf: &TableFactor,
    bound: &BTreeSet<String>,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
    v: &mut Validation,
) {
    match tf {
        TableFactor::Table { name, alias, .. } => push_table(
            scope,
            obj_path(name),
            alias.as_ref().map(|a| a.name.value.as_str()),
            bound,
            meta,
            temps,
            v,
        ),
        TableFactor::Derived {
            alias: Some(a), ..
        } => {
            // 体已在嵌套作用域跳过（visitor 层），这里只绑别名
            push_local(scope, a.name.value.to_ascii_lowercase(), a.name.value.clone());
        }
        TableFactor::NestedJoin { table_with_joins, .. } => {
            let twj = &**table_with_joins;
            push_factor(scope, &twj.relation, bound, meta, temps, v);
            for j in &twj.joins {
                push_factor(scope, &j.relation, bound, meta, temps, v);
            }
        }
        _ => {}
    }
}

fn validate_select(
    sel: &Select,
    bound: &BTreeSet<String>,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
    v: &mut Validation,
) -> Scope {
    let mut scope = Scope::default();
    for twj in &sel.from {
        push_factor(&mut scope, &twj.relation, bound, meta, temps, v);
        for j in &twj.joins {
            push_factor(&mut scope, &j.relation, bound, meta, temps, v);
        }
    }

    // 收集一层作用域的列引用：投影 / WHERE / GROUP BY / HAVING
    let mut exprs: Vec<&Expr> = Vec::new();
    let mut aliases: HashSet<String> = HashSet::new();
    for item in &sel.projection {
        match item {
            SelectItem::UnnamedExpr(e) => exprs.push(e),
            SelectItem::ExprWithAlias { expr, alias } => {
                exprs.push(expr);
                aliases.insert(alias.value.to_ascii_lowercase());
            }
            _ => {}
        }
    }
    if let Some(w) = &sel.selection {
        exprs.push(w);
    }
    if let GroupByExpr::Expressions(es, _) = &sel.group_by {
        exprs.extend(es.iter());
    }
    if let Some(h) = &sel.having {
        exprs.push(h);
    }
    let collector = collect_columns(&exprs);
    if collector.skipped_scopes > 0 {
        v.diag(
            Severity::Info,
            "01000",
            format!(
                "跳过 {} 个嵌套作用域的列解析（子查询/派生表体——宁漏不误报）",
                collector.skipped_scopes
            ),
            None,
        );
    }
    for (path, span) in &collector.refs {
        resolve_ref(&scope, path, *span, &aliases, v);
    }
    scope
}

fn resolve_ref(
    scope: &Scope,
    path: &[String],
    span: Span,
    aliases: &HashSet<String>,
    v: &mut Validation,
) {
    let disp = path.join(".");
    match path {
        // 限定引用 t.c
        [t, c] => {
            let key = t.to_ascii_lowercase();
            match scope.find(&key) {
                None => {
                    // 可能是 schema 限定（s.t.col）或外部作用域——影子降级
                    v.diag(
                        Severity::Info,
                        "01000",
                        format!("限定引用 {disp:?} 不在当前 FROM 作用域（可能 schema 限定/外部列）"),
                        Some(span),
                    );
                }
                Some(src) if src.columns.is_none() => {
                    v.diag(
                        Severity::Info,
                        "01000",
                        format!("源 {disp:?} 的列不可知（CTE/派生表/本地表——v1 不解析输出列）"),
                        Some(span),
                    );
                }
                Some(src) => {
                    let cols = src.columns.as_ref().unwrap();
                    if !cols.contains(&c.to_ascii_lowercase()) && !cols.contains(c) {
                        v.diag(
                            Severity::Warning,
                            "42703",
                            format!("列 {c:?} 不在表 {:?} 中", src.display),
                            Some(span),
                        );
                    }
                }
            }
        }
        // 更深限定（db.schema.t.c）——影子降级
        _ if path.len() > 2 => {
            v.diag(
                Severity::Info,
                "01000",
                format!("深限定引用 {disp:?}（v1 不解析 schema 限定作用域）"),
                Some(span),
            );
        }
        // 非限定引用 c
        _ => {
            let c = &path[0];
            if aliases.contains(&c.to_ascii_lowercase()) {
                return; // 输出别名（投影别名合法引用）
            }
            let matches: Vec<&ScopeSource> = scope
                .sources
                .iter()
                .filter(|s| {
                    s.columns
                        .as_ref()
                        .map(|cols| cols.contains(&c.to_ascii_lowercase()) || cols.contains(c))
                        .unwrap_or(false)
                })
                .collect();
            match matches.len() {
                1 => {}
                0 => {
                    let (sev, code) = if scope.has_unknown {
                        (Severity::Info, "01000")
                    } else if scope.sources.is_empty() {
                        // 无 FROM（SELECT 1 形态）——无作用域可判
                        (Severity::Info, "01000")
                    } else {
                        (Severity::Warning, "42703")
                    };
                    v.diag(
                        sev,
                        code,
                        format!(
                            "列 {c:?} 未解析（匹配源 {} 个，作用域 {} 源）",
                            matches.len(),
                            scope.sources.len()
                        ),
                        Some(span),
                    );
                }
                n => {
                    v.diag(
                        Severity::Warning,
                        "42702",
                        format!(
                            "列 {c:?} 歧义：命中 {n}（{}）",
                            matches
                                .iter()
                                .map(|s| s.display.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                        Some(span),
                    );
                }
            }
        }
    }
}

fn obj_path(n: &ObjectName) -> String {
    n.0.iter()
        .filter_map(|p| p.as_ident().map(|i| i.value.clone()))
        .collect::<Vec<_>>()
        .join(".")
}

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------

/// 语句语义校验（影子版）：永不失败，只产出诊断与命中率。
/// v1 只走读面（`Statement::Query`）；其余语句返回空 Validation。
pub fn validate_statement(
    stmt: &Statement,
    meta: &dyn MetaProvider,
    temps: &SessionTemps,
) -> Validation {
    match stmt {
        Statement::Query(q) => validate_query(q, meta, temps),
        _ => Validation::default(),
    }
}

fn validate_query(q: &Query, meta: &dyn MetaProvider, temps: &SessionTemps) -> Validation {
    let mut v = Validation::default();
    let mut bound: BTreeSet<String> = BTreeSet::new();
    if let Some(with) = &q.with {
        for cte in &with.cte_tables {
            // CTE 体：独立作用域递归（体引用的 catalog 表照常解析；
            // 引用前序 CTE 的列不可知 → Info 降级）
            bound.insert(cte.alias.name.value.to_ascii_lowercase());
            v.merge(validate_query(&cte.query, meta, temps));
        }
    }
    let mut order_scope = None;
    match &*q.body {
        SetExpr::Select(sel) => {
            let scope = validate_select(sel, &bound, meta, temps, &mut v);
            order_scope = Some(scope);
        }
        SetExpr::Query(inner) => {
            v.merge(validate_query(inner, meta, temps));
        }
        SetExpr::SetOperation { left, right, .. } => {
            // 两臂各自作用域；集合级 ORDER BY 涉及两侧输出——v1 跳过
            v.merge(validate_set_side(left, meta, temps));
            v.merge(validate_set_side(right, meta, temps));
            if let Some(order) = &q.order_by {
                if matches!(order.kind, sqlparser::ast::OrderByKind::Expressions(_)) {
                    v.diag(
                        Severity::Info,
                        "01000",
                        "集合操作的 ORDER BY 列解析 v1 跳过".into(),
                        None,
                    );
                }
            }
        }
        _ => {}
    }
    // ORDER BY：作用域 ∪ 投影别名（PG 语义）；v1 仅单 SELECT 形态
    if let (Some(scope), Some(order)) = (order_scope.as_ref(), &q.order_by) {
        if let sqlparser::ast::OrderByKind::Expressions(es) = &order.kind {
            let exprs: Vec<&Expr> = es.iter().map(|oe| &oe.expr).collect();
            let collector = collect_columns(&exprs);
            if collector.skipped_scopes > 0 {
                v.diag(
                    Severity::Info,
                    "01000",
                    format!("ORDER BY 跳过 {} 个嵌套作用域", collector.skipped_scopes),
                    None,
                );
            }
            for (path, span) in &collector.refs {
                resolve_ref(scope, path, *span, &HashSet::new(), &mut v);
            }
        }
    }
    v
}

fn validate_set_side(se: &SetExpr, meta: &dyn MetaProvider, temps: &SessionTemps) -> Validation {
    match se {
        SetExpr::Select(sel) => {
            let mut v = Validation::default();
            let _ = validate_select(sel, &Default::default(), meta, temps, &mut v);
            v
        }
        SetExpr::Query(q) => validate_query(q, meta, temps),
        SetExpr::SetOperation { left, right, .. } => {
            let mut v = validate_set_side(left, meta, temps);
            v.merge(validate_set_side(right, meta, temps));
            v
        }
        _ => Validation::default(),
    }
}

// ---------------------------------------------------------------------------
// 影子健壮性：语料全量跑一遍不 panic（errors 静默计数）
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{ColumnDef, InMemoryCatalog, Nullable, Scope, SqlType, TableDef, TableName};
    use crate::dialect::SqlDialect;
    use crate::parse::parse_batch;

    fn orders_meta() -> InMemoryCatalog {
        let mut meta = InMemoryCatalog::new(true);
        let col = |n: &str| ColumnDef {
            name: n.into(),
            ty: SqlType::Int {
                bits: 64,
                signed: true,
            },
            raw: None,
            nullable: Nullable::Yes,
            default: None,
            generated: false,
            collation: None,
        };
        meta.put_table(TableDef {
            name: TableName::simple("orders"),
            scope: Scope::Shared,
            columns: vec![col("id"), col("total"), col("tenant_id")],
            primary_key: vec!["id".into()],
            indexes: vec![],
            value_types: vec![],
            ext_fields: vec![],
            checks: vec![],
            sources: vec!["test".into()],
        });
        meta.put_table(TableDef {
            name: TableName::simple("customers"),
            scope: Scope::Shared,
            columns: vec![col("id"), col("name")],
            primary_key: vec!["id".into()],
            indexes: vec![],
            value_types: vec![],
            ext_fields: vec![],
            checks: vec![],
            sources: vec!["test".into()],
        });
        meta
    }

    fn validate(sql: &str, meta: &InMemoryCatalog) -> Validation {
        let stmts = parse_batch(sql, SqlDialect::Pg).unwrap();
        validate_statement(&stmts[0], meta, &SessionTemps::default())
    }

    #[test]
    fn known_column_resolves_without_diag() {
        let meta = orders_meta();
        let v = validate("SELECT total FROM orders WHERE id = 1 ORDER BY total", &meta);
        assert_eq!(v.stats.hits, 1);
        assert!(v.diagnostics.is_empty(), "{:?}", v.diagnostics);
    }

    #[test]
    fn unknown_column_on_hit_table_warns() {
        let meta = orders_meta();
        let v = validate("SELECT nocol FROM orders", &meta);
        let d = v
            .diagnostics
            .iter()
            .find(|d| d.code == "42703")
            .expect("应报未定义列");
        assert_eq!(d.severity, Severity::Warning);
        assert!(d.message.contains("nocol"), "{d}");
        assert!(d.span.is_some(), "诊断应带原文 span");
    }

    #[test]
    fn ambiguous_column_warns_with_sources() {
        let meta = orders_meta();
        let v = validate(
            "SELECT id FROM orders JOIN customers ON orders.id = customers.id",
            &meta,
        );
        let d = v
            .diagnostics
            .iter()
            .find(|d| d.code == "42702")
            .expect("应报歧义列");
        assert!(d.message.contains("orders") && d.message.contains("customers"), "{d}");
        // 限定引用不歧义
        let v = validate("SELECT orders.id FROM orders JOIN customers ON true", &meta);
        assert!(v.diagnostics.is_empty(), "{:?}", v.diagnostics);
    }

    #[test]
    fn catalog_miss_is_info_and_counts() {
        let meta = orders_meta();
        let v = validate("SELECT * FROM ghost", &meta);
        assert_eq!(v.stats.misses, 1);
        assert!(v
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Info && d.code == "42P01"));
        // 命中率只算 catalog 面
        let mut v2 = validate("SELECT * FROM ghost", &meta);
        v2.merge(validate("SELECT * FROM orders", &meta));
        let rate = v2.stats.hit_rate().unwrap();
        assert!((rate - 0.5).abs() < 1e-9, "{rate}");
    }

    /// CTE 名不是 catalog 表（不计 miss）；引用 CTE 别名降级 Info
    #[test]
    fn cte_binding_is_local_not_miss() {
        let meta = orders_meta();
        let v = validate(
            "WITH w AS (SELECT id FROM orders) SELECT w.id FROM w",
            &meta,
        );
        assert_eq!(v.stats.hits, 1, "{:?}", v.stats);
        assert_eq!(v.stats.misses, 0, "CTE 名不是 catalog miss: {:?}", v.stats);
        assert!(v
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Info && d.message.contains("不可知")));
    }

    /// 嵌套作用域跳过（宁漏不误报）
    #[test]
    fn nested_scopes_skipped_not_misdiagnosed() {
        let meta = orders_meta();
        let v = validate(
            "SELECT total, (SELECT name FROM customers WHERE customers.id = orders.id) FROM orders",
            &meta,
        );
        // 子查询内的 name/customers 不产生诊断
        assert!(
            !v.diagnostics.iter().any(|d| d.message.contains("name")),
            "{:?}",
            v.diagnostics
        );
        assert!(v
            .diagnostics
            .iter()
            .any(|d| d.message.contains("嵌套作用域")));
    }

    /// 影子永不失败：语料全量 + 空 catalog 全 miss 也不 panic
    #[test]
    fn shadow_never_fails_on_corpus() {
        let meta = InMemoryCatalog::new(true);
        let temps = SessionTemps::default();
        const CORPUS: &str = include_str!("../tests/corpus/statements.txt");
        let mut total = CatalogStats::default();
        for line in CORPUS.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (d, sql) = line.split_once('\t').unwrap();
            let dialect = match d {
                "pg" => SqlDialect::Pg,
                "mysql" => SqlDialect::MySql,
                _ => SqlDialect::Sqlite,
            };
            if let Ok(stmts) = parse_batch(sql, dialect) {
                for s in &stmts {
                    let v = validate_statement(s, &meta, &temps);
                    total.hits += v.stats.hits;
                    total.misses += v.stats.misses;
                }
            }
        }
        assert!(total.hits == 0 && total.misses > 0, "{total:?}");
    }
}
