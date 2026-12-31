//! Shared `BD-145` (`GATE-LB-04`, §13.8, FS-01, `INV-LB-7`, `INV-LB-10`, `B3D-WP-04-84`)
//! 20 hand-authored FS-01 opening topology fixtures, `FaceIncidence` connectivity evaluator,
//! whole-stand `Adjacency` foil, and known-empty vs unknown (`136`) fixture builders.
//!
//! Strictly K0-pure (`s0k-io`): zero `std::fs` and zero `std::env`.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::ids::{
    CellId, Digest32, EvidenceRef, ExternalOpeningId, LandbaseId, StandId, TileId,
};
use fforest_core::refusal::Refusal;
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId};
use fforest_landbase::{
    Adjacency, AreaGis, AreaRow, Counted, Coverage, CoverageAtom, CrsCode, DateSource,
    ExternalOpening, FaceId, FaceIncidence, FootprintRow, KindTag, Knownness, Landbase,
    LandbaseArtifact, LandbaseManifest, LocalMetricSpec, OpeningKind, OpeningRecord, Producer,
    Tables, TileAtomGroup, TileSumRow, TopologyEdition, UNIT_SQUARE_METRE, UnitRef, UnknownCause,
    VerticalRef, adjacent_under, area_bound, counts, encode, filter_pre_horizon, load,
    opened_at_from, opening_components, refuse_136,
};

/// `2026-03-01T00:00:00Z` in Unix microseconds.
pub const HORIZON_2026_US: i64 = 1_772_323_200_000_000;

/// Exact `B3D-WP-04-84` category tag for the 20 FS-01 opening fixtures.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum OpeningCategory {
    RetentionStrip,
    NarrowConnector,
    CornerContact,
    DisjointSameTuple,
    GapBand,
    ExternalOpening,
    FutureEventSplit,
    InferredKind,
    VerifiedKind,
    InteriorHole,
    PreHorizon,
}

/// One active cut face inside an opening fixture, with its owning stand and exact integer area.
#[derive(Clone, Debug)]
pub struct CutFaceSpec {
    pub face: FaceId,
    pub stand: String,
    pub area_cm2: u64,
    pub kind: OpeningKind,
    pub opened_at: ForestTime,
}

/// One of the 20 hand-authored FS-01 opening fixtures (`B3D-WP-04-84`).
#[derive(Clone, Debug)]
pub struct OpeningFixture {
    pub id: &'static str,
    pub category: OpeningCategory,
    pub edition: TopologyEdition,
    pub horizon_start: ForestTime,
    pub cut_faces: Vec<CutFaceSpec>,
    pub face_incidence: Vec<FaceIncidence>,
    /// Whole-stand `Adjacency` edges for testing the planted whole-stand adjacency foil.
    pub unit_adjacency: Vec<Adjacency>,
    /// Whole-stand areas (`stand_name -> area_cm2`) used by the whole-stand adjacency foil.
    pub whole_stand_areas: BTreeMap<String, u64>,
    pub expected_components: usize,
    pub expected_union_area_cm2: u64,
    pub expected_counted: Counted,
    pub expected_post_horizon_excluded: u64,
}

/// Evaluation summary for one FS-01 fixture.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FixtureEval {
    pub id: &'static str,
    pub category: OpeningCategory,
    pub observed_components: usize,
    pub observed_union_area_cm2: u64,
    pub observed_counted: Counted,
    pub observed_post_horizon_excluded: u64,
    pub matched: bool,
    pub foil_components: usize,
    pub foil_union_area_cm2: u64,
    pub foil_disagrees: bool,
}

fn cell(col: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col,
    }
}

fn face(col: u16, idx: u16) -> FaceId {
    FaceId::new(cell(col), idx).expect("valid face")
}

fn assumed_edition(id: &str, gap_mm: u64, corner_contact: bool, counted: Option<Vec<KindTag>>) -> TopologyEdition {
    TopologyEdition {
        id: RuleEditionId(id.to_owned()),
        gap_mm,
        corner_contact,
        counted,
        fragmented_bound: 100,
        min_positional_accuracy_mm: None,
        cable_subgrid_m: None,
    }
}

fn stand_ref(s: &str) -> UnitRef {
    UnitRef::Stand(StandId::new(s).expect("valid StandId"))
}

fn t_date(year: i32, month: u8, day: u8) -> ForestTime {
    opened_at_from(DateSource::OwnerDate { year, month, day })
}

