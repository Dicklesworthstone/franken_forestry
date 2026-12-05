//! Admission of a complete drawn roster to the numerical comparison (§27.5 F-4, KA-8).
use super::{bounded::*, record};
use fforest_core::{
    canonical::{Canonical, Value, obj},
    ids::Digest32,
    kernelctl::{KernelCtl, WorkBudget as LogicalBudget},
    money::wide::{WideFrac, WorkBudget},
    refusal::RefusalCode,
    time::ForestTime,
};
use std::collections::BTreeSet;

/// The driver must supply evidence for the actual cause, including a completed
/// predeclared fallback. An unexecuted hook is an unsupported candidate action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClusterEnd {
    Completed,
    ScoredFallback {
        trigger: RefusalCode,
        receipt: Digest32,
    },
    CandidateUnsupported {
        refusal: RefusalCode,
    },
    StudyFault {
        evidence: Digest32,
    },
}

#[derive(Clone, Debug)]
pub struct ClusterResult {
    pub ordinal: u32,
    pub cluster: Digest32,
    pub design: Digest32,
    pub available_at: ForestTime,
    pub end: ClusterEnd,
    /// Raw paired contribution if known. Required for completed and fallback arms.
    pub score: Option<ScoreEnclosure>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RosterDecision {
    Numerical(BoundedDecision),
    Ineligible(RefusalCode),
    InconclusiveStudyFault,
}

#[derive(Debug)]
pub struct RosterReport {
    decision: RosterDecision,
    numeric: Option<BoundedMeanReport>,
    diagnostic: Option<(WideFrac, WideFrac)>,
    drawn: usize,
    bytes: Vec<u8>,
    digest: Digest32,
}

impl RosterReport {
    pub fn decision(&self) -> &RosterDecision {
        &self.decision
    }
    /// Only fully eligible rosters produce a report usable in an intersection-union test.
    pub fn numerical(&self) -> Option<&BoundedMeanReport> {
        self.numeric.as_ref()
    }
    /// Arithmetic mean of the raw contributions in minor units, on the full denominator.
    /// Absent when any contribution is unknown or the eligible numerical premises fail.
    pub fn diagnostic_mean(&self) -> Option<(&WideFrac, &WideFrac)> {
        self.diagnostic.as_ref().map(|(lo, hi)| (lo, hi))
    }
    pub fn drawn_clusters(&self) -> usize {
        self.drawn
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

impl BoundedMean {
    /// `drawn` is the driver's original draw order. One result must name each
    /// original draw, even when its score is unavailable. No replacement at M1.
    pub fn evaluate_outcomes(
        &self,
        ctl: &KernelCtl<'_>,
        drawn: &[Digest32],
        outcomes: &[ClusterResult],
        work_limit: u64,
    ) -> Result<RosterReport, BoundedError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        let spec = self.spec();
        if drawn.len() != spec.clusters as usize || outcomes.len() != drawn.len() {
            return Err(invalid(
                612,
                "score.roster",
                "every original draw requires exactly one outcome",
            ));
        }
        if ctl.now < spec.frozen_at {
            return Err(invalid(
                108,
                "score.now",
                "comparison predates its frozen design",
            ));
        }
        meter.charge(LogicalBudget {
            stand_years: 0,
            solver_iters: drawn.len() as u64,
        })?;
        let mut ordered: Vec<_> = outcomes.iter().collect();
        ordered.sort_by_key(|o| o.ordinal);
        let mut seen = BTreeSet::new();
        let mut unsupported = false;
        let mut fault = false;
        let mut complete = true;
        for (i, row) in ordered.iter().enumerate() {
            meter.checkpoint()?;
            if row.ordinal as usize != i
                || row.cluster != drawn[i]
                || !seen.insert(row.cluster)
                || row.design != self.digest()
            {
                return Err(invalid(
                    612,
                    "score.roster",
                    "duplicate, missing, substituted or foreign draw",
                ));
            }
            if row.available_at > ctl.now || row.available_at < spec.frozen_at {
                return Err(invalid(
                    108,
                    "score.roster",
                    "cluster result unavailable at report time",
                ));
            }
            match row.end {
                ClusterEnd::CandidateUnsupported { .. } => unsupported = true,
                ClusterEnd::StudyFault { .. } => fault = true,
                _ if row.score.is_none() => {
                    return Err(invalid(
                        612,
                        "score.roster",
                        "completed cluster needs a paired score",
                    ));
                }
                _ => (),
            }
            if let Some(score) = &row.score {
                if [&score.lower, &score.upper]
                    .iter()
                    .any(|m| m.unit != spec.coordinate.unit || m.basis != spec.coordinate.basis)
                    || score.lower.mantissa > score.upper.mantissa
                {
                    return Err(invalid(
                        115,
                        "score.roster",
                        "incompatible or reversed contribution",
                    ));
                }
            } else {
                complete = false;
            }
        }
        let (decision, diagnostic, numeric) = if unsupported || fault {
            let diagnostic = if complete {
                let mut work = WorkBudget::new(work_limit)?;
                let mut lower = WideFrac::integer(0);
                let mut upper = WideFrac::integer(0);
                for row in &ordered {
                    meter.checkpoint()?;
                    let score = row.score.as_ref().expect("complete roster");
                    lower = lower.add(&WideFrac::integer(score.lower.mantissa), &mut work)?;
                    upper = upper.add(&WideFrac::integer(score.upper.mantissa), &mut work)?;
                }
                let n = WideFrac::integer(i128::from(spec.clusters));
                Some((lower.div(&n, &mut work)?, upper.div(&n, &mut work)?))
            } else {
                None
            };
            let decision = if fault {
                RosterDecision::InconclusiveStudyFault
            } else {
                RosterDecision::Ineligible(RefusalCode(612))
            };
            (decision, diagnostic, None)
        } else {
            let rows: Vec<_> = ordered
                .iter()
                .map(|r| PairedCluster {
                    ordinal: r.ordinal,
                    cluster: r.cluster,
                    design: r.design,
                    available_at: r.available_at,
                    score: r.score.clone().expect("completed scores checked"),
                })
                .collect();
            let child = KernelCtl {
                budget: meter.remaining(),
                ..*ctl
            };
            let numeric = self.evaluate(&child, &rows, work_limit)?;
            let diagnostic = numeric
                .bounds()
                .map(|b| (b.mean_lower.clone(), b.mean_upper.clone()));
            (
                RosterDecision::Numerical(numeric.decision().clone()),
                diagnostic,
                Some(numeric),
            )
        };
        let entries = ordered
            .iter()
            .map(|r| {
                let end = match r.end {
                    ClusterEnd::Completed => Value::str("Completed"),
                    ClusterEnd::ScoredFallback { trigger, receipt } => obj([(
                        "ScoredFallback",
                        obj([
                            ("trigger", trigger.0.to_value()),
                            ("receipt", receipt.to_value()),
                        ]),
                    )]),
                    ClusterEnd::CandidateUnsupported { refusal } => {
                        obj([("CandidateUnsupported", refusal.0.to_value())])
                    }
                    ClusterEnd::StudyFault { evidence } => {
                        obj([("StudyFault", evidence.to_value())])
                    }
                };
                obj([
                    ("ordinal", r.ordinal.to_value()),
                    ("cluster", r.cluster.to_value()),
                    ("available_at", r.available_at.to_value()),
                    ("end", end),
                    ("score", r.score.as_ref().map_or(Value::Null, record::score)),
                ])
            })
            .collect();
        let label = match &decision {
            RosterDecision::Numerical(_) => "Numerical",
            RosterDecision::Ineligible(_) => "Ineligible612",
            RosterDecision::InconclusiveStudyFault => "InconclusiveStudyFault",
        };
        let bytes = record::encode(obj([
            ("kind", Value::str("FixedRosterReport")),
            ("version", 1u16.to_value()),
            ("design", self.digest().to_value()),
            ("at", ctl.now.to_value()),
            ("decision", Value::str(label)),
            ("results", Value::Array(entries)),
            ("numerical", numeric.as_ref().map(|n| n.digest()).to_value()),
            (
                "diagnostic_mean_minor_units",
                diagnostic.as_ref().map_or(Value::Null, |(lo, hi)| {
                    obj([
                        ("lower", record::fraction(lo)),
                        ("upper", record::fraction(hi)),
                    ])
                }),
            ),
        ]))?;
        let digest = fforest_core::cas::root(&bytes).map_err(|_| {
            invalid(
                218,
                "score.roster",
                "could not address the canonical roster record",
            )
        })?;
        meter.checkpoint()?;
        Ok(RosterReport {
            drawn: drawn.len(),
            decision,
            numeric,
            diagnostic,
            bytes,
            digest,
        })
    }
}
