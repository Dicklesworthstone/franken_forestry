//! Comprehensive BD-150 state, slack, rebuild, v1 codec, TreatmentHistory (B3D-LEAD-21e),
//! StepWitness (B3D-WP-05a-84), StandBeliefRef, and 256-case Philox INV-GROW-17 property tests.

use fforest_core::data_contract::{
    DbhProtocol, EcoUnitCode, FvsSnEcoUnit, PackedDamage, SpeciesCode,
};
use fforest_core::ids::{
    CardRef, ClaimId, ClaimRef, Digest32, EvidenceCutId, RealizationIdx, RealizationSetId,
    SpecHash, StandId, StandSliceRef,
};
use fforest_core::lift::{det, philox::philox4x32_10};
use fforest_core::refusal::{REF_218, REF_701};
use fforest_core::time::ForestTime;
use fforest_core::units::{BasisSet, Known, MeasUnit, QtyValue, UnknownWhy};
use fforest_growth::cards::TreatmentKind;
use fforest_growth::inventory::StandBeliefRef;
use fforest_growth::state::{
    ListKey, MAX_REC_ID, PackedDefect, PackedOrigin, Period, ProductVec, RecordStage, SiteDraw,
    StagedRecord, StandMeta, StateError, StemProfileRef, StepWitness, StockClass,
    TreatmentHistory, TreeOrigin, VACANT_REC_ID, WorldTreeSlab, default_slack, rec_id_for,
    rec_id_for_index,
};
use std::mem::size_of;
use std::str::FromStr;

fn ts(s: &str) -> ForestTime {
    ForestTime::from_str(s).expect("valid ForestTime")
}

fn lkey(r: u32, j: u8, stand: &str) -> ListKey {
    ListKey {
        r: RealizationIdx(r),
        j,
        stand: StandId::new(stand).unwrap(),
    }
}

fn sample_site(si: Known<f32>, eco: Known<EcoUnitCode>, fvs: Known<FvsSnEcoUnit>) -> SiteDraw {
    SiteDraw {
        site_index: ClaimRef {
            id: ClaimId(Digest32::derive("test/claim", b"si-1")),
            assessment: None,
        },
        site_index_ft: si,
        slope_permille: 85,
        slope_cos_aspect_permille: 60,
        slope_sin_aspect_permille: -40,
        eco_unit: eco,
        fvs_sn_eco_unit: fvs,
    }
}

fn sample_meta(stand: &str, year: &str, history: TreatmentHistory) -> StandMeta {
    StandMeta {
        stand: StandId::new(stand).unwrap(),
        at: ts(year),
        site: sample_site(
            Known::Is(72.0),
            Known::Is(EcoUnitCode("232Fa".to_owned())),
            Known::Is(FvsSnEcoUnit("232".to_owned())),
        ),
        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
        history,
    }
}

type StageRow = (u32, u16, TreeOrigin, u16, f32, f32, f32, u8);

fn make_stage(rows: &[StageRow]) -> RecordStage {
    let mut s = RecordStage::with_capacity(rows.len());
    for &(id, sp, orig, yr, dbh, ht, tpa, cr) in rows {
        s.push(StagedRecord {
            rec_id: id,
            species: SpeciesCode(sp),
            origin: PackedOrigin::from_year(orig, yr).unwrap(),
            dbh_in: dbh,
            ht_ft: ht,
            tpa,
            cr_pct: cr,
            defect: PackedDefect(0),
            damage: PackedDamage::pack(0, 0, 0),
        });
    }
    s
}

#[test]
fn slab_record_is_27_bytes() {
    let bytes = size_of::<u32>() // rec_id
        + size_of::<SpeciesCode>() // species
        + size_of::<PackedOrigin>() // origin
        + size_of::<f32>() // dbh_in
        + size_of::<f32>() // ht_ft
        + size_of::<f32>() // tpa
        + size_of::<u8>() // cr_pct
        + size_of::<PackedDefect>() // defect
        + size_of::<PackedDamage>(); // damage
    assert_eq!(bytes, 27);
}

