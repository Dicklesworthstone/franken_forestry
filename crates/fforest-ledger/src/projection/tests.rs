use super::*;
use crate::ledger::{CommittedHead, encode_frame, encode_head, encode_segment_header};
use fforest_core::ids::{BaselineId, CELL_CLAIM, CELL_FCST, Principal, TenantId};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

/// These are explicitly encoded read fixtures, not admitted ledger writers.
/// They exercise the production readers on any filesystem; no test skips or
/// fabricated storage-admission evidence are needed.
struct Fixture {
    base: PathBuf,
    world: WorldKind,
    cells: BTreeMap<LedgerCell, Vec<LedgerRecord>>,
}

impl Fixture {
    fn new() -> Self {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/projection-tests");
        fs::create_dir_all(&parent).unwrap();
        let base = loop {
            let candidate = parent.join(format!(
                "{}-{}",
                std::process::id(),
                NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create fixture: {error}"),
            }
        };
        Self {
            base,
            world: WorldKind::Shadow {
                tenant: TenantId::new("syn-projection-tests").unwrap(),
            },
            cells: BTreeMap::new(),
        }
    }

    fn source(&self) -> ProjectionSource {
        ProjectionSource::open(&self.base, self.world.clone(), ProjectionLimits::default()).unwrap()
    }

    fn genesis(&mut self, cell: LedgerCell) {
        self.cells.entry(cell).or_default();
        self.publish(cell);
    }

    fn append(&mut self, cell: LedgerCell, kind: RecordKind, body: &[u8], epoch: u64) -> Digest32 {
        let root = CasStore::open(&self.base)
            .unwrap()
            .put_bytes(body)
            .unwrap()
            .root;
        let rows = self.cells.entry(cell).or_default();
        let seq = rows.len() as u64 + 1;
        let record = LedgerRecord {
            cell,
            epoch,
            seq,
            prev: rows
                .last()
                .map_or(Digest32([0; 32]), |r| record_digest(r).unwrap()),
            body: root,
            cites: Vec::new(),
            kind,
            author: Some(Principal::Baseline {
                id: BaselineId::new("projection-test").unwrap(),
            }),
            // Deliberately decrease wall time: only sequence orders a cell.
            recorded: TimeBounds::new(
                ForestTime::from_micros(-(seq as i64)),
                ForestTime::from_micros(-(seq as i64)),
                TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            )
            .unwrap(),
        };
        rows.push(record);
        self.publish(cell);
        root
    }

    fn publish(&self, cell: LedgerCell) {
        let dir = self.base.join("ledger").join(cell.get().to_string());
        let segments = dir.join("segments");
        fs::create_dir_all(&segments).unwrap();
        let records = &self.cells[&cell];
        let mut previous_epoch = 0;
        let mut first = 0;
        let mut bytes = Vec::new();
        for record in records {
            if record.epoch != previous_epoch {
                if !bytes.is_empty() {
                    write_synced(&segments.join(format!("{first:020}.seg")), &bytes);
                }
                first = record.seq;
                bytes = encode_segment_header(&self.world).unwrap();
            }
            bytes.extend(encode_frame(record).unwrap());
            previous_epoch = record.epoch;
        }
        if !bytes.is_empty() {
            write_synced(&segments.join(format!("{first:020}.seg")), &bytes);
        }
        let head = records
            .last()
            .map_or(CommittedHead::genesis(cell), |record| {
                CommittedHead::new(
                    cell,
                    record.epoch,
                    record.seq,
                    record_digest(record).unwrap(),
                )
                .unwrap()
            });
        write_synced(&dir.join("head"), &encode_head(&head));
        fs::File::open(&segments).unwrap().sync_all().unwrap();
        fs::File::open(&dir).unwrap().sync_all().unwrap();
    }

    fn anchor(&self) -> Anchor {
        Anchor::new(
            self.cells
                .iter()
                .map(|(&cell, records)| {
                    records
                        .last()
                        .map_or((cell, 0, Digest32([0; 32])), |record| {
                            (cell, record.seq, record_digest(record).unwrap())
                        })
                })
                .collect(),
        )
        .unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn write_synced(path: &Path, bytes: &[u8]) {
    fs::write(path, bytes).unwrap();
    fs::File::open(path).unwrap().sync_all().unwrap();
}

fn code(error: ProjectionError) -> Option<u16> {
    error.code().map(|code| code.0)
}

#[test]
fn rebuild_equal() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_FCST, RecordKind::Registration, b"forecast first", 1);
    let source = fixture.source();
    let mut projection = Projection::<RecordKindIndex>::build(&source, &fixture.anchor()).unwrap();
    for batch in 0..3 {
        fixture.append(
            CELL_EVID,
            RecordKind::SnapshotImport,
            b"new evidence",
            1 + batch,
        );
        fixture.append(
            CELL_FCST,
            RecordKind::Resolution,
            b"new resolution",
            1 + batch,
        );
        projection.advance(&source, &fixture.anchor()).unwrap();
    }
    let before = projection.canonical_bytes().unwrap();
    let anchor = projection.anchor().clone();
    drop(projection);
    let rebuilt = Projection::<RecordKindIndex>::build(&source, &anchor).unwrap();
    assert_eq!(before, rebuilt.canonical_bytes().unwrap());
    let answer = rebuilt.query(|states| (states[&CELL_EVID].clone(), states[&CELL_FCST].clone()));
    assert_eq!(answer.anchor, anchor);
    assert_eq!(answer.value.0.count(RecordKind::SnapshotImport), 3);
    assert_eq!(answer.value.1.count(RecordKind::Registration), 1);
    assert_eq!(answer.value.1.count(RecordKind::Resolution), 3);
}

#[test]
fn empty_genesis_and_older_anchor_answers_are_distinct() {
    let mut fixture = Fixture::new();
    let source = fixture.source();
    let empty = Projection::<RecordKindIndex>::build(&source, &Anchor::default()).unwrap();
    assert!(empty.query(|states| states.is_empty()).value);
    fixture.genesis(CELL_CLAIM);
    let genesis = fixture.anchor();
    fixture.append(CELL_CLAIM, RecordKind::ClaimCommit, b"claim", 1);
    let mut projection = Projection::<RecordKindIndex>::build(&source, &fixture.anchor()).unwrap();
    projection.rebuild(&source, &genesis).unwrap();
    let answer = projection.query(|states| states[&CELL_CLAIM].clone());
    assert_eq!(answer.anchor, genesis);
    assert_eq!(answer.world, fixture.world);
    assert_eq!(answer.value.last_seq(), 0);
    assert_eq!(answer.value.count(RecordKind::ClaimCommit), 0);
    assert_ne!(
        projection.canonical_bytes().unwrap(),
        empty.canonical_bytes().unwrap()
    );
}

#[test]
fn all_record_kinds_keep_distinct_counts_and_canonical_bytes() {
    let mut fixture = Fixture::new();
    let kinds = [
        RecordKind::ClaimCommit,
        RecordKind::Supersede,
        RecordKind::Registration,
        RecordKind::Resolution,
        RecordKind::HumanAct,
        RecordKind::Witness,
        RecordKind::Amend,
        RecordKind::Investigation,
        RecordKind::Settlement,
        RecordKind::SnapshotImport,
        RecordKind::Custom(0),
        RecordKind::Custom(7),
        RecordKind::Custom(u16::MAX),
    ];
    for kind in kinds {
        fixture.append(CELL_EVID, kind, b"body", 1);
    }
    let projection =
        Projection::<RecordKindIndex>::build(&fixture.source(), &fixture.anchor()).unwrap();
    let answer = projection.query(|states| states[&CELL_EVID].clone());
    for kind in kinds {
        assert_eq!(answer.value.count(kind), 1);
    }
    assert_eq!(answer.value.count(RecordKind::Custom(8)), 0);
    assert_eq!(answer.value.last_seq(), kinds.len() as u64);
    let bytes = canonical::to_bytes(&answer.value).unwrap();
    assert_eq!(
        canonical::from_bytes::<RecordCounts>(&bytes).unwrap(),
        answer.value
    );
    let exported = projection.canonical_bytes().unwrap();
    assert_eq!(
        canonical::encode(&canonical::decode(&exported).unwrap()).unwrap(),
        exported
    );
}

#[test]
fn foreign_and_corrupt_anchors_refuse_before_publishing() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_EVID, RecordKind::Witness, b"body", 1);
    let source = fixture.source();
    let anchor = fixture.anchor();
    let mut projection = Projection::<RecordKindIndex>::build(&source, &anchor).unwrap();
    let before = projection.canonical_bytes().unwrap();
    for (candidate, expected) in [
        (
            Anchor::new(vec![(CELL_EVID, 2, anchor.rows()[0].2)]).unwrap(),
            217,
        ),
        (
            Anchor::new(vec![(CELL_EVID, 1, Digest32([9; 32]))]).unwrap(),
            218,
        ),
        (
            Anchor::new(vec![
                (CELL_EVID, 1, anchor.rows()[0].2),
                (CELL_FCST, 0, Digest32([0; 32])),
            ])
            .unwrap(),
            217,
        ),
    ] {
        assert_eq!(
            code(projection.advance(&source, &candidate).unwrap_err()),
            Some(expected)
        );
        assert_eq!(projection.canonical_bytes().unwrap(), before);
    }
    let bad_genesis = Anchor::new(vec![(CELL_EVID, 0, Digest32([9; 32]))]).unwrap();
    assert_eq!(
        code(
            Projection::<RecordKindIndex>::build(&source, &bad_genesis)
                .err()
                .unwrap()
        ),
        Some(218)
    );
    let segment = fixture
        .base
        .join("ledger/1/segments/00000000000000000001.seg");
    let mut bytes = fs::read(&segment).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(segment, bytes).unwrap();
    assert_eq!(
        code(projection.advance(&source, &anchor).unwrap_err()),
        Some(218)
    );
    assert_eq!(projection.canonical_bytes().unwrap(), before);
}

