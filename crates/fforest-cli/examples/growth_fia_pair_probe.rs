#![forbid(unsafe_code)]
//! `BD-846` E2E probe for `e2e/growth_fia_pair.sh` (§14.1 FIA-pair population likelihood
//! operator, log-sum-exp KAT, analytic mixture interval KAT, `EcoCrosswalk` + `DropCounts`,
//! and `FFOREST-REF-717` holdout lineage refusal).

use fforest_core::data_contract::{
    CauseProtocol, CensoringRecord, DbhProtocol, EcoUnitCode, EvalType, FIA_UNIT_FEET,
    FIA_UNIT_INCHES, FIA_UNIT_MM_PER_YEAR, FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE,
    FiaEpochEntry, FiaHoldoutManifest, FiaPairCond, FiaPairCorpus, FiaPairRow, FiaPairTree,
    FiaSnapshotRef, FiaTreeStatus, SpeciesCode, StateCode, StemMeasurementProtocol,
};
use fforest_core::ids::{Digest32, Fips, MemberId, Sha256, SourceId};
use fforest_core::time::ForestTime;
use fforest_core::units::{BasisSet, Interval, Known, MeasUnit, QtyValue, Ratio, UnknownWhy};
use fforest_growth::inventory::fia_pair::{
    DropReason, FamilyWeightInput, FiaPairMemberSpec, GaussianMixtureInput,
    evaluate_fia_pair_posterior, family_weights, mixture_interval,
};
use fforest_landbase::terrain::EcoCrosswalk;
use std::collections::BTreeSet;
use std::process::ExitCode;

fn qty(v: f64, unit: MeasUnit) -> QtyValue {
    QtyValue {
        v,
        unit,
        bases: BasisSet::new(),
    }
}

fn fixture_crosswalk() -> EcoCrosswalk {
    let toml = concat!(
        "[[row]]\n",
        "symbol = \"232Fb\"\n",
        "fvs_sn = \"232\"\n",
        "source = \"sn/dgf.f:1039-1050@5315d09e\"\n",
        "admitted = true\n",
        "evidence = \"growth-lead 2026-12-01T00:00:00Z\"\n",
    );
    EcoCrosswalk::parse(toml.as_bytes()).expect("cw")
}

