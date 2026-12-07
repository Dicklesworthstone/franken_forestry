use super::*;
use crate::env::requirements::RequirementKind;

fn encode(value: Value) -> Result<Vec<u8>, TerminalError> {
    let bytes = canonical::encode(&value)
        .map_err(|_| invalid(218, "continued.record", "canonical encoding failed"))?;
    if bytes.len() > MAX_CONTINUED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "continued.record",
            "record exceeds byte ceiling",
        ));
    }
    Ok(bytes)
}

pub(super) fn digest(kind: &'static str, payload: Value) -> Result<Digest32, TerminalError> {
    let bytes = encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1_u16.to_value()),
        ("kind", Value::str(kind)),
        ("payload", payload),
    ]))?;
    Ok(Digest32::derive("FMT-CAPPROG-1", &bytes))
}

fn reason(value: &RequirementReason) -> Value {
    match value {
        RequirementReason::MissingAdjacency => Value::str("MissingAdjacency"),
        RequirementReason::MissingOpeningHistory => Value::str("MissingOpeningHistory"),
        RequirementReason::IncompleteOpeningHistory => Value::str("IncompleteOpeningHistory"),
        RequirementReason::AdjacentCut { neighbour, year } => obj([
            ("kind", Value::str("AdjacentCut")),
            ("neighbour", neighbour.to_value()),
            ("year", year.to_value()),
        ]),
        RequirementReason::AnnualLimitExceeded { cuts, limit } => obj([
            ("kind", Value::str("AnnualLimitExceeded")),
            ("cuts", cuts.to_value()),
            ("limit", limit.to_value()),
        ]),
        RequirementReason::MissingRetentionRule => Value::str("MissingRetentionRule"),
        RequirementReason::ResidualBelowMinimum => Value::str("ResidualBelowMinimum"),
        RequirementReason::MissingReforestationRule => Value::str("MissingReforestationRule"),
        RequirementReason::MissingEnforcedPlantBy => Value::str("MissingEnforcedPlantBy"),
        RequirementReason::PlantingDueBeforeNextDecision => {
            Value::str("PlantingDueBeforeNextDecision")
        }
        RequirementReason::OutstandingPlanting { obligation, due_at } => obj([
            ("kind", Value::str("OutstandingPlanting")),
            ("obligation", obligation.to_value()),
            ("due_at", due_at.to_value()),
        ]),
        RequirementReason::OverduePlanting { obligation, due_at } => obj([
            ("kind", Value::str("OverduePlanting")),
            ("obligation", obligation.to_value()),
            ("due_at", due_at.to_value()),
        ]),
    }
}

fn finding(value: &RequirementFinding) -> Value {
    obj([
        (
            "kind",
            Value::str(match value.kind {
                RequirementKind::GreenUp => "GreenUp",
                RequirementKind::AnnualClearcutLimit => "AnnualClearcutLimit",
                RequirementKind::ResidualBasalArea => "ResidualBasalArea",
                RequirementKind::Reforestation => "Reforestation",
            }),
        ),
        ("stand", value.stand.to_value()),
        (
            "action",
            value.action.as_ref().map_or(Value::Null, |action| {
                obj([
                    (
                        "tier",
                        Value::str(match action.tier {
                            crate::wire::DecisionTier::Company => "Company",
                            crate::wire::DecisionTier::Ownership => "Ownership",
                            crate::wire::DecisionTier::Stand => "Stand",
                        }),
                    ),
                    ("ordinal", action.ordinal.to_value()),
                ])
            }),
        ),
        (
            "status",
            match &value.status {
                RequirementStatus::Compliant => Value::str("Compliant"),
                RequirementStatus::NonCompliant { code, reason: why } => obj([
                    ("kind", Value::str("NonCompliant")),
                    ("code", code.0.to_value()),
                    ("reason", reason(why)),
                ]),
                RequirementStatus::Indeterminate { reason: why } => obj([
                    ("kind", Value::str("Indeterminate")),
                    ("reason", reason(why)),
                ]),
            },
        ),
        ("blocks_step", value.blocks_step.to_value()),
    ])
}

