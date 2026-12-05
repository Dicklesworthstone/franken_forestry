use super::*;

fn fixture(name: &str) -> Vec<u8> {
    let hex = include_str!("../../tests/golden/ledger-v1.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| line.split_once(' ').filter(|(key, _)| *key == name))
        .unwrap_or_else(|| panic!("missing fixture {name}"))
        .1;
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn sample() -> LedgerRecord {
    LedgerRecord {
        cell: CELL_FCST,
        epoch: 1,
        seq: 1,
        prev: Digest32([0; 32]),
        body: Digest32([0x11; 32]),
        cites: Vec::new(),
        kind: RecordKind::ClaimCommit,
        author: None,
        recorded: TimeBounds::new(
            ForestTime::from_micros(1000),
            ForestTime::from_micros(1001),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    }
}

#[test]
fn all_record_kinds_match_independently_packed_golden_bytes() {
    let cases = [
        ("claim", RecordKind::ClaimCommit),
        ("supersede", RecordKind::Supersede),
        ("registration", RecordKind::Registration),
        ("resolution", RecordKind::Resolution),
        ("human_act", RecordKind::HumanAct),
        ("witness", RecordKind::Witness),
        ("amend", RecordKind::Amend),
        ("investigation", RecordKind::Investigation),
        ("settlement", RecordKind::Settlement),
        ("snapshot_import", RecordKind::SnapshotImport),
        ("custom", RecordKind::Custom(u16::MAX)),
    ];
    for (name, kind) in cases {
        let record = LedgerRecord { kind, ..sample() };
        let expected = fixture(name);
        assert_eq!(encode_record(&record).unwrap(), expected, "{name}");
        assert_eq!(decode_record(&expected).unwrap(), record, "{name}");
        assert_eq!(expected.len(), if name == "custom" { 110 } else { 108 });
    }
}

#[test]
fn every_principal_variant_has_fixed_wire_bytes() {
    let cases = [
        (
            "author_model",
            Principal::Model {
                id: ModelId::new("growth.v1").unwrap(),
                version: SemVer {
                    major: 1,
                    minor: 2,
                    patch: 3,
                },
            },
        ),
        (
            "author_agent",
            Principal::Agent {
                program: "planner".into(),
                model: "model".into(),
                version: "v1".into(),
                session: SessionId::new("session.1").unwrap(),
            },
        ),
        (
            "author_human",
            Principal::Human {
                person: PersonId::new("person.1").unwrap(),
                role: RoleId::new("role.1").unwrap(),
            },
        ),
        (
            "author_reference",
            Principal::Reference {
                institution: InstitutionId::new("institution.1").unwrap(),
                series: SeriesId::new("series.1").unwrap(),
            },
        ),
        (
            "author_baseline",
            Principal::Baseline {
                id: BaselineId::new("baseline.1").unwrap(),
            },
        ),
    ];
    for (name, author) in cases {
        let record = LedgerRecord {
            author: Some(author),
            ..sample()
        };
        let expected = fixture(name);
        assert_eq!(encode_record(&record).unwrap(), expected, "{name}");
        assert_eq!(decode_record(&expected).unwrap(), record, "{name}");
    }
}

#[test]
fn time_evidence_options_and_signed_endpoints_roundtrip() {
    for source in [
        TimeSource::HostClock,
        TimeSource::Witness,
        TimeSource::Publisher,
        TimeSource::Mirror,
    ] {
        for receipt in [None, Some(Digest32([0x77; 32]))] {
            let mut record = sample();
            record.recorded = TimeBounds::new(
                ForestTime::from_micros(i64::MIN),
                ForestTime::from_micros(i64::MAX),
                TimeEvidence { source, receipt },
            )
            .unwrap();
            record.cites = vec![Digest32([1; 32]), Digest32([2; 32])];
            let bytes = encode_record(&record).unwrap();
            assert_eq!(decode_record(&bytes).unwrap(), record);
        }
    }
}

#[test]
fn writer_checks_invariants_even_for_manually_assembled_dtos() {
    let mut bad = sample();
    bad.epoch = 0;
    assert!(encode_record(&bad).is_err());
    bad = sample();
    bad.seq = 0;
    assert!(encode_record(&bad).is_err());
    bad = sample();
    bad.cites = vec![Digest32([2; 32]), Digest32([1; 32])];
    assert!(encode_record(&bad).is_err());
    bad.cites = vec![Digest32([1; 32]); 2];
    assert!(encode_record(&bad).is_err());
    bad = sample();
    bad.recorded.lo = ForestTime::from_micros(1002);
    assert!(encode_record(&bad).is_err());
    bad = sample();
    bad.author = Some(Principal::Model {
        id: ModelId(" leading-space".into()),
        version: SemVer {
            major: 0,
            minor: 0,
            patch: 0,
        },
    });
    assert!(encode_record(&bad).is_err());
    assert!(RecordKind::ClaimCommit.requires_author());
    assert!(RecordKind::Registration.requires_author());
    assert!(RecordKind::HumanAct.requires_author());
    assert!(!RecordKind::Custom(0).requires_author());
}

#[test]
fn reader_refuses_truncation_trailing_data_and_unbounded_declared_lengths() {
    for name in [
        "claim",
        "custom",
        "author_model",
        "author_agent",
        "author_human",
        "author_reference",
        "author_baseline",
    ] {
        let bytes = fixture(name);
        for len in 0..bytes.len() {
            let error = decode_record(&bytes[..len]).expect_err(name);
            assert_eq!(error.code(), RefusalCode(218));
            assert_eq!(error.exit_code(), 8);
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(decode_record(&trailing).is_err());
    }
    let mut bytes = fixture("claim");
    bytes[84..88].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode_record(&bytes).is_err());
    let mut bytes = fixture("author_model");
    bytes[91..95].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode_record(&bytes).is_err());
}

#[test]
fn reader_refuses_unknown_versions_tags_invalid_utf8_and_cites() {
    for (at, replacement) in [(0, 2), (2, 0), (88, 11), (89, 2), (106, 4), (107, 2)] {
        let mut bytes = fixture("claim");
        bytes[at] = replacement;
        assert!(decode_record(&bytes).is_err(), "offset {at}");
    }
    let mut bytes = fixture("author_model");
    bytes[90] = 5;
    assert!(decode_record(&bytes).is_err());
    let mut bytes = fixture("author_model");
    bytes[95] = 0xff;
    assert!(decode_record(&bytes).is_err());
    let mut record = sample();
    record.cites = vec![Digest32([1; 32]), Digest32([2; 32])];
    let mut bytes = encode_record(&record).unwrap();
    bytes[120..152].fill(1);
    assert!(decode_record(&bytes).is_err());
    let mut bytes = fixture("claim");
    bytes[90..98].copy_from_slice(&1002_i64.to_le_bytes());
    assert!(decode_record(&bytes).is_err());
}

#[test]
fn crc32c_and_frames_match_independent_goldens() {
    assert_eq!(crc32c(b""), 0);
    assert_eq!(crc32c(b"123456789"), 0xe3069283);
    let bytes = fixture("frame");
    let frame = Frame::new(&sample()).unwrap();
    assert_eq!(frame.encode(), bytes);
    assert_eq!(frame.record_bytes(), fixture("claim"));
    assert_eq!(Frame::decode(&bytes).unwrap(), frame);
    for at in 0..bytes.len() {
        let mut corrupt = bytes.clone();
        corrupt[at] ^= 1;
        assert!(decode_frame_prefix(&corrupt).is_err(), "offset {at}");
    }
    for len in 0..bytes.len() {
        assert!(decode_frame_prefix(&bytes[..len]).is_err());
    }
    let mut huge = bytes.clone();
    huge[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode_frame_prefix(&huge).is_err());
}

#[test]
fn frame_reader_returns_exact_boundary_without_eating_following_frames() {
    let first = sample();
    let mut second = sample();
    second.seq = 2;
    second.prev = first.digest().unwrap();
    let first_bytes = encode_frame(&first).unwrap();
    let second_bytes = encode_frame(&second).unwrap();
    let bytes = [first_bytes.as_slice(), second_bytes.as_slice()].concat();
    let (decoded, used) = decode_frame_prefix(&bytes).unwrap();
    assert_eq!(decoded, first);
    assert_eq!(used, first_bytes.len());
    assert_eq!(
        decode_frame_prefix(&bytes[used..]).unwrap(),
        (second, second_bytes.len())
    );
    assert!(Frame::decode(&bytes).is_err());
}

#[test]
fn immutable_record_and_batch_ids_bind_canonical_content_and_order() {
    let first = sample();
    assert_eq!(
        first.digest().unwrap(),
        Digest32::derive("FMT-LEDGER-1/record", &fixture("claim"))
    );
    let second = LedgerRecord {
        seq: 2,
        prev: first.digest().unwrap(),
        body: Digest32([0x22; 32]),
        ..sample()
    };
    let third = LedgerRecord {
        seq: 3,
        prev: second.digest().unwrap(),
        body: Digest32([0x33; 32]),
        ..sample()
    };
    let records = [first, second, third];
    let mut digests = Vec::new();
    for record in &records {
        digests.extend_from_slice(&record.digest().unwrap().0);
    }
    assert_eq!(
        batch_id(&records).unwrap(),
        Digest32::derive("FMT-LEDGER-1/batch", &digests)
    );
    let mut reversed = records.clone();
    reversed.reverse();
    assert_ne!(batch_id(&records).unwrap(), batch_id(&reversed).unwrap());
    let mut changed = records.clone();
    changed[1].recorded.evidence.receipt = Some(Digest32([9; 32]));
    assert_ne!(batch_id(&records).unwrap(), batch_id(&changed).unwrap());
}

#[test]
fn committed_head_has_fixed_size_checked_crc_and_genesis_semantics() {
    let head = CommittedHead::genesis(CELL_FCST);
    let bytes = fixture("genesis_head");
    assert_eq!(bytes.len(), HEAD_BYTES);
    assert_eq!(encode_head(&head), bytes);
    assert_eq!(decode_head(&bytes).unwrap(), head);
    assert_eq!(
        head.expected(),
        ExpectedHead {
            epoch: 1,
            seq: 0,
            digest: Digest32([0; 32])
        }
    );
    for at in 0..bytes.len() {
        let mut corrupt = bytes.clone();
        corrupt[at] ^= 1;
        assert!(decode_head(&corrupt).is_err());
    }
    for len in 0..bytes.len() {
        assert!(decode_head(&bytes[..len]).is_err());
    }
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(decode_head(&extra).is_err());
    let mut unknown = bytes;
    unknown[..2].copy_from_slice(&2_u16.to_le_bytes());
    let crc = crc32c(&unknown[..52]);
    unknown[52..].copy_from_slice(&crc.to_le_bytes());
    assert!(decode_head(&unknown).is_err());
    assert!(CommittedHead::new(CELL_FCST, 0, 1, Digest32([1; 32])).is_err());
    assert!(CommittedHead::new(CELL_FCST, 1, 0, Digest32([1; 32])).is_err());
    let takeover = CommittedHead::new(CELL_FCST, 2, 0, Digest32([0; 32])).unwrap();
    assert_eq!(decode_head(&encode_head(&takeover)).unwrap(), takeover);
}

fn worlds() -> [(&'static str, WorldKind); 4] {
    [
        (
            "world_sim",
            WorldKind::Sim {
                world: WorldId(Digest32([1; 32])),
                truth: TruthCommitment::new(
                    FamilyDigest(Digest32([2; 32])),
                    Digest32([3; 32]),
                    vec![ClassCommitment::new("private.truth", Digest32([4; 32]))],
                    HostId::new("host.1").unwrap(),
                )
                .unwrap(),
            },
        ),
        (
            "world_replay",
            WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(
                    ForestTime::from_micros(-1234),
                    Anchor::new(vec![
                        (CELL_EVID, 2, Digest32([5; 32])),
                        (CELL_FCST, 7, Digest32([6; 32])),
                    ])
                    .unwrap(),
                    Some(Digest32([7; 32])),
                )),
            },
        ),
        (
            "world_shadow",
            WorldKind::Shadow {
                tenant: TenantId::new("tenant-1").unwrap(),
            },
        ),
        (
            "world_real",
            WorldKind::Real {
                tenant: TenantId::new("tenant-1").unwrap(),
            },
        ),
    ]
}

#[test]
fn all_world_kinds_have_fixed_segment_header_bytes() {
    for (name, world) in worlds() {
        let bytes = fixture(name);
        assert_eq!(encode_segment_header(&world).unwrap(), bytes, "{name}");
        assert_eq!(
            decode_segment_header_prefix(&bytes).unwrap(),
            (
                SegmentHeader {
                    world: world.clone()
                },
                bytes.len()
            )
        );
        let mut segment = bytes.clone();
        segment.extend_from_slice(&fixture("frame"));
        assert_eq!(
            decode_segment_header_prefix(&segment).unwrap(),
            (SegmentHeader { world }, bytes.len())
        );
        for len in 0..bytes.len() {
            assert!(
                decode_segment_header_prefix(&bytes[..len]).is_err(),
                "{name}/{len}"
            );
        }
    }
}

#[test]
fn segment_header_rejects_unknown_versions_tags_bad_ids_and_forged_lengths() {
    let mut bytes = fixture("world_shadow");
    bytes[0] = 2;
    assert!(decode_segment_header_prefix(&bytes).is_err());
    let mut bytes = fixture("world_shadow");
    bytes[2] = 4;
    assert!(decode_segment_header_prefix(&bytes).is_err());
    let mut bytes = fixture("world_shadow");
    bytes[3..7].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode_segment_header_prefix(&bytes).is_err());
    let mut bytes = fixture("world_sim");
    bytes[99..103].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode_segment_header_prefix(&bytes).is_err());
    let mut bytes = fixture("world_replay");
    bytes[11..15].copy_from_slice(&9_u32.to_le_bytes());
    assert!(decode_segment_header_prefix(&bytes).is_err());
    assert!(
        encode_segment_header(&WorldKind::Real {
            tenant: TenantId("BAD KEY".into())
        })
        .is_err()
    );
}

