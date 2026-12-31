#![forbid(unsafe_code)]
//! Integration tests for `BD-146` (`BET-LB-1` 30-year replay harness, §13.8, `B3D-WP-04-88`,
//! `B3D-WP-04-112`, `B3D-WP-04-116`, `B3D-WP-06b-01`). Implements all 18 spec-named tests.

#[path = "bet_lb_1_support/mod.rs"]
mod bet_lb_1_support;

use std::collections::BTreeMap;

use bet_lb_1_support::{
    ACRE_CM2_X1000, BetOutcome, EventDisposition, EventLayerKind, EventPlacement, ExplicitEventOp,
    ReplayEvent, ReplayInputs, build_two_stand_landbase, classify_event, event_from_lcms_patch,
    event_from_polygon, exact_amendment_rate, is_recompiling_amend_op, make_lcms_opening_record,
    order_events_for_replay, rate_exceeds_one, run_bet_lb_1_replay, run_planted_lcms_probe,
    run_timed_merge_stands, select_30_year_window, sim_world, stand_slot_area_cm2,
};
use fforest_core::canonical::{self, Value};
use fforest_core::cas;
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{Digest32, EvidenceRef, LandbaseId, SourceRef, StandId, TileId};
use fforest_core::refusal::{ExitCode, REF_135};
use fforest_geo::raster::{LcmsTileGrid, lcms_fast_loss_patches};
use fforest_geo::vector::{PolygonMm, RingMm};
use fforest_landbase::{
    AmendOp, AmendmentFaceMap, FaceId, OpeningKind, UnitRef, apply, load,
};

fn years_30() -> Vec<u16> {
    (1996u16..=2025u16).collect()
}

fn ten_thousand_ac_cm2() -> u128 {
    // Exact 10,000 international acres in integer cm²: 10,000 * 40,468,564.224 = 404,685,642,240.
    ACRE_CM2_X1000 * 10
}

fn mk_event(year: u16, layer: EventLayerKind, key: &str, pos: (i64, i64)) -> ReplayEvent {
    ReplayEvent {
        year,
        layer,
        record_key: key.to_owned(),
        first_pos: pos,
        inside_basket: true,
        in_adjacency_band: true,
        covers_whole_existing_atoms: false,
        exact_area_cm2: 10_000,
        envelope_area_cm2: 15_000, // 50% slack -> RefineFace (recompiling)
        tile: TileId { y: 0, x: 0 },
        explicit_op: None,
        recompile_reseal_ms: 120,
    }
}

#[test]
fn mtbs_polygon_is_one_record() {
    let poly = PolygonMm {
        exterior: RingMm(vec![
            [0, 0],
            [100_000, 0],
            [100_000, 100_000],
            [0, 100_000],
            [0, 0],
        ]),
        holes: Vec::new(),
    };
    let ev = event_from_polygon(
        2020,
        EventLayerKind::MtbsFire,
        "MTBS-2020-001",
        &poly,
        EventPlacement {
            inside_basket: true,
            in_adjacency_band: true,
            covers_whole_existing_atoms: false,
            envelope_area_cm2: 120_000_000,
            tile: TileId { y: 0, x: 0 },
            recompile_reseal_ms: 450,
        },
    );
    assert_eq!(ev.layer, EventLayerKind::MtbsFire);
    assert_eq!(ev.exact_area_cm2, 100_000_000); // 100 m × 100 m = 10,000 m² = 100,000,000 cm²
    assert_eq!(classify_event(&ev), EventDisposition::RecompileRefineFace);
}

