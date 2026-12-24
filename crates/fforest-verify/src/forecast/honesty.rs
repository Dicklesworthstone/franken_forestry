//! §10.7 honesty-loop pure K4 core (`BD-286`, `ADR-FCST-06`, `B3D-WP-06a-39`,
//! `B3D-WP-08-01`, `B3D-WP-08-38`, `B3D-WP-08-55`, `B3D-WP-08-57`, `B3D-LEAD-22f`).
//!
//! Pure K4 kernel: zero `fforest_market` imports (`B3D-WP-08-55`), zero `fforest_ledger`,
//! zero clocks, zero `std::{fs, env, net, time}`.
//!
//! Implements:
//! - Log-space exponential gym weights `w_j \propto w_j^0 exp(-eta * sum_b S_{j,b})`
//!   (strictly positive, never zero, KAT `0.5 -> 0.1192`; `ValidationOnly` refuses `181`).
//! - `SignEFactor::new` enforcing `E_{p0}[f] <= 1` in exact `Ratio` arithmetic (`FFOREST-REF-248`
//!   `InvalidEFactor`, exit 3, rejecting the `0.6*1 + 0.4*1.9 = 1.36` raw unconditional skip
//!   design with `NullInvalid { expectation: 34/25 }`).
//! - Ville-valid exclusion (`E >= K/0.05`: `K=1` bar 20, `K=5` bar 100) with causal-identification
//!   guard (`causal_identified = false => Ambiguity`) and hindcast discovery-weight-only factor.
//! - Private-constructor `SkillSentence` minted solely by `render_skill` (refusing `226` when
//!   no crossing supports the claim or the estimand differs, e.g. opposite-sign raw vs normalized).
//! - Unchecked-skill wording linter used by `tests/skill_wording.rs` (`t-layer`).

use crate::forecast::investigation::refusal_validation_only_181;
use crate::forecast::{RegistrationRule, RuleWording, StudyPurpose, rule_wording};
use crate::scores::RaceEstimand;
use fforest_core::ids::{BaselineId, Digest32, LaneId};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_110, REF_226, REF_248, Refusal};
use fforest_core::time::{ForestTime, TimeBounds};
use fforest_core::units::{Interval, Ratio};
use std::fmt;

/// Default informative-slot betting parameter `lambda = 1.8 = 9/5` (ADR-FCST-06).
pub fn default_sign_lambda() -> Ratio {
    Ratio::new(9, 5).expect("9/5")
}

/// Cumulative proper-score loss `sum_b S_{j,b}` for exponential weighting (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CumulativeLoss(pub f64);

/// Nonnegative exponential-weight learning rate `eta` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LearningRate(pub f64);

/// Nonnegative e-value observed on a sign/exclusion process (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EValue(pub f64);

/// Positive discovery weight scaled by vintage-pinned hindcasts (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiscoveryWeight(pub f64);

/// Descriptive unregistered score difference (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScoreDelta(pub f64);

/// Pure log-space gym weights `w_j \propto w_j^0 * exp(-eta * cum_loss_j)`.
///
/// Computed via log-sum-exp so weights always sum to `1.0` and stay strictly positive (`> 0.0`)
/// even at extreme horizons (up to `10^6` blocks). Never persists a weight record (B3D-WP-08-55).
pub fn weights(
    w0: &[Ratio],
    cum_loss: &[CumulativeLoss],
    eta: LearningRate,
) -> Result<Vec<f64>, Refusal> {
    if w0.is_empty() || w0.len() != cum_loss.len() {
        return Err(Refusal::at(REF_110, "forecast.honesty.weights.len").expect("110"));
    }
    if !eta.0.is_finite() || eta.0 < 0.0 {
        return Err(Refusal::at(REF_110, "forecast.honesty.weights.eta").expect("110"));
    }
    let mut log_unnorm = Vec::with_capacity(w0.len());
    let mut max_log = f64::NEG_INFINITY;
    for (&prior, &CumulativeLoss(loss)) in w0.iter().zip(cum_loss.iter()) {
        if prior <= Ratio::ZERO || !loss.is_finite() {
            return Err(Refusal::at(REF_110, "forecast.honesty.weights.input").expect("110"));
        }
        let lp = det::ln(prior.as_f64()) - eta.0 * loss;
        if !lp.is_finite() {
            return Err(Refusal::at(REF_110, "forecast.honesty.weights.nonfinite").expect("110"));
        }
        if lp > max_log {
            max_log = lp;
        }
        log_unnorm.push(lp);
    }
    // Log-sum-exp normalizer. Clamp shifted exponent away from binary64 underflow floor so
    // losing members decay smoothly and never reach exact 0.0 ("never to zero").
    let sum_exp: f64 = log_unnorm.iter().map(|&lv| det::exp(lv - max_log)).sum();
    let log_z = max_log + det::ln(sum_exp);
    let mut out: Vec<f64> = log_unnorm
        .iter()
        .map(|&lv| {
            let w = det::exp(lv - log_z);
            if w > 0.0 { w } else { f64::MIN_POSITIVE }
        })
        .collect();
    let total: f64 = out.iter().sum();
    for w in &mut out {
        *w /= total;
        if *w == 0.0 {
            *w = f64::MIN_POSITIVE;
        }
    }
    Ok(out)
}

