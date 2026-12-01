use super::*;
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical,
    ids::RoundingSiteId,
    money::{RoundingRule, wide::WideInt},
    units::{ExactQty, MeasUnit, Ratio, UnitRegistry},
};
use fforest_landbase::{RouteRead, RouteTables};

fn decimal(value: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, HaulError> {
    Ok(WideFrac::new(
        WideInt::from_i128(value.mantissa),
        WideInt::from_u128(10).pow(u128::from(value.scale), work)?,
        work,
    )?)
}

fn denominator(value: &HaulDenominator, registry: &UnitRegistry) -> Result<(), HaulError> {
    value.measurand.validate()?;
    let q = value.quantity.value();
    if registry.row(q.unit) != Some(value.quantity.unit_definition()) {
        return Err(HaulError::new(
            109,
            "haul.denominator.unit",
            "admitted unit definition changed or is absent",
        ));
    }
    registry.validate_exact(&q, value.quantity.bases())?;
    Ok(())
}

fn metre(registry: &UnitRegistry) -> Result<(), HaulError> {
    let Some(row) = registry.row(MeasUnit(5)) else {
        return Err(HaulError::new(
            107,
            "haul.distance.unit",
            "the metre catalogue row is required",
        ));
    };
    if row.dimension != QuantityKind::Length || row.si != Some(Ratio::ONE) || !row.bases.is_empty()
    {
        return Err(HaulError::new(
            109,
            "haul.distance.unit",
            "row 5 must retain its exact metre definition",
        ));
    }
    Ok(())
}

fn scope(value: &HaulScope, registry: &UnitRegistry) -> Result<(), HaulError> {
    canonical::to_bytes(&value.node)?;
    if !value.season.is_valid() || value.season.0 == 0 {
        return Err(HaulError::new(
            110,
            "haul.season",
            "a nonempty twelve-month season is required",
        ));
    }
    denominator(&value.per, registry)?;
    if !matches!(
        value.per.measurand.kind,
        QuantityKind::Mass | QuantityKind::Volume
    ) {
        return Err(HaulError::new(
            107,
            "haul.quantity",
            "wood rates require an explicit mass or physical-volume denominator",
        ));
    }
    value.distance_method.validate()?;
    if value.distance_method.kind != QuantityKind::Length || !value.distance_method.bases.is_empty()
    {
        return Err(HaulError::new(
            107,
            "haul.distance.method",
            "an explicit unbased length measurand is required",
        ));
    }
    if value.domain.axes().len() > 64 || value.applicability.len() > 64 {
        return Err(HaulError::new(
            242,
            "haul.domain",
            "applicability exceeds 64 axes",
        ));
    }
    for (axis, point) in &value.applicability {
        canonical::to_bytes(axis)?;
        match point {
            fforest_core::units::AxisValue::Quantity(quantity) => {
                canonical::to_bytes(quantity)?;
            }
            fforest_core::units::AxisValue::Code(code) => {
                canonical::to_bytes(code)?;
            }
        }
    }
    value
        .domain
        .check(&value.applicability)
        .map_err(|failure| {
            HaulError::new(
                210,
                "haul.domain",
                format!("{:?}: {:?}", failure.axis, failure.kind),
            )
        })?;
    metre(registry)
}

fn money(
    value: &Money,
    reference: &Money,
    bases: &MoneyBasisBook,
    currencies: &FaUnitScales,
) -> Result<(), HaulError> {
    // Comparing validates both contexts without an overflowing subtotal.
    value.cmp_value(reference, bases, currencies)?;
    if value.mantissa < 0 {
        return Err(HaulError::new(
            110,
            "haul.rate",
            "prices and charge magnitudes must be nonnegative; Backhaul supplies the credit sign",
        ));
    }
    Ok(())
}

fn rate(
    value: &QuantityRate,
    input: &NetbackInputs,
    registry: &UnitRegistry,
    bases: &MoneyBasisBook,
    currencies: &FaUnitScales,
    work: &mut WorkBudget,
) -> Result<WideFrac, HaulError> {
    denominator(&value.per, registry)?;
    let target = &input.scope.per;
    if value.per.measurand != target.measurand
        || value.per.quantity.unit_definition() != target.quantity.unit_definition()
        || value.per.quantity.bases() != target.quantity.bases()
    {
        return Err(HaulError::new(
            107,
            "haul.rate.denominator",
            "quantity rates require the same method, bases and immutable unit; convert explicitly first",
        ));
    }
    canonical::to_bytes(&value.evidence.class)?;
    money(&value.amount, &input.mill.amount, bases, currencies)?;
    let currency = WideFrac::new(
        WideInt::from_i128(value.amount.mantissa),
        WideInt::from_u128(10).pow(u128::from(currencies.scale(&value.amount.unit)?), work)?,
        work,
    )?;
    Ok(currency
        .div(&decimal(value.per.quantity.value(), work)?, work)?
        .mul(&decimal(target.quantity.value(), work)?, work)?)
}

/// Evaluate exact freight and economic reach from explicit caller inputs.
/// Monetary contexts and all legs are admitted before returning any result.
/// No source lookup, forecast, contract, default price or empirical coefficient
/// is introduced. Runtime callers can lower the shared arithmetic work limit.
pub fn evaluate_haul(
    input: &NetbackInputs,
    registry: &UnitRegistry,
    bases: &MoneyBasisBook,
    currencies: &FaUnitScales,
    work_limit: u64,
) -> Result<HaulEconomics, HaulError> {
    if input.legs.len() > MAX_HAUL_LEGS {
        return Err(HaulError::new(242, "haul.legs", "too many freight legs"));
    }
    scope(&input.scope, registry)?;
    let mut work = WorkBudget::new(work_limit)?;
    let mut class = EvidenceClass::Derived;
    let mut amounts = Vec::new();
    for item in [
        &input.mill,
        &input.stumpage,
        &input.logging,
        &input.handling,
        &input.margin,
    ] {
        amounts.push(rate(item, input, registry, bases, currencies, &mut work)?);
        class = evidence::meet(&class, &item.evidence.class);
    }

    // Canonical ordering affects records only; duplicate charges remain real.
    let mut ordered = input
        .legs
        .iter()
        .map(|leg| Ok((canonical::encode(&record::leg(leg))?, leg)))
        .collect::<Result<Vec<_>, HaulError>>()?;
    ordered.sort_by(|a, b| a.0.cmp(&b.0));
    let mut fixed = WideFrac::integer(0);
    let mut per_metre = WideFrac::integer(0);
    let mut legs = Vec::new();
    for (_, leg) in &ordered {
        let mut signed = rate(&leg.rate, input, registry, bases, currencies, &mut work)?;
        if let Some(distance) = &leg.distance {
            denominator(distance, registry)?;
            if distance.measurand != input.scope.distance_method {
                return Err(HaulError::new(
                    107,
                    "haul.freight.distance",
                    "length denominator method or basis differs",
                ));
            }
            let factor = distance
                .quantity
                .unit_definition()
                .si
                .filter(|factor| factor.num() > 0)
                .ok_or_else(|| {
                    HaulError::new(
                        107,
                        "haul.freight.distance",
                        "length needs a positive exact SI definition",
                    )
                })?;
            let metres = decimal(distance.quantity.value(), &mut work)?
                .mul(&WideFrac::from_ratio(factor), &mut work)?;
            signed = signed.div(&metres, &mut work)?;
        }
        if leg.kind == HaulLegKind::Backhaul {
            signed = signed.negated();
        }
        if leg.distance.is_some() {
            per_metre = per_metre.add(&signed, &mut work)?;
        } else {
            fixed = fixed.add(&signed, &mut work)?;
        }
        class = evidence::meet(&class, &leg.rate.evidence.class);
        legs.push(PricedHaulLeg {
            input: (*leg).clone(),
            per_metre: leg.distance.is_some(),
            signed_rate: signed,
        });
    }
    if per_metre.is_zero() || per_metre.is_negative() {
        return Err(HaulError::new(
            218,
            "haul.freight.distance",
            "net distance freight rate must be strictly positive",
        ));
    }
    let mut available = amounts[0].clone();
    for cost in &amounts[1..] {
        available = available.sub(cost, &mut work)?;
    }
    available = available.sub(&fixed, &mut work)?;
    let (radius, radius_mm, radius_rounding) = if available.is_zero() || available.is_negative() {
        (None, None, None)
    } else {
        let exact = MeasuredQty::from_fraction(
            available.div(&per_metre, &mut work)?,
            MeasUnit(5),
            input.scope.distance_method.clone(),
            registry,
        )?;
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 3,
            site: RoundingSiteId::new("woodflow.haul.radius-mm").expect("static rounding site"),
        };
        let (display, recorded) = exact.to_exact(3, Some(&rounding), registry, &mut work)?;
        (Some(exact), Some(display), recorded)
    };
    let scale = currencies.scale(&input.mill.amount.unit)?;
    let basis_definition = bases.get(input.mill.amount.basis)?.clone();
    let input_bytes = record::inputs(
        input,
        &ordered.iter().map(|(_, leg)| *leg).collect::<Vec<_>>(),
        &basis_definition,
        scale,
    )?;
    if input_bytes.len() > MAX_HAUL_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "haul.inputs",
            "canonical inputs exceed one MiB",
        ));
    }
    Ok(HaulEconomics {
        scope: input.scope.clone(),
        inputs: Digest32::derive("fforest-market/woodflow/haul-inputs-v1", &input_bytes),
        input_bytes,
        before_distance: ExactHaulAmount {
            per: input.scope.per.clone(),
            unit: input.mill.amount.unit.clone(),
            basis: input.mill.amount.basis,
            basis_definition,
            scale,
            value: available,
        },
        fixed_freight: fixed,
        per_metre,
        legs,
        radius,
        radius_mm,
        radius_rounding,
        evidence: class,
        work_used: work.used(),
    })
}

