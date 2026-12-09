//! `BD-126` integration & property test suite (§13.4 `ADR-LB-04`, `OPEN-LB-6`, `B3D-WP-04-03`,
//! `-29`, `-33`, `-34`, `-35`, `-69`, `-75`, `-91`, `-96`, `-102`, `-103`).

use std::collections::BTreeMap;

use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::{EcoUnitCode, FvsSnEcoUnit};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, CellId, ClassCommitment, Digest32, EdgeId, ExternalOpeningId,
    FamilyDigest, HostId, ParcelId, SmzId, SoilComponentId, StandId, TenantId, TileId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{ExitCode, REF_218};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_landbase::{
    AreaGis, AreaRow, CellTerrain, Coverage, CoverageAtom, CrsCode, EcoCrosswalk, Knownness,
    LandbaseArtifact, LandbaseManifest, LocalMetricSpec, Producer, SIM_THRESHOLDS, SiteError,
    StandSite, Tables, TerrainClass, TerrainRead, TerrainSource, TileAtomGroup, TileSumRow,
    UNIT_SQUARE_METRE, UnitRef, VerticalRef, area_bound, compute_table_digests, encode,
    fvs_sn_for_stand, harvest_unit_terrain, sim_eco_default, stand_site, terrain_class,
    unit_terrain,
};

const FULL_CELL: u32 = 9_000_000;
const SYN_CROSSWALK: &[u8] = include_bytes!("fixtures/site/eco_crosswalk_syn.toml");
const FX_UNIFORM: &str = include_str!("fixtures/site/uniform.json");
const FX_VECTOR_A: &str = include_str!("fixtures/site/vector_a.json");
const FX_VECTOR_B: &str = include_str!("fixtures/site/vector_b.json");
const FX_NORTH_WRAP: &str = include_str!("fixtures/site/north_wrap.json");
const FX_NORTH_WRAP_WEIGHTED: &str = include_str!("fixtures/site/north_wrap_weighted.json");
const FX_FLAT: &str = include_str!("fixtures/site/flat.json");
const FX_OPPOSED: &str = include_str!("fixtures/site/opposed.json");
const FX_P50_P90_EQUAL: &str = include_str!("fixtures/site/p50_p90_equal.json");
const FX_P50_P90_WEIGHTED: &str = include_str!("fixtures/site/p50_p90_weighted.json");
const FX_HARVEST_UNION: &str = include_str!("fixtures/site/harvest_union.json");

fn cell(row: u16, col: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row,
        col,
    }
}

