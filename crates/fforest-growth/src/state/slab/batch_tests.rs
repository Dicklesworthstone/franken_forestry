use super::*;

fn fixture() -> (WorldTreeSlab, Vec<TreeListKey>) {
    let keys: Vec<_> = ["a", "b", "c"]
        .into_iter()
        .map(|stand| TreeListKey {
            realization: 0,
            particle: 0,
            stand: StandId::new(stand).unwrap(),
        })
        .collect();
    let slab = WorldTreeSlab::new(
        keys.iter()
            .enumerate()
            .map(|(i, key)| {
                (
                    key.clone(),
                    vec![TreeRecord {
                        rec_id: 9,
                        species: 131,
                        origin: PackedOrigin::new(TreeOrigin::Planted, 127).unwrap(),
                        dbh_in: 10.,
                        ht_ft: 20.,
                        tpa: 100. * (i + 1) as f32,
                        cr_pct: 51,
                        defect: 3,
                        damage: 5,
                    }],
                )
            })
            .collect(),
    )
    .unwrap();
    (slab, keys)
}

fn replacement(slab: &WorldTreeSlab, key: &TreeListKey, tpa: f32) -> RecordReplacement {
    let stand = slab.stand(key).unwrap();
    let mut records: Vec<_> = stand.records().collect();
    records[0].tpa = tpa;
    RecordReplacement {
        key: key.clone(),
        opening: stand.record_digest(),
        records,
    }
}

#[test]
fn a_late_invalid_replacement_cannot_commit_an_earlier_list() {
    for case in 0..4 {
        let (mut slab, keys) = fixture();
        let first = replacement(&slab, &keys[0], 80.);
        let mut second = replacement(&slab, &keys[1], 160.);
        let expected = match case {
            0 => {
                second.opening = slab.stand(&keys[0]).unwrap().record_digest();
                SlabError::OpeningChanged(keys[1].clone())
            }
            1 => {
                second.records[0].rec_id = 10;
                SlabError::RecordRosterMismatch(keys[1].clone())
            }
            2 => {
                second.records[0].tpa = f32::NAN;
                SlabError::InvalidRecord(keys[1].clone(), 9, "tpa")
            }
            _ => {
                second.records[0].ht_ft = -1.;
                SlabError::InvalidRecord(keys[1].clone(), 9, "ht_ft")
            }
        };
        let before = slab.digest();
        assert_eq!(
            slab.prepare_record_batch(vec![second, first]).map(|_| ()),
            Err(expected)
        );
        assert_eq!(slab.digest(), before);
    }
}

#[test]
fn duplicate_or_absent_replacement_lists_leave_the_world_intact() {
    let (mut slab, keys) = fixture();
    let before = slab.digest();
    let a = replacement(&slab, &keys[0], 80.);
    let duplicate = replacement(&slab, &keys[0], 70.);
    assert_eq!(
        slab.prepare_record_batch(vec![a, duplicate]).map(|_| ()),
        Err(SlabError::DuplicateList(keys[0].clone()))
    );
    let a = replacement(&slab, &keys[0], 80.);
    let mut missing = replacement(&slab, &keys[1], 160.);
    missing.key.stand = StandId::new("missing").unwrap();
    let missing_key = missing.key.clone();
    assert_eq!(
        slab.prepare_record_batch(vec![a, missing]).map(|_| ()),
        Err(SlabError::UnknownList(missing_key))
    );
    assert_eq!(slab.digest(), before);
}

#[test]
fn dropping_a_fully_validated_batch_leaves_every_record_unchanged() {
    let (mut slab, keys) = fixture();
    let before = slab.digest();
    let a = replacement(&slab, &keys[0], 80.);
    let b = replacement(&slab, &keys[1], 160.);
    let staged = slab.prepare_record_batch(vec![b, a]).unwrap();
    assert_eq!(staged.closing().len(), 2);
    // Cancellation occurs while this exclusive-borrow token is alive.
    drop(staged);
    assert_eq!(slab.digest(), before);
}

#[test]
fn commit_preserves_rosters_and_unaffected_lists_and_hashes_canonical_values() {
    let (mut slab, keys) = fixture();
    let roster = slab.keys().to_vec();
    let untouched: Vec<_> = slab.stand(&keys[2]).unwrap().records().collect();
    let first = replacement(&slab, &keys[0], -0.);
    let second = replacement(&slab, &keys[1], 160.);
    let mut expected_first = first.records.clone();
    expected_first[0].tpa = 0.;
    let expected_second = second.records.clone();
    let staged = slab.prepare_record_batch(vec![second, first]).unwrap();
    let closing = staged.closing().to_vec();
    assert_eq!(closing[0], TreeRecord::slice_digest(&expected_first));
    assert_eq!(closing[1], TreeRecord::slice_digest(&expected_second));
    staged.commit();
    assert_eq!(slab.keys(), &roster);
    assert_eq!(
        slab.stand(&keys[0]).unwrap().records().collect::<Vec<_>>(),
        expected_first
    );
    assert_eq!(
        slab.stand(&keys[0]).unwrap().trees_per_acre()[0].to_bits(),
        0.0_f32.to_bits()
    );
    assert_eq!(
        slab.stand(&keys[1]).unwrap().records().collect::<Vec<_>>(),
        expected_second
    );
    assert_eq!(
        slab.stand(&keys[2]).unwrap().records().collect::<Vec<_>>(),
        untouched
    );
}
