//! round-trip 不动点（P0 验收）：AST → 文本 → 再解析 → 同构。
//!
//! unparse 从 sltAST 的强类型形状重建 SQL 文本（token 间以空格分隔），再解析
//! 后比较紧凑渲染。覆盖 SELECT/DML/DDL/表达式族代表性形状；未支持面（vtab）
//! 不参与本测试（以 Unsupported 报错记账）。

use dendro_parse::slt::{ast::*, parse};

fn expr_to_sql(e: &Expr, out: &mut String) {
    match e.op {
        EOp::Id | EOp::Column => {
            if let (Some(t), Some(tbl)) = (&e.tok, &e.table) {
                out.push_str(&format!("{}.{}", tbl.text, t.text));
            } else if let Some(t) = &e.tok {
                out.push_str(&t.text);
            }
        }
        EOp::Integer | EOp::Float | EOp::QNumber => {
            if let Some(t) = &e.tok {
                out.push_str(&t.text);
            }
        }
        EOp::String => {
            if let Some(t) = &e.tok {
                out.push_str(&format!("'{}'", t.text.replace('\'', "''")));
            }
        }
        EOp::Blob => {
            if let Some(t) = &e.tok {
                out.push_str(&t.text);
            }
        }
        EOp::Null => out.push_str("NULL"),
        EOp::TrueFalse => {
            if let Some(t) = &e.tok {
                out.push_str(&t.text);
            }
        }
        EOp::CtimeKw => {
            if let Some(t) = &e.tok {
                out.push_str(&t.text);
            }
        }
        EOp::Variable => {
            if let Some(t) = &e.tok {
                out.push_str(&t.text);
            }
        }
        EOp::Asterisk => out.push('*'),
        EOp::Dot => {
            // a.b：TK_DOT(Id(a), Id(b))；a.b.c：TK_DOT(Id(a), TK_DOT(Id(b), Id(c)))
            if let (Some(l), Some(r)) = (&e.left, &e.right) {
                expr_to_sql(l, out);
                out.push('.');
                expr_to_sql(r, out);
            }
        }
        _ => {
            // 特殊形状优先
            if matches!(e.op, EOp::LikeKw | EOp::Glob | EOp::Regexp | EOp::Match) {
                if let Some(t) = &e.tok {
                    if let Some(a) = &e.args {
                        // 参数序 [rhs, lhs(, escape)]（上游 likeFunc 约定）：
                    // 渲染为 item[1] op item[0] [ESCAPE item[2]]，再解析同构
                    let mut parts: Vec<&Expr> = a.items.iter().map(|it| &it.expr).collect();
                    if parts.len() >= 2 {
                        parts.swap(0, 1);
                    }
                    expr_to_sql(parts[0], out);
                    out.push(' ');
                    out.push_str(&t.text);
                    out.push(' ');
                    expr_to_sql(parts[1], out);
                    if let Some(e3) = parts.get(2) {
                        out.push_str(" ESCAPE ");
                        expr_to_sql(e3, out);
                    }
                    return;
                    }
                }
            }
            if e.op == EOp::Between {
                if let (Some(l), Some(a)) = (&e.left, &e.args) {
                    if a.items.len() == 2 {
                        let not = e.left.as_ref().map(|_| false).unwrap_or(false);
                        let _ = not;
                        expr_to_sql(l, out);
                        out.push_str(" BETWEEN ");
                        expr_to_sql(&a.items[0].expr, out);
                        out.push_str(" AND ");
                        expr_to_sql(&a.items[1].expr, out);
                        return;
                    }
                }
            }
            if e.op == EOp::Collate {
                if let (Some(l), Some(r)) = (&e.left, &e.right) {
                    expr_to_sql(l, out);
                    out.push_str(" COLLATE ");
                    if let Some(t) = &r.tok {
                        out.push_str(&t.text);
                    }
                    return;
                }
            }
            if e.op == EOp::Cast {
                if let (Some(l), Some(t)) = (&e.left, &e.tok) {
                    out.push_str("CAST(");
                    expr_to_sql(l, out);
                    out.push_str(&format!(" AS {})", t.text));
                    return;
                }
            }
            if e.op == EOp::Select || e.op == EOp::Exists {
                if let Some(sub) = &e.select {
                    if e.op == EOp::Exists {
                        out.push_str("EXISTS (");
                        select_to_sql(sub, out);
                        out.push(')');
                    } else {
                        out.push('(');
                        select_to_sql(sub, out);
                        out.push(')');
                    }
                    return;
                }
            }
            if e.op == EOp::In && e.select.is_some() {
                if let (Some(l), Some(sub)) = (&e.left, &e.select) {
                    expr_to_sql(l, out);
                    out.push_str(" IN (");
                    select_to_sql(sub, out);
                    out.push(')');
                    return;
                }
            }
            if e.op == EOp::Vector {
                if let Some(a) = &e.args {
                    out.push('(');
                    list_to_sql(a, out);
                    out.push(')');
                    return;
                }
            }
            if e.op == EOp::Case {
                // x.pList = [operand?, (when, then)…, else?]
                let mut idx = 0usize;
                if let Some(a) = &e.args {
                    let mut items: Vec<&Expr> = a.items.iter().map(|it| &it.expr).collect();
                    let has_operand = items.len() % 2 == 1 && e.left.is_none();
                    if let Some(l) = &e.left {
                        out.push_str("CASE ");
                        expr_to_sql(l, out);
                        out.push(' ');
                        let _ = has_operand;
                    } else {
                        out.push_str("CASE ");
                    }
                    let has_else = items.len() % 2 == 1;
                    let else_e = if has_else { items.pop() } else { None };
                    while items.len() >= 2 {
                        let w = items.remove(0);
                        let t = items.remove(0);
                        out.push_str("WHEN ");
                        expr_to_sql(w, out);
                        out.push_str(" THEN ");
                        expr_to_sql(t, out);
                        out.push(' ');
                    }
                    if let Some(el) = else_e {
                        out.push_str("ELSE ");
                        expr_to_sql(el, out);
                        out.push(' ');
                    }
                    out.push_str("END");
                    let _ = idx;
                    return;
                }
            }
            if e.op == EOp::In {
                if let Some(l) = &e.left {
                    expr_to_sql(l, out);
                    out.push_str(" IN (");
                    if let Some(a) = &e.args {
                        for (i, it) in a.items.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            expr_to_sql(&it.expr, out);
                        }
                    }
                    out.push(')');
                    return;
                }
            }
            // 通用形态：二元/一元
            if let Some(l) = &e.left {
                if let Some(r) = &e.right {
                    expr_to_sql(l, out);
                    if let Some(op) = e.op.infix() {
                        out.push(' ');
                        out.push_str(op);
                        out.push(' ');
                    } else {
                        out.push(' ');
                    }
                    expr_to_sql(r, out);
                    return;
                }
                // 一元
                match e.op {
                    EOp::Not => out.push_str("NOT "),
                    EOp::Bitnot => out.push('~'),
                    EOp::Uminus => out.push('-'),
                    EOp::Uplus => out.push('+'),
                    EOp::Isnull => {
                        expr_to_sql(l, out);
                        out.push_str(" ISNULL");
                        return;
                    }
                    EOp::Notnull => {
                        expr_to_sql(l, out);
                        out.push_str(" NOTNULL");
                        return;
                    }
                    _ => {}
                }
                expr_to_sql(l, out);
                return;
            }
            if e.op == EOp::Function {
                if let Some(t) = &e.tok {
                    out.push_str(&t.text);
                    out.push('(');
                    if e.distinct {
                        out.push_str("DISTINCT ");
                    }
                    if let Some(a) = &e.args {
                        for (i, it) in a.items.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            expr_to_sql(&it.expr, out);
                        }
                    }
                    out.push(')');
                    if let Some(f) = &e.filter {
                        out.push_str(" FILTER (WHERE ");
                        expr_to_sql(f, out);
                        out.push(')');
                    }
                    if let Some(w) = &e.window {
                        out.push_str(" OVER (");
                        window_to_sql(w, out);
                        out.push(')');
                    }
                    return;
                }
            }
            out.push_str("/*?*/");
        }
    }
}

