//! BD-881 E2E probe for `e2e/cal_foil.sh` (`GATE-CAL-01` single-global-posterior foil arm).
//!
//! Steps:
//!   kat_weights  -> exit 0 (cal-foil-kat weights match closed form within 1e-12 rel)
//!   kat_interval -> exit 0 (cal-foil-kat [q10, q90] match closed form within 1e-9 abs)
//!   plan_digest  -> exit 0 (FoilProcedureSpec matches CalRunPlan.foil() & variants differ)
//!   register     -> exit 0 (builds ForecastRecord with {"Interval":{"level":"4/5"}})
//!   tampered_kat -> exit 8 (FFOREST-REF-218 on tampered cal-foil-kat bytes)

use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{
    Digest32, FamilyDigest, InputManifestDigest, LandbaseId, LaneId, MethodEditionId, ModelId,
    Principal, QuestionId, RegionId, ResolverId, SemVer, WorldId, WorldKind,
};
use fforest_core::time::{Days, ForestTime};
use fforest_core::units::{BasisSet, FamilyKind, Interval, MeasurandId, QuantityKind, Ratio};
use fforest_verify::forecast::cal::{CalRunPlan, calibration_suite_digests};
use fforest_verify::forecast::foil::{
    CAL_FOIL_KAT_SHA256, ConjugateNormalFoilInput, FoilProcedureSpec, FoilSlotRecordSpec,
    build_foil_forecast_record, evaluate_conjugate_normal_foil, load_cal_foil_kat,
};
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let kat_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fforest-verify/tests/fixtures/cal_foil/cal_foil_kat.json");
    let kat_bytes = std::fs::read(&kat_path).expect("read cal_foil_kat.json");

    let lb = LandbaseId(Digest32([0x11; 32]));
    let fam = FamilyDigest(Digest32([0x22; 32]));
    let mem = Digest32([0x33; 32]);
    let plan = CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem));

    match step.as_str() {
        "kat_weights" => {
            let kat = load_cal_foil_kat(&kat_bytes, CAL_FOIL_KAT_SHA256).expect("kat");
            let pred = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
                priors: &kat.members,
                obs_var: kat.obs_var,
                data: &kat.data,
                eta: 1.0,
                monitor_alarm_injected: false,
            })
            .expect("eval");
            let rel0 = (pred.members[0].weight - kat.expected_weights[0]).abs()
                / kat.expected_weights[0];
            let rel1 = (pred.members[1].weight - kat.expected_weights[1]).abs()
                / kat.expected_weights[1];
            if rel0 <= kat.tol_weight_rel && rel1 <= kat.tol_weight_rel {
                println!(
                    "{{\"ok\":true,\"step\":\"kat_weights\",\"w0\":{:.15},\"w1\":{:.15},\"ka_row\":\"{}\"}}",
                    pred.members[0].weight,
                    pred.members[1].weight,
                    kat.ka_row_digest.to_hex()
                );
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "kat_interval" => {
            let kat = load_cal_foil_kat(&kat_bytes, CAL_FOIL_KAT_SHA256).expect("kat");
            let pred = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
                priors: &kat.members,
                obs_var: kat.obs_var,
                data: &kat.data,
                eta: 1.0,
                monitor_alarm_injected: false,
            })
            .expect("eval");
            if (pred.q10 - kat.expected_q10).abs() <= kat.tol_quantile_abs
                && (pred.q90 - kat.expected_q90).abs() <= kat.tol_quantile_abs
            {
                println!(
                    "{{\"ok\":true,\"step\":\"kat_interval\",\"q10\":{:.12},\"q90\":{:.12}}}",
                    pred.q10, pred.q90
                );
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "plan_digest" => {
            let spec = FoilProcedureSpec::canonical_v1(plan.members(), Digest32([0x44; 32]));
            let mut tempered = spec.clone();
            tempered.eta = Ratio::new(9, 10).expect("9/10");
            if spec.matches_plan(&plan) && spec.procedure_digest() != tempered.procedure_digest() {
                println!(
                    "{{\"ok\":true,\"step\":\"plan_digest\",\"procedure\":\"{}\"}}",
                    spec.procedure_digest().to_hex()
                );
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "register" => {
            let kat = load_cal_foil_kat(&kat_bytes, CAL_FOIL_KAT_SHA256).expect("kat");
            let pred = evaluate_conjugate_normal_foil(&ConjugateNormalFoilInput {
                priors: &kat.members,
                obs_var: kat.obs_var,
                data: &kat.data,
                eta: 1.0,
                monitor_alarm_injected: false,
            })
            .expect("eval");
            let spec = FoilProcedureSpec::canonical_v1(plan.members(), Digest32([0x44; 32]));
            let iv = Interval::new(
                ForestTime::from_micros(100),
                ForestTime::from_micros(200),
            )
            .expect("iv");
            let rec = build_foil_forecast_record(&FoilSlotRecordSpec {
                question: QuestionId(Digest32([0x55; 32])),
                estimand: MeasurandId::new(
                    QuantityKind::Volume,
                    MethodEditionId::new("pine.sawtimber.stumpage").expect("method"),
                    BasisSet::new(),
                )
                .expect("measurand"),
                support: Support {
                    landbase: None,
                    space: SpatialSupport::Region(RegionId::new("tx-east").expect("r")),
                    time: TemporalSupport::Span(iv),
                    cluster: None,
                },
                family: FamilyKind::World,
                lane: LaneId::new("sim.cal01.stumpage").expect("l"),
                region: RegionId::new("tx-east").expect("r"),
                horizon: Days(365),
                resolver: ResolverId::new("sim.cal01.stumpage").expect("res"),
                info_set: InputManifestDigest(Digest32([0x44; 32])),
                window: iv,
                author: Principal::Model {
                    id: ModelId::new("foil-v1").expect("m"),
                    version: SemVer {
                        major: 1,
                        minor: 0,
                        patch: 0,
                    },
                },
                world: WorldKind::Sim {
                    world: WorldId(Digest32([0x66; 32])),
                    truth: fforest_core::ids::TruthCommitment::new(
                        FamilyDigest(Digest32([0x67; 32])),
                        Digest32([0x68; 32]),
                        vec![],
                        fforest_core::ids::HostId::new("sim-foil").expect("host"),
                    )
                    .expect("truth"),
                },
                procedure: spec,
                q10: pred.q10,
                q90: pred.q90,
            })
            .expect("rec");
            let scoring_p8 =
                String::from_utf8(canonical::encode(&rec.scoring.to_value()).expect("p8"))
                    .expect("utf8");
            println!(
                "{{\"ok\":true,\"step\":\"register\",\"scoring\":{scoring_p8}}}"
            );
            ExitCode::SUCCESS
        }
        "tampered_kat" => {
            let mut bad = kat_bytes;
            bad[5] ^= 0x01;
            match load_cal_foil_kat(&bad, CAL_FOIL_KAT_SHA256) {
                Ok(_) => ExitCode::from(1),
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"step\":\"tampered_kat\",\"refusal\":\"{}\",\"exit\":{}}}",
                        e.code(),
                        e.exit().0
                    );
                    ExitCode::from(e.exit().0)
                }
            }
        }
        _ => {
            eprintln!("unknown step: {step}");
            ExitCode::from(2)
        }
    }
}
