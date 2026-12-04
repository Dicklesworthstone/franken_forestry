use super::*;
use crate::cas::CasStore;
use crate::ledger::store::{
    CellJournal, StorageModel, StoreOptions, check_author_required,
};
use crate::ledger::{
    CommittedHead, encode_frame, encode_head, encode_segment_header,
    parse_author_required_custom_kinds,
};
use crate::projection::{ProjectionLimits, ProjectionSource};
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, CELL_EFFECT, CELL_EVID, CELL_FCST, CELL_PLAN, ClaimId,
    InstitutionId, LaneId, MethodEditionId, ModelId, PersonId, RegionId, RoleId, SemVer, SeriesId,
    TenantId, WorldKind,
};
use fforest_core::refusal::RefusalCode;
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{BasisSet, BasisTag, FamilyKind, MeasurandId, QuantityKind};
use fforest_verify::forecast::{CorrectionTag, ForecasterIdentity, LegacyAuthorSegment, StoredSegment};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

fn scratch_dir(tag: &str) -> PathBuf {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/principal-tests");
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

fn tb(us: i64) -> TimeBounds {
    TimeBounds::new(
        ForestTime::from_micros(us),
        ForestTime::from_micros(us),
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .unwrap()
}

fn make_record(
    cell: LedgerCell,
    seq: u64,
    prev: Digest32,
    body: Digest32,
    kind: RecordKind,
    author: Option<Principal>,
) -> LedgerRecord {
    LedgerRecord {
        cell,
        epoch: 1,
        seq,
        prev,
        body,
        cites: Vec::new(),
        kind,
        author,
        recorded: tb(seq as i64 * 1_000),
    }
}

fn agent(session: &str) -> Principal {
    Principal::Agent {
        program: "codex".into(),
        model: "gpt-5".into(),
        version: "1.0".into(),
        session: SessionId::new(session).unwrap(),
    }
}

fn sample_measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("fia-nsvb-v1").unwrap(),
        BasisSet::from([BasisTag::OutsideBark]),
    )
    .unwrap()
}

fn sample_forecaster(tools_byte: u8) -> ForecasterIdentity {
    ForecasterIdentity::new(
        Digest32([0x11; 32]),
        Digest32([0x22; 32]),
        Digest32([tools_byte; 32]),
        Digest32([0x44; 32]),
        Digest32([0x55; 32]),
        Digest32([0x66; 32]),
    )
}

fn writable_ext4_options(custom_required: BTreeSet<u16>) -> StoreOptions {
    StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0x77; 32]),
        },
        author_required_custom_kinds: custom_required,
        ..StoreOptions::default()
    }
}

fn try_open_writable(
    dir: &Path,
    cell: LedgerCell,
    custom_required: BTreeSet<u16>,
) -> Option<CellJournal> {
    let world = WorldKind::Shadow {
        tenant: TenantId::new("syn-bd065").unwrap(),
    };
    let j = CellJournal::open(dir, cell, world, writable_ext4_options(custom_required)).ok()?;
    j.check_write_admission().ok()?;
    Some(j)
}

struct ReadFixture {
    base: PathBuf,
    world: WorldKind,
    cells: BTreeMap<LedgerCell, Vec<LedgerRecord>>,
}

impl ReadFixture {
    fn new(tag: &str) -> Self {
        Self {
            base: scratch_dir(tag),
            world: WorldKind::Shadow {
                tenant: TenantId::new("syn-bd065-index").unwrap(),
            },
            cells: BTreeMap::new(),
        }
    }

    fn append(
        &mut self,
        cell: LedgerCell,
        kind: RecordKind,
        author: Option<Principal>,
        body: &[u8],
    ) -> Digest32 {
        let root = CasStore::open(&self.base)
            .unwrap()
            .put_bytes(body)
            .unwrap()
            .root;
        let rows = self.cells.entry(cell).or_default();
        let seq = rows.len() as u64 + 1;
        let prev = rows
            .last()
            .map_or(Digest32([0; 32]), |r| record_digest(r).unwrap());
        let rec = make_record(cell, seq, prev, root, kind, author);
        let rec_digest = record_digest(&rec).unwrap();
        rows.push(rec);
        self.publish(cell);
        rec_digest
    }

    fn publish(&self, cell: LedgerCell) {
        let dir = self.base.join("ledger").join(cell.get().to_string());
        let segments = dir.join("segments");
        fs::create_dir_all(&segments).unwrap();
        let records = &self.cells[&cell];
        let mut bytes = encode_segment_header(&self.world).unwrap();
        for r in records {
            bytes.extend(encode_frame(r).unwrap());
        }
        if !records.is_empty() {
            fs::write(segments.join("00000000000000000001.seg"), &bytes).unwrap();
        }
        let head = match records.last() {
            None => CommittedHead::genesis(cell),
            Some(last) => {
                CommittedHead::new(cell, last.epoch, last.seq, record_digest(last).unwrap())
                    .unwrap()
            }
        };
        fs::write(dir.join("head"), encode_head(&head)).unwrap();
    }

