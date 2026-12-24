// Exact named K4 tests for BD-293 (GATE-CAL-01), BD-294 (GATE-CAL-02), and BD-295 (KILL-CAL-1).
// Included directly into `fforest_verify::forecast::cal::tests`.

use crate::forecast::cal_eval::{
    KILL_CAL1_ALARM_THRESHOLD, KillCal1LaneInput, LATENCY_NONE_BIN, SuiteBlockInput,
    cal01_operating_point, cal01_r_sweep_firsts, cal01_tally, cal01_verdict, cal02_pass_prob,
    cal02_rerun_cutoff, cal02_tally, cal02_verdict, clopper_pearson_upper, interval_covers,
    kill_cal1_count, recompute_gym_weights, replay_suite_blocks,
};
use crate::monitors::DiagnosticCusum;
use fforest_core::assurance::Verdict;
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::LaneId;
use fforest_core::lift::philox::philox4x32_10;

fn golden_plan() -> CalRunPlan {
    fixture_plan()
}

fn world_id_u32(idx: u32) -> WorldId {
    let mut b = [0u8; 32];
    b[0..4].copy_from_slice(&idx.to_le_bytes());
    b[4] = 0xCA;
    WorldId(Digest32(b))
}

fn make_cal01_row(
    idx: u32,
    challenge: CalChallenge,
    j: u32,
    stack_covers_at_j: bool,
    foil_covers_at_j: bool,
) -> CalWorldRow {
    let mut stack = Vec::with_capacity(24);
    let mut foil = Vec::with_capacity(24);
    let mut realized = Vec::with_capacity(24);
    let mut pit = Vec::with_capacity(24);
    let mut true_width = Vec::with_capacity(24);
    let missing = vec![false; 24];
    for t in 0..24u32 {
        let is_j = t + 1 == j;
        let sc = if is_j { stack_covers_at_j } else { true };
        let fc = if is_j { foil_covers_at_j } else { true };
        let y = 10.0;
        stack.push(if sc { (5.0, 15.0, true) } else { (11.0, 20.0, false) });
        foil.push(if fc { (5.0, 15.0, true) } else { (11.0, 20.0, false) });
        realized.push(y);
        pit.push(0.5);
        true_width.push(10.0);
    }
    CalWorldRow {
        world: world_id_u32(idx),
        challenge: Some(challenge),
        j: Some(j),
        stack,
        foil,
        realized,
        pit,
        true_width,
        missing,
        first_alarm: vec![],
    }
}

fn make_cal01_campaign(
    plan: &CalRunPlan,
    s_counts: [u32; 3],
    foil_counts: [u32; 3],
) -> CalCampaignResult {
    let challenges = [
        CalChallenge::Mortality {
            hazard: ratio(2, 1),
        },
        CalChallenge::HaulShock { cost: ratio(5, 4) },
        CalChallenge::MillClosure,
    ];
    let mut rows = Vec::with_capacity(1500);
    let mut wid = 0u32;
    for (ci, &ch) in challenges.iter().enumerate() {
        for i in 0..500u32 {
            let j = 13 + (i % 12);
            rows.push(make_cal01_row(wid, ch, j, i < s_counts[ci], i < foil_counts[ci]));
            wid += 1;
        }
    }
    CalCampaignResult {
        plan: plan.digest(),
        kind: CalCampaignKind::Challenge,
        transcript: Digest32([0x55; 32]),
        rows,
        stated: vec![
            ("mortality_s".into(), u64::from(s_counts[0])),
            ("mortality_foil".into(), u64::from(foil_counts[0])),
            ("haul_shock_s".into(), u64::from(s_counts[1])),
            ("haul_shock_foil".into(), u64::from(foil_counts[1])),
            ("mill_closure_s".into(), u64::from(s_counts[2])),
            ("mill_closure_foil".into(), u64::from(foil_counts[2])),
        ],
    }
}

