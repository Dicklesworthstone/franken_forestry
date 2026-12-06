//! §10.3 ADR-FCST-01 / INV-FCST-4 pure baseline pairing and paired skill difference
//! (`is_baseline_author`, `parse_baseline_cli_token`, `pairable`, `PairingObservation`,
//! `paired_difference`; BD-279, B3D-WP-08-37).
//!
//! Pure K4 kernel: zero bare `f64` parameters in `pub fn`, zero I/O, zero clocks.
//! Computes `d_i = S(B, y) - S(F, y)` via `fforest_verify::scores` (positive favors candidate).

use super::record::ForecastRecord;
use crate::scores::{
    AuctionForecast, AuctionObservation, FiniteLaw, IntervalForecast, ScoreOutcome, ScoringRule,
    StatusLaw, brier,
};
use fforest_claim::claim::interval::IntervalEnds;
use fforest_claim::claim::representation::Representation;
use fforest_core::ids::{BaselineId, Digest32, InstitutionId, Principal, SeriesId};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_110, REF_224, Refusal};
use fforest_core::units::{DistSpec, ExactQty, Ratio};

/// Exact baseline-author predicate (B3D-WP-08-37): a record is a baseline iff its author is
/// `Principal::Baseline { .. }` or `Principal::Reference { .. }`.
pub fn is_baseline_author(author: &Principal) -> bool {
    matches!(
        author,
        Principal::Baseline { .. } | Principal::Reference { .. }
    )
}

/// Map a CLI `--baseline <token>` value to its canonical baseline [`Principal`] (B3D-WP-08-37):
/// - `"persistence"` -> `Principal::Baseline { id: BaselineId("persistence") }`
/// - `"seasonal"` or `"seasonal-naive"` -> `Principal::Baseline { id: BaselineId("seasonal-naive") }`
/// - `"reference:<institution>:<series>"` -> `Principal::Reference { institution, series }`
pub fn parse_baseline_cli_token(token: &str) -> Result<Principal, Refusal> {
    if token == "persistence" {
        return Ok(Principal::Baseline {
            id: BaselineId::new("persistence").expect("valid baseline id"),
        });
    }
    if token == "seasonal" || token == "seasonal-naive" {
        return Ok(Principal::Baseline {
            id: BaselineId::new("seasonal-naive").expect("valid baseline id"),
        });
    }
    if let Some(rest) = token.strip_prefix("reference:") {
        let mut parts = rest.splitn(2, ':');
        let inst = parts.next().unwrap_or("");
        let series = parts.next().unwrap_or("");
        if let (Ok(institution), Ok(series)) = (InstitutionId::new(inst), SeriesId::new(series)) {
            return Ok(Principal::Reference {
                institution,
                series,
            });
        }
    }
    Err(Refusal::at(REF_110, "forecast.baseline.token").expect("owned refusal 110"))
}

fn ref_224(reason: &str) -> Refusal {
    Refusal::at(REF_224, format!("forecast.224/{reason}")).expect("owned refusal 224")
}

/// Verify that `baseline` can pair with `candidate` under INV-FCST-4 (B3D-WP-08-37):
/// - `baseline.author` must be `Baseline` or `Reference`;
/// - `candidate.info_set == baseline.info_set`;
/// - `candidate.question == baseline.question`;
/// - `candidate.scoring == baseline.scoring`.
///
/// Any mismatch refuses `FFOREST-REF-224 BaselineMissing` (exit 3) with `--baseline` fix hint.
pub fn pairable(candidate: &ForecastRecord, baseline: &ForecastRecord) -> Result<(), Refusal> {
    if !is_baseline_author(&baseline.author) {
        return Err(ref_224("not_baseline_author"));
    }
    if candidate.info_set != baseline.info_set {
        return Err(ref_224("info_set_mismatch"));
    }
    if candidate.question != baseline.question {
        return Err(ref_224("question_mismatch"));
    }
    if candidate.scoring != baseline.scoring {
        return Err(ref_224("scoring_rule_mismatch"));
    }
    Ok(())
}

/// Typed outcome passed to [`paired_difference`] (zero bare `f64` parameters, INV-UNIT-1).
#[derive(Clone, Debug, PartialEq)]
pub enum PairingObservation {
    Scalar(ExactQty),
    Binary(bool),
    Auction(AuctionObservation),
}

fn exact_qty_to_f64(q: ExactQty) -> f64 {
    let mantissa = q.mantissa as f64;
    let denom = det::powi(10.0, i32::from(q.scale));
    mantissa / denom
}

