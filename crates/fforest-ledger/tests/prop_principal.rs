//! BD-065 property tests:
//! - `prop::index_partition`: per-principal queries partition attributable records exactly.
//! - `prop::segment_key_injective_on_fields`: distinct field tuples give distinct keys and P-8 bytes.
//! - `prop::any_legacy_member_refuses`: runtime check refuses 229 iff >= 1 member is LegacyAuthorSegment.

use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, CELL_EVID, CELL_FCST, ClaimId, Digest32, LaneId, LedgerCell,
    MethodEditionId, ModelId, PersonId, Principal, RegionId, RoleId, SemVer, SessionId, TenantId,
    WorldKind,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::RefusalCode;
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{BasisSet, BasisTag, FamilyKind, MeasurandId, QuantityKind};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::{
    CommittedHead, LedgerRecord, RecordKind, encode_frame, encode_head, encode_segment_header,
    record_digest,
};
use fforest_ledger::principal::{
    ExecutionPrincipalIndex, query_all_attributable, query_by_principal,
};
use fforest_ledger::projection::{Projection, ProjectionLimits, ProjectionSource};
use fforest_verify::forecast::{
    CorrectionTag, ForecasterIdentity, LegacyAuthorSegment, PoolingMember, SegmentKey,
    StoredSegment, check_pooling_members,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_PROP_DIR: AtomicU64 = AtomicU64::new(0);

fn next_u32(stream: u32, step: &mut u32) -> u32 {
    let ctr = [*step, stream, 0xBD065, 0];
    *step += 1;
    philox4x32_10(ctr, [0x0650_0001, 0xFACE_B00C])[0]
}

fn rand_digest(stream: u32, step: &mut u32) -> Digest32 {
    let mut bytes = [0u8; 32];
    for chunk in bytes.as_chunks_mut::<4>().0 {
        chunk.copy_from_slice(&next_u32(stream, step).to_le_bytes());
    }
    Digest32(bytes)
}

mod prop {
    use super::*;

    #[test]
    fn index_partition() {
        let mut step = 0u32;
        let principals = [
            Principal::Agent {
                program: "codex".into(),
                model: "gpt-5".into(),
                version: "1".into(),
                session: SessionId::new("s-a").unwrap(),
            },
            Principal::Agent {
                program: "codex".into(),
                model: "gpt-5".into(),
                version: "1".into(),
                session: SessionId::new("s-b").unwrap(),
            },
            Principal::Model {
                id: ModelId::new("fvs").unwrap(),
                version: SemVer {
                    major: 1,
                    minor: 0,
                    patch: 0,
                },
            },
            Principal::Human {
                person: PersonId::new("p1").unwrap(),
                role: RoleId::new("analyst").unwrap(),
            },
            Principal::Baseline {
                id: BaselineId::new("b1").unwrap(),
            },
        ];
        let cells_pool = [CELL_EVID, CELL_CLAIM, CELL_FCST];

        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/prop-principal");
        fs::create_dir_all(&parent).unwrap();

        for trial in 0..24u32 {
            let base = parent.join(format!(
                "trial-{}-{}-{}",
                std::process::id(),
                trial,
                NEXT_PROP_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&base).unwrap();
            let world = WorldKind::Shadow {
                tenant: TenantId::new("syn-prop-principal").unwrap(),
            };
            let mut cas = CasStore::open(&base).unwrap();
            let body_root = cas.put_bytes(b"prop-body").unwrap().root;

            let mut by_cell: BTreeMap<LedgerCell, Vec<LedgerRecord>> = BTreeMap::new();
            let n_records = 8 + (next_u32(trial, &mut step) % 25);
            let mut expected_attributable: BTreeSet<Digest32> = BTreeSet::new();

            for _ in 0..n_records {
                let cell = cells_pool[(next_u32(trial, &mut step) as usize) % cells_pool.len()];
                let p_pick = (next_u32(trial, &mut step) as usize) % (principals.len() + 1);
                let (kind, author) = if p_pick == principals.len() {
                    (RecordKind::Custom(200), None)
                } else {
                    (RecordKind::ClaimCommit, Some(principals[p_pick].clone()))
                };
                let rows = by_cell.entry(cell).or_default();
                let seq = rows.len() as u64 + 1;
                let prev = rows
                    .last()
                    .map_or(Digest32([0; 32]), |r| record_digest(r).unwrap());
                let rec = LedgerRecord {
                    cell,
                    epoch: 1,
                    seq,
                    prev,
                    body: body_root,
                    cites: Vec::new(),
                    kind,
                    author: author.clone(),
                    recorded: TimeBounds::new(
                        ForestTime::from_micros(seq as i64 * 100),
                        ForestTime::from_micros(seq as i64 * 100),
                        TimeEvidence {
                            source: TimeSource::HostClock,
                            receipt: None,
                        },
                    )
                    .unwrap(),
                };
                let d = record_digest(&rec).unwrap();
                if author.is_some() {
                    expected_attributable.insert(d);
                }
                rows.push(rec);
            }

            let mut anchor_rows = Vec::new();
            for (&cell, recs) in &by_cell {
                let dir = base.join("ledger").join(cell.get().to_string());
                let segments = dir.join("segments");
                fs::create_dir_all(&segments).unwrap();
                let mut seg = encode_segment_header(&world).unwrap();
                for r in recs {
                    seg.extend(encode_frame(r).unwrap());
                }
                fs::write(segments.join("00000000000000000001.seg"), &seg).unwrap();
                let last = recs.last().unwrap();
                let last_d = record_digest(last).unwrap();
                let head = CommittedHead::new(cell, 1, last.seq, last_d).unwrap();
                fs::write(dir.join("head"), encode_head(&head)).unwrap();
                anchor_rows.push((cell, last.seq, last_d));
            }
            let anchor = Anchor::new(anchor_rows).unwrap();
            let src = ProjectionSource::open(&base, world, ProjectionLimits::default()).unwrap();
            let proj = Projection::<ExecutionPrincipalIndex>::build(&src, &anchor).unwrap();

            let mut union_partition: BTreeSet<Digest32> = BTreeSet::new();
            let mut sum_counts = 0usize;
            for p in &principals {
                let ans = query_by_principal(&proj, p);
                assert_eq!(ans.anchor, anchor);
                sum_counts += ans.value.len();
                for r in ans.value {
                    assert!(
                        union_partition.insert(r.record),
                        "record appeared in multiple principal buckets"
                    );
                }
            }
            assert_eq!(sum_counts, expected_attributable.len());
            assert_eq!(union_partition, expected_attributable);

            let all_attr: BTreeSet<Digest32> = query_all_attributable(&proj)
                .value
                .into_iter()
                .map(|r| r.record)
                .collect();
            assert_eq!(all_attr, expected_attributable);

            let _ = fs::remove_dir_all(&base);
        }
    }

    #[test]
    fn segment_key_injective_on_fields() {
        let families = [
            FamilyKind::World,
            FamilyKind::Contract,
            FamilyKind::Counterfactual,
        ];
        let methods = [
            MethodEditionId::new("m-1").unwrap(),
            MethodEditionId::new("m-2").unwrap(),
        ];
        let lanes = [LaneId::new("lane-a").unwrap(), LaneId::new("lane-b").unwrap()];
        let regions = [RegionId::new("us-se").unwrap(), RegionId::new("us-pnw").unwrap()];
        let horizons = [Days(30), Days(365)];
        let forecasters = [
            ForecasterIdentity::new(
                Digest32([1; 32]),
                Digest32([2; 32]),
                Digest32([3; 32]),
                Digest32([4; 32]),
                Digest32([5; 32]),
                Digest32([6; 32]),
            ),
            ForecasterIdentity::new(
                Digest32([1; 32]),
                Digest32([2; 32]),
                Digest32([9; 32]),
                Digest32([4; 32]),
                Digest32([5; 32]),
                Digest32([6; 32]),
            ),
        ];
        let corrections = [
            CorrectionTag::Raw,
            CorrectionTag::Corrected {
                correction: ClaimId(Digest32([0xAA; 32])),
            },
            CorrectionTag::Corrected {
                correction: ClaimId(Digest32([0xBB; 32])),
            },
        ];

        let mut seen_keys = BTreeSet::new();
        let mut seen_bytes = BTreeSet::new();
        let mut total = 0usize;
        for &family in &families {
            for method in &methods {
                let estimand = MeasurandId::new(
                    QuantityKind::Volume,
                    method.clone(),
                    BasisSet::from([BasisTag::OutsideBark]),
                )
                .unwrap();
                for lane in &lanes {
                    for region in &regions {
                        for &horizon in &horizons {
                            for fi in &forecasters {
                                for &correction in &corrections {
                                    let key = SegmentKey::for_forecaster(
                                        family,
                                        estimand.clone(),
                                        lane.clone(),
                                        region.clone(),
                                        horizon,
                                        fi,
                                        correction,
                                    );
                                    let bytes = key.p8_bytes().unwrap();
                                    assert_eq!(SegmentKey::from_p8(&bytes).unwrap(), key);
                                    assert!(seen_keys.insert(key), "duplicate SegmentKey");
                                    assert!(seen_bytes.insert(bytes), "duplicate P-8 bytes");
                                    total += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(total, 3 * 2 * 2 * 2 * 2 * 2 * 3);
    }

    #[test]
    fn any_legacy_member_refuses() {
        let mut step = 0u32;
        let fi = ForecasterIdentity::new(
            Digest32([1; 32]),
            Digest32([2; 32]),
            Digest32([3; 32]),
            Digest32([4; 32]),
            Digest32([5; 32]),
            Digest32([6; 32]),
        );
        let v2_key = SegmentKey::for_forecaster(
            FamilyKind::World,
            MeasurandId::new(
                QuantityKind::Volume,
                MethodEditionId::new("m-1").unwrap(),
                BasisSet::from([BasisTag::OutsideBark]),
            )
            .unwrap(),
            LaneId::new("lane-a").unwrap(),
            RegionId::new("us-se").unwrap(),
            Days(90),
            &fi,
            CorrectionTag::Raw,
        );

        let mut legacy_trials = 0usize;
        let mut clean_trials = 0usize;
        for trial in 0..200u32 {
            let len = 1 + (next_u32(trial, &mut step) as usize % 15);
            let mut members = Vec::with_capacity(len);
            let mut has_legacy = false;
            for _ in 0..len {
                let rec_id = rand_digest(trial, &mut step);
                // ~12% chance per member of being legacy v1 -> healthy mix of clean & legacy requests.
                let is_legacy = next_u32(trial, &mut step).is_multiple_of(8);
                let segment = if is_legacy {
                    has_legacy = true;
                    let raw = LegacyAuthorSegment(rand_digest(trial, &mut step)).p8_bytes();
                    StoredSegment::from_p8(&raw).unwrap()
                } else {
                    let raw = canonical::encode(&StoredSegment::V2(v2_key.clone()).to_value())
                        .unwrap();
                    StoredSegment::from_p8(&raw).unwrap()
                };
                members.push(PoolingMember {
                    record: rec_id,
                    segment,
                });
            }
            match check_pooling_members(&members) {
                Ok(keys) => {
                    assert!(!has_legacy, "legacy member slipped past 229 guard");
                    assert_eq!(keys.len(), len);
                    clean_trials += 1;
                }
                Err(refusal) => {
                    assert!(has_legacy, "clean v2 request unexpectedly refused 229");
                    assert_eq!(refusal.code(), RefusalCode(229));
                    assert_eq!(refusal.exit().0, 3);
                    legacy_trials += 1;
                }
            }
        }
        assert!(legacy_trials > 0 && clean_trials > 0);
    }
}
