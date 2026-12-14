use super::bounded::*;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::Digest32,
    math::RationalBounds,
    money::wide::WideFrac,
};

pub(super) fn fraction(value: &WideFrac) -> Value {
    Value::str(
        value
            .to_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
    )
}
fn interval(value: &RationalBounds) -> Value {
    obj([
        ("lower", fraction(&value.lower)),
        ("upper", fraction(&value.upper)),
    ])
}
pub(super) fn score(value: &ScoreEnclosure) -> Value {
    obj([
        ("lower", value.lower.to_value()),
        ("upper", value.upper.to_value()),
    ])
}
fn normalization(value: ScoreNormalization) -> &'static str {
    match value {
        ScoreNormalization::PortfolioTotal => "PortfolioTotal",
        ScoreNormalization::PerAcre => "PerAcre",
        ScoreNormalization::PerFullyDilutedShare => "PerFullyDilutedShare",
    }
}
pub(super) fn coordinate(value: &ScoreCoordinate) -> Value {
    obj([
        ("unit", value.unit.to_value()),
        ("scale", Value::Int(value.scale.into())),
        ("basis", value.basis.to_value()),
        (
            "normalization",
            Value::str(normalization(value.normalization)),
        ),
        ("support", value.support.to_value()),
        ("valuation_at", value.valuation_at.to_value()),
        ("valuation_rule", value.valuation_rule.to_value()),
    ])
}
fn statement(spec: &BoundedMeanSpec) -> Value {
    obj([
        ("method", Value::str("bounded-mean-1")),
        (
            "premise",
            Value::str("fixed-n conditional independent frozen-law raw paired cluster scores"),
        ),
        ("task", spec.task.to_value()),
        ("candidate", spec.candidate.to_value()),
        ("condition", spec.condition.to_value()),
        ("comparator", spec.comparator.to_value()),
        ("scorer", spec.scorer.to_value()),
        ("generator", spec.generator.to_value()),
        (
            "pre_admission_history",
            spec.pre_admission_history.to_value(),
        ),
        ("frozen_at", spec.frozen_at.to_value()),
        ("coordinate", coordinate(&spec.coordinate)),
        ("inclusive_support", score(&spec.support)),
        ("threshold", spec.threshold.to_value()),
        ("clusters", Value::Int(spec.clusters.into())),
    ])
}
pub(super) fn encode(value: Value) -> Result<Vec<u8>, BoundedError> {
    let bytes = canonical::encode(&value)
        .map_err(|_| invalid(218, "score.record", "canonical encoding failed"))?;
    if bytes.len() > MAX_COMPARISON_RECORD_BYTES {
        return Err(invalid(
            624,
            "score.record",
            "canonical record exceeds resource bound",
        ));
    }
    Ok(bytes)
}
pub(super) fn statement_digest(spec: &BoundedMeanSpec) -> Result<Digest32, BoundedError> {
    if [
        &spec.coordinate.unit,
        &spec.support.lower.unit,
        &spec.support.upper.unit,
        &spec.threshold.unit,
    ]
    .iter()
    .any(|unit| unit.code.len() > 32)
    {
        return Err(invalid(
            628,
            "score.coordinate",
            "accounting unit name exceeds bound",
        ));
    }
    Ok(Digest32::derive(
        "FFOREST-BOUNDED-MEAN-1/statement",
        &encode(statement(spec))?,
    ))
}
fn allocation(value: &AlphaSpending) -> Value {
    obj([
        ("ledger", value.ledger.to_value()),
        ("total", value.total.to_value()),
        ("index", Value::Int(value.index.into())),
    ])
}
fn radius_proof(proof: &RadiusProof) -> Value {
    match proof {
        RadiusProof::ProvedSingleton => Value::str("ProvedSingleton"),
        RadiusProof::Outward {
            precision_bits,
            log_inverse_alpha,
            square_root,
        } => obj([
            ("precision_bits", Value::Int((*precision_bits).into())),
            ("log_inverse_alpha", interval(log_inverse_alpha)),
            ("square_root", interval(square_root)),
        ]),
    }
}
fn design_value(design: &BoundedMean) -> Value {
    obj([
        ("statement", statement(&design.spec)),
        ("review_statement", design.review.statement.to_value()),
        ("review_artifact", design.review.artifact.to_value()),
        ("allocation", allocation(&design.allocation)),
        ("one_sided_alpha", fraction(&design.alpha)),
        ("radius_minor_units", fraction(&design.radius)),
        ("radius_proof", radius_proof(&design.proof)),
        ("admission_work", Value::Int(design.admission_work.into())),
    ])
}
pub(super) fn design(design: &BoundedMean) -> Result<Vec<u8>, BoundedError> {
    encode(design_value(design))
}
pub(super) fn decision(value: &BoundedDecision) -> Value {
    match value {
        BoundedDecision::ClearsThreshold => Value::str("ClearsThreshold"),
        BoundedDecision::BelowThreshold => Value::str("BelowThreshold"),
        BoundedDecision::Inconclusive => Value::str("Inconclusive"),
        BoundedDecision::PremiseBreach { kind, ordinal } => obj([
            ("kind", Value::str(format!("{kind:?}"))),
            (
                "ordinal",
                ordinal.map_or(Value::Null, |n| Value::Int(n.into())),
            ),
        ]),
    }
}
pub(super) fn report(
    report: &BoundedMeanReport,
    clusters: Option<&[&PairedCluster]>,
) -> Result<Vec<u8>, BoundedError> {
    encode(obj([
        ("method", Value::str("bounded-mean-1")),
        (
            "scope",
            Value::str("conditional numerical comparison; no promotion or sealed receipt"),
        ),
        ("design", report.design.digest.to_value()),
        ("design_record", design_value(&report.design)),
        ("decision", decision(&report.decision)),
        (
            "bounds_minor_units",
            report.bounds.as_ref().map_or(Value::Null, |b| {
                obj([
                    ("mean_lower", fraction(&b.mean_lower)),
                    ("mean_upper", fraction(&b.mean_upper)),
                    ("lower", fraction(&b.lower)),
                    ("upper", fraction(&b.upper)),
                ])
            }),
        ),
        ("at", report.at.to_value()),
        ("observed_clusters", Value::Int(report.observed as i128)),
        ("arithmetic_work", Value::Int(report.work_used.into())),
        // Invalid premises yield no numeric result or claimed complete input audit.
        (
            "valid_cluster_inputs",
            clusters.map_or(Value::Null, |rows| {
                Value::Array(
                    rows.iter()
                        .map(|r| {
                            obj([
                                ("ordinal", Value::Int(r.ordinal.into())),
                                ("cluster", r.cluster.to_value()),
                                ("design", r.design.to_value()),
                                ("available_at", r.available_at.to_value()),
                                ("score", score(&r.score)),
                            ])
                        })
                        .collect(),
                )
            }),
        ),
    ]))
}
