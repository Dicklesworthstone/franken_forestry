//! BD-043 E2E probe: §9.4 Support, SpatialSupport, FuzzedPoint, Additivity,
//! G-SUPPORT (102, 103, 123), G-LB (119, 120), P5B separation (252, 257),
//! amendment proofs (Is(true)/Is(false)/Unknown), and G-CONS (101).
//!
//! Pure K0 example: no `std::{fs,net,env,time}` (INV-CX-1).
#![forbid(unsafe_code)]

use fforest_claim::claim::conservation::{
    ConservationError, ConservationKind, check_conservation,
};
use fforest_claim::claim::support::{
    Additivity, AmendmentProof, CheckOk, CoarseSupport, ExtBy, GridSpec, Operand, SpatialSupport,
    Support, SupportAtoms, SupportOp, TemporalSupport, WeightKind, check,
};
use fforest_claim::EvidenceClass;
use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{
    CellId, Digest32, DrawId, EvalId, FamilyDigest, Fips, GridId, LandbaseId, MethodEditionId,
    MixRuleId, OwnershipId, ParcelId, RegionId, StandId, TileId,
};
use fforest_core::money::wide::WorkBudget;
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, BasisTag, ExactQty, Known, MeasUnit, MeasurandId, QuantityKind, UnitRegistry,
    UnknownWhy,
};

fn emit(
    step: &str,
    input: &str,
    expected: &str,
    observed: &str,
    ok: bool,
    exit_code: u8,
) -> bool {
    let line = canonical::encode(&obj([
        ("bead", Value::str("BD-043")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("input_sha256", Value::str(sha256(input.as_bytes()).to_string())),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("verdict", Value::str(if ok { "pass" } else { "fail" })),
    ]))
    .expect("valid probe ndjson");
    println!("{}", String::from_utf8(line).expect("utf-8"));
    ok
}

fn lb(n: u8) -> LandbaseId {
    LandbaseId(Digest32([n; 32]))
}
fn cell(n: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col: n,
    }
}
fn stand(name: &str) -> SpatialSupport {
    SpatialSupport::Stand(StandId(name.into()))
}
fn sup(landbase: Option<LandbaseId>, space: SpatialSupport) -> Support {
    Support::new(
        landbase,
        space,
        TemporalSupport::Instant(ForestTime::from_micros(0)),
        None,
    )
    .expect("valid support")
}

struct Input {
    support: Support,
    additivity: Additivity,
    measurand: MeasurandId,
    unit: MeasUnit,
    bases: BasisSet,
    evidence: EvidenceClass,
}
impl Input {
    fn extensive(space: SpatialSupport) -> Self {
        let bases = BasisSet::from([BasisTag::OvenDry]);
        Self {
            support: sup(Some(lb(1)), space),
            additivity: Additivity::Extensive { by: ExtBy::Mass },
            measurand: MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId("mass-v1".into()),
                bases.clone(),
            )
            .unwrap(),
            unit: MeasUnit(1),
            bases,
            evidence: EvidenceClass::Measured,
        }
    }
    fn op(&self) -> Operand<'_> {
        Operand {
            support: &self.support,
            additivity: &self.additivity,
            measurand: &self.measurand,
            unit: self.unit,
            bases: &self.bases,
            evidence: &self.evidence,
        }
    }
}

type AtomRow = (LandbaseId, SpatialSupport, Known<Vec<(CellId, u16, u32)>>);

#[derive(Default)]
struct Atoms {
    rows: Vec<AtomRow>,
}
impl Atoms {
    fn add(&mut self, landbase: LandbaseId, space: SpatialSupport, rows: Vec<(CellId, u16, u32)>) {
        self.rows.push((landbase, space, Known::Is(rows)));
    }
}
impl SupportAtoms for Atoms {
    fn atoms(
        &self,
        landbase: LandbaseId,
        unit: &SpatialSupport,
        _: &TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        self.rows
            .iter()
            .find(|(id, s, _)| *id == landbase && s == unit)
            .map(|(_, _, r)| r.clone())
            .unwrap_or(Known::Unknown(UnknownWhy::NoEvidence))
    }
}

