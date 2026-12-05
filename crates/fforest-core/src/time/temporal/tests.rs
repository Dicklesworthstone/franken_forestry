use super::*;
use crate::canonical::{from_bytes, to_bytes};
use crate::ids::Digest32;
use crate::refusal::REF_108;
use crate::time::{MICROS_PER_DAY, TimeEvidence, TimeSource};

fn at(value: i64) -> ForestTime {
    ForestTime::from_micros(value)
}

fn bounds(lo: i64, hi: i64) -> TimeBounds {
    TimeBounds::new(
        at(lo),
        at(hi),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap()
}

fn vintage(source: &str, tag: &str) -> VintageRef {
    VintageRef {
        source: SourceId::new(source).unwrap(),
        tag: tag.into(),
    }
}

fn record(cell: u16, seq: u64, valid: (i64, i64), available: (i64, i64)) -> TemporalStamp {
    TemporalStamp {
        valid: Interval::new(at(valid.0), at(valid.1)).unwrap(),
        collected: Some(at(-100)),
        available: bounds(available.0, available.1),
        recorded: RecordRef {
            cell: LedgerCell::new(cell).unwrap(),
            seq,
            at: bounds(100_000, 200_000),
        },
        vintage: Some(vintage("fia", "2024-v2")),
    }
}

fn anchor(rows: &[(u16, u64)]) -> Anchor {
    Anchor::new(
        rows.iter()
            .map(|&(cell, seq)| {
                (
                    LedgerCell::new(cell).unwrap(),
                    seq,
                    Digest32([cell as u8; 32]),
                )
            })
            .collect(),
    )
    .unwrap()
}

#[test]
fn as_of_uses_complete_availability_and_cell_high_water_not_other_times() {
    let records = [
        record(1, 1, (-20, -10), (9, 10)),
        record(1, 2, (-20, -10), (9, 11)),
        record(1, 3, (-20, -10), (0, 1)),
        record(3, 1, (100, 200), (0, 1)),
    ];
    let high_water = anchor(&[(1, 2), (3, 1)]);
    let selected = as_of_decision(&records, at(10), &high_water);
    assert_eq!(selected.records, [&records[0], &records[3]]);
    assert_eq!(selected.high_water, high_water);
}

#[test]
fn absent_cells_and_higher_sequences_are_excluded_in_every_mode() {
    let records = [
        record(1, 2, (0, 10), (0, 1)),
        record(2, 1, (0, 10), (0, 1)),
        record(3, 1, (0, 10), (0, 1)),
    ];
    let high_water = anchor(&[(1, 1), (3, 1)]);
    let wanted = vec![&records[2]];
    assert_eq!(
        as_of_decision(&records, at(10), &high_water).records,
        wanted
    );
    assert_eq!(
        for_period(
            &records,
            TimeInterval::new(at(0), at(10)).unwrap(),
            &high_water
        )
        .records,
        wanted
    );
    let v = vintage("fia", "2024-v2");
    assert_eq!(
        as_published(&records, &v.source, &v, &high_water).records,
        wanted
    );
    assert!(
        as_of_decision(&records, ForestTime::MAX, &Anchor::default())
            .records
            .is_empty()
    );
}

#[test]
fn for_period_closed_valid_overlaps_half_open_query_and_ignores_availability() {
    let ranges = [
        (11, 19),
        (5, 12),
        (18, 25),
        (0, 10),
        (20, 30),
        (0, 9),
        (10, 10),
        (20, 20),
    ];
    let records: Vec<_> = ranges
        .iter()
        .enumerate()
        .map(|(i, &valid)| record(1, i as u64, valid, (50_000, 60_000)))
        .collect();
    let result = for_period(
        &records,
        TimeInterval::new(at(10), at(20)).unwrap(),
        &anchor(&[(1, 99)]),
    );
    assert_eq!(
        result.records,
        vec![
            &records[0],
            &records[1],
            &records[2],
            &records[3],
            &records[6]
        ]
    );
    assert_eq!(*result.records[1].valid.lo(), at(5)); // not silently clipped
}

#[test]
fn as_published_returns_exact_source_and_vintage_in_input_order() {
    let vintages = [
        Some(vintage("fia", "2024-v2")),
        Some(vintage("fia", "2024-v1")),
        Some(vintage("ttpt", "2024-v2")),
        None,
        Some(vintage("fia", "2024-v2")),
    ];
    let records: Vec<_> = vintages
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            let mut record = record(1, i as u64 + 1, (0, 10), (0, 1));
            record.vintage = v;
            record
        })
        .collect();
    let v = vintage("fia", "2024-v2");
    assert_eq!(
        as_published(&records, &v.source, &v, &anchor(&[(1, 5)])).records,
        vec![&records[0], &records[4]]
    );
    assert_eq!(
        as_published(&records, &v.source, &v, &anchor(&[(1, 4)])).records,
        vec![&records[0]]
    );
    assert!(
        as_published(
            &records,
            &SourceId::new("ttpt").unwrap(),
            &v,
            &anchor(&[(1, 5)])
        )
        .records
        .is_empty()
    );
}

