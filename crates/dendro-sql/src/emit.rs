//! IR v2 P4b2: target SQL emission + `EXPLAIN MIGRATION` rendering.
//!
//! [`emit_target_sql`] turns a verified source-dialect SSA module into target
//! SQL for `pg-16`, `mysql-8.0` or `sqlite-3.50`:
//!
//! 1. [`dendro_ir::legalize_apply`] runs on a **clone** of the caller's module,
//!    so legalization never mutates the input;
//! 2. the resulting plan root is decoded back to the v1 [`Plan`] with
//!    [`ssa_to_plan`];
//! 3. [`plan_to_sql`] renders the generic SQL statement;
//! 4. `PreserveAsComment` hints from the report are prepended as `/* ... */`.
//!
//! # Scope
//!
//! P4b2 emits **queries only**, and only shapes that pass the P4a capability
//! table: the baseline relation ops (`std.scan`/`values`/`filter`/`project`/
//! `join`/`aggregate`/`distinct`/`sort`/`limit`/`setop`) plus the typed
//! expression ops produced by the SQLite frontend.  DML/DDL (`INSERT`,
//! `UPDATE`, `DELETE`, `RETURNING`, upsert, …) has no SQL emission yet: those
//! shapes fail either in [`legalize_apply`] (e.g. `std.upsert`, `pg.returning`
//! on MySQL) or in [`ssa_to_plan`]/[`plan_to_sql`] and surface as an explicit
//! [`EmitError`].  Relation ops still missing from the P4a matrix
//! (`std.window`, `std.cte`, `std.subquery_scan`, `std.semi_join`) fail closed
//! with a capability error instead of being emitted on a guess.  Nothing is
//! silently skipped.
//!
//! # Dialect gaps (deliberate, tracked)
//!
//! The renderer is the shared `plan_to_sql` output, so the result is one
//! portable statement.  Since P4b2 only localizes identifier quoting:
//!
//! - identifiers use `"..."` for PG/SQLite and `` `...` `` for MySQL;
//! - `LIMIT n OFFSET m` is emitted for all targets.  MySQL/SQLite require a
//!   `LIMIT` when `OFFSET` is present, so an offset-only plan is not localized
//!   (PG accepts it).  `LIMIT ... OFFSET` itself is valid in all three;
//! - SQL string concatenation (`||`) and some type names are still the generic
//!   form and are not rewritten per dialect (`CONCAT`, target type spellings);
//! - native/translated hints keep their old placement: a hint that the target
//!   supports (`Native`) or an equivalent (`Translated`) is **not** positioned
//!   in the emitted text yet.  Emitting such a module is an explicit
//!   [`EmitError::Unsupported`] rather than silently dropping the hint; only
//!   `PreserveAsComment` is rendered, and explicitly dropped hints are already
//!   recorded in the report.
//!
//! These are documented gaps, not silent approximations: callers see the
//! report and an `Unsupported` error when a shape cannot be emitted.

use std::fmt;

use dendro_ir::legalize::{
    legalize_apply, HintDisposition, LegalizeError, MigrationPolicy, MigrationReport, MigrationStep,
};
use dendro_ir::LossKind;
use dendro_ir::{lookup_op, lookup_target, Module, ValueDef, ValueId};

use crate::ssa_bridge::ssa_to_plan;
use crate::unparse::{plan_to_sql, Unsupported};

/// Successful target emission: SQL text plus the legalization dispositions that
/// produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmitOutput {
    pub sql: String,
    pub report: MigrationReport,
}

/// Why target SQL emission failed.
///
/// Both variants are hard failures: a target statement is either emitted or
/// reported, never approximated silently.
#[derive(Debug)]
pub enum EmitError {
    /// Legalization rejected the module or could not apply its rewrite plan
    /// (unknown target, policy rejection, unregistered recipe, …).
    Legalize(LegalizeError),
    /// The module legalized, but the resulting plan has no SQL emission for
    /// this target (undecodable op/shape, unrenderable plan node, or a hint that
    /// would need target-specific placement).
    Unsupported { target: String, detail: String },
}

impl fmt::Display for EmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EmitError::Legalize(error) => write!(f, "legalization failed: {error}"),
            EmitError::Unsupported { target, detail } => {
                write!(f, "target `{target}` cannot emit this query: {detail}")
            }
        }
    }
}

impl std::error::Error for EmitError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EmitError::Legalize(error) => Some(error),
            EmitError::Unsupported { .. } => None,
        }
    }
}

/// Which quoting/localization rule applies to a capability target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TargetDialect {
    Pg,
    MySql,
    Sqlite,
}

