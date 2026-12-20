//! Producer checks on invented, unlocated FIA visits. The growth workspace
//! separately consumes the same three golden files without an ingest dependency.
#[path = "fixtures/fiapair/mod.rs"]
mod fixture;

use std::collections::BTreeSet;

use fforest_core::authz::StatutoryFlag;
use fforest_core::data_contract::{
    CensoringRecord, DbhProtocol, EvalType, FIA_UNIT_FEET, FIA_UNIT_INCHES, FIA_UNIT_METRES,
    FIA_UNIT_MM_PER_YEAR, FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE, FiaHoldoutManifest,
    FiaPairCorpus, FiaTreeStatus, StateCode,
};
use fforest_core::ids::{Digest32, Fips};
use fforest_core::rand::{PhiloxKey, draw_u64};
use fforest_core::refusal::{REF_218, REF_257, REF_258, RefusalCode};
use fforest_core::units::{Interval, Known, Ratio, UnknownWhy};
use fforest_ingest::compile::daymet::DaymetCountyTable;
use fforest_ingest::compile::fiapair::{
    Evaluation, FiaCompileOutput, PlotBasis, StatePanel, StemStatus, compile,
};
use fixture::{panels, qty, spec, test_key, weather};

const TRAIN: &[u8] = include_bytes!("golden/fiapair/train.p8");
const HOLDOUT: &[u8] = include_bytes!("golden/fiapair/holdout.p8");
const MANIFEST: &[u8] = include_bytes!("golden/fiapair/manifest.p8");

fn run(p: &[StatePanel]) -> FiaCompileOutput {
    compile(p, &weather(), &spec(), &test_key()).unwrap()
}

fn refused(p: &[StatePanel], expected: RefusalCode) {
    let err = compile(p, &DaymetCountyTable::default(), &spec(), &test_key())
        .err()
        .expect("invalid input was accepted");
    assert_eq!(err.code(), expected);
    assert!(!format!("{err:?}").contains("fixture-"));
}

#[test]
fn golden_files_round_trip_and_bind_the_same_split() {
    let out = run(&panels());
    for (corpus, golden) in [(&out.train, TRAIN), (&out.holdout, HOLDOUT)] {
        assert_eq!(corpus.to_p8().unwrap(), golden);
        let read = FiaPairCorpus::from_p8(golden).unwrap();
        assert_eq!(read, *corpus);
        assert_eq!(read.to_p8().unwrap(), golden);
        assert_eq!(read.evalids.len(), 8);
        assert_eq!(read.snapshots, out.manifest.snapshots);
        assert_eq!(read.snapshot_sha256, out.manifest.snapshot_sha256);
        assert_eq!(read.holdout, out.manifest.manifest_digest);
    }
    assert_eq!(out.manifest.to_p8().unwrap(), MANIFEST);
    assert_eq!(FiaHoldoutManifest::from_p8(MANIFEST).unwrap(), out.manifest);
    assert_eq!(
        out.manifest.compute_manifest_digest().unwrap(),
        out.manifest.manifest_digest
    );
    assert_eq!(out.manifest.holdout_evalids, out.holdout.evalids);
    assert_ne!(out.train.digest().unwrap(), out.holdout.digest().unwrap());
    assert_ne!(out.train.evalids, out.holdout.evalids);
    assert_eq!(out.train.as_of, spec().train_as_of);
    assert_eq!(out.holdout.as_of, spec().as_of);
    assert_eq!(out.max_invyr, 2024);
    assert_eq!(out.selections.len(), 16);
    assert_eq!(out.train.snapshots[0].state, StateCode(*b"LA"));
    assert!(
        out.label
            .statutory
            .contains(&StatutoryFlag::FiaTpoProtected)
    );
}

