//! Legalization: check a module against a target capability table and a
//! [`MigrationPolicy`], producing a [`MigrationReport`].
//!
//! [`legalize`] is analysis-only: it never rewrites the module or emits SQL.
//! It answers "can this module be legalized for target X under policy P, and
//! what would be lost?" and returns either the report or a hard
//! [`LegalizeError`].
//!
//! [`legalize_apply`] (P4b1) reuses that analysis and applies only the
//! *module-level* part of the plan: known exact op renames, droppable-op removal
//! with use redirection, and hint retention metadata.  Rewrites that need a
//! real lowering recipe (lossy rewrites, target-specific exact recipes such as
//! `pg.insert_on_conflict`) are still explicit [`LegalizeError::UnsupportedRecipe`]
//! errors rather than silent no-ops.  SQL emission is P4b2.
//!
//! Rules (DESIGN-ir-v2-ssa §6.2):
//!
//! 1. `Native` and `Exact` require no policy.
//! 2. `Lossy` is accepted when the loss is within `max_loss`; semantic losses
//!    (`SemanticsChanged`/`DataLoss`) additionally require the explicit
//!    `allow_semantic_loss` switch.
//! 3. `Drop` is only legal for ops carrying the `Droppable` trait, and only
//!    under `Silent` (or with `allow_semantic_loss` for a semantic drop).
//! 4. `Unsupported` is a hard error unless the op is droppable under `Silent`,
//!    or `allow_semantic_loss` was explicitly set — `Silent` alone never
//!    accepts a semantic op.
//! 5. Hint ops (`Hint` trait) ignore `on_incompatible`/`max_loss` and follow
//!    `Native -> Translated -> PreserveAsComment -> Drop/Error`; every
//!    disposition lands in `report.hints` (a real drop is also mirrored into
//!    `report.dropped` for telemetry).
//!
//! A missing capability row is always an error: a target profile must be
//! explicit about every op it may see.

use std::fmt;

use crate::caps::{lookup_target, LossKind, Support, TargetProfile};
use crate::model::{Attr, Module, OpId, Operation, ValueId};
use crate::ops::lookup_op;
use crate::verify::{verify, VerifyError};

/// What to do when an op cannot be legalized within the policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnIncompatible {
    /// Hard failure (default).
    Error,
    /// Delete droppable metadata/performance ops and record them in the report.
    Silent,
}

/// Last resort for hints that cannot be preserved natively or as a comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintFallback {
    /// Keep the original hint text as a SQL comment (default).
    PreserveAsComment,
    /// Delete the hint and record it in `MigrationReport.dropped/hints`.
    Drop,
    /// Reject the hint (hard error).
    Error,
}

/// Migration policy shared by all ops in one legalize call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MigrationPolicy {
    pub on_incompatible: OnIncompatible,
    /// Inclusive upper bound for non-semantic losses.
    pub max_loss: LossKind,
    /// Explicit danger switch for `SemanticsChanged`/`DataLoss`.
    pub allow_semantic_loss: bool,
    /// Hint-specific fallback order tail.
    pub hint_fallback: HintFallback,
    /// Retain origin/span text for diagnostics (P4b uses it during rewrite).
    pub keep_origin: bool,
}

impl Default for MigrationPolicy {
    fn default() -> Self {
        Self {
            on_incompatible: OnIncompatible::Error,
            max_loss: LossKind::MetadataOnly,
            allow_semantic_loss: false,
            hint_fallback: HintFallback::PreserveAsComment,
            keep_origin: true,
        }
    }
}

impl MigrationPolicy {
    /// Permissive-but-explicit policy used by gateways that want to keep going
    /// while reporting metadata/performance losses.
    pub fn silent_metadata() -> Self {
        Self {
            on_incompatible: OnIncompatible::Silent,
            max_loss: LossKind::PerformanceOnly,
            ..Self::default()
        }
    }
}

/// One native/exact/lossy/dropped disposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationStep {
    pub op: String,
    /// Lowering recipe for `exact`/`lossy` dispositions.
    pub recipe: Option<&'static str>,
    pub loss: Option<LossKind>,
    pub detail: String,
}

impl MigrationStep {
    fn new(
        op: &str,
        recipe: Option<&'static str>,
        loss: Option<LossKind>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            op: op.to_string(),
            recipe,
            loss,
            detail: detail.into(),
        }
    }
}