fn make_null_world_row(idx: u32, alarm_cusum: bool, width_ratio: f64) -> CalWorldRow {
    let mut stack = Vec::with_capacity(48);
    let mut realized = Vec::with_capacity(48);
    let mut pit = Vec::with_capacity(48);
    let mut true_width = Vec::with_capacity(48);
    let missing = vec![false; 48];
    let half_w = 5.0 * width_ratio;
    for _ in 0..24 {
        for _ in 0..2 {
            stack.push((10.0 - half_w, 10.0 + half_w, true));
            realized.push(10.0);
            pit.push(if alarm_cusum { 0.99 } else { 0.5 });
            true_width.push(10.0);
        }
    }
    CalWorldRow {
        world: world_id_u32(idx),
        challenge: None,
        j: None,
        stack,
        foil: vec![],
        realized,
        pit,
        true_width,
        missing,
        first_alarm: vec![],
    }
}

fn make_cal02_campaign(
    plan: &CalRunPlan,
    worlds: u32,
    alarmed: u32,
    width_ratio: f64,
) -> CalCampaignResult {
    let mut rows = Vec::with_capacity(worlds as usize);
    for i in 0..worlds {
        rows.push(make_null_world_row(i, i < alarmed, width_ratio));
    }
    CalCampaignResult {
        plan: plan.digest(),
        kind: CalCampaignKind::Null,
        transcript: Digest32([0x66; 32]),
        rows,
        stated: vec![
            ("alarmed".into(), u64::from(alarmed)),
            ("worlds".into(), u64::from(worlds)),
        ],
    }
}

// ----------------------------------------------------------------------------- BD-293 K4 tests

#[test]
fn cal01_band_edges() {
    let plan = golden_plan();
    for (s, want) in [
        (374, Verdict::Fail),
        (375, Verdict::Pass),
        (425, Verdict::Pass),
        (426, Verdict::Fail),
    ] {
        let camp = make_cal01_campaign(&plan, [s, 400, 400], [300, 300, 300]);
        let res = cal01_tally(&plan, Some(&camp)).expect("tally");
        assert_eq!(cal01_verdict(&res), want, "s={s}");
    }
}

#[test]
fn cal01_foil_edge() {
    let plan = golden_plan();
    let pass_camp = make_cal01_campaign(&plan, [400, 400, 400], [349, 300, 300]);
    assert_eq!(
        cal01_verdict(&cal01_tally(&plan, Some(&pass_camp)).expect("tally")),
        Verdict::Pass
    );
    let fail_camp = make_cal01_campaign(&plan, [400, 400, 400], [350, 300, 300]);
    assert_eq!(
        cal01_verdict(&cal01_tally(&plan, Some(&fail_camp)).expect("tally")),
        Verdict::Fail
    );
}

#[test]
fn cal01_all_three_must_pass() {
    let plan = golden_plan();
    let one_fail = make_cal01_campaign(&plan, [400, 400, 374], [300, 300, 300]);
    assert_eq!(
        cal01_verdict(&cal01_tally(&plan, Some(&one_fail)).expect("tally")),
        Verdict::Fail
    );
    let all_pass = make_cal01_campaign(&plan, [400, 410, 395], [320, 330, 300]);
    assert_eq!(
        cal01_verdict(&cal01_tally(&plan, Some(&all_pass)).expect("tally")),
        Verdict::Pass
    );
}

#[test]
fn cal01_missing_forecast_pending() {
    let plan = golden_plan();
    // 1. One world misses one foil forecast at slot 17 -> Pending despite passing counts.
    let mut camp = make_cal01_campaign(&plan, [400, 400, 400], [300, 300, 300]);
    let mut miss48 = vec![false; 48];
    miss48[24 + 16] = true; // foil slot 17 (0-based 16)
    camp.rows[0].missing = miss48;
    let res = cal01_tally(&plan, Some(&camp)).expect("missing gives pending");
    assert!(res.any_missing);
    assert_eq!(cal01_verdict(&res), Verdict::Pending);

    // 2. A challenge with 499 worlds -> Pending.
    let mut short = make_cal01_campaign(&plan, [400, 400, 400], [300, 300, 300]);
    short.rows.pop();
    short.stated.clear();
    let res2 = cal01_tally(&plan, Some(&short)).expect("499 gives pending");
    assert!(res2.incomplete);
    assert_eq!(cal01_verdict(&res2), Verdict::Pending);
}

#[test]
fn cal01_hidden_slot_out_of_range() {
    let plan = golden_plan();
    for bad_j in [12u32, 25u32] {
        let mut camp = make_cal01_campaign(&plan, [400, 400, 400], [300, 300, 300]);
        camp.rows[0].j = Some(bad_j);
        let err = cal01_tally(&plan, Some(&camp)).expect_err("bad j refuses 218");
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }
}