fn stand_id(s: &str) -> StandId {
    StandId::new(s).expect("valid StandId")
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

fn replay_world() -> WorldKind {
    let anchor = Anchor::new(vec![]).unwrap();
    let pt = AnchorPoint::new(ForestTime::from_micros(1_767_225_600_000_000), anchor, None);
    WorldKind::Replay {
        as_of: AnchorRef::new(pt),
    }
}

fn shadow_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn int_of(v: &Value) -> i128 {
    match v {
        Value::Int(n) => *n,
        other => panic!("expected Int, got {other:?}"),
    }
}

fn str_of(v: &Value) -> &str {
    match v {
        Value::Str(s) => s.as_str(),
        other => panic!("expected Str, got {other:?}"),
    }
}

fn run_site_fixture(raw: &str) -> (StandSite, Value) {
    let v = canonical::decode(raw.trim().as_bytes()).expect("valid fixture json");
    let stand = stand_id(str_of(v.get("stand").unwrap()));
    let unit = UnitRef::Stand(stand.clone());
    let Value::Array(cov_arr) = v.get("cover").unwrap() else {
        panic!("cover array");
    };
    let cover: Vec<Coverage> = cov_arr
        .iter()
        .map(|item| Coverage {
            cell: cell(
                u16::try_from(int_of(item.get("row").unwrap())).unwrap(),
                u16::try_from(int_of(item.get("col").unwrap())).unwrap(),
            ),
            unit: unit.clone(),
            area_cm2: u32::try_from(int_of(item.get("area_cm2").unwrap())).unwrap(),
        })
        .collect();
    let Value::Array(terr_arr) = v.get("terrain").unwrap() else {
        panic!("terrain array");
    };
    let mut tmap = BTreeMap::new();
    for item in terr_arr {
        let c = cell(
            u16::try_from(int_of(item.get("row").unwrap())).unwrap(),
            u16::try_from(int_of(item.get("col").unwrap())).unwrap(),
        );
        let aspect_ddeg = match item.get("aspect_ddeg").unwrap() {
            Value::Null => None,
            Value::Int(n) => Some(u16::try_from(*n).unwrap()),
            other => panic!("unexpected aspect {other:?}"),
        };
        tmap.insert(
            c,
            CellTerrain {
                cell: c,
                elev_dm: i32::try_from(int_of(item.get("elev_dm").unwrap())).unwrap(),
                slope_permille: u16::try_from(int_of(item.get("slope_permille").unwrap())).unwrap(),
                aspect_ddeg,
            },
        );
    }
    let site = stand_site(&stand, &cover, &|c| tmap.get(c).copied(), &[]).expect("stand_site ok");
    (site, v.get("expected").unwrap().clone())
}

fn angle_diff_ddeg(a: u16, b: u16) -> u16 {
    let d = a.abs_diff(b);
    d.min(3600 - d)
}

fn class_rank(c: TerrainClass) -> u8 {
    match c {
        TerrainClass::Ground => 0,
        TerrainClass::GroundSteep => 1,
        TerrainClass::CableCandidate => 2,
        TerrainClass::Unknown => 3,
    }
}

#[test]
fn stand_site_uniform_slope_exact() {
    let (site, exp) = run_site_fixture(FX_UNIFORM);
    assert_eq!(site.slope_permille, 200);
    assert_eq!(site.slope_cos_aspect_permille, 0);
    assert_eq!(site.slope_sin_aspect_permille, 200);
    assert_eq!(site.aspect_ddeg, Some(900));
    assert_eq!(site.elev_dm, 1000);
    assert_eq!(int_of(exp.get("slope_permille").unwrap()), 200);

    // Unequal weights cancel for uniform slope 200.
    let s = stand_id("S2");
    let u = UnitRef::Stand(s.clone());
    let cov = vec![
        Coverage {
            cell: cell(0, 0),
            unit: u.clone(),
            area_cm2: 9_000_000,
        },
        Coverage {
            cell: cell(0, 1),
            unit: u.clone(),
            area_cm2: 4_500_000,
        },
        Coverage {
            cell: cell(0, 2),
            unit: u,
            area_cm2: 1_000,
        },
    ];
    let site2 = stand_site(
        &s,
        &cov,
        &|c| {
            Some(CellTerrain {
                cell: *c,
                elev_dm: 420,
                slope_permille: 200,
                aspect_ddeg: Some(900),
            })
        },
        &[],
    )
    .unwrap();
    assert_eq!(site2.slope_permille, 200);
    assert_eq!(site2.slope_cos_aspect_permille, 0);
    assert_eq!(site2.slope_sin_aspect_permille, 200);
    assert_eq!(site2.aspect_ddeg, Some(900));
}

#[test]
fn stand_site_aspect_vector_terms() {
    let (a, _) = run_site_fixture(FX_VECTOR_A);
    assert_eq!(a.slope_permille, 200);
    assert_eq!(a.slope_cos_aspect_permille, 150);
    assert_eq!(a.slope_sin_aspect_permille, 50);
    assert_eq!(a.aspect_ddeg, Some(184));

    let (b, _) = run_site_fixture(FX_VECTOR_B);
    assert_eq!(b.slope_permille, 300);
    assert_eq!(b.slope_cos_aspect_permille, 24);
    assert_eq!(b.slope_sin_aspect_permille, 212);
    assert_eq!(b.aspect_ddeg, Some(837));
    assert!(angle_diff_ddeg(b.aspect_ddeg.unwrap(), 837) <= 10);
    assert_eq!(b.elev_dm, 1100);
}

#[test]
fn stand_site_aspect_wraps_north() {
    let (w, _) = run_site_fixture(FX_NORTH_WRAP);
    assert_eq!(w.slope_permille, 200);
    assert_eq!(w.slope_cos_aspect_permille, 199);
    assert_eq!(w.slope_sin_aspect_permille, 0);
    assert_eq!(w.aspect_ddeg, Some(0));

    let (ww, _) = run_site_fixture(FX_NORTH_WRAP_WEIGHTED);
    assert_eq!(ww.slope_permille, 133);
    assert_eq!(ww.slope_cos_aspect_permille, 133);
    assert_eq!(ww.slope_sin_aspect_permille, -6);
    assert_eq!(ww.aspect_ddeg, Some(3575));
    assert!(angle_diff_ddeg(ww.aspect_ddeg.unwrap(), 3575) <= 10);
}

#[test]
fn flat_stand_aspect_none() {
    let (site, _) = run_site_fixture(FX_FLAT);
    assert_eq!(site.slope_permille, 0);
    assert_eq!(site.slope_cos_aspect_permille, 0);
    assert_eq!(site.slope_sin_aspect_permille, 0);
    assert_eq!(site.aspect_ddeg, None);
    assert_eq!(site.elev_dm, 500);
}

#[test]
fn opposed_slopes_aspect_none() {
    let (site, _) = run_site_fixture(FX_OPPOSED);
    assert_eq!(site.slope_permille, 200);
    assert_eq!(site.slope_cos_aspect_permille, 0);
    assert_eq!(site.slope_sin_aspect_permille, 0);
    assert_eq!(site.aspect_ddeg, None);
}

#[test]
fn scalar_mean_aspect_foil_fails() {
    let scalar_mean_ddeg = (3550u32 + 50u32) / 2;
    assert_eq!(scalar_mean_ddeg, 1800);
    let (real, _) = run_site_fixture(FX_NORTH_WRAP);
    assert_eq!(real.aspect_ddeg, Some(0));
    assert_ne!(real.aspect_ddeg, Some(scalar_mean_ddeg as u16));
}

#[test]
fn fvs_sn_eco_unit_unknown_without_crosswalk() {
    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).expect("syn crosswalk parses");
    assert_eq!(
        xwalk.fvs_sn(&EcoUnitCode("232Fb".to_owned())),
        Known::Is(FvsSnEcoUnit("SYN-ECO-A".to_owned()))
    );
    assert_eq!(
        xwalk.fvs_sn(&EcoUnitCode("221Ja".to_owned())),
        Known::Unknown(UnknownWhy::NoCrosswalkRow)
    );
    assert_eq!(
        xwalk.fvs_sn(&EcoUnitCode("231Ea".to_owned())),
        Known::Unknown(UnknownWhy::NoCrosswalkRow)
    );

    let default = sim_eco_default(Some("SYN-ECO-Z"), true).unwrap().unwrap();
    let real = real_world();
    let unadmitted_site = StandSite {
        stand: stand_id("S1"),
        slope_permille: 0,
        slope_cos_aspect_permille: 0,
        slope_sin_aspect_permille: 0,
        aspect_ddeg: None,
        eco_unit: Known::Is(EcoUnitCode("231Ea".to_owned())),
        elev_dm: 0,
    };
    assert_eq!(
        fvs_sn_for_stand(
            &unadmitted_site,
            &xwalk,
            &real,
            Some(&default),
            EvidenceClass::Derived
        ),
        Known::Unknown(UnknownWhy::NoCrosswalkRow)
    );
    let unknown_site = StandSite {
        eco_unit: Known::Unknown(UnknownWhy::NoEvidence),
        ..unadmitted_site
    };
    assert_eq!(
        fvs_sn_for_stand(
            &unknown_site,
            &xwalk,
            &real,
            Some(&default),
            EvidenceClass::Derived
        ),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn stand_site_eco_unit_is_largest_subsection() {
    let s = stand_id("S1");
    let c0 = cell(0, 0);
    let cov = [Coverage {
        cell: c0,
        unit: UnitRef::Stand(s.clone()),
        area_cm2: FULL_CELL,
    }];
    let ct = CellTerrain {
        cell: c0,
        elev_dm: 0,
        slope_permille: 0,
        aspect_ddeg: None,
    };
    let site = stand_site(
        &s,
        &cov,
        &|_| Some(ct),
        &[
            (EcoUnitCode("232Fb".to_owned()), 3_000_000),
            (EcoUnitCode("231Ea".to_owned()), 6_000_000),
        ],
    )
    .unwrap();
    assert_eq!(site.eco_unit, Known::Is(EcoUnitCode("231Ea".to_owned())));

    // Equal area tie breaks by symbol byte order ("231Ea" < "232Fb").
    let tied = stand_site(
        &s,
        &cov,
        &|_| Some(ct),
        &[
            (EcoUnitCode("232Fb".to_owned()), 4_500_000),
            (EcoUnitCode("231Ea".to_owned()), 4_500_000),
        ],
    )
    .unwrap();
    assert_eq!(tied.eco_unit, Known::Is(EcoUnitCode("231Ea".to_owned())));

    // Empty subsections -> Unknown(NoEvidence).
    let none = stand_site(&s, &cov, &|_| Some(ct), &[]).unwrap();
    assert_eq!(none.eco_unit, Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn eco_unit_sim_default_is_assumed() {
    let def = sim_eco_default(Some("SYN-ECO-Z"), true)
        .expect("synthetic true allows default")
        .expect("Some default");
    assert_eq!(def.key, FvsSnEcoUnit("SYN-ECO-Z".to_owned()));
    let err = sim_eco_default(Some("SYN-ECO-Z"), false).expect_err("non-synthetic refuses 218");
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit(), ExitCode(8));
    assert_eq!(sim_eco_default(None, false).unwrap(), None);

    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).unwrap();
    let sim = sim_world();
    let missing = StandSite {
        stand: stand_id("S1"),
        slope_permille: 100,
        slope_cos_aspect_permille: 100,
        slope_sin_aspect_permille: 0,
        aspect_ddeg: Some(0),
        eco_unit: Known::Is(EcoUnitCode("221Ja".to_owned())),
        elev_dm: 100,
    };
    assert_eq!(
        fvs_sn_for_stand(&missing, &xwalk, &sim, Some(&def), EvidenceClass::Derived),
        Known::Is((FvsSnEcoUnit("SYN-ECO-Z".to_owned()), EvidenceClass::Assumed))
    );

    // Default never overrides an admitted row.
    let admitted = StandSite {
        eco_unit: Known::Is(EcoUnitCode("232Fb".to_owned())),
        ..missing.clone()
    };
    assert_eq!(
        fvs_sn_for_stand(&admitted, &xwalk, &sim, Some(&def), EvidenceClass::Derived),
        Known::Is((FvsSnEcoUnit("SYN-ECO-A".to_owned()), EvidenceClass::Derived))
    );

    // Replay, Shadow, and Real never return the Sim default.
    for w in [replay_world(), shadow_world(), real_world()] {
        assert_eq!(
            fvs_sn_for_stand(&missing, &xwalk, &w, Some(&def), EvidenceClass::Derived),
            Known::Unknown(UnknownWhy::NoCrosswalkRow)
        );
    }
}

#[test]
fn ecocrosswalk_parse_spellings() {
    assert_eq!(EcoCrosswalk::parse(SYN_CROSSWALK).unwrap().rows().len(), 2);

    let bad_cases = [
        // admitted=true with empty evidence
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040@5315d09e\"\nadmitted = true\nevidence = \"\"\n",
        // admitted=true with non-RFC3339 Z timestamp
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040@5315d09e\"\nadmitted = true\nevidence = \"P-0001 2026-11-29 12:00:00\"\n",
        // admitted=false with non-empty evidence
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040@5315d09e\"\nadmitted = false\nevidence = \"P-0001 2026-11-29T12:00:00Z\"\n",
        // first > last
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1112-1039@5315d09e\"\nadmitted = false\nevidence = \"\"\n",
        // outside 1039..=1112
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1000-1040@5315d09e\"\nadmitted = false\nevidence = \"\"\n",
        // without @5315d09e
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040\"\nadmitted = false\nevidence = \"\"\n",
        // wrong rev
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040@deadbeef\"\nadmitted = false\nevidence = \"\"\n",
        // missing fvs_sn key
        "[[row]]\nsymbol = \"232Fb\"\nsource = \"sn/dgf.f:1040-1040@5315d09e\"\nadmitted = false\nevidence = \"\"\n",
        // unknown key
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040@5315d09e\"\nadmitted = false\nevidence = \"\"\nextra = \"x\"\n",
        // mistyped admitted
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040@5315d09e\"\nadmitted = \"false\"\nevidence = \"\"\n",
        // duplicate symbol
        "[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"A\"\nsource = \"sn/dgf.f:1040-1040@5315d09e\"\nadmitted = false\nevidence = \"\"\n[[row]]\nsymbol = \"232Fb\"\nfvs_sn = \"B\"\nsource = \"sn/dgf.f:1041-1041@5315d09e\"\nadmitted = false\nevidence = \"\"\n",
    ];
    for (i, case) in bad_cases.iter().enumerate() {
        let err = EcoCrosswalk::parse(case.as_bytes())
            .err()
            .unwrap_or_else(|| panic!("bad case {i} unexpectedly parsed"));
        assert_eq!(err.code(), REF_218, "case {i}");
        assert_eq!(err.exit(), ExitCode(8), "case {i}");
    }
}

#[test]
#[ignore = "needs pinned FVS sn/dgf.f@5315d09e to generate registries/ecounit_crosswalk.toml without fabrication"]
fn ecocrosswalk_registry_committed_unadmitted() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../registries/ecounit_crosswalk.toml"
    ))
    .unwrap_or_else(|e| {
        panic!("registries/ecounit_crosswalk.toml missing or unreadable: {e}")
    });
    let xwalk = EcoCrosswalk::parse(&bytes).expect("registry must parse cleanly");
    assert!(!xwalk.rows().is_empty(), "registry must hold parsed rows");
    for row in xwalk.rows() {
        assert!(!row.admitted, "unreviewed row {} must have admitted=false", row.symbol.0);
        assert!(row.evidence.is_empty(), "unreviewed row {} must have empty evidence", row.symbol.0);
    }
}