/// Final disposition of a hint op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintDisposition {
    /// Target understands the hint as-is.
    Native,
    /// Rewritten to an equivalent/approximate target hint.
    Translated,
    /// Kept verbatim as a SQL comment next to the emitted statement.
    PreserveAsComment,
    /// Deleted (recorded in both `hints` and `dropped`).
    Dropped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintStep {
    pub op: String,
    pub disposition: HintDisposition,
    /// Original hint payload (`text`/`comment`/`hint` attr, else the op name),
    /// retained so P4b2 can emit it as a SQL comment next to the statement.
    pub text: Option<String>,
    pub detail: String,
}

/// One hard legalization failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationError {
    pub op: String,
    pub target: String,
    pub message: String,
}

impl MigrationError {
    fn new(op: &str, target: &TargetProfile, message: impl Into<String>) -> Self {
        Self {
            op: op.to_string(),
            target: target.id(),
            message: message.into(),
        }
    }
}

/// Per-op machine-readable legalization outcome (DESIGN-ir-v2-ssa §6.3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MigrationReport {
    pub native: Vec<MigrationStep>,
    pub exact: Vec<MigrationStep>,
    pub lossy: Vec<MigrationStep>,
    /// Only `Droppable` ops and hints explicitly dropped by policy.
    pub dropped: Vec<MigrationStep>,
    /// Every hint disposition, including `Native`/`PreserveAsComment`.
    pub hints: Vec<HintStep>,
    pub errors: Vec<MigrationError>,
}

impl MigrationReport {
    pub fn is_clean(&self) -> bool {
        self.errors.is_empty()
    }

    /// Did anything beyond a pure-native/exact migration happen?
    pub fn has_loss(&self) -> bool {
        !self.lossy.is_empty() || !self.dropped.is_empty()
    }
}

/// Why legalization failed before a report could be considered successful.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LegalizeError {
    UnknownTarget {
        target: String,
    },
    InvalidModule {
        errors: Vec<VerifyError>,
    },
    Rejected {
        target: String,
        report: Box<MigrationReport>,
    },
    /// The capability table names a lowering recipe, but P4b1 has no
    /// module-level rewrite for it (or the recipe is not a registered op whose
    /// shape matches).  Rewriting is never silently skipped.
    UnsupportedRecipe {
        op: String,
        recipe: Option<String>,
        target: String,
        reason: String,
    },
    /// A droppable op must be removed, but its result is still used and there
    /// is no type-compatible pass-through input to redirect uses to.
    CannotDrop {
        op: String,
        target: String,
        reason: String,
    },
    /// Internal invariant: the rewritten module no longer verifies.  Callers
    /// must treat this as a bug, not as an expected migration failure.
    RewriteInvalid {
        errors: Vec<VerifyError>,
    },
}

impl fmt::Display for LegalizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LegalizeError::UnknownTarget { target } => {
                write!(f, "unknown legalization target `{target}`")
            }
            LegalizeError::InvalidModule { errors } => {
                let messages = errors
                    .iter()
                    .map(|error| error.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                write!(f, "module does not verify: {messages}")
            }
            LegalizeError::Rejected { target, report } => {
                let messages = report
                    .errors
                    .iter()
                    .map(|error| format!("{}: {}", error.op, error.message))
                    .collect::<Vec<_>>()
                    .join("; ");
                write!(
                    f,
                    "target `{target}` rejected {} op(s): {messages}",
                    report.errors.len()
                )
            }
            LegalizeError::UnsupportedRecipe {
                op,
                recipe,
                target,
                reason,
            } => {
                let recipe = recipe.as_deref().unwrap_or("<none>");
                write!(
                    f,
                    "target `{target}` cannot apply recipe `{recipe}` to op `{op}`: {reason}"
                )
            }
            LegalizeError::CannotDrop { op, target, reason } => {
                write!(f, "target `{target}` cannot drop op `{op}`: {reason}")
            }
            LegalizeError::RewriteInvalid { errors } => {
                let messages = errors
                    .iter()
                    .map(|error| error.message.as_str())
                    .collect::<Vec<_>>()
                    .join("; ");
                write!(f, "rewritten module does not verify: {messages}")
            }
        }
    }
}

impl std::error::Error for LegalizeError {}