#[test]
fn list_offsets_len_is_lists_plus_one_and_monotone_from_zero() {
    let slab = WorldTreeSlab::from_lists(vec![
        (lkey(0, 0, "a10"), make_stage(&[])),
        (
            lkey(0, 0, "a9"),
            make_stage(&[
                (1, 131, TreeOrigin::Planted, 2010, 6.5, 42.0, 200.0, 55),
                (2, 131, TreeOrigin::Natural, 2008, 9.0, 56.0, 120.0, 48),
            ]),
        ),
    ])
    .unwrap();
    let offs = slab.list_offsets();
    assert_eq!(offs.len(), slab.list_count() + 1);
    assert_eq!(offs[0], 0);
    assert!(offs.windows(2).all(|w| w[0] <= w[1]));
}

#[test]
fn from_lists_rejects_noncanonical_order() {
    // Raw UTF-8 byte order requires "a10" < "a9".
    let err = WorldTreeSlab::from_lists(vec![
        (lkey(0, 0, "a9"), make_stage(&[])),
        (lkey(0, 0, "a10"), make_stage(&[])),
    ])
    .unwrap_err();
    assert!(matches!(err, StateError::NonCanonicalListOrder { .. }));

    // Duplicate list key rejected.
    let dup = WorldTreeSlab::from_lists(vec![
        (lkey(1, 0, "s1"), make_stage(&[])),
        (lkey(1, 0, "s1"), make_stage(&[])),
    ])
    .unwrap_err();
    assert!(matches!(dup, StateError::DuplicateListKey(_)));

    // Descending rec_id rejected.
    let desc = WorldTreeSlab::from_lists(vec![(
        lkey(0, 0, "s1"),
        make_stage(&[
            (10, 131, TreeOrigin::Planted, 2010, 7.0, 45.0, 100.0, 50),
            (5, 131, TreeOrigin::Planted, 2010, 7.0, 45.0, 100.0, 50),
        ]),
    )])
    .unwrap_err();
    assert!(matches!(desc, StateError::NonCanonicalRecordOrder { .. }));
}

#[test]
fn from_lists_rejects_nonfinite() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for col in 0..3 {
            let (d, h, t) = match col {
                0 => (bad, 40.0, 100.0),
                1 => (8.0, bad, 100.0),
                _ => (8.0, 40.0, bad),
            };
            let err = WorldTreeSlab::from_lists(vec![(
                lkey(0, 0, "s1"),
                make_stage(&[(1, 131, TreeOrigin::Planted, 2012, d, h, t, 50)]),
            )])
            .unwrap_err();
            assert!(matches!(err, StateError::NonFiniteValue { .. }));
        }
    }
}

#[test]
fn stand_view_is_zero_copy_and_fixed_length_within_step() {
    let mut slab = WorldTreeSlab::from_lists(vec![(
        lkey(0, 0, "s1"),
        make_stage(&[
            (1, 131, TreeOrigin::Planted, 2010, 6.0, 40.0, 150.0, 50),
            (2, 131, TreeOrigin::Planted, 2010, 8.0, 50.0, 100.0, 55),
        ]),
    )])
    .unwrap();
    let expected_ptr = slab.dbh_in_ptr(0).unwrap();
    let mut meta = sample_meta("s1", "2027-01-01T00:00:00.000000Z", TreatmentHistory::default());
    let mut staged = RecordStage::new();
    {
        let view = slab.stand_view_mut(0, &mut meta, &mut staged).unwrap();
        assert_eq!(view.dbh_in.as_ptr(), expected_ptr);
        assert_eq!(view.len(), 2);
        view.dbh_in[0] = 6.75;
        view.staged.push(StagedRecord {
            rec_id: rec_id_for(2027, 0).unwrap(),
            species: SpeciesCode(131),
            origin: PackedOrigin::from_year(TreeOrigin::Ingrowth, 2027).unwrap(),
            dbh_in: 1.5,
            ht_ft: 10.0,
            tpa: 40.0,
            cr_pct: 65,
            defect: PackedDefect(0),
            damage: PackedDamage::pack(0, 0, 0),
        });
    }
    assert_eq!(slab.live_count(0), Some(2));
    assert_eq!(staged.len(), 1);
    let view_ro = slab.stand(&slab.keys()[0].clone()).unwrap();
    assert_eq!(view_ro.diameters_in()[0], 6.75);
}

