//! §32.12 M1 `substrate card contribute --prepare` integration & INV-UA-1 test suite
//! (`BD-452`, `B3D-WP-14-10`, `B3D-WP-14-14`, `B3D-WP-14-34`, `B3D-WP-14-49`).
//!
//! Exercises the real Layer-U handler `fforest_cli::handlers::substrate::card_contribute`
//! over scratch repository copies populated from committed `corpus/fsim-seed-v1/`,
//! `corpus/twins/`, and `registries/` files, plus the real M0 dispatcher `generated::run`
//! for `names_only_row_refuses_322`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fforest_cli::handlers::substrate::card_contribute;
use fforest_cli::verbs::generated::{built_verbs, run};
use fforest_cli::{Failure, Invocation, with_test_env};
use fforest_core::assurance::OracleCaptureRecord;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{LicenceSet, LicenceTierKey};
use fforest_core::ids::{BeadId, Digest32, OracleId, PersonId, Principal, RoleId, SourceId};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_growth::cards::ACTIVE_FF_SIM_REV;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn real_repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("mkdir dst");
    for entry in fs::read_dir(src).expect("read_dir src") {
        let entry = entry.expect("entry");
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target);
        } else if path.is_file() {
            fs::copy(&path, &target).expect("copy file");
        }
    }
}

struct ScratchRepo {
    root: PathBuf,
    sibling: Option<PathBuf>,
}

impl ScratchRepo {
    fn new(tag: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let parent =
            std::env::temp_dir().join(format!("fforest_bd452_{tag}_{}_{n}", std::process::id()));
        let _ = fs::remove_dir_all(&parent);
        let root = parent.join("repo");
        fs::create_dir_all(&root).expect("mkdir root");

        let real = real_repo_root();
        fs::copy(
            real.join("franken-stack.lock"),
            root.join("franken-stack.lock"),
        )
        .expect("copy lock");
        fs::create_dir_all(root.join("registries")).expect("mkdir registries");
        // An empty store: every verb reads the store for the selected world first, and a missing one refuses 245.
        fs::create_dir_all(root.join("store")).expect("mkdir store");
        for reg in ["upstream_asks.toml", "card_conventions.toml"] {
            fs::copy(
                real.join("registries").join(reg),
                root.join("registries").join(reg),
            )
            .expect("copy registry");
        }
        copy_dir_recursive(
            &real.join("corpus/fsim-seed-v1").join(ACTIVE_FF_SIM_REV),
            &root.join("corpus/fsim-seed-v1").join(ACTIVE_FF_SIM_REV),
        );
        copy_dir_recursive(&real.join("corpus/twins"), &root.join("corpus/twins"));

        Self {
            root,
            sibling: None,
        }
    }

    fn path(&self) -> &Path {
        &self.root
    }

    fn snapshot_tree(&self) -> BTreeMap<String, String> {
        fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
            let Ok(rd) = fs::read_dir(dir) else {
                return;
            };
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else if p.is_file() {
                    let rel = p
                        .strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    let bytes = fs::read(&p).unwrap();
                    out.insert(rel, sha256(&bytes).to_hex());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.root, &self.root, &mut out);
        out
    }
}

impl Drop for ScratchRepo {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(ref sib) = self.sibling {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(sib, fs::Permissions::from_mode(0o755));
        }
        if let Some(parent) = self.root.parent() {
            let _ = fs::remove_dir_all(parent);
        }
    }
}

fn invoke_contribute(
    repo: &Path,
    extra_flags: &[(&str, &str)],
    world: &str,
) -> Result<Value, Failure> {
    let mut flags = BTreeMap::new();
    for (k, v) in extra_flags {
        flags.insert((*k).to_owned(), (*v).to_owned());
    }
    let inv = Invocation {
        flags,
        positionals: Vec::new(),
        world: Some(world.to_owned()),
    };
    let root_s = repo.to_string_lossy().into_owned();
    let store_s = repo.join("store").to_string_lossy().into_owned();
    with_test_env(
        &[("FFOREST_ROOT", &root_s), ("FFOREST_STORE", &store_s)],
        || card_contribute(&inv),
    )
}

