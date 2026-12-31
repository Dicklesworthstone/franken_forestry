#![forbid(unsafe_code)]
//! Main-closure integration tests for `BD-145` (`GATE-LB-04`, §13.8, FS-01, `INV-LB-7`,
//! `INV-LB-10`, `B3D-WP-04-84`). Implements all 7 spec-named main-closure tests.

#[path = "gate_lb_04_support/mod.rs"]
mod gate_lb_04_support;

use std::collections::BTreeMap;

use fforest_core::ids::StandId;
use fforest_core::refusal::REF_136;
use fforest_core::units::Known;
use fforest_landbase::{Counted, LandbaseView, OpeningKind, UnitRef, UnknownCause, refuse_136};
use gate_lb_04_support::{
    OpeningCategory, build_20_opening_fixtures, build_topology_landbase, evaluate_opening_fixture,
    refuse_inferred_harvest_only,
};

#[test]
fn face_incidence_components_match_hand_counts() {
    let fixtures = build_20_opening_fixtures();
    assert_eq!(fixtures.len(), 20, "B3D-WP-04-84 mandates exactly 20 opening fixtures");

    // Verify exact B3D-WP-04-84 category allocation.
    let mut by_cat: BTreeMap<OpeningCategory, usize> = BTreeMap::new();
    for f in &fixtures {
        *by_cat.entry(f.category).or_default() += 1;
    }
    assert_eq!(by_cat[&OpeningCategory::RetentionStrip], 2);
    assert_eq!(by_cat[&OpeningCategory::NarrowConnector], 2);
    assert_eq!(by_cat[&OpeningCategory::CornerContact], 2);
    assert_eq!(by_cat[&OpeningCategory::DisjointSameTuple], 2);
    assert_eq!(by_cat[&OpeningCategory::GapBand], 2);
    assert_eq!(by_cat[&OpeningCategory::ExternalOpening], 2);
    assert_eq!(by_cat[&OpeningCategory::FutureEventSplit], 2);
    assert_eq!(by_cat[&OpeningCategory::InferredKind], 2);
    assert_eq!(by_cat[&OpeningCategory::VerifiedKind], 2);
    assert_eq!(by_cat[&OpeningCategory::InteriorHole], 1);
    assert_eq!(by_cat[&OpeningCategory::PreHorizon], 1);

    // Every single one of the 20 fixtures must match hand component count, union area, and kind!
    let mut passed = 0usize;
    for f in &fixtures {
        let ev = evaluate_opening_fixture(f);
        assert!(
            ev.matched,
            "fixture {} failed: obs=({}, {}, {:?}, excl={}) exp=({}, {}, {:?}, excl={})",
            ev.id,
            ev.observed_components,
            ev.observed_union_area_cm2,
            ev.observed_counted,
            ev.observed_post_horizon_excluded,
            f.expected_components,
            f.expected_union_area_cm2,
            f.expected_counted,
            f.expected_post_horizon_excluded
        );
        passed += 1;
    }
    assert_eq!(passed, 20);
}

#[test]
fn disjoint_same_tuple_faces_not_merged() {
    let lb = build_topology_landbase();
    let c0_atoms: Vec<_> = lb.tables().atoms[0]
        .atoms
        .iter()
        .filter(|a| a.cell.row == 0 && a.cell.col == 0)
        .collect();
    assert_eq!(
        c0_atoms.len(),
        2,
        "two disjoint same-tuple faces in cell (0,0) must never merge"
    );
    assert_eq!(c0_atoms[0].slots, c0_atoms[1].slots);
    assert_ne!(c0_atoms[0].idx, c0_atoms[1].idx);
    assert_eq!(u64::from(c0_atoms[0].area_cm2) + u64::from(c0_atoms[1].area_cm2), 9_000_000);
}

#[test]
fn whole_stand_adjacency_foil_fails() {
    let fixtures = build_20_opening_fixtures();
    let mut checked = 0usize;
    for f in &fixtures {
        if matches!(
            f.category,
            OpeningCategory::RetentionStrip | OpeningCategory::NarrowConnector
        ) {
            let ev = evaluate_opening_fixture(f);
            assert!(ev.matched, "FaceIncidence must match {}", ev.id);
            assert!(
                ev.foil_disagrees,
                "whole-stand Adjacency foil MUST disagree on {} (foil=({}, {}), exp=({}, {}))",
                ev.id,
                ev.foil_components,
                ev.foil_union_area_cm2,
                f.expected_components,
                f.expected_union_area_cm2
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 4, "both retention-strip and both narrow-connector fixtures checked");
}

#[test]
fn known_empty_adjacency_passes() {
    let lb = build_topology_landbase();
    let res = lb.adjacency(UnitRef::Stand(StandId::new("S_KNOWN_EMPTY").unwrap()));
    assert_eq!(res, Known::Is(Vec::new()));
}

#[test]
fn unknown_adjacency_refuses_136() {
    let lb = build_topology_landbase();
    let u = UnitRef::Stand(StandId::new("S_UNKNOWN").unwrap());
    assert!(matches!(lb.adjacency(u.clone()), Known::Unknown(_)));
    let r = refuse_136(&lb, &u, UnknownCause::Topology);
    assert_eq!(r.code(), REF_136);
    assert_eq!(r.exit().0, 3);
}

#[test]
fn inferred_opening_harvest_only_edition_blocks() {
    let fixtures = build_20_opening_fixtures();
    let f = fixtures
        .iter()
        .find(|x| x.id == "inferred_kind_harvest_only")
        .expect("inferred_kind_harvest_only fixture");
    let ev = evaluate_opening_fixture(f);
    assert_eq!(ev.observed_counted, Counted::Indeterminate);
    let lb = build_topology_landbase();
    let r = refuse_inferred_harvest_only(&lb, "S_KNOWN_EMPTY");
    assert_eq!(r.code(), REF_136);
    assert_eq!(r.exit().0, 3);
}

#[test]
fn external_opening_has_area_date_kind_only() {
    let lb = build_topology_landbase();
    assert_eq!(lb.tables().external_openings.len(), 1);
    let ext = &lb.tables().external_openings[0];
    // ExternalOpening carries strictly id, footprint, area, opened_at, kind — zero neighbour identity.
    assert_eq!(ext.id.as_str(), "EXT_NEIGHBOUR_1");
    assert_eq!(ext.area.mantissa, 2_500_000);
    assert!(matches!(ext.opened_at, Known::Is(_)));
    assert_eq!(ext.kind, OpeningKind::LcmsFastLossInferred);
}