#[test]
fn cal01_totals_must_match_rows() {
    let plan = golden_plan();
    // 1. Stated S differs from recounted rows -> 218.
    let mut camp = make_cal01_campaign(&plan, [400, 400, 400], [300, 300, 300]);
    camp.stated[0] = ("mortality_s".into(), 401);
    let e1 = cal01_tally(&plan, Some(&camp)).expect_err("stated mismatch 218");
    assert_eq!(e1.code(), REF_218);
    assert_eq!(e1.exit().0, 8);

    // 2. Declared first_alarm disagrees with recomputed monitor path -> 218.
    let mut camp2 = make_cal01_campaign(&plan, [400, 400, 400], [300, 300, 300]);
    camp2.rows[0].first_alarm = vec![(MonitorKind::Coverage, Some(15))];
    let e2 = cal01_tally(&plan, Some(&camp2)).expect_err("alarm mismatch 218");
    assert_eq!(e2.code(), REF_218);
    assert_eq!(e2.exit().0, 8);
}

#[test]
fn cal01_duplicate_or_surplus_world_218() {
    let plan = golden_plan();
    // Duplicate world id -> 218.
    let mut dup = make_cal01_campaign(&plan, [400, 400, 400], [300, 300, 300]);
    dup.rows[1].world = dup.rows[0].world;
    assert_eq!(cal01_tally(&plan, Some(&dup)).unwrap_err().code(), REF_218);

    // 501 worlds in one challenge -> 218.
    let mut surplus = make_cal01_campaign(&plan, [400, 400, 400], [300, 300, 300]);
    surplus.rows.push(make_cal01_row(
        9999,
        CalChallenge::Mortality {
            hazard: ratio(2, 1),
        },
        15,
        true,
        false,
    ));
    assert_eq!(
        cal01_tally(&plan, Some(&surplus)).unwrap_err().code(),
        REF_218
    );
}

#[test]
fn cal01_foil_leg_alone_fails() {
    let plan = golden_plan();
    let camp = make_cal01_campaign(&plan, [400, 400, 400], [300, 350, 300]);
    let res = cal01_tally(&plan, Some(&camp)).expect("tally");
    assert_eq!(cal01_verdict(&res), Verdict::Fail);
}

#[test]
fn cal01_unrun_campaign_pending() {
    let plan = golden_plan();
    let res = cal01_tally(&plan, None).expect("unrun pending");
    assert!(res.unrun);
    assert_eq!(cal01_verdict(&res), Verdict::Pending);
}

#[test]
fn cal01_gym_weights_from_receipts() {
    let prior = [ratio(1, 2), ratio(1, 2)];
    let losses = [0.0, 2.0];
    let (w, disc) =
        recompute_gym_weights(&prior, &losses, 1.0, ratio(1, 2)).expect("gym weights");
    // Unnormalized: [0.5 * 1, 0.5 * exp(-2)] -> w0 = 1 / (1 + exp(-2)) ~= 0.880797.
    assert!((w[0] - 0.8807970779778823).abs() < 1e-12);
    assert!((w[0] + w[1] - 1.0).abs() < 1e-12);
    // hindcast_weight = 1/2 scales ONLY discovery weights, never removing any member.
    assert!((disc[0] - 0.5 * w[0]).abs() < 1e-12);
    assert!((disc[1] - 0.5 * w[1]).abs() < 1e-12);
}

#[test]
fn cal01_row_values() {
    let plan = golden_plan();
    assert_eq!(plan.worlds_per_challenge(), 500);
    assert_eq!(plan.challenge_worlds(), 1500);
    assert_eq!(plan.thresholds().s_lo, 375);
    assert_eq!(plan.thresholds().s_hi, 425);
    assert_eq!(plan.thresholds().foil_max, 349);
    assert_eq!(GATE_CAL_M1_SCOPE, "sim:analog-sabinepine-01");
}

#[test]
fn cal01_coverage_closed_interval() {
    assert!(interval_covers(10.0, 20.0, 10.0));
    assert!(interval_covers(10.0, 20.0, 20.0));
    assert!(!interval_covers(10.0, 20.0, 10.0 - 1e-9));
    assert!(!interval_covers(10.0, 20.0, 20.0 + 1e-9));
}

