//! Preserve checked harvest history across a reference-policy handoff.

use super::*;
use fforest_core::canonical::{self, Canonical, Value, obj};

pub const MAX_CONTINUATION_REQUIREMENT_BYTES: usize = 32 * 1024 * 1024;

/// An opaque derivation from a complete guarded source history to the actual
/// continuation fork. Fresh caller-authored opening history cannot construct it.
#[derive(Debug)]
pub struct ContinuationRequirements {
    source_rules: CheckedHarvestRequirements,
    rules: CheckedHarvestRequirements,
    source_audit: RequirementAudit,
    handoff: Digest32,
    source_snapshot: Digest32,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: WorkBudget,
}

impl ContinuationRequirements {
    /// Carry the original rules and every proved nonzero final cut into a
    /// pristine continuation. The source and child are never mutated.
    pub fn derive<S: Clone, C: Clone>(
        ctl: &KernelCtl<'_>,
        source_rules: &CheckedHarvestRequirements,
        source: &AnnualEnvironment<S>,
        history: &[&GuardedStep],
        child: &AnnualEnvironment<C>,
    ) -> Result<Self, RequirementError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if ctl.now != source.boundary().at
            || source.end() != Some(EndKind::ExternalTruncation)
            || child.state.epochs != 0
            || child.end().is_some()
            || child.boundary() != source.boundary()
        {
            return Err(invalid(
                108,
                "requirements.continuation.boundary",
                "derive at the actual handoff before the first continuation decision",
            ));
        }
        let handoff = child.continuation().ok_or_else(|| {
            invalid(
                612,
                "requirements.continuation.lineage",
                "the child must be an actual inherited-state continuation fork",
            )
        })?;
        let spec = source_rules.rules();
        let history_work = source_rules.history_work(source, history)?;
        let old_cuts = spec
            .opening_history
            .as_ref()
            .map_or(0, |h| h.clearcuts.len());
        let new_cuts = history
            .iter()
            .map(|g| {
                g.requirements
                    .data
                    .previews
                    .iter()
                    .filter(|p| p.final_cut && p.nonzero)
                    .count()
            })
            .sum::<usize>();
        if old_cuts.saturating_add(new_cuts) > MAX_REQUIREMENT_HISTORY_ROWS {
            return Err(invalid(
                111,
                "requirements.continuation.history",
                "inherited clearcut history exceeds the row ceiling",
            ));
        }
        let rows = history_work
            .saturating_add(spec.stands.len())
            .saturating_add(spec.adjacency.as_ref().map_or(0, Vec::len))
            .saturating_add(old_cuts)
            .saturating_add(new_cuts)
            .saturating_add(source.observation().observations.len())
            .saturating_add(child.observation().observations.len())
            .saturating_add(source.stands().len())
            .saturating_add(child.stands().len())
            .saturating_add(source.obligations().len())
            .saturating_add(child.obligations().len());
        let bytes_bound = record_bound(spec, history);
        if rows > MAX_REQUIREMENT_WORK_ROWS || bytes_bound > MAX_CONTINUATION_REQUIREMENT_BYTES {
            return Err(invalid(
                111,
                "requirements.continuation.resources",
                "inherited rule or history evidence exceeds its bounded workspace",
            ));
        }
        meter.step_solver_iters(rows as u64 + (bytes_bound as u64).div_ceil(1024))?;
        let source_snapshot = snapshot(source)?;
        if handoff.parent_binding() != source.binding()
            || handoff.parent_trace() != source.trace_root()
            || handoff.parent_snapshot() != source_snapshot
            || handoff.boundary() != source.boundary()
            || handoff.child_binding() != child.binding()
            || handoff.child_opening() != snapshot(child)?
        {
            return Err(invalid(
                612,
                "requirements.continuation.lineage",
                "source and child do not match the committed continuation handoff",
            ));
        }
        let audit_ctl = KernelCtl {
            budget: meter.remaining(),
            ..*ctl
        };
        let source_audit = source_rules.audit(&audit_ctl, source, history)?;
        let finish_ctl = KernelCtl {
            budget: source_audit.remaining_budget(),
            ..*ctl
        };
        let mut meter = finish_ctl.meter();
        meter.checkpoint()?;
        let history_digest = encode_digest(
            "SuppliedContinuationCutHistory",
            obj([
                ("handoff", handoff.digest().to_value()),
                ("source_rules", rules_value(spec)),
                ("source_snapshot", source_snapshot.to_value()),
                ("history", source_audit.history().to_vec().to_value()),
            ]),
        )?
        .1;
        // A missing pre-episode history remains unknown before the source's
        // actual opening. Complete source execution proves only this interval.
        let from_year = spec
            .opening_history
            .as_ref()
            .map_or(source_rules.opening_boundary.on.year(), |h| h.from_year);
        let mut clearcuts = spec
            .opening_history
            .as_ref()
            .map_or_else(Vec::new, |h| h.clearcuts.clone());
        for g in history {
            meter.checkpoint()?;
            for cut in &g.requirements.data.previews {
                if cut.final_cut && cut.nonzero {
                    clearcuts.push(HistoricalClearcut {
                        occurrence: cut.harvest,
                        stand: cut.stand.clone(),
                        at: g.requirements.at(),
                    });
                }
            }
        }
        let mut derived = spec.clone();
        derived.opening_history = Some(OpeningHarvestHistory {
            source: history_digest,
            available_at: source.boundary().at,
            from_year,
            through: source.boundary(),
            clearcuts,
        });
        let rules = CheckedHarvestRequirements::freeze(derived, child)?;
        let remaining = meter.remaining();
        let (bytes, digest) = encode_digest(
            "SuppliedContinuationRequirements",
            obj([
                ("handoff", handoff.digest().to_value()),
                ("source_environment", source.binding().to_value()),
                ("source_trace", source.trace_root().to_value()),
                ("source_snapshot", source_snapshot.to_value()),
                ("at", boundary(source.boundary())),
                ("source_rules", rules_value(spec)),
                ("source_history", source_audit.history().to_vec().to_value()),
                ("source_compliant", source_audit.is_compliant().to_value()),
                (
                    "source_findings",
                    (source_audit.findings().len() as u64).to_value(),
                ),
                ("child_environment", child.binding().to_value()),
                ("child_opening", handoff.child_opening().to_value()),
                ("derived_rules", rules_value(rules.rules())),
                (
                    "remaining",
                    obj([
                        ("stand_years", remaining.stand_years.to_value()),
                        ("solver_iters", remaining.solver_iters.to_value()),
                    ]),
                ),
            ]),
        )?;
        meter.checkpoint()?;
        Ok(Self {
            source_rules: source_rules.clone(),
            rules,
            source_audit,
            handoff: handoff.digest(),
            source_snapshot,
            bytes,
            digest,
            remaining,
        })
    }

    pub fn source_rules(&self) -> &CheckedHarvestRequirements {
        &self.source_rules
    }
    pub fn rules(&self) -> &CheckedHarvestRequirements {
        &self.rules
    }
    pub fn source_audit(&self) -> &RequirementAudit {
        &self.source_audit
    }
    pub fn handoff(&self) -> Digest32 {
        self.handoff
    }
    pub fn source_snapshot(&self) -> Digest32 {
        self.source_snapshot
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn remaining_budget(&self) -> WorkBudget {
        self.remaining
    }
}

