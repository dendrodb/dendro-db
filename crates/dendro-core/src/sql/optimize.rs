//! 优化器兼容层：纯表达式/计划重写已迁移到 `dendro-sql`，core 保留
//! 依赖统计与 catalog 的两条重写链（stat prop / join order）、投影列
//! 掩码与子查询常量内联。既有 `crate::sql::optimize::*` 路径由
//! re-export 保持。

use sqlparser::ast::Expr;

pub use dendro_sql::optimize::{
    and_all, as_semi_candidate, conjunct_target, expr_idents_pub, factor_key, flatten_and,
    fold_and, is_correlated, optimize, rewrite_eq_copy, rewrite_filter_order, rewrite_in_list,
    split_conjuncts,
};

pub fn column_mask(
    select: &sqlparser::ast::Select,
    order_exprs: &[sqlparser::ast::OrderByExpr],
    schema: &crate::versioned::TableSchema,
) -> Option<Vec<bool>> {
    let ncols = schema.columns.len();
    // 通配投影 = 全列
    for item in &select.projection {
        if matches!(
            item,
            sqlparser::ast::SelectItem::Wildcard(_)
                | sqlparser::ast::SelectItem::QualifiedWildcard(..)
        ) {
            return None;
        }
    }
    let mut idents = Vec::new();
    for item in &select.projection {
        match item {
            sqlparser::ast::SelectItem::UnnamedExpr(e) => expr_idents_pub(e, &mut idents),
            sqlparser::ast::SelectItem::ExprWithAlias { expr, .. } => {
                expr_idents_pub(expr, &mut idents)
            }
            _ => return None,
        }
    }
    if let Some(w) = &select.selection {
        expr_idents_pub(w, &mut idents);
    }
    if let sqlparser::ast::GroupByExpr::Expressions(es, _) = &select.group_by {
        for e in es {
            expr_idents_pub(e, &mut idents);
        }
    }
    if let Some(h) = &select.having {
        expr_idents_pub(h, &mut idents);
    }
    for o in order_exprs {
        expr_idents_pub(&o.expr, &mut idents);
    }
    let mut mask = vec![false; ncols];
    let mut any = false;
    for id in &idents {
        // 限定名取末段（单表：限定前缀必为本表别名/表名）
        let bare = id.rsplit('.').next().unwrap_or(id);
        // 未知名（别名引用/序数等）——保守放弃（`?` 直返 None）
        let i = schema
            .columns
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(bare))?;
        mask[i] = true;
        any = true;
    }
    for &pk in &schema.pk {
        if let (i, true) = (pk as usize, (pk as usize) < ncols) {
            mask[i] = true;
            any = true;
        }
    }
    if !any || mask.iter().all(|&b| b) {
        return None; // 无列需求（异常）或全需求——不裁剪
    }
    Some(mask)
}
// ---------------------------------------------------------------------------
// SOTA P2：Statistics Propagation（DuckDB blog 2024-11）
// 等值 join a.x = b.y → 两列 [min,max] 区间交集 → 较窄侧的区间
// 作为对侧扫描过滤器注入（Zone Map 剪枝在 CBF 段级已有——这是
// 计划层的等价物，在无段统计的场景也生效）
// ---------------------------------------------------------------------------

/// 等值 join 键的区间传播：对每对 (acc_col, new_col)：
/// 1. 读两侧 ColStat [min, max]（order 域）
/// 2. 交集 = [max(lo_l, lo_r), min(hi_l, hi_r)]
/// 3. 若交集严格窄于任一侧 → 较宽侧的 Scan 上方注入范围过滤
pub fn rewrite_stat_prop(
    plan: &mut Plan2,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) {
    rewrite_stat_prop_walk(plan, db, sess);
}

fn rewrite_stat_prop_walk(
    plan: &mut Plan2,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) {
    use crate::ir::plan::Plan;
    match plan {
        Plan::Join {
            kind,
            left,
            right,
            on,
        } => {
            rewrite_stat_prop_walk(left, db, sess);
            rewrite_stat_prop_walk(right, db, sess);
            if kind == &"inner" {
                try_propagate_ranges(left, right, on, db, sess);
            }
        }
        Plan::Filter { input, .. }
        | Plan::Project { input, .. }
        | Plan::Aggregate { input, .. }
        | Plan::Sort { input, .. }
        | Plan::Limit { input, .. }
        | Plan::Distinct { input }
        | Plan::Window { input, .. } => rewrite_stat_prop_walk(input, db, sess),
        Plan::SubqueryScan { plan, .. } => rewrite_stat_prop_walk(plan, db, sess),
        Plan::SemiJoin { sub, input, .. } => {
            rewrite_stat_prop_walk(input, db, sess);
            rewrite_stat_prop_walk(sub, db, sess);
        }
        Plan::Cte { plan, body, .. } => {
            rewrite_stat_prop_walk(plan, db, sess);
            rewrite_stat_prop_walk(body, db, sess);
        }
        Plan::IterativeScan {
            base, recursive, ..
        } => {
            rewrite_stat_prop_walk(base, db, sess);
            rewrite_stat_prop_walk(recursive, db, sess);
        }
        Plan::SetOp { left, right, .. } => {
            rewrite_stat_prop_walk(left, db, sess);
            rewrite_stat_prop_walk(right, db, sess);
        }
        Plan::Scan { .. } | Plan::Values => {}
    }
}