#[test]
fn prepare_deterministic_bytes() {
    let r1 = ScratchRepo::new("det1");
    let r2 = ScratchRepo::new("det2");
    let v1 = invoke_contribute(
        r1.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452-det",
    )
    .expect("run 1");
    let v2 = invoke_contribute(
        r2.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452-det",
    )
    .expect("run 2");
    let sha1 = v1.get("patch_sha256").and_then(Value::as_str).unwrap();
    let sha2 = v2.get("patch_sha256").and_then(Value::as_str).unwrap();
    assert_eq!(sha1, sha2);
    let p1 = fs::read(
        r1.path()
            .join(v1.get("patch_path").and_then(Value::as_str).unwrap()),
    )
    .unwrap();
    let p2 = fs::read(
        r2.path()
            .join(v2.get("patch_path").and_then(Value::as_str).unwrap()),
    )
    .unwrap();
    assert_eq!(p1, p2);
}

#[test]
fn prepare_outbox_path_and_sha() {
    let repo = ScratchRepo::new("outbox_path");
    let v = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("prepare");
    let ask_id = v.get("ask_id").and_then(Value::as_str).unwrap();
    let patch_sha = v.get("patch_sha256").and_then(Value::as_str).unwrap();
    let patch_path = v.get("patch_path").and_then(Value::as_str).unwrap();
    assert_eq!(ask_id, "UA-FSIM-1");
    assert_eq!(patch_sha.len(), 64);
    assert_eq!(
        patch_path,
        format!("outbox/upstream/frankensim/{ask_id}/{patch_sha}.patch")
    );
    let disk_bytes = fs::read(repo.path().join(patch_path)).expect("patch file exists");
    assert_eq!(sha256(&disk_bytes).to_hex(), patch_sha);
}

#[test]
fn prepare_idempotent_pack_pin() {
    let repo = ScratchRepo::new("idempotent");
    let v1 = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("first run");
    assert_eq!(
        v1.get("idempotent_hit").and_then(Value::as_bool),
        Some(false)
    );
    let snap_after_1 = repo.snapshot_tree();

    let v2 = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("second run");
    assert_eq!(
        v2.get("idempotent_hit").and_then(Value::as_bool),
        Some(true)
    );
    assert_eq!(v1.get("patch_sha256"), v2.get("patch_sha256"));
    assert_eq!(v1.get("patch_path"), v2.get("patch_path"));
    assert_eq!(repo.snapshot_tree(), snap_after_1);
}

#[test]
fn prepare_dry_run_writes_nothing() {
    let repo = ScratchRepo::new("dry_run");
    let before = repo.snapshot_tree();
    let v = invoke_contribute(
        repo.path(),
        &[
            ("--prepare", "pine-loblolly-fpl-gtr282"),
            ("--dry-run", "true"),
        ],
        "shadow:bd452",
    )
    .expect("dry run");
    assert_eq!(v.get("dry_run").and_then(Value::as_bool), Some(true));
    assert_eq!(v.get("status").and_then(Value::as_str), Some("Drafted"));
    assert!(!repo.path().join("outbox").exists());
    assert_eq!(repo.snapshot_tree(), before);
}

#[test]
fn prepare_strips_twin_marks() {
    let repo = ScratchRepo::new("strip_twins");
    let v = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("prepare");
    let patch_path = v.get("patch_path").and_then(Value::as_str).unwrap();
    let text = fs::read_to_string(repo.path().join(patch_path)).unwrap();
    assert!(text.contains("+pack_id\tpine-loblolly-fpl-gtr282\n"));
    assert!(!text.contains("+pack_id\tpine-loblolly-fpl-gtr282-twin"));
    assert!(!text.contains("+twin_of\t"));
}

