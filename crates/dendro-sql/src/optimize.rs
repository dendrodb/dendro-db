//! 计划级重写（从 dendro-core `sql/optimize.rs` 抽取的纯规则）。
//!
//! 依赖倒置：统计传播（`rewrite_stat_prop`）与 join 顺序（
//! `rewrite_join_order`）依赖 catalog/统计，仍留在 `dendro-core`；
//! 本模块只保留**不触碰存储**的表达式折叠、合取分类与三条计划重写
//! 链。`dendro-core` 通过 `pub use` 复用同一实现。

use sqlparser::ast::{BinaryOperator as BinOp, Expr, UnaryOperator as UnOp};

type Plan2 = crate::plan::Plan;

/// 优化 SQL 表达式（递归自底向上，语义保持）
pub fn optimize(e: &Expr) -> Expr {
    match e {
        Expr::BinaryOp { left, op, right } => {
            let l = optimize(left);
            let r = optimize(right);
            fold_binary(op, &l, &r).unwrap_or(Expr::BinaryOp {
                left: Box::new(l),
                op: op.clone(),
                right: Box::new(r),
            })
        }
        Expr::UnaryOp { op, expr } => {
            let inner = optimize(expr);
            fold_unary(*op, &inner).unwrap_or(Expr::UnaryOp {
                op: *op,
                expr: Box::new(inner),
            })
        }
        Expr::Nested(inner) => optimize(inner),
        Expr::IsNull(inner) => Expr::IsNull(Box::new(optimize(inner))),
        Expr::IsNotNull(inner) => Expr::IsNotNull(Box::new(optimize(inner))),
        Expr::InList {
            expr,
            list,
            negated,
        } => Expr::InList {
            expr: Box::new(optimize(expr)),
            list: list.iter().map(optimize).collect(),
            negated: *negated,
        },
        _ => e.clone(),
    }
}

/// 二元运算常量折叠（整数算术）
fn fold_binary(op: &BinOp, l: &Expr, r: &Expr) -> Option<Expr> {
    match op {
        BinOp::And | BinOp::Or => return fold_bool(op, l, r),
        _ => {}
    }
    let (lv, rv) = match (extract_int(l), extract_int(r)) {
        (Some(a), Some(b)) => (a, b),
        _ => return None,
    };
    let result = match op {
        BinOp::Plus => lv.checked_add(rv),
        BinOp::Minus => lv.checked_sub(rv),
        BinOp::Multiply => lv.checked_mul(rv),
        _ => return None,
    }?;
    Some(int_expr(result))
}

fn extract_int(e: &Expr) -> Option<i64> {
    match e {
        Expr::Value(vws) => match &vws.value {
            sqlparser::ast::Value::Number(n, _) => n.parse::<i64>().ok(),
            _ => None,
        },
        _ => None,
    }
}

fn int_expr(v: i64) -> Expr {
    Expr::Value(sqlparser::ast::ValueWithSpan {
        value: sqlparser::ast::Value::Number(v.to_string(), false),
        span: sqlparser::tokenizer::Span::empty(),
    })
}

/// 布尔简化（短路恒等）
fn fold_bool(op: &BinOp, l: &Expr, r: &Expr) -> Option<Expr> {
    match op {
        BinOp::And => {
            if is_true(l) {
                Some(r.clone())
            } else if is_true(r) {
                Some(l.clone())
            } else if is_false(l) || is_false(r) {
                Some(false_expr())
            } else {
                None
            }
        }
        BinOp::Or => {
            if is_false(l) {
                Some(r.clone())
            } else if is_false(r) {
                Some(l.clone())
            } else if is_true(l) || is_true(r) {
                Some(true_expr())
            } else {
                None
            }
        }
        _ => None,
    }
}

fn is_true(e: &Expr) -> bool {
    matches!(e, Expr::Value(vws) if matches!(vws.value, sqlparser::ast::Value::Boolean(true)))
}
fn is_false(e: &Expr) -> bool {
    matches!(e, Expr::Value(vws) if matches!(vws.value, sqlparser::ast::Value::Boolean(false)))
}
fn true_expr() -> Expr {
    Expr::Value(sqlparser::ast::ValueWithSpan {
        value: sqlparser::ast::Value::Boolean(true),
        span: sqlparser::tokenizer::Span::empty(),
    })
}
fn false_expr() -> Expr {
    Expr::Value(sqlparser::ast::ValueWithSpan {
        value: sqlparser::ast::Value::Boolean(false),
        span: sqlparser::tokenizer::Span::empty(),
    })
}