/// 对一个 join 的等值键对做区间传播
fn try_propagate_ranges(
    left: &mut Plan2,
    right: &mut Plan2,
    on: &Expr,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) {
    // 提取 ON 的等值对（复用 join_estimate 的解析形态）
    let pairs = extract_eq_pairs(on);
    if pairs.is_empty() {
        return;
    }
    for (l_id, r_id) in pairs {
        // 定位两侧（限定名格式 "alias.col"）
        let l_parts: Vec<&str> = l_id.split('.').collect();
        let r_parts: Vec<&str> = r_id.split('.').collect();
        if l_parts.len() != 2 || r_parts.len() != 2 {
            continue;
        }
        let (l_fk, l_col) = (l_parts[0], l_parts[1]);
        let (r_fk, r_col) = (r_parts[0], r_parts[1]);

        // 读两侧统计
        let Some((l_st, _)) = stats_of_node(left, l_fk, db, sess) else {
            continue;
        };
        let Some((r_st, _)) = stats_of_node(right, r_fk, db, sess) else {
            continue;
        };
        let Some(l_cs) = col_stat(&l_st, l_col) else {
            continue;
        };
        let Some(r_cs) = col_stat(&r_st, r_col) else {
            continue;
        };

        // 交集（order 域——保序映射下区间交 = 值域交）
        let lo = l_cs.min.max(r_cs.min);
        let hi = l_cs.max.min(r_cs.max);
        if lo > hi {
            continue; // 区间不相交——不可能有匹配（谓词传播将产生空集，
                      // 但生成空过滤器语义危险——v1 跳过）
        }

        // 对较宽的一侧注入范围过滤（若交集严格窄于该侧原区间）
        inject_range_filter(left, l_fk, l_col, &l_cs, lo, hi);
        inject_range_filter(right, r_fk, r_col, &r_cs, lo, hi);
    }
}

/// 提取 ON 的等值对（`a.x = b.y` AND 链）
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

/// 子树内因子键 → 该因子的 TableStats 与表名
fn stats_of_node(
    p: &Plan2,
    factor_key: &str,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) -> Option<(crate::sql::stats::TableStats, String)> {
    use crate::ir::plan::Plan;
    fn find_scan<'a>(p: &'a Plan2, key: &str) -> Option<&'a Plan2> {
        match p {
            Plan::Scan { table, alias, .. } => {
                let k = alias.clone().unwrap_or_else(|| table.clone());
                if k == key {
                    Some(p)
                } else {
                    None
                }
            }
            Plan::Filter { input, .. } => find_scan(input, key),
            Plan::Join { left, right, .. } => {
                find_scan(left, key).or_else(|| find_scan(right, key))
            }
            _ => None,
        }
    }
    let scan = find_scan(p, factor_key)?;
    let Plan::Scan { table, .. } = scan else {
        unreachable!()
    };
    let st = crate::sql::stats::table_stats(db, sess, table)?;
    Some((st, table.clone()))
}

fn col_stat(st: &crate::sql::stats::TableStats, col: &str) -> Option<crate::sql::stats::ColStat> {
    let idx = st.names.iter().position(|n| n.eq_ignore_ascii_case(col))?;
    st.cols.get(idx).copied()
}

/// 在因子上方注入范围过滤（交集窄于原区间时）——Filter{Scan} 的
/// pred 追加 AND col >= lo AND col <= hi
fn inject_range_filter(
    node: &mut Plan2,
    _fk: &str,
    col: &str,
    cs: &crate::sql::stats::ColStat,
    lo: u64,
    hi: u64,
) {
    use crate::ir::plan::Plan;
    // 交集严格窄于原区间才注入
    if lo <= cs.min && hi >= cs.max {
        return; // 无收紧
    }
    // 定位 Filter{Scan}（有则追加，无则新建）
    match node {
        Plan::Filter { pred, input } if matches!(&**input, Plan::Scan { .. }) => {
            // 追加（AND 链）
            let range = range_expr(col, lo, hi);
            *pred = Expr::BinaryOp {
                left: Box::new(pred.clone()),
                op: sqlparser::ast::BinaryOperator::And,
                right: Box::new(range),
            };
        }
        Plan::Scan { .. } => {
            // 新建 Filter{Scan}
            let range = range_expr(col, lo, hi);
            *node = Plan::Filter {
                pred: range,
                input: Box::new(std::mem::replace(node, Plan::Values)),
            };
        }
        _ => {} // 非叶子形态——v1 不注入（reorder 保证叶子，但防御）
    }
}

