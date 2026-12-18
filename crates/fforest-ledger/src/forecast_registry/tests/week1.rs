//! Re-import the actual output retained from the loopback Python/ingest
//! rehearsal. The population here is deliberately independent of its roster.
use super::*;
use crate::forecast_registry::inputs::{resolve, retain_info_set};
use crate::forecast_registry::snapshot_import::{list_imported_snapshots, snapshot_witness_before};

const CAPTURE: &str = include_str!(
    "../../../../../docs/delivery/artifacts/550b913089551b7fb5480148c9e60a514b90eb44200aad9486e158c233bf12c4"
);
const RELEASES: [(&str, &str, &str, &str); 9] = [
    ("tx.tfs.ttpt", "2026-01", "tx.ttpt.pine_saw", "pine-old"),
    ("wa.dnr.sales", "sale1", "wa.dnr.auction", "same-report"),
    ("ldaf.quarterly", "2026-Q1", "la.ldaf.pine_saw", "val-q1"),
    ("bls.ppi", "2026-02", "bls.ppi.wpu0811", "ppi"),
    ("bc.bcts", "auction1", "bc.bcts.auction", "bc-results"),
    ("fia.fiadb.ga", "GA-2026", "ga.fia.plot_grm", "georgia"),
    ("tx.tfs.ttpt", "2026-03", "tx.ttpt.pine_saw", "pine-new"),
    ("wa.dnr.sales", "sale2", "wa.dnr.auction", "same-report"),
    ("ldaf.quarterly", "2026-Q2", "la.ldaf.pine_saw", "val-q2"),
];

#[test]
fn week1_release_cut() {
    let snaps: Vec<_> = CAPTURE
        .lines()
        .filter_map(|line| line.strip_prefix("SNAP "))
        .map(|s| Snapshot::from_p8(s.as_bytes()).unwrap())
        .collect();
    assert_eq!(snaps.len(), 9);
    let mut answers = Vec::new();
    for reverse in [false, true] {
        let dir = ScratchDir::new("week1-cut");
        let mut reg = open_reg(&dir, public_real_world());
        let at = ts(2027, 1, 1);
        reg.set_ledger_clock(bounds(at, at, TimeSource::HostClock));
        for &(source, _, stream, _) in &RELEASES[1..6] {
            let mut spec = ttpt_resolver();
            spec.source_key = source.into();
            spec.stream_id = stream.into();
            reg.register_resolver(spec).unwrap();
        }
        let submit = LocalGitReceiveSubmitter {
            seed: WITNESS_SEED,
            commit_id: COMMIT_HEX.into(),
            refname: "refs/heads/witness-snap".into(),
            received: at,
        };
        let old = retain_info_set(&dir.0, &[sha256(b"pine-old")]).unwrap();
        let new = retain_info_set(&dir.0, &[sha256(b"pine-new")]).unwrap();
        let shared = retain_info_set(&dir.0, &[sha256(b"same-report")]).unwrap();
        let mut cut = 0;
        let mut order = vec![0, 1, 2, 3, 4, 5, 6, 7, 8];
        if reverse {
            order[..6].reverse();
            order[6..].reverse();
        }
        for (pos, idx) in order.into_iter().enumerate() {
            let (source, key, _, body) = RELEASES[idx];
            let matching: Vec<_> = snaps
                .iter()
                .filter(|s| s.source().as_str() == source && s.release().as_str() == key)
                .collect();
            assert_eq!(matching.len(), 1);
            let snap = matching[0];
            assert_eq!(snap.vintage().tag, format!("{key}-first"));
            assert_eq!(snap.sha256(), sha256(body.as_bytes()));
            assert_eq!(
                snap.terms_sha256(),
                sha256(b"Fixture terms of use, version 1.\n")
            );
            let bundle = StagedSnapshotBundle {
                snapshot_bytes: snap.p8_bytes(),
                publisher_blob: body.as_bytes().to_vec(),
                mirror_receipt: None,
            };
            let head = reg.expected_head().unwrap();
            if pos == 0 {
                let mut broken = bundle.clone();
                broken.publisher_blob.push(0);
                assert_eq!(
                    import_snapshot(&mut reg, &broken, snap.id(), head, &submit)
                        .unwrap_err()
                        .code(),
                    REF_218
                );
                let mut stale = bundle.clone();
                let text = String::from_utf8(stale.snapshot_bytes).unwrap();
                stale.snapshot_bytes = text
                    .replace(
                        &snap.terms_sha256().to_hex(),
                        &sha256(b"new terms").to_hex(),
                    )
                    .into_bytes();
                assert_eq!(
                    import_snapshot(&mut reg, &stale, snap.id(), head, &submit)
                        .unwrap_err()
                        .code(),
                    REF_218
                );
                assert_eq!(reg.expected_head().unwrap(), head);
            }
            let witness: &dyn crate::forecast_registry::snapshot_import::WitnessSubmitter =
                if idx == 7 { &WitnessOutage } else { &submit };
            let receipt = import_snapshot(&mut reg, &bundle, snap.id(), head, witness).unwrap();
            assert!(!receipt.deduped);
            if pos == 6 {
                cut = receipt.record.seq;
            }
        }
        drop(reg);
        let reg = open_reg(&dir, public_real_world());
        let mut imports = list_imported_snapshots(&reg).unwrap();
        assert_eq!(imports.len(), 9);
        if reverse {
            imports.reverse();
        }
        let at_cut = |id, before| {
            resolve(&dir.0, id, &imports, before).unwrap().map(|set| {
                set.into_iter()
                    .map(|s| s.snapshot.release().as_str().to_owned())
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(at_cut(old, cut), Some(vec!["2026-01".into()]));
        assert_eq!(at_cut(new, cut), None);
        assert_eq!(at_cut(new, u64::MAX), Some(vec!["2026-03".into()]));
        assert_eq!(at_cut(shared, cut), Some(vec!["sale1".into()]));
        assert_eq!(at_cut(shared, u64::MAX), None);
        for s in &imports {
            let key = s.snapshot.release().as_str();
            let witnessed = snapshot_witness_before(&reg, s.id, s.record.seq, u64::MAX, at)
                .unwrap()
                .is_some();
            assert_eq!(witnessed, key != "sale2");
        }
        answers.push((
            at_cut(old, cut),
            at_cut(new, cut),
            at_cut(new, u64::MAX),
            at_cut(shared, u64::MAX),
        ));
        println!(
            "WEEK1 reverse={reverse} imports=9 at_cut=2026-01 future=missing later=2026-03 shared=sale1 collision=ambiguous wrong_witness=absent bytes=218 terms=218"
        );
    }
    assert_eq!(answers[0], answers[1]);
}