fn stem(cond_id: u8, d0: f64, d1: f64, status: FiaTreeStatus) -> FiaPairTree {
    FiaPairTree {
        species: SpeciesCode(131),
        cond_id,
        prev_dbh: Some(qty(d0, FIA_UNIT_INCHES)),
        dbh: Known::Is(qty(d1, FIA_UNIT_INCHES)),
        prev_ht: Known::Is(qty(50.0, FIA_UNIT_FEET)),
        ht: Known::Is(qty(55.0, FIA_UNIT_FEET)),
        prev_cr_pct: Known::Is(40),
        tpa: qty(6.018046, FIA_UNIT_TREES_PER_ACRE),
        condition_ba: qty(90.0, FIA_UNIT_SQFT_PER_ACRE),
        status,
        at_risk_y: Interval::new(Ratio::ZERO, Ratio::new(5, 1).expect("5")).expect("iv"),
        censoring: if status == FiaTreeStatus::Removed {
            CensoringRecord::UntimedRemoval
        } else {
            CensoringRecord::Uncensored
        },
        cause: CauseProtocol {
            cause_code: Known::Unknown(UnknownWhy::Unrecorded),
            status_edition: "fia-v9".to_owned(),
        },
        meas_protocol: StemMeasurementProtocol {
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            uphill_leaning_rule: "fia-v9".to_owned(),
            bark_basis: "outside_bark".to_owned(),
            age_ref: "bh".to_owned(),
            measured: true,
        },
    }
}

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let cw = fixture_crosswalk();
    let half = Ratio::new(1, 2).expect("1/2");
    let members = vec![
        FiaPairMemberSpec::default_mfia(half, Digest32([0xA1; 32])),
        FiaPairMemberSpec::default_mfvs_sn(half, Digest32([0xA2; 32])),
    ];
    let snap = FiaSnapshotRef {
        state: StateCode::new("GA").expect("GA"),
        source: SourceId::new("fia").expect("src"),
        release: "2026-01".to_owned(),
        content_sha256: Sha256([0x33; 32]),
    };
    let as_of = ForestTime::from_micros(1_767_225_600_000_000);

    match step.as_str() {
        "kat-weights-interval" => {
            let w = family_weights(&FamilyWeightInput {
                priors: &[0.5, 0.5],
                sum_logliks: &[-10.0, -12.0],
            })
            .expect("w");
            let (q10, q90) = mixture_interval(&GaussianMixtureInput {
                weights: &w,
                means: &[0.0, 2.0],
                sds: &[1.0, 1.0],
            })
            .expect("iv");
            println!(
                "{{\"ok\":true,\"w0\":{:.6},\"w1\":{:.6},\"q10\":{:.4},\"q90\":{:.4}}}",
                w[0], w[1], q10, q90
            );
            ExitCode::SUCCESS
        }
        "assimilate-corpus" => {
            let p_ok = FiaPairRow {
                id: Digest32([1; 32]),
                lineage: Digest32([0x11; 32]),
                county: Fips::new("13121").expect("fips"),
                prev_meas_year: 2016,
                meas_year: 2021,
                remper_y: Ratio::new(5, 1).expect("5"),
                water_mm_y: Known::Is(qty(1200.0, FIA_UNIT_MM_PER_YEAR)),
                site: Known::Unknown(UnknownWhy::NoEvidence),
                eco_unit: Known::Is(EcoUnitCode("232Fb".to_owned())),
                conds: vec![FiaPairCond {
                    cond_id: 1,
                    condprop: Ratio::ONE,
                    slope_pct: Known::Is(5),
                    aspect_deg: Known::Is(180),
                    si_ft: Known::Is(qty(70.0, FIA_UNIT_FEET)),
                    stdage_y: Known::Is(25),
                    siteclcd: Known::Is(3),
                    fortypcd: 161,
                    stdorgcd: 1,
                    trtcd: [0, 0, 0],
                    site_trees: vec![],
                }],
                stems: vec![stem(1, 10.0, 11.2, FiaTreeStatus::Survivor)],
            };
            let p_rem = FiaPairRow {
                id: Digest32([2; 32]),
                lineage: Digest32([0x12; 32]),
                conds: vec![FiaPairCond {
                    cond_id: 1,
                    condprop: Ratio::ONE,
                    slope_pct: Known::Is(5),
                    aspect_deg: Known::Is(180),
                    si_ft: Known::Is(qty(70.0, FIA_UNIT_FEET)),
                    stdage_y: Known::Is(25),
                    siteclcd: Known::Is(3),
                    fortypcd: 161,
                    stdorgcd: 1,
                    trtcd: [10, 0, 0],
                    site_trees: vec![],
                }],
                stems: vec![stem(1, 10.0, 11.0, FiaTreeStatus::Removed)],
                ..p_ok.clone()
            };
            let p_unk = FiaPairRow {
                id: Digest32([3; 32]),
                lineage: Digest32([0x13; 32]),
                eco_unit: Known::Unknown(UnknownWhy::NoEvidence),
                ..p_ok.clone()
            };
            let manifest = FiaHoldoutManifest::new(
                vec![snap.clone()],
                as_of,
                "nsvb-2024".to_owned(),
                vec![(StateCode::new("GA").expect("GA"), EvalType::ExpGrow, 132103)],
                vec![],
            )
            .expect("manifest");
            let corpus = FiaPairCorpus::new(
                vec![snap],
                as_of,
                "nsvb-2024".to_owned(),
                vec![(StateCode::new("GA").expect("GA"), EvalType::ExpGrow, 132103)],
                manifest.manifest_digest,
                vec![p_ok, p_rem, p_unk],
            )
            .expect("corpus");
            let res = evaluate_fia_pair_posterior(
                &corpus,
                Some(&manifest),
                &BTreeSet::new(),
                &members,
                &["height-allometry".to_owned()],
                &cw,
            )
            .expect("eval");
            let fvs_drops = res
                .calibration
                .drop_counts
                .get(&MemberId::new("m-fvs-sn").expect("m"), DropReason::UnknownEcoUnit);
            println!(
                "{{\"ok\":true,\"common_support_pairs\":{},\"removed_exclusions\":{},\"fvs_sn_drops\":{},\"w_mfia\":{:.6},\"w_mfvs_sn\":{:.6}}}",
                res.calibration.common_support_pairs,
                res.calibration.removed_condition_exclusions,
                fvs_drops,
                res.weights[0],
                res.weights[1]
            );
            ExitCode::SUCCESS
        }
        "holdout-717" => {
            let p = FiaPairRow {
                id: Digest32([1; 32]),
                lineage: Digest32([0x77; 32]),
                county: Fips::new("13121").expect("fips"),
                prev_meas_year: 2016,
                meas_year: 2021,
                remper_y: Ratio::new(5, 1).expect("5"),
                water_mm_y: Known::Is(qty(1200.0, FIA_UNIT_MM_PER_YEAR)),
                site: Known::Unknown(UnknownWhy::NoEvidence),
                eco_unit: Known::Is(EcoUnitCode("232Fb".to_owned())),
                conds: vec![FiaPairCond {
                    cond_id: 1,
                    condprop: Ratio::ONE,
                    slope_pct: Known::Is(5),
                    aspect_deg: Known::Is(180),
                    si_ft: Known::Is(qty(70.0, FIA_UNIT_FEET)),
                    stdage_y: Known::Is(25),
                    siteclcd: Known::Is(3),
                    fortypcd: 161,
                    stdorgcd: 1,
                    trtcd: [0, 0, 0],
                    site_trees: vec![],
                }],
                stems: vec![stem(1, 10.0, 11.2, FiaTreeStatus::Survivor)],
            };
            let manifest = FiaHoldoutManifest::new(
                vec![snap.clone()],
                as_of,
                "nsvb-2024".to_owned(),
                vec![(StateCode::new("GA").expect("GA"), EvalType::ExpGrow, 132103)],
                vec![FiaEpochEntry {
                    id: Digest32([0xE0; 32]),
                    lineage: Digest32([0x77; 32]),
                    county: Fips::new("13121").expect("fips"),
                    prev_meas_year: 2016,
                    meas_year: 2021,
                    water_mm_y: Known::Is(qty(1200.0, FIA_UNIT_MM_PER_YEAR)),
                }],
            )
            .expect("manifest");
            let corpus = FiaPairCorpus::new(
                vec![snap],
                as_of,
                "nsvb-2024".to_owned(),
                vec![(StateCode::new("GA").expect("GA"), EvalType::ExpGrow, 132103)],
                manifest.manifest_digest,
                vec![p],
            )
            .expect("corpus");
            match evaluate_fia_pair_posterior(
                &corpus,
                Some(&manifest),
                &BTreeSet::new(),
                &members,
                &[],
                &cw,
            ) {
                Ok(_) => ExitCode::from(8),
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"code\":\"{}\",\"exit\":{}}}",
                        e.code(),
                        e.exit().0
                    );
                    ExitCode::from(e.exit().0)
                }
            }
        }
        _ => {
            eprintln!("unknown step: {step}");
            ExitCode::from(2)
        }
    }
}
