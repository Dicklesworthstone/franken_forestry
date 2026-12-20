//! Check the variable text that can cross the boundary, including custom
//! quantity bases. Only compare source keys inside ingest. Never echo a hit.

use super::{StatePanel, Visit, invalid, valid_cn};
use fforest_core::data_contract::{DbhProtocol, FiaPairCond, FiaPairCorpus};
use fforest_core::refusal::Refusal;
use fforest_core::units::{BasisTag, Known, QtyValue};
use std::collections::{BTreeMap, BTreeSet};

fn quantity<'a>(texts: &mut BTreeSet<&'a str>, qty: &'a QtyValue) {
    for basis in &qty.bases {
        match basis {
            BasisTag::Merch(id) => {
                texts.insert(&id.0);
            }
            BasisTag::Rule(id) => {
                texts.insert(&id.0);
            }
            _ => {}
        }
    }
}

fn condition<'a>(texts: &mut BTreeSet<&'a str>, cond: &'a FiaPairCond) {
    if let Known::Is(si) = &cond.si_ft {
        quantity(texts, si);
    }
    for tree in &cond.site_trees {
        quantity(texts, &tree.dbh);
        quantity(texts, &tree.ht);
    }
}

fn collect<'a>(texts: &mut BTreeSet<&'a str>, corpus: &'a FiaPairCorpus) {
    texts.insert(&corpus.volume_edition);
    for snapshot in &corpus.snapshots {
        texts.insert(snapshot.source.as_str());
        texts.insert(&snapshot.release);
    }
    for row in &corpus.pairs {
        if let Known::Is(code) = &row.eco_unit {
            texts.insert(&code.0);
        }
        if let Known::Is(water) = &row.water_mm_y {
            quantity(texts, water);
        }
        for cond in &row.conds {
            condition(texts, cond);
        }
        for tree in &row.stems {
            let protocol = &tree.meas_protocol;
            texts.insert(&tree.cause.status_edition);
            texts.insert(&protocol.uphill_leaning_rule);
            texts.insert(&protocol.bark_basis);
            texts.insert(&protocol.age_ref);
            if let DbhProtocol::ExceptionalHeight { height_m } = &protocol.dbh_protocol {
                quantity(texts, height_m);
            }
            quantity(texts, &tree.tpa);
            quantity(texts, &tree.condition_ba);
            if let Some(prev) = &tree.prev_dbh {
                quantity(texts, prev);
            }
            for q in [&tree.dbh, &tree.prev_ht, &tree.ht] {
                if let Known::Is(value) = q {
                    quantity(texts, value);
                }
            }
        }
    }
}

/// The manifest has the same snapshot metadata and weather as the held
/// corpus. The other fields are typed numbers, enums and derived digests.
pub(super) fn check(
    panels: &[StatePanel],
    train: &FiaPairCorpus,
    holdout: &FiaPairCorpus,
    initial: &[&Visit],
) -> Result<(), Refusal> {
    let mut texts = BTreeSet::new();
    collect(&mut texts, train);
    collect(&mut texts, holdout);
    for previous in initial {
        if let Known::Is(code) = &previous.eco_unit {
            texts.insert(&code.0);
        }
        for c in &previous.conditions {
            condition(&mut texts, &c.row);
        }
    }
    if texts.iter().any(|v| !fforest_core::ids::valid_key(v)) {
        return Err(invalid("ingest.fiapair.metadata"));
    }
    // Source keys normally have a few distinct lengths. Compare each
    // metadata string once, even when shared by millions of stem rows.
    let max = texts.iter().map(|s| s.len()).max().unwrap_or(0);
    let mut keys = BTreeMap::<usize, BTreeSet<&str>>::new();
    for visit in panels.iter().flat_map(|p| &p.visits) {
        let plots = std::iter::once(&visit.plot_cn).chain(&visit.previous_plot_cn);
        let trees = visit
            .stems
            .iter()
            .flat_map(|s| std::iter::once(&s.tree_cn).chain(&s.previous_tree_cn));
        for cn in plots.chain(trees) {
            if cn.len() <= max && valid_cn(cn) {
                keys.entry(cn.len()).or_default().insert(cn);
            }
        }
    }
    for text in texts {
        for (len, group) in keys.range(..=text.len()) {
            for (start, _) in text.char_indices() {
                if text
                    .get(start..start + len)
                    .is_some_and(|s| group.contains(s))
                {
                    return Err(invalid("ingest.fiapair.source_key_residue"));
                }
            }
        }
    }
    Ok(())
}
