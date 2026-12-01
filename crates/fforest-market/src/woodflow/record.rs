//! Standalone canonical diagnostics, not FMT-OFFER-1 or admitted Claims.
use super::*;
use fforest_core::{
    canonical::{self, Canonical, Value, obj, variant},
    money::RoundingInput,
    units::{AxisValue, ExactValue, UnitRow},
};
use fforest_landbase::{RoadClass, RouteGapReason};

fn definition(value: &UnitRow) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("dimension", value.dimension.to_value()),
        ("si", value.si.to_value()),
        ("bases", value.bases.to_value()),
    ])
}
fn quantity(value: &ExactValue) -> Value {
    obj([
        ("value", value.value().to_value()),
        ("bases", value.bases().to_value()),
        ("unit_definition", definition(value.unit_definition())),
    ])
}
fn denominator(value: &HaulDenominator) -> Value {
    obj([
        ("measurand", value.measurand.to_value()),
        ("quantity", quantity(&value.quantity)),
    ])
}
fn rate(value: &QuantityRate) -> Value {
    obj([
        ("amount", value.amount.to_value()),
        ("per", denominator(&value.per)),
        ("source", value.evidence.source.digest.to_value()),
        ("evidence", value.evidence.class.to_value()),
    ])
}
fn kind(value: HaulLegKind) -> Value {
    Value::str(match value {
        HaulLegKind::Loaded => "Loaded",
        HaulLegKind::EmptyReturn => "EmptyReturn",
        HaulLegKind::Backhaul => "Backhaul",
        HaulLegKind::LoadDelay => "LoadDelay",
        HaulLegKind::Queue => "Queue",
        HaulLegKind::Unload => "Unload",
    })
}
pub(super) fn leg(value: &HaulLeg) -> Value {
    obj([
        ("kind", kind(value.kind)),
        ("rate", rate(&value.rate)),
        (
            "distance",
            value.distance.as_ref().map_or(Value::Null, denominator),
        ),
    ])
}
fn distance_basis(value: DistanceBasis) -> Value {
    match value {
        DistanceBasis::GeodesicEllipsoid => Value::str("GeodesicEllipsoid"),
        DistanceBasis::LocalTangentGround => Value::str("LocalTangentGround"),
        DistanceBasis::ProjectedGrid { max_scale_err_ppm } => variant(
            "ProjectedGrid",
            obj([("max_scale_err_ppm", max_scale_err_ppm.to_value())]),
        ),
    }
}
fn scope(value: &HaulScope) -> Value {
    obj([
        ("node", value.node.to_value()),
        ("product", value.product.to_value()),
        ("season", value.season.0.to_value()),
        ("per", denominator(&value.per)),
        ("distance_method", value.distance_method.to_value()),
        ("distance_basis", distance_basis(value.distance_basis)),
        ("domain", value.domain.to_value()),
        (
            "applicability",
            Value::Array(
                value
                    .applicability
                    .iter()
                    .map(|(axis, value)| {
                        let value = match value {
                            AxisValue::Quantity(value) => variant("Quantity", value.to_value()),
                            AxisValue::Code(value) => variant("Code", value.to_value()),
                        };
                        obj([("axis", axis.to_value()), ("value", value)])
                    })
                    .collect(),
            ),
        ),
    ])
}
pub(super) fn inputs(
    value: &NetbackInputs,
    ordered: &[&HaulLeg],
    basis: &MoneyBasis,
    scale: u8,
) -> Result<Vec<u8>, canonical::Error> {
    canonical::encode(&obj([
        ("version", 1_u8.to_value()),
        ("method", Value::str("exact-haul-v1")),
        ("scope", scope(&value.scope)),
        ("money_basis", basis.to_value()),
        ("accounting_unit_scale", scale.to_value()),
        ("mill", rate(&value.mill)),
        ("stumpage", rate(&value.stumpage)),
        ("logging", rate(&value.logging)),
        ("handling", rate(&value.handling)),
        ("margin", rate(&value.margin)),
        (
            "legs",
            Value::Array(ordered.iter().map(|value| leg(value)).collect()),
        ),
    ]))
}
fn fraction(value: &WideFrac) -> Value {
    canonical::hex_bytes(&value.to_bytes())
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
            ("rule", Value::str(format!("{:?}", value.rule))),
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
        ("exact_major_units", fraction(&value.value)),
    ])
}
fn radius(value: &Option<MeasuredQty>) -> Value {
    value.as_ref().map_or(Value::Null, |value| {
        obj([
            ("exact_metres", fraction(value.fraction())),
            ("measurand", value.measurand().to_value()),
            ("unit_definition", definition(value.unit_definition())),
        ])
    })
}
impl HaulEconomics {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&obj([
            ("version", 1_u8.to_value()),
            ("method", Value::str("exact-haul-v1")),
            (
                "label",
                Value::str("supplied-input economics; no booking authority"),
            ),
            ("inputs", self.inputs.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            ("before_distance", amount(&self.before_distance)),
            ("fixed_freight", fraction(&self.fixed_freight)),
            ("freight_per_metre", fraction(&self.per_metre)),
            (
                "legs",
                Value::Array(
                    self.legs
                        .iter()
                        .map(|value| {
                            obj([
                                ("input", leg(&value.input)),
                                ("per_metre", value.per_metre.to_value()),
                                ("signed_rate", fraction(&value.signed_rate)),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("radius", radius(&self.radius)),
            (
                "radius_mm",
                self.radius_mm.as_ref().map_or(Value::Null, quantity),
            ),
            ("radius_rounding", rounding(&self.radius_rounding)),
            ("evidence", self.evidence.to_value()),
        ]))
    }
    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/haul-result-v1",
            &self.p8_bytes()?,
        ))
    }
}
fn road_class(value: RoadClass) -> Value {
    Value::str(match value {
        RoadClass::Paved => "Paved",
        RoadClass::AllWeather => "AllWeather",
        RoadClass::DryWeather => "DryWeather",
        RoadClass::Native => "Native",
        RoadClass::Closed => "Closed",
    })
}
fn route(value: &RouteClaim) -> Value {
    obj([
        ("from", value.from.to_value()),
        ("to", value.to.to_value()),
        ("distance", value.distance.to_value()),
        ("distance_basis", distance_basis(value.distance_basis)),
        (
            "class_mix",
            Value::Array(
                value
                    .class_mix
                    .iter()
                    .map(|(class, length)| {
                        obj([
                            ("class", road_class(*class)),
                            ("distance", length.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("season", value.season.0.to_value()),
        ("provenance", value.provenance.to_value()),
    ])
}
fn gap(value: &RouteGap) -> Value {
    obj([
        ("unit", value.unit.to_value()),
        ("node", value.node.to_value()),
        ("season", value.season.0.to_value()),
        (
            "reason",
            Value::str(match value.reason {
                RouteGapReason::Closed => "Closed",
                RouteGapReason::Unattached => "Unattached",
                RouteGapReason::NoPath => "NoPath",
                RouteGapReason::MixedBasis => "MixedBasis",
            }),
        ),
    ])
}
fn reach(value: EconomicReach) -> Value {
    Value::str(match value {
        EconomicReach::WithinRadius => "WithinRadius",
        EconomicReach::BeyondRadius => "BeyondRadius",
        EconomicReach::NoPositiveMargin => "NoPositiveMargin",
    })
}
impl RouteAssessment {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&obj([
            ("version", 1_u8.to_value()),
            ("method", Value::str("monthly-haul-assessment-v1")),
            (
                "label",
                Value::str("economic and graph feasibility; no booking authority"),
            ),
            ("unit", self.unit.to_value()),
            ("node", self.node.to_value()),
            ("product", self.product.to_value()),
            ("requested", self.requested.0.to_value()),
            ("feasible", self.feasible.0.to_value()),
            ("network", self.network.to_value()),
            ("route_inputs", self.route_inputs.to_value()),
            ("economics_inputs", self.economics.to_value()),
            ("radius", radius(&self.radius)),
            (
                "radius_mm",
                self.radius_mm.as_ref().map_or(Value::Null, quantity),
            ),
            ("radius_rounding", rounding(&self.radius_rounding)),
            (
                "availability",
                Value::str(match self.availability() {
                    EconomicAvailability::AllRequestedMonths => "AllRequestedMonths",
                    EconomicAvailability::SomeRequestedMonths => "SomeRequestedMonths",
                    EconomicAvailability::None => "None",
                }),
            ),
            (
                "months",
                Value::Array(
                    self.months
                        .iter()
                        .map(|value| match value {
                            MonthlyHaul::OutsideRoster { month } => {
                                variant("OutsideRoster", obj([("month", month.to_value())]))
                            }
                            MonthlyHaul::Gap { month, gap: value } => variant(
                                "Gap",
                                obj([("month", month.to_value()), ("gap", gap(value))]),
                            ),
                            MonthlyHaul::Priced {
                                month,
                                route: value,
                                provenance,
                                cost,
                            } => variant(
                                "Priced",
                                obj([
                                    ("month", month.to_value()),
                                    ("route", route(value)),
                                    (
                                        "provenance",
                                        obj([
                                            ("edges", provenance.edges.to_value()),
                                            ("evidence", provenance.evidence.to_value()),
                                            (
                                                "off_property_mm",
                                                provenance.off_property_mm.to_value(),
                                            ),
                                        ]),
                                    ),
                                    ("freight", amount(&cost.freight)),
                                    ("remaining_margin", amount(&cost.remaining)),
                                    ("legs", Value::Array(cost.legs.iter().map(amount).collect())),
                                    ("reach", reach(cost.reach)),
                                    ("evidence", cost.evidence.to_value()),
                                ]),
                            ),
                        })
                        .collect(),
                ),
            ),
        ]))
    }
    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/route-assessment-v1",
            &self.p8_bytes()?,
        ))
    }
}