#[test]
fn holdout_uses_every_ancestor_and_contains_no_outcome() {
    let mut p = panels();
    let out = run(&p);
    let r = &out.report;
    assert_eq!(
        (
            r.pairs_read,
            r.train_pairs,
            r.holdout_pairs,
            r.excluded_pairs,
            r.excluded_lineages
        ),
        (5, 2, 1, 2, 1)
    );
    assert_eq!(out.manifest.entries.len(), 1);
    let held = &out.holdout.pairs[0];
    let e = &out.manifest.entries[0];
    assert_eq!(
        (
            e.id,
            e.lineage,
            e.county,
            e.prev_meas_year,
            e.meas_year,
            &e.water_mm_y
        ),
        (
            held.id,
            held.lineage,
            held.county,
            held.prev_meas_year,
            held.meas_year,
            &held.water_mm_y
        )
    );
    assert!(out.train.pairs.iter().all(|row| row.lineage != e.lineage));
    // Change only a held-out outcome and sever training eligibility of
    // the intervening visit. Neither may change the earlier split.
    p[0].visits[5].stems[0].dbh = Known::Is(qty(19.0, FIA_UNIT_INCHES));
    p[0].visits[4].membership.clear();
    let changed = run(&p);
    assert_eq!(changed.report.excluded_pairs, 1);
    assert_eq!(changed.report.unselected, 1);
    assert_ne!(changed.holdout, out.holdout);
    assert_eq!(changed.train, out.train);
    assert_eq!(changed.manifest, out.manifest);
}

#[test]
fn key_separation_and_source_identifiers_do_not_cross() {
    let p = panels();
    let out = run(&p);
    let other = compile(&p, &weather(), &spec(), &[41; 32]).unwrap();
    for (a, b) in out.train.pairs.iter().zip(&other.train.pairs) {
        assert_ne!(a.id, b.id);
        assert_ne!(a.lineage, b.lineage);
        assert_ne!(a.id, a.lineage);
    }
    assert_ne!(out.manifest.manifest_digest, other.manifest.manifest_digest);
    // Independent b3sum --derive-key vectors on the invented TX pair.
    let tx = &out.train.pairs[1];
    assert_eq!(
        tx.id.to_hex(),
        "ed63cc86a9947ce4474034c77590c0e7459b144e07530e49f4246d045f3815ea"
    );
    assert_eq!(
        tx.lineage.to_hex(),
        "7114a3593c4b3f09cac9dd3d74f1eb54b7900df4657a65c29174843311f43645"
    );
    for bytes in [TRAIN, HOLDOUT, MANIFEST] {
        let text = std::str::from_utf8(bytes).unwrap();
        for id in p
            .iter()
            .flat_map(|state| &state.visits)
            .flat_map(|v| std::iter::once(&v.plot_cn).chain(v.stems.iter().map(|s| &s.tree_cn)))
        {
            assert!(!text.contains(id));
        }
        for private in [
            "plot_cn",
            "tree_cn",
            "latitude",
            "longitude",
            "previous_id",
            "membership",
            "sampled",
        ] {
            assert!(!text.contains(private));
        }
        for context in [
            "FFOREST-INGEST-KEY-1/fia-pair-id",
            "FFOREST-INGEST-KEY-1/fia-pair-lineage",
            "FFOREST-INGEST-KEY-1/fia-slot",
        ] {
            assert!(!text.contains(&Digest32::derive(context, &test_key()).to_hex()));
        }
    }
    for forbidden in ["stems", "site_trees", "dbh", "trtcd", "si_ft", "status"] {
        assert!(!std::str::from_utf8(MANIFEST).unwrap().contains(forbidden));
    }
}

#[test]
fn a_control_number_copied_into_crossing_metadata_refuses_without_echoing_it() {
    use fforest_core::data_contract::EcoUnitCode;
    use fforest_core::units::{BasisTag, RuleEditionId};
    for i in 0..6 {
        let mut p = panels();
        // Even plot keys excluded from training and cross-state references
        // are protected. Include the nested and free-text fields in the scan.
        let plot = p[0].visits[3].plot_cn.clone();
        let tree = p[1].visits[0].stems[0].tree_cn.clone();
        match i {
            0 => p[0].visits[1].eco_unit = Known::Is(EcoUnitCode(plot)),
            1 => p[1].visits[1].stems[0].protocol.age_ref = format!("measured on {plot}"),
            2 => p[0].visits[5].stems[0].protocol.bark_basis = tree,
            3 => p[1].pin.modified_date = Some(format!("release:{plot}")),
            4 => p[0].status_edition = tree,
            _ => {
                p[0].visits[1].conditions[0].row.site_trees[0]
                    .ht
                    .bases
                    .insert(BasisTag::Rule(RuleEditionId(tree)));
            }
        }
        refused(&p, REF_218);
    }
}