#[test]
fn unit_terrain_p50_p90() {
    let parse_ut = |raw: &str| {
        let v = canonical::decode(raw.trim().as_bytes()).unwrap();
        let u = UnitRef::Stand(stand_id(str_of(v.get("unit").unwrap())));
        let Value::Array(cov_arr) = v.get("cover").unwrap() else {
            panic!("cover");
        };
        let cover: Vec<Coverage> = cov_arr
            .iter()
            .map(|item| Coverage {
                cell: cell(
                    u16::try_from(int_of(item.get("row").unwrap())).unwrap(),
                    u16::try_from(int_of(item.get("col").unwrap())).unwrap(),
                ),
                unit: u.clone(),
                area_cm2: u32::try_from(int_of(item.get("area_cm2").unwrap())).unwrap(),
            })
            .collect();
        let Value::Array(terr_arr) = v.get("terrain").unwrap() else {
            panic!("terrain");
        };
        let mut tmap = BTreeMap::new();
        for item in terr_arr {
            let c = cell(
                u16::try_from(int_of(item.get("row").unwrap())).unwrap(),
                u16::try_from(int_of(item.get("col").unwrap())).unwrap(),
            );
            let s = u16::try_from(int_of(item.get("slope_permille").unwrap())).unwrap();
            tmap.insert(
                c,
                CellTerrain {
                    cell: c,
                    elev_dm: 0,
                    slope_permille: s,
                    aspect_ddeg: if s == 0 { None } else { Some(0) },
                },
            );
        }
        unit_terrain(&u, &cover, &|c| tmap.get(c).copied(), &|_| false).unwrap()
    };

    let eq = parse_ut(FX_P50_P90_EQUAL);
    assert_eq!(eq.slope_p50_permille, 300);
    assert_eq!(eq.slope_p90_permille, 500);
    assert_eq!(eq.class, TerrainClass::GroundSteep);
    assert_eq!(eq.source, TerrainSource::Dem30);

    let wt = parse_ut(FX_P50_P90_WEIGHTED);
    assert_eq!(wt.slope_p50_permille, 120);
    assert_eq!(wt.slope_p90_permille, 520);
    assert_eq!(wt.class, TerrainClass::CableCandidate);

    // Tie case: input order reversed gives identical p50/p90.
    let u = UnitRef::Stand(stand_id("S1"));
    let fwd = vec![
        Coverage {
            cell: cell(0, 1),
            unit: u.clone(),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: cell(0, 0),
            unit: u.clone(),
            area_cm2: FULL_CELL,
        },
    ];
    let rev = vec![fwd[1].clone(), fwd[0].clone()];
    let t = |c: &CellId| {
        Some(CellTerrain {
            cell: *c,
            elev_dm: 0,
            slope_permille: 300,
            aspect_ddeg: Some(0),
        })
    };
    assert_eq!(
        unit_terrain(&u, &fwd, &t, &|_| false),
        unit_terrain(&u, &rev, &t, &|_| false)
    );
}

