#![cfg(feature = "t-layer")]
#![forbid(unsafe_code)]
//! `GATE-ORACLE-01` integration harness (`BD-272`, §35.2, `B3D-WP-08-16`, `B3D-WP-08-94`).
//!
//! Runs `cargo metadata --locked --format-version 1` over the main and ingest closures, scans
//! production and CI dependency graphs for oracle tools, `lab/` fixture generators, and forbidden
//! `fforest-verify` `t-layer` edges, executes the planted-generator and planted-oracle controls in
//! a scratch copy under `target/`, verifies all 10 planted negative testpit fixtures, and checks
//! `roots.json` oracle coverage. Never invokes any external oracle binary.

use std::path::{Path, PathBuf};

use fforest_core::assurance::Verdict;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::ids::Digest32;
use fforest_verify::gates::live01::write_measure_doc_if_env;
use fforest_verify::gates::{GateScratchDir, MeasurementsDoc};
use fforest_verify::testpit::gates::{
    build_oracle_gate_measurement_doc, encode_and_hash_measurements_doc, parse_cargo_metadata,
    plain_blake3_file, run_cargo_metadata, run_planted_workspace_control, scan_cargo_metadata,
    scan_workspace_sources_for_forbidden_verify, verify_oracle_roots, verify_planted_negatives,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn gate_oracle_01_full_scan_and_controls() {
    let root = repo_root();
    let verify_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    // 1. Scan real main and ingest closures via `cargo metadata --locked --format-version 1`.
    let main_manifest = root.join("Cargo.toml");
    let main_json = run_cargo_metadata(&main_manifest).expect("main cargo metadata --locked");
    let main_meta = parse_cargo_metadata(&main_json).expect("parse main metadata");
    let main_imports = scan_workspace_sources_for_forbidden_verify(&main_meta);
    let main_scan = scan_cargo_metadata("main", &main_meta, &main_imports);

    assert!(
        main_scan.is_clean(),
        "main closure must have 0/0/0 findings: {main_scan:?}"
    );
    assert_eq!(main_scan.verdict(), Verdict::Pass);

    let ingest_manifest = root.join("ingest/Cargo.toml");
    let ingest_json = run_cargo_metadata(&ingest_manifest).expect("ingest cargo metadata --locked");
    let ingest_meta = parse_cargo_metadata(&ingest_json).expect("parse ingest metadata");
    let ingest_imports = scan_workspace_sources_for_forbidden_verify(&ingest_meta);
    let ingest_scan = scan_cargo_metadata("ingest", &ingest_meta, &ingest_imports);

    assert!(
        ingest_scan.is_clean(),
        "ingest closure must have 0/0/0 findings: {ingest_scan:?}"
    );
    assert_eq!(ingest_scan.verdict(), Verdict::Pass);

    // 2. Planted controls in scratch workspaces under `target/`.
    let target_scratch = GateScratchDir::new("gate_oracle_01_controls").expect("scratch");
    let planted_gen_fix = verify_root.join("tests/fixtures/gate_oracle_01/planted_generator");
    let planted_gen_report = run_planted_workspace_control(
        &target_scratch.path().join("gen"),
        &planted_gen_fix,
        "lab/planted_generator",
        "planted-fixture-generator",
        None,
    )
    .expect("planted generator control");
    assert_eq!(planted_gen_report.verdict(), Verdict::Fail);
    assert_eq!(
        planted_gen_report.ci.fixture_generators,
        vec!["planted-fixture-generator".to_owned()],
        "planted generator must be caught with exact package name"
    );

    // Renamed dependency (`package = "gdal-sys"`) must still be caught (BD-272 Considerations).
    let planted_ora_fix = verify_root.join("tests/fixtures/gate_oracle_01/planted_oracle");
    let planted_ora_report = run_planted_workspace_control(
        &target_scratch.path().join("ora"),
        &planted_ora_fix,
        "vendor/gdal_stub",
        "gdal-sys",
        Some("renamed_geo_binding"),
    )
    .expect("planted oracle control");
    assert_eq!(planted_ora_report.verdict(), Verdict::Fail);
    assert_eq!(
        planted_ora_report.ci.oracle_tools,
        vec!["gdal-sys".to_owned()],
        "planted renamed gdal-sys must be caught"
    );
    drop(target_scratch);

    // 3. Verify all 10 planted negative testpit fixtures.
    let negatives_root = verify_root.join("tests/fixtures/gate_oracle_01/negatives");
    let negatives = verify_planted_negatives(&negatives_root).expect("verify planted negatives");
    assert!(
        negatives.all_matched,
        "all 10 planted negatives must match exact exit and code: {:?}",
        negatives.mismatches
    );

    // 4. Enumerate oracle roots from roots.json (verify testpit root cleanly, report every root honestly).
    let roots_json = verify_root.join("tests/fixtures/roots.json");
    let coverage = verify_oracle_roots(&root, &roots_json, None, None).expect("verify oracle roots");
    let testpit_cov = coverage
        .roots
        .iter()
        .find(|r| r.path == "crates/fforest-verify/tests/fixtures/testpit")
        .expect("testpit root listed in roots.json");
    assert!(
        testpit_cov.is_clean(),
        "testpit oracle root must verify clean: {testpit_cov:?}"
    );
    assert_eq!(testpit_cov.verified_count(), 2);

    // 5. Build canonical P-8 measurement doc and write to FFOREST_GATE_MEASURE if requested.
    let inputs = vec![
        ("Cargo.lock".to_owned(), plain_blake3_file(&root.join("Cargo.lock")).expect("Cargo.lock")),
        (
            "ingest/Cargo.lock".to_owned(),
            plain_blake3_file(&root.join("ingest/Cargo.lock")).expect("ingest/Cargo.lock"),
        ),
        (
            "cargo_metadata:main".to_owned(),
            Digest32(hash_bytes(&main_json).0),
        ),
        (
            "cargo_metadata:ingest".to_owned(),
            Digest32(hash_bytes(&ingest_json).0),
        ),
        (
            "crates/fforest-verify/tests/fixtures/roots.json".to_owned(),
            plain_blake3_file(&roots_json).expect("roots.json"),
        ),
        (
            "franken-stack.lock".to_owned(),
            plain_blake3_file(&root.join("franken-stack.lock")).expect("franken-stack.lock"),
        ),
    ];

    let doc = build_oracle_gate_measurement_doc(
        inputs,
        &[main_scan, ingest_scan],
        (
            planted_gen_report.verdict() == Verdict::Fail
                && planted_gen_report.ci.fixture_generators.len() == 1,
            format!("1:{}", planted_gen_report.ci.fixture_generators.join(",")),
        ),
        (
            planted_ora_report.verdict() == Verdict::Fail
                && planted_ora_report.ci.oracle_tools.len() == 1,
            format!("1:{}", planted_ora_report.ci.oracle_tools.join(",")),
        ),
        &negatives,
        &coverage,
    );
    let (bytes, _digest) = encode_and_hash_measurements_doc(&doc).expect("encode measurements doc");
    let bd270_doc = MeasurementsDoc::from_p8(&bytes).expect("BD-270 MeasurementsDoc::from_p8");
    assert_eq!(bd270_doc.inputs, doc.inputs);
    assert_eq!(bd270_doc.thresholds, doc.thresholds);
    assert_eq!(bd270_doc.controls, doc.controls);
    assert_eq!(bd270_doc.results, doc.results);

    let _ = write_measure_doc_if_env(&bytes).expect("write FFOREST_GATE_MEASURE");
}