#[test]
fn exposure_status_and_predecessor_linkage() {
    let out = run(&panels());
    let la = &out.train.pairs[0];
    assert_eq!(la.county.as_str(), "22001");
    let r = &out.report;
    assert_eq!(
        (
            r.survivors,
            r.nonpositive_increments,
            r.deaths,
            r.removed,
            r.untimed_removals,
            r.unmatched,
            r.ingrowth
        ),
        (3, 2, 1, 2, 1, 1, 1)
    );
    let period = Ratio::new(5, 1).unwrap();
    assert_eq!(la.stems.len(), 6);
    for t in &la.stems {
        assert_eq!(t.prev_dbh.is_none(), t.status == FiaTreeStatus::Ingrowth);
        assert_eq!(t.cause.status_edition, "FIADB-v9.3");
        assert_eq!(t.tpa.unit, FIA_UNIT_TREES_PER_ACRE);
        let (lo, hi) = t.at_risk_y.into_endpoints();
        match t.status {
            FiaTreeStatus::Survivor => {
                assert_eq!((lo, hi), (period, period));
                assert_eq!(t.dbh, Known::Is(t.prev_dbh.clone().unwrap()));
                assert_eq!(t.prev_cr_pct, Known::Is(40));
            }
            FiaTreeStatus::Dead => {
                assert_eq!((lo, hi), (Ratio::ZERO, period));
                assert_eq!(
                    t.censoring,
                    CensoringRecord::IntervalDetected { lo_y: lo, hi_y: hi }
                );
            }
            FiaTreeStatus::Removed => match t.censoring {
                CensoringRecord::TimedRemoval { removal_y } => {
                    assert_eq!((removal_y, lo, hi), (Ratio::ONE, Ratio::ONE, Ratio::ONE))
                }
                CensoringRecord::UntimedRemoval => assert_eq!((lo, hi), (Ratio::ZERO, period)),
                _ => panic!("wrong removal censoring"),
            },
            FiaTreeStatus::Unmatched => {
                assert_eq!(t.censoring, CensoringRecord::MissingStatus);
                assert_eq!(t.dbh, Known::Unknown(UnknownWhy::Unrecorded));
                assert_eq!((lo, hi), (Ratio::ZERO, period));
            }
            FiaTreeStatus::Ingrowth => assert_eq!((lo, hi), (Ratio::ZERO, Ratio::ZERO)),
        }
    }
    assert_eq!(la.conds[0].trtcd, [10, 0, 0]);
}

#[test]
fn mixed_condition_ba_and_previous_features() {
    let mut p = panels();
    let out = run(&p);
    let tx = &out.train.pairs[1];
    assert_eq!(tx.stems[0].dbh, Known::Is(qty(9.5, FIA_UNIT_INCHES)));
    assert!((tx.stems[0].condition_ba.v - 6.56467).abs() < 5e-6);
    assert_eq!(tx.stems[0].condition_ba.unit, FIA_UNIT_SQFT_PER_ACRE);
    assert_eq!(tx.conds[0].stdage_y, Known::Is(13));
    assert_eq!(tx.conds[0].siteclcd, Known::Is(2));
    assert_eq!(tx.conds[0].site_trees[0].ht.unit, FIA_UNIT_FEET);
    assert_eq!(tx.site, Known::Unknown(UnknownWhy::NoEvidence));
    assert_eq!(out.report.omitted_bases, 6);
    let old = &mut p[0].visits[0];
    old.conditions[0].row.stdage_y = Known::Unknown(UnknownWhy::Unrecorded);
    old.conditions[0].row.siteclcd = Known::Unknown(UnknownWhy::Unrecorded);
    old.conditions[0]
        .sampled
        .insert(PlotBasis::Microplot, Ratio::new(1, 4).unwrap());
    let mut micro = old.stems[0].clone();
    micro.tree_cn.push_str("-micro");
    micro.basis = PlotBasis::Microplot;
    old.stems.push(micro);
    let changed = run(&p);
    let tx = &changed.train.pairs[1];
    assert_eq!(tx.conds[0].stdage_y, Known::Unknown(UnknownWhy::Unrecorded));
    assert_eq!(tx.conds[0].siteclcd, Known::Unknown(UnknownWhy::Unrecorded));
    assert!((tx.stems[0].condition_ba.v - 3.0 * 6.56467).abs() < 5e-6);
    assert_eq!(changed.report.omitted_bases, 5);
}

