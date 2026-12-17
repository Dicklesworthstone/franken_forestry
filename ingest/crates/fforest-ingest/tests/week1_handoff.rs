//! Public synthetic releases only. Use the real Python reader and loopback capture.
use std::{fs, path::Path, process::Command};

use fforest_core::assurance::Verdict;
use fforest_core::canonical;
use fforest_core::data_contract::{MirrorReceipt, decode};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, REF_267, REF_268, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_ingest::mirror::subexit::*;
use fforest_ingest::mirror::{CasStore, decode_week1_manifest_toml};

fn load(dir: &Path) -> SubexitRequest {
    let read = |name: &str| fs::read(dir.join(name)).unwrap();
    let manifest_bytes = read("m.toml");
    let roster = Week1Roster::from_handoff(
        &read("handoff.json"),
        &manifest_bytes,
        &read("sources.toml"),
        &read("resolvers.toml"),
    )
    .unwrap();
    let scratch_uid = fforest_ingest::mirror::current_euid().unwrap();
    let mut req = SubexitRequest {
        manifest_bytes,
        roster,
        firewall: Some(FirewallBinding {
            gate_record_id: Digest32([0xab; 32]),
            verdict: Verdict::Pass,
        }),
        mirror_store_root: dir.join("mirror"),
        custody_root: dir.join("unused"),
        expected_mirror_uid: scratch_uid,
        caller_euid: Some(scratch_uid),
        captured: vec![],
        pending: vec![],
        staged_snapshots: vec![],
        pinned_queries: vec![],
        out_path: None,
        allow_synthetic_fixture: true,
    };
    let mut prepared = req.clone();
    let mut published = std::collections::BTreeMap::new();
    let store = CasStore::new(&req.mirror_store_root);
    for row in decode_week1_manifest_toml(&req.manifest_bytes).unwrap() {
        let (publisher, release) = (&row.source_id, &row.release);
        let name = format!("{publisher}__{release}.json");
        let status = canonical::decode(&read(&format!("mirror/week1/status/{name}"))).unwrap();
        let target = req.roster.snapshot_target(publisher, release);
        if status.get("status").unwrap().as_str() == Some("pending") {
            assert!(target.is_none());
            let reason = status
                .get("refusal")
                .unwrap()
                .get("reason")
                .unwrap()
                .as_str()
                .unwrap();
            req.pending.push(PendingSubexitInput {
                source_id: publisher.clone(),
                release: release.clone(),
                refusal: Refusal::at(REF_268, "mirror.fetch.offline").unwrap(),
                missed_release_event: reason.into(),
                held: vec!["BD-110".into(), "BD-114".into()],
            });
            continue;
        }
        let raw = read(&format!("mirror/week1/receipts/{name}"));
        let receipt: MirrorReceipt = decode(&raw).unwrap();
        let body = read(&format!("mirror/week1/raw/{}", receipt.content_sha256));
        let terms = read(&format!("mirror/week1/raw/{}", receipt.terms_sha256));
        let vintage = format!("{release}-first");
        // Texas FIADB is deliberately selected alongside Georgia and must not be staged.
        assert_eq!(target.is_some(), release != "TX-2026");
        if let Some((catalog, tag)) = target {
            // Only this fixture defines the loopback publication at retrieval.
            published.insert((publisher.clone(), release.clone()), receipt.retrieved);
            assert_eq!(tag, vintage);
            let stage = |terms: &[u8]| {
                req.roster.stage_capture(
                    dir,
                    true,
                    publisher,
                    release,
                    &raw,
                    &body,
                    terms,
                    receipt.retrieved,
                    "scratch-mirror",
                )
            };
            assert_eq!(stage(b"other terms").unwrap_err().code(), REF_218);
            let st = stage(&terms).unwrap();
            let snap = Snapshot::from_p8(&st.snapshot_p8).unwrap();
            assert_eq!(snap.source().as_str(), catalog);
            assert_eq!(snap.vintage().tag, vintage);
            assert_eq!(snap.sha256(), sha256(&body));
            assert_eq!(snap.terms_sha256(), sha256(&terms));
            assert!(snap.witness().is_none());
            req.staged_snapshots.push(st);
        }
        req.captured.push(CapturedSubexitInput {
            manifest_source_id: publisher.clone(),
            manifest_release: release.clone(),
            source_id: publisher.clone(),
            release: release.clone(),
            canonical_url: row.url,
            receipt,
            receipt_digest: CasStore::compute_root(&raw).unwrap(),
            content_cas_root: Some(store.put_bytes(&body).unwrap()),
            terms_cas_root: Some(store.put_bytes(&terms).unwrap()),
            protected: false,
            custody_locator: None,
            custody_payload_relpath: None,
            custody_terms_relpath: None,
            synthetic: true,
            vintage,
            mirror_written: true,
            max_bytes: 1024 * 1024,
        });
    }
    let mut denied = prepared.clone();
    denied.caller_euid = None;
    denied.mirror_store_root = dir.join("absent");
    assert_eq!(
        denied
            .prepare_week1(dir, "scratch-mirror", 1024 * 1024, &published)
            .unwrap_err()
            .code(),
        fforest_core::refusal::REF_330
    );
    prepared
        .prepare_week1(
            &dir.join("prepared"),
            "scratch-mirror",
            1024 * 1024,
            &published,
        )
        .unwrap();
    assert_eq!(prepared.captured, req.captured);
    assert_eq!(prepared.staged_snapshots, req.staged_snapshots);
    assert_eq!(prepared.pending.len(), req.pending.len());
    for (actual, expected) in prepared.pending.iter().zip(&req.pending) {
        assert_eq!(actual.held, expected.held);
        assert_eq!(actual.missed_release_event, expected.missed_release_event);
    }
    prepared
}

