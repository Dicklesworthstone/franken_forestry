//! Competition is computed on the entire initial condition, before
//! restricting species or deleting records with unavailable predictors.
use super::{
    ConditionId, ConditionTerms, HeightObservation, IngrowthObservation, MfiaDesign, SiteTerms,
    StemObservation, bad,
};
use fforest_core::canonical;
use fforest_core::data_contract::{
    DbhProtocol, EcoUnitCode, FiaPairCond, FiaPairRow, FiaPairTree, FiaTreeStatus, SpeciesCode,
};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_113, Refusal};
use fforest_core::units::{Known, QtyValue, Ratio};
use std::f64::consts::PI;

pub(super) const LOBLOLLY: SpeciesCode = SpeciesCode(131);

fn invalid() -> Refusal {
    bad("growth.mfia.predictors")
}

#[allow(clippy::result_large_err)]
fn site_terms(
    row: &FiaPairRow,
    cond: &FiaPairCond,
    eco: &Option<EcoUnitCode>,
) -> Result<Option<SiteTerms>, Refusal> {
    let (Known::Is(s), Known::Is(water)) = (&cond.slope_pct, &row.water_mm_y) else {
        return Ok(None);
    };
    if !water.v.is_finite() {
        return Err(invalid());
    }
    let slope = f64::from(*s) / 100.0;
    let (sin, cos) = if *s == 0 {
        (0.0, 0.0)
    } else {
        match cond.aspect_deg {
            Known::Is(a) if a <= 360 => det::sin_cos(f64::from(a % 360) * (PI / 180.0)),
            Known::Is(_) => return Err(invalid()),
            Known::Unknown(_) => return Ok(None),
        }
    };
    Ok(Some(SiteTerms {
        slope,
        slope_cos_aspect: slope * cos,
        slope_sin_aspect: slope * sin,
        eco: eco.clone(),
        water_mm_y: water.v,
    }))
}

/// The training and projection rosters have different identities. Keep
/// them attached while computing exactly the same competition predictors.
pub(super) struct Initial<T> {
    pub stem: T,
    pub diameter: f64,
    pub density: f64,
    pub height: Option<f64>,
    pub pbal: f64,
}

// The last diameter class is taken pro rata (including ties). Use all
// available trees when fewer than 40 per acre were initially present.
#[allow(clippy::result_large_err)]
pub(super) fn competition<T>(stems: &mut [Initial<T>]) -> Result<(f64, Option<f64>), Refusal> {
    if stems.iter().any(|s| {
        !s.diameter.is_finite() || s.diameter <= 0.0 || !s.density.is_finite() || s.density < 0.0
    }) {
        return Err(invalid());
    }
    // Stable ties retain the caller's canonical order.
    stems.sort_by(|a, b| b.diameter.total_cmp(&a.diameter));
    let mut ba = 0.0;
    let mut used = 0.0;
    let mut weighted = Some(0.0);
    let mut start = 0;
    while start < stems.len() {
        let d = stems[start].diameter;
        let end = start + stems[start..].partition_point(|s| s.diameter == d);
        let group = &mut stems[start..end];
        let tpa = group.iter().map(|s| s.density).sum::<f64>();
        let taken = tpa.min(40.0 - used);
        for s in group {
            s.pbal = ba;
            if taken > 0.0 && s.density > 0.0 {
                weighted = match (s.height, weighted) {
                    (Some(h), Some(w)) if h > 0.0 => Some(w + h * (s.density / tpa) * taken),
                    _ => None,
                };
            }
        }
        used += taken;
        ba += (PI / 576.0) * d * d * tpa;
        start = end;
    }
    if !ba.is_finite() || weighted.is_some_and(|h| !h.is_finite()) {
        return Err(invalid());
    }
    let dominant = weighted
        .filter(|&w| w > 0.0 && used > 0.0)
        .map(|w| w / used);
    Ok((ba, dominant))
}

fn height(
    design: &mut MfiaDesign,
    id: ConditionId,
    site: &Option<SiteTerms>,
    site_tree: bool,
    dbh: &QtyValue,
    ht: Option<&QtyValue>,
) {
    if let (Some(env), Some(h)) = (site, ht)
        && dbh.v.is_finite()
        && dbh.v > 0.0
        && h.v.is_finite()
        && h.v > 4.5
    {
        design.heights.push(HeightObservation {
            id,
            site: env.clone(),
            site_tree,
            dbh_in: dbh.v,
            height_ft: h.v,
        });
    } else {
        design.support.excluded_heights += 1;
    }
}