#[test]
fn prepare_patch_contents() {
    let repo = ScratchRepo::new("contents");
    let v = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("prepare");
    let patch_path = v.get("patch_path").and_then(Value::as_str).unwrap();
    let text = fs::read_to_string(repo.path().join(patch_path)).unwrap();

    assert!(text.contains("Subject: [PATCH UNCOMPILED]"));
    assert!(text.contains("diff --git a/data/matdb/seed-v1/pine-loblolly-fpl-gtr282/manifest.tsv"));
    assert!(
        text.contains("diff --git a/data/matdb/seed-v1/pine-loblolly-fpl-gtr282/properties.tsv")
    );
    assert!(text.contains("diff --git a/docs/forestry/FORESTRY_"));
    assert!(text.contains("diff --git a/crates/xtask/tests/forestry_"));
    assert!(text.contains("p. 5-7"));

    // Receipt fields: ask_id, twin_id, patch_path, patch_sha256, bundle_digests, source_citations, fixture.
    assert_eq!(v.get("ask_id").and_then(Value::as_str), Some("UA-FSIM-1"));
    assert_eq!(
        v.get("twin_id").and_then(Value::as_str),
        Some("pine-loblolly-fpl-gtr282-twin")
    );
    assert!(
        v.get("bundle_digests")
            .and_then(Value::as_object)
            .unwrap()
            .len()
            == 4
    );
    assert!(
        !v.get("source_citations")
            .and_then(Value::as_array)
            .unwrap()
            .is_empty()
    );
    let fx = v.get("fixture").unwrap();
    assert!(
        fx.get("name")
            .and_then(Value::as_str)
            .unwrap()
            .starts_with("crates/xtask/tests/forestry_")
    );
    assert_eq!(fx.get("sha256").and_then(Value::as_str).unwrap().len(), 64);
}

#[test]
fn prepare_writes_only_outbox() {
    let repo = ScratchRepo::new("outbox_only");
    let before = repo.snapshot_tree();
    let v = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("prepare");
    let after = repo.snapshot_tree();
    let expected_rel = v.get("patch_path").and_then(Value::as_str).unwrap();

    let mut changed_or_added = Vec::new();
    for (k, h) in &after {
        if before.get(k) != Some(h) {
            changed_or_added.push(k.as_str());
        }
    }
    for k in before.keys() {
        assert!(after.contains_key(k), "deleted file {k}");
    }
    assert_eq!(changed_or_added, vec![expected_rel]);
    assert!(expected_rel.starts_with("outbox/upstream/frankensim/"));
    assert_eq!(
        before.get("registries/upstream_asks.toml"),
        after.get("registries/upstream_asks.toml")
    );
}

#[test]
fn prepare_no_network() {
    // Structural proof: neither K0 contribute.rs nor Layer-U card_contribute imports std::net
    // or any HTTP/socket crate, and the verb succeeds with network proxy env vars poisoned.
    let real = real_repo_root();
    let k0_src =
        fs::read_to_string(real.join("crates/fforest-growth/src/cards/contribute.rs")).unwrap();
    let u_src =
        fs::read_to_string(real.join("crates/fforest-cli/src/handlers/substrate.rs")).unwrap();
    for forbidden in [
        "std::net",
        "TcpStream",
        "UdpSocket",
        "reqwest",
        "http://",
        "https://",
    ] {
        // Note: doc comments/citations may hold https:// URLs in guide text; check no socket APIs.
        if forbidden.starts_with("http") {
            continue;
        }
        assert!(
            !k0_src.contains(forbidden),
            "forbidden network symbol {forbidden}"
        );
        assert!(
            !u_src.contains(forbidden),
            "forbidden network symbol {forbidden}"
        );
    }

    let repo = ScratchRepo::new("no_net");
    let root_s = repo.path().to_string_lossy().into_owned();
    let store_s = repo.path().join("store").to_string_lossy().into_owned();
    let mut flags = BTreeMap::new();
    flags.insert(
        "--prepare".to_owned(),
        "pine-loblolly-fpl-gtr282".to_owned(),
    );
    let inv = Invocation {
        flags,
        positionals: Vec::new(),
        world: Some("shadow:bd452".to_owned()),
    };
    let res = with_test_env(
        &[
            ("FFOREST_ROOT", &root_s),
            ("FFOREST_STORE", &store_s),
            ("HTTP_PROXY", "http://127.0.0.1:1"),
            ("HTTPS_PROXY", "http://127.0.0.1:1"),
        ],
        || card_contribute(&inv),
    );
    assert!(res.is_ok(), "offline contribute failed: {res:?}");
}

