//! Read-only CLI behavior over canonical offline stores.
//!
//! Fixtures use the public CAS/ledger codecs directly. They deliberately have
//! no writer lock, storage-admission receipt, or recovery side effects.

use fforest_cli::{Output, verbs::generated::run};
use fforest_core::{
    canonical::{self, Canonical, Value},
    cas::{self, CasObject},
    ids::{CELL_CLAIM, CELL_EVID, Digest32, LedgerCell, TenantId, WorldKind},
    time::{ForestTime, TimeBounds, TimeEvidence, TimeSource},
};
use fforest_ledger::ledger::{
    CommittedHead, LedgerRecord, RecordKind, decode_segment_header_prefix, encode_frame,
    encode_head, encode_segment_header,
};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
const SHADOW: &str = "shadow:syn-cli-test";
const REAL: &str = "real:syn-cli-test";

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "fforest-cli-read-{}-{}",
                std::process::id(),
                NEXT_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("create CLI fixture: {error}"),
            }
        }
    }

    fn argument(&self) -> String {
        self.0.to_str().expect("UTF-8 fixture path").to_owned()
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn arguments(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

fn invoke(words: &[&str], world: Option<&str>) -> Output {
    run(&arguments(words), world)
}

fn machine_output(output: &Output) -> Value {
    let bytes = output
        .stdout
        .strip_suffix(b"\n")
        .expect("machine output ends with a newline");
    let value = canonical::decode(bytes).expect("machine output is valid P8 JSON");
    assert_eq!(canonical::encode(&value).unwrap(), bytes);
    assert!(value.as_object().is_some(), "{value:?}");
    value
}

fn assert_refusal(output: &Output, code: u16, exit: u8) {
    assert_eq!(output.exit, exit, "{}", output.stderr);
    let value = machine_output(output);
    let expected = format!("FFOREST-REF-{code:03}");
    assert_eq!(
        value.get("code").and_then(Value::as_str),
        Some(expected.as_str())
    );
}

fn snapshot(path: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut state = BTreeMap::new();
    for entry in fs::read_dir(path).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            state.insert(path.clone(), None);
            state.extend(snapshot(&path));
        } else {
            state.insert(path.clone(), Some(fs::read(path).unwrap()));
        }
    }
    state
}

fn object_path(base: &Path, digest: Digest32) -> PathBuf {
    let hex = digest.to_string();
    base.join("cas").join(&hex[..2]).join(hex)
}

fn write_object(base: &Path, digest: Digest32, bytes: &[u8]) {
    let path = object_path(base, digest);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

fn cas_fixture(base: &Path, payload: &[u8]) -> CasObject {
    let mut builder = cas::Builder::new();
    for chunk in payload.chunks(cas::CHUNK_SIZE) {
        let digest = builder.push_leaf(chunk).unwrap();
        write_object(base, digest, chunk);
    }
    let plan = builder.finish().unwrap();
    for node in plan.nodes {
        write_object(base, node.digest, &node.bytes);
    }
    plan.object
}

fn shadow(tenant: &str) -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new(tenant).unwrap(),
    }
}