#[test]
fn vacant_slots_follow_live_records() {
    assert_eq!(default_slack(80), 10);
    assert_eq!(default_slack(3), 1);
    assert_eq!(default_slack(0), 1);

    let mut stage80 = RecordStage::with_capacity(80);
    for i in 0..80u32 {
        stage80.push(StagedRecord {
            rec_id: i + 1,
            species: SpeciesCode(131),
            origin: PackedOrigin::from_year(TreeOrigin::Planted, 2015).unwrap(),
            dbh_in: 5.0,
            ht_ft: 30.0,
            tpa: 10.0,
            cr_pct: 60,
            defect: PackedDefect(0),
            damage: PackedDamage::pack(0, 0, 0),
        });
    }
    let stage3 = make_stage(&[
        (1, 131, TreeOrigin::Planted, 2015, 5.0, 30.0, 100.0, 60),
        (2, 131, TreeOrigin::Planted, 2015, 6.0, 34.0, 100.0, 60),
        (3, 131, TreeOrigin::Planted, 2015, 7.0, 38.0, 100.0, 60),
    ]);
    let slab = WorldTreeSlab::from_lists(vec![
        (lkey(0, 0, "s80"), stage80),
        (lkey(0, 0, "s81"), stage3),
    ])
    .unwrap();

    assert_eq!(slab.live_count(0), Some(80));
    let raw0 = slab.raw_rec_ids(0).unwrap();
    assert_eq!(raw0.len(), 90);
    assert!(raw0[..80].iter().all(|&id| id != VACANT_REC_ID));
    assert!(raw0[80..].iter().all(|&id| id == VACANT_REC_ID));
    assert!(slab.raw_tpa(0).unwrap()[80..].iter().all(|&t| t == 0.0));

    assert_eq!(slab.live_count(1), Some(3));
    assert_eq!(slab.raw_rec_ids(1).unwrap().len(), 4);
    assert_eq!(slab.raw_rec_ids(1).unwrap()[3], VACANT_REC_ID);
}

#[test]
fn rec_id_rule_known_answers() {
    assert_eq!(rec_id_for(2027, 0).unwrap(), 127 * 65_536);
    assert_eq!(rec_id_for(2027, 0).unwrap(), 8_323_072);
    assert_eq!(rec_id_for(2027, 5).unwrap(), 8_323_077);
    assert_eq!(rec_id_for(1900 + 0x3FFF, u16::MAX).unwrap(), MAX_REC_ID);
    const { assert!(MAX_REC_ID < VACANT_REC_ID) };
    assert_eq!(
        rec_id_for_index(2027, 65_536).unwrap_err(),
        StateError::BatchTooLarge(65_537)
    );
}

