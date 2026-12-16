//! Pair the two decisions before reducing inventory uncertainty.
use super::*;
use crate::regime::compile::{
    PosteriorRegimeProjection, REGIME_COLUMN_BODY_DOMAIN, WeightedRegimeColumn, slab_product_vec,
};
use fforest_core::money::wide::WideInt;
use posterior::{conditional, distribution, mass, rounded};
use volume_check::Observation;

/// One scenario for the entire roster. Each path gets its own closing stock mark.
#[derive(Clone)]
pub struct StockTerms {
    pub cents_per_ccf: Vec<(ProductClass, u64)>,
    pub thin_cents_per_acre: u64,
    pub plant_cents_per_tree: u64,
    pub obligation_cents_per_acre: u64,
    pub carry: AnnualCarry,
    pub rate_bps: u32,
    pub closing_cents_per_ccf: Vec<(ProductClass, u64)>,
    pub non_timber_cents_per_acre: i64,
}

impl StockTerms {
    pub fn for_pair(
        &self,
        closing: [(Digest32, ProductVec); 2],
    ) -> Result<(StandTerms, StockMarks), DcfError> {
        let stock = StockMarks::new(
            closing,
            &self.closing_cents_per_ccf,
            self.non_timber_cents_per_acre,
        )?;
        let terms = StandTerms {
            cents_per_ccf: self.cents_per_ccf.clone(),
            thin_cents_per_acre: self.thin_cents_per_acre,
            plant_cents_per_tree: self.plant_cents_per_tree,
            obligation_cents_per_acre: self.obligation_cents_per_acre,
            carry: self.carry,
            rate_bps: self.rate_bps,
            terminal_cents_per_acre: stock.amounts(),
        };
        Ok((terms, stock))
    }
}

fn path(
    projection: &PosteriorRegimeProjection,
    r: RealizationIdx,
    j: usize,
    particle: &WeightedRegimeColumn,
) -> Result<(StandPath, ProductVec), DcfError> {
    let col = &particle.column;
    let [key] = col.terminal_slab.keys() else {
        return Err(invalid(703, "expected one terminal tree list"));
    };
    if usize::from(particle.particle) != j
        || key.particle != particle.particle
        || key.realization != r.0
        || key.stand != col.stand
        || col.stand != projection.belief.stand
        || col.terminal_meta.stand != col.stand
        || col.belief != projection.belief
        || col.r != r
        || col.regime != projection.regime
    {
        return Err(invalid(703, "posterior column does not match its path"));
    }
    // These fields are public. Rebind both the cash schedule and the
    // separately supplied terminal snapshot before trusting the column ID.
    let body = col
        .to_p8_bytes()
        .map_err(|_| invalid(218, "invalid regime column"))?;
    if col.column_ref.0 != Digest32::derive(REGIME_COLUMN_BODY_DOMAIN, &body)
        || col.terminal_meta.try_digest().ok() != Some(col.terminal_state.stand_meta)
        || col.terminal_slab.slice_digest(0).ok() != Some(col.terminal_state.slice)
    {
        return Err(invalid(
            703,
            "posterior cash or closing inventory differs from the compiled column",
        ));
    }
    let path = StandPath {
        column: col.column_ref.0,
        regime: col.regime,
        world: projection.world.clone(),
        belief: col.belief.clone(),
        realization: r,
        horizon_years: projection.horizon_years,
        terminal_at: col.terminal_meta.at,
        events: col.cash.clone(),
        removals: col.step_witnesses.iter().map(|w| w.removals).collect(),
    };
    if dates(&path)?[0] != projection.as_of {
        return Err(invalid(218, "cash calendar differs from the opening cut"));
    }
    let closing = slab_product_vec(&col.terminal_slab, key)
        .map_err(|_| invalid(218, "invalid terminal tree list"))?;
    Ok((path, closing))
}

fn summary(
    atoms: &mut [(i128, WideInt)],
    total: &WideInt,
    work: &mut WorkBudget,
) -> Result<Value, DcfError> {
    let (mean, [low, median, high]) = distribution(atoms, total, work)?;
    Ok(obj([
        ("mean_cents", mean.to_value()),
        ("p05_cents", low.to_value()),
        ("p50_cents", median.to_value()),
        ("p95_cents", high.to_value()),
    ]))
}