#[test]
fn regression_removed_cells_and_wrong_source_do_not_change_state() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_EVID, RecordKind::Witness, b"first", 1);
    let earlier = fixture.anchor();
    fixture.append(CELL_EVID, RecordKind::Witness, b"second", 1);
    let source = fixture.source();
    let mut projection = Projection::<RecordKindIndex>::build(&source, &fixture.anchor()).unwrap();
    let before = projection.canonical_bytes().unwrap();
    for anchor in [earlier, Anchor::default()] {
        assert!(matches!(
            projection.advance(&source, &anchor),
            Err(ProjectionError::Regression { .. })
        ));
    }
    let other = Fixture::new();
    assert!(matches!(
        projection.advance(&other.source(), &fixture.anchor()),
        Err(ProjectionError::SourceMismatch)
    ));
    let wrong_world = WorldKind::Real {
        tenant: TenantId::new("syn-projection-tests").unwrap(),
    };
    let wrong =
        ProjectionSource::open(&fixture.base, wrong_world, ProjectionLimits::default()).unwrap();
    assert!(matches!(
        projection.advance(&wrong, &fixture.anchor()),
        Err(ProjectionError::SourceMismatch)
    ));
    assert_eq!(
        code(
            Projection::<RecordKindIndex>::build(&wrong, &fixture.anchor())
                .err()
                .unwrap()
        ),
        Some(218)
    );
    assert_eq!(projection.canonical_bytes().unwrap(), before);
}

