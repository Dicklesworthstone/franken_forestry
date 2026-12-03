//! BD-813 e2e probe (`ratify_probe`): exercises `fforest_core::authz::ratify` (FMT-RATIFY-1)
//! with zero `std::{env,fs,net,time}` capabilities (INV-CX-1).
#![forbid(unsafe_code)]

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::authz::{
    FMT_RATIFY_DOMAIN, FMT_RATIFY_PLAN_LINE_DOMAIN, PlanDigest, PlanLineRef, Ratification,
};
use fforest_core::canonical::{Canonical, Value, encode, from_bytes, obj, to_bytes};
use fforest_core::ids::Digest32;
use fforest_core::refusal::RefusalCode;
use fforest_core::sha256::sha256;

const GOLDEN_NULL: &[u8] = include_bytes!("../tests/golden/authz/ratify/ratification_null.json");
const GOLDEN_WIT: &[u8] = include_bytes!("../tests/golden/authz/ratify/ratification_witness.json");

const ALL_STEPS: [&str; 10] = [
    "ratification_null_golden",
    "ratification_witness_golden",
    "mutation_plan_changes_digest",
    "mutation_version_changes_digest",
    "mutation_roots_order_changes_digest",
    "plan_line_ref_golden",
    "plan_line_ref_mutations",
    "plan_line_ref_context_distinct",
    "cli_parse_render_ok",
    "cli_malformed_refuses_110",
];

