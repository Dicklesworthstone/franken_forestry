//! Integration conformance tests for §13.4 coordinate-free Landbase DTOs (`BD-120`,
//! `B3D-WP-04-01`, `-02`, `-03`, `-04`, `-13`, `-21`, `-25`, `-73`, `B3D-FINAL-04`) and
//! `manifest::require_certifiable` (`BD-130`, `B3D-WP-04-44`).

use std::collections::BTreeSet;

use fforest_core::canonical;
use fforest_core::data_contract::{EcoUnitCode, FvsSnEcoUnit, LicenceTier};
use fforest_core::ids::{
    AoaId, CellId, Digest32, EdgeId, EvidenceRef, ExternalOpeningId, FootprintGranularity,
    FootprintRef, LandbaseId, MarketNodeId, NodeId, ParcelId, ProvenanceRef, Sha256, SmzId,
    SoilComponentId, SourceRef, StandId, TileId, UnitId,
};
use fforest_core::refusal::REF_259;
use fforest_core::time::{ForestTime, SeasonMask};
use fforest_core::units::{
    EvidenceClass, ExactQty, Known, MeasUnit, Ratio, RuleEditionId, UnknownWhy,
};
use fforest_landbase::{
    Adjacency, AgentCode, AmendOp, AmendmentFaceMap, AreaGis, CellTerrain, Coverage, CoverageAtom,
    CrsCode, DistanceBasis, ExternalOpening, FaceId, FaceIncidence, HarvestUnit, LandbaseAmendment,
    LandbaseManifest, LandbaseTypeError, LandbaseView, LocalMetricSpec, MarketAttach, NetworkEdge,
    OpeningKind, OpeningRecord, Producer, ResolutionCertificate, RoadClass, RouteClaim,
    SourceInput, StandSite, TRANSFERRED_ORACLE_LABEL, TerrainClass, TerrainSource, UNIT_METRE,
    UNIT_SQUARE_METRE, UnitRef, UnitTerrain, VerticalRef, Vintage, require_certifiable,
    require_certifiable_with_id,
};

fn sample_tile() -> TileId {
    TileId { y: 1, x: -2 }
}

fn sample_cell() -> CellId {
    CellId {
        tile: sample_tile(),
        row: 3,
        col: 4,
    }
}

fn sample_footprint(lb: LandbaseId) -> FootprintRef {
    FootprintRef {
        landbase: lb,
        atoms: Digest32([0xAA; 32]),
        granularity: FootprintGranularity::ExactFaces {
            faces: Digest32([0xBB; 32]),
        },
    }
}