#[test]
fn unit_terrain_source_rule() {
    let u = UnitRef::Stand(stand_id("S1"));
    let cov = vec![
        Coverage {
            cell: cell(0, 0),
            unit: u.clone(),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: cell(0, 1),
            unit: u.clone(),
            area_cm2: FULL_CELL,
        },
    ];
    let t = |c: &CellId| {
        Some(CellTerrain {
            cell: *c,
            elev_dm: 0,
            slope_permille: 200,
            aspect_ddeg: Some(0),
        })
    };
    let fine = unit_terrain(&u, &cov, &t, &|_| true).unwrap();
    assert_eq!(fine.source, TerrainSource::Dem10Sparse);
    let mixed = unit_terrain(&u, &cov, &t, &|c| c.col == 0).unwrap();
    assert_eq!(mixed.source, TerrainSource::Dem30);
}

#[test]
fn unit_terrain_rows_for_stand_and_smz() {
    let c0 = cell(0, 0);
    let all = vec![
        Coverage {
            cell: c0,
            unit: UnitRef::Stand(stand_id("S1")),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::Parcel(ParcelId::new("P1").unwrap()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::Smz(SmzId::new("Z1").unwrap()),
            area_cm2: 1_000_000,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::Soil(SoilComponentId::new("SO1").unwrap()),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::Road(EdgeId::new("E1").unwrap()),
            area_cm2: 500_000,
        },
        Coverage {
            cell: c0,
            unit: UnitRef::ExternalOpening(ExternalOpeningId::new("EXT-000001").unwrap()),
            area_cm2: 500_000,
        },
    ];
    let rows = fforest_landbase::unit_terrain_rows_for_stand_and_smz(
        &all,
        &|c| {
            Some(CellTerrain {
                cell: *c,
                elev_dm: 0,
                slope_permille: 250,
                aspect_ddeg: Some(0),
            })
        },
        &|_| false,
    );
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].unit, UnitRef::Stand(stand_id("S1")));
    assert_eq!(rows[1].unit, UnitRef::Smz(SmzId::new("Z1").unwrap()));
}