#[test]
fn cal01_per_slot_coverage_and_gap() {
    let plan = golden_plan();
    let camp = make_cal01_campaign(&plan, [400, 410, 395], [320, 330, 300]);
    let res = cal01_tally(&plan, Some(&camp)).expect("tally");
    assert_eq!(res.challenges[0].paired_gap, 80);
    assert_eq!(res.challenges[1].paired_gap, 80);
    assert_eq!(res.challenges[2].paired_gap, 95);
    // Slots 1..=12 are always covered in all 500 worlds of this fixture.
    for ch in &res.challenges {
        for t in 0..12 {
            assert_eq!(ch.stack_slot_coverage[t], 500);
            assert_eq!(ch.foil_slot_coverage[t], 500);
        }
    }
}

#[test]
fn cal01_latency_histogram() {
    // Construct 4 worlds whose CUSUM alarms at units 13 (latency 1), 20 (latency 8),
    // unit 12 (pre-onset -> not a latency -> "none through 24"), and never ("none through 24").
    let mk_world = |wid: u32, spike_start_1based: Option<usize>| -> CalWorldRow {
        let mut row = make_cal01_row(
            wid,
            CalChallenge::Mortality {
                hazard: ratio(2, 1),
            },
            15,
            true,
            false,
        );
        if let Some(start) = spike_start_1based {
            // Each block with m_b=1 and u=1.0 gives z = sqrt(12)*0.5 ~= 1.732 -> z - 0.5 ~= 1.232;
            // 6 consecutive blocks cross h = 6.25 (6 * 1.232 = 7.39 >= 6.25) without triggering
            // the sequential PIT dispersion monitor after the pulse ends.
            let lo = start - 1;
            let hi = (lo + 6).min(24);
            row.pit[lo..hi].fill(1.0);
        }
        row
    };
    let plan = golden_plan();
    // 6 blocks starting at 8 -> crosses at block 13 (latency 1).
    let w_lat1 = mk_world(1, Some(8));
    // 6 blocks starting at 15 -> crosses at block 20 (latency 8).
    let w_lat8 = mk_world(2, Some(15));
    // 6 blocks starting at 7 -> crosses at block 12 (pre-onset, NOT a post-onset latency).
    let w_pre = mk_world(3, Some(7));
    // No shift -> none through 24.
    let w_none = mk_world(4, None);

    let camp = CalCampaignResult {
        plan: plan.digest(),
        kind: CalCampaignKind::Challenge,
        transcript: Digest32([0x55; 32]),
        rows: vec![w_lat1, w_lat8, w_pre, w_none],
        stated: vec![],
    };
    let res = cal01_tally(&plan, Some(&camp)).expect("tally");
    let hist = &res.challenges[0].latency_histogram;
    assert_eq!(hist.get("1").copied(), Some(1));
    assert_eq!(hist.get("8").copied(), Some(1));
    assert_eq!(hist.get(LATENCY_NONE_BIN).copied(), Some(2));
}

#[test]
fn cal01_operating_curve_reproduces_p2_repro() {
    let pt65 = cal01_operating_point(500, 0.65);
    assert_eq!(format!("{:.3}", pt65.stack_nominal), "0.996");
    assert_eq!(format!("{:.4}", pt65.stack_under), "0.0077");
    assert_eq!(format!("{:.3}", pt65.whole_independent), "0.957");
    assert_eq!(format!("{:.3}", pt65.union_bound), "0.956");

    assert_eq!(
        format!("{:.3}", cal01_operating_point(500, 0.62).whole_independent),
        "0.987"
    );
    assert_eq!(
        format!("{:.3}", cal01_operating_point(500, 0.66).whole_independent),
        "0.896"
    );
    assert_eq!(
        format!("{:.3}", cal01_operating_point(500, 0.70).whole_independent),
        "0.108"
    );
    assert_eq!(
        format!("{:.3}", cal01_operating_point(370, 0.65).whole_independent),
        "0.886"
    );

    let (stack_first, stack_floor, whole_first, whole_floor) = cal01_r_sweep_firsts();
    assert_eq!((stack_first, stack_floor), (352, 368));
    assert_eq!((whole_first, whole_floor), (466, 488));
}

