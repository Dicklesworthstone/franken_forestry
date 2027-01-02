use super::*;
use fforest_core::ids::{Digest32, MethodEditionId, TileId};
use fforest_core::units::{BasisTag, QuantityKind, UnknownWhy};
use std::cell::RefCell;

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
fn atom(n: u16, area: u32) -> (CellId, u16, u32) {
    (cell(n), 0, area)
}
fn stand(name: &str) -> SpatialSupport {
    SpatialSupport::Stand(StandId(name.into()))
}
fn target() -> Support {
    support(SpatialSupport::Ownership(OwnershipId("forest".into())))
}
fn support(space: SpatialSupport) -> Support {
    Support::new(
        Some(lb(1)),
        space,
        TemporalSupport::Instant(ForestTime::from_micros(0)),
        None,
    )
    .unwrap()
}

#[derive(Clone)]
struct Input {
    support: Support,
    additivity: Additivity,
    measurand: MeasurandId,
    unit: MeasUnit,
    bases: BasisSet,
    evidence: EvidenceClass,
}
impl Input {
    fn new(space: SpatialSupport) -> Self {
        let bases = BasisSet::from([BasisTag::OvenDry]);
        Self {
            support: support(space),
            additivity: Additivity::Extensive { by: ExtBy::Mass },
            measurand: MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId("mass-v1".into()),
                bases.clone(),
            )
            .unwrap(),
            unit: MeasUnit(7),
            bases,
            evidence: EvidenceClass::Measured,
        }
    }
    fn operand(&self) -> Operand<'_> {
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
fn operands(inputs: &[Input]) -> Vec<Operand<'_>> {
    inputs.iter().map(Input::operand).collect()
}

type AtomRow = (LandbaseId, SpatialSupport, Known<Vec<(CellId, u16, u32)>>);

#[derive(Default)]
struct Atoms {
    rows: Vec<AtomRow>,
    reads: RefCell<Vec<LandbaseId>>,
}
impl Atoms {
    fn add(&mut self, support: &Support, rows: Vec<(CellId, u16, u32)>) {
        self.rows.push((
            support.landbase.unwrap_or(lb(1)),
            support.space.clone(),
            Known::Is(rows),
        ));
    }
}
impl SupportAtoms for Atoms {
    fn atoms(
        &self,
        landbase: LandbaseId,
        unit: &SpatialSupport,
        _: &TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        self.reads.borrow_mut().push(landbase);
        self.rows
            .iter()
            .find(|(id, space, _)| *id == landbase && space == unit)
            .map(|(_, _, rows)| rows.clone())
            .unwrap_or(Known::Unknown(UnknownWhy::NoEvidence))
    }
}

struct Proof(Known<bool>);
impl AmendmentProof for Proof {
    fn unchanged(&self, _: LandbaseId, _: LandbaseId, _: &SpatialSupport) -> Known<bool> {
        self.0.clone()
    }
}

fn lawful(result: Result<CheckOk, Failure>) -> LawfulSupport {
    match result.unwrap() {
        CheckOk::Lawful(value) => value,
        other => panic!("unexpected decision: {other:?}"),
    }
}
fn refused(result: Result<CheckOk, Failure>, code: u16) -> Failure {
    let failure = result.unwrap_err();
    assert_eq!(failure.0.code().0, code, "{failure:?}");
    assert_eq!(failure.0.exit().0, if code == 110 { 2 } else { 3 });
    assert!(!failure.1.steps.is_empty());
    failure
}

fn disjoint() -> (Vec<Input>, Support, Atoms) {
    let inputs = vec![Input::new(stand("A")), Input::new(stand("B"))];
    let target = target();
    let mut atoms = Atoms::default();
    atoms.add(&inputs[0].support, vec![atom(0, 100), atom(1, 200)]);
    atoms.add(&inputs[1].support, vec![atom(2, 400)]);
    atoms.add(&target, vec![atom(0, 100), atom(1, 200), atom(2, 400)]);
    (inputs, target, atoms)
}

#[test]
fn nonexempt_spatial_supports_require_a_landbase() {
    let point = SpatialSupport::fuzzed_point(
        CoarseSupport::County(Fips::new("01001").unwrap()),
        None,
        1609,
        0,
    )
    .unwrap();
    for space in [
        SpatialSupport::Cell(cell(0)),
        stand("A"),
        SpatialSupport::Unit(UnitId(1)),
        SpatialSupport::Parcel(ParcelId("p".into())),
        SpatialSupport::Smz(SmzId("s".into())),
        SpatialSupport::Ownership(OwnershipId("o".into())),
        SpatialSupport::Basket(BasketId("b".into())),
        point,
    ] {
        assert_eq!(
            Support::new(None, space, TemporalSupport::Atemporal, None)
                .unwrap_err()
                .code()
                .0,
            102
        );
    }
    for space in [
        SpatialSupport::NonSpatial,
        SpatialSupport::County(Fips::new("01001").unwrap()),
        SpatialSupport::Region(RegionId("region".into())),
        SpatialSupport::SealedWorld {
            family: FamilyDigest(Digest32([1; 32])),
            draw: DrawId(Digest32([2; 32])),
        },
    ] {
        assert!(Support::new(None, space, TemporalSupport::Atemporal, None).is_ok());
    }
}

