//! The data and measurement protocol in this panel are invented.
//! A candidate here exercises identity and replay only.
use super::*;
use crate::fit::cluster::Cr1Covariance;
use crate::fit::contract::FIT_RECEIPT_DOMAIN;
use crate::inventory::skill::{self, FormSpecHash};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::FiaSnapshotRef;
use fforest_core::ids::SourceId;

pub(super) fn bind(design: &mut MfiaDesign) -> FiaHoldoutManifest {
    let state = StateCode::new("TX").unwrap();
    let held = FiaHoldoutManifest::new(
        vec![FiaSnapshotRef {
            state,
            source: SourceId::new("simulated-fia").unwrap(),
            release: "invented".into(),
            content_sha256: Sha256([31; 32]),
        }],
        design.cut,
        design.volume_edition.clone(),
        vec![(state, EvalType::ExpCurr, 482026)],
        vec![],
    )
    .unwrap();
    design.snapshot = held.snapshot_sha256;
    design.holdout = held.manifest_digest;
    design.evalids = vec![(state, EvalType::ExpCurr, 482020)];
    design.lineages = design.stems.iter().map(|s| s.id.pair_id).collect();
    design.pairs = design.lineages.len();
    design.support.previous_conditions = design.pairs;
    design.support.eligible_conditions = design.pairs;
    design.support.initial_all_species = design.support.initial_loblolly;
    held
}

#[test]
fn mfia_calibration_checks_design_identity_including_unselected_variables() {
    let mut d = diameter::tests::panel();
    let held = bind(&mut d);
    let original = d.design_digest().unwrap();
    for i in 0..6 {
        let mut changed = d.clone();
        match i {
            0 => changed.stems[1].condition.site.water_mm_y += 1.,
            1 => changed.heights[3].height_ft += 1.,
            2 => changed.ingrowth[4].count += 1,
            3 => changed.entrant_dbh_in[0] -= 0.1,
            4 => changed.stems.swap(1, 2),
            _ => changed.initial_by_county.get_mut(&county(1)).unwrap().1 += 1.,
        }
        assert_ne!(original, changed.design_digest().unwrap());
    }
    assert_eq!(original, d.design_digest().unwrap());
    let mut ctl = control();
    ctl.budget = WorkBudget::ZERO;
    assert!(matches!(
        d.fit_candidate(&held, Some(&diameter::tests::protocol()), &ctl),
        Err(KernelStop::BudgetExhausted { at_step: 0 })
    ));
    assert!(matches!(
        d.fit_candidate(&held, None, &ctl),
        Err(KernelStop::Refused(_))
    ));
}

// Exercise the real equation selection and joint covariance once in the release experiment.
pub(super) fn check_fit(d: &MfiaDesign, held: &FiaHoldoutManifest, c: &MfiaCandidate) {
    let fit = c.fit();
    let records = c.records();
    let receipt = canonical::decode(&records.receipt).unwrap();
    let cv = canonical::decode(&records.cv_nll_path).unwrap();
    assert_eq!(receipt.get("recovery"), Some(&Value::Null));
    assert_eq!(receipt.get("counties").unwrap().as_int(), Some(40));
    assert_eq!(receipt.get("stems").unwrap().as_int(), Some(1920));
    assert_eq!(receipt.get("pairs").unwrap().as_int(), Some(1920));
    assert_eq!(
        cv.get("support")
            .unwrap()
            .get("missing_status")
            .unwrap()
            .as_int(),
        Some(5)
    );
    assert_eq!(
        cv.get("design"),
        Some(&d.design_digest().unwrap().to_value())
    );
    let params: Vec<f64> = canonical::from_bytes(&records.params).unwrap();
    let cov: Cr1Covariance = canonical::from_bytes(&records.cr1_cov).unwrap();
    assert_eq!(params, fit.params());
    assert_eq!(&cov, fit.covariance());
    assert_eq!(
        canonical::encode(cv.get("form").unwrap()).unwrap(),
        fit.form().as_p8()
    );
    for (axis, n) in [("diameter", 13), ("mortality", 13), ("ingrowth", 8)] {
        let path = cv.get(axis).unwrap();
        assert_eq!(path.get("steps").unwrap().as_array().unwrap().len(), n);
        assert!(path.get("selected").unwrap().as_int().unwrap() < n as i128);
    }
    let digest = Digest32::derive(FIT_RECEIPT_DOMAIN, &records.receipt);
    let id = skill::reform_candidate_id(
        FormSpecHash(fit.form().digest()),
        digest,
        None,
        &d.lineages.iter().copied().collect::<Vec<_>>(),
        Some(held),
    )
    .unwrap();
    assert_eq!(id, c.id());
    d.verify_candidate(held, id, records).unwrap();
    for (key, domain, bytes) in [
        ("cv_nll_path", "CvNllPath", &records.cv_nll_path),
        ("params", "ParamVector", &records.params),
        ("cr1_cov", "Cr1Covariance", &records.cr1_cov),
    ] {
        let hash = Digest32::derive(domain, bytes);
        assert_eq!(receipt.get(key), Some(&hash.to_value()));
        println!(
            "MFIA_RECORD key={key} bytes={} digest={}",
            bytes.len(),
            hash.to_hex()
        );
    }
    for i in 0..4 {
        let mut changed = records.clone();
        let record = match i {
            0 => &mut changed.cv_nll_path,
            1 => &mut changed.params,
            2 => &mut changed.cr1_cov,
            _ => &mut changed.receipt,
        };
        record[0] ^= 1;
        assert!(d.verify_candidate(held, id, &changed).is_err());
    }
    let mut wrong = id;
    wrong.0 = Digest32::default();
    assert!(d.verify_candidate(held, wrong, records).is_err());
    let mut stale = d.clone();
    stale.ingrowth[0].exposure_y += 0.5;
    assert!(stale.verify_candidate(held, id, records).is_err());
    println!(
        "MFIA_CALIBRATION paths=13/13/8 design={} receipt={} provisional={} corrupt_documents_refused=4",
        d.design_digest().unwrap().to_hex(),
        digest.to_hex(),
        id.0.to_hex()
    );
}
