//! Legalization analysis: check a module against a target capability table and
//! a [`MigrationPolicy`], producing a [`MigrationReport`].
//!
//! P4a is analysis-only: [`legalize`] never rewrites the module or emits SQL.
//! It answers "can this module be legalized for target X under policy P, and
//! what would be lost?" and returns either the report or a hard
//! [`LegalizeError`].  The actual rewrite/emit pipeline is P4b.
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
use crate::model::{Module, Operation};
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
    // `module.ops` is the arena in creation order: deterministic across runs.
    for op in &module.ops {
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
        legalize_hint(&op.name, support, profile, policy, report);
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
    name: &str,
    support: Support,
    profile: &TargetProfile,
    policy: MigrationPolicy,
    report: &mut MigrationReport,
) {
    match support {
        Support::Native => report.hints.push(HintStep {
            op: name.to_string(),
            disposition: HintDisposition::Native,
            detail: "target supports the hint natively".to_string(),
        }),
        Support::Exact(recipe) => report.hints.push(HintStep {
            op: name.to_string(),
            disposition: HintDisposition::Translated,
            detail: format!("equivalent hint translation via `{recipe}`"),
        }),
        Support::Lossy(recipe, loss) => {
            if !loss.is_semantic() || policy.allow_semantic_loss {
                report.hints.push(HintStep {
                    op: name.to_string(),
                    disposition: HintDisposition::Translated,
                    detail: format!("approximate hint translation via `{recipe}` ({loss})"),
                });
            } else {
                hint_fallback(
                    name,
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
            name,
            loss,
            profile,
            policy,
            report,
            "target does not support the hint".to_string(),
        ),
        Support::Unsupported => hint_fallback(
            name,
            LossKind::PerformanceOnly,
            profile,
            policy,
            report,
            "target has no equivalent hint".to_string(),
        ),
    }
}

fn hint_fallback(
    name: &str,
    loss: LossKind,
    profile: &TargetProfile,
    policy: MigrationPolicy,
    report: &mut MigrationReport,
    reason: String,
) {
    match policy.hint_fallback {
        HintFallback::PreserveAsComment => report.hints.push(HintStep {
            op: name.to_string(),
            disposition: HintDisposition::PreserveAsComment,
            detail: format!("{reason}; preserved as a SQL comment"),
        }),
        HintFallback::Drop => {
            report.hints.push(HintStep {
                op: name.to_string(),
                disposition: HintDisposition::Dropped,
                detail: format!("{reason}; dropped by hint_fallback"),
            });
            report.dropped.push(MigrationStep::new(
                name,
                None,
                Some(loss),
                format!("hint dropped by hint_fallback ({loss})"),
            ));
        }
        HintFallback::Error => report.errors.push(MigrationError::new(
            name,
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