#[test]
fn grid_floor_matching_definition_and_swap_rule_are_enforced() {
    for (side, radius, succeeds) in [
        (2000, 1609, true),
        (1999, 0, false),
        (2000, 2500, false),
        (2500, 2500, true),
    ] {
        let spec = GridSpec {
            id: GridId("grid".into()),
            side_m: side,
        };
        let result =
            SpatialSupport::fuzzed_point(CoarseSupport::grid(&spec, 3), Some(&spec), radius, 0);
        assert_eq!(result.is_ok(), succeeds);
        if !succeeds {
            assert_eq!(result.unwrap_err().code().0, 120);
        }
    }
    let grid = GridSpec {
        id: GridId("grid".into()),
        side_m: 2000,
    };
    let other = GridSpec {
        id: GridId("other".into()),
        side_m: 2000,
    };
    for context in [None, Some(&other)] {
        assert_eq!(
            SpatialSupport::fuzzed_point(CoarseSupport::grid(&grid, 3), context, 1609, 0)
                .unwrap_err()
                .code()
                .0,
            120
        );
    }
    assert_eq!(
        SpatialSupport::fuzzed_point(CoarseSupport::grid(&grid, 3), Some(&grid), 1609, 1)
            .unwrap_err()
            .code()
            .0,
        120
    );
    let county = CoarseSupport::County(Fips::new("01001").unwrap());
    assert!(SpatialSupport::fuzzed_point(county.clone(), None, 1609, 1).is_ok());
    assert!(SpatialSupport::fuzzed_point(county.clone(), None, 1609, 1_000_000).is_ok());
    assert_eq!(
        SpatialSupport::fuzzed_point(county, None, 1609, 1_000_001)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn retained_fuzz_admission_cannot_be_mutated_by_changing_the_callers_grid() {
    let mut grid = GridSpec {
        id: GridId("grid".into()),
        side_m: 2000,
    };
    let point = FuzzedPoint::new(CoarseSupport::grid(&grid, 5), Some(&grid), 1609, 0).unwrap();
    grid.side_m = 1;
    assert_eq!(point.grid().unwrap().side_m, 2000);
    assert!(
        support(SpatialSupport::FuzzedPoint(point))
            .validate()
            .is_ok()
    );
    // Internal corruption is also caught at the operation boundary.
    let corrupt = FuzzedPoint {
        coarse: CoarseSupport::grid(&grid, 5),
        grid: Some(grid),
        radius_m: 1609,
        swap_probability_ppm: 0,
    };
    assert_eq!(
        Support::new(
            Some(lb(1)),
            SpatialSupport::FuzzedPoint(corrupt),
            TemporalSupport::Atemporal,
            None
        )
        .unwrap_err()
        .code()
        .0,
        120
    );
}

#[test]
fn extensive_union_is_exact_complete_and_never_promotes_evidence() {
    let (mut inputs, target, atoms) = disjoint();
    inputs[1].evidence = EvidenceClass::ModelledUncalibrated;
    let result = lawful(check(
        &operands(&inputs),
        SupportOp::Sum,
        Some(&target),
        &atoms,
        None,
    ));
    assert_eq!(result.evidence(), &EvidenceClass::ModelledUncalibrated);
    assert_eq!(result.combination(), &Combination::Sum { by: ExtBy::Mass });
    assert_eq!(result.target(), Some(&target));
    let coverage = result.coverage().unwrap();
    assert_eq!(coverage.area_cm2(), 700);
    assert_eq!(coverage.input_areas_cm2(), &[300, 400]);
    assert_eq!(coverage.atoms().len(), 3);
    assert_eq!(coverage.landbase(), lb(1));
}

#[test]
fn overlap_refuses_arithmetic_but_join_counts_identical_atoms_once() {
    let (inputs, target, mut atoms) = disjoint();
    atoms.rows[1].2 = Known::Is(vec![atom(1, 200), atom(2, 400)]);
    for op in [SupportOp::Sum, SupportOp::Mean] {
        let mut current = inputs.clone();
        if op == SupportOp::Mean {
            for input in &mut current {
                input.additivity = Additivity::Intensive {
                    weight: WeightKind::Area,
                };
            }
        }
        let failure = refused(
            check(&operands(&current), op, Some(&target), &atoms, None),
            102,
        );
        assert!(failure.0.where_().as_str().contains("overlap"));
    }
    let joined = lawful(check(
        &operands(&inputs),
        SupportOp::Join,
        Some(&target),
        &atoms,
        None,
    ));
    assert_eq!(joined.coverage().unwrap().area_cm2(), 700);
    assert_eq!(joined.coverage().unwrap().input_areas_cm2(), &[300, 600]);
}

#[test]
fn matching_atom_keys_with_conflicting_areas_are_never_accepted() {
    let (inputs, target, mut atoms) = disjoint();
    atoms.rows[1].2 = Known::Is(vec![atom(1, 201), atom(2, 400)]);
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Join,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    assert!(
        failure
            .0
            .where_()
            .as_str()
            .contains("conflicting-atom-area")
    );
    let (inputs, target, mut atoms) = disjoint();
    atoms.rows[2].2 = Known::Is(vec![atom(0, 101), atom(1, 200), atom(2, 400)]);
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    assert!(
        failure
            .0
            .where_()
            .as_str()
            .contains("target-atom-area-mismatch")
    );
}

#[test]
fn gap_list_and_outside_atoms_block_partial_coverage_scaling() {
    let (inputs, target, mut atoms) = disjoint();
    atoms.rows[2].2 = Known::Is(vec![
        atom(0, 100),
        atom(1, 200),
        atom(2, 400),
        atom(9, 100),
        atom(7, 100),
    ]);
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    let locator = failure.0.where_().as_str();
    assert!(
        locator.contains("coverage-gap.missing-0-0-0-7-0+0-0-0-9-0"),
        "{locator}"
    );
    atoms.rows[2].2 = Known::Is(vec![atom(0, 100), atom(1, 200)]);
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    assert!(failure.0.where_().as_str().contains("outside-target"));
}

#[test]
fn unknown_is_refused_and_known_empty_remains_empty() {
    let (inputs, target, mut atoms) = disjoint();
    atoms.rows[1].2 = Known::Unknown(UnknownWhy::NoEvidence);
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    assert!(failure.0.where_().as_str().contains("stand-B"));
    assert!(failure.0.where_().as_str().contains(&lb(1).0.to_hex()));
    atoms.rows[1].2 = Known::Is(Vec::new());
    atoms.rows[2].2 = Known::Is(vec![atom(0, 100), atom(1, 200)]);
    let value = lawful(check(
        &operands(&inputs),
        SupportOp::Sum,
        Some(&target),
        &atoms,
        None,
    ));
    assert_eq!(value.coverage().unwrap().input_areas_cm2(), &[300, 0]);
    assert_eq!(value.coverage().unwrap().area_cm2(), 300);
}

#[test]
fn unknown_target_and_duplicate_source_rows_are_refused() {
    let (inputs, target, mut atoms) = disjoint();
    atoms.rows[2].2 = Known::Unknown(UnknownWhy::OutsideMirror);
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    assert!(failure.0.where_().as_str().contains("ownership-forest"));
    atoms.rows[0].2 = Known::Is(vec![atom(0, 100), atom(0, 100)]);
    let failure = refused(
        check(&operands(&inputs), SupportOp::Sum, None, &atoms, None),
        102,
    );
    assert!(
        failure
            .0
            .where_()
            .as_str()
            .contains("duplicate-source-atom")
    );
}

#[test]
fn time_basis_units_and_method_editions_do_not_mix_implicitly() {
    let (baseline, target, atoms) = disjoint();
    let mut inputs = baseline.clone();
    inputs[1].support.time = TemporalSupport::Instant(ForestTime::from_micros(1));
    refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    let mut inputs = baseline.clone();
    inputs[1].bases = BasisSet::from([BasisTag::Green]);
    refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        105,
    );
    let mut inputs = baseline.clone();
    inputs[1].unit = MeasUnit(8);
    refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        109,
    );
    let mut inputs = baseline;
    inputs[1].measurand.method = MethodEditionId("mass-v2".into());
    refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        113,
    );
}