fn run_step(step: &str) -> (u8, Vec<u8>, String, String, bool) {
    let hex = "11".repeat(32);
    match step {
        "ratification_null_golden" => {
            let r: Ratification = from_bytes(GOLDEN_NULL).expect("decode null golden");
            let re = to_bytes(&r).expect("encode");
            let d = r.digest().expect("digest");
            let ok = re == GOLDEN_NULL && d == Digest32::derive(FMT_RATIFY_DOMAIN, GOLDEN_NULL);
            (0, GOLDEN_NULL.to_vec(), "roundtrip=true".into(), format!("roundtrip={ok} digest={}", d.to_hex()), ok)
        }
        "ratification_witness_golden" => {
            let r: Ratification = from_bytes(GOLDEN_WIT).expect("decode wit golden");
            let re = to_bytes(&r).expect("encode");
            let d = r.digest().expect("digest");
            let ok = re == GOLDEN_WIT && d == Digest32::derive(FMT_RATIFY_DOMAIN, GOLDEN_WIT);
            (0, GOLDEN_WIT.to_vec(), "roundtrip=true".into(), format!("roundtrip={ok} digest={}", d.to_hex()), ok)
        }
        "mutation_plan_changes_digest" => {
            let a: Ratification = from_bytes(GOLDEN_NULL).unwrap();
            let mut b = a.clone();
            b.plan = PlanDigest(Digest32([0xbb; 32]));
            let ok = a.digest().unwrap() != b.digest().unwrap();
            (0, GOLDEN_NULL.to_vec(), "changed=true".into(), format!("changed={ok}"), ok)
        }
        "mutation_version_changes_digest" => {
            let a: Ratification = from_bytes(GOLDEN_NULL).unwrap();
            let mut b = a.clone();
            b.version += 1;
            let ok = a.digest().unwrap() != b.digest().unwrap();
            (0, GOLDEN_NULL.to_vec(), "changed=true".into(), format!("changed={ok}"), ok)
        }
        "mutation_roots_order_changes_digest" => {
            let a: Ratification = from_bytes(GOLDEN_NULL).unwrap();
            let mut b = a.clone();
            b.roots.reverse();
            let ok = to_bytes(&a).unwrap() != to_bytes(&b).unwrap()
                && a.digest().unwrap() != b.digest().unwrap();
            (0, GOLDEN_NULL.to_vec(), "changed=true".into(), format!("changed={ok}"), ok)
        }
        "plan_line_ref_golden" => {
            let cli = format!("{hex}@3#L-0007");
            let plr = PlanLineRef::parse_cli(&cli).unwrap();
            let bytes = to_bytes(&plr).unwrap();
            let want = format!("{{\"line\":\"L-0007\",\"plan\":\"{hex}\",\"version\":3}}");
            let ok = String::from_utf8_lossy(&bytes) == want
                && from_bytes::<PlanLineRef>(&bytes).unwrap() == plr
                && plr.digest().unwrap() == Digest32::derive(FMT_RATIFY_PLAN_LINE_DOMAIN, &bytes);
            (0, bytes, "plan_line_golden=true".into(), format!("plan_line_golden={ok} digest={}", plr.digest().unwrap().to_hex()), ok)
        }
        "plan_line_ref_mutations" => {
            let a = PlanLineRef::parse_cli(&format!("{hex}@3#L-0007")).unwrap().digest().unwrap();
            let b = PlanLineRef::parse_cli(&format!("{}@3#L-0007", "22".repeat(32))).unwrap().digest().unwrap();
            let c = PlanLineRef::parse_cli(&format!("{hex}@4#L-0007")).unwrap().digest().unwrap();
            let d = PlanLineRef::parse_cli(&format!("{hex}@3#L-0008")).unwrap().digest().unwrap();
            let ok = a != b && a != c && a != d;
            (0, cli_bytes(&hex), "all_distinct=true".into(), format!("all_distinct={ok}"), ok)
        }
        "plan_line_ref_context_distinct" => {
            let plr = PlanLineRef::parse_cli(&format!("{hex}@3#L-0007")).unwrap();
            let bytes = to_bytes(&plr).unwrap();
            let ok = Digest32::derive(FMT_RATIFY_DOMAIN, &bytes)
                != Digest32::derive(FMT_RATIFY_PLAN_LINE_DOMAIN, &bytes);
            (0, bytes, "contexts_distinct=true".into(), format!("contexts_distinct={ok}"), ok)
        }
        "cli_parse_render_ok" => {
            let cli = format!("{hex}@3#L-0007");
            let ok = PlanLineRef::parse_cli(&cli).map(|p| p.render_cli()) == Ok(cli.clone());
            (0, cli.into_bytes(), "roundtrip=true".into(), format!("roundtrip={ok}"), ok)
        }
        "cli_malformed_refuses_110" => {
            let bads = [
                format!("{hex}@03#L-0007"),
                format!("{hex}@-1#L-0007"),
                format!("{hex}@4294967296#L-0007"),
                format!("{hex}@3L-0007"),
                format!("{hex}@3#"),
                format!("{hex}@3#L-\n0007"),
            ];
            let ok = bads
                .iter()
                .all(|b| PlanLineRef::parse_cli(b).err().map(|e| e.code()) == Some(RefusalCode(110)));
            (2, b"malformed_cli_cases".to_vec(), "all_110=true".into(), format!("all_110={ok}"), ok)
        }
        other => (2, other.as_bytes().to_vec(), "known step".into(), format!("unknown step: {other}"), false),
    }
}

fn cli_bytes(hex: &str) -> Vec<u8> {
    format!("{hex}@3#L-0007").into_bytes()
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("ratify_probe: stdin read failed");
        return ExitCode::from(5);
    }
    let trimmed = input.trim();
    let steps: Vec<&str> = if trimmed.is_empty() || trimmed == "all" || trimmed == "--all" {
        ALL_STEPS.to_vec()
    } else {
        vec![trimmed]
    };
    let mut failed = false;
    for step in steps {
        let (exit_code, raw_in, expected, observed, ok) = run_step(step);
        if !ok {
            failed = true;
        }
        let line = obj([
            ("bead", Value::str("BD-813")),
            ("exit_code", exit_code.to_value()),
            ("expected", Value::str(expected)),
            ("input_sha256", Value::str(sha256(&raw_in).to_hex())),
            ("observed", Value::str(observed)),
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
