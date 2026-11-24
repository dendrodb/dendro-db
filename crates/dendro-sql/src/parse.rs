//! SQL parsing: sqlparser wrapper with the three dialect profiles and
//! positional-placeholder normalization.  Pure: no engine/session state.

use sqlparser::ast::Statement;
use sqlparser::parser::Parser;

use crate::dialect::SqlDialect;
use crate::error::{Result, SqlError};

/// Parse a SQL batch.  Branch-family statements are intercepted by the
/// execution layer (their grammar is non-standard); this crate only parses
/// what sqlparser can express, plus the time-travel fallback dialect.
pub fn parse_batch(sql: &str, dialect: SqlDialect) -> Result<Vec<Statement>> {
    let profile = dialect.profile();
    let parser_dialect: &dyn sqlparser::dialect::Dialect = profile.parser();
    let parse = |d: &dyn sqlparser::dialect::Dialect| {
        Parser::new(d)
            .try_with_sql(sql)
            .map_err(|e| SqlError::syntax(short_err(&e)))?
            .parse_statements()
            .map_err(|e| SqlError::syntax(short_err(&e)))
    };
    match parse(parser_dialect) {
        Ok(mut stmts) => {
            if profile.positional_placeholders() {
                crate::dialect::normalize_positional(&mut stmts);
            }
            Ok(stmts)
        }
        Err(e) => {
            if sql.to_ascii_uppercase().contains("FOR SYSTEM_TIME") {
                return parse(&TimeTravelDialect);
            }
            Err(e)
        }
    }
}

/// Debug-stable parse entry used by tooling and parse-idempotence tests.
pub fn parse_only(sql: &str, dialect: SqlDialect) -> std::result::Result<String, String> {
    parse_batch(sql, dialect)
        .map(|stmts| format!("{stmts:?}"))
        .map_err(|e| e.message)
}

/// sqlparser only enables table versioning for a few dialects; this fallback
/// is used solely for `FOR SYSTEM_TIME` re-parsing.
#[derive(Debug)]
struct TimeTravelDialect;

impl sqlparser::dialect::Dialect for TimeTravelDialect {
    fn supports_table_versioning(&self) -> bool {
        true
    }
    fn is_identifier_start(&self, c: char) -> bool {
        c.is_alphabetic() || c == '_' || c == '#'
    }
    fn is_identifier_part(&self, c: char) -> bool {
        c.is_alphanumeric() || c == '_' || c == '$' || c == '#'
    }
}

fn short_err(e: &sqlparser::parser::ParserError) -> String {
    e.to_string()
        .lines()
        .next()
        .unwrap_or("parse error")
        .to_string()
}

/// Split a batch while respecting quotes, comments and dollar quoting.
/// Kept in the frontend because both dendro's execution layer and external
/// consumers need identical statement boundaries.
pub fn split_statements(sql: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = sql.chars().collect();
    let mut i = 0usize;
    let n = chars.len();
    while i < n {
        let c = chars[i];
        if c == '\'' {
            cur.push(c);
            i += 1;
            while i < n {
                cur.push(chars[i]);
                if chars[i] == '\'' {
                    if i + 1 < n && chars[i + 1] == '\'' {
                        cur.push('\'');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == '"' || c == '`' {
            let q = c;
            cur.push(c);
            i += 1;
            while i < n {
                cur.push(chars[i]);
                if chars[i] == q {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == '-' && i + 1 < n && chars[i + 1] == '-' {
            while i < n && chars[i] != '\n' {
                cur.push(chars[i]);
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < n && chars[i + 1] == '*' {
            while i < n {
                cur.push(chars[i]);
                if chars[i] == '*' && i + 1 < n && chars[i + 1] == '/' {
                    cur.push('/');
                    i += 2;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == '$' {
            let mut tag = String::from("$");
            let mut j = i + 1;
            while j < n && (chars[j].is_alphanumeric() || chars[j] == '_') {
                tag.push(chars[j]);
                j += 1;
            }
            if j < n && chars[j] == '$' {
                tag.push('$');
                let rest: String = chars[j + 1..].iter().collect();
                if let Some(pos) = rest.find(&tag) {
                    for &ch in &chars[i..=j] {
                        cur.push(ch);
                    }
                    let inner: Vec<char> = rest[..pos].chars().collect();
                    cur.extend(inner);
                    cur.push_str(&tag);
                    i = j + 1 + pos + tag.chars().count();
                    continue;
                }
            }
        }
        if c == ';' {
            out.push(std::mem::take(&mut cur));
            i += 1;
            continue;
        }
        cur.push(c);
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positional_placeholders_are_normalized_per_statement() {
        let mut st = parse_batch(
            "SELECT a FROM t WHERE b = ? AND c <> 'why?' AND d = ?",
            SqlDialect::Sqlite,
        )
        .unwrap();
        let text = format!("{}", st.remove(0));
        assert!(text.contains("$1"), "{text}");
        assert!(text.contains("$2"), "{text}");
        assert!(parse_batch("SELECT a FROM t WHERE b = ?", SqlDialect::Pg).is_err());
    }

    #[test]
    fn split_respects_quotes_and_dollar_quoting() {
        let parts = split_statements("SELECT ';'; SELECT $$ ; $$; -- ;\nSELECT 3");
        assert_eq!(parts.len(), 3, "{parts:?}");
    }
}