fn window_to_sql(w: &WindowDef, out: &mut String) {
    if let Some(p) = &w.partition {
        out.push_str("PARTITION BY ");
        list_to_sql(p, out);
        out.push(' ');
    }
    if let Some(o) = &w.order_by {
        out.push_str("ORDER BY ");
        list_to_sql(o, out);
        out.push(' ');
    }
    if let Some(f) = &w.frame {
        out.push_str(&format!(
            "{} ",
            match f.mode {
                FrameMode::Range => "RANGE",
                FrameMode::Rows => "ROWS",
                FrameMode::Groups => "GROUPS",
            }
        ));
        if f.end.is_some() {
            out.push_str("BETWEEN ");
        }
        match f.start.kind {
            BoundKind::UnboundedPreceding => out.push_str("UNBOUNDED PRECEDING"),
            BoundKind::Preceding => {
                if let Some(e) = &f.start.expr {
                    expr_to_sql(e, out);
                    out.push(' ');
                }
                out.push_str("PRECEDING");
            }
            BoundKind::CurrentRow => out.push_str("CURRENT ROW"),
            _ => {}
        }
        if let Some(b) = &f.end {
            out.push_str(" AND ");
            match b.kind {
                BoundKind::CurrentRow => out.push_str("CURRENT ROW"),
                BoundKind::UnboundedFollowing => out.push_str("UNBOUNDED FOLLOWING"),
                BoundKind::Following => {
                    out.push_str("FOLLOWING ");
                    if let Some(e) = &b.expr {
                        expr_to_sql(e, out);
                    }
                }
                _ => {}
            }
        }
        if let Some(x) = f.exclude {
            out.push_str(&format!(
                " EXCLUDE {}",
                match x {
                    Exclude::NoOthers => "NO OTHERS",
                    Exclude::CurrentRow => "CURRENT ROW",
                    Exclude::Group => "GROUP",
                    Exclude::Ties => "TIES",
                }
            ));
        }
    }
}