/// order 域区间 → SQL 范围谓词（lo/hi → i64 值域——定点解码）
fn range_expr(col: &str, lo: u64, hi: u64) -> Expr {
    // order 域 → i64（v ^ (1<<63) 的逆）
    let lo_v = (lo ^ (1u64 << 63)) as i64;
    let hi_v = (hi ^ (1u64 << 63)) as i64;
    let id = |s: &str| Expr::Identifier(sqlparser::ast::Ident::new(s));
    let num = |v: i64| {
        Expr::Value(sqlparser::ast::ValueWithSpan {
            value: sqlparser::ast::Value::Number(v.to_string(), false),
            span: sqlparser::tokenizer::Span::empty(),
        })
    };
    // col >= lo AND col <= hi（使用裸列名——Filter{Scan} 内单因子无歧义）
    Expr::BinaryOp {
        left: Box::new(Expr::BinaryOp {
            left: Box::new(id(col)),
            op: sqlparser::ast::BinaryOperator::GtEq,
            right: Box::new(num(lo_v)),
        }),
        op: sqlparser::ast::BinaryOperator::And,
        right: Box::new(Expr::BinaryOp {
            left: Box::new(id(col)),
            op: sqlparser::ast::BinaryOperator::LtEq,
            right: Box::new(num(hi_v)),
        }),
    }
}

// ---------------------------------------------------------------------------
// O-4'：join reorder（INNER 链贪心重排——spec 12 §4 前置收口）
// ---------------------------------------------------------------------------

/// 因子槽（重排分析单元：叶子 Scan 或下推后的 Filter{Scan}）
struct JoinFactor {
    key: String,
    node: Plan2,
    /// 该因子**到达时**的 ON（左深链第 k 步的 ON 归属第 k 个到达因子）
    on: Expr,
    est: u64,
}

/// Plan 局部别名（避免与顶层 Plan 名冲突的占位——实际用 ir::plan::Plan）
type Plan2 = crate::ir::plan::Plan;

/// ON 的因子引用集（限定名前缀；裸名 → 无法判定归属 → None 即保守放弃）
fn on_factor_refs(on: &Expr, keys: &[String]) -> Option<Vec<String>> {
    let mut ids = Vec::new();
    crate::sql::optimize::expr_idents_pub(on, &mut ids);
    let mut out = Vec::new();
    for id in &ids {
        let Some((prefix, _)) = id.split_once('.') else {
            return None; // 裸名：归属不明——保守不重排
        };
        if !keys.iter().any(|k| k == prefix) {
            return None; // 引用链外标识（列别名等）——放弃
        }
        if !out.iter().any(|k| k == prefix) {
            out.push(prefix.to_string());
        }
    }
    Some(out)
}

/// INNER join 链贪心重排（left-deep 保持）：
/// 1. 链上全部 INNER 且 ≥3 因子；叶子 = Scan / Filter{Scan}；
///    任一 LEFT / 嵌套非链形态 → 不动
/// 2. 连通性：每步选「ON 引用 ⊆ 已选集 ∪ 自身」的因子中估算最小者
/// 3. 估算：scan_est（下推谓词后）× join_est（等值键 NDV：pk 精确/
///    整数区间/缺省回退）——无统计（est 全 0）不重排
///
/// 语义安全性：INNER ⋈ 可交换结合（输出**行序**随序变化——无序多重集
/// 等价，common §1.1 口径；有 ORDER BY 的查询排序在最终输出前）
pub fn rewrite_join_order(
    plan: &mut Plan2,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) {
    if has_wildcard_projection(plan) {
        return; // 纯通配投影：输出列序 = join 序——重排改变客户端可见
                // schema（SELECT * / INSERT…SELECT * 位置契约）。AST 路径
                // 输出 FROM 序；计划路径须保持一致（评审 P0）
    }
    rewrite_join_order_walk(plan, db, sess);
}

