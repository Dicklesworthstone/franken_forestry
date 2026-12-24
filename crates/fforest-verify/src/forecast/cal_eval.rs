//! §10.9 K4 calibration gate tally, exact binomial operating curves, Clopper–Pearson bounds,
//! monitor suite replay, and `KILL-CAL-1` per-lane control-replay counting (`BD-293`, `BD-294`,
//! `BD-295`; `B3D-WP-08-55`, `B3D-WP-08-82`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-08-85`,
//! `B3D-WP-08-86`, `B3D-WP-07b-102`).
//!
//! Pure K4 kernel: `fforest-core`, `crate::monitors`, `crate::forecast`, and `std` only.
//! Uses only L-02 deterministic transcendentals (`fforest_core::lift::det`), zero platform
//! `lgamma`/`sqrt`/`ln`/`exp`, zero I/O, zero clocks, and zero `fforest-ledger` imports.

use crate::forecast::cal::{
    CalCampaignKind, CalCampaignResult, CalChallenge, CalRunPlan, CalTarget,
    V1_HIDDEN_RANGE, V1_NULL_BLOCKS, V1_NULL_WORLDS, V1_ONSET, V1_SLOTS,
    V1_WORLDS_PER_CHALLENGE, calibration_suite_contracts,
};
#[cfg(test)]
use crate::forecast::honesty::{CumulativeLoss, DiscoveryWeight, LearningRate, discovery_weight, weights};
use crate::monitors::forestry::{BlockPair, ProofAdmission};
use crate::monitors::{DiagnosticCusum, MonitorKind, PitValue};
use fforest_core::assurance::Verdict;
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{Digest32, FamilyDigest, LandbaseId, LaneId, WorldId};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::units::Ratio;
use std::collections::{BTreeMap, BTreeSet};

/// Bin label for worlds with no post-onset alarm through period 24 (`B3D-WP-08-84`).
pub const LATENCY_NONE_BIN: &str = "none through 24";

/// `KILL-CAL-1` firing threshold: `alarmed > 83` of 2,000 null worlds triggers (`§10.9`, `§37`).
pub const KILL_CAL1_ALARM_THRESHOLD: u32 = 83;

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

// ----------------------------------------------------------------------------- Exact binomial & CP

fn log_factorials(n: u32) -> Vec<f64> {
    let mut out = Vec::with_capacity(n as usize + 1);
    out.push(0.0);
    let mut acc = 0.0_f64;
    for k in 1..=n {
        acc += det::ln(f64::from(k));
        out.push(acc);
    }
    out
}

/// Exact Binomial(`n`, `p`) probability mass summed over `k in lo..=hi` using L-02 `det`
/// log-factorials (never a normal approximation; App. D.6).
pub(crate) fn binom_pmf_sum(n: u32, p: f64, lo: u32, hi: u32) -> f64 {
    if lo > hi || lo > n || !p.is_finite() || !(0.0..=1.0).contains(&p) {
        return 0.0;
    }
    let hi = hi.min(n);
    if p == 0.0 {
        return if lo == 0 { 1.0 } else { 0.0 };
    }
    if p == 1.0 {
        return if hi == n { 1.0 } else { 0.0 };
    }
    let lf = log_factorials(n);
    let log_n = lf[n as usize];
    let lp = det::ln(p);
    let lq = det::ln(1.0 - p);
    let mut sum = 0.0_f64;
    for k in lo..=hi {
        let ku = k as usize;
        let rem = (n - k) as usize;
        let term = det::exp(log_n - lf[ku] - lf[rem] + f64::from(k) * lp + f64::from(n - k) * lq);
        sum += term;
    }
    sum
}

/// Exact integer pass band `[ceil(0.75 * R), floor(0.85 * R)]` for `GATE-CAL-01` (`r4_p2_checks.py`).
pub const fn cal01_band(r: u32) -> (u32, u32) {
    ((3 * r).div_ceil(4), (17 * r) / 20)
}

/// Exact integer foil pass ceiling `floor((7 * R - 1) / 10)` (`S' / R < 0.70`, `r4_p2_checks.py`).
pub const fn cal01_foil_max(r: u32) -> u32 {
    (7 * r).saturating_sub(1) / 10
}

/// Operating-curve point for `GATE-CAL-01` at world count `r` and foil coverage `foil_p` (`BD-293`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cal01OperatingPoint {
    pub r: u32,
    pub foil_p: f64,
    pub stack_nominal: f64,
    pub stack_under: f64,
    pub foil_pass: f64,
    pub whole_independent: f64,
    pub union_bound: f64,
}

/// Compute exact `GATE-CAL-01` operating-curve probabilities at `(r, foil_p)` (`r4_p2_checks.py`).
pub(crate) fn cal01_operating_point(r: u32, foil_p: f64) -> Cal01OperatingPoint {
    let (lo, hi) = cal01_band(r);
    let fmax = cal01_foil_max(r);
    let stack_nominal = binom_pmf_sum(r, 0.8, lo, hi);
    let stack_under = binom_pmf_sum(r, 0.7, lo, hi);
    let foil_pass = binom_pmf_sum(r, foil_p, 0, fmax);
    let leg = stack_nominal * foil_pass;
    let whole_independent = leg * leg * leg;
    let union_bound = 1.0 - 3.0 * (2.0 - stack_nominal - foil_pass);
    Cal01OperatingPoint {
        r,
        foil_p,
        stack_nominal,
        stack_under,
        foil_pass,
        whole_independent,
        union_bound,
    }
}