/// Study-purpose-guarded gym weights (B3D-LEAD-22f): refuses `181` (exit 3) on
/// `StudyPurpose::ValidationOnly` before reading any score.
pub fn weights_for_study(
    purpose: StudyPurpose,
    w0: &[Ratio],
    cum_loss: &[CumulativeLoss],
    eta: LearningRate,
) -> Result<Vec<f64>, Refusal> {
    if purpose == StudyPurpose::ValidationOnly {
        return Err(refusal_validation_only_181(
            "forecast.honesty.weights.validation_only",
        ));
    }
    weights(w0, cum_loss, eta)
}

/// §10.7 pre-exclusion robustness wording ("robust across family F at digest d").
pub fn robustness_wording(family_name: &str, digest: Digest32) -> String {
    format!("robust across family {family_name} at digest {}", digest.to_hex())
}

/// ADR-FCST-06 sign e-factor designs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignDesign {
    /// Informative-slot conditional null `P(MaterialContradict | Informative, F_{j-1}) <= 1/2`:
    /// `factor = 1 + lambda * (x - 1/2)` on informative slots (`x = 1` contradict, `x = 0` agree),
    /// `1` on `Indeterminate` (`None`), with fixed `lambda in (0, 2)` (default `1.8`).
    InformativeSlot { lambda: Ratio },
    /// Full multinomial e-factor `f(c) = q(c) / p0(c)` over `[Agree, Contradict, Indeterminate]`
    /// with `E_{p0}[f] = sum p0(c) * f(c) <= 1` checked in exact `Ratio` arithmetic.
    Multinomial { q: [Ratio; 3], p0: [Ratio; 3] },
    /// Raw unconditional sign-accuracy null with explicit factors `[f_agree, f_contradict, f_indet]`
    /// and null probabilities `p0` — checks `E_{p0}[f] <= 1` in exact `Ratio` arithmetic (catches
    /// the planted `0.6*1 + 0.4*1.9 = 1.36 > 1` skip design with `FFOREST-REF-248`!).
    UnconditionalExplicit {
        factors: [Ratio; 3],
        p0: [Ratio; 3],
    },
    /// Preferred proper predictive-score e-process comparison (reuses BD-274 Race/BlockPair).
    ProperScore,
}

/// Typed invalid-null error carrying the exact `Ratio` null expectation `> 1`,
/// converting directly into `FFOREST-REF-248 InvalidEFactor` (exit 3; B3D-WP-06a-39).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NullInvalid {
    pub expectation: Ratio,
}

impl NullInvalid {
    pub fn to_refusal(self) -> Refusal {
        Refusal::at(
            REF_248,
            format!("forecast.honesty.invalid_efactor/{}", self.expectation),
        )
        .expect("owned 248 refusal")
    }
}

impl fmt::Display for NullInvalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-248 InvalidEFactor: null expectation {} exceeds 1",
            self.expectation
        )
    }
}

impl std::error::Error for NullInvalid {}

impl From<NullInvalid> for Refusal {
    fn from(err: NullInvalid) -> Self {
        err.to_refusal()
    }
}

