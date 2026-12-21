//! Conditional, in-memory evaluation of a fitted M-FIA panel (BD-169).
//! These are equation outputs before the stand validity and volume checks.
//! A caller supplies live condition TPA, the site and the normal variates.
//! An expectation for arrivals on a subplot is not a realized cohort.
use super::roster::{Initial, LOBLOLLY, competition};
use super::{
    ConditionShare, ConditionTerms, DbhIn, DiameterShock, Entrants, ExposureYears, MfiaFit,
    SiteIndexFt, SiteTerms, TreeTerms, bad,
};
use crate::families::{DdsChain, DdsIn2, FluxAxis, MortalityProb, StepOverride};
use crate::projection::inside_bark_increment;
use crate::state::{MAX_REC_ID, TreeRecord};
use fforest_core::kernelctl::{KernelStop, WorkMeter};
use fforest_core::lift::det;
use fforest_core::units::Ratio;
use std::collections::BTreeMap;

fn invalid() -> KernelStop {
    bad("growth.mfia.opening").into()
}

#[derive(Clone, Debug, PartialEq)]
struct Subject {
    ln_crown_fraction: f64,
    relht: f64,
    pbal_ft2_ac: f64,
    dbh_in: f64,
}

/// Competition from the complete opening condition, before applying any
/// member. Only live loblolly records receive forecasts. Other species
/// contribute to dominant height, BA and PBAL and require their own member.
#[derive(Clone, Debug, PartialEq)]
pub struct MfiaOpening {
    terms: ConditionTerms,
    dominant_ft: Option<f64>,
    subjects: BTreeMap<u32, Subject>,
}

impl MfiaOpening {
    /// TPA is per acre of this condition. Do not apply a subplot expansion
    /// factor twice. Zero live TPA carries no competition or draw.
    pub fn new(
        records: &[TreeRecord],
        site: SiteTerms,
        si_ft: SiteIndexFt,
    ) -> Result<Self, KernelStop> {
        let si_ft = si_ft.0;
        let components = site.slope_cos_aspect * site.slope_cos_aspect
            + site.slope_sin_aspect * site.slope_sin_aspect;
        let magnitude = site.slope * site.slope;
        if !(si_ft.is_finite()
            && si_ft > 0.
            && site.water_mm_y.is_finite()
            && site.slope >= 0.
            && magnitude.is_finite()
            && components.is_finite()
            && (components - magnitude).abs() <= 1e-12 * magnitude)
        {
            return Err(invalid());
        }
        let mut sorted: Vec<_> = records.iter().collect();
        sorted.sort_unstable_by_key(|s| s.rec_id);
        if sorted.windows(2).any(|w| w[0].rec_id == w[1].rec_id) {
            return Err(invalid());
        }
        let mut trees = Vec::with_capacity(records.len());
        for &s in sorted {
            if s.rec_id > MAX_REC_ID
                || s.species == 0
                || s.cr_pct > 100
                || [s.tpa, s.dbh_in, s.ht_ft]
                    .iter()
                    .any(|x| !x.is_finite() || *x < 0.)
            {
                return Err(invalid());
            }
            if s.tpa == 0. {
                continue;
            }
            trees.push(Initial {
                stem: s,
                diameter: f64::from(s.dbh_in),
                density: f64::from(s.tpa),
                height: (s.ht_ft > 0.).then_some(f64::from(s.ht_ft)),
                pbal: 0.,
            });
        }
        let (ba_ft2_ac, dominant_ft) = competition(&mut trees)?;
        let terms = ConditionTerms {
            site,
            si_ft,
            ba_ft2_ac,
        };
        let mut subjects = BTreeMap::new();
        for s in trees {
            if s.stem.species != LOBLOLLY.0 {
                continue;
            }
            if s.stem.cr_pct == 0 {
                return Err(invalid());
            }
            let relht = s.height.ok_or_else(invalid)? / dominant_ft.ok_or_else(invalid)?;
            if !relht.is_finite() || relht <= 0. {
                return Err(invalid());
            }
            subjects.insert(
                s.stem.rec_id,
                Subject {
                    dbh_in: s.diameter,
                    relht,
                    pbal_ft2_ac: s.pbal,
                    ln_crown_fraction: det::ln(f64::from(s.stem.cr_pct) / 100.),
                },
            );
        }
        Ok(Self {
            terms,
            dominant_ft,
            subjects,
        })
    }

    pub fn condition(&self) -> &ConditionTerms {
        &self.terms
    }
    pub fn dominant_height_ft(&self) -> Option<f64> {
        self.dominant_ft
    }

    /// Record order is independent of input order and of diameter ties.
    pub fn trees(&self) -> impl ExactSizeIterator<Item = (u32, TreeTerms<'_>)> {
        self.subjects.iter().map(|(&id, s)| {
            (
                id,
                TreeTerms {
                    condition: &self.terms,
                    dbh_in: s.dbh_in,
                    relht: s.relht,
                    ln_crown_fraction: s.ln_crown_fraction,
                    pbal_ft2_ac: s.pbal_ft2_ac,
                },
            )
        })
    }
}

/// Diameter and height changes conditional on survival. The mortality
/// probability already includes the elapsed time and any hazard scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MfiaStemChange {
    pub rec_id: u32,
    pub dds5: DdsIn2,
    pub dbh_increment_in: f64,
    pub height_increment_ft: f64,
    pub mortality: MortalityProb,
}