fn sample_manifest(producer: Producer) -> LandbaseManifest {
    LandbaseManifest {
        crs: CrsCode("EPSG:5070".to_owned()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "metre".to_owned(),
            epoch: Some("2010.0".to_owned()),
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 250,
            max_tile_convergence_var_ddeg: 2,
            slope_err_permille: 12,
        },
        cell_m: 30,
        tile_cells: 1024,
        terrain_subgrid_m: Some(10),
        convergence: vec![(sample_tile(), -1250)],
        inputs: vec![SourceInput {
            source: SourceRef(Digest32([0x01; 32])),
            sha256: Sha256([0x02; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2026,
                edition: "2026-01".to_owned(),
            },
        }],
        producer,
        grid_origin_mm: [0, 0],
        transforms: vec![Digest32([0x03; 32])],
        tolerances: [10, 5, 500, 250],
        horizon_start: ForestTime::from_micros(1_800_000_000_000_000),
    }
}

fn assert_landbase_view_object_safe(lb: &fforest_landbase::Landbase) -> &dyn LandbaseView {
    lb
}

#[test]
fn all_section_13_4_types_compile() {
    let lb = LandbaseId(Digest32([0x10; 32]));
    let m = sample_manifest(Producer::FforestGeo {
        version: "0.1.0".to_owned(),
    });
    assert_eq!(m.clone(), m);
    let m_oracle = sample_manifest(Producer::ExternalOracle {
        tool: "gdal".to_owned(),
        version: "3.9.2".to_owned(),
    });
    assert_ne!(m, m_oracle);

    let stand = StandId::new("stand-1").unwrap();
    let parcel = ParcelId::new("parcel-1").unwrap();
    let smz = SmzId::new("smz-1").unwrap();
    let soil = SoilComponentId::new("soil-1").unwrap();
    let edge = EdgeId::new("edge-1").unwrap();
    let ext_id = ExternalOpeningId::new("ext-1").unwrap();

    let units = [
        UnitRef::Stand(stand.clone()),
        UnitRef::Parcel(parcel),
        UnitRef::Smz(smz),
        UnitRef::Soil(soil),
        UnitRef::Road(edge.clone()),
        UnitRef::ExternalOpening(ext_id.clone()),
    ];
    assert_eq!(units.len(), 6);

    let cell = sample_cell();
    let atom = CoverageAtom {
        cell,
        idx: 0,
        slots: [1, 0, 0, 0, 0, 0],
        area_cm2: 9_000_000,
    };
    assert_eq!(atom.clone(), atom);

    let cov = Coverage {
        cell,
        unit: units[0].clone(),
        area_cm2: 9_000_000,
    };
    assert_eq!(cov.clone(), cov);

    let ct = CellTerrain::new(cell, 1250, 150, Some(900)).unwrap();
    assert_eq!(ct.clone(), ct);

    let ut = UnitTerrain {
        unit: units[0].clone(),
        slope_p50_permille: 120,
        slope_p90_permille: 240,
        class: TerrainClass::Ground,
        source: TerrainSource::Dem30,
    };
    assert_eq!(ut.clone(), ut);

    let classes = [
        TerrainClass::Ground,
        TerrainClass::GroundSteep,
        TerrainClass::CableCandidate,
        TerrainClass::Unknown,
    ];
    assert_eq!(classes.len(), 4);

    let sources = [
        TerrainSource::Dem30,
        TerrainSource::Dem10Sparse,
        TerrainSource::NativeFine { res_dm: 10 },
    ];
    assert_eq!(sources.len(), 3);

    let cert = ResolutionCertificate {
        process: "terrain.slope".to_owned(),
        source_product: "3dep.30m".to_owned(),
        native_support_dm: 300,
        analysis_cell_m: 30,
        positional_err_mm: 500,
        aggregation_err: Ratio::new(1, 100).unwrap(),
        decision_sensitive: true,
    };
    assert_eq!(cert.clone(), cert);

    let site = StandSite {
        stand: stand.clone(),
        slope_permille: 120,
        slope_cos_aspect_permille: 85,
        slope_sin_aspect_permille: -85,
        aspect_ddeg: Some(3150),
        eco_unit: Known::Is(EcoUnitCode("232Fb".to_owned())),
        elev_dm: 1100,
    };
    assert_eq!(site.clone(), site);

    let adj = Adjacency::new(units[0].clone(), units[1].clone(), 30_000, false, 0, Some(1800))
        .unwrap();
    assert_eq!(adj.clone(), adj);

    let f0 = FaceId::new(cell, 0).unwrap();
    let f1 = FaceId::new(cell, 1).unwrap();
    let fi = FaceIncidence::new(
        f0,
        f1,
        15_000,
        true,
        0,
        None,
        RuleEditionId("wedge-txla-assumed-v1".to_owned()),
    )
    .unwrap();
    assert_eq!(fi.clone(), fi);

    let fp = sample_footprint(lb);
    let kinds = [
        OpeningKind::VerifiedClearcut,
        OpeningKind::VerifiedPartialCut,
        OpeningKind::VerifiedSalvage,
        OpeningKind::NaturalDisturbance {
            agent: AgentCode("SPB".to_owned()),
        },
        OpeningKind::LcmsFastLossInferred,
        OpeningKind::LandfireDisturbanceInferred,
    ];
    assert_eq!(kinds.len(), 6);

    let open_rec = OpeningRecord {
        unit: units[0].clone(),
        footprint: fp,
        opened_at: Known::Is(ForestTime::from_micros(1_700_000_000_000_000)),
        kind: kinds[0].clone(),
        evidence: EvidenceRef {
            digest: Digest32([0xCC; 32]),
        },
    };
    assert_eq!(open_rec.clone(), open_rec);

    let ext_open = ExternalOpening::new(
        ext_id,
        fp,
        ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE),
        Known::Unknown(UnknownWhy::Unrecorded),
        OpeningKind::LcmsFastLossInferred,
    )
    .unwrap();
    assert_eq!(ext_open.clone(), ext_open);

    let net_edge = NetworkEdge {
        id: edge,
        from: NodeId::new("n0").unwrap(),
        to: NodeId::new("n1").unwrap(),
        length_mm: 250_000,
        distance_basis: DistanceBasis::GeodesicEllipsoid,
        class: RoadClass::Paved,
        grade_permille: 40,
        season: SeasonMask(0x0FFF),
    };
    assert_eq!(net_edge.clone(), net_edge);

    let attach = MarketAttach {
        node: MarketNodeId::new("mill-1").unwrap(),
        at: NodeId::new("n1").unwrap(),
    };
    assert_eq!(attach.clone(), attach);

    let route = RouteClaim::new(
        UnitId(7),
        MarketNodeId::new("mill-1").unwrap(),
        ExactQty::new(250_000, 3, UNIT_METRE),
        DistanceBasis::ProjectedGrid {
            max_scale_err_ppm: 100,
        },
        vec![(RoadClass::Paved, ExactQty::new(250_000, 3, UNIT_METRE))],
        SeasonMask(0x0FFF),
        ProvenanceRef(Digest32([0xDD; 32])),
    )
    .unwrap();
    assert_eq!(route.clone(), route);

    let area = AreaGis::new(
        ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE),
        ExactQty::new(9_001, 4, UNIT_SQUARE_METRE),
        EvidenceClass::Derived,
    )
    .unwrap();
    let hu = HarvestUnit {
        id: UnitId(7),
        stands: vec![stand.clone()],
        area,
    };
    assert_eq!(hu.clone(), hu);

    let ops = vec![
        AmendOp::SplitStand {
            stand: stand.clone(),
            by: SourceRef(Digest32([0x21; 32])),
        },
        AmendOp::MergeStands(vec![stand.clone()]),
        AmendOp::AddOpening(open_rec),
        AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(stand),
            kind: OpeningKind::VerifiedSalvage,
            evidence: EvidenceRef {
                digest: Digest32([0x22; 32]),
            },
        },
        AmendOp::RefineFace {
            face: f0,
            by: SourceRef(Digest32([0x23; 32])),
            map: AmendmentFaceMap {
                parent: f0,
                children: vec![f1],
            },
        },
        AmendOp::AddTerrainTile(sample_tile()),
        AmendOp::ReplaceSource(m.inputs[0].clone()),
    ];
    let amend = LandbaseAmendment {
        base: lb,
        ops,
        result: LandbaseId(Digest32([0x99; 32])),
    };
    assert_eq!(amend.clone(), amend);

    // Frozen object-safe LandbaseView trait compiles at crate root and is implemented by Landbase.
    let _: fn(&fforest_landbase::Landbase) -> &dyn LandbaseView = assert_landbase_view_object_safe;
}