#[test]
fn harvest_unit_union_not_max() {
    let v = canonical::decode(FX_HARVEST_UNION.trim().as_bytes()).unwrap();
    let Value::Array(cov_arr) = v.get("cover").unwrap() else {
        panic!("cover");
    };
    let cover: Vec<Coverage> = cov_arr
        .iter()
        .map(|item| Coverage {
            cell: cell(
                u16::try_from(int_of(item.get("row").unwrap())).unwrap(),
                u16::try_from(int_of(item.get("col").unwrap())).unwrap(),
            ),
            unit: UnitRef::Stand(stand_id(str_of(item.get("stand").unwrap()))),
            area_cm2: u32::try_from(int_of(item.get("area_cm2").unwrap())).unwrap(),
        })
        .collect();
    let t = |c: &CellId| {
        let s = if c.col < 10 { 300 } else { 650 };
        Some(CellTerrain {
            cell: *c,
            elev_dm: 0,
            slope_permille: s,
            aspect_ddeg: Some(0),
        })
    };
    let a_cov: Vec<_> = cover
        .iter()
        .filter(|r| r.unit == UnitRef::Stand(stand_id("A")))
        .cloned()
        .collect();
    let b_cov: Vec<_> = cover
        .iter()
        .filter(|r| r.unit == UnitRef::Stand(stand_id("B")))
        .cloned()
        .collect();
    assert_eq!(
        unit_terrain(&UnitRef::Stand(stand_id("A")), &a_cov, &t, &|_| false)
            .unwrap()
            .class,
        TerrainClass::Ground
    );
    assert_eq!(
        unit_terrain(&UnitRef::Stand(stand_id("B")), &b_cov, &t, &|_| false)
            .unwrap()
            .class,
        TerrainClass::CableCandidate
    );
    let (p50, p90, cls, src) = harvest_unit_terrain(&cover, &t, &|_| false).unwrap();
    assert_eq!((p50, p90, cls, src), (300, 300, TerrainClass::Ground, TerrainSource::Dem30));
}

