//! Complete unit test suite for BD-700 (`fforest-core::data_contract`).

use std::collections::BTreeSet;

use crate::{
    canonical::{self, Canonical, Value},
    data_contract::*,
    ids::{
        ClaimId, ClaimRef, Digest32, DocRef, EntityId, EventId, Fips,
        FootprintGranularity, FootprintRef, LandbaseId, ParcelId, RequirementId, Sha256, SourceId,
        StandId, UnitId, Url, WeightsDigest,
    },
    money::{FaUnitRef, Financing, Money, MoneyBasis, MoneyBasisId, PriceLevel, TaxBasis},
    sha256::sha256,
    time::{ForestTime, PeriodId, TimeInterval, VintageRef},
    units::{
        EvidenceClass, ExactQty, Interval, Known, MeasUnit, QtyValue, Ratio, RuleEditionId,
        UnknownWhy,
    },
};

fn dig(label: &'static str, b: u8) -> Digest32 {
    Digest32::derive(label, &[b])
}

fn sha(b: u8) -> Sha256 {
    sha256(&[b])
}

fn usd_basis_id() -> MoneyBasisId {
    nominal_pretax_unlevered().id().unwrap()
}

fn nominal_pretax_unlevered() -> MoneyBasis {
    MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    }
}

fn money(cents: i128) -> Money {
    Money {
        unit: FaUnitRef {
            code: "USD".into(),
            version: 0,
        },
        basis: usd_basis_id(),
        mantissa: cents,
    }
}

fn zero_costs() -> CaptureCosts {
    CaptureCosts {
        implementation: money(0),
        transaction: money(0),
        working_capital: money(0),
        financing: money(0),
        inventory_exposure: money(0),
        counterparty_risk: money(0),
    }
}

fn impl_costs(cents: i128) -> CaptureCosts {
    let mut c = zero_costs();
    c.implementation = money(cents);
    c
}

pub(crate) fn ka_fixed_stumpage() -> ValueBridge {
    ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::FixedStumpage,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(0),
        owner_cash: money(0),
        costs_and_risk: zero_costs(),
        net_after_costs_and_risk: money(0),
        party_splits: vec![(CaptureParty::Hauler, money(30_000_000))],
        capture_evidence: EvidenceClass::Measured,
    })
    .unwrap()
}

pub(crate) fn ka_share_50_50() -> ValueBridge {
    ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(15_000_000),
        owner_cash: money(15_000_000),
        costs_and_risk: impl_costs(7_500_000),
        net_after_costs_and_risk: money(7_500_000),
        party_splits: vec![
            (CaptureParty::Landowner, money(15_000_000)),
            (CaptureParty::Hauler, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::ModelledCalibrated,
    })
    .unwrap()
}

pub(crate) fn ka_delivered() -> ValueBridge {
    ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::DeliveredSale,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(30_000_000),
        owner_cash: money(30_000_000),
        costs_and_risk: impl_costs(7_500_000),
        net_after_costs_and_risk: money(22_500_000),
        party_splits: vec![(CaptureParty::Landowner, money(30_000_000))],
        capture_evidence: EvidenceClass::ModelledCalibrated,
    })
    .unwrap()
}

fn base_unit(denominator: ObjectiveDenominator) -> ObjectiveUnit {
    ObjectiveUnit {
        mandate: MandateKind::Reit,
        horizon: Interval::new(
            ForestTime::from_micros(1_700_000_000_000_000),
            ForestTime::from_micros(1_731_536_000_000_000),
        )
        .unwrap(),
        basis: nominal_pretax_unlevered(),
        denominator,
    }
}

fn qty(v: f64, unit: MeasUnit) -> QtyValue {
    QtyValue {
        v,
        unit,
        bases: BTreeSet::new(),
    }
}

fn sample_snapshots() -> Vec<FiaSnapshotRef> {
    vec![
        FiaSnapshotRef {
            state: StateCode::new("AL").unwrap(),
            source: SourceId::new("usfs-fiadb-al").unwrap(),
            release: "2026-Q1".into(),
            content_sha256: sha(1),
        },
        FiaSnapshotRef {
            state: StateCode::new("TX").unwrap(),
            source: SourceId::new("usfs-fiadb-tx").unwrap(),
            release: "2026-Q1".into(),
            content_sha256: sha(2),
        },
    ]
}

fn sample_protocol(dbh_protocol: DbhProtocol) -> StemMeasurementProtocol {
    StemMeasurementProtocol {
        dbh_protocol,
        uphill_leaning_rule: "fia-v9-uphill".into(),
        bark_basis: "outside-bark".into(),
        age_ref: "breast-height".into(),
        measured: true,
    }
}

fn sample_tree(
    status: FiaTreeStatus,
    censoring: CensoringRecord,
    dbh_protocol: DbhProtocol,
) -> FiaPairTree {
    let prev_dbh = if status == FiaTreeStatus::Ingrowth {
        None
    } else {
        Some(qty(8.5, FIA_UNIT_INCHES))
    };
    FiaPairTree {
        species: SpeciesCode(131),
        cond_id: 1,
        prev_dbh,
        dbh: Known::Is(qty(10.25, FIA_UNIT_INCHES)),
        prev_ht: Known::Is(qty(52.0, FIA_UNIT_FEET)),
        ht: Known::Is(qty(61.5, FIA_UNIT_FEET)),
        prev_cr_pct: Known::Is(45),
        tpa: qty(6.0, FIA_UNIT_TREES_PER_ACRE),
        condition_ba: qty(110.5, FIA_UNIT_SQFT_PER_ACRE),
        status,
        at_risk_y: Interval::new(Ratio::new(0, 1).unwrap(), Ratio::new(5, 1).unwrap()).unwrap(),
        censoring,
        cause: CauseProtocol {
            cause_code: Known::Unknown(UnknownWhy::Unrecorded),
            status_edition: "fia-9.1".into(),
        },
        meas_protocol: sample_protocol(dbh_protocol),
    }
}

