//! The numerical part of ADR-GYM-07 for a supplied policy and baseline slate.
//! Applicability, independent sampling and prior commitment are external facts.
use super::{
    bounded::*,
    experiments::{EpisodeComparison, encode},
    record,
};
use fforest_core::{
    canonical::{Canonical, Value, obj},
    data_contract::RiskPreference,
    ids::{BaselineId, Digest32, PolicyDigest},
    kernelctl::KernelCtl,
    money::Money,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpisodeCondition {
    CorrectlySpecified,
    Misspecified,
    SealedClass,
    IdentifiabilityProbe,
}

/// One aggregate endpoint. Each condition digest names its complete supplied
/// law. The baseline list declares all applicable BL-2 through BL-6 controllers.
pub struct EpisodeSlateSpec<'a> {
    pub preference: RiskPreference,
    pub conditions: &'a [(EpisodeCondition, Digest32)],
    pub baselines: &'a [(BaselineId, PolicyDigest)],
    pub min_effect: Money,
    pub ni_margin: Money,
}

#[derive(Debug)]
pub struct EpisodeSlate {
    // (condition, checked design) in the frozen task's test order.
    tests: Vec<(Digest32, Digest32)>,
    bytes: Vec<u8>,
    digest: Digest32,
}

#[derive(Debug)]
pub struct EpisodeSlateReport {
    decision: Option<RequiredComparisons>,
    unavailable: Vec<Digest32>,
    bytes: Vec<u8>,
    digest: Digest32,
}

impl EpisodeSlateReport {
    /// Missing valuations or unresolved requirements withhold the entire test.
    pub fn decision(&self) -> Option<&RequiredComparisons> {
        self.decision.as_ref()
    }