#[test]
fn module_map_paths() {
    let _: fn(fforest_landbase::manifest::LandbaseManifest) -> LandbaseManifest = |x| x;
    let _: fn(fforest_landbase::manifest::Producer) -> Producer = |x| x;
    let _: fn(fforest_landbase::manifest::CrsCode) -> CrsCode = |x| x;
    let _: fn(fforest_landbase::manifest::VerticalRef) -> VerticalRef = |x| x;
    let _: fn(fforest_landbase::manifest::LocalMetricSpec) -> LocalMetricSpec = |x| x;
    let _: fn(fforest_landbase::manifest::SourceInput) -> SourceInput = |x| x;
    let _: fn(fforest_landbase::manifest::Vintage) -> Vintage = |x| x;
    let _: fn(fforest_landbase::coverage::AreaGis) -> AreaGis = |x| x;
    let _: fn(fforest_landbase::coverage::HarvestUnit) -> HarvestUnit = |x| x;
    let _: fn(fforest_landbase::coverage::Adjacency) -> Adjacency = |x| x;
    let _: fn(fforest_landbase::coverage::FaceIncidence) -> FaceIncidence = |x| x;
    let _: fn(fforest_landbase::coverage::OpeningRecord) -> OpeningRecord = |x| x;
    let _: fn(fforest_landbase::coverage::ExternalOpening) -> ExternalOpening = |x| x;
    let _: fn(fforest_landbase::coverage::AgentCode) -> AgentCode = |x| x;
    let _: fn(fforest_landbase::terrain::StandSite) -> StandSite = |x| x;
    let _: fn(fforest_landbase::terrain::CellTerrain) -> CellTerrain = |x| x;
    let _: fn(fforest_landbase::terrain::UnitTerrain) -> UnitTerrain = |x| x;
    let _: fn(fforest_landbase::terrain::ResolutionCertificate) -> ResolutionCertificate = |x| x;
    let _: fn(fforest_landbase::network::RouteClaim) -> RouteClaim = |x| x;
    let _: fn(fforest_landbase::network::RoadClass) -> RoadClass = |x| x;
    let _: fn(fforest_landbase::amend::AmendOp) -> AmendOp = |x| x;
    let _: fn(fforest_landbase::amend::LandbaseAmendment) -> LandbaseAmendment = |x| x;
    let _: fn(fforest_landbase::amend::AmendmentFaceMap) -> AmendmentFaceMap = |x| x;

    // Verify src/lib.rs declares exactly the five B3D-WP-04-01 pub modules.
    let lib_src = include_str!("../src/lib.rs");
    let mods: BTreeSet<&str> = lib_src
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub mod "))
        .filter_map(|rest| rest.strip_suffix(';'))
        .collect();
    assert_eq!(
        mods,
        BTreeSet::from(["amend", "coverage", "manifest", "network", "terrain"])
    );
}

