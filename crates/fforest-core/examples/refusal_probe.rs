//! BD-040 e2e probe (`refusal_probe`): exercises `fforest_core::refusal` catalogue envelopes
//! with zero `std::{env,fs,net,time}` capabilities (INV-CX-1).
//! Reads a refusal code (e.g. `110`, `214`, `238`, `218`, `245`, `246`, `244`, `247`, `248`,
//! `304`, `308`, `329`, `330`, `224`) from stdin, emits its canonical P-8 `Refusal` JSON to stdout,
//! and exits with `refusal.exit().0`.
#![forbid(unsafe_code)]

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{Value, encode, from_bytes, obj, to_bytes};
use fforest_core::ids::{Digest32, IdError, RegistryRef, RoleId, TypedId, VerbId};
use fforest_core::refusal::{
    ArgName, Locator, Milestone, REF_214, REF_218, REF_224, REF_238, REF_244, REF_245, REF_246,
    REF_247, REF_248, REF_304, REF_308, REF_329, REF_330, Refusal, StaleRef, VerbKind, VerbSpec,
    VerbTable,
};
use fforest_core::sha256::sha256;

fn probe(code: &str) -> Result<(Refusal, Option<VerbTable>), String> {
    match code {
        "110" => Ok((
            Refusal::from(IdError::WrongKind {
                expected: "ClaimId".into(),
                got: "ForecastId".into(),
            }),
            None,
        )),
        "214" => Refusal::builder_at(REF_214, "claim.head")
            .and_then(|b| {
                b.stale(StaleRef {
                    id: TypedId::new(&format!("C-{}", "11".repeat(32))).expect("valid typed id"),
                    expected: Digest32([0x11; 32]),
                    current: Digest32([0x22; 32]),
                })
            })
            .and_then(|b| b.build())
            .map(|r| (r, None))
            .map_err(|e| e.to_string()),
        "218" => Refusal::at(REF_218, "canonical").map(|r| (r, None)).map_err(|e| e.to_string()),
        "238" => Refusal::at(REF_238, "ledger.head").map(|r| (r, None)).map_err(|e| e.to_string()),
        "244" => Refusal::at(REF_244, "ensemble.space").map(|r| (r, None)).map_err(|e| e.to_string()),
        "245" => Refusal::at(REF_245, "ledger.store").map(|r| (r, None)).map_err(|e| e.to_string()),
        "246" => Refusal::at(REF_246, "determinism.scan").map(|r| (r, None)).map_err(|e| e.to_string()),
        "247" => Refusal::at(REF_247, "human_act.verify").map(|r| (r, None)).map_err(|e| e.to_string()),
        "248" => Refusal::at(REF_248, "units.efactor").map(|r| (r, None)).map_err(|e| e.to_string()),
        "304" => Refusal::at(REF_304, "effect.authority").map(|r| (r, None)).map_err(|e| e.to_string()),
        "308" => Refusal::at(REF_308, "world.context").map(|r| (r, None)).map_err(|e| e.to_string()),
        "329" => Refusal::at(REF_329, "effect.replay").map(|r| (r, None)).map_err(|e| e.to_string()),
        "330" => Refusal::builder_at(REF_330, "effect.execute")
            .and_then(|b| {
                b.role_required(
                    RoleId("human-operator".into()),
                    VerbId("effect execute".into()),
                )
            })
            .and_then(|b| b.build())
            .map(|r| (r, None))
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
            let r = Refusal::builder_with(
                REF_224,
                Locator::new("forecast.registration").map_err(|e| e.to_string())?,
                RegistryRef("registries/refusals.toml#FFOREST-REF-224".into()),
                &verbs,
            )
            .and_then(|b| b.build())
            .map_err(|e| e.to_string())?;
            Ok((r, Some(verbs)))
        }
        other => Err(format!("unknown refusal_probe code: {other}")),
    }
}

fn encode_and_roundtrip(refusal: &Refusal, verbs: Option<&VerbTable>) -> Result<Vec<u8>, String> {
    match verbs {
        Some(v) => {
            let bytes = refusal.to_canonical_with(v).map_err(|e| format!("encode error: {e}"))?;
            if Refusal::from_canonical_with(&bytes, v).ok().as_ref() != Some(refusal) {
                return Err("roundtrip mismatch".into());
            }
            Ok(bytes)
        }
        None => {
            let bytes = to_bytes(refusal).map_err(|e| format!("encode error: {e}"))?;
            if from_bytes::<Refusal>(&bytes).ok().as_ref() != Some(refusal) {
                return Err("roundtrip mismatch".into());
            }
            Ok(bytes)
        }
    }
}