#[allow(clippy::result_large_err)]
fn append_stem(
    design: &mut MfiaDesign,
    id: ConditionId,
    condition: &Option<ConditionTerms>,
    remper_y: f64,
    dominant: Option<f64>,
    observation: Initial<&FiaPairTree>,
) -> Result<(), Refusal> {
    let Initial {
        stem,
        diameter,
        pbal,
        ..
    } = observation;
    if stem.species != LOBLOLLY {
        return Ok(());
    }
    design.support.initial_loblolly += 1;
    let (min, max) = design
        .initial_by_county
        .entry(id.county)
        .or_insert((diameter, diameter));
    *min = min.min(diameter);
    *max = max.max(diameter);
    if stem.status == FiaTreeStatus::Unmatched {
        design.support.missing_status += 1;
        return Ok(());
    }
    let final_dbh_in = if stem.status == FiaTreeStatus::Survivor {
        Some(live_dbh(stem)?.v)
    } else {
        None
    };
    let crown = match stem.prev_cr_pct {
        Known::Is(cr @ 1..=100) => Some(det::ln(f64::from(cr) / 100.0)),
        Known::Is(0) | Known::Unknown(_) => None,
        _ => return Err(invalid()),
    };
    let rel = match (&stem.prev_ht, dominant) {
        (Known::Is(h), Some(mean)) if h.v > 0.0 => Some(h.v / mean),
        _ => None,
    };
    let (Some(c), Some(ln_crown_fraction), Some(relht)) = (condition, crown, rel) else {
        design.support.excluded_mortality += 1;
        design.support.excluded_growth += usize::from(final_dbh_in.is_some());
        return Ok(());
    };
    if !relht.is_finite() || relht <= 0.0 {
        return Err(invalid());
    }
    if final_dbh_in.is_some_and(|end| end <= diameter) {
        design.support.nonpositive_increments += 1;
    }
    design.stems.push(StemObservation {
        id,
        condition: c.clone(),
        remper_y,
        initial_dbh_in: diameter,
        final_dbh_in,
        ln_crown_fraction,
        relht,
        pbal_ft2_ac: pbal,
        censoring: stem.censoring,
    });
    Ok(())
}

#[allow(clippy::result_large_err)]
fn live_dbh(stem: &FiaPairTree) -> Result<&QtyValue, Refusal> {
    match &stem.dbh {
        Known::Is(d) if d.v.is_finite() && d.v > 0.0 => Ok(d),
        _ => Err(invalid()),
    }
}

#[allow(clippy::result_large_err)]
pub(super) fn collect(
    design: &mut MfiaDesign,
    row: &FiaPairRow,
    cond: &FiaPairCond,
    eco: &Option<EcoUnitCode>,
    entries: Vec<(&FiaPairTree, Option<Ratio>)>,
) -> Result<(), Refusal> {
    let id = ConditionId {
        county: row.county,
        pair_id: row.id,
        previous_id: cond.cond_id,
    };
    let site = site_terms(row, cond, eco)?;
    let mut ordered = Vec::with_capacity(entries.len());
    for (stem, share) in entries {
        if !matches!(
            stem.meas_protocol.dbh_protocol,
            DbhProtocol::FiaBreastHeight4_5Ft
        ) {
            return Err(
                Refusal::at(REF_113, "growth.mfia.dbh_protocol").expect("measurement refusal")
            );
        }
        // A total tie-break on the recorded values avoids relying on the
        // source order when multiple trees share a diameter.
        let key = canonical::to_bytes(stem).map_err(|_| invalid())?;
        ordered.push((key, share, stem));
    }
    ordered.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut initial = Vec::new();
    let mut entrants = Vec::new();
    let height_start = design.heights.len();
    for (_, share, stem) in ordered {
        if let Some(rate) = share {
            let diameter = stem.prev_dbh.as_ref().ok_or_else(invalid)?.v;
            let density = stem.tpa.v / rate.as_f64();
            initial.push(Initial {
                stem,
                diameter,
                density,
                height: match &stem.prev_ht {
                    Known::Is(h) => Some(h.v),
                    Known::Unknown(_) => None,
                },
                pbal: 0.0,
            });
        } else if stem.species == LOBLOLLY {
            entrants.push(live_dbh(stem)?.v);
        }
        if stem.species == LOBLOLLY
            && matches!(
                stem.status,
                FiaTreeStatus::Survivor | FiaTreeStatus::Ingrowth
            )
        {
            let ht = match &stem.ht {
                Known::Is(h) if stem.meas_protocol.measured => Some(h),
                _ => None,
            };
            height(design, id, &site, false, live_dbh(stem)?, ht);
        }
    }
    for tree in cond.site_trees.iter().filter(|t| t.species == LOBLOLLY) {
        height(design, id, &site, true, &tree.dbh, Some(&tree.ht));
    }
    design.heights[height_start..].sort_unstable_by(|a, b| {
        a.site_tree
            .cmp(&b.site_tree)
            .then(a.dbh_in.total_cmp(&b.dbh_in))
            .then(a.height_ft.total_cmp(&b.height_ft))
    });

    design.support.initial_all_species += initial.len();
    let (ba_ft2_ac, dominant) = competition(&mut initial)?;
    if initial.iter().any(|s| {
        let observed = s.stem.condition_ba.v;
        !observed.is_finite()
            || observed < 0.0
            || (ba_ft2_ac - observed).abs() > 1e-10 * ba_ft2_ac.max(1.0)
    }) {
        return Err(invalid());
    }
    let terms = match (site, &cond.si_ft) {
        (Some(site), Known::Is(si)) if si.v.is_finite() && si.v > 0.0 => Some(ConditionTerms {
            site,
            si_ft: si.v,
            ba_ft2_ac,
        }),
        _ => None,
    };
    let period = row.remper_y.as_f64();
    if let Some(t) = &terms {
        design.ingrowth.push(IngrowthObservation {
            id,
            initial_loblolly: initial
                .iter()
                .filter(|s| s.stem.species == LOBLOLLY)
                .count(),
            terms: t.clone(),
            exposure_y: period * cond.condprop.as_f64(),
            count: entrants.len(),
        });
        design.entrant_dbh_in.extend(entrants);
    } else {
        design.support.excluded_ingrowth_conditions += 1;
    }
    for s in initial {
        append_stem(design, id, &terms, period, dominant, s)?;
    }
    Ok(())
}