#[test]
fn exact_qty_fields() {
    let lb = LandbaseId(Digest32([0x01; 32]));
    let fp = sample_footprint(lb);
    let id = ExternalOpeningId::new("ext-2").unwrap();

    // ExternalOpening.area: m² scale 4 OK; scale 3 rejected.
    assert!(
        ExternalOpening::new(
            id.clone(),
            fp,
            ExactQty::new(100, 4, UNIT_SQUARE_METRE),
            Known::Unknown(UnknownWhy::NoEvidence),
            OpeningKind::LcmsFastLossInferred,
        )
        .is_ok()
    );
    assert!(matches!(
        ExternalOpening::new(
            id,
            fp,
            ExactQty::new(100, 3, UNIT_SQUARE_METRE),
            Known::Unknown(UnknownWhy::NoEvidence),
            OpeningKind::LcmsFastLossInferred,
        ),
        Err(LandbaseTypeError::InvalidExactQty { .. })
    ));

    // RouteClaim.distance & class_mix: m scale 3 OK; m² rejected.
    let ok_dist = ExactQty::new(1_000, 3, UNIT_METRE);
    let bad_dist = ExactQty::new(1_000, 3, UNIT_SQUARE_METRE);
    assert!(
        RouteClaim::new(
            UnitId(1),
            MarketNodeId::new("m1").unwrap(),
            ok_dist,
            DistanceBasis::LocalTangentGround,
            vec![(RoadClass::Native, ok_dist)],
            SeasonMask(0x0FFF),
            ProvenanceRef(Digest32([0x02; 32])),
        )
        .is_ok()
    );
    assert!(matches!(
        RouteClaim::new(
            UnitId(1),
            MarketNodeId::new("m1").unwrap(),
            bad_dist,
            DistanceBasis::LocalTangentGround,
            vec![(RoadClass::Native, ok_dist)],
            SeasonMask(0x0FFF),
            ProvenanceRef(Digest32([0x02; 32])),
        ),
        Err(LandbaseTypeError::InvalidExactQty { .. })
    ));
    assert!(matches!(
        RouteClaim::new(
            UnitId(1),
            MarketNodeId::new("m1").unwrap(),
            ok_dist,
            DistanceBasis::LocalTangentGround,
            vec![(RoadClass::Native, ExactQty::new(1_000, 2, UNIT_METRE))],
            SeasonMask(0x0FFF),
            ProvenanceRef(Digest32([0x02; 32])),
        ),
        Err(LandbaseTypeError::InvalidExactQty { .. })
    ));

    // AreaGis requires m² scale 4 on both area and bound.
    let bad_area = AreaGis::new(
        ExactQty::new(10, 4, MeasUnit(5)),
        ExactQty::new(1, 4, UNIT_SQUARE_METRE),
        EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0x0A; 32])),
        },
    );
    assert!(matches!(bad_area, Err(LandbaseTypeError::InvalidExactQty { .. })));
}