#[test]
fn rebuild_after_planting_and_ingrowth_canonical_order() {
    let mut slab = WorldTreeSlab::from_lists_with_slack(
        vec![
            (
                lkey(0, 0, "s1"),
                make_stage(&[
                    (1, 131, TreeOrigin::Planted, 2000, 14.0, 75.0, 90.0, 40),
                    (2, 131, TreeOrigin::Planted, 2000, 16.0, 80.0, 60.0, 42),
                ]),
            ),
            (
                lkey(0, 0, "s2"),
                make_stage(&[(10, 111, TreeOrigin::Natural, 2005, 10.0, 60.0, 140.0, 50)]),
            ),
        ],
        1,
    )
    .unwrap();
    let s2_before = slab.slice_digest(1).unwrap();

    // Final-harvest s1 (remove records 1 & 2) and plant a mixed cohort assigned via batch order.
    let mut planted = make_stage(&[
        (0, 131, TreeOrigin::Planted, 2027, 0.8, 2.0, 400.0, 80),
        (0, 111, TreeOrigin::Planted, 2027, 0.6, 1.8, 100.0, 80),
    ]);
    planted.assign_batch_rec_ids(2027).unwrap();
    assert_eq!(planted.species, vec![SpeciesCode(111), SpeciesCode(131)]);
    assert_eq!(planted.rec_id, vec![8_323_072, 8_323_073]);

    let mut next = WorldTreeSlab::empty();
    slab.rebuild(&[(0, planted)], &[(0, 1), (0, 2)], &mut next)
        .unwrap();
    assert_eq!(next.live_count(0), Some(2));
    assert_eq!(
        next.stand(&next.keys()[0].clone()).unwrap().record_ids(),
        &[8_323_072, 8_323_073]
    );
    assert_eq!(next.slice_digest(1).unwrap(), s2_before);

    // Zero-TPA record stays live unless explicitly listed in `removed`.
    let mut meta = sample_meta("s1", "2027-01-01T00:00:00.000000Z", TreatmentHistory::default());
    let mut empty_stage = RecordStage::new();
    slab.stand_view_mut(0, &mut meta, &mut empty_stage)
        .unwrap()
        .tpa[0] = 0.0;
    let mut keep_zero = WorldTreeSlab::empty();
    slab.rebuild(&[], &[], &mut keep_zero).unwrap();
    assert_eq!(keep_zero.live_count(0), Some(2));

    // Ingrowth fitting inside slack vs exceeding slack.
    let ing_one = make_stage(&[(
        rec_id_for(2030, 0).unwrap(),
        131,
        TreeOrigin::Ingrowth,
        2030,
        1.2,
        9.0,
        50.0,
        70,
    )]);
    assert!(slab.try_merge_in_slack(0, &ing_one).unwrap());
    assert_eq!(slab.live_count(0), Some(3));

    let ing_more = make_stage(&[
        (
            rec_id_for(2035, 0).unwrap(),
            131,
            TreeOrigin::Ingrowth,
            2035,
            1.1,
            8.5,
            30.0,
            70,
        ),
        (
            rec_id_for(2035, 1).unwrap(),
            111,
            TreeOrigin::Ingrowth,
            2035,
            1.3,
            9.5,
            25.0,
            70,
        ),
    ]);
    assert!(!slab.try_merge_in_slack(0, &ing_more).unwrap());
    let mut overflow_buf = WorldTreeSlab::empty();
    slab.rebuild(&[(0, ing_more)], &[], &mut overflow_buf)
        .unwrap();
    assert_eq!(overflow_buf.live_count(0), Some(5));
}