#[test]
fn unit_terrain_inclusive_bounds() {
    let cases = [
        (350u16, TerrainClass::Ground),
        (351, TerrainClass::GroundSteep),
        (500, TerrainClass::GroundSteep),
        (501, TerrainClass::CableCandidate),
        (700, TerrainClass::CableCandidate),
        (701, TerrainClass::Unknown),
    ];
    let u = UnitRef::Stand(stand_id("S1"));
    let cov = [Coverage {
        cell: cell(0, 0),
        unit: u.clone(),
        area_cm2: FULL_CELL,
    }];
    for (p90, expected) in cases {
        let ut = unit_terrain(
            &u,
            &cov,
            &|c| {
                Some(CellTerrain {
                    cell: *c,
                    elev_dm: 0,
                    slope_permille: p90,
                    aspect_ddeg: Some(0),
                })
            },
            &|_| false,
        )
        .unwrap();
        assert_eq!(ut.class, expected, "p90={p90}");
    }
}

#[test]
fn unit_terrain_class_from_bd123() {
    let sim = sim_world();
    let u = UnitRef::Stand(stand_id("S1"));
    for seed in 0..1_000u32 {
        let r = philox4x32_10([seed, 0, 0, 0], [0xBD12_6001, 0x0000_0001]);
        let p90 = (r[0] % 900) as u16;
        let cov = [Coverage {
            cell: cell(0, 0),
            unit: u.clone(),
            area_cm2: FULL_CELL,
        }];
        let ut = unit_terrain(
            &u,
            &cov,
            &|c| {
                Some(CellTerrain {
                    cell: *c,
                    elev_dm: 0,
                    slope_permille: p90,
                    aspect_ddeg: if p90 == 0 { None } else { Some(0) },
                })
            },
            &|_| false,
        )
        .unwrap();
        let read = terrain_class(Known::Is(p90), 0, &sim, None);
        if SIM_THRESHOLDS.contains(&p90) {
            assert_eq!(read, Known::Is(TerrainRead::Indeterminate));
        } else {
            let mapped = match read {
                Known::Is(TerrainRead::Class(c)) => c,
                Known::Unknown(_) if p90 > SIM_THRESHOLDS[2] => TerrainClass::Unknown,
                other => panic!("unexpected read {other:?} for p90={p90}"),
            };
            assert_eq!(ut.class, mapped, "p90={p90}");
        }
    }
}

#[test]
fn unit_terrain_missing_cell_terrain_none() {
    let s = stand_id("S1");
    let u = UnitRef::Stand(s.clone());
    let cov = vec![
        Coverage {
            cell: cell(0, 0),
            unit: u.clone(),
            area_cm2: FULL_CELL,
        },
        Coverage {
            cell: cell(0, 1),
            unit: u.clone(),
            area_cm2: FULL_CELL,
        },
    ];
    let t = |c: &CellId| {
        if c.col == 0 {
            Some(CellTerrain {
                cell: *c,
                elev_dm: 0,
                slope_permille: 200,
                aspect_ddeg: Some(0),
            })
        } else {
            None
        }
    };
    assert!(unit_terrain(&u, &cov, &t, &|_| false).is_none());
    assert_eq!(
        stand_site(&s, &cov, &t, &[]),
        Err(SiteError::MissingTerrain { cell: cell(0, 1) })
    );
    assert_eq!(stand_site(&s, &[], &t, &[]), Err(SiteError::NoCoverage));
}

#[test]
fn stand_site_slope_out_of_range_refused() {
    let s = stand_id("S1");
    let c0 = cell(0, 0);
    let cov = [Coverage {
        cell: c0,
        unit: UnitRef::Stand(s.clone()),
        area_cm2: FULL_CELL,
    }];
    let res = stand_site(
        &s,
        &cov,
        &|c| {
            Some(CellTerrain {
                cell: *c,
                elev_dm: 0,
                slope_permille: 40_000,
                aspect_ddeg: Some(0),
            })
        },
        &[],
    );
    assert_eq!(res, Err(SiteError::SlopeOutOfRange { cell: c0 }));
}