/// 计划任意 Project 节点带 wildcard 标记（含 SetOp 分支内）
fn has_wildcard_projection(p: &Plan2) -> bool {
    use crate::ir::plan::Plan;
    match p {
        Plan::Project {
            wildcard, input, ..
        } => *wildcard || has_wildcard_projection(input),
        Plan::Filter { input, .. }
        | Plan::Aggregate { input, .. }
        | Plan::Sort { input, .. }
        | Plan::Limit { input, .. }
        | Plan::Distinct { input }
        | Plan::Window { input, .. } => has_wildcard_projection(input),
        Plan::SubqueryScan { plan, .. } => has_wildcard_projection(plan),
        Plan::SemiJoin { sub, input, .. } => {
            has_wildcard_projection(input) || has_wildcard_projection(sub)
        }
        Plan::Cte { plan, body, .. } => {
            has_wildcard_projection(plan) || has_wildcard_projection(body)
        }
        Plan::IterativeScan {
            base, recursive, ..
        } => has_wildcard_projection(base) || has_wildcard_projection(recursive),
        Plan::Join { left, right, .. } | Plan::SetOp { left, right, .. } => {
            has_wildcard_projection(left) || has_wildcard_projection(right)
        }
        Plan::Scan { .. } | Plan::Values => false,
    }
}

fn rewrite_join_order_walk(
    plan: &mut Plan2,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) {
    use crate::ir::plan::Plan;
    match plan {
        Plan::Join {
            kind, left, right, ..
        } if kind == &"inner" => {
            rewrite_join_order_walk(left, db, sess);
            rewrite_join_order_walk(right, db, sess);
            try_reorder_chain(plan, db, sess);
        }
        Plan::Join { left, right, .. } => {
            // LEFT：子链内部仍可重排（外层结构不动）
            rewrite_join_order_walk(left, db, sess);
            rewrite_join_order_walk(right, db, sess);
        }
        Plan::Filter { input, .. }
        | Plan::Project { input, .. }
        | Plan::Aggregate { input, .. }
        | Plan::Sort { input, .. }
        | Plan::Limit { input, .. }
        | Plan::Distinct { input }
        | Plan::Window { input, .. } => rewrite_join_order_walk(input, db, sess),
        Plan::SubqueryScan { plan, .. } => rewrite_join_order_walk(plan, db, sess),
        Plan::SemiJoin { sub, input, .. } => {
            rewrite_join_order_walk(input, db, sess);
            rewrite_join_order_walk(sub, db, sess);
        }
        Plan::Cte { plan, body, .. } => {
            rewrite_join_order_walk(plan, db, sess);
            rewrite_join_order_walk(body, db, sess);
        }
        Plan::IterativeScan {
            base, recursive, ..
        } => {
            rewrite_join_order_walk(base, db, sess);
            rewrite_join_order_walk(recursive, db, sess);
        }
        Plan::SetOp { left, right, .. } => {
            rewrite_join_order_walk(left, db, sess);
            rewrite_join_order_walk(right, db, sess);
        }
        Plan::Scan { .. } | Plan::Values => {}
    }
}

