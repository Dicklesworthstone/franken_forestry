use super::*;
use fforest_core::ids::{FamilyDigest, HostId, TruthCommitment, WorldId};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn scratch_dir(tag: &str) -> PathBuf {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/intake-tests");
    fs::create_dir_all(&parent).unwrap();
    loop {
        let candidate = parent.join(format!(
            "{tag}-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&candidate) {
            Ok(()) => return candidate,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("mkdir: {e}"),
        }
    }
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x54; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x40; 32])),
            Digest32([0x30; 32]),
            Vec::new(),
            HostId::new("syn-sealer").unwrap(),
        )
        .unwrap(),
    }
}

const SAMPLE_COMMIT: &str = "1111111111111111111111111111111111111111";
const SAMPLE_TREE: &str = "2222222222222222222222222222222222222222";
const SAMPLE_HOSTS_TOML: &str = r#"
[[host]]
id = "mac-arm64-01"
kind = "local"
os = "macos"
arch = "aarch64"
"#;

const SAMPLE_GATES_TOML: &str = r#"
[[gate]]
id = "GATE-DEMO-01"
claim = "Discipline"
owner = "§31"
threshold = "0 findings"
arms = ["KILL-DEMO-1"]
operating_curve = []

[[gate.runs]]
milestone = "M0"
scope = "repo"

[[gate]]
id = "GATE-LAYER-01"
claim = "Discipline"
owner = "§31.5"
threshold = "0 back-edges"
arms = []
operating_curve = []

[[gate.runs]]
milestone = "M0"
scope = "repo"

[[gate]]
id = "GATE-SUB-01"
claim = "Discipline"
owner = "§30.5"
threshold = "0 crossings"
arms = []
operating_curve = []

[[gate.runs]]
milestone = "M0"
scope = "repo"
"#;

struct ExportFixture {
    root: PathBuf,
    ledger: PathBuf,
    gate: String,
    id: GateRecordId,
    record_bytes: Vec<u8>,
    exec_digest: Digest32,
    meas_digest: Digest32,
    input_digest: Digest32,
    lock_b3: Digest32,
    kill_digest: Option<Digest32>,
    layergraph_b3: Option<Digest32>,
}

