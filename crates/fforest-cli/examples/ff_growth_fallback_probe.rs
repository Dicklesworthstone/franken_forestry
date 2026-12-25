#![forbid(unsafe_code)]
//! CLI probe backing `e2e/ff_growth_fallback.sh` (`BD-847`, `KILL-FF-GROWTH` fallback).

use std::process::ExitCode;

use fforest_core::ids::{Digest32, GrowthFamilyId, SourceRef, SupportRef};
use fforest_core::sha256::sha256;
use fforest_growth::families::ff_fallback::{
    FallbackFamilyBundle, ff_growth_fallback_select, fit_ff_growth_fallback,
    planted_gulf_south_training_fixture,
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let step = args.first().map(String::as_str).unwrap_or("");
    let (corpus, manifest) = planted_gulf_south_training_fixture();
    let source = SourceRef(Digest32::derive("bd847/source", b"usfs-fiadb-gulf-south"));
    let support = SupportRef(Digest32::derive("bd847/support", b"gulf-south-2025"));
    let corpus_sha = sha256(&corpus.to_p8().expect("corpus p8")).to_hex();

    match step {
        "fit" => match fit_ff_growth_fallback(&corpus, &manifest, source, support) {
            Ok(outcome) => {
                let bundle = outcome.bundle.expect("converged");
                println!(
                    "{{\"ok\":true,\"corpus_sha256\":\"{}\",\"family_id\":\"{}\",\"members\":{}}}",
                    corpus_sha,
                    bundle.family.id.0.to_hex(),
                    bundle.members.len()
                );
                ExitCode::from(0)
            }
            Err(err) => {
                eprintln!("{err}");
                ExitCode::from(err.exit().0)
            }
        },
        "golden_round_trip" => {
            let bundle = fit_ff_growth_fallback(&corpus, &manifest, source, support)
                .expect("fit")
                .bundle
                .expect("converged");
            let bytes = bundle.to_p8().expect("encode");
            let decoded = FallbackFamilyBundle::from_p8(&bytes).expect("decode");
            let re_bytes = decoded.to_p8().expect("re-encode");
            let identical = bytes == re_bytes && decoded.family.compute_id() == decoded.family.id;
            println!(
                "{{\"ok\":{},\"corpus_sha256\":\"{}\",\"family_id\":\"{}\",\"bytes\":{}}}",
                identical,
                corpus_sha,
                decoded.family.id.0.to_hex(),
                bytes.len()
            );
            ExitCode::from(if identical { 0 } else { 8 })
        }
        "select" => {
            let bundle = fit_ff_growth_fallback(&corpus, &manifest, source, support)
                .expect("fit")
                .bundle
                .expect("converged");
            let current = GrowthFamilyId(Digest32([0x11; 32]));
            let fallback = bundle.family.id;
            let unfired = ff_growth_fallback_select(false, current, fallback);
            let fired = ff_growth_fallback_select(true, current, fallback);
            let ok = unfired == current && fired == fallback;
            println!(
                "{{\"ok\":{},\"corpus_sha256\":\"{}\",\"unfired\":\"{}\",\"fired\":\"{}\"}}",
                ok,
                corpus_sha,
                unfired.0.to_hex(),
                fired.0.to_hex()
            );
            ExitCode::from(if ok { 0 } else { 8 })
        }
        "holdout_717" => {
            let mut tainted = corpus.clone();
            tainted.pairs[0].lineage = manifest.entries[0].lineage;
            match fit_ff_growth_fallback(&tainted, &manifest, source, support) {
                Ok(_) => {
                    eprintln!("unexpected success on holdout lineage");
                    ExitCode::from(8)
                }
                Err(err) => {
                    println!(
                        "{{\"ok\":true,\"corpus_sha256\":\"{}\",\"refusal\":{},\"exit\":{}}}",
                        corpus_sha,
                        err.code().0,
                        err.exit().0
                    );
                    ExitCode::from(err.exit().0)
                }
            }
        }
        _ => {
            eprintln!("unknown step: {step}");
            ExitCode::from(2)
        }
    }
}