#[test]
fn lookahead_guard_explains_first_input_with_typed_numeric_context() {
    let records = [
        record(1, 4, (0, 1), (9, 10)),
        record(3, 8, (0, 1), (9, 11)),
        record(2, 9, (0, 1), (50, 60)),
    ];
    assert!(require_available_by(&records[..1], at(10)).is_ok());
    let refusal = require_available_by(&records, at(10)).unwrap_err();
    assert_eq!(refusal.code(), REF_108);
    assert_eq!(refusal.exit().0, 3);
    assert!(!refusal.retryable());
    assert_eq!(refusal.retry_after_s(), None);
    assert_eq!(refusal.fix_cmd(), None);
    assert!(refusal.what().contains("cell 3 seq 8"));
    assert!(refusal.what().contains("[9, 11]"));
    assert!(refusal.fix_hint().contains("t_dec = 10"));
    assert!(
        refusal
            .fix_hint()
            .contains("earliest admissible decision = 11")
    );
    assert_eq!(refusal.docs().as_str(), "robot-docs#FFOREST-REF-108");
    let wire = to_bytes(&refusal).unwrap();
    assert_eq!(from_bytes::<Refusal>(&wire).unwrap(), refusal);
    let text = String::from_utf8(wire).unwrap();
    for corrupt in [
        text.replace("cell 3 seq 8", "cell 3 seq 9"),
        text.replace(
            "earliest admissible decision = 11",
            "earliest admissible decision = 10",
        ),
        text.replace(
            "temporal/availability/3/8/9/11/10",
            "temporal/availability/3/8/9/10/10",
        ),
        text.replace(
            "temporal/availability/3/8/9/11/10",
            "temporal/availability/3/08/9/11/10",
        ),
    ] {
        assert!(from_bytes::<Refusal>(corrupt.as_bytes()).is_err());
    }
    assert!(
        Refusal::availability_lookahead(&records[0].recorded, &records[0].available, at(10))
            .is_err()
    );
}

#[test]
fn malformed_availability_is_not_a_usable_input() {
    let mut record = record(1, 1, (0, 10), (0, 1));
    record.available.lo = at(100);
    assert!(
        as_of_decision(&[record.clone()], at(10), &anchor(&[(1, 1)]))
            .records
            .is_empty()
    );
    assert_eq!(
        require_available_by(&[record], at(10)).unwrap_err().code(),
        REF_218
    );
}