#[test]
fn one_event_one_amendment_never_batched() {
    // 10 distinct recompiling events in a single year MUST yield 10 amendments, NEVER 1!
    let mut events = Vec::new();
    for i in 0..10 {
        events.push(mk_event(
            2020,
            EventLayerKind::LcmsFastLoss,
            &format!("lcms-2020-p{i:06}"),
            (i, 0),
        ));
    }
    let yrs = years_30();
    let dropped = BTreeMap::new();
    let rep = run_bet_lb_1_replay(&ReplayInputs {
        base_landbase_id: LandbaseId(Digest32([1; 32])),
        corpus_root: Digest32([2; 32]),
        sources_digest: Digest32([3; 32]),
        host_id: "host-1",
        kill_geo_1_outcome: EvidenceOutcome::ConfirmedUseful,
        lcms_years_complete: &yrs,
        mtbs_years_complete: &yrs,
        lcms_dropped_by_year: &dropped,
        stand_area_cm2: ten_thousand_ac_cm2(),
        raw_events: &events,
    });
    assert_eq!(rep.total_recompiling, 10);
    let y2020 = rep.per_year.iter().find(|y| y.year == 2020).expect("2020");
    assert_eq!(y2020.recompiling, 10);
}

#[test]
fn add_opening_over_existing_atoms_is_append() {
    let (_, lb) = build_two_stand_landbase();
    let op = AmendOp::AddOpening(make_lcms_opening_record(&lb, 1));
    assert!(!is_recompiling_amend_op(&op));

    let mut ev = mk_event(2020, EventLayerKind::LcmsFastLoss, "lcms-0", (0, 0));
    ev.covers_whole_existing_atoms = true;
    assert_eq!(classify_event(&ev), EventDisposition::AppendAddOpening);
    assert!(!classify_event(&ev).is_recompiling());
}

#[test]
fn envelope_within_1pct_is_append() {
    let mut ev = mk_event(2020, EventLayerKind::MtbsFire, "mtbs-env", (0, 0));
    ev.exact_area_cm2 = 100_000;
    ev.envelope_area_cm2 = 101_000; // exactly 1.00% slack -> envelope append!
    assert_eq!(
        classify_event(&ev),
        EventDisposition::AppendEnvelope {
            area_slack_cm2: 1_000
        }
    );
    assert!(!classify_event(&ev).is_recompiling());
}

#[test]
fn refine_face_is_counted() {
    let (_, lb) = build_two_stand_landbase();
    let c0 = lb.tables().atoms[0].atoms[0].cell;
    let op = AmendOp::RefineFace {
        face: FaceId::new(c0, 0).expect("f0"),
        by: SourceRef(Digest32([7; 32])),
        map: AmendmentFaceMap {
            parent: FaceId::new(c0, 0).expect("f0"),
            children: vec![
                FaceId::new(c0, 1).expect("f1"),
                FaceId::new(c0, 2).expect("f2"),
            ],
        },
    };
    assert!(is_recompiling_amend_op(&op));

    let mut ev = mk_event(2020, EventLayerKind::MtbsFire, "mtbs-ref", (0, 0));
    ev.exact_area_cm2 = 100_000;
    ev.envelope_area_cm2 = 101_001; // > 1% slack -> RefineFace!
    assert_eq!(classify_event(&ev), EventDisposition::RecompileRefineFace);
    assert!(classify_event(&ev).is_recompiling());
}

#[test]
fn merge_stands_is_counted() {
    let op = AmendOp::MergeStands(vec![
        StandId::new("S1").expect("S1"),
        StandId::new("S2").expect("S2"),
    ]);
    assert!(is_recompiling_amend_op(&op));

    let mut ev = mk_event(2020, EventLayerKind::MtbsFire, "merge-1", (0, 0));
    ev.explicit_op = Some(ExplicitEventOp::MergeStands);
    assert_eq!(classify_event(&ev), EventDisposition::RecompileMergeStands);
    assert!(classify_event(&ev).is_recompiling());

    // Also verify all other explicit op classifications and BD-470 layer labels.
    for (op, expected, recompiling) in [
        (ExplicitEventOp::SplitStand, EventDisposition::RecompileSplitStand, true),
        (ExplicitEventOp::ReclassifyOpening, EventDisposition::AppendReclassifyOpening, false),
        (ExplicitEventOp::AddTerrainTile, EventDisposition::RecompileAddTerrainTile, true),
        (ExplicitEventOp::ReplaceSource, EventDisposition::RecompileReplaceSource, true),
    ] {
        ev.explicit_op = Some(op);
        assert_eq!(classify_event(&ev), expected);
        assert_eq!(classify_event(&ev).is_recompiling(), recompiling);
    }
    assert_eq!(EventLayerKind::LcmsFastLoss.as_str(), "lcms_fast_loss");
    assert_eq!(EventLayerKind::MtbsFire.as_str(), "mtbs_fire");
    assert_eq!(EventLayerKind::BcCutblock.as_str(), "bc_cutblock");
    assert_eq!(EventLayerKind::NbacFire.as_str(), "nbac_fire");
}

