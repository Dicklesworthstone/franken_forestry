//! Pure stdin/stdout probe for `BD-123` (`e2e/landbase_unknown.sh`).
//! Zero filesystem or environment access (`INV-CX-1` K0 capability cleanliness).

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    CellId, ClassCommitment, Digest32, EvidenceRef, FamilyDigest, FootprintGranularity,
    FootprintRef, HostId, LandbaseId, Sha256, SourceRef, StandId, TenantId, TileId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_landbase::{
    Adjacency, AreaGis, AreaRow, Coverage, CoverageAtom, CrsCode, FaceId, FootprintRow, Knownness,
    Landbase, LandbaseArtifact, LandbaseManifest, LocalMetricSpec, OpeningKind, OpeningRecord,
    Producer, SourceInput, Tables, TerrainClass, TerrainRead, TerrainSource, TileAtomGroup,
    TileSumRow, UNIT_SQUARE_METRE, UnitRef, UnitTerrain, UnknownCause, VerticalRef, Vintage,
    area_bound, encode, footprint_atoms_digest, footprint_faces_digest, load, refuse_136,
    terrain_class,
};

const T_1980_US: i64 = 315_532_800_000_000;
const T_1984_US: i64 = 441_763_200_000_000;
const T_2010_06_01_US: i64 = 1_275_350_400_000_000;
const T_2026_US: i64 = 1_767_225_600_000_000;
const FULL_CELL_CM2: u32 = 9_000_000;