#[test]
fn adding_a_reader_version_does_not_reinterpret_existing_bytes() {
    // A test-only future version changes the envelope version, preserving the
    // v1 payload here. No live v2 encoder or admission is introduced.
    let readers: &[(u16, RecordReader)] = &[(1, read_record_v1), (2, read_record_v1)];
    for name in ["claim", "custom", "author_agent"] {
        let v1 = fixture(name);
        let expected = decode_record(&v1).unwrap();
        assert_eq!(decode_record_with(&v1, readers).unwrap(), expected);
        let mut v2 = v1.clone();
        v2[..2].copy_from_slice(&2_u16.to_le_bytes());
        assert_eq!(decode_record_with(&v2, readers).unwrap(), expected);
        assert!(decode_record(&v2).is_err());
        assert_eq!(encode_record(&expected).unwrap(), v1);
    }
}

#[test]
fn bounded_arbitrary_input_and_mutation_corpus_never_panics_or_reencodes_differently() {
    let mut state = 0x6789_abcdef012345_u64;
    for case in 0..10_000_usize {
        let mut bytes = vec![0; case % 193];
        for byte in &mut bytes {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *byte = state as u8;
        }
        let _ = decode_record(&bytes);
        let _ = decode_frame_prefix(&bytes);
        let _ = decode_head(&bytes);
        let _ = decode_segment_header_prefix(&bytes);
    }
    for name in ["claim", "custom", "author_model", "author_agent"] {
        let original = fixture(name);
        for at in 0..original.len() {
            for bit in 0..8 {
                let mut bytes = original.clone();
                bytes[at] ^= 1 << bit;
                if let Ok(record) = decode_record(&bytes) {
                    assert_eq!(encode_record(&record).unwrap(), bytes);
                }
            }
        }
    }
}
