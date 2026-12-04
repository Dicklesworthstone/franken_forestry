//! BD-065 E2E probe driving all 6 scenarios of `e2e/ledger_principal.sh`.
//! Pure stdout JSON result per step; operates exclusively on the scratch directory passed in argv[1].

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    Anchor, CELL_FCST, ClaimId, Digest32, LaneId, LedgerCell, MethodEditionId, Principal, RegionId,
    SessionId, TenantId, WorldKind,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{BasisSet, BasisTag, FamilyKind, MeasurandId, QuantityKind};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::check_author_required;
use fforest_ledger::ledger::{
    CommittedHead, LedgerRecord, RecordKind, encode_frame, encode_head, encode_segment_header,
    record_digest,
};
use fforest_ledger::principal::{
    ExecutionPrincipalIndex, query_by_segment, query_by_session,
};
use fforest_ledger::projection::{Projection, ProjectionLimits, ProjectionSource};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, LegacyAuthorSegment, PoolingMember, SegmentKey,
    StoredSegment, check_pooling_members,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn hex32(bytes: [u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn emit(step: &str, input: &[u8], expected: &str, observed: &str, pass: bool, exit_code: i64) {
    let sha = hex32(sha256(input).0);
    let obj = Value::object([
        ("bead", Value::str("BD-065")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("input_sha256", Value::str(sha)),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("verdict", Value::str(if pass { "pass" } else { "fail" })),
    ]);
    let line = String::from_utf8(canonical::encode(&obj).unwrap()).unwrap();
    println!("{line}");
}

struct ScratchLedger {
    base: PathBuf,
    world: WorldKind,
    cells: BTreeMap<LedgerCell, Vec<LedgerRecord>>,
}

impl ScratchLedger {
    fn new(base: &Path) -> Self {
        fs::create_dir_all(base).unwrap();
        Self {
            base: base.to_path_buf(),
            world: WorldKind::Shadow {
                tenant: TenantId::new("syn-e2e-bd065").unwrap(),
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
    ) -> Result<Digest32, (Option<u16>, u8, String)> {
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
        let rec = LedgerRecord {
            cell,
            epoch: 1,
            seq,
            prev,
            body: root,
            cites: Vec::new(),
            kind,
            author,
            recorded: TimeBounds::new(
                ForestTime::from_micros(seq as i64 * 1_000),
                ForestTime::from_micros(seq as i64 * 1_000),
                TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            )
            .unwrap(),
        };
        if let Err(err) = check_author_required(&rec, &BTreeSet::new()) {
            return Err((err.code().map(|c| c.0), err.exit_code(), err.message));
        }
        let d = record_digest(&rec).unwrap();
        rows.push(rec);
        self.publish(cell);
        Ok(d)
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
                CommittedHead::new(cell, 1, last.seq, record_digest(last).unwrap()).unwrap()
            }
        };
        fs::write(dir.join("head"), encode_head(&head)).unwrap();
    }

    fn anchor(&self) -> Anchor {
        let rows = self
            .cells
            .iter()
            .map(|(&cell, recs)| {
                (
                    cell,
                    recs.len() as u64,
                    recs.last()
                        .map_or(Digest32([0; 32]), |r| record_digest(r).unwrap()),
                )
            })
            .collect();
        Anchor::new(rows).unwrap()
    }

    fn index(&self) -> Projection<ExecutionPrincipalIndex> {
        let src =
            ProjectionSource::open(&self.base, self.world.clone(), ProjectionLimits::default())
                .unwrap();
        Projection::<ExecutionPrincipalIndex>::build(&src, &self.anchor()).unwrap()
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

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("usage: principal_probe <scratch-dir>");
    let mut ledger = ScratchLedger::new(Path::new(&dir));
    let mut all_ok = true;

    let meas = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("fia-nsvb-v1").unwrap(),
        BasisSet::from([BasisTag::OutsideBark]),
    )
    .unwrap();
    let lane = LaneId::new("lane-stumpage").unwrap();
    let region = RegionId::new("us-se").unwrap();
    let fi_a = ForecasterIdentity::new(
        Digest32([0x11; 32]),
        Digest32([0x22; 32]),
        Digest32([0x33; 32]),
        Digest32([0x44; 32]),
        Digest32([0x55; 32]),
        Digest32([0x66; 32]),
    );
    let seg_a = SegmentKey::for_forecaster(
        FamilyKind::World,
        meas.clone(),
        lane.clone(),
        region.clone(),
        Days(90),
        &fi_a,
        CorrectionTag::Raw,
    );
    let seg_a_bytes = canonical::encode(&StoredSegment::V2(seg_a.clone()).to_value()).unwrap();

    // Step 1: Commit a forecast registration without an author -> 235, exit 3, naming Registration.
    let res1 = ledger.append(CELL_FCST, RecordKind::Registration, None, &seg_a_bytes);
    let ok1 = matches!(res1, Err((Some(235), 3, ref m)) if m.contains("Registration"));
    all_ok &= ok1;
    let obs1 = match &res1 {
        Err((code, exit, m)) => format!("code={code:?} exit={exit} msg={m}"),
        Ok(d) => format!("unexpected commit {d}"),
    };
    emit(
        "step1_missing_author_235",
        &seg_a_bytes,
        "code=235 exit=3 naming Registration",
        &obs1,
        ok1,
        if ok1 { 3 } else { 8 },
    );

    // Step 2: Commit ten forecasts from ten Agent sessions under one ForecasterIdentity.
    let mut v2_records = Vec::new();
    for i in 1..=10 {
        let d = ledger
            .append(
                CELL_FCST,
                RecordKind::Registration,
                Some(agent(&format!("sess-{i:02}"))),
                &seg_a_bytes,
            )
            .unwrap();
        v2_records.push(d);
    }
    let idx2 = ledger.index();
    let att2 = query_by_segment(&idx2, &seg_a);
    let ok2 = att2.value.records.len() == 10 && att2.value.principals.len() == 10;
    all_ok &= ok2;
    emit(
        "step2_ten_sessions_one_segment",
        &seg_a_bytes,
        "1 segment, 10 records, 10 distinct principals",
        &format!(
            "records={} principals={}",
            att2.value.records.len(),
            att2.value.principals.len()
        ),
        ok2,
        if ok2 { 0 } else { 8 },
    );

    // Step 3: Change tools and commit -> new segment procedure id.
    let fi_b = ForecasterIdentity::new(
        Digest32([0x11; 32]),
        Digest32([0x22; 32]),
        Digest32([0x99; 32]),
        Digest32([0x44; 32]),
        Digest32([0x55; 32]),
        Digest32([0x66; 32]),
    );
    let seg_b = SegmentKey::for_forecaster(
        FamilyKind::World,
        meas.clone(),
        lane.clone(),
        region.clone(),
        Days(90),
        &fi_b,
        CorrectionTag::Raw,
    );
    let seg_b_bytes = canonical::encode(&StoredSegment::V2(seg_b.clone()).to_value()).unwrap();
    let _ = ledger
        .append(
            CELL_FCST,
            RecordKind::Registration,
            Some(agent("sess-tools-change")),
            &seg_b_bytes,
        )
        .unwrap();
    let ok3 = seg_b.procedure != seg_a.procedure && seg_b.procedure == fi_b.id();
    all_ok &= ok3;
    emit(
        "step3_tools_change_new_procedure",
        &seg_b_bytes,
        "new distinct procedure id",
        &format!("old={} new={}", seg_a.procedure, seg_b.procedure),
        ok3,
        if ok3 { 0 } else { 8 },
    );

    // Step 4: Commit one Raw and one Corrected record -> two distinct segments.
    let seg_corr = SegmentKey::for_forecaster(
        FamilyKind::World,
        meas,
        lane,
        region,
        Days(90),
        &fi_a,
        CorrectionTag::Corrected {
            correction: ClaimId(Digest32([0xCC; 32])),
        },
    );
    let seg_corr_bytes = canonical::encode(&StoredSegment::V2(seg_corr.clone()).to_value()).unwrap();
    let _ = ledger
        .append(
            CELL_FCST,
            RecordKind::Registration,
            Some(agent("sess-corrected")),
            &seg_corr_bytes,
        )
        .unwrap();
    let idx4 = ledger.index();
    let raw_att = query_by_segment(&idx4, &seg_a);
    let corr_att = query_by_segment(&idx4, &seg_corr);
    let ok4 = seg_a != seg_corr && raw_att.value.records.len() == 10 && corr_att.value.records.len() == 1;
    all_ok &= ok4;
    emit(
        "step4_raw_vs_corrected_distinct",
        &seg_corr_bytes,
        "two distinct segments (raw=10, corrected=1)",
        &format!(
            "raw_records={} corrected_records={}",
            raw_att.value.records.len(),
            corr_att.value.records.len()
        ),
        ok4,
        if ok4 { 0 } else { 8 },
    );

    // Step 5: Query by one session -> exactly one record with its anchor.
    let target_session = SessionId::new("sess-05").unwrap();
    let sess_ans = query_by_session(&idx4, &target_session);
    let ok5 = sess_ans.value.len() == 1 && !sess_ans.anchor.rows().is_empty();
    all_ok &= ok5;
    emit(
        "step5_query_by_session",
        target_session.as_str().as_bytes(),
        "1 record with non-empty anchor",
        &format!(
            "records={} anchor_digest={}",
            sess_ans.value.len(),
            sess_ans.anchor.digest()
        ),
        ok5,
        if ok5 { 0 } else { 8 },
    );

    // Step 6: Submit a runtime pooling request including a fixture v1 segment -> 229, exit 3.
    let legacy_bytes = LegacyAuthorSegment(Digest32([0xEE; 32])).p8_bytes();
    let legacy_decoded = StoredSegment::from_p8(&legacy_bytes).unwrap();
    let members = vec![
        PoolingMember {
            record: v2_records[0],
            segment: StoredSegment::V2(seg_a),
        },
        PoolingMember {
            record: Digest32([0xED; 32]),
            segment: legacy_decoded,
        },
    ];
    let res6 = check_pooling_members(&members);
    let ok6 = matches!(&res6, Err(r) if r.code().0 == 229 && r.exit().0 == 3);
    all_ok &= ok6;
    let obs6 = match &res6 {
        Err(r) => format!("code={} exit={} where={}", r.code(), r.exit().0, r.where_().as_str()),
        Ok(_) => "unexpectedly accepted legacy v1 member".into(),
    };
    emit(
        "step6_legacy_v1_pooling_229",
        &legacy_bytes,
        "FFOREST-REF-229 exit=3 naming v1 record",
        &obs6,
        ok6,
        if ok6 { 3 } else { 8 },
    );

    if !all_ok {
        std::process::exit(8);
    }
}
