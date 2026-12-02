//! Supplied biological member likelihoods and analytic predictive mixtures.
//!
//! This is the numerical and admission slice of BD-846. Callers supply already
//! evaluated three-component likelihoods on one declared population and score
//! definition. This module does not fit FIA endpoint or mortality models,
//! authenticate a corpus, or turn supplied scores into calibrated evidence.

mod audit;

use fforest_claim::claim::evidence::meet;
use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{Digest32, Fips, MemberId};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkBudget, WorkMeter};
use fforest_core::lift::det;
use fforest_core::refusal::RefusalCode;
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Ratio};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Floating-point numerical results using the pinned deterministic math lift.
/// This is not exact arithmetic or a claim of empirical calibration.
pub const POSTERIOR_DETERMINISM: DeterminismClass = DeterminismClass::BitwisePortable;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Source {
    pub reference: Digest32,
    pub available_at: ForestTime,
    pub evidence: EvidenceClass,
}

/// All scores must use the same population and likelihood measure. The
/// population reference includes the eligibility/management-mixture definition;
/// the likelihood definition includes endpoint protocol and the estimands of
/// its growth, mortality and ingrowth components. The volume edition binds the
/// predictive target: net merchantable cubic feet per acre per growth year.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PosteriorContract {
    pub population: Digest32,
    pub likelihood_definition: Digest32,
    pub volume_edition: Digest32,
}

#[derive(Clone, Debug)]
pub struct MemberPrior {
    pub member: MemberId,
    pub model: Source,
    pub prior: Ratio,
    pub contract: PosteriorContract,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum UnsupportedReason {
    UnknownEcoUnit,
    MissingCrosswalk,
    MissingCovariate,
    OutsideValidity,
}

/// Log likelihoods are not clipped or exponentiated before aggregation.
/// `Impossible` is a genuine zero likelihood, distinct from a missing score.
/// Positive log densities are valid; NaN and infinities in `Finite` are not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConditionLikelihood {
    Finite {
        growth: f64,
        mortality: f64,
        ingrowth: f64,
    },
    Impossible,
    Unsupported(UnsupportedReason),
}

#[derive(Clone, Debug)]
pub struct MemberScore {
    pub member: MemberId,
    pub model: Digest32,
    pub contract: PosteriorContract,
    pub source: Source,
    pub likelihood: ConditionLikelihood,
}

/// One plot-pair condition at county support. Condition IDs must be nonzero;
/// `(pair, condition)` is unique. Conditions of one pair share lineage, county
/// and observation interval. A repeated lineage in different pairs is retained,
/// but may not move counties. Locations and ingest source keys are not accepted.
#[derive(Clone, Debug)]
pub struct ScoredCondition {
    pub pair: Digest32,
    pub condition: u8,
    pub lineage: Digest32,
    pub county: Fips,
    pub observed_from: ForestTime,
    pub observed_through: ForestTime,
    pub available_at: ForestTime,
    pub has_removed_stem: bool,
    pub treatment_codes: [u8; 3],
    pub scores: Vec<MemberScore>,
}