#[test]
fn slab_codec_v1_roundtrip_and_refusals_218() {
    let slab = WorldTreeSlab::from_lists_with_slack(
        vec![
            (
                lkey(0, 0, "a10"),
                make_stage(&[(
                    rec_id_for(2020, 0).unwrap(),
                    131,
                    TreeOrigin::Planted,
                    2020,
                    -0.0,
                    12.5,
                    450.0,
                    75,
                )]),
            ),
            (
                lkey(0, 1, "a9"),
                make_stage(&[
                    (1, 111, TreeOrigin::Natural, 1998, 12.25, 71.0, 110.0, 45),
                    (2, 131, TreeOrigin::Ingrowth, 2022, 2.0, 14.0, 60.0, 65),
                ]),
            ),
        ],
        7,
    )
    .unwrap();
    let bytes = slab.encode_v1().unwrap();
    let decoded = WorldTreeSlab::decode_v1(&bytes).unwrap();
    // Decoded slab has NO slack.
    assert_eq!(decoded.raw_rec_ids(0).unwrap().len(), 1);
    assert_eq!(decoded.raw_rec_ids(1).unwrap().len(), 2);
    assert_eq!(decoded.encode_v1().unwrap(), bytes);
    assert_eq!(decoded.digest_v1().unwrap(), slab.digest_v1().unwrap());
    // Negative zero encoded as +0.0 bits.
    let ro = decoded.stand(&decoded.keys()[0].clone()).unwrap();
    assert_eq!(ro.diameters_in()[0].to_bits(), 0.0_f32.to_bits());

    // Slice digest equals derive_key("WorldTreeSlab") over one-list encoding.
    let single = slab.encode_single_list_v1(1).unwrap();
    assert_eq!(
        slab.slice_digest(1).unwrap(),
        StandSliceRef(Digest32::derive("WorldTreeSlab", &single))
    );

    // Version 2 refuses 218.
    let mut bad_ver = bytes.clone();
    bad_ver[0] = 2;
    let err = WorldTreeSlab::decode_v1(&bad_ver).unwrap_err();
    assert_eq!((err.code(), err.exit().0), (REF_218, 8));

    // Truncated buffer refuses 218.
    let err = WorldTreeSlab::decode_v1(&bytes[..bytes.len() - 1]).unwrap_err();
    assert_eq!((err.code(), err.exit().0), (REF_218, 8));

    // Trailing byte refuses 218.
    let mut trailing = bytes.clone();
    trailing.push(0x00);
    let err = WorldTreeSlab::decode_v1(&trailing).unwrap_err();
    assert_eq!((err.code(), err.exit().0), (REF_218, 8));

    // Encoding a mutated NaN or +inf refuses 218; -0.0 encodes as +0.0.
    for bad in [f32::NAN, f32::INFINITY] {
        let mut s = WorldTreeSlab::decode_v1(&bytes).unwrap();
        let mut meta =
            sample_meta("a10", "2027-01-01T00:00:00.000000Z", TreatmentHistory::default());
        let mut st = RecordStage::new();
        s.stand_view_mut(0, &mut meta, &mut st).unwrap().dbh_in[0] = bad;
        let err = s.encode_v1().unwrap_err();
        assert_eq!((err.code(), err.exit().0), (REF_218, 8));
    }
    let mut neg_zero = WorldTreeSlab::decode_v1(&bytes).unwrap();
    let mut meta = sample_meta("a10", "2027-01-01T00:00:00.000000Z", TreatmentHistory::default());
    let mut st = RecordStage::new();
    neg_zero.stand_view_mut(0, &mut meta, &mut st).unwrap().dbh_in[0] = -0.0;
    assert_eq!(neg_zero.encode_v1().unwrap(), bytes);
}

#[test]
fn digest_ignores_history_and_slack_256_cases() {
    for case in 0..256u32 {
        let mut stage = RecordStage::new();
        let w = philox4x32_10([case, 0, 0, 0], [0xBD15_0001, 0xCAFE_BABE]);
        let n = 1 + (w[0] as usize % 8);
        for k in 0..n {
            let r = philox4x32_10([case, k as u32 + 1, 0, 0], [0xBD15_0001, 0xCAFE_BABE]);
            let dbh = 1.0 + ((r[0] % 2000) as f32) / 100.0;
            let ht = 10.0 + ((r[1] % 9000) as f32) / 100.0;
            let tpa = 1.0 + ((r[2] % 5000) as f32) / 10.0;
            let cr = (r[3] % 101) as u8;
            stage.push(StagedRecord {
                rec_id: (k as u32 + 1) * 3,
                species: SpeciesCode(if r[0] & 1 == 0 { 131 } else { 111 }),
                origin: PackedOrigin::from_year(TreeOrigin::Planted, 2000 + (r[1] % 25) as u16)
                    .unwrap(),
                dbh_in: dbh,
                ht_ft: ht,
                tpa,
                cr_pct: cr,
                defect: PackedDefect((r[2] & 0xff) as u16),
                damage: PackedDamage(r[3]),
            });
        }
        let slack_a = (w[1] as usize) % 17;
        let slack_b = 1 + ((w[2] as usize) % 33);
        let direct = WorldTreeSlab::from_lists_with_slack(
            vec![(lkey(0, 0, "stand-a"), stage.clone())],
            slack_a,
        )
        .unwrap();
        // Build via staging + inserting an extra decoy record then removing it via rebuild.
        let mut decoy = make_stage(&[(999, 131, TreeOrigin::Ingrowth, 2025, 2.0, 12.0, 5.0, 50)]);
        decoy.rec_id[0] = 999;
        let base = WorldTreeSlab::from_lists_with_slack(
            vec![(lkey(0, 0, "stand-a"), decoy)],
            0,
        )
        .unwrap();
        let mut mid = WorldTreeSlab::empty();
        base.rebuild_with_slack(&[(0, stage.clone())], &[], &mut mid, slack_b)
            .unwrap();
        let mut rebuilt = WorldTreeSlab::empty();
        mid.rebuild_with_slack(&[], &[(0, 999)], &mut rebuilt, slack_b + 5)
            .unwrap();

        let d0 = direct.digest_v1().unwrap();
        let d1 = rebuilt.digest_v1().unwrap();
        assert_eq!(d0, d1, "case {case} diverged across slack/rebuild");

        // Flipping one f32 bit changes the digest.
        let mut flipped = stage.clone();
        flipped.dbh_in[0] = f32::from_bits(flipped.dbh_in[0].to_bits() ^ 1);
        let s_flip =
            WorldTreeSlab::from_lists_with_slack(vec![(lkey(0, 0, "stand-a"), flipped)], slack_a)
                .unwrap();
        assert_ne!(s_flip.digest_v1().unwrap(), d0);
    }
}

