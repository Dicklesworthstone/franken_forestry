//! Read the quarantine producer's three synthetic FMT-FIAPAIR-1 files as bytes.
//! No ingestion code, source keys or input adapters enter the growth workspace.

use fforest_core::data_contract::{
    CensoringRecord, DbhProtocol, FiaHoldoutManifest, FiaPairCorpus, FiaTreeStatus,
};
use fforest_core::ids::{CardRef, Digest32};
use fforest_core::refusal::{REF_218, REF_717};
use fforest_core::units::{Interval, Known, Ratio};
use fforest_growth::fit::HeightChangeRule;
use fforest_growth::fit::design::{
    TaperCard, build_growth_design, build_mortality_design, check_holdout_lineage,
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

// S0 checks the wire shape and units. These mutations remain decodable.
// The consumer has to check the relationships before selecting either roster.
fn both_refuse(train: &FiaPairCorpus, m: &FiaHoldoutManifest) {
    let train = FiaPairCorpus::from_p8(&train.to_p8().unwrap()).unwrap();
    let growth = build_growth_design(&train, Some(m), None, HeightChangeRule::ExplicitCovariate);
    let mortality = build_mortality_design(&train, Some(m));
    assert_eq!(
        (
            growth.err().map(|e| e.code()),
            mortality.err().map(|e| e.code())
        ),
        (Some(REF_218), Some(REF_218))
    );
}

#[test]
fn every_stem_must_resolve_one_condition_even_if_censored() {
    for i in 0..4 {
        let (mut train, _, m) = read();
        let row = &mut train.pairs[1];
        match i {
            0 => row.stems[0].cond_id = 42,
            1 => row.conds.push(row.conds[0].clone()),
            2 => {
                row.conds[0].cond_id = 0;
                row.stems[0].cond_id = 0;
            }
            _ => train.pairs[0].stems[0].cond_id = 2,
        }
        both_refuse(&train, &m);
    }
}

#[test]
fn valid_multiple_conditions_select_by_id_in_either_order() {
    let (mut train, _, m) = read();
    let mut second = train.pairs[1].conds[0].clone();
    second.cond_id = 42;
    let Known::Is(si) = &mut second.si_ft else {
        unreachable!()
    };
    si.v = 84.;
    train.pairs[1].conds.push(second);
    train.pairs[1].stems[0].cond_id = 42;
    for _ in 0..2 {
        let g = build_growth_design(&train, Some(&m), None, HeightChangeRule::ExplicitCovariate)
            .unwrap();
        assert_eq!(g.stems[1].si_ft, 84.);
        assert_eq!(
            build_mortality_design(&train, Some(&m))
                .unwrap()
                .stems
                .len(),
            5
        );
        train.pairs[1].conds.reverse();
    }
}

#[test]
fn invalid_epoch_order_cannot_enter_a_fit() {
    for prev in [0, 2018, 2020] {
        let (mut train, _, m) = read();
        train.pairs[1].prev_meas_year = prev;
        both_refuse(&train, &m);
    }
}

#[test]
fn an_exposure_past_remper_must_fail_even_when_the_floats_match() {
    let (mut train, _, m) = read();
    let period = train.pairs[0].remper_y;
    let late = Ratio::new(5_000_000_000_000_000_001, 1_000_000_000_000_000_000).unwrap();
    assert!(late > period);
    assert_eq!(late.as_f64(), period.as_f64());
    let stem = train.pairs[0]
        .stems
        .iter_mut()
        .find(|s| matches!(s.censoring, CensoringRecord::TimedRemoval { .. }))
        .unwrap();
    stem.censoring = CensoringRecord::TimedRemoval { removal_y: late };
    stem.at_risk_y = Interval::new(late, late).unwrap();
    both_refuse(&train, &m);
}

#[test]
fn a_death_window_must_survive_conversion_to_the_likelihood_kernel() {
    let (mut train, _, m) = read();
    let hi_y = train.pairs[0].remper_y;
    let lo_y = Ratio::new(4_999_999_999_999_999_999, 1_000_000_000_000_000_000).unwrap();
    assert!(lo_y < hi_y);
    assert_eq!(lo_y.as_f64(), hi_y.as_f64());
    let death = train.pairs[0]
        .stems
        .iter_mut()
        .find(|s| s.status == FiaTreeStatus::Dead)
        .unwrap();
    death.at_risk_y = Interval::new(lo_y, hi_y).unwrap();
    death.censoring = CensoringRecord::IntervalDetected { lo_y, hi_y };
    both_refuse(&train, &m);
}

#[test]
fn missing_removed_and_dead_stems_cannot_trade_censoring_or_bounds() {
    let one = Ratio::ONE;
    let zero = Ratio::ZERO;
    let five = Ratio::new(5, 1).unwrap();
    for (status, record, lo, hi) in [
        (
            FiaTreeStatus::Survivor,
            CensoringRecord::MissingStatus,
            zero,
            five,
        ),
        (
            FiaTreeStatus::Survivor,
            CensoringRecord::Uncensored,
            one,
            one,
        ),
        (FiaTreeStatus::Dead, CensoringRecord::Uncensored, five, five),
        (
            FiaTreeStatus::Dead,
            CensoringRecord::IntervalDetected {
                lo_y: one,
                hi_y: five,
            },
            zero,
            five,
        ),
        (
            FiaTreeStatus::Dead,
            CensoringRecord::IntervalDetected {
                lo_y: one,
                hi_y: one,
            },
            one,
            one,
        ),
        (
            FiaTreeStatus::Removed,
            CensoringRecord::TimedRemoval { removal_y: one },
            five,
            five,
        ),
        (
            FiaTreeStatus::Removed,
            CensoringRecord::TimedRemoval { removal_y: zero },
            zero,
            zero,
        ),
        (
            FiaTreeStatus::Removed,
            CensoringRecord::UntimedRemoval,
            one,
            five,
        ),
        (
            FiaTreeStatus::Unmatched,
            CensoringRecord::UntimedRemoval,
            zero,
            five,
        ),
        (
            FiaTreeStatus::Unmatched,
            CensoringRecord::MissingStatus,
            one,
            five,
        ),
    ] {
        let (mut train, _, m) = read();
        let stem = train.pairs[0]
            .stems
            .iter_mut()
            .find(|s| s.status == status)
            .unwrap();
        stem.censoring = record;
        stem.at_risk_y = Interval::new(lo, hi).unwrap();
        both_refuse(&train, &m);
    }
}

#[test]
fn tied_removed_and_interval_detected_stems_keep_the_same_order() {
    let (mut train, _, m) = read();
    let row = &mut train.pairs[0];
    let mut timed = row
        .stems
        .iter()
        .find(|s| matches!(s.censoring, CensoringRecord::TimedRemoval { .. }))
        .unwrap()
        .clone();
    let mut dead = row
        .stems
        .iter()
        .find(|s| s.status == FiaTreeStatus::Dead)
        .unwrap()
        .clone();
    let y = Ratio::new(3, 2).unwrap();
    timed.at_risk_y = Interval::new(y, y).unwrap();
    timed.censoring = CensoringRecord::TimedRemoval { removal_y: y };
    dead.at_risk_y = Interval::new(y, row.remper_y).unwrap();
    dead.censoring = CensoringRecord::IntervalDetected {
        lo_y: y,
        hi_y: row.remper_y,
    };
    row.stems.extend([timed, dead]);
    let a = build_mortality_design(&train, Some(&m)).unwrap();
    train.pairs[0].stems.reverse();
    let b = build_mortality_design(&train, Some(&m)).unwrap();
    assert_eq!(a.stems.len(), 7);
    assert!(a == b, "tied deaths and removals depend on source order");
}

#[test]
fn ties_on_observed_diameters_do_not_hide_the_height_protocol() {
    let (mut train, _, m) = read();
    let mut other = train.pairs[1].stems[0].clone();
    other.meas_protocol.dbh_protocol = DbhProtocol::BcBreastHeight1_3m;
    train.pairs[1].stems.push(other);
    for slope_per_ft in [-0.01, 0.] {
        let card = TaperCard {
            card_ref: CardRef(Digest32::derive("fit/test", b"mixed heights")),
            volume_edition: train.volume_edition.clone(),
            reference_height_ft: 4.5,
            slope_per_ft,
        }
        .validated()
        .unwrap();
        let growth = |p: &FiaPairCorpus| {
            build_growth_design(
                p,
                Some(&m),
                Some(&card),
                HeightChangeRule::ExplicitCovariate,
            )
            .unwrap()
        };
        let a = growth(&train);
        train.pairs[1].stems.reverse();
        let b = growth(&train);
        assert_eq!(a.stems.len(), 3);
        assert!(a == b, "mixed protocol order depends on the input");
    }
}