#[derive(Clone, Copy, Debug)]
pub struct PosteriorLimits {
    pub max_members: usize,
    pub max_conditions: usize,
    pub max_scores: usize,
    pub max_holdout_lineages: usize,
}
impl Default for PosteriorLimits {
    fn default() -> Self {
        Self {
            max_members: 64,
            max_conditions: 100_000,
            max_scores: 1_000_000,
            max_holdout_lineages: 100_000,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PosteriorRequest {
    pub as_of: ForestTime,
    pub contract: PosteriorContract,
    pub training_cut: Source,
    pub holdout_manifest: Source,
    pub holdout_lineages: Vec<Digest32>,
    pub members: Vec<MemberPrior>,
    pub conditions: Vec<ScoredCondition>,
    pub limits: PosteriorLimits,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PosteriorMember {
    pub member: MemberId,
    pub model: Digest32,
    pub model_available_at: ForestTime,
    pub prior: Ratio,
    /// None means at least one common-support likelihood was genuinely zero.
    pub summed_log_likelihood: Option<f64>,
    pub weight: f64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConditionDisposition {
    Used,
    CutExcluded,
    /// Every member is scored on the same remaining conditions. A row missing
    /// for one member is excluded for all, with all declared reasons retained.
    CommonSupportExcluded(Vec<(MemberId, UnsupportedReason)>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionReceipt {
    pub pair: Digest32,
    pub condition: u8,
    pub lineage: Digest32,
    pub county: Fips,
    /// Domain-separated digest of the complete admitted row, including scores.
    pub input: Digest32,
    pub disposition: ConditionDisposition,
}

/// Immutable posterior. Its identity binds every input row, exclusion,
/// likelihood/target contract, exact prior, model source and holdout roster.
#[derive(Clone, Debug, PartialEq)]
pub struct SuppliedPosterior {
    contract: PosteriorContract,
    as_of: ForestTime,
    available_at: ForestTime,
    training_cut: Digest32,
    members: Vec<PosteriorMember>,
    rows: Vec<ConditionReceipt>,
    counties: Vec<Fips>,
    used: usize,
    cut_excluded: usize,
    support_excluded: usize,
    log_normalizer: f64,
    evidence: EvidenceClass,
    bytes: Vec<u8>,
    digest: Digest32,
    charged_solver_iters: u64,
}

impl SuppliedPosterior {
    pub fn contract(&self) -> &PosteriorContract {
        &self.contract
    }
    pub fn as_of(&self) -> ForestTime {
        self.as_of
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn training_cut(&self) -> Digest32 {
        self.training_cut
    }
    pub fn members(&self) -> &[PosteriorMember] {
        &self.members
    }
    pub fn rows(&self) -> &[ConditionReceipt] {
        &self.rows
    }
    /// Counties represented by at least one retained common-support condition.
    pub fn counties(&self) -> &[Fips] {
        &self.counties
    }
    pub fn used_conditions(&self) -> usize {
        self.used
    }
    pub fn cut_excluded(&self) -> usize {
        self.cut_excluded
    }
    pub fn common_support_excluded(&self) -> usize {
        self.support_excluded
    }
    pub fn prior_only(&self) -> bool {
        self.used == 0
    }
    pub fn log_normalizer(&self) -> f64 {
        self.log_normalizer
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn charged_solver_iters(&self) -> u64 {
        self.charged_solver_iters
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PosteriorError {
    Malformed(&'static str),
    ContractMismatch(&'static str),
    ModelMismatch(MemberId),
    MemberRoster,
    DuplicateCondition,
    PairMetadataMismatch,
    HoldoutLineage(Digest32),
    FutureEvidence(Digest32),
    UnsupportedCounty(Fips),
    ZeroPredictiveEvidence,
    Numerical(&'static str),
    Limit(&'static str),
    UnsupportedDeterminism,
    Stopped(KernelStop),
    Encoding(String),
}
impl PosteriorError {
    /// Catalogue references only; this slice does not manufacture incomplete
    /// S0 teaching envelopes for the later FIA fit/admission driver.
    pub fn code(&self) -> Option<RefusalCode> {
        Some(RefusalCode(match self {
            Self::Stopped(_) => return None,
            Self::HoldoutLineage(_) => 717,
            Self::FutureEvidence(_) => 108,
            Self::UnsupportedCounty(_) => 102,
            Self::Limit(_) | Self::UnsupportedDeterminism => 110,
            _ => 218,
        }))
    }
}
impl fmt::Display for PosteriorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for PosteriorError {}
impl From<KernelStop> for PosteriorError {
    fn from(error: KernelStop) -> Self {
        Self::Stopped(error)
    }
}
impl From<canonical::Error> for PosteriorError {
    fn from(error: canonical::Error) -> Self {
        Self::Encoding(error.to_string())
    }
}

fn charge(meter: &mut WorkMeter<'_>, n: usize) -> Result<(), PosteriorError> {
    meter.charge(WorkBudget {
        stand_years: 0,
        solver_iters: n as u64,
    })?;
    Ok(())
}
fn control(ctl: &KernelCtl<'_>, as_of: ForestTime) -> Result<(), PosteriorError> {
    if !POSTERIOR_DETERMINISM.satisfies(ctl.determinism) {
        return Err(PosteriorError::UnsupportedDeterminism);
    }
    if ctl.now != as_of {
        return Err(PosteriorError::Malformed("logical time"));
    }
    Ok(())
}
fn finite(value: f64, name: &'static str) -> Result<(), PosteriorError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(PosteriorError::Numerical(name))
    }
}
fn source(
    source: &Source,
    as_of: ForestTime,
    evidence: &mut EvidenceClass,
    available: &mut ForestTime,
) -> Result<(), PosteriorError> {
    if source.available_at > as_of {
        return Err(PosteriorError::FutureEvidence(source.reference));
    }
    *evidence = meet(evidence, &source.evidence);
    *available = (*available).max(source.available_at);
    Ok(())
}
fn same_contract(a: &PosteriorContract, b: &PosteriorContract) -> Result<(), PosteriorError> {
    if a.population != b.population {
        return Err(PosteriorError::ContractMismatch("population"));
    }
    if a.likelihood_definition != b.likelihood_definition {
        return Err(PosteriorError::ContractMismatch("likelihood definition"));
    }
    if a.volume_edition != b.volume_edition {
        return Err(PosteriorError::ContractMismatch("volume edition"));
    }
    Ok(())
}
fn bound(n: usize, declared: usize, hard: usize, name: &'static str) -> Result<(), PosteriorError> {
    if declared > hard || n > declared {
        Err(PosteriorError::Limit(name))
    } else {
        Ok(())
    }
}

/// Update supplied model priors on one shared, admitted condition roster.
/// Holdout overlap refuses the entire request, including excluded cut rows.
/// A zero-common-support request explicitly returns prior-only weights and an
/// empty prediction support. No calibrated or preferred-family claim follows.
pub fn update_supplied_posterior(
    ctl: &KernelCtl<'_>,
    request: &PosteriorRequest,
) -> Result<SuppliedPosterior, PosteriorError> {
    control(ctl, request.as_of)?;
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let lim = request.limits;
    bound(request.members.len(), lim.max_members, 64, "members")?;
    bound(
        request.conditions.len(),
        lim.max_conditions,
        100_000,
        "conditions",
    )?;
    bound(
        request.holdout_lineages.len(),
        lim.max_holdout_lineages,
        100_000,
        "holdout lineages",
    )?;
    let score_count = request
        .conditions
        .iter()
        .try_fold(0usize, |n, row| n.checked_add(row.scores.len()))
        .ok_or(PosteriorError::Limit("scores"))?;
    bound(score_count, lim.max_scores, 1_000_000, "scores")?;
    if request.members.is_empty() {
        return Err(PosteriorError::MemberRoster);
    }
    if request
        .members
        .iter()
        .any(|p| p.member.as_str().len() > 128)
    {
        return Err(PosteriorError::Limit("member identifier"));
    }

    let mut evidence = EvidenceClass::ModelledUncalibrated;
    let mut available = request.training_cut.available_at;
    source(
        &request.training_cut,
        request.as_of,
        &mut evidence,
        &mut available,
    )?;
    source(
        &request.holdout_manifest,
        request.as_of,
        &mut evidence,
        &mut available,
    )?;
    charge(&mut meter, request.holdout_lineages.len())?;
    let holdout: BTreeSet<_> = request.holdout_lineages.iter().copied().collect();
    if holdout.len() != request.holdout_lineages.len() {
        return Err(PosteriorError::Malformed("duplicate holdout lineage"));
    }

    let mut priors: Vec<_> = request.members.iter().collect();
    priors.sort_by(|a, b| a.member.cmp(&b.member));
    let mut prior_sum = Ratio::ZERO;
    for (i, prior) in priors.iter().enumerate() {
        charge(&mut meter, 1)?;
        if i > 0 && priors[i - 1].member == prior.member {
            return Err(PosteriorError::MemberRoster);
        }
        same_contract(&request.contract, &prior.contract)?;
        source(&prior.model, request.as_of, &mut evidence, &mut available)?;
        if prior.prior < Ratio::ZERO {
            return Err(PosteriorError::Malformed("negative prior"));
        }
        prior_sum = prior_sum
            .checked_add(prior.prior)
            .ok_or(PosteriorError::Numerical("prior sum"))?;
    }
    if prior_sum != Ratio::ONE {
        return Err(PosteriorError::Malformed("priors must sum exactly to one"));
    }

    let mut rows: Vec<_> = request.conditions.iter().collect();
    rows.sort_by_key(|r| (r.pair, r.condition));
    let mut sums = vec![Some(0.0); priors.len()];
    let mut receipts = Vec::with_capacity(rows.len());
    let mut used = 0;
    let mut cut_excluded = 0;
    let mut support_excluded = 0;
    let mut counties = BTreeSet::new();
    let mut lineages = BTreeMap::new();
    let mut pair_intervals = BTreeMap::new();
    for (i, row) in rows.iter().enumerate() {
        charge(&mut meter, 1)?;
        // Neither common-support filtering nor cutting exclusions may hide a
        // held-out lineage in a supplied training cut.
        if holdout.contains(&row.lineage) {
            return Err(PosteriorError::HoldoutLineage(row.lineage));
        }
        if row.condition == 0
            || row.observed_from >= row.observed_through
            || row.observed_through > row.available_at
        {
            return Err(PosteriorError::Malformed("condition chronology or ID"));
        }
        if row.available_at > request.as_of || row.available_at > request.training_cut.available_at
        {
            return Err(PosteriorError::FutureEvidence(row.pair));
        }
        if i > 0 && rows[i - 1].pair == row.pair {
            let prev = rows[i - 1];
            if prev.condition == row.condition {
                return Err(PosteriorError::DuplicateCondition);
            }
            if prev.lineage != row.lineage
                || prev.county != row.county
                || prev.observed_from != row.observed_from
                || prev.observed_through != row.observed_through
            {
                return Err(PosteriorError::PairMetadataMismatch);
            }
        }
        if let Some(previous) = lineages.insert(row.lineage, &row.county) {
            if previous != &row.county {
                return Err(PosteriorError::PairMetadataMismatch);
            }
        }
        if let Some(previous) = pair_intervals.insert(
            (row.lineage, row.observed_from, row.observed_through),
            row.pair,
        ) {
            if previous != row.pair {
                return Err(PosteriorError::PairMetadataMismatch);
            }
        }
        if row.scores.len() != priors.len() {
            return Err(PosteriorError::MemberRoster);
        }
        if row.scores.iter().any(|s| s.member.as_str().len() > 128) {
            return Err(PosteriorError::Limit("member identifier"));
        }
        let mut scores: Vec<_> = row.scores.iter().collect();
        scores.sort_by(|a, b| a.member.cmp(&b.member));
        let mut missing = Vec::new();
        for (prior, score) in priors.iter().zip(&scores) {
            charge(&mut meter, 1)?;
            if score.member != prior.member {
                return Err(PosteriorError::MemberRoster);
            }
            if score.model != prior.model.reference {
                return Err(PosteriorError::ModelMismatch(score.member.clone()));
            }
            same_contract(&request.contract, &score.contract)?;
            source(&score.source, request.as_of, &mut evidence, &mut available)?;
            if score.source.available_at < row.available_at
                || score.source.available_at < prior.model.available_at
            {
                return Err(PosteriorError::Malformed("score predates its inputs"));
            }
            match score.likelihood {
                ConditionLikelihood::Finite {
                    growth,
                    mortality,
                    ingrowth,
                } => {
                    finite(growth, "growth log likelihood")?;
                    finite(mortality, "mortality log likelihood")?;
                    finite(ingrowth, "ingrowth log likelihood")?;
                }
                ConditionLikelihood::Impossible => (),
                ConditionLikelihood::Unsupported(reason) => {
                    missing.push((score.member.clone(), reason))
                }
            }
        }
        let disposition = if row.has_removed_stem || row.treatment_codes.contains(&10) {
            cut_excluded += 1;
            ConditionDisposition::CutExcluded
        } else if !missing.is_empty() {
            support_excluded += 1;
            ConditionDisposition::CommonSupportExcluded(missing)
        } else {
            used += 1;
            counties.insert(row.county.clone());
            for (sum, score) in sums.iter_mut().zip(&scores) {
                charge(&mut meter, 1)?;
                match (&mut *sum, &score.likelihood) {
                    (
                        Some(value),
                        ConditionLikelihood::Finite {
                            growth,
                            mortality,
                            ingrowth,
                        },
                    ) => {
                        for term in [growth, mortality, ingrowth] {
                            *value += *term;
                            finite(*value, "summed log likelihood")?;
                        }
                    }
                    (_, ConditionLikelihood::Impossible) => *sum = None,
                    (None, _) => (),
                    (_, ConditionLikelihood::Unsupported(_)) => {
                        unreachable!("common support checked")
                    }
                }
            }
            ConditionDisposition::Used
        };
        let bytes = canonical::encode(&audit::condition(row, &scores))?;
        receipts.push(ConditionReceipt {
            pair: row.pair,
            condition: row.condition,
            lineage: row.lineage,
            county: row.county.clone(),
            input: Digest32::derive("FFOREST-SUPPLIED-GROWTH-SCORE-1", &bytes),
            disposition,
        });
    }

    let mut max: Option<f64> = None;
    for (prior, sum) in priors.iter().zip(&sums) {
        charge(&mut meter, 1)?;
        if let Some(value) = sum {
            if prior.prior > Ratio::ZERO {
                max = Some(max.map_or(*value, |x| x.max(*value)));
            }
        }
    }
    let max = max.ok_or(PosteriorError::ZeroPredictiveEvidence)?;
    let mut scaled = Vec::with_capacity(priors.len());
    let mut total = 0.0;
    for (prior, sum) in priors.iter().zip(&sums) {
        charge(&mut meter, 1)?;
        // Shift likelihoods before combining priors. Adding ln(prior) to a
        // huge common negative log likelihood can round the prior away.
        let value = match sum {
            Some(value) if prior.prior > Ratio::ZERO => {
                prior.prior.as_f64() * det::exp(*value - max)
            }
            _ => 0.0,
        };
        total += value;
        scaled.push(value);
    }
    finite(total, "normalizer")?;
    let log_normalizer = max + det::ln(total);
    finite(log_normalizer, "log normalizer")?;
    let members = priors
        .iter()
        .zip(sums)
        .zip(scaled)
        .map(|((prior, sum), value)| PosteriorMember {
            member: prior.member.clone(),
            model: prior.model.reference,
            prior: prior.prior,
            model_available_at: prior.model.available_at,
            summed_log_likelihood: sum,
            weight: if used == 0 {
                prior.prior.as_f64()
            } else {
                value / total
            },
        })
        .collect();
    let mut result = SuppliedPosterior {
        contract: request.contract.clone(),
        as_of: request.as_of,
        available_at: available,
        training_cut: request.training_cut.reference,
        members,
        rows: receipts,
        counties: counties.into_iter().collect(),
        used,
        cut_excluded,
        support_excluded,
        log_normalizer: if used == 0 { 0.0 } else { log_normalizer },
        evidence,
        bytes: Vec::new(),
        digest: Digest32([0; 32]),
        charged_solver_iters: ctl.budget.solver_iters - meter.remaining().solver_iters,
    };
    result.bytes = canonical::encode(&audit::posterior(&result, request, &priors, &holdout))?;
    result.digest = Digest32::derive("FFOREST-SUPPLIED-GROWTH-POSTERIOR-1", &result.bytes);
    meter.checkpoint()?;
    Ok(result)
}

/// One supplied normal forecast for the fixed net-merchantable-ft³/ac/year
/// target. `residual_sd` and `inflation` remain explicit and separately bound;
/// fitting an inflation factor to observed coverage belongs to BD-172.
#[derive(Clone, Debug)]
pub struct NormalPrediction {
    pub member: MemberId,
    pub model: Digest32,
    pub contract: PosteriorContract,
    pub training_cut: Digest32,
    pub county: Fips,
    pub from: ForestTime,
    pub through: ForestTime,
    pub source: Source,
    pub inflation_source: Source,
    pub mean_ft3_ac_y: f64,
    pub residual_sd_ft3_ac_y: f64,
    pub inflation: f64,
}

#[derive(Clone, Debug)]
pub struct PredictiveRequest {
    pub as_of: ForestTime,
    pub contract: PosteriorContract,
    pub county: Fips,
    pub from: ForestTime,
    pub through: ForestTime,
    pub members: Vec<NormalPrediction>,
}

/// Bracket in the fixed physical target's units. This brackets a quantile of
/// the *numerically evaluated* analytic CDF; it is not outward interval
/// arithmetic, an empirical coverage bound or a confidence interval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumericalQuantile {
    pub probability: Ratio,
    pub lo: f64,
    pub hi: f64,
    pub point: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PredictiveMixture {
    posterior: Digest32,
    contract: PosteriorContract,
    county: Fips,
    as_of: ForestTime,
    available_at: ForestTime,
    from: ForestTime,
    through: ForestTime,
    mean_ft3_ac_y: f64,
    lower: NumericalQuantile,
    upper: NumericalQuantile,
    evidence: EvidenceClass,
    bytes: Vec<u8>,
    digest: Digest32,
    charged_solver_iters: u64,
}
impl PredictiveMixture {
    pub fn posterior(&self) -> Digest32 {
        self.posterior
    }
    pub fn contract(&self) -> &PosteriorContract {
        &self.contract
    }
    pub fn county(&self) -> &Fips {
        &self.county
    }
    pub fn as_of(&self) -> ForestTime {
        self.as_of
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn from(&self) -> ForestTime {
        self.from
    }
    pub fn through(&self) -> ForestTime {
        self.through
    }
    pub fn mean_ft3_ac_y(&self) -> f64 {
        self.mean_ft3_ac_y
    }
    pub fn lower(&self) -> NumericalQuantile {
        self.lower
    }
    pub fn upper(&self) -> NumericalQuantile {
        self.upper
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn charged_solver_iters(&self) -> u64 {
        self.charged_solver_iters
    }
}

impl SuppliedPosterior {
    /// Analytic 10th–90th percentile prediction. It does not use sampled world
    /// draws, average component quantiles or discard zero-weight roster entries.
    pub fn predict(
        &self,
        ctl: &KernelCtl<'_>,
        request: &PredictiveRequest,
    ) -> Result<PredictiveMixture, PosteriorError> {
        control(ctl, request.as_of)?;
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if request.as_of < self.as_of || request.as_of < self.available_at {
            return Err(PosteriorError::FutureEvidence(self.digest));
        }
        same_contract(&self.contract, &request.contract)?;
        if request.from < request.as_of || request.from >= request.through {
            return Err(PosteriorError::Malformed("forecast interval"));
        }
        if self.counties.binary_search(&request.county).is_err() {
            return Err(PosteriorError::UnsupportedCounty(request.county.clone()));
        }
        if request.members.len() != self.members.len() {
            return Err(PosteriorError::MemberRoster);
        }
        if request
            .members
            .iter()
            .any(|p| p.member.as_str().len() > 128)
        {
            return Err(PosteriorError::Limit("member identifier"));
        }
        let mut predictions: Vec<_> = request.members.iter().collect();
        predictions.sort_by(|a, b| a.member.cmp(&b.member));
        let mut evidence = self.evidence.clone();
        let mut available = self.available_at.max(self.as_of);
        let mut components = Vec::with_capacity(predictions.len());
        let mut max_sd = 0.0f64;
        let mut min_mean = f64::INFINITY;
        let mut max_mean = f64::NEG_INFINITY;
        let mut mean = 0.0;
        let mut weight_sum = 0.0;
        for (posterior, prediction) in self.members.iter().zip(&predictions) {
            charge(&mut meter, 1)?;
            if posterior.member != prediction.member {
                return Err(PosteriorError::MemberRoster);
            }
            if posterior.model != prediction.model {
                return Err(PosteriorError::ModelMismatch(prediction.member.clone()));
            }
            same_contract(&self.contract, &prediction.contract)?;
            if prediction.training_cut != self.training_cut {
                return Err(PosteriorError::ContractMismatch("training cut"));
            }
            if prediction.county != request.county
                || prediction.from != request.from
                || prediction.through != request.through
            {
                return Err(PosteriorError::ContractMismatch(
                    "prediction support or interval",
                ));
            }
            source(
                &prediction.source,
                request.as_of,
                &mut evidence,
                &mut available,
            )?;
            source(
                &prediction.inflation_source,
                request.as_of,
                &mut evidence,
                &mut available,
            )?;
            if prediction.source.available_at < posterior.model_available_at {
                return Err(PosteriorError::Malformed("prediction predates model"));
            }
            finite(prediction.mean_ft3_ac_y, "forecast mean")?;
            finite(prediction.residual_sd_ft3_ac_y, "forecast residual SD")?;
            finite(prediction.inflation, "forecast inflation")?;
            if prediction.residual_sd_ft3_ac_y <= 0.0 || prediction.inflation <= 0.0 {
                return Err(PosteriorError::Malformed(
                    "positive SD and inflation required",
                ));
            }
            let sd = prediction.residual_sd_ft3_ac_y * prediction.inflation;
            finite(sd, "inflated forecast SD")?;
            if sd == 0.0 {
                return Err(PosteriorError::Numerical("SD underflow"));
            }
            components.push((posterior.weight, prediction.mean_ft3_ac_y, sd));
            if posterior.weight > 0.0 {
                max_sd = max_sd.max(sd);
                min_mean = min_mean.min(prediction.mean_ft3_ac_y);
                max_mean = max_mean.max(prediction.mean_ft3_ac_y);
                mean += posterior.weight * prediction.mean_ft3_ac_y;
                weight_sum += posterior.weight;
            }
        }
        mean /= weight_sum;
        finite(mean, "mixture mean")?;
        let lo = min_mean - 10.0 * max_sd;
        let hi = max_mean + 10.0 * max_sd;
        finite(lo, "quantile lower bracket")?;
        finite(hi, "quantile upper bracket")?;
        if lo >= hi {
            return Err(PosteriorError::Numerical("unresolvable quantile bracket"));
        }
        // Normalize only the rounding of the retained f64 probabilities.
        // The actual prior/likelihood calculation is frozen in the posterior.
        let mut cdf = |x: f64| -> Result<f64, PosteriorError> {
            charge(&mut meter, components.len())?;
            let mut sum = 0.0;
            for &(weight, mu, sd) in &components {
                if weight != 0.0 {
                    let z = ((x - mu) / sd) * std::f64::consts::FRAC_1_SQRT_2;
                    sum += weight * 0.5 * det::erfc(-z);
                }
            }
            finite(sum, "mixture CDF")?;
            Ok((sum / weight_sum).clamp(0.0, 1.0))
        };
        if cdf(lo)? >= 0.1 || cdf(hi)? <= 0.9 {
            return Err(PosteriorError::Numerical("unresolved distribution tails"));
        }
        let lower = quantile(Ratio::new(1, 10).expect("constant ratio"), lo, hi, &mut cdf)?;
        let upper = quantile(Ratio::new(9, 10).expect("constant ratio"), lo, hi, &mut cdf)?;
        let mut result = PredictiveMixture {
            posterior: self.digest,
            contract: request.contract.clone(),
            county: request.county.clone(),
            as_of: request.as_of,
            available_at: available,
            from: request.from,
            through: request.through,
            mean_ft3_ac_y: mean,
            lower,
            upper,
            evidence,
            bytes: Vec::new(),
            digest: Digest32([0; 32]),
            charged_solver_iters: ctl.budget.solver_iters - meter.remaining().solver_iters,
        };
        result.bytes = canonical::encode(&audit::prediction(
            &result,
            request,
            &predictions,
            available,
        ))?;
        result.digest = Digest32::derive("FFOREST-SUPPLIED-GROWTH-PREDICTION-1", &result.bytes);
        meter.checkpoint()?;
        Ok(result)
    }
}

fn quantile(
    probability: Ratio,
    mut lo: f64,
    mut hi: f64,
    cdf: &mut impl FnMut(f64) -> Result<f64, PosteriorError>,
) -> Result<NumericalQuantile, PosteriorError> {
    let target = probability.as_f64();
    for _ in 0..200 {
        let mid = midpoint(lo, hi);
        if cdf(mid)? < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(NumericalQuantile {
        probability,
        lo,
        hi,
        point: midpoint(lo, hi),
    })
}

fn midpoint(lo: f64, hi: f64) -> f64 {
    if lo.is_sign_negative() == hi.is_sign_negative() {
        // Same-sign subtraction cannot overflow, and this preserves equal
        // subnormal endpoints that would underflow if each were halved.
        lo + (hi - lo) * 0.5
    } else {
        0.5 * lo + 0.5 * hi
    }
}
