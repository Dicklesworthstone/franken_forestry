//! `BD-132` `landbase_view_conformance` suite (§13.4 frozen 22-method `LandbaseView`,
//! `SupportAtoms`, `AmendmentProof`, `area_gis_claim`, `LandbaseSummary`, `LandbaseRow`,
//! all 5 reference consumers, projection survival, 500-key `view_never_defaults`, metamorphic
//! `view_producer_blind`, and `#[ignore]` MVC-0 companion check).

#[path = "common/view_min.rs"]
mod view_min;

use std::collections::BTreeSet;

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::interval::{IntervalEnds, IntervalKind};
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{
    Additivity, AmendmentProof, CoarseSupport, ExtBy, FuzzedPoint, Operand, SpatialSupport,
    Support, SupportAtoms, SupportOp, TemporalSupport, check as support_check,
};
use fforest_claim::claim::{Claim, ClaimCard};
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{FvsSnEcoUnit, RowState};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, CellId, ClassCommitment, Digest32, FamilyDigest,
    Fips, FootprintGranularity, HostId, LandbaseId, MarketNodeId, MethodEditionId, PolicyDigest,
    Principal, StandId, TenantId, TileId, TruthCommitment, UnitId, WorldId, WorldKind,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{ArgName, ExitCode, InputNeed, REF_102, REF_119, REF_120, REF_136};
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, Known, MeasUnit, MeasurandId, QuantityKind, Ratio,
    UnknownWhy,
};
use fforest_landbase::{
    Adjacency, Coverage, DateSource, EcoCrosswalk, FaceId, Landbase, LandbaseRow, LandbaseView,
    OpeningKind, RouteGap, RouteGapReason, RouteRead, TerrainClass, TerrainRead, TerrainSource,
    TopologyEdition, UNIT_METRE, UNIT_SQUARE_METRE, UnitRef, UnitTerrain, UnknownCause,
    aoa_for_landbase, load, opened_at_from, opening_components, refuse_136,
};
use view_min::{T_2026_US, TRANSFORM_STAND, cell, load_view_min, sid, tile0};

const SYN_CROSSWALK: &[u8] = include_bytes!("fixtures/site/eco_crosswalk_syn.toml");
const HINT_136: &str = "supply owner cut records as ops in an FMT-LBAMEND-1 file, or accept the block";