pub(crate) fn sample_holdout_manifest() -> FiaHoldoutManifest {
    let snaps = sample_snapshots();
    let evalids = vec![
        (StateCode::new("AL").unwrap(), EvalType::ExpCurr, 12300),
        (StateCode::new("AL").unwrap(), EvalType::ExpGrow, 12301),
        (StateCode::new("TX").unwrap(), EvalType::ExpMort, 482302),
        (StateCode::new("TX").unwrap(), EvalType::ExpRemv, 482303),
    ];
    let entries = vec![FiaEpochEntry {
        id: dig("BD-700/fia-holdout-id", 1),
        lineage: dig("BD-700/fia-holdout-lin", 1),
        county: Fips::new("01001").unwrap(),
        prev_meas_year: 2016,
        meas_year: 2021,
        water_mm_y: Known::Is(qty(1350.5, FIA_UNIT_MM_PER_YEAR)),
    }];
    FiaHoldoutManifest::new(
        snaps,
        ForestTime::from_micros(1_704_067_200_000_000),
        "nsvb-2023".into(),
        evalids,
        entries,
    )
    .unwrap()
}

pub(crate) fn sample_fia_corpus() -> FiaPairCorpus {
    let manifest = sample_holdout_manifest();
    let snaps = sample_snapshots();
    let evalids = vec![
        (StateCode::new("AL").unwrap(), EvalType::ExpCurr, 12100),
        (StateCode::new("AL").unwrap(), EvalType::ExpGrow, 12101),
        (StateCode::new("TX").unwrap(), EvalType::ExpMort, 482102),
        (StateCode::new("TX").unwrap(), EvalType::ExpRemv, 482103),
    ];
    let cond = FiaPairCond {
        cond_id: 1,
        condprop: Ratio::new(1, 1).unwrap(),
        slope_pct: Known::Is(8),
        aspect_deg: Known::Is(180),
        si_ft: Known::Is(qty(75.0, FIA_UNIT_FEET)),
        stdage_y: Known::Unknown(UnknownWhy::Unrecorded),
        siteclcd: Known::Unknown(UnknownWhy::Unrecorded),
        fortypcd: 161,
        stdorgcd: 1,
        trtcd: [0, 0, 0],
        site_trees: vec![FiaSiteTree {
            species: SpeciesCode(131),
            dbh: qty(12.5, FIA_UNIT_INCHES),
            ht: qty(74.0, FIA_UNIT_FEET),
            age_at_dbh_y: 25,
        }],
    };
    let stems = vec![
        sample_tree(
            FiaTreeStatus::Survivor,
            CensoringRecord::Uncensored,
            DbhProtocol::FiaBreastHeight4_5Ft,
        ),
        sample_tree(
            FiaTreeStatus::Dead,
            CensoringRecord::IntervalDetected {
                lo_y: Ratio::new(2, 1).unwrap(),
                hi_y: Ratio::new(5, 1).unwrap(),
            },
            DbhProtocol::BcBreastHeight1_3m,
        ),
        sample_tree(
            FiaTreeStatus::Removed,
            CensoringRecord::TimedRemoval {
                removal_y: Ratio::new(7, 2).unwrap(),
            },
            DbhProtocol::RootCollar,
        ),
        sample_tree(
            FiaTreeStatus::Unmatched,
            CensoringRecord::UntimedRemoval,
            DbhProtocol::ExceptionalHeight {
                height_m: qty(1.5, FIA_UNIT_METRES),
            },
        ),
        sample_tree(
            FiaTreeStatus::Ingrowth,
            CensoringRecord::MissingStatus,
            DbhProtocol::FiaBreastHeight4_5Ft,
        ),
    ];
    let row = FiaPairRow {
        id: dig("BD-700/fia-train-id", 1),
        lineage: dig("BD-700/fia-train-lin", 1),
        county: Fips::new("48001").unwrap(),
        prev_meas_year: 2015,
        meas_year: 2020,
        remper_y: Ratio::new(5, 1).unwrap(),
        water_mm_y: Known::Is(qty(1180.0, FIA_UNIT_MM_PER_YEAR)),
        site: Known::Unknown(UnknownWhy::NoEvidence),
        eco_unit: Known::Is(EcoUnitCode("232Fb".into())),
        conds: vec![cond],
        stems,
    };
    FiaPairCorpus::new(
        snaps,
        ForestTime::from_micros(1_704_067_200_000_000),
        "nsvb-2023".into(),
        evalids,
        manifest.manifest_digest,
        vec![row],
    )
    .unwrap()
}

// =========================================================================
// 1. ValueBridge unit tests
// =========================================================================

#[test]
fn value_bridge_identity_holds() {
    for b in [ka_fixed_stumpage(), ka_share_50_50(), ka_delivered()] {
        let bytes = canonical::to_bytes(&b).unwrap();
        let decoded = ValueBridge::from_p8(&bytes).unwrap();
        assert_eq!(decoded, b);
    }
}