/// Enumerate the integer-cutoff sawtooth across `r in 1..=500` at foil `0.65`, returning
/// `(stack_first, stack_floor, whole_first, whole_floor)` (`(352, 368, 466, 488)` in P2 repro).
pub fn cal01_r_sweep_firsts() -> (u32, u32, u32, u32) {
    let mut stack_first = None;
    let mut stack_last_fail = 0u32;
    let mut whole_first = None;
    let mut whole_last_fail = 0u32;
    for r in 1..=500 {
        let pt = cal01_operating_point(r, 0.65);
        let stack_cube = pt.stack_nominal * pt.stack_nominal * pt.stack_nominal;
        if stack_cube >= 0.95 && pt.stack_under <= 0.05 {
            if stack_first.is_none() {
                stack_first = Some(r);
            }
        } else {
            stack_last_fail = r;
        }
        if pt.whole_independent >= 0.95 {
            if whole_first.is_none() {
                whole_first = Some(r);
            }
        } else {
            whole_last_fail = r;
        }
    }
    (
        stack_first.unwrap_or(501),
        stack_last_fail + 1,
        whole_first.unwrap_or(501),
        whole_last_fail + 1,
    )
}

/// One-sided `(1 - alpha)` Clopper–Pearson upper bound solving `P(Binom(n, p_U) <= hits) = alpha`
/// via exact binomial bisection (`App. D.6`, `r4_p2_checks.py`).
pub(crate) fn clopper_pearson_upper(n: u32, hits: u32, alpha: f64) -> f64 {
    if hits >= n {
        return 1.0;
    }
    let lf = log_factorials(n);
    let log_n = lf[n as usize];
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    for _ in 0..56 {
        let mid = 0.5 * (lo + hi);
        let lp = det::ln(mid);
        let lq = det::ln(1.0 - mid);
        let mut cdf = 0.0_f64;
        for k in 0..=hits {
            let ku = k as usize;
            let rem = (n - k) as usize;
            cdf += det::exp(log_n - lf[ku] - lf[rem] + f64::from(k) * lp + f64::from(n - k) * lq);
        }
        if cdf > alpha {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// §36.2 re-run alpha for `GATE-CAL-02` (`alpha_1 = 1/20`, `alpha_j = alpha_1 / ((j - 1) * j)`).
pub fn cal02_rerun_alpha(run: u32) -> Result<Ratio, Refusal> {
    if run == 0 {
        return Err(ref218("forecast.cal02.run_zero"));
    }
    if run == 1 {
        return Ok(Ratio::new(1, 20).expect("1/20"));
    }
    let denom = i64::from(run - 1)
        .checked_mul(i64::from(run))
        .and_then(|d| d.checked_mul(20))
        .ok_or_else(|| ref218("forecast.cal02.run_overflow"))?;
    Ratio::new(1, denom).map_err(|_| ref218("forecast.cal02.alpha"))
}

/// Largest integer `k` such that `P(Binom(n, 0.05) <= k) <= alpha(run)` (`k(1)=83, k(2)=80, k(3)=76`).
pub fn cal02_rerun_cutoff(n: u32, run: u32) -> Result<u32, Refusal> {
    let alpha_ratio = cal02_rerun_alpha(run)?;
    let alpha = alpha_ratio.as_f64();
    let lf = log_factorials(n);
    let log_n = lf[n as usize];
    let lp = det::ln(0.05);
    let lq = det::ln(0.95);
    let mut cdf = 0.0_f64;
    let mut best = 0u32;
    for k in 0..=n {
        let ku = k as usize;
        let rem = (n - k) as usize;
        cdf += det::exp(log_n - lf[ku] - lf[rem] + f64::from(k) * lp + f64::from(n - k) * lq);
        if cdf <= alpha {
            best = k;
        } else {
            break;
        }
    }
    Ok(best)
}

/// Exact `GATE-CAL-02` pass probability `P(Binom(n, p) <= cutoff)` (`BD-294`).
#[cfg(test)]
pub(crate) fn cal02_pass_prob(n: u32, p: f64, cutoff: u32) -> f64 {
    binom_pmf_sum(n, p, 0, cutoff)
}

// ----------------------------------------------------------------------------- Calibration Suite Replay

/// Inputs for one frozen block replayed through the `B3D-WP-08-84` three-monitor calibration suite.
#[derive(Clone, Debug, PartialEq)]
pub struct SuiteBlockInput {
    /// Per-slot coverage indicators (`None` = missing/void/redacted; contributes 0 to both arms).
    pub covered: Vec<Option<bool>>,
    /// Per-slot randomized PIT values in `[0, 1]` (`None` = missing/void/redacted).
    pub pits: Vec<Option<f64>>,
}

/// Deterministic replay output of the `B3D-WP-08-84` calibration suite over one world's blocks.
///
/// Block numbers are 1-based (`1..=blocks.len()`), matching `CalWorldRow.first_alarm` and
/// `BD-293` latency (`u - 12` for `u >= 13`).
#[derive(Clone, Debug, PartialEq)]
pub struct SuiteReplay {
    pub coverage_first_alarm: Option<u32>,
    pub seqpit_first_alarm: Option<u32>,
    pub cusum_first_alarm: Option<u32>,
    pub coverage_final_e: f64,
    pub seqpit_final_max_e: f64,
    pub cusum_max_stat: f64,
    pub any_alarmed: bool,
    pub first_any_alarm: Option<u32>,
    pub first_alarming_monitor: Option<MonitorKind>,
}

impl SuiteReplay {
    /// Return canonical three-entry `first_alarm` vector matching `CalWorldRow.first_alarm`.
    pub fn first_alarm_pairs(&self) -> Vec<(MonitorKind, Option<u32>)> {
        vec![
            (MonitorKind::Coverage, self.coverage_first_alarm),
            (MonitorKind::SequentialPit, self.seqpit_first_alarm),
            (MonitorKind::Cusum, self.cusum_first_alarm),
        ]
    }
}

/// Replay one world's blocks through the exact `B3D-WP-08-84` calibration suite:
/// - `Coverage { level: 4/5, alpha: 1/100 }` alarming at `e >= 100`,
/// - `SequentialPit { loc: 1/2, disp: 1/3, alpha: 1/100 }` alarming at `2/alpha = 200`,
/// - two-sided `DiagnosticCusum { k: 0.5, h: 6.25 }` on `z_b = sqrt(12 * m_b) * (u_bar_b - 0.5)`.
///
/// Missing/void/redacted slots remain in the `BlockPair` denominator and contribute `0` to both
/// complemented arms; `DiagnosticCusum` uses only resolved slots `m_b` (skipping blocks with
/// `m_b == 0`).
pub fn replay_suite_blocks(blocks: &[SuiteBlockInput]) -> Result<SuiteReplay, Refusal> {
    let [cov_c, pit_c, _] = calibration_suite_contracts(
        LandbaseId(Digest32([0; 32])),
        FamilyDigest(Digest32([0; 32])),
        Digest32([0; 32]),
    );
    let mut cov = BlockPair::new(
        Ratio::new(4, 5).expect("4/5"),
        cov_c,
        ProofAdmission::DiagnosticOnly,
    )
    .map_err(|_| ref218("forecast.cal.suite.cov_init"))?;
    let mut pit_loc = BlockPair::new_for_kind(
        MonitorKind::SequentialPit,
        Ratio::new(1, 2).expect("1/2"),
        pit_c.clone(),
        ProofAdmission::DiagnosticOnly,
        2.0,
    )
    .map_err(|_| ref218("forecast.cal.suite.pit_loc_init"))?;
    let mut pit_disp = BlockPair::new_for_kind(
        MonitorKind::SequentialPit,
        Ratio::new(1, 3).expect("1/3"),
        pit_c,
        ProofAdmission::DiagnosticOnly,
        2.0,
    )
    .map_err(|_| ref218("forecast.cal.suite.pit_disp_init"))?;
    let mut cusum = DiagnosticCusum::default_calibration();

    for (idx, blk) in blocks.iter().enumerate() {
        let ord = u32::try_from(idx).map_err(|_| ref218("forecast.cal.suite.ord_overflow"))?;
        if blk.covered.is_empty() || blk.covered.len() != blk.pits.len() {
            return Err(ref218("forecast.cal.suite.block_shape"));
        }
        let w = blk.covered.len() as f64;
        let mut cov_up = 0.0_f64;
        let mut cov_down = 0.0_f64;
        for &c in &blk.covered {
            if let Some(hit) = c {
                if hit {
                    cov_up += 1.0;
                } else {
                    cov_down += 1.0;
                }
            }
        }
        cov.advance_scalars(ord, cov_up / w, cov_down / w)
            .map_err(|_| ref218("forecast.cal.suite.cov_step"))?;

        let mut loc_up = 0.0_f64;
        let mut loc_down = 0.0_f64;
        let mut disp_up = 0.0_f64;
        let mut disp_down = 0.0_f64;
        let mut resolved_pits = Vec::with_capacity(blk.pits.len());
        for &p in &blk.pits {
            if let Some(u) = p {
                if !u.is_finite() || !(0.0..=1.0).contains(&u) {
                    return Err(ref218("forecast.cal.suite.pit_range"));
                }
                let diff = u - 0.5;
                let d = (4.0 * diff * diff).clamp(0.0, 1.0);
                loc_up += u;
                loc_down += 1.0 - u;
                disp_up += d;
                disp_down += 1.0 - d;
                resolved_pits.push(PitValue(u));
            }
        }
        pit_loc
            .advance_scalars(ord, loc_up / w, loc_down / w)
            .map_err(|_| ref218("forecast.cal.suite.pit_loc_step"))?;
        pit_disp
            .advance_scalars(ord, disp_up / w, disp_down / w)
            .map_err(|_| ref218("forecast.cal.suite.pit_disp_step"))?;
        cusum
            .advance(ord, &resolved_pits)
            .map_err(|_| ref218("forecast.cal.suite.cusum_step"))?;
    }

    let cov_alarm = cov.first_crossing().map(|o| o + 1);
    let seqpit_alarm = match (pit_loc.first_crossing(), pit_disp.first_crossing()) {
        (Some(a), Some(b)) => Some(a.min(b) + 1),
        (Some(a), None) | (None, Some(a)) => Some(a + 1),
        (None, None) => None,
    };
    let cusum_alarm = cusum.first_crossing().map(|o| o + 1);

    // Earliest alarming monitor in canonical tie-break order: Coverage, SequentialPit, Cusum.
    let candidates = [
        (MonitorKind::Coverage, cov_alarm),
        (MonitorKind::SequentialPit, seqpit_alarm),
        (MonitorKind::Cusum, cusum_alarm),
    ];
    let mut first_any: Option<u32> = None;
    let mut first_mon: Option<MonitorKind> = None;
    for (mk, ord_opt) in candidates {
        if let Some(o) = ord_opt
            && first_any.is_none_or(|best| o < best)
        {
            first_any = Some(o);
            first_mon = Some(mk);
        }
    }

    Ok(SuiteReplay {
        coverage_first_alarm: cov_alarm,
        seqpit_first_alarm: seqpit_alarm,
        cusum_first_alarm: cusum_alarm,
        coverage_final_e: det::exp(cov.log_e_value()),
        seqpit_final_max_e: det::exp(pit_loc.log_e_value().max(pit_disp.log_e_value())),
        cusum_max_stat: cusum.max_stat(),
        any_alarmed: first_any.is_some(),
        first_any_alarm: first_any,
        first_alarming_monitor: first_mon,
    })
}

fn verify_row_first_alarms(
    declared: &[(MonitorKind, Option<u32>)],
    recomputed: &SuiteReplay,
) -> Result<(), Refusal> {
    if declared.is_empty() {
        return Ok(());
    }
    let map: BTreeMap<MonitorKind, Option<u32>> = recomputed
        .first_alarm_pairs()
        .into_iter()
        .collect();
    for &(mk, decl) in declared {
        let Some(&want) = map.get(&mk) else {
            return Err(ref218("forecast.cal.first_alarm.unknown_monitor"));
        };
        if decl != want {
            return Err(ref218("forecast.cal.first_alarm.mismatch"));
        }
    }
    Ok(())
}

// ----------------------------------------------------------------------------- BD-293 GATE-CAL-01

/// Per-challenge recounted tally for `GATE-CAL-01` (`BD-293`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cal01ChallengeTally {
    pub challenge: CalChallenge,
    pub target: CalTarget,
    pub worlds: u32,
    pub s: u32,
    pub s_foil: u32,
    pub paired_gap: i64,
    pub stack_slot_coverage: [u32; 24],
    pub foil_slot_coverage: [u32; 24],
    pub missing_stack_by_slot: [u32; 24],
    pub missing_foil_by_slot: [u32; 24],
    pub latency_histogram: BTreeMap<String, u32>,
    pub leg_pass: bool,
}

/// Complete recounted `GATE-CAL-01` result (`BD-293`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cal01Result {
    pub plan_digest: Digest32,
    pub challenges: Vec<Cal01ChallengeTally>,
    pub any_missing: bool,
    pub incomplete: bool,
    pub unrun: bool,
    pub realized_worlds: u32,
    pub verdict: Verdict,
}

/// Closed-interval coverage check per App. D.7 (`l <= y <= u`).
pub(crate) fn interval_covers(lo: f64, hi: f64, y: f64) -> bool {
    lo.is_finite() && hi.is_finite() && y.is_finite() && lo <= hi && lo <= y && y <= hi
}

fn challenge_key(ch: CalChallenge) -> &'static str {
    match ch {
        CalChallenge::Mortality { .. } => "mortality",
        CalChallenge::HaulShock { .. } => "haul_shock",
        CalChallenge::MillClosure => "mill_closure",
    }
}