fn encode_digest(
    kind: &'static str,
    payload: Value,
) -> Result<(Vec<u8>, Digest32), RequirementError> {
    let bytes = canonical::encode(&obj([
        ("format", Value::str("FMT-GYMTRACE-1")),
        ("version", 1_u16.to_value()),
        ("kind", Value::str(kind)),
        ("payload", payload),
    ]))
    .map_err(|_| {
        invalid(
            218,
            "requirements.continuation.record",
            "canonical encoding",
        )
    })?;
    if bytes.len() > MAX_CONTINUATION_REQUIREMENT_BYTES {
        return Err(invalid(
            111,
            "requirements.continuation.record",
            "record byte ceiling",
        ));
    }
    let digest = Digest32::derive("FMT-GYMTRACE-1", &bytes);
    Ok((bytes, digest))
}

fn boundary(value: GrowthBoundary) -> Value {
    obj([("at", value.at.to_value()), ("on", value.on.to_value())])
}

fn rules_value(value: &HarvestRequirementSpec) -> Value {
    obj([
        ("source", value.source.to_value()),
        ("available_at", value.available_at.to_value()),
        ("green_up_years", value.green_up_years.to_value()),
        (
            "annual_clearcut_limit",
            value.annual_clearcut_limit.to_value(),
        ),
        (
            "adjacency",
            value.adjacency.as_ref().map_or(Value::Null, |edges| {
                Value::Array(
                    edges
                        .iter()
                        .map(|e| obj([("left", e.left.to_value()), ("right", e.right.to_value())]))
                        .collect(),
                )
            }),
        ),
        (
            "opening_history",
            value.opening_history.as_ref().map_or(Value::Null, |h| {
                obj([
                    ("source", h.source.to_value()),
                    ("available_at", h.available_at.to_value()),
                    ("from_year", h.from_year.to_value()),
                    ("through", boundary(h.through)),
                    (
                        "clearcuts",
                        Value::Array(
                            h.clearcuts
                                .iter()
                                .map(|cut| {
                                    obj([
                                        ("occurrence", cut.occurrence.to_value()),
                                        ("stand", cut.stand.to_value()),
                                        ("at", boundary(cut.at)),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                ])
            }),
        ),
        (
            "stands",
            Value::Array(
                value
                    .stands
                    .iter()
                    .map(|stand| {
                        obj([
                            ("stand", stand.stand.to_value()),
                            (
                                "minimum_residual_ba_permille",
                                stand.minimum_residual_ba_permille.to_value(),
                            ),
                            (
                                "reforestation",
                                match stand.reforestation {
                                    ReforestationRule::NotRequired => Value::str("NotRequired"),
                                    ReforestationRule::Unknown => Value::str("Unknown"),
                                    ReforestationRule::PlantWithinDays(days) => obj([
                                        ("kind", Value::str("PlantWithinDays")),
                                        ("days", days.to_value()),
                                    ]),
                                },
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

/// A conservative encoded-workspace estimate charged before cloning rules or
/// allocating canonical records. Repeated source and derived rule fields fit
/// within this fourfold allowance for JSON punctuation and escaped IDs.
fn record_bound(spec: &HarvestRequirementSpec, history: &[&GuardedStep]) -> usize {
    let mut size = 4096_usize.saturating_add(history.len().saturating_mul(512));
    for stand in &spec.stands {
        size = size.saturating_add(512 + stand.stand.as_str().len().saturating_mul(6));
    }
    for edge in spec.adjacency.iter().flatten() {
        size = size.saturating_add(
            256 + (edge.left.as_str().len() + edge.right.as_str().len()).saturating_mul(6),
        );
    }
    for cut in spec.opening_history.iter().flat_map(|h| &h.clearcuts) {
        size = size.saturating_add(512 + cut.stand.as_str().len().saturating_mul(6));
    }
    for g in history {
        for cut in &g.requirements.data.previews {
            if cut.final_cut && cut.nonzero {
                size = size.saturating_add(512 + cut.stand.as_str().len().saturating_mul(6));
            }
        }
    }
    size.saturating_mul(4)
}