#[test]
fn rewritten_old_prefix_is_rejected_even_when_new_anchor_is_self_consistent() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_EVID, RecordKind::Witness, b"first", 1);
    let source = fixture.source();
    let mut projection = Projection::<RecordKindIndex>::build(&source, &fixture.anchor()).unwrap();
    let before = projection.canonical_bytes().unwrap();
    fixture.cells.get_mut(&CELL_EVID).unwrap()[0].kind = RecordKind::Amend;
    fixture.publish(CELL_EVID);
    fixture.append(CELL_EVID, RecordKind::Witness, b"second", 1);
    assert_eq!(
        code(projection.advance(&source, &fixture.anchor()).unwrap_err()),
        Some(218)
    );
    assert_eq!(projection.canonical_bytes().unwrap(), before);
}

struct BodySequence;
impl CellProjection for BodySequence {
    type State = Vec<String>;
    const NAME: &'static str = "test-body-sequence/v1";
    fn initial(_: LedgerCell) -> Self::State {
        Vec::new()
    }
    fn apply(
        state: &mut Self::State,
        _: &LedgerRecord,
        body: &[u8],
    ) -> Result<(), ProjectionError> {
        let text =
            std::str::from_utf8(body).map_err(|e| ProjectionError::Reducer(e.to_string()))?;
        state.push(text.to_owned());
        if text == "reject" {
            return Err(ProjectionError::Reducer(
                "deliberate failure after mutation".into(),
            ));
        }
        Ok(())
    }
}