#[test]
fn external_opening_is_append() {
    let mut ev = mk_event(2020, EventLayerKind::LcmsFastLoss, "ext-1", (0, 0));
    ev.inside_basket = false;
    ev.in_adjacency_band = true;
    assert_eq!(classify_event(&ev), EventDisposition::AppendExternalOpening);
    assert!(!classify_event(&ev).is_recompiling());

    // Wholly outside both basket and adjacency band -> Outside (no amendment at all).
    ev.in_adjacency_band = false;
    assert_eq!(classify_event(&ev), EventDisposition::Outside);
}

#[test]
fn within_year_order() {
    let mut evs = vec![
        mk_event(2020, EventLayerKind::MtbsFire, "mtbs-b", (1, 0)),
        mk_event(2020, EventLayerKind::MtbsFire, "mtbs-a", (2, 0)),
        mk_event(2020, EventLayerKind::MtbsFire, "mtbs-a", (0, 5)),
        mk_event(2020, EventLayerKind::LcmsFastLoss, "lcms-b", (0, 0)),
        mk_event(2020, EventLayerKind::LcmsFastLoss, "lcms-a", (1, 2)),
        mk_event(2020, EventLayerKind::LcmsFastLoss, "lcms-a", (0, 9)),
    ];
    order_events_for_replay(&mut evs);
    let keys: Vec<(&str, (i64, i64))> = evs
        .iter()
        .map(|e| (e.record_key.as_str(), e.first_pos))
        .collect();
    assert_eq!(
        keys,
        vec![
            ("lcms-a", (0, 9)),
            ("lcms-a", (1, 2)),
            ("lcms-b", (0, 0)),
            ("mtbs-a", (0, 5)),
            ("mtbs-a", (2, 0)),
            ("mtbs-b", (1, 0)),
        ]
    );
}

#[test]
fn area_denominator_stand_slot_atoms() {
    // Two stand-slot cells (9,000,000 cm² each) + one non-stand no-data cell (9,000,000 cm²).
    // Only the two stand-slot atoms count => exactly 18,000,000 cm²!
    let (_, lb) = build_two_stand_landbase();
    assert_eq!(stand_slot_area_cm2(&lb), 18_000_000);
    // Exact 10,000 ac in cm² = 404,685,642,240 -> 30 recompiling events => rate exactly 1/1!
    assert_eq!(exact_amendment_rate(30, ten_thousand_ac_cm2()), Some((1, 1)));
}

#[test]
fn window_is_30_years_in_both_layers() {
    // LCMS complete 1985..=2025, MTBS complete 1984..=2024 -> 30 most recent common = 1995..=2024!
    let lcms: Vec<u16> = (1985..=2025).collect();
    let mtbs: Vec<u16> = (1984..=2024).collect();
    let w = select_30_year_window(&lcms, &mtbs).expect("30 common years");
    assert_eq!(w.len(), 30);
    assert_eq!(*w.first().unwrap(), 1995);
    assert_eq!(*w.last().unwrap(), 2024);
}

