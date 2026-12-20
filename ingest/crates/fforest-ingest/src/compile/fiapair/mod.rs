//! Compile reviewed, in-memory Gulf South FIA visits into the three
//! FMT-FIAPAIR-1 objects (§14.1, §14.8, BD-166). Only opaque visit and
//! lineage digests cross the ingest boundary. This module has no file,
//! spatial lookup, publication or custody role.

mod mfia;
mod residue;
mod selection;
mod stems;

pub use mfia::{MfiaPanel, prepare_mfia};
pub use selection::{Evaluation, Selection};
pub use stems::{Condition, PlotBasis, Stem, StemStatus};

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::authz::{Label, StatutoryFlag};
use fforest_core::data_contract::{
    EcoUnitCode, EvalType, FiaEpochEntry, FiaHoldoutManifest, FiaPairCorpus, FiaPairRow,
    FiaSnapshotRef, StateCode,
};
use fforest_core::ids::{Digest32, Fips, Sha256, SourceId};
use fforest_core::refusal::{REF_218, REF_258, REF_276, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, Ratio, UnknownWhy};

use super::daymet::DaymetCountyTable;
use crate::sources::fiadb::{FiadbPin, classify_fiadb_source_key};

fn invalid(field: &str) -> Refusal {
    Refusal::at(REF_218, field).expect("registered FIA integrity refusal")
}

fn unpinned() -> Refusal {
    Refusal::at(REF_258, "ingest.fiapair.snapshot").expect("registered snapshot refusal")
}

/// Both selection dates are inclusive. The caller freezes the training cut.
/// Explicit subsets of the four states are allowed for partial replays.
pub struct FiaCompileSpec {
    pub states: BTreeSet<StateCode>,
    pub train_as_of: ForestTime,
    pub as_of: ForestTime,
    pub volume_edition: String,
}

/// Quarantined source data. Raw identifiers are deliberately absent from
/// Debug, the output report and the public corpus types.
#[derive(Clone)]
pub struct StatePanel {
    pub state: StateCode,
    pub pin: FiadbPin,
    pub label: Label,
    pub status_edition: String,
    pub evaluations: Vec<Evaluation>,
    pub visits: Vec<Visit>,
}

#[derive(Clone, PartialEq)]
pub struct Visit {
    pub plot_cn: String,
    pub previous_plot_cn: Option<String>,
    pub county: Fips,
    pub year: u16,
    pub remper_y: Option<Ratio>,
    pub eco_unit: Known<EcoUnitCode>,
    pub membership: BTreeSet<(EvalType, u32)>,
    pub conditions: Vec<Condition>,
    pub stems: Vec<Stem>,
}

/// Counts only. Visits without predecessors are ancestry roots, outside
/// the pair denominator. Counts of stems and missing bases use emitted pairs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FiaCompileReport {
    pub pairs_read: usize,
    pub duplicates: usize,
    pub unselected: usize,
    pub missing_period: usize,
    pub nonpositive_period: usize,
    pub outside_holdout_mirror: usize,
    pub excluded_pairs: usize,
    pub excluded_lineages: usize,
    pub train_pairs: usize,
    pub holdout_pairs: usize,
    pub missing_weather: usize,
    pub outside_mirror: usize,
    pub omitted_bases: usize,
    pub survivors: usize,
    pub nonpositive_increments: usize,
    pub deaths: usize,
    pub removed: usize,
    pub untimed_removals: usize,
    pub unmatched: usize,
    pub ingrowth: usize,
}

/// Ingest-local bundle. Only the three S0 objects have crossing formats.
/// Their custody label must accompany all three whenever they are staged.
pub struct FiaCompileOutput {
    pub train: FiaPairCorpus,
    pub holdout: FiaPairCorpus,
    pub manifest: FiaHoldoutManifest,
    pub report: FiaCompileReport,
    pub selections: Vec<Selection>,
    pub max_invyr: u16,
    pub label: Label,
}