// ----------------------------------------------------------------------------- BD-294 K4 tests

#[test]
fn cal02_count_edges() {
    assert_eq!(cal02_verdict(83, 2000, 0.05, 1), Verdict::Pass);
    assert_eq!(cal02_verdict(84, 2000, 0.05, 1), Verdict::Fail);
}

#[test]
fn cal02_world_counts_once() {
    let plan = golden_plan();
    // World 0: both Coverage (all uncovered -> 0) and Cusum (u=1.0) alarm -> contributes 1.
    let mut w0 = make_null_world_row(0, true, 1.0);
    for t in 0..48 {
        w0.stack[t] = (20.0, 30.0, false);
        w0.pit[t] = 1.0;
    }
    // World 1: SequentialPit loc alarms twice across blocks -> still contributes 1.
    let mut w1 = make_null_world_row(1, true, 1.0);
    w1.pit.fill(0.999);
    let camp = CalCampaignResult {
        plan: plan.digest(),
        kind: CalCampaignKind::Null,
        transcript: Digest32([0x66; 32]),
        rows: vec![w0, w1],
        stated: vec![("alarmed".into(), 2)],
    };
    let res = cal02_tally(&plan, Some(&camp), 1).expect("tally");
    assert_eq!(res.alarmed_worlds, 2);
}

#[test]
fn cal02_sharpness_edges() {
    assert_eq!(cal02_verdict(0, 2000, 0.0999, 1), Verdict::Pass);
    assert_eq!(cal02_verdict(0, 2000, 0.10, 1), Verdict::Fail);
    assert_eq!(cal02_verdict(0, 2000, 0.12, 1), Verdict::Fail);
}

#[test]
fn cal02_both_legs_required() {
    assert_eq!(cal02_verdict(10, 2000, 0.20, 1), Verdict::Fail);
    assert_eq!(cal02_verdict(90, 2000, 0.0, 1), Verdict::Fail);
}

#[test]
fn cal02_short_campaign_pending() {
    let plan = golden_plan();
    // Unrun -> Pending.
    assert_eq!(cal02_tally(&plan, None, 1).expect("unrun").verdict, Verdict::Pending);

    // 1,999 worlds -> Pending.
    let short = make_cal02_campaign(&plan, 1999, 10, 1.0);
    assert_eq!(
        cal02_tally(&plan, Some(&short), 1).expect("short").verdict,
        Verdict::Pending
    );

    // Missing forecast -> Pending.
    let mut miss = make_cal02_campaign(&plan, 2000, 10, 1.0);
    miss.rows[0].missing[0] = true;
    assert_eq!(
        cal02_tally(&plan, Some(&miss), 1).expect("miss").verdict,
        Verdict::Pending
    );

    // Duplicate world id -> 218.
    let mut dup = make_cal02_campaign(&plan, 10, 0, 1.0);
    dup.rows[1].world = dup.rows[0].world;
    assert_eq!(cal02_tally(&plan, Some(&dup), 1).unwrap_err().code(), REF_218);

    // 2,001 worlds -> 218.
    let mut sur = make_cal02_campaign(&plan, 2000, 0, 1.0);
    sur.rows.push(make_null_world_row(2000, false, 1.0));
    assert_eq!(cal02_tally(&plan, Some(&sur), 1).unwrap_err().code(), REF_218);
}