/// Check `module` against `target` under `policy`.
///
/// Returns a report when every op is legalizable; otherwise
/// [`LegalizeError::Rejected`] carries the partial report (including all
/// collected errors) so callers can surface every incompatibility at once.
pub fn legalize(
    module: &Module,
    target: &str,
    policy: MigrationPolicy,
) -> Result<MigrationReport, LegalizeError> {
    let profile = lookup_target(target).ok_or_else(|| LegalizeError::UnknownTarget {
        target: target.to_string(),
    })?;
    verify(module).map_err(|errors| LegalizeError::InvalidModule { errors })?;

    let mut report = MigrationReport::default();
    // Live ops only, in its deterministic region/block order.  Ops left in the
    // arena by `erase_op` are dead and must not be re-legalized.
    for op_id in module.ops_in_order() {
        let op = &module.ops[op_id.0 as usize];
        legalize_op(op, profile, policy, &mut report);
    }

    if report.errors.is_empty() {
        Ok(report)
    } else {
        Err(LegalizeError::Rejected {
            target: target.to_string(),
            report: Box::new(report),
        })
    }
}

/// Apply module-level legalization for `target` (P4b1).
///
/// The analysis ([`legalize`]) runs first; if it rejects anything, the module
/// is left untouched.  A preflight pass then computes every structural action
/// and only once the whole plan is known to be applicable does the module
/// mutate, so a recipe that P4b1 cannot apply cannot leave a half-rewritten
/// module behind.  The result is verified before it is returned.
///
/// P4b1 applies only:
/// - known lossless exact renames (`mysql.on_duplicate_key_update` <-> `std.upsert`);
/// - removal of droppable ops under `Silent`/hint-fallback `Drop`, redirecting
///   live uses to the op's pass-through input operand;
/// - hint retention metadata (`report.hints[].text`) for `PreserveAsComment`.
///
/// It deliberately does **not** emit SQL and does not implement lossy or
/// target-specific lowering recipes; those are explicit
/// [`LegalizeError::UnsupportedRecipe`] errors (DESIGN-ir-v2-ssa §6.2, P4b2).
pub fn legalize_apply(
    module: &mut Module,
    target: &str,
    policy: MigrationPolicy,
) -> Result<MigrationReport, LegalizeError> {
    let report = legalize(module, target, policy)?;
    let profile = lookup_target(target).ok_or_else(|| LegalizeError::UnknownTarget {
        target: target.to_string(),
    })?;

    let actions = plan_apply(module, profile, policy)?;
    // Reverse order: SSA defs dominate uses, so removing consumers before
    // producers keeps redirected chains valid when several dropped ops feed
    // each other (a forward pass could redirect to a just-erased value).
    for action in actions.into_iter().rev() {
        match action {
            ApplyAction::Rename { op, to, origin } => {
                let operation = &mut module.ops[op.0 as usize];
                if let Some(origin) = origin {
                    // Keep the normalization trace (§4: `origin` + span are
                    // retained), without overwriting an existing origin.
                    operation
                        .attrs
                        .entry("origin".to_string())
                        .or_insert(Attr::Str(origin));
                }
                operation.name = to.to_string();
            }
            ApplyAction::Remove { op, redirect } => {
                if let Some((from, to)) = redirect {
                    module.replace_all_uses(from, to);
                }
                module.erase_op(op);
            }
        }
    }

    verify(module).map_err(|errors| LegalizeError::RewriteInvalid { errors })?;
    Ok(report)
}

/// One preflighted structural rewrite.  No module mutation happens until the
/// whole action list is known to be applicable.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ApplyAction {
    Rename {
        op: OpId,
        to: &'static str,
        /// `origin` attr to record when `MigrationPolicy::keep_origin` is set.
        origin: Option<String>,
    },
    Remove {
        op: OpId,
        /// `(dropped result, pass-through input)` uses to rewrite first.
        redirect: Option<(ValueId, ValueId)>,
    },
}