#[test]
fn publication_cut_tie_lag_and_late_release() {
    let mut p = panels();
    let e = p[0]
        .evaluations
        .iter()
        .find(|e| e.id == 481803)
        .copied()
        .unwrap();
    let fallback = Evaluation {
        first_seen: None,
        ..e
    };
    assert_eq!(
        fallback.published().unwrap().to_rfc3339(),
        "2020-03-14T06:59:02.399999Z"
    );
    let tx = &mut p[0];
    tx.evaluations.push(Evaluation { id: 481802, ..e });
    tx.evaluations.push(Evaluation {
        id: 481809,
        first_seen: Some(spec().train_as_of.checked_add_micros(1).unwrap()),
        ..e
    });
    tx.evaluations.push(Evaluation {
        id: 482609,
        first_seen: Some(spec().as_of.checked_add_micros(1).unwrap()),
        ..e
    });
    tx.evaluations
        .iter_mut()
        .find(|x| x.id == 482403)
        .unwrap()
        .first_seen = None;
    let out = run(&p);
    assert!(
        out.train
            .evalids
            .contains(&(StateCode(*b"TX"), EvalType::ExpGrow, 481803))
    );
    let late = out.selections.iter().find(|s| s.id == 482403).unwrap();
    assert!(late.used_lag && late.holdout);
    assert_eq!(out.selections.iter().filter(|s| s.used_lag).count(), 1);
    assert!(
        !out.selections
            .iter()
            .any(|s| [481802, 481809, 482609].contains(&s.id))
    );
}

#[test]
fn missing_mixed_and_foreign_evaluations_refuse() {
    let mut p = panels();
    let e = p[0].evaluations.pop().unwrap();
    refused(&p, REF_257);
    p[0].evaluations.extend([e, e]);
    refused(&p, REF_257);
    p[0].evaluations.pop();
    p[0].visits[1]
        .membership
        .insert((EvalType::ExpGrow, 221803));
    refused(&p, REF_257);
    p[0].visits[1].membership.clear();
    p[0].visits[5]
        .membership
        .insert((EvalType::ExpGrow, 481803));
    refused(&p, REF_257);
}

#[test]
fn unpinned_or_mixed_snapshot_and_missing_protection_refuse() {
    let mut p = panels();
    refused(&p[..1], REF_258);
    p[0].pin.snapshot_sha256 = None;
    refused(&p, REF_258);
    let mut p = panels();
    p[1].pin.volume_edition = Some("legacy".into());
    refused(&p, REF_258);
    let mut p = panels();
    p[1].pin.source_id = "fia.fiadb.tx".into();
    refused(&p, REF_258);
    let mut p = panels();
    p[0].label.statutory.clear();
    refused(&p, REF_218);
}