/// Checked ADR-FCST-06 sign e-factor (`E_{p0}[f] <= 1` guaranteed by construction).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignEFactor {
    f_agree: Ratio,
    f_contradict: Ratio,
    f_indeterminate: Ratio,
}

impl SignEFactor {
    /// Construct a validated `SignEFactor`, refusing `NullInvalid` (`FFOREST-REF-248`, exit 3)
    /// whenever the null expectation exceeds `1` or design parameters are inadmissible.
    pub fn new(design: SignDesign) -> Result<Self, NullInvalid> {
        let two = Ratio::new(2, 1).expect("2/1");
        let half = Ratio::new(1, 2).expect("1/2");
        match design {
            SignDesign::InformativeSlot { lambda } => {
                if lambda <= Ratio::ZERO || lambda >= two {
                    return Err(NullInvalid {
                        expectation: two,
                    });
                }
                let half_lam = lambda.checked_mul(half).expect("lambda/2");
                let f_agree = Ratio::ONE.checked_sub(half_lam).expect("1 - lambda/2");
                let f_contradict = Ratio::ONE.checked_add(half_lam).expect("1 + lambda/2");
                // Conditional null expectation at p = 1/2: 0.5*(1 - l/2) + 0.5*(1 + l/2) = 1.
                Ok(Self {
                    f_agree,
                    f_contradict,
                    f_indeterminate: Ratio::ONE,
                })
            }
            SignDesign::Multinomial { q, p0 } => {
                let mut sum_p0 = Ratio::ZERO;
                let mut sum_q = Ratio::ZERO;
                for i in 0..3 {
                    if p0[i] <= Ratio::ZERO || q[i] < Ratio::ZERO {
                        return Err(NullInvalid { expectation: two });
                    }
                    sum_p0 = sum_p0
                        .checked_add(p0[i])
                        .ok_or(NullInvalid { expectation: two })?;
                    sum_q = sum_q
                        .checked_add(q[i])
                        .ok_or(NullInvalid { expectation: two })?;
                }
                if sum_p0 != Ratio::ONE {
                    return Err(NullInvalid {
                        expectation: sum_p0.max(two),
                    });
                }
                // E_{p0}[q/p0] = sum_c p0(c) * (q(c)/p0(c)) = sum_c q(c) <= 1.
                if sum_q > Ratio::ONE {
                    return Err(NullInvalid { expectation: sum_q });
                }
                Ok(Self {
                    f_agree: q[0].checked_div(p0[0]).expect("p0>0"),
                    f_contradict: q[1].checked_div(p0[1]).expect("p0>0"),
                    f_indeterminate: q[2].checked_div(p0[2]).expect("p0>0"),
                })
            }
            SignDesign::UnconditionalExplicit { factors, p0 } => {
                let mut sum_p0 = Ratio::ZERO;
                let mut exp_f = Ratio::ZERO;
                for i in 0..3 {
                    if p0[i] < Ratio::ZERO || factors[i] < Ratio::ZERO {
                        return Err(NullInvalid { expectation: two });
                    }
                    sum_p0 = sum_p0
                        .checked_add(p0[i])
                        .ok_or(NullInvalid { expectation: two })?;
                    let term = p0[i]
                        .checked_mul(factors[i])
                        .ok_or(NullInvalid { expectation: two })?;
                    exp_f = exp_f
                        .checked_add(term)
                        .ok_or(NullInvalid { expectation: two })?;
                }
                if sum_p0 != Ratio::ONE {
                    return Err(NullInvalid {
                        expectation: sum_p0.max(two),
                    });
                }
                if exp_f > Ratio::ONE {
                    return Err(NullInvalid { expectation: exp_f });
                }
                Ok(Self {
                    f_agree: factors[0],
                    f_contradict: factors[1],
                    f_indeterminate: factors[2],
                })
            }
            SignDesign::ProperScore => Ok(Self {
                f_agree: Ratio::ONE,
                f_contradict: Ratio::ONE,
                f_indeterminate: Ratio::ONE,
            }),
        }
    }