#[test]
fn verified_bodies_drive_reduction_and_late_errors_are_atomic() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_FCST, RecordKind::Registration, b"first", 1);
    let source = fixture.source();
    let mut projection = Projection::<BodySequence>::build(&source, &fixture.anchor()).unwrap();
    let before = projection.canonical_bytes().unwrap();
    fixture.append(
        CELL_EVID,
        RecordKind::Witness,
        b"earlier-cell-but-later-batch",
        1,
    );
    fixture.append(CELL_FCST, RecordKind::Resolution, b"reject", 1);
    assert!(matches!(
        projection.advance(&source, &fixture.anchor()),
        Err(ProjectionError::Reducer(_))
    ));
    assert_eq!(projection.canonical_bytes().unwrap(), before);
    assert_eq!(
        projection.query(|states| states[&CELL_FCST].clone()).value,
        vec!["first"]
    );
}

#[test]
fn missing_new_or_retained_cas_body_cannot_publish_an_advance() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_EVID, RecordKind::Witness, b"old body", 1);
    let source = fixture.source();
    let mut projection = Projection::<BodySequence>::build(&source, &fixture.anchor()).unwrap();
    let before = projection.canonical_bytes().unwrap();
    let root = fixture.append(CELL_FCST, RecordKind::Resolution, b"new body", 1);
    let path = source.cas.object_path(root);
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(
        code(projection.advance(&source, &fixture.anchor()).unwrap_err()),
        Some(218)
    );
    assert_eq!(projection.canonical_bytes().unwrap(), before);
    fs::write(&path, bytes).unwrap();
    projection.advance(&source, &fixture.anchor()).unwrap();
    let after = projection.canonical_bytes().unwrap();
    let old = fixture.cells[&CELL_EVID][0].body;
    fs::remove_file(source.cas.object_path(old)).unwrap();
    assert_eq!(
        code(projection.advance(&source, &fixture.anchor()).unwrap_err()),
        Some(218)
    );
    assert_eq!(projection.canonical_bytes().unwrap(), after);
}

#[test]
fn caller_limits_are_distinct_from_digest_failures() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_EVID, RecordKind::Witness, b"payload", 1);
    for limits in [
        ProjectionLimits {
            max_records: 0,
            ..ProjectionLimits::default()
        },
        ProjectionLimits {
            max_record_bytes: 1,
            ..ProjectionLimits::default()
        },
        ProjectionLimits {
            max_body_bytes: 1,
            ..ProjectionLimits::default()
        },
    ] {
        let source = ProjectionSource::open(&fixture.base, fixture.world.clone(), limits).unwrap();
        let error = Projection::<RecordKindIndex>::build(&source, &fixture.anchor())
            .err()
            .unwrap();
        assert_eq!(error.exit_code(), 4);
        assert_eq!(error.code(), None);
    }
}