pub(super) fn probabilities(
    wins: &[WideInt; 3],
    total: &WideInt,
    work: &mut WorkBudget,
) -> Result<[(&'static str, Value); 3], DcfError> {
    let mut ppm = |n: &WideInt| -> Result<Value, DcfError> {
        let scaled = n.mul(&WideInt::from_u128(1_000_000), work)?;
        Ok(Value::Int(rounded(&scaled, total, work)?))
    };
    Ok([
        ("a_higher_ppm", ppm(&wins[0])?),
        ("equal_ppm", ppm(&wins[1])?),
        ("b_higher_ppm", ppm(&wins[2])?),
    ])
}

/// Compare two freshly compiled cubic prescriptions on the same opening.
/// Compute A minus B in settled cents for each matched pair. The closing
/// mark uses post-treatment trees, never the pooled production bands.
pub fn compare_posterior(
    a: &PosteriorRegimeProjection,
    b: &PosteriorRegimeProjection,
    prices: &StockTerms,
) -> Result<Value, DcfError> {
    compare(a, b, prices, Analysis::Fixed)
}

pub(super) enum Analysis<'a> {
    Fixed,
    Observe(&'a mut dyn Observation),
    Prices(&'a mut sensitivity::Roster),
    Reserve(&'a mut reserve::Risk, Option<&'a mut volume_check::Survey>),
}

pub(super) fn compare(
    a: &PosteriorRegimeProjection,
    b: &PosteriorRegimeProjection,
    prices: &StockTerms,
    mut analysis: Analysis<'_>,
) -> Result<Value, DcfError> {
    if !matches!(a.world, WorldKind::Sim { .. }) || a.world != b.world {
        return Err(invalid(114, "expected one shared Sim world"));
    }
    if a.belief != b.belief
        || a.landbase != b.landbase
        || a.projection != b.projection
        || a.as_of != b.as_of
        || a.horizon_years != b.horizon_years
        || a.regime == b.regime
        || a.draws.len() != 64
        || b.draws.len() != 64
        || a.draws
            .windows(2)
            .any(|d| d[0].realization >= d[1].realization)
    {
        return Err(invalid(
            703,
            "expected two regimes and one complete posterior",
        ));
    }
    check_quotes(&prices.cents_per_ccf)?;
    check_quotes(&prices.closing_cents_per_ccf)?;
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT)?;
    let one = mass(1.0, &mut work)?;
    let tolerance = mass(8.0 * f64::EPSILON, &mut work)?;
    let total = one.mul(&WideInt::from_u128(64), &mut work)?;
    let mut paths = Vec::new();
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut delta = Vec::new();
    let mut wins = [
        WideInt::from_u128(0),
        WideInt::from_u128(0),
        WideInt::from_u128(0),
    ];
    for (ad, bd) in a.draws.iter().zip(&b.draws) {
        let r = ad.realization;
        if r != bd.realization || ad.particles.len() != 8 || bd.particles.len() != 8 {
            return Err(invalid(703, "expected eight matched lists per realization"));
        }
        let weights = conditional(
            std::array::from_fn(|j| ad.particles[j].weight),
            &one,
            &tolerance,
            &mut work,
        )?;
        for (j, weight) in weights.into_iter().enumerate() {
            let (ap, bp) = (&ad.particles[j], &bd.particles[j]);
            if ap.weight != bp.weight {
                return Err(invalid(
                    703,
                    "posterior weights differ across prescriptions",
                ));
            }
            let (Some(ax), Some(bx)) = (
                ap.column.step_witnesses.first(),
                bp.column.step_witnesses.first(),
            ) else {
                return Err(invalid(703, "missing opening volume witness"));
            };
            if ax.opening != bx.opening || ax.opening.0.iter().any(|v| !v.is_finite() || *v < 0.) {
                return Err(invalid(703, "expected identical valid opening volumes"));
            }
            let (x, xc) = path(a, r, j, ap)?;
            let (y, yc) = path(b, r, j, bp)?;
            if weight.is_zero() {
                continue;
            }
            let (terms, marks) = prices.for_pair([(x.column, xc), (y.column, yc)])?;
            let ([av, bv], funding) = match &mut analysis {
                Analysis::Reserve(risk, _) => {
                    let pair = risk.pair(&x, &y, &terms, &marks, &weight, &mut work)?;
                    (pair.values, Some((pair.required, pair.report)))
                }
                _ => (marks.value_pair(&x, &y, &terms)?, None),
            };
            let ac = av.valuation.total().amount.mantissa;
            let bc = bv.valuation.total().amount.mantissa;
            let diff = ac
                .checked_sub(bc)
                .ok_or_else(|| invalid(242, "PV difference overflow"))?;
            let index = match diff.cmp(&0) {
                std::cmp::Ordering::Greater => 0,
                std::cmp::Ordering::Equal => 1,
                std::cmp::Ordering::Less => 2,
            };
            wins[index] = wins[index].add(&weight, &mut work)?;
            let extra = match &mut analysis {
                Analysis::Reserve(_, Some(survey)) => {
                    let (required, _) = funding
                        .as_ref()
                        .ok_or_else(|| invalid(218, "missing reserve replay"))?;
                    Some((
                        "checked_opening_ft3_ac",
                        survey.record(ax.opening, diff, *required, &weight, &mut work)?,
                    ))
                }
                Analysis::Observe(test) => Some((
                    "checked_opening_ft3_ac",
                    test.observe(ax.opening, diff, &weight, &mut work)?,
                )),
                Analysis::Prices(roster) => {
                    roster.record([x, y], [xc, yc], terms, marks, &weight, &mut work)?;
                    None
                }
                _ => None,
            };
            left.push((ac, weight.clone()));
            right.push((bc, weight.clone()));
            delta.push((diff, weight));
            let arm = |c: &WeightedRegimeColumn, v: StandValue| {
                obj([
                    ("column", c.column.column_ref.to_value()),
                    ("validity", c.column.validity.to_value()),
                    (
                        "operating_pv_cents",
                        v.valuation.operating().amount.mantissa.to_value(),
                    ),
                    (
                        "terminal_pv_cents",
                        v.valuation.continuation().amount.mantissa.to_value(),
                    ),
                    ("pv_cents", v.valuation.total().amount.mantissa.to_value()),
                ])
            };
            paths.push(obj([
                ("r", r.to_value()),
                ("particle", ap.particle.to_value()),
                ("conditional_weight", ap.weight.to_value()),
                ("a", arm(ap, av)),
                ("b", arm(bp, bv)),
                ("a_minus_b_cents", diff.to_value()),
            ]
            .into_iter()
            .chain(extra)
            .chain(funding.map(|(_, report)| ("cash_reserve", report)))));
        }
    }
    let [a_higher, equal, b_higher] = probabilities(&wins, &total, &mut work)?;
    let report = [
        ("unit", Value::str("USD cents/ac")),
        ("regime_a", a.regime.to_value()),
        ("regime_b", b.regime.to_value()),
        a_higher,
        equal,
        b_higher,
        ("a", summary(&mut left, &total, &mut work)?),
        ("b", summary(&mut right, &total, &mut work)?),
        ("a_minus_b", summary(&mut delta, &total, &mut work)?),
        ("positive_mass_pairs", Value::Array(paths)),
    ];
    let mut extra = Vec::new();
    match analysis {
        Analysis::Observe(t) => extra.push(t.result(&total, &mut work)?),
        Analysis::Reserve(risk, survey) => {
            extra.push(("cash_reserve", risk.result(&total, &mut work)?));
            if let Some(survey) = survey {
                extra.push((
                    "funded_volume_plan",
                    survey.report(&total, Some(risk.reserve), &mut work)?,
                ));
                if let Some(next) = survey.followup(risk.reserve, &mut work)? {
                    extra.push(("survey_followup", next));
                }
            }
        }
        _ => {}
    }
    Ok(obj(report.into_iter().chain(extra)))
}