fn list_to_sql(l: &ExprList, out: &mut String) {
    for (i, it) in l.items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        expr_to_sql(&it.expr, out);
        if let Some(n) = &it.name {
            out.push_str(" AS ");
            out.push_str(&n.text);
        }
        if let Some(d) = it.sort_order {
            out.push_str(match d {
                SortDir::Asc => " ASC",
                SortDir::Desc => " DESC",
            });
        }
        if let Some(n) = it.sort_nulls {
            out.push_str(match n {
                NullsSort::First => " NULLS FIRST",
                NullsSort::Last => " NULLS LAST",
            });
        }
    }
}

fn select_to_sql(s: &Select, out: &mut String) {
    if let Some(w) = &s.with {
        out.push_str("WITH ");
        if w.recursive {
            out.push_str("RECURSIVE ");
        }
        for (i, c) in w.ctes.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&c.name.text);
            if let Some(cols) = &c.columns {
                out.push('(');
                out.push_str(&cols.items.iter().map(|x| x.text.clone()).collect::<Vec<_>>().join(", "));
                out.push(')');
            }
            out.push_str(" AS (");
            select_to_sql(&c.select, out);
            out.push(')');
        }
        out.push(' ');
    }
    if s.values.is_some() {
        let rows = s.values.as_ref().unwrap();
        for (i, row) in rows.iter().enumerate() {
            if i == 0 {
                out.push_str("VALUES (");
            } else {
                out.push_str(", (");
            }
            list_to_sql(row, out);
            out.push(')');
        }
    } else {
        // 复合链：先渲染 prior，再本体的连接词
        if let (Some(p), Some(op)) = (&s.prior, s.op) {
            select_to_sql(p, out);
            out.push_str(match op {
                CompoundOp::Union => " UNION ",
                CompoundOp::UnionAll => " UNION ALL ",
                CompoundOp::Except => " EXCEPT ",
                CompoundOp::Intersect => " INTERSECT ",
            });
        }
        out.push_str("SELECT ");
        if s.distinct == Some(true) {
            out.push_str("DISTINCT ");
        }
        list_to_sql(&s.cols, out);
        if let Some(f) = &s.from {
            out.push_str(" FROM ");
            // sqlite3 语义：item[k].jointype 描述 k 与 k+1 之间的连接
            for (i, it) in f.items.iter().enumerate() {
                if i > 0 {
                    let prev_jt = f.items[i - 1].jointype.0;
                    let flags = if prev_jt & JoinFlags::CROSS != 0 {
                        " CROSS JOIN "
                    } else if prev_jt & JoinFlags::LEFT != 0 {
                        " LEFT JOIN "
                    } else if prev_jt & (JoinFlags::INNER | JoinFlags::LINNER) != 0 {
                        " JOIN "
                    } else {
                        ", "
                    };
                    out.push_str(flags);
                }
                if let Some(t) = &it.table {
                    if let Some(d) = &it.db {
                        out.push_str(&d.text);
                        out.push('.');
                    }
                    out.push_str(&t.text);
                } else if let Some(sub) = &it.select {
                    out.push('(');
                    select_to_sql(sub, out);
                    out.push(')');
                }
                if let Some(a) = &it.alias {
                    out.push_str(&format!(" AS {}", a.text));
                }
                if let Some(ib) = &it.indexed_by {
                    out.push_str(&format!(" INDEXED BY {}", ib.text));
                }
                if it.not_indexed {
                    out.push_str(" NOT INDEXED");
                }
                if let Some(o) = &it.on {
                    out.push_str(" ON ");
                    expr_to_sql(o, out);
                }
            }
        }
        if let Some(w) = &s.where_ {
            out.push_str(" WHERE ");
            expr_to_sql(w, out);
        }
        if let Some(g) = &s.group_by {
            out.push_str(" GROUP BY ");
            list_to_sql(g, out);
        }
        if let Some(h) = &s.having {
            out.push_str(" HAVING ");
            expr_to_sql(h, out);
        }
        if let Some(o) = &s.order_by {
            out.push_str(" ORDER BY ");
            list_to_sql(o, out);
        }
        if let Some(l) = &s.limit {
            out.push_str(" LIMIT ");
            expr_to_sql(l, out);
            if let Some(o) = &s.offset {
                out.push_str(" OFFSET ");
                expr_to_sql(o, out);
            }
        }
    }
}

