//! Pure stdin/stdout probe for BD-700 (`e2e/data_contract.sh`).
//! ZERO filesystem or environment access (S0 capability discipline).
//!
//! Protocol (one JSON object per line on stdin -> one JSON object per line on stdout):
//! - `{"op":"dump_goldens"}` -> emits one line per golden fixture: `{"name":...,"kind":...,"p8":...}`
//! - `{"op":"roundtrip","kind":...,"p8":...}` -> decodes P-8 bytes, re-encodes, checks byte equality
//! - `{"op":"ka_checks"}` -> runs the 3 $300k KA ValueBridge identity checks & refusal checks
//! - `{"op":"fia_digests","manifest_p8":...,"corpus_p8":...}` -> verifies snapshot_sha256,
//!   manifest_digest (omitting self), corpus.holdout == manifest_digest, and corpus.digest()

use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};

use fforest_core::{
    canonical::{self, Canonical, Value},
    data_contract::*,
    ids::{
        ClaimId, ClaimRef, Digest32, DocRef, EntityId, EventId, Fips, FootprintGranularity,
        FootprintRef, LandbaseId, ParcelId, RequirementId, Sha256, SourceId, StandId, UnitId, Url,
        WeightsDigest,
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

fn nominal_basis() -> MoneyBasis {
    MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    }
}

fn usd_basis_id() -> MoneyBasisId {
    nominal_basis().id().unwrap()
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

fn qty(v: f64, unit: MeasUnit) -> QtyValue {
    QtyValue {
        v,
        unit,
        bases: BTreeSet::new(),
    }
}

fn ka_fixed() -> ValueBridge {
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

fn ka_share() -> ValueBridge {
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

fn ka_delivered() -> ValueBridge {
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

fn sample_goldens() -> Vec<(&'static str, &'static str, Vec<u8>)> {
    let horizon = Interval::new(
        ForestTime::from_micros(1_700_000_000_000_000),
        ForestTime::from_micros(1_731_536_000_000_000),
    )
    .unwrap();
    let basis = nominal_basis();

    let vb_all_parties = ValueBridge::new(ValueBridgeInput {
        baseline: dig("BD-700/all-parties-base", 1),
        mechanism: CaptureMechanism::CompetitiveBid,
        physical: ClaimRef {
            id: ClaimId(dig("BD-700/all-parties-phys", 1)),
            assessment: Some(dig("BD-700/all-parties-assm", 1)),
        },
        total_surplus: money(50_000_000),
        owner_allocation: money(20_000_000),
        owner_cash: money(20_000_000),
        costs_and_risk: CaptureCosts {
            implementation: money(1_000_000),
            transaction: money(500_000),
            working_capital: money(250_000),
            financing: money(150_000),
            inventory_exposure: money(100_000),
            counterparty_risk: money(50_000),
        },
        net_after_costs_and_risk: money(17_950_000),
        party_splits: vec![
            (CaptureParty::Landowner, money(20_000_000)),
            (CaptureParty::Logger, money(10_000_000)),
            (CaptureParty::Hauler, money(8_000_000)),
            (CaptureParty::Mill, money(7_000_000)),
            (CaptureParty::Buyer, money(5_000_000)),
        ],
        capture_evidence: EvidenceClass::Measured,
    })
    .unwrap();

    let mechanisms = vec![
        CaptureMechanism::FixedStumpage,
        CaptureMechanism::DeliveredSale,
        CaptureMechanism::CompetitiveBid,
        CaptureMechanism::QualityRevelation,
        CaptureMechanism::ContingentIndex,
        CaptureMechanism::SharingContract,
        CaptureMechanism::MillPartnership,
        CaptureMechanism::Integration,
    ];

    let obj_currency_cohort = ObjectiveValue {
        amount: ObjectiveAmount::Currency(money(12_500_000)),
        unit: ObjectiveUnit {
            mandate: MandateKind::Reit,
            horizon,
            basis: basis.clone(),
            denominator: ObjectiveDenominator::InitialCohortShare {
                ref_shares: ExactQty::new(1_000_000, 0, MeasUnit(21)),
                split_factor: Ratio::new(1, 1).unwrap(),
            },
        },
    };

    let obj_ratio_per_acre = ObjectiveValue {
        amount: ObjectiveAmount::RatioVal(Ratio::new(87, 1000).unwrap()),
        unit: ObjectiveUnit {
            mandate: MandateKind::Timo,
            horizon,
            basis: basis.clone(),
            denominator: ObjectiveDenominator::PerAcre {
                acres: ExactQty::new(50_000, 0, MeasUnit(9)),
            },
        },
    };

    let obj_units_all = vec![
        ObjectiveUnit {
            mandate: MandateKind::Reit,
            horizon,
            basis: basis.clone(),
            denominator: ObjectiveDenominator::AggregateEquity,
        },
        ObjectiveUnit {
            mandate: MandateKind::Timo,
            horizon,
            basis: basis.clone(),
            denominator: ObjectiveDenominator::InitialCohortShare {
                ref_shares: ExactQty::new(1_000_000, 0, MeasUnit(21)),
                split_factor: Ratio::new(3, 2).unwrap(),
            },
        },
        ObjectiveUnit {
            mandate: MandateKind::Family,
            horizon,
            basis: basis.clone(),
            denominator: ObjectiveDenominator::PerAcre {
                acres: ExactQty::new(12_500, 0, MeasUnit(9)),
            },
        },
        ObjectiveUnit {
            mandate: MandateKind::Crown,
            horizon,
            basis: basis.clone(),
            denominator: ObjectiveDenominator::ReturnRatio,
        },
        ObjectiveUnit {
            mandate: MandateKind::Asset,
            horizon,
            basis,
            denominator: ObjectiveDenominator::AggregateEquity,
        },
    ];

    let risk_budget: CvarLimit = RiskBudget {
        alpha: Ratio::new(1, 20).unwrap(),
        max_loss: obj_currency_cohort.clone(),
        cohort_ref_shares: Some(ExactQty::new(1_000_000, 0, MeasUnit(21))),
    };

    let rp_minimax = RiskPreference::MinimaxVsStatusQuo;
    let rp_weighted = RiskPreference::WeightedFamily {
        weights: WeightsDigest(dig("BD-700/weights", 1)),
        grant: dig("BD-700/grant", 2),
    };

    let mk_flag = |class: u8, kind: QoeFindingKind, vbasis: ValuationBasis| QoeFlag {
        class,
        kind,
        basis: vbasis,
        metric: ClaimRef {
            id: ClaimId(dig("BD-700/qoe-metric", class)),
            assessment: None,
        },
        threshold: ClaimRef {
            id: ClaimId(dig("BD-700/qoe-thresh", class)),
            assessment: None,
        },
        rules_version: RuleEditionId("qoe-2026-v1".into()),
    };
    let qoe_report = QoeCheckReport::new(
        EntityId::new("entity-south-reit").unwrap(),
        PeriodId::quarter(2026, 2).unwrap(),
        RuleEditionId("qoe-2026-v1".into()),
        usd_basis_id(),
        Interval::new(
            ForestTime::from_micros(1_774_915_200_000_000),
            ForestTime::from_micros(1_782_777_600_000_000),
        )
        .unwrap(),
        [
            vec![mk_flag(
                1,
                QoeFindingKind::Diagnostic,
                ValuationBasis::BookHistoricalCost,
            )],
            vec![mk_flag(
                2,
                QoeFindingKind::Misclassification,
                ValuationBasis::ManagementEconomicValue,
            )],
            vec![],
            vec![mk_flag(
                4,
                QoeFindingKind::PolicyBreach,
                ValuationBasis::TaxTimberBasis,
            )],
            vec![mk_flag(
                5,
                QoeFindingKind::ModelUnknown,
                ValuationBasis::ReplacementCost,
            )],
            vec![mk_flag(
                6,
                QoeFindingKind::EvidenceFailure,
                ValuationBasis::NetRealizableValue,
            )],
            vec![],
            vec![],
            vec![],
        ],
        dig("BD-700/qoe-pack", 1),
    )
    .unwrap();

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
    let doc_stored = DocRef::Stored {
        cas: dig("BD-700/deed", 1),
        locator: Url::parse("https://records.example/deed-1").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let doc_ref_only = DocRef::ReferenceOnly {
        sha256: sha(9),
        locator: Url::parse("urn:forest:lease:01").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    let all_right_kinds = [
        RightKind::Timber,
        RightKind::Carbon,
        RightKind::Easement,
        RightKind::Hbu,
        RightKind::Recreation,
        RightKind::Hunting,
        RightKind::Mineral,
        RightKind::Water,
        RightKind::Mitigation,
        RightKind::Solar,
        RightKind::Wind,
        RightKind::TowerUtility,
    ];
    let rights_bundle = RightsBundle {
        parcel: ParcelId::new("parcel-ga-001").unwrap(),
        as_of: ForestTime::from_micros(1_710_000_000_000_000),
        rights: all_right_kinds
            .iter()
            .enumerate()
            .map(|(i, &k)| {
                let fp = if i % 2 == 0 { fp_exact } else { fp_env };
                let doc = match i % 3 {
                    0 => Some(doc_stored.clone()),
                    1 => Some(doc_ref_only.clone()),
                    _ => None,
                };
                (k, fp, iv, doc)
            })
            .collect(),
    };
    let income_streams = vec![
        IncomeStream {
            right: RightKind::Hunting,
            class: IncomeClass::Recurring,
            terms: ClaimRef {
                id: ClaimId(dig("BD-700/is-terms", 1)),
                assessment: None,
            },
            inputs: vec![ClaimRef {
                id: ClaimId(dig("BD-700/is-in", 1)),
                assessment: None,
            }],
            instrument: Some(doc_stored),
        },
        IncomeStream {
            right: RightKind::Carbon,
            class: IncomeClass::Optional,
            terms: ClaimRef {
                id: ClaimId(dig("BD-700/is-terms", 2)),
                assessment: None,
            },
            inputs: vec![],
            instrument: None,
        },
        IncomeStream {
            right: RightKind::Hbu,
            class: IncomeClass::FiniteMonetization,
            terms: ClaimRef {
                id: ClaimId(dig("BD-700/is-terms", 3)),
                assessment: None,
            },
            inputs: vec![ClaimRef {
                id: ClaimId(dig("BD-700/is-in", 3)),
                assessment: None,
            }],
            instrument: Some(doc_ref_only),
        },
    ];

    let snaps = vec![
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
    ];
    let holdout_manifest = FiaHoldoutManifest::new(
        snaps.clone(),
        ForestTime::from_micros(1_704_067_200_000_000),
        "nsvb-2023".into(),
        vec![
            (StateCode::new("AL").unwrap(), EvalType::ExpCurr, 12300),
            (StateCode::new("AL").unwrap(), EvalType::ExpGrow, 12301),
            (StateCode::new("TX").unwrap(), EvalType::ExpMort, 482302),
            (StateCode::new("TX").unwrap(), EvalType::ExpRemv, 482303),
        ],
        vec![FiaEpochEntry {
            id: dig("BD-700/fia-holdout-id", 1),
            lineage: dig("BD-700/fia-holdout-lin", 1),
            county: Fips::new("01001").unwrap(),
            prev_meas_year: 2016,
            meas_year: 2021,
            water_mm_y: Known::Is(qty(1350.5, FIA_UNIT_MM_PER_YEAR)),
        }],
    )
    .unwrap();

    let mk_tree = |status: FiaTreeStatus, censoring: CensoringRecord, dp: DbhProtocol| FiaPairTree {
        species: SpeciesCode(131),
        cond_id: 1,
        prev_dbh: if status == FiaTreeStatus::Ingrowth {
            None
        } else {
            Some(qty(8.5, FIA_UNIT_INCHES))
        },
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
        meas_protocol: StemMeasurementProtocol {
            dbh_protocol: dp,
            uphill_leaning_rule: "fia-v9-uphill".into(),
            bark_basis: "outside-bark".into(),
            age_ref: "breast-height".into(),
            measured: true,
        },
    };
    let fia_corpus = FiaPairCorpus::new(
        snaps,
        ForestTime::from_micros(1_704_067_200_000_000),
        "nsvb-2023".into(),
        vec![
            (StateCode::new("AL").unwrap(), EvalType::ExpCurr, 12100),
            (StateCode::new("AL").unwrap(), EvalType::ExpGrow, 12101),
            (StateCode::new("TX").unwrap(), EvalType::ExpMort, 482102),
            (StateCode::new("TX").unwrap(), EvalType::ExpRemv, 482103),
        ],
        holdout_manifest.manifest_digest,
        vec![FiaPairRow {
            id: dig("BD-700/fia-train-id", 1),
            lineage: dig("BD-700/fia-train-lin", 1),
            county: Fips::new("48001").unwrap(),
            prev_meas_year: 2015,
            meas_year: 2020,
            remper_y: Ratio::new(5, 1).unwrap(),
            water_mm_y: Known::Is(qty(1180.0, FIA_UNIT_MM_PER_YEAR)),
            site: Known::Unknown(UnknownWhy::NoEvidence),
            eco_unit: Known::Is(EcoUnitCode("232Fb".into())),
            conds: vec![FiaPairCond {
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
            }],
            stems: vec![
                mk_tree(
                    FiaTreeStatus::Survivor,
                    CensoringRecord::Uncensored,
                    DbhProtocol::FiaBreastHeight4_5Ft,
                ),
                mk_tree(
                    FiaTreeStatus::Dead,
                    CensoringRecord::IntervalDetected {
                        lo_y: Ratio::new(2, 1).unwrap(),
                        hi_y: Ratio::new(5, 1).unwrap(),
                    },
                    DbhProtocol::BcBreastHeight1_3m,
                ),
                mk_tree(
                    FiaTreeStatus::Removed,
                    CensoringRecord::TimedRemoval {
                        removal_y: Ratio::new(7, 2).unwrap(),
                    },
                    DbhProtocol::RootCollar,
                ),
                mk_tree(
                    FiaTreeStatus::Unmatched,
                    CensoringRecord::UntimedRemoval,
                    DbhProtocol::ExceptionalHeight {
                        height_m: qty(1.5, FIA_UNIT_METRES),
                    },
                ),
                mk_tree(
                    FiaTreeStatus::Ingrowth,
                    CensoringRecord::MissingStatus,
                    DbhProtocol::FiaBreastHeight4_5Ft,
                ),
            ],
        }],
    )
    .unwrap();

    let treemap = TreeMapStandPrior {
        stand: StandId::new("stand-al-042").unwrap(),
        vintage: VintageRef {
            source: SourceId::new("usfs-treemap").unwrap(),
            tag: "2020-v1".into(),
        },
        mix: vec![(101, 250_000_000), (204, 150_000_000)],
        lists: vec![
            (
                101,
                vec![
                    (SpeciesCode(131), 8, 120.5_f32),
                    (SpeciesCode(131), 10, 85.25_f32),
                ],
            ),
            (204, vec![(SpeciesCode(111), 6, 40.0_f32)]),
        ],
    }
    .check()
    .unwrap();

    let notice = PlanLineStaleNotice {
        unit: UnitId(42),
        requirement: RequirementId(dig("BD-700/req", 1)),
        event: EventId(dig("BD-700/evt", 1)),
        unit_epoch: 7,
        at: ForestTime::from_micros(1_735_689_600_000_000),
    };

    vec![
        (
            "value_bridge_ka_fixed_stumpage.json",
            "ValueBridge",
            canonical::to_bytes(&ka_fixed()).unwrap(),
        ),
        (
            "value_bridge_ka_share_50_50.json",
            "ValueBridge",
            canonical::to_bytes(&ka_share()).unwrap(),
        ),
        (
            "value_bridge_ka_delivered.json",
            "ValueBridge",
            canonical::to_bytes(&ka_delivered()).unwrap(),
        ),
        (
            "value_bridge_all_parties.json",
            "ValueBridge",
            canonical::to_bytes(&vb_all_parties).unwrap(),
        ),
        (
            "capture_mechanisms_all.json",
            "VecCaptureMechanism",
            canonical::to_bytes(&mechanisms).unwrap(),
        ),
        (
            "objective_currency_cohort.json",
            "ObjectiveValue",
            canonical::to_bytes(&obj_currency_cohort).unwrap(),
        ),
        (
            "objective_ratio_per_acre.json",
            "ObjectiveValue",
            canonical::to_bytes(&obj_ratio_per_acre).unwrap(),
        ),
        (
            "objective_units_all.json",
            "VecObjectiveUnit",
            canonical::to_bytes(&obj_units_all).unwrap(),
        ),
        (
            "risk_budget_cvar_limit.json",
            "RiskBudget",
            canonical::to_bytes(&risk_budget).unwrap(),
        ),
        (
            "risk_preference_minimax.json",
            "RiskPreference",
            rp_minimax.p8_bytes().unwrap(),
        ),
        (
            "risk_preference_weighted.json",
            "RiskPreference",
            rp_weighted.p8_bytes().unwrap(),
        ),
        (
            "qoe_check_report.json",
            "QoeCheckReport",
            canonical::to_bytes(&qoe_report).unwrap(),
        ),
        (
            "rights_bundle.json",
            "RightsBundle",
            canonical::to_bytes(&rights_bundle).unwrap(),
        ),
        (
            "income_streams.json",
            "VecIncomeStream",
            canonical::to_bytes(&income_streams).unwrap(),
        ),
        (
            "fia_holdout_manifest.json",
            "FiaHoldoutManifest",
            holdout_manifest.to_p8().unwrap(),
        ),
        (
            "fia_pair_corpus.json",
            "FiaPairCorpus",
            fia_corpus.to_p8().unwrap(),
        ),
        (
            "tree_map_stand_prior.json",
            "TreeMapStandPrior",
            treemap.to_p8().unwrap(),
        ),
        (
            "plan_line_stale_notice.json",
            "PlanLineStaleNotice",
            canonical::to_bytes(&notice).unwrap(),
        ),
    ]
}

fn roundtrip_kind(kind: &str, bytes: &[u8]) -> Result<bool, (u16, u8, String)> {
    fn rt<T: Canonical>(bytes: &[u8]) -> Result<bool, (u16, u8, String)> {
        let decoded: T =
            canonical::from_bytes(bytes).map_err(|e| (e.code(), e.exit_code(), e.message))?;
        let re =
            canonical::to_bytes(&decoded).map_err(|e| (e.code(), e.exit_code(), e.message))?;
        Ok(re == bytes)
    }
    match kind {
        "ValueBridge" => {
            let decoded = ValueBridge::from_p8(bytes)
                .map_err(|r| (r.code().0, r.exit().0, r.where_().as_str().to_owned()))?;
            let re = canonical::to_bytes(&decoded)
                .map_err(|e| (e.code(), e.exit_code(), e.message))?;
            Ok(re == bytes)
        }
        "VecCaptureMechanism" => rt::<Vec<CaptureMechanism>>(bytes),
        "ObjectiveValue" => rt::<ObjectiveValue>(bytes),
        "VecObjectiveUnit" => rt::<Vec<ObjectiveUnit>>(bytes),
        "RiskBudget" => rt::<RiskBudget>(bytes),
        "RiskPreference" => rt::<RiskPreference>(bytes),
        "QoeCheckReport" => rt::<QoeCheckReport>(bytes),
        "RightsBundle" => rt::<RightsBundle>(bytes),
        "VecIncomeStream" => rt::<Vec<IncomeStream>>(bytes),
        "FiaHoldoutManifest" => {
            let d = FiaHoldoutManifest::from_p8(bytes)
                .map_err(|r| (r.code().0, r.exit().0, r.where_().as_str().to_owned()))?;
            let re = d.to_p8().map_err(|r| (r.code().0, r.exit().0, r.where_().as_str().to_owned()))?;
            Ok(re == bytes)
        }
        "FiaPairCorpus" => {
            let d = FiaPairCorpus::from_p8(bytes)
                .map_err(|r| (r.code().0, r.exit().0, r.where_().as_str().to_owned()))?;
            let re = d.to_p8().map_err(|r| (r.code().0, r.exit().0, r.where_().as_str().to_owned()))?;
            Ok(re == bytes)
        }
        "TreeMapStandPrior" => {
            let d = TreeMapStandPrior::from_p8(bytes)
                .map_err(|r| (r.code().0, r.exit().0, r.where_().as_str().to_owned()))?;
            let re = d.to_p8().map_err(|r| (r.code().0, r.exit().0, r.where_().as_str().to_owned()))?;
            Ok(re == bytes)
        }
        "PlanLineStaleNotice" => rt::<PlanLineStaleNotice>(bytes),
        _ => Err((218, 8, format!("unknown kind {kind}"))),
    }
}

fn emit(out: &mut impl Write, val: &Value) {
    let line = canonical::encode(val).expect("canonical response");
    out.write_all(&line).unwrap();
    out.write_all(b"\n").unwrap();
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let line = line.expect("read stdin");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req = match canonical::decode(trimmed.as_bytes()) {
            Ok(v) => v,
            Err(e) => {
                emit(
                    &mut out,
                    &canonical::obj([
                        ("code", Value::Int(i128::from(e.code()))),
                        ("exit", Value::Int(i128::from(e.exit_code()))),
                        ("ok", Value::Bool(false)),
                    ]),
                );
                continue;
            }
        };
        let op = req.get("op").and_then(Value::as_str).unwrap_or("");
        match op {
            "dump_goldens" => {
                for (name, kind, bytes) in sample_goldens() {
                    let s = std::str::from_utf8(&bytes).expect("utf8 p8");
                    let digest = sha256(&bytes).to_hex();
                    emit(
                        &mut out,
                        &canonical::obj([
                            ("kind", Value::str(kind)),
                            ("name", Value::str(name)),
                            ("p8", Value::str(s)),
                            ("sha256", Value::str(digest)),
                        ]),
                    );
                }
            }
            "roundtrip" => {
                let kind = req.get("kind").and_then(Value::as_str).unwrap_or("");
                let p8 = req.get("p8").and_then(Value::as_str).unwrap_or("");
                let in_sha = sha256(p8.as_bytes()).to_hex();
                match roundtrip_kind(kind, p8.as_bytes()) {
                    Ok(eq) => emit(
                        &mut out,
                        &canonical::obj([
                            ("input_sha256", Value::str(in_sha)),
                            ("ok", Value::Bool(eq)),
                            ("round_trip", Value::Bool(eq)),
                        ]),
                    ),
                    Err((code, exit, detail)) => emit(
                        &mut out,
                        &canonical::obj([
                            ("code", Value::Int(i128::from(code))),
                            ("detail", Value::str(detail)),
                            ("exit", Value::Int(i128::from(exit))),
                            ("input_sha256", Value::str(in_sha)),
                            ("ok", Value::Bool(false)),
                        ]),
                    ),
                }
            }
            "ka_checks" => {
                let f = ka_fixed();
                let s = ka_share();
                let d = ka_delivered();
                let ok = f.total_surplus().mantissa == 30_000_000
                    && f.owner_cash().mantissa == 0
                    && f.net_after_costs_and_risk().mantissa == 0
                    && s.owner_allocation().mantissa == 15_000_000
                    && s.net_after_costs_and_risk().mantissa == 7_500_000
                    && d.owner_allocation().mantissa == 30_000_000
                    && d.net_after_costs_and_risk().mantissa == 22_500_000;
                emit(
                    &mut out,
                    &canonical::obj([
                        ("delivered_net", Value::Int(d.net_after_costs_and_risk().mantissa)),
                        ("fixed_net", Value::Int(f.net_after_costs_and_risk().mantissa)),
                        ("ok", Value::Bool(ok)),
                        ("share_net", Value::Int(s.net_after_costs_and_risk().mantissa)),
                    ]),
                );
            }
            "fia_digests" => {
                let mp8 = req.get("manifest_p8").and_then(Value::as_str).unwrap_or("");
                let cp8 = req.get("corpus_p8").and_then(Value::as_str).unwrap_or("");
                let m = FiaHoldoutManifest::from_p8(mp8.as_bytes());
                let c = FiaPairCorpus::from_p8(cp8.as_bytes());
                match (m, c) {
                    (Ok(manifest), Ok(corpus)) => {
                        let m_dig = manifest.compute_manifest_digest().unwrap();
                        let c_dig = corpus.digest().unwrap();
                        let snap_sha =
                            FiaPairCorpus::compute_snapshot_sha256(&corpus.snapshots).unwrap();
                        let ok = manifest.manifest_digest == m_dig
                            && corpus.holdout == manifest.manifest_digest
                            && corpus.snapshot_sha256 == snap_sha
                            && c_dig == Digest32::derive(FMT_FIAPAIR_1_DOMAIN, cp8.as_bytes());
                        emit(
                            &mut out,
                            &canonical::obj([
                                ("corpus_digest", Value::str(c_dig.to_hex())),
                                ("manifest_digest", Value::str(m_dig.to_hex())),
                                ("ok", Value::Bool(ok)),
                                ("snapshot_sha256", Value::str(snap_sha.to_hex())),
                            ]),
                        );
                    }
                    _ => emit(
                        &mut out,
                        &canonical::obj([
                            ("code", Value::Int(218)),
                            ("exit", Value::Int(8)),
                            ("ok", Value::Bool(false)),
                        ]),
                    ),
                }
            }
            _ => emit(
                &mut out,
                &canonical::obj([
                    ("code", Value::Int(110)),
                    ("exit", Value::Int(2)),
                    ("ok", Value::Bool(false)),
                ]),
            ),
        }
    }
    out.flush().unwrap();
}

#[cfg(test)]
mod data_contract_e2e_harness {
    use super::*;

    #[test]
    fn data_contract_probe_e2e_frozen_goldens() {
        let frozen: [(&str, &str, &str); 18] = [
            (
                "value_bridge_ka_fixed_stumpage.json",
                "ValueBridge",
                include_str!("../../../tests/golden/data_contract/value_bridge_ka_fixed_stumpage.json"),
            ),
            (
                "value_bridge_ka_share_50_50.json",
                "ValueBridge",
                include_str!("../../../tests/golden/data_contract/value_bridge_ka_share_50_50.json"),
            ),
            (
                "value_bridge_ka_delivered.json",
                "ValueBridge",
                include_str!("../../../tests/golden/data_contract/value_bridge_ka_delivered.json"),
            ),
            (
                "value_bridge_all_parties.json",
                "ValueBridge",
                include_str!("../../../tests/golden/data_contract/value_bridge_all_parties.json"),
            ),
            (
                "capture_mechanisms_all.json",
                "VecCaptureMechanism",
                include_str!("../../../tests/golden/data_contract/capture_mechanisms_all.json"),
            ),
            (
                "objective_currency_cohort.json",
                "ObjectiveValue",
                include_str!("../../../tests/golden/data_contract/objective_currency_cohort.json"),
            ),
            (
                "objective_ratio_per_acre.json",
                "ObjectiveValue",
                include_str!("../../../tests/golden/data_contract/objective_ratio_per_acre.json"),
            ),
            (
                "objective_units_all.json",
                "VecObjectiveUnit",
                include_str!("../../../tests/golden/data_contract/objective_units_all.json"),
            ),
            (
                "risk_budget_cvar_limit.json",
                "RiskBudget",
                include_str!("../../../tests/golden/data_contract/risk_budget_cvar_limit.json"),
            ),
            (
                "risk_preference_minimax.json",
                "RiskPreference",
                include_str!("../../../tests/golden/data_contract/risk_preference_minimax.json"),
            ),
            (
                "risk_preference_weighted.json",
                "RiskPreference",
                include_str!("../../../tests/golden/data_contract/risk_preference_weighted.json"),
            ),
            (
                "qoe_check_report.json",
                "QoeCheckReport",
                include_str!("../../../tests/golden/data_contract/qoe_check_report.json"),
            ),
            (
                "rights_bundle.json",
                "RightsBundle",
                include_str!("../../../tests/golden/data_contract/rights_bundle.json"),
            ),
            (
                "income_streams.json",
                "VecIncomeStream",
                include_str!("../../../tests/golden/data_contract/income_streams.json"),
            ),
            (
                "fia_holdout_manifest.json",
                "FiaHoldoutManifest",
                include_str!("../../../tests/golden/data_contract/fia_holdout_manifest.json"),
            ),
            (
                "fia_pair_corpus.json",
                "FiaPairCorpus",
                include_str!("../../../tests/golden/data_contract/fia_pair_corpus.json"),
            ),
            (
                "tree_map_stand_prior.json",
                "TreeMapStandPrior",
                include_str!("../../../tests/golden/data_contract/tree_map_stand_prior.json"),
            ),
            (
                "plan_line_stale_notice.json",
                "PlanLineStaleNotice",
                include_str!("../../../tests/golden/data_contract/plan_line_stale_notice.json"),
            ),
        ];

        for (name, kind, p8) in frozen {
            let ok = roundtrip_kind(kind, p8.as_bytes()).unwrap();
            assert!(ok, "roundtrip failed for {name}");
            let line = canonical::encode(&canonical::obj([
                ("input_sha256", Value::str(sha256(p8.as_bytes()).to_hex())),
                ("ok", Value::Bool(ok)),
                ("round_trip", Value::Bool(ok)),
            ]))
            .unwrap();
            println!("BD700_RESP:{}", std::str::from_utf8(&line).unwrap());
        }

        // KA checks.
        let f = ka_fixed();
        let s = ka_share();
        let d = ka_delivered();
        let ka_line = canonical::encode(&canonical::obj([
            ("delivered_net", Value::Int(d.net_after_costs_and_risk().mantissa)),
            ("fixed_net", Value::Int(f.net_after_costs_and_risk().mantissa)),
            ("ok", Value::Bool(true)),
            ("share_net", Value::Int(s.net_after_costs_and_risk().mantissa)),
        ]))
        .unwrap();
        println!("BD700_RESP:{}", std::str::from_utf8(&ka_line).unwrap());

        // FIA digests.
        let mp8 = frozen[14].2;
        let cp8 = frozen[15].2;
        let m = FiaHoldoutManifest::from_p8(mp8.as_bytes()).unwrap();
        let c = FiaPairCorpus::from_p8(cp8.as_bytes()).unwrap();
        let m_dig = m.compute_manifest_digest().unwrap();
        let c_dig = c.digest().unwrap();
        let snap_sha = FiaPairCorpus::compute_snapshot_sha256(&c.snapshots).unwrap();
        assert_eq!(m.manifest_digest, m_dig);
        assert_eq!(c.holdout, m.manifest_digest);
        assert_eq!(c.snapshot_sha256, snap_sha);
        assert_eq!(c_dig, Digest32::derive(FMT_FIAPAIR_1_DOMAIN, cp8.as_bytes()));
        let fia_line = canonical::encode(&canonical::obj([
            ("corpus_digest", Value::str(c_dig.to_hex())),
            ("manifest_digest", Value::str(m_dig.to_hex())),
            ("ok", Value::Bool(true)),
            ("snapshot_sha256", Value::str(snap_sha.to_hex())),
        ]))
        .unwrap();
        println!("BD700_RESP:{}", std::str::from_utf8(&fia_line).unwrap());

        // Negative unsorted ValueBridge party_splits check -> 218.
        let mut share_val = canonical::decode(frozen[1].2.as_bytes()).unwrap();
        if let Value::Object(ref mut fields) = share_val {
            let ps = &mut fields
                .iter_mut()
                .find(|(k, _)| k == "party_splits")
                .unwrap()
                .1;
            if let Value::Array(ref mut arr) = *ps {
                arr.reverse();
            }
        }
        let bad_bytes = canonical::encode(&share_val).unwrap();
        let err = ValueBridge::from_p8(&bad_bytes).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
        let neg_line = canonical::encode(&canonical::obj([
            ("code", Value::Int(i128::from(err.code().0))),
            ("detail", Value::str(err.where_().as_str())),
            ("exit", Value::Int(i128::from(err.exit().0))),
            ("input_sha256", Value::str(sha256(&bad_bytes).to_hex())),
            ("ok", Value::Bool(false)),
        ]))
        .unwrap();
        println!("BD700_RESP:{}", std::str::from_utf8(&neg_line).unwrap());
    }
}