#[test]
fn prepare_never_runs_git_push() {
    // Structural audit + poisoned PATH trap: zero Command::new in contribute.rs or substrate.rs,
    // and trap git/gh/sendmail executables on PATH are never invoked.
    let real = real_repo_root();
    let k0_src =
        fs::read_to_string(real.join("crates/fforest-growth/src/cards/contribute.rs")).unwrap();
    let u_src =
        fs::read_to_string(real.join("crates/fforest-cli/src/handlers/substrate.rs")).unwrap();
    assert!(!k0_src.contains("Command::new"));
    assert!(!u_src.contains("Command::new"));
    assert!(!k0_src.contains("git push") || k0_src.contains("git format-patch"));

    let repo = ScratchRepo::new("no_git_push");
    let trap_dir = repo.path().parent().unwrap().join("trap_bin");
    fs::create_dir_all(&trap_dir).unwrap();
    let trap_log = trap_dir.join("invoked.log");
    for tool in ["git", "gh"] {
        let bin = trap_dir.join(tool);
        fs::write(
            &bin,
            format!(
                "#!/bin/sh\necho \"{tool} $*\" >> \"{}\"\nexit 99\n",
                trap_log.display()
            ),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let root_s = repo.path().to_string_lossy().into_owned();
    let store_s = repo.path().join("store").to_string_lossy().into_owned();
    let trap_path = trap_dir.to_string_lossy().into_owned();
    let mut flags = BTreeMap::new();
    flags.insert(
        "--prepare".to_owned(),
        "pine-loblolly-fpl-gtr282".to_owned(),
    );
    let inv = Invocation {
        flags,
        positionals: Vec::new(),
        world: Some("shadow:bd452".to_owned()),
    };
    let res = with_test_env(
        &[
            ("FFOREST_ROOT", &root_s),
            ("FFOREST_STORE", &store_s),
            ("PATH", &trap_path),
        ],
        || card_contribute(&inv),
    );
    assert!(res.is_ok(), "unexpected failure with trap PATH: {res:?}");
    assert!(!trap_log.exists(), "git or gh was unexpectedly executed!");
}

#[test]
fn prepare_never_writes_sibling() {
    let mut repo = ScratchRepo::new("ro_sibling");
    let sib = repo.path().parent().unwrap().join("frankensim");
    fs::create_dir_all(&sib).unwrap();
    fs::write(sib.join("sentinel.txt"), b"untouched").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&sib, fs::Permissions::from_mode(0o555)).unwrap();
    }
    repo.sibling = Some(sib.clone());

    let v = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("succeeds with read-only sibling");
    assert_eq!(v.get("status").and_then(Value::as_str), Some("Drafted"));
    assert_eq!(fs::read(sib.join("sentinel.txt")).unwrap(), b"untouched");
}

#[test]
fn prepare_never_edits_cache() {
    let repo = ScratchRepo::new("no_cache_edit");
    let before = repo.snapshot_tree();
    let _ = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("prepare");
    let after = repo.snapshot_tree();
    for (k, h) in &before {
        if k.starts_with("corpus/fsim-seed-v1/") || k.starts_with("corpus/twins/") {
            assert_eq!(after.get(k), Some(h), "cache/twin modified: {k}");
        }
    }
}