#[test]
fn latency_excludes_admission_and_load() {
    // Admission + load consume 5,000 ms BEFORE the timed amend+reseal span starts.
    let mut clock_now_ms = 0u64;
    let (sealed, _) = build_two_stand_landbase();
    clock_now_ms += 2_000; // simulated admission time (excluded)
    let loaded = load(&sealed.bytes, &sealed.id).expect("pre-loaded outside timer");
    clock_now_ms += 3_000; // simulated load time (excluded)

    let mut calls = 0u64;
    let (amend, res_sealed, elapsed_ms) = run_timed_merge_stands(&loaded, &[], &mut || {
        calls += 1;
        if calls == 1 {
            clock_now_ms
        } else {
            clock_now_ms += 45; // only amend + reseal span
            clock_now_ms
        }
    });
    assert_eq!(amend.base, *loaded.id());
    assert_eq!(amend.result, res_sealed.id);
    assert_eq!(elapsed_ms, 45, "admission + load (5,000 ms) must not enter latency span");
    assert!(elapsed_ms < 60_000);
}

#[test]
fn frozen_base_is_labelled_research() {
    let yrs = years_30();
    let dropped = BTreeMap::new();
    let rep = run_bet_lb_1_replay(&ReplayInputs {
        base_landbase_id: LandbaseId(Digest32([1; 32])),
        corpus_root: Digest32([2; 32]),
        sources_digest: Digest32([3; 32]),
        host_id: "host-1",
        kill_geo_1_outcome: EvidenceOutcome::ConfirmedHarmful, // KILL-GEO-1 fired!
        lcms_years_complete: &yrs,
        mtbs_years_complete: &yrs,
        lcms_dropped_by_year: &dropped,
        stand_area_cm2: ten_thousand_ac_cm2(),
        raw_events: &[],
    });
    assert!(rep.frozen_producer_research);
    let ev_val = canonical::decode(&rep.evidence_bytes).expect("decode evidence");
    assert_eq!(ev_val.get("frozen_producer_research"), Some(&Value::Bool(true)));
    assert!(rep.adr_markdown.contains("frozen-producer research"));
    assert!(rep.adr_markdown.contains("cannot clear the kill"));
}

#[test]
fn amendments_chain_on_previous_result() {
    let (_, lb0) = build_two_stand_landbase();
    let world = sim_world();
    let op1 = AmendOp::AddOpening(make_lcms_opening_record(&lb0, 0x31));
    let a1 = apply(&lb0, &[op1], &[], None, &world).expect("amendment 1");
    assert_eq!(a1.amendment.base, *lb0.id());

    let lb1 = load(&a1.sealed.bytes, &a1.sealed.id).expect("load lb1");
    let index = vec![a1.amendment.clone()];

    // Attempting to amend the superseded base `lb0` MUST refuse FFOREST-REF-135 (exit 6)!
    let op_stale = AmendOp::AddOpening(make_lcms_opening_record(&lb0, 0x32));
    let err = apply(&lb0, &[op_stale], &index, None, &world)
        .expect_err("stale superseded base must refuse 135");
    assert_eq!((err.code(), err.exit()), (REF_135, ExitCode(6)));

    // Chaining on `lb1` (result of a1) succeeds!
    let op2 = AmendOp::AddOpening(make_lcms_opening_record(&lb1, 0x33));
    let a2 = apply(&lb1, &[op2], &index, None, &world).expect("amendment 2 on lb1");
    assert_eq!(a2.amendment.base, *lb1.id());
    assert_ne!(a2.amendment.result, *lb1.id());
}

#[test]
fn rate_formula_exact() {
    // 10,000 ac basket over 30 years => denominator is 30.
    // 30 amendments => rate = 1/1 (NOT falsified); 31 amendments => rate = 31/30 > 1 (Falsified!).
    let area = ten_thousand_ac_cm2();
    assert_eq!(exact_amendment_rate(30, area), Some((1, 1)));
    assert!(!rate_exceeds_one(30, area));
    assert_eq!(exact_amendment_rate(31, area), Some((31, 30)));
    assert!(rate_exceeds_one(31, area));

    // 100,000 ac FS-1 basket => denominator is 300: 300 <= 1, 301 > 1.
    let area_100k = area * 10;
    assert_eq!(exact_amendment_rate(300, area_100k), Some((1, 1)));
    assert!(!rate_exceeds_one(300, area_100k));
    assert!(rate_exceeds_one(301, area_100k));
}