/// 一元运算折叠
fn fold_unary(op: UnOp, inner: &Expr) -> Option<Expr> {
    match op {
        UnOp::Minus => match inner {
            Expr::Value(vws) => match &vws.value {
                sqlparser::ast::Value::Number(n, _) => {
                    let v: i64 = n.parse().ok()?;
                    Some(int_expr(-v))
                }
                _ => None,
            },
            Expr::UnaryOp {
                op: UnOp::Minus,
                expr: inner2,
            } => Some((**inner2).clone()),
            _ => None,
        },
        UnOp::Plus => Some(inner.clone()),
        // R3 NOT 消除：NOT NOT x → x；NOT 字面量折叠（原 fold_bool
        // 只覆盖 AND/OR 侧）
        UnOp::Not => match inner {
            Expr::UnaryOp {
                op: UnOp::Not,
                expr: inner2,
            } => Some((**inner2).clone()),
            Expr::Value(vws) => match &vws.value {
                sqlparser::ast::Value::Boolean(b) => Some(bool_expr(!b)),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

fn bool_expr(b: bool) -> Expr {
    Expr::Value(sqlparser::ast::ValueWithSpan {
        value: sqlparser::ast::Value::Boolean(b),
        span: sqlparser::tokenizer::Span::empty(),
    })
}

// ---------------------------------------------------------------------------
// R1/R2：合取拆分 + 单源下推分类（spec 12 §2）
// ---------------------------------------------------------------------------

/// R1：WHERE 谓词拆成合取项（穿透 Nested；OR 不拆——析取保持原子）
pub fn split_conjuncts(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::BinaryOp {
            op: BinOp::And,
            left,
            right,
        } => {
            let mut out = split_conjuncts(left);
            out.extend(split_conjuncts(right));
            out
        }
        Expr::Nested(inner) => split_conjuncts(inner),
        other => vec![other.clone()],
    }
}

/// 表因子键（下推目标的标识）：别名优先，无别名用表短名（小写）
pub fn factor_key(tf: &sqlparser::ast::TableFactor) -> Option<String> {
    match tf {
        sqlparser::ast::TableFactor::Table { name, alias, .. } => {
            let base = name
                .0
                .last()
                .and_then(|p| p.as_ident())
                .map(|i| i.value.to_ascii_lowercase())?;
            let key = alias
                .as_ref()
                .map(|a| a.name.value.to_ascii_lowercase())
                .unwrap_or(base);
            Some(key)
        }
        sqlparser::ast::TableFactor::Derived { alias, .. } => {
            // 派生表以 alias 名入布局（限定名 `d.col` 解析用；递归 CTE
            // 注入的 `(VALUES ...) AS r(col,...)` 依赖此键）
            alias.as_ref().map(|a| a.name.value.to_ascii_lowercase())
        }
        _ => None, // 其余因子 v1 不作下推目标
    }
}

/// 收集表达式内的标识符（限定名保前缀；CompoundIdentifier 取全路径）。
/// 实现走 sqlparser 派生 `Visit`——**按构造完备**（新 Expr 变体自动
/// 覆盖）。历史教训（ClickBench 10M q21）：手写 match 逐臂遍历漏了
/// LIKE 家族 → 列掩码丢列 → 窄行扫描后响亮报错（null 填充期为
/// 静默错值）。子查询内的标识符**不属于**本层（其计划独立求值）：
/// 以 Query 边界为深度闸。
pub fn expr_idents_pub(e: &Expr, out: &mut Vec<String>) {
    use sqlparser::ast::{Visit, Visitor};
    use std::ops::ControlFlow;

    struct IdentsCollector {
        depth: usize, // >0 = 子查询内部
        out: Vec<String>,
    }
    impl Visitor for IdentsCollector {
        type Break = ();
        fn pre_visit_query(&mut self, _q: &sqlparser::ast::Query) -> ControlFlow<()> {
            self.depth += 1;
            ControlFlow::Continue(())
        }
        fn post_visit_query(&mut self, _q: &sqlparser::ast::Query) -> ControlFlow<()> {
            self.depth -= 1;
            ControlFlow::Continue(())
        }
        fn pre_visit_expr(&mut self, e: &Expr) -> ControlFlow<()> {
            if self.depth == 0 {
                match e {
                    Expr::Identifier(id) => {
                        self.out.push(id.value.to_ascii_lowercase());
                    }
                    Expr::CompoundIdentifier(parts) => {
                        let path = parts
                            .iter()
                            .map(|i| i.value.to_ascii_lowercase())
                            .collect::<Vec<_>>()
                            .join(".");
                        if !path.is_empty() {
                            self.out.push(path);
                        }
                    }
                    _ => {}
                }
            }
            ControlFlow::Continue(())
        }
    }
    let mut v = IdentsCollector {
        depth: 0,
        out: Vec::new(),
    };
    let _ = e.visit(&mut v);
    out.extend(v.out);
}

fn expr_idents(e: &Expr, out: &mut Vec<String>) {
    expr_idents_pub(e, out)
}

/// R2：合取项的下推归属。Some(key) = 全部标识符限定且前缀同因子；
/// None = 留在 join 后（裸列名歧义 / 跨表 / 含非表因子引用）。
pub fn conjunct_target(conjunct: &Expr, factor_keys: &[String]) -> Option<String> {
    let mut idents = Vec::new();
    expr_idents(conjunct, &mut idents);
    if idents.is_empty() {
        return None; // 纯常量项：Q-1 短路已处理，不下推
    }
    let mut target: Option<String> = None;
    for id in &idents {
        let Some((prefix, _col)) = id.split_once('.') else {
            return None; // 裸列名：v1 保守不消解（spec 12 §2）
        };
        if !factor_keys.iter().any(|k| k == prefix) {
            return None; // 前缀不是本查询的因子（列别名等）——不推
        }
        match &target {
            None => target = Some(prefix.to_string()),
            Some(t) if t == prefix => {}
            _ => return None, // 跨表
        }
    }
    target
}

/// 合取项重组（单元素直返；空 = None）
pub fn and_all(mut cs: Vec<Expr>) -> Option<Expr> {
    if cs.is_empty() {
        return None;
    }
    let mut acc = cs.remove(0);
    for c in cs {
        acc = Expr::BinaryOp {
            left: Box::new(acc),
            op: BinOp::And,
            right: Box::new(c),
        };
    }
    Some(acc)
}

// ---------------------------------------------------------------------------
// O-3：投影裁剪——列需求位图（AP 列存段跳列解码的依据）
// ---------------------------------------------------------------------------

/// 单表查询的列需求位图（true = 需要）。**fail-open**：任何不确定
/// （通配投影 / 未知名 / 不可解析形态）→ None = 全解码——裁剪只在
/// 确定无损时发生。pk 列恒保留（归并键/点查下推依赖）。
fn extract_eq_pairs(on: &Expr) -> Vec<(String, String)> {
    let mut out = Vec::new();
    fn walk(e: &Expr, out: &mut Vec<(String, String)>) {
        match e {
            Expr::BinaryOp {
                left,
                op: sqlparser::ast::BinaryOperator::And,
                right,
            } => {
                walk(left, out);
                walk(right, out);
            }
            Expr::BinaryOp {
                left,
                op: sqlparser::ast::BinaryOperator::Eq,
                right,
            } => {
                let mut il = Vec::new();
                let mut ir = Vec::new();
                expr_idents_pub(left, &mut il);
                expr_idents_pub(right, &mut ir);
                if let (Some(l), Some(r)) = (il.first(), ir.first()) {
                    if l.contains('.') && r.contains('.') {
                        out.push((l.clone(), r.clone()));
                    }
                }
            }
            _ => {}
        }
    }
    walk(on, &mut out);
    out
}

pub fn rewrite_eq_copy(plan: &mut Plan2) {
    rewrite_eq_copy_walk(plan);
}

fn rewrite_eq_copy_walk(plan: &mut Plan2) {
    use crate::plan::Plan;
    match plan {
        Plan::Join {
            kind,
            left,
            right,
            on,
        } => {
            rewrite_eq_copy_walk(left);
            rewrite_eq_copy_walk(right);
            if kind == &"inner" {
                try_eq_copy(left, right, on);
            }
        }
        Plan::Filter { input, .. }
        | Plan::Project { input, .. }
        | Plan::Aggregate { input, .. }
        | Plan::Sort { input, .. }
        | Plan::Limit { input, .. }
        | Plan::Distinct { input }
        | Plan::Window { input, .. } => rewrite_eq_copy_walk(input),
        Plan::SubqueryScan { plan, .. } => rewrite_eq_copy_walk(plan),
        Plan::SemiJoin { sub, input, .. } => {
            rewrite_eq_copy_walk(input);
            rewrite_eq_copy_walk(sub);
        }
        Plan::Cte { plan, body, .. } => {
            rewrite_eq_copy_walk(plan);
            rewrite_eq_copy_walk(body);
        }
        Plan::IterativeScan {
            base, recursive, ..
        } => {
            rewrite_eq_copy_walk(base);
            rewrite_eq_copy_walk(recursive);
        }
        Plan::SetOp { left, right, .. } => {
            rewrite_eq_copy_walk(left);
            rewrite_eq_copy_walk(right);
        }
        Plan::Scan { .. } | Plan::Values => {}
    }
}

/// 一对 (col_id, op, 常量值) ——从 Filter 谓词中提取的可复制比较
#[derive(Debug, Clone)]
struct CopyablePred {
    col: String,      // 限定名 "a.x"
    op: &'static str, // ">=" | "<=" | "=" (只复制这三类)
    val: i64,         // 数值常量（order 域无关——直接用 i64 值域）
}

fn try_eq_copy(left: &mut Plan2, right: &mut Plan2, on: &Expr) {
    let pairs = extract_eq_pairs(on);
    if pairs.is_empty() {
        return;
    }
    // 从两侧 Filter 提取可复制谓词
    let l_preds = extract_copyable(left);
    let r_preds = extract_copyable(right);
    for (l_id, r_id) in &pairs {
        // l → r 方向：l 侧谓词中引用 l_id 的，改列名为 r_id 注入 r 侧
        for p in &l_preds {
            if p.col == *l_id {
                inject_copy(right, r_id, p);
            }
        }
        // r → l 方向
        for p in &r_preds {
            if p.col == *r_id {
                inject_copy(left, l_id, p);
            }
        }
    }
}

/// 从子树中提取可复制的常量比较（Filter{Scan} 内的合取项）
fn extract_copyable(node: &Plan2) -> Vec<CopyablePred> {
    use crate::plan::Plan;
    let mut out = Vec::new();
    // 只提取 Filter{Scan} 的谓词（叶子层——可安全改写）
    if let Plan::Filter { pred, input } = node {
        if matches!(&**input, Plan::Scan { .. }) {
            collect_copyable(pred, &mut out);
        }
    }
    out
}

fn collect_copyable(e: &Expr, out: &mut Vec<CopyablePred>) {
    match e {
        Expr::BinaryOp {
            left,
            op: sqlparser::ast::BinaryOperator::And,
            right,
        } => {
            collect_copyable(left, out);
            collect_copyable(right, out);
        }
        Expr::BinaryOp { left, op, right } => {
            use sqlparser::ast::BinaryOperator as BO;
            let op_s = match op {
                BO::GtEq => ">=",
                BO::LtEq => "<=",
                BO::Eq => "=",
                _ => return,
            };
            // 限定名 op 数值常量（或反向）
            for (a, b, o) in [
                (left.as_ref(), right.as_ref(), op_s),
                (
                    right.as_ref(),
                    left.as_ref(),
                    match op_s {
                        ">=" => "<=",
                        "<=" => ">=",
                        _ => "=",
                    },
                ),
            ] {
                if let (Expr::CompoundIdentifier(parts), Expr::Value(vws)) = (a, b) {
                    if parts.len() == 2 {
                        let col = format!(
                            "{}.{}",
                            parts[0].value.to_ascii_lowercase(),
                            parts[1].value.to_ascii_lowercase()
                        );
                        if let sqlparser::ast::Value::Number(n, _) = &vws.value {
                            if let Ok(v) = n.parse::<i64>() {
                                out.push(CopyablePred { col, op: o, val: v });
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// 将可复制谓词注入对侧（改列名后 AND 到 Filter 或新建 Filter）
fn inject_copy(node: &mut Plan2, target_id: &str, pred: &CopyablePred) {
    use crate::plan::Plan;
    let id = |s: &str| Expr::Identifier(sqlparser::ast::Ident::new(s));
    let num = |v: i64| {
        Expr::Value(sqlparser::ast::ValueWithSpan {
            value: sqlparser::ast::Value::Number(v.to_string(), false),
            span: sqlparser::tokenizer::Span::empty(),
        })
    };
    let target_col = target_id.split('.').next_back().unwrap_or(target_id);
    let new_pred = Expr::BinaryOp {
        left: Box::new(id(target_col)),
        op: match pred.op {
            ">=" => sqlparser::ast::BinaryOperator::GtEq,
            "<=" => sqlparser::ast::BinaryOperator::LtEq,
            _ => sqlparser::ast::BinaryOperator::Eq,
        },
        right: Box::new(num(pred.val)),
    };
    match node {
        Plan::Filter {
            pred: existing,
            input,
        } if matches!(&**input, Plan::Scan { .. }) => {
            *existing = Expr::BinaryOp {
                left: Box::new(existing.clone()),
                op: sqlparser::ast::BinaryOperator::And,
                right: Box::new(new_pred),
            };
        }
        Plan::Scan { .. } => {
            *node = Plan::Filter {
                pred: new_pred,
                input: Box::new(std::mem::replace(node, Plan::Values)),
            };
        }
        _ => {} // 非叶子——防御
    }
}

// ---------------------------------------------------------------------------
// SOTA 收口：IN Clause Rewriter（DuckDB blog 2024-11 同构）
// 单值 IN (x) → x = v（等值——可触发 eq_copy / 点查下推）
// 小范围连续整数 IN (1,2,3) → x >= 1 AND x <= 3（范围——可触发
// stat_prop / 段级 zone map 剪枝）
// 其余保持 IN 列表（步列表求值——原有路径）
// ---------------------------------------------------------------------------

/// IN 列表重写：遍历计划表达式树，找到 `col IN (v1, v2, ...)` 合取项
pub fn rewrite_in_list(plan: &mut Plan2) {
    rewrite_in_list_walk(plan);
}

fn rewrite_in_list_walk(plan: &mut Plan2) {
    use crate::plan::Plan;
    match plan {
        Plan::Filter { pred, input } => {
            rewrite_in_list_walk(input);
            *pred = rewrite_in_expr(pred);
        }
        Plan::Project { exprs, input, .. } => {
            rewrite_in_list_walk(input);
            for e in exprs.iter_mut() {
                *e = rewrite_in_expr(e);
            }
        }
        Plan::Join {
            on, left, right, ..
        } => {
            rewrite_in_list_walk(left);
            rewrite_in_list_walk(right);
            *on = rewrite_in_expr(on);
        }
        Plan::SemiJoin {
            key, sub, input, ..
        } => {
            rewrite_in_list_walk(input);
            rewrite_in_list_walk(sub);
            *key = rewrite_in_expr(key);
        }
        Plan::Aggregate { keys, input, .. } => {
            rewrite_in_list_walk(input);
            for e in keys.iter_mut() {
                *e = rewrite_in_expr(e);
            }
        }
        Plan::Sort { keys, input, .. } => {
            rewrite_in_list_walk(input);
            for (e, _) in keys.iter_mut() {
                *e = rewrite_in_expr(e);
            }
        }
        Plan::Limit { input, .. } | Plan::Distinct { input } | Plan::Window { input, .. } => {
            rewrite_in_list_walk(input)
        }
        Plan::SubqueryScan { plan, .. } => rewrite_in_list_walk(plan),
        Plan::Cte { plan, body, .. } => {
            rewrite_in_list_walk(plan);
            rewrite_in_list_walk(body);
        }
        Plan::IterativeScan {
            base, recursive, ..
        } => {
            rewrite_in_list_walk(base);
            rewrite_in_list_walk(recursive);
        }
        Plan::SetOp { left, right, .. } => {
            rewrite_in_list_walk(left);
            rewrite_in_list_walk(right);
        }
        Plan::Scan { .. } | Plan::Values => {}
    }
}

/// 表达式内 IN 列表重写（递归）
fn rewrite_in_expr(e: &Expr) -> Expr {
    match e {
        Expr::BinaryOp {
            left,
            op: sqlparser::ast::BinaryOperator::And,
            right,
        } => Expr::BinaryOp {
            left: Box::new(rewrite_in_expr(left)),
            op: sqlparser::ast::BinaryOperator::And,
            right: Box::new(rewrite_in_expr(right)),
        },
        Expr::BinaryOp { left, op, right } => Expr::BinaryOp {
            left: Box::new(rewrite_in_expr(left)),
            op: op.clone(),
            right: Box::new(rewrite_in_expr(right)),
        },
        Expr::Nested(inner) => Expr::Nested(Box::new(rewrite_in_expr(inner))),
        // IN 列表重写核心
        Expr::InList {
            expr,
            list,
            negated: false,
        } => {
            // 提取全部数值常量列表项
            let consts: Vec<i64> = list
                .iter()
                .filter_map(|item| match item {
                    Expr::Value(vws) => match &vws.value {
                        sqlparser::ast::Value::Number(n, _) => n.parse::<i64>().ok(),
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
            if consts.len() != list.len() || consts.is_empty() {
                return e.clone(); // 非全数值或空——不改
            }
            if consts.len() == 1 {
                // 单值 → 等值
                return Expr::BinaryOp {
                    left: expr.clone(),
                    op: sqlparser::ast::BinaryOperator::Eq,
                    right: Box::new(Expr::Value(sqlparser::ast::ValueWithSpan {
                        value: sqlparser::ast::Value::Number(consts[0].to_string(), false),
                        span: sqlparser::tokenizer::Span::empty(),
                    })),
                };
            }
            // 连续整数序列 → 范围
            let sorted = {
                let mut s = consts.clone();
                s.sort();
                s
            };
            let consecutive = sorted.windows(2).all(|w| w[1] == w[0] + 1);
            if consecutive && sorted.len() >= 2 {
                let lo = sorted[0];
                let hi = sorted[sorted.len() - 1];
                let num = |v: i64| {
                    Box::new(Expr::Value(sqlparser::ast::ValueWithSpan {
                        value: sqlparser::ast::Value::Number(v.to_string(), false),
                        span: sqlparser::tokenizer::Span::empty(),
                    }))
                };
                return Expr::BinaryOp {
                    left: Box::new(Expr::BinaryOp {
                        left: expr.clone(),
                        op: sqlparser::ast::BinaryOperator::GtEq,
                        right: num(lo),
                    }),
                    op: sqlparser::ast::BinaryOperator::And,
                    right: Box::new(Expr::BinaryOp {
                        left: expr.clone(),
                        op: sqlparser::ast::BinaryOperator::LtEq,
                        right: num(hi),
                    }),
                };
            }
            e.clone() // 非连续——保持 IN 列表
        }
        _ => e.clone(),
    }
}

// ---------------------------------------------------------------------------
// SOTA 收口：Reorder Filters（廉价谓词先执行——DuckDB blog 2024-11）
// Filter{Scan} 的合取链重排：等值 → 范围 → 其余（等值最廉价——
// O(1) 比较；范围次之——cmp_values；表达式求值最贵——函数/算术）
// 语义安全：AND 交换律（eager 求值下错误行为不变——两侧已求值）
// ---------------------------------------------------------------------------

pub fn rewrite_filter_order(plan: &mut Plan2) {
    rewrite_filter_order_walk(plan);
}

fn rewrite_filter_order_walk(plan: &mut Plan2) {
    use crate::plan::Plan;
    match plan {
        Plan::Filter { pred, input } => {
            rewrite_filter_order_walk(input);
            reorder_conjuncts(pred);
        }
        Plan::Project { input, .. }
        | Plan::Aggregate { input, .. }
        | Plan::Sort { input, .. }
        | Plan::Limit { input, .. }
        | Plan::Distinct { input }
        | Plan::Window { input, .. } => rewrite_filter_order_walk(input),
        Plan::SubqueryScan { plan, .. } => rewrite_filter_order_walk(plan),
        Plan::SemiJoin { sub, input, .. } => {
            rewrite_filter_order_walk(input);
            rewrite_filter_order_walk(sub);
        }
        Plan::Cte { plan, body, .. } => {
            rewrite_filter_order_walk(plan);
            rewrite_filter_order_walk(body);
        }
        Plan::IterativeScan {
            base, recursive, ..
        } => {
            rewrite_filter_order_walk(base);
            rewrite_filter_order_walk(recursive);
        }
        Plan::Join { left, right, .. } => {
            rewrite_filter_order_walk(left);
            rewrite_filter_order_walk(right);
        }
        Plan::SetOp { left, right, .. } => {
            rewrite_filter_order_walk(left);
            rewrite_filter_order_walk(right);
        }
        Plan::Scan { .. } | Plan::Values => {}
    }
}

/// 合取链按代价重排（等值 < 范围 < 表达式）
fn reorder_conjuncts(pred: &mut Expr) {
    let conjuncts = split_conjuncts(pred);
    if conjuncts.len() < 2 {
        return;
    }
    // 代价分级：0 = 等值（col = const）；1 = 范围（col >=/<=/>/< const）；
    // 2 = IsNull 族（O(1) 判空）；3 = 其他（函数/算术/嵌套）
    let rank = |e: &Expr| -> u8 {
        match e {
            Expr::BinaryOp {
                op: sqlparser::ast::BinaryOperator::Eq,
                ..
            } => 0,
            Expr::BinaryOp {
                op:
                    sqlparser::ast::BinaryOperator::GtEq
                    | sqlparser::ast::BinaryOperator::LtEq
                    | sqlparser::ast::BinaryOperator::Gt
                    | sqlparser::ast::BinaryOperator::Lt,
                ..
            } => 1,
            Expr::IsNull(_) | Expr::IsNotNull(_) => 2,
            _ => 3,
        }
    };
    let mut indexed: Vec<(u8, usize, Expr)> = conjuncts
        .into_iter()
        .enumerate()
        .map(|(i, e)| (rank(&e), i, e))
        .collect();
    // 稳定排序：rank 相同按原序（语义等价 + 确定性）
    indexed.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let reordered: Vec<Expr> = indexed.into_iter().map(|(_, _, e)| e).collect();
    *pred = and_all(reordered).expect("非空合取列表");
}

// ---------------------------------------------------------------------------
// P0：子查询内联（非相关子查询 → 常量/值列表——PG SubLink→InitPlan 同构）
// 在 eval_select 的 WHERE 求值前，遍历谓词：
// - Expr::Subquery(q) → 求值（单行单列 → 标量常量）
// - Expr::InSubquery(e, q, neg) → 求值 → InList（值列表）
// - Expr::Exists(q, neg) → 求值（行数>0 → Bool）
// 相关子查询（引用外层列）→ not_supported（诚实拒绝——v2 迭代求值）
// ---------------------------------------------------------------------------

/// 谓词中的非相关子查询内联（WHERE / HAVING 均经此）
/// `allow_correlated`：true（WHERE 位）= 相关子查询**保留原样**——
/// L1 由 build_select 落 SemiJoin（IN 合取项）、L2 由 Filter 执行臂
/// 迭代求值；false（HAVING 位）= 相关即响亮拒绝（聚合输出层无外层
/// 行上下文，迭代求值不可达）
pub fn flatten_and(e: &Expr) -> Vec<Expr> {
    match e {
        Expr::BinaryOp {
            left,
            op: sqlparser::ast::BinaryOperator::And,
            right,
        } => {
            let mut out = flatten_and(left);
            out.extend(flatten_and(right));
            out
        }
        Expr::Nested(inner) => flatten_and(inner),
        _ => vec![e.clone()],
    }
}

/// 合取项折叠回 AND 树（空序列 = None 谓词）
pub fn fold_and(mut conjuncts: Vec<Expr>) -> Option<Expr> {
    let last = conjuncts.pop()?;
    Some(
        conjuncts
            .into_iter()
            .rev()
            .fold(last, |acc, c| Expr::BinaryOp {
                left: Box::new(c),
                op: sqlparser::ast::BinaryOperator::And,
                right: Box::new(acc),
            }),
    )
}

/// 半连接候选识别：`e IN (SELECT ..)`（括号透明、Not 翻转取反）
pub fn as_semi_candidate(e: &Expr) -> Option<(Expr, sqlparser::ast::Query, bool)> {
    let inner = match e {
        Expr::Nested(i) => i.as_ref(),
        other => other,
    };
    match inner {
        Expr::InSubquery {
            expr,
            subquery,
            negated,
        } => Some(((**expr).clone(), (**subquery).clone(), *negated)),
        Expr::UnaryOp {
            expr: subj,
            op: sqlparser::ast::UnaryOperator::Not,
        } => {
            // NOT(x IN (SELECT ..)) → 反半连接（negated 翻转）
            let subj = match subj.as_ref() {
                Expr::Nested(i) => i.as_ref(),
                other => other,
            };
            match subj {
                Expr::InSubquery {
                    expr,
                    subquery,
                    negated,
                } => Some(((**expr).clone(), (**subquery).clone(), !*negated)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 子查询相关性检测：收集子查询树**全部嵌套层**的 FROM 因子（内域全
/// 域）与 WHERE/投影中的限定名前缀（含嵌套子查询内的引用——原实现不
/// 下穿 Expr::Subquery，双层相关 `IN (SELECT .. WHERE x = (SELECT ..
/// WHERE y = o.k))` 被误判非相关）。保守口径不变：非限定名视为内域
/// 引用。L1/L2 共用（build_select 落 SemiJoin 前判相关）
pub fn is_correlated(q: &sqlparser::ast::Query) -> bool {
    let mut factors: Vec<String> = Vec::new();
    let mut prefixes: Vec<String> = Vec::new();
    collect_scope(q, &mut factors, &mut prefixes);
    prefixes.iter().any(|p| !factors.contains(p))
        // 保守面：派生表因子体内含限定引用——按 UNION 臂独立作用域
        // 精确判定需完整词法作用域分析；保守判相关（多走 L2 迭代
        // 求值路径，memo 下无损；真遮蔽场景代入也不命中，等价）
        || has_derived_qualref(&q.body)
}

/// 查询体内任一派生表因子体含限定名引用（递归含嵌套派生/子查询）
fn has_derived_qualref(se: &sqlparser::ast::SetExpr) -> bool {
    match se {
        sqlparser::ast::SetExpr::Select(sel) => {
            for twj in &sel.from {
                if let sqlparser::ast::TableFactor::Derived { subquery, .. } = &twj.relation {
                    if query_has_qualref(subquery) || has_derived_qualref(&subquery.body) {
                        return true;
                    }
                }
            }
            false
        }
        sqlparser::ast::SetExpr::SetOperation { left, right, .. } => {
            has_derived_qualref(left) || has_derived_qualref(right)
        }
        sqlparser::ast::SetExpr::Query(inner) => has_derived_qualref(&inner.body),
        _ => false,
    }
}

/// 表达式树中是否存在限定名引用（保守检测——派生表体有外层引用
/// 迹象即触发相关路径）
fn query_has_qualref(q: &sqlparser::ast::Query) -> bool {
    fn expr_qual(e: &Expr) -> bool {
        let mut ids = Vec::new();
        expr_idents_pub(e, &mut ids);
        ids.iter().any(|i| i.contains('.'))
    }
    match &*q.body {
        sqlparser::ast::SetExpr::Select(sel) => {
            sel.selection.as_ref().is_some_and(expr_qual)
                || sel.projection.iter().any(|item| match item {
                    sqlparser::ast::SelectItem::UnnamedExpr(e)
                    | sqlparser::ast::SelectItem::ExprWithAlias { expr: e, .. } => expr_qual(e),
                    _ => false,
                })
        }
        _ => false,
    }
}

/// 查询树作用域收集：因子（FROM 键）+ 限定前缀（含嵌套子查询递归）
fn collect_scope(q: &sqlparser::ast::Query, factors: &mut Vec<String>, prefixes: &mut Vec<String>) {
    collect_setexpr(&q.body, factors, prefixes);
}

fn collect_setexpr(
    se: &sqlparser::ast::SetExpr,
    factors: &mut Vec<String>,
    prefixes: &mut Vec<String>,
) {
    match se {
        sqlparser::ast::SetExpr::Select(sel) => {
            for twj in &sel.from {
                if let Some(k) = factor_key(&twj.relation) {
                    if !factors.contains(&k) {
                        factors.push(k);
                    }
                }
            }
            for item in &sel.projection {
                if let sqlparser::ast::SelectItem::UnnamedExpr(e)
                | sqlparser::ast::SelectItem::ExprWithAlias { expr: e, .. } = item
                {
                    collect_scope_expr(e, factors, prefixes);
                }
            }
            if let Some(w) = &sel.selection {
                collect_scope_expr(w, factors, prefixes);
            }
        }
        sqlparser::ast::SetExpr::SetOperation { left, right, .. } => {
            collect_setexpr(left, factors, prefixes);
            collect_setexpr(right, factors, prefixes);
        }
        sqlparser::ast::SetExpr::Query(inner) => collect_scope(inner, factors, prefixes),
        _ => {}
    }
}

fn collect_scope_expr(e: &Expr, factors: &mut Vec<String>, prefixes: &mut Vec<String>) {
    fn push_prefix(prefixes: &mut Vec<String>, id: &str) {
        if let Some((p, _)) = id.split_once('.') {
            let p = p.to_ascii_lowercase();
            if !prefixes.contains(&p) {
                prefixes.push(p);
            }
        }
    }
    let mut ids = Vec::new();
    expr_idents_pub(e, &mut ids);
    for id in &ids {
        push_prefix(prefixes, id);
    }
    // 子查询位：内域因子并入全域，引用面递归（嵌套层相关可见）
    match e {
        Expr::Subquery(q) => collect_scope(q, factors, prefixes),
        Expr::InSubquery { expr, subquery, .. } => {
            collect_scope_expr(expr, factors, prefixes);
            collect_scope(subquery, factors, prefixes);
        }
        Expr::Exists { subquery, .. } => collect_scope(subquery, factors, prefixes),
        Expr::BinaryOp { left, right, .. } => {
            collect_scope_expr(left, factors, prefixes);
            collect_scope_expr(right, factors, prefixes);
        }
        Expr::Nested(inner)
        | Expr::UnaryOp { expr: inner, .. }
        | Expr::IsNull(inner)
        | Expr::IsNotNull(inner)
        | Expr::IsTrue(inner)
        | Expr::IsFalse(inner)
        | Expr::Cast { expr: inner, .. } => collect_scope_expr(inner, factors, prefixes),
        Expr::InList { expr, list, .. } => {
            collect_scope_expr(expr, factors, prefixes);
            for i in list {
                collect_scope_expr(i, factors, prefixes);
            }
        }
        Expr::Between {
            expr, low, high, ..
        } => {
            collect_scope_expr(expr, factors, prefixes);
            collect_scope_expr(low, factors, prefixes);
            collect_scope_expr(high, factors, prefixes);
        }
        Expr::Case {
            operand,
            conditions,
            else_result,
            ..
        } => {
            if let Some(o) = operand {
                collect_scope_expr(o, factors, prefixes);
            }
            for cw in conditions {
                collect_scope_expr(&cw.condition, factors, prefixes);
                collect_scope_expr(&cw.result, factors, prefixes);
            }
            if let Some(er) = else_result {
                collect_scope_expr(er, factors, prefixes);
            }
        }
        Expr::Function(f) => {
            for a in crate::scan::fn_args(f) {
                if let sqlparser::ast::FunctionArg::Unnamed(
                    sqlparser::ast::FunctionArgExpr::Expr(inner),
                ) = a
                {
                    collect_scope_expr(&inner, factors, prefixes);
                }
            }
        }
        _ => {}
    }
}