fn state_fips(state: StateCode) -> Result<u8, Refusal> {
    match &state.0 {
        b"AL" => Ok(1),
        b"LA" => Ok(22),
        b"MS" => Ok(28),
        b"TX" => Ok(48),
        _ => Err(unpinned()),
    }
}

impl StatePanel {
    fn snapshot(&self, spec: &FiaCompileSpec) -> Result<FiaSnapshotRef, Refusal> {
        let (content_sha256, release, edition) = self.pin.require_pinned(true)?;
        let Some((true, st)) = classify_fiadb_source_key(&self.pin.source_id) else {
            return Err(unpinned());
        };
        if content_sha256 == Sha256::default()
            || edition != Some(spec.volume_edition.as_str())
            || !st.as_bytes().eq_ignore_ascii_case(&self.state.0)
            || self.status_edition.trim().is_empty()
        {
            return Err(unpinned());
        }
        if !self
            .label
            .statutory
            .contains(&StatutoryFlag::FiaTpoProtected)
        {
            return Err(invalid("ingest.fiapair.protected_label"));
        }
        Ok(FiaSnapshotRef {
            state: self.state,
            source: SourceId::new(&self.pin.source_id).map_err(|_| unpinned())?,
            release: release.to_owned(),
            content_sha256,
        })
    }
}

struct Keys {
    pair: Digest32,
    lineage: Digest32,
}

impl Keys {
    fn new(secret: &[u8; 32]) -> Self {
        Self {
            pair: Digest32::derive("FFOREST-INGEST-KEY-1/fia-pair-id", secret),
            lineage: Digest32::derive("FFOREST-INGEST-KEY-1/fia-pair-lineage", secret),
        }
    }

    fn pair(&self, state: u8, current: &str, previous: &str) -> Result<Digest32, Refusal> {
        let mut input = self.pair.0.to_vec();
        input.push(state);
        for cn in [current, previous] {
            let len = u32::try_from(cn.len()).map_err(|_| invalid("ingest.fiapair.id_length"))?;
            input.extend_from_slice(&len.to_le_bytes());
            input.extend_from_slice(cn.as_bytes());
        }
        Ok(Digest32::derive("FFOREST-FIAPAIR-1/id", &input))
    }

    fn lineage(&self, root: &str) -> Digest32 {
        let mut input = self.lineage.0.to_vec();
        input.extend_from_slice(root.as_bytes());
        Digest32::derive("FFOREST-FIAPAIR-1/lineage", &input)
    }
}

struct Pair<'a> {
    now: &'a Visit,
    previous: &'a Visit,
    edition: &'a str,
    period: Ratio,
    epoch: FiaEpochEntry,
    held: bool,
}

fn valid_cn(cn: &str) -> bool {
    !cn.is_empty() && cn.trim() == cn && !cn.contains(char::is_control)
}