#[test]
fn value_bridge_identity_violation_101() {
    let err = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(15_000_000),
        owner_cash: money(15_000_000),
        costs_and_risk: impl_costs(7_500_000),
        net_after_costs_and_risk: money(7_500_001), // off by 1 cent
        party_splits: vec![
            (CaptureParty::Landowner, money(15_000_000)),
            (CaptureParty::Hauler, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err.code().0, 101);
    assert_eq!(err.exit().0, 8);
    assert!(
        err.where_().as_str().contains("residual_minor=-1"),
        "expected 1c residual in locator, got {}",
        err.where_().as_str()
    );
}

#[test]
fn value_bridge_duplicate_party_101() {
    let err = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::FixedStumpage,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(0),
        owner_cash: money(0),
        costs_and_risk: zero_costs(),
        net_after_costs_and_risk: money(0),
        party_splits: vec![
            (CaptureParty::Hauler, money(15_000_000)),
            (CaptureParty::Hauler, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err.code().0, 101);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn value_bridge_new_sorts_parties() {
    let bridge = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(15_000_000),
        owner_cash: money(15_000_000),
        costs_and_risk: impl_costs(7_500_000),
        net_after_costs_and_risk: money(7_500_000),
        party_splits: vec![
            (CaptureParty::Hauler, money(15_000_000)),
            (CaptureParty::Landowner, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::ModelledCalibrated,
    })
    .unwrap();
    assert_eq!(
        bridge.party_splits(),
        &[
            (CaptureParty::Landowner, money(15_000_000)),
            (CaptureParty::Hauler, money(15_000_000)),
        ]
    );
    assert_eq!(
        canonical::to_bytes(&bridge).unwrap(),
        canonical::to_bytes(&ka_share_50_50()).unwrap()
    );
}

#[test]
fn value_bridge_decode_unsorted_218() {
    let mut v = ka_share_50_50().to_value();
    if let Value::Object(ref mut fields) = v {
        let splits = &mut fields
            .iter_mut()
            .find(|(k, _)| k == "party_splits")
            .unwrap()
            .1;
        if let Value::Array(ref mut arr) = *splits {
            arr.reverse();
        }
    }
    let bytes = canonical::encode(&v).unwrap();
    let err = ValueBridge::from_p8(&bytes).unwrap_err();
    assert_eq!(err.code().0, 218);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn value_bridge_splits_sum_101() {
    let err = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(15_000_000),
        owner_cash: money(15_000_000),
        costs_and_risk: impl_costs(7_500_000),
        net_after_costs_and_risk: money(7_500_000),
        party_splits: vec![
            (CaptureParty::Landowner, money(15_000_000)),
            (CaptureParty::Hauler, money(14_999_999)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err.code().0, 101);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn value_bridge_landowner_split_101() {
    let err1 = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(16_000_000),
        owner_cash: money(15_000_000),
        costs_and_risk: impl_costs(7_500_000),
        net_after_costs_and_risk: money(7_500_000),
        party_splits: vec![
            (CaptureParty::Landowner, money(15_000_000)),
            (CaptureParty::Hauler, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err1.code().0, 101);

    let err2 = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::FixedStumpage,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(1),
        owner_cash: money(0),
        costs_and_risk: zero_costs(),
        net_after_costs_and_risk: money(0),
        party_splits: vec![(CaptureParty::Hauler, money(30_000_000))],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err2.code().0, 101);
}

#[test]
fn value_bridge_mixed_currency_116() {
    let mut cad = money(15_000_000);
    cad.unit.code = "CAD".into();
    let err = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: cad.clone(),
        owner_cash: money(15_000_000),
        costs_and_risk: impl_costs(7_500_000),
        net_after_costs_and_risk: money(7_500_000),
        party_splits: vec![
            (CaptureParty::Landowner, cad),
            (CaptureParty::Hauler, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err.code().0, 116);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn value_bridge_mixed_basis_115() {
    let mut other_basis = money(7_500_000);
    other_basis.basis = MoneyBasisId(dig("BD-700/other-basis", 9));
    let mut costs = zero_costs();
    costs.implementation = other_basis;
    let err = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(15_000_000),
        owner_cash: money(15_000_000),
        costs_and_risk: costs,
        net_after_costs_and_risk: money(7_500_000),
        party_splits: vec![
            (CaptureParty::Landowner, money(15_000_000)),
            (CaptureParty::Hauler, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err.code().0, 115);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn value_bridge_overflow_111() {
    let err = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 1),
        mechanism: CaptureMechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 1)),
            assessment: None,
        },
        total_surplus: money(i128::MAX),
        owner_allocation: money(i128::MAX),
        owner_cash: money(i128::MAX),
        costs_and_risk: zero_costs(),
        net_after_costs_and_risk: money(i128::MAX),
        party_splits: vec![
            (CaptureParty::Landowner, money(i128::MAX)),
            (CaptureParty::Hauler, money(1)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err.code().0, 111);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn value_bridge_ka_fixed_stumpage_zero() {
    let b = ka_fixed_stumpage();
    assert_eq!(b.total_surplus().mantissa, 30_000_000);
    assert_eq!(b.owner_allocation().mantissa, 0);
    assert_eq!(b.owner_cash().mantissa, 0);
    assert_eq!(b.net_after_costs_and_risk().mantissa, 0);
}

#[test]
fn value_bridge_ka_share_75k() {
    let b = ka_share_50_50();
    assert_eq!(b.total_surplus().mantissa, 30_000_000);
    assert_eq!(b.owner_allocation().mantissa, 15_000_000);
    assert_eq!(b.owner_cash().mantissa, 15_000_000);
    assert_eq!(b.costs_and_risk().implementation.mantissa, 7_500_000);
    assert_eq!(b.net_after_costs_and_risk().mantissa, 7_500_000);
}

#[test]
fn value_bridge_ka_delivered_225k() {
    let b = ka_delivered();
    assert_eq!(b.total_surplus().mantissa, 30_000_000);
    assert_eq!(b.owner_allocation().mantissa, 30_000_000);
    assert_eq!(b.owner_cash().mantissa, 30_000_000);
    assert_eq!(b.costs_and_risk().implementation.mantissa, 7_500_000);
    assert_eq!(b.net_after_costs_and_risk().mantissa, 22_500_000);
}

#[test]
fn transfer_price_not_counted() {
    // Pure transfer with zero physical change -> total_surplus = 0; counting a positive
    // landowner transfer without offsetting negative party split breaks identity (2) -> 101.
    let err = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/ka-baseline", 2),
        mechanism: CaptureMechanism::MillPartnership,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/ka-physical", 2)),
            assessment: None,
        },
        total_surplus: money(0),
        owner_allocation: money(10_000_000),
        owner_cash: money(10_000_000),
        costs_and_risk: zero_costs(),
        net_after_costs_and_risk: money(10_000_000),
        party_splits: vec![(CaptureParty::Landowner, money(10_000_000))],
        capture_evidence: EvidenceClass::Assumed,
    })
    .unwrap_err();
    assert_eq!(err.code().0, 101);
    assert_eq!(err.exit().0, 8);
}

// =========================================================================
// 2. Objective and risk unit tests
// =========================================================================

#[test]
fn objective_amount_variant_105() {
    let a = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::AggregateEquity),
    };
    let b = ObjectiveValue {
        amount: ObjectiveAmount::RatioVal(Ratio::new(1, 10).unwrap()),
        unit: base_unit(ObjectiveDenominator::AggregateEquity),
    };
    let err = a.compare(&b).unwrap_err();
    assert_eq!(err.code().0, 105);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn objective_denominator_variant_105() {
    let denoms = [
        ObjectiveDenominator::AggregateEquity,
        ObjectiveDenominator::InitialCohortShare {
            ref_shares: ExactQty::new(1_000_000, 0, MeasUnit(21)),
            split_factor: Ratio::new(1, 1).unwrap(),
        },
        ObjectiveDenominator::PerAcre {
            acres: ExactQty::new(50_000, 0, MeasUnit(9)),
        },
        ObjectiveDenominator::ReturnRatio,
    ];
    for i in 0..denoms.len() {
        for j in 0..denoms.len() {
            let lhs = ObjectiveValue {
                amount: ObjectiveAmount::Currency(money(100)),
                unit: base_unit(denoms[i]),
            };
            let rhs = ObjectiveValue {
                amount: ObjectiveAmount::Currency(money(200)),
                unit: base_unit(denoms[j]),
            };
            if i == j {
                assert_eq!(lhs.compare(&rhs).unwrap(), std::cmp::Ordering::Less);
            } else {
                let err = lhs.compare(&rhs).unwrap_err();
                assert_eq!(err.code().0, 105, "pair ({i}, {j}) must refuse 105");
            }
        }
    }
}

#[test]
fn objective_mandate_117() {
    let lhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::AggregateEquity),
    };
    let mut rhs = lhs.clone();
    rhs.unit.mandate = MandateKind::Timo;
    let err = lhs.compare(&rhs).unwrap_err();
    assert_eq!(err.code().0, 117);
    assert!(err.where_().as_str().contains("Reit"));
    assert!(err.where_().as_str().contains("Timo"));
}

#[test]
fn objective_horizon_117() {
    let lhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::AggregateEquity),
    };
    let mut rhs = lhs.clone();
    rhs.unit.horizon = Interval::new(
        ForestTime::from_micros(1_700_000_000_000_000),
        ForestTime::from_micros(1_763_072_000_000_000),
    )
    .unwrap();
    let err = lhs.compare(&rhs).unwrap_err();
    assert_eq!(err.code().0, 117);
    assert!(err.where_().as_str().contains("1731536000000000"));
    assert!(err.where_().as_str().contains("1763072000000000"));
}

