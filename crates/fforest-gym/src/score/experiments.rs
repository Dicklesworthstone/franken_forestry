//! Compare actual guarded source or continued episodes over the original draws.
//! A supplied experiment can be replayed. It cannot establish that the draws
//! were independent, the roster was committed in advance or alpha was spent.
use super::{
    bounded::*, episode::OperatingCashReport, outcomes::*, record,
    terminal::{PairedContinuedEpisodeValue, PairedEpisodeValue},
};
use fforest_core::{
    canonical::{Canonical, Value, obj},
    ids::Digest32,
    kernelctl::KernelCtl,
    time::ForestTime,
};
use std::collections::BTreeSet;

// Use the same versioned capability records as the underlying paired reports.
// The kind separates cluster keys, roster commitments and evaluation receipts.
pub(super) fn encode(kind: &'static str, payload: Value) -> Result<Vec<u8>, BoundedError> {
    record::encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1u16.to_value()),
        ("kind", Value::str(kind)),
        ("payload", payload),
    ]))
}

/// The driver retains the expected conditioning and frozen valuation of every
/// draw. These digests exclude the policies' decisions and realized scores.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EpisodeDraw {
    pub cluster: Digest32,
    pub conditions: Digest32,
    pub valuation_rule: Digest32,
    pub requirements: Digest32,
    pub operating_rule: Digest32,
    pub reference_policy: Option<Digest32>,
}

impl EpisodeDraw {
    fn record(self) -> Value {
        obj([
            ("cluster", self.cluster.to_value()),
            ("conditions", self.conditions.to_value()),
            ("valuation_rule", self.valuation_rule.to_value()),
            ("requirements", self.requirements.to_value()),
            ("operating_rule", self.operating_rule.to_value()),
            ("reference_policy", self.reference_policy.to_value()),
        ])
    }
}

/// Only constructor-private reports are accepted. In particular a caller
/// cannot attach an arbitrary score to an otherwise legitimate draw.
#[derive(Clone, Copy, Debug)]
pub enum EpisodePair<'a> {
    Original(&'a PairedEpisodeValue),
    Continued(&'a PairedContinuedEpisodeValue),
}

impl<'a> EpisodePair<'a> {
    fn arms(self) -> (&'a OperatingCashReport, &'a OperatingCashReport) {
        match self {
            Self::Original(p) => (p.candidate().operating(), p.comparator().operating()),
            Self::Continued(p) => (p.candidate().source(), p.comparator().source()),
        }
    }
    fn coordinate(self) -> &'a ScoreCoordinate {
        match self {
            Self::Original(p) => p.coordinate(),
            Self::Continued(p) => p.coordinate(),
        }
    }
    fn available_at(self) -> ForestTime {
        match self {
            Self::Original(p) => p.candidate().operating().report_at,
            Self::Continued(p) => p.candidate().tail().operating().report_at,
        }
    }
    fn digest(self) -> Digest32 {
        match self {
            Self::Original(p) => p.digest(),
            Self::Continued(p) => p.digest(),
        }
    }
    /// Useful for retaining an independently generated reference run's
    /// conditioning. Plain, unaudited pairs cannot establish a guarded draw.
    pub fn draw(self) -> Result<EpisodeDraw, BoundedError> {
        let (conditions, rules) = match self {
            Self::Original(p) => (p.conditions(), p.rules_digest),
            Self::Continued(p) => (p.conditions(), p.rules_digest),
        };
        let source = self.arms().0;
        let identity = encode("SuppliedEpisodeCluster", obj([
            ("world", source.world.to_value()),
            ("draw", source.draw.to_value()),
        ]))?;
        Ok(EpisodeDraw {
            operating_rule: source.endpoint(),
            reference_policy: match self {
                Self::Original(_) => None,
                Self::Continued(p) => Some(p.candidate().reference_policy()),
            },
            cluster: Digest32::derive("FMT-CAPPROG-1", &identity),
            conditions,
            valuation_rule: self.coordinate().valuation_rule,
            requirements: rules.ok_or_else(|| invalid(612, "score.episode.rules", "both arms must be guarded"))?,
        })
    }
    fn contribution(self) -> Result<&'a ScoreEnclosure, EpisodeGapKind> {
        let (raw, guarded) = match self {
            Self::Original(p) => (p.contrast(), p.compliant_contrast()),
            Self::Continued(p) => (p.contrast(), p.compliant_contrast()),
        };
        match guarded {
            Some(v) => Ok(v.enclosure()),
            None if raw.is_none() => Err(EpisodeGapKind::MissingValue),
            None => Err(EpisodeGapKind::UnresolvedRequirements),
        }
    }
}