/// Recount `GATE-CAL-01` from a frozen `CalRunPlan` and optional `CalCampaignResult` (`BD-293`).
///
/// - `result == None` (unrun campaign) yields `Pending` with zero errors.
/// - Mismatched `plan`, wrong `kind`, duplicate `world`, surplus worlds (`> R`), out-of-range
///   `j` (outside `13..=24`), mismatched per-slot `covered` flag, mismatched `first_alarm`, or
///   mismatched `stated` totals all refuse `FFOREST-REF-218` (exit 8).
/// - Any missing forecast on either arm or fewer than `R = 500` worlds in any challenge yields
///   `Pending`.
/// - Otherwise `Pass` iff all three legs satisfy `s_lo <= S <= s_hi && S' <= foil_max`, else `Fail`.
pub fn cal01_tally(
    plan: &CalRunPlan,
    result: Option<&CalCampaignResult>,
) -> Result<Cal01Result, Refusal> {
    let plan_digest = plan.digest();
    let r = plan.worlds_per_challenge();
    let slots = plan.slots() as usize;
    if slots != V1_SLOTS as usize || r != V1_WORLDS_PER_CHALLENGE {
        return Err(ref218("forecast.cal01.non_v1_plan"));
    }

    let empty_challenges = || -> Vec<Cal01ChallengeTally> {
        plan.legs()
            .iter()
            .map(|&(ch, tgt)| Cal01ChallengeTally {
                challenge: ch,
                target: tgt,
                worlds: 0,
                s: 0,
                s_foil: 0,
                paired_gap: 0,
                stack_slot_coverage: [0; 24],
                foil_slot_coverage: [0; 24],
                missing_stack_by_slot: [0; 24],
                missing_foil_by_slot: [0; 24],
                latency_histogram: BTreeMap::new(),
                leg_pass: false,
            })
            .collect()
    };

    let Some(res) = result else {
        return Ok(Cal01Result {
            plan_digest,
            challenges: empty_challenges(),
            any_missing: false,
            incomplete: true,
            unrun: true,
            realized_worlds: 0,
            verdict: Verdict::Pending,
        });
    };

    if res.plan != plan_digest || res.kind != CalCampaignKind::Challenge {
        return Err(ref218("forecast.cal01.plan_or_kind_mismatch"));
    }

    let mut tallies = empty_challenges();
    let mut seen_worlds: BTreeSet<WorldId> = BTreeSet::new();
    let mut any_missing = false;

    for row in &res.rows {
        if !seen_worlds.insert(row.world) {
            return Err(ref218("forecast.cal01.duplicate_world"));
        }
        let ch = row
            .challenge
            .ok_or_else(|| ref218("forecast.cal01.missing_challenge"))?;
        let leg_idx = plan
            .legs()
            .iter()
            .position(|(c, _)| *c == ch)
            .ok_or_else(|| ref218("forecast.cal01.unknown_challenge"))?;
        let j = row.j.ok_or_else(|| ref218("forecast.cal01.missing_j"))?;
        if j < V1_HIDDEN_RANGE.0 || j > V1_HIDDEN_RANGE.1 {
            return Err(ref218("forecast.cal01.j_out_of_range"));
        }
        let tally = &mut tallies[leg_idx];
        tally.worlds = tally
            .worlds
            .checked_add(1)
            .ok_or_else(|| ref218("forecast.cal01.world_overflow"))?;
        if tally.worlds > r {
            return Err(ref218("forecast.cal01.surplus_world"));
        }

        // Determine missingness per arm/slot:
        // missing.len() == 24 -> shared per slot; missing.len() == 48 -> [0..24] stack, [24..48] foil.
        let (stack_missing, foil_missing): ([bool; 24], [bool; 24]) = match row.missing.len() {
            0 => ([false; 24], [false; 24]),
            24 => {
                let mut m = [false; 24];
                m.copy_from_slice(&row.missing);
                (m, m)
            }
            48 => {
                let mut ms = [false; 24];
                let mut mf = [false; 24];
                ms.copy_from_slice(&row.missing[0..24]);
                mf.copy_from_slice(&row.missing[24..48]);
                (ms, mf)
            }
            _ => return Err(ref218("forecast.cal01.missing_len")),
        };

        let mut stack_blocks = Vec::with_capacity(24);
        for t in 0..24 {
            let s_miss = stack_missing[t] || t >= row.stack.len() || t >= row.realized.len();
            let f_miss = foil_missing[t] || t >= row.foil.len() || t >= row.realized.len();
            if s_miss {
                tally.missing_stack_by_slot[t] += 1;
                any_missing = true;
            } else {
                let (lo, hi, cov_flag) = row.stack[t];
                let y = row.realized[t];
                let cov = interval_covers(lo, hi, y);
                if cov != cov_flag {
                    return Err(ref218("forecast.cal01.stack_covered_flag_mismatch"));
                }
                if cov {
                    tally.stack_slot_coverage[t] += 1;
                }
            }
            if f_miss {
                tally.missing_foil_by_slot[t] += 1;
                any_missing = true;
            } else {
                let (lo, hi, cov_flag) = row.foil[t];
                let y = row.realized[t];
                let cov = interval_covers(lo, hi, y);
                if cov != cov_flag {
                    return Err(ref218("forecast.cal01.foil_covered_flag_mismatch"));
                }
                if cov {
                    tally.foil_slot_coverage[t] += 1;
                }
            }

            let pit_opt = if s_miss || t >= row.pit.len() {
                None
            } else {
                Some(row.pit[t])
            };
            let cov_opt = if s_miss {
                None
            } else {
                let (lo, hi, _) = row.stack[t];
                Some(interval_covers(lo, hi, row.realized[t]))
            };
            stack_blocks.push(SuiteBlockInput {
                covered: vec![cov_opt],
                pits: vec![pit_opt],
            });
        }

        // Hidden slot J coverage counts (1-based J -> index J - 1).
        let j_idx = (j - 1) as usize;
        if !stack_missing[j_idx] && j_idx < row.stack.len() && j_idx < row.realized.len() {
            let (lo, hi, _) = row.stack[j_idx];
            if interval_covers(lo, hi, row.realized[j_idx]) {
                tally.s += 1;
            }
        }
        if !foil_missing[j_idx] && j_idx < row.foil.len() && j_idx < row.realized.len() {
            let (lo, hi, _) = row.foil[j_idx];
            if interval_covers(lo, hi, row.realized[j_idx]) {
                tally.s_foil += 1;
            }
        }

        // Recompute calibration suite monitor paths & verify declared first_alarm if present.
        let replay = replay_suite_blocks(&stack_blocks)?;
        verify_row_first_alarms(&row.first_alarm, &replay)?;

        // Natural alarm latency: u - 12 where u is the first unit >= 13 at which any suite
        // monitor alarms; pre-onset alarms (u <= 12) are not post-onset latencies (B3D-WP-08-84).
        let post_onset_u = [
            replay.coverage_first_alarm,
            replay.seqpit_first_alarm,
            replay.cusum_first_alarm,
        ]
        .into_iter()
        .flatten()
        .filter(|&u| u >= V1_ONSET)
        .min();
        let bin = match post_onset_u {
            Some(u) => (u - (V1_ONSET - 1)).to_string(),
            None => LATENCY_NONE_BIN.to_owned(),
        };
        *tally.latency_histogram.entry(bin).or_insert(0) += 1;
    }

    let thr = plan.thresholds();
    let mut incomplete = false;
    let mut total_s: u64 = 0;
    let mut total_s_foil: u64 = 0;
    let mut total_worlds: u32 = 0;
    for tally in &mut tallies {
        tally.paired_gap = i64::from(tally.s) - i64::from(tally.s_foil);
        tally.leg_pass = tally.worlds == r
            && tally.s >= thr.s_lo
            && tally.s <= thr.s_hi
            && tally.s_foil <= thr.foil_max;
        if tally.worlds < r {
            incomplete = true;
        }
        total_s += u64::from(tally.s);
        total_s_foil += u64::from(tally.s_foil);
        total_worlds += tally.worlds;
    }

    // Verify stated totals if present (B3D-WP-08-83: refuse 218 on any disagreement).
    for (k, v) in &res.stated {
        let want = match k.as_str() {
            "worlds" => Some(u64::from(total_worlds)),
            "stack_covered" => Some(total_s),
            "foil_covered" => Some(total_s_foil),
            other => {
                let mut matched = None;
                for tally in &tallies {
                    let prefix = challenge_key(tally.challenge);
                    if other == format!("{prefix}_s") {
                        matched = Some(u64::from(tally.s));
                    } else if other == format!("{prefix}_foil") {
                        matched = Some(u64::from(tally.s_foil));
                    }
                }
                matched
            }
        };
        if let Some(expected) = want
            && *v != expected
        {
            return Err(ref218("forecast.cal01.stated_total_mismatch"));
        }
    }

    let verdict = if any_missing || incomplete {
        Verdict::Pending
    } else if tallies.iter().all(|t| t.leg_pass) {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    Ok(Cal01Result {
        plan_digest,
        challenges: tallies,
        any_missing,
        incomplete,
        unrun: false,
        realized_worlds: total_worlds,
        verdict,
    })
}

/// Pure verdict accessor for `GATE-CAL-01` (`BD-293`).
pub const fn cal01_verdict(res: &Cal01Result) -> Verdict {
    res.verdict
}

/// Recompute gym weights `w_j \propto w_j^0 * exp(-eta * sum_b S_{j,b})` from committed
/// `FMT-SETTLE-2` cumulative losses (`B3D-WP-08-55`, never reading stored gym weights) and
/// return `(weights, discovery_weights)` where `hindcast_weight` scales ONLY discovery weights.
#[cfg(test)]
pub(crate) fn recompute_gym_weights(
    prior_weights: &[Ratio],
    cum_losses: &[f64],
    eta: f64,
    hindcast_weight: Ratio,
) -> Result<(Vec<f64>, Vec<f64>), Refusal> {
    let losses: Vec<CumulativeLoss> = cum_losses.iter().copied().map(CumulativeLoss).collect();
    let w = weights(prior_weights, &losses, LearningRate(eta))?;
    let mut disc = Vec::with_capacity(w.len());
    for &wi in &w {
        disc.push(discovery_weight(DiscoveryWeight(wi), hindcast_weight)?);
    }
    Ok((w, disc))
}

// ----------------------------------------------------------------------------- BD-294 GATE-CAL-02

/// Complete recounted `GATE-CAL-02` result (`BD-294`).
#[derive(Clone, Debug, PartialEq)]
pub struct Cal02Result {
    pub plan_digest: Digest32,
    pub run: u32,
    pub cutoff: u32,
    pub worlds: u32,
    pub alarmed_worlds: u32,
    pub alarmed_by_first_monitor: BTreeMap<MonitorKind, u32>,
    pub first_alarm_by_block: [u32; 24],
    pub sharpness_loss: f64,
    pub per_target_sharpness: Vec<f64>,
    pub cp_upper_95: f64,
    pub any_missing: bool,
    pub incomplete: bool,
    pub unrun: bool,
    pub verdict: Verdict,
}

/// Pure `GATE-CAL-02` verdict rule (`BD-294`):
/// - `Pending` if `worlds < 2000`,
/// - `Pass` iff `alarmed <= k(run)` (`k(1)=83`, `k(2)=80`, `k(3)=76`) AND strict `sharpness < 0.10`,
/// - `Fail` otherwise.
pub(crate) fn cal02_verdict(alarmed: u32, worlds: u32, sharpness: f64, run: u32) -> Verdict {
    if worlds < V1_NULL_WORLDS || !sharpness.is_finite() {
        return Verdict::Pending;
    }
    let Ok(cutoff) = cal02_rerun_cutoff(V1_NULL_WORLDS, run) else {
        return Verdict::Pending;
    };
    if alarmed <= cutoff && sharpness < 0.10 {
        Verdict::Pass
    } else {
        Verdict::Fail
    }
}

/// Recount `GATE-CAL-02` from a frozen `CalRunPlan`, optional null `CalCampaignResult`, and
/// 1-based `run` number (`BD-294`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-07b-102`).
///
/// - Any Null row with non-empty `foil` refuses `FFOREST-REF-218` (exit 8) on load.
/// - Mismatched `plan`, wrong `kind`, duplicate `world`, surplus worlds (`> 2000`), mismatched
///   recomputed `first_alarm`, or mismatched `stated` totals all refuse `218`.
/// - Sharpness `L` is the fixed-order mean of per-interval ratios `(hi - lo) / true_width`
///   minus `1.0` (never ratio of means; `B3D-WP-08-84`).
pub fn cal02_tally(
    plan: &CalRunPlan,
    result: Option<&CalCampaignResult>,
    run: u32,
) -> Result<Cal02Result, Refusal> {
    let plan_digest = plan.digest();
    let cutoff = cal02_rerun_cutoff(plan.null_worlds(), run)?;
    let n_blocks = plan.null_blocks() as usize;
    if plan.null_worlds() != V1_NULL_WORLDS || n_blocks != V1_NULL_BLOCKS as usize {
        return Err(ref218("forecast.cal02.non_v1_plan"));
    }

    let Some(res) = result else {
        return Ok(Cal02Result {
            plan_digest,
            run,
            cutoff,
            worlds: 0,
            alarmed_worlds: 0,
            alarmed_by_first_monitor: BTreeMap::new(),
            first_alarm_by_block: [0; 24],
            sharpness_loss: 0.0,
            per_target_sharpness: vec![],
            cp_upper_95: 0.0,
            any_missing: false,
            incomplete: true,
            unrun: true,
            verdict: Verdict::Pending,
        });
    };

    if res.plan != plan_digest || res.kind != CalCampaignKind::Null {
        return Err(ref218("forecast.cal02.plan_or_kind_mismatch"));
    }
    if res.rows.len() > V1_NULL_WORLDS as usize {
        return Err(ref218("forecast.cal02.surplus_world"));
    }

    let mut seen: BTreeSet<WorldId> = BTreeSet::new();
    let mut alarmed_worlds = 0u32;
    let mut alarmed_by_first_monitor: BTreeMap<MonitorKind, u32> = BTreeMap::new();
    let mut first_alarm_by_block = [0u32; 24];
    let mut ratio_sum = 0.0_f64;
    let mut ratio_count = 0u64;
    let mut per_target_sums: Vec<f64> = Vec::new();
    let mut per_target_counts: Vec<u64> = Vec::new();
    let mut any_missing = false;

    for row in &res.rows {
        if !seen.insert(row.world) {
            return Err(ref218("forecast.cal02.duplicate_world"));
        }
        // B3D-WP-07b-102: Null rows carry no foil; non-empty foil refuses 218 on load.
        if !row.foil.is_empty() {
            return Err(ref218("forecast.cal02.null_row_foil_nonempty"));
        }
        if row.stack.is_empty() || row.stack.len() % n_blocks != 0 {
            any_missing = true;
            continue;
        }
        let m_b = row.stack.len() / n_blocks;
        if row.realized.len() != row.stack.len()
            || row.pit.len() != row.stack.len()
            || row.true_width.len() != row.stack.len()
        {
            any_missing = true;
            continue;
        }
        if per_target_sums.len() < m_b {
            per_target_sums.resize(m_b, 0.0);
            per_target_counts.resize(m_b, 0);
        }

        let mut blocks = Vec::with_capacity(n_blocks);
        for b in 0..n_blocks {
            let mut covered = Vec::with_capacity(m_b);
            let mut pits = Vec::with_capacity(m_b);
            for t in 0..m_b {
                let idx = b * m_b + t;
                let miss = row.missing.get(idx).copied().unwrap_or(false);
                if miss {
                    any_missing = true;
                    covered.push(None);
                    pits.push(None);
                } else {
                    let (lo, hi, cov_flag) = row.stack[idx];
                    let y = row.realized[idx];
                    let tw = row.true_width[idx];
                    if !tw.is_finite() || tw <= 0.0 || !lo.is_finite() || !hi.is_finite() || hi < lo {
                        return Err(ref218("forecast.cal02.invalid_interval_or_width"));
                    }
                    let cov = interval_covers(lo, hi, y);
                    if cov != cov_flag {
                        return Err(ref218("forecast.cal02.covered_flag_mismatch"));
                    }
                    let width_ratio = (hi - lo) / tw;
                    ratio_sum += width_ratio;
                    ratio_count += 1;
                    per_target_sums[t] += width_ratio;
                    per_target_counts[t] += 1;
                    covered.push(Some(cov));
                    pits.push(Some(row.pit[idx]));
                }
            }
            blocks.push(SuiteBlockInput { covered, pits });
        }

        let replay = replay_suite_blocks(&blocks)?;
        verify_row_first_alarms(&row.first_alarm, &replay)?;

        if replay.any_alarmed {
            alarmed_worlds += 1;
            if let Some(mk) = replay.first_alarming_monitor {
                *alarmed_by_first_monitor.entry(mk).or_insert(0) += 1;
            }
            if let Some(blk1) = replay.first_any_alarm
                && (1..=24).contains(&blk1)
            {
                first_alarm_by_block[(blk1 - 1) as usize] += 1;
            }
        }
    }

    let worlds = res.rows.len() as u32;
    let incomplete = worlds < V1_NULL_WORLDS;
    let sharpness_loss = if ratio_count > 0 {
        (ratio_sum / (ratio_count as f64)) - 1.0
    } else {
        0.0
    };
    let per_target_sharpness: Vec<f64> = per_target_sums
        .iter()
        .zip(per_target_counts.iter())
        .map(|(&s, &c)| if c > 0 { (s / (c as f64)) - 1.0 } else { 0.0 })
        .collect();
    let cp_upper_95 = if worlds > 0 {
        clopper_pearson_upper(worlds, alarmed_worlds, 0.05)
    } else {
        0.0
    };

    // Verify stated totals if present (B3D-WP-08-83).
    for (k, v) in &res.stated {
        let want = match k.as_str() {
            "alarmed" | "alarmed_worlds" => Some(u64::from(alarmed_worlds)),
            "worlds" => Some(u64::from(worlds)),
            _ => None,
        };
        if let Some(expected) = want
            && *v != expected
        {
            return Err(ref218("forecast.cal02.stated_total_mismatch"));
        }
    }

    let verdict = if any_missing || incomplete {
        Verdict::Pending
    } else {
        cal02_verdict(alarmed_worlds, worlds, sharpness_loss, run)
    };

    Ok(Cal02Result {
        plan_digest,
        run,
        cutoff,
        worlds,
        alarmed_worlds,
        alarmed_by_first_monitor,
        first_alarm_by_block,
        sharpness_loss,
        per_target_sharpness,
        cp_upper_95,
        any_missing,
        incomplete,
        unrun: false,
        verdict,
    })
}

// ----------------------------------------------------------------------------- BD-295 KILL-CAL-1

/// Input descriptor for one real forecast lane replayed in the `KILL-CAL-1` drill (`BD-295`).
#[derive(Clone, Debug, PartialEq)]
pub struct KillCal1LaneInput {
    pub lane: LaneId,
    pub study_digest: Digest32,
    pub expected_object_digest: Option<Digest32>,
    pub has_frozen_calendar: bool,
    pub has_frozen_missingness: bool,
    /// Per-block frozen due-roster sizes (typically the first 24 frozen `UpdateUnit`s).
    pub per_block_roster_sizes: Vec<usize>,
    /// Lane-shaped kind-Null `CalCampaignResult` regenerated by BD-261 from the 2,000 null seeds.
    pub result: Option<CalCampaignResult>,
}

/// Deterministic per-lane `KILL-CAL-1` replay outcome (`BD-295`, `B3D-WP-08-86`, `B3D-WP-07b-102`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillCal1LaneOutcome {
    pub lane: LaneId,
    pub study_digest: Digest32,
    pub object_digest: Option<Digest32>,
    pub worlds_replayed: u32,
    pub alarmed_worlds: u32,
    pub fired: bool,
    pub outcome: EvidenceOutcome,
    pub fallback_cusum_only: bool,
    pub diagnostic_monitors: Vec<MonitorKind>,
    pub disposition_note: String,
}