/// 链提取：Join{Join{...}, leaf_k, on_k}（左深）——叶子带各自到达 ON
fn try_reorder_chain(
    plan: &mut Plan2,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) {
    use crate::ir::plan::Plan;
    // 收集（沿左脊——克隆快照遍历，重排是小树、克隆成本可忽略；
    // 直接 &mut 左脊遍历与右侧不可变读互斥借用，得不偿失）
    let mut factors: Vec<JoinFactor> = Vec::new();
    let mut cursor: &Plan2 = plan;
    loop {
        match cursor {
            Plan::Join {
                kind,
                left,
                right,
                on,
            } if kind == &"inner" => {
                // 右因子必须是叶子（Scan / Filter{Scan}）
                let (key, node) = match &**right {
                    Plan::Scan { table, alias, .. } => (
                        alias.clone().unwrap_or_else(|| table.clone()),
                        (**right).clone(),
                    ),
                    Plan::Filter { .. } if matches!(&**right, Plan::Filter { .. }) => {
                        let Plan::Filter { input, .. } = &**right else {
                            unreachable!()
                        };
                        let Plan::Scan { table, alias, .. } = &**input else {
                            return; // Filter 下非 Scan——非叶子形态
                        };
                        (
                            alias.clone().unwrap_or_else(|| table.clone()),
                            (**right).clone(),
                        )
                    }
                    _ => return, // 右侧子树非叶子（bushy）——不动
                };
                let on = on.clone();
                factors.push(JoinFactor {
                    key,
                    node,
                    on,
                    est: 0,
                });
                cursor = left;
            }
            _ => break,
        }
    }
    // 链底（最左因子）
    let bottom = cursor.clone();
    let (first_key, first_node) = match &bottom {
        Plan::Scan { table, alias, .. } => (
            alias.clone().unwrap_or_else(|| table.clone()),
            bottom.clone(),
        ),
        Plan::Filter { input, .. } if matches!(&**input, Plan::Scan { .. }) => {
            let Plan::Scan { table, alias, .. } = &**input else {
                unreachable!()
            };
            (
                alias.clone().unwrap_or_else(|| table.clone()),
                bottom.clone(),
            )
        }
        _ => return, // 链底非简单叶子——不动
    };
    factors.push(JoinFactor {
        key: first_key,
        node: first_node,
        on: Expr::Value(sqlparser::ast::ValueWithSpan {
            value: sqlparser::ast::Value::Boolean(true),
            span: sqlparser::tokenizer::Span::empty(),
        }), // 首因子无到达 ON
        est: 0,
    });
    if factors.len() < 3 {
        return; // <3 因子：O-4 构建侧已覆盖——不重排（避免无谓行序扰动）
    }
    // 估算（无统计 → 全 0 → 不重排）
    let keys: Vec<String> = factors.iter().map(|f| f.key.clone()).collect();
    for f in factors.iter_mut() {
        let (table, _alias, pushed_pred) = factor_parts(&f.node);
        let st = crate::sql::stats::table_stats(db, sess, &table);
        let est = match &st {
            Some(st) => {
                // 下推谓词（Filter{Scan} 形态的 pred）
                crate::sql::stats::scan_est(st, pushed_pred.as_ref())
            }
            None => 0,
        };
        if est == 0 && st.is_some() {
            return; // 有表无段统计（表名解析失败/无段）——保守不动
        }
        f.est = est;
    }
    if factors.iter().any(|f| f.est == 0) {
        return; // 任一无统计 → 放弃（半估半猜的重排比不排危险）
    }
    // 待决边模型：ON 不是"因子的到达条件"而是"因子集上的边"——
    // 消费于其引用集全部就位的那一步（AND 合并为该步 join ON）；
    // 首放置不消费边（哑 ON 丢弃）；候选必须至少连通一条待决边
    //（防笛卡尔积）。首因子取最小 est（真实语义：无 ON 约束首步）。
    let mut pending: Vec<Expr> = factors
        .iter()
        .filter(|f| !is_true_expr(&f.on))
        .map(|f| f.on.clone())
        .collect();
    let mut remaining: Vec<JoinFactor> = factors;
    remaining.sort_by_key(|f| f.est);
    let first = remaining.remove(0);
    let mut acc_keys = vec![first.key.clone()];
    let mut acc_est = first.est;
    let mut acc_node = first.node;
    // 已放置因子（键→表名）——join_estimate acc 侧定位用（P1 修：
    // 原查 remaining 未放置集——属主必不在其中）
    let first_table = factor_parts(&acc_node).0;
    let mut acc_placed: Vec<(String, String)> = vec![(first.key.clone(), first_table)];
    let total = acc_keys.len() + remaining.len();
    while !remaining.is_empty() {
        let mut best: Option<(usize, Vec<usize>, u64)> = None; // (因子, 消费边序号, est)
        for (i, f) in remaining.iter().enumerate() {
            // 连通性：某条待决边引用 ⊆ acc ∪ {f}
            let mut consumable: Vec<usize> = Vec::new();
            for (pi, on) in pending.iter().enumerate() {
                let Some(refs) = on_factor_refs(on, &keys) else {
                    continue; // 裸名/外引用边——不可判定（保守：不消费）
                };
                if refs.iter().all(|r| r == &f.key || acc_keys.contains(r)) {
                    consumable.push(pi);
                }
            }
            if consumable.is_empty() {
                continue; // 不连通——防笛卡尔积
            }
            // 估算：消费边中首个可解等值；否则扫描估算回退
            let est = consumable
                .iter()
                .filter_map(|&pi| {
                    join_estimate(
                        &pending[pi],
                        &acc_keys,
                        &acc_placed,
                        &remaining,
                        i,
                        db,
                        sess,
                        acc_est,
                    )
                })
                .next()
                .unwrap_or(f.est);
            if best.as_ref().is_none_or(|(_, _, e)| est < *e) {
                best = Some((i, consumable, est));
            }
        }
        let Some((bi, consumable, best_est)) = best else {
            return; // 无候选（连通性锁死）——还原不重排
        };
        let f = remaining.remove(bi);
        // 消费边 AND 合并为该步 ON（保序：pending 序）
        let mut step_on: Option<Expr> = None;
        for &pi in consumable.iter().rev() {
            let on = pending.remove(pi);
            step_on = Some(match step_on {
                None => on,
                Some(acc) => Expr::BinaryOp {
                    left: Box::new(on),
                    op: sqlparser::ast::BinaryOperator::And,
                    right: Box::new(acc),
                },
            });
        }
        let step_on = step_on.expect("consumable 非空必有 ON");
        let f_table = factor_parts(&f.node).0;
        acc_node = Plan::Join {
            kind: "inner",
            on: step_on,
            left: Box::new(acc_node),
            right: Box::new(f.node),
        };
        acc_keys.push(f.key.clone());
        acc_placed.push((f.key.clone(), f_table));
        acc_est = best_est;
    }
    if pending.is_empty() && acc_keys.len() == total {
        *plan = acc_node;
    }
    // 残留 pending（不可判定边）→ 不重排（保守）
}

