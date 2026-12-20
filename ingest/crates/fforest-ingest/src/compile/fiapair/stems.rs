//! Link already classified tree visits inside the ingest closure. Status codes,
//! measurement protocols and subplot assignments come from the source reader.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

use fforest_core::canonical;
use fforest_core::data_contract::{
    CauseProtocol, CensoringRecord, DbhProtocol, FIA_UNIT_FEET, FIA_UNIT_INCHES,
    FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE, FiaPairCond, FiaPairTree, FiaTreeStatus,
    SpeciesCode, StemMeasurementProtocol,
};
use fforest_core::refusal::Refusal;
use fforest_core::units::{BasisSet, Interval, Known, QtyValue, Ratio, UnknownWhy};

use super::{FiaCompileReport, Pair, Visit, invalid, valid_cn};

pub use fforest_core::data_contract::fia_baseline::PlotBasis;

#[derive(Clone, PartialEq)]
pub struct Condition {
    /// This visit's own values. The emitted age and site class are read
    /// from the explicitly linked previous condition.
    pub row: FiaPairCond,
    pub previous_id: Option<u8>,
    /// Only sampled bases occur here. Missing bases have no denominator.
    pub sampled: BTreeMap<PlotBasis, Ratio>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StemStatus {
    Live,
    Ingrowth,
    Dead { detected: Option<Interval<Ratio>> },
    Removed { elapsed_y: Option<Ratio> },
    Missing,
}

impl StemStatus {
    fn live(self) -> bool {
        matches!(self, Self::Live | Self::Ingrowth)
    }
}

#[derive(Clone, PartialEq)]
pub struct Stem {
    pub tree_cn: String,
    pub previous_tree_cn: Option<String>,
    pub cond_id: u8,
    pub species: SpeciesCode,
    pub basis: PlotBasis,
    pub tpa: QtyValue,
    pub dbh: Known<QtyValue>,
    pub ht: Known<QtyValue>,
    pub cr_pct: Known<u8>,
    pub status: StemStatus,
    pub cause_code: Known<u16>,
    pub protocol: StemMeasurementProtocol,
}

fn bad() -> Refusal {
    invalid("ingest.fiapair.stem")
}

fn check_stem(stem: &Stem) -> Result<(), Refusal> {
    if !valid_cn(&stem.tree_cn)
        || stem
            .previous_tree_cn
            .as_deref()
            .is_some_and(|old| old == stem.tree_cn || !valid_cn(old))
        || stem.tpa.unit != FIA_UNIT_TREES_PER_ACRE
        || !stem.tpa.v.is_finite()
        || stem.tpa.v < 0.0
        || matches!(stem.cr_pct, Known::Is(cr) if cr > 100)
        || stem.protocol.validate().is_err()
        || matches!(&stem.protocol.dbh_protocol, DbhProtocol::ExceptionalHeight { height_m } if height_m.v < 0.0)
        || matches!(&stem.ht, Known::Is(ht) if ht.unit != FIA_UNIT_FEET || !ht.v.is_finite() || ht.v < 0.0)
    {
        return Err(bad());
    }
    match &stem.dbh {
        Known::Is(d)
            if d.unit != FIA_UNIT_INCHES
                || !d.v.is_finite()
                || d.v < 0.0
                || (stem.status.live() && d.v == 0.0) =>
        {
            Err(bad())
        }
        Known::Unknown(_) if stem.status.live() => Err(bad()),
        _ => Ok(()),
    }
}

struct Indexed<'a> {
    conds: BTreeMap<u8, &'a Condition>,
    trees: BTreeMap<&'a str, &'a Stem>,
    ba: BTreeMap<u8, f64>,
}