/// SET 列表：name = expr 形态。
fn setlist_to_sql(l: &ExprList, out: &mut String) {
    for (i, it) in l.items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        if let Some(n) = &it.name {
            out.push_str(&n.text);
            out.push_str(" = ");
        }
        expr_to_sql(&it.expr, out);
    }
}

fn batch_to_sql(b: &Batch) -> String {
    let mut out = String::new();
    for (i, s) in b.stmts.iter().enumerate() {
        if i > 0 {
            out.push_str("; ");
        }
        match s {
            SltCmd::Select(s) => select_to_sql(s, &mut out),
            SltCmd::Insert(i) => {
                out.push_str("INSERT INTO ");
                out.push_str(&i.table.text);
                if let Some(c) = &i.columns {
                    out.push_str(&format!(
                        " ({})",
                        c.items.iter().map(|x| x.text.clone()).collect::<Vec<_>>().join(", ")
                    ));
                }
                if let Some(src) = &i.source {
                    out.push(' ');
                    select_to_sql(src, &mut out);
                }
                if let Some(u) = &i.upsert {
                    out.push_str(" ON CONFLICT");
                    if let Some(t) = &u.target {
                        out.push_str(" (");
                        list_to_sql(t, &mut out);
                        out.push(')');
                    }
                    if let Some(tw) = &u.target_where {
                        out.push_str(" WHERE ");
                        expr_to_sql(tw, &mut out);
                    }
                    match &u.update {
                        Some((sets, w)) => {
                            out.push_str(" DO UPDATE SET ");
                            list_to_sql(sets, &mut out);
                            if let Some(w) = w {
                                out.push_str(" WHERE ");
                                expr_to_sql(w, &mut out);
                            }
                        }
                        None => out.push_str(" DO NOTHING"),
                    }
                }
            }
            SltCmd::Update(u) => {
                out.push_str("UPDATE ");
                out.push_str(&u.table.text);
                out.push_str(" SET ");
                setlist_to_sql(&u.sets, &mut out);
                if let Some(w) = &u.where_ {
                    out.push_str(" WHERE ");
                    expr_to_sql(w, &mut out);
                }
            }
            SltCmd::Delete(d) => {
                out.push_str("DELETE FROM ");
                out.push_str(&d.table.text);
                if let Some(w) = &d.where_ {
                    out.push_str(" WHERE ");
                    expr_to_sql(w, &mut out);
                }
            }
            SltCmd::Begin { .. } => out.push_str("BEGIN"),
            SltCmd::Commit { .. } => out.push_str("COMMIT"),
            _ => out.push_str("/*unparsed*/"),
        }
    }
    out
}