fn is_true_expr(e: &Expr) -> bool {
    matches!(
        e,
        Expr::Value(vws) if matches!(vws.value, sqlparser::ast::Value::Boolean(true))
    )
}

/// 叶子因子的 (表名, 别名, 下推谓词)
fn factor_parts(node: &Plan2) -> (String, Option<String>, Option<Expr>) {
    use crate::ir::plan::Plan;
    match node {
        Plan::Scan { table, alias, .. } => (table.clone(), alias.clone(), None),
        Plan::Filter { pred, input } => {
            let Plan::Scan { table, alias, .. } = &**input else {
                unreachable!()
            };
            (table.clone(), alias.clone(), Some(pred.clone()))
        }
        _ => unreachable!("factor_parts 只接受叶子"),
    }
}

/// 等值 join 估算：ON 的 `a.x = b.y`（一侧在 acc、一侧在新）→
/// max(ndv) 分数；ON 不可解（非等值/键不可解）→ None（回退扫描估算）
#[allow(clippy::too_many_arguments)] // 贪心估算上下文——内聚闭包不可拆
fn join_estimate(
    on: &Expr,
    acc_keys: &[String],
    acc_placed: &[(String, String)],
    remaining: &[JoinFactor],
    pick: usize,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
    acc_est: u64,
) -> Option<u64> {
    // 等值对提取（单等值；AND 链取首个可解等值——v1）
    let Expr::BinaryOp {
        left,
        op: sqlparser::ast::BinaryOperator::Eq,
        right,
    } = on
    else {
        return None;
    };
    let mut ids_l = Vec::new();
    let mut ids_r = Vec::new();
    expr_idents_pub(left, &mut ids_l);
    expr_idents_pub(right, &mut ids_r);
    let (id_l, id_r) = (ids_l.first()?, ids_r.first()?);
    // 归属：一侧 acc 一侧新
    let new_key = &remaining[pick].key;
    let (acc_id, new_id) = if id_l.starts_with(&format!("{new_key}.")) {
        (id_r.clone(), id_l.clone())
    } else if id_r.starts_with(&format!("{new_key}.")) {
        (id_l.clone(), id_r.clone())
    } else {
        return None; // 双侧同域（acc 内自关联式 ON）——不估
    };
    let acc_col = acc_id.split('.').next_back()?.to_string();
    let acc_fk = acc_id.split('.').next()?.to_string();
    if !acc_keys.contains(&acc_fk) {
        return None;
    }
    let new_col = new_id.split('.').next_back()?.to_string();
    // 新因子 NDV
    let (n_table, _, n_pred) = factor_parts(&remaining[pick].node);
    let n_st = crate::sql::stats::table_stats(db, sess, &n_table)?;
    let n_est = crate::sql::stats::scan_est(&n_st, n_pred.as_ref());
    let n_is_pk = is_pk_col(&n_table, &new_col, db, sess);
    let n_an = crate::sql::stats::load_analyze(db, sess, &n_table);
    let n_ndv = crate::sql::stats::col_ndv_ex(&n_st, n_an.as_deref(), &new_col, n_is_pk);
    // acc 侧：因子表定位（列名→表——acc 内哪张表含该键；v1 遍历 acc 因子
    // 的表名，col_ndv 命中者）——保守：任一 acc 表含列即可
    // acc 侧定位（P1 修）：**已放置集**按因子键精确匹配——原在
    // remaining（未放置）中查，属主必不在其中（恒 None 或误取他表 NDV）
    let a_table = acc_placed
        .iter()
        .find(|(k, _)| *k == acc_fk)
        .map(|(_, t)| t.clone())?;
    let a_st = crate::sql::stats::table_stats(db, sess, &a_table)?;
    if !a_st.names.iter().any(|n| n.eq_ignore_ascii_case(&acc_col)) {
        return None;
    }
    let a_is_pk = is_pk_col(&a_table, &acc_col, db, sess);
    let a_an = crate::sql::stats::load_analyze(db, sess, &a_table);
    let a_ndv = crate::sql::stats::col_ndv_ex(&a_st, a_an.as_deref(), &acc_col, a_is_pk);
    Some(crate::sql::stats::join_est_rows(
        acc_est, n_est, a_ndv, n_ndv,
    ))
}

