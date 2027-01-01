#![forbid(unsafe_code)]
//! `GATE-ENV-01` integration harness (`BD-303`, `BD-321`, `B3D-WP-09-17`, `B3D-WP-09-18`,
//! `B3D-WP-09-26`, `B3D-WP-09-64`).
//!
//! Recorded by:
//! `xtask gate record GATE-ENV-01 --bead BD-321 -- cargo test -p fforest-cli --test fuzz_cli`
//!
//! Combines:
//! 1. The 10⁵-case Philox4x32-10 CLI fuzz sweep (`fuzz_cli_no_exit_1`, zero exit 1, canonical
//!    BLAKE3 corpus digest pinned as a gate input).
//! 2. `gate_env`: predicates (a), (b), (c) and all 13 `BD-321` checker unit tests, plus
//!    `FFOREST_GATE_MEASURE` emission when run under `xtask gate record`.

mod gate_env;

use fforest_cli::verbs::generated::{built_verbs, run};
use fforest_core::canonical::{self, Value};
use fforest_core::lift::hash::Blake3;
use fforest_core::lift::philox::philox4x32_10;

/// Frozen 64-bit Philox key for the M1 10⁵-case `GATE-ENV-01` fuzz corpus (`B3D-WP-09-18`).
pub const FUZZ_SEED_KEY: [u32; 2] = [0x4646_454E, 0x5630_3101];
/// Frozen case count (`BD-303` / `BD-321`: 10⁵ Philox cases).
pub const FUZZ_CASE_COUNT: u32 = 100_000;

/// Canonical corpus summary produced by running the 10⁵ Philox cases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzSummary {
    pub cases: u32,
    pub exit_1_count: u32,
    pub ansi_leak_count: u32,
    pub corpus_blake3_hex: String,
    pub seed_hex: String,
}

const FLAG_POOL: [&str; 16] = [
    "--json",
    "--ndjson",
    "--help",
    "-h",
    "--color=never",
    "--color=always",
    "--color=bad",
    "--world=sim:fuzz-1",
    "--world=real:fuzz-1",
    "--world=badworld",
    "--view=card",
    "--view=full",
    "--view=bogus",
    "--limit=0",
    "--cursor=-1",
    "--jsno",
];

const TOKEN_POOL: [&str; 16] = [
    "",
    "--",
    "STAND-1",
    "CLM-1",
    "WRONG-99",
    "forest inventory voi",
    "brief company",
    "triage",
    "capabilities",
    "unknown-verb",
    "\"quoted\"",
    "a\nb",
    "\x1b[31mred\x1b[0m",
    "0",
    "-999999",
    "very_long_token_for_fuzzing_parser_bounds",
];

const ENV_WORLD_POOL: [Option<&str>; 6] = [
    None,
    Some("sim:fuzz"),
    Some("shadow:fuzz"),
    Some("real:fuzz"),
    Some("broken"),
    Some("sim:"),
];

/// Generate one deterministic `(argv, env_world)` case from Philox4x32-10 counter `idx`.
pub fn generate_fuzz_case(idx: u32, verb_names: &[&str]) -> (Vec<String>, Option<&'static str>) {
    let w = philox4x32_10([idx, 0, 0, 1], FUZZ_SEED_KEY);
    let mut argv = Vec::new();
    match w[0] % 5 {
        0 => {
            // Built verb + 0..3 flags/tokens
            let v = verb_names[(w[1] as usize) % verb_names.len()];
            argv.extend(v.split(' ').map(str::to_owned));
            let extra = (w[2] % 4) as usize;
            for k in 0..extra {
                let pick = w[3].wrapping_add((k as u32).wrapping_mul(0x9E37_79B9)) as usize;
                if pick.is_multiple_of(2) {
                    argv.push(FLAG_POOL[pick % FLAG_POOL.len()].to_owned());
                } else {
                    argv.push(TOKEN_POOL[pick % TOKEN_POOL.len()].to_owned());
                }
            }
        }
        1 => {
            // Locked future verb probe (must exit 2 / 322, never 1)
            argv.extend(["forest", "inventory", "voi"].map(str::to_owned));
            if w[1].is_multiple_of(2) {
                argv.push(FLAG_POOL[(w[2] as usize) % FLAG_POOL.len()].to_owned());
            }
        }
        2 => {
            // Global flags before verb
            argv.push(FLAG_POOL[(w[1] as usize) % FLAG_POOL.len()].to_owned());
            argv.push(TOKEN_POOL[(w[2] as usize) % TOKEN_POOL.len()].to_owned());
        }
        3 => {
            // Help / empty / dash-dash edge cases
            if w[1].is_multiple_of(3) {
                argv.push("--help".to_owned());
            } else if w[1] % 3 == 1 {
                argv.push("--".to_owned());
                argv.push(TOKEN_POOL[(w[2] as usize) % TOKEN_POOL.len()].to_owned());
            }
        }
        _ => {
            // Pure adversarial tokens
            let n = 1 + ((w[1] % 3) as usize);
            for k in 0..n {
                let pick = w[2].wrapping_add(k as u32 * 31) as usize;
                argv.push(TOKEN_POOL[pick % TOKEN_POOL.len()].to_owned());
            }
        }
    }
    let env_world = ENV_WORLD_POOL[(w[3] as usize) % ENV_WORLD_POOL.len()];
    (argv, env_world)
}

