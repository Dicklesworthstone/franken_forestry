//! One property balance for a fixed set of Sim projections. Every amount
//! shares the same denominator, derived from the registry's exact acre.
use super::*;
use fforest_core::money::fa_laws::FA_PIN_REVISION;

/// Whole-property nominal, pre-tax, unlevered USD@v0 cents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyFunding {
    pub opening_cents: u64,
    pub floor_cents: u64,
}

/// Signed units are fractions of a cent. Only the opening requirement is
/// rounded upward. The dated trace records exact values and their sources.
#[derive(Clone, Debug, PartialEq)]
pub struct PooledCash {
    pub required_cents: i128,
    pub required_if_netted_cents: i128,
    pub units_per_cent: i128,
    pub minimum_headroom_units: i128,
    pub first_gap_at: Option<ForestTime>,
    pub first_gap_units: i128,
    pub ending_units: i128,
    // In boundary order, including dates without activity.
    pub(super) before_receipts: Vec<i128>,
    pub report: Value,
}

#[derive(Clone, Copy)]
pub(super) struct Scale {
    per_cm2: i128,
    pub den: i128,
}

pub(super) fn overflow() -> DcfError {
    invalid(111, "property cash exceeds exact arithmetic range")
}

impl Scale {
    pub fn new(work: &mut WorkBudget) -> Result<Self, DcfError> {
        let (_, scale) = gis_scale(work)?;
        Ok(Self {
            per_cm2: scale.numerator().to_i128()?,
            den: scale.denominator().to_i128()?,
        })
    }

    pub fn line(self, area: ExactQty, amount: i128) -> Result<i128, DcfError> {
        amount
            .checked_mul(area.mantissa)
            .and_then(|n| n.checked_mul(self.per_cm2))
            .ok_or_else(overflow)
    }

    pub fn units(self, cents: u64) -> Result<i128, DcfError> {
        i128::from(cents).checked_mul(self.den).ok_or_else(overflow)
    }

    fn cents(
        self,
        units: i128,
        rule: RoundingRule,
        work: &mut WorkBudget,
    ) -> Result<i128, DcfError> {
        Ok(WideFrac::integer(units)
            .div(&WideFrac::integer(self.den), work)?
            .round(rule, work)?)
    }
}