fn sim_world() -> WorldKind {
    let d = Digest32([0x11; 32]);
    WorldKind::Sim {
        world: WorldId(d),
        truth: TruthCommitment::new(
            FamilyDigest(d),
            d,
            vec![ClassCommitment::new("wedge", d)],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

fn replay_world() -> WorldKind {
    let anchor = Anchor::new(vec![]).unwrap();
    let pt = AnchorPoint::new(ForestTime::from_micros(T_2026_US), anchor, None);
    WorldKind::Replay {
        as_of: AnchorRef::new(pt),
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn origin() -> Principal {
    Principal::Baseline {
        id: BaselineId::new("base-1").unwrap(),
    }
}

fn render_card(claim: &Claim) -> ClaimCard {
    let anchor = Anchor::new(vec![]).unwrap();
    let at = AssessAt {
        as_of: ForestTime::from_micros(T_2026_US),
        anchor,
        policy: PolicyDigest(Digest32([0x55; 32])),
    };
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: claim.support.landbase,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let ev = AssessEvidence {
        calibration: &[],
        acts: &[],
        facts: &facts,
    };
    let assessment = assess(claim, at, &[], &ev).expect("assess leaf area claim");
    ClaimCard::render(claim, &assessment)
}

// ---------------------------------------------------------------------------
// Reference consumer functions (each reads strictly through `&dyn LandbaseView`)
// ---------------------------------------------------------------------------

fn ref_growth(v: &dyn LandbaseView, s: &StandId, x: &EcoCrosswalk, w: &WorldKind) -> (u16, i128) {
    let Known::Is(site) = v.stand_site(s.clone()) else {
        panic!("growth expects known StandSite");
    };
    let _eco = v.fvs_sn_eco_unit(s.clone(), x, w);
    let Known::Is(cov) = v.coverage(UnitRef::Stand(s.clone())) else {
        panic!("growth expects known coverage");
    };
    let sum_w: i128 = cov.iter().map(|r| i128::from(r.area_cm2)).sum();
    let Known::Is(ag) = v.area_gis(UnitRef::Stand(s.clone())) else {
        panic!("growth expects known area_gis");
    };
    assert_eq!(sum_w, ag.area.mantissa);
    (site.slope_permille, sum_w)
}

fn ref_regime(v: &dyn LandbaseView, s: &StandId) -> usize {
    let Known::Is(ops) = v.openings(UnitRef::Stand(s.clone())) else {
        panic!("regime expects known openings");
    };
    for rec in &ops {
        assert_eq!(rec.footprint.landbase, v.landbase_id());
        let Known::Is(atoms) = v.footprint_atoms(&rec.footprint) else {
            panic!("regime expects resolvable footprint atoms");
        };
        assert!(!atoms.is_empty());
    }
    ops.len()
}

fn ref_scheduler(
    v: &dyn LandbaseView,
    lb_for_refusal: &Landbase,
    id: UnitId,
    w: &WorldKind,
) -> Result<(Vec<TerrainRead>, usize), fforest_core::refusal::Refusal> {
    let Known::Is(hu) = v.harvest_unit(id) else {
        panic!("harvest unit exists");
    };
    let mut classes = Vec::new();
    let mut adj_count = 0usize;
    for s in &hu.stands {
        let u = UnitRef::Stand(s.clone());
        match v.adjacency(u.clone()) {
            Known::Is(rows) => adj_count += rows.len(),
            Known::Unknown(_) => return Err(refuse_136(lb_for_refusal, &u, UnknownCause::Topology)),
        }
        let Known::Is(tc) = v.terrain_class(u.clone(), w, None) else {
            return Err(refuse_136(lb_for_refusal, &u, UnknownCause::Terrain));
        };
        classes.push(tc);
        let Known::Is(ops) = v.openings(u.clone()) else {
            return Err(refuse_136(lb_for_refusal, &u, UnknownCause::OpenedAt));
        };
        if let Some(first) = ops.first()
            && let Known::Is(atoms) = v.footprint_atoms(&first.footprint)
        {
            let active: BTreeSet<FaceId> = atoms
                .iter()
                .map(|&(c, i, _)| FaceId::new(c, i).unwrap())
                .collect();
            let mut incs = Vec::new();
            for &f in &active {
                if let Known::Is(rows) = v.face_incidence(f) {
                    incs.extend(rows);
                }
            }
            let e = TopologyEdition::wedge_txla_assumed_v1();
            let _ = opening_components(&active, &incs, &e, &|_| 1_000);
        }
    }
    Ok((classes, adj_count))
}

fn ref_woodflow(
    v: &dyn LandbaseView,
    lb: &Landbase,
    unit: UnitId,
    node: &MarketNodeId,
    month: u8,
    w: &WorldKind,
) -> ExactQty {
    let Known::Is(RouteRead::Claim(claim)) = v.route(unit, node.clone(), month) else {
        panic!("expected RouteRead::Claim");
    };
    let Known::Is(attach) = v.market_attach(node.clone()) else {
        panic!("expected MarketAttach");
    };
    let prov = lb.route_provenance(claim.provenance).expect("provenance row");
    let last_edge_id = prov.edges.last().expect("non-empty route");
    let last_edge = lb
        .tables()
        .network_edges
        .iter()
        .find(|e| &e.id == last_edge_id)
        .expect("edge exists");
    assert_eq!(last_edge.to, attach.at);
    let mix_sum: i128 = claim.class_mix.iter().map(|(_, q)| q.mantissa).sum();
    assert_eq!(mix_sum, claim.distance.mantissa);
    let Known::Is(hu) = v.harvest_unit(unit) else {
        panic!("hu");
    };
    for s in hu.stands {
        let _ = v.terrain_class(UnitRef::Stand(s.clone()), w, None);
        let _ = v.openings(UnitRef::Stand(s));
    }
    claim.distance
}

fn ref_hazard(v: &dyn LandbaseView, s: &StandId) -> (Vec<Option<u16>>, u16) {
    let u = UnitRef::Stand(s.clone());
    let Known::Is(ops) = v.openings(u.clone()) else {
        panic!("hazard openings");
    };
    let Known::Is(atoms) = v.footprint_atoms(&ops[0].footprint) else {
        panic!("hazard fp atoms");
    };
    let Known::Is(ct) = v.cell_terrain(atoms[0].0) else {
        panic!("hazard cell terrain");
    };
    let Known::Is(adj) = v.adjacency(u) else {
        panic!("hazard adj");
    };
    (adj.into_iter().map(|a| a.bearing_ddeg).collect(), ct.slope_permille)
}

// ---------------------------------------------------------------------------
// Conformance tests over checked-in deterministic `view_min`
// ---------------------------------------------------------------------------

#[test]
fn view_stand_areas() {
    let (lb_geo, _) = load_view_min(false, true);
    let v_geo: &dyn LandbaseView = &lb_geo;
    for name in ["S1", "S2", "S_ISO", "S_STEEP", "S_UNK"] {
        let u = UnitRef::Stand(sid(name));
        let Known::Is(ag) = v_geo.area_gis(u.clone()) else {
            panic!("missing area_gis for {name}");
        };
        let Known::Is(cov) = v_geo.coverage(u) else {
            panic!("missing coverage for {name}");
        };
        let sum: i128 = cov.iter().map(|r| i128::from(r.area_cm2)).sum();
        assert_eq!(ag.area.mantissa, sum);
        assert_eq!(ag.area.scale, 4);
        assert_eq!(ag.area.unit, UNIT_SQUARE_METRE);
        assert_eq!(ag.class, EvidenceClass::Derived);
    }
    let (lb_ora, _) = load_view_min(true, true);
    let Known::Is(ag_ora) = LandbaseView::area_gis(&lb_ora, UnitRef::Stand(sid("S1"))) else {
        panic!("oracle area_gis");
    };
    assert_eq!(
        ag_ora.class,
        EvidenceClass::Transferred {
            aoa: aoa_for_landbase(lb_ora.id()),
        }
    );
}

#[test]
fn area_gis_claim_per_world() {
    let (lb, bytes_before) = load_view_min(false, true);
    let u = UnitRef::Stand(sid("S1"));
    let Known::Is(ag) = LandbaseView::area_gis(&lb, u.clone()) else {
        panic!("ag");
    };
    let Known::Is(c_sim) = lb.area_gis_claim(u.clone(), sim_world(), origin(), Label::public())
    else {
        panic!("sim claim");
    };
    let Known::Is(c_rep) = lb.area_gis_claim(u, replay_world(), origin(), Label::public()) else {
        panic!("replay claim");
    };
    assert_ne!(c_sim.id, c_rep.id);
    assert_eq!(c_sim.world, sim_world());
    assert_eq!(c_rep.world, replay_world());
    for c in [&c_sim, &c_rep] {
        c.verify().unwrap();
        assert!(!c.enclosure_certified());
        assert_eq!(c.evidence(), &ag.class);
        assert_eq!(c.provenance.transform(), TRANSFORM_STAND);
        assert_eq!(c.support.landbase, Some(*lb.id()));
        let Representation::Interval(iv) = &c.repr else {
            panic!("expected interval repr");
        };
        assert_eq!(iv.kind(), IntervalKind::Enclosure);
        let IntervalEnds::Closed { lo, hi } = iv.ends() else {
            panic!("expected closed interval");
        };
        assert_eq!(lo.mantissa, ag.area.mantissa - ag.bound.mantissa);
        assert_eq!(hi.mantissa, ag.area.mantissa + ag.bound.mantissa);
    }
    // Artifact bytes unchanged & absent unit returns Unknown.
    let (_, bytes_after) = load_view_min(false, true);
    assert_eq!(bytes_before, bytes_after);
    assert_eq!(
        lb.area_gis_claim(
            UnitRef::Stand(sid("ABSENT")),
            sim_world(),
            origin(),
            Label::public(),
        ),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn view_treemap_prior_coverage() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let tc = v.manifest().tile_cells as u16;
    for name in ["S1", "S2", "S_ISO", "S_STEEP", "S_UNK"] {
        let Known::Is(rows) = v.coverage(UnitRef::Stand(sid(name))) else {
            panic!("cov");
        };
        assert!(rows.iter().all(|r| r.area_cm2 > 0 && r.cell.row < tc && r.cell.col < tc));
        assert!(rows.windows(2).all(|w| w[0].cell <= w[1].cell));
    }
}

#[test]
fn view_adjacency() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let u1 = UnitRef::Stand(sid("S1"));
    let u2 = UnitRef::Stand(sid("S2"));
    let Known::Is(a1) = v.adjacency(u1.clone()) else {
        panic!("a1");
    };
    assert_eq!(a1.len(), 1);
    assert_eq!(a1[0].a, u1);
    assert_eq!(a1[0].b, u2);
    assert_eq!(a1[0].bearing_ddeg, Some(900));

    let Known::Is(a2) = v.adjacency(u2.clone()) else {
        panic!("a2");
    };
    assert_eq!(a2.len(), 1);
    assert_eq!(a2[0].a, u2);
    assert_eq!(a2[0].b, u1);
    assert_eq!(a2[0].bearing_ddeg, Some(2700));
}

#[test]
fn view_openings() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let Known::Is(ops) = v.openings(UnitRef::Stand(sid("S1"))) else {
        panic!("ops");
    };
    assert_eq!(ops.len(), 2);
    let Known::Is(ext) = v.external_openings() else {
        panic!("ext");
    };
    assert_eq!(ext.len(), 1);
    assert_eq!(ext[0].id.as_str(), "EXT-000001");
    assert_eq!(
        v.openings(UnitRef::Stand(sid("S_UNK"))),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn view_stand_site() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let Known::Is(site) = v.stand_site(sid("S1")) else {
        panic!("site");
    };
    assert_eq!(site.slope_permille, 200);
    assert_eq!(site.slope_cos_aspect_permille, 0);
    assert_eq!(site.slope_sin_aspect_permille, 200);
    assert_eq!(site.aspect_ddeg, Some(900));
    assert_eq!(v.stand_site(sid("S_UNK")), Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn view_terrain() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let Known::Is(ct) = v.cell_terrain(cell(0)) else {
        panic!("ct");
    };
    assert_eq!(ct.slope_permille, 200);
    assert_eq!(v.cell_terrain(cell(3)), Known::Unknown(UnknownWhy::NoEvidence));
    let Known::Is(ut) = v.unit_terrain(UnitRef::Stand(sid("S1"))) else {
        panic!("ut");
    };
    assert_eq!(ut.slope_p90_permille, 200);
    assert_eq!(
        v.unit_terrain(UnitRef::Stand(sid("S_UNK"))),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn view_routes() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let mill1 = MarketNodeId::new("MILL-1").unwrap();
    let d = ref_woodflow(v, &lb, UnitId(0), &mill1, 1, &sim_world());
    assert_eq!(d.mantissa, 12_000_000);
    assert_eq!(d.scale, 3);
    assert_eq!(d.unit, UNIT_METRE);
    assert_eq!(v.route(UnitId(0), mill1, 0), Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn view_face_incidence() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let f00 = FaceId::new(cell(0), 0).unwrap();
    let f01 = FaceId::new(cell(0), 1).unwrap();
    let f20 = FaceId::new(cell(2), 0).unwrap();
    let f30 = FaceId::new(cell(3), 0).unwrap();
    let Known::Is(r0) = v.face_incidence(f00) else {
        panic!("r0");
    };
    assert_eq!(r0.len(), 1);
    assert_eq!(r0[0].b, f01);
    let Known::Is(r1) = v.face_incidence(f01) else {
        panic!("r1");
    };
    assert_eq!(r1[0].a, f01);
    assert_eq!(r1[0].b, f00);
    assert_eq!(r1[0].bearing_ddeg, Some(2700));
    // Known-empty isolated stand face vs Unknown topology stand face.
    assert_eq!(v.face_incidence(f20), Known::Is(vec![]));
    assert_eq!(v.face_incidence(f30), Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn view_harvest_unit() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let Known::Is(u0) = v.harvest_unit(UnitId(0)) else {
        panic!("u0");
    };
    assert_eq!(u0.stands, vec![sid("S1")]);
    let Known::Is(u2) = v.harvest_unit(UnitId(2)) else {
        panic!("u2");
    };
    assert_eq!(u2.stands, vec![sid("S_ISO"), sid("S_STEEP")]);
    assert_eq!(u2.area.area.mantissa, 18_000_000);
    assert_eq!(v.harvest_unit(UnitId(99)), Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn view_knownness() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let kn_s1 = v.knownness(UnitRef::Stand(sid("S1")));
    assert_eq!(kn_s1.terrain, Known::Is(()));
    assert_eq!(kn_s1.openings, Known::Is(()));
    assert_eq!(kn_s1.topology, Known::Is(()));
    let kn_abs = v.knownness(UnitRef::Stand(sid("MISSING")));
    assert_eq!(kn_abs.terrain, Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(kn_abs.openings, Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(kn_abs.topology, Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn view_terrain_class_indeterminate() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let sim = sim_world();
    assert_eq!(
        v.terrain_class(UnitRef::Stand(sid("S1")), &sim, None),
        Known::Is(TerrainRead::Class(TerrainClass::Ground))
    );
    assert_eq!(
        v.terrain_class(UnitRef::Stand(sid("S2")), &sim, None),
        Known::Is(TerrainRead::Indeterminate)
    );
    assert_eq!(
        v.terrain_class(UnitRef::Stand(sid("S1")), &real_world(), None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn harvest_unit_class_reads_union() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let sim = sim_world();
    assert_eq!(
        v.harvest_unit_class(UnitId(2), &sim, None),
        Known::Is(TerrainRead::Class(TerrainClass::CableCandidate))
    );
    assert_eq!(
        v.harvest_unit_class(UnitId(3), &sim, None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        v.harvest_unit_class(UnitId(77), &sim, None),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn stand_footprint_resolves_atoms() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    for name in ["S1", "S2", "S_ISO", "S_STEEP", "S_UNK"] {
        let s = sid(name);
        let Known::Is(fp) = v.stand_footprint(s.clone()) else {
            panic!("stand_footprint {name}");
        };
        assert_eq!(fp.landbase, v.landbase_id());
        assert!(matches!(fp.granularity, FootprintGranularity::ExactFaces { .. }));
        let Known::Is(atoms) = v.footprint_atoms(&fp) else {
            panic!("footprint_atoms {name}");
        };
        let sum: u64 = atoms.iter().map(|&(_, _, a)| u64::from(a)).sum();
        assert_eq!(sum, 9_000_000);
    }
    assert_eq!(
        v.stand_footprint(sid("ABSENT")),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn view_fvs_sn_eco_unit() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).unwrap();
    let sim = sim_world();
    let real = real_world();
    assert_eq!(
        v.fvs_sn_eco_unit(sid("S1"), &xwalk, &sim),
        Known::Is((FvsSnEcoUnit("SYN-ECO-A".to_owned()), EvidenceClass::Derived))
    );
    assert_eq!(
        v.fvs_sn_eco_unit(sid("S2"), &xwalk, &sim),
        Known::Is((FvsSnEcoUnit("SYN-ECO-Z".to_owned()), EvidenceClass::Assumed))
    );
    assert_eq!(
        v.fvs_sn_eco_unit(sid("S2"), &xwalk, &real),
        Known::Unknown(UnknownWhy::NoCrosswalkRow)
    );
}

#[test]
fn view_no_coordinates() {
    let lib_src = include_str!("../src/lib.rs");
    let trait_start = lib_src
        .find("pub trait LandbaseView")
        .expect("LandbaseView trait present");
    let trait_body = &lib_src[trait_start..];
    for forbidden in ["lat", "lon", "easting", "northing", "f64", "f32", "Point", "Polygon", "BBox"]
    {
        let tokens: Vec<&str> = trait_body
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .collect();
        assert!(
            !tokens.contains(&forbidden),
            "forbidden coordinate token `{forbidden}` in LandbaseView"
        );
    }
}

#[test]
fn consumer_growth_read_path() {
    let (lb, _) = load_view_min(false, true);
    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).unwrap();
    assert_eq!(ref_growth(&lb, &sid("S1"), &xwalk, &sim_world()), (200, 9_000_000));
}

#[test]
fn consumer_regime_read_path() {
    let (lb, _) = load_view_min(false, true);
    assert_eq!(ref_regime(&lb, &sid("S1")), 2);
}

#[test]
fn consumer_scheduler_read_path() {
    let (lb, _) = load_view_min(false, true);
    let (classes, adj) = ref_scheduler(&lb, &lb, UnitId(0), &sim_world()).unwrap();
    assert_eq!(classes, vec![TerrainRead::Class(TerrainClass::Ground)]);
    assert_eq!(adj, 1);
}

#[test]
fn consumer_woodflow_read_path() {
    let (lb, _) = load_view_min(false, true);
    let mill1 = MarketNodeId::new("MILL-1").unwrap();
    let d = ref_woodflow(&lb, &lb, UnitId(0), &mill1, 6, &sim_world());
    assert_eq!(d.mantissa, 12_000_000);
}

#[test]
fn consumer_hazard_read_path() {
    let (lb, _) = load_view_min(false, true);
    let (bearings, slope) = ref_hazard(&lb, &sid("S1"));
    assert_eq!(bearings, vec![Some(900)]);
    assert_eq!(slope, 200);
}

#[test]
fn known_empty_adjacency_readable() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    assert_eq!(v.adjacency(UnitRef::Stand(sid("S_ISO"))), Known::Is(vec![]));
    let (classes, adj) = ref_scheduler(&lb, &lb, UnitId(2), &sim_world()).unwrap();
    assert_eq!(adj, 0);
    assert_eq!(
        classes,
        vec![
            TerrainRead::Class(TerrainClass::Ground),
            TerrainRead::Class(TerrainClass::CableCandidate),
        ]
    );
}

#[test]
fn unknown_topology_refuses_136() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    assert_eq!(
        v.adjacency(UnitRef::Stand(sid("S_UNK"))),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let err = ref_scheduler(&lb, &lb, UnitId(3), &sim_world()).unwrap_err();
    assert_eq!(err.code(), REF_136);
    assert_eq!(err.exit(), ExitCode(3));
    assert!(err.fix_cmd().is_none());
    assert_eq!(err.fix_hint(), HINT_136);
    assert_eq!(
        err.requires_input(),
        &[InputNeed::Arg {
            name: ArgName("--ops".to_owned()),
            kind: None,
        }]
    );
    assert!(err.alternatives().is_empty());
}

#[test]
fn opening_footprint_survives_projection() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let Known::Is(ops) = v.openings(UnitRef::Stand(sid("S1"))) else {
        panic!("ops");
    };
    let mut saw_exact = false;
    let mut saw_env = false;
    for rec in &ops {
        assert_eq!(rec.footprint.landbase, v.landbase_id());
        let Known::Is(atoms) = v.footprint_atoms(&rec.footprint) else {
            panic!("fp atoms");
        };
        let sum: u64 = atoms.iter().map(|&(_, _, a)| u64::from(a)).sum();
        match rec.footprint.granularity {
            FootprintGranularity::ExactFaces { .. } => {
                assert_eq!(sum, 4_000_000);
                saw_exact = true;
            }
            FootprintGranularity::ConservativeEnvelope { area_slack_cm2, .. } => {
                assert_eq!(area_slack_cm2, 50_000);
                assert_eq!(sum, 5_000_000);
                saw_env = true;
            }
        }
        let mut foreign = rec.footprint;
        foreign.landbase = LandbaseId(Digest32([0xFE; 32]));
        assert_eq!(
            v.footprint_atoms(&foreign),
            Known::Unknown(UnknownWhy::NoEvidence)
        );
    }
    assert!(saw_exact && saw_env);

    let Known::Is(exts) = v.external_openings() else {
        panic!("ext");
    };
    assert_eq!(exts[0].footprint.landbase, v.landbase_id());
    let Known::Is(e_atoms) = v.footprint_atoms(&exts[0].footprint) else {
        panic!("ext atoms");
    };
    let e_sum: i128 = e_atoms.iter().map(|&(_, _, a)| i128::from(a)).sum();
    assert_eq!(e_sum, exts[0].area.mantissa);
}

#[test]
fn opening_time_knownness_survives_projection() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let Known::Is(ops) = v.openings(UnitRef::Stand(sid("S1"))) else {
        panic!("ops");
    };
    assert!(ops.iter().any(|r| {
        r.kind == OpeningKind::VerifiedClearcut
            && r.opened_at == Known::Is(opened_at_from(DateSource::LcmsYear(2010)))
    }));
    assert!(ops.iter().any(|r| {
        r.kind == OpeningKind::LcmsFastLossInferred
            && r.opened_at == Known::Unknown(UnknownWhy::Unrecorded)
    }));
    let Known::Is(exts) = v.external_openings() else {
        panic!("ext");
    };
    assert_eq!(exts[0].opened_at, Known::Unknown(UnknownWhy::Unrecorded));
    assert_eq!(exts[0].kind, OpeningKind::LcmsFastLossInferred);
}

#[test]
fn support_atoms_matches_coverage() {
    let (lb, _) = load_view_min(false, true);
    let id = *lb.id();
    for name in ["S1", "S2", "S_ISO", "S_STEEP", "S_UNK"] {
        let s = sid(name);
        let Known::Is(atoms) =
            SupportAtoms::atoms(&lb, id, &SpatialSupport::Stand(s.clone()), &TemporalSupport::Atemporal)
        else {
            panic!("atoms {name}");
        };
        let sum: i128 = atoms.iter().map(|&(_, _, a)| i128::from(a)).sum();
        let Known::Is(ag) = LandbaseView::area_gis(&lb, UnitRef::Stand(s)) else {
            panic!("ag {name}");
        };
        assert_eq!(sum, ag.area.mantissa);
    }
    // Harvest unit union atoms.
    let Known::Is(u2_atoms) =
        SupportAtoms::atoms(&lb, id, &SpatialSupport::Unit(UnitId(2)), &TemporalSupport::Atemporal)
    else {
        panic!("u2 atoms");
    };
    assert_eq!(
        u2_atoms.iter().map(|&(_, _, a)| u64::from(a)).sum::<u64>(),
        18_000_000
    );
    // Foreign LandbaseId, FuzzedPoint, County -> Unknown(NoEvidence).
    let foreign = LandbaseId(Digest32([0xEE; 32]));
    assert_eq!(
        SupportAtoms::atoms(
            &lb,
            foreign,
            &SpatialSupport::Stand(sid("S1")),
            &TemporalSupport::Atemporal,
        ),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    let fp = SpatialSupport::FuzzedPoint(
        FuzzedPoint::new(CoarseSupport::County(Fips::new("48403").unwrap()), None, 1609, 0)
            .unwrap(),
    );
    assert_eq!(
        SupportAtoms::atoms(&lb, id, &fp, &TemporalSupport::Atemporal),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        SupportAtoms::atoms(
            &lb,
            id,
            &SpatialSupport::County(Fips::new("48403").unwrap()),
            &TemporalSupport::Atemporal,
        ),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn amendment_proof_conformance() {
    let (lb, _) = load_view_min(false, true);
    let id = *lb.id();
    let other = LandbaseId(Digest32([0xDD; 32]));
    let s1_sup = SpatialSupport::Stand(sid("S1"));
    for name in ["S1", "S2", "S_ISO", "S_STEEP", "S_UNK"] {
        let sup = SpatialSupport::Stand(sid(name));
        assert_eq!(AmendmentProof::unchanged(&lb, id, id, &sup), Known::Is(true));
        assert_eq!(
            AmendmentProof::unchanged(&lb, id, other, &sup),
            Known::Unknown(UnknownWhy::NoEvidence)
        );
    }
    // BD-043 caller mixing two LandbaseIds with no amendment proof refuses REF_119.
    let bases = BasisSet::from([BasisTag::OvenDry]);
    let m = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("m.v1").unwrap(),
        bases.clone(),
    )
    .unwrap();
    let add = Additivity::Extensive { by: ExtBy::Mass };
    let ev = EvidenceClass::Derived;
    let sup_a = Support {
        landbase: Some(id),
        space: s1_sup.clone(),
        time: TemporalSupport::Atemporal,
        cluster: None,
    };
    let sup_b = Support {
        landbase: Some(other),
        space: s1_sup,
        time: TemporalSupport::Atemporal,
        cluster: None,
    };
    let ops = [
        Operand {
            support: &sup_a,
            additivity: &add,
            measurand: &m,
            unit: MeasUnit(1),
            bases: &bases,
            evidence: &ev,
        },
        Operand {
            support: &sup_b,
            additivity: &add,
            measurand: &m,
            unit: MeasUnit(1),
            bases: &bases,
            evidence: &ev,
        },
    ];
    let (refusal, _) = support_check(&ops, SupportOp::Join, None, &lb, Some(&lb)).unwrap_err();
    assert_eq!(refusal.code(), REF_119);

    // BD-140 trailer-backed AmendmentProof cases (B3D-WP-04-49): merging S1+S2 in Sim yields an
    // amended Landbase whose trailer marks untouched stands Is(true), merged/removed stands
    // Is(false), and any unrelated pair Unknown(NoEvidence).
    let amended = fforest_landbase::apply(
        &lb,
        &[fforest_landbase::AmendOp::MergeStands(vec![
            sid("S1"),
            sid("S2"),
        ])],
        &[],
        None,
        &sim_world(),
    )
    .expect("apply MergeStands([S1, S2]) on view_min");
    let amended_lb = load(&amended.sealed.bytes, &amended.sealed.id).expect("load amended");
    let aid = *amended_lb.id();
    assert_eq!(
        AmendmentProof::unchanged(&amended_lb, id, aid, &SpatialSupport::Stand(sid("S_ISO"))),
        Known::Is(true)
    );
    assert_eq!(
        AmendmentProof::unchanged(&amended_lb, id, aid, &SpatialSupport::Stand(sid("S1"))),
        Known::Is(false)
    );
    assert_eq!(
        AmendmentProof::unchanged(&amended_lb, id, aid, &SpatialSupport::Stand(sid("S2"))),
        Known::Is(false)
    );
    assert_eq!(
        AmendmentProof::unchanged(&amended_lb, id, aid, &SpatialSupport::Stand(sid("S_REMOVED"))),
        Known::Is(false)
    );
    assert_eq!(
        AmendmentProof::unchanged(&amended_lb, id, other, &SpatialSupport::Stand(sid("S_ISO"))),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn fuzzed_point_resolution_refused_120() {
    let (lb, _) = load_view_min(false, true);
    let fp = SpatialSupport::FuzzedPoint(
        FuzzedPoint::new(CoarseSupport::County(Fips::new("48403").unwrap()), None, 1609, 0)
            .unwrap(),
    );
    let err = LandbaseView::resolve_support(&lb, &fp).unwrap_err();
    assert_eq!(err.code(), REF_120);
    assert_eq!(err.exit(), ExitCode(3));
}

#[test]
fn resolve_support_unknown_atoms_102() {
    let (lb, _) = load_view_min(false, true);
    let err = LandbaseView::resolve_support(&lb, &SpatialSupport::Stand(sid("ABSENT"))).unwrap_err();
    assert_eq!(err.code(), REF_102);
    let err_county = LandbaseView::resolve_support(
        &lb,
        &SpatialSupport::County(Fips::new("48403").unwrap()),
    )
    .unwrap_err();
    assert_eq!(err_county.code(), REF_102);
}

#[test]
fn route_gap_known_unavailable() {
    let (lb, _) = load_view_min(false, true);
    let mill1 = MarketNodeId::new("MILL-1").unwrap();
    let mill2 = MarketNodeId::new("MILL-2").unwrap();
    assert!(matches!(
        lb.route(UnitId(0), mill1.clone(), 7),
        Known::Is(RouteRead::Gap(RouteGap {
            reason: RouteGapReason::Closed,
            ..
        }))
    ));
    assert!(matches!(
        lb.route(UnitId(0), mill2, 1),
        Known::Is(RouteRead::Gap(RouteGap {
            reason: RouteGapReason::Unattached,
            ..
        }))
    ));
    let (lb_nonet, _) = load_view_min(false, false);
    assert_eq!(
        lb_nonet.route(UnitId(0), mill1, 1),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn landbase_summary_typed_only() {
    let (lb_ora, _) = load_view_min(true, true);
    let sum = lb_ora.summary(None, None);
    assert_eq!(sum.landbase_id, *lb_ora.id());
    assert_eq!(
        sum.evidence_class,
        EvidenceClass::Transferred {
            aoa: aoa_for_landbase(lb_ora.id()),
        }
    );
    assert_eq!(sum.vintages.len(), 1);
    assert_eq!(sum.vintages[0].1.year, 2025);
    assert_eq!(sum.unknown, lb_ora.unknown_counts().0);
    // S_UNK (explicit Unknown row) + EXT-000001 (in coverage, absent from knownness).
    assert_eq!(sum.unknown.terrain, 2);
    assert!(sum.rows.is_empty());

    let val = canonical::decode(&sum.p8_bytes()).unwrap();
    let Value::Object(map) = &val else {
        panic!("expected P-8 object");
    };
    assert_eq!(map.len(), 8);
    // No Float values anywhere inside canonical summary JSON.
    fn assert_no_float(v: &Value) {
        match v {
            Value::Float(_) => panic!("untyped float in LandbaseSummary"),
            Value::Array(a) => a.iter().for_each(assert_no_float),
            Value::Object(m) => m.iter().for_each(|(_, x)| assert_no_float(x)),
            _ => {}
        }
    }
    assert_no_float(&val);
}

#[test]
fn landbase_row_typed_values() {
    let (lb, _) = load_view_min(false, true);
    let u1 = UnitRef::Stand(sid("S1"));
    let Known::Is(claim) = lb.area_gis_claim(u1.clone(), sim_world(), origin(), Label::public())
    else {
        panic!("claim");
    };
    let card = render_card(&claim);
    let row_area = LandbaseRow::Area {
        area_gis: Known::Is(card.clone()),
    };
    let row_cov = LandbaseRow::from_coverage(&Coverage {
        cell: cell(0),
        unit: u1.clone(),
        area_cm2: 9_000_000,
    });
    assert_eq!(
        row_cov,
        LandbaseRow::Coverage {
            unit: u1.clone(),
            cell: cell(0),
            area: ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE),
        }
    );
    let row_terr = LandbaseRow::from_terrain(&UnitTerrain {
        unit: u1.clone(),
        slope_p50_permille: 200,
        slope_p90_permille: 350,
        class: TerrainClass::Ground,
        source: TerrainSource::Dem10Sparse,
    });
    assert_eq!(
        row_terr,
        LandbaseRow::Terrain {
            unit: u1.clone(),
            slope_p50: Ratio::new(1, 5).unwrap(),
            slope_p90: Ratio::new(7, 20).unwrap(),
            class: TerrainClass::Ground,
            source: TerrainSource::Dem10Sparse,
        }
    );
    let row_adj = LandbaseRow::from_adjacency(&Adjacency {
        a: u1.clone(),
        b: UnitRef::Stand(sid("S2")),
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
    });
    assert_eq!(
        row_adj,
        LandbaseRow::Adjacency {
            a: u1.clone(),
            b: UnitRef::Stand(sid("S2")),
            shared_edge: ExactQty::new(30_000, 3, UNIT_METRE),
            corner_contact: false,
            gap: ExactQty::new(0, 3, UNIT_METRE),
            bearing: Some(Ratio::new(1, 4).unwrap()),
        }
    );
    let row_adj_enc = LandbaseRow::from_adjacency(&Adjacency {
        a: u1.clone(),
        b: UnitRef::Stand(sid("S2")),
        shared_edge_mm: 120_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: None,
    });
    assert!(matches!(row_adj_enc, LandbaseRow::Adjacency { bearing: None, .. }));

    // Coverage inspect rows start with Area carrying area_gis_claim's ClaimCard.
    let mut sum = lb.summary(None, None);
    sum.rows = vec![
        row_area,
        row_cov,
        row_terr,
        row_adj,
        LandbaseRow::from_opening(&lb.tables().openings[0]),
    ];
    let p8 = String::from_utf8(sum.p8_bytes()).unwrap();
    assert!(!p8.contains("area_slack_cm2"), "Opening row must omit FootprintRef slack");
    assert!(p8.contains(&card.id().0.to_hex()));
}

#[test]
fn view_never_defaults() {
    let (lb, _) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).unwrap();
    let sim = sim_world();
    for i in 0..500u32 {
        let r = philox4x32_10([i, 0, 0, 0], [0xBD13_2001, 0x7777_8888]);
        let absent_s = sid(&format!("ABS-{i}-{}", r[0]));
        let absent_u = UnitRef::Stand(absent_s.clone());
        let absent_c = CellId {
            tile: TileId {
                y: 1 + (r[1] % 100) as i32,
                x: 1 + (r[2] % 100) as i32,
            },
            row: (r[3] % 16) as u16,
            col: ((r[3] >> 8) % 16) as u16,
        };
        let absent_f = FaceId::new(absent_c, 0).unwrap();
        let absent_hu = UnitId(100 + i);
        let absent_m = MarketNodeId::new(format!("M-ABS-{i}")).unwrap();

        assert!(matches!(v.coverage(absent_u.clone()), Known::Unknown(_)));
        assert!(matches!(v.atoms(absent_c), Known::Unknown(_)));
        assert!(matches!(v.area_gis(absent_u.clone()), Known::Unknown(_)));
        assert!(matches!(v.cell_terrain(absent_c), Known::Unknown(_)));
        assert!(matches!(v.unit_terrain(absent_u.clone()), Known::Unknown(_)));
        assert!(matches!(v.terrain_class(absent_u.clone(), &sim, None), Known::Unknown(_)));
        assert!(matches!(v.stand_site(absent_s.clone()), Known::Unknown(_)));
        assert!(matches!(v.harvest_unit(absent_hu), Known::Unknown(_)));
        assert!(matches!(v.harvest_unit_class(absent_hu, &sim, None), Known::Unknown(_)));
        assert!(matches!(v.stand_footprint(absent_s.clone()), Known::Unknown(_)));
        assert!(matches!(v.fvs_sn_eco_unit(absent_s, &xwalk, &sim), Known::Unknown(_)));
        assert!(matches!(v.adjacency(absent_u.clone()), Known::Unknown(_)));
        assert!(matches!(v.face_incidence(absent_f), Known::Unknown(_)));
        assert!(matches!(v.openings(absent_u), Known::Unknown(_)));
        assert!(matches!(v.market_attach(absent_m.clone()), Known::Unknown(_)));
        assert!(matches!(v.route(absent_hu, absent_m, 1), Known::Unknown(_)));
    }
}

#[test]
fn view_producer_blind() {
    let (lb_geo, _) = load_view_min(false, true);
    let (lb_ora, _) = load_view_min(true, true);
    let vg: &dyn LandbaseView = &lb_geo;
    let vo: &dyn LandbaseView = &lb_ora;
    let sim = sim_world();
    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).unwrap();

    for name in ["S1", "S2", "S_ISO", "S_STEEP", "S_UNK"] {
        let s = sid(name);
        let u = UnitRef::Stand(s.clone());
        assert_eq!(vg.knownness(u.clone()), vo.knownness(u.clone()));
        assert_eq!(vg.coverage(u.clone()), vo.coverage(u.clone()));
        assert_eq!(vg.unit_terrain(u.clone()), vo.unit_terrain(u.clone()));
        assert_eq!(
            vg.terrain_class(u.clone(), &sim, None),
            vo.terrain_class(u.clone(), &sim, None)
        );
        assert_eq!(vg.stand_site(s.clone()), vo.stand_site(s.clone()));
        assert_eq!(vg.adjacency(u.clone()), vo.adjacency(u.clone()));
        let Known::Is(ag_g) = vg.area_gis(u.clone()) else {
            panic!("ag_g");
        };
        let Known::Is(ag_o) = vo.area_gis(u) else {
            panic!("ag_o");
        };
        assert_eq!(ag_g.area, ag_o.area);
        assert_eq!(ag_g.bound, ag_o.bound);
        assert_eq!(ag_g.class, EvidenceClass::Derived);
        assert!(matches!(ag_o.class, EvidenceClass::Transferred { .. }));
    }
    // Admitted eco unit carries producer's coverage class; Sim default stays Assumed on both.
    assert_eq!(
        vg.fvs_sn_eco_unit(sid("S2"), &xwalk, &sim),
        vo.fvs_sn_eco_unit(sid("S2"), &xwalk, &sim)
    );
    let mill1 = MarketNodeId::new("MILL-1").unwrap();
    assert_eq!(vg.route(UnitId(0), mill1.clone(), 1), vo.route(UnitId(0), mill1, 1));
    assert_eq!(vg.atoms(cell(0)), vo.atoms(cell(0)));
    assert_eq!(vg.cell_terrain(cell(0)), vo.cell_terrain(cell(0)));
    assert_eq!(
        vg.face_incidence(FaceId::new(cell(0), 0).unwrap()),
        vo.face_incidence(FaceId::new(cell(0), 0).unwrap())
    );
    assert_eq!(
        lb_geo.route_provenance(fforest_core::ids::ProvenanceRef(Digest32([0xC1; 32]))).unwrap().evidence,
        EvidenceClass::Derived
    );
    assert!(matches!(
        lb_ora.route_provenance(fforest_core::ids::ProvenanceRef(Digest32([0xC1; 32]))).unwrap().evidence,
        EvidenceClass::Transferred { .. }
    ));
    let _ = tile0();
}

#[test]
#[ignore = "needs promoted MVC-0 Landbase"]
fn mvc0_landbase_view_conformance() {
    // B3D-WP-04-47: fail loudly when the promoted MVC-0 artifact is absent; never skip.
    // Path stays strictly literal over CARGO_MANIFEST_DIR per xtask check-caps (B3D-WP-00-33).
    let expected_hex = std::env::var("FFOREST_MVC0_LANDBASE_ID")
        .expect("FFOREST_MVC0_LANDBASE_ID must supply the pinned 64-hex MVC-0 LandbaseId");
    let expected = LandbaseId(
        Digest32::from_hex_full(expected_hex.trim()).expect("valid 64-hex LandbaseId"),
    );
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/mvc0_promoted.lb1"
    ))
    .unwrap_or_else(|e| {
        panic!("promoted MVC-0 Landbase missing at tests/fixtures/mvc0_promoted.lb1: {e}")
    });
    let lb = load(&bytes, &expected).expect("promoted MVC-0 Landbase failed load()");
    let v: &dyn LandbaseView = &lb;
    let stands = lb.tables().areas.len();
    let openings = lb.tables().openings.len();
    let exact_fp = lb
        .tables()
        .openings
        .iter()
        .filter(|r| matches!(r.footprint.granularity, FootprintGranularity::ExactFaces { .. }))
        .count();
    let env_fp = openings - exact_fp;
    assert_eq!(v.landbase_id(), expected);
    eprintln!(
        "mvc0_counts: areas={stands} openings={openings} exact_fp={exact_fp} envelope_fp={env_fp} routes={} route_gaps={}",
        lb.tables().routes.len(),
        lb.tables().route_gaps.len()
    );
    for row in &lb.tables().areas {
        let Known::Is(cov) = v.coverage(row.unit.clone()) else {
            panic!("MVC-0 area unit missing coverage: {:?}", row.unit);
        };
        let sum: i128 = cov.iter().map(|c| i128::from(c.area_cm2)).sum();
        assert_eq!(sum, row.area.area.mantissa);
    }
    for op in &lb.tables().openings {
        assert_eq!(op.footprint.landbase, expected);
        assert!(matches!(v.footprint_atoms(&op.footprint), Known::Is(_)));
    }
}