#[test]
fn same_derivation_both_producers() {
    let s = stand_id("S1");
    let u = UnitRef::Stand(s.clone());
    let c0 = cell(0, 0);
    let cov = vec![Coverage {
        cell: c0,
        unit: u.clone(),
        area_cm2: FULL_CELL,
    }];
    let ct = CellTerrain {
        cell: c0,
        elev_dm: 775,
        slope_permille: 250,
        aspect_ddeg: Some(450),
    };
    let subs = vec![(EcoUnitCode("232Fb".to_owned()), u64::from(FULL_CELL))];
    let site_geo = stand_site(&s, &cov, &|_| Some(ct), &subs).unwrap();
    let site_ora = stand_site(&s, &cov, &|_| Some(ct), &subs).unwrap();
    let ut_geo = unit_terrain(&u, &cov, &|_| Some(ct), &|_| false).unwrap();
    let ut_ora = unit_terrain(&u, &cov, &|_| Some(ct), &|_| false).unwrap();
    assert_eq!(site_geo, site_ora);
    assert_eq!(ut_geo, ut_ora);

    let build = |producer: Producer, class: EvidenceClass| {
        let horizon = ForestTime::from_micros(441_763_200_000_000);
        let q = ExactQty::new(i128::from(FULL_CELL), 4, UNIT_SQUARE_METRE);
        let b = area_bound(&q, 100);
        let mut tables = Tables::empty();
        tables.dict_stand = vec![vec![], vec![s.clone()]];
        tables.atoms = vec![TileAtomGroup {
            tile: c0.tile,
            atoms: vec![CoverageAtom {
                cell: c0,
                idx: 0,
                slots: [1, 0, 0, 0, 0, 0],
                area_cm2: FULL_CELL,
            }],
        }];
        tables.tile_sums = vec![TileSumRow {
            tile: c0.tile,
            area_cm2: u64::from(FULL_CELL),
        }];
        tables.coverage = cov.clone();
        tables.cell_terrain = vec![ct];
        tables.stand_site = vec![site_geo.clone()];
        tables.unit_terrain = vec![ut_geo.clone()];
        tables.areas = vec![AreaRow {
            unit: u.clone(),
            area: AreaGis {
                area: q,
                bound: b,
                class,
            },
        }];
        tables.knownness = vec![Knownness {
            unit: u.clone(),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: horizon,
        }];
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
                    slope_err_permille: 0,
                },
                cell_m: 30,
                tile_cells: 2,
                terrain_subgrid_m: None,
                convergence: vec![(c0.tile, 0)],
                inputs: vec![],
                producer,
                grid_origin_mm: [0, 0],
                transforms: vec![],
                tolerances: [10, 5, 100, 250],
                horizon_start: horizon,
            },
            tables,
            amendment: None,
        };
        let _ = encode(&art).unwrap();
        let d = compute_table_digests(&art).unwrap();
        (
            d.iter().find(|(k, _)| *k == "stand_site").unwrap().1,
            d.iter().find(|(k, _)| *k == "unit_terrain").unwrap().1,
        )
    };
    let d_geo = build(
        Producer::FforestGeo {
            version: "0.1.0".to_owned(),
        },
        EvidenceClass::Derived,
    );
    let d_ora = build(
        Producer::ExternalOracle {
            tool: "qgis".to_owned(),
            version: "3.36".to_owned(),
        },
        EvidenceClass::Transferred {
            aoa: fforest_core::ids::AoaId(Digest32([0; 32])),
        },
    );
    assert_eq!(d_geo, d_ora, "stand_site and unit_terrain table bytes must be identical");
}