fn target_dialect(target: &str) -> Option<TargetDialect> {
    let profile = lookup_target(target)?;
    match profile.dialect {
        "pg" => Some(TargetDialect::Pg),
        "mysql" => Some(TargetDialect::MySql),
        "sqlite" => Some(TargetDialect::Sqlite),
        _ => None,
    }
}

/// Legalize a clone of `module` for `target`, decode `root` back to a v1 plan
/// and render it as target SQL.
///
/// The caller's `module` is never mutated.  The root is taken from the module's
/// `std.return` when present (legalization may have redirected a dropped
/// op's uses), otherwise from `root`; hint wrappers around the returned
/// relation are peeled so `root` may be the result of a hint op.
pub fn emit_target_sql(
    module: &Module,
    root: ValueId,
    target: &str,
    policy: MigrationPolicy,
) -> Result<EmitOutput, EmitError> {
    let dialect = target_dialect(target).ok_or_else(|| {
        EmitError::Legalize(LegalizeError::UnknownTarget {
            target: target.to_string(),
        })
    })?;

    let mut legalized = module.clone();
    let report = legalize_apply(&mut legalized, target, policy).map_err(EmitError::Legalize)?;

    let returned = returned_root(&legalized).unwrap_or(root);
    let plan_root =
        peel_hint_wrappers(&legalized, returned).map_err(|detail| EmitError::Unsupported {
            target: target.to_string(),
            detail,
        })?;
    let plan = ssa_to_plan(&legalized, plan_root).map_err(|detail| EmitError::Unsupported {
        target: target.to_string(),
        detail: format!("cannot decode query plan: {detail}"),
    })?;
    let sql = plan_to_sql(&plan).map_err(|Unsupported(detail)| EmitError::Unsupported {
        target: target.to_string(),
        detail: format!("cannot render query: {detail}"),
    })?;
    let sql = localize_identifiers(&sql, dialect);
    let sql = prepend_hint_comments(&sql, &report, target)?;

    Ok(EmitOutput { sql, report })
}

/// The operand of `std.return`, i.e. the query value the module actually
/// returns.  Single-function query modules are the P4b2 input contract.
fn returned_root(module: &Module) -> Option<ValueId> {
    module
        .ops
        .iter()
        .find(|op| op.name == "std.return")
        .and_then(|op| op.operands.first().copied())
}

/// Follow hint wrapper ops down to the underlying relation.  A hint op carries
/// its input as operand 0 and its comment text is already in the report, so
/// decoding starts at the wrapped relation.  A hint without an input has no
/// relation to emit.
fn peel_hint_wrappers(module: &Module, root: ValueId) -> Result<ValueId, String> {
    let mut current = root;
    // Each step moves to an operand 0 defined earlier; bound the walk so a
    // malformed cyclic module becomes an error instead of a hang.
    for _ in 0..=module.ops.len() {
        let Some(value) = module.values.get(current.0 as usize) else {
            return Err(format!("root value %{} is out of range", current.0));
        };
        let ValueDef::Op { op, .. } = value.def else {
            return Ok(current);
        };
        let Some(operation) = module.ops.get(op.0 as usize) else {
            return Err(format!("root value %{} has an out-of-range op", current.0));
        };
        let is_hint = lookup_op(&operation.name).is_some_and(|info| info.is_hint());
        if !is_hint {
            return Ok(current);
        }
        let Some(&input) = operation.operands.first() else {
            return Err(format!(
                "hint `{}` has no input relation to emit",
                operation.name
            ));
        };
        current = input;
    }
    Err("hint wrapper cycle while resolving the query root".to_string())
}

/// Rewrite `"identifier"` quoting for the target.  The renderer only emits
/// double-quoted identifiers (`q()` in `unparse`); single-quoted SQL literals
/// are left untouched.
fn localize_identifiers(sql: &str, dialect: TargetDialect) -> String {
    if dialect != TargetDialect::MySql {
        return sql.to_string();
    }
    let chars: Vec<char> = sql.chars().collect();
    let mut out = String::with_capacity(sql.len());
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '\'' {
            // Copy a single-quoted string verbatim, including `''` escapes.
            out.push(ch);
            index += 1;
            while index < chars.len() {
                let c = chars[index];
                out.push(c);
                index += 1;
                if c == '\'' {
                    if chars.get(index) == Some(&'\'') {
                        out.push('\'');
                        index += 1;
                    } else {
                        break;
                    }
                }
            }
            continue;
        }
        if ch != '"' {
            out.push(ch);
            index += 1;
            continue;
        }
        // Quoted identifier: `""` is an escaped quote inside it.
        index += 1;
        let mut ident = String::new();
        while index < chars.len() {
            let c = chars[index];
            index += 1;
            if c == '"' {
                if chars.get(index) == Some(&'"') {
                    ident.push('"');
                    index += 1;
                } else {
                    break;
                }
            } else {
                ident.push(c);
            }
        }
        out.push('`');
        out.push_str(&ident.replace('`', "``"));
        out.push('`');
    }
    out
}

