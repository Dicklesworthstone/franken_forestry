//! Supplied machine rates at a declared operating point (§17.5).
//! A systems calculation costs one output lot through each machine in series.
//! A sampled productivity is an input, not a fitted production function.

use super::{
    ExactHaulAmount, HaulDenominator, HaulError, HaulEvidence, QuantityRate, haul, record,
};
use crate::market::{MarketContext, SystemKind};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, RoundingSiteId},
    money::{
        Money, MoneyRoundingRecord, Rounding, RoundingRule,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    units::{
        AxisBound, AxisKey, AxisValue, BoxPoint, EvidenceClass, QuantityKind, Ratio, ValidityBox,
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MachineKind {
    FellerBuncher,
    Skidder,
    Harvester,
    Forwarder,
    Yarder,
    Loader,
    Chipper,
}

/// Quantities per scheduled machine hour (SMH), except productivity, which
/// counts the card's explicit mass denominators per productive machine hour.
#[derive(Clone, Debug)]
pub struct MachineRate {
    pub machine: MachineKind,
    pub ownership_per_smh: Money,
    pub repair_per_smh: Money,
    pub fuel_us_gallons_per_smh: Ratio,
    pub crew_hours_per_smh: Ratio,
    pub output_per_productive_hour: Ratio,
    pub utilization: Ratio,
    pub evidence: HaulEvidence,
}

#[derive(Clone, Debug)]
pub struct LoggingSystemCard {
    pub kind: SystemKind,
    pub domain: ValidityBox,
    pub per: HaulDenominator,
    pub machines: Vec<MachineRate>,
}

/// The caller supplies a cost scenario and its evidence. No currency, wage,
/// regional source, or productivity is selected by the kernel.
#[derive(Clone, Debug)]
pub struct LoggingCostInputs {
    pub diesel_per_us_gallon: Money,
    pub wage_per_crew_hour: Money,
    pub fringe_share: Ratio,
    pub evidence: HaulEvidence,
}

/// Exact rates per the card's admitted mass denominator. The low/high
/// endpoints are §17.5's ±25% sensitivity band on the complete system rate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoggingCost {
    central: ExactHaulAmount,
    low: ExactHaulAmount,
    high: ExactHaulAmount,
    crew_hours_per_output: WideFrac,
    evidence: HaulEvidence,
    inputs: Vec<u8>,
}

impl LoggingCost {
    pub fn central(&self) -> &ExactHaulAmount {
        &self.central
    }
    pub fn low(&self) -> &ExactHaulAmount {
        &self.low
    }
    pub fn high(&self) -> &ExactHaulAmount {
        &self.high
    }
    /// Sum of scheduled crew-hours needed across the machine chain for one
    /// explicit output denominator, independent of wage or contractor availability.
    pub fn crew_hours_per_output(&self) -> &WideFrac {
        &self.crew_hours_per_output
    }
    pub fn evidence(&self) -> &HaulEvidence {
        &self.evidence
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.inputs
    }
    /// One HalfEven monetary export for the existing haul/netback input.
    pub fn haul_rate(
        &self,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<(QuantityRate, MoneyRoundingRecord), HaulError> {
        haul::denominator(self.central.per(), context.quantities)?;
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: self.central.scale(),
            site: RoundingSiteId::new("woodflow.logging.system-rate").expect("static site"),
        };
        let (amount, receipt) = self.central.round(
            &rounding,
            context.money_bases,
            context.currency_units,
            work_limit,
        )?;
        Ok((
            QuantityRate {
                amount,
                per: self.central.per().clone(),
                evidence: self.evidence.clone(),
            },
            receipt,
        ))
    }
}

fn source(value: &HaulEvidence) -> Value {
    obj([
        ("ref", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ])
}

fn machine_inputs(m: &MachineRate) -> Value {
    obj([
        ("kind", Value::str(format!("{:?}", m.machine))),
        ("ownership_per_smh", m.ownership_per_smh.to_value()),
        ("repair_per_smh", m.repair_per_smh.to_value()),
        (
            "fuel_us_gallons_per_smh",
            m.fuel_us_gallons_per_smh.to_value(),
        ),
        ("crew_hours_per_smh", m.crew_hours_per_smh.to_value()),
        (
            "output_per_productive_hour",
            m.output_per_productive_hour.to_value(),
        ),
        ("utilization", m.utilization.to_value()),
        ("source", source(&m.evidence)),
    ])
}

fn domain_units(
    card: &ValidityBox,
    point: &BoxPoint,
    context: &MarketContext<'_>,
) -> Result<Value, HaulError> {
    if card.axes().len() > 64 || point.len() > 64 {
        return Err(HaulError::new(
            242,
            "logging.domain",
            "too many operating coordinates",
        ));
    }
    if !card
        .axes()
        .iter()
        .any(|(k, _)| matches!(k, AxisKey::Code(c) if c.as_str() == "region"))
    {
        return Err(HaulError::new(
            210,
            "domain.region",
            "logging card requires a region",
        ));
    }
    // Bind the definitions actually used by numeric axes. A bare log-scale
    // or nominal-lumber axis would require its rule and merchandising context.
    let mut definitions = std::collections::BTreeMap::new();
    let mut admit = |m: &fforest_core::units::MeasurandId,
                     q: &fforest_core::units::ExactQty|
     -> Result<(), HaulError> {
        m.validate()?;
        context.quantities.validate_exact(q, &m.bases)?;
        let row = context.quantities.row(q.unit).expect("validated unit");
        if row.dimension != m.kind
            || matches!(
                m.kind,
                QuantityKind::LogScaleBoardFeet | QuantityKind::LumberBoardFeet
            )
        {
            return Err(HaulError::new(
                107,
                "logging.domain.unit",
                "expected an admitted physical coordinate",
            ));
        }
        definitions.insert(q.unit, record::definition(row));
        Ok(())
    };
    for (axis, bound) in card.axes() {
        if let (AxisKey::Measurand(m), AxisBound::Range { lo, hi }) = (axis, bound) {
            admit(m, lo)?;
            admit(m, hi)?;
        }
    }
    for (axis, value) in point {
        canonical::to_bytes(axis)?;
        match (axis, value) {
            (AxisKey::Measurand(m), AxisValue::Quantity(q)) => admit(m, q)?,
            (AxisKey::Code(_), AxisValue::Code(code)) => {
                canonical::to_bytes(code)?;
            }
            _ => {
                return Err(HaulError::new(
                    107,
                    "logging.point",
                    "coordinate kind mismatch",
                ));
            }
        }
    }
    card.check(point).map_err(|failure| {
        let field = match &failure.axis {
            AxisKey::Code(c) if c.as_str() == "region" => "domain.region",
            _ => "logging.domain",
        };
        HaulError::new(
            210,
            field,
            format!("{:?}: {:?}", failure.axis, failure.kind),
        )
    })?;
    Ok(Value::Array(definitions.into_values().collect()))
}

/// Each machine incurs its own scheduled cost divided by its own scheduled
/// throughput. Repeated machines contribute repeatedly. The inputs retain
/// multiplicity and are canonically sorted so order cannot change identity.
pub fn system_rate(
    card: &LoggingSystemCard,
    prices: &LoggingCostInputs,
    point: &BoxPoint,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<LoggingCost, HaulError> {
    if card.machines.is_empty() {
        return Err(HaulError::new(
            110,
            "logging.machines",
            "an empty chain has no rate",
        ));
    }
    if card.machines.len() > 256 {
        return Err(HaulError::new(
            242,
            "logging.machines",
            "more than 256 machine entries",
        ));
    }
    let axis_units = domain_units(&card.domain, point, context)?;
    haul::denominator(&card.per, context.quantities)?;
    if card.per.measurand().kind != QuantityKind::Mass {
        return Err(HaulError::new(
            107,
            "logging.output",
            "a mass denominator is required",
        ));
    }
    canonical::to_bytes(&prices.evidence.class)?;
    let reference = &prices.diesel_per_us_gallon;
    let minor = |m: &Money| -> Result<WideFrac, HaulError> {
        m.cmp_value(reference, context.money_bases, context.currency_units)?;
        if m.mantissa < 0 {
            return Err(HaulError::new(110, "logging.cost", "negative cost input"));
        }
        Ok(WideFrac::integer(m.mantissa))
    };
    let diesel = minor(reference)?;
    let wage = minor(&prices.wage_per_crew_hour)?;
    if prices.fringe_share < Ratio::ZERO {
        return Err(HaulError::new(
            110,
            "logging.fringe",
            "negative fringe share",
        ));
    }
    let mut work = WorkBudget::new(work_limit)?;
    let loaded_wage = wage.mul(
        &WideFrac::integer(1).add(&WideFrac::from_ratio(prices.fringe_share), &mut work)?,
        &mut work,
    )?;
    let mut rows = card
        .machines
        .iter()
        .map(|m| {
            canonical::to_bytes(&m.evidence.class)?;
            Ok((canonical::encode(&machine_inputs(m))?, m))
        })
        .collect::<Result<Vec<_>, HaulError>>()?;
    rows.sort_by(|a, b| a.0.cmp(&b.0));

    let mut crew_hours_per_output = WideFrac::integer(0);
    let mut total_minor = WideFrac::integer(0);
    let mut class = evidence::meet(&EvidenceClass::ModelledUncalibrated, &prices.evidence.class);
    for (_, m) in &rows {
        if m.fuel_us_gallons_per_smh < Ratio::ZERO
            || m.crew_hours_per_smh < Ratio::ZERO
            || m.output_per_productive_hour <= Ratio::ZERO
            || m.utilization <= Ratio::ZERO
            || m.utilization > Ratio::ONE
        {
            return Err(HaulError::new(
                110,
                "logging.machine",
                "require nonnegative inputs, positive productivity and utilization in (0, 1]",
            ));
        }
        let fuel = diesel.mul(&WideFrac::from_ratio(m.fuel_us_gallons_per_smh), &mut work)?;
        let labour = loaded_wage.mul(&WideFrac::from_ratio(m.crew_hours_per_smh), &mut work)?;
        let hourly = minor(&m.ownership_per_smh)?
            .add(&minor(&m.repair_per_smh)?, &mut work)?
            .add(&fuel, &mut work)?
            .add(&labour, &mut work)?;
        let throughput = WideFrac::from_ratio(m.output_per_productive_hour)
            .mul(&WideFrac::from_ratio(m.utilization), &mut work)?;
        let crew = WideFrac::from_ratio(m.crew_hours_per_smh).div(&throughput, &mut work)?;
        crew_hours_per_output = crew_hours_per_output.add(&crew, &mut work)?;
        total_minor = total_minor.add(&hourly.div(&throughput, &mut work)?, &mut work)?;
        class = evidence::meet(&class, &m.evidence.class);
    }
    let scale = context.currency_units.scale(&reference.unit)?;
    let basis = context.money_bases.get(reference.basis)?.clone();
    let factor = WideFrac::new(
        WideInt::from_u128(10).pow(u128::from(scale), &mut work)?,
        WideInt::from_u128(1),
        &mut work,
    )?;
    let central = ExactHaulAmount {
        per: card.per.clone(),
        unit: reference.unit.clone(),
        basis: reference.basis,
        basis_definition: basis.clone(),
        scale,
        value: total_minor.div(&factor, &mut work)?,
    };
    let low = central.with_value(
        central
            .value
            .mul(&WideFrac::from_ratio(Ratio::new(3, 4)?), &mut work)?,
    );
    let high = central.with_value(
        central
            .value
            .mul(&WideFrac::from_ratio(Ratio::new(5, 4)?), &mut work)?,
    );
    let inputs = canonical::encode(&obj([
        ("method", Value::str("supplied-logging-system-v1")),
        ("system", Value::str(format!("{:?}", card.kind))),
        (
            "machines",
            Value::Array(rows.iter().map(|(_, m)| machine_inputs(m)).collect()),
        ),
        ("domain", card.domain.to_value()),
        ("axis_units", axis_units),
        ("point", record::applicability(point)),
        ("per", record::denominator(&card.per)),
        ("basis", basis.to_value()),
        ("scale", scale.to_value()),
        ("diesel_per_us_gallon", reference.to_value()),
        ("wage_per_crew_hour", prices.wage_per_crew_hour.to_value()),
        ("fringe_share", prices.fringe_share.to_value()),
        ("price_source", source(&prices.evidence)),
    ]))?;
    if inputs.len() > super::MAX_HAUL_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "logging.inputs",
            "logging inputs exceed one MiB",
        ));
    }
    let digest = Digest32::derive("fforest-market/woodflow/logging-system-v1", &inputs);
    Ok(LoggingCost {
        central,
        low,
        high,
        crew_hours_per_output,
        inputs,
        evidence: HaulEvidence {
            source: EvidenceRef { digest },
            class,
        },
    })
}