/// Join an economic scope to actual monthly compiler outputs. A request must
/// stay inside the priced season. Known route gaps and pairs outside explicit
/// rosters remain distinct. The graph has no knowledge of operating mill state,
/// legal access or truck restrictions, so this API grants no booking authority.
pub fn assess_routes(
    economics: &HaulEconomics,
    routes: &RouteTables,
    unit: UnitId,
    requested: SeasonMask,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<RouteAssessment, HaulError> {
    if !requested.is_valid() || requested.0 == 0 {
        return Err(HaulError::new(
            110,
            "haul.requested",
            "a nonempty twelve-month mask is required",
        ));
    }
    if requested.0 & !economics.scope.season.0 != 0 {
        return Err(HaulError::new(
            210,
            "haul.season",
            "requested months exceed the priced season",
        ));
    }
    scope(&economics.scope, registry)?;
    if let Some(radius) = &economics.radius {
        if registry.row(radius.unit()) != Some(radius.unit_definition()) {
            return Err(HaulError::new(
                109,
                "haul.radius.unit",
                "radius unit definition changed",
            ));
        }
    }
    let mut work = WorkBudget::new(work_limit)?;
    let mut feasible = SeasonMask(0);
    let mut months = Vec::new();
    for month in 1_u8..=12 {
        if !requested.contains_month(month) {
            continue;
        }
        let row = routes
            .route(unit, &economics.scope.node, month)
            .map_err(|e| HaulError::new(218, "haul.route", e.to_string()))?;
        match row {
            None => months.push(MonthlyHaul::OutsideRoster { month }),
            Some(RouteRead::Gap(gap)) => months.push(MonthlyHaul::Gap { month, gap }),
            Some(RouteRead::Claim(route)) => {
                if route.distance_basis != economics.scope.distance_basis {
                    return Err(HaulError::new(
                        107,
                        "haul.route.distance_basis",
                        "priced and routed distance bases differ",
                    ));
                }
                if route.distance.unit != MeasUnit(5)
                    || route.distance.scale != 3
                    || route.distance.mantissa < 0
                {
                    return Err(HaulError::new(
                        218,
                        "haul.route.distance",
                        "route must retain nonnegative exact millimetres",
                    ));
                }
                let provenance = routes
                    .provenance(route.provenance)
                    .ok_or_else(|| {
                        HaulError::new(218, "haul.route.provenance", "compiler provenance missing")
                    })?
                    .clone();
                let distance = MeasuredQty::from_exact(
                    route.distance,
                    economics.scope.distance_method.clone(),
                    registry,
                    &mut work,
                )?;
                // When the card declares a distance axis, the actual route
                // supplies it. A caller's illustrative point cannot smuggle
                // a longer path through a short-distance applicability bound.
                let mut applicability = economics.scope.applicability.clone();
                applicability.insert(
                    fforest_core::units::AxisKey::Measurand(
                        economics.scope.distance_method.clone(),
                    ),
                    fforest_core::units::AxisValue::Quantity(route.distance),
                );
                economics
                    .scope
                    .domain
                    .check(&applicability)
                    .map_err(|failure| {
                        HaulError::new(
                            210,
                            "haul.route.domain",
                            format!("{:?}: {:?}", failure.axis, failure.kind),
                        )
                    })?;
                let variable = economics.per_metre.mul(distance.fraction(), &mut work)?;
                let freight = economics.fixed_freight.add(&variable, &mut work)?;
                let remaining = economics.before_distance.value.sub(&variable, &mut work)?;
                let reach = match &economics.radius_mm {
                    None => EconomicReach::NoPositiveMargin,
                    Some(radius) if route.distance.mantissa <= radius.value().mantissa => {
                        EconomicReach::WithinRadius
                    }
                    Some(_) => EconomicReach::BeyondRadius,
                };
                if reach == EconomicReach::WithinRadius {
                    feasible.0 |= 1 << (month - 1);
                }
                let legs = economics
                    .legs
                    .iter()
                    .map(|leg| {
                        let amount = if leg.per_metre {
                            leg.signed_rate.mul(distance.fraction(), &mut work)?
                        } else {
                            leg.signed_rate.clone()
                        };
                        Ok(economics.before_distance.with_value(amount))
                    })
                    .collect::<Result<Vec<_>, HaulError>>()?;
                let cost = RouteCost {
                    freight: economics.before_distance.with_value(freight),
                    remaining: economics.before_distance.with_value(remaining),
                    legs,
                    reach,
                    evidence: evidence::meet(&economics.evidence, &provenance.evidence),
                };
                months.push(MonthlyHaul::Priced {
                    month,
                    route,
                    provenance,
                    cost,
                });
            }
        }
    }
    Ok(RouteAssessment {
        unit,
        node: economics.scope.node.clone(),
        product: economics.scope.product,
        requested,
        feasible,
        network: routes.network_id(),
        route_inputs: routes.inputs_id(),
        economics: economics.inputs,
        radius: economics.radius.clone(),
        radius_mm: economics.radius_mm.clone(),
        radius_rounding: economics.radius_rounding.clone(),
        months,
        work_used: work.used(),
    })
}