fn plan_apply(
    module: &Module,
    profile: &TargetProfile,
    policy: MigrationPolicy,
) -> Result<Vec<ApplyAction>, LegalizeError> {
    let mut actions = Vec::new();
    for op_id in module.ops_in_order() {
        let op = &module.ops[op_id.0 as usize];
        let Some(info) = lookup_op(&op.name) else {
            // `legalize` already rejected this; keep the planner total.
            return Err(LegalizeError::UnsupportedRecipe {
                op: op.name.clone(),
                recipe: None,
                target: profile.id(),
                reason: "op is not registered in ops/*.td".to_string(),
            });
        };
        let Some(support) = profile.capability(&op.name) else {
            return Err(LegalizeError::UnsupportedRecipe {
                op: op.name.clone(),
                recipe: None,
                target: profile.id(),
                reason: "target profile has no capability entry".to_string(),
            });
        };

        if info.is_hint() {
            // `legalize` already resolved the policy; P4b1 only physically
            // removes hints when the fallback is `Drop`.  Native/translated
            // hints and `PreserveAsComment` stay: P4b2 emits them from
            // `report.hints` (comment text included).
            if matches!(support, Support::Drop(_) | Support::Unsupported)
                && policy.hint_fallback == HintFallback::Drop
            {
                actions.push(plan_remove(module, op_id, op, profile)?);
            }
            continue;
        }

        match support {
            Support::Native => {}
            Support::Exact(recipe) => {
                actions.push(plan_rename(op_id, op, recipe, policy, profile)?);
            }
            Support::Lossy(recipe, _) => {
                return Err(unsupported_recipe(
                    op,
                    Some(recipe),
                    profile,
                    "lossy rewrites are not implemented in P4b1 (SQL lowering is P4b2)",
                ));
            }
            Support::Drop(_) => {
                if !info.is_droppable() {
                    return Err(LegalizeError::CannotDrop {
                        op: op.name.clone(),
                        target: profile.id(),
                        reason:
                            "capability declares a drop for an op without the `Droppable` trait"
                                .to_string(),
                    });
                }
                actions.push(plan_remove(module, op_id, op, profile)?);
            }
            Support::Unsupported => {
                if info.is_droppable() && policy.on_incompatible == OnIncompatible::Silent {
                    actions.push(plan_remove(module, op_id, op, profile)?);
                } else {
                    return Err(unsupported_recipe(
                        op,
                        None,
                        profile,
                        "target has no representation and P4b1 has no lowering; \
                         a semantic op is never dropped silently",
                    ));
                }
            }
        }
    }
    Ok(actions)
}

fn plan_rename(
    op_id: OpId,
    op: &Operation,
    recipe: &'static str,
    policy: MigrationPolicy,
    profile: &TargetProfile,
) -> Result<ApplyAction, LegalizeError> {
    let Some(target_info) = lookup_op(recipe) else {
        return Err(unsupported_recipe(
            op,
            Some(recipe),
            profile,
            "recipe is not a registered op; P4b2 must lower it to SQL",
        ));
    };
    let Some(source_info) = lookup_op(&op.name) else {
        return Err(unsupported_recipe(
            op,
            Some(recipe),
            profile,
            "source op is not registered in ops/*.td",
        ));
    };
    // A rename is lossless only when the destination op has the same ports.
    // Attributes are carried verbatim (the recipe must not depend on a
    // different attribute layout); P4b2 owns any payload translation.
    if source_info.operands != target_info.operands || source_info.results != target_info.results {
        return Err(unsupported_recipe(
            op,
            Some(recipe),
            profile,
            "recipe changes the op shape; P4b1 only applies lossless renames",
        ));
    }
    let origin = if policy.keep_origin && !op.attrs.contains_key("origin") {
        Some(op.name.clone())
    } else {
        None
    };
    Ok(ApplyAction::Rename {
        op: op_id,
        to: recipe,
        origin,
    })
}

fn plan_remove(
    module: &Module,
    op_id: OpId,
    op: &Operation,
    profile: &TargetProfile,
) -> Result<ApplyAction, LegalizeError> {
    let cannot_drop = |reason: String| LegalizeError::CannotDrop {
        op: op.name.clone(),
        target: profile.id(),
        reason,
    };

    if op.results.len() > 1 {
        if op.results.iter().any(|&result| module.is_used(result)) {
            return Err(cannot_drop(format!(
                "{} results are used and a multi-result drop has no single pass-through input",
                op.results.len()
            )));
        }
        return Ok(ApplyAction::Remove {
            op: op_id,
            redirect: None,
        });
    }
    let Some(&result) = op.results.first() else {
        return Ok(ApplyAction::Remove {
            op: op_id,
            redirect: None,
        });
    };
    if !module.is_used(result) {
        return Ok(ApplyAction::Remove {
            op: op_id,
            redirect: None,
        });
    }
    let Some(&input) = op.operands.first() else {
        return Err(cannot_drop(
            "result is still used but the op has no pass-through input operand".to_string(),
        ));
    };
    let result_ty = &module.values[result.0 as usize].ty;
    let input_ty = &module.values[input.0 as usize].ty;
    if result_ty != input_ty {
        return Err(cannot_drop(format!(
            "result type {result_ty:?} does not match pass-through input type {input_ty:?}"
        )));
    }
    Ok(ApplyAction::Remove {
        op: op_id,
        redirect: Some((result, input)),
    })
}