#[test]
fn stand_site_metamorphic() {
    let s = stand_id("S1");
    let u = UnitRef::Stand(s.clone());
    for case in 0..1_000u32 {
        let head = philox4x32_10([case, 0, 0, 0], [0xBD12_6002, 0xCAFE_BABE]);
        let n = 1 + (head[0] % 40) as usize;
        let mut cover = Vec::with_capacity(n);
        let mut tmap = BTreeMap::new();
        for i in 0..n {
            let r = philox4x32_10([case, i as u32 + 1, 0, 0], [0xBD12_6002, 0xCAFE_BABE]);
            let c = cell(0, i as u16);
            let w = 1 + (r[0] % 4_500_000);
            let slope = if r[1].is_multiple_of(8) {
                0
            } else {
                1 + (r[1] % 2_000) as u16
            };
            let aspect = if slope == 0 {
                None
            } else {
                Some((r[2] % 3600) as u16)
            };
            let elev = (r[3] % 40_000) as i32 - 1_000;
            cover.push(Coverage {
                cell: c,
                unit: u.clone(),
                area_cm2: w,
            });
            tmap.insert(
                c,
                CellTerrain {
                    cell: c,
                    elev_dm: elev,
                    slope_permille: slope,
                    aspect_ddeg: aspect,
                },
            );
        }
        let base = stand_site(&s, &cover, &|c| tmap.get(c).copied(), &[]).unwrap();

        // 1. Permutation invariance.
        let mut perm = cover.clone();
        perm.reverse();
        assert_eq!(
            stand_site(&s, &perm, &|c| tmap.get(c).copied(), &[]).unwrap(),
            base
        );

        // 2. Splitting a cell weight into two rows.
        if cover[0].area_cm2 >= 2 {
            let mut split = cover.clone();
            let half = split[0].area_cm2 / 2;
            let rest = split[0].area_cm2 - half;
            split[0].area_cm2 = half;
            split.push(Coverage {
                cell: split[0].cell,
                unit: u.clone(),
                area_cm2: rest,
            });
            assert_eq!(
                stand_site(&s, &split, &|c| tmap.get(c).copied(), &[]).unwrap(),
                base
            );
        }

        // 3. Scaling every weight by 2.
        let scaled: Vec<Coverage> = cover
            .iter()
            .map(|r| Coverage {
                area_cm2: r.area_cm2 * 2,
                ..r.clone()
            })
            .collect();
        assert_eq!(
            stand_site(&s, &scaled, &|c| tmap.get(c).copied(), &[]).unwrap(),
            base
        );

        // 4. Rotating every non-flat aspect by +900 ddeg maps (Cx, Sy) -> (-Sy, Cx) and rotates aspect.
        let rot = stand_site(
            &s,
            &cover,
            &|c| {
                let mut ct = *tmap.get(c)?;
                ct.aspect_ddeg = ct.aspect_ddeg.map(|a| (a + 900) % 3600);
                Some(ct)
            },
            &[],
        )
        .unwrap();
        assert!((i32::from(rot.slope_cos_aspect_permille) + i32::from(base.slope_sin_aspect_permille)).abs() <= 1);
        assert!((i32::from(rot.slope_sin_aspect_permille) - i32::from(base.slope_cos_aspect_permille)).abs() <= 1);
        match (base.aspect_ddeg, rot.aspect_ddeg) {
            (None, None) => {}
            (Some(a), Some(b)) => assert!(angle_diff_ddeg((a + 900) % 3600, b) <= 10),
            (a, b) => panic!("aspect mismatch after +90deg: base={a:?} rot={b:?}"),
        }

        // 5. Adding a flat cell at any weight leaves aspect_ddeg unchanged.
        let flat_c = cell(1, 0);
        let mut with_flat = cover.clone();
        with_flat.push(Coverage {
            cell: flat_c,
            unit: u.clone(),
            area_cm2: FULL_CELL,
        });
        let wf = stand_site(
            &s,
            &with_flat,
            &|c| {
                if *c == flat_c {
                    Some(CellTerrain {
                        cell: flat_c,
                        elev_dm: 0,
                        slope_permille: 0,
                        aspect_ddeg: None,
                    })
                } else {
                    tmap.get(c).copied()
                }
            },
            &[],
        )
        .unwrap();
        assert_eq!(wf.aspect_ddeg, base.aspect_ddeg);
    }
}

#[test]
fn unit_terrain_monotone() {
    let u = UnitRef::Stand(stand_id("S1"));
    for case in 0..1_000u32 {
        let head = philox4x32_10([case, 0, 0, 0], [0xBD12_6003, 0x1234_5678]);
        let n = 1 + (head[0] % 40) as usize;
        let mut cover = Vec::with_capacity(n);
        let mut tmap = BTreeMap::new();
        for i in 0..n {
            let r = philox4x32_10([case, i as u32 + 1, 0, 0], [0xBD12_6003, 0x1234_5678]);
            let c = cell(0, i as u16);
            let w = 1 + (r[0] % FULL_CELL);
            let slope = (r[1] % 900) as u16;
            cover.push(Coverage {
                cell: c,
                unit: u.clone(),
                area_cm2: w,
            });
            tmap.insert(
                c,
                CellTerrain {
                    cell: c,
                    elev_dm: 0,
                    slope_permille: slope,
                    aspect_ddeg: if slope == 0 { None } else { Some(0) },
                },
            );
        }
        let before = unit_terrain(&u, &cover, &|c| tmap.get(c).copied(), &|_| false).unwrap();
        let target = cell(0, (head[1] as usize % n) as u16);
        let delta = 1 + (head[2] % 400) as u16;
        let entry = tmap.get_mut(&target).unwrap();
        entry.slope_permille = entry.slope_permille.saturating_add(delta);
        entry.aspect_ddeg = Some(0);
        let after = unit_terrain(&u, &cover, &|c| tmap.get(c).copied(), &|_| false).unwrap();
        assert!(after.slope_p50_permille >= before.slope_p50_permille);
        assert!(after.slope_p90_permille >= before.slope_p90_permille);
        assert!(class_rank(after.class) >= class_rank(before.class));
    }
}