    fn anchor(&self) -> Anchor {
        let rows = self
            .cells
            .iter()
            .map(|(&cell, recs)| {
                let seq = recs.len() as u64;
                let d = recs
                    .last()
                    .map_or(Digest32([0; 32]), |r| record_digest(r).unwrap());
                (cell, seq, d)
            })
            .collect();
        Anchor::new(rows).unwrap()
    }

    fn source(&self) -> ProjectionSource {
        ProjectionSource::open(&self.base, self.world.clone(), ProjectionLimits::default()).unwrap()
    }
}

impl Drop for ReadFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

const TEST_CONTRACT_MD: &str = "\
# test owner contract
## Public types and formats
- `Custom(101)` — DecisionCard (`author_required`)
- `Custom(102)` — EffectRecord (`author_required`)
- `Custom(103)` — ReleaseRecord (`author_required`)
- `Custom(200)` — DiagnosticNote (no author requirement)
";

fn assert_missing_author_235(
    cell: LedgerCell,
    kind: RecordKind,
    custom_required: BTreeSet<u16>,
    expected_name: &str,
) {
    let dir = scratch_dir("guard235");
    let body_root = CasStore::open(&dir)
        .unwrap()
        .put_bytes(b"payload")
        .unwrap()
        .root;
    let rec = make_record(cell, 1, Digest32([0; 32]), body_root, kind, None);

    // 1. Guard helper checks 235, exit 3, and names record kind unconditionally on every OS.
    let err = check_author_required(&rec, &custom_required).unwrap_err();
    assert_eq!(err.code(), Some(RefusalCode(235)));
    assert_eq!(err.exit_code(), 3);
    assert!(
        err.message.contains(expected_name),
        "235 error must name `{expected_name}`, got: {}",
        err.message
    );
    let refusal = err.as_refusal().unwrap().unwrap();
    assert_eq!(refusal.code(), RefusalCode(235));
    assert_eq!(refusal.exit().0, 3);
    assert!(
        refusal.where_().as_str().contains(&kind.locator_token()),
        "235 Refusal locator must name kind token `{}`: {}",
        kind.locator_token(),
        refusal.where_().as_str()
    );

    // 2. When running on admitted Linux ext4 (e.g. rch workers), also assert live CellJournal::append
    // refuses 235 and leaves the committed head completely unchanged.
    if let Some(mut journal) = try_open_writable(&dir, cell, custom_required) {
        let genesis = journal.genesis().unwrap();
        let append_err = journal
            .append(genesis.expected(), &Anchor::default(), &[rec], |_| Ok(()))
            .unwrap_err();
        assert_eq!(append_err.code(), Some(RefusalCode(235)));
        assert_eq!(append_err.exit_code(), 3);
        assert!(append_err.message.contains(expected_name));
        assert_eq!(journal.head().unwrap(), Some(genesis));
    }

    let _ = fs::remove_dir_all(&dir);
}

mod principal {
    use super::*;

    #[test]
    fn missing_author_235_forecast() {
        assert_missing_author_235(CELL_FCST, RecordKind::Registration, BTreeSet::new(), "Registration");
    }

    #[test]
    fn missing_author_235_claim_origin() {
        assert_missing_author_235(CELL_CLAIM, RecordKind::ClaimCommit, BTreeSet::new(), "ClaimCommit");
    }

    #[test]
    fn missing_author_235_human_act() {
        assert_missing_author_235(CELL_EVID, RecordKind::HumanAct, BTreeSet::new(), "HumanAct");
    }

    #[test]
    fn missing_author_235_decision_card() {
        let custom = parse_author_required_custom_kinds(TEST_CONTRACT_MD);
        assert!(custom.contains(&101));
        assert_missing_author_235(CELL_PLAN, RecordKind::Custom(101), custom, "Custom(101)");
    }

    #[test]
    fn missing_author_235_effect() {
        let custom = parse_author_required_custom_kinds(TEST_CONTRACT_MD);
        assert!(custom.contains(&102));
        assert_missing_author_235(CELL_EFFECT, RecordKind::Custom(102), custom, "Custom(102)");
    }

    #[test]
    fn missing_author_235_release() {
        let custom = parse_author_required_custom_kinds(TEST_CONTRACT_MD);
        assert!(custom.contains(&103));
        assert_missing_author_235(CELL_EVID, RecordKind::Custom(103), custom, "Custom(103)");
    }