#[test]
fn bearing_option() {
    let u1 = UnitRef::Stand(StandId::new("s1").unwrap());
    let u2 = UnitRef::Stand(StandId::new("s2").unwrap());
    assert!(Adjacency::new(u1.clone(), u2.clone(), 10, false, 0, None).is_ok());
    assert!(Adjacency::new(u1.clone(), u2.clone(), 10, false, 0, Some(3599)).is_ok());
    assert_eq!(
        Adjacency::new(u1.clone(), u2, 10, false, 0, Some(3600)),
        Err(LandbaseTypeError::AngleOutOfRange(3600))
    );
    assert_eq!(
        Adjacency::new(u1.clone(), u1, 10, false, 0, None),
        Err(LandbaseTypeError::SelfAdjacency)
    );

    let ed = RuleEditionId("ed-1".to_owned());
    assert!(FaceIncidence::new(FaceId(1), FaceId(2), 10, false, 0, None, ed.clone()).is_ok());
    assert!(FaceIncidence::new(FaceId(1), FaceId(2), 10, false, 0, Some(3599), ed.clone()).is_ok());
    assert_eq!(
        FaceIncidence::new(FaceId(1), FaceId(2), 10, false, 0, Some(3600), ed.clone()),
        Err(LandbaseTypeError::AngleOutOfRange(3600))
    );
    assert_eq!(
        FaceIncidence::new(FaceId(1), FaceId(1), 10, false, 0, None, ed),
        Err(LandbaseTypeError::SelfAdjacency)
    );
}

#[test]
fn s0_handles_are_core_types() {
    fn takes_core_cell(c: fforest_core::ids::CellId) -> fforest_core::ids::TileId {
        c.tile
    }
    fn takes_eco(e: fforest_core::data_contract::EcoUnitCode) -> String {
        e.0
    }
    fn takes_fvs_eco(e: fforest_core::data_contract::FvsSnEcoUnit) -> String {
        e.0
    }
    let atom = CoverageAtom {
        cell: sample_cell(),
        idx: 0,
        slots: [0; 6],
        area_cm2: 9_000_000,
    };
    assert_eq!(takes_core_cell(atom.cell), sample_tile());
    assert_eq!(takes_eco(EcoUnitCode("232Fb".to_owned())), "232Fb");
    assert_eq!(takes_fvs_eco(FvsSnEcoUnit("232".to_owned())), "232");
}