/// Run `count` Philox cases through the generated `fforest` CLI dispatcher, accumulating a
/// deterministic BLAKE3 corpus digest and checking zero exit-1 and zero stdout ESC leaks.
pub fn run_philox_fuzz_corpus(count: u32) -> FuzzSummary {
    // Exclude verbs that spawn external subprocesses or touch the network/disk so the 10^5
    // parser/dispatcher/envelope sweep stays pure, fast, and deterministic.
    let safe_verbs: Vec<&str> = built_verbs()
        .iter()
        .map(|v| v.name)
        .filter(|name| {
            !name.starts_with("data ")
                && !name.starts_with("substrate ")
                && !name.starts_with("ledger ")
        })
        .collect();
    let verb_names: Vec<&str> = if safe_verbs.is_empty() {
        vec!["claim show", "units cards"]
    } else {
        safe_verbs
    };

    let mut hasher = Blake3::new();
    let mut exit_1_count = 0u32;
    let mut ansi_leak_count = 0u32;

    for idx in 0..count {
        let (argv, env_world) = generate_fuzz_case(idx, &verb_names);
        // Hash canonical case representation into the corpus digest.
        let case_val = Value::Array(vec![
            Value::Array(argv.iter().map(|s| Value::Str(s.clone())).collect()),
            match env_world {
                Some(w) => Value::Str(w.to_owned()),
                None => Value::Null,
            },
        ]);
        let case_bytes = canonical::encode(&case_val).expect("canonical case");
        hasher.update(&(case_bytes.len() as u32).to_le_bytes());
        hasher.update(&case_bytes);

        let out = run(&argv, env_world);
        if out.exit == 1 {
            exit_1_count += 1;
        }
        if out.stdout.contains(&0x1B) {
            ansi_leak_count += 1;
        }
    }

    let digest = hasher.finalize();
    FuzzSummary {
        cases: count,
        exit_1_count,
        ansi_leak_count,
        corpus_blake3_hex: digest.to_hex(),
        seed_hex: format!("{:08x}{:08x}", FUZZ_SEED_KEY[0], FUZZ_SEED_KEY[1]),
    }
}

#[test]
fn fuzz_cli_no_exit_1() {
    let summary = run_philox_fuzz_corpus(FUZZ_CASE_COUNT);
    assert_eq!(summary.cases, FUZZ_CASE_COUNT);
    assert_eq!(
        summary.exit_1_count, 0,
        "INV-SURF-2 violated: exit 1 emitted {} times",
        summary.exit_1_count
    );
    assert_eq!(
        summary.ansi_leak_count, 0,
        "INV-SURF-9 violated: ESC (0x1B) emitted on stdout {} times",
        summary.ansi_leak_count
    );
    assert_eq!(summary.corpus_blake3_hex.len(), 64);

    // Run full GATE-ENV-01 (a)-(c) verification and emit FFOREST_GATE_MEASURE when requested.
    gate_env::run_full_gate_env_check(&summary).expect("GATE-ENV-01 predicates (a)-(c) must pass");
}