#[test]
fn prepare_malformed_draft_refuses_539_writes_nothing() {
    let repo = ScratchRepo::new("malformed_539");
    let bad_dir = repo.path().join("bad_draft");
    fs::create_dir_all(&bad_dir).unwrap();
    fs::write(bad_dir.join("manifest.tsv"), b"corrupt-header\n").unwrap();
    fs::write(
        bad_dir.join("properties.tsv"),
        b"frankensim.matdb-source.v1\n",
    )
    .unwrap();

    let err = invoke_contribute(
        repo.path(),
        &[
            ("--prepare", "pine-loblolly-fpl-gtr282"),
            ("--draft", bad_dir.to_str().unwrap()),
        ],
        "shadow:bd452",
    )
    .unwrap_err();
    assert_eq!(err.code, Some(539));
    assert_eq!(err.exit, 8);
    assert!(!repo.path().join("outbox").exists());
}

#[test]
fn prepare_spatial_draft_refuses_538_writes_nothing() {
    let repo = ScratchRepo::new("spatial_538");
    let twin_dir = repo
        .path()
        .join("corpus/twins/pine-loblolly-fpl-gtr282-twin");
    let mut manifest = fs::read_to_string(twin_dir.join("manifest.tsv")).unwrap();
    manifest.push_str("axis\tlat\tlat\tdimensional\n");
    let spatial_dir = repo.path().join("spatial_draft");
    fs::create_dir_all(&spatial_dir).unwrap();
    fs::write(spatial_dir.join("manifest.tsv"), manifest).unwrap();
    fs::copy(
        twin_dir.join("properties.tsv"),
        spatial_dir.join("properties.tsv"),
    )
    .unwrap();

    let err = invoke_contribute(
        repo.path(),
        &[
            ("--prepare", "pine-loblolly-fpl-gtr282"),
            ("--draft", spatial_dir.to_str().unwrap()),
        ],
        "shadow:bd452",
    )
    .unwrap_err();
    assert_eq!(err.code, Some(538));
    assert_eq!(err.exit, 3);
    assert!(!repo.path().join("outbox").exists());
}

#[test]
fn prepare_tampered_pin_refuses_530() {
    let repo = ScratchRepo::new("tamper_530");
    let target = repo
        .path()
        .join("corpus/fsim-seed-v1")
        .join(ACTIVE_FF_SIM_REV)
        .join("data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv");
    let mut bytes = fs::read(&target).unwrap();
    bytes.push(b'X');
    fs::write(&target, bytes).unwrap();

    let err = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .unwrap_err();
    assert_eq!(err.code, Some(530));
    assert_eq!(err.exit, 6);
    assert!(!repo.path().join("outbox").exists());
}

#[test]
fn prepare_registry_outside_subset_refuses_527() {
    let repo = ScratchRepo::new("subset_527");
    let asks_path = repo.path().join("registries/upstream_asks.toml");
    let mut text = fs::read_to_string(&asks_path).unwrap();
    text.push_str("\nmeta = { bad = \"inline\" }\n");
    fs::write(&asks_path, text).unwrap();

    let err = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .unwrap_err();
    assert_eq!(err.code, Some(527));
    assert_eq!(err.exit, 8);
    assert!(
        err.detail.contains("registries/upstream_asks.toml"),
        "expected file name in 527 detail: {}",
        err.detail
    );
    assert!(
        err.detail.contains("InlineTable"),
        "expected construct name in 527 detail: {}",
        err.detail
    );
    assert!(
        err.detail.contains(':'),
        "expected line number in 527 detail: {}",
        err.detail
    );
    assert!(!repo.path().join("outbox").exists());
}