fn inc_edge(
    a: FaceId,
    b: FaceId,
    shared_edge_mm: u64,
    corner_contact: bool,
    gap_mm: u64,
    ed: &TopologyEdition,
) -> FaceIncidence {
    FaceIncidence {
        a,
        b,
        shared_edge_mm,
        corner_contact,
        gap_mm,
        bearing_ddeg: Some(900),
        edition: ed.id.clone(),
    }
}

/// Build the exact 20 hand-authored FS-01 opening fixtures (`B3D-WP-04-84`):
/// 2 retention strip, 2 narrow connector, 2 corner contact, 2 disjoint same-tuple,
/// 2 gap band, 2 external opening, 2 future split, 2 inferred kind, 2 verified kind,
/// 1 interior hole, 1 pre-horizon = 20 total.
pub fn build_20_opening_fixtures() -> Vec<OpeningFixture> {
    let horizon = ForestTime::from_micros(HORIZON_2026_US);
    let pre_t = t_date(2022, 6, 1);
    let post_t = t_date(2026, 6, 1);

    let ed_std = assumed_edition("lb04-std-v1", 30_000, false, None);
    let ed_corner_yes = assumed_edition("lb04-corner-yes-v1", 0, true, None);
    let ed_corner_no = assumed_edition("lb04-corner-no-v1", 0, false, None);
    let ed_harvest_only = assumed_edition(
        "lb04-harvest-only-v1",
        30_000,
        false,
        Some(vec![KindTag::VerifiedClearcut, KindTag::VerifiedPartialCut]),
    );

    let mut out = Vec::with_capacity(20);

    // 1-2: Retention strip splitting two cuts (S1 & S2 touch via unharvested strip, so whole-stand
    // Adjacency merges S1+S2 into 1 component of 18M cm², whereas cut faces are 2 separate pieces).
    for (idx, (id, strip_gap)) in [
        ("retention_strip_1", 60_000u64),
        ("retention_strip_2", 90_000u64),
    ]
    .into_iter()
    .enumerate()
    {
        let f0 = face(0, 0);
        let f1 = face(2, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 9_000_000);
        whole.insert("S2".to_owned(), 9_000_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::RetentionStrip,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![
                CutFaceSpec {
                    face: f0,
                    stand: "S1".to_owned(),
                    area_cm2: 4_000_000 + (idx as u64) * 500_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: f1,
                    stand: "S2".to_owned(),
                    area_cm2: 4_000_000 + (idx as u64) * 500_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
            ],
            // Unharvested retention strip separates cut faces wider than gap_mm=30_000.
            face_incidence: vec![inc_edge(f0, f1, 0, false, strip_gap, &ed_std)],
            // Whole stands S1 and S2 share a boundary across the unharvested strip!
            unit_adjacency: vec![Adjacency::new(
                stand_ref("S1"),
                stand_ref("S2"),
                30_000,
                false,
                0,
                Some(900),
            )
            .expect("adj")],
            whole_stand_areas: whole,
            expected_components: 2,
            expected_union_area_cm2: 8_000_000 + (idx as u64) * 1_000_000,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 3-4: Narrow connector linking two cuts inside stands whose centroids/whole-stand areas
    // vastly exceed the narrow cut corridor (whole-stand foil inflates area to 18M cm² vs cut union).
    for (idx, id) in ["narrow_connector_1", "narrow_connector_2"].into_iter().enumerate() {
        let f0 = face(0, 0);
        let fc = face(1, 0);
        let f1 = face(2, 0);
        let conn = 200_000 + (idx as u64) * 100_000;
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 9_000_000);
        whole.insert("S2".to_owned(), 9_000_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::NarrowConnector,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![
                CutFaceSpec {
                    face: f0,
                    stand: "S1".to_owned(),
                    area_cm2: 2_000_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: fc,
                    stand: "S1".to_owned(),
                    area_cm2: conn,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: f1,
                    stand: "S2".to_owned(),
                    area_cm2: 2_000_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
            ],
            face_incidence: vec![
                inc_edge(f0, fc, 5_000, false, 0, &ed_std),
                inc_edge(fc, f1, 5_000, false, 0, &ed_std),
            ],
            unit_adjacency: vec![Adjacency::new(
                stand_ref("S1"),
                stand_ref("S2"),
                5_000,
                false,
                0,
                Some(900),
            )
            .expect("adj")],
            whole_stand_areas: whole,
            expected_components: 1,
            expected_union_area_cm2: 4_000_000 + conn,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 5-6: Corner-only contact (counted vs not counted).
    for (id, ed, exp_comp) in [
        ("corner_contact_counted", &ed_corner_yes, 1usize),
        ("corner_contact_not_counted", &ed_corner_no, 2usize),
    ] {
        let f0 = face(0, 0);
        let f1 = face(1, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 4_500_000);
        whole.insert("S2".to_owned(), 4_500_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::CornerContact,
            edition: ed.clone(),
            horizon_start: horizon,
            cut_faces: vec![
                CutFaceSpec {
                    face: f0,
                    stand: "S1".to_owned(),
                    area_cm2: 4_500_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: f1,
                    stand: "S2".to_owned(),
                    area_cm2: 4_500_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
            ],
            face_incidence: vec![inc_edge(f0, f1, 0, true, 0, ed)],
            unit_adjacency: vec![Adjacency::new(
                stand_ref("S1"),
                stand_ref("S2"),
                0,
                true,
                0,
                Some(450),
            )
            .expect("adj")],
            whole_stand_areas: whole,
            expected_components: exp_comp,
            expected_union_area_cm2: 9_000_000,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 7-8: Two disjoint same-tuple pieces inside ONE 30 m cell (idx=0 and idx=1, same stand S1).
    for (idx, id) in ["disjoint_same_tuple_1", "disjoint_same_tuple_2"].into_iter().enumerate() {
        let f0 = face(0, 0);
        let f1 = face(0, 1);
        let a = 1_500_000 + (idx as u64) * 500_000;
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 9_000_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::DisjointSameTuple,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![
                CutFaceSpec {
                    face: f0,
                    stand: "S1".to_owned(),
                    area_cm2: a,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: f1,
                    stand: "S1".to_owned(),
                    area_cm2: a,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
            ],
            face_incidence: vec![inc_edge(f0, f1, 0, false, 45_000, &ed_std)],
            unit_adjacency: Vec::new(),
            whole_stand_areas: whole,
            expected_components: 2,
            expected_union_area_cm2: 2 * a,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 9-10: Gap band (just inside gap_mm=30_000 vs just outside gap_mm=30_000).
    for (id, gap_mm, exp_comp) in [
        ("gap_band_inside", 29_999u64, 1usize),
        ("gap_band_outside", 30_001u64, 2usize),
    ] {
        let f0 = face(0, 0);
        let f1 = face(2, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 5_000_000);
        whole.insert("S2".to_owned(), 5_000_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::GapBand,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![
                CutFaceSpec {
                    face: f0,
                    stand: "S1".to_owned(),
                    area_cm2: 5_000_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: f1,
                    stand: "S2".to_owned(),
                    area_cm2: 5_000_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
            ],
            face_incidence: vec![inc_edge(f0, f1, 0, false, gap_mm, &ed_std)],
            unit_adjacency: vec![Adjacency::new(
                stand_ref("S1"),
                stand_ref("S2"),
                0,
                false,
                gap_mm,
                Some(900),
            )
            .expect("adj")],
            whole_stand_areas: whole,
            expected_components: exp_comp,
            expected_union_area_cm2: 10_000_000,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 11-12: External opening (inside gap band vs outside gap band).
    for (id, gap_mm, exp_comp) in [
        ("external_opening_inside_band", 15_000u64, 1usize),
        ("external_opening_outside_band", 60_000u64, 2usize),
    ] {
        let f0 = face(0, 0);
        let f_ext = face(3, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 6_000_000);
        whole.insert("EXT1".to_owned(), 3_000_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::ExternalOpening,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![
                CutFaceSpec {
                    face: f0,
                    stand: "S1".to_owned(),
                    area_cm2: 6_000_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: f_ext,
                    stand: "EXT1".to_owned(),
                    area_cm2: 3_000_000,
                    kind: OpeningKind::LcmsFastLossInferred,
                    opened_at: opened_at_from(DateSource::LcmsYear(2023)),
                },
            ],
            face_incidence: vec![inc_edge(f0, f_ext, 0, false, gap_mm, &ed_std)],
            unit_adjacency: Vec::new(),
            whole_stand_areas: whole,
            expected_components: exp_comp,
            expected_union_area_cm2: 9_000_000,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 13-14: Future event splitting a face (>= horizon_start excluded from base compile & counted).
    for (idx, id) in ["future_event_split_1", "future_event_split_2"].into_iter().enumerate() {
        let f0 = face(0, 0);
        let f_future = face(0, 1);
        let base_a = 3_000_000 + (idx as u64) * 500_000;
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 9_000_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::FutureEventSplit,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![
                CutFaceSpec {
                    face: f0,
                    stand: "S1".to_owned(),
                    area_cm2: base_a,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: pre_t,
                },
                CutFaceSpec {
                    face: f_future,
                    stand: "S1".to_owned(),
                    area_cm2: 2_000_000,
                    kind: OpeningKind::VerifiedClearcut,
                    opened_at: post_t,
                },
            ],
            face_incidence: vec![inc_edge(f0, f_future, 10_000, false, 0, &ed_std)],
            unit_adjacency: Vec::new(),
            whole_stand_areas: whole,
            expected_components: 1,
            expected_union_area_cm2: base_a,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 1,
        });
    }

    // 15-16: Inferred kind (Counted under open edition vs Indeterminate under harvest-only edition).
    for (id, ed, exp_counted) in [
        ("inferred_kind_counted", &ed_std, Counted::Counted),
        (
            "inferred_kind_harvest_only",
            &ed_harvest_only,
            Counted::Indeterminate,
        ),
    ] {
        let f0 = face(0, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 4_000_000);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::InferredKind,
            edition: ed.clone(),
            horizon_start: horizon,
            cut_faces: vec![CutFaceSpec {
                face: f0,
                stand: "S1".to_owned(),
                area_cm2: 4_000_000,
                kind: OpeningKind::LcmsFastLossInferred,
                opened_at: opened_at_from(DateSource::LcmsYear(2021)),
            }],
            face_incidence: Vec::new(),
            unit_adjacency: Vec::new(),
            whole_stand_areas: whole,
            expected_components: 1,
            expected_union_area_cm2: 4_000_000,
            expected_counted: exp_counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 17-18: Verified kinds (VerifiedClearcut and VerifiedSalvage).
    for (id, kind, area) in [
        ("verified_clearcut", OpeningKind::VerifiedClearcut, 5_500_000u64),
        ("verified_salvage", OpeningKind::VerifiedSalvage, 3_500_000u64),
    ] {
        let f0 = face(0, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), area);
        out.push(OpeningFixture {
            id,
            category: OpeningCategory::VerifiedKind,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![CutFaceSpec {
                face: f0,
                stand: "S1".to_owned(),
                area_cm2: area,
                kind,
                opened_at: pre_t,
            }],
            face_incidence: Vec::new(),
            unit_adjacency: Vec::new(),
            whole_stand_areas: whole,
            expected_components: 1,
            expected_union_area_cm2: area,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 19: Interior hole (donut cut around an uncut retention island -> 1 component, area = outer - hole).
    {
        let f0 = face(0, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 9_000_000);
        out.push(OpeningFixture {
            id: "interior_hole",
            category: OpeningCategory::InteriorHole,
            edition: ed_std.clone(),
            horizon_start: horizon,
            cut_faces: vec![CutFaceSpec {
                face: f0,
                stand: "S1".to_owned(),
                area_cm2: 7_200_000, // 9M minus 1.8M interior island
                kind: OpeningKind::VerifiedClearcut,
                opened_at: pre_t,
            }],
            face_incidence: Vec::new(),
            unit_adjacency: Vec::new(),
            whole_stand_areas: whole,
            expected_components: 1,
            expected_union_area_cm2: 7_200_000,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    // 20: Pre-horizon opening (dated strictly before horizon_start, retained by filter_pre_horizon).
    {
        let f0 = face(0, 0);
        let mut whole = BTreeMap::new();
        whole.insert("S1".to_owned(), 6_400_000);
        out.push(OpeningFixture {
            id: "pre_horizon_opening",
            category: OpeningCategory::PreHorizon,
            edition: ed_std,
            horizon_start: horizon,
            cut_faces: vec![CutFaceSpec {
                face: f0,
                stand: "S1".to_owned(),
                area_cm2: 6_400_000,
                kind: OpeningKind::VerifiedPartialCut,
                opened_at: t_date(2019, 10, 1),
            }],
            face_incidence: Vec::new(),
            unit_adjacency: Vec::new(),
            whole_stand_areas: whole,
            expected_components: 1,
            expected_union_area_cm2: 6_400_000,
            expected_counted: Counted::Counted,
            expected_post_horizon_excluded: 0,
        });
    }

    out
}

/// Whole-stand adjacency foil (`B3D-WP-04-84`): ignores `FaceIncidence` and unions whole stands
/// purely by `Adjacency` edges. Must disagree on retention-strip & narrow-connector fixtures!
fn run_whole_stand_foil(f: &OpeningFixture, active_stands: &BTreeSet<String>) -> (usize, u64) {
    let stands: Vec<String> = active_stands.iter().cloned().collect();
    if stands.is_empty() {
        return (0, 0);
    }
    let idx_of: BTreeMap<&str, usize> = stands
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_str(), i))
        .collect();
    let mut parent: Vec<usize> = (0..stands.len()).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for adj in &f.unit_adjacency {
        if !adjacent_under(&f.edition, adj.shared_edge_mm, adj.corner_contact, adj.gap_mm) {
            continue;
        }
        if let (UnitRef::Stand(sa), UnitRef::Stand(sb)) = (&adj.a, &adj.b)
            && let (Some(&ia), Some(&ib)) = (idx_of.get(sa.as_str()), idx_of.get(sb.as_str()))
        {
            let ra = find(&mut parent, ia);
            let rb = find(&mut parent, ib);
            if ra != rb {
                parent[rb] = ra;
            }
        }
    }
    let mut roots = BTreeSet::new();
    let mut total_area = 0u64;
    for (i, s) in stands.iter().enumerate() {
        roots.insert(find(&mut parent, i));
        total_area += f.whole_stand_areas.get(s).copied().unwrap_or(0);
    }
    (roots.len(), total_area)
}

/// Evaluate one FS-01 opening fixture using `filter_pre_horizon`, `counts`, `opening_components`,
/// and the whole-stand `Adjacency` foil.
pub fn evaluate_opening_fixture(f: &OpeningFixture) -> FixtureEval {
    // Filter pre-horizon openings using the production `filter_pre_horizon` rule.
    let placeholder_lb = LandbaseId(Digest32([0; 32]));
    let records: Vec<OpeningRecord> = f
        .cut_faces
        .iter()
        .map(|cf| {
            let fp = FootprintRow::exact(vec![cf.face.key()], vec![cf.face]);
            OpeningRecord {
                unit: stand_ref(&cf.stand),
                footprint: fp.to_ref(placeholder_lb),
                opened_at: Known::Is(cf.opened_at),
                kind: cf.kind.clone(),
                evidence: EvidenceRef {
                    digest: Digest32([0x22; 32]),
                },
            }
        })
        .collect();
    let (kept_records, excluded) = filter_pre_horizon(records, f.horizon_start);

    let mut active_faces = BTreeSet::new();
    let mut active_stands = BTreeSet::new();
    let mut face_areas: BTreeMap<FaceId, u64> = BTreeMap::new();
    let mut observed_counted = Counted::Counted;

    for (rec, cf) in kept_records.iter().zip(
        f.cut_faces
            .iter()
            .filter(|c| c.opened_at < f.horizon_start),
    ) {
        let c = counts(&f.edition, &rec.kind);
        if c == Counted::Indeterminate {
            observed_counted = Counted::Indeterminate;
        } else if c == Counted::NotCounted && observed_counted != Counted::Indeterminate {
            observed_counted = Counted::NotCounted;
        }
        active_faces.insert(cf.face);
        active_stands.insert(cf.stand.clone());
        face_areas.insert(cf.face, cf.area_cm2);
    }

    let comps = opening_components(&active_faces, &f.face_incidence, &f.edition, &|fid| {
        face_areas.get(&fid).copied().unwrap_or(0)
    });
    let observed_components = comps.len();
    let observed_union_area_cm2: u64 = comps.iter().map(|(_, a)| *a).sum();
    let matched = observed_components == f.expected_components
        && observed_union_area_cm2 == f.expected_union_area_cm2
        && observed_counted == f.expected_counted
        && excluded == f.expected_post_horizon_excluded;

    let (foil_components, foil_union_area_cm2) = run_whole_stand_foil(f, &active_stands);
    let foil_disagrees = foil_components != f.expected_components
        || foil_union_area_cm2 != f.expected_union_area_cm2;

    FixtureEval {
        id: f.id,
        category: f.category,
        observed_components,
        observed_union_area_cm2,
        observed_counted,
        observed_post_horizon_excluded: excluded,
        matched,
        foil_components,
        foil_union_area_cm2,
        foil_disagrees,
    }
}

/// Build a sealed Landbase with two stands: `S_KNOWN_EMPTY` (topology known, empty adjacency list)
/// and `S_UNKNOWN` (topology `Known::Unknown(NoEvidence)` -> refuses `136`), plus a cell holding
/// two disjoint same-tuple faces (`idx=0`, `idx=1`) and one off-property `ExternalOpening`.
pub fn build_topology_landbase() -> Landbase {
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId { tile, row: 0, col: 0 };
    let c1 = CellId { tile, row: 0, col: 1 };
    let s_known = StandId::new("S_KNOWN_EMPTY").expect("stand");
    let s_unk = StandId::new("S_UNKNOWN").expect("stand");
    let ext_id = ExternalOpeningId::new("EXT_NEIGHBOUR_1").expect("ext");
    let horizon = ForestTime::from_micros(HORIZON_2026_US);

    let manifest = LandbaseManifest {
        crs: CrsCode("EPSG:5070".to_owned()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 100,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille: 10,
        },
        cell_m: 30,
        tile_cells: 4,
        terrain_subgrid_m: None,
        convergence: vec![(tile, 0)],
        inputs: Vec::new(),
        producer: Producer::FforestGeo {
            version: "0.0.0-lb04".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: Vec::new(),
        tolerances: [10, 5, 100, 250],
        horizon_start: horizon,
    };

    let f0 = FaceId::new(c0, 0).expect("f0");
    let f1 = FaceId::new(c0, 1).expect("f1");
    let f2 = FaceId::new(c1, 0).expect("f2");
    let fp_known = FootprintRow::exact(vec![(c0, 0), (c0, 1)], vec![f0, f1]);
    let fp_unk = FootprintRow::exact(vec![(c1, 0)], vec![f2]);
    let placeholder_lb = LandbaseId(Digest32([0; 32]));
    let q_cell = ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE);
    let b_cell = area_bound(&q_cell, 100);
    let q_ext = ExactQty::new(2_500_000, 4, UNIT_SQUARE_METRE);

    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s_known.clone()], vec![s_unk.clone()]];
    tables.dict_external_opening = vec![vec![], vec![ext_id.clone()]];
    // c0 holds TWO disjoint same-tuple faces (`slots = [1,0,0,0,0,0]`, idx=0 and idx=1)!
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![
            CoverageAtom {
                cell: c0,
                idx: 0,
                slots: [1, 0, 0, 0, 0, 0],
                area_cm2: 4_000_000,
            },
            CoverageAtom {
                cell: c0,
                idx: 1,
                slots: [1, 0, 0, 0, 0, 0],
                area_cm2: 5_000_000,
            },
            CoverageAtom {
                cell: c1,
                idx: 0,
                slots: [2, 0, 0, 0, 0, 0],
                area_cm2: 9_000_000,
            },
        ],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: 18_000_000,
    }];
    tables.coverage = vec![
        Coverage {
            cell: c0,
            unit: UnitRef::Stand(s_known.clone()),
            area_cm2: 9_000_000,
        },
        Coverage {
            cell: c1,
            unit: UnitRef::Stand(s_unk.clone()),
            area_cm2: 9_000_000,
        },
    ];
    tables.footprints = vec![fp_known.clone(), fp_unk];
    tables.external_openings = vec![
        ExternalOpening::new(
            ext_id,
            fp_known.to_ref(placeholder_lb),
            q_ext,
            Known::Is(opened_at_from(DateSource::LcmsYear(2022))),
            OpeningKind::LcmsFastLossInferred,
        )
        .expect("ExternalOpening"),
    ];
    tables.areas = vec![
        AreaRow {
            unit: UnitRef::Stand(s_known.clone()),
            area: AreaGis {
                area: q_cell,
                bound: b_cell,
                class: EvidenceClass::Derived,
            },
        },
        AreaRow {
            unit: UnitRef::Stand(s_unk.clone()),
            area: AreaGis {
                area: q_cell,
                bound: b_cell,
                class: EvidenceClass::Derived,
            },
        },
    ];
    // S_KNOWN_EMPTY has topology=Known::Is(()) with empty adjacency; S_UNKNOWN has Unknown!
    tables.knownness = vec![Knownness {
        unit: UnitRef::Stand(s_known),
        terrain: Known::Is(()),
        openings: Known::Is(()),
        topology: Known::Is(()),
        openings_known_from: horizon,
    }];

    let sealed = encode(&LandbaseArtifact {
        manifest,
        tables,
        amendment: None,
    })
    .expect("encode topology lb");
    load(&sealed.bytes, &sealed.id).expect("load topology lb")
}

/// Helper to refuse `136` when an inferred opening is evaluated under a harvest-only edition.
pub fn refuse_inferred_harvest_only(lb: &Landbase, stand: &str) -> Refusal {
    refuse_136(lb, &stand_ref(stand), UnknownCause::InferredUnderHarvestOnly)
}