impl<'a> Indexed<'a> {
    fn new(visit: &'a Visit) -> Result<Self, Refusal> {
        let mut conds = BTreeMap::new();
        let mut shares = BTreeMap::new();
        for c in &visit.conditions {
            let row = &c.row;
            if row.validate().is_err()
                || row.cond_id == 0
                || row.condprop <= Ratio::ZERO
                || row.condprop > Ratio::ONE
                || conds.insert(row.cond_id, c).is_some()
            {
                return Err(invalid("ingest.fiapair.condition"));
            }
            for (&basis, &share) in &c.sampled {
                let sum = shares.entry(basis).or_insert(Ratio::ZERO);
                *sum = sum.checked_add(share).ok_or_else(bad)?;
                if share <= Ratio::ZERO || *sum > Ratio::ONE {
                    return Err(invalid("ingest.fiapair.sampled_share"));
                }
            }
        }
        let mut trees = BTreeMap::new();
        for stem in &visit.stems {
            check_stem(stem)?;
            if !conds.contains_key(&stem.cond_id)
                || trees.insert(stem.tree_cn.as_str(), stem).is_some()
            {
                return Err(bad());
            }
        }
        // Stable order within each plot basis. Never use the overall
        // condition share in place of a missing micro/sub/macroplot share.
        let mut subtotals = BTreeMap::new();
        for stem in trees.values().filter(|s| s.status.live()) {
            let Known::Is(d) = &stem.dbh else {
                return Err(bad());
            };
            *subtotals.entry((stem.cond_id, stem.basis)).or_insert(0.0) +=
                (PI / 576.0) * d.v * d.v * stem.tpa.v;
        }
        let mut ba = BTreeMap::new();
        for ((id, basis), subtotal) in subtotals {
            let share = conds[&id]
                .sampled
                .get(&basis)
                .ok_or_else(|| invalid("ingest.fiapair.unsampled_tree"))?;
            let total = ba.entry(id).or_insert(0.0);
            *total += subtotal / share.as_f64();
            if !total.is_finite() {
                return Err(bad());
            }
        }
        Ok(Self { conds, trees, ba })
    }
}

fn exposure(
    status: StemStatus,
    period: Ratio,
    report: &mut FiaCompileReport,
) -> Result<(FiaTreeStatus, Interval<Ratio>, CensoringRecord), Refusal> {
    let interval = |lo, hi| Interval::new(lo, hi).map_err(|_| bad());
    Ok(match status {
        StemStatus::Live => {
            report.survivors += 1;
            (
                FiaTreeStatus::Survivor,
                interval(period, period)?,
                CensoringRecord::Uncensored,
            )
        }
        StemStatus::Ingrowth => {
            report.ingrowth += 1;
            (
                FiaTreeStatus::Ingrowth,
                interval(Ratio::ZERO, Ratio::ZERO)?,
                CensoringRecord::Uncensored,
            )
        }
        StemStatus::Removed { elapsed_y: Some(t) } if t > Ratio::ZERO && t <= period => {
            report.removed += 1;
            (
                FiaTreeStatus::Removed,
                interval(t, t)?,
                CensoringRecord::TimedRemoval { removal_y: t },
            )
        }
        StemStatus::Removed { elapsed_y: Some(_) } => return Err(bad()),
        StemStatus::Removed { elapsed_y: None } => {
            report.removed += 1;
            report.untimed_removals += 1;
            (
                FiaTreeStatus::Removed,
                interval(Ratio::ZERO, period)?,
                CensoringRecord::UntimedRemoval,
            )
        }
        StemStatus::Dead { detected } => {
            report.deaths += 1;
            let window = detected.unwrap_or(interval(Ratio::ZERO, period)?);
            let (lo_y, hi_y) = window.into_endpoints();
            if lo_y < Ratio::ZERO || lo_y >= hi_y || hi_y > period {
                return Err(bad());
            }
            (
                FiaTreeStatus::Dead,
                window,
                CensoringRecord::IntervalDetected { lo_y, hi_y },
            )
        }
        StemStatus::Missing => {
            report.unmatched += 1;
            (
                FiaTreeStatus::Unmatched,
                interval(Ratio::ZERO, period)?,
                CensoringRecord::MissingStatus,
            )
        }
    })
}