impl Drop for ExportFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn build_fixture(
    tag: &str,
    gate: &str,
    bead: &str,
    with_kill: bool,
    with_layergraph: bool,
) -> ExportFixture {
    let root = scratch_dir(tag);
    let ledger = root.join("ledger-store");
    fs::create_dir_all(root.join("registries")).unwrap();
    fs::write(root.join("registries/gates.toml"), SAMPLE_GATES_TOML).unwrap();
    fs::write(root.join("registries/hosts.toml"), SAMPLE_HOSTS_TOML).unwrap();

    let rows = parse_gates_toml(SAMPLE_GATES_TOML.as_bytes()).unwrap();
    let row = rows.iter().find(|r| r.id == gate).unwrap();
    let def_digest = row.definition_digest().unwrap();

    let gate_dir = root.join(EXPORT_REL_DIR).join(gate);
    let blobs_dir = gate_dir.join("blobs");
    fs::create_dir_all(&blobs_dir).unwrap();

    // Cargo.lock blob
    let lock_bytes = b"# synthetic lock\nversion = 4\n".to_vec();
    let lock_b3 = Digest32(hash_bytes(&lock_bytes).0);
    let lock_sha = sha256(&lock_bytes);
    fs::write(blobs_dir.join(lock_b3.to_hex()), &lock_bytes).unwrap();

    // Input blob
    let inp_bytes = b"sample-input-bytes".to_vec();
    let inp_b3 = Digest32(hash_bytes(&inp_bytes).0);
    fs::write(blobs_dir.join(inp_b3.to_hex()), &inp_bytes).unwrap();

    let mut meas_inputs = vec![Value::Array(vec![
        Value::str("registries/layers.toml"),
        Value::str(inp_b3.to_hex()),
    ])];
    let mut rec_inputs = vec![Value::str(inp_b3.to_hex())];
    let mut results = vec![Value::Array(vec![
        Value::str("findings"),
        Value::str("0"),
        Value::Bool(true),
    ])];
    let mut layergraph_b3 = None;

    if with_layergraph {
        let graph_val = Value::object([
            (
                "edges",
                Value::Array(vec![Value::object([
                    ("from", Value::str("fforest-ledger")),
                    ("to", Value::str("fforest-core")),
                    ("verdict", Value::str("allow")),
                ])]),
            ),
            ("targets", Value::Array(vec![Value::str("fforest-ledger")])),
        ]);
        let graph_bytes = canonical::encode(&graph_val).unwrap();
        let gb3 = Digest32(hash_bytes(&graph_bytes).0);
        let gdom = Digest32::derive(LAYERGRAPH_DOMAIN, &graph_bytes);
        fs::write(blobs_dir.join(gb3.to_hex()), &graph_bytes).unwrap();
        meas_inputs.push(Value::Array(vec![
            Value::str("target/gate/GATE-LAYER-01/layergraph.json"),
            Value::str(gb3.to_hex()),
        ]));
        rec_inputs.push(Value::str(gb3.to_hex()));
        results.push(Value::Array(vec![
            Value::str("layer_graph"),
            Value::str(gdom.to_hex()),
            Value::Bool(true),
        ]));
        layergraph_b3 = Some(gb3);
    }

    // Execution blob
    let exec_val = Value::Array(vec![
        Value::str("execution"),
        Value::Array(vec![Value::str("xtask"), Value::str("check-demo")]),
        Value::Int(0),
        Value::str("6f6b0a"),
        Value::str(""),
    ]);
    let exec_bytes = canonical::encode(&exec_val).unwrap();
    let exec_digest = Digest32::derive(RECORD_DOMAIN, &exec_bytes);
    fs::write(blobs_dir.join(exec_digest.to_hex()), &exec_bytes).unwrap();

    // Measurements blob
    let meas_val = Value::Array(vec![
        Value::str("measurements"),
        Value::Array(meas_inputs),
        Value::Array(vec![]),
        Value::Array(vec![]),
        Value::Array(results),
    ]);
    let meas_bytes = canonical::encode(&meas_val).unwrap();
    let meas_digest = Digest32::derive(RECORD_DOMAIN, &meas_bytes);
    fs::write(blobs_dir.join(meas_digest.to_hex()), &meas_bytes).unwrap();

    // Optional kill assessment blob
    let mut dispositions = Vec::new();
    let mut kill_digest = None;
    if with_kill {
        let kill_val = Value::object([
            ("kill", Value::str("KILL-DEMO-1")),
            ("outcome", Value::str("not_triggered")),
        ]);
        let kill_bytes = canonical::encode(&kill_val).unwrap();
        let kdig = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &kill_bytes);
        fs::write(blobs_dir.join(kdig.to_hex()), &kill_bytes).unwrap();
        dispositions.push(Value::Array(vec![
            Value::str("KILL-DEMO-1"),
            Value::str(kdig.to_hex()),
        ]));
        kill_digest = Some(kdig);
    }

    let rec_val = Value::object([
        ("alpha_run", Value::Null),
        ("applicability_evidence", Value::Null),
        ("bead", Value::str(bead)),
        ("cargo_lock_sha256", Value::str(lock_sha.to_string())),
        (
            "command",
            Value::Array(vec![Value::str("xtask"), Value::str("check-demo")]),
        ),
        ("commit", Value::str(SAMPLE_COMMIT)),
        ("definition", Value::str(def_digest.to_hex())),
        ("dispositions", Value::Array(dispositions)),
        ("exit_code", Value::Int(0)),
        ("gate", Value::str(gate)),
        ("host", Value::str("mac-arm64-01")),
        ("inputs", Value::Array(rec_inputs)),
        ("measurements", Value::str(meas_digest.to_hex())),
        ("milestone", Value::str("M0")),
        ("n", Value::Int(1)),
        ("n_eff", Value::Null),
        ("outputs", Value::str(exec_digest.to_hex())),
        ("run", Value::Int(1)),
        ("scope", Value::str("repo")),
        ("synthetic", Value::Bool(false)),
        ("tree", Value::str(SAMPLE_TREE)),
        ("verdict", Value::str("Pass")),
        ("xtask_sha256", Value::str("aa".repeat(32))),
    ]);
    let record_bytes = canonical::encode(&rec_val).unwrap();
    let id = Digest32::derive(RECORD_DOMAIN, &record_bytes);
    fs::write(
        gate_dir.join(format!("{}.json", id.to_hex())),
        &record_bytes,
    )
    .unwrap();

    ExportFixture {
        root,
        ledger,
        gate: gate.to_owned(),
        id,
        record_bytes,
        exec_digest,
        meas_digest,
        input_digest: inp_b3,
        lock_b3,
        kill_digest,
        layergraph_b3,
    }
}