fn stand(name: &str) -> UnitRef {
    UnitRef::Stand(StandId::new(name).unwrap())
}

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

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn build_fixture(slope_err_permille: u16, s1_p90: u16) -> Landbase {
    let tile = TileId { y: 0, x: 0 };
    let specs: [(&str, u16, u16); 5] = [
        ("S1", 0, 0),
        ("S2", 0, 1),
        ("S3", 2, 0),
        ("S4", 3, 3),
        ("S5", 1, 3),
    ];
    let mut dict_stand = vec![vec![]];
    let mut atoms = Vec::new();
    let mut coverage = Vec::new();
    let mut areas = Vec::new();
    let mut footprints = Vec::new();
    let mut s1_fp = None;
    let mut s5_fp = None;
    for (i, &(name, row, col)) in specs.iter().enumerate() {
        let sid = StandId::new(name).unwrap();
        let uref = UnitRef::Stand(sid.clone());
        dict_stand.push(vec![sid]);
        let cell = CellId { tile, row, col };
        atoms.push(CoverageAtom {
            cell,
            idx: 0,
            slots: [(i + 1) as u32, 0, 0, 0, 0, 0],
            area_cm2: FULL_CELL_CM2,
        });
        coverage.push(Coverage {
            cell,
            unit: uref.clone(),
            area_cm2: FULL_CELL_CM2,
        });
        let q = ExactQty::new(i128::from(FULL_CELL_CM2), 4, UNIT_SQUARE_METRE);
        areas.push(AreaRow {
            unit: uref,
            area: AreaGis {
                bound: area_bound(&q, 100),
                area: q,
                class: EvidenceClass::Derived,
            },
        });
        let keys = vec![(cell, 0)];
        let face = FaceId::new(cell, 0).unwrap();
        let fp_atoms = footprint_atoms_digest(&keys);
        let fp_faces = footprint_faces_digest(&[face]);
        let gran = FootprintGranularity::ExactFaces { faces: fp_faces };
        let fref = FootprintRef {
            landbase: LandbaseId(Digest32([0; 32])),
            atoms: fp_atoms,
            granularity: gran,
        };
        if name == "S1" {
            s1_fp = Some(fref);
        } else if name == "S5" {
            s5_fp = Some(fref);
        }
        footprints.push(FootprintRow {
            atoms: fp_atoms,
            granularity: gran,
            atom_keys: keys,
            face_ids: vec![face],
        });
    }
    let kf = ForestTime::from_micros(T_1984_US);
    let mut tables = Tables::empty();
    tables.dict_stand = dict_stand;
    tables.atoms = vec![TileAtomGroup { tile, atoms }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: u64::from(FULL_CELL_CM2) * 5,
    }];
    tables.coverage = coverage;
    tables.areas = areas;
    tables.footprints = footprints;
    tables.knownness = vec![
        Knownness {
            unit: stand("S1"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: kf,
        },
        Knownness {
            unit: stand("S2"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: kf,
        },
        Knownness {
            unit: stand("S3"),
            terrain: Known::Unknown(UnknownWhy::NoEvidence),
            openings: Known::Unknown(UnknownWhy::NoEvidence),
            topology: Known::Unknown(UnknownWhy::NoEvidence),
            openings_known_from: kf,
        },
        Knownness {
            unit: stand("S4"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: kf,
        },
        Knownness {
            unit: stand("S5"),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: kf,
        },
    ];
    tables.unit_terrain = vec![
        UnitTerrain {
            unit: stand("S1"),
            slope_p50_permille: 200,
            slope_p90_permille: s1_p90,
            class: TerrainClass::Ground,
            source: TerrainSource::Dem30,
        },
        UnitTerrain {
            unit: stand("S2"),
            slope_p50_permille: 400,
            slope_p90_permille: 520,
            class: TerrainClass::CableCandidate,
            source: TerrainSource::Dem30,
        },
        UnitTerrain {
            unit: stand("S4"),
            slope_p50_permille: 0,
            slope_p90_permille: 0,
            class: TerrainClass::Ground,
            source: TerrainSource::Dem30,
        },
        UnitTerrain {
            unit: stand("S5"),
            slope_p50_permille: 100,
            slope_p90_permille: 200,
            class: TerrainClass::Ground,
            source: TerrainSource::Dem30,
        },
    ];
    tables.adjacency = vec![Adjacency {
        a: stand("S1"),
        b: stand("S2"),
        shared_edge_mm: 30_000,
        corner_contact: false,
        gap_mm: 0,
        bearing_ddeg: Some(900),
    }];
    tables.openings = vec![
        OpeningRecord {
            unit: stand("S1"),
            footprint: s1_fp.unwrap(),
            opened_at: Known::Is(ForestTime::from_micros(T_2010_06_01_US)),
            kind: OpeningKind::VerifiedClearcut,
            evidence: EvidenceRef {
                digest: Digest32([0x51; 32]),
            },
        },
        OpeningRecord {
            unit: stand("S5"),
            footprint: s5_fp.unwrap(),
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: OpeningKind::VerifiedClearcut,
            evidence: EvidenceRef {
                digest: Digest32([0x55; 32]),
            },
        },
    ];
    let art = LandbaseArtifact {
        manifest: LandbaseManifest {
            crs: CrsCode("EPSG:5070".to_owned()),
            vertical_ref: VerticalRef {
                datum: "NAVD88".to_owned(),
                units: "m".to_owned(),
                epoch: None,
            },
            metric: LocalMetricSpec {
                max_scale_anisotropy_ppm: 100,
                max_tile_convergence_var_ddeg: 5,
                slope_err_permille,
            },
            cell_m: 30,
            tile_cells: 4,
            terrain_subgrid_m: None,
            convergence: vec![(tile, 0)],
            inputs: vec![SourceInput {
                source: SourceRef(Digest32([0x22; 32])),
                sha256: Sha256([0x33; 32]),
                tier: LicenceTier::T1PublicDomain,
                vintage: Vintage {
                    year: 2025,
                    edition: "SYN-2025".to_owned(),
                },
            }],
            producer: Producer::FforestGeo {
                version: "0.1.0".to_owned(),
            },
            grid_origin_mm: [0, 0],
            transforms: vec![Digest32([0x44; 32])],
            tolerances: [10, 5, 100, 250],
            horizon_start: ForestTime::from_micros(T_2026_US),
        },
        tables,
        amendment: None,
    };
    let s = encode(&art).expect("encode");
    load(&s.bytes, &s.id).expect("load")
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read step from stdin");
        return ExitCode::from(2);
    }
    let step = input.trim();
    let lb = build_fixture(0, 320);
    match step {
        "adjacency_known_empty" => {
            let rows = lb.require_adjacency(&stand("S4")).expect("known empty");
            if rows.is_empty() {
                println!("[]");
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "adjacency_unknown" => {
            let err = lb.require_adjacency(&stand("S3")).unwrap_err();
            println!(
                "{{\"code\":{},\"exit\":{},\"fix_hint\":\"{}\"}}",
                err.code().0,
                err.exit().0,
                err.fix_hint()
            );
            ExitCode::from(err.exit().0)
        }
        "terrain_subgrid_missing" => {
            let err = lb.require_terrain_subgrid(&stand("S2")).unwrap_err();
            println!(
                "{{\"code\":{},\"exit\":{},\"fix_hint\":\"{}\"}}",
                err.code().0,
                err.exit().0,
                err.fix_hint()
            );
            ExitCode::from(err.exit().0)
        }
        "openings_before_1984" => {
            let err = lb
                .require_openings(&stand("S1"), ForestTime::from_micros(T_1980_US))
                .unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            ExitCode::from(err.exit().0)
        }
        "opened_at_unknown" => {
            let recs = lb
                .require_openings(&stand("S5"), ForestTime::from_micros(T_1984_US))
                .unwrap();
            let err = lb.require_opened_at(recs[0]).unwrap_err();
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            ExitCode::from(err.exit().0)
        }
        "terrain_class_sim" => {
            let sim = sim_world();
            let labels: Vec<&str> = [0u16, 349, 351, 499, 501, 699, 701]
                .into_iter()
                .map(|p90| match terrain_class(Known::Is(p90), 0, &sim, None) {
                    Known::Is(TerrainRead::Class(TerrainClass::Ground)) => "Ground",
                    Known::Is(TerrainRead::Class(TerrainClass::GroundSteep)) => "GroundSteep",
                    Known::Is(TerrainRead::Class(TerrainClass::CableCandidate)) => "CableCandidate",
                    Known::Is(TerrainRead::Class(TerrainClass::Unknown)) | Known::Unknown(_) => {
                        "Unknown"
                    }
                    Known::Is(TerrainRead::Indeterminate) => "Indeterminate",
                })
                .collect();
            println!("{}", labels.join(","));
            ExitCode::SUCCESS
        }
        "terrain_class_real_unapproved" => {
            let real = real_world();
            let read = terrain_class(Known::Is(320), 0, &real, None);
            let err = lb
                .require_terrain_class(&stand("S1"), &real, None)
                .unwrap_err();
            println!(
                "{{\"read\":\"{}\",\"code\":{},\"exit\":{}}}",
                if matches!(read, Known::Unknown(_)) {
                    "Unknown"
                } else {
                    "Is"
                },
                err.code().0,
                err.exit().0
            );
            ExitCode::from(err.exit().0)
        }
        "terrain_indeterminate" => {
            let sim = sim_world();
            let lb_err = build_fixture(10, 345);
            let read = terrain_class(Known::Is(345), 10, &sim, None);
            let err = lb_err
                .require_terrain_class(&stand("S1"), &sim, None)
                .unwrap_err();
            println!(
                "{{\"read\":\"{}\",\"code\":{},\"exit\":{}}}",
                if read == Known::Is(TerrainRead::Indeterminate) {
                    "Indeterminate"
                } else {
                    "Other"
                },
                err.code().0,
                err.exit().0
            );
            ExitCode::from(err.exit().0)
        }
        "inferred_under_wedge" => {
            let err = refuse_136(&lb, &stand("S1"), UnknownCause::InferredUnderHarvestOnly);
            println!("{{\"code\":{},\"exit\":{}}}", err.code().0, err.exit().0);
            ExitCode::from(err.exit().0)
        }
        "unknown_counts" => {
            let (t, opened_at_unknown) = lb.unknown_counts();
            println!(
                "{{\"terrain\":{},\"openings\":{},\"topology\":{},\"opened_at_unknown\":{}}}",
                t.terrain, t.openings, t.topology, opened_at_unknown
            );
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