#[test]
fn packed_origin_roundtrip() {
    let p = PackedOrigin::from_year(TreeOrigin::Planted, 2027).unwrap();
    assert_eq!(p.raw(), 0x007F);
    assert_eq!(p.origin(), TreeOrigin::Planted);
    assert_eq!(p.calendar_year(), 2027);

    let ing = PackedOrigin::from_year(TreeOrigin::Ingrowth, 2027).unwrap();
    assert_eq!(ing.raw(), 0x807F);
    assert_eq!(ing.origin(), TreeOrigin::Ingrowth);
    assert_eq!(ing.calendar_year(), 2027);

    let err = PackedOrigin::from_raw(0xC07F).unwrap_err();
    assert_eq!((err.code(), err.exit().0), (REF_218, 8));
}

#[test]
fn step_witness_residuals_and_zero_flows_exact() {
    let zero = StepWitness {
        opening: ProductVec::ZERO,
        accretion: ProductVec::ZERO,
        mortality: ProductVec::ZERO,
        removals: ProductVec::ZERO,
        reclass_in: ProductVec::ZERO,
        reclass_out: ProductVec::ZERO,
        closing: ProductVec::ZERO,
    };
    assert!(zero.flows_all_zero());
    assert_eq!(zero.conservation_residual().unwrap(), [0.0; 6]);
    assert!(zero.conserves());

    let rel = StepWitness {
        opening: ProductVec([100.0; 6]),
        accretion: ProductVec([10.0; 6]),
        mortality: ProductVec::ZERO,
        removals: ProductVec::ZERO,
        reclass_in: ProductVec::ZERO,
        reclass_out: ProductVec::ZERO,
        closing: ProductVec([110.0001; 6]),
    };
    let expected = (110.0001_f64 - 110.0_f64).abs() / 110.0001_f64;
    for r in rel.conservation_residual().unwrap() {
        assert!((r - expected).abs() < 1e-18);
    }
    // 0.0001 / 110.0001 ≈ 9.09e-7 <= 1e-6 passes; 0.0002 / 110.0002 ≈ 1.82e-6 > 1e-6 fails.
    assert!(rel.conserves());
    let rel_over = StepWitness {
        closing: ProductVec([110.0002; 6]),
        ..rel
    };
    assert!(!rel_over.conserves());

    // B3D-WP-05a-84: zero flows demand exact equality with zero tolerance.
    let exact_idle = StepWitness {
        opening: ProductVec([1000.0; 6]),
        accretion: ProductVec::ZERO,
        mortality: ProductVec::ZERO,
        removals: ProductVec::ZERO,
        reclass_in: ProductVec::ZERO,
        reclass_out: ProductVec::ZERO,
        closing: ProductVec([1000.0; 6]),
    };
    assert!(exact_idle.flows_all_zero());
    assert_eq!(exact_idle.conservation_residual().unwrap(), [0.0; 6]);
    assert!(exact_idle.conserves());

    let drifted_idle = StepWitness {
        closing: ProductVec([1000.0 * (1.0 + 1e-9); 6]),
        ..exact_idle
    };
    assert!(drifted_idle.flows_all_zero());
    assert!(drifted_idle.max_residual_rel().unwrap() < 1e-6);
    assert!(!drifted_idle.conserves());

    let nonfinite = StepWitness {
        opening: ProductVec([f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0]),
        ..zero
    };
    assert_eq!(nonfinite.conservation_residual().unwrap_err().code(), REF_701);
}