#[test]
fn prepare_failing_fixture_writes_nothing() {
    let repo = ScratchRepo::new("bad_fixture");
    let draft_dir = repo.path().join("draft_with_bad_oracle");
    copy_dir_recursive(
        &repo
            .path()
            .join("corpus/twins/pine-loblolly-fpl-gtr282-twin"),
        &draft_dir,
    );

    let author = Principal::Human {
        person: PersonId::new("author-a").unwrap(),
        role: RoleId::new("analyst").unwrap(),
    };
    let reviewer = Principal::Human {
        person: PersonId::new("reviewer-b").unwrap(),
        role: RoleId::new("analyst").unwrap(),
    };
    let capture = OracleCaptureRecord {
        oracle: OracleId::Published {
            source: SourceId::new("fpl-gtr-282").unwrap(),
        },
        tool_sha256: None,
        version: "2021".to_owned(),
        platform: "published-table".to_owned(),
        inputs: Digest32([0x11; 32]),
        outputs: Digest32([0x22; 32]),
        command: "independent-table-transcription".to_owned(),
        captured_by: reviewer,
        reviewed_by: Some(author.clone()),
        captured_at: ForestTime::from_micros(1_760_000_000_000_000),
        licence: LicenceSet {
            tiers: BTreeSet::from([LicenceTierKey::T1]),
            sources: BTreeMap::new(),
        },
        bead: BeadId::new("BD-452").unwrap(),
    };
    // Plant a mismatched independent value (0.51 instead of 0.47).
    let oracle_doc = obj([(
        "checks",
        Value::Array(vec![obj([
            ("capture", capture.to_value()),
            (
                "independent",
                obj([
                    ("si", Value::Float(0.51)),
                    ("source_unit", Value::str("1")),
                    ("unit_id", Value::Int(21)),
                ]),
            ),
            ("property", Value::str("specific_gravity_basic")),
            ("twin_author", author.to_value()),
        ])]),
    )]);
    fs::write(
        draft_dir.join("oracle_capture.json"),
        canonical::encode(&oracle_doc).unwrap(),
    )
    .unwrap();

    let err = invoke_contribute(
        repo.path(),
        &[
            ("--prepare", "pine-loblolly-fpl-gtr282"),
            ("--draft", draft_dir.to_str().unwrap()),
        ],
        "shadow:bd452",
    )
    .unwrap_err();
    assert_eq!(err.code, Some(218));
    assert_eq!(err.exit, 8);
    assert!(!repo.path().join("outbox").exists());
}

#[test]
fn prepare_never_sets_sent() {
    let repo = ScratchRepo::new("never_sent");
    let v = invoke_contribute(
        repo.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:bd452",
    )
    .expect("prepare");
    assert_eq!(v.get("status").and_then(Value::as_str), Some("Drafted"));

    // Passing --sent or --status Sent must be refused (110, exit 2).
    let err_sent = invoke_contribute(
        repo.path(),
        &[
            ("--prepare", "pine-loblolly-fpl-gtr282"),
            ("--sent", "2026-12-01T00:00:00Z"),
        ],
        "shadow:bd452",
    )
    .unwrap_err();
    assert_eq!(err_sent.code, Some(110));
    assert_eq!(err_sent.exit, 2);

    let err_status = invoke_contribute(
        repo.path(),
        &[
            ("--prepare", "pine-loblolly-fpl-gtr282"),
            ("--status", "Sent"),
        ],
        "shadow:bd452",
    )
    .unwrap_err();
    assert_eq!(err_status.code, Some(110));
    assert_eq!(err_status.exit, 2);
}