/// Evaluate one lane's `KILL-CAL-1` control replay (`BD-295`):
/// - Missing frozen calendar or missingness -> `BlockedByData` (reported, never silently skipped).
/// - Regenerated-pair digest mismatch -> `InvalidMechanism`.
/// - Any Null row with non-empty `foil` -> refuses `FFOREST-REF-218` (exit 8) (`B3D-WP-07b-102`).
/// - Counts each alarmed world at most once; `fired = alarmed > 83` (`83` quiet, `84` fired).
/// - Fired lane -> `ConfirmedHarmful`, `fallback_cusum_only = true`, `Coverage` & `SequentialPit`
///   marked `Diagnostic` (opening no `InvestigationCase`) until §10 owner re-registration passes
///   a fresh drill.
/// - Quiet lane -> `ConfirmedUseful`.
pub fn kill_cal1_count(input: &KillCal1LaneInput) -> Result<KillCal1LaneOutcome, Refusal> {
    if !input.has_frozen_calendar || !input.has_frozen_missingness || input.per_block_roster_sizes.is_empty() {
        return Ok(KillCal1LaneOutcome {
            lane: input.lane.clone(),
            study_digest: input.study_digest,
            object_digest: input.expected_object_digest,
            worlds_replayed: 0,
            alarmed_worlds: 0,
            fired: false,
            outcome: EvidenceOutcome::BlockedByData,
            fallback_cusum_only: false,
            diagnostic_monitors: vec![],
            disposition_note:
                "unreplayable: lane lacks frozen calendar or registration-time missingness record"
                    .to_owned(),
        });
    }

    let Some(res) = &input.result else {
        return Ok(KillCal1LaneOutcome {
            lane: input.lane.clone(),
            study_digest: input.study_digest,
            object_digest: input.expected_object_digest,
            worlds_replayed: 0,
            alarmed_worlds: 0,
            fired: false,
            outcome: EvidenceOutcome::BlockedByData,
            fallback_cusum_only: false,
            diagnostic_monitors: vec![],
            disposition_note: "unreplayable: missing lane-shaped Null CalCampaignResult".to_owned(),
        });
    };

    if res.kind != CalCampaignKind::Null {
        return Err(ref218("forecast.kill_cal1.expected_null_kind"));
    }

    // B3D-WP-07b-102: refuse 218 immediately if any Null row carries a non-empty foil.
    for row in &res.rows {
        if !row.foil.is_empty() {
            return Err(ref218("forecast.kill_cal1.null_row_foil_nonempty"));
        }
    }

    let actual_digest = res.digest()?;
    if let Some(expected) = input.expected_object_digest
        && actual_digest != expected
    {
        return Ok(KillCal1LaneOutcome {
            lane: input.lane.clone(),
            study_digest: input.study_digest,
            object_digest: Some(actual_digest),
            worlds_replayed: 0,
            alarmed_worlds: 0,
            fired: false,
            outcome: EvidenceOutcome::InvalidMechanism,
            fallback_cusum_only: false,
            diagnostic_monitors: vec![],
            disposition_note: format!(
                "replay digest mismatch: expected {}, observed {}",
                expected.to_hex(),
                actual_digest.to_hex()
            ),
        });
    }

    let total_slots: usize = input.per_block_roster_sizes.iter().sum();
    let mut seen: BTreeSet<WorldId> = BTreeSet::new();
    let mut alarmed_worlds = 0u32;

    for row in &res.rows {
        if !seen.insert(row.world) {
            return Err(ref218("forecast.kill_cal1.duplicate_world"));
        }
        if row.stack.len() != total_slots
            || row.realized.len() != total_slots
            || row.pit.len() != total_slots
        {
            return Err(ref218("forecast.kill_cal1.slot_count_mismatch"));
        }
        let mut blocks = Vec::with_capacity(input.per_block_roster_sizes.len());
        let mut offset = 0usize;
        for &m_b in &input.per_block_roster_sizes {
            if m_b == 0 {
                return Err(ref218("forecast.kill_cal1.zero_roster_block"));
            }
            let mut covered = Vec::with_capacity(m_b);
            let mut pits = Vec::with_capacity(m_b);
            for local in 0..m_b {
                let idx = offset + local;
                let miss = row.missing.get(idx).copied().unwrap_or(false);
                if miss {
                    covered.push(None);
                    pits.push(None);
                } else {
                    let (lo, hi, cov_flag) = row.stack[idx];
                    let y = row.realized[idx];
                    let cov = interval_covers(lo, hi, y);
                    if cov != cov_flag {
                        return Err(ref218("forecast.kill_cal1.covered_flag_mismatch"));
                    }
                    covered.push(Some(cov));
                    pits.push(Some(row.pit[idx]));
                }
            }
            offset += m_b;
            blocks.push(SuiteBlockInput { covered, pits });
        }
        let replay = replay_suite_blocks(&blocks)?;
        if replay.any_alarmed {
            alarmed_worlds += 1;
        }
    }

    let fired = alarmed_worlds > KILL_CAL1_ALARM_THRESHOLD;
    if fired {
        Ok(KillCal1LaneOutcome {
            lane: input.lane.clone(),
            study_digest: input.study_digest,
            object_digest: Some(actual_digest),
            worlds_replayed: res.rows.len() as u32,
            alarmed_worlds,
            fired: true,
            outcome: EvidenceOutcome::ConfirmedHarmful,
            fallback_cusum_only: true,
            diagnostic_monitors: vec![MonitorKind::Coverage, MonitorKind::SequentialPit],
            disposition_note:
                "re-specify that lane's resolution support; Coverage and SequentialPit publish as Diagnostic (no InvestigationCase) and two-sided Cusum alone covers fast shifts until a new §10 owner registration passes a fresh drill"
                    .to_owned(),
        })
    } else {
        Ok(KillCal1LaneOutcome {
            lane: input.lane.clone(),
            study_digest: input.study_digest,
            object_digest: Some(actual_digest),
            worlds_replayed: res.rows.len() as u32,
            alarmed_worlds,
            fired: false,
            outcome: EvidenceOutcome::ConfirmedUseful,
            fallback_cusum_only: false,
            diagnostic_monitors: vec![],
            disposition_note:
                "quiet within replayed lane design (<= 83/2,000 alarmed); calibration suite unchanged"
                    .to_owned(),
        })
    }
}