#[test]
fn duplicate_pairs_collapse_but_disagreements_and_cycles_refuse() {
    let mut p = panels();
    let duplicate = p[0].visits[1].clone();
    p[0].visits.push(duplicate);
    let out = run(&p);
    assert_eq!((out.report.pairs_read, out.report.duplicates), (6, 1));
    assert_eq!(out.train.to_p8().unwrap(), TRAIN);
    p[0].visits.last_mut().unwrap().year = 2017;
    refused(&p, REF_218);
    p[0].visits.pop();
    p[0].visits[0].previous_plot_cn = Some(p[0].visits[1].plot_cn.clone());
    refused(&p, REF_218);
    p[0].visits[0].previous_plot_cn = Some("missing".into());
    refused(&p, REF_218);
    p[0].visits[0].previous_plot_cn = None;
    p[0].visits[1].county = Fips::new("22001").unwrap();
    refused(&p, REF_218);
}

#[test]
fn bad_stem_links_units_samples_and_exposures_refuse() {
    for edit in 0..8 {
        let mut p = panels();
        let tx = &mut p[0].visits;
        match edit {
            0 => tx[1].stems[0].previous_tree_cn = Some("unlinked".into()),
            1 => tx[0].stems[0].dbh = Known::Is(qty(12.0, FIA_UNIT_METRES)),
            2 => tx[0].conditions[0].sampled.clear(),
            3 => tx[1].stems[0].previous_tree_cn = None,
            4 => tx[1].stems[0].status = StemStatus::Ingrowth,
            5 => {
                tx[1].stems[0].status = StemStatus::Removed {
                    elapsed_y: Some(Ratio::new(6, 1).unwrap()),
                }
            }
            6 => {
                tx[1].stems[0].status = StemStatus::Dead {
                    detected: Some(Interval::new(Ratio::ONE, Ratio::ONE).unwrap()),
                }
            }
            _ => {
                let mut second = tx[1].stems[0].clone();
                second.tree_cn.push_str("-other");
                tx[1].stems.push(second);
            }
        }
        refused(&p, REF_218);
    }
}

#[test]
fn protocol_and_tpa_are_never_rescaled() {
    for dbh_protocol in [
        DbhProtocol::BcBreastHeight1_3m,
        DbhProtocol::RootCollar,
        DbhProtocol::ExceptionalHeight {
            height_m: qty(1.6764, FIA_UNIT_METRES),
        },
    ] {
        let mut p = panels();
        p[0].visits[1].stems[0].protocol.dbh_protocol = dbh_protocol.clone();
        let out = run(&p);
        let stem = &out.train.pairs[1].stems[0];
        assert_eq!(stem.meas_protocol.dbh_protocol, dbh_protocol);
        assert_eq!(stem.dbh, Known::Is(qty(9.5, FIA_UNIT_INCHES)));
        assert_eq!(stem.tpa, qty(6.018046, FIA_UNIT_TREES_PER_ACRE));
    }
}