/// Deterministic CRPS of a supported `Closed` or `Ensemble` forecast against scalar `y`.
fn score_crps(
    record: &ForecastRecord,
    y: f64,
    cas_ensemble: &impl Fn(Digest32) -> Option<FiniteLaw>,
) -> Result<f64, Refusal> {
    match &record.dist {
        Representation::Closed(DistSpec::Dirac { at, .. }) => {
            let law = FiniteLaw::dirac(exact_qty_to_f64(*at)).map_err(|e| e.to_refusal())?;
            law.crps(y).map_err(|e| e.to_refusal())
        }
        Representation::Closed(DistSpec::Normal { mu, sd }) => {
            if !mu.is_finite() || !sd.is_finite() || *sd <= 0.0 || !y.is_finite() {
                return Err(ref_224("invalid_normal"));
            }
            // Exact analytical Gaussian CRPS (Gneiting & Raftery 2007) using L-02 deterministic math:
            // CRPS(N(mu, sd^2), y) = sd * [z*(2*Phi(z) - 1) + 2*phi(z) - 1/sqrt(pi)]
            let z = (y - *mu) / *sd;
            let inv_sqrt_2 = 1.0 / det::sqrt(2.0);
            let phi_cdf = 0.5 * (1.0 + det::erf(z * inv_sqrt_2));
            let inv_sqrt_2pi = 1.0 / det::sqrt(2.0 * std::f64::consts::PI);
            let phi_pdf = inv_sqrt_2pi * det::exp(-0.5 * z * z);
            let inv_sqrt_pi = 1.0 / det::sqrt(std::f64::consts::PI);
            let crps = *sd * (z * (2.0 * phi_cdf - 1.0) + 2.0 * phi_pdf - inv_sqrt_pi);
            Ok(crps.max(0.0))
        }
        Representation::Closed(DistSpec::Uniform { lo, hi }) => {
            if !lo.is_finite() || !hi.is_finite() || *lo >= *hi || !y.is_finite() {
                return Err(ref_224("invalid_uniform"));
            }
            // Exact analytical CRPS for Uniform[lo, hi]:
            // Let w = hi - lo, u = clamp((y - lo)/w, 0, 1).
            // CRPS = w * (u^2 - u + 1/3) + distance outside [lo, hi].
            let w = *hi - *lo;
            let out = if y < *lo {
                *lo - y
            } else if y > *hi {
                y - *hi
            } else {
                0.0
            };
            let u = ((y - *lo) / w).clamp(0.0, 1.0);
            Ok((out + w * (u * u - u + 1.0 / 3.0)).max(0.0))
        }
        Representation::Closed(DistSpec::LogNormal { mu, sigma }) => {
            if !mu.is_finite() || !sigma.is_finite() || *sigma <= 0.0 || !y.is_finite() {
                return Err(ref_224("invalid_lognormal"));
            }
            // Deterministic 64-point midpoint quantile approximation via L-02 det::exp/sqrt/erf.
            let n = 64usize;
            let mut members = Vec::with_capacity(n);
            for k in 0..n {
                let p = (k as f64 + 0.5) / (n as f64);
                let z = inverse_normal_cdf_det(p);
                members.push(det::exp(*mu + *sigma * z));
            }
            let law = FiniteLaw::ensemble(&members).map_err(|e| e.to_refusal())?;
            law.crps(y).map_err(|e| e.to_refusal())
        }
        Representation::Closed(DistSpec::Bernoulli { p }) => {
            let law = FiniteLaw::bernoulli(*p).map_err(|e| e.to_refusal())?;
            law.crps(y).map_err(|e| e.to_refusal())
        }
        Representation::Ensemble { artifact, .. } => {
            let law = cas_ensemble(*artifact).ok_or_else(|| ref_224("missing_ensemble_artifact"))?;
            law.crps(y).map_err(|e| e.to_refusal())
        }
        _ => Err(ref_224("unscorable_crps_dist")),
    }
}