    pub fn unavailable_designs(&self) -> &[Digest32] {
        &self.unavailable
    }

    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

fn refused(detail: &'static str) -> BoundedError {
    invalid(628, "score.slate", detail)
}

impl EpisodeSlate {
    /// Expand the task into required tests independently of the supplied designs.
    /// Freeze the complete slate before evaluating any supplied episode.
    pub fn freeze(
        ctl: &KernelCtl<'_>,
        spec: &EpisodeSlateSpec<'_>,
        designs: &[&BoundedMean],
    ) -> Result<Self, BoundedError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if spec.preference != RiskPreference::MinimaxVsStatusQuo {
            return Err(invalid(
                615,
                "score.slate.preference",
                "weighted discovery only",
            ));
        }
        if spec.conditions.is_empty()
            || spec.conditions.len() > MAX_REQUIRED_COMPARISONS
            || spec.baselines.is_empty()
            || spec.baselines.len() > 5
            || designs.len() > MAX_REQUIRED_COMPARISONS
            || designs.len() != spec.conditions.len() - 1 + spec.baselines.len()
        {
            return Err(refused(
                "incomplete or oversized condition and baseline slate",
            ));
        }
        meter.step_solver_iters(designs.len() as u64)?;
        let reference = designs[0];
        if ctl.now != reference.spec().frozen_at {
            return Err(invalid(
                108,
                "score.slate.freeze",
                "design freeze time differs",
            ));
        }
        for amount in [&spec.min_effect, &spec.ni_margin] {
            if amount.mantissa < 0
                || amount.unit != reference.spec().coordinate.unit
                || amount.basis != reference.spec().coordinate.basis
            {
                return Err(refused(
                    "effect and margin must be nonnegative in the common coordinate",
                ));
            }
        }
        let mut labels = BTreeSet::new();
        let mut policies = BTreeSet::new();
        for (id, policy) in spec.baselines {
            if !matches!(id.as_str(), "BL-2" | "BL-3" | "BL-4" | "BL-5" | "BL-6")
                || !labels.insert(id.as_str())
                || !policies.insert(policy.0)
            {
                return Err(refused("ineligible or duplicate baseline"));
            }
        }
        if !labels.contains("BL-2") {
            return Err(refused("missing status quo"));
        }
        let mut indexed = BTreeMap::new();
        for &design in designs {
            meter.checkpoint()?;
            let s = design.spec();
            if !reference.same_family(design)
                || indexed
                    .insert((s.condition, s.comparator), design)
                    .is_some()
            {
                return Err(refused("foreign or duplicate comparison"));
            }
        }
        let mut conditions = BTreeSet::new();
        let mut rosters = BTreeSet::new();
        let mut correct = 0;
        let mut tests = Vec::with_capacity(designs.len());
        let mut records = Vec::with_capacity(designs.len());
        for &(kind, condition) in spec.conditions {
            if !conditions.insert(condition) {
                return Err(refused("duplicate condition"));
            }
            let primary = kind == EpisodeCondition::CorrectlySpecified;
            if primary {
                correct += 1;
            }
            let threshold = if primary {
                spec.min_effect.mantissa
            } else {
                -spec.ni_margin.mantissa
            };
            let mut expected = None;
            for (id, policy) in spec.baselines {
                if !primary && id.as_str() != "BL-2" {
                    continue;
                }
                meter.checkpoint()?;
                let design = indexed
                    .remove(&(condition, policy.0))
                    .ok_or_else(|| refused("missing required baseline in condition"))?;
                let s = design.spec();
                let draw_law = (s.scorer, s.generator, s.clusters);
                if s.threshold.mantissa != threshold
                    || *expected.get_or_insert(draw_law) != draw_law
                {
                    return Err(refused("threshold or within-condition draw law differs"));
                }
                if id.as_str() == "BL-2" && !rosters.insert(s.scorer) {
                    return Err(refused("draw roster reused across conditions"));
                }
                tests.push((condition, design.digest()));
                records.push(obj([
                    ("condition", condition.to_value()),
                    ("kind", Value::str(format!("{kind:?}"))),
                    ("baseline", id.to_value()),
                    ("policy", policy.to_value()),
                    ("threshold", s.threshold.to_value()),
                    ("design", design.digest().to_value()),
                ]));
            }
        }
        if correct != 1 || !indexed.is_empty() {
            return Err(refused(
                "exactly one correctly specified condition required",
            ));
        }
        let bytes = encode(
            "SuppliedEpisodeSlate",
            obj([
                ("preference", spec.preference.to_value()),
                ("min_effect", spec.min_effect.to_value()),
                ("ni_margin", spec.ni_margin.to_value()),
                ("tests", Value::Array(records)),
            ]),
        )?;
        let digest = Digest32::derive("FMT-CAPPROG-1", &bytes);
        meter.checkpoint()?;
        Ok(Self {
            tests,
            bytes,
            digest,
        })
    }

    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Require one constructor-private guarded result per frozen test.
    /// Reordering reports is harmless. No subset can qualify.
    pub fn assess(
        &self,
        ctl: &KernelCtl<'_>,
        comparisons: &[&EpisodeComparison],
    ) -> Result<EpisodeSlateReport, BoundedError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if comparisons.len() != self.tests.len() {
            return Err(refused("incomplete comparison family"));
        }
        meter.step_solver_iters(comparisons.len() as u64)?;
        let mut by_design = BTreeMap::new();
        for &report in comparisons {
            if report.at > ctl.now {
                return Err(invalid(108, "score.slate.time", "comparison unavailable"));
            }
            if by_design.insert(report.design, report).is_some() {
                return Err(refused("repeated comparison"));
            }
        }
        let mut histories = BTreeMap::new();
        let mut unavailable = Vec::new();
        let mut required = Vec::with_capacity(self.tests.len());
        let mut numeric = Vec::with_capacity(self.tests.len());
        let mut entries = Vec::with_capacity(self.tests.len());
        for &(condition, design) in &self.tests {
            meter.checkpoint()?;
            let report = by_design
                .remove(&design)
                .ok_or_else(|| refused("missing or substituted comparison"))?;
            if *histories
                .entry(condition)
                .or_insert(report.candidate_history)
                != report.candidate_history
            {
                return Err(refused("candidate execution changed across baselines"));
            }
            required.push(design);
            let status = match report.qualified().and_then(|r| r.numerical()) {
                Some(value) => {
                    numeric.push(value);
                    record::decision(value.decision())
                }
                None => {
                    unavailable.push(design);
                    Value::str("Unavailable")
                }
            };
            entries.push(obj([
                ("design", design.to_value()),
                ("candidate_history", report.candidate_history.to_value()),
                ("comparison", report.digest().to_value()),
                ("status", status),
            ]));
        }
        let decision = if unavailable.is_empty() {
            Some(assess_required_comparisons(&required, &numeric)?)
        } else {
            None
        };
        let bytes = encode(
            "SuppliedEpisodeSlateReport",
            obj([
                ("slate", self.digest.to_value()),
                ("at", ctl.now.to_value()),
                ("comparisons", Value::Array(entries)),
                (
                    "all_cleared",
                    decision
                        .as_ref()
                        .map(|d| *d == RequiredComparisons::AllCleared)
                        .to_value(),
                ),
            ]),
        )?;
        let digest = Digest32::derive("FMT-CAPPROG-1", &bytes);
        meter.checkpoint()?;
        Ok(EpisodeSlateReport {
            decision,
            unavailable,
            bytes,
            digest,
        })
    }

    /// Recompute from verified comparisons, including those with coverage gaps.
    pub fn replay(
        &self,
        ctl: &KernelCtl<'_>,
        recorded: &[u8],
        comparisons: &[&EpisodeComparison],
    ) -> Result<EpisodeSlateReport, BoundedError> {
        if recorded.len() > MAX_COMPARISON_RECORD_BYTES {
            return Err(invalid(
                624,
                "score.slate.replay",
                "receipt exceeds byte ceiling",
            ));
        }
        let report = self.assess(ctl, comparisons)?;
        if report.p8_bytes() != recorded {
            return Err(invalid(
                218,
                "score.slate.replay",
                "recomputed slate differs",
            ));
        }
        Ok(report)
    }
}