#[test]
fn epoch_takeover_and_repeated_advance_are_idempotent() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_EVID, RecordKind::Witness, b"payload", 1);
    let source = fixture.source();
    let anchor = fixture.anchor();
    let mut projection = Projection::<RecordKindIndex>::build(&source, &anchor).unwrap();
    let before = projection.canonical_bytes().unwrap();
    let head = CommittedHead::new(CELL_EVID, 2, anchor.rows()[0].1, anchor.rows()[0].2).unwrap();
    write_synced(&fixture.base.join("ledger/1/head"), &encode_head(&head));
    projection.advance(&source, &anchor).unwrap();
    projection.advance(&source, &anchor).unwrap();
    assert_eq!(projection.canonical_bytes().unwrap(), before);
    fixture.append(CELL_EVID, RecordKind::Amend, b"next epoch", 2);
    projection.advance(&source, &fixture.anchor()).unwrap();
    assert_eq!(projection.query(|s| s[&CELL_EVID].last_seq()).value, 2);
}

fn files(path: &Path, output: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, output);
        } else {
            output.insert(path.clone(), fs::read(path).unwrap());
        }
    }
}

#[test]
fn drop_never_touches_ledger_or_cas() {
    let mut fixture = Fixture::new();
    fixture.append(CELL_EVID, RecordKind::Witness, b"payload", 1);
    let mut before = BTreeMap::new();
    files(&fixture.base, &mut before);
    let projection =
        Projection::<RecordKindIndex>::build(&fixture.source(), &fixture.anchor()).unwrap();
    drop(projection);
    let mut after = BTreeMap::new();
    files(&fixture.base, &mut after);
    assert_eq!(before, after);
}

#[test]
fn incremental_equals_scratch_for_order_sensitive_states_and_batch_splits() {
    for seed in 0..12u64 {
        let mut fixture = Fixture::new();
        let source = fixture.source();
        let mut projection =
            Projection::<BodySequence>::build(&source, &Anchor::default()).unwrap();
        let mut rng = seed + 1;
        for step in 0..18 {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let cell = [CELL_EVID, CELL_CLAIM, CELL_FCST][((rng >> 32) % 3) as usize];
            fixture.append(
                cell,
                RecordKind::Custom((step % 4) as u16),
                format!("{seed}/{step}").as_bytes(),
                1,
            );
            if step % 5 == (seed % 5) as usize || step == 17 {
                projection.advance(&source, &fixture.anchor()).unwrap();
                let scratch =
                    Projection::<BodySequence>::build(&source, &fixture.anchor()).unwrap();
                assert_eq!(
                    projection.canonical_bytes().unwrap(),
                    scratch.canonical_bytes().unwrap(),
                    "seed {seed}, step {step}"
                );
            }
        }
    }
}

#[test]
fn record_count_decoder_rejects_forged_totals_and_kind_order() {
    for bytes in [
        br#"{"kinds":[],"last_seq":1}"#.as_slice(),
        br#"{"kinds":[{"count":0,"kind":"Witness"}],"last_seq":0}"#,
        br#"{"kinds":[{"count":1,"kind":"Witness"},{"count":1,"kind":"Witness"}],"last_seq":2}"#,
        br#"{"kinds":[{"count":1,"kind":"Amend"},{"count":1,"kind":"Witness"}],"last_seq":2}"#,
        br#"{"kinds":[{"count":1,"kind":{"Custom":65536}}],"last_seq":1}"#,
    ] {
        assert_eq!(
            canonical::from_bytes::<RecordCounts>(bytes)
                .unwrap_err()
                .code(),
            218
        );
    }
}
