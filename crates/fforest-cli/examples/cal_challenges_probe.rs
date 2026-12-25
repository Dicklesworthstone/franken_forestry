#![forbid(unsafe_code)]
//! CLI probe backing `e2e/cal_challenges.sh` (`BD-882`, §10.9 `GATE-CAL` challenges & targets).

use std::path::PathBuf;
use std::process::ExitCode;

use fforest_core::units::Ratio;
use fforest_gym::r#gen::cal_challenges::{
    CAL_TWO_MILL_KAT_SHA256, CalChallenge, CalTarget, ChallengeLegInput, SealedTargetStore,
    TargetAccessRole, UsdMoneyCtx, load_cal_two_mill_kat, simulate_challenge_leg,
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let step = args.first().map(String::as_str).unwrap_or("");
    let kat_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../fforest-gym/tests/fixtures/cal_two_mill/cal_two_mill_kat.json");
    let bytes = std::fs::read(&kat_path).expect("read cal_two_mill_kat.json");
    let ctx = UsdMoneyCtx::new().expect("usd ctx");
    let kat = load_cal_two_mill_kat(&bytes, CAL_TWO_MILL_KAT_SHA256, &ctx).expect("kat");

    match step {
        "mortality" => {
            let mut store = SealedTargetStore::default();
            let rows = simulate_challenge_leg(
                &ChallengeLegInput {
                    world_tag: "mort",
                    challenge: CalChallenge::Mortality {
                        hazard: Ratio::new(2, 1).expect("2/1"),
                    },
                    target: CalTarget::MortalityVolume,
                    slots: kat.slots,
                    onset_period: kat.onset_period,
                    stands: &kat.stands,
                    mills: &kat.mills,
                    arcs: &kat.arcs,
                },
                &ctx,
                &mut store,
            )
            .expect("mort");
            let cum_pre: f64 = rows[0..12].iter().map(|r| r.truth_hazard).sum();
            let cum_post: f64 = rows[12..24].iter().map(|r| r.truth_hazard).sum();
            let ratio = cum_post / cum_pre;
            let ok = (ratio - 2.0).abs() < 1e-12;
            println!("{{\"ok\":{ok},\"cum_hazard_ratio\":{ratio:.12}}}");
            ExitCode::from(if ok { 0 } else { 8 })
        }
        "haul_shock" => {
            let mut store = SealedTargetStore::default();
            let rows = simulate_challenge_leg(
                &ChallengeLegInput {
                    world_tag: "haul",
                    challenge: CalChallenge::HaulShock {
                        cost: Ratio::new(5, 4).expect("5/4"),
                    },
                    target: CalTarget::Stumpage,
                    slots: kat.slots,
                    onset_period: kat.onset_period,
                    stands: &kat.stands,
                    mills: &kat.mills,
                    arcs: &kat.arcs,
                },
                &ctx,
                &mut store,
            )
            .expect("haul");
            let pre = rows[0].exact_cents.unwrap_or(-1);
            let post = rows[12].exact_cents.unwrap_or(-1);
            let ok = pre == kat.expected_unshifted_cents && post == kat.expected_haul_shock_cents;
            println!("{{\"ok\":{ok},\"pre_cents\":{pre},\"post_cents\":{post}}}");
            ExitCode::from(if ok { 0 } else { 8 })
        }
        "mill_closure" => {
            let mut store = SealedTargetStore::default();
            let rows = simulate_challenge_leg(
                &ChallengeLegInput {
                    world_tag: "close",
                    challenge: CalChallenge::MillClosure,
                    target: CalTarget::Stumpage,
                    slots: kat.slots,
                    onset_period: kat.onset_period,
                    stands: &kat.stands,
                    mills: &kat.mills,
                    arcs: &kat.arcs,
                },
                &ctx,
                &mut store,
            )
            .expect("close");
            let pre = rows[11].exact_cents.unwrap_or(-1);
            let post = rows[12].exact_cents.unwrap_or(-1);
            let closed = rows[12]
                .closed_node
                .as_ref()
                .map_or("", |n| n.as_str());
            let ok = pre == kat.expected_unshifted_cents
                && post == kat.expected_mill_closure_cents
                && closed == "mill-alpha";
            println!(
                "{{\"ok\":{ok},\"closed_node\":\"{closed}\",\"pre_cents\":{pre},\"post_cents\":{post}}}"
            );
            ExitCode::from(if ok { 0 } else { 8 })
        }
        "sealed_read" => {
            let mut store = SealedTargetStore::default();
            let _ = simulate_challenge_leg(
                &ChallengeLegInput {
                    world_tag: "seal",
                    challenge: CalChallenge::MillClosure,
                    target: CalTarget::Stumpage,
                    slots: kat.slots,
                    onset_period: kat.onset_period,
                    stands: &kat.stands,
                    mills: &kat.mills,
                    arcs: &kat.arcs,
                },
                &ctx,
                &mut store,
            )
            .expect("seal");
            let sealer_cents = store
                .read(TargetAccessRole::Sealer, "seal", 13)
                .expect("sealer")
                .exact_cents
                .unwrap_or(-1);
            let agent_code = store
                .read(TargetAccessRole::Agent, "seal", 13)
                .expect_err("agent 601")
                .code
                .0;
            let ok = sealer_cents == kat.expected_mill_closure_cents && agent_code == 601;
            println!("{{\"ok\":{ok},\"sealer_cents\":{sealer_cents},\"agent_refusal\":{agent_code}}}");
            ExitCode::from(if ok { 0 } else { 8 })
        }
        _ => {
            eprintln!("unknown step: {step}");
            ExitCode::from(2)
        }
    }
}
