#![forbid(unsafe_code)]
//! BD-075 INV-CX-3 fixed-order determinism across 1, 2, 4 and 8 workers over 100 replicates,
//! non-associative reduction order verification, crate-local no-`HashMap` check, and P-8
//! spawn-cost benchmark record schema verification.

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::kernelctl::{
    DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget, draw_key,
};
use fforest_core::rand::{PhiloxKey, draw_u64};
use fforest_core::time::ForestTime;
use fforest_runtime::{ReplicateId, ReplicatePlan, Runtime, run_replicates};
use std::fs;
use std::path::Path;

const SEED_ROOT: PhiloxKey = PhiloxKey {
    seed: 0x0123_4567_89ab_cdef,
    kernel: 0x1020_3040,
    tile: 0x5566_7788,
};

const REPLICATES: u32 = 100;
const WORKER_COUNTS: [usize; 4] = [1, 2, 4, 8];
const REPEATS: usize = 5;

fn make_plan() -> ReplicatePlan {
    ReplicatePlan {
        replicates: (0..REPLICATES).map(ReplicateId).collect(),
        seed_root: SEED_ROOT,
        budget_each: WorkBudget {
            stand_years: 0,
            solver_iters: 16,
        },
        now: ForestTime::from_micros(1_700_000_000_000_000),
        class: DeterminismClass::BitwisePortable,
    }
}

#[derive(Clone)]
struct ToyKernel;

#[derive(Clone, Debug, Eq, PartialEq)]
struct ToyOut {
    seed: PhiloxKey,
    now: ForestTime,
    class: DeterminismClass,
    sum: u128,
}

impl Kernel for ToyKernel {
    type Input = u64;
    type Out = ToyOut;

    fn run(&self, ctl: &KernelCtl<'_>, steps: &u64) -> Result<ToyOut, KernelStop> {
        let identity = PhiloxKey {
            seed: 123,
            kernel: 7,
            tile: 456,
        };
        let key = draw_key(&ctl.seed, &identity);
        let mut meter = ctl.meter();
        let mut sum = 0_u128;
        for i in 0..*steps {
            meter.step_solver_iters(1)?;
            sum += u128::from(draw_u64(&key, i));
        }
        meter.checkpoint()?;
        Ok(ToyOut {
            seed: ctl.seed,
            now: ctl.now,
            class: ctl.determinism,
            sum,
        })
    }
}

/// Non-associative `f64` kernel whose values span 16 orders of magnitude so any reduction
/// order other than ascending `ReplicateId` yields a different IEEE-754 bit pattern.
#[derive(Clone)]
struct NonAssociativeKernel;

impl Kernel for NonAssociativeKernel {
    type Input = ();
    type Out = f64;

    fn run(&self, ctl: &KernelCtl<'_>, _input: &()) -> Result<f64, KernelStop> {
        let mut meter = ctl.meter();
        meter.step_solver_iters(1)?;
        let identity = PhiloxKey {
            seed: 99,
            kernel: 3,
            tile: 77,
        };
        let key = draw_key(&ctl.seed, &identity);
        let raw = draw_u64(&key, 0);
        // Mix huge positive, huge negative, and tiny unit terms deterministically per replicate.
        let value = match raw % 4 {
            0 => 1.0e16_f64,
            1 => -1.0e16_f64,
            2 => 1.0_f64 + f64::from((raw & 0xff) as u8) * 1.0e-3_f64,
            _ => -0.5_f64 - f64::from((raw & 0xff) as u8) * 1.0e-4_f64,
        };
        meter.checkpoint()?;
        Ok(value)
    }
}

fn digest_outputs(out: &[(ReplicateId, ToyOut)]) -> Digest32 {
    let rows: Vec<Value> = out
        .iter()
        .map(|(id, o)| {
            obj([
                ("id", Value::Int(i128::from(id.0))),
                ("now", Value::Int(i128::from(o.now.as_micros()))),
                ("seed", Value::Int(i128::from(o.seed.seed))),
                ("sum", Value::Str(o.sum.to_string())),
                ("tile", Value::Int(i128::from(o.seed.tile))),
            ])
        })
        .collect();
    let bytes = canonical::encode(&Value::Array(rows)).expect("P-8 encode");
    Digest32::derive("FFOREST-FIXED-ORDER-1/toy", &bytes)
}

mod fixed_order {
    use super::*;

    #[test]
    fn digest_equal_1_2_4_8() {
        let plan = make_plan();
        let mut baseline: Option<Digest32> = None;

        for workers in WORKER_COUNTS {
            let rt = Runtime::new(workers).expect("build runtime");
            for repeat in 0..REPEATS {
                let out = run_replicates(&rt, &plan, &ToyKernel, &16_u64)
                    .expect("run_replicates succeeds");
                assert_eq!(out.len(), REPLICATES as usize);
                assert!(
                    out.iter()
                        .enumerate()
                        .all(|(i, (id, _))| id.0 == i as u32),
                    "outputs must be returned in ascending ReplicateId order"
                );
                let digest = digest_outputs(&out);
                match baseline {
                    None => baseline = Some(digest),
                    Some(expected) => assert_eq!(
                        digest, expected,
                        "digest drift at workers={workers} repeat={repeat}"
                    ),
                }
            }
            assert!(rt.is_quiescent());
        }
        assert!(baseline.is_some());
    }

