#![forbid(unsafe_code)]
//! Integration tests wiring BD-271 (`fforest-verify::testpit`) seeded KA replay to S1
//! `fforest-runtime::run_replicates` (B3D-WP-08-15, B3D-WP-08-94).

use fforest_core::assurance::{
    OracleCaptureRecord, oracle_inputs_digest, oracle_outputs_digest,
};
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{LicenceSet, LicenceTierKey};
use fforest_core::ids::{BeadId, OracleId, Principal, SessionId, Sha256};
use fforest_core::kernelctl::{DeterminismClass, Kernel, KernelCtl, KernelStop, WorkBudget};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::Refusal;
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_runtime::{ReplicateId, ReplicatePlan, Runtime, run_replicates};
use fforest_verify::testpit::{
    FixtureFiles, ManifestEntry, ReplayHarness, ScratchFixtureRoot, SeedsFile, SourceRegistry,
    StackLock, list, replay, verify,
};

#[derive(Clone)]
struct PhiloxSumKernel;

impl Kernel for PhiloxSumKernel {
    type Input = u32;
    type Out = u64;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Self::Input) -> Result<Self::Out, KernelStop> {
        let mut meter = ctl.meter();
        meter.step_stand_years(1)?;
        let key = ctl.seed;
        let w = philox4x32_10(
            [*input, key.kernel, key.tile, 0],
            [key.seed as u32, (key.seed >> 32) as u32],
        );
        Ok(u64::from(w[0]) + u64::from(w[1]) + u64::from(w[2]) + u64::from(w[3]))
    }
}

struct RuntimeSeededKaHarness;

impl RuntimeSeededKaHarness {
    fn eval(seeds: &SeedsFile) -> Vec<u8> {
        let rt = Runtime::new(2).expect("runtime");
        let plan = ReplicatePlan {
            replicates: seeds.replicates.iter().copied().map(ReplicateId).collect(),
            seed_root: seeds.philox_root(),
            budget_each: WorkBudget {
                stand_years: 10,
                solver_iters: 10,
            },
            now: ForestTime::from_micros(1_796_400_000_000_000),
            class: DeterminismClass::Exact,
        };
        let mut results = run_replicates(&rt, &plan, &PhiloxSumKernel, &7u32).expect("replicates");
        results.sort_by_key(|(id, _)| *id);
        let arr = Value::Array(
            results
                .into_iter()
                .map(|(id, val)| {
                    Value::Array(vec![
                        Value::Int(i128::from(id.0)),
                        Value::Int(i128::from(val)),
                    ])
                })
                .collect(),
        );
        canonical::encode(&arr).unwrap()
    }
}

impl ReplayHarness for RuntimeSeededKaHarness {
    fn name(&self) -> &'static str {
        "seeded_ka_runtime"
    }

    fn run(
        &self,
        inputs: &FixtureFiles,
        _key: Option<PhiloxKey>,
    ) -> Result<FixtureFiles, Refusal> {
        let seed_bytes = inputs.get("input/seeds.json").expect("seeds.json");
        let seeds = SeedsFile::from_p8(seed_bytes).expect("seeds decode");
        let mut out = FixtureFiles::new();
        out.insert("output/replicates.json".into(), Self::eval(&seeds));
        Ok(out)
    }
}

fn sample_stack() -> StackLock {
    let toml = b"\
[[foundation]]
id = \"FF-ORA-KA\"
repo = \"ka-oracle\"
posture = \"Oracle\"
crates = []
features = []
confined_to = [\"fixtures\"]
licence_text_header = \"none\"
exit_condition = \"none\"
[foundation.pin]
kind = \"Tool\"
ver = \"1.0.0\"
sum = \"1111111111111111111111111111111111111111111111111111111111111111\"
";
    StackLock::parse("stack.toml", toml).unwrap()
}

fn setup_seeded_root(tag: &str) -> ScratchFixtureRoot {
    let seeds = SeedsFile::from_philox(
        PhiloxKey {
            seed: 271,
            kernel: 4,
            tile: 9,
        },
        vec![0, 1, 2],
    );
    let seed_bytes = seeds.to_p8().unwrap();
    let out_bytes = RuntimeSeededKaHarness::eval(&seeds);

    let in_sha = sha256(&seed_bytes);
    let out_sha = sha256(&out_bytes);
    let mut lic = LicenceSet::empty();
    lic.tiers.insert(LicenceTierKey::T1);
    let rec = OracleCaptureRecord {
        oracle: OracleId::Tool {
            row: "FF-ORA-KA".into(),
        },
        tool_sha256: Some(Sha256([0x11; 32])),
        version: "1.0.0".into(),
        platform: "linux-x86_64/gcc 13".into(),
        inputs: oracle_inputs_digest(&[("input/seeds.json", in_sha)]).unwrap(),
        outputs: oracle_outputs_digest(&[("output/replicates.json", out_sha)]).unwrap(),
        command: "/usr/bin/ka-oracle --seeds input/seeds.json".into(),
        captured_by: Principal::Agent {
            program: "lab".into(),
            model: "offline".into(),
            version: "1".into(),
            session: SessionId::new("sess-ka").unwrap(),
        },
        reviewed_by: None,
        captured_at: ForestTime::from_micros(1_796_400_000_000_000),
        licence: lic,
        bead: BeadId::new("BD-271").unwrap(),
    };
    let cap_bytes = rec.to_p8().unwrap();
    let cap_id = OracleCaptureRecord::id_of_bytes(&cap_bytes);

    let manifest = vec![ManifestEntry {
        id: "ka_seeded".into(),
        capture: Some(cap_id),
        inputs: vec![("input/seeds.json".into(), in_sha)],
        outputs: vec![("output/replicates.json".into(), out_sha)],
        seeds: Some("input/seeds.json".into()),
        harness: Some("seeded_ka_runtime".into()),
        supersedes: None,
    }];
    let manifest_bytes = canonical::to_bytes(&manifest).unwrap();
    ScratchFixtureRoot::new(
        tag,
        &[
            ("ka_seeded/input/seeds.json", &seed_bytes),
            ("ka_seeded/output/replicates.json", &out_bytes),
            ("ka_seeded/capture.json", &cap_bytes),
            ("MANIFEST.json", &manifest_bytes),
        ],
    )
    .unwrap()
}

#[test]
fn ka_replicates_from_seed_list() {
    let root = setup_seeded_root("ok");
    let entries = list(root.path()).unwrap();
    let v = verify(&entries[0], &sample_stack(), &SourceRegistry::default()).unwrap();
    let rep1 = replay(&v, &RuntimeSeededKaHarness).unwrap();
    let rep2 = replay(&v, &RuntimeSeededKaHarness).unwrap();
    assert_eq!(rep1.outputs_digest, rep2.outputs_digest);
    assert_eq!(rep1.outputs_digest, v.capture.unwrap().outputs);
}

#[test]
fn ka_seed_list_tamper_218() {
    let root = setup_seeded_root("tamper");
    let altered = SeedsFile::from_philox(
        PhiloxKey {
            seed: 999,
            kernel: 4,
            tile: 9,
        },
        vec![0, 1, 2],
    );
    root.write_file("ka_seeded/input/seeds.json", &altered.to_p8().unwrap())
        .unwrap();
    let entries = list(root.path()).unwrap();
    let err = verify(&entries[0], &sample_stack(), &SourceRegistry::default()).unwrap_err();
    assert_eq!((err.exit_code(), err.refusal_code()), (8, Some(218)));
}