const REFUSALS_TOML: &[u8] = include_bytes!("../../../registries/refusals.toml");

fn run_all() -> ExitCode {
    let reg_sha = sha256(REFUSALS_TOML).to_hex();
    let cases: [(&str, &str, u8, &str, &str); 14] = [
        ("probe_110_exit_2", "110", 2, "\"code\":\"FFOREST-REF-110\"", "exit 2, FFOREST-REF-110"),
        ("probe_214_retryable", "214", 6, "\"retryable\":true", "exit 6, retryable true, stale_refs nonempty"),
        ("probe_238_exit_6", "238", 6, "\"retryable\":false", "exit 6, FFOREST-REF-238 retryable false"),
        ("probe_218_exit_8", "218", 8, "\"code\":\"FFOREST-REF-218\"", "exit 8, FFOREST-REF-218"),
        ("probe_245_exit_5", "245", 5, "\"code\":\"FFOREST-REF-245\"", "exit 5, FFOREST-REF-245"),
        ("probe_246_exit_8", "246", 8, "\"code\":\"FFOREST-REF-246\"", "exit 8, FFOREST-REF-246"),
        ("probe_244_exit_3", "244", 3, "\"code\":\"FFOREST-REF-244\"", "exit 3, FFOREST-REF-244"),
        ("probe_247_exit_7", "247", 7, "\"code\":\"FFOREST-REF-247\"", "exit 7, FFOREST-REF-247"),
        ("probe_248_exit_3", "248", 3, "\"code\":\"FFOREST-REF-248\"", "exit 3, FFOREST-REF-248"),
        ("probe_304_exit_7_null_fix", "304", 7, "\"fix_cmd\":null", "exit 7, FFOREST-REF-304 null fix_cmd at M0"),
        ("probe_308_exit_7_null_fix", "308", 7, "\"fix_cmd\":null", "exit 7, FFOREST-REF-308 null fix_cmd at M0"),
        ("probe_329_exit_7_null_fix", "329", 7, "\"fix_cmd\":null", "exit 7, FFOREST-REF-329 null fix_cmd at M0"),
        ("probe_330_requires_role", "330", 7, "\"Role\":{", "exit 7, FFOREST-REF-330 requires_input Role"),
        ("probe_224_requires_input", "224", 3, "\"--baseline\"", "exit 3, FFOREST-REF-224 four InputNeed::Arg entries"),
    ];
    let mut failed = false;
    for (step, code, want_rc, needle, expected) in cases {
        let (rc, obs, ok) = match probe(code) {
            Ok((refusal, verbs)) => match encode_and_roundtrip(&refusal, verbs.as_ref()) {
                Ok(bytes) => {
                    let text = String::from_utf8_lossy(&bytes).into_owned();
                    let exit = refusal.exit().0;
                    let pass = exit == want_rc && text.contains(needle);
                    (exit, text, pass)
                }
                Err(e) => (8, e, false),
            },
            Err(e) => (2, e, false),
        };
        if !ok {
            failed = true;
        }
        let line = obj([
            ("bead", Value::str("BD-040")),
            ("exit_code", Value::Int(i128::from(rc))),
            ("expected", Value::str(expected)),
            ("input_sha256", Value::str(&reg_sha)),
            ("observed", Value::str(obs)),
            ("step", Value::str(step)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]);
        println!(
            "{}",
            String::from_utf8(encode(&line).expect("encode")).expect("utf8")
        );
    }
    if failed { ExitCode::from(8) } else { ExitCode::SUCCESS }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("refusal_probe: stdin read failed");
        return ExitCode::from(5);
    }
    let code = input.trim();
    if code.is_empty() || code == "all" || code == "--all" {
        return run_all();
    }
    match probe(code) {
        Ok((refusal, verbs)) => match encode_and_roundtrip(&refusal, verbs.as_ref()) {
            Ok(bytes) => {
                println!("{}", String::from_utf8_lossy(&bytes));
                ExitCode::from(refusal.exit().0)
            }
            Err(e) => {
                eprintln!("refusal_probe {e}");
                ExitCode::from(8)
            }
        },
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}
