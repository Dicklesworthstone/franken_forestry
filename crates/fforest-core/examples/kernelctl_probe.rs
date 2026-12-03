//! BD-041 e2e probe (`kernelctl_probe`): exercises `fforest_core::{kernelctl,rand}`
//! with zero `std::{env,fs,net,time}` capabilities (INV-CX-1).
//! Supports single-step stdin or empty/`all` batch mode emitting 11 canonical P-8 NDJSON lines.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{Canonical, Value, encode, obj};
use fforest_core::ids::{Digest32, RealizationIdx, RealizationSpaceId};
use fforest_core::kernelctl::{
    CancelProbe, DeterminismClass, Kernel, KernelCtl, KernelStop, MathPath, NeverCancel,
    WorkBudget, draw_key, math_path,
};
use fforest_core::rand::{DrawIdentity, DrawLink, PhiloxKey, draw, seed_root};
use fforest_core::refusal::{ExitCode as RefExitCode, REF_110, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;

const ALL_STEPS: [&str; 11] = [
    "l03_fixed_counter",
    "identity_bytes_per_link_tag",
    "identity_first_draw",
    "draw_key_golden",
    "seed_root_golden",
    "math_path_bitwise_portable_det",
    "cancel_no_partial",
    "budget_stop_next_step",
    "replicates_fixed_order",
    "kernel_stop_from_refusal",
    "class_spelling",
];

fn sample_identity(link: DrawLink) -> DrawIdentity {
    DrawIdentity {
        space: RealizationSpaceId(Digest32([0x11; 32])),
        r: RealizationIdx(0x0403_0201),
        family: "hazard".into(),
        member: "fire-v1".into(),
        entity: "stand-42".into(),
        link,
    }
}

struct FlipAt {
    polls: Cell<u64>,
    at: u64,
}

impl CancelProbe for FlipAt {
    fn requested(&self) -> bool {
        let p = self.polls.get() + 1;
        self.polls.set(p);
        p > self.at
    }
}

struct StepKernel;

impl Kernel for StepKernel {
    type Input = u64;
    type Out = u64;

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<u64, KernelStop> {
        let mut meter = ctl.meter();
        let mut acc = 0u64;
        for _ in 0..*steps {
            meter.step_stand_years(1)?;
            acc += 1;
        }
        meter.checkpoint()?;
        Ok(acc)
    }
}

fn run_step(step: &str) -> (u8, String, String, bool) {
    match step {
        "l03_fixed_counter" => {
            let zero = PhiloxKey {
                seed: 0,
                kernel: 0,
                tile: 0,
            };
            let got = draw(&zero, 0);
            let want = [0x6627_e8d5, 0xe169_c58d, 0xbc57_ac4c, 0x9b00_dbd8];
            (0, format!("{want:08x?}"), format!("{got:08x?}"), got == want)
        }
        "identity_bytes_per_link_tag" => {
            let b_none = sample_identity(DrawLink::None).canonical_bytes().unwrap();
            let b_event = sample_identity(DrawLink::Event(Digest32([0x22; 32])))
                .canonical_bytes()
                .unwrap();
            let b_occ = sample_identity(DrawLink::Occurrence(Digest32([0x22; 32])))
                .canonical_bytes()
                .unwrap();
            let ok = *b_none.last().unwrap() == 0
                && b_event[b_event.len() - 33] == 1
                && b_occ[b_occ.len() - 33] == 2
                && b_event.len() == b_none.len() + 32
                && b_occ.len() == b_none.len() + 32;
            (
                0,
                "tags=(0,1,2) delta_len=32".into(),
                format!(
                    "tags=({},{},{}) lens=({},{},{})",
                    b_none.last().unwrap(),
                    b_event[b_event.len() - 33],
                    b_occ[b_occ.len() - 33],
                    b_none.len(),
                    b_event.len(),
                    b_occ.len()
                ),
                ok,
            )
        }
        "identity_first_draw" => {
            let key = PhiloxKey::derive(&sample_identity(DrawLink::Event(Digest32([0x22; 32]))), 7)
                .unwrap();
            let got = draw(&key, 0);
            let want = [0x44fe_3a76, 0x5469_4fb3, 0xfed6_5bf5, 0x459a_f667];
            (0, format!("{want:08x?}"), format!("{got:08x?}"), got == want)
        }
        "draw_key_golden" => {
            let rep = seed_root("kernel-control-fixture/v1", 7).1;
            let id_key = PhiloxKey::derive(&sample_identity(DrawLink::None), 42).unwrap();
            let k1 = draw_key(&rep, &id_key);
            let rep2 = seed_root("kernel-control-fixture/another", 7).1;
            let k2 = draw_key(&rep2, &id_key);
            let ok = k1.kernel == 42 && k1.key12() != id_key.key12() && k1 != k2;
            (
                0,
                "kernel=42 distinct_from_identity_and_rep2".into(),
                format!("kernel={} seed={:#018x} tile={:#010x}", k1.kernel, k1.seed, k1.tile),
                ok,
            )
        }
        "seed_root_golden" => {
            let (digest, key) = seed_root("GATE-GROW-RECOVER-01/v1", 11);
            let want_hex = "40a2e02e1a855d2ff01d6b58e28bddca4afc7ebe56645d0e9fd375641d42aec8";
            let ok = digest.to_hex() == want_hex
                && key.seed == 0x2f5d_851a_2ee0_a240
                && key.tile == 0x586b_1df0
                && key.kernel == 11;
            (0, want_hex.into(), digest.to_hex(), ok)
        }
        "math_path_bitwise_portable_det" => {
            let a = math_path(DeterminismClass::BitwisePortable, true);
            let b = math_path(DeterminismClass::Exact, true);
            let c = math_path(DeterminismClass::DeterministicPerIsa, true);
            let d = math_path(DeterminismClass::DeterministicPerIsa, false);
            let ok = a == MathPath::Det && b == MathPath::Det && c == MathPath::Isa && d == MathPath::Det;
            (0, "Det,Det,Isa,Det".into(), format!("{a:?},{b:?},{c:?},{d:?}"), ok)
        }
        "cancel_no_partial" => {
            let probe = FlipAt {
                polls: Cell::new(0),
                at: 37,
            };
            let ctl = KernelCtl {
                seed: seed_root("bd041/cancel", 1).1,
                now: ForestTime::EPOCH,
                budget: WorkBudget {
                    stand_years: 100,
                    solver_iters: 0,
                },
                determinism: DeterminismClass::BitwisePortable,
                cancel: &probe,
            };
            let res = StepKernel.run(&ctl, &100);
            let ok = res == Err(KernelStop::Cancelled { at_step: 37 });
            (
                4,
                "Err(Cancelled { at_step: 37 })".into(),
                format!("{res:?}"),
                ok,
            )
        }
        "budget_stop_next_step" => {
            let ctl = KernelCtl {
                seed: seed_root("bd041/budget", 1).1,
                now: ForestTime::EPOCH,
                budget: WorkBudget {
                    stand_years: 10,
                    solver_iters: 0,
                },
                determinism: DeterminismClass::BitwisePortable,
                cancel: &NeverCancel,
            };
            let mut meter = ctl.meter();
            let _ = meter.step_stand_years(3);
            let _ = meter.step_stand_years(3);
            let _ = meter.step_stand_years(3);
            let stop = meter.step_stand_years(3);
            let ok = stop == Err(KernelStop::BudgetExhausted { at_step: 3 });
            (
                4,
                "Err(BudgetExhausted { at_step: 3 })".into(),
                format!("{stop:?}"),
                ok,
            )
        }
        "replicates_fixed_order" => {
            let mut done = Vec::new();
            let mut stop: Option<KernelStop> = None;
            for r in 0u32..8 {
                let cancelled = r >= 5;
                let probe = FlipAt {
                    polls: Cell::new(0),
                    at: if cancelled { 0 } else { 100 },
                };
                let ctl = KernelCtl {
                    seed: seed_root("bd041/seq", r).1,
                    now: ForestTime::EPOCH,
                    budget: WorkBudget {
                        stand_years: 2,
                        solver_iters: 0,
                    },
                    determinism: DeterminismClass::BitwisePortable,
                    cancel: &probe,
                };
                match StepKernel.run(&ctl, &1) {
                    Ok(_) => done.push(r),
                    Err(s) => {
                        stop = Some(s);
                        break;
                    }
                }
            }
            let exit = stop.as_ref().map_or(0, |s| s.exit().0);
            let ok = done == vec![0, 1, 2, 3, 4]
                && matches!(stop, Some(KernelStop::Cancelled { at_step: 0 }))
                && exit == 4;
            (
                exit,
                "done=[0, 1, 2, 3, 4] exit=4".into(),
                format!("done={done:?} exit={exit}"),
                ok,
            )
        }
        "kernel_stop_from_refusal" => {
            let r = Refusal::at(REF_110, "kernelctl.probe").unwrap();
            let stop = KernelStop::from(r);
            let ok = stop.exit() == RefExitCode(2);
            (
                stop.exit().0,
                "exit=2".into(),
                format!("exit={}", stop.exit().0),
                ok,
            )
        }
        "class_spelling" => {
            let all = [
                DeterminismClass::Exact,
                DeterminismClass::BitwisePortable,
                DeterminismClass::DeterministicPerIsa,
                DeterminismClass::ThreadVariant,
            ];
            let ok = all
                .iter()
                .all(|&c| DeterminismClass::from_name(c.name()) == Some(c))
                && DeterminismClass::from_name("bitwiseportable").is_none()
                && DeterminismClass::from_name("").is_none();
            (
                0,
                "Exact,BitwisePortable,DeterministicPerIsa,ThreadVariant".into(),
                all.iter().map(|c| c.name()).collect::<Vec<_>>().join(","),
                ok,
            )
        }
        other => (2, "known step".into(), format!("unknown step: {other}"), false),
    }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("kernelctl_probe: stdin read failed");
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
        let (exit_code, expected, observed, ok) = run_step(step);
        if !ok {
            failed = true;
        }
        let line = obj([
            ("bead", Value::str("BD-041")),
            ("exit_code", exit_code.to_value()),
            ("expected", Value::str(expected)),
            ("input_sha256", Value::str(sha256(step.as_bytes()).to_hex())),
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