    #[test]
    fn reduction_in_replicate_order() {
        let plan = make_plan();
        let mut expected_bits: Option<u64> = None;
        let mut reversed_bits: Option<u64> = None;

        for workers in WORKER_COUNTS {
            let rt = Runtime::new(workers).expect("build runtime");
            let out = run_replicates(&rt, &plan, &NonAssociativeKernel, &())
                .expect("non-associative run succeeds");
            let forward_sum: f64 = out.iter().map(|(_, v)| *v).fold(0.0_f64, |acc, v| acc + v);
            let backward_sum: f64 = out
                .iter()
                .rev()
                .map(|(_, v)| *v)
                .fold(0.0_f64, |acc, v| acc + v);
            match expected_bits {
                None => {
                    expected_bits = Some(forward_sum.to_bits());
                    reversed_bits = Some(backward_sum.to_bits());
                }
                Some(want) => assert_eq!(
                    forward_sum.to_bits(),
                    want,
                    "fixed-order f64 reduction drifted at workers={workers}"
                ),
            }
        }
        // Confirm the fixture genuinely depends on summation order (non-associative witness).
        assert_ne!(
            expected_bits, reversed_bits,
            "fixture must separate ascending ReplicateId reduction from reversed reduction"
        );
    }

    #[test]
    fn no_hashmap_iteration() {
        let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut stack = vec![src_dir];
        let mut scanned = 0_usize;
        while let Some(dir) = stack.pop() {
            for entry in fs::read_dir(&dir).expect("read src dir").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    scanned += 1;
                    let text = fs::read_to_string(&path).expect("read rs file");
                    for (idx, line) in text.lines().enumerate() {
                        let code = line.split("//").next().unwrap_or("");
                        assert!(
                            !code.contains("HashMap") && !code.contains("HashSet"),
                            "INV-CX-3 / §12.4 violation: HashMap/HashSet in {}:{}",
                            path.display(),
                            idx + 1
                        );
                    }
                }
            }
        }
        assert!(scanned >= 3, "expected to scan fforest-runtime/src/*.rs");
    }
}

mod bench_record {
    use super::*;

    struct BenchSample<'a> {
        p50_spawn_ns: u64,
        p50_join_ns: u64,
        p90_spawn_ns: u64,
        p90_join_ns: u64,
        n: u64,
        workers: u64,
        host: &'a str,
        target: &'a str,
        toolchain: &'a str,
    }

    fn encode_bench_record(s: &BenchSample<'_>) -> Vec<u8> {
        let e113_low_ns: f64 = 4_400.0;
        let e113_high_ns: f64 = 10_700.0;
        let v = obj([
            ("asupersync", Value::Str("0.7.0".into())),
            (
                "asupersync_package_id",
                Value::Str(fforest_runtime::lab::ASUPERSYNC_PACKAGE_ID.into()),
            ),
            ("e113_high_us", Value::Float(10.7)),
            ("e113_low_us", Value::Float(4.4)),
            ("host", Value::Str(s.host.into())),
            ("n", Value::Int(i128::from(s.n))),
            ("p50_join_ns", Value::Int(i128::from(s.p50_join_ns))),
            ("p50_spawn_ns", Value::Int(i128::from(s.p50_spawn_ns))),
            ("p90_join_ns", Value::Int(i128::from(s.p90_join_ns))),
            ("p90_spawn_ns", Value::Int(i128::from(s.p90_spawn_ns))),
            (
                "ratio_vs_e113_high",
                Value::Float((s.p50_spawn_ns as f64) / e113_high_ns),
            ),
            (
                "ratio_vs_e113_low",
                Value::Float((s.p50_spawn_ns as f64) / e113_low_ns),
            ),
            ("target", Value::Str(s.target.into())),
            ("toolchain", Value::Str(s.toolchain.into())),
            ("workers", Value::Int(i128::from(s.workers))),
        ]);
        canonical::encode(&v).expect("canonical P-8 bench record")
    }

    #[test]
    fn schema() {
        let bytes = encode_bench_record(&BenchSample {
            p50_spawn_ns: 7_200,
            p50_join_ns: 3_100,
            p90_spawn_ns: 12_400,
            p90_join_ns: 6_500,
            n: 2_000,
            workers: 4,
            host: "linux-x86_64",
            target: "x86_64-unknown-linux-gnu",
            toolchain: "nightly-2026-08-31",
        });
        let decoded = canonical::decode(&bytes).expect("decode P-8 bench record");
        let reencoded = canonical::encode(&decoded).expect("reencode P-8 bench record");
        assert_eq!(bytes, reencoded, "bench record must be canonical P-8");
        for key in [
            "p50_spawn_ns",
            "p50_join_ns",
            "p90_spawn_ns",
            "p90_join_ns",
            "n",
            "workers",
            "asupersync",
            "asupersync_package_id",
            "host",
            "target",
            "toolchain",
            "e113_low_us",
            "e113_high_us",
            "ratio_vs_e113_low",
            "ratio_vs_e113_high",
        ] {
            assert!(decoded.get(key).is_some(), "missing required field `{key}`");
        }
    }
}