fn unsupported_recipe(
    op: &Operation,
    recipe: Option<&str>,
    profile: &TargetProfile,
    reason: impl Into<String>,
) -> LegalizeError {
    LegalizeError::UnsupportedRecipe {
        op: op.name.clone(),
        recipe: recipe.map(str::to_string),
        target: profile.id(),
        reason: reason.into(),
    }
}

fn legalize_op(
    op: &Operation,
    profile: &TargetProfile,
    policy: MigrationPolicy,
    report: &mut MigrationReport,
) {
    let Some(info) = lookup_op(&op.name) else {
        // `verify` already rejected this, but keep the analysis total.
        report.errors.push(MigrationError::new(
            &op.name,
            profile,
            "op is not registered in ops/*.td",
        ));
        return;
    };
    let Some(support) = profile.capability(&op.name) else {
        report.errors.push(MigrationError::new(
            &op.name,
            profile,
            "target profile has no capability entry (capability tables must be explicit)",
        ));
        return;
    };
    if info.is_hint() {
        legalize_hint(op, support, profile, policy, report);
    } else {
        legalize_regular(
            &op.name,
            info.is_droppable(),
            support,
            profile,
            policy,
            report,
        );
    }
}

fn legalize_regular(
    name: &str,
    droppable: bool,
    support: Support,
    profile: &TargetProfile,
    policy: MigrationPolicy,
    report: &mut MigrationReport,
) {
    match support {
        Support::Native => report
            .native
            .push(MigrationStep::new(name, None, None, "native")),
        Support::Exact(recipe) => report.exact.push(MigrationStep::new(
            name,
            Some(recipe),
            None,
            format!("exact rewrite via `{recipe}`"),
        )),
        Support::Lossy(recipe, loss) => {
            if accepts_loss(loss, policy) {
                report.lossy.push(MigrationStep::new(
                    name,
                    Some(recipe),
                    Some(loss),
                    format!("lossy rewrite via `{recipe}` ({loss})"),
                ));
            } else {
                reject(
                    name,
                    profile,
                    policy,
                    report,
                    format!(
                        "lossy rewrite `{recipe}` loses {loss}, outside max_loss={} \
                         (allow_semantic_loss={})",
                        policy.max_loss, policy.allow_semantic_loss
                    ),
                );
            }
        }
        Support::Drop(loss) => {
            if !droppable {
                report.errors.push(MigrationError::new(
                    name,
                    profile,
                    format!(
                        "capability table declares `drop:{loss}` for an op without the \
                         `Droppable` trait"
                    ),
                ));
            } else if can_drop(loss, policy) {
                report.dropped.push(MigrationStep::new(
                    name,
                    None,
                    Some(loss),
                    format!("dropped under Silent ({loss})"),
                ));
            } else {
                reject(
                    name,
                    profile,
                    policy,
                    report,
                    format!("drop loses {loss}; Silent + Droppable required"),
                );
            }
        }
        Support::Unsupported => {
            if droppable && policy.on_incompatible == OnIncompatible::Silent {
                report.dropped.push(MigrationStep::new(
                    name,
                    None,
                    Some(LossKind::PerformanceOnly),
                    "droppable op unsupported by target; dropped under Silent",
                ));
            } else if policy.allow_semantic_loss {
                // The explicit danger switch turns an unrepresentable semantic
                // op into a recorded loss instead of a hard error.
                report.lossy.push(MigrationStep::new(
                    name,
                    None,
                    Some(LossKind::SemanticsChanged),
                    "unsupported op accepted via allow_semantic_loss",
                ));
            } else {
                reject(
                    name,
                    profile,
                    policy,
                    report,
                    "target has no representation; Silent alone is not enough for a \
                     semantic op (set allow_semantic_loss to accept the loss)"
                        .to_string(),
                );
            }
        }
    }
}

fn legalize_hint(
    op: &Operation,
    support: Support,
    profile: &TargetProfile,
    policy: MigrationPolicy,
    report: &mut MigrationReport,
) {
    match support {
        Support::Native => push_hint(
            report,
            op,
            HintDisposition::Native,
            "target supports the hint natively",
        ),
        Support::Exact(recipe) => push_hint(
            report,
            op,
            HintDisposition::Translated,
            format!("equivalent hint translation via `{recipe}`"),
        ),
        Support::Lossy(recipe, loss) => {
            if !loss.is_semantic() || policy.allow_semantic_loss {
                push_hint(
                    report,
                    op,
                    HintDisposition::Translated,
                    format!("approximate hint translation via `{recipe}` ({loss})"),
                );
            } else {
                hint_fallback(
                    op,
                    loss,
                    profile,
                    policy,
                    report,
                    format!(
                        "hint translation `{recipe}` is semantic ({loss}); \
                         allow_semantic_loss not set"
                    ),
                );
            }
        }
        Support::Drop(loss) => hint_fallback(
            op,
            loss,
            profile,
            policy,
            report,
            "target does not support the hint".to_string(),
        ),
        Support::Unsupported => hint_fallback(
            op,
            LossKind::PerformanceOnly,
            profile,
            policy,
            report,
            "target has no equivalent hint".to_string(),
        ),
    }
}

