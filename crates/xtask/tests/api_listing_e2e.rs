use std::fs;
use std::path::PathBuf;
use std::process::Command;

use xtask::api_listing::{
    VALID_KINDS, check_against_contract, extract_listing, generate_rustdoc_json, listing_digest,
    parse_contract_freeze,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn verify_listing_invariants(krate: &str, bytes: &[u8]) {
    assert!(!bytes.is_empty(), "{krate} listing must not be empty");
    assert!(!bytes.contains(&b'\r'), "{krate} listing must be LF-only");
    assert!(bytes.ends_with(b"\n"), "{krate} listing must be LF-terminated");
    let text = std::str::from_utf8(bytes).expect("utf-8 listing");
    let lines: Vec<&str> = text.lines().collect();
    for pair in lines.windows(2) {
        assert!(
            pair[0].as_bytes() < pair[1].as_bytes(),
            "{krate} listing not bytewise sorted: `{}` vs `{}`",
            pair[0],
            pair[1]
        );
    }
    for line in &lines {
        let mut parts = line.splitn(3, ' ');
        let kind = parts.next().expect("kind");
        let path = parts.next().expect("path");
        let sig = parts.next().expect("sig");
        assert!(
            VALID_KINDS.contains(&kind),
            "invalid kind `{kind}` in `{line}`"
        );
        assert!(
            !path.is_empty() && !sig.is_empty(),
            "empty field in `{line}`"
        );
        assert!(
            !sig.contains("  ") && !sig.contains('\t'),
            "uncollapsed whitespace in `{line}`"
        );
    }
}

#[test]
fn wp01_api_listing_check_passes_and_negative_controls_fail() {
    let root = repo_root();
    let target_dir = std::env::temp_dir().join(format!(
        "xtask_api_listing_e2e_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&target_dir);
    fs::create_dir_all(&target_dir).expect("create target_dir");

    // 1. CLI `xtask api-listing --check` exits 0 for fforest-core and fforest-claim.
    let bin = env!("CARGO_BIN_EXE_xtask");
    let out = Command::new(bin)
        .args(["api-listing", "--check", "--root"])
        .arg(&root)
        .arg("--target-dir")
        .arg(&target_dir)
        .output()
        .expect("run xtask api-listing --check");
    assert!(
        out.status.success(),
        "xtask api-listing --check failed (exit {:?}):\nstdout:\n{}\nstderr:\n{}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let check_stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        check_stdout.contains("api-listing fforest-core sha256:"),
        "missing fforest-core digest line: {check_stdout}"
    );
    assert!(
        check_stdout.contains("api-listing fforest-claim sha256:"),
        "missing fforest-claim digest line: {check_stdout}"
    );

    // 2. Verify invariants, determinism, embedded CONTRACT.md blocks, and negative controls.
    for krate in ["fforest-core", "fforest-claim"] {
        let json = generate_rustdoc_json(&root, krate, &target_dir).expect("rustdoc json");
        let listing1 = extract_listing(&json).expect("extract listing 1");
        let listing2 = extract_listing(&json).expect("extract listing 2");
        assert_eq!(
            listing1, listing2,
            "{krate} extraction must be byte-identical across runs"
        );
        verify_listing_invariants(krate, &listing1);

        let contract_path = root.join("crates").join(krate).join("CONTRACT.md");
        let contract = fs::read_to_string(&contract_path).expect("read CONTRACT.md");
        let digest = check_against_contract(krate, &listing1, &contract)
            .expect("CONTRACT.md must match live listing");
        assert_eq!(digest, listing_digest(&listing1));

        // Negative control A: altered digest fails check.
        let flipped = format!(
            "{}{}",
            if digest.starts_with('0') { '1' } else { '0' },
            &digest[1..]
        );
        let tampered_digest = contract.replacen(&digest, &flipped, 1);
        assert!(
            check_against_contract(krate, &listing1, &tampered_digest).is_err(),
            "{krate} tampered digest must fail"
        );

        // Negative control B: altered embedded listing block fails check.
        let (_, embedded) = parse_contract_freeze(&contract, krate).expect("parse freeze");
        let embedded = embedded.expect("CONTRACT.md must embed ```api-listing block");
        assert_eq!(embedded, listing1);
        let first_line = std::str::from_utf8(&listing1)
            .expect("utf8")
            .lines()
            .next()
            .expect("first line");
        let tampered_block = contract.replacen(first_line, &format!("{first_line} /* tampered */"), 1);
        assert!(
            check_against_contract(krate, &listing1, &tampered_block).is_err(),
            "{krate} tampered embedded listing block must fail"
        );

        // 3. For fforest-core, verify crates/fforest-core/src/authz/CONTRACT.md slice matches exactly.
        if krate == "fforest-core" {
            let authz_md = fs::read_to_string(root.join("crates/fforest-core/src/authz/CONTRACT.md"))
                .expect("read authz CONTRACT.md");
            let (authz_core_digest, authz_embedded) =
                parse_contract_freeze(&authz_md, "fforest-core").expect("parse authz freeze");
            assert_eq!(authz_core_digest, digest);
            let authz_embedded = authz_embedded.expect("authz CONTRACT.md must embed slice");
            let expected_authz: String = std::str::from_utf8(&listing1)
                .expect("utf8")
                .lines()
                .filter(|line| {
                    line.split(' ').nth(1).is_some_and(|p| {
                        p == "fforest_core::authz" || p.starts_with("fforest_core::authz::")
                    })
                })
                .map(|l| format!("{l}\n"))
                .collect();
            assert_eq!(
                authz_embedded,
                expected_authz.as_bytes(),
                "authz/CONTRACT.md embedded slice drifted from fforest-core listing"
            );
        }
    }

    let _ = fs::remove_dir_all(&target_dir);
}

#[test]
fn wp01_exit_checks_and_all_six_negative_controls() {
    let root = repo_root();
    let bin = env!("CARGO_BIN_EXE_xtask");

    // Clean tree: all AGENTS.md static checks + check-claims exit 0.
    // (`check-names`, `check-close-reasons` on `gate=` rows, and `gate check` inspect `.git`,
    // which is absent in `rch` synced overlays; they run automatically on any full git checkout.)
    let mut checks: Vec<&[&str]> = vec![
        &["check-allowlist"],
        &["check-artifacts"],
        &["check-caps"],
        &["check-contracts"],
        &["check-crossings"],
        &["check-deny"],
        &["check-features"],
        &["check-formats"],
        &["check-layers"],
        &["check-licences"],
        &["check-refusals"],
        &["check-registries"],
        &["check-runtime-ids"],
        &["check-stack"],
        &["check-verbs", "--static"],
        &["check-claims"],
    ];
    if root.join(".git").exists() {
        checks.push(&["check-names"]);
        checks.push(&["check-close-reasons"]);
        checks.push(&["gate", "check"]);
    }
    for argv in &checks {
        let out = Command::new(bin)
            .current_dir(&root)
            .args(*argv)
            .output()
            .expect("run xtask check");
        assert!(
            out.status.success(),
            "xtask {} failed on clean tree (exit {:?}):\nstdout:\n{}\nstderr:\n{}",
            argv.join(" "),
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    // Negative control 1: planted reordered heading in crates/fforest-claim/CONTRACT.md -> FFOREST-REF-525, exit 8.
    {
        let text = fs::read_to_string(root.join("crates/fforest-claim/CONTRACT.md"))
            .expect("read claim CONTRACT.md");
        let reordered = text
            .replacen("## Refusals\n", "## __SWAP_TMP__\n", 1)
            .replacen("## No claims\n", "## Refusals\n", 1)
            .replacen("## __SWAP_TMP__\n", "## No claims\n", 1);
        let sources = xtask::contracts::sources(&root).expect("contract sources");
        let refs = xtask::contracts::check_text("crates/fforest-claim/CONTRACT.md", &reordered, &sources);
        assert!(
            refs.iter().any(|r| r.code == Some(525) && r.exit() == 8 && r.message.contains("out of order")),
            "expected FFOREST-REF-525 exit 8 on reordered heading, got {refs:?}"
        );
    }

    // Negative control 2: planted `pub fn f(m: f64)` in a kernel module makes check-claims fail (exit 8).
    {
        let reg = xtask::layers::load_registry(&root).expect("layers registry");
        let pkgs = xtask::layers::packages(&root).expect("workspace packages");
        let allowlist = xtask::claims::load_allowlist(&root).expect("dimensionless allowlist");
        let target_rel = "crates/fforest-claim/src/lib.rs";
        let planted_src = format!(
            "{}\npub fn f(m: f64) -> f64 {{ m }}\n",
            fs::read_to_string(root.join(target_rel)).expect("read claim lib.rs")
        );
        let read = |rel: &str| {
            if rel == target_rel {
                Some(planted_src.clone())
            } else {
                fs::read_to_string(root.join(rel)).ok()
            }
        };
        let outcome = xtask::claims::evaluate(&reg, &pkgs, &allowlist, &read);
        assert!(
            !outcome.findings.is_empty(),
            "planted `pub fn f(m: f64)` must fail check-claims"
        );
    }

    // Negative control 3: planted `std::fs::read` in fforest-core makes check-caps refuse 516, exit 8.
    {
        let reg = xtask::layers::load_registry(&root).expect("layers registry");
        let pkgs = xtask::layers::packages(&root).expect("workspace packages");
        let rows = xtask::runtime_ids::load_rows(&root).expect("runtime rows");
        let lock_bytes = fs::read(root.join("Cargo.lock")).expect("read Cargo.lock");
        let mut locks = std::collections::BTreeMap::new();
        locks.insert(
            String::new(),
            xtask::caps::lock_deps("Cargo.lock", &lock_bytes).expect("lock deps"),
        );
        let target_rel = "crates/fforest-core/src/lib.rs";
        let planted_src = format!(
            "{}\npub fn leak() {{ let _ = std::fs::read(\"x\"); }}\n",
            fs::read_to_string(root.join(target_rel)).expect("read core lib.rs")
        );
        let read = |rel: &str| {
            if rel == target_rel {
                Some(planted_src.clone())
            } else {
                fs::read_to_string(root.join(rel)).ok()
            }
        };
        let outcome = xtask::caps::evaluate(
            &xtask::caps::Inputs {
                registry: &reg,
                packages: &pkgs,
                rows: &rows,
                locks: &locks,
            },
            &read,
        );
        assert!(
            !outcome.findings.is_empty()
                && xtask::caps::REFUSAL.contains("FFOREST-REF-516")
                && xtask::caps::EXIT_CODE == 8
                && outcome
                    .findings
                    .iter()
                    .any(|f| format!("{f}").contains("FFOREST-REF-516")),
            "planted std::fs::read must refuse FFOREST-REF-516 exit 8, got {:?}",
            outcome.findings
        );
    }

    // Negative control 4: tampered byte in a gate export fails GateRecordId verification (240, exit 8).
    {
        let existing_export = fs::read_dir(root.join("docs/delivery/gates/GATE-CONTRACT-01"))
            .expect("read GATE-CONTRACT-01 dir")
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().and_then(|e| e.to_str()) == Some("json"))
            .expect("existing export json");
        let stem = existing_export
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("export stem");
        let orig_bytes = fs::read(&existing_export).expect("read export");
        assert_eq!(
            xtask::gates::hex(&xtask::gates::record_id(&orig_bytes)),
            stem,
            "unmodified export GateRecordId must match filename stem"
        );
        // Tamper one byte inside JSON while preserving valid P-8 structure.
        let orig_str = std::str::from_utf8(&orig_bytes).expect("utf-8 export");
        let tampered_str = orig_str.replacen("\"Pass\"", "\"Fail\"", 1);
        assert_ne!(tampered_str, orig_str, "tamper must change export bytes");
        let proof = xtask::gates::Proof {
            blob: &|_| None,
            at_commit: &|_, _| None,
        };
        let err = xtask::gates::verify_bytes(stem, tampered_str.as_bytes(), &proof)
            .expect_err("tampered gate export must fail GateRecordId verification");
        assert_eq!(err.code, 240, "expected FFOREST-REF-240, got {err:?}");
        assert_eq!(
            err.name(),
            "GateRecordRejected",
            "expected GateRecordRejected, got {err:?}"
        );
        assert!(
            err.message.contains("forged record"),
            "expected forged record error, got {err:?}"
        );
    }

    // Negative control 6: narrative close reason and duplicate close reason make check-close-reasons exit 8.
    {
        let scratch = std::env::temp_dir().join(format!("xtask_wp01_neg_close_{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).expect("mkdir");

        // 6a: narrative close reason
        let narrative = scratch.join("narrative.jsonl");
        fs::write(
            &narrative,
            "{\"id\":\"ff-bd-059-v4a\",\"external_ref\":\"BD-059\",\"status\":\"closed\",\"close_reason\":\"looks good to me\"}\n",
        )
        .expect("write narrative");
        let out_n = Command::new(bin)
            .args(["check-close-reasons", "--root"])
            .arg(&root)
            .arg("--issues")
            .arg(&narrative)
            .output()
            .expect("run check-close-reasons narrative");
        assert_eq!(out_n.status.code(), Some(8), "narrative close reason must exit 8");

        // 6b: duplicate close reasons after case/whitespace normalization
        let art_dir = scratch.join("docs/delivery/artifacts");
        fs::create_dir_all(&art_dir).expect("mkdir artifacts");
        fs::create_dir_all(scratch.join("registries")).expect("mkdir registries");
        fs::copy(root.join("registries/gates.toml"), scratch.join("registries/gates.toml"))
            .expect("copy gates.toml");
        let payload = b"wp01 duplicate check artifact\n";
        let hash = xtask::blake3::hash_bytes(payload).to_hex();
        fs::write(art_dir.join(&hash), payload).expect("write artifact");
        let dup = scratch.join("dup.jsonl");
        let dup_content = format!(
            "{{\"id\":\"ff-bd-030-imw\",\"external_ref\":\"BD-030\",\"status\":\"closed\",\"close_reason\":\"output={hash} command=[\\\"xtask\\\",\\\"check-caps\\\"]\"}}\n\
             {{\"id\":\"ff-bd-031-q14\",\"external_ref\":\"BD-031\",\"status\":\"closed\",\"close_reason\":\"output={hash}   command=[\\\"XTASK\\\",\\\"check-caps\\\"]\"}}\n"
        );
        fs::write(&dup, dup_content).expect("write dup");
        let out_d = Command::new(bin)
            .args(["check-close-reasons", "--root"])
            .arg(&scratch)
            .arg("--issues")
            .arg(&dup)
            .output()
            .expect("run check-close-reasons dup");
        let _ = fs::remove_dir_all(&scratch);
        let stderr_d = String::from_utf8_lossy(&out_d.stderr);
        assert_eq!(
            out_d.status.code(),
            Some(8),
            "duplicate close reason must exit 8; stderr={stderr_d}"
        );
        assert!(
            stderr_d.contains("duplicate close reason"),
            "expected duplicate close reason message; stderr={stderr_d}"
        );
    }
}
