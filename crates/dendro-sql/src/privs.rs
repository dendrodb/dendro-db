//! Pure table-reference / privilege-bit walk.  Policy enforcement (owner,
//! ACL, view recursion) stays in `dendro-core`; this module only answers
//! "which tables does this statement touch, and with which bits?".

use sqlparser::ast::{GrantObjects, Grantee, Query, SetExpr, Statement, TableFactor};

pub const PRIV_SELECT: u8 = 1;
pub const PRIV_INSERT: u8 = 2;
pub const PRIV_UPDATE: u8 = 4;
pub const PRIV_DELETE: u8 = 8;
pub const PRIV_ALL: u8 = PRIV_SELECT | PRIV_INSERT | PRIV_UPDATE | PRIV_DELETE;

/// Statement → [(table, required bits)].
pub fn required_privs(stmt: &Statement) -> Vec<(String, u8)> {
    let mut out = Vec::new();
    collect_stmt(stmt, &mut out);
    out
}

fn collect_stmt(stmt: &Statement, out: &mut Vec<(String, u8)>) {
    match stmt {
        Statement::Query(q) => query_tables(q, PRIV_SELECT, out),
        Statement::Insert(ins) => {
            if let sqlparser::ast::TableObject::TableName(name) = &ins.table {
                out.push((obj_name(name), PRIV_INSERT));
            }
            if let Some(src) = &ins.source {
                query_tables(src, PRIV_SELECT, out);
            }
        }
        Statement::Update(upd) => {
            factor_tables(&upd.table, PRIV_UPDATE, out);
        }
        Statement::Delete(del) => {
            for t in &del.tables {
                out.push((obj_name(t), PRIV_DELETE));
            }
            match &del.from {
                sqlparser::ast::FromTable::WithFromKeyword(from)
                | sqlparser::ast::FromTable::WithoutKeyword(from) => {
                    for twj in from {
                        factor_tables(twj, PRIV_DELETE, out);
                    }
                }
            }
        }
        Statement::Truncate(tr) => {
            for t in &tr.table_names {
                out.push((obj_name(&t.name), PRIV_DELETE));
            }
        }
        Statement::CreateView(cv) => query_tables(&cv.query, PRIV_SELECT, out),
        Statement::Explain { statement, .. } => collect_stmt(statement, out),
        _ => {}
    }
}

pub fn obj_name(n: &sqlparser::ast::ObjectName) -> String {
    n.0.iter()
        .filter_map(|p| p.as_ident().map(|i| i.value.clone()))
        .collect::<Vec<_>>()
        .join(".")
        .to_ascii_lowercase()
}

fn query_tables(q: &Query, bits: u8, out: &mut Vec<(String, u8)>) {
    setexpr_tables(&q.body, bits, out);
}

fn setexpr_tables(se: &SetExpr, bits: u8, out: &mut Vec<(String, u8)>) {
    match se {
        SetExpr::Select(sel) => {
            for twj in &sel.from {
                factor_tables(twj, bits, out);
            }
        }
        SetExpr::SetOperation { left, right, .. } => {
            setexpr_tables(left, bits, out);
            setexpr_tables(right, bits, out);
        }
        SetExpr::Query(inner) => query_tables(inner, bits, out),
        _ => {}
    }
}

fn factor_tables(twj: &sqlparser::ast::TableWithJoins, bits: u8, out: &mut Vec<(String, u8)>) {
    factor_table(&twj.relation, bits, out);
    for j in &twj.joins {
        factor_table(&j.relation, bits, out);
    }
}

fn factor_table(tf: &TableFactor, bits: u8, out: &mut Vec<(String, u8)>) {
    match tf {
        TableFactor::Table { name, .. } => out.push((obj_name(name), bits)),
        TableFactor::Derived { subquery, .. } => query_tables(subquery, bits, out),
        _ => {}
    }
}

/// Re-exported for callers that need the grantee spelling.
pub fn grantee_obj_name(n: &sqlparser::ast::ObjectName) -> String {
    obj_name(n)
}

/// Not used by the pure API yet; kept here so the core's grant parser can
/// share the same identifier rules in a later phase.
pub fn grant_targets(objs: &Option<GrantObjects>) -> Option<Vec<String>> {
    match objs {
        Some(GrantObjects::Tables(names)) => Some(names.iter().map(obj_name).collect()),
        _ => None,
    }
}

pub fn grantee_name(g: &Grantee) -> Option<String> {
    match &g.name {
        Some(sqlparser::ast::GranteeName::ObjectName(n)) => Some(obj_name(n)),
        _ => None,
    }
}