/// 列是否该表 pk（schema 查询）
fn is_pk_col(
    table: &str,
    col: &str,
    db: &crate::engine::Database,
    sess: &crate::engine::Session,
) -> bool {
    crate::sql::scan::resolve_table(db, &sess.branch, table)
        .map(|resolved| {
            resolved.0.pk.iter().any(|&p| {
                resolved
                    .0
                    .columns
                    .get(p as usize)
                    .is_some_and(|c| c.name.eq_ignore_ascii_case(col))
            })
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sql::parse_batch;
    use sqlparser::ast::Statement;

    fn optimize_where(sql: &str) -> String {
        let stmts = parse_batch(sql, crate::sql::SqlDialect::Pg).unwrap();
        match &stmts[0] {
            Statement::Query(q) => {
                if let sqlparser::ast::SetExpr::Select(sel) = q.body.as_ref() {
                    let optimized = optimize(sel.selection.as_ref().unwrap());
                    format!("{optimized}")
                } else {
                    panic!("expected select")
                }
            }
            _ => panic!("expected query"),
        }
    }

    #[test]
    fn constant_folding_arithmetic() {
        assert_eq!(optimize_where("SELECT * FROM t WHERE 1 + 2 = 3"), "3 = 3");
        assert_eq!(
            optimize_where("SELECT * FROM t WHERE 10 * 3 = 30"),
            "30 = 30"
        );
    }

    #[test]
    fn bool_simplification_and_true() {
        let r = optimize_where("SELECT * FROM t WHERE TRUE AND id = 1");
        assert!(!r.contains("TRUE"), "TRUE AND 未被消除: {r}");
    }

    #[test]
    fn complex_expr_preserved() {
        let r = optimize_where("SELECT * FROM t WHERE id + 1 = 2");
        assert!(r.contains("id"), "列引用不应被消除: {r}");
    }
}

pub fn inline_subqueries(
    db: &crate::engine::Database,
    sess: &mut crate::engine::Session,
    e: &mut Expr,
    snapshot: u64,
    allow_correlated: bool,
) -> Result<(), crate::error::SqlError> {
    inline_walk(db, sess, e, snapshot, allow_correlated)
}

fn inline_walk(
    db: &crate::engine::Database,
    sess: &mut crate::engine::Session,
    e: &mut Expr,
    snapshot: u64,
    allow_correlated: bool,
) -> Result<(), crate::error::SqlError> {
    use crate::types::SqlValue;
    // 相关性检测：收集子查询 FROM 表的全部列名（内域），然后检查
    // WHERE/投影中的限定名前缀是否引用内域外的表（真相关）。
    // 非限定名视为内域引用（子查询自身列——保守不标相关）。
    //（v1 的"尝试求值"法：域外列解析 Err 被 apply_predicates 静默
    // 吞掉 → 空集 → avg=NULL → 恒假——子查询"成功"返回错误结果）
    match e {
        // 标量子查询：(SELECT max(v) FROM t) → 常量
        Expr::Subquery(q) => {
            if is_correlated(q) {
                if allow_correlated {
                    return Ok(());
                }
                return Err(crate::error::SqlError::not_supported(
                    "correlated scalar subquery in HAVING (v2: iterative evaluation)",
                ));
            }
            let tv = match crate::sql::scan::eval_query(db, sess, q, snapshot) {
                Ok(tv) => tv,
                Err(e) if e.state == "42703" => {
                    // 列不存在——外层列引用（相关子查询）
                    if allow_correlated {
                        return Ok(());
                    }
                    return Err(crate::error::SqlError::not_supported(
                        "correlated scalar subquery in HAVING (v2: iterative evaluation)",
                    ));
                }
                Err(e) => return Err(e),
            };
            if tv.rows.len() == 1 && tv.names.len() == 1 {
                let v = tv.rows[0][0].clone();
                *e = sql_value_to_expr(&v);
            } else if tv.rows.is_empty() {
                *e = sql_value_to_expr(&SqlValue::Null);
            } else {
                return Err(crate::error::SqlError::not_supported(
                    "scalar subquery returned multiple rows",
                ));
            }
            Ok(())
        }
        // IN 子查询：v IN (SELECT id FROM t) → v IN (v1, v2, ...)
        //（合取项位的非相关形态不走此——lower_subqueries 保留给
        // build_select 落 SemiJoin；这里只兜非合取位/HAVING 位）
        Expr::InSubquery {
            expr,
            subquery,
            negated,
        } => {
            if is_correlated(subquery) {
                if allow_correlated {
                    return Ok(());
                }
                return Err(crate::error::SqlError::not_supported(
                    "correlated IN subquery in HAVING (v2: iterative evaluation)",
                ));
            }
            let tv = match crate::sql::scan::eval_query(db, sess, subquery, snapshot) {
                Ok(tv) => tv,
                Err(e) if e.state == "42703" => {
                    if allow_correlated {
                        return Ok(());
                    }
                    return Err(crate::error::SqlError::not_supported(
                        "correlated IN subquery in HAVING (v2: iterative evaluation)",
                    ));
                }
                Err(e) => return Err(e),
            };
            let list: Vec<Expr> = tv.rows.iter().map(|r| sql_value_to_expr(&r[0])).collect();
            *e = Expr::InList {
                expr: expr.clone(),
                list,
                negated: *negated,
            };
            Ok(())
        }
        // EXISTS：EXISTS (SELECT ...) → Bool
        Expr::Exists { subquery, negated } => {
            if is_correlated(subquery) {
                if allow_correlated {
                    return Ok(());
                }
                return Err(crate::error::SqlError::not_supported(
                    "correlated EXISTS in HAVING (v2: iterative evaluation)",
                ));
            }
            let tv = match crate::sql::scan::eval_query(db, sess, subquery, snapshot) {
                Ok(tv) => tv,
                Err(e) if e.state == "42703" => {
                    if allow_correlated {
                        return Ok(());
                    }
                    return Err(crate::error::SqlError::not_supported(
                        "correlated EXISTS in HAVING (v2: iterative evaluation)",
                    ));
                }
                Err(e) => return Err(e),
            };
            let exists = !tv.rows.is_empty();
            *e = sql_value_to_expr(&SqlValue::Bool(if *negated { !exists } else { exists }));
            Ok(())
        }
        // 递归：二元/嵌套/InList/Case 等容器
        Expr::BinaryOp { left, right, op: _ } => {
            inline_walk(db, sess, left, snapshot, allow_correlated)?;
            inline_walk(db, sess, right, snapshot, allow_correlated)
        }
        Expr::Nested(inner) => inline_walk(db, sess, inner, snapshot, allow_correlated),
        Expr::UnaryOp { expr: inner, op: _ } => {
            inline_walk(db, sess, inner, snapshot, allow_correlated)
        }
        Expr::IsNull(inner)
        | Expr::IsNotNull(inner)
        | Expr::IsTrue(inner)
        | Expr::IsFalse(inner) => inline_walk(db, sess, inner, snapshot, allow_correlated),
        Expr::InList {
            expr,
            list,
            negated: _,
        } => {
            inline_walk(db, sess, expr, snapshot, allow_correlated)?;
            for item in list.iter_mut() {
                inline_walk(db, sess, item, snapshot, allow_correlated)?;
            }
            Ok(())
        }
        Expr::Between {
            expr,
            low,
            high,
            negated: _,
        } => {
            inline_walk(db, sess, expr, snapshot, allow_correlated)?;
            inline_walk(db, sess, low, snapshot, allow_correlated)?;
            inline_walk(db, sess, high, snapshot, allow_correlated)
        }
        Expr::Cast { expr: inner, .. } => inline_walk(db, sess, inner, snapshot, allow_correlated),
        _ => Ok(()),
    }
}

// ---------------------------------------------------------------------------
pub(crate) fn sql_value_to_expr(v: &crate::types::SqlValue) -> Expr {
    use crate::types::SqlValue;
    let vws = |val: sqlparser::ast::Value| {
        Expr::Value(sqlparser::ast::ValueWithSpan {
            value: val,
            span: sqlparser::tokenizer::Span::empty(),
        })
    };
    match v {
        SqlValue::Null => Expr::Value(sqlparser::ast::ValueWithSpan {
            value: sqlparser::ast::Value::Null,
            span: sqlparser::tokenizer::Span::empty(),
        }),
        SqlValue::Bool(b) => vws(sqlparser::ast::Value::Boolean(*b)),
        SqlValue::Int64(i) => vws(sqlparser::ast::Value::Number(i.to_string(), false)),
        SqlValue::Int32(i) => vws(sqlparser::ast::Value::Number(i.to_string(), false)),
        SqlValue::Float64(f) => vws(sqlparser::ast::Value::Number(f.to_string(), false)),
        SqlValue::Utf8(s) => vws(sqlparser::ast::Value::SingleQuotedString(s.clone())),
        SqlValue::Date32(d) => vws(sqlparser::ast::Value::Number(d.to_string(), false)),
        SqlValue::TimestampMs(t) => vws(sqlparser::ast::Value::Number(t.to_string(), false)),
        SqlValue::Bytes(b) => vws(sqlparser::ast::Value::SingleQuotedString(
            String::from_utf8_lossy(b).to_string(),
        )),
    }
}