#[test]
fn no_zero_filling_and_no_spatial_join() {
    let p = panels();
    let out = run(&p);
    for (pair, mm) in [
        (&out.train.pairs[0], 3.0),
        (&out.train.pairs[1], 1.0),
        (&out.holdout.pairs[0], 2.0),
    ] {
        let Known::Is(water) = &pair.water_mm_y else {
            panic!("missing weather")
        };
        assert_eq!(water.unit, FIA_UNIT_MM_PER_YEAR);
        assert!((water.v - (365.0 * mm - 6.68477)).abs() < 5e-6);
    }
    let none = compile(&p, &DaymetCountyTable::default(), &spec(), &test_key()).unwrap();
    assert_eq!(none.report.missing_weather, 3);
    assert_eq!(
        none.manifest.entries[0].water_mm_y,
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_ne!(none.manifest.manifest_digest, out.manifest.manifest_digest);
}

#[test]
fn prior_population_harvest_cannot_restore_held_ancestors_to_training() {
    let mut p = panels();
    let end = &mut p[0].visits[5];
    end.conditions[0].row.stdorgcd = 0;
    end.conditions[0].row.fortypcd = 999;
    end.conditions[0].row.trtcd[0] = 10;
    end.stems[0].status = StemStatus::Removed { elapsed_y: None };
    let out = run(&p);
    assert_eq!(out.manifest.to_p8().unwrap(), MANIFEST);
    assert_eq!(out.train.to_p8().unwrap(), TRAIN);
    assert_eq!(out.report.excluded_lineages, 1);
    assert_eq!(out.report.excluded_pairs, 2);
    let row = &out.holdout.pairs[0];
    assert_eq!(
        row.conds[0],
        fforest_core::data_contract::FiaPairCond {
            stdage_y: Known::Is(18),
            siteclcd: Known::Is(3),
            ..p[0].visits[5].conditions[0].row.clone()
        }
    );
    assert_eq!(row.stems[0].status, FiaTreeStatus::Removed);
    assert_eq!(row.stems[0].censoring, CensoringRecord::UntimedRemoval);
}

#[test]
fn prior_population_preserves_training_deaths_after_a_type_change() {
    let mut p = panels();
    let end = &mut p[0].visits[1];
    end.conditions[0].row.fortypcd = 123;
    end.stems[0].status = StemStatus::Dead { detected: None };
    let out = run(&p);
    assert_eq!(out.train.pairs.len(), 2);
    assert_eq!(out.train.pairs[1].conds[0].fortypcd, 123);
    assert_eq!(out.train.pairs[1].stems[0].status, FiaTreeStatus::Dead);
    assert_eq!(out.report.deaths, 2);
}

#[test]
fn prior_population_a_new_plantation_is_not_a_previous_plantation() {
    for prior in [0, 4] {
        let mut p = panels();
        p[0].visits[prior].conditions[0].row.stdorgcd = 0;
        let out = run(&p);
        assert_eq!(out.report.unselected, 1);
        if prior == 0 {
            assert_eq!(out.train.pairs.len(), 1);
            assert_eq!(out.manifest.to_p8().unwrap(), MANIFEST);
        } else {
            assert!(out.manifest.entries.is_empty());
            assert!(out.holdout.pairs.is_empty());
            assert_eq!(out.train.pairs.len(), 4);
        }
    }
}

#[test]
fn prior_population_requires_origin_and_forest_type_on_the_same_condition() {
    let mut p = panels();
    let prior = &mut p[0].visits[0].conditions;
    let mut other = prior[0].clone();
    other.row.cond_id = 2;
    other.row.stdorgcd = 0;
    prior[0].row.fortypcd = 123;
    prior.push(other);
    assert_eq!(run(&p).train.pairs.len(), 1);
    // A qualifying second condition admits the visit, without dropping
    // initially live stems from other conditions in the raw pair corpus.
    p[0].visits[0].conditions[1].row.stdorgcd = 1;
    let out = run(&p);
    assert_eq!(out.train.pairs.len(), 2);
    assert_eq!(out.train.pairs[1].stems[0].cond_id, 1);
}

#[test]
fn exclusions_reconcile_and_do_not_include_an_out_of_mirror_holdout() {
    let mut p = panels();
    p[0].visits[1].remper_y = Some(Ratio::ZERO);
    p[0].visits[3].remper_y = None;
    p[0].visits[3].conditions[0].row.stdorgcd = 0;
    p[0].visits[5].year = 2025;
    for e in &mut p[0].evaluations {
        if e.end_invyr == 2024 {
            e.end_invyr = 2025;
        }
    }
    let out = run(&p);
    let r = out.report;
    assert_eq!(
        (
            r.pairs_read,
            r.nonpositive_period,
            r.missing_period,
            r.unselected,
            r.outside_holdout_mirror,
            r.train_pairs,
            r.holdout_pairs
        ),
        (5, 1, 1, 1, 1, 1, 0)
    );
    assert!(out.manifest.entries.is_empty());
}

#[test]
fn the_four_state_roster_preserves_leading_zeroes_and_separate_cuts() {
    let mut p = panels();
    let mut full = spec();
    for (state, code, county) in [("AL", 1, "01001"), ("MS", 28, "28001")] {
        let mut copy = p[1].clone();
        copy.state = StateCode::new(state).unwrap();
        full.states.insert(copy.state);
        copy.pin.source_id = format!("fia.fiadb.{}", state.to_ascii_lowercase());
        copy.pin.snapshot_sha256 = Some(fforest_core::sha256::sha256(state.as_bytes()));
        let recode = |id: u32| code * 10_000 + id % 10_000;
        for e in &mut copy.evaluations {
            e.id = recode(e.id);
        }
        for v in &mut copy.visits {
            v.county = Fips::new(county).unwrap();
            v.membership = v
                .membership
                .iter()
                .map(|&(kind, id)| (kind, recode(id)))
                .collect();
            let rename = |s: &mut String| *s = s.replace("-la-", &format!("-{state}-"));
            rename(&mut v.plot_cn);
            if let Some(prev) = &mut v.previous_plot_cn {
                rename(prev);
            }
            for t in &mut v.stems {
                rename(&mut t.tree_cn);
                if let Some(prev) = &mut t.previous_tree_cn {
                    rename(prev);
                }
            }
        }
        p.push(copy);
    }
    let out = compile(&p, &weather(), &full, &test_key()).unwrap();
    assert_eq!(
        (
            out.train.snapshots.len(),
            out.selections.len(),
            out.train.evalids.len(),
            out.holdout.evalids.len()
        ),
        (4, 32, 16, 16)
    );
    assert_eq!(
        out.train
            .pairs
            .iter()
            .map(|r| r.county.as_str())
            .collect::<Vec<_>>(),
        ["01001", "22001", "28001", "48001"]
    );
    assert_eq!(out.report.missing_weather, 2);
    assert_eq!(out.holdout.pairs.len(), 1);
    assert_eq!(out.manifest.entries.len(), 1);
    assert_eq!(
        FiaPairCorpus::from_p8(&out.train.to_p8().unwrap()).unwrap(),
        out.train
    );
}

#[test]
fn shared_lineage_and_site_tree_order_survive_intervening_visits() {
    let mut p = panels();
    p[0].visits[5].membership.clear();
    let sites = &mut p[0].visits[4].conditions[0].row.site_trees;
    let mut second = sites[0].clone();
    second.age_at_dbh_y += 1;
    sites.push(second);
    let a = run(&p);
    assert_eq!(a.report.train_pairs, 4);
    let chain: Vec<_> = a
        .train
        .pairs
        .iter()
        .filter(|r| r.county.as_str() == "48003")
        .collect();
    assert_eq!(chain.len(), 2);
    assert_ne!(chain[0].id, chain[1].id);
    assert_eq!(chain[0].lineage, chain[1].lineage);
    p[0].visits[4].conditions[0].row.site_trees.reverse();
    assert_eq!(a.train.to_p8().unwrap(), run(&p).train.to_p8().unwrap());
}

#[test]
fn compile_deterministic_under_row_order() {
    let weather = weather();
    let mut p = panels();
    let mut observed = BTreeSet::new();
    for seed in 0..64 {
        let key = PhiloxKey {
            seed,
            kernel: 131,
            tile: 161,
        };
        let mut index = 0;
        let mut next = || {
            index += 1;
            draw_u64(&key, index)
        };
        fn shuffle<T>(v: &mut [T], next: &mut impl FnMut() -> u64) {
            for i in (1..v.len()).rev() {
                let j = next() as usize % (i + 1);
                v.swap(i, j);
            }
        }
        shuffle(&mut p, &mut next);
        for state in &mut p {
            shuffle(&mut state.evaluations, &mut next);
            shuffle(&mut state.visits, &mut next);
            for v in &mut state.visits {
                shuffle(&mut v.stems, &mut next);
                shuffle(&mut v.conditions, &mut next);
            }
        }
        observed.insert(p[0].state);
        let out = compile(&p, &weather, &spec(), &test_key()).unwrap();
        assert_eq!(out.train.to_p8().unwrap(), TRAIN);
        assert_eq!(out.holdout.to_p8().unwrap(), HOLDOUT);
        assert_eq!(out.manifest.to_p8().unwrap(), MANIFEST);
    }
    assert_eq!(observed.len(), 2);
}