fn exercise(settled: bool) {
    let dir = std::env::temp_dir().join(format!("week1-loopback-{}-{settled}", std::process::id()));
    let mut cmd = Command::new("python3");
    cmd.arg("-I")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../e2e/data_week1_handoff.py"))
        .arg(&dir);
    if settled {
        cmd.args(["--settled", "--reverse"]);
    }
    let output = cmd.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    println!(
        "ROSTER {}",
        String::from_utf8(output.stdout).unwrap().trim_end()
    );
    let req = load(&dir);
    // The Python lock was released between export and Rust admission. A
    // changed status with the same receipt must invalidate that export.
    let mut stale = req.clone();
    stale.captured.clear();
    stale.pending.clear();
    stale.staged_snapshots.clear();
    let first = decode_week1_manifest_toml(&stale.manifest_bytes)
        .unwrap()
        .remove(0);
    let path = dir.join(format!(
        "mirror/week1/status/{}__{}.json",
        first.source_id, first.release
    ));
    let mut bytes = fs::read(&path).unwrap();
    fs::rename(&path, dir.join("original-status")).unwrap();
    bytes.push(b'\n');
    fs::write(&path, bytes).unwrap();
    let err = stale
        .prepare_week1(
            &dir.join("stale"),
            "scratch-mirror",
            1024 * 1024,
            &Default::default(),
        )
        .unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.where_().as_str(), "mirror.week1.stale_handoff");
    assert!(stale.captured.is_empty() && !dir.join("stale").exists());
    fs::rename(dir.join("original-status"), path).unwrap();
    let build = |req: &SubexitRequest| {
        let result = build_week1_subexit(req);
        assert_eq!(result.exit_code(), 0, "{:?}", result.refusals);
        result.record.unwrap()
    };
    let record = build(&req);
    assert_eq!(record.pending, u64::from(!settled));
    assert_eq!(record.captured + record.pending, 10);
    assert_eq!(
        record
            .entries
            .iter()
            .filter(|e| e.snapshot_id.is_some())
            .count(),
        if settled { 9 } else { 8 }
    );
    let mut replay = load(&dir);
    replay.captured.reverse();
    replay.staged_snapshots.reverse();
    assert_eq!(build(&replay).to_p8(), record.to_p8());
    println!(
        "REPLAY record={} captured={} pending={} exit=0",
        record.sha256(),
        record.captured,
        record.pending
    );
    let reject = |case: &str, mutate: fn(&mut SubexitRequest), code| {
        let mut bad = req.clone();
        mutate(&mut bad);
        let got = build_week1_subexit(&bad);
        assert_eq!(got.exit_code(), 8, "{case}");
        assert!(got.record.is_none());
        assert!(
            got.refusals.iter().any(|r| r.code() == code),
            "{case} {:?}",
            got.refusals
        );
        println!(
            "REFUSAL {case} expected={code} observed={} missing={:?} exit=8",
            got.refusals[0].code(),
            got.missing_stream_snapshots
        );
    };
    reject(
        "receipt_source",
        |r| r.captured[0].receipt.source_id = "tamu.ttptx".into(),
        REF_218,
    );
    reject(
        "receipt_digest",
        |r| r.captured[0].receipt_digest.0[0] ^= 1,
        REF_218,
    );
    reject(
        "same_bytes_missing_release",
        |r| r.staged_snapshots.retain(|s| s.release != "sale2"),
        REF_267,
    );
    reject(
        "wrong_state",
        |r| {
            r.staged_snapshots
                .iter_mut()
                .find(|s| s.release == "GA-2026")
                .unwrap()
                .release = "TX-2026".into();
        },
        REF_218,
    );
    if !settled {
        reject(
            "missing_hold",
            |r| {
                r.pending[0].held.pop();
            },
            REF_218,
        );
        reject(
            "wrong_reason",
            |r| r.pending[0].missed_release_event = "suppressed".into(),
            REF_218,
        );
    } else {
        println!(
            "BOOT {}",
            fs::read_to_string(dir.join("boot.json")).unwrap()
        );
        for st in &req.staged_snapshots {
            println!("SNAP {}", std::str::from_utf8(&st.snapshot_p8).unwrap());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn python_to_staged_week1() {
    exercise(false);
    exercise(true);
}