    /// Evaluate the exact `Ratio` e-factor on one generic sign slot:
    /// `Some(true)` = `MaterialContradict`, `Some(false)` = `MaterialAgree`,
    /// `None` = `Indeterminate` (factor `1` under informative-slot conditional null).
    pub const fn factor(&self, x: Option<bool>) -> Ratio {
        match x {
            Some(false) => self.f_agree,
            Some(true) => self.f_contradict,
            None => self.f_indeterminate,
        }
    }

    /// Multiply factors over a slot sequence in exact `f64` product space (starting at `1.0`).
    pub fn evaluate_e(&self, slots: &[Option<bool>]) -> f64 {
        let mut e = 1.0_f64;
        for &slot in slots {
            e *= self.factor(slot).as_f64();
        }
        e
    }
}

/// ADR-FCST-06 / §19.13 generic exclusion verdict (zero `fforest_market` imports; B3D-WP-08-55).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Exclusion {
    Excluded { e: f64 },
    Retained { e: f64 },
    Ambiguity { slots_observed: u32 },
    NotRun,
    Pending,
}

/// Evaluate Ville-valid exclusion at bar `K / 0.05 = 20 * K`:
/// - `informative == 0` -> `NotRun`
/// - `!causal_identified` -> `Ambiguity { slots_observed: informative }` (never prunes!)
/// - `e >= 20.0 * k` -> `Excluded { e }`
/// - `e <= 1.0` and `informative < 2` -> `Pending`
/// - otherwise -> `Retained { e }`
pub fn exclusion(causal_identified: bool, e: EValue, k: u32, informative: u32) -> Exclusion {
    if informative == 0 {
        return Exclusion::NotRun;
    }
    if !causal_identified {
        return Exclusion::Ambiguity {
            slots_observed: informative,
        };
    }
    let bar = 20.0 * f64::from(k.max(1));
    if e.0 >= bar {
        Exclusion::Excluded { e: e.0 }
    } else if informative == 1 && e.0 < bar {
        Exclusion::Pending
    } else {
        Exclusion::Retained { e: e.0 }
    }
}

/// Study-purpose-guarded exclusion (B3D-LEAD-22f): refuses `181` (exit 3) on `ValidationOnly`.
pub fn exclusion_for_study(
    purpose: StudyPurpose,
    causal_identified: bool,
    e: EValue,
    k: u32,
    informative: u32,
) -> Result<Exclusion, Refusal> {
    if purpose == StudyPurpose::ValidationOnly {
        return Err(refusal_validation_only_181(
            "forecast.honesty.exclusion.validation_only",
        ));
    }
    Ok(exclusion(causal_identified, e, k, informative))
}

/// Apply vintage-pinned hindcast factor (`StudyRecord.hindcast_weight`, default `1/1`) strictly to
/// discovery weight — NEVER to class exclusion (ADR-FCST-06, B3D-WP-08-55).
pub fn discovery_weight(w: DiscoveryWeight, hindcast_weight: Ratio) -> Result<f64, Refusal> {
    if !w.0.is_finite()
        || w.0 <= 0.0
        || hindcast_weight <= Ratio::ZERO
        || hindcast_weight > Ratio::ONE
    {
        return Err(Refusal::at(REF_110, "forecast.honesty.discovery_weight").expect("110"));
    }
    Ok(w.0 * hindcast_weight.as_f64())
}

/// Committed crossing evidence consumed by `render_skill` (BD-274 Race crossing).
#[derive(Clone, Debug, PartialEq)]
pub struct CrossingView {
    pub procedure: String,
    pub lane: LaneId,
    pub baseline: BaselineId,
    pub e_value: f64,
    pub threshold: f64,
    pub registered_null: String,
    pub bound_estimand: RaceEstimand,
    pub update_units: u32,
    pub resolutions: u32,
    pub observed_delta: f64,
    pub crossed: bool,
}

/// Sealed §10.7 skill sentence (B3D-WP-08-57): private fields, built ONLY by `render_skill`.
///
/// ```compile_fail
/// use fforest_verify::forecast::honesty::SkillSentence;
/// let _forged = SkillSentence { text: "beats baseline".into() };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SkillSentence {
    text: String,
}

impl SkillSentence {
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for SkillSentence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

fn estimand_label(e: RaceEstimand) -> &'static str {
    match e {
        RaceEstimand::WeightedSlotNormalized => "WeightedSlotNormalized",
        RaceEstimand::WeightedRawScore => "WeightedRawScore",
    }
}