#[test]
fn latency_is_max_per_tile() {
    let mut e1 = mk_event(2020, EventLayerKind::MtbsFire, "m1", (0, 0));
    e1.tile = TileId { y: 0, x: 0 };
    e1.recompile_reseal_ms = 5_000;
    let mut e2 = mk_event(2021, EventLayerKind::MtbsFire, "m2", (0, 0));
    e2.tile = TileId { y: 1, x: 2 };
    e2.recompile_reseal_ms = 65_000; // exceeds 60 s target -> Falsified even though mean < 60 s!
    let yrs = years_30();
    let dropped = BTreeMap::new();
    let evs = [e1, e2];
    let rep = run_bet_lb_1_replay(&ReplayInputs {
        base_landbase_id: LandbaseId(Digest32([1; 32])),
        corpus_root: Digest32([2; 32]),
        sources_digest: Digest32([3; 32]),
        host_id: "host-1",
        kill_geo_1_outcome: EvidenceOutcome::ConfirmedUseful,
        lcms_years_complete: &yrs,
        mtbs_years_complete: &yrs,
        lcms_dropped_by_year: &dropped,
        stand_area_cm2: ten_thousand_ac_cm2(),
        raw_events: &evs,
    });
    assert_eq!(rep.max_latency_ms, 65_000);
    assert_eq!(rep.max_latency_tile, Some(TileId { y: 1, x: 2 }));
    assert_eq!(rep.outcome, BetOutcome::Falsified);
}

#[test]
fn merge_stands_latency_is_amend_reseal() {
    let (_, lb) = build_two_stand_landbase();
    let mut tick = 100u64;
    let (amend, _sealed, elapsed_ms) = run_timed_merge_stands(&lb, &[], &mut || {
        let cur = tick;
        tick += 37;
        cur
    });
    assert!(amend.ops.iter().all(is_recompiling_amend_op));
    assert_eq!(elapsed_ms, 37);

    let mut ev = mk_event(2020, EventLayerKind::MtbsFire, "merge-op", (0, 0));
    ev.explicit_op = Some(ExplicitEventOp::MergeStands);
    ev.recompile_reseal_ms = elapsed_ms.max(1);
    let yrs = years_30();
    let dropped = BTreeMap::new();
    let evs = [ev];
    let rep = run_bet_lb_1_replay(&ReplayInputs {
        base_landbase_id: *lb.id(),
        corpus_root: Digest32([2; 32]),
        sources_digest: Digest32([3; 32]),
        host_id: "host-1",
        kill_geo_1_outcome: EvidenceOutcome::ConfirmedUseful,
        lcms_years_complete: &yrs,
        mtbs_years_complete: &yrs,
        lcms_dropped_by_year: &dropped,
        stand_area_cm2: ten_thousand_ac_cm2(),
        raw_events: &evs,
    });
    assert_eq!(rep.total_recompiling, 1);
    assert_eq!(rep.max_latency_ms, elapsed_ms.max(1));
}

#[test]
fn bet_lb_1_adr_cites_evidence() {
    let yrs = years_30();
    let dropped = BTreeMap::new();
    let rep = run_bet_lb_1_replay(&ReplayInputs {
        base_landbase_id: LandbaseId(Digest32([0x11; 32])),
        corpus_root: Digest32([0x22; 32]),
        sources_digest: Digest32([0x33; 32]),
        host_id: "ovh-b",
        kill_geo_1_outcome: EvidenceOutcome::ConfirmedUseful,
        lcms_years_complete: &yrs,
        mtbs_years_complete: &yrs,
        lcms_dropped_by_year: &dropped,
        stand_area_cm2: ten_thousand_ac_cm2(),
        raw_events: &[],
    });
    assert!(rep.is_consistent());
    assert_eq!(
        rep.evidence_cas_root,
        cas::root(&rep.evidence_bytes).expect("cas root")
    );
    let decoded = canonical::decode(&rep.evidence_bytes).expect("p8 evidence");
    assert_eq!(decoded.get("host_id"), Some(&Value::str("ovh-b")));
    assert!(rep.adr_markdown.contains(&rep.evidence_cas_root.to_hex()));
    assert!(rep.adr_markdown.contains(&rep.base_landbase_id.0.to_hex()));
    assert!(rep.adr_markdown.contains(&rep.corpus_root.to_hex()));
    assert!(rep.adr_markdown.contains(&rep.sources_digest.to_hex()));
}