#[test]
fn opening_dtos_carry_footprint_and_known_time() {
    let lb = LandbaseId(Digest32([0x33; 32]));
    let fp = sample_footprint(lb);
    let rec = OpeningRecord {
        unit: UnitRef::Stand(StandId::new("s1").unwrap()),
        footprint: fp,
        opened_at: Known::Is(ForestTime::from_micros(1_600_000_000_000_000)),
        kind: OpeningKind::VerifiedClearcut,
        evidence: EvidenceRef {
            digest: Digest32([0x44; 32]),
        },
    };
    assert_eq!(rec.footprint, fp);

    // Exhaustive positional-style field destructure confirms exact 5 fields and no owner/parcel.
    let ext = ExternalOpening {
        id: ExternalOpeningId::new("eo-1").unwrap(),
        footprint: fp,
        area: ExactQty::new(450_000, 4, UNIT_SQUARE_METRE),
        opened_at: Known::Unknown(UnknownWhy::Unrecorded),
        kind: OpeningKind::LandfireDisturbanceInferred,
    };
    let ExternalOpening {
        id: _,
        footprint,
        area: _,
        opened_at,
        kind: _,
    } = ext;
    assert_eq!(footprint, fp);
    assert_eq!(opened_at, Known::Unknown(UnknownWhy::Unrecorded));
}

#[test]
fn source_input_sha256_is_sha256() {
    fn assert_sha256(_: fforest_core::ids::Sha256) {}
    let si = SourceInput {
        source: SourceRef(Digest32([0x05; 32])),
        sha256: Sha256([0x06; 32]),
        tier: LicenceTier::T1PublicDomain,
        vintage: Vintage {
            year: 2026,
            edition: "r1".to_owned(),
        },
    };
    assert_sha256(si.sha256);
}

#[test]
fn road_class_exactly_five() {
    let accept_raw = include_str!("fixtures/road_class.txt");
    let mut accepted = Vec::new();
    for line in accept_raw.lines() {
        let parsed: RoadClass = line.parse().expect("valid RoadClass fixture line");
        assert_eq!(parsed.to_string(), line);
        let p8 = canonical::to_bytes(&parsed).unwrap();
        let back: RoadClass = canonical::from_bytes(&p8).unwrap();
        assert_eq!(back, parsed);
        accepted.push(parsed);
    }
    assert_eq!(accepted.len(), 5);
    assert_eq!(accepted.as_slice(), &RoadClass::ALL);

    let reject_raw = include_str!("fixtures/road_class_reject.txt");
    let mut rejected_count = 0usize;
    for line in reject_raw.lines() {
        assert!(
            line.parse::<RoadClass>().is_err(),
            "unexpectedly accepted {line:?}"
        );
        rejected_count += 1;
    }
    assert_eq!(rejected_count, 6);
}

#[test]
fn unit_ref_never_unit_id() {
    let u = UnitRef::Stand(StandId::new("s-0").unwrap());
    // Exhaustive match without wildcard confirms exact 6 variants.
    let tag = match u {
        UnitRef::Stand(_) => 0,
        UnitRef::Parcel(_) => 1,
        UnitRef::Smz(_) => 2,
        UnitRef::Soil(_) => 3,
        UnitRef::Road(_) => 4,
        UnitRef::ExternalOpening(_) => 5,
    };
    assert_eq!(tag, 0);
}

#[test]
fn cell_terrain_flat_has_no_aspect() {
    let c = sample_cell();
    assert_eq!(
        CellTerrain::new(c, 0, 0, Some(10)),
        Err(LandbaseTypeError::FlatCellHasAspect(10))
    );
    assert!(CellTerrain::new(c, 0, 0, None).is_ok());
    assert_eq!(
        CellTerrain::new(c, 0, 120, None),
        Err(LandbaseTypeError::SlopedCellMissingAspect(120))
    );
    assert_eq!(
        CellTerrain::new(c, 0, 120, Some(3600)),
        Err(LandbaseTypeError::AngleOutOfRange(3600))
    );
    assert!(CellTerrain::new(c, 0, 120, Some(3599)).is_ok());
}

#[test]
fn no_default_for_semantic_zero() {
    // Structural runtime companion to the compile_fail doctests in src/lib.rs.
    let lib_src = include_str!("../src/lib.rs");
    assert!(lib_src.contains("CellTerrain::default()"));
    assert!(lib_src.contains("Adjacency::default()"));
    assert!(lib_src.contains("Coverage::default()"));
    assert!(lib_src.contains("UnitTerrain::default()"));
}