#[test]
fn objective_money_basis_117() {
    let lhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::AggregateEquity),
    };
    let mut rhs = lhs.clone();
    rhs.unit.basis.financing = Financing::Levered;
    let lhs_hex = lhs.unit.basis.id().unwrap().0.to_hex();
    let rhs_hex = rhs.unit.basis.id().unwrap().0.to_hex();
    let err = lhs.compare(&rhs).unwrap_err();
    assert_eq!(err.code().0, 117);
    assert!(err.where_().as_str().contains(&lhs_hex[..12]));
    assert!(err.where_().as_str().contains(&rhs_hex[..12]));
}

#[test]
fn objective_ref_shares_117() {
    let lhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::InitialCohortShare {
            ref_shares: ExactQty::new(1_000_000, 0, MeasUnit(21)),
            split_factor: Ratio::new(1, 1).unwrap(),
        }),
    };
    let rhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::InitialCohortShare {
            ref_shares: ExactQty::new(2_000_000, 0, MeasUnit(21)),
            split_factor: Ratio::new(1, 1).unwrap(),
        }),
    };
    let err = lhs.compare(&rhs).unwrap_err();
    assert_eq!(err.code().0, 117);
    assert!(err.where_().as_str().contains("1000000"));
    assert!(err.where_().as_str().contains("2000000"));
}

#[test]
fn objective_split_factor_117() {
    let lhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::InitialCohortShare {
            ref_shares: ExactQty::new(1_000_000, 0, MeasUnit(21)),
            split_factor: Ratio::new(1, 1).unwrap(),
        }),
    };
    let rhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::InitialCohortShare {
            ref_shares: ExactQty::new(1_000_000, 0, MeasUnit(21)),
            split_factor: Ratio::new(2, 1).unwrap(),
        }),
    };
    let err = lhs.compare(&rhs).unwrap_err();
    assert_eq!(err.code().0, 117);
    assert!(err.where_().as_str().contains("1/1"));
    assert!(err.where_().as_str().contains("2/1"));
}

#[test]
fn objective_acres_117() {
    let lhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::PerAcre {
            acres: ExactQty::new(50_000, 0, MeasUnit(9)),
        }),
    };
    let rhs = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(100)),
        unit: base_unit(ObjectiveDenominator::PerAcre {
            acres: ExactQty::new(75_000, 0, MeasUnit(9)),
        }),
    };
    let err = lhs.compare(&rhs).unwrap_err();
    assert_eq!(err.code().0, 117);
    assert!(err.where_().as_str().contains("50000"));
    assert!(err.where_().as_str().contains("75000"));
}

#[test]
fn cvar_limit_is_risk_budget() {
    let rb = RiskBudget {
        alpha: Ratio::new(1, 20).unwrap(),
        max_loss: ObjectiveValue {
            amount: ObjectiveAmount::Currency(money(-5_000_000)),
            unit: base_unit(ObjectiveDenominator::AggregateEquity),
        },
        cohort_ref_shares: Some(ExactQty::new(1_000_000, 0, MeasUnit(21))),
    };
    let cl: CvarLimit = rb.clone();
    assert_eq!(canonical::to_bytes(&rb).unwrap(), canonical::to_bytes(&cl).unwrap());
}