fn ledger_head_bytes(ledger: &Path) -> Option<Vec<u8>> {
    let p = ledger
        .join("ledger")
        .join(CELL_EVID.get().to_string())
        .join("head");
    fs::read(p).ok()
}

mod intake {
    use super::*;

    #[test]
    fn clean_export_imports() {
        let fx = build_fixture("clean", "GATE-DEMO-01", "BD-025", true, false);
        let id = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .expect("clean export imports");
        assert_eq!(id, fx.id);
        let recs = load_cell_evid_records(&fx.ledger, &sim_world()).unwrap();
        assert_eq!(recs.len(), 1);
    }

    #[test]
    fn second_import_returns_prior_id() {
        let fx = build_fixture("idemp", "GATE-DEMO-01", "BD-025", false, false);
        let id1 = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap();
        let head1 = ledger_head_bytes(&fx.ledger);
        let id2 = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap();
        assert_eq!(id1, id2);
        assert_eq!(ledger_head_bytes(&fx.ledger), head1);
        assert_eq!(
            load_cell_evid_records(&fx.ledger, &sim_world())
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn missing_blob_240() {
        for which in ["exec", "meas", "kill"] {
            let fx = build_fixture(
                &format!("missing-{which}"),
                "GATE-DEMO-01",
                "BD-025",
                true,
                false,
            );
            let blobs = fx.root.join(EXPORT_REL_DIR).join(&fx.gate).join("blobs");
            let rm = match which {
                "exec" => fx.exec_digest,
                "meas" => fx.meas_digest,
                _ => fx.kill_digest.unwrap(),
            };
            fs::remove_file(blobs.join(rm.to_hex())).unwrap();
            let err = import_gate_export(
                &fx.root,
                &fx.ledger,
                &sim_world(),
                &fx.gate,
                &fx.id.to_hex(),
            )
            .unwrap_err();
            assert_eq!((err.code.0, err.exit), (240, 8), "missing {which}");
            assert!(ledger_head_bytes(&fx.ledger).is_none());
        }
    }

    #[test]
    fn mutated_scope_240() {
        let fx = build_fixture("mut-scope", "GATE-DEMO-01", "BD-025", false, false);
        let mutated = String::from_utf8(fx.record_bytes.clone())
            .unwrap()
            .replace("\"scope\":\"repo\"", "\"scope\":\"repx\"")
            .into_bytes();
        let new_id = Digest32::derive(RECORD_DOMAIN, &mutated);
        let gdir = fx.root.join(EXPORT_REL_DIR).join(&fx.gate);
        fs::write(gdir.join(format!("{}.json", new_id.to_hex())), &mutated).unwrap();
        let err = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &new_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
        assert!(ledger_head_bytes(&fx.ledger).is_none());
    }

    #[test]
    fn forged_execution_240() {
        // Case 1: stdout_hex changed in execution blob -> 240/8
        let fx1 = build_fixture("forged-exec-1", "GATE-DEMO-01", "BD-025", false, false);
        let exec_path = fx1
            .root
            .join(EXPORT_REL_DIR)
            .join(&fx1.gate)
            .join("blobs")
            .join(fx1.exec_digest.to_hex());
        let mut s = fs::read_to_string(&exec_path).unwrap();
        s = s.replace("6f6b0a", "6f6b0b");
        fs::write(&exec_path, s).unwrap();
        let err1 = import_gate_export(
            &fx1.root,
            &fx1.ledger,
            &sim_world(),
            &fx1.gate,
            &fx1.id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err1.code.0, err1.exit), (240, 8));

        // Case 2: exit_code changed in record (re-hashed filename) -> 240/8
        let fx2 = build_fixture("forged-exec-2", "GATE-DEMO-01", "BD-025", false, false);
        let mutated = String::from_utf8(fx2.record_bytes.clone())
            .unwrap()
            .replace("\"exit_code\":0", "\"exit_code\":1")
            .into_bytes();
        let new_id = Digest32::derive(RECORD_DOMAIN, &mutated);
        let gdir = fx2.root.join(EXPORT_REL_DIR).join(&fx2.gate);
        fs::write(gdir.join(format!("{}.json", new_id.to_hex())), &mutated).unwrap();
        let err2 = import_gate_export(
            &fx2.root,
            &fx2.ledger,
            &sim_world(),
            &fx2.gate,
            &new_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err2.code.0, err2.exit), (240, 8));
    }

