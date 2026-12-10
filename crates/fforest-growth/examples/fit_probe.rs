//! Pure stdin/stdout probe backing `e2e/wp05_fit.sh` (`BD-167`).
//! ZERO filesystem or environment access (K1 S0/K capability discipline).
//!
//! Stdin protocol: one line naming the step:
//! `main-dgp | hurdle-zero | foil-refused-prod | foil-bias-testpit | low-probe | height-probe |
//!  roster-kat | survival-kat | cr1-kat | lineage-717 | truncated-contract-218`

use fforest_core::canonical;
use fforest_core::data_contract::{
    CauseProtocol, CensoringRecord, DbhProtocol, EvalType, FIA_UNIT_FEET, FIA_UNIT_INCHES,
    FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE, FiaEpochEntry, FiaHoldoutManifest,
    FiaPairCond, FiaPairCorpus, FiaPairRow, FiaPairTree, FiaSnapshotRef, FiaTreeStatus,
    SpeciesCode, StateCode, StemMeasurementProtocol,
};
use fforest_core::ids::{Digest32, Fips, Sha256, SourceId, SourceRef, SupportRef};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::rand::PhiloxKey;
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, EvidenceClass, Interval, Known, MeasUnit, QtyValue, Ratio, UnknownWhy,
};
use fforest_growth::cards::{ClimateClassSet, GrowthValidity, RegimeClassSet, ReleaseSupport};
use fforest_growth::fit::cluster::{CountyScoreMap, Cr1Covariance, Matrix, cr1};
use fforest_growth::fit::contract::{
    FITTED_GROWTH_CARD_KIND, FittedCardBody, FittedCardEnvelope, ProductionEstimator,
    decode_fitted_card,
};
use fforest_growth::fit::design::check_holdout_lineage;
use fforest_growth::fit::mortality::{AnnualSurvivalSpec, survival_for_exposure};
use fforest_growth::fit::population::{EstimationUnitInput, StratumInput, estimate};
use fforest_growth::fit::recovery::{
    CHI2_3_CRIT, CHI2_4_CRIT, CHI2_7_CRIT, PROBE_ZERO_DDBH_MAX_IN, Probe, RECOVER_KERNEL_WORD,
    report,
};
use fforest_growth::fit::{
    GrowthEstimand, GrowthEstimatorKind, GrowthFitContract, HeightChangeRule, MortalityEstimand,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::process::ExitCode;

fn probe_ctl() -> KernelCtl<'static> {
    static NC: NeverCancel = NeverCancel;
    KernelCtl {
        seed: PhiloxKey {
            seed: 1,
            kernel: RECOVER_KERNEL_WORD,
            tile: 0,
        },
        now: ForestTime::from_micros(1_780_272_000_000_000),
        budget: WorkBudget {
            stand_years: 0,
            solver_iters: 100,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NC,
    }
}

fn qty(v: f64, unit: MeasUnit) -> QtyValue {
    QtyValue {
        v,
        unit,
        bases: BasisSet::new(),
    }
}

fn main() -> ExitCode {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        eprintln!("failed to read stdin");
        return ExitCode::from(2);
    }
    let step = input.trim();
    let ctl = probe_ctl();

    match step {
        "main-dgp" => {
            let mut wg_ok = 0usize;
            let mut wm_ok = 0usize;
            let mut w_ok = 0usize;
            for r in 0u32..10 {
                match report(Probe::Main, r, &ctl) {
                    Ok(rep) => {
                        if rep.w_g <= CHI2_4_CRIT {
                            wg_ok += 1;
                        }
                        if rep.w_m <= CHI2_3_CRIT {
                            wm_ok += 1;
                        }
                        if rep.w <= CHI2_7_CRIT {
                            w_ok += 1;
                        }
                    }
                    Err(e) => {
                        eprintln!("main-dgp error: {e}");
                        return ExitCode::from(e.exit().0);
                    }
                }
            }
            println!(
                "{{\"step\":\"main-dgp\",\"wg_ok\":{wg_ok},\"wm_ok\":{wm_ok},\"w_ok\":{w_ok}}}"
            );
            if wg_ok >= 9 && wm_ok >= 9 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "hurdle-zero" => match report(Probe::Zero, 0, &ctl) {
            Ok(rep) => {
                let pi = rep.pi_hat.unwrap_or(1.0);
                println!(
                    "{{\"step\":\"hurdle-zero\",\"pi_hat\":{:.8},\"ddbh_in\":{:.8},\"recovered\":{}}}",
                    pi, rep.predicted_ref_ddbh_in, rep.recovered
                );
                if rep.recovered && rep.predicted_ref_ddbh_in <= PROBE_ZERO_DDBH_MAX_IN {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(e) => {
                eprintln!("hurdle-zero error: {e}");
                ExitCode::from(e.exit().0)
            }
        },
        "foil-refused-prod" => {
            match ProductionEstimator::from_kind(&GrowthEstimatorKind::PositiveOnlyFoil) {
                Ok(_) => {
                    eprintln!("unexpectedly accepted PositiveOnlyFoil");
                    ExitCode::from(1)
                }
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "foil-bias-testpit" => {
            #[cfg(feature = "t-layer")]
            {
                use fforest_growth::fit::design::build_growth_design;
                use fforest_growth::fit::eiv::run_positive_only_foil;
                use fforest_growth::fit::recovery::{PROBE_ZERO_FOIL_MIN_IN, RecoveryDgp};

                let corpus = RecoveryDgp::new(Probe::Zero).simulate(0).unwrap();
                let design = build_growth_design(
                    &corpus,
                    None,
                    None,
                    HeightChangeRule::ExplicitCovariate,
                )
                .unwrap();
                let foil = run_positive_only_foil(&design).unwrap();
                println!(
                    "{{\"step\":\"foil-bias-testpit\",\"mean_positive_ddbh_in\":{:.6}}}",
                    foil.mean_positive_ddbh_in
                );
                if foil.mean_positive_ddbh_in >= PROBE_ZERO_FOIL_MIN_IN {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            #[cfg(not(feature = "t-layer"))]
            {
                eprintln!("PositiveOnlyFoil requires --features t-layer (INV-GROW-18)");
                ExitCode::from(3)
            }
        }
        "low-probe" => {
            let mut ok = 0usize;
            for r in 0u32..10 {
                match report(Probe::Low, r, &ctl) {
                    Ok(rep) => {
                        if rep.w_g <= CHI2_4_CRIT {
                            ok += 1;
                        }
                    }
                    Err(e) => {
                        eprintln!("low-probe error: {e}");
                        return ExitCode::from(e.exit().0);
                    }
                }
            }
            println!("{{\"step\":\"low-probe\",\"recovered\":{ok}}}");
            if ok >= 9 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "height-probe" => {
            let mut ok = 0usize;
            for r in 0u32..10 {
                match report(Probe::Height, r, &ctl) {
                    Ok(rep) => {
                        if rep.w_g <= CHI2_4_CRIT {
                            ok += 1;
                        }
                    }
                    Err(e) => {
                        eprintln!("height-probe error: {e}");
                        return ExitCode::from(e.exit().0);
                    }
                }
            }
            println!("{{\"step\":\"height-probe\",\"recovered\":{ok}}}");
            if ok >= 9 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "roster-kat" => {
            let unit = EstimationUnitInput {
                area_used_ac: 100.0,
                strata: vec![
                    StratumInput {
                        p1_point_cnt: 50,
                        p2_point_cnt: 2,
                        plot_values: vec![0.0, 2.0],
                    },
                    StratumInput {
                        p1_point_cnt: 50,
                        p2_point_cnt: 2,
                        plot_values: vec![0.0, 0.0],
                    },
                ],
            };
            let est = estimate(&[unit]).unwrap();
            println!(
                "{{\"step\":\"roster-kat\",\"T\":{:.1},\"V\":{:.1}}}",
                est.total, est.variance
            );
            if (est.total - 50.0).abs() < 1e-12 && (est.variance - 3125.0).abs() < 1e-12 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "survival-kat" => {
            let s = survival_for_exposure(&AnnualSurvivalSpec {
                annual_mort_prob: 0.10,
                exposure_y: 7.1,
            })
            .unwrap();
            println!("{{\"step\":\"survival-kat\",\"S\":{:.6}}}", s);
            if (s - 0.473284).abs() < 1e-6 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "cr1-kat" => {
            let bread = Matrix {
                dim: 1,
                entries: vec![1.0 / 6.0],
            }
            .validated()
            .unwrap();
            let mut map = BTreeMap::new();
            map.insert(Fips::new("48001").unwrap(), vec![-4.0]);
            map.insert(Fips::new("48003").unwrap(), vec![0.0]);
            map.insert(Fips::new("48005").unwrap(), vec![4.0]);
            let cov = cr1(&bread, &CountyScoreMap(map)).unwrap();
            let v = cov.get(0, 0);
            let se = cov.se(0).unwrap();
            println!("{{\"step\":\"cr1-kat\",\"var\":{:.6},\"se\":{:.6}}}", v, se);
            if (v - (4.0 / 3.0)).abs() < 1e-9 && (se - (4.0_f64 / 3.0).sqrt()).abs() < 1e-9 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "lineage-717" => {
            let snap = FiaSnapshotRef {
                state: StateCode::new("TX").unwrap(),
                source: SourceId::new("usfs-fiadb-tx").unwrap(),
                release: "2026-01".to_owned(),
                content_sha256: Sha256([0x11; 32]),
            };
            let shared_lineage = Digest32::derive("probe/fit", b"holdout-plot-1");
            let manifest = FiaHoldoutManifest::new(
                vec![snap.clone()],
                ForestTime::from_micros(1_780_272_000_000_000),
                "NSVB-2023".to_owned(),
                vec![(StateCode::new("TX").unwrap(), EvalType::ExpGrow, 482303)],
                vec![FiaEpochEntry {
                    id: Digest32::derive("probe/fit", b"h1"),
                    lineage: shared_lineage,
                    county: Fips::new("48001").unwrap(),
                    prev_meas_year: 2018,
                    meas_year: 2023,
                    water_mm_y: Known::Unknown(UnknownWhy::Unrecorded),
                }],
            )
            .unwrap();
            let r5 = Ratio::new(5, 1).unwrap();
            let row = FiaPairRow {
                id: Digest32::derive("probe/fit", b"r1"),
                lineage: shared_lineage,
                county: Fips::new("48001").unwrap(),
                prev_meas_year: 2018,
                meas_year: 2023,
                remper_y: r5,
                water_mm_y: Known::Unknown(UnknownWhy::Unrecorded),
                site: Known::Unknown(UnknownWhy::Unrecorded),
                eco_unit: Known::Unknown(UnknownWhy::Unrecorded),
                conds: vec![FiaPairCond {
                    cond_id: 1,
                    condprop: Ratio::new(1, 1).unwrap(),
                    slope_pct: Known::Is(2),
                    aspect_deg: Known::Is(180),
                    si_ft: Known::Is(qty(70.0, FIA_UNIT_FEET)),
                    stdage_y: Known::Is(18),
                    siteclcd: Known::Is(3),
                    fortypcd: 161,
                    stdorgcd: 1,
                    trtcd: [0, 0, 0],
                    site_trees: Vec::new(),
                }],
                stems: vec![FiaPairTree {
                    species: SpeciesCode(131),
                    cond_id: 1,
                    prev_dbh: Some(qty(10.0, FIA_UNIT_INCHES)),
                    dbh: Known::Is(qty(11.0, FIA_UNIT_INCHES)),
                    prev_ht: Known::Unknown(UnknownWhy::Unrecorded),
                    ht: Known::Unknown(UnknownWhy::Unrecorded),
                    prev_cr_pct: Known::Is(45),
                    tpa: qty(6.018046, FIA_UNIT_TREES_PER_ACRE),
                    condition_ba: qty(90.0, FIA_UNIT_SQFT_PER_ACRE),
                    status: FiaTreeStatus::Survivor,
                    at_risk_y: Interval::new(r5, r5).unwrap(),
                    censoring: CensoringRecord::Uncensored,
                    cause: CauseProtocol {
                        cause_code: Known::Unknown(UnknownWhy::Unrecorded),
                        status_edition: "FIADB-v9.3".to_owned(),
                    },
                    meas_protocol: StemMeasurementProtocol {
                        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
                        uphill_leaning_rule: "fia-v9.3".to_owned(),
                        bark_basis: "outside-bark".to_owned(),
                        age_ref: "bh".to_owned(),
                        measured: true,
                    },
                }],
            };
            let corpus = FiaPairCorpus::new(
                vec![snap],
                ForestTime::from_micros(1_780_272_000_000_000),
                "NSVB-2023".to_owned(),
                vec![(StateCode::new("TX").unwrap(), EvalType::ExpGrow, 482303)],
                manifest.manifest_digest,
                vec![row],
            )
            .unwrap();
            match check_holdout_lineage(&corpus, &manifest) {
                Ok(()) => ExitCode::from(1),
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "truncated-contract-218" => {
            let mut regimes = BTreeSet::new();
            regimes.insert("fs1:loblolly-planted-coastal-plain".to_owned());
            let mut climate = BTreeSet::new();
            climate.insert("gulf-south-humid".to_owned());
            let validity = GrowthValidity {
                site_index: Interval::new(50.0, 90.0).unwrap(),
                age_y: Interval::new(0.0, 45.0).unwrap(),
                dbh_in_max: 24.0,
                ba_ft2_ac: Interval::new(0.0, 200.0).unwrap(),
                sdi_max: 450.0,
                release: ReleaseSupport::new(
                    vec![(20, 10), (50, 25)],
                    Digest32::derive("probe/fit", b"rel"),
                )
                .unwrap(),
                regimes: RegimeClassSet(regimes),
                climate: ClimateClassSet(climate),
                support: SupportRef(Digest32::derive("probe/fit", b"sup")),
            };
            let bad_env = FittedCardEnvelope {
                kind: FITTED_GROWTH_CARD_KIND.to_owned(),
                form: Digest32::derive("probe/fit", b"form"),
                validity,
                source: SourceRef(Digest32::derive("probe/fit", b"src")),
                evidence: EvidenceClass::ModelledCalibrated,
                body: FittedCardBody {
                    contract: GrowthFitContract {
                        estimand: GrowthEstimand::SurvivorConditional,
                        mortality_estimand: MortalityEstimand::IndependentCensoring {
                            assumption: "test".to_owned(),
                        },
                        estimator: GrowthEstimatorKind::LatentEndpointEiv {
                            meas_sd: qty(0.15, FIA_UNIT_INCHES),
                            rounding: qty(0.1, FIA_UNIT_INCHES),
                        },
                        includes_nonpositive: false,
                        height_change_rule: HeightChangeRule::ExplicitCovariate,
                    },
                    receipt_digest: Digest32::derive("probe/fit", b"rec"),
                    volume_edition: "NSVB-2023".to_owned(),
                    params: vec![0.6, 0.85],
                    cr1_cov: Cr1Covariance {
                        dim: 2,
                        clusters: 10,
                        entries: vec![0.01, 0.0, 0.0, 0.01],
                    }
                    .validated()
                    .unwrap(),
                },
            };
            let raw = canonical::to_bytes(&bad_env).unwrap();
            match decode_fitted_card(&raw, None) {
                Ok(_) => ExitCode::from(1),
                Err(err) => {
                    eprintln!("{} {}", err.code(), err.what());
                    ExitCode::from(err.exit().0)
                }
            }
        }
        other => {
            eprintln!("unknown fit_probe step: {other}");
            ExitCode::from(2)
        }
    }
}