#[test]
fn risk_preference_roundtrip() {
    let mm = RiskPreference::MinimaxVsStatusQuo;
    let mm_bytes = mm.p8_bytes().unwrap();
    assert_eq!(mm_bytes, br#""MinimaxVsStatusQuo""#);
    assert_eq!(canonical::from_bytes::<RiskPreference>(&mm_bytes).unwrap(), mm);

    let wf = RiskPreference::WeightedFamily {
        weights: WeightsDigest(dig("BD-700/weights", 1)),
        grant: dig("BD-700/grant", 2),
    };
    let wf_bytes = wf.p8_bytes().unwrap();
    let wf_str = std::str::from_utf8(&wf_bytes).unwrap();
    assert!(wf_str.starts_with(r#"{"WeightedFamily":{"grant":""#));
    assert!(wf_str.contains(&dig("BD-700/weights", 1).to_hex()));
    assert!(wf_str.contains(&dig("BD-700/grant", 2).to_hex()));
    assert_eq!(canonical::from_bytes::<RiskPreference>(&wf_bytes).unwrap(), wf);
}

// =========================================================================
// 3. QoE unit tests
// =========================================================================

fn sample_qoe_flag(class: u8, kind: QoeFindingKind, basis: ValuationBasis) -> QoeFlag {
    QoeFlag {
        class,
        kind,
        basis,
        metric: ClaimRef {
            id: ClaimId(dig("BD-700/qoe-metric", class)),
            assessment: None,
        },
        threshold: ClaimRef {
            id: ClaimId(dig("BD-700/qoe-thresh", class)),
            assessment: None,
        },
        rules_version: RuleEditionId("qoe-2026-v1".into()),
    }
}

fn sample_qoe_report() -> QoeCheckReport {
    let classes: [Vec<QoeFlag>; 9] = [
        vec![sample_qoe_flag(
            1,
            QoeFindingKind::Diagnostic,
            ValuationBasis::BookHistoricalCost,
        )],
        vec![sample_qoe_flag(
            2,
            QoeFindingKind::Misclassification,
            ValuationBasis::ManagementEconomicValue,
        )],
        vec![],
        vec![sample_qoe_flag(
            4,
            QoeFindingKind::PolicyBreach,
            ValuationBasis::TaxTimberBasis,
        )],
        vec![sample_qoe_flag(
            5,
            QoeFindingKind::ModelUnknown,
            ValuationBasis::ReplacementCost,
        )],
        vec![sample_qoe_flag(
            6,
            QoeFindingKind::EvidenceFailure,
            ValuationBasis::NetRealizableValue,
        )],
        vec![],
        vec![],
        vec![],
    ];
    QoeCheckReport::new(
        EntityId::new("entity-south-reit").unwrap(),
        PeriodId::quarter(2026, 2).unwrap(),
        RuleEditionId("qoe-2026-v1".into()),
        usd_basis_id(),
        Interval::new(
            ForestTime::from_micros(1_774_915_200_000_000),
            ForestTime::from_micros(1_782_777_600_000_000),
        )
        .unwrap(),
        classes,
        dig("BD-700/qoe-pack", 1),
    )
    .unwrap()
}

#[test]
fn qoe_report_nine_slots() {
    let report = sample_qoe_report();
    assert_eq!(report.classes.len(), 9);
    let bytes = canonical::to_bytes(&report).unwrap();
    let decoded: QoeCheckReport = canonical::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, report);

    // 8 slots instead of 9 rejected on decode.
    let mut v = report.to_value();
    if let Value::Object(ref mut fields) = v {
        let cls = &mut fields.iter_mut().find(|(k, _)| k == "classes").unwrap().1;
        if let Value::Array(ref mut arr) = *cls {
            arr.pop();
        }
    }
    let bad = canonical::encode(&v).unwrap();
    assert_eq!(canonical::from_bytes::<QoeCheckReport>(&bad).unwrap_err().code(), 218);
}

#[test]
fn qoe_flag_class_matches_slot() {
    let mut bad = sample_qoe_report();
    bad.classes[0].push(sample_qoe_flag(
        3,
        QoeFindingKind::Diagnostic,
        ValuationBasis::BookHistoricalCost,
    ));
    assert_eq!(bad.validate().unwrap_err().code().0, 218);
    assert_eq!(canonical::to_bytes(&bad).unwrap_err().code(), 218);
}

#[test]
fn qoe_class_out_of_range() {
    for bad_class in [0_u8, 10_u8] {
        let f = sample_qoe_flag(
            bad_class,
            QoeFindingKind::Diagnostic,
            ValuationBasis::BookHistoricalCost,
        );
        assert!(f.validate().is_err());
        assert_eq!(canonical::to_bytes(&f).unwrap_err().code(), 218);
    }
}

#[test]
fn qoe_empty_slot_clear() {
    let report = sample_qoe_report();
    assert_eq!(report.is_class_clear(1), Some(false));
    assert_eq!(report.is_class_clear(3), Some(true));
    assert_eq!(report.is_class_clear(9), Some(true));
    assert_eq!(report.is_class_clear(0), None);
    assert_eq!(report.is_class_clear(10), None);
}

// =========================================================================
// 4. Rights unit tests
// =========================================================================

#[test]
fn rights_bundle_roundtrip() {
    let fp_exact = FootprintRef {
        landbase: LandbaseId(dig("BD-700/lb", 1)),
        atoms: dig("BD-700/atoms", 1),
        granularity: FootprintGranularity::ExactFaces {
            faces: dig("BD-700/faces", 1),
        },
    };
    let fp_env = FootprintRef {
        landbase: LandbaseId(dig("BD-700/lb", 1)),
        atoms: dig("BD-700/atoms", 2),
        granularity: FootprintGranularity::ConservativeEnvelope {
            faces: dig("BD-700/faces", 2),
            area_slack_cm2: 12_500,
        },
    };
    let iv = TimeInterval::new(
        ForestTime::from_micros(1_700_000_000_000_000),
        ForestTime::from_micros(1_800_000_000_000_000),
    )
    .unwrap();
    let doc = DocRef::Stored {
        cas: dig("BD-700/deed", 1),
        locator: Url::parse("https://records.example/deed-1").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let bundle = RightsBundle {
        parcel: ParcelId::new("parcel-ga-001").unwrap(),
        as_of: ForestTime::from_micros(1_710_000_000_000_000),
        rights: vec![
            (RightKind::Timber, fp_exact, iv, Some(doc)),
            (RightKind::Carbon, fp_env, iv, None),
        ],
    };
    let bytes = canonical::to_bytes(&bundle).unwrap();
    let decoded: RightsBundle = canonical::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, bundle);
}

#[test]
fn income_stream_none_instrument_assertion_floor() {
    let doc = DocRef::ReferenceOnly {
        sha256: sha(9),
        locator: Url::parse("urn:forest:lease:01").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let without_doc = IncomeStream {
        right: RightKind::Hunting,
        class: IncomeClass::Recurring,
        terms: ClaimRef {
            id: ClaimId(dig("BD-700/terms", 1)),
            assessment: None,
        },
        inputs: vec![ClaimRef {
            id: ClaimId(dig("BD-700/world", 1)),
            assessment: None,
        }],
        instrument: None,
    };
    assert_eq!(without_doc.terms_floor_class(), Some(EvidenceClass::Assertion));

    let with_doc = IncomeStream {
        instrument: Some(doc),
        ..without_doc.clone()
    };
    assert_eq!(with_doc.terms_floor_class(), None);

    for s in [without_doc, with_doc] {
        let b = canonical::to_bytes(&s).unwrap();
        assert_eq!(canonical::from_bytes::<IncomeStream>(&b).unwrap(), s);
    }
}

// =========================================================================
// 5. FIA pair-corpus unit tests
// =========================================================================

#[test]
fn fia_dtos_roundtrip() {
    let manifest = sample_holdout_manifest();
    let m_bytes = manifest.to_p8().unwrap();
    assert_eq!(FiaHoldoutManifest::from_p8(&m_bytes).unwrap(), manifest);

    let corpus = sample_fia_corpus();
    let c_bytes = corpus.to_p8().unwrap();
    assert_eq!(FiaPairCorpus::from_p8(&c_bytes).unwrap(), corpus);
}

#[test]
fn fia_prev_dbh_none_iff_ingrowth_218() {
    let mut bad_survivor = sample_tree(
        FiaTreeStatus::Survivor,
        CensoringRecord::Uncensored,
        DbhProtocol::FiaBreastHeight4_5Ft,
    );
    bad_survivor.prev_dbh = None;
    assert_eq!(bad_survivor.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&bad_survivor.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<FiaPairTree>(&raw).unwrap_err().code(), 218);

    let mut bad_ingrowth = sample_tree(
        FiaTreeStatus::Ingrowth,
        CensoringRecord::Uncensored,
        DbhProtocol::FiaBreastHeight4_5Ft,
    );
    bad_ingrowth.prev_dbh = Some(qty(5.0, FIA_UNIT_INCHES));
    assert_eq!(bad_ingrowth.clone().check().unwrap_err().code().0, 218);
    let raw2 = canonical::encode(&bad_ingrowth.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<FiaPairTree>(&raw2).unwrap_err().code(), 218);
}

#[test]
fn fia_fixed_units_218() {
    // 1. DBH in metres instead of inches (construction + decode)
    let mut t_dbh = sample_tree(
        FiaTreeStatus::Survivor,
        CensoringRecord::Uncensored,
        DbhProtocol::FiaBreastHeight4_5Ft,
    );
    t_dbh.dbh = Known::Is(qty(0.25, FIA_UNIT_METRES));
    assert_eq!(t_dbh.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&t_dbh.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<FiaPairTree>(&raw).unwrap_err().code(), 218);

    // 2. Height in metres instead of feet
    let mut t_ht = sample_tree(
        FiaTreeStatus::Survivor,
        CensoringRecord::Uncensored,
        DbhProtocol::FiaBreastHeight4_5Ft,
    );
    t_ht.ht = Known::Is(qty(18.0, FIA_UNIT_METRES));
    assert_eq!(t_ht.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&t_ht.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<FiaPairTree>(&raw).unwrap_err().code(), 218);

    // 3. TPA in wrong unit (e.g., per ha instead of trees/ac)
    let mut t_tpa = sample_tree(
        FiaTreeStatus::Survivor,
        CensoringRecord::Uncensored,
        DbhProtocol::FiaBreastHeight4_5Ft,
    );
    t_tpa.tpa = qty(15.0, MeasUnit(10));
    assert_eq!(t_tpa.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&t_tpa.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<FiaPairTree>(&raw).unwrap_err().code(), 218);

    // 4. Basal area in wrong unit (m²/ha instead of ft²/ac)
    let mut t_ba = sample_tree(
        FiaTreeStatus::Survivor,
        CensoringRecord::Uncensored,
        DbhProtocol::FiaBreastHeight4_5Ft,
    );
    t_ba.condition_ba = qty(25.0, MeasUnit(8));
    assert_eq!(t_ba.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&t_ba.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<FiaPairTree>(&raw).unwrap_err().code(), 218);

    // 5. Water in inches instead of mm/yr
    let mut entry = sample_holdout_manifest().entries[0].clone();
    entry.water_mm_y = Known::Is(qty(50.0, FIA_UNIT_INCHES));
    assert_eq!(entry.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&entry.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<FiaEpochEntry>(&raw).unwrap_err().code(), 218);

    // 6. ExceptionalHeight in feet instead of metres
    let bad_proto = DbhProtocol::ExceptionalHeight {
        height_m: qty(4.5, FIA_UNIT_FEET),
    };
    assert_eq!(bad_proto.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&bad_proto.to_value()).unwrap();
    assert_eq!(canonical::from_bytes::<DbhProtocol>(&raw).unwrap_err().code(), 218);

    // 7. SiteTree dbh/ht wrong units + Cond si_ft wrong unit
    assert_eq!(
        FiaSiteTree::new(
            SpeciesCode(131),
            qty(12.0, FIA_UNIT_METRES),
            qty(70.0, FIA_UNIT_FEET),
            20,
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let mut cond = sample_fia_corpus().pairs[0].conds[0].clone();
    cond.si_ft = Known::Is(qty(23.0, FIA_UNIT_METRES));
    assert_eq!(cond.clone().check().unwrap_err().code().0, 218);
}

#[test]
fn fia_snapshots_sorted_218() {
    let mut unsorted = sample_snapshots();
    unsorted.reverse(); // TX before AL
    assert_eq!(
        FiaPairCorpus::compute_snapshot_sha256(&unsorted)
            .unwrap_err()
            .code()
            .0,
        218
    );
    let mut corpus = sample_fia_corpus();
    corpus.snapshots = unsorted.clone();
    corpus.snapshot_sha256 = sha256(&canonical::to_bytes(&unsorted).unwrap());
    let raw = canonical::encode(&corpus.to_value()).unwrap();
    assert_eq!(FiaPairCorpus::from_p8(&raw).unwrap_err().code().0, 218);
}

#[test]
fn fia_snapshot_sha256() {
    let corpus = sample_fia_corpus();
    let expected = sha256(&canonical::to_bytes(&corpus.snapshots).unwrap());
    assert_eq!(corpus.snapshot_sha256, expected);

    let mut bad = corpus.clone();
    bad.snapshot_sha256 = sha(99);
    let raw = canonical::encode(&bad.to_value()).unwrap();
    assert_eq!(FiaPairCorpus::from_p8(&raw).unwrap_err().code().0, 218);
}

#[test]
fn fia_manifest_digest_omits_self() {
    let manifest = sample_holdout_manifest();
    let mut val = manifest.to_value();
    if let Value::Object(ref mut fields) = val {
        fields.retain(|(k, _)| k != "manifest_digest");
    }
    let body_bytes = canonical::encode(&val).unwrap();
    let expected = Digest32::derive("FMT-FIAPAIR-1", &body_bytes);
    assert_eq!(manifest.manifest_digest, expected);
    assert_eq!(sample_fia_corpus().holdout, manifest.manifest_digest);
}

#[test]
fn fia_corpus_digest() {
    let corpus = sample_fia_corpus();
    let bytes = corpus.to_p8().unwrap();
    assert_eq!(
        corpus.digest().unwrap(),
        Digest32::derive("FMT-FIAPAIR-1", &bytes)
    );
}

#[test]
fn fia_evalids_one_per_state_type() {
    let manifest = sample_holdout_manifest();
    let err = FiaPairCorpus::new(
        sample_snapshots(),
        ForestTime::from_micros(1_704_067_200_000_000),
        "nsvb-2023".into(),
        vec![
            (StateCode::new("AL").unwrap(), EvalType::ExpCurr, 100),
            (StateCode::new("AL").unwrap(), EvalType::ExpCurr, 101),
        ],
        manifest.manifest_digest,
        vec![],
    )
    .unwrap_err();
    assert_eq!(err.code().0, 218);
}

#[test]
fn fia_site_unknown_no_evidence() {
    let corpus = sample_fia_corpus();
    assert_eq!(corpus.pairs[0].site, Known::Unknown(UnknownWhy::NoEvidence));
    let rt = FiaPairCorpus::from_p8(&corpus.to_p8().unwrap()).unwrap();
    assert_eq!(rt.pairs[0].site, Known::Unknown(UnknownWhy::NoEvidence));
}

#[test]
fn fia_cond_stdage_siteclcd_unrecorded() {
    let corpus = sample_fia_corpus();
    let c = &corpus.pairs[0].conds[0];
    assert_eq!(c.stdage_y, Known::Unknown(UnknownWhy::Unrecorded));
    assert_eq!(c.siteclcd, Known::Unknown(UnknownWhy::Unrecorded));
    let rt = FiaPairCorpus::from_p8(&corpus.to_p8().unwrap()).unwrap();
    assert_eq!(rt.pairs[0].conds[0].stdage_y, Known::Unknown(UnknownWhy::Unrecorded));
    assert_eq!(rt.pairs[0].conds[0].siteclcd, Known::Unknown(UnknownWhy::Unrecorded));
}

#[test]
fn fia_id_lineage_opaque() {
    let mut entry = sample_holdout_manifest().entries[0].clone();
    entry.id = Digest32([0x00; 32]);
    entry.lineage = Digest32([0xff; 32]);
    let b = canonical::to_bytes(&entry).unwrap();
    let rt: FiaEpochEntry = canonical::from_bytes(&b).unwrap();
    assert_eq!(rt.id, Digest32([0x00; 32]));
    assert_eq!(rt.lineage, Digest32([0xff; 32]));
}

// =========================================================================
// 6. TreeMap unit tests
// =========================================================================

pub(crate) fn sample_treemap_prior() -> TreeMapStandPrior {
    TreeMapStandPrior {
        stand: StandId::new("stand-al-042").unwrap(),
        vintage: VintageRef {
            source: SourceId::new("usfs-treemap").unwrap(),
            tag: "2020-v1".into(),
        },
        mix: vec![(101, 250_000_000), (204, 150_000_000)],
        lists: vec![
            (
                101,
                vec![(SpeciesCode(131), 8, 120.5_f32), (SpeciesCode(131), 10, 85.25_f32)],
            ),
            (204, vec![(SpeciesCode(111), 6, 40.0_f32)]),
        ],
    }
    .check()
    .unwrap()
}

#[test]
fn tree_map_stand_prior_roundtrip() {
    let prior = sample_treemap_prior();
    let bytes = prior.to_p8().unwrap();
    let rt = TreeMapStandPrior::from_p8(&bytes).unwrap();
    assert_eq!(rt, prior);
}

#[test]
fn tree_map_mix_unsorted_218() {
    let mut unsorted_mix = sample_treemap_prior();
    unsorted_mix.mix.reverse();
    assert_eq!(unsorted_mix.clone().check().unwrap_err().code().0, 218);
    let raw = canonical::encode(&unsorted_mix.to_value()).unwrap();
    assert_eq!(TreeMapStandPrior::from_p8(&raw).unwrap_err().code().0, 218);

    let mut dup_mix = sample_treemap_prior();
    dup_mix.mix = vec![(101, 100), (101, 200)];
    assert_eq!(dup_mix.clone().check().unwrap_err().code().0, 218);

    let mut unsorted_lists = sample_treemap_prior();
    unsorted_lists.lists.reverse();
    assert_eq!(unsorted_lists.clone().check().unwrap_err().code().0, 218);
    let raw2 = canonical::encode(&unsorted_lists.to_value()).unwrap();
    assert_eq!(TreeMapStandPrior::from_p8(&raw2).unwrap_err().code().0, 218);
}

#[test]
fn tree_map_tpa_nonfinite_218() {
    for bad_tpa in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut p = sample_treemap_prior();
        p.lists[0].1[0].2 = bad_tpa;
        assert_eq!(p.clone().check().unwrap_err().code().0, 218);
        assert_eq!(p.to_p8().unwrap_err().code().0, 218);
    }
}

// =========================================================================
// 7. Notice unit test
// =========================================================================

pub(crate) fn sample_notice() -> PlanLineStaleNotice {
    PlanLineStaleNotice {
        unit: UnitId(42),
        requirement: RequirementId(dig("BD-700/req", 1)),
        event: EventId(dig("BD-700/evt", 1)),
        unit_epoch: 7,
        at: ForestTime::from_micros(1_735_689_600_000_000),
    }
}

#[test]
fn plan_line_stale_notice_roundtrip() {
    let n = sample_notice();
    let bytes = canonical::to_bytes(&n).unwrap();
    let rt: PlanLineStaleNotice = canonical::from_bytes(&bytes).unwrap();
    assert_eq!(rt, n);
}

// =========================================================================
// 8. Frozen P-8 goldens round-trip & SHA256SUMS verification
// =========================================================================

#[test]
fn goldens_p8_roundtrip_all_dtos() {
    let sums = include_str!("../../../../tests/golden/data_contract/SHA256SUMS");
    let cases: [(&str, &[u8]); 18] = [
        (
            "value_bridge_ka_fixed_stumpage.json",
            include_bytes!("../../../../tests/golden/data_contract/value_bridge_ka_fixed_stumpage.json"),
        ),
        (
            "value_bridge_ka_share_50_50.json",
            include_bytes!("../../../../tests/golden/data_contract/value_bridge_ka_share_50_50.json"),
        ),
        (
            "value_bridge_ka_delivered.json",
            include_bytes!("../../../../tests/golden/data_contract/value_bridge_ka_delivered.json"),
        ),
        (
            "value_bridge_all_parties.json",
            include_bytes!("../../../../tests/golden/data_contract/value_bridge_all_parties.json"),
        ),
        (
            "capture_mechanisms_all.json",
            include_bytes!("../../../../tests/golden/data_contract/capture_mechanisms_all.json"),
        ),
        (
            "objective_currency_cohort.json",
            include_bytes!("../../../../tests/golden/data_contract/objective_currency_cohort.json"),
        ),
        (
            "objective_ratio_per_acre.json",
            include_bytes!("../../../../tests/golden/data_contract/objective_ratio_per_acre.json"),
        ),
        (
            "objective_units_all.json",
            include_bytes!("../../../../tests/golden/data_contract/objective_units_all.json"),
        ),
        (
            "risk_budget_cvar_limit.json",
            include_bytes!("../../../../tests/golden/data_contract/risk_budget_cvar_limit.json"),
        ),
        (
            "risk_preference_minimax.json",
            include_bytes!("../../../../tests/golden/data_contract/risk_preference_minimax.json"),
        ),
        (
            "risk_preference_weighted.json",
            include_bytes!("../../../../tests/golden/data_contract/risk_preference_weighted.json"),
        ),
        (
            "qoe_check_report.json",
            include_bytes!("../../../../tests/golden/data_contract/qoe_check_report.json"),
        ),
        (
            "rights_bundle.json",
            include_bytes!("../../../../tests/golden/data_contract/rights_bundle.json"),
        ),
        (
            "income_streams.json",
            include_bytes!("../../../../tests/golden/data_contract/income_streams.json"),
        ),
        (
            "fia_holdout_manifest.json",
            include_bytes!("../../../../tests/golden/data_contract/fia_holdout_manifest.json"),
        ),
        (
            "fia_pair_corpus.json",
            include_bytes!("../../../../tests/golden/data_contract/fia_pair_corpus.json"),
        ),
        (
            "tree_map_stand_prior.json",
            include_bytes!("../../../../tests/golden/data_contract/tree_map_stand_prior.json"),
        ),
        (
            "plan_line_stale_notice.json",
            include_bytes!("../../../../tests/golden/data_contract/plan_line_stale_notice.json"),
        ),
    ];

    fn check_rt<T: Canonical>(bytes: &[u8], name: &str) {
        let decoded: T = canonical::from_bytes(bytes)
            .unwrap_or_else(|e| panic!("failed to decode golden {name}: {e}"));
        let reencoded = canonical::to_bytes(&decoded)
            .unwrap_or_else(|e| panic!("failed to re-encode golden {name}: {e}"));
        assert_eq!(reencoded, bytes, "byte mismatch on golden {name}");
    }

    for (name, bytes) in cases {
        let hex = sha256(bytes).to_hex();
        let expected_line = format!("{hex}  {name}");
        assert!(
            sums.lines().any(|l| l == expected_line),
            "SHA256SUMS missing {expected_line}"
        );
        match name {
            "value_bridge_ka_fixed_stumpage.json"
            | "value_bridge_ka_share_50_50.json"
            | "value_bridge_ka_delivered.json"
            | "value_bridge_all_parties.json" => {
                let vb = ValueBridge::from_p8(bytes).unwrap();
                assert_eq!(canonical::to_bytes(&vb).unwrap(), bytes);
            }
            "capture_mechanisms_all.json" => check_rt::<Vec<CaptureMechanism>>(bytes, name),
            "objective_currency_cohort.json" | "objective_ratio_per_acre.json" => {
                check_rt::<ObjectiveValue>(bytes, name)
            }
            "objective_units_all.json" => check_rt::<Vec<ObjectiveUnit>>(bytes, name),
            "risk_budget_cvar_limit.json" => check_rt::<RiskBudget>(bytes, name),
            "risk_preference_minimax.json" | "risk_preference_weighted.json" => {
                check_rt::<RiskPreference>(bytes, name)
            }
            "qoe_check_report.json" => check_rt::<QoeCheckReport>(bytes, name),
            "rights_bundle.json" => check_rt::<RightsBundle>(bytes, name),
            "income_streams.json" => check_rt::<Vec<IncomeStream>>(bytes, name),
            "fia_holdout_manifest.json" => {
                let m = FiaHoldoutManifest::from_p8(bytes).unwrap();
                assert_eq!(m.to_p8().unwrap(), bytes);
                assert_eq!(m.manifest_digest, m.compute_manifest_digest().unwrap());
            }
            "fia_pair_corpus.json" => {
                let c = FiaPairCorpus::from_p8(bytes).unwrap();
                assert_eq!(c.to_p8().unwrap(), bytes);
                assert_eq!(
                    c.digest().unwrap(),
                    Digest32::derive(FMT_FIAPAIR_1_DOMAIN, bytes)
                );
            }
            "tree_map_stand_prior.json" => {
                let t = TreeMapStandPrior::from_p8(bytes).unwrap();
                assert_eq!(t.to_p8().unwrap(), bytes);
            }
            "plan_line_stale_notice.json" => check_rt::<PlanLineStaleNotice>(bytes, name),
            _ => unreachable!("unexpected golden {name}"),
        }
    }
    assert_eq!(sums.lines().count(), cases.len());
}