#[test]
fn temporal_codec_roundtrips_full_width_sequences_and_refuses_changed_shapes() {
    let mut record = record(1, u64::MAX, (i64::MIN, i64::MAX), (i64::MIN, i64::MAX));
    record.collected = None;
    record.recorded.at = bounds(i64::MIN, i64::MAX);
    let bytes = to_bytes(&record).unwrap();
    assert_eq!(from_bytes::<TemporalStamp>(&bytes).unwrap(), record);
    for changed in [
        String::from_utf8(bytes.clone())
            .unwrap()
            .replace("\"cell\":1", "\"cell\":0"),
        String::from_utf8(bytes.clone())
            .unwrap()
            .replace("\"collected\":null,", ""),
        String::from_utf8(bytes.clone())
            .unwrap()
            .replace("\"tag\":\"2024-v2\"", "\"tag\":\" 2024-v2\""),
    ] {
        assert_eq!(
            from_bytes::<TemporalStamp>(changed.as_bytes())
                .unwrap_err()
                .code(),
            218
        );
    }
}

fn random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// Synthetic publication lags span the plan's TTPT/LDAF and broad FIA ranges;
/// production code never derives availability from any assumed lag.
#[test]
fn as_of_no_leak_and_monotone_for_ten_thousand_random_record_sets() {
    let mut seed = 0x5EED_0037;
    let day = MICROS_PER_DAY as i64;
    for _ in 0..10_000 {
        let n = 1 + random(&mut seed) as usize % 256;
        let mut records = Vec::with_capacity(n);
        for i in 0..n {
            let valid = (random(&mut seed) % 2_000) as i64 - 1_000;
            let (low, span) = [(27, 62), (58, 93), (204, 236)][i % 3];
            let lag = low + (random(&mut seed) % span) as i64;
            let available = (valid + lag) * day;
            let cell = 1 + (random(&mut seed) % 8) as u16;
            let seq = random(&mut seed) % 100;
            records.push(record(
                cell,
                seq,
                (valid * day, (valid + 1) * day),
                (available, available + day),
            ));
        }
        let mut rows = Vec::new();
        for cell in 1..=8 {
            if !random(&mut seed).is_multiple_of(3) {
                rows.push((cell, random(&mut seed) % 100));
            }
        }
        let high_water = anchor(&rows);
        let t = at(((random(&mut seed) % 2_500) as i64 - 1_000) * day);
        let selected = as_of_decision(&records, t, &high_water);
        let expected: Vec<_> = records
            .iter()
            .filter(|r| {
                r.available.hi <= t
                    && rows
                        .iter()
                        .any(|&(cell, seq)| r.recorded.cell.get() == cell && r.recorded.seq <= seq)
            })
            .collect();
        assert_eq!(selected.records, expected);
        let later = as_of_decision(&records, t.checked_add_days(500).unwrap(), &high_water);
        let higher = anchor(
            &rows
                .iter()
                .map(|&(cell, seq)| (cell, seq + 100))
                .collect::<Vec<_>>(),
        );
        let expanded = as_of_decision(&records, t, &higher);
        for record in &selected.records {
            assert!(record.available.hi <= t);
            assert!(later.records.contains(record));
            assert!(expanded.records.contains(record));
        }
    }
}

#[test]
fn as_published_partitions_vintaged_records_in_ten_thousand_cases() {
    let mut seed = 0x5EED_0037;
    let vintages = [
        vintage("fia", "v1"),
        vintage("fia", "v2"),
        vintage("ttpt", "v1"),
    ];
    for _ in 0..10_000 {
        let records: Vec<_> = (0..(1 + random(&mut seed) % 32))
            .map(|seq| {
                let mut row = record(1, seq, (0, 1), (2, 3));
                row.vintage = vintages.get((random(&mut seed) % 4) as usize).cloned();
                row
            })
            .collect();
        let head = random(&mut seed) % 32;
        let high_water = anchor(&[(1, head)]);
        let mut seen = std::collections::BTreeSet::new();
        for v in &vintages {
            for record in as_published(&records, &v.source, v, &high_water).records {
                assert!(seen.insert(record.recorded.seq));
            }
        }
        let expected: std::collections::BTreeSet<_> = records
            .iter()
            .filter(|r| r.vintage.is_some() && r.recorded.seq <= head)
            .map(|r| r.recorded.seq)
            .collect();
        assert_eq!(seen, expected);
    }
}