/// Deterministic rational-bisection inverse standard normal CDF using only L-02 `det::erf`
/// and `det::sqrt` (zero libm calls, strictly deterministic across targets).
fn inverse_normal_cdf_det(p: f64) -> f64 {
    let inv_sqrt_2 = 1.0 / det::sqrt(2.0);
    let mut lo = -8.0_f64;
    let mut hi = 8.0_f64;
    for _ in 0..54 {
        let mid = 0.5 * (lo + hi);
        let cdf = 0.5 * (1.0 + det::erf(mid * inv_sqrt_2));
        if cdf < p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn score_interval(record: &ForecastRecord, level: Ratio, y: f64) -> Result<f64, Refusal> {
    let (lo, hi) = match &record.dist {
        Representation::Interval(ci) => match ci.ends() {
            IntervalEnds::Closed { lo, hi } => (exact_qty_to_f64(lo), exact_qty_to_f64(hi)),
            _ => return Err(ref_224("interval_not_closed")),
        },
        Representation::Quantiles(qs) => {
            let alpha = Ratio::ONE
                .checked_sub(level)
                .ok_or_else(|| ref_224("invalid_level"))?
                .as_f64();
            let q_lo = alpha / 2.0;
            let q_hi = 1.0 - alpha / 2.0;
            let lo = qs
                .iter()
                .find(|&&(p, _)| (p - q_lo).abs() <= 1e-12)
                .map(|&(_, x)| x)
                .ok_or_else(|| ref_224("missing_lower_quantile"))?;
            let hi = qs
                .iter()
                .find(|&&(p, _)| (p - q_hi).abs() <= 1e-12)
                .map(|&(_, x)| x)
                .ok_or_else(|| ref_224("missing_upper_quantile"))?;
            (lo, hi)
        }
        Representation::Closed(DistSpec::Dirac { at, .. }) => {
            let v = exact_qty_to_f64(*at);
            (v, v)
        }
        Representation::Closed(DistSpec::Normal { mu, sd }) => {
            let alpha = Ratio::ONE
                .checked_sub(level)
                .ok_or_else(|| ref_224("invalid_level"))?
                .as_f64();
            let z = inverse_normal_cdf_det(1.0 - alpha / 2.0);
            (*mu - *sd * z, *mu + *sd * z)
        }
        Representation::Closed(DistSpec::Uniform { lo, hi }) => {
            let alpha = Ratio::ONE
                .checked_sub(level)
                .ok_or_else(|| ref_224("invalid_level"))?
                .as_f64();
            let w = *hi - *lo;
            (*lo + w * (alpha / 2.0), *hi - w * (alpha / 2.0))
        }
        _ => return Err(ref_224("unscorable_interval_dist")),
    };
    let iv = IntervalForecast::new(lo, hi, level).map_err(|e| e.to_refusal())?;
    iv.score(y).map_err(|e| e.to_refusal())
}

fn score_auction(
    record: &ForecastRecord,
    statuses: &crate::scores::StatusSet,
    norm: crate::scores::PriceNorm,
    w: Ratio,
    obs: AuctionObservation,
) -> Result<ScoreOutcome<f64>, Refusal> {
    let pairs = record
        .status_p
        .as_ref()
        .ok_or_else(|| ref_224("auction_missing_status_p"))?;
    let status_law =
        StatusLaw::new(statuses.clone(), pairs.clone()).map_err(|e| e.to_refusal())?;
    let price_law = match &record.dist {
        Representation::Closed(DistSpec::Dirac { at, .. }) => {
            FiniteLaw::dirac(exact_qty_to_f64(*at)).map_err(|e| e.to_refusal())?
        }
        Representation::Closed(DistSpec::Normal { mu, sd }) => {
            let n = 64usize;
            let mut members = Vec::with_capacity(n);
            for k in 0..n {
                let p = (k as f64 + 0.5) / (n as f64);
                members.push(*mu + *sd * inverse_normal_cdf_det(p));
            }
            FiniteLaw::ensemble(&members).map_err(|e| e.to_refusal())?
        }
        Representation::Closed(DistSpec::Uniform { lo, hi }) => {
            let n = 64usize;
            let mut members = Vec::with_capacity(n);
            let width = *hi - *lo;
            for k in 0..n {
                let u = (k as f64 + 0.5) / (n as f64);
                members.push(*lo + u * width);
            }
            FiniteLaw::ensemble(&members).map_err(|e| e.to_refusal())?
        }
        Representation::Closed(DistSpec::LogNormal { mu, sigma }) => {
            let n = 64usize;
            let mut members = Vec::with_capacity(n);
            for k in 0..n {
                let p = (k as f64 + 0.5) / (n as f64);
                members.push(det::exp(*mu + *sigma * inverse_normal_cdf_det(p)));
            }
            FiniteLaw::ensemble(&members).map_err(|e| e.to_refusal())?
        }
        _ => return Err(ref_224("unscorable_auction_price_dist")),
    };
    let af = AuctionForecast::new(status_law, price_law, norm, w).map_err(|e| e.to_refusal())?;
    match af.score(obs).map_err(|e| e.to_refusal())? {
        ScoreOutcome::Scored(s) => Ok(ScoreOutcome::Scored(s.total)),
        ScoreOutcome::Void => Ok(ScoreOutcome::Void),
        ScoreOutcome::Missing => Ok(ScoreOutcome::Missing),
    }
}

/// Compute the paired skill difference `d_i = S(B, y) - S(F, y)` for a pairable
/// `(candidate, baseline)` under their shared [`ScoringRule`] (§10.6, BD-279).
///
/// Positive `d_i` favours the candidate (lower loss than baseline).
pub fn paired_difference(
    candidate: &ForecastRecord,
    baseline: &ForecastRecord,
    obs: &PairingObservation,
    cas_ensemble: impl Fn(Digest32) -> Option<FiniteLaw>,
) -> Result<ScoreOutcome<f64>, Refusal> {
    pairable(candidate, baseline)?;
    match (&candidate.scoring, obs) {
        (ScoringRule::Crps { .. }, PairingObservation::Scalar(qty)) => {
            let y = exact_qty_to_f64(*qty);
            let s_b = score_crps(baseline, y, &cas_ensemble)?;
            let s_f = score_crps(candidate, y, &cas_ensemble)?;
            let d = s_b - s_f;
            if !d.is_finite() {
                return Err(ref_224("non_finite_difference"));
            }
            Ok(ScoreOutcome::Scored(d))
        }
        (ScoringRule::Interval { level }, PairingObservation::Scalar(qty)) => {
            let y = exact_qty_to_f64(*qty);
            let s_b = score_interval(baseline, *level, y)?;
            let s_f = score_interval(candidate, *level, y)?;
            let d = s_b - s_f;
            if !d.is_finite() {
                return Err(ref_224("non_finite_difference"));
            }
            Ok(ScoreOutcome::Scored(d))
        }
        (ScoringRule::Brier { .. }, PairingObservation::Binary(occurred)) => {
            let Representation::Closed(DistSpec::Bernoulli { p: p_f }) = candidate.dist else {
                return Err(ref_224("candidate_brier_requires_bernoulli"));
            };
            let Representation::Closed(DistSpec::Bernoulli { p: p_b }) = baseline.dist else {
                return Err(ref_224("baseline_brier_requires_bernoulli"));
            };
            let s_b = brier(p_b, *occurred).map_err(|e| e.to_refusal())?;
            let s_f = brier(p_f, *occurred).map_err(|e| e.to_refusal())?;
            Ok(ScoreOutcome::Scored(s_b.as_f64() - s_f.as_f64()))
        }
        (
            ScoringRule::AuctionOutcome {
                statuses,
                norm,
                w,
                ..
            },
            PairingObservation::Auction(aobs),
        ) => {
            let b_out = score_auction(baseline, statuses, *norm, *w, *aobs)?;
            let f_out = score_auction(candidate, statuses, *norm, *w, *aobs)?;
            match (b_out, f_out) {
                (ScoreOutcome::Scored(sb), ScoreOutcome::Scored(sf)) => {
                    let d = sb - sf;
                    if !d.is_finite() {
                        return Err(ref_224("non_finite_difference"));
                    }
                    Ok(ScoreOutcome::Scored(d))
                }
                (ScoreOutcome::Void, _) | (_, ScoreOutcome::Void) => Ok(ScoreOutcome::Void),
                _ => Ok(ScoreOutcome::Missing),
            }
        }
        _ => Err(ref_224("observation_rule_mismatch")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::record::{Question, RegistrationRule, public_real_world, question_id};
    use crate::forecast::{CorrectionTag, ForecasterIdentity, SegmentKey};
    use crate::scores::{LossSpan, SlotWeights, Span};
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_core::data_contract::OutcomeVintageRule;
    use fforest_core::ids::{
        InputManifestDigest, LaneId, MethodEditionId, ModelId, QuestionId, RegionId, ResolverId,
        SemVer, SeriesId, SourceId,
    };
    use fforest_core::time::{Days, ForestTime, TimeInterval};
    use fforest_core::units::{BasisSet, FamilyKind, MeasUnit, MeasurandId, QuantityKind};

    fn d(b: u8) -> Digest32 {
        Digest32([b; 32])
    }

    fn base_rec(author: Principal, dist: Representation) -> ForecastRecord {
        let q = Question {
            source: SourceId("tx.tfs.ttpt".into()),
            series: SeriesId("pine-saw".into()),
            target: TimeInterval::new(
                ForestTime::from_micros(1_000),
                ForestTime::from_micros(2_000),
            )
            .unwrap(),
        };
        let m = MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap();
        let fi = ForecasterIdentity::new(d(1), d(2), d(3), d(4), d(5), d(6));
        ForecastRecord {
            question: question_id(&q),
            estimand: m.clone(),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
                time: TemporalSupport::Span(q.target_window()),
                cluster: None,
            },
            dist,
            info_set: InputManifestDigest(d(0xAA)),
            rule: RegistrationRule::Availability,
            resolver: ResolverId("tx.ttpt.pine_saw".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            window: q.target_window(),
            scoring: ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            },
            baselines: vec![],
            author,
            segment: SegmentKey::for_forecaster(
                FamilyKind::World,
                m,
                LaneId::new("tx.ttpt.pine_saw").unwrap(),
                RegionId::new("tx-east").unwrap(),
                Days(60),
                &fi,
                CorrectionTag::Raw,
            ),
            world: public_real_world(),
            lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
            status_p: None,
        }
    }

    #[test]
    fn pairable_same_question_and_rule() {
        let cand = base_rec(
            Principal::Model {
                id: ModelId("m".into()),
                version: SemVer {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
            },
            Representation::Closed(DistSpec::Dirac {
                at: ExactQty {
                    mantissa: 11,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                basis: d(0x41),
            }),
        );
        let base = base_rec(
            Principal::Baseline {
                id: BaselineId::new("persistence").unwrap(),
            },
            Representation::Closed(DistSpec::Dirac {
                at: ExactQty {
                    mantissa: 13,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                basis: d(0x42),
            }),
        );
        pairable(&cand, &base).unwrap();
    }

    #[test]
    fn different_question_not_pairable() {
        let cand = base_rec(
            Principal::Model {
                id: ModelId("m".into()),
                version: SemVer {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
            },
            Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 1.0 }),
        );
        let mut base = base_rec(
            Principal::Baseline {
                id: BaselineId::new("persistence").unwrap(),
            },
            Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 }),
        );
        base.question = QuestionId(d(0xEE));
        let err = pairable(&cand, &base).unwrap_err();
        assert_eq!(err.code(), REF_224);
        assert_eq!(err.exit().0, 3);
        assert!(err.fix_hint().contains("--baseline persistence|seasonal|reference:<id>"));
    }

    #[test]
    fn paired_difference_sign() {
        // Candidate Dirac at 11 vs outcome 10 -> CRPS = 1; Baseline Dirac at 13 vs outcome 10 -> CRPS = 3.
        // d = S(B, y) - S(F, y) = 3 - 1 = +2.
        let cand = base_rec(
            Principal::Model {
                id: ModelId("m".into()),
                version: SemVer {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
            },
            Representation::Closed(DistSpec::Dirac {
                at: ExactQty {
                    mantissa: 11,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                basis: d(0x41),
            }),
        );
        let base = base_rec(
            Principal::Baseline {
                id: BaselineId::new("persistence").unwrap(),
            },
            Representation::Closed(DistSpec::Dirac {
                at: ExactQty {
                    mantissa: 13,
                    scale: 0,
                    unit: MeasUnit(1),
                },
                basis: d(0x42),
            }),
        );
        let obs = PairingObservation::Scalar(ExactQty {
            mantissa: 10,
            scale: 0,
            unit: MeasUnit(1),
        });
        let ScoreOutcome::Scored(delta) = paired_difference(&cand, &base, &obs, |_| None).unwrap()
        else {
            panic!("expected Scored");
        };
        assert!((delta - 2.0).abs() < 1e-12);
    }

    #[test]
    fn cli_baseline_token_mapping() {
        assert_eq!(
            parse_baseline_cli_token("seasonal").unwrap(),
            Principal::Baseline {
                id: BaselineId::new("seasonal-naive").unwrap()
            }
        );
        assert_eq!(
            parse_baseline_cli_token("persistence").unwrap(),
            Principal::Baseline {
                id: BaselineId::new("persistence").unwrap()
            }
        );
        assert_eq!(
            parse_baseline_cli_token("reference:bc.bcts:upset").unwrap(),
            Principal::Reference {
                institution: InstitutionId::new("bc.bcts").unwrap(),
                series: SeriesId::new("upset").unwrap(),
            }
        );
    }
}