/// The aggregate coordinate names the task's endpoint. Individual terminal
/// rules include world and draw, so each is pinned separately in the roster.
#[derive(Debug)]
pub struct EpisodeRoster {
    coordinate: ScoreCoordinate,
    draws: Vec<EpisodeDraw>,
    bytes: Vec<u8>,
    digest: Digest32,
}

impl EpisodeRoster {
    pub fn new(
        ctl: &KernelCtl<'_>,
        coordinate: &ScoreCoordinate,
        draws: &[EpisodeDraw],
    ) -> Result<Self, BoundedError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if draws.is_empty() || draws.len() > MAX_COMPARISON_CLUSTERS || coordinate.unit.code.len() > 32 {
            return Err(invalid(628, "score.episode.roster", "invalid draw count or unit length"));
        }
        meter.step_solver_iters(draws.len() as u64)?;
        let mut seen = BTreeSet::new();
        let mut rows = Vec::with_capacity(draws.len());
        for draw in draws {
            meter.checkpoint()?;
            if draw.operating_rule != draws[0].operating_rule
                || draw.reference_policy != draws[0].reference_policy {
                return Err(invalid(115, "score.episode.endpoint", "operating rule or reference policy differs"));
            }
            if !seen.insert(draw.cluster) {
                return Err(invalid(612, "score.episode.draw", "world and draw appear more than once"));
            }
            rows.push(draw.record());
        }
        let bytes = encode("SuppliedEpisodeRoster", obj([
            ("coordinate", record::coordinate(coordinate)),
            ("draws", Value::Array(rows)),
        ]))?;
        let digest = Digest32::derive("FMT-CAPPROG-1", &bytes);
        meter.checkpoint()?;
        Ok(Self { coordinate: coordinate.clone(), draws: draws.to_vec(), bytes, digest })
    }
    /// Bind this digest as BoundedMeanSpec.scorer before support review.
    pub fn digest(&self) -> Digest32 { self.digest }
    pub fn p8_bytes(&self) -> &[u8] { &self.bytes }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EpisodeGapKind {
    MissingValue,
    UnresolvedRequirements,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EpisodeGap {
    pub ordinal: u32,
    pub kind: EpisodeGapKind,
}

/// A gap withholds the entire estimate. No trimming, replacement, imputation
/// or scoring an unresolved requirement as a priced expense.
#[derive(Debug)]
pub struct EpisodeComparison {
    pub(super) design: Digest32,
    pub(super) at: ForestTime,
    pub(super) candidate_history: Digest32,
    qualified: Option<RosterReport>,
    gaps: Vec<EpisodeGap>,
    bytes: Vec<u8>,
    digest: Digest32,
}

impl EpisodeComparison {
    pub fn qualified(&self) -> Option<&RosterReport> { self.qualified.as_ref() }
    pub fn gaps(&self) -> &[EpisodeGap] { &self.gaps }
    pub fn p8_bytes(&self) -> &[u8] { &self.bytes }
    pub fn digest(&self) -> Digest32 { self.digest }
}

impl BoundedMean {
    /// Recompute every contribution from the guarded pairs. Require byte
    /// equality, including the report time, coverage gaps and nested result.
    /// No status or monetary value is read from the untrusted receipt.
    pub fn replay_episodes(
        &self,
        ctl: &KernelCtl<'_>,
        recorded: &[u8],
        roster: &EpisodeRoster,
        pairs: &[EpisodePair<'_>],
        work_limit: u64,
    ) -> Result<EpisodeComparison, BoundedError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if recorded.len() > MAX_COMPARISON_RECORD_BYTES {
            return Err(invalid(624, "score.episode.replay", "receipt exceeds byte ceiling"));
        }
        let report = self.evaluate_episodes(ctl, roster, pairs, work_limit)?;
        if report.p8_bytes() != recorded {
            return Err(invalid(218, "score.episode.replay", "recomputed comparison differs"));
        }
        meter.checkpoint()?;
        Ok(report)
    }

    /// Compare pairs in original draw order. Even after a coverage gap, every
    /// other row must still match the frozen design and its actual source.
    pub fn evaluate_episodes(
        &self,
        ctl: &KernelCtl<'_>,
        roster: &EpisodeRoster,
        pairs: &[EpisodePair<'_>],
        work_limit: u64,
    ) -> Result<EpisodeComparison, BoundedError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        let spec = self.spec();
        if roster.digest() != spec.scorer || roster.coordinate != spec.coordinate
            || roster.draws.len() != spec.clusters as usize || pairs.len() != roster.draws.len() {
            return Err(invalid(612, "score.episode.roster", "original reviewed scorer and complete roster required"));
        }
        meter.step_solver_iters(pairs.len() as u64)?;
        let mut outcomes = Vec::with_capacity(pairs.len());
        let mut drawn = Vec::with_capacity(pairs.len());
        let mut gaps = Vec::new();
        let mut entries = Vec::with_capacity(pairs.len());
        let mut candidate = Vec::with_capacity(pairs.len());
        for (i, (&pair, draw)) in pairs.iter().zip(&roster.draws).enumerate() {
            meter.checkpoint()?;
            let (a, b) = pair.arms();
            if a.policy() != spec.candidate || b.policy() != spec.comparator || pair.draw()? != *draw {
                return Err(invalid(612, "score.episode.pair", "foreign policy, draw, conditioning or rules"));
            }
            let at = pair.available_at();
            if at > ctl.now || at < spec.frozen_at {
                return Err(invalid(108, "score.episode.time", "paired report outside comparison window"));
            }
            let mut expected = spec.coordinate.clone();
            expected.valuation_rule = draw.valuation_rule;
            if pair.coordinate() != &expected {
                return Err(invalid(115, "score.episode.coordinate", "incompatible monetary or physical coordinate"));
            }
            let ordinal = i as u32;
            // Operating records bind traces, actual expenses and terminal inventory.
            // The full value receipt also binds unused work, which may depend on
            // the comparator. Keep that out of cross-comparator identity.
            let tail = match pair {
                EpisodePair::Original(_) => None,
                EpisodePair::Continued(p) => Some(p.candidate().tail().operating().digest()),
            };
            candidate.push(obj([
                ("source", a.digest().to_value()),
                ("tail", tail.to_value()),
            ]));
            drawn.push(draw.cluster);
            let status = match pair.contribution() {
                Ok(value) => {
                    outcomes.push(ClusterResult {
                        ordinal,
                        cluster: draw.cluster,
                        design: self.digest(),
                        available_at: at,
                        end: ClusterEnd::Completed,
                        score: Some(value.clone()),
                    });
                    "Qualified"
                }
                Err(kind) => {
                    gaps.push(EpisodeGap { ordinal, kind });
                    match kind {
                        EpisodeGapKind::MissingValue => "MissingValue",
                        EpisodeGapKind::UnresolvedRequirements => "UnresolvedRequirements",
                    }
                }
            };
            entries.push(obj([
                ("pair", pair.digest().to_value()),
                ("status", Value::str(status)),
            ]));
        }
        let qualified = if gaps.is_empty() {
            let child = KernelCtl { budget: meter.remaining(), ..*ctl };
            Some(self.evaluate_outcomes(&child, &drawn, &outcomes, work_limit)?)
        } else {
            None
        };
        let bytes = encode("SuppliedEpisodeComparison", obj([
            ("at", ctl.now.to_value()),
            ("design", self.digest().to_value()),
            ("roster", roster.digest().to_value()),
            ("pairs", Value::Array(entries)),
            ("qualified", qualified.as_ref().map(RosterReport::digest).to_value()),
        ]))?;
        let digest = Digest32::derive("FMT-CAPPROG-1", &bytes);
        meter.checkpoint()?;
        let history = encode("SuppliedCandidateHistory", Value::Array(candidate))?;
        let candidate_history = Digest32::derive("FMT-CAPPROG-1", &history);
        meter.checkpoint()?;
        Ok(EpisodeComparison {
            design: self.digest(),
            at: ctl.now,
            candidate_history,
            qualified,
            gaps,
            bytes,
            digest,
        })
    }
}