/// The opening of a caller-declared five-year cycle. A partial step banks
/// only the integrated subplot intensity. It neither creates stems early
/// nor projects five years using the final year's stand density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MfiaCycle<'f> {
    fit: &'f MfiaFit,
    condprop: Ratio,
    elapsed_y: u8,
    pending_count: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MfiaForecast<'f> {
    pub stems: Vec<MfiaStemChange>,
    /// Released only on a five-year boundary with ingrowth enabled.
    pub entrants: Option<Entrants>,
    /// Retain only if the caller accepts the entire step.
    pub next: MfiaCycle<'f>,
}

impl<'f> MfiaCycle<'f> {
    pub fn new(fit: &'f MfiaFit, condprop: Ratio) -> Result<Self, KernelStop> {
        if condprop <= Ratio::ZERO || condprop > Ratio::ONE {
            return Err(bad("growth.mfia.condprop").into());
        }
        Ok(Self {
            fit,
            condprop,
            elapsed_y: 0,
            pending_count: 0.,
        })
    }

    pub fn elapsed_y(&self) -> u8 {
        self.elapsed_y
    }
    pub fn pending_count(&self) -> f64 {
        self.pending_count
    }

    /// Supply a fresh opening after each treatment and sub-step and one
    /// standard normal draw per live loblolly record. Zero gives the
    /// conditional median DDS. There is no automatic draw or imputation.
    pub fn project(
        &self,
        opening: &MfiaOpening,
        draws: &BTreeMap<u32, DiameterShock>,
        years: u8,
        chain: DdsChain,
        ov: &StepOverride,
        meter: &mut WorkMeter<'_>,
    ) -> Result<MfiaForecast<'f>, KernelStop> {
        meter.checkpoint()?;
        if !(1..=5 - self.elapsed_y).contains(&years)
            || draws.len() != opening.subjects.len()
            || draws.values().any(|v| !v.0.is_finite())
            || !draws.keys().eq(opening.subjects.keys())
            || !(chain.f.is_finite() && chain.f > 0. && chain.m.is_finite() && chain.m >= 0.)
            || ov.accretion_shift < Ratio::ZERO
            || ov.mortality_scale < Ratio::ZERO
        {
            return Err(bad("growth.mfia.interval").into());
        }
        meter.step_stand_years(u64::from(years))?;
        let mut stems = Vec::with_capacity(draws.len());
        for ((rec_id, tree), &z) in opening.trees().zip(draws.values()) {
            meter.checkpoint()?;
            let change = self.fit.stem_change(rec_id, tree, z, years, chain, ov)?;
            stems.push(change);
        }
        let mut next = *self;
        next.elapsed_y += years;
        let mut entrants = None;
        if ov.neutralize != Some(FluxAxis::Ingrowth) {
            let mut rate = self.fit.ingrowth().predict(
                opening.condition(),
                ExposureYears(f64::from(years)),
                ConditionShare(self.condprop.as_f64()),
            )?;
            next.pending_count += rate.expected_subplot_count;
            if !next.pending_count.is_finite() {
                return Err(bad("growth.mfia.ingrowth_sum").into());
            }
            if next.elapsed_y == 5 {
                rate.expected_subplot_count = next.pending_count;
                entrants = Some(rate);
            }
        }
        if next.elapsed_y == 5 {
            next.elapsed_y = 0;
            next.pending_count = 0.;
        }
        meter.checkpoint()?;
        Ok(MfiaForecast {
            stems,
            entrants,
            next,
        })
    }
}

impl MfiaFit {
    fn stem_change(
        &self,
        rec_id: u32,
        tree: TreeTerms<'_>,
        z: DiameterShock,
        years: u8,
        chain: DdsChain,
        ov: &StepOverride,
    ) -> Result<MfiaStemChange, KernelStop> {
        let tau = f64::from(years) / 5.;
        let bark = f64::from(self.diameter().protocol().bark_ratio);
        let dds5 = if ov.neutralize == Some(FluxAxis::DiameterGrowth) {
            DdsIn2(0.)
        } else {
            chain.apply(
                DdsIn2(self.diameter().dds5_in2(tree, z)?),
                ov.accretion_shift,
            )
        };
        let dg = inside_bark_increment(tree.dbh_in, bark, dds5.0);
        let dbh_increment_in = tau * dg / bark;
        let height_increment_ft = if ov.neutralize == Some(FluxAxis::HeightGrowth) || dg == 0. {
            0.
        } else {
            tau * self.height().increment_ft(
                &tree.condition.site,
                DbhIn(tree.dbh_in),
                DbhIn(tree.dbh_in + dg / bark),
            )?
        };
        let mortality = if ov.neutralize == Some(FluxAxis::BackgroundMortality)
            || ov.mortality_scale == Ratio::ZERO
        {
            MortalityProb(0.)
        } else {
            // Multiply exposure before exponentiating. This evaluates
            // 1 - (1 - p)^k even when p would first round to one or zero.
            MortalityProb(self.mortality().probability(
                tree,
                ExposureYears(f64::from(years) * ov.mortality_scale.as_f64()),
            )?)
        };
        if !(dds5.0.is_finite()
            && dds5.0 >= 0.
            && dbh_increment_in.is_finite()
            && height_increment_ft.is_finite()
            && (0. ..=1.).contains(&mortality.0))
        {
            return Err(bad("growth.mfia.forecast").into());
        }
        Ok(MfiaStemChange {
            rec_id,
            dds5,
            dbh_increment_in,
            height_increment_ft,
            mortality,
        })
    }
}