/// Follow every predecessor, including visits outside both selected releases.
/// Strictly increasing years give a topological order and rule out cycles.
fn collect_panel<'a>(
    panel: &'a StatePanel,
    spec: &FiaCompileSpec,
    cuts: &selection::Cuts,
    weather: &DaymetCountyTable,
    keys: &Keys,
    report: &mut FiaCompileReport,
    pairs: &mut Vec<Pair<'a>>,
) -> Result<(), Refusal> {
    let state = state_fips(panel.state)?;
    let mut visits = BTreeMap::new();
    for visit in &panel.visits {
        let county = visit.county.as_str().as_bytes();
        if !valid_cn(&visit.plot_cn)
            || visit.year == 0
            || (county[0] - b'0') * 10 + (county[1] - b'0') != state
            || &county[2..] == b"000"
        {
            return Err(invalid("ingest.fiapair.visit"));
        }
        if visit.previous_plot_cn.is_some() {
            report.pairs_read += 1;
        }
        if let Some(old) = visits.insert(visit.plot_cn.as_str(), visit) {
            if old != visit {
                return Err(invalid("ingest.fiapair.conflicting_visit"));
            }
            if visit.previous_plot_cn.is_some() {
                report.duplicates += 1;
            }
        }
    }
    let mut ordered: Vec<_> = visits.values().copied().collect();
    ordered.sort_by_key(|v| v.year);
    let mut roots = BTreeMap::new();
    for now in ordered {
        let role = cuts.classify(now, spec.train_as_of.to_civil().0.year())?;
        let Some(prev) = now.previous_plot_cn.as_deref() else {
            roots.insert(now.plot_cn.as_str(), keys.lineage(&now.plot_cn));
            continue;
        };
        let previous = visits
            .get(prev)
            .copied()
            .filter(|p| p.year < now.year)
            .ok_or_else(|| invalid("ingest.fiapair.predecessor"))?;
        let lineage = *roots
            .get(prev)
            .ok_or_else(|| invalid("ingest.fiapair.lineage"))?;
        roots.insert(now.plot_cn.as_str(), lineage);

        // B3D-WP-05a-57 fixes both cohorts before the observed treatment.
        // A clearcut can change the end code and must not release the entire
        // lineage back to training. BD-166 still carries current COND fields.
        let planted = previous
            .conditions
            .iter()
            .any(|c| c.row.stdorgcd == 1 && c.row.fortypcd == 161);
        let Some(held) = role.filter(|_| planted) else {
            report.unselected += 1;
            continue;
        };
        let Some(period) = now.remper_y else {
            report.missing_period += 1;
            continue;
        };
        if period <= Ratio::ZERO {
            report.nonpositive_period += 1;
            continue;
        }
        let water_mm_y = weather.water_mm_y(now.county, previous.year, now.year)?;
        if held && matches!(water_mm_y, Known::Unknown(UnknownWhy::OutsideMirror)) {
            report.outside_holdout_mirror += 1;
            continue;
        }
        let epoch = FiaEpochEntry {
            id: keys.pair(state, &now.plot_cn, prev)?,
            lineage,
            county: now.county,
            prev_meas_year: previous.year,
            meas_year: now.year,
            water_mm_y,
        };
        pairs.push(Pair {
            now,
            previous,
            edition: &panel.status_edition,
            period,
            epoch,
            held,
        });
    }
    Ok(())
}

/// Split first, before linking any outcome trees. Source IDs, plot membership
/// and stem links are never accepted as external covariate lookup keys.
pub fn compile(
    panels: &[StatePanel],
    weather: &DaymetCountyTable,
    spec: &FiaCompileSpec,
    ingest_secret: &[u8; 32],
) -> Result<FiaCompileOutput, Refusal> {
    compile_inner(panels, weather, spec, ingest_secret, None)
}