struct Proof(Known<bool>);
impl AmendmentProof for Proof {
    fn unchanged(&self, _: LandbaseId, _: LandbaseId, _: &SpatialSupport) -> Known<bool> {
        self.0.clone()
    }
}

fn main() {
    let mut ok = true;
    let owner = sup(Some(lb(1)), SpatialSupport::Ownership(OwnershipId("forest".into())));
    let mut atoms = Atoms::default();
    atoms.add(lb(1), stand("s1"), vec![(cell(1), 0, 10_000)]);
    atoms.add(lb(1), stand("s2"), vec![(cell(2), 0, 20_000)]);
    atoms.add(
        lb(1),
        owner.space.clone(),
        vec![(cell(1), 0, 10_000), (cell(2), 0, 20_000)],
    );

    // 1. Units -> union (extensive disjoint atoms) -> Lawful
    let a = Input::extensive(stand("s1"));
    let b = Input::extensive(stand("s2"));
    let r1 = check(&[a.op(), b.op()], SupportOp::Sum, Some(&owner), &atoms, None);
    let ok1 = matches!(r1, Ok(CheckOk::Lawful(ref l)) if l.coverage().is_some_and(|c| c.area_cm2() == 30_000));
    ok &= emit(
        "units_to_union_extensive_disjoint",
        "s1+s2->ownership",
        "Lawful total_area_cm2=30000",
        &format!("{r1:?}"),
        ok1,
        0,
    );

    // 2. Overlapping atoms on Sum -> 102
    let mut ov_atoms = Atoms::default();
    ov_atoms.add(lb(1), stand("s1"), vec![(cell(1), 0, 10_000)]);
    ov_atoms.add(lb(1), stand("s2"), vec![(cell(1), 0, 10_000)]);
    ov_atoms.add(lb(1), owner.space.clone(), vec![(cell(1), 0, 10_000)]);
    let e2 = check(&[a.op(), b.op()], SupportOp::Sum, Some(&owner), &ov_atoms, None).unwrap_err();
    ok &= emit(
        "overlapping_atoms_sum_102",
        "s1_overlap_s2_sum",
        "FFOREST-REF-102 exit=3",
        &format!("{} exit={}", e2.0.code(), e2.0.exit().0),
        e2.0.code().0 == 102 && e2.0.exit().0 == 3,
        e2.0.exit().0,
    );

    // 3. Intensive Mean with explicit Area weights -> Lawful
    let mut ia = Input::extensive(stand("s1"));
    let mut ib = Input::extensive(stand("s2"));
    ia.additivity = Additivity::Intensive { weight: WeightKind::Area };
    ib.additivity = Additivity::Intensive { weight: WeightKind::Area };
    let r3 = check(&[ia.op(), ib.op()], SupportOp::Mean, Some(&owner), &atoms, None);
    let ok3 = matches!(r3, Ok(CheckOk::Lawful(_)));
    ok &= emit(
        "intensive_area_weighted_mean",
        "intensive_s1_s2_mean",
        "Lawful",
        &format!("ok={ok3}"),
        ok3,
        0,
    );

    // 4. Intensive Sum -> 102 (must use weighted mean with declared WeightKind)
    let e4 = check(&[ia.op(), ib.op()], SupportOp::Sum, Some(&owner), &atoms, None).unwrap_err();
    ok &= emit(
        "intensive_sum_refused_102",
        "intensive_sum",
        "FFOREST-REF-102 exit=3",
        &format!("{} exit={}", e4.0.code(), e4.0.exit().0),
        e4.0.code().0 == 102,
        e4.0.exit().0,
    );

    // 5. Quantile Sum -> 103
    let mut qa = Input::extensive(stand("s1"));
    let mut qb = Input::extensive(stand("s2"));
    qa.additivity = Additivity::Quantile;
    qb.additivity = Additivity::Quantile;
    let e5 = check(&[qa.op(), qb.op()], SupportOp::Sum, Some(&owner), &atoms, None).unwrap_err();
    ok &= emit(
        "quantile_sum_refused_103",
        "quantile_sum",
        "FFOREST-REF-103 exit=3",
        &format!("{} exit={}", e5.0.code(), e5.0.exit().0),
        e5.0.code().0 == 103,
        e5.0.exit().0,
    );

    // 6. Stand quantiles -> ownership quantile (Join) -> 123 (B3D-WP-01a-43)
    let e6 = check(&[qa.op(), qb.op()], SupportOp::Join, Some(&owner), &atoms, None).unwrap_err();
    ok &= emit(
        "stand_quantile_to_ownership_123",
        "quantile_join_ownership",
        "FFOREST-REF-123 exit=3",
        &format!("{} exit={}", e6.0.code(), e6.0.exit().0),
        e6.0.code().0 == 123,
        e6.0.exit().0,
    );

    // 7. NonAdditive { rule: Some(_) } -> 103 naming rule (B3D-WP-01a-45)
    let mut na = Input::extensive(stand("s1"));
    na.additivity = Additivity::NonAdditive {
        rule: Some(MixRuleId("qmd-v1".into())),
    };
    let e7 = check(&[na.op()], SupportOp::Mean, Some(&owner), &atoms, None).unwrap_err();
    ok &= emit(
        "non_additive_some_rule_103",
        "NonAdditive(Some(qmd-v1))",
        "FFOREST-REF-103 exit=3",
        &format!("{} where={}", e7.0.code(), e7.0.where_().as_str()),
        e7.0.code().0 == 103,
        e7.0.exit().0,
    );

    // 8. Stand -> Cell disaggregation without registered rule -> 102 (OPEN-SUP-1)
    let cell_target = sup(Some(lb(1)), SpatialSupport::Cell(cell(1)));
    let mut d_atoms = Atoms::default();
    d_atoms.add(lb(1), stand("s1"), vec![(cell(1), 0, 10_000), (cell(2), 0, 10_000)]);
    d_atoms.add(lb(1), cell_target.space.clone(), vec![(cell(1), 0, 10_000)]);
    let e8 = check(&[a.op()], SupportOp::Join, Some(&cell_target), &d_atoms, None).unwrap_err();
    ok &= emit(
        "stand_to_cell_disaggregation_102",
        "stand->cell",
        "FFOREST-REF-102 exit=3",
        &format!("{} exit={}", e8.0.code(), e8.0.exit().0),
        e8.0.code().0 == 102,
        e8.0.exit().0,
    );

    // 9. FuzzedPoint GridSpec side floor < max(2000m, radius_m) -> 120
    let small_grid = GridSpec {
        id: GridId("g1k".into()),
        side_m: 1_000,
    };
    let e9 = SpatialSupport::fuzzed_point(
        CoarseSupport::grid(&small_grid, 1),
        Some(&small_grid),
        1_609,
        0,
    )
    .unwrap_err();
    ok &= emit(
        "fuzzed_point_grid_floor_120",
        "side_m=1000<2000",
        "FFOREST-REF-120 exit=3",
        &format!("{} exit={}", e9.code(), e9.exit().0),
        e9.code().0 == 120,
        e9.exit().0,
    );

    // 10. FuzzedPoint swapped plot without County -> 120
    let ok_grid = GridSpec {
        id: GridId("g2k".into()),
        side_m: 2_000,
    };
    let e10 = SpatialSupport::fuzzed_point(
        CoarseSupport::grid(&ok_grid, 1),
        Some(&ok_grid),
        1_609,
        50_000,
    )
    .unwrap_err();
    ok &= emit(
        "fuzzed_point_swapped_without_county_120",
        "swap_ppm=50000_grid",
        "FFOREST-REF-120 exit=3",
        &format!("{} exit={}", e10.code(), e10.exit().0),
        e10.code().0 == 120,
        e10.exit().0,
    );

    // 11. FuzzedPoint aggregated below coarse support (to Stand) -> 120 (with valid EVALID)
    let fp = SpatialSupport::fuzzed_point(
        CoarseSupport::grid(&ok_grid, 7),
        Some(&ok_grid),
        1_609,
        0,
    )
    .unwrap();
    let mut f_in = Input::extensive(fp.clone());
    f_in.support = sup(Some(lb(1)), fp.clone());
    f_in.additivity = Additivity::Population {
        evalid: EvalId("AL-2022".into()),
    };
    let stand_target = sup(Some(lb(1)), stand("s1"));
    let e11 = check(&[f_in.op()], SupportOp::Sum, Some(&stand_target), &atoms, None).unwrap_err();
    ok &= emit(
        "fuzzed_point_below_coarse_120",
        "FuzzedPoint(Grid2k)->Stand",
        "FFOREST-REF-120 exit=3",
        &format!("{} exit={}", e11.0.code(), e11.0.exit().0),
        e11.0.code().0 == 120,
        e11.0.exit().0,
    );

    // 12. FuzzedPoint without EVALID refuses P5B 257 (never 102); FuzzedPoint -> Parcel refuses 120 at K0
    let mut f_no_eval = Input::extensive(fp.clone());
    f_no_eval.support = sup(Some(lb(1)), fp);
    let e12a = check(&[f_no_eval.op()], SupportOp::Sum, Some(&stand_target), &atoms, None).unwrap_err();
    let parcel_target = sup(Some(lb(1)), SpatialSupport::Parcel(ParcelId("p1".into())));
    let e12b = check(&[f_in.op()], SupportOp::Join, Some(&parcel_target), &atoms, None).unwrap_err();
    ok &= emit(
        "fia_no_evalid_257_and_parcel_below_coarse_120",
        "FuzzedPoint_no_evalid+FuzzedPoint->Parcel",
        "no_evalid=257 parcel=120",
        &format!("no_evalid={} parcel={}", e12a.0.code().0, e12b.0.code().0),
        e12a.0.code().0 == 257 && e12b.0.code().0 == 120,
        e12a.0.exit().0,
    );

    // 13. FIA trees across mixed EVALIDs -> P5B 257, never 102
    let mut e1 = Input::extensive(SpatialSupport::County(Fips::new("01001").unwrap()));
    let mut e2_in = Input::extensive(SpatialSupport::County(Fips::new("01001").unwrap()));
    e1.support = sup(None, SpatialSupport::County(Fips::new("01001").unwrap()));
    e2_in.support = sup(None, SpatialSupport::County(Fips::new("01001").unwrap()));
    e1.additivity = Additivity::Population { evalid: EvalId("AL-2022".into()) };
    e2_in.additivity = Additivity::Population { evalid: EvalId("AL-2023".into()) };
    let county_target = sup(None, SpatialSupport::County(Fips::new("01001").unwrap()));
    let e13 = check(&[e1.op(), e2_in.op()], SupportOp::Sum, Some(&county_target), &atoms, None)
        .unwrap_err();
    ok &= emit(
        "fia_mixed_evalid_257",
        "AL-2022+AL-2023",
        "FFOREST-REF-257 exit=3",
        &format!("{} exit={}", e13.0.code(), e13.0.exit().0),
        e13.0.code().0 == 257,
        e13.0.exit().0,
    );

    // 14. Missing Landbase on Stand -> 102
    let e14 = Support::new(
        None,
        stand("s1"),
        TemporalSupport::Instant(ForestTime::from_micros(0)),
        None,
    )
    .unwrap_err();
    ok &= emit(
        "missing_landbase_stand_102",
        "Stand_without_LandbaseId",
        "FFOREST-REF-102 exit=3",
        &format!("{} exit={}", e14.code(), e14.exit().0),
        e14.code().0 == 102,
        e14.exit().0,
    );

    // 15. Mixed LandbaseIds without amendment map -> 119
    let owner_b = sup(Some(lb(2)), SpatialSupport::Ownership(OwnershipId("forest".into())));
    let e15 = check(&[a.op()], SupportOp::Join, Some(&owner_b), &atoms, None).unwrap_err();
    ok &= emit(
        "mixed_landbase_no_map_119",
        "lb1->lb2_no_proof",
        "FFOREST-REF-119 exit=3",
        &format!("{} exit={}", e15.0.code(), e15.0.exit().0),
        e15.0.code().0 == 119,
        e15.0.exit().0,
    );

    // 16. AmendmentProof Is(false) -> CheckOk::ReEstimate { from, to } (B3D-WP-01a-73)
    let p_false = Proof(Known::Is(false));
    let r16 = check(&[a.op()], SupportOp::Join, Some(&owner_b), &atoms, Some(&p_false));
    let ok16 = matches!(r16, Ok(CheckOk::ReEstimate { from, to }) if from == lb(1) && to == lb(2));
    ok &= emit(
        "amendment_proof_false_reestimate",
        "lb1->lb2_Is(false)",
        "CheckOk::ReEstimate(lb1->lb2)",
        &format!("{r16:?}"),
        ok16,
        0,
    );

    // 17. AmendmentProof Is(true) with destination coverage -> Lawful
    let mut am_atoms = Atoms::default();
    am_atoms.add(lb(2), stand("s1"), vec![(cell(1), 0, 10_000)]);
    am_atoms.add(lb(2), owner_b.space.clone(), vec![(cell(1), 0, 10_000)]);
    let p_true = Proof(Known::Is(true));
    let r17 = check(&[a.op()], SupportOp::Join, Some(&owner_b), &am_atoms, Some(&p_true));
    let ok17 = matches!(r17, Ok(CheckOk::Lawful(_)));
    ok &= emit(
        "amendment_proof_true_lawful",
        "lb1->lb2_Is(true)",
        "CheckOk::Lawful",
        &format!("ok={ok17}"),
        ok17,
        0,
    );

    // 18. Unknown atom coverage -> 102 (B3D-WP-01a-73)
    let empty_atoms = Atoms::default();
    let e18 = check(&[a.op()], SupportOp::Sum, Some(&owner), &empty_atoms, None).unwrap_err();
    ok &= emit(
        "unknown_coverage_102",
        "Unknown_SupportAtoms",
        "FFOREST-REF-102 exit=3",
        &format!("{} where={}", e18.0.code(), e18.0.where_().as_str()),
        e18.0.code().0 == 102,
        e18.0.exit().0,
    );

    // 19. SealedWorld mixed with non-SealedWorld -> 102
    let mut sw = Input::extensive(SpatialSupport::SealedWorld {
        family: FamilyDigest(Digest32([3; 32])),
        draw: DrawId(Digest32([1; 32])),
    });
    sw.support = sup(
        None,
        SpatialSupport::SealedWorld {
            family: FamilyDigest(Digest32([3; 32])),
            draw: DrawId(Digest32([1; 32])),
        },
    );
    let reg_target = sup(None, SpatialSupport::Region(RegionId("se".into())));
    let e19 = check(&[sw.op(), a.op()], SupportOp::Sum, Some(&reg_target), &atoms, None)
        .unwrap_err();
    ok &= emit(
        "sealed_world_mixed_102",
        "SealedWorld+Stand",
        "FFOREST-REF-102 exit=3",
        &format!("{} exit={}", e19.0.code(), e19.0.exit().0),
        e19.0.code().0 == 102,
        e19.0.exit().0,
    );

    // 20. G-CONS conservation check: balanced passes; excess residual refuses 101 exit 8
    let reg = UnitRegistry::embedded().unwrap();
    let bases = BasisSet::from([BasisTag::OvenDry]);
    let v_in = reg.bind_exact(ExactQty::new(100, 0, MeasUnit(1)), bases.clone()).unwrap();
    let v_out_ok = reg.bind_exact(ExactQty::new(100, 0, MeasUnit(1)), bases.clone()).unwrap();
    let v_out_bad = reg.bind_exact(ExactQty::new(90, 0, MeasUnit(1)), bases.clone()).unwrap();
    let tol = reg.bind_exact(ExactQty::new(1, 0, MeasUnit(1)), bases).unwrap();
    let mut work = WorkBudget::default();
    let bal_ok = check_conservation(
        ConservationKind::Mass,
        std::slice::from_ref(&v_in),
        &[v_out_ok],
        &tol,
        None,
        &mut work,
    )
    .is_ok();
    let bal_err = check_conservation(
        ConservationKind::Mass,
        &[v_in],
        &[v_out_bad],
        &tol,
        None,
        &mut work,
    )
    .unwrap_err();
    let (c20, x20) = match bal_err {
        ConservationError::Refused(ref r) => (r.code().0, r.exit().0),
        other => panic!("expected refused 101, got {other:?}"),
    };
    ok &= emit(
        "conservation_balance_and_residual_101",
        "in=100 out=100(ok) / out=90 tol=1(101)",
        "balanced=true refused=101 exit=8",
        &format!("balanced={bal_ok} refused={c20} exit={x20}"),
        bal_ok && c20 == 101 && x20 == 8,
        x20,
    );

    if !ok {
        std::process::exit(8);
    }
}