fn audit(value: &RequirementAudit) -> Value {
    obj([
        ("environment", value.environment().to_value()),
        ("trace", value.trace_root().to_value()),
        ("at", value.at().at.to_value()),
        ("on", value.at().on.to_value()),
        ("history", value.history().to_vec().to_value()),
        ("compliant", value.is_compliant().to_value()),
        (
            "findings",
            Value::Array(value.findings().iter().map(finding).collect()),
        ),
    ])
}

fn discount(value: &DiscountOutcome) -> Value {
    obj([
        ("amount", value.amount.to_value()),
        ("proof", value.record.to_value()),
    ])
}

fn interval(value: &DiscountedInterval) -> Value {
    obj([
        ("lower", value.enclosure().lower.to_value()),
        ("upper", value.enclosure().upper.to_value()),
        ("lower_discount", discount(value.lower_proof())),
        ("upper_discount", discount(value.upper_proof())),
    ])
}

pub(super) fn report(value: &ContinuedEpisodeValue) -> Result<Vec<u8>, TerminalError> {
    encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1_u16.to_value()),
        ("kind", Value::str("SuppliedContinuedEpisodeValue")),
        (
            "scope",
            Value::str(
                "Actual inherited-state reference-policy tail and supplied final bounds; no optimal bound, calibrated forestry, sealed admission or promotion",
            ),
        ),
        (
            "source",
            obj([
                ("operating_cash", value.source.digest().to_value()),
                ("environment", value.source.environment().to_value()),
                ("policy", value.source.policy().to_value()),
                ("trace", value.source.trace_root().to_value()),
                (
                    "handoff_at",
                    value.source.terminal_inventory().at.to_value(),
                ),
            ]),
        ),
        (
            "tail",
            obj([
                ("value", value.tail.digest().to_value()),
                ("operating_cash", value.tail.operating().digest().to_value()),
                (
                    "environment",
                    value.tail.operating().environment().to_value(),
                ),
                ("trace", value.tail.operating().trace_root().to_value()),
                (
                    "at",
                    value.tail.operating().terminal_inventory().at.to_value(),
                ),
                ("complete", value.tail.total().is_some().to_value()),
            ]),
        ),
        ("handoff", value.handoff.to_value()),
        ("plan", value.plan.to_value()),
        ("recipe", value.recipe.to_value()),
        ("dynamics", value.dynamics.to_value()),
        ("reference_policy", value.reference_policy.to_value()),
        ("valuation_rule", value.coordinate.valuation_rule.to_value()),
        ("valuation_at", value.coordinate.valuation_at.to_value()),
        ("unit", value.coordinate.unit.to_value()),
        ("scale", value.coordinate.scale.to_value()),
        ("basis", value.coordinate.basis.to_value()),
        ("support", value.coordinate.support.to_value()),
        (
            "cash",
            obj([
                ("discount", discount(&value.cash)),
                ("lower", value.cash_enclosure.lower.to_value()),
                ("upper", value.cash_enclosure.upper.to_value()),
            ]),
        ),
        ("total", value.total.as_ref().map_or(Value::Null, interval)),
        (
            "requirements",
            value
                .requirements
                .as_ref()
                .map_or(Value::Null, |requirements| {
                    obj([
                        ("derivation", requirements.derivation.to_value()),
                        ("source", audit(&requirements.source)),
                        ("tail", audit(&requirements.tail)),
                        (
                            "resolved_source_obligations",
                            requirements.resolved_source_obligations.to_value(),
                        ),
                        (
                            "unresolved_source_findings",
                            Value::Array(
                                requirements
                                    .unresolved_source_findings
                                    .iter()
                                    .map(finding)
                                    .collect(),
                            ),
                        ),
                        ("compliant", requirements.is_compliant().to_value()),
                    ])
                }),
        ),
        (
            "compliant_total",
            value.compliant_total().is_some().to_value(),
        ),
        (
            "remaining",
            obj([
                ("stand_years", value.remaining.stand_years.to_value()),
                ("solver_iters", value.remaining.solver_iters.to_value()),
            ]),
        ),
    ]))
}