#[test]
fn inferred_kind_stays_inferred() {
    assert_eq!(run_planted_lcms_probe(), (1, 1, 6, 2));
    // Extract a real 5-pixel LCMS patch and apply it via AddOpening: INV-LB-10 requires kind to
    // remain LcmsFastLossInferred (never silently promoted to VerifiedClearcut!).
    let mut mask = vec![false; 5 * 5];
    for i in 0..5 {
        mask[i * 5 + i] = true;
    }
    let (patches, _) = lcms_fast_loss_patches(
        &[LcmsTileGrid {
            tile_row_offset: 0,
            tile_col_offset: 0,
            width: 5,
            height: 5,
            grid_origin_mm: [0, 1_000_000],
            pixel_mm: [30_000, 30_000],
            fast_loss: mask,
        }],
        2022,
    )
    .expect("lcms patch");
    assert_eq!(patches.len(), 1);
    let ev = event_from_lcms_patch(
        &patches[0],
        EventPlacement {
            inside_basket: true,
            in_adjacency_band: true,
            covers_whole_existing_atoms: true,
            envelope_area_cm2: (patches[0].area_mm2 / 100) as u64,
            tile: TileId { y: 0, x: 0 },
            recompile_reseal_ms: 0,
        },
    );
    assert_eq!(classify_event(&ev), EventDisposition::AppendAddOpening);

    let (_, lb) = build_two_stand_landbase();
    let rec = make_lcms_opening_record(&lb, 0x55);
    let amended = apply(&lb, &[AmendOp::AddOpening(rec)], &[], None, &sim_world()).expect("apply");
    let lb_after = load(&amended.sealed.bytes, &amended.sealed.id).expect("load");
    assert_eq!(lb_after.tables().openings.len(), 1);
    assert_eq!(
        lb_after.tables().openings[0].kind,
        OpeningKind::LcmsFastLossInferred
    );
    // Double-check `ReclassifyOpening` also counts as append (not recompiling).
    let reclass = AmendOp::ReclassifyOpening {
        unit: UnitRef::Stand(StandId::new("S1").expect("S1")),
        kind: OpeningKind::VerifiedClearcut,
        evidence: EvidenceRef {
            digest: Digest32([0x99; 32]),
        },
    };
    assert!(!is_recompiling_amend_op(&reclass));
}

#[test]
fn window_shortfall_is_pending() {
    // Only 29 complete common years (< 30) -> strictly Pending, NEVER NotFalsified or Falsified!
    let lcms: Vec<u16> = (1997..=2025).collect(); // 29 years
    let mtbs: Vec<u16> = (1996..=2025).collect(); // 30 years
    let dropped = BTreeMap::new();
    let rep = run_bet_lb_1_replay(&ReplayInputs {
        base_landbase_id: LandbaseId(Digest32([1; 32])),
        corpus_root: Digest32([2; 32]),
        sources_digest: Digest32([3; 32]),
        host_id: "host-1",
        kill_geo_1_outcome: EvidenceOutcome::ConfirmedUseful,
        lcms_years_complete: &lcms,
        mtbs_years_complete: &mtbs,
        lcms_dropped_by_year: &dropped,
        stand_area_cm2: ten_thousand_ac_cm2(),
        raw_events: &[],
    });
    assert_eq!(rep.outcome, BetOutcome::Pending);
    assert!(rep.window_years.is_empty());
}
