//! FMT-CAPPROG-1 table-resource records for the §20.8 continuation family.
//! Explicit kinds distinguish supplied premises from recomputed results. No
//! record is a full ValueOpinion, admitted policy or sealed confirmation.
use super::*;
use fforest_core::canonical::{Value, obj};

pub(super) fn encode(value: Value) -> Result<Vec<u8>, ContinuationError> {
    let bytes = canonical::encode(&value)
        .map_err(|_| invalid(218, "continuation.record", "canonical encoding failed"))?;
    if bytes.len() > MAX_CONTINUATION_RECORD_BYTES {
        return Err(limited());
    }
    Ok(bytes)
}
pub(super) fn header(value: &ContinuationHeader) -> Value {
    obj([
        (
            "source",
            obj([
                ("reference", value.source.reference.to_value()),
                ("class", value.source.class.to_value()),
            ]),
        ),
        ("context", value.context.to_value()),
        ("known_at", value.known_at.to_value()),
        ("rate", value.rate.to_value()),
        ("unit", value.unit.to_value()),
        ("scale", Value::Int(value.scale.into())),
        ("basis", value.basis.to_value()),
        (
            "carry",
            Value::str(match value.carry {
                CarryTreatment::Included => "Included",
                CarryTreatment::Excluded => "Excluded",
            }),
        ),
        ("normalization", Value::str("total-stand-money-at-handoff")),
        (
            "handoff_obligation_costs",
            Value::str("Excluded; assign once as separate liabilities"),
        ),
    ])
}
fn axes(values: &[ContinuationAxis]) -> Value {
    Value::Array(
        values
            .iter()
            .map(|axis| {
                obj([
                    ("kind", Value::str(axis.kind.name())),
                    ("knots", axis.knots.to_value()),
                    ("direction", Value::str(axis.direction.name())),
                ])
            })
            .collect(),
    )
}
pub(super) fn spec(value: &ContinuationSpec) -> Value {
    obj([
        ("format", Value::str(FORMAT_ID)),
        ("kind", Value::str("ContinuationTable")),
        ("version", Value::Int(1)),
        ("header", header(&value.header)),
        ("axes", axes(&value.axes)),
        (
            "corner_order",
            Value::str("row-major; last declared axis varies fastest"),
        ),
        ("corners", value.corners.to_value()),
        (
            "corner_kind",
            Value::str(match value.corner_kind {
                CornerKind::Exact => "Exact",
                CornerKind::MonteCarlo => "MonteCarlo",
            }),
        ),
        ("separable", Value::Bool(value.separable)),
    ])
}
pub(super) fn error_statement(table_statement: Digest32, amount: &Money) -> Value {
    obj([
        ("format", Value::str(FORMAT_ID)),
        ("kind", Value::str("ContinuationErrorStatement")),
        ("version", Value::Int(1)),
        ("table_statement", table_statement.to_value()),
        ("max_abs_error", amount.to_value()),
        (
            "premise",
            Value::str(
                "uniform absolute error between the table interpolant and the declared feasible continuation over the whole frozen domain",
            ),
        ),
    ])
}
pub(super) fn review(value: &ReviewedContinuationError) -> Value {
    obj([
        ("statement", value.statement.to_value()),
        ("artifact", value.artifact.to_value()),
        ("max_abs_error", value.max_abs_error.to_value()),
        (
            "verification",
            Value::str("statement binding only; external review and feasibility not authenticated"),
        ),
    ])
}
fn fallback(value: &FallbackReason) -> Value {
    match value {
        FallbackReason::MissingErrorWitness => Value::str("MissingErrorWitness"),
        FallbackReason::MonteCarloCorners => Value::str("MonteCarloCorners"),
        FallbackReason::CoupledState => Value::str("CoupledState"),
        FallbackReason::UncertifiedDirection { axis } => obj([
            ("kind", Value::str("UncertifiedDirection")),
            ("axis", Value::str(axis.name())),
        ]),
        FallbackReason::OutsideSupport { axis } => obj([
            ("kind", Value::str("OutsideSupport")),
            ("axis", Value::str(axis.name())),
        ]),
        FallbackReason::NonMonotoneEdge {
            axis,
            lower_corner,
            upper_corner,
        } => obj([
            ("kind", Value::str("NonMonotoneEdge")),
            ("axis", Value::str(axis.name())),
            ("lower_corner", Value::Int(*lower_corner as i128)),
            ("upper_corner", Value::Int(*upper_corner as i128)),
        ]),
    }
}
pub(super) fn frozen(
    input: &ContinuationSpec,
    witness: Option<&ReviewedContinuationError>,
    statement: Digest32,
    edges: usize,
    failure: Option<&FallbackReason>,
) -> Value {
    obj([
        ("format", Value::str(FORMAT_ID)),
        ("kind", Value::str("FrozenContinuationTable")),
        ("version", Value::Int(1)),
        (
            "scope",
            Value::str(
                "supplied separable model; no biological validation, admission, sealed receipt or promotion",
            ),
        ),
        ("inputs", spec(input)),
        ("statement", statement.to_value()),
        ("review", witness.map_or(Value::Null, review)),
        ("checked_edges", Value::Int(edges as i128)),
        ("fallback", failure.map_or(Value::Null, fallback)),
    ])
}
pub(super) fn report(table: &FrozenContinuation, value: &ContinuationReport) -> Value {
    let outcome = match &value.outcome {
        ContinuationOutcome::Bounded(bounds) => obj([
            ("kind", Value::str("ConditionalSuppliedModelBounds")),
            ("lower", bounds.lower.to_value()),
            ("upper", bounds.upper.to_value()),
        ]),
        ContinuationOutcome::FallbackRequired(reason) => obj([
            ("kind", Value::str("FallbackRequired")),
            ("reason", fallback(reason)),
        ]),
    };
    obj([
        ("format", Value::str(FORMAT_ID)),
        ("kind", Value::str("ContinuationEvaluation")),
        ("version", Value::Int(1)),
        (
            "method",
            Value::str(
                "all directed grid edges; exact selected-corner min/max widened by reviewed uniform error premise",
            ),
        ),
        (
            "scope",
            Value::str(
                "conditional supplied-model enclosure; external proof, applicability and feasible continuation not authenticated",
            ),
        ),
        ("table", value.table.to_value()),
        ("statement", table.statement.to_value()),
        ("header", header(&table.spec.header)),
        ("axes", axes(&table.spec.axes)),
        ("review", table.review.as_ref().map_or(Value::Null, review)),
        ("checked_edges", Value::Int(table.checked_edges as i128)),
        (
            "query",
            obj([
                ("context", value.query.context.to_value()),
                ("handoff", value.query.handoff.to_value()),
                ("at", value.query.at.to_value()),
                (
                    "values",
                    Value::Array(
                        value
                            .query
                            .values
                            .iter()
                            .map(|(kind, number)| {
                                obj([
                                    ("kind", Value::str(kind.name())),
                                    ("value", number.to_value()),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]),
        ),
        (
            "cell",
            Value::Array(
                value
                    .cell
                    .iter()
                    .map(|axis| {
                        obj([
                            ("kind", Value::str(axis.kind.name())),
                            ("lower_index", Value::Int(axis.lower_index as i128)),
                            ("upper_index", Value::Int(axis.upper_index as i128)),
                            ("lower", axis.lower.to_value()),
                            ("upper", axis.upper.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "corners",
            Value::Array(
                value
                    .corners
                    .iter()
                    .map(|corner| {
                        obj([
                            ("index", Value::Int(corner.index as i128)),
                            ("amount", corner.amount.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("outcome", outcome),
    ])
}