fn compile_inner(
    panels: &[StatePanel],
    weather: &DaymetCountyTable,
    spec: &FiaCompileSpec,
    ingest_secret: &[u8; 32],
    mut baselines: Option<&mut Vec<fforest_core::data_contract::fia_baseline::Baseline>>,
) -> Result<FiaCompileOutput, Refusal> {
    let states: BTreeMap<_, _> = panels.iter().map(|p| (p.state, p)).collect();
    if states.is_empty()
        || states.len() != panels.len()
        || !states.keys().copied().eq(spec.states.iter().copied())
        || spec.train_as_of >= spec.as_of
    {
        return Err(unpinned());
    }
    let keys = Keys::new(ingest_secret);
    let mut report = FiaCompileReport::default();
    let mut snapshots = Vec::new();
    let mut selections = Vec::new();
    let mut pairs = Vec::new();
    let mut label = Label::public();
    let mut max_invyr = 0;
    for panel in states.into_values() {
        snapshots.push(panel.snapshot(spec)?);
        label = label.join(&panel.label).map_err(|_| {
            Refusal::at(REF_276, "ingest.fiapair.licences").expect("registered licence refusal")
        })?;
        let cuts = selection::Cuts::select(panel, spec, &mut selections)?;
        max_invyr = max_invyr.max(
            panel
                .evaluations
                .iter()
                .map(|e| e.end_invyr)
                .max()
                .unwrap_or(0),
        );
        collect_panel(panel, spec, &cuts, weather, &keys, &mut report, &mut pairs)?;
    }
    pairs.sort_by_key(|p| (p.epoch.county, p.epoch.id));
    let entries: Vec<_> = pairs
        .iter()
        .filter(|p| p.held)
        .map(|p| p.epoch.clone())
        .collect();
    let held: BTreeSet<_> = entries.iter().map(|e| e.lineage).collect();
    let manifest = FiaHoldoutManifest::new(
        snapshots.clone(),
        spec.train_as_of,
        spec.volume_edition.clone(),
        selection::ids(&selections, true),
        entries,
    )?;
    let mut excluded = BTreeSet::new();
    let mut training = Vec::new();
    let mut holdout = Vec::new();
    let mut initial = Vec::new();
    for p in pairs {
        if !p.held && held.contains(&p.epoch.lineage) {
            excluded.insert(p.epoch.lineage);
            report.excluded_pairs += 1;
            continue;
        }
        match p.epoch.water_mm_y {
            Known::Unknown(UnknownWhy::OutsideMirror) => report.outside_mirror += 1,
            Known::Unknown(_) => report.missing_weather += 1,
            Known::Is(_) => {}
        }
        let mut bases = Vec::new();
        let collect = baselines.is_some() && !p.held;
        let (conds, stems) = stems::link(&p, &mut report, collect.then_some(&mut bases))?;
        let row = FiaPairRow {
            id: p.epoch.id,
            lineage: p.epoch.lineage,
            county: p.epoch.county,
            prev_meas_year: p.epoch.prev_meas_year,
            meas_year: p.epoch.meas_year,
            remper_y: p.period,
            water_mm_y: p.epoch.water_mm_y,
            site: Known::Unknown(UnknownWhy::NoEvidence),
            eco_unit: p.now.eco_unit.clone(),
            conds,
            stems,
        };
        if p.held {
            holdout.push(row);
        } else {
            if let Some(list) = &mut baselines {
                initial.push(p.previous);
                list.push(mfia::bind(&row, p.previous, p.now, bases)?);
            }
            training.push(row);
        }
    }
    report.excluded_lineages = excluded.len();
    report.train_pairs = training.len();
    report.holdout_pairs = holdout.len();
    let train = FiaPairCorpus::new(
        snapshots.clone(),
        spec.train_as_of,
        spec.volume_edition.clone(),
        selection::ids(&selections, false),
        manifest.manifest_digest,
        training,
    )?;
    let holdout = FiaPairCorpus::new(
        snapshots,
        spec.as_of,
        spec.volume_edition.clone(),
        manifest.holdout_evalids.clone(),
        manifest.manifest_digest,
        holdout,
    )?;
    residue::check(panels, &train, &holdout, &initial)?;
    Ok(FiaCompileOutput {
        train,
        holdout,
        manifest,
        report,
        selections,
        max_invyr,
        label,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domains_and_length_prefixes_separate_the_synthetic_identifiers() {
        // b3sum --derive-key on bytes 00 through 1f, inclusive.
        let invented = std::array::from_fn(|i| i as u8);
        let keys = Keys::new(&invented);
        let slot = Digest32::derive("FFOREST-INGEST-KEY-1/fia-slot", &invented);
        assert_eq!(
            keys.pair.to_hex(),
            "6bf24faeebaf54ff08190d6accd8e39933b2955238c5a01095d5d2eb3954e818"
        );
        assert_eq!(
            keys.lineage.to_hex(),
            "e718fa822365047f1577743e433f743361b26bdcac841be575f4fc2bf7a8a53f"
        );
        assert_eq!(
            slot.to_hex(),
            "8f5102d6c8e0732d9b924d704014ee010d7fd48ad3695939ea05f4137d937745"
        );
        let id = keys.pair(48, "ab", "c").unwrap();
        assert_ne!(id, keys.pair(48, "a", "bc").unwrap());
        assert_ne!(id, keys.pair(48, "c", "ab").unwrap());
        assert_ne!(id, keys.pair(22, "ab", "c").unwrap());
        assert_ne!(id, keys.lineage("abc"));
        assert_ne!(id, Digest32::derive("FFOREST-FIAPAIR-1/id", b"abc"));
    }
}
