//! Plan-order terms and training-only ecological coding.
use super::{ConditionTerms, SiteTerms, bad};
use fforest_core::data_contract::EcoUnitCode;
use fforest_core::kernelctl::KernelStop;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    BasalArea,
    SiteIndex,
    Slope,
    SlopeCosAspect,
    SlopeSinAspect,
    EcoUnit,
    Water,
    ReciprocalDiameter,
}

pub const CONDITION_TERMS: [Term; 7] = [
    Term::BasalArea,
    Term::SiteIndex,
    Term::Slope,
    Term::SlopeCosAspect,
    Term::SlopeSinAspect,
    Term::EcoUnit,
    Term::Water,
];
pub const HEIGHT_TERMS: [Term; 6] = [
    Term::Slope,
    Term::SlopeCosAspect,
    Term::SlopeSinAspect,
    Term::EcoUnit,
    Term::Water,
    Term::ReciprocalDiameter,
];

#[derive(Clone, Copy)]
pub(super) enum Predictors<'a> {
    Height(&'a SiteTerms, f64),
    Condition(&'a ConditionTerms),
}

impl<'a> Predictors<'a> {
    pub(super) fn site(self) -> &'a SiteTerms {
        match self {
            Self::Height(site, _) => site,
            Self::Condition(terms) => &terms.site,
        }
    }

    fn scalar(self, term: Term) -> Option<f64> {
        let s = self.site();
        Some(match term {
            Term::Slope => s.slope,
            Term::SlopeCosAspect => s.slope_cos_aspect,
            Term::SlopeSinAspect => s.slope_sin_aspect,
            Term::Water => s.water_mm_y,
            Term::ReciprocalDiameter => match self {
                Self::Height(_, d) if d.is_finite() && d > 0. => 1. / (d + 1.),
                _ => return None,
            },
            Term::BasalArea | Term::SiteIndex => match self {
                Self::Condition(c) => {
                    if term == Term::BasalArea {
                        c.ba_ft2_ac
                    } else {
                        c.si_ft
                    }
                }
                _ => return None,
            },
            Term::EcoUnit => return None,
        })
    }
}

/// The most frequent known level is the reference (lexical first on a tie).
/// Known levels with fewer than 30 training stems use this reference.
/// Unknown has its own level even below 30. With no known levels the
/// intercept represents Unknown. Unseen validation levels use the intercept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EcoCoding {
    pub reference: Option<EcoUnitCode>,
    pub indicators: Vec<Option<EcoUnitCode>>,
}

impl EcoCoding {
    pub(super) fn learn<'a>(
        roster: impl IntoIterator<Item = (&'a Option<EcoUnitCode>, usize)>,
    ) -> Self {
        let mut known = BTreeMap::new();
        let mut unknown = false;
        for (level, stems) in roster {
            if let Some(code) = level {
                *known.entry(code).or_insert(0_usize) += stems;
            } else {
                unknown = true;
            }
        }
        let reference = known
            .iter()
            .min_by_key(|(_, n)| std::cmp::Reverse(**n))
            .map(|(code, _)| (*code).clone());
        let mut indicators: Vec<_> = known
            .into_iter()
            .filter(|(code, n)| *n >= 30 && Some(*code) != reference.as_ref())
            .map(|(code, _)| Some(code.clone()))
            .collect();
        if unknown && reference.is_some() {
            indicators.push(None);
        }
        Self {
            reference,
            indicators,
        }
    }
}

/// Columns begin with an intercept and follow the reported term order.
/// EcoUnit expands as a group, one column per indicator in the coding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Columns {
    pub terms: Vec<Term>,
    pub eco: EcoCoding,
}

impl Columns {
    pub(super) fn new<'a>(
        terms: &[Term],
        roster: impl IntoIterator<Item = (&'a Option<EcoUnitCode>, usize)>,
    ) -> Self {
        Self {
            terms: terms.to_vec(),
            eco: if terms.contains(&Term::EcoUnit) {
                EcoCoding::learn(roster)
            } else {
                EcoCoding::default()
            },
        }
    }

    pub(super) fn values(&self, input: Predictors<'_>) -> Result<Vec<f64>, KernelStop> {
        let s = input.site();
        if ![
            s.slope,
            s.slope_cos_aspect,
            s.slope_sin_aspect,
            s.water_mm_y,
        ]
        .iter()
        .all(|x| x.is_finite())
            || s.slope < 0.0
        {
            return Err(bad("growth.mfia.site").into());
        }
        let mut v = Vec::with_capacity(1 + self.terms.len() + self.eco.indicators.len());
        v.push(1.);
        for &t in &self.terms {
            if t == Term::EcoUnit {
                v.extend(
                    self.eco
                        .indicators
                        .iter()
                        .map(|level| f64::from(level == &s.eco)),
                );
            } else {
                v.push(
                    input
                        .scalar(t)
                        .filter(|x| x.is_finite())
                        .ok_or_else(|| bad("growth.mfia.column"))?,
                );
            }
        }
        Ok(v)
    }
}