/// Original hint payload for comment preservation / diagnostics.
fn hint_text(op: &Operation) -> Option<String> {
    for key in ["text", "comment", "hint"] {
        if let Some(Attr::Str(text)) = op.attrs.get(key) {
            return Some(text.clone());
        }
    }
    Some(op.name.clone())
}

fn push_hint(
    report: &mut MigrationReport,
    op: &Operation,
    disposition: HintDisposition,
    detail: impl Into<String>,
) {
    report.hints.push(HintStep {
        op: op.name.clone(),
        disposition,
        text: hint_text(op),
        detail: detail.into(),
    });
}

fn hint_fallback(
    op: &Operation,
    loss: LossKind,
    profile: &TargetProfile,
    policy: MigrationPolicy,
    report: &mut MigrationReport,
    reason: String,
) {
    match policy.hint_fallback {
        HintFallback::PreserveAsComment => push_hint(
            report,
            op,
            HintDisposition::PreserveAsComment,
            format!("{reason}; preserved as a SQL comment"),
        ),
        HintFallback::Drop => {
            push_hint(
                report,
                op,
                HintDisposition::Dropped,
                format!("{reason}; dropped by hint_fallback"),
            );
            report.dropped.push(MigrationStep::new(
                &op.name,
                None,
                Some(loss),
                format!("hint dropped by hint_fallback ({loss})"),
            ));
        }
        HintFallback::Error => report.errors.push(MigrationError::new(
            &op.name,
            profile,
            format!("{reason}; hint_fallback=error"),
        )),
    }
}

/// Is `loss` acceptable under the policy?  Semantic losses are gated by the
/// explicit switch; metadata/performance losses by `max_loss`.
fn accepts_loss(loss: LossKind, policy: MigrationPolicy) -> bool {
    if loss.is_semantic() {
        policy.allow_semantic_loss
    } else {
        loss <= policy.max_loss
    }
}

/// Drops are allowed in `Silent` mode for droppable ops; semantic drops need
/// the explicit switch as well.
fn can_drop(loss: LossKind, policy: MigrationPolicy) -> bool {
    policy.on_incompatible == OnIncompatible::Silent
        && (!loss.is_semantic() || policy.allow_semantic_loss)
}

fn reject(
    name: &str,
    profile: &TargetProfile,
    policy: MigrationPolicy,
    report: &mut MigrationReport,
    message: String,
) {
    let detail = if policy.on_incompatible == OnIncompatible::Silent {
        format!("{message} (Silent does not allow this opportunity)")
    } else {
        message
    };
    report
        .errors
        .push(MigrationError::new(name, profile, detail));
}

#[cfg(test)]
mod tests {
    use super::{HintFallback, MigrationPolicy, OnIncompatible};
    use crate::caps::LossKind;

    #[test]
    fn default_policy_is_strict_but_preserves_hints() {
        let policy = MigrationPolicy::default();
        assert_eq!(policy.on_incompatible, OnIncompatible::Error);
        assert_eq!(policy.max_loss, LossKind::MetadataOnly);
        assert!(!policy.allow_semantic_loss);
        assert_eq!(policy.hint_fallback, HintFallback::PreserveAsComment);
        assert!(policy.keep_origin);
    }

    #[test]
    fn silent_metadata_allows_performance_but_not_semantics() {
        let policy = MigrationPolicy::silent_metadata();
        assert_eq!(policy.on_incompatible, OnIncompatible::Silent);
        assert_eq!(policy.max_loss, LossKind::PerformanceOnly);
        assert!(super::accepts_loss(LossKind::MetadataOnly, policy));
        assert!(super::accepts_loss(LossKind::PerformanceOnly, policy));
        assert!(!super::accepts_loss(LossKind::SemanticsChanged, policy));
        assert!(!policy.allow_semantic_loss);
    }
}