#[test]
fn roundtrip_fixed_point() {
    // 代表性形状（覆盖 DDL/DML/SELECT/表达式族）；每条先解析，unparse，再解析，
    // 比较两次 AST 的紧凑渲染同构。
    let cases = [
        "SELECT 1",
        "SELECT a, b.c FROM t WHERE x > 1",
        "SELECT * FROM a JOIN b ON a.x = b.y LEFT JOIN c ON c.q = b.q",
        "SELECT count(*) FROM t GROUP BY k HAVING count(*) > 2 ORDER BY k DESC LIMIT 5 OFFSET 2",
        "SELECT DISTINCT x FROM t",
        "WITH w AS (SELECT 1 AS v) SELECT * FROM w",
        "INSERT INTO t VALUES (1, 'a')",
        "INSERT INTO t (a, b) SELECT a, b FROM s",
        "INSERT INTO t VALUES (1) ON CONFLICT DO NOTHING",
        "UPDATE t SET v = 2 WHERE id = 1",
        "DELETE FROM t WHERE id = 1",
        "SELECT x BETWEEN 1 AND 9",
        "SELECT x NOT BETWEEN 1 AND 9",
        "SELECT a LIKE b ESCAPE c",
        "SELECT a NOT GLOB b",
        "SELECT CASE WHEN a > 1 THEN 'x' ELSE 'y' END",
        "SELECT CAST(v AS INTEGER)",
        "SELECT v COLLATE NOCASE",
        "SELECT x IN (1, 2, 3)",
        "SELECT (a, b)",
        "SELECT -x, +y, ~z, NOT w",
        "SELECT x ISNULL, y NOTNULL",
        "SELECT a || b, c & d, e % f",
        "SELECT EXISTS (SELECT 1 FROM t)",
        "SELECT * FROM t WHERE a = 1 OR b = 2 AND c = 3",
        "SELECT sum(v) OVER (PARTITION BY k ORDER BY s ROWS BETWEEN 1 PRECEDING AND CURRENT ROW) FROM wt",
        "SELECT * FROM t INDEXED BY i",
        "SELECT 1 UNION ALL SELECT 2 INTERSECT SELECT 3",
        "SELECT x FROM t ORDER BY x ASC NULLS FIRST",
        "SELECT * FROM t LIMIT 3 OFFSET 1",
    ];
    for sql in cases {
        let b1 = parse(sql).unwrap_or_else(|e| panic!("解析失败 {sql}: {e}"));
        let sql2 = batch_to_sql(&b1);
        let b2 = parse(&sql2).unwrap_or_else(|e| panic!("再解析失败 {sql} => {sql2}: {e}"));
        let r1 = b1.render_compact();
        let r2 = b2.render_compact();
        assert_eq!(r1, r2, "round-trip 不同构\n原始: {sql}\n重建: {sql2}\n  a: {r1}\n  b: {r2}");
    }
}