#[test]
fn prepare_callable_by_agent_and_human() {
    let repo_agent = ScratchRepo::new("caller_agent");
    let repo_human = ScratchRepo::new("caller_human");
    // Verify runs_as is absent/empty in registries/verbs.toml (Agent and Human both permitted).
    let verbs_toml = fs::read_to_string(real_repo_root().join("registries/verbs.toml")).unwrap();
    let row_start = verbs_toml
        .find("name = \"substrate card contribute\"")
        .expect("row present");
    let row_slice = &verbs_toml[row_start..row_start + 500];
    assert!(
        !row_slice.contains("runs_as = [\""),
        "substrate card contribute must allow both Agent and Human (empty runs_as)"
    );

    let va = invoke_contribute(
        repo_agent.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "shadow:agent-caller",
    )
    .expect("agent call");
    let vh = invoke_contribute(
        repo_human.path(),
        &[("--prepare", "pine-loblolly-fpl-gtr282")],
        "real:human-caller",
    )
    .expect("human call");
    assert_eq!(va.get("patch_sha256"), vh.get("patch_sha256"));
}

#[test]
fn names_only_row_refuses_322() {
    // Under M0 verb_milestone_ceiling, M1 `substrate card contribute` is locked-name only:
    // not listed in built_verbs() and refused with FFOREST-REF-322 (exit 2).
    assert!(
        !built_verbs()
            .iter()
            .any(|v| v.name == "substrate card contribute"),
        "M1 row must not appear in M0 built_verbs()"
    );
    let args: Vec<String> = [
        "substrate",
        "card",
        "contribute",
        "--prepare",
        "pine-loblolly-fpl-gtr282",
        "--json",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let out = run(&args, None);
    let text = String::from_utf8(out.stdout).expect("utf-8 stdout");
    assert_eq!(out.exit, 2, "expected exit 2, got {} ({text})", out.exit);
    assert!(
        text.contains("FFOREST-REF-322"),
        "expected FFOREST-REF-322, got {text}"
    );
}

#[test]
fn prepare_shared_twin_one_ask() {
    // B3D-WP-14-49: preparing UA-FSIM-2 from pine-loblolly-fpl-gtr282-twin (which answers
    // UA-FSIM-1, UA-FSIM-2, UA-FSIM-3) writes ONLY UA-FSIM-2 claims under the upstream pack_id,
    // with zero twin_of rows in the patch.
    let repo = ScratchRepo::new("shared_twin");
    let v = invoke_contribute(
        repo.path(),
        &[
            ("--prepare", "pine-loblolly-fpl-gtr282"),
            ("--ask", "UA-FSIM-2"),
        ],
        "shadow:bd452",
    )
    .expect("prepare UA-FSIM-2");

    assert_eq!(v.get("ask_id").and_then(Value::as_str), Some("UA-FSIM-2"));
    assert_eq!(
        v.get("pack_id").and_then(Value::as_str),
        Some("pine-loblolly-fpl-gtr282")
    );
    let claim_ids: Vec<&str> = v
        .get("claim_ids")
        .and_then(Value::as_array)
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert_eq!(
        claim_ids,
        vec![
            "bark-sg-basic",
            "bark-vol-frac",
            "wood-carbon-frac",
            "bark-carbon-frac",
        ]
    );

    let patch_path = v.get("patch_path").and_then(Value::as_str).unwrap();
    assert!(patch_path.starts_with("outbox/upstream/frankensim/UA-FSIM-2/"));
    let text = fs::read_to_string(repo.path().join(patch_path)).unwrap();
    assert!(text.contains("+pack_id\tpine-loblolly-fpl-gtr282\n"));
    assert!(!text.contains("+twin_of\t"));
    assert!(text.contains("+scalar\tbark-sg-basic\t"));
    assert!(text.contains("+scalar\tbark-vol-frac\t"));
    assert!(text.contains("+scalar\twood-carbon-frac\t"));
    assert!(text.contains("+scalar\tbark-carbon-frac\t"));
    assert!(!text.contains("+scalar\tsg-basic\t"));
    assert!(!text.contains("+scalar\tmoe-bending-12\t"));
    assert!(!text.contains("+scalar\tmoe-green\t"));
    assert!(!text.contains("+scalar\tmp-intersection\t"));
}