/// Render the SOLE allowed §10.7 real-world skill sentence from a committed crossing:
/// `"for X in L versus B, e-value E rejects registered null H for estimand T over b updates (n resolutions); observed T difference Δ"`.
///
/// Refuses `FFOREST-REF-226` (exit 3) when:
/// - `c.crossed` is false or `c.e_value < c.threshold` or `!c.e_value.is_finite()`, OR
/// - `requested != c.bound_estimand` (e.g., requesting `WeightedRawScore` on a
///   `WeightedSlotNormalized` study — the opposite-sign `-4.005` vs `+0.495495` fixture!).
pub fn render_skill(c: &CrossingView, requested: RaceEstimand) -> Result<SkillSentence, Refusal> {
    if !c.crossed
        || !c.e_value.is_finite()
        || !c.threshold.is_finite()
        || c.e_value < c.threshold
        || c.update_units == 0
        || c.resolutions == 0
    {
        return Err(
            Refusal::at(REF_226, "forecast.honesty.skill.no_valid_crossing").expect("owned 226"),
        );
    }
    if requested != c.bound_estimand {
        return Err(
            Refusal::at(REF_226, "forecast.honesty.skill.estimand_mismatch").expect("owned 226"),
        );
    }
    let text = format!(
        "for {} in {} versus {}, e-value {:.4} rejects registered null {} for estimand {} over {} updates ({} resolutions); observed {} difference {:+.6}",
        c.procedure,
        c.lane.as_str(),
        c.baseline.as_str(),
        c.e_value,
        c.registered_null,
        estimand_label(c.bound_estimand),
        c.update_units,
        c.resolutions,
        estimand_label(c.bound_estimand),
        c.observed_delta
    );
    Ok(SkillSentence { text })
}

/// Descriptive non-skill label for secondary displayed differences (§10.7).
pub fn render_descriptive_difference(label: &str, delta: ScoreDelta) -> String {
    format!("descriptive (unregistered comparison): {label} = {:+.6}", delta.0)
}

/// Render BD-278 result wording class (`foresight` / `nowcast` / `projection`; B3D-WP-08-38).
pub fn render_result_wording(
    rule: RegistrationRule,
    valid: Interval<ForestTime>,
    recorded: TimeBounds,
) -> RuleWording {
    rule_wording(rule, valid, recorded)
}

/// Banned ungrounded skill phrases outside `SkillSentence` (B3D-WP-08-57).
pub const BANNED_SKILL_PHRASES: [&str; 4] = ["beats", "outperforms", "better than baseline", "skill"];

/// Lint registered output text (e.g., `verbs.toml` examples and report templates) for ungrounded
/// skill wording outside `SkillSentence` (B3D-WP-08-57). Refuses `FFOREST-REF-226` (exit 3) on
/// any banned phrase, exempting the registered M0/M1 CLI command token `"forest growth skill test"`
/// (and its schema ID `"forest.growth.skill.test"`).
pub fn lint_skill_wording_text(surface: &str, text: &str) -> Result<(), Refusal> {
    let lower = text.to_ascii_lowercase();
    let scrubbed = lower
        .replace("forest growth skill test", "forest growth __verb__ test")
        .replace("forest.growth.skill.test", "forest.growth.__verb__.test");
    for phrase in BANNED_SKILL_PHRASES {
        if contains_phrase_word(&scrubbed, phrase) {
            return Err(
                Refusal::at(REF_226, format!("forecast.honesty.wording_lint/{surface}"))
                    .expect("owned 226"),
            );
        }
    }
    Ok(())
}

