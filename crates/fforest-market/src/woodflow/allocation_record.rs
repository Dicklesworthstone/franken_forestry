//! Canonical standalone scenario records; no Claim, Lot or offer admission.
use super::*;
use fforest_core::{
    canonical::{Value, obj, variant},
    money::RoundingInput,
    units::UnitRow,
};

fn definition(value: &UnitRow) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("dimension", value.dimension.to_value()),
        ("si", value.si.to_value()),
        ("bases", value.bases.to_value()),
    ])
}
fn exact(value: &ExactValue) -> Value {
    obj([
        ("value", value.value().to_value()),
        ("bases", value.bases().to_value()),
        ("unit_definition", definition(value.unit_definition())),
    ])
}
fn measured(value: &MeasuredQty) -> Value {
    obj([
        (
            "fraction",
            canonical::hex_bytes(&value.fraction().to_bytes()),
        ),
        ("measurand", value.measurand().to_value()),
        ("unit_definition", definition(value.unit_definition())),
    ])
}
fn denominator(value: &HaulDenominator) -> Value {
    obj([
        ("measurand", value.measurand().to_value()),
        ("quantity", exact(value.quantity())),
    ])
}
fn source(value: &HaulEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("evidence", value.class.to_value()),
    ])
}
fn period(value: AllocationPeriod) -> Value {
    obj([
        ("start", Value::str(value.start.to_string())),
        ("end_exclusive", Value::str(value.end.to_string())),
        ("days", value.days.to_value()),
    ])
}
fn scope(value: &AllocationScope) -> Value {
    obj([
        ("product", value.product.to_value()),
        ("period", period(value.period)),
        ("as_of", value.as_of.to_value()),
        ("per", denominator(&value.per)),
        (
            "quantity_rounding",
            obj([
                ("rule", (value.quantity_rounding.rule as u8).to_value()),
                ("scale", value.quantity_rounding.scale.to_value()),
                ("site", value.quantity_rounding.site.to_value()),
            ]),
        ),
    ])
}
fn adjustment(value: &OutletAdjustment) -> Value {
    let effect = match value.effect {
        OutletEffect::Closure { from } => {
            variant("Closure", obj([("from", Value::str(from.to_string()))]))
        }
        OutletEffect::Curtailment {
            start,
            end_exclusive,
            shifts,
        } => variant(
            "Curtailment",
            obj([
                ("start", Value::str(start.to_string())),
                ("end_exclusive", Value::str(end_exclusive.to_string())),
                ("shifts", shifts.to_value()),
            ]),
        ),
    };
    obj([
        ("available_at", value.available_at.to_value()),
        ("effect", effect),
        ("source", source(&value.evidence)),
    ])
}
pub(super) fn adjustment_key(value: &OutletAdjustment) -> Result<Vec<u8>, canonical::Error> {
    canonical::encode(&adjustment(value))
}
fn sorted(values: impl IntoIterator<Item = Value>) -> Result<Value, canonical::Error> {
    let mut values = values
        .into_iter()
        .map(|value| Ok((canonical::encode(&value)?, value)))
        .collect::<Result<Vec<_>, canonical::Error>>()?;
    values.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Value::Array(
        values.into_iter().map(|(_, value)| value).collect(),
    ))
}
pub(super) fn stock(value: &AllocationStock) -> Value {
    match value {
        AllocationStock::RealizedCut {
            unit,
            landing,
            cut_at,
            available_at,
            quantity,
            evidence,
        } => variant(
            "RealizedCut",
            obj([
                ("unit", unit.to_value()),
                ("landing", landing.to_value()),
                ("cut_at", cut_at.to_value()),
                ("available_at", available_at.to_value()),
                ("quantity", measured(quantity)),
                ("source", source(evidence)),
            ]),
        ),
        AllocationStock::DeferredStanding {
            unit,
            available_at,
            quantity,
            evidence,
        } => variant(
            "DeferredStanding",
            obj([
                ("unit", unit.to_value()),
                ("available_at", available_at.to_value()),
                ("quantity", measured(quantity)),
                ("source", source(evidence)),
            ]),
        ),
    }
}
#[derive(Default)]
struct InputBudget {
    used: usize,
}
impl InputBudget {
    fn charge(&mut self, length: usize) -> Result<(), HaulError> {
        self.used = self
            .used
            .checked_add(length)
            .filter(|used| *used <= MAX_INPUT_BYTES)
            .ok_or_else(|| {
                HaulError::new(
                    242,
                    "allocation.inputs",
                    "canonical scenario inputs exceed their byte bound",
                )
            })?;
        Ok(())
    }
}
pub(super) fn preflight(value: &AllocationRequest<'_>) -> Result<(), HaulError> {
    let mut budget = InputBudget::default();
    for route in value.routes {
        // These bytes are already admitted and retained by the economic input.
        // A repeated borrowed reference must not bypass the output-size cap.
        budget.charge(route.economics.inputs_p8().len())?;
    }
    Ok(())
}
pub(super) fn inputs(
    value: &AllocationRequest<'_>,
    fleet: Option<&FleetCapacityUse>,
) -> Result<Vec<u8>, HaulError> {
    preflight(value)?;
    let mut budget = InputBudget::default();
    budget.charge(canonical::encode(&scope(value.scope))?.len())?;
    let stocks = sorted(value.stocks.iter().map(stock))?;
    budget.charge(canonical::encode(&stocks)?.len())?;
    let outlets = value
        .outlets
        .iter()
        .map(|outlet| {
            Ok(obj([
                ("node", outlet.node.to_value()),
                ("product", outlet.product.to_value()),
                ("period", period(outlet.period)),
                ("quantity", measured(&outlet.quantity)),
                ("running_shifts", outlet.running_shifts.to_value()),
                (
                    "adjustments",
                    sorted(outlet.adjustments.iter().map(adjustment))?,
                ),
                ("source", source(&outlet.evidence)),
            ]))
        })
        .collect::<Result<Vec<_>, canonical::Error>>()?;
    let outlets = sorted(outlets)?;
    budget.charge(canonical::encode(&outlets)?.len())?;
    let mut routes = Vec::with_capacity(value.routes.len());
    for route in value.routes {
        let economics = route.economics.p8_bytes()?;
        budget.charge(economics.len())?;
        let assessment = route.assessment.p8_bytes()?;
        budget.charge(assessment.len())?;
        // Check both complete encodings before creating their nested Values.
        routes.push(obj([
            ("economics", canonical::decode(&economics)?),
            ("assessment", canonical::decode(&assessment)?),
        ]));
    }
    let mut fields = vec![
        ("version", 1_u8.to_value()),
        ("method", Value::str("fixed-stock-allocation-v1")),
        ("scope", scope(value.scope)),
        ("stock", stocks),
        ("outlets", outlets),
        ("routes", sorted(routes)?),
    ];
    if let Some(fleet) = fleet {
        let value = fleet.input_value()?;
        budget.charge(canonical::encode(&value)?.len())?;
        fields.push(("fleet", value));
    }
    let bytes = canonical::encode(&obj(fields))?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "allocation.inputs",
            "canonical scenario inputs exceed their byte bound",
        ));
    }
    Ok(bytes)
}
fn rounding(value: &Option<RoundingRecord>) -> Value {
    value.as_ref().map_or(Value::Null, |value| {
        let input = match &value.input {
            RoundingInput::F64Bits(bits) => variant("F64Bits", bits.to_value()),
            RoundingInput::Exact(quantity) => variant("Exact", quantity.to_value()),
            RoundingInput::Fraction(bytes) => variant("Fraction", canonical::hex_bytes(bytes)),
        };
        obj([
            ("site", value.site.to_value()),
            ("rule", (value.rule as u8).to_value()),
            ("scale", value.scale.to_value()),
            ("input", input),
            ("output", value.output.to_value()),
        ])
    })
}
fn amount(value: &ExactHaulAmount) -> Value {
    obj([
        ("per", denominator(&value.per)),
        ("unit", value.unit.to_value()),
        ("basis", value.basis.to_value()),
        ("money_basis", value.basis_definition.to_value()),
        ("scale", value.scale.to_value()),
        (
            "exact_major_units",
            canonical::hex_bytes(&value.value.to_bytes()),
        ),
    ])
}
impl AllocationReport {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        let mut fields = vec![
            ("version", 1_u8.to_value()),
            ("method", Value::str("fixed-stock-allocation-v1")),
            (
                "label",
                Value::str(
                    "supplied-input period scenario; no custody, acceptance or dispatch authority",
                ),
            ),
            ("certification", Value::str("NotCertified")),
            ("scope", scope(&self.scope)),
            ("inputs", self.inputs.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            (
                "allocated",
                Value::Array(
                    self.allocated
                        .iter()
                        .map(|row| {
                            obj([
                                ("unit", row.unit.to_value()),
                                ("landing", row.landing.to_value()),
                                ("outlet", row.outlet.to_value()),
                                ("quantity", exact(&row.quantity)),
                                ("netback", amount(&row.netback)),
                                ("route_assessment", row.route_assessment.to_value()),
                                ("evidence", row.evidence.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "stranded",
                Value::Array(
                    self.stranded
                        .iter()
                        .map(|row| {
                            obj([
                                ("landing", row.landing.to_value()),
                                ("quantity", exact(&row.quantity)),
                                ("evidence", row.evidence.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "deferred",
                Value::Array(
                    self.deferred
                        .iter()
                        .map(|row| {
                            obj([
                                ("unit", row.unit.to_value()),
                                ("quantity", exact(&row.quantity)),
                                ("evidence", row.evidence.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "balances",
                Value::Array(
                    self.balances
                        .iter()
                        .map(|row| {
                            obj([
                                ("unit", row.unit.to_value()),
                                ("landing", row.landing.to_value()),
                                ("cut", exact(&row.cut)),
                                ("allocated", exact(&row.allocated)),
                                ("stranded", exact(&row.stranded)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "headrooms",
                Value::Array(
                    self.headrooms
                        .iter()
                        .map(|row| {
                            obj([
                                ("node", row.node.to_value()),
                                ("raw_headroom", measured(&row.raw_headroom)),
                                ("rounded_headroom", exact(&row.rounded_headroom)),
                                ("rounding", rounding(&row.rounding)),
                                ("allocated", exact(&row.allocated)),
                                ("remaining", exact(&row.remaining)),
                                (
                                    "applied",
                                    Value::Array(row.applied.iter().map(adjustment).collect()),
                                ),
                                ("evidence", row.evidence.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("total_cut", exact(&self.total_cut)),
            ("total_allocated", exact(&self.total_allocated)),
            ("total_stranded", exact(&self.total_stranded)),
            ("evidence", self.evidence.to_value()),
        ];
        if let Some(fleet) = &self.fleet {
            fields.push(("fleet", fleet.value()));
        }
        canonical::encode(&obj(fields))
    }
    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/allocation-result-v1",
            &self.p8_bytes()?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn borrowed_repetitions_cannot_multiply_the_canonical_budget() {
        let mut budget = InputBudget::default();
        for _ in 0..16 {
            budget.charge(1024 * 1024).unwrap();
        }
        assert_eq!(budget.charge(1).unwrap_err().code().0, 242);
        let mut overflow = InputBudget { used: 1 };
        assert_eq!(overflow.charge(usize::MAX).unwrap_err().code().0, 242);
    }
}