fn committed_fixture(
    base: &Path,
    cell: LedgerCell,
    world: &WorldKind,
    body: Digest32,
) -> CommittedHead {
    let genesis = CommittedHead::genesis(cell);
    let record = LedgerRecord {
        cell,
        epoch: genesis.epoch(),
        seq: 1,
        prev: genesis.digest(),
        body,
        cites: vec![],
        kind: RecordKind::SnapshotImport,
        author: None,
        recorded: TimeBounds::new(
            ForestTime::EPOCH,
            ForestTime::from_micros(1),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    };
    let head =
        CommittedHead::new(cell, record.epoch, record.seq, record.digest().unwrap()).unwrap();
    let directory = base.join("ledger").join(cell.get().to_string());
    let segments = directory.join("segments");
    fs::create_dir_all(&segments).unwrap();
    let mut bytes = encode_segment_header(world).unwrap();
    bytes.extend(encode_frame(&record).unwrap());
    // A read must respect the committed head and preserve an uncommitted tail.
    bytes.extend_from_slice(b"uncommitted incomplete frame");
    fs::write(segments.join("00000000000000000001.seg"), bytes).unwrap();
    fs::write(directory.join("head"), encode_head(&head)).unwrap();
    head
}

#[test]
fn generated_help_exposes_built_commands_and_omits_unavailable_names() {
    let output = invoke(&["--help"], Some("an invalid unused environment world"));
    assert_eq!(output.exit, 0, "{}", output.stderr);
    let help = std::str::from_utf8(&output.stdout).unwrap();
    for name in [
        "claim show",
        "claim refclass list",
        "ledger head",
        "ledger verify",
        "ledger cas get",
        "ledger cas verify",
        "substrate status",
        "substrate scope status",
        "units show",
        "units cards",
    ] {
        assert!(help.contains(name), "missing {name} in {help}");
    }
    assert!(!help.contains("substrate drift record"), "{help}");
    assert!(!help.contains("substrate lift verify"), "{help}");
    let leaf_help = invoke(&["ledger", "cas", "get", "--help"], None);
    assert_eq!(leaf_help.exit, 0, "{}", leaf_help.stderr);
    assert!(
        std::str::from_utf8(&leaf_help.stdout)
            .unwrap()
            .contains("--store")
    );
    assert_refusal(&invoke(&["substrate", "drift", "record"], None), 110, 2);
    assert_refusal(&invoke(&["substrate", "lift", "verify"], None), 110, 2);
}

#[test]
fn malformed_arguments_refuse_before_any_store_access() {
    let directory = TestDir::new();
    let missing = directory.0.join("must-not-be-created");
    let store = missing.to_str().unwrap();
    let cases: Vec<Vec<&str>> = vec![
        vec!["ledger", "head", "--store"],
        vec![
            "ledger", "head", "--store", store, "--store", store, "--world", SHADOW,
        ],
        vec![
            "ledger",
            "head",
            "--store",
            store,
            "--world",
            SHADOW,
            "--unknown",
        ],
        vec![
            "ledger",
            "head",
            "--store",
            store,
            "--world",
            SHADOW,
            "unexpected",
        ],
        vec!["ledger", "head", "--store", store, "--world"],
        vec![
            "ledger",
            "head",
            "--store",
            store,
            "--world",
            SHADOW,
            "--color=green",
        ],
        vec![
            "ledger", "head", "--store", store, "--world", SHADOW, "--json", "--ndjson",
        ],
        vec!["ledger", "cas", "get"],
    ];
    for words in cases {
        let output = invoke(&words, None);
        assert_refusal(&output, 110, 2);
    }
    assert!(snapshot(&directory.0).is_empty());
    assert!(!missing.exists());
}

#[test]
fn world_binding_uses_valid_selection_and_requires_explicit_real() {
    let directory = TestDir::new();
    let store = directory.argument();
    let base = ["ledger", "head", "--store", &store];
    assert_refusal(&invoke(&base, None), 110, 2);
    assert_refusal(&invoke(&base, Some("unknown:tenant")), 110, 2);
    assert_refusal(&invoke(&base, Some("shadow:")), 110, 2);
    assert_refusal(&invoke(&base, Some(REAL)), 308, 7);
    assert_refusal(
        &invoke(
            &[
                "ledger", "head", "--store", &store, "--world", SHADOW, "--cell", "9",
            ],
            None,
        ),
        110,
        2,
    );

    let from_environment = invoke(&base, Some(SHADOW));
    assert_eq!(from_environment.exit, 0, "{}", from_environment.stderr);
    machine_output(&from_environment);
    let explicit_shadow = invoke(
        &["ledger", "head", "--store", &store, "--world", SHADOW],
        Some(REAL),
    );
    assert_eq!(explicit_shadow.exit, 0, "{}", explicit_shadow.stderr);
    assert_eq!(explicit_shadow.stdout, from_environment.stdout);
    let explicit_real = invoke(
        &["ledger", "head", "--store", &store, "--world", REAL],
        Some("malformed environment value"),
    );
    assert_eq!(explicit_real.exit, 0, "{}", explicit_real.stderr);
    machine_output(&explicit_real);
    assert!(snapshot(&directory.0).is_empty());
}

#[test]
fn empty_store_inspection_does_not_provision_a_ledger_or_cas() {
    let directory = TestDir::new();
    let store = directory.argument();
    for verb in ["head", "verify"] {
        let output = invoke(
            &[
                "ledger", verb, "--store", &store, "--world", SHADOW, "--cell", "1",
            ],
            None,
        );
        assert_eq!(output.exit, 0, "{}", output.stderr);
        machine_output(&output);
        assert!(snapshot(&directory.0).is_empty());
    }
    for world in [
        format!("sim:W-{}", "12".repeat(32)),
        format!("replay:{}", "34".repeat(32)),
    ] {
        assert_refusal(
            &invoke(
                &["ledger", "head", "--store", &store, "--world", &world],
                None,
            ),
            217,
            6,
        );
    }
    assert!(snapshot(&directory.0).is_empty());
}

#[test]
fn offline_committed_fixture_is_readable_without_recovery_or_tail_changes() {
    let directory = TestDir::new();
    let object = cas_fixture(&directory.0, b"retained CLI evidence");
    let head = committed_fixture(
        &directory.0,
        CELL_EVID,
        &shadow("syn-cli-test"),
        object.root,
    );
    let before = snapshot(&directory.0);
    let store = directory.argument();
    for verb in ["head", "verify"] {
        let output = invoke(
            &[
                "ledger",
                verb,
                "--store",
                &store,
                "--world",
                SHADOW,
                "--cell",
                "CELL-EVID",
            ],
            None,
        );
        assert_eq!(output.exit, 0, "{}", output.stderr);
        let value = machine_output(&output);
        let rows = value
            .get(if verb == "head" { "heads" } else { "cells" })
            .and_then(Value::as_array)
            .unwrap();
        assert_eq!(rows.len(), 1);
        let stored_head = rows[0].get("head").unwrap();
        assert_eq!(stored_head.get("seq").and_then(Value::as_int), Some(1));
        let expected = head.digest().to_string();
        assert_eq!(
            stored_head.get("digest").and_then(Value::as_str),
            Some(expected.as_str())
        );
        if verb == "verify" {
            assert_eq!(
                value.get("verdict").and_then(Value::as_str),
                Some("verified")
            );
            for (field, expected) in [
                ("record_count", 1),
                ("dependency_record_count", 0),
                ("cas_root_count", 1),
                ("cas_object_count", 2),
                ("payload_bytes", object.len as i128),
            ] {
                assert_eq!(rows[0].get(field).and_then(Value::as_int), Some(expected));
            }
        }
        assert_eq!(snapshot(&directory.0), before);
    }
    assert!(!directory.0.join("ledger/1/writer.lock").exists());
}

#[test]
fn ledger_verification_checks_retained_evidence_and_never_repairs_it() {
    let directory = TestDir::new();
    let object = cas_fixture(&directory.0, b"evidence that will be lost");
    committed_fixture(
        &directory.0,
        CELL_EVID,
        &shadow("syn-cli-test"),
        object.root,
    );
    let lost = object_path(&directory.0, object.chunks[0]);
    fs::remove_file(&lost).unwrap();
    let before = snapshot(&directory.0);
    let store = directory.argument();

    let head = invoke(
        &[
            "ledger", "head", "--store", &store, "--world", SHADOW, "--cell", "1",
        ],
        None,
    );
    assert_eq!(head.exit, 0, "{}", head.stderr);
    assert_refusal(
        &invoke(
            &[
                "ledger", "verify", "--store", &store, "--world", SHADOW, "--cell", "1",
            ],
            None,
        ),
        218,
        8,
    );
    assert!(!lost.exists());
    assert_eq!(snapshot(&directory.0), before);
}

#[test]
fn selectors_preserve_complete_world_metadata_from_committed_headers() {
    let golden = include_str!("../../fforest-ledger/tests/golden/ledger-v1.txt");
    for name in ["world_sim", "world_replay", "world_shadow", "world_real"] {
        let (_, hex) = golden
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find(|(key, _)| *key == name)
            .unwrap();
        let bytes: Vec<u8> = hex
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let (header, used) = decode_segment_header_prefix(&bytes).unwrap();
        assert_eq!(used, bytes.len());
        let selected = match &header.world {
            WorldKind::Sim { world, .. } => format!("sim:W-{}", world.0),
            WorldKind::Replay { as_of } => format!("replay:{}", as_of.anchor().digest()),
            WorldKind::Shadow { tenant } => format!("shadow:{}", tenant.as_str()),
            WorldKind::Real { tenant } => format!("real:{}", tenant.as_str()),
        };
        let directory = TestDir::new();
        let object = cas_fixture(&directory.0, b"complete stored world");
        committed_fixture(&directory.0, CELL_EVID, &header.world, object.root);
        let before = snapshot(&directory.0);
        let store = directory.argument();
        let output = invoke(
            &[
                "ledger", "verify", "--store", &store, "--world", &selected, "--cell", "1",
            ],
            None,
        );
        assert_eq!(output.exit, 0, "{name}: {}", output.stderr);
        let value = machine_output(&output);
        assert_eq!(
            WorldKind::from_value(value.get("world").unwrap()).unwrap(),
            header.world
        );
        assert_eq!(snapshot(&directory.0), before);
    }
}

#[test]
fn selected_world_is_checked_against_stored_identity_in_every_cell() {
    let directory = TestDir::new();
    let object = cas_fixture(&directory.0, b"world-bound evidence");
    committed_fixture(
        &directory.0,
        CELL_EVID,
        &shadow("syn-cli-test"),
        object.root,
    );
    let store = directory.argument();
    let before = snapshot(&directory.0);
    assert_refusal(
        &invoke(
            &[
                "ledger",
                "head",
                "--store",
                &store,
                "--world",
                "shadow:syn-other-tenant",
                "--cell",
                "1",
            ],
            None,
        ),
        308,
        7,
    );
    assert_eq!(snapshot(&directory.0), before);

    committed_fixture(
        &directory.0,
        CELL_CLAIM,
        &shadow("syn-other-tenant"),
        object.root,
    );
    let before = snapshot(&directory.0);
    assert_refusal(
        &invoke(
            &[
                "ledger", "verify", "--store", &store, "--world", SHADOW, "--cell", "1",
            ],
            None,
        ),
        218,
        8,
    );
    assert_eq!(snapshot(&directory.0), before);
}

#[test]
fn cas_get_and_verify_return_canonical_results_without_writes() {
    let directory = TestDir::new();
    let payload = b"CLI payload";
    let object = cas_fixture(&directory.0, payload);
    let root = object.root.to_string();
    let store = directory.argument();
    let before = snapshot(&directory.0);
    for verb in ["get", "verify"] {
        let output = invoke(
            &[
                "ledger", "cas", verb, &root, "--store", &store, "--world", SHADOW,
            ],
            None,
        );
        assert_eq!(output.exit, 0, "{}", output.stderr);
        let value = machine_output(&output);
        assert_eq!(
            value.get("root").and_then(Value::as_str),
            Some(root.as_str())
        );
        assert_eq!(
            value.get("len").and_then(Value::as_int),
            Some(payload.len() as i128)
        );
        if verb == "get" {
            let hex: String = payload.iter().map(|byte| format!("{byte:02x}")).collect();
            assert_eq!(
                value.get("payload").and_then(Value::as_str),
                Some(hex.as_str())
            );
        } else {
            assert_eq!(value.get("object_count").and_then(Value::as_int), Some(2));
        }
        assert_eq!(snapshot(&directory.0), before);
    }
}

#[test]
fn missing_requested_cas_root_is_dangling_but_missing_child_is_corruption() {
    let directory = TestDir::new();
    let store = directory.argument();
    let absent = Digest32([0x5a; 32]).to_string();
    for verb in ["get", "verify"] {
        assert_refusal(
            &invoke(
                &[
                    "ledger", "cas", verb, &absent, "--store", &store, "--world", SHADOW,
                ],
                None,
            ),
            217,
            6,
        );
    }
    assert!(snapshot(&directory.0).is_empty());

    let object = cas_fixture(&directory.0, b"root retained but child missing");
    let root = object.root.to_string();
    let child = object_path(&directory.0, object.chunks[0]);
    fs::remove_file(&child).unwrap();
    let before = snapshot(&directory.0);
    assert!(object_path(&directory.0, object.root).exists());
    for verb in ["get", "verify"] {
        assert_refusal(
            &invoke(
                &[
                    "ledger", "cas", verb, &root, "--store", &store, "--world", SHADOW,
                ],
                None,
            ),
            218,
            8,
        );
        assert!(!child.exists());
        assert_eq!(snapshot(&directory.0), before);
    }
}

#[test]
fn cas_payload_budget_and_corruption_have_distinct_failures() {
    let directory = TestDir::new();
    let payload = b"more than two bytes";
    let object = cas_fixture(&directory.0, payload);
    let root = object.root.to_string();
    let store = directory.argument();
    let before = snapshot(&directory.0);
    for verb in ["get", "verify"] {
        let output = invoke(
            &[
                "ledger",
                "cas",
                verb,
                &root,
                "--store",
                &store,
                "--world",
                SHADOW,
                "--max-bytes",
                "2",
            ],
            None,
        );
        assert_eq!(output.exit, 4, "{}", output.stderr);
        let value = machine_output(&output);
        assert_eq!(value.get("code"), Some(&Value::Null));
        assert!(
            std::str::from_utf8(&output.stdout)
                .unwrap()
                .contains("resource_limit")
        );
        assert_eq!(snapshot(&directory.0), before);
    }
    let leaf = object_path(&directory.0, object.chunks[0]);
    let mut corrupt = payload.to_vec();
    corrupt[0] ^= 1;
    fs::write(&leaf, corrupt).unwrap();
    let before = snapshot(&directory.0);
    for verb in ["get", "verify"] {
        assert_refusal(
            &invoke(
                &[
                    "ledger", "cas", verb, &root, "--store", &store, "--world", SHADOW,
                ],
                None,
            ),
            218,
            8,
        );
        assert_eq!(snapshot(&directory.0), before);
    }
}

#[test]
fn cas_byte_windows_verify_all_leaves_and_keep_absolute_offsets() {
    let directory = TestDir::new();
    // The first two leaves share a digest. A window spanning them must return
    // the suffix and prefix in occurrence order, even with the leaf cache.
    let mut chunk = vec![0xab; cas::CHUNK_SIZE];
    chunk[0] = 0x01;
    chunk[cas::CHUNK_SIZE - 1] = 0xfe;
    let mut payload = chunk.repeat(2);
    payload.extend_from_slice(b"end");
    let object = cas_fixture(&directory.0, &payload);
    let root = object.root.to_string();
    let store = directory.argument();
    let get = |offset: u64, length: u64| {
        invoke(
            &[
                "ledger",
                "cas",
                "get",
                &root,
                "--store",
                &store,
                "--world",
                SHADOW,
                "--offset",
                &offset.to_string(),
                "--length",
                &length.to_string(),
            ],
            None,
        )
    };

    let result = get(cas::CHUNK_SIZE as u64 - 1, 2);
    assert_eq!(result.exit, 0, "{}", result.stderr);
    let value = machine_output(&result);
    assert_eq!(value.get("payload").and_then(Value::as_str), Some("fe01"));
    assert_eq!(
        value.get("len").and_then(Value::as_int),
        Some(i128::from(object.len))
    );
    assert_eq!(value.get("returned_len").and_then(Value::as_int), Some(2));
    assert_eq!(
        value.get("offset").and_then(Value::as_int),
        Some(cas::CHUNK_SIZE as i128 - 1)
    );
    assert_eq!(value.get("chunk_count").and_then(Value::as_int), Some(3));
    assert!(value.get("chunks").is_none());

    for (offset, expected) in [(object.len - 1, "64"), (object.len, "")] {
        let result = get(offset, 8);
        assert_eq!(result.exit, 0, "{}", result.stderr);
        assert_eq!(
            machine_output(&result)
                .get("payload")
                .and_then(Value::as_str),
            Some(expected)
        );
    }
    assert_refusal(&get(object.len + 1, 1), 110, 2);
    assert_eq!(get(0, 64 * 1024 * 1024 + 1).exit, 4);
    // The verification budget applies to the whole object, not the window.
    let limited = invoke(
        &[
            "ledger",
            "cas",
            "get",
            &root,
            "--store",
            &store,
            "--world",
            SHADOW,
            "--length",
            "1",
            "--max-bytes",
            "1",
        ],
        None,
    );
    assert_eq!(limited.exit, 4, "{}", limited.stderr);
    let prefix = invoke(
        &[
            "ledger", "cas", "get", &root, "--store", &store, "--world", SHADOW, "--length", "1",
        ],
        None,
    );
    assert_eq!(prefix.exit, 0, "{}", prefix.stderr);
    assert_eq!(
        machine_output(&prefix)
            .get("payload")
            .and_then(Value::as_str),
        Some("01")
    );

    // Corrupt only the suffix, outside both the first byte and an empty view.
    fs::write(object_path(&directory.0, object.chunks[2]), b"bad").unwrap();
    for length in [0, 1] {
        let result = get(0, length);
        assert_refusal(&result, 218, 8);
        assert!(machine_output(&result).get("payload").is_none());
    }
}

mod handlers {
    use super::*;
    use fforest_cli::verbs::generated::built_verbs;
    use fforest_core::ids::{KernelRef, PersonId, Principal, RoleId, Sha256};
    use fforest_ledger::cas::CasStore;
    use fforest_ledger::humanact::{UnsignedHumanActBody, synthetic_keypair};
    use fforest_ledger::replay::{
        Certificate, CertificateDraft, DeterminismClass, KernelRegistry, TraceEntry, build_digest,
        encode_trace, seed_plan_id, semantics_digest,
    };
    use fforest_ledger::verbs::{
        ALL_CELLS, DEFAULT_MAX_BYTES, act_digest_json, cas_get_json, cas_verify_json,
        cert_show_json, head_json, verify_json,
    };

    #[test]
    fn ledger_own_adapters() {
        let names: Vec<&str> = built_verbs().iter().map(|v| v.name).collect();
        for expected in [
            "ledger act commit",
            "ledger act digest",
            "ledger anchor",
            "ledger cas get",
            "ledger cas verify",
            "ledger cert show",
            "ledger head",
            "ledger verify",
        ] {
            assert!(
                names.contains(&expected),
                "generated table missing BD-070 adapter `{expected}`: {names:?}"
            );
        }

        // Verify exact P-8 byte parity between generated bin dispatch and library functions.
        let dir = TestDir::new();
        let store = dir.argument();
        let world_val = WorldKind::Shadow {
            tenant: TenantId::new("syn-cli-test").unwrap(),
        };

        // 1. head & verify on empty store
        let bin_head = invoke(
            &["ledger", "head", "--store", &store, "--world", SHADOW],
            None,
        );
        assert_eq!(bin_head.exit, 0, "{}", bin_head.stderr);
        let mut lib_head =
            canonical::encode(&head_json(&dir.0, &world_val, &ALL_CELLS).unwrap()).unwrap();
        lib_head.push(b'\n');
        assert_eq!(bin_head.stdout, lib_head);

        let bin_verify = invoke(
            &["ledger", "verify", "--store", &store, "--world", SHADOW],
            None,
        );
        assert_eq!(bin_verify.exit, 0, "{}", bin_verify.stderr);
        let mut lib_verify = canonical::encode(
            &verify_json(&dir.0, &world_val, &ALL_CELLS, DEFAULT_MAX_BYTES).unwrap(),
        )
        .unwrap();
        lib_verify.push(b'\n');
        assert_eq!(bin_verify.stdout, lib_verify);

        // 2. cas get, cas verify, cert show on a real FMT-CERT-1 object in CAS
        let mut cas = CasStore::open(&dir.0).unwrap();
        let reg_bytes =
            fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries/kernels.toml"))
                .unwrap();
        let reg = KernelRegistry::parse("registries/kernels.toml", &reg_bytes).unwrap();
        let in1 = cas.put_bytes(b"cli-in").unwrap().root;
        let out1 = cas.put_bytes(b"cli-out").unwrap().root;
        let trace_bytes = encode_trace(&[TraceEntry {
            step: 0,
            kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
            class: DeterminismClass::BitwisePortable,
            output: out1,
        }])
        .unwrap();
        let trace_root = cas.put_bytes(&trace_bytes).unwrap().root;
        let cert = Certificate::new(
            CertificateDraft {
                inputs: vec![in1],
                semantics: semantics_digest(
                    "0c02079000000000000000000000000000000000",
                    "ieee754-det-v1",
                )
                .unwrap(),
                build: build_digest(
                    "nightly-2026-08-31",
                    "x86_64-unknown-linux-gnu",
                    Sha256([0xAA; 32]),
                )
                .unwrap(),
                seed_plan: seed_plan_id(Digest32([0xBB; 32]), &[0]),
                class: DeterminismClass::BitwisePortable,
                kernels: vec![KernelRef::new("toy-bitwise-kernel").unwrap()],
                output: out1,
                trace: trace_root,
            },
            &[],
            &reg,
        )
        .unwrap();
        let cert_root = cas.put_bytes(&cert.encode().unwrap()).unwrap().root;
        let cert_hex = cert_root.to_hex();

        let bin_get = invoke(
            &[
                "ledger", "cas", "get", &cert_hex, "--store", &store, "--world", SHADOW,
            ],
            None,
        );
        assert_eq!(bin_get.exit, 0, "{}", bin_get.stderr);
        let mut lib_get = canonical::encode(
            &cas_get_json(&dir.0, &world_val, cert_root, DEFAULT_MAX_BYTES, None).unwrap(),
        )
        .unwrap();
        lib_get.push(b'\n');
        assert_eq!(bin_get.stdout, lib_get);

        let bin_cver = invoke(
            &[
                "ledger", "cas", "verify", &cert_hex, "--store", &store, "--world", SHADOW,
            ],
            None,
        );
        assert_eq!(bin_cver.exit, 0, "{}", bin_cver.stderr);
        let mut lib_cver = canonical::encode(
            &cas_verify_json(&dir.0, &world_val, cert_root, DEFAULT_MAX_BYTES).unwrap(),
        )
        .unwrap();
        lib_cver.push(b'\n');
        assert_eq!(bin_cver.stdout, lib_cver);

        let bin_cert = invoke(
            &[
                "ledger", "cert", "show", &cert_hex, "--store", &store, "--world", SHADOW,
            ],
            None,
        );
        assert_eq!(bin_cert.exit, 0, "{}", bin_cert.stderr);
        let mut lib_cert = canonical::encode(
            &cert_show_json(&dir.0, &world_val, cert_root, DEFAULT_MAX_BYTES).unwrap(),
        )
        .unwrap();
        lib_cert.push(b'\n');
        assert_eq!(bin_cert.stdout, lib_cert);

        // 3. act digest (unbound, no --world required)
        let (_pk, key_id) = synthetic_keypair(&[0x55; 32]);
        let unsigned = UnsignedHumanActBody {
            actor: Principal::Human {
                person: PersonId::new("owner-01").unwrap(),
                role: RoleId::new("owner").unwrap(),
            },
            key: key_id,
            scope: Digest32([0xAA; 32]),
            subject: Digest32([0xBB; 32]),
            effective: ForestTime::from_micros(1_772_323_200_000_000),
            act: "approve-fixture-case".to_owned(),
        };
        let body_bytes = unsigned.encode_p8().unwrap();
        let body_file = dir.0.join("act.json");
        fs::write(&body_file, &body_bytes).unwrap();
        let body_str = body_file.to_str().unwrap();

        let bin_digest = invoke(&["ledger", "act", "digest", "--body", body_str], None);
        assert_eq!(bin_digest.exit, 0, "{}", bin_digest.stderr);
        let mut lib_digest = canonical::encode(&act_digest_json(&body_bytes).unwrap()).unwrap();
        lib_digest.push(b'\n');
        assert_eq!(bin_digest.stdout, lib_digest);

        // 4. act commit missing --cell and --cell CELL-GYM refuse 110/2 with where_ == "arg.--cell"
        let fake_sig = "00".repeat(64);
        let missing_cell = invoke(
            &[
                "ledger", "act", "commit", "--body", body_str, "--sig", &fake_sig, "--world",
                SHADOW,
            ],
            None,
        );
        assert_refusal(&missing_cell, 110, 2);
        assert_eq!(
            machine_output(&missing_cell)
                .get("where")
                .and_then(Value::as_str),
            Some("arg.--cell")
        );

        let gym_cell = invoke(
            &[
                "ledger", "act", "commit", "--cell", "CELL-GYM", "--body", body_str, "--sig",
                &fake_sig, "--world", SHADOW,
            ],
            None,
        );
        assert_refusal(&gym_cell, 110, 2);
        assert_eq!(
            machine_output(&gym_cell)
                .get("where")
                .and_then(Value::as_str),
            Some("arg.--cell")
        );

        // 5. anchor without fforest-ledger-operator group refuses 330/7 pre-handler.
        if !fforest_ledger::verbs::GroupChecker::in_group(
            &fforest_ledger::verbs::OsGroupChecker,
            fforest_ledger::verbs::OPERATOR_GROUP,
        ) {
            let denied = invoke(
                &["ledger", "anchor", "--store", &store, "--world", SHADOW],
                None,
            );
            assert_refusal(&denied, 330, 7);
        }
    }

    #[test]
    fn replay_adapter() {
        use fforest_core::canonical::{self, Canonical};
        use fforest_core::ids::{CampaignId, CertRef};
        use fforest_ledger::replay::{
            DirSealedStatus, KernelCatalog, MemoryReaderIndex, MemoryRetentionIndex,
            default_m0_kernel_registry, replay_in_store,
        };

        // Generated dispatch table exposes `ledger replay`.
        assert!(
            fforest_cli::verbs::generated::built_verbs()
                .iter()
                .any(|v| v.name == "ledger replay")
        );

        let golden_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fforest-ledger/tests/golden/replay");
        let manifest_val =
            canonical::decode(&fs::read(golden_dir.join("manifest.json")).unwrap()).unwrap();
        let toy_cert =
            Digest32::from_value(manifest_val.get("cert_cas_root").unwrap()).unwrap();
        let one_ulp_cert =
            Digest32::from_value(manifest_val.get("one_ulp_cert_cas_root").unwrap()).unwrap();
        let store = golden_dir.to_str().unwrap();

        // 1. CLI stdout for the golden toy certificate equals library P-8 report bytes (+ newline).
        let bin_match = invoke(
            &[
                "ledger",
                "replay",
                &toy_cert.to_hex(),
                "--store",
                store,
                "--world",
                SHADOW,
            ],
            None,
        );
        assert_eq!(bin_match.exit, 0, "{}", bin_match.stderr);
        let reg = default_m0_kernel_registry();
        let catalog = KernelCatalog::m0_default();
        let lib_report = replay_in_store(
            &golden_dir,
            CertRef(toy_cert),
            None,
            &MemoryRetentionIndex::new(),
            &MemoryReaderIndex::new(),
            &DirSealedStatus::new(golden_dir.join("sealed/status")),
            &reg,
            &catalog,
            None,
        )
        .unwrap();
        let mut expected_bytes = lib_report.to_p8_bytes().unwrap();
        expected_bytes.push(b'\n');
        assert_eq!(bin_match.stdout, expected_bytes);

        // 2. One-ulp certificate refuses 219/8 naming toy-bitwise-kernel and BitwisePortable.
        let bin_div = invoke(
            &[
                "ledger",
                "replay",
                &one_ulp_cert.to_hex(),
                "--store",
                store,
                "--world",
                SHADOW,
            ],
            None,
        );
        assert_refusal(&bin_div, 219, 8);
        let div_where = machine_output(&bin_div)
            .get("where")
            .and_then(Value::as_str)
            .unwrap()
            .to_owned();
        assert!(div_where.contains("kernel=toy-bitwise-kernel"), "{div_where}");
        assert!(div_where.contains("class=BitwisePortable"), "{div_where}");

        // 3. Absent certificate without --campaign refuses 217/6.
        let absent_hex = Digest32([0x99; 32]).to_hex();
        let bin_absent = invoke(
            &[
                "ledger",
                "replay",
                &absent_hex,
                "--store",
                store,
                "--world",
                SHADOW,
            ],
            None,
        );
        assert_refusal(&bin_absent, 217, 6);

        // 4. --campaign dispatches solely to SealedStatus and returns status bytes verbatim.
        let tmp = TestDir::new();
        let camp = CampaignId(Digest32([0x55; 32]));
        let status_dir = tmp.0.join("sealed/status");
        fs::create_dir_all(&status_dir).unwrap();
        let status_bytes = canonical::encode(&Value::object([
            ("campaign", camp.to_value()),
            ("finalized_replays_matched", Value::Bool(true)),
            ("status", Value::str("ok")),
        ]))
        .unwrap();
        fs::write(status_dir.join(format!("{}.json", camp.0.to_hex())), &status_bytes).unwrap();
        let bin_sealed = invoke(
            &[
                "ledger",
                "replay",
                &absent_hex,
                "--campaign",
                &camp.0.to_hex(),
                "--store",
                &tmp.argument(),
                "--world",
                SHADOW,
            ],
            None,
        );
        assert_eq!(bin_sealed.exit, 0, "{}", bin_sealed.stderr);
        let mut expected_sealed = status_bytes;
        expected_sealed.push(b'\n');
        assert_eq!(bin_sealed.stdout, expected_sealed);
    }

    #[test]
    fn bundle_verify_adapter() {
        use fforest_core::ids::{Anchor, FamilyDigest, HostId, KernelRef, Sha256, TruthCommitment, WorldId};
        use fforest_core::kernelctl::DeterminismClass;
        use fforest_ledger::bundle::{BundleManifest, BundleRegistration, verify_bundle};
        use fforest_ledger::cas::CasStore;
        use fforest_ledger::replay::{
            Certificate, CertificateDraft, TraceEntry, build_digest, default_m0_kernel_registry,
            encode_trace, seed_plan_id, semantics_digest,
        };

        // Generated dispatch table exposes `ledger bundle verify`.
        assert!(
            fforest_cli::verbs::generated::built_verbs()
                .iter()
                .any(|v| v.name == "ledger bundle verify")
        );

        // 1. Clean bundle (anchor + cert + Sim registration): CLI stdout == library P-8 bytes + '\n'.
        let tmp = TestDir::new();
        let mut cas = CasStore::open(&tmp.0).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let inp = cas.put_bytes(b"cli-bundle-in").unwrap().root;
        let outp = cas.put_bytes(b"cli-bundle-out").unwrap().root;
        let tr = cas
            .put_bytes(
                &encode_trace(&[TraceEntry {
                    step: 0,
                    kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
                    class: DeterminismClass::BitwisePortable,
                    output: outp,
                }])
                .unwrap(),
            )
            .unwrap()
            .root;
        let reg = default_m0_kernel_registry();
        let cert = Certificate::new(
            CertificateDraft {
                inputs: vec![inp],
                semantics: semantics_digest(
                    "0123456789abcdef0123456789abcdef01234567",
                    "ieee754-det-v1",
                )
                .unwrap(),
                build: build_digest(
                    "nightly-2026-08-31",
                    "x86_64-unknown-linux-gnu",
                    Sha256([0xAA; 32]),
                )
                .unwrap(),
                seed_plan: seed_plan_id(Digest32([0xBB; 32]), &[0]),
                class: DeterminismClass::BitwisePortable,
                kernels: vec![KernelRef::new("toy-bitwise-kernel").unwrap()],
                output: outp,
                trace: tr,
            },
            &[],
            &reg,
        )
        .unwrap();
        let cert_root = cas.put_bytes(&cert.encode().unwrap()).unwrap().root;
        let sim_reg = BundleRegistration {
            world: WorldKind::Sim {
                world: WorldId(Digest32([0x12; 32])),
                truth: TruthCommitment::new(
                    FamilyDigest(Digest32([0x22; 32])),
                    Digest32([0x34; 32]),
                    Vec::new(),
                    HostId::new("syn-sealer").unwrap(),
                )
                .unwrap(),
            },
            head: head.clone(),
            remote: "git.witness.example".to_owned(),
            outcome_claim_roots: vec![],
        };
        let reg_root = cas.put_bytes(&sim_reg.encode_p8().unwrap()).unwrap().root;
        let manifest = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![cert_root],
            witness_roots: vec![],
            registrations: vec![reg_root],
        };
        fs::write(tmp.0.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let bpath = tmp.argument();
        let bin_ok = invoke(
            &["ledger", "bundle", "verify", &bpath, "--world", SHADOW],
            None,
        );
        assert_eq!(bin_ok.exit, 0, "{}", bin_ok.stderr);
        let mut lib_bytes = verify_bundle(&tmp.0).unwrap().to_p8_bytes().unwrap();
        lib_bytes.push(b'\n');
        assert_eq!(bin_ok.stdout, lib_bytes);

        // 2. Checked-in golden bundle without trusted FFOREST_WITNESS_KEYS fails closed with 225/3.
        let golden_clean = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fforest-ledger/tests/golden/bundle/clean");
        let bin_untrusted = invoke(
            &[
                "ledger",
                "bundle",
                "verify",
                golden_clean.to_str().unwrap(),
                "--world",
                SHADOW,
            ],
            None,
        );
        assert_refusal(&bin_untrusted, 225, 3);

        // 3. Flipped CAS byte refuses 218/8.
        let cert_hex = cert_root.to_hex();
        let cert_blob = tmp.0.join("cas").join(&cert_hex[..2]).join(&cert_hex);
        let mut raw = fs::read(&cert_blob).unwrap();
        raw[0] ^= 0x01;
        fs::write(&cert_blob, &raw).unwrap();
        let bin_bad = invoke(
            &["ledger", "bundle", "verify", &bpath, "--world", SHADOW],
            None,
        );
        assert_refusal(&bin_bad, 218, 8);
    }
}