    #[test]
    fn custom_kind_without_author_required_commits() {
        let custom = parse_author_required_custom_kinds(TEST_CONTRACT_MD);
        assert!(!custom.contains(&200));

        let dir = scratch_dir("custom_opt");
        let root = CasStore::open(&dir)
            .unwrap()
            .put_bytes(b"diagnostic-note")
            .unwrap()
            .root;
        let rec = make_record(CELL_EVID, 1, Digest32([0; 32]), root, RecordKind::Custom(200), None);
        check_author_required(&rec, &custom).unwrap();

        if let Some(mut journal) = try_open_writable(&dir, CELL_EVID, custom) {
            let genesis = journal.genesis().unwrap();
            let receipt = journal
                .append(genesis.expected(), &Anchor::default(), &[rec], |_| Ok(()))
                .unwrap();
            assert_eq!(receipt.head.seq(), 1);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn author_present_commits() {
        let principals = [
            Principal::Model {
                id: ModelId::new("fvs-se").unwrap(),
                version: SemVer {
                    major: 1,
                    minor: 2,
                    patch: 3,
                },
            },
            agent("sess-01"),
            Principal::Human {
                person: PersonId::new("alice").unwrap(),
                role: RoleId::new("forester").unwrap(),
            },
            Principal::Reference {
                institution: InstitutionId::new("usfs").unwrap(),
                series: SeriesId::new("fia-2025").unwrap(),
            },
            Principal::Baseline {
                id: BaselineId::new("persist-v1").unwrap(),
            },
        ];

        let dir = scratch_dir("all_principals");
        let root = CasStore::open(&dir)
            .unwrap()
            .put_bytes(b"claim-body")
            .unwrap()
            .root;
        for (i, p) in principals.iter().enumerate() {
            let rec = make_record(
                CELL_CLAIM,
                i as u64 + 1,
                Digest32([0; 32]),
                root,
                RecordKind::ClaimCommit,
                Some(p.clone()),
            );
            check_author_required(&rec, &BTreeSet::new()).unwrap();
        }

        if let Some(mut journal) = try_open_writable(&dir, CELL_CLAIM, BTreeSet::new()) {
            let mut head = journal.genesis().unwrap();
            for p in &principals {
                let rec = make_record(
                    CELL_CLAIM,
                    head.seq() + 1,
                    head.digest(),
                    root,
                    RecordKind::ClaimCommit,
                    Some(p.clone()),
                );
                let receipt = journal
                    .append(head.expected(), &Anchor::default(), &[rec], |_| Ok(()))
                    .unwrap();
                head = receipt.head;
            }
            assert_eq!(head.seq(), principals.len() as u64);
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

mod index {
    use super::*;

    #[test]
    fn exact_principal_queryable() {
        let mut fx = ReadFixture::new("exact_principal");
        let p1 = agent("sess-a");
        let p2 = agent("sess-b");
        let d1 = fx.append(CELL_CLAIM, RecordKind::ClaimCommit, Some(p1.clone()), b"b1");
        let d2 = fx.append(CELL_CLAIM, RecordKind::ClaimCommit, Some(p2.clone()), b"b2");

        let anchor = fx.anchor();
        let proj = Projection::<ExecutionPrincipalIndex>::build(&fx.source(), &anchor).unwrap();

        let r1 = query_by_principal(&proj, &p1);
        assert_eq!(r1.anchor, anchor);
        assert_eq!(r1.value.len(), 1);
        assert_eq!(r1.value[0].record, d1);

        let r2 = query_by_principal(&proj, &p2);
        assert_eq!(r2.anchor, anchor);
        assert_eq!(r2.value.len(), 1);
        assert_eq!(r2.value[0].record, d2);
    }

    #[test]
    fn by_session() {
        let mut fx = ReadFixture::new("by_session");
        let d1 = fx.append(CELL_FCST, RecordKind::Registration, Some(agent("sess-01")), b"f1");
        let _d2 = fx.append(CELL_FCST, RecordKind::Registration, Some(agent("sess-02")), b"f2");
        let d3 = fx.append(CELL_CLAIM, RecordKind::ClaimCommit, Some(agent("sess-01")), b"c1");

        let anchor = fx.anchor();
        let proj = Projection::<ExecutionPrincipalIndex>::build(&fx.source(), &anchor).unwrap();

        let ans = query_by_session(&proj, &SessionId::new("sess-01").unwrap());
        assert_eq!(ans.anchor, anchor);
        assert_eq!(ans.value.len(), 2);
        let got: BTreeSet<Digest32> = ans.value.iter().map(|r| r.record).collect();
        assert_eq!(got, BTreeSet::from([d1, d3]));
    }

    #[test]
    fn by_segment_lists_principals() {
        let mut fx = ReadFixture::new("ten_sessions");
        let fi = sample_forecaster(0x33);
        let seg_raw = SegmentKey::for_forecaster(
            FamilyKind::World,
            sample_measurand(),
            LaneId::new("lane-stumpage").unwrap(),
            RegionId::new("us-se").unwrap(),
            Days(90),
            &fi,
            CorrectionTag::Raw,
        );
        let seg_bytes = canonical::encode(&StoredSegment::V2(seg_raw.clone()).to_value()).unwrap();

        for i in 1..=10 {
            fx.append(
                CELL_FCST,
                RecordKind::Registration,
                Some(agent(&format!("sess-{i:02}"))),
                &seg_bytes,
            );
        }
        // Also commit a legacy v1 segment body; it must NEVER appear under `seg_raw`.
        let legacy_bytes = LegacyAuthorSegment(Digest32([0xEE; 32])).p8_bytes();
        fx.append(
            CELL_FCST,
            RecordKind::Registration,
            Some(agent("sess-legacy")),
            &legacy_bytes,
        );

        // Also commit a Corrected segment under the same ForecasterIdentity; must remain distinct.
        let seg_corr = SegmentKey::for_forecaster(
            FamilyKind::World,
            sample_measurand(),
            LaneId::new("lane-stumpage").unwrap(),
            RegionId::new("us-se").unwrap(),
            Days(90),
            &fi,
            CorrectionTag::Corrected {
                correction: ClaimId(Digest32([0xCC; 32])),
            },
        );
        let corr_bytes = canonical::encode(&StoredSegment::V2(seg_corr.clone()).to_value()).unwrap();
        fx.append(
            CELL_FCST,
            RecordKind::Registration,
            Some(agent("sess-corr")),
            &corr_bytes,
        );

        let anchor = fx.anchor();
        let proj = Projection::<ExecutionPrincipalIndex>::build(&fx.source(), &anchor).unwrap();

        let raw_ans = query_by_segment(&proj, &seg_raw);
        assert_eq!(raw_ans.anchor, anchor);
        assert_eq!(raw_ans.value.records.len(), 10);
        assert_eq!(raw_ans.value.principals.len(), 10);

        let corr_ans = query_by_segment(&proj, &seg_corr);
        assert_eq!(corr_ans.value.records.len(), 1);
        assert_eq!(corr_ans.value.principals, vec![agent("sess-corr")]);
    }

    #[test]
    fn projection_of_author_field() {
        let mut fx = ReadFixture::new("proj_author");
        let p_base = Principal::Baseline {
            id: BaselineId::new("b0").unwrap(),
        };
        let d1 = fx.append(CELL_EVID, RecordKind::Custom(200), None, b"unattributed");
        let d2 = fx.append(CELL_CLAIM, RecordKind::ClaimCommit, Some(p_base.clone()), b"c");
        let d3 = fx.append(CELL_FCST, RecordKind::Registration, Some(agent("sess-x")), b"f");

        let anchor = fx.anchor();
        let proj = Projection::<ExecutionPrincipalIndex>::build(&fx.source(), &anchor).unwrap();

        let all = query_all_attributable(&proj);
        assert_eq!(all.anchor, anchor);
        let got: Vec<(Option<Principal>, Digest32)> = all
            .value
            .iter()
            .map(|r| (r.author.clone(), r.record))
            .collect();
        assert_eq!(
            got,
            vec![
                (Some(p_base), d2),
                (Some(agent("sess-x")), d3),
            ]
        );
        assert!(!all.value.iter().any(|r| r.record == d1));
    }

    #[test]
    fn rebuild_equal() {
        let mut fx = ReadFixture::new("rebuild_eq");
        fx.append(CELL_CLAIM, RecordKind::ClaimCommit, Some(agent("s1")), b"a");
        let a1 = fx.anchor();
        let src = fx.source();
        let mut incremental = Projection::<ExecutionPrincipalIndex>::build(&src, &a1).unwrap();

        fx.append(CELL_FCST, RecordKind::Registration, Some(agent("s2")), b"b");
        fx.append(CELL_CLAIM, RecordKind::ClaimCommit, Some(agent("s3")), b"c");
        let a2 = fx.anchor();
        incremental.advance(&src, &a2).unwrap();
        let inc_bytes = incremental.canonical_bytes().unwrap();

        drop(incremental);
        let rebuilt = Projection::<ExecutionPrincipalIndex>::build(&src, &a2).unwrap();
        assert_eq!(rebuilt.anchor(), &a2);
        assert_eq!(rebuilt.canonical_bytes().unwrap(), inc_bytes);
    }
}