    #[test]
    fn wrong_cargo_lock_240() {
        // Missing Cargo.lock blob -> 240/8
        let fx1 = build_fixture("lock-miss", "GATE-DEMO-01", "BD-025", false, false);
        let lock_path = fx1
            .root
            .join(EXPORT_REL_DIR)
            .join(&fx1.gate)
            .join("blobs")
            .join(fx1.lock_b3.to_hex());
        fs::remove_file(&lock_path).unwrap();
        let err1 = import_gate_export(
            &fx1.root,
            &fx1.ledger,
            &sim_world(),
            &fx1.gate,
            &fx1.id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err1.code.0, err1.exit), (240, 8));

        // Wrong cargo_lock_sha256 -> 240/8
        let fx2 = build_fixture("lock-sha", "GATE-DEMO-01", "BD-025", false, false);
        let mut s = String::from_utf8(fx2.record_bytes.clone()).unwrap();
        let idx = s.find("\"cargo_lock_sha256\":\"").unwrap() + "\"cargo_lock_sha256\":\"".len();
        s.replace_range(idx..idx + 64, &"00".repeat(32));
        let mutated = s.into_bytes();
        let new_id = Digest32::derive(RECORD_DOMAIN, &mutated);
        fs::write(
            fx2.root
                .join(EXPORT_REL_DIR)
                .join(&fx2.gate)
                .join(format!("{}.json", new_id.to_hex())),
            &mutated,
        )
        .unwrap();
        let err2 = import_gate_export(
            &fx2.root,
            &fx2.ledger,
            &sim_world(),
            &fx2.gate,
            &new_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err2.code.0, err2.exit), (240, 8));
    }

    #[test]
    fn inputs_named_by_blake3() {
        // Flip one byte in input blob -> 240/8
        let fx = build_fixture("inp-b3", "GATE-DEMO-01", "BD-025", false, false);
        let inp_path = fx
            .root
            .join(EXPORT_REL_DIR)
            .join(&fx.gate)
            .join("blobs")
            .join(fx.input_digest.to_hex());
        let mut raw = fs::read(&inp_path).unwrap();
        raw[0] ^= 0xFF;
        fs::write(&inp_path, raw).unwrap();
        let err = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn one_cell_evid_gaterecord() {
        let fx = build_fixture("one-rec", "GATE-DEMO-01", "BD-025", false, false);
        import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap();
        let recs = load_cell_evid_records(&fx.ledger, &sim_world()).unwrap();
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].cell, CELL_EVID);
        assert_eq!(recs[0].kind, RecordKind::Custom(CUSTOM_GATE_RECORD));
        let cas = CasStore::open(&fx.ledger).unwrap();
        assert_eq!(cas.get(recs[0].body, 1 << 20).unwrap(), fx.record_bytes);

        // Verify Custom(CUSTOM_GATE_RECORD) appears exactly once in fforest-ledger/CONTRACT.md.
        let contract =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md")).unwrap();
        let token = format!("Custom({CUSTOM_GATE_RECORD})");
        assert_eq!(
            contract.matches(&token).count(),
            1,
            "{token} must appear exactly once in fforest-ledger/CONTRACT.md"
        );
    }

    #[test]
    fn any_verified_export() {
        // WP-02 GATE-SUB-01 fixture imports identically to WP-00/WP-01 exports.
        let fx = build_fixture("sub-01", "GATE-SUB-01", "BD-077", false, false);
        let id = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            "GATE-SUB-01",
            &fx.id.to_hex(),
        )
        .expect("GATE-SUB-01 imports");
        assert_eq!(id, fx.id);
    }

    #[test]
    fn filename_digest_mismatch_240() {
        let fx = build_fixture("fname-mis", "GATE-DEMO-01", "BD-025", false, false);
        let wrong_hex = "ee".repeat(32);
        fs::write(
            fx.root
                .join(EXPORT_REL_DIR)
                .join(&fx.gate)
                .join(format!("{wrong_hex}.json")),
            &fx.record_bytes,
        )
        .unwrap();
        let err = import_gate_export(&fx.root, &fx.ledger, &sim_world(), &fx.gate, &wrong_hex)
            .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn noncanonical_json_240() {
        let fx = build_fixture("noncanon", "GATE-DEMO-01", "BD-025", false, false);
        let mut pretty = fx.record_bytes.clone();
        pretty.push(b'\n');
        let pid = Digest32::derive(RECORD_DOMAIN, &pretty);
        fs::write(
            fx.root
                .join(EXPORT_REL_DIR)
                .join(&fx.gate)
                .join(format!("{}.json", pid.to_hex())),
            &pretty,
        )
        .unwrap();
        let err = import_gate_export(&fx.root, &fx.ledger, &sim_world(), &fx.gate, &pid.to_hex())
            .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn wrong_definition_240() {
        let fx = build_fixture("wrong-def", "GATE-DEMO-01", "BD-025", false, false);
        let mut s = String::from_utf8(fx.record_bytes.clone()).unwrap();
        let idx = s.find("\"definition\":\"").unwrap() + "\"definition\":\"".len();
        s.replace_range(idx..idx + 64, &"99".repeat(32));
        let mutated = s.into_bytes();
        let new_id = Digest32::derive(RECORD_DOMAIN, &mutated);
        fs::write(
            fx.root
                .join(EXPORT_REL_DIR)
                .join(&fx.gate)
                .join(format!("{}.json", new_id.to_hex())),
            &mutated,
        )
        .unwrap();
        let err = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &new_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn kill_assessment_domain() {
        // Hashing a kill assessment under FMT-GATEREC-1 instead of FMT-GATEREC-1/kill-assessment -> 240/8.
        let fx = build_fixture("kill-dom", "GATE-DEMO-01", "BD-025", true, false);
        let kill_val = Value::object([
            ("kill", Value::str("KILL-DEMO-1")),
            ("outcome", Value::str("not_triggered")),
        ]);
        let kill_bytes = canonical::encode(&kill_val).unwrap();
        let wrong_dig = Digest32::derive(RECORD_DOMAIN, &kill_bytes);
        let gdir = fx.root.join(EXPORT_REL_DIR).join(&fx.gate);
        fs::write(gdir.join("blobs").join(wrong_dig.to_hex()), &kill_bytes).unwrap();
        let mutated = String::from_utf8(fx.record_bytes.clone())
            .unwrap()
            .replace(&fx.kill_digest.unwrap().to_hex(), &wrong_dig.to_hex())
            .into_bytes();
        let new_id = Digest32::derive(RECORD_DOMAIN, &mutated);
        fs::write(gdir.join(format!("{}.json", new_id.to_hex())), &mutated).unwrap();
        let err = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &new_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn cross_impl_goldens() {
        // Re-derive the shipped standalone xtask exports under docs/delivery/gates/ using S0
        // P-8 and Digest32::derive("FMT-GATEREC-1") to prove byte-identical cross-implementation agreement.
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let gates_dir = repo.join(EXPORT_REL_DIR);
        let mut checked = 0usize;
        for entry in fs::read_dir(&gates_dir).unwrap().flatten() {
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            for f in fs::read_dir(entry.path()).unwrap().flatten() {
                let name = f.file_name().to_string_lossy().into_owned();
                let Some(id_hex) = name.strip_suffix(".json") else {
                    continue;
                };
                let bytes = fs::read(f.path()).unwrap();
                let val =
                    decode_canonical_p8(&bytes, &name).expect("shipped export is canonical P-8");
                let derived = Digest32::derive(RECORD_DOMAIN, &bytes);
                assert_eq!(
                    derived.to_hex(),
                    id_hex,
                    "S0 GateRecordId must match standalone xtask export {name}"
                );
                // Also verify execution and measurements blobs re-derive byte-identically.
                let Value::Object(entries) = val else {
                    panic!("object")
                };
                let blobs = entry.path().join("blobs");
                let outputs_hex =
                    as_str(obj_get(&entries, "outputs", &name).unwrap(), "outputs").unwrap();
                let out_bytes = fs::read(blobs.join(outputs_hex)).unwrap();
                assert_eq!(
                    Digest32::derive(RECORD_DOMAIN, &out_bytes).to_hex(),
                    outputs_hex
                );
                let meas_hex = as_str(
                    obj_get(&entries, "measurements", &name).unwrap(),
                    "measurements",
                )
                .unwrap();
                let meas_bytes = fs::read(blobs.join(meas_hex)).unwrap();
                assert_eq!(
                    Digest32::derive(RECORD_DOMAIN, &meas_bytes).to_hex(),
                    meas_hex
                );
                checked += 1;
            }
        }
        assert!(
            checked >= 2,
            "expected shipped WP-00 gate exports in docs/delivery/gates/"
        );
    }

    #[test]
    fn definition_at_record_commit() {
        // Record made before a second run slot was added to GATE-DEMO-01 still imports when checked
        // against the historical gates.toml at SAMPLE_COMMIT, whereas current gates.toml rejects it.
        let fx = build_fixture("def-at-commit", "GATE-DEMO-01", "BD-025", false, false);
        let later_gates = format!(
            "{SAMPLE_GATES_TOML}\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"extended\"\n"
        );
        // Replace current gates.toml on disk with a later version that appends a new run slot to GATE-DEMO-01.
        let updated = SAMPLE_GATES_TOML.replace(
            "[[gate]]\nid = \"GATE-LAYER-01\"",
            "[[gate.runs]]\nmilestone = \"M1\"\nscope = \"extended\"\n\n[[gate]]\nid = \"GATE-LAYER-01\"",
        );
        let _ = later_gates;
        fs::write(fx.root.join("registries/gates.toml"), &updated).unwrap();

        // Against current file (FsTreeSource without commit snapshot) -> refuses 240!
        let err_now = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err_now.code.0, err_now.exit), (240, 8));

        // Against commit-pinned TreeSource -> imports cleanly!
        let mut mem = MemoryTreeSource::default();
        mem.insert_at(
            SAMPLE_COMMIT,
            "registries/gates.toml",
            SAMPLE_GATES_TOML.as_bytes().to_vec(),
        );
        mem.insert_at(
            SAMPLE_COMMIT,
            "registries/hosts.toml",
            SAMPLE_HOSTS_TOML.as_bytes().to_vec(),
        );
        let id = import_gate_export_with(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
            &mem,
        )
        .expect("historical commit definition verifies");
        assert_eq!(id, fx.id);
    }

    #[test]
    fn blobs_dir_only() {
        let fx = build_fixture("blobs-only", "GATE-DEMO-01", "BD-025", false, false);
        let gdir = fx.root.join(EXPORT_REL_DIR).join(&fx.gate);
        let from = gdir.join("blobs").join(fx.exec_digest.to_hex());
        let beside = gdir.join(fx.exec_digest.to_hex());
        // Move execution blob beside the record (outside blobs/) -> refuses 240/8!
        fs::rename(&from, &beside).unwrap();
        let err = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn unknown_host_240() {
        let fx = build_fixture("unk-host", "GATE-DEMO-01", "BD-025", false, false);
        let mutated = String::from_utf8(fx.record_bytes.clone())
            .unwrap()
            .replace("\"host\":\"mac-arm64-01\"", "\"host\":\"rogue-host-99\"")
            .into_bytes();
        let new_id = Digest32::derive(RECORD_DOMAIN, &mutated);
        fs::write(
            fx.root
                .join(EXPORT_REL_DIR)
                .join(&fx.gate)
                .join(format!("{}.json", new_id.to_hex())),
            &mutated,
        )
        .unwrap();
        let err = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &new_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn bead_is_plan_id_240() {
        let fx_bad = build_fixture("bead-br", "GATE-DEMO-01", "ff-bd-023-6o1", false, false);
        let err = import_gate_export(
            &fx_bad.root,
            &fx_bad.ledger,
            &sim_world(),
            &fx_bad.gate,
            &fx_bad.id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));

        let fx_ok = build_fixture("bead-plan", "GATE-DEMO-01", "BD-023", false, false);
        assert!(
            import_gate_export(
                &fx_ok.root,
                &fx_ok.ledger,
                &sim_world(),
                &fx_ok.gate,
                &fx_ok.id.to_hex()
            )
            .is_ok()
        );
    }

    #[test]
    fn layer_graph_revalidated() {
        // Clean GATE-LAYER-01 fixture imports.
        let fx = build_fixture("layer-ok", "GATE-LAYER-01", "BD-024", false, true);
        assert!(
            import_gate_export(
                &fx.root,
                &fx.ledger,
                &sim_world(),
                "GATE-LAYER-01",
                &fx.id.to_hex()
            )
            .is_ok()
        );

        // Mutating one edge's verdict in the layergraph blob -> refuses 240/8!
        let fx_bad = build_fixture("layer-bad", "GATE-LAYER-01", "BD-024", false, true);
        let gpath = fx_bad
            .root
            .join(EXPORT_REL_DIR)
            .join("GATE-LAYER-01/blobs")
            .join(fx_bad.layergraph_b3.unwrap().to_hex());
        let txt = fs::read_to_string(&gpath)
            .unwrap()
            .replace("allow", "deny!");
        fs::write(&gpath, txt).unwrap();
        let err = import_gate_export(
            &fx_bad.root,
            &fx_bad.ledger,
            &sim_world(),
            "GATE-LAYER-01",
            &fx_bad.id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
    }

    #[test]
    fn addendum_imports_as_gateaddendum() {
        let fx = build_fixture("add-ok", "GATE-DEMO-01", "BD-025", false, false);
        let prior_id = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap();

        let add_val = Value::object([
            ("approved_by", Value::str("syn-owner")),
            ("assessment", Value::str("11".repeat(32))),
            ("checked_at", Value::Int(1_780_000_000_000_000)),
            ("new_evidence", Value::str("22".repeat(32))),
            ("prior", Value::str(prior_id.to_hex())),
            ("study", Value::str("33".repeat(32))),
            ("verdict", Value::str("Pass")),
        ]);
        let add_bytes = canonical::encode(&add_val).unwrap();
        let add_id = Digest32::derive(ADDENDUM_DOMAIN, &add_bytes);
        let adir = fx.root.join(EXPORT_REL_DIR).join(&fx.gate).join("addenda");
        fs::create_dir_all(&adir).unwrap();
        fs::write(adir.join(format!("{}.json", add_id.to_hex())), &add_bytes).unwrap();

        let imported = import_gate_addendum(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &add_id.to_hex(),
        )
        .expect("addendum imports");
        assert_eq!(imported, add_id);

        // Second import returns prior id and appends nothing.
        let head1 = ledger_head_bytes(&fx.ledger);
        let imported2 = import_gate_addendum(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &add_id.to_hex(),
        )
        .unwrap();
        assert_eq!(imported2, add_id);
        assert_eq!(ledger_head_bytes(&fx.ledger), head1);

        let recs = load_cell_evid_records(&fx.ledger, &sim_world()).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[1].kind, RecordKind::Custom(CUSTOM_GATE_ADDENDUM));
        let cas = CasStore::open(&fx.ledger).unwrap();
        assert_eq!(cas.get(recs[1].body, 1 << 20).unwrap(), add_bytes);

        let contract =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("CONTRACT.md")).unwrap();
        let token = format!("Custom({CUSTOM_GATE_ADDENDUM})");
        assert_eq!(
            contract.matches(&token).count(),
            1,
            "{token} must appear exactly once in fforest-ledger/CONTRACT.md"
        );
    }

    #[test]
    fn addendum_detached_parent_240() {
        let fx = build_fixture("add-detach", "GATE-DEMO-01", "BD-025", false, false);
        let add_val = Value::object([
            ("approved_by", Value::str("syn-owner")),
            ("assessment", Value::str("11".repeat(32))),
            ("checked_at", Value::Int(1_780_000_000_000_000)),
            ("new_evidence", Value::str("22".repeat(32))),
            ("prior", Value::str("ff".repeat(32))),
            ("study", Value::str("33".repeat(32))),
            ("verdict", Value::str("Pass")),
        ]);
        let add_bytes = canonical::encode(&add_val).unwrap();
        let add_id = Digest32::derive(ADDENDUM_DOMAIN, &add_bytes);
        let adir = fx.root.join(EXPORT_REL_DIR).join(&fx.gate).join("addenda");
        fs::create_dir_all(&adir).unwrap();
        fs::write(adir.join(format!("{}.json", add_id.to_hex())), &add_bytes).unwrap();

        let err = import_gate_addendum(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &add_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
        assert!(ledger_head_bytes(&fx.ledger).is_none());
    }

    #[test]
    fn addendum_wrong_context_240() {
        let fx = build_fixture("add-ctx", "GATE-DEMO-01", "BD-025", false, false);
        let prior_id = import_gate_export(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &fx.id.to_hex(),
        )
        .unwrap();
        let head_before = ledger_head_bytes(&fx.ledger);

        let add_val = Value::object([
            ("approved_by", Value::str("syn-owner")),
            ("assessment", Value::str("11".repeat(32))),
            ("checked_at", Value::Int(1_780_000_000_000_000)),
            ("new_evidence", Value::str("22".repeat(32))),
            ("prior", Value::str(prior_id.to_hex())),
            ("study", Value::str("33".repeat(32))),
            ("verdict", Value::str("Pass")),
        ]);
        let add_bytes = canonical::encode(&add_val).unwrap();
        // Hash under FMT-GATEREC-1 instead of FMT-GATEADD-1 -> refuses 240/8!
        let wrong_ctx_id = Digest32::derive(RECORD_DOMAIN, &add_bytes);
        let adir = fx.root.join(EXPORT_REL_DIR).join(&fx.gate).join("addenda");
        fs::create_dir_all(&adir).unwrap();
        fs::write(
            adir.join(format!("{}.json", wrong_ctx_id.to_hex())),
            &add_bytes,
        )
        .unwrap();

        let err = import_gate_addendum(
            &fx.root,
            &fx.ledger,
            &sim_world(),
            &fx.gate,
            &wrong_ctx_id.to_hex(),
        )
        .unwrap_err();
        assert_eq!((err.code.0, err.exit), (240, 8));
        assert_eq!(ledger_head_bytes(&fx.ledger), head_before);
    }

    #[test]
    fn prop_any_byte_flip_refused() {
        let fx = build_fixture("prop-flip", "GATE-DEMO-01", "BD-025", true, false);
        let gdir = fx.root.join(EXPORT_REL_DIR).join(&fx.gate);
        let rec_path = gdir.join(format!("{}.json", fx.id.to_hex()));

        // Sample byte flips across the entire record JSON (every 13th byte + boundaries) -> every flip refuses 240/8.
        let mut indices: Vec<usize> = (0..fx.record_bytes.len()).step_by(13).collect();
        indices.push(fx.record_bytes.len() - 1);
        for idx in indices {
            let mut mutated = fx.record_bytes.clone();
            mutated[idx] ^= 0x01;
            fs::write(&rec_path, &mutated).unwrap();
            let err = import_gate_export(
                &fx.root,
                &fx.ledger,
                &sim_world(),
                &fx.gate,
                &fx.id.to_hex(),
            )
            .unwrap_err();
            assert_eq!(
                (err.code.0, err.exit),
                (240, 8),
                "flipping record byte {idx} must refuse 240/8"
            );
            assert!(ledger_head_bytes(&fx.ledger).is_none());
        }
        // Restore record and test flipping bytes in execution, measurements, input, and kill blobs.
        fs::write(&rec_path, &fx.record_bytes).unwrap();
        for blob_dig in [
            fx.exec_digest,
            fx.meas_digest,
            fx.input_digest,
            fx.lock_b3,
            fx.kill_digest.unwrap(),
        ] {
            let bp = gdir.join("blobs").join(blob_dig.to_hex());
            let orig = fs::read(&bp).unwrap();
            let mut flipped = orig.clone();
            flipped[0] ^= 0x01;
            fs::write(&bp, &flipped).unwrap();
            let err = import_gate_export(
                &fx.root,
                &fx.ledger,
                &sim_world(),
                &fx.gate,
                &fx.id.to_hex(),
            )
            .unwrap_err();
            assert_eq!((err.code.0, err.exit), (240, 8));
            assert!(ledger_head_bytes(&fx.ledger).is_none());
            fs::write(&bp, &orig).unwrap();
        }
    }
}