#[test]
fn amend_op_order_preserved() {
    let t1 = sample_tile();
    let s_a = StandId::new("a").unwrap();
    let s_b = StandId::new("b").unwrap();
    let ops = vec![
        AmendOp::AddTerrainTile(t1),
        AmendOp::MergeStands(vec![s_a.clone(), s_b]),
        AmendOp::SplitStand {
            stand: s_a,
            by: SourceRef(Digest32([0x77; 32])),
        },
    ];
    let a = LandbaseAmendment {
        base: LandbaseId(Digest32([0x01; 32])),
        ops: ops.clone(),
        result: LandbaseId(Digest32([0x02; 32])),
    };
    assert_eq!(a.clone().ops, ops);
}

#[test]
fn manifest_is_only_crs_holder() {
    for (name, src) in [
        ("coverage.rs", include_str!("../src/coverage.rs")),
        ("terrain.rs", include_str!("../src/terrain.rs")),
        ("network/mod.rs", include_str!("../src/network/mod.rs")),
        ("amend.rs", include_str!("../src/amend.rs")),
    ] {
        assert!(
            !src.contains("CrsCode"),
            "CrsCode leaked into non-manifest module {name}"
        );
    }
    let manifest_src = include_str!("../src/manifest.rs");
    assert!(manifest_src.contains("pub crs: CrsCode,"));
}

#[test]
fn road_class_parse_total() {
    // Seeded deterministic PRNG over 1,000 ASCII strings of len 0..=12 plus the 5 canonical names.
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next_u64 = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_- ";
    let mut accepted = BTreeSet::new();
    for _ in 0..1000 {
        let len = (next_u64() % 13) as usize;
        let mut s = String::with_capacity(len);
        for _ in 0..len {
            let idx = (next_u64() as usize) % alphabet.len();
            s.push(alphabet[idx] as char);
        }
        if let Ok(rc) = s.parse::<RoadClass>() {
            accepted.insert(rc.as_str().to_owned());
        }
    }
    for rc in RoadClass::ALL {
        let parsed: RoadClass = rc.as_str().parse().unwrap();
        accepted.insert(parsed.as_str().to_owned());
    }
    assert_eq!(
        accepted,
        BTreeSet::from([
            "AllWeather".to_owned(),
            "Closed".to_owned(),
            "DryWeather".to_owned(),
            "Native".to_owned(),
            "Paved".to_owned(),
        ])
    );
}

#[test]
fn transferred_not_certifiable() {
    let geo = sample_manifest(Producer::FforestGeo {
        version: "0.1.0".to_owned(),
    });
    assert!(require_certifiable(&geo).is_ok());

    let oracle = sample_manifest(Producer::ExternalOracle {
        tool: "gdal".to_owned(),
        version: "3.9.2".to_owned(),
    });
    let err = require_certifiable(&oracle).unwrap_err();
    assert_eq!(err.code(), REF_259);
    assert_eq!(err.exit().0, 8);
    assert!(!err.retryable());
    assert!(err.where_().as_str().contains(&oracle.manifest_digest().to_string()));
    assert!(err.what().contains("oracle-lane Landbase"));
    assert_eq!(TRANSFERRED_ORACLE_LABEL, "Transferred oracle-lane Landbase");

    let pinned = LandbaseId(Digest32([0xEF; 32]));
    let err_pinned = require_certifiable_with_id(&oracle, pinned).unwrap_err();
    assert_eq!(err_pinned.code(), REF_259);
    assert_eq!(err_pinned.exit().0, 8);
    assert!(err_pinned.where_().as_str().contains(&pinned.0.to_string()));

    // P-8 round-trip stability on LandbaseManifest.
    let bytes = oracle.to_p8();
    let decoded: LandbaseManifest = canonical::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, oracle);
    assert_eq!(decoded.manifest_digest(), oracle.manifest_digest());
}
