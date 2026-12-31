#![forbid(unsafe_code)]
//! CLI probe for `BD-146` (`BET-LB-1` 30-year replay harness, `e2e/kill_geo_1_bet_lb_1.sh`).
//! Reusable unchanged by `BD-470` (M3 FS-2 trial).

#[path = "../tests/bet_lb_1_support/mod.rs"]
mod bet_lb_1_support;

use std::collections::BTreeMap;
use std::env;
use std::process::ExitCode;

use bet_lb_1_support::{
    ACRE_CM2_X1000, BetOutcome, EventLayerKind, EventPlacement, ExplicitEventOp, ReplayEvent,
    ReplayInputs, build_two_stand_landbase, event_from_lcms_patch, event_from_polygon,
    is_recompiling_amend_op, make_lcms_opening_record, run_bet_lb_1_replay,
    run_planted_lcms_probe, run_timed_merge_stands, stand_slot_area_cm2,
};
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{Digest32, LandbaseId, TileId};
use fforest_geo::raster::{LcmsTileGrid, lcms_fast_loss_patches};
use fforest_geo::vector::{PolygonMm, RingMm};
use fforest_landbase::AmendOp;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let Some(cmd) = args.get(1).map(String::as_str) else {
        eprintln!("usage: bet_lb_1 <lcms-patches | replay --synthetic | replay --base <hex> --corpus <hex>>");
        return ExitCode::from(2);
    };

    match cmd {
        "lcms-patches" => {
            let (kept, dropped, kept_px, dropped_px) = run_planted_lcms_probe();
            // Exercise event_from_lcms_patch / event_from_polygon / stand_slot_area_cm2 /
            // run_timed_merge_stands so probe validates the full replay spine too.
            let mut m5 = vec![false; 25];
            for k in 0..5 {
                m5[k * 5 + k] = true;
            }
            let (ps, _) = lcms_fast_loss_patches(
                &[LcmsTileGrid {
                    tile_row_offset: 0,
                    tile_col_offset: 0,
                    width: 5,
                    height: 5,
                    grid_origin_mm: [0, 1_000_000],
                    pixel_mm: [30_000, 30_000],
                    fast_loss: m5,
                }],
                2024,
            )
            .expect("lcms");
            let e_lcms = event_from_lcms_patch(
                &ps[0],
                EventPlacement {
                    inside_basket: true,
                    in_adjacency_band: true,
                    covers_whole_existing_atoms: true,
                    envelope_area_cm2: 45_000_000,
                    tile: TileId { y: 0, x: 0 },
                    recompile_reseal_ms: 0,
                },
            );
            let e_mtbs = event_from_polygon(
                2024,
                EventLayerKind::MtbsFire,
                "mtbs-0",
                &PolygonMm {
                    exterior: RingMm(vec![[0, 0], [10_000, 0], [10_000, 10_000], [0, 10_000], [0, 0]]),
                    holes: Vec::new(),
                },
                EventPlacement {
                    inside_basket: true,
                    in_adjacency_band: true,
                    covers_whole_existing_atoms: false,
                    envelope_area_cm2: 2_000_000,
                    tile: TileId { y: 0, x: 0 },
                    recompile_reseal_ms: 10,
                },
            );
            let (_, lb) = build_two_stand_landbase();
            let area = stand_slot_area_cm2(&lb);
            let mut tick = 0u64;
            let (amend, _, _) = run_timed_merge_stands(&lb, &[], &mut || {
                tick += 1;
                tick
            });
            let op_add = AmendOp::AddOpening(make_lcms_opening_record(&lb, 1));
            let _unused_variants = [
                ExplicitEventOp::MergeStands,
                ExplicitEventOp::SplitStand,
                ExplicitEventOp::ReclassifyOpening,
                ExplicitEventOp::AddTerrainTile,
                ExplicitEventOp::ReplaceSource,
            ];
            let spine_ok = e_lcms.layer.as_str() == "lcms_fast_loss"
                && e_mtbs.layer == EventLayerKind::MtbsFire
                && EventLayerKind::BcCutblock.as_str() == "bc_cutblock"
                && EventLayerKind::NbacFire.as_str() == "nbac_fire"
                && area == 18_000_000
                && amend.ops.iter().all(is_recompiling_amend_op)
                && !is_recompiling_amend_op(&op_add);
            println!("kept={kept} dropped={dropped} kept_px={kept_px} dropped_px={dropped_px}");
            if spine_ok && kept == 1 && dropped == 1 && kept_px == 6 && dropped_px == 2 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "replay" => {
            if args.iter().any(|a| a == "--synthetic") {
                let years: Vec<u16> = (1996..=2025).collect();
                let mut evs = Vec::new();
                // 10,000 ac basket over 30 years: 15 recompiling + 10 appends => rate = 1/2 <= 1!
                for i in 0u16..15 {
                    evs.push(ReplayEvent {
                        year: 1996 + i * 2,
                        layer: EventLayerKind::LcmsFastLoss,
                        record_key: format!("lcms-syn-{i:04}"),
                        first_pos: (i64::from(i), 0),
                        inside_basket: true,
                        in_adjacency_band: true,
                        covers_whole_existing_atoms: false,
                        exact_area_cm2: 100_000,
                        envelope_area_cm2: 120_000,
                        tile: TileId { y: 0, x: 0 },
                        explicit_op: None,
                        recompile_reseal_ms: 420,
                    });
                }
                for i in 0u16..10 {
                    evs.push(ReplayEvent {
                        year: 1997 + i * 2,
                        layer: EventLayerKind::MtbsFire,
                        record_key: format!("mtbs-app-{i:04}"),
                        first_pos: (i64::from(i), 0),
                        inside_basket: true,
                        in_adjacency_band: true,
                        covers_whole_existing_atoms: true,
                        exact_area_cm2: 50_000,
                        envelope_area_cm2: 50_000,
                        tile: TileId { y: 0, x: 0 },
                        explicit_op: None,
                        recompile_reseal_ms: 0,
                    });
                }
                let dropped = BTreeMap::new();
                let rep = run_bet_lb_1_replay(&ReplayInputs {
                    base_landbase_id: LandbaseId(Digest32([0x11; 32])),
                    corpus_root: Digest32([0x22; 32]),
                    sources_digest: Digest32([0x33; 32]),
                    host_id: "synthetic-host",
                    kill_geo_1_outcome: EvidenceOutcome::ConfirmedUseful,
                    lcms_years_complete: &years,
                    mtbs_years_complete: &years,
                    lcms_dropped_by_year: &dropped,
                    stand_area_cm2: ACRE_CM2_X1000 * 10,
                    raw_events: &evs,
                });
                println!(
                    "outcome={} rate={}/{} appends={} recompiling={} max_latency_ms={} cas={}",
                    rep.outcome.as_str(),
                    rep.rate_num,
                    rep.rate_den,
                    rep.total_appends,
                    rep.total_recompiling,
                    rep.max_latency_ms,
                    rep.evidence_cas_root.to_hex()
                );
                if rep.is_consistent()
                    && rep.outcome == BetOutcome::NotFalsified
                    && rep.rate_num == 1
                    && rep.rate_den == 2
                    && rep.total_appends == 10
                    && rep.total_recompiling == 15
                {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            } else {
                // Live FS-1 replay requires both --base and --corpus AND a 30-year complete corpus.
                let base_hex = args
                    .windows(2)
                    .find(|w| w[0] == "--base")
                    .map(|w| w[1].as_str())
                    .unwrap_or("");
                let corpus_hex = args
                    .windows(2)
                    .find(|w| w[0] == "--corpus")
                    .map(|w| w[1].as_str())
                    .unwrap_or("");
                if base_hex.is_empty() || corpus_hex.is_empty() {
                    println!("pending: FS-1 base or 30-year corpus unset");
                    return ExitCode::from(5);
                }
                println!("pending: live FS-1 30-year LCMS/MTBS corpus mirror absent");
                ExitCode::from(5)
            }
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            ExitCode::from(2)
        }
    }
}