/// Prepend `PreserveAsComment` hints, deterministically ordered.
///
/// `Native`/`Translated` hints need target-specific placement that P4b2 does
/// not implement; silently omitting a hint the policy says is supported would
/// hide a downgrade, so those modules fail closed.  `Dropped` hints are already
/// recorded in `report.dropped`.
fn prepend_hint_comments(
    sql: &str,
    report: &MigrationReport,
    target: &str,
) -> Result<String, EmitError> {
    let mut hints: Vec<_> = report.hints.iter().collect();
    hints.sort_by(|a, b| {
        a.op.cmp(&b.op)
            .then_with(|| disposition_name(a.disposition).cmp(disposition_name(b.disposition)))
            .then_with(|| a.text.cmp(&b.text))
    });

    let mut comments = Vec::new();
    for hint in hints {
        match hint.disposition {
            HintDisposition::PreserveAsComment => {
                let text = hint
                    .text
                    .as_deref()
                    .map(sanitize_comment)
                    .unwrap_or_default();
                comments.push(format!("/* {}: {text} */", hint.op));
            }
            HintDisposition::Dropped => {}
            HintDisposition::Native | HintDisposition::Translated => {
                return Err(EmitError::Unsupported {
                    target: target.to_string(),
                    detail: format!(
                        "hint `{}` is {} on this target, but target hint placement/translation \
                         is not implemented in P4b2 (use hint_fallback=drop or preserve it as \
                         a comment)",
                        hint.op,
                        disposition_name(hint.disposition)
                    ),
                });
            }
        }
    }
    if comments.is_empty() {
        return Ok(sql.to_string());
    }
    comments.push(sql.to_string());
    Ok(comments.join("\n"))
}

/// A SQL block comment cannot contain `*/`; keep the payload readable and
/// close-safe instead of truncating it.
fn sanitize_comment(text: &str) -> String {
    text.replace("*/", "* /")
}

fn disposition_name(disposition: HintDisposition) -> &'static str {
    match disposition {
        HintDisposition::Native => "native",
        HintDisposition::Translated => "translated",
        HintDisposition::PreserveAsComment => "preserve_as_comment",
        HintDisposition::Dropped => "dropped",
    }
}

/// Render a [`MigrationReport`] as the human-readable `EXPLAIN MIGRATION`
/// text.  Every section is present (with a count), entries are sorted by op
/// name, and loss levels are explicit.
pub fn render_migration_report(report: &MigrationReport) -> String {
    let mut out = String::new();
    out.push_str("EXPLAIN MIGRATION\n");
    out.push_str(&format!(
        "summary: native={} exact={} lossy={} dropped={} hints={} errors={}\n",
        report.native.len(),
        report.exact.len(),
        report.lossy.len(),
        report.dropped.len(),
        report.hints.len(),
        report.errors.len()
    ));

    render_steps(&mut out, "native", &report.native);
    render_steps(&mut out, "exact", &report.exact);
    render_steps(&mut out, "lossy", &report.lossy);
    render_steps(&mut out, "dropped", &report.dropped);

    out.push_str(&format!("hints ({})\n", report.hints.len()));
    let mut hints: Vec<_> = report.hints.iter().collect();
    hints.sort_by(|a, b| {
        a.op.cmp(&b.op)
            .then_with(|| disposition_name(a.disposition).cmp(disposition_name(b.disposition)))
            .then_with(|| a.text.cmp(&b.text))
    });
    for hint in hints {
        let text = hint.text.as_deref().unwrap_or("-");
        out.push_str(&format!(
            "  - {} | disposition={} | text={} | {}\n",
            hint.op,
            disposition_name(hint.disposition),
            text,
            hint.detail
        ));
    }

    out.push_str(&format!("errors ({})\n", report.errors.len()));
    let mut errors: Vec<_> = report.errors.iter().collect();
    errors.sort_by(|a, b| {
        a.op.cmp(&b.op)
            .then_with(|| a.target.cmp(&b.target))
            .then_with(|| a.message.cmp(&b.message))
    });
    for error in errors {
        out.push_str(&format!(
            "  - {} @ {} | {}\n",
            error.op, error.target, error.message
        ));
    }
    out
}