#[test]
fn treatment_history_planting_roundtrip_and_refusals() {
    let tpa_unit = MeasUnit(201);
    let hist = TreatmentHistory::new(vec![
        (
            ts("2030-01-01T00:00:00.000000Z"),
            TreatmentKind::PlantingDensity,
            Some(QtyValue {
                v: 500.0,
                unit: tpa_unit,
                bases: BasisSet::new(),
            }),
            Some((SpeciesCode(131), StockClass::BareRootCmc)),
        ),
        (
            ts("2030-01-01T00:00:00.000000Z"),
            TreatmentKind::PlantingDensity,
            Some(QtyValue {
                v: 100.0,
                unit: tpa_unit,
                bases: BasisSet::new(),
            }),
            Some((SpeciesCode(111), StockClass::ContainerizedVarietal)),
        ),
        (
            ts("2035-06-01T00:00:00.000000Z"),
            TreatmentKind::Thin,
            None,
            None,
        ),
    ])
    .unwrap();
    let meta = sample_meta("sabine-01", "2036-01-01T00:00:00.000000Z", hist);
    let p8 = meta.to_p8_bytes().unwrap();
    let decoded = StandMeta::from_p8_bytes(&p8).unwrap();
    assert_eq!(decoded, meta);
    assert_eq!(decoded.digest(), Digest32::derive("StandMeta", &p8));

    // Stock tuple on Thin refuses 218 at construction AND at decode.
    let bad_err = TreatmentHistory::new(vec![(
        ts("2035-06-01T00:00:00.000000Z"),
        TreatmentKind::Thin,
        None,
        Some((SpeciesCode(131), StockClass::BareRootCmc)),
    )])
    .unwrap_err();
    assert_eq!((bad_err.code(), bad_err.exit().0), (REF_218, 8));

    let bad_p8 = String::from_utf8(p8)
        .unwrap()
        .replace(r#""Thin",null,null"#, r#""Thin",null,[131,"BareRootCmc"]"#);
    let dec_err = StandMeta::from_p8_bytes(bad_p8.as_bytes()).unwrap_err();
    assert_eq!((dec_err.code(), dec_err.exit().0), (REF_218, 8));

    // Dose QtyValue preserves unit code cleanly.
    let fert = TreatmentHistory::new(vec![(
        ts("2032-03-15T00:00:00.000000Z"),
        TreatmentKind::FertilizeNP,
        Some(QtyValue {
            v: 180.0,
            unit: MeasUnit(305),
            bases: BasisSet::new(),
        }),
        None,
    )])
    .unwrap();
    let meta_fert = sample_meta("sabine-01", "2036-01-01T00:00:00.000000Z", fert);
    assert_ne!(meta_fert.digest(), meta.digest());
    let dec_fert = StandMeta::from_p8_bytes(&meta_fert.to_p8_bytes().unwrap()).unwrap();
    assert_eq!(dec_fert.history.0[0].2.as_ref().unwrap().unit, MeasUnit(305));
}

#[test]
fn site_draw_unknown_eco_unit_and_site_index_change_digest() {
    let mut m1 = sample_meta("s1", "2027-01-01T00:00:00.000000Z", TreatmentHistory::default());
    let mut m2 = m1.clone();
    m2.site.eco_unit = Known::Unknown(UnknownWhy::NoCrosswalkRow);
    assert_ne!(m1.digest(), m2.digest());

    let mut m3 = m1.clone();
    m3.site.fvs_sn_eco_unit = Known::Unknown(UnknownWhy::NoCrosswalkRow);
    assert_ne!(m1.digest(), m3.digest());

    let mut m4 = m1.clone();
    m4.site.site_index_ft = Known::Unknown(UnknownWhy::NoEvidence);
    assert_ne!(m1.digest(), m4.digest());

    m1.site.site_index_ft = Known::Is(72.0);
    assert_eq!(m1.digest(), m1.clone().digest());
}

#[test]
fn regen_digest_bitwise_deterministic_64x4x50() {
    fn build_world() -> Digest32 {
        let mut lists = Vec::with_capacity(64 * 4);
        let stands = ["s01", "s02", "s03", "s04"];
        let key = [0x1450_0001u32, 0x05A0_2026u32];
        for r in 0..64u32 {
            for (si, st) in stands.iter().enumerate() {
                let mut stage = RecordStage::with_capacity(50);
                for k in 0..50u32 {
                    let w = philox4x32_10([r, si as u32, k, 0], key);
                    let u0 = (f64::from(w[0]) + 0.5) / 4_294_967_296.0;
                    let u1 = (f64::from(w[1]) + 0.5) / 4_294_967_296.0;
                    let dbh = 2.0 + 18.0 * u0;
                    // Wykoff height curve through lift::det only.
                    let ht = 4.5 + det::exp(4.6 - 7.5 / (dbh + 1.0) + 0.02 * det::ln(1.0 + u1));
                    let tpa = 4.0 + 12.0 * u1;
                    stage.push(StagedRecord {
                        rec_id: rec_id_for(2026, k as u16).unwrap(),
                        species: SpeciesCode(131),
                        origin: PackedOrigin::from_year(TreeOrigin::Planted, 2010).unwrap(),
                        dbh_in: dbh as f32,
                        ht_ft: ht as f32,
                        tpa: tpa as f32,
                        cr_pct: (35 + (w[2] % 45)) as u8,
                        defect: PackedDefect(0),
                        damage: PackedDamage::pack(0, 0, 0),
                    });
                }
                lists.push((lkey(r, 0, st), stage));
            }
        }
        WorldTreeSlab::from_lists(lists)
            .unwrap()
            .digest_v1()
            .unwrap()
    }
    let a = build_world();
    let b = build_world();
    assert_eq!(a, b);
    assert_ne!(a, Digest32([0u8; 32]));
}

#[test]
fn stand_belief_ref_uses_core_ids_and_period_stem_ref() {
    fn extract(r: &StandBeliefRef) -> (RealizationSetId, EvidenceCutId, SpecHash) {
        (r.set, r.cut, r.spec)
    }
    let b = StandBeliefRef {
        stand: StandId::new("s1").unwrap(),
        cut: EvidenceCutId(Digest32::derive("test/cut", b"1")),
        spec: SpecHash(Digest32::derive("test/spec", b"1")),
        set: RealizationSetId(Digest32::derive("test/set", b"1")),
    };
    let (set, cut, spec) = extract(&b);
    assert_eq!((set, cut, spec), (b.set, b.cut, b.spec));

    assert!(Period::new(ts("2026-01-01T00:00:00.000000Z"), 0).is_err());
    assert!(Period::new(ts("2026-01-01T00:00:00.000000Z"), 6).is_err());
    assert_eq!(
        Period::new(ts("2026-01-01T00:00:00.000000Z"), 5)
            .unwrap()
            .years,
        5
    );
    let _profile = StemProfileRef {
        stand: StandId::new("s1").unwrap(),
        rec: 1,
        r: RealizationIdx(0),
        j: 0,
        taper: CardRef(Digest32::derive("test/taper", b"1")),
        defect: CardRef(Digest32::derive("test/defect", b"1")),
    };
}
