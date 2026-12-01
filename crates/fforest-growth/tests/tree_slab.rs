use fforest_core::ids::StandId;
use fforest_growth::state::{
    PackedOrigin, SlabError, TreeListKey, TreeOrigin, TreeRecord, WorldTreeSlab,
};

fn key(r: u32, particle: u8, stand: &str) -> TreeListKey {
    TreeListKey {
        realization: r,
        particle,
        stand: StandId::new(stand).unwrap(),
    }
}

fn tree(rec_id: u32, dbh_in: f32, tpa: f32) -> TreeRecord {
    TreeRecord {
        rec_id,
        species: 131,
        origin: PackedOrigin::new(TreeOrigin::Natural, 2004).unwrap(),
        dbh_in,
        ht_ft: 65.0,
        tpa,
        cr_pct: 54,
        defect: 0,
        damage: 0,
    }
}

#[test]
fn density_uses_diameter_and_expansion_and_excludes_ties() {
    let a = key(0, 1, "a");
    let b = key(0, 1, "b");
    let slab = WorldTreeSlab::new(vec![
        (b.clone(), vec![]),
        (
            a.clone(),
            vec![tree(3, 24., 2.), tree(2, 12., 10.), tree(1, 24., 3.)],
        ),
    ])
    .unwrap();
    let view = slab.stand(&a).unwrap();
    assert_eq!(view.record_ids(), &[1, 2, 3]);
    let density = view.density();
    let pi = std::f64::consts::PI;
    assert_eq!(density.trees_per_acre, 15.0);
    // One 24-inch stem occupies π ft²; one 12-inch stem occupies π/4 ft².
    assert!((density.basal_area_ft2_ac - 7.5 * pi).abs() < 1e-12);
    assert_eq!(density.larger_basal_area_ft2_ac[0], 0.);
    assert!((density.larger_basal_area_ft2_ac[1] - 5. * pi).abs() < 1e-12);
    assert_eq!(density.larger_basal_area_ft2_ac[2], 0.);
    assert_eq!(slab.stand(&b).unwrap().density().trees_per_acre, 0.);
    assert!(slab.stand(&key(0, 2, "b")).is_none());
}

#[test]
fn staged_planting_and_ingrowth_match_direct_build() {
    let a = key(0, 1, "a");
    let b = key(0, 0, "b");
    let c = key(1, 0, "a");
    let natural = tree(2, 12., 3.);
    let mut planted = tree(7, 0., 250.);
    planted.origin = PackedOrigin::new(TreeOrigin::Planted, 2006).unwrap();
    let mut ingrowth = tree(1, 1., 25.);
    ingrowth.origin = PackedOrigin::new(TreeOrigin::Ingrowth, 2011).unwrap();

    let mut staged = WorldTreeSlab::new(vec![
        (a.clone(), vec![natural]),
        (c.clone(), vec![]),
        (b.clone(), vec![]),
    ])
    .unwrap();
    staged
        .add_records(vec![
            (b.clone(), vec![planted]),
            (a.clone(), vec![ingrowth]),
        ])
        .unwrap();
    staged
        .add_records(vec![(a.clone(), vec![planted])])
        .unwrap();
    let direct = WorldTreeSlab::new(vec![
        (c.clone(), vec![]),
        (b.clone(), vec![planted]),
        (a.clone(), vec![planted, natural, ingrowth]),
    ])
    .unwrap();
    assert_eq!(staged.keys(), &[b, a.clone(), c]);
    assert_eq!(
        staged.stand(&a).unwrap().records().collect::<Vec<_>>(),
        vec![ingrowth, natural, planted]
    );
    assert_eq!(staged.digest(), direct.digest());
}

#[test]
fn rejected_multi_stand_batch_preserves_old_state() {
    let a = key(0, 0, "a");
    let b = key(0, 0, "b");
    let row = tree(1, 10., 3.);
    let mut slab = WorldTreeSlab::new(vec![(a.clone(), vec![]), (b.clone(), vec![row])]).unwrap();
    let before = slab.digest();
    assert_eq!(
        slab.add_records(vec![(a.clone(), vec![row]), (b.clone(), vec![row])]),
        Err(SlabError::DuplicateRecord(b, 1)),
    );
    assert_eq!(slab.digest(), before);
    assert!(slab.stand(&a).unwrap().record_ids().is_empty());
    let missing = key(2, 0, "a");
    assert_eq!(
        slab.add_records(vec![(missing.clone(), vec![])]),
        Err(SlabError::UnknownList(missing))
    );
    let invalid = TreeRecord {
        ht_ft: f32::NAN,
        ..row
    };
    assert_eq!(
        slab.add_records(vec![(a.clone(), vec![invalid])]),
        Err(SlabError::InvalidRecord(a, 1, "ht_ft"))
    );
    assert_eq!(slab.digest(), before);
}

#[test]
fn logical_identity_binds_empty_stands_and_tree_fields() {
    let k = key(0, 0, "a");
    let empty = WorldTreeSlab::new(vec![]).unwrap();
    let listed = WorldTreeSlab::new(vec![(k.clone(), vec![])]).unwrap();
    assert_ne!(empty.digest(), listed.digest());
    let hash = |row| {
        WorldTreeSlab::new(vec![(k.clone(), vec![row])])
            .unwrap()
            .digest()
    };
    let row = tree(1, 0., 30.);
    assert_eq!(hash(row), hash(TreeRecord { dbh_in: -0., ..row }));
    assert_ne!(hash(row), hash(TreeRecord { damage: 1, ..row }));
    assert_ne!(hash(row), hash(TreeRecord { tpa: 31., ..row }));
    assert!(matches!(
        WorldTreeSlab::new(vec![(k.clone(), vec![]), (k, vec![])]),
        Err(SlabError::DuplicateList(_))
    ));
    assert_eq!(
        PackedOrigin::new(TreeOrigin::Natural, 16_384),
        Err(SlabError::CohortOutOfRange(16_384))
    );
}