/// Replay a complete assignment irrespective of input order. Validate both
/// arms under the mapped DCF rules, but admit only operating settlements.
/// The caller establishes that these offers cover the property.
pub fn pooled_cash(
    pairs: &[MappedPair<'_>],
    assignments: &[(StandId, RegimeId, Digest32)],
    funding: PropertyFunding,
) -> Result<PooledCash, DcfError> {
    if pairs.len() != assignments.len() || pairs.is_empty() {
        return Err(invalid(110, "expected one choice per mapped stand"));
    }
    let mut ordered: Vec<_> = pairs.iter().map(|p| MappedPair { ..*p }).collect();
    ordered.sort_by_key(|p| &p.a.belief.stand);
    compare_mapped(&ordered)?;
    replay(&ordered, assignments, funding)
}

// The search has already validated its ordered offers in compare_mapped.
pub(super) fn replay(
    pairs: &[MappedPair<'_>],
    assignments: &[(StandId, RegimeId, Digest32)],
    funding: PropertyFunding,
) -> Result<PooledCash, DcfError> {
    let mut work = WorkBudget::default();
    let scale = Scale::new(&mut work)?;
    let mut choices: Vec<_> = assignments.iter().collect();
    choices.sort_by_key(|a| &a.0);
    if choices.len() != pairs.len() || choices.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(invalid(110, "duplicate or missing property choice"));
    }
    let boundaries = dates(
        pairs
            .first()
            .ok_or_else(|| invalid(110, "no mapped stands"))?
            .a,
    )?;
    let mut lines = Vec::new();
    for (p, (stand, regime, column)) in pairs.iter().zip(choices) {
        let selected = [p.a, p.b]
            .into_iter()
            .find(|s| s.belief.stand == *stand && s.regime == *regime && s.column == *column)
            .ok_or_else(|| {
                invalid(
                    703,
                    "choice does not match stand, prescription and projection",
                )
            })?;
        for row in settlements(selected, p.terms, &boundaries)? {
            let amount = scale.line(p.area, row.cents)?;
            lines.push((
                row.at,
                amount,
                obj([
                    ("stand", stand.to_value()),
                    ("regime", regime.to_value()),
                    ("column", column.to_value()),
                    ("item", row.item.to_value()),
                    ("cents_per_acre", row.cents.to_value()),
                    ("gis_area_cm2", Value::Int(p.area.mantissa)),
                    ("signed_units", amount.to_value()),
                ]),
            ));
        }
    }
    measure(
        boundaries,
        lines,
        funding,
        scale,
        pairs[0].a.belief.cut.to_value(),
    )
}

/// Whole-property operating amounts already in minor units. Replay a
/// forecast or an observed sample separately under the same timing rule.
pub fn dated_property_cash(
    opening_at: ForestTime,
    funding: PropertyFunding,
    payments: &[(ForestTime, i128)],
) -> Result<PooledCash, DcfError> {
    let mut dates = vec![opening_at];
    let mut lines = Vec::with_capacity(payments.len());
    for &(at, amount) in payments {
        if at < opening_at {
            return Err(invalid(110, "cash line predates opening"));
        }
        dates.push(at);
        lines.push((at, amount, obj([("signed_units", amount.to_value())])));
    }
    dates.sort_unstable();
    dates.dedup();
    measure(
        dates,
        lines,
        funding,
        Scale { per_cm2: 1, den: 1 },
        Value::Null,
    )
}

fn measure(
    boundaries: Vec<ForestTime>,
    mut lines: Vec<(ForestTime, i128, Value)>,
    funding: PropertyFunding,
    scale: Scale,
    cut: Value,
) -> Result<PooledCash, DcfError> {
    let mut work = WorkBudget::default();
    // Stable sort retains canonical stand order and compiler order per side.
    lines.sort_by_key(|&(at, amount, _)| (at, amount > 0));
    let opening = scale.units(funding.opening_cents)?;
    let floor = scale.units(funding.floor_cents)?;
    let mut balance = opening;
    let mut low = opening;
    let mut net_low = opening;
    let mut first = (opening < floor).then_some((boundaries[0], floor - opening));
    let mut trace = Vec::new();
    let mut binding = Vec::new();
    let mut before_receipts = Vec::with_capacity(boundaries.len());
    let mut lines = lines.into_iter().peekable();
    for at in boundaries {
        let mut before = balance;
        let mut sources = Vec::new();
        while let Some((_, amount, source)) = lines.next_if(|row| row.0 == at) {
            balance = balance.checked_add(amount).ok_or_else(overflow)?;
            before = before.min(balance);
            sources.push(source);
        }
        before_receipts.push(before);
        if before < floor && first.is_none() {
            first = Some((at, floor.checked_sub(before).ok_or_else(overflow)?));
        }
        if before == floor {
            binding.push(at.to_value());
        }
        low = low.min(before);
        net_low = net_low.min(balance);
        if sources.is_empty() {
            continue;
        }
        trace.push(obj([
            ("at", at.to_value()),
            ("sources", Value::Array(sources)),
            ("before_receipts_units", before.to_value()),
            ("closing_units", balance.to_value()),
            (
                "before_receipts_cents",
                scale
                    .cents(before, RoundingRule::HalfEven, &mut work)?
                    .to_value(),
            ),
            (
                "closing_cents",
                scale
                    .cents(balance, RoundingRule::HalfEven, &mut work)?
                    .to_value(),
            ),
        ]));
    }
    let mut need = |min| {
        let n = opening
            .checked_sub(min)
            .and_then(|n| n.checked_add(floor))
            .ok_or_else(overflow)?;
        scale.cents(n, RoundingRule::Ceiling, &mut work)
    };
    let required_cents = need(low)?;
    let required_if_netted_cents = need(net_low)?;
    let headroom = low.checked_sub(floor).ok_or_else(overflow)?;
    let worst = headroom.min(0).checked_neg().ok_or_else(overflow)?;
    let first_gap_at = first.map(|p| p.0);
    let first_gap_units = first.map_or(0, |p| p.1);
    let mut display = |n| {
        scale
            .cents(n, RoundingRule::HalfEven, &mut work)
            .map(|v| v.to_value())
    };
    let report = obj([
        (
            "scope",
            Value::str("Sim property, nominal pre-tax unlevered USD cents"),
        ),
        ("fa_unit", Value::str("USD@v0")),
        ("fa_revision", Value::str(FA_PIN_REVISION)),
        ("timing", Value::str("costs before receipts on each date")),
        ("source_cut", cut),
        (
            "opening_cents",
            i128::from(funding.opening_cents).to_value(),
        ),
        ("floor_cents", i128::from(funding.floor_cents).to_value()),
        ("units_per_cent", scale.den.to_value()),
        ("required_cents", required_cents.to_value()),
        (
            "required_if_netted_cents",
            required_if_netted_cents.to_value(),
        ),
        ("funded", (headroom >= 0).to_value()),
        ("minimum_headroom_units", headroom.to_value()),
        ("minimum_headroom_cents", display(headroom)?),
        ("first_gap_at", first_gap_at.to_value()),
        ("first_gap_units", first_gap_units.to_value()),
        ("first_gap_cents", display(first_gap_units)?),
        ("worst_gap_units", worst.to_value()),
        ("worst_gap_cents", display(worst)?),
        ("ending_units", balance.to_value()),
        ("ending_cents", display(balance)?),
        ("binding_dates", Value::Array(binding)),
        ("settlements", Value::Array(trace)),
    ]);
    Ok(PooledCash {
        required_cents,
        required_if_netted_cents,
        units_per_cent: scale.den,
        minimum_headroom_units: headroom,
        first_gap_at,
        first_gap_units,
        ending_units: balance,
        before_receipts,
        report,
    })
}