#[test]
fn target_time_and_mutated_raw_support_are_rechecked() {
    let (mut inputs, mut target, atoms) = disjoint();
    target.time = TemporalSupport::Atemporal;
    refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    inputs[0].support.landbase = None;
    refused(
        check(&operands(&inputs), SupportOp::Sum, None, &atoms, None),
        102,
    );
}

#[test]
fn intensive_values_require_the_declared_weighted_mean() {
    let (mut inputs, target, atoms) = disjoint();
    for input in &mut inputs {
        input.additivity = Additivity::Intensive {
            weight: WeightKind::Area,
        };
    }
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    assert!(failure.1.steps[0].contains("weighted mean"));
    let mean = lawful(check(
        &operands(&inputs),
        SupportOp::Mean,
        Some(&target),
        &atoms,
        None,
    ));
    assert_eq!(
        mean.combination(),
        &Combination::WeightedMean {
            weight: WeightKind::Area
        }
    );
    assert_eq!(mean.coverage().unwrap().input_areas_cm2(), &[300, 400]);
    inputs[1].additivity = Additivity::Intensive {
        weight: WeightKind::Mass,
    };
    refused(
        check(
            &operands(&inputs),
            SupportOp::Mean,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
}

#[test]
fn no_mass_weights_or_zero_denominator_are_invented_from_area() {
    let (mut inputs, target, mut atoms) = disjoint();
    for input in &mut inputs {
        input.additivity = Additivity::Intensive {
            weight: WeightKind::Mass,
        };
    }
    let mean = lawful(check(
        &operands(&inputs),
        SupportOp::Mean,
        Some(&target),
        &atoms,
        None,
    ));
    assert_eq!(
        mean.combination(),
        &Combination::WeightedMean {
            weight: WeightKind::Mass
        }
    );
    assert_eq!(mean.coverage().unwrap().input_areas_cm2(), &[300, 400]);
    for input in &mut inputs {
        input.additivity = Additivity::Intensive {
            weight: WeightKind::Area,
        };
    }
    for row in &mut atoms.rows {
        row.2 = Known::Is(Vec::new());
    }
    refused(
        check(
            &operands(&inputs),
            SupportOp::Mean,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
}

#[test]
fn quantile_arithmetic_and_quantile_of_aggregate_keep_different_codes() {
    let (mut inputs, target, atoms) = disjoint();
    for input in &mut inputs {
        input.additivity = Additivity::Quantile;
    }
    for op in [SupportOp::Sum, SupportOp::Mean] {
        refused(
            check(&operands(&inputs), op, Some(&target), &atoms, None),
            103,
        );
    }
    let failure = refused(
        check(
            &operands(&inputs),
            SupportOp::Join,
            Some(&target),
            &atoms,
            None,
        ),
        123,
    );
    assert_eq!(failure.1.steps, ["joint draws on (RealizationSetId, r)"]);
    assert!(matches!(
        check(&[inputs[0].operand()], SupportOp::Join, None, &atoms, None),
        Ok(CheckOk::Lawful(_))
    ));
}

#[test]
fn unregistered_mix_rules_refuse_and_invalid_rule_ids_never_panic() {
    let (mut inputs, target, atoms) = disjoint();
    for rule in [None, Some(MixRuleId("qmd_quadratic".into()))] {
        for input in &mut inputs {
            input.additivity = Additivity::NonAdditive { rule: rule.clone() };
        }
        let failure = refused(
            check(
                &operands(&inputs),
                SupportOp::Mean,
                Some(&target),
                &atoms,
                None,
            ),
            103,
        );
        if rule.is_some() {
            assert!(failure.0.where_().as_str().contains("qmd_quadratic"));
        }
    }
    for id in ["", " bad", "bad\nrule"] {
        inputs[0].additivity = Additivity::NonAdditive {
            rule: Some(MixRuleId(id.into())),
        };
        refused(
            check(
                &operands(&inputs),
                SupportOp::Mean,
                Some(&target),
                &atoms,
                None,
            ),
            110,
        );
    }
}

#[test]
fn stand_to_cell_and_uneven_area_split_remain_closed_at_m0() {
    let (inputs, _, mut atoms) = disjoint();
    let target = support(SpatialSupport::Cell(cell(0)));
    atoms.add(&target, vec![atom(0, 100)]);
    let failure = refused(
        check(
            &[inputs[0].operand()],
            SupportOp::Sum,
            Some(&target),
            &atoms,
            None,
        ),
        102,
    );
    assert_eq!(failure.1.steps, ["carry the stand claim by reference"]);
    let larger = support(stand("two-ha"));
    atoms.add(&larger, vec![atom(0, 100), atom(1, 200), atom(9, 300)]);
    let failure = refused(
        check(
            &[inputs[0].operand()],
            SupportOp::Sum,
            Some(&larger),
            &atoms,
            None,
        ),
        102,
    );
    assert!(failure.0.where_().as_str().contains("coverage-gap"));
}

#[test]
fn changed_landbase_proofs_have_three_distinct_outcomes() {
    let input = Input::new(stand("A"));
    let mut target = input.support.clone();
    target.landbase = Some(lb(2));
    let atoms = Atoms::default();
    let true_proof = Proof(Known::Is(true));
    let carried = lawful(check(
        &[input.operand()],
        SupportOp::Sum,
        Some(&target),
        &atoms,
        Some(&true_proof),
    ));
    assert_eq!(carried.combination(), &Combination::Carry);
    assert_eq!(carried.evidence(), &EvidenceClass::Measured);
    assert!(carried.coverage().is_none());
    let false_proof = Proof(Known::Is(false));
    assert_eq!(
        check(
            &[input.operand()],
            SupportOp::Sum,
            Some(&target),
            &atoms,
            Some(&false_proof)
        )
        .unwrap(),
        CheckOk::ReEstimate {
            from: lb(1),
            to: lb(2)
        }
    );
    let unknown = Proof(Known::Unknown(UnknownWhy::NoEvidence));
    for proof in [None, Some(&unknown as &dyn AmendmentProof)] {
        let failure = refused(
            check(
                &[input.operand()],
                SupportOp::Sum,
                Some(&target),
                &atoms,
                proof,
            ),
            119,
        );
        assert!(failure.1.steps[0].contains("fforest landbase diff"));
    }
    assert!(atoms.reads.borrow().is_empty());
}

#[test]
fn mixed_landbases_need_an_explicit_target_even_with_a_proof() {
    let (mut inputs, _, atoms) = disjoint();
    inputs[1].support.landbase = Some(lb(2));
    let proof = Proof(Known::Is(true));
    for current in [inputs.clone(), vec![inputs[1].clone(), inputs[0].clone()]] {
        refused(
            check(
                &operands(&current),
                SupportOp::Sum,
                None,
                &atoms,
                Some(&proof),
            ),
            119,
        );
    }
}

#[test]
fn true_amendment_uses_the_destination_landbase_for_exact_geometry() {
    let (inputs, mut target, mut atoms) = disjoint();
    target.landbase = Some(lb(2));
    for row in &mut atoms.rows {
        row.0 = lb(2);
    }
    let proof = Proof(Known::Is(true));
    let result = lawful(check(
        &operands(&inputs),
        SupportOp::Sum,
        Some(&target),
        &atoms,
        Some(&proof),
    ));
    assert_eq!(result.coverage().unwrap().landbase(), lb(2));
    assert_eq!(result.coverage().unwrap().area_cm2(), 700);
    assert!(atoms.reads.borrow().iter().all(|id| *id == lb(2)));
}

fn fuzz_county(county: &str) -> SpatialSupport {
    SpatialSupport::fuzzed_point(
        CoarseSupport::County(Fips::new(county).unwrap()),
        None,
        1609,
        200_000,
    )
    .unwrap()
}

#[test]
fn fuzzed_targets_are_coarse_county_region_or_nonspatial_only() {
    let input = Input::new(fuzz_county("01001"));
    let atoms = Atoms::default();
    for space in [
        input.support.space.clone(),
        SpatialSupport::County(Fips::new("01001").unwrap()),
        SpatialSupport::Region(RegionId("region".into())),
        SpatialSupport::NonSpatial,
    ] {
        let target = support(space);
        assert!(
            check(
                &[input.operand()],
                SupportOp::Join,
                Some(&target),
                &atoms,
                None
            )
            .is_ok()
        );
    }
    for space in [
        SpatialSupport::Cell(cell(0)),
        stand("A"),
        SpatialSupport::Unit(UnitId(1)),
        SpatialSupport::Parcel(ParcelId("p".into())),
        SpatialSupport::Smz(SmzId("s".into())),
        SpatialSupport::Ownership(OwnershipId("o".into())),
        SpatialSupport::Basket(BasketId("b".into())),
        SpatialSupport::County(Fips::new("01003").unwrap()),
    ] {
        let target = support(space);
        let failure = refused(
            check(
                &[input.operand()],
                SupportOp::Join,
                Some(&target),
                &atoms,
                None,
            ),
            120,
        );
        assert_eq!(
            failure.1.steps,
            ["aggregate to the coarse support or coarser"]
        );
    }
    assert!(atoms.reads.borrow().is_empty());
}

#[test]
fn broad_target_does_not_authorize_a_subfuzz_join_between_inputs() {
    let inputs = [
        Input::new(fuzz_county("01001")),
        Input::new(SpatialSupport::Cell(cell(0))),
    ];
    for space in [
        SpatialSupport::Region(RegionId("region".into())),
        SpatialSupport::County(Fips::new("01001").unwrap()),
    ] {
        let target = support(space);
        refused(
            check(
                &operands(&inputs),
                SupportOp::Join,
                Some(&target),
                &Atoms::default(),
                None,
            ),
            120,
        );
    }
}

#[test]
fn conflicting_grid_definitions_never_alias_the_same_coarse_cell() {
    let grid = GridSpec {
        id: GridId("grid".into()),
        side_m: 2000,
    };
    let conflict = GridSpec {
        id: grid.id.clone(),
        side_m: 4000,
    };
    let a = Input::new(
        SpatialSupport::fuzzed_point(CoarseSupport::grid(&grid, 2), Some(&grid), 1609, 0).unwrap(),
    );
    let b = Input::new(
        SpatialSupport::fuzzed_point(CoarseSupport::grid(&conflict, 2), Some(&conflict), 1609, 0)
            .unwrap(),
    );
    refused(
        check(
            &[a.operand()],
            SupportOp::Join,
            Some(&b.support),
            &Atoms::default(),
            None,
        ),
        120,
    );
    refused(
        check(
            &[a.operand(), b.operand()],
            SupportOp::Join,
            None,
            &Atoms::default(),
            None,
        ),
        120,
    );
    let region = support(SpatialSupport::Region(RegionId("region".into())));
    refused(
        check(
            &[a.operand(), b.operand()],
            SupportOp::Join,
            Some(&region),
            &Atoms::default(),
            None,
        ),
        120,
    );
}

#[test]
fn population_sum_requires_consistent_definitions_without_equating_grid_cells() {
    fn population(grid: &GridSpec, cell: u32) -> Input {
        let mut input = Input::new(
            SpatialSupport::fuzzed_point(CoarseSupport::grid(grid, cell), Some(grid), 1609, 0)
                .unwrap(),
        );
        input.additivity = Additivity::Population {
            evalid: EvalId("eval".into()),
        };
        input
    }
    let grid = GridSpec {
        id: GridId("grid".into()),
        side_m: 2000,
    };
    let conflicting = GridSpec {
        id: grid.id.clone(),
        side_m: 3000,
    };
    let distinct = GridSpec {
        id: GridId("other-grid".into()),
        side_m: 3000,
    };
    let a = population(&grid, 2);
    let b = population(&conflicting, 3);
    let region = support(SpatialSupport::Region(RegionId("region".into())));
    for inputs in [[a.operand(), b.operand()], [b.operand(), a.operand()]] {
        let failure = refused(
            check(
                &inputs,
                SupportOp::Sum,
                Some(&region),
                &Atoms::default(),
                None,
            ),
            120,
        );
        assert!(
            failure
                .0
                .where_()
                .as_str()
                .contains("conflicting-grid-definition.grid")
        );
    }

    // The definition check also includes a fuzzed target.
    let target = population(&conflicting, 2);
    let failure = refused(
        check(
            &[a.operand()],
            SupportOp::Sum,
            Some(&target.support),
            &Atoms::default(),
            None,
        ),
        120,
    );
    assert!(
        failure
            .0
            .where_()
            .as_str()
            .contains("conflicting-grid-definition.grid")
    );

    // Distinct cells of one consistent grid can aggregate. Distinct GridIds
    // retain the existing coarse aggregation semantics; no mapping is inferred.
    for other in [population(&grid, 3), population(&distinct, 3)] {
        let result = lawful(check(
            &[a.operand(), other.operand()],
            SupportOp::Sum,
            Some(&region),
            &Atoms::default(),
            None,
        ));
        assert_eq!(
            result.combination(),
            &Combination::Population {
                evalid: EvalId("eval".into())
            }
        );
        assert!(result.coverage().is_none());
    }
}

#[test]
fn population_evaluation_failures_precede_generic_support_and_fuzz_refusals() {
    let mut a = Input::new(fuzz_county("01001"));
    let mut b = Input::new(SpatialSupport::Cell(cell(0)));
    a.additivity = Additivity::Population {
        evalid: EvalId("eval-a".into()),
    };
    b.additivity = Additivity::Population {
        evalid: EvalId("eval-b".into()),
    };
    b.support.time = TemporalSupport::Atemporal;
    b.support.landbase = None;
    refused(
        check(
            &[a.operand(), b.operand()],
            SupportOp::Join,
            None,
            &Atoms::default(),
            None,
        ),
        257,
    );
    b.additivity = Additivity::Extensive { by: ExtBy::Mass };
    refused(
        check(
            &[a.operand(), b.operand()],
            SupportOp::Sum,
            None,
            &Atoms::default(),
            None,
        ),
        257,
    );
    a.additivity = Additivity::Extensive { by: ExtBy::Mass };
    refused(
        check(
            &[a.operand()],
            SupportOp::Sum,
            None,
            &Atoms::default(),
            None,
        ),
        257,
    );
}

#[test]
fn same_evaluation_coarse_population_admission_does_not_invent_a_footprint() {
    let mut a = Input::new(fuzz_county("01001"));
    let mut b = Input::new(fuzz_county("01003"));
    for input in [&mut a, &mut b] {
        input.additivity = Additivity::Population {
            evalid: EvalId("eval".into()),
        };
    }
    let region = support(SpatialSupport::Region(RegionId("region".into())));
    let atoms = Atoms::default();
    let result = lawful(check(
        &[a.operand(), b.operand()],
        SupportOp::Sum,
        Some(&region),
        &atoms,
        None,
    ));
    assert_eq!(
        result.combination(),
        &Combination::Population {
            evalid: EvalId("eval".into())
        }
    );
    assert!(result.coverage().is_none());
    assert!(atoms.reads.borrow().is_empty());
}

#[test]
fn evaluation_identity_alone_does_not_allow_county_relabelling_or_double_counting() {
    let mut a = Input::new(SpatialSupport::County(Fips::new("01001").unwrap()));
    a.additivity = Additivity::Population {
        evalid: EvalId("eval".into()),
    };
    let b = support(SpatialSupport::County(Fips::new("01003").unwrap()));
    let mut atoms = Atoms::default();
    atoms.add(&a.support, vec![atom(0, 100)]);
    atoms.add(&b, vec![atom(1, 100)]);
    for op in [SupportOp::Sum, SupportOp::Join] {
        refused(check(&[a.operand()], op, Some(&b), &atoms, None), 102);
    }
    let region = support(SpatialSupport::Region(RegionId("region".into())));
    atoms.add(&region, vec![atom(0, 100)]);
    refused(
        check(
            &[a.operand(), a.operand()],
            SupportOp::Sum,
            Some(&region),
            &atoms,
            None,
        ),
        102,
    );
}

#[test]
fn sealed_worlds_never_mix_with_ordinary_or_different_draw_supports() {
    let a = Input::new(SpatialSupport::SealedWorld {
        family: FamilyDigest(Digest32([1; 32])),
        draw: DrawId(Digest32([2; 32])),
    });
    let b = Input::new(stand("A"));
    refused(
        check(
            &[a.operand(), b.operand()],
            SupportOp::Join,
            None,
            &Atoms::default(),
            None,
        ),
        102,
    );
    let other = support(SpatialSupport::SealedWorld {
        family: FamilyDigest(Digest32([1; 32])),
        draw: DrawId(Digest32([3; 32])),
    });
    refused(
        check(
            &[a.operand()],
            SupportOp::Join,
            Some(&other),
            &Atoms::default(),
            None,
        ),
        102,
    );
}

#[test]
fn every_order_gives_the_same_union_and_checked_u64_total() {
    fn permutations(items: &mut [usize], at: usize, out: &mut Vec<Vec<usize>>) {
        if at == items.len() {
            out.push(items.to_vec());
            return;
        }
        for i in at..items.len() {
            items.swap(at, i);
            permutations(items, at + 1, out);
            items.swap(at, i);
        }
    }
    let inputs: Vec<_> = (0..5)
        .map(|i| Input::new(stand(&format!("stand-{i}"))))
        .collect();
    let mut atoms = Atoms::default();
    for (i, input) in inputs.iter().enumerate() {
        atoms.add(&input.support, vec![atom(i as u16, u32::MAX - i as u32)]);
    }
    let mut orders = Vec::new();
    permutations(&mut [0, 1, 2, 3, 4], 0, &mut orders);
    let expected: u64 = (0..5).map(|i| u64::from(u32::MAX - i)).sum();
    let mut golden = None;
    for order in orders {
        let operands: Vec<_> = order.iter().map(|i| inputs[*i].operand()).collect();
        let result = lawful(check(&operands, SupportOp::Sum, None, &atoms, None));
        let coverage = result.coverage().unwrap();
        assert_eq!(coverage.area_cm2(), expected);
        if let Some(golden) = &golden {
            assert_eq!(coverage.atoms(), golden);
        } else {
            golden = Some(coverage.atoms().clone());
        }
    }
}

/// Exact numerator and denominator of a mean over the area weights that `check` returned.
fn mean_parts(inputs: &[Input], values: &[i128], target: &Support, atoms: &Atoms) -> (i128, i128) {
    let checked = lawful(check(
        &operands(inputs),
        SupportOp::Mean,
        Some(target),
        atoms,
        None,
    ));
    let coverage = checked.coverage().unwrap();
    let numerator = coverage
        .input_areas_cm2()
        .iter()
        .zip(values)
        .map(|(area, value)| i128::from(*area) * value)
        .sum();
    (numerator, i128::from(coverage.area_cm2()))
}

#[test]
fn returned_area_weights_preserve_the_hand_calculated_split_merge_mean() {
    let mut inputs = vec![Input::new(stand("A")), Input::new(stand("B"))];
    for input in &mut inputs {
        input.additivity = Additivity::Intensive {
            weight: WeightKind::Area,
        };
    }
    let target = target();
    let all = vec![
        atom(0, 1_000_000_000),
        atom(1, 1_200_000_000),
        atom(2, 1_800_000_000),
    ];
    let mut atoms = Atoms::default();
    atoms.add(&inputs[0].support, vec![all[0]]);
    atoms.add(&inputs[1].support, all[1..].to_vec());
    atoms.add(&target, all.clone());
    let original = mean_parts(&inputs, &[200, 100], &target, &atoms);
    assert_eq!(original.0, original.1 * 125);

    let mut split = vec![inputs[0].clone(), inputs[1].clone(), inputs[1].clone()];
    split[1].support.space = stand("B-left");
    split[2].support.space = stand("B-right");
    atoms.add(&split[1].support, vec![all[1]]);
    atoms.add(&split[2].support, vec![all[2]]);
    let after_split = mean_parts(&split, &[200, 100, 100], &target, &atoms);
    assert_eq!(original.0 * after_split.1, after_split.0 * original.1);

    let mut merged = inputs[0].clone();
    merged.support.space = stand("merged");
    atoms.add(&merged.support, all);
    let after_merge = mean_parts(&[merged], &[125], &target, &atoms);
    assert_eq!(original.0 * after_merge.1, after_merge.0 * original.1);
}

#[test]
fn a_named_landbase_cannot_be_erased_to_bypass_the_next_amendment() {
    for space in [
        SpatialSupport::County(Fips::new("01001").unwrap()),
        SpatialSupport::Region(RegionId("region".into())),
    ] {
        let input = Input::new(space);
        let mut unnamed = input.support.clone();
        unnamed.landbase = None;
        let first_leg = refused(
            check(
                &[input.operand()],
                SupportOp::Sum,
                Some(&unnamed),
                &Atoms::default(),
                None,
            ),
            119,
        );
        assert!(
            first_leg
                .0
                .where_()
                .as_str()
                .contains("target-drops-landbase")
        );

        let mut destination = unnamed;
        destination.landbase = Some(lb(2));
        // The refused first leg produced no carried value that can be rebound.
        // Moving the original bound operand to B still needs the proof.
        refused(
            check(
                &[input.operand()],
                SupportOp::Sum,
                Some(&destination),
                &Atoms::default(),
                None,
            ),
            119,
        );
        let unchanged = lawful(check(
            &[input.operand()],
            SupportOp::Sum,
            None,
            &Atoms::default(),
            None,
        ));
        assert_eq!(unchanged.combination(), &Combination::Carry);
    }
}

#[test]
fn singleton_mean_requires_real_weights_and_never_becomes_a_carry() {
    let (mut inputs, _, mut atoms) = disjoint();
    inputs[0].additivity = Additivity::Intensive {
        weight: WeightKind::Area,
    };
    let input = &inputs[0];
    let positive = lawful(check(
        &[input.operand()],
        SupportOp::Mean,
        Some(&input.support),
        &atoms,
        None,
    ));
    assert_eq!(
        positive.combination(),
        &Combination::WeightedMean {
            weight: WeightKind::Area
        }
    );
    assert_eq!(positive.coverage().unwrap().input_areas_cm2(), &[300]);
    assert_eq!(positive.coverage().unwrap().area_cm2(), 300);

    atoms.rows[0].2 = Known::Is(Vec::new());
    let zero = refused(
        check(
            &[input.operand()],
            SupportOp::Mean,
            Some(&input.support),
            &atoms,
            None,
        ),
        102,
    );
    assert!(zero.0.where_().as_str().contains("zero-area-weights"));
    atoms.rows[0].2 = Known::Unknown(UnknownWhy::NoEvidence);
    refused(
        check(&[input.operand()], SupportOp::Mean, None, &atoms, None),
        102,
    );

    inputs[0].additivity = Additivity::Intensive {
        weight: WeightKind::Mass,
    };
    atoms.rows[0].2 = Known::Is(vec![atom(0, 300)]);
    let mass = lawful(check(
        &[inputs[0].operand()],
        SupportOp::Mean,
        None,
        &atoms,
        None,
    ));
    assert_eq!(
        mass.combination(),
        &Combination::WeightedMean {
            weight: WeightKind::Mass
        }
    );
    // The only supplied weights are explicitly named areas; a mass-weighted
    // calculation still needs the caller's independently admitted mass weights.
    assert_eq!(mass.coverage().unwrap().input_areas_cm2(), &[300]);
}

#[test]
fn a_fuzzed_population_operand_cannot_hide_unproved_ordinary_inputs() {
    let region = support(SpatialSupport::Region(RegionId("region".into())));
    let mut point = Input::new(fuzz_county("01001"));
    point.additivity = Additivity::Population {
        evalid: EvalId("eval".into()),
    };
    for ordinary in [
        SpatialSupport::Cell(cell(3)),
        SpatialSupport::County(Fips::new("01003").unwrap()),
    ] {
        let mut other = Input::new(ordinary);
        other.additivity = point.additivity.clone();
        for inputs in [
            vec![point.clone(), other.clone()],
            vec![point.clone(), other.clone(), other],
        ] {
            let failure = refused(
                check(
                    &operands(&inputs),
                    SupportOp::Sum,
                    Some(&region),
                    &Atoms::default(),
                    None,
                ),
                102,
            );
            assert!(
                failure
                    .0
                    .where_()
                    .as_str()
                    .contains("mixed-population-estimators")
            );
        }
    }
}

#[test]
fn empty_operations_and_unproved_nonspatial_arithmetic_fail_closed() {
    refused(
        check(&[], SupportOp::Sum, None, &Atoms::default(), None),
        102,
    );
    let inputs = [
        Input::new(SpatialSupport::NonSpatial),
        Input::new(SpatialSupport::NonSpatial),
    ];
    refused(
        check(
            &operands(&inputs),
            SupportOp::Sum,
            None,
            &Atoms::default(),
            None,
        ),
        102,
    );
    assert!(
        check(
            &operands(&inputs),
            SupportOp::Join,
            None,
            &Atoms::default(),
            None
        )
        .is_ok()
    );
}

#[test]
fn splitting_or_merging_random_units_keeps_the_area_weighted_mean() {
    // INV-UNIT-3, over cases drawn from BLAKE3 in counter mode.
    let target = target();
    for case in 0..10_000_u64 {
        let words: Vec<u64> = (10 * case..10 * case + 10)
            .flat_map(|n| Digest32::derive("WP01-TEST/inv-unit-3", &n.to_le_bytes()).0)
            .collect::<Vec<u8>>()
            .as_chunks::<8>()
            .0
            .iter()
            .map(|word| u64::from_le_bytes(*word))
            .collect();
        let pick = |word: usize, bound: usize| (words[word] % bound as u64) as usize;
        // Every unit has two atoms of at most one hectare, so any of them can be split.
        let n = 2 + pick(0, 11);
        let all: Vec<_> = (0..2 * n)
            .map(|a| atom(a as u16, 1 + pick(1 + a, 100_000_000) as u32))
            .collect();
        let values: Vec<i128> = (0..n)
            .map(|u| pick(25 + u, 2_000_001) as i128 - 1_000_000)
            .collect();
        let rows = |u: usize| all[2 * u..2 * u + 2].to_vec();
        let area = |u: usize| rows(u).iter().map(|a| i128::from(a.2)).sum::<i128>();

        let mut atoms = Atoms::default();
        atoms.add(&target, all.clone());
        let mut unit = |name: String, rows: Vec<(CellId, u16, u32)>| {
            let mut input = Input::new(stand(&name));
            input.additivity = Additivity::Intensive {
                weight: WeightKind::Area,
            };
            atoms.add(&input.support, rows);
            input
        };
        let units: Vec<Input> = (0..n).map(|u| unit(format!("U{u}"), rows(u))).collect();
        let cut = pick(37, n);
        let halves = [
            unit("left".into(), rows(cut)[..1].to_vec()),
            unit("right".into(), rows(cut)[1..].to_vec()),
        ];
        let i = pick(38, n);
        let j = (i + 1 + pick(39, n - 1)) % n;
        let merged = unit("merged".into(), [rows(i), rows(j)].concat());

        let (top, bottom) = mean_parts(&units, &values, &target, &atoms);
        let equal = |(a, b): (i128, i128), (c, d): (i128, i128)| {
            a.checked_mul(d).unwrap() == c.checked_mul(b).unwrap()
        };

        let keep = |gone: [usize; 2]| (0..n).filter(move |u| !gone.contains(u));
        let mut inputs: Vec<_> = keep([cut, cut]).map(|u| units[u].clone()).collect();
        let mut weights: Vec<_> = keep([cut, cut]).map(|u| values[u]).collect();
        inputs.extend(halves);
        weights.extend([values[cut]; 2]);
        let split = mean_parts(&inputs, &weights, &target, &atoms);
        assert!(equal((top, bottom), split), "split, case {case}");

        // The merged unit's value is a fraction, so every value is scaled by its denominator.
        let scale = area(i) + area(j);
        let mut inputs: Vec<_> = keep([i, j]).map(|u| units[u].clone()).collect();
        let mut weights: Vec<_> = keep([i, j]).map(|u| values[u] * scale).collect();
        inputs.push(merged);
        weights.push(area(i) * values[i] + area(j) * values[j]);
        let joined = mean_parts(&inputs, &weights, &target, &atoms);
        assert!(equal((top * scale, bottom), joined), "merge, case {case}");
    }
}