#[test]
fn cal02_recomputed_alarms_match() {
    let plan = golden_plan();
    let mut camp = make_cal02_campaign(&plan, 4, 0, 1.0);
    camp.rows[0].first_alarm = vec![(MonitorKind::Coverage, Some(5))];
    let err = cal02_tally(&plan, Some(&camp), 1).expect_err("alarm mismatch 218");
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn cal02_stated_totals_match() {
    let plan = golden_plan();
    let mut camp = make_cal02_campaign(&plan, 4, 1, 1.0);
    camp.stated = vec![("alarmed".into(), 2)];
    let err = cal02_tally(&plan, Some(&camp), 1).expect_err("stated mismatch 218");
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn cal02_plan_digest_bound() {
    let plan = golden_plan();
    let mut camp = make_cal02_campaign(&plan, 4, 0, 1.0);
    camp.plan = Digest32([0xee; 32]);
    assert_eq!(cal02_tally(&plan, Some(&camp), 1).unwrap_err().code(), REF_218);
    assert_eq!(plan.thresholds().null_alarm_max, 83);
    assert_eq!(plan.thresholds().sharpness_max, ratio(1, 10));
}

#[test]
fn cal02_null_row_foil_nonempty_218() {
    let plan = golden_plan();
    let mut camp = make_cal02_campaign(&plan, 4, 0, 1.0);
    camp.rows[2].foil = vec![(5.0, 15.0, true)];
    let err = cal02_tally(&plan, Some(&camp), 1).expect_err("non-empty foil refuses 218");
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn cal02_null_roster_two_targets() {
    let plan = golden_plan();
    // 24 blocks * 2 targets = 48 entries -> Cusum uses m_b = 2 so sqrt(24)*(0.75-0.5) ~= 1.2247 per block.
    // After 10 blocks: 10 * (1.2247 - 0.5) = 7.247 >= 6.25 -> alarms at block 9 (with m_b=1 it would be
    // sqrt(12)*0.25 = 0.866 -> 0.366/block -> 24*0.366 = 8.78 -> alarms at block 18, NOT block 9!).
    let mut row = make_null_world_row(0, false, 1.0);
    row.pit.fill(0.75);
    let blocks: Vec<SuiteBlockInput> = (0..24)
        .map(|b| SuiteBlockInput {
            covered: vec![Some(true), Some(true)],
            pits: vec![Some(row.pit[b * 2]), Some(row.pit[b * 2 + 1])],
        })
        .collect();
    let rep = replay_suite_blocks(&blocks).expect("replay m_b=2");
    assert_eq!(rep.cusum_first_alarm, Some(9));
    let camp = CalCampaignResult {
        plan: plan.digest(),
        kind: CalCampaignKind::Null,
        transcript: Digest32([0x66; 32]),
        rows: vec![row],
        stated: vec![("alarmed".into(), 1)],
    };
    let res = cal02_tally(&plan, Some(&camp), 1).expect("tally m_b=2");
    assert_eq!(res.alarmed_worlds, 1);
    assert_eq!(res.per_target_sharpness.len(), 2);
}

#[test]
fn cal02_sharpness_mean_of_ratios() {
    let plan = golden_plan();
    // Target 0: true_width = 1.0, stack width = 1.20 (ratio 1.20)
    // Target 1: true_width = 100.0, stack width = 100.0 (ratio 1.00)
    // Mean of ratios = (1.20 + 1.00)/2 - 1 = 0.10 (Fail: >= 0.10), whereas ratio of means
    // would be 101.2 / 101.0 - 1 = 0.00198!
    let mut row = make_null_world_row(0, false, 1.0);
    for b in 0..24 {
        row.stack[b * 2] = (9.4, 10.6, true);
        row.true_width[b * 2] = 1.0;
        row.stack[b * 2 + 1] = (-40.0, 60.0, true);
        row.true_width[b * 2 + 1] = 100.0;
    }
    let camp = CalCampaignResult {
        plan: plan.digest(),
        kind: CalCampaignKind::Null,
        transcript: Digest32([0x66; 32]),
        rows: vec![row],
        stated: vec![],
    };
    let res = cal02_tally(&plan, Some(&camp), 1).expect("tally");
    assert!((res.sharpness_loss - 0.10).abs() < 1e-12);
    assert!((res.per_target_sharpness[0] - 0.20).abs() < 1e-12);
    assert!(res.per_target_sharpness[1].abs() < 1e-12);
}

#[test]
fn cal02_row_values() {
    let plan = golden_plan();
    assert_eq!(plan.null_worlds(), 2000);
    assert_eq!(plan.null_blocks(), 24);
    assert_eq!(plan.thresholds().null_alarm_max, 83);
    assert_eq!(plan.thresholds().sharpness_max, ratio(1, 10));
}

#[test]
fn cal02_coverage_kat() {
    // x = 0.5 at m = 0.8 gives e = 26.5 at unit 24 and crosses 100 only at unit 32 (103.4),
    // so a 24-block world with x = 0.5 throughout does NOT alarm on Coverage.
    let blocks24: Vec<SuiteBlockInput> = (0..24)
        .map(|_| SuiteBlockInput {
            covered: vec![Some(true), Some(false)],
            pits: vec![Some(0.5), Some(0.5)],
        })
        .collect();
    let rep24 = replay_suite_blocks(&blocks24).expect("24 blocks");
    assert_eq!(rep24.coverage_first_alarm, None);
    assert_eq!(format!("{:.1}", rep24.coverage_final_e), "26.5");

    let blocks32: Vec<SuiteBlockInput> = (0..32)
        .map(|_| SuiteBlockInput {
            covered: vec![Some(true), Some(false)],
            pits: vec![Some(0.5), Some(0.5)],
        })
        .collect();
    let rep32 = replay_suite_blocks(&blocks32).expect("32 blocks");
    assert_eq!(rep32.coverage_first_alarm, Some(32));
    assert_eq!(format!("{:.1}", rep32.coverage_final_e), "103.4");
}

#[test]
fn cal02_cp_upper_bounds() {
    let p83 = clopper_pearson_upper(2000, 83, 0.05);
    let p84 = clopper_pearson_upper(2000, 84, 0.05);
    assert!((p83 - 0.04960).abs() < 5e-5, "p83={p83}");
    assert!((p84 - 0.05014).abs() < 5e-5, "p84={p84}");
    assert_eq!(format!("{p83:.5}"), "0.04960");
    assert_eq!(format!("{p84:.5}"), "0.05014");
}

#[test]
fn cal02_operating_curve() {
    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.03, 83)), "0.998");
    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.035, 83)), "0.947");
    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.05, 83)), "0.042");
}