fn render_steps(out: &mut String, title: &str, steps: &[MigrationStep]) {
    out.push_str(&format!("{title} ({})\n", steps.len()));
    let mut sorted: Vec<&MigrationStep> = steps.iter().collect();
    sorted.sort_by(|a, b| {
        a.op.cmp(&b.op)
            .then_with(|| a.detail.cmp(&b.detail))
            .then_with(|| a.recipe.cmp(&b.recipe))
    });
    for step in sorted {
        let loss = step
            .loss
            .map(loss_name)
            .unwrap_or_else(|| "none".to_string());
        match step.recipe {
            Some(recipe) => out.push_str(&format!(
                "  - {} | loss={loss} | recipe={recipe} | {}\n",
                step.op, step.detail
            )),
            None => out.push_str(&format!(
                "  - {} | loss={loss} | {}\n",
                step.op, step.detail
            )),
        }
    }
}

fn loss_name(loss: LossKind) -> String {
    loss.as_str().to_string()
}

#[cfg(test)]
mod tests {
    use super::{localize_identifiers, render_migration_report, sanitize_comment, TargetDialect};
    use dendro_ir::legalize::{
        HintDisposition, HintStep, MigrationError, MigrationReport, MigrationStep,
    };
    use dendro_ir::LossKind;

    fn step(
        op: &str,
        recipe: Option<&'static str>,
        loss: Option<LossKind>,
        detail: &str,
    ) -> MigrationStep {
        MigrationStep {
            op: op.to_string(),
            recipe,
            loss,
            detail: detail.to_string(),
        }
    }

    #[test]
    fn mysql_identifier_quoting_keeps_string_literals() {
        let sql = "SELECT \"a\"\"b\", 'x\"y' FROM \"t\" WHERE \"c\" = 'q'";
        let localized = localize_identifiers(sql, TargetDialect::MySql);
        assert_eq!(localized, "SELECT `a\"b`, 'x\"y' FROM `t` WHERE `c` = 'q'");
        assert_eq!(localize_identifiers(sql, TargetDialect::Pg), sql);
    }

    #[test]
    fn comment_sanitizer_closes_literals_safely() {
        assert_eq!(
            sanitize_comment("INDEXED BY x */ DROP TABLE t; --"),
            "INDEXED BY x * / DROP TABLE t; --"
        );
    }

    #[test]
    fn report_is_sorted_and_lists_every_section() {
        let report = MigrationReport {
            native: vec![
                step("std.scan", None, None, "native"),
                step("std.project", None, None, "native"),
            ],
            exact: vec![step(
                "std.upsert",
                Some("pg.insert_on_conflict"),
                None,
                "exact rewrite via `pg.insert_on_conflict`",
            )],
            lossy: vec![step(
                "pg.distinct_on",
                Some("mysql.row_number"),
                Some(LossKind::SemanticsChanged),
                "lossy rewrite via `mysql.row_number` (semantics)",
            )],
            dropped: vec![step(
                "mysql.index_hint",
                None,
                Some(LossKind::PerformanceOnly),
                "hint dropped by hint_fallback (performance)",
            )],
            hints: vec![HintStep {
                op: "sqlite.indexed_by".to_string(),
                disposition: HintDisposition::PreserveAsComment,
                text: Some("INDEXED BY idx_users".to_string()),
                detail: "target does not support the hint; preserved as a SQL comment".to_string(),
            }],
            errors: vec![MigrationError {
                op: "pg.returning".to_string(),
                target: "mysql-8.0".to_string(),
                message: "MySQL 8.0 has no RETURNING".to_string(),
            }],
        };

        let text = render_migration_report(&report);
        assert!(text.starts_with("EXPLAIN MIGRATION\n"));
        assert!(text.contains("summary: native=2 exact=1 lossy=1 dropped=1 hints=1 errors=1"));
        assert!(text.contains("native (2)\n  - std.project | loss=none | native\n  - std.scan"));
        assert!(
            text.contains("exact (1)\n  - std.upsert | loss=none | recipe=pg.insert_on_conflict")
        );
        assert!(text
            .contains("lossy (1)\n  - pg.distinct_on | loss=semantics | recipe=mysql.row_number"));
        assert!(text.contains("dropped (1)\n  - mysql.index_hint | loss=performance |"));
        assert!(text.contains(
            "hints (1)\n  - sqlite.indexed_by | disposition=preserve_as_comment | \
             text=INDEXED BY idx_users"
        ));
        assert!(text.contains("errors (1)\n  - pg.returning @ mysql-8.0"));
        assert_eq!(text, render_migration_report(&report));
    }
}