fn contains_phrase_word(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut start = 0usize;
    while let Some(rel) = haystack[start..].find(needle) {
        let idx = start + rel;
        let end = idx + needle.len();
        let left_ok = idx == 0 || !bytes[idx - 1].is_ascii_alphanumeric();
        let right_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if left_ok && right_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::refusal::row;
    use fforest_core::time::{TimeEvidence, TimeSource};

    fn sample_crossing(estimand: RaceEstimand, delta: f64, crossed: bool) -> CrossingView {
        CrossingView {
            procedure: "proc-v1".into(),
            lane: LaneId::new("tx-ttpt").unwrap(),
            baseline: BaselineId::new("bl-persist").unwrap(),
            e_value: if crossed { 125.0 } else { 4.2 },
            threshold: 100.0,
            registered_null: "FMT-NULL-1:H0".into(),
            bound_estimand: estimand,
            update_units: 24,
            resolutions: 144,
            observed_delta: delta,
            crossed,
        }
    }

    #[test]
    fn gym_weight_kat_0119() {
        // §10.7 step 3 KAT: two members w0 = (1/2, 1/2), one 0.05 worse x 40 blocks (cum_loss = 2.0 vs 0.0).
        // w = e^{-2} / (e^{-2} + 1) = 0.11920292...
        let half = Ratio::new(1, 2).unwrap();
        let w = weights(
            &[half, half],
            &[CumulativeLoss(2.0), CumulativeLoss(0.0)],
            LearningRate(1.0),
        )
        .unwrap();
        assert!((w[0] - 0.1192).abs() < 0.0005, "got {}", w[0]);
        assert!((w[0] + w[1] - 1.0).abs() < 1e-12);

        // Strictly positive ("never to zero") up to 10^6 blocks!
        for blocks in [40u64, 1_000, 100_000, 1_000_000] {
            let loss = 0.05 * (blocks as f64);
            let ws = weights(
                &[half, half],
                &[CumulativeLoss(loss), CumulativeLoss(0.0)],
                LearningRate(1.0),
            )
            .unwrap();
            assert!(ws[0] > 0.0, "weight reached zero at blocks={blocks}");
            assert!(ws[1] > 0.0);
        }
    }

    #[test]
    fn weights_sum_to_one() {
        // Property test over 10,000 Philox-seeded loss matrices.
        let half = Ratio::new(1, 2).unwrap();
        let quarter = Ratio::new(1, 4).unwrap();
        let w0 = [half, quarter, quarter];
        for i in 0..10_000u32 {
            let blk = philox4x32_10([i, 0, 286, 0], [0x0286_0001, 0x0286_0002]);
            let l0 = CumulativeLoss(f64::from(blk[0] % 500) / 10.0);
            let l1 = CumulativeLoss(f64::from(blk[1] % 500) / 10.0);
            let l2 = CumulativeLoss(f64::from(blk[2] % 500) / 10.0);
            let ws = weights(&w0, &[l0, l1, l2], LearningRate(1.0)).unwrap();
            let sum: f64 = ws.iter().sum();
            assert!((sum - 1.0).abs() < 1e-12, "sum={sum}");
            assert!(ws.iter().all(|&x| x > 0.0 && x.is_finite()));
        }
    }

    #[test]
    fn informative_slot_bars() {
        // ADR-FCST-06 / §19.13 KATs: lambda = 1.8 -> mismatch factor = 1.9, None -> factor 1.
        let ef = SignEFactor::new(SignDesign::InformativeSlot {
            lambda: default_sign_lambda(),
        })
        .unwrap();
        assert_eq!(ef.factor(Some(true)), Ratio::new(19, 10).unwrap());
        assert_eq!(ef.factor(Some(false)), Ratio::new(1, 10).unwrap());
        assert_eq!(ef.factor(None), Ratio::ONE);

        // K = 1 bar 20: 4 mismatches = 13.0321 (retained), 5 = 24.7610 (excluded), with Indeterminate None.
        let e4 = ef.evaluate_e(&[Some(true), None, Some(true), Some(true), Some(true)]);
        assert!((e4 - 13.0321).abs() < 1e-4);
        assert!(matches!(exclusion(true, EValue(e4), 1, 4), Exclusion::Retained { .. }));

        let e5 = ef.evaluate_e(&[
            Some(true),
            Some(true),
            None,
            Some(true),
            Some(true),
            Some(true),
        ]);
        assert!((e5 - 24.76099).abs() < 1e-4);
        assert!(matches!(exclusion(true, EValue(e5), 1, 5), Exclusion::Excluded { .. }));

        // K = 5 bar 100: 7 mismatches = 89.3872 (retained), 8 = 169.8356 (excluded).
        let e7 = ef.evaluate_e(&[Some(true); 7]);
        assert!((e7 - 89.3871739).abs() < 1e-4);
        assert!(matches!(exclusion(true, EValue(e7), 5, 7), Exclusion::Retained { .. }));

        let e8 = ef.evaluate_e(&[Some(true); 8]);
        assert!((e8 - 169.83563041).abs() < 1e-4);
        assert!(matches!(exclusion(true, EValue(e8), 5, 8), Exclusion::Excluded { .. }));
    }

    #[test]
    fn multinomial_null_check() {
        let valid = SignEFactor::new(SignDesign::Multinomial {
            q: [
                Ratio::new(1, 5).unwrap(),
                Ratio::new(1, 2).unwrap(),
                Ratio::new(3, 10).unwrap(),
            ],
            p0: [
                Ratio::new(1, 4).unwrap(),
                Ratio::new(1, 4).unwrap(),
                Ratio::new(1, 2).unwrap(),
            ],
        });
        assert!(valid.is_ok());

        let invalid = SignEFactor::new(SignDesign::Multinomial {
            q: [
                Ratio::new(1, 2).unwrap(),
                Ratio::new(1, 2).unwrap(),
                Ratio::new(1, 10).unwrap(),
            ],
            p0: [
                Ratio::new(1, 3).unwrap(),
                Ratio::new(1, 3).unwrap(),
                Ratio::new(1, 3).unwrap(),
            ],
        })
        .unwrap_err();
        assert_eq!(invalid.expectation, Ratio::new(11, 10).unwrap());
        let refusal: Refusal = invalid.into();
        assert_eq!(refusal.code(), REF_248);
        assert_eq!(refusal.exit().0, 3);
    }

    #[test]
    fn skip_small_moves_136_refused() {
        // Planted r6_P3B_checks.py fixture: 0.6 * 1 + 0.4 * 1.9 = 34/25 = 1.36 > 1 -> 248 (exit 3).
        let err = SignEFactor::new(SignDesign::UnconditionalExplicit {
            factors: [
                Ratio::new(1, 10).unwrap(),
                Ratio::new(19, 10).unwrap(),
                Ratio::ONE,
            ],
            p0: [
                Ratio::ZERO,
                Ratio::new(2, 5).unwrap(),
                Ratio::new(3, 5).unwrap(),
            ],
        })
        .unwrap_err();
        assert_eq!(err, NullInvalid {
            expectation: Ratio::new(34, 25).unwrap(),
        });
        let refusal = err.to_refusal();
        assert_eq!(refusal.code(), REF_248);
        assert_eq!(refusal.exit().0, 3);
    }

    #[test]
    fn refusal_248_row_fields() {
        let r = row(REF_248).expect("REF_248 registered row");
        assert_eq!(r.exit.0, 3);
        assert!(!r.retryable);
        assert_eq!(r.retry_after_s, None);
        assert_eq!(r.docs.as_str(), "robot-docs#FFOREST-REF-248");
        assert!(r.fix_cmd.is_none());
        assert!(!r.fix_hint.is_empty());
    }

    #[test]
    fn validation_only_study_weights_and_pruning_181() {
        let half = Ratio::new(1, 2).unwrap();
        let w_err = weights_for_study(
            StudyPurpose::ValidationOnly,
            &[half, half],
            &[CumulativeLoss(2.0), CumulativeLoss(0.0)],
            LearningRate(1.0),
        )
        .unwrap_err();
        assert_eq!(w_err.exit().0, 3);
        assert!(w_err.where_().as_str().ends_with(".ref181"));

        let e_err =
            exclusion_for_study(StudyPurpose::ValidationOnly, true, EValue(30.0), 1, 5)
                .unwrap_err();
        assert_eq!(e_err.exit().0, 3);
        assert!(e_err.where_().as_str().ends_with(".ref181"));

        // Descriptive report stays allowed, and Calibration proceeds cleanly.
        let desc = render_descriptive_difference("raw_diff", ScoreDelta(-4.005));
        assert!(desc.starts_with("descriptive"));
        assert!(
            weights_for_study(
                StudyPurpose::Calibration,
                &[half, half],
                &[CumulativeLoss(2.0), CumulativeLoss(0.0)],
                LearningRate(1.0),
            )
            .is_ok()
        );
        assert!(exclusion_for_study(StudyPurpose::Calibration, true, EValue(30.0), 1, 5).is_ok());
    }

    #[test]
    fn confounded_causal_not_pruned() {
        assert_eq!(
            exclusion(false, EValue(200.0), 1, 8),
            Exclusion::Ambiguity { slots_observed: 8 }
        );
        assert_eq!(
            exclusion(true, EValue(200.0), 1, 8),
            Exclusion::Excluded { e: 200.0 }
        );
    }

    #[test]
    fn hindcast_lowers_never_removes() {
        let w_base = DiscoveryWeight(0.5_f64);
        let w_half = discovery_weight(w_base, Ratio::new(1, 2).unwrap()).unwrap();
        assert!((w_half - 0.25).abs() < 1e-12);
        let w_default = discovery_weight(w_base, Ratio::ONE).unwrap();
        assert!((w_default - 0.5).abs() < 1e-12);
        // Hindcast lowers discovery weight only and stays strictly positive; never prunes.
        assert!(w_half > 0.0);
    }

    #[test]
    fn no_sign_type_import() {
        // Static structural invariant (B3D-WP-08-55): this file never imports `fforest_market`.
        let src = include_str!("honesty.rs");
        assert!(
            src.lines()
                .filter(|line| line.trim_start().starts_with("use "))
                .all(|line| !line.contains("fforest_market")),
            "forecast::honesty must not import fforest_market"
        );
    }

    #[test]
    fn wording_classes() {
        let t0 = ForestTime::from_micros(1_790_000_000_000_000);
        let t1 = ForestTime::from_micros(1_790_000_000_000_001);
        let t2 = ForestTime::from_micros(1_790_000_086_400_000);
        let rec = TimeBounds::new(
            t0,
            t0,
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap();
        assert_eq!(
            render_result_wording(
                RegistrationRule::Strict,
                Interval::new(t1, t2).unwrap(),
                rec
            ),
            RuleWording::Foresight
        );
        assert_eq!(
            render_result_wording(
                RegistrationRule::Availability,
                Interval::new(t0, t2).unwrap(),
                rec
            ),
            RuleWording::Nowcast
        );
        assert_eq!(
            render_result_wording(
                RegistrationRule::Availability,
                Interval::new(t1, t2).unwrap(),
                rec
            ),
            RuleWording::Projection
        );
    }

    #[test]
    fn zero_informative_not_run_and_insufficient_pending() {
        assert_eq!(exclusion(true, EValue(1.0), 1, 0), Exclusion::NotRun);
        assert_eq!(exclusion(true, EValue(1.9), 1, 1), Exclusion::Pending);
    }

    #[test]
    fn skill_sentence_exact() {
        let c = sample_crossing(RaceEstimand::WeightedSlotNormalized, 0.495495, true);
        let s = render_skill(&c, RaceEstimand::WeightedSlotNormalized).unwrap();
        assert_eq!(
            s.as_str(),
            "for proc-v1 in tx-ttpt versus bl-persist, e-value 125.0000 rejects registered null FMT-NULL-1:H0 for estimand WeightedSlotNormalized over 24 updates (144 resolutions); observed WeightedSlotNormalized difference +0.495495"
        );
    }

    #[test]
    fn raw_skill_on_normalized_study_226() {
        // §10.9 opposite-sign KAT: raw = -4.005, normalized = +0.495495.
        let c = sample_crossing(RaceEstimand::WeightedSlotNormalized, 0.495495, true);
        let err = render_skill(&c, RaceEstimand::WeightedRawScore).unwrap_err();
        assert_eq!(err.code(), REF_226);
        assert_eq!(err.exit().0, 3);
        // Normalized skill renders when the crossing supports it.
        assert!(render_skill(&c, RaceEstimand::WeightedSlotNormalized).is_ok());
    }

    #[test]
    fn unsupported_skill_226() {
        let c = sample_crossing(RaceEstimand::WeightedSlotNormalized, 0.495495, false);
        let err = render_skill(&c, RaceEstimand::WeightedSlotNormalized).unwrap_err();
        assert_eq!(err.code(), REF_226);
        assert_eq!(err.exit().0, 3);
    }
}
