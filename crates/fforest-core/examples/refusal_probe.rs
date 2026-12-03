//! BD-040 e2e probe (`refusal_probe`): exercises `fforest_core::refusal` catalogue envelopes
//! with zero `std::{env,fs,net,time}` capabilities (INV-CX-1).
//! Reads a refusal code (e.g. `110`, `214`, `238`, `218`, `245`, `246`, `244`, `247`, `248`,
//! `304`, `308`, `329`, `330`, `224`) from stdin, emits its canonical P-8 `Refusal` JSON to stdout,
//! and exits with `refusal.exit().0`.
#![forbid(unsafe_code)]

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{from_bytes, to_bytes};
use fforest_core::ids::{Digest32, IdError, RoleId, TypedId, VerbId};
use fforest_core::refusal::{
    ArgName, Locator, Milestone, REF_214, REF_218, REF_224, REF_238, REF_244, REF_245, REF_246,
    REF_247, REF_248, REF_304, REF_308, REF_329, REF_330, Refusal, RegistryRef, StaleRef, VerbKind,
    VerbSpec, VerbTable,
};

fn probe(code: &str) -> Result<Refusal, String> {
    match code {
        "110" => Ok(Refusal::from(IdError::WrongKind {
            expected: "ClaimId".into(),
            actual: "ForecastId".into(),
        })),
        "214" => Refusal::builder_at(REF_214, "claim.head")
            .and_then(|b| {
                b.stale(StaleRef {
                    id: TypedId::new(&format!("C-{}", "11".repeat(32))).expect("valid typed id"),
                    expected: Digest32([0x11; 32]),
                    current: Digest32([0x22; 32]),
                })
            })
            .and_then(|b| b.build())
            .map_err(|e| e.to_string()),
        "218" => Refusal::at(REF_218, "canonical").map_err(|e| e.to_string()),
        "238" => Refusal::at(REF_238, "ledger.head").map_err(|e| e.to_string()),
        "244" => Refusal::at(REF_244, "ensemble.space").map_err(|e| e.to_string()),
        "245" => Refusal::at(REF_245, "ledger.store").map_err(|e| e.to_string()),
        "246" => Refusal::at(REF_246, "determinism.scan").map_err(|e| e.to_string()),
        "247" => Refusal::at(REF_247, "human_act.verify").map_err(|e| e.to_string()),
        "248" => Refusal::at(REF_248, "units.efactor").map_err(|e| e.to_string()),
        "304" => Refusal::at(REF_304, "effect.authority").map_err(|e| e.to_string()),
        "308" => Refusal::at(REF_308, "world.context").map_err(|e| e.to_string()),
        "329" => Refusal::at(REF_329, "effect.replay").map_err(|e| e.to_string()),
        "330" => Refusal::builder_at(REF_330, "effect.execute")
            .and_then(|b| {
                b.role_required(
                    RoleId("human-operator".into()),
                    VerbId("effect execute".into()),
                )
            })
            .and_then(|b| b.build())
            .map_err(|e| e.to_string()),
        "224" => {
            // Exercise forecast register template with four {x} caller placeholders when verb is registered at M1.
            let verbs = VerbTable::new(
                vec![VerbSpec {
                    name: VerbId("forecast register".into()),
                    milestone: Milestone::M1,
                    kind: VerbKind::Prepare,
                    args: ["--question", "--dist", "--rule", "--baseline"]
                        .into_iter()
                        .map(|a| ArgName(a.into()))
                        .collect(),
                }],
                Milestone::M1,
            )
            .map_err(|e| e.to_string())?;
            Refusal::builder_with(
                REF_224,
                Locator::new("forecast.registration").map_err(|e| e.to_string())?,
                RegistryRef("registries/refusals.toml#FFOREST-REF-224".into()),
                &verbs,
            )
            .and_then(|b| b.build())
            .map_err(|e| e.to_string())
        }
        other => Err(format!("unknown refusal_probe code: {other}")),
    }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("refusal_probe: stdin read failed");
        return ExitCode::from(5);
    }
    let code = input.trim();
    match probe(code) {
        Ok(refusal) => {
            let bytes = match to_bytes(&refusal) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("refusal_probe encode error: {e}");
                    return ExitCode::from(8);
                }
            };
            if from_bytes::<Refusal>(&bytes).ok().as_ref() != Some(&refusal) {
                eprintln!("refusal_probe: roundtrip mismatch");
                return ExitCode::from(8);
            }
            println!("{}", String::from_utf8_lossy(&bytes));
            ExitCode::from(refusal.exit().0)
        }
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}