fn emit(
    before: Option<&Stem>,
    after: Option<&Stem>,
    cond_id: u8,
    ba: f64,
    pair: &Pair<'_>,
    report: &mut FiaCompileReport,
) -> Result<FiaPairTree, Refusal> {
    let start = before.or(after).ok_or_else(bad)?;
    let last = after.unwrap_or(start);
    let state = after.map_or(StemStatus::Missing, |t| t.status);
    let (status, at_risk_y, censoring) = exposure(state, pair.period, report)?;
    let prev_dbh = match before {
        None => None,
        Some(tree) => {
            let Known::Is(d) = &tree.dbh else {
                return Err(bad());
            };
            if status == FiaTreeStatus::Survivor
                && matches!(&last.dbh, Known::Is(new) if new.v <= d.v)
            {
                report.nonpositive_increments += 1;
            }
            Some(d.clone())
        }
    };
    let absent = Known::Unknown(UnknownWhy::Unrecorded);
    FiaPairTree {
        species: start.species,
        cond_id,
        prev_dbh,
        dbh: after.map_or_else(|| absent.clone(), |t| t.dbh.clone()),
        prev_ht: before.map_or_else(|| absent.clone(), |t| t.ht.clone()),
        ht: after.map_or_else(|| absent.clone(), |t| t.ht.clone()),
        prev_cr_pct: before.map_or(Known::Unknown(UnknownWhy::Unrecorded), |t| t.cr_pct.clone()),
        tpa: start.tpa.clone(),
        condition_ba: QtyValue {
            v: ba,
            unit: FIA_UNIT_SQFT_PER_ACRE,
            bases: BasisSet::new(),
        },
        status,
        at_risk_y,
        censoring,
        cause: CauseProtocol {
            cause_code: after.map_or(Known::Unknown(UnknownWhy::Unrecorded), |t| {
                t.cause_code.clone()
            }),
            status_edition: pair.edition.to_owned(),
        },
        meas_protocol: last.protocol.clone(),
    }
    .check()
}

/// Initially live stems use baseline density and basal area. Entrants use
/// their first observed values and are outside the initial mortality risk set.
pub(super) fn link(
    pair: &Pair<'_>,
    report: &mut FiaCompileReport,
    mut bases: Option<&mut Vec<Option<PlotBasis>>>,
) -> Result<(Vec<FiaPairCond>, Vec<FiaPairTree>), Refusal> {
    let old = Indexed::new(pair.previous)?;
    let new = Indexed::new(pair.now)?;
    report.omitted_bases += old
        .conds
        .values()
        .map(|c| 3 - c.sampled.len())
        .sum::<usize>();
    let mut remap = BTreeMap::new();
    let mut conds = Vec::new();
    for (&id, c) in &new.conds {
        let mut row = c.row.clone();
        if let Some(previous) = c.previous_id {
            let baseline = old.conds.get(&previous).ok_or_else(bad)?;
            // Without a current observation a split condition cannot assign
            // an unmatched stem to an arbitrary descendant.
            remap
                .entry(previous)
                .and_modify(|slot| *slot = None)
                .or_insert(Some(id));
            row.stdage_y = baseline.row.stdage_y.clone();
            row.siteclcd = baseline.row.siteclcd.clone();
        } else {
            row.stdage_y = Known::Unknown(UnknownWhy::Unrecorded);
            row.siteclcd = Known::Unknown(UnknownWhy::Unrecorded);
        }
        if row.site_trees.len() > 1 {
            let mut sites = row
                .site_trees
                .into_iter()
                .map(|t| {
                    canonical::to_bytes(&t)
                        .map(|bytes| (bytes, t))
                        .map_err(|_| bad())
                })
                .collect::<Result<Vec<_>, _>>()?;
            sites.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            row.site_trees = sites.into_iter().map(|(_, t)| t).collect();
        }
        conds.push(row);
    }
    let mut linked = BTreeSet::new();
    let mut out = Vec::new();
    for stem in new.trees.values() {
        let (before, ba) = match stem.previous_tree_cn.as_deref() {
            None if stem.status == StemStatus::Ingrowth => (None, new.ba.get(&stem.cond_id)),
            Some(cn) if stem.status != StemStatus::Ingrowth => {
                let prev = old.trees.get(cn).copied().ok_or_else(bad)?;
                if !linked.insert(cn)
                    || !prev.status.live()
                    || prev.species != stem.species
                    || new.conds[&stem.cond_id].previous_id != Some(prev.cond_id)
                {
                    return Err(bad());
                }
                (Some(prev), old.ba.get(&prev.cond_id))
            }
            _ => return Err(bad()),
        };
        if let Some(list) = &mut bases {
            list.push(before.map(|t| t.basis));
        }
        out.push(emit(
            before,
            Some(stem),
            stem.cond_id,
            *ba.ok_or_else(bad)?,
            pair,
            report,
        )?);
    }
    for (&cn, &prev) in &old.trees {
        if prev.status.live() && !linked.contains(cn) {
            let id = remap
                .get(&prev.cond_id)
                .copied()
                .flatten()
                .ok_or_else(bad)?;
            let ba = *old.ba.get(&prev.cond_id).ok_or_else(bad)?;
            if let Some(list) = &mut bases {
                list.push(Some(prev.basis));
            }
            out.push(emit(Some(prev), None, id, ba, pair, report)?);
        }
    }
    Ok((conds, out))
}
