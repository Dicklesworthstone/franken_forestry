//! §10.9 `GATE-LIVE-01` gate-row verification and `FFOREST_GATE_MEASURE` builder (`BD-288`,
//! layer T under `t-layer`, `B3D-WP-08-02`, `B3D-WP-08-04`, `B3D-WP-00-12`).
//!
//! Pure layer T helper: zero `fforest-ledger` imports (`B3D-WP-08-94`).

use crate::forecast::live_report::{ClaimsAuditReport, LIVE01_KEYS, LiveReport};
use crate::gates::GateRegistry;
use fforest_core::assurance::{ClaimType, GateDef};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, GateId, KillId};
use fforest_core::refusal::{REF_240, Refusal};
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Layer-T scratch directory under `target/` so Linux ext4 workers satisfy
/// `StorageModel::RecordedExt4LinuxX86_64` while keeping integration targets free of `std::fs`.
pub struct Live01ScratchDir(PathBuf);

impl Live01ScratchDir {
    pub fn new(tag: &str) -> Result<Self, Refusal> {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/gate-live-01-tests")
            .join(format!(
                "{tag}-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|_| r240("gates.live01.scratch.mkdir"))?;
        Ok(Self(root))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Live01ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Layer-T helper: read a repository file as raw bytes.
pub fn read_repo_file(path: &Path) -> Result<Vec<u8>, Refusal> {
    fs::read(path).map_err(|_| r240("gates.live01.read_file"))
}

/// Layer-T helper: write canonical P-8 measurement document if `FFOREST_GATE_MEASURE` is set.
pub fn write_measure_doc_if_env(doc_bytes: &[u8]) -> Result<bool, Refusal> {
    match std::env::var("FFOREST_GATE_MEASURE") {
        Ok(out_path) if !out_path.is_empty() => {
            fs::write(&out_path, doc_bytes).map_err(|_| r240("gates.live01.write_measure"))?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Layer-T helper: read optional `E2E_LOG` path from environment.
pub fn e2e_log_env() -> Option<PathBuf> {
    std::env::var("E2E_LOG")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

/// Layer-T helper: check planted negative control flag `FFOREST_PLANTED_ALLOW_BEYOND_POWER=1`.
pub fn planted_allow_beyond_power_env() -> bool {
    std::env::var("FFOREST_PLANTED_ALLOW_BEYOND_POWER")
        .ok()
        .as_deref()
        == Some("1")
}

/// Layer-T helper: append one NDJSON line to an E2E log file.
pub fn append_e2e_ndjson_line(log_path: &Path, line: &str) -> Result<(), Refusal> {
    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|_| r240("gates.live01.e2e_log_open"))?;
    f.write_all(line.as_bytes())
        .map_err(|_| r240("gates.live01.e2e_log_write"))?;
    Ok(())
}

/// Canonical gate id in `registries/gates.toml`.
pub const GATE_LIVE_01_ID: &str = "GATE-LIVE-01";
/// Registered kill armed by `GATE-LIVE-01`.
pub const KILL_FCST_1_ID: &str = "KILL-FCST-1";

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in refusal 240")
}

/// One control line written into the `FFOREST_GATE_MEASURE` document (`B3D-WP-00-12`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Live01MeasureControl {
    pub fixture: String,
    pub expected_code: i64,
    pub observed_code: Option<i64>,
    pub exit: i64,
    pub output_digest: Digest32,
}

impl Live01MeasureControl {
    fn to_value(&self) -> Value {
        Value::Array(vec![
            Value::str(&self.fixture),
            Value::Int(i128::from(self.expected_code)),
            self.observed_code
                .map_or(Value::Null, |c| Value::Int(i128::from(c))),
            Value::Int(i128::from(self.exit)),
            self.output_digest.to_value(),
        ])
    }
}

/// Verify that `registries/gates.toml` carries the seeded `GATE-LIVE-01` row (`B3D-WP-08-02`):
/// `claim = Reconciliation`, `owner = "10.9"`, `arms = ["KILL-FCST-1"]`, `alpha = None`,
/// `operating_curve = []`, and no M1 run slot.
pub fn verify_live01_seeded_row(gates_toml_bytes: &[u8]) -> Result<GateDef, Refusal> {
    let reg = GateRegistry::parse("registries/gates.toml", gates_toml_bytes)?;
    let id = GateId::new(GATE_LIVE_01_ID).map_err(|_| r240("gates.live01.id"))?;
    let row = reg
        .get(&id)
        .ok_or_else(|| r240("gates.live01.missing"))?
        .clone();
    if row.claim != ClaimType::Reconciliation {
        return Err(r240("gates.live01.claim"));
    }
    if row.owner.as_str() != "10.9" {
        return Err(r240("gates.live01.owner"));
    }
    let kill = KillId::new(KILL_FCST_1_ID).map_err(|_| r240("gates.live01.kill"))?;
    if row.arms != vec![kill] {
        return Err(r240("gates.live01.arms"));
    }
    if row.alpha.is_some() || !row.operating_curve.is_empty() {
        return Err(r240("gates.live01.alpha_or_curve"));
    }
    Ok(row)
}

/// Build the canonical P-8 `FFOREST_GATE_MEASURE` document compatible with `xtask gate record`
/// (`B3D-WP-00-12`, `B3D-WP-08-04`, `B3D-WP-08-80`).
pub fn build_live01_measure_doc(
    inputs: &[String],
    study_digest: Digest32,
    report: &LiveReport,
    audit: &ClaimsAuditReport,
    controls: &[Live01MeasureControl],
    synthetic: bool,
) -> Vec<u8> {
    let mut results: Vec<Value> = Vec::new();
    // Study-ledger gate binding required by gates::revalidate_record check 4.
    results.push(Value::Array(vec![
        Value::str("study"),
        Value::str(study_digest.to_hex()),
        Value::Bool(true),
    ]));
    // Per-lane results in exact B3D-WP-08-04 LIVE01_KEYS order.
    for lane_row in &report.lanes {
        for (k, v, met) in lane_row.to_measurement_results() {
            results.push(Value::Array(vec![
                Value::str(k),
                Value::str(v),
                Value::Bool(met),
            ]));
        }
    }
    // Audit overclaim_count (0 required) and separate overreach_count (B3D-WP-08-81).
    results.push(Value::Array(vec![
        Value::str("overclaim_count"),
        Value::str(audit.overclaim_count.to_string()),
        Value::Bool(audit.overclaim_count == 0),
    ]));
    results.push(Value::Array(vec![
        Value::str("overreach_count"),
        Value::str(audit.overreach_count.to_string()),
        Value::Bool(true),
    ]));

    let doc = obj([
        (
            "controls",
            Value::Array(controls.iter().map(Live01MeasureControl::to_value).collect()),
        ),
        (
            "inputs",
            Value::Array(inputs.iter().map(Value::str).collect()),
        ),
        ("n", Value::Int(i128::from(report.total_n_resolved()))),
        ("n_eff", Value::Null),
        ("results", Value::Array(results)),
        ("synthetic", Value::Bool(synthetic)),
        (
            "thresholds",
            Value::Array(vec![Value::Array(vec![
                Value::str("overclaims_max"),
                Value::str("0"),
            ])]),
        ),
    ]);
    canonical::encode(&doc).expect("Live01 measure doc P-8 encode")
}

/// Validate a P-8 `FFOREST_GATE_MEASURE` document for `GATE-LIVE-01`, refusing `REF_240` on
/// missing/non-canonical bytes or missing required keys.
pub fn validate_live01_measure_doc(bytes: &[u8]) -> Result<Vec<String>, Refusal> {
    if bytes.is_empty() {
        return Err(r240("gates.live01.measure.empty"));
    }
    let val = canonical::decode(bytes).map_err(|_| r240("gates.live01.measure.p8"))?;
    for req in [
        "controls",
        "inputs",
        "n",
        "n_eff",
        "results",
        "synthetic",
        "thresholds",
    ] {
        if val.get(req).is_none() {
            return Err(r240("gates.live01.measure.missing_key"));
        }
    }
    let res = val
        .get("results")
        .and_then(Value::as_array)
        .ok_or_else(|| r240("gates.live01.measure.results"))?;
    let mut names = Vec::with_capacity(res.len());
    for item in res {
        let arr = item
            .as_array()
            .filter(|a| a.len() == 3)
            .ok_or_else(|| r240("gates.live01.measure.result_triple"))?;
        let name = arr[0]
            .as_str()
            .ok_or_else(|| r240("gates.live01.measure.result_name"))?;
        names.push(name.to_owned());
    }
    // Verify per-lane slices match LIVE01_KEYS verbatim when any lane row is present.
    let lane_slices: Vec<&[String]> = names
        .iter()
        .enumerate()
        .filter_map(|(i, n)| (n == "lane").then_some(i))
        .filter_map(|start| names.get(start..start + LIVE01_KEYS.len()))
        .collect();
    for slice in lane_slices {
        let want: Vec<&str> = LIVE01_KEYS.to_vec();
        let got: Vec<&str> = slice.iter().map(String::as_str).collect();
        if got != want {
            return Err(r240("gates.live01.measure.lane_keys_order"));
        }
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gates::{ExportRecordMeta, FallbackStatus, GateEvidence, revalidate_record};
    use fforest_core::assurance::{
        FMT_GATEREC_DOMAIN, GateMeasurementRecord, GitObjectId, Verdict,
    };
    use fforest_core::ids::{BeadId, GateRecordId, HostId, Milestone};
    use fforest_core::lift::hash::hash_bytes;
    use fforest_core::refusal::{REF_240, REF_259};
    use fforest_core::sha256::sha256;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    struct MemGateEvidence {
        records: BTreeMap<GateRecordId, (Vec<u8>, Option<ExportRecordMeta>)>,
        blobs: BTreeMap<(String, String), Vec<u8>>,
        commit: GitObjectId,
        tree: GitObjectId,
        gates_toml: Vec<u8>,
    }

    impl GateEvidence for MemGateEvidence {
        fn record_bytes(
            &self,
            id: GateRecordId,
        ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
            self.records
                .get(&id)
                .cloned()
                .ok_or_else(|| r240("gates.live01.test.record_missing"))
        }

        fn blob_bytes(&self, gate: &GateId, name_hex: &str) -> Result<Vec<u8>, Refusal> {
            self.blobs
                .get(&(gate.as_str().to_owned(), name_hex.to_owned()))
                .cloned()
                .ok_or_else(|| r240("gates.live01.test.blob_missing"))
        }

        fn commit_tree(&self, commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
            if commit == &self.commit {
                Ok(self.tree)
            } else {
                Err(r240("gates.live01.test.commit"))
            }
        }

        fn gates_toml_at_commit(&self, commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
            if commit == &self.commit {
                Ok(self.gates_toml.clone())
            } else {
                Err(r240("gates.live01.test.toml"))
            }
        }

        fn exported_runs_for(
            &self,
            _gate: &GateId,
            _milestone: Milestone,
            _scope: &str,
        ) -> Vec<(u32, GateRecordId)> {
            vec![]
        }

        fn all_record_ids(&self) -> Vec<GateRecordId> {
            self.records.keys().copied().collect()
        }

        fn addenda_for(&self, _gate: &GateId, _prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)> {
            vec![]
        }

        fn kill_exports(&self, _kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
            vec![]
        }

        fn kill_support_bytes(&self, _kill: &KillId, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.live01.test.kill_support"))
        }

        fn decision_bytes(&self, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.live01.test.decision"))
        }

        fn advcase_bytes(&self, _key: &str) -> Result<Vec<u8>, Refusal> {
            Err(r240("gates.live01.test.advcase"))
        }

        fn fallback_status(&self, _kill: &KillId, _disposition: Digest32) -> FallbackStatus {
            FallbackStatus::default()
        }
    }

    fn repo_gates_toml() -> Vec<u8> {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml");
        std::fs::read(&p).expect("read registries/gates.toml")
    }

    fn scratch_toml_with_m2_slot() -> Vec<u8> {
        let mut s = String::from_utf8(repo_gates_toml()).expect("utf8 gates.toml");
        let needle = "id = \"GATE-LIVE-01\"\n";
        let pos = s.find(needle).expect("GATE-LIVE-01 present");
        let insert_at = s[pos..]
            .find("operating_curve = []\n")
            .map(|rel| pos + rel + "operating_curve = []\n".len())
            .expect("operating_curve line");
        let slot = "[[gate.runs]]\nmilestone = \"M2\"\nscope = \"M2 live power report\"\n";
        s.insert_str(insert_at, slot);
        s.into_bytes()
    }

    fn make_record_evidence(
        gates_toml: Vec<u8>,
        override_definition: Option<Digest32>,
        synthetic: bool,
    ) -> (MemGateEvidence, GateRegistry, GateRecordId) {
        let reg = GateRegistry::parse("registries/gates.toml", &gates_toml).unwrap();
        let gate_id = GateId::new(GATE_LIVE_01_ID).unwrap();
        let def_row = reg.get(&gate_id).unwrap();
        let definition = override_definition.unwrap_or_else(|| def_row.definition_digest().unwrap());

        let commit = GitObjectId::Sha1([0x11; 20]);
        let tree = GitObjectId::Sha1([0x22; 20]);
        let cargo_lock_bytes = b"# scratch Cargo.lock\nversion = 4\n".to_vec();
        let lock_b3 = Digest32(hash_bytes(&cargo_lock_bytes).0);
        let lock_sha = sha256(&cargo_lock_bytes);

        let argv = vec![
            "cargo".to_owned(),
            "test".to_owned(),
            "--locked".to_owned(),
            "-p".to_owned(),
            "fforest-verify".to_owned(),
            "--release".to_owned(),
            "--features".to_owned(),
            "t-layer".to_owned(),
            "--test".to_owned(),
            "gate_live_01".to_owned(),
        ];
        let exec_doc = canonical::encode(&Value::Array(vec![
            Value::str("execution"),
            Value::Array(argv.iter().map(Value::str).collect()),
            Value::Int(0),
            Value::str(""),
            Value::str(""),
        ]))
        .unwrap();
        let exec_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &exec_doc);

        let study_hex = Digest32([0xAA; 32]).to_hex();
        let meas_doc = canonical::encode(&Value::Array(vec![
            Value::str("measurements"),
            Value::Array(vec![Value::Array(vec![
                Value::str("Cargo.lock"),
                lock_b3.to_value(),
            ])]),
            Value::Array(vec![Value::Array(vec![
                Value::str("overclaims_max"),
                Value::str("0"),
            ])]),
            Value::Array(vec![]),
            Value::Array(vec![
                Value::Array(vec![
                    Value::str("study"),
                    Value::str(study_hex),
                    Value::Bool(true),
                ]),
                Value::Array(vec![
                    Value::str("overclaim_count"),
                    Value::str("0"),
                    Value::Bool(true),
                ]),
            ]),
        ]))
        .unwrap();
        let meas_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &meas_doc);

        let rec = GateMeasurementRecord {
            gate: gate_id.clone(),
            definition,
            scope: "M2 live power report".to_owned(),
            milestone: Milestone::M2,
            run: 1,
            alpha_run: None,
            command: argv,
            exit_code: 0,
            inputs: vec![lock_b3],
            outputs: exec_digest,
            commit,
            tree,
            xtask_sha256: sha256(b"xtask-fixture"),
            cargo_lock_sha256: lock_sha,
            host: HostId::new("linux-x86_64-fixture").unwrap(),
            measurements: meas_digest,
            n: 155,
            n_eff: None,
            synthetic,
            verdict: Verdict::Pass,
            applicability_evidence: None,
            dispositions: vec![],
            bead: BeadId::new("BD-288").unwrap(),
        };
        let raw = rec.to_p8().unwrap();
        let rid = GateMeasurementRecord::id_of_bytes(&raw);

        let mut records = BTreeMap::new();
        records.insert(
            rid,
            (
                raw,
                Some(ExportRecordMeta {
                    dir_gate: GATE_LIVE_01_ID.to_owned(),
                    file_digest: rid.to_hex(),
                }),
            ),
        );
        let mut blobs = BTreeMap::new();
        blobs.insert(
            (GATE_LIVE_01_ID.to_owned(), exec_digest.to_hex()),
            exec_doc,
        );
        blobs.insert(
            (GATE_LIVE_01_ID.to_owned(), meas_digest.to_hex()),
            meas_doc,
        );
        blobs.insert(
            (GATE_LIVE_01_ID.to_owned(), lock_b3.to_hex()),
            cargo_lock_bytes,
        );

        (
            MemGateEvidence {
                records,
                blobs,
                commit,
                tree,
                gates_toml,
            },
            reg,
            rid,
        )
    }

    #[test]
    fn live01_seeded_row() {
        let row = verify_live01_seeded_row(&repo_gates_toml()).expect("seeded GATE-LIVE-01");
        assert_eq!(row.claim, ClaimType::Reconciliation);
        assert_eq!(row.owner.as_str(), "10.9");
        assert_eq!(row.arms, vec![KillId::new(KILL_FCST_1_ID).unwrap()]);
        assert!(row.runs.is_empty(), "no M1 run slot on GATE-LIVE-01");
    }

    #[test]
    fn live01_synthetic_record_259() {
        let (ev, reg, rid) = make_record_evidence(scratch_toml_with_m2_slot(), None, true);
        let err = revalidate_record(&ev, &reg, rid).unwrap_err();
        assert_eq!(err.code(), REF_259);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn live01_wrong_definition_240() {
        let (ev, reg, rid) =
            make_record_evidence(scratch_toml_with_m2_slot(), Some(Digest32([0xEE; 32])), false);
        let err = revalidate_record(&ev, &reg, rid).unwrap_err();
        assert_eq!(err.code(), REF_240);
        assert_eq!(err.exit().0, 8);
    }
}