#[test]
fn cal02_rerun_thresholds() {
    let k1 = cal02_rerun_cutoff(2000, 1).expect("k1");
    let k2 = cal02_rerun_cutoff(2000, 2).expect("k2");
    let k3 = cal02_rerun_cutoff(2000, 3).expect("k3");
    assert_eq!((k1, k2, k3), (83, 80, 76));

    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.03, k2)), "0.995");
    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.035, k2)), "0.897");
    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.05, k2)), "0.020");

    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.03, k3)), "0.982");
    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.035, k3)), "0.788");
    assert_eq!(format!("{:.3}", cal02_pass_prob(2000, 0.05, k3)), "0.006");
}

#[test]
fn cal02_seeded_null_rate() {
    // 2,000 seeded null streams (Philox seed 20261127, m_b = 12, 24 blocks) pass the <= 83 count leg.
    let key = [20261127u32, 0u32];
    let mut alarmed = 0u32;
    for w in 0..2000u32 {
        let mut blocks = Vec::with_capacity(24);
        for b in 0..24u32 {
            let mut covered = Vec::with_capacity(12);
            let mut pits = Vec::with_capacity(12);
            for s in 0..3u32 {
                let words = philox4x32_10([w, b, s, 0], key);
                for word in words {
                    let u = (f64::from(word) + 0.5) / 4_294_967_296.0;
                    // Central 80% interval covers iff u in [0.1, 0.9].
                    covered.push(Some((0.1..=0.9).contains(&u)));
                    pits.push(Some(u));
                }
            }
            blocks.push(SuiteBlockInput { covered, pits });
        }
        let rep = replay_suite_blocks(&blocks).expect("seeded null replay");
        if rep.any_alarmed {
            alarmed += 1;
        }
    }
    assert!(
        alarmed <= 83,
        "seeded null alarmed {alarmed}/2000 exceeded 83 cutoff"
    );
}

// ----------------------------------------------------------------------------- BD-295 K4 tests

fn make_kill_cal1_lane(
    lane_name: &str,
    worlds: u32,
    alarmed: u32,
    roster_sizes: Vec<usize>,
) -> KillCal1LaneInput {
    let total_slots: usize = roster_sizes.iter().sum();
    let mut rows = Vec::with_capacity(worlds as usize);
    for w in 0..worlds {
        let shift = w < alarmed;
        rows.push(CalWorldRow {
            world: world_id_u32(w),
            challenge: None,
            j: None,
            stack: vec![(5.0, 15.0, true); total_slots],
            foil: vec![],
            realized: vec![10.0; total_slots],
            pit: vec![if shift { 0.99 } else { 0.5 }; total_slots],
            true_width: vec![10.0; total_slots],
            missing: vec![false; total_slots],
            first_alarm: vec![],
        });
    }
    let camp = CalCampaignResult {
        plan: golden_plan().digest(),
        kind: CalCampaignKind::Null,
        transcript: Digest32([0x77; 32]),
        rows,
        stated: vec![],
    };
    let expected_obj = camp.digest().expect("digest");
    KillCal1LaneInput {
        lane: LaneId::new(lane_name).expect("lane"),
        study_digest: Digest32([0x31; 32]),
        expected_object_digest: Some(expected_obj),
        has_frozen_calendar: true,
        has_frozen_missingness: true,
        per_block_roster_sizes: roster_sizes,
        result: Some(camp),
    }
}

