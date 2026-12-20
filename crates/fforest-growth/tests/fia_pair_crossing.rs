//! Read the quarantine producer's three synthetic FMT-FIAPAIR-1 files as bytes.
//! No ingestion code, source keys or input adapters enter the growth workspace.

use fforest_core::data_contract::{CensoringRecord, FiaHoldoutManifest, FiaPairCorpus};
use fforest_core::refusal::{REF_218, REF_717};
use fforest_core::units::Ratio;
use fforest_growth::fit::HeightChangeRule;
use fforest_growth::fit::design::{
    build_growth_design, build_mortality_design, check_holdout_lineage,
};
use fforest_growth::fit::mortality::{StemContributionSpec, stem_likelihood_contribution};
use fforest_growth::fit::population::{ConditionBaInput, ConditionBaStem, condition_ba_ft2_ac};

const TRAIN: &[u8] =
    include_bytes!("../../../ingest/crates/fforest-ingest/tests/golden/fiapair/train.p8");
const HOLDOUT: &[u8] =
    include_bytes!("../../../ingest/crates/fforest-ingest/tests/golden/fiapair/holdout.p8");
const MANIFEST: &[u8] =
    include_bytes!("../../../ingest/crates/fforest-ingest/tests/golden/fiapair/manifest.p8");

fn read() -> (FiaPairCorpus, FiaPairCorpus, FiaHoldoutManifest) {
    (
        FiaPairCorpus::from_p8(TRAIN).unwrap(),
        FiaPairCorpus::from_p8(HOLDOUT).unwrap(),
        FiaHoldoutManifest::from_p8(MANIFEST).unwrap(),
    )
}

#[test]
fn every_epoch_in_the_frozen_file_maps_to_the_held_out_panel() {
    let (train, holdout, m) = read();
    assert_eq!(train.to_p8().unwrap(), TRAIN);
    assert_eq!(holdout.to_p8().unwrap(), HOLDOUT);
    assert_eq!(m.to_p8().unwrap(), MANIFEST);
    // Cross-checked with b3sum --derive-key FMT-FIAPAIR-1. The manifest
    // digest covers the pre-outcome payload without its self-reference.
    assert_eq!(
        train.digest().unwrap().to_hex(),
        "9c172c3ed77cd776cbc22424d5dbbcfa9bd4416cf34a27ab89a818fa111504f5"
    );
    assert_eq!(
        holdout.digest().unwrap().to_hex(),
        "ea9964ee028db75521f33c0328242f2b6519ad10ac90fc1f1bcbfe886c38dbdb"
    );
    assert_eq!(
        m.manifest_digest.to_hex(),
        "cf6ba4630b9c2c0055b16f8b8914621401f9b9737893908f50141762354551fa"
    );
    assert_eq!(m.manifest_digest, m.compute_manifest_digest().unwrap());
    check_holdout_lineage(&train, &m).unwrap();
    assert_eq!(train.as_of, m.train_as_of);
    assert!(holdout.as_of > m.train_as_of);
    assert_eq!(holdout.holdout, m.manifest_digest);
    assert_eq!(holdout.snapshots, m.snapshots);
    assert_eq!(holdout.snapshot_sha256, m.snapshot_sha256);
    assert_eq!(holdout.volume_edition, m.volume_edition);
    assert_eq!(holdout.evalids, m.holdout_evalids);
    assert_eq!((m.entries.len(), holdout.pairs.len()), (1, 1));
    for (epoch, pair) in m.entries.iter().zip(&holdout.pairs) {
        assert_eq!(epoch.id, pair.id);
        assert_eq!(epoch.lineage, pair.lineage);
        assert_eq!(epoch.county, pair.county);
        assert_eq!(epoch.prev_meas_year, pair.prev_meas_year);
        assert_eq!(epoch.meas_year, pair.meas_year);
        assert_eq!(epoch.water_mm_y, pair.water_mm_y);
    }
}

#[test]
fn both_nonpositive_increments_and_baseline_basal_area_reach_growth() {
    let (train, _, m) = read();
    let d =
        build_growth_design(&train, Some(&m), None, HeightChangeRule::ExplicitCovariate).unwrap();
    assert_eq!(
        (
            d.pairs,
            d.counties,
            d.stems.len(),
            d.excluded_height_change_count
        ),
        (2, 2, 2, 0)
    );
    for (s, (county, change)) in d.stems.iter().zip([("22001", 0.), ("48001", -0.5)]) {
        assert_eq!(s.county.as_str(), county);
        assert_eq!(s.d1_obs_in - s.d0_obs_in, change);
        assert_eq!((s.si_ft, s.remper_y), (70., 5.));
    }
    let expected = condition_ba_ft2_ac(&ConditionBaInput {
        stems: vec![ConditionBaStem {
            dbh_in: 10.,
            tpa: 6.018046,
        }],
        condition_share: Ratio::new(1, 2).unwrap(),
    })
    .unwrap();
    assert!((d.stems[1].ba_ft2_ac - expected).abs() < 1e-12);
}

#[test]
fn five_initially_live_stems_enter_the_likelihood_and_one_status_is_missing() {
    let (train, _, m) = read();
    let d = build_mortality_design(&train, Some(&m)).unwrap();
    assert_eq!(
        (d.pairs, d.counties, d.stems.len(), d.missing_status_count),
        (2, 2, 5, 1)
    );
    // With unit hazard, the probabilities have closed-form reference values.
    let mut counts = [0; 4];
    for t in d.stems {
        assert_eq!(t.remper_y, 5.);
        let (tag, lo, hi, expected) = match t.censoring {
            CensoringRecord::Uncensored => (0, 5., 5., 0.006737946999085467),
            CensoringRecord::IntervalDetected { .. } => (1, 0., 5., 0.9932620530009145),
            CensoringRecord::TimedRemoval { .. } => (2, 1., 1., 0.36787944117144233),
            CensoringRecord::UntimedRemoval => (3, 0., 5., 0.0820849986238988),
            CensoringRecord::MissingStatus => panic!("unknown status entered the likelihood"),
        };
        counts[tag] += 1;
        assert_eq!((t.at_risk_lo_y, t.at_risk_hi_y), (lo, hi));
        let prob = stem_likelihood_contribution(&StemContributionSpec {
            linear_pred: 0.,
            at_risk_lo_y: lo,
            at_risk_hi_y: hi,
            censoring: t.censoring,
        })
        .unwrap()
        .unwrap();
        assert!((prob - expected).abs() < 1e-12);
    }
    assert_eq!(counts, [2, 1, 1, 1]);
}

#[test]
fn a_held_lineage_or_swapped_manifest_never_enters_training() {
    let (mut train, holdout, mut m) = read();
    assert_eq!(
        check_holdout_lineage(&holdout, &m).unwrap_err().code(),
        REF_717
    );
    let lineage = train.pairs[0].lineage;
    train.pairs[0].lineage = holdout.pairs[0].lineage;
    assert_eq!(
        build_growth_design(&train, Some(&m), None, HeightChangeRule::ExplicitCovariate)
            .unwrap_err()
            .code(),
        REF_717
    );
    assert_eq!(
        build_mortality_design(&train, Some(&m)).unwrap_err().code(),
        REF_717
    );
    train.pairs[0].lineage = lineage;
    m.entries.clear();
    m.manifest_digest = m.compute_manifest_digest().unwrap();
    m.validate().unwrap();
    assert_eq!(
        check_holdout_lineage(&train, &m).unwrap_err().code(),
        REF_218
    );
}