#[test]
fn kill_cal1_threshold_edges() {
    let quiet = make_kill_cal1_lane("tx.ttpt.stumpage", 100, KILL_CAL1_ALARM_THRESHOLD, vec![2; 24]);
    let o_q = kill_cal1_count(&quiet).expect("quiet");
    assert_eq!(o_q.alarmed_worlds, 83);
    assert!(!o_q.fired);
    assert_eq!(o_q.outcome, EvidenceOutcome::ConfirmedUseful);

    let fired = make_kill_cal1_lane("tx.ttpt.stumpage", 100, KILL_CAL1_ALARM_THRESHOLD + 1, vec![2; 24]);
    let o_f = kill_cal1_count(&fired).expect("fired");
    assert_eq!(o_f.alarmed_worlds, 84);
    assert!(o_f.fired);
    assert_eq!(o_f.outcome, EvidenceOutcome::ConfirmedHarmful);
    assert!(o_f.fallback_cusum_only);
}

#[test]
fn kill_cal1_per_lane() {
    let noisy = kill_cal1_count(&make_kill_cal1_lane("tx.ttpt.stumpage", 100, 90, vec![2; 24]))
        .expect("noisy");
    let quiet = kill_cal1_count(&make_kill_cal1_lane("us.bls.wpu0811", 100, 40, vec![2; 24]))
        .expect("quiet");
    assert!(noisy.fired);
    assert!(!quiet.fired);
    assert_ne!(noisy.disposition_note, quiet.disposition_note);
}

#[test]
fn kill_cal1_world_counts_once() {
    let mut lane = make_kill_cal1_lane("tx.ttpt.stumpage", 1, 1, vec![2; 24]);
    let res = lane.result.as_mut().expect("res");
    // Make world 0 alarm on BOTH Coverage (all uncovered) and Cusum (u=1.0).
    res.rows[0].stack.fill((20.0, 30.0, false));
    res.rows[0].pit.fill(1.0);
    lane.expected_object_digest = Some(res.digest().expect("digest"));
    let out = kill_cal1_count(&lane).expect("count");
    assert_eq!(out.alarmed_worlds, 1);
}

#[test]
fn kill_cal1_missing_slots_use_monitor_rules() {
    // A block with ALL slots missing contributes (0, 0) to BlockPair (leaving initial wealth 1.0
    // unchanged) and is skipped by DiagnosticCusum (resolved m_b = 0).
    let blocks = vec![SuiteBlockInput {
        covered: vec![None, None, None],
        pits: vec![None, None, None],
    }];
    let rep = replay_suite_blocks(&blocks).expect("all missing");
    assert!((rep.coverage_final_e - 1.0).abs() < 1e-12);
    assert!((rep.seqpit_final_max_e - 1.0).abs() < 1e-12);
    assert_eq!(rep.cusum_max_stat, 0.0);
    assert!(!rep.any_alarmed);
}

#[test]
fn kill_cal1_cusum_m_b() {
    // Verify z_b = sqrt(12 * m_b) * (u_bar - 0.5) scales with resolved roster size m_b in {1, 5, 72}.
    for m_b in [1usize, 5usize, 72usize] {
        let mut cusum = DiagnosticCusum::default_calibration();
        let pits = vec![crate::monitors::PitValue(0.6); m_b];
        let stat = cusum.advance(0, &pits).expect("advance");
        let want_z = fforest_core::lift::det::sqrt(12.0 * (m_b as f64)) * 0.1;
        let want_stat = (want_z - 0.5).max(0.0);
        assert!((stat - want_stat).abs() < 1e-12, "m_b={m_b}");
    }
}
