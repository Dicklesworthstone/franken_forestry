//! Canonical diagnostic lineage in the existing registered gym family.
use super::*;
use fforest_core::canonical::{self, Canonical, Value, obj};

fn encode(kind: &'static str, payload: Value) -> Result<Vec<u8>, ContinuationError> {
    let bytes = canonical::encode(&obj([
        ("format", Value::str("FMT-GYMTRACE-1")),
        ("version", 1_u16.to_value()),
        ("kind", Value::str(kind)),
        ("payload", payload),
    ]))
    .map_err(|_| invalid(218, "continuation.record", "canonical record encoding"))?;
    if bytes.len() > MAX_CONTINUATION_RECORD_BYTES {
        return Err(invalid(
            624,
            "continuation.record",
            "continuation record byte ceiling",
        ));
    }
    Ok(bytes)
}
pub(super) fn digest(bytes: &[u8]) -> Digest32 {
    Digest32::derive("FMT-GYMTRACE-1", bytes)
}
fn boundary(value: GrowthBoundary) -> Value {
    obj([("at", value.at.to_value()), ("on", value.on.to_value())])
}
fn limits(value: EnvLimits) -> Value {
    obj([
        ("stands", (value.max_stands as u64).to_value()),
        ("records", (value.max_records as u64).to_value()),
        ("actions", (value.max_actions as u64).to_value()),
        ("obligations", (value.max_obligations as u64).to_value()),
        ("epochs", value.max_epochs.to_value()),
        ("step_bytes", (value.max_step_bytes as u64).to_value()),
    ])
}
pub(super) fn recipe(value: &FrozenContinuation) -> Result<Digest32, ContinuationError> {
    let mut fields = vec![
        ("source", value.spec.source.to_value()),
        ("available_at", value.spec.available_at.to_value()),
        ("parent_opening", boundary(value.opening)),
        ("from", boundary(value.from)),
        ("horizon", boundary(value.spec.horizon)),
        ("reference_policy", value.reference_policy.to_value()),
        (
            "mode",
            Value::str(match value.mode {
                EnvMode::Discovery => "Discovery",
                EnvMode::Evaluation => "Evaluation",
            }),
        ),
        ("limits", limits(value.limits)),
        (
            "commercial_terms",
            value.commerce.as_ref().map(|b| b.binding()).to_value(),
        ),
    ];
    if let Some(resources) = value.harvest_resources {
        fields.push(("harvest_resource_terms", resources.to_value()));
    }
    Ok(digest(&encode("SuppliedContinuationRecipe", obj(fields))?))
}
pub(super) fn plan(value: &FrozenContinuation) -> Result<Vec<u8>, ContinuationError> {
    let mut fields = vec![
        ("parent_environment", value.parent.to_value()),
        ("recipe", value.recipe.to_value()),
        ("source", value.spec.source.to_value()),
        ("available_at", value.spec.available_at.to_value()),
        ("parent_opening", boundary(value.opening)),
        ("handoff", boundary(value.from)),
        ("horizon", boundary(value.spec.horizon)),
        ("reference_policy", value.reference_policy.to_value()),
        (
            "commercial_terms",
            value.commerce.as_ref().map(|b| b.binding()).to_value(),
        ),
    ];
    if let Some(resources) = value.harvest_resources {
        fields.push(("harvest_resource_terms", resources.to_value()));
    }
    encode("SuppliedFrozenContinuation", obj(fields))
}
pub(super) fn anchor<S: Clone>(
    plan: &FrozenContinuation,
    parent: &AnnualEnvironment<S>,
    snapshot: Digest32,
) -> Result<Digest32, ContinuationError> {
    Ok(digest(&encode(
        "SuppliedContinuationOrigin",
        obj([
            ("plan", plan.digest.to_value()),
            ("parent_environment", parent.binding().to_value()),
            ("parent_policy", parent.policy_identity().to_value()),
            ("parent_trace", parent.trace_root().to_value()),
            ("parent_snapshot", snapshot.to_value()),
            ("at", boundary(parent.boundary())),
        ]),
    )?))
}
pub(super) fn handoff(value: &ContinuationHandoff) -> Result<Vec<u8>, ContinuationError> {
    let mut fields = vec![
        (
            "scope",
            Value::str(
                "Actual supplied handoff; reference execution, not a sealed continuation admission",
            ),
        ),
        ("plan", value.plan.to_value()),
        ("recipe", value.recipe.to_value()),
        ("parent_environment", value.parent_binding.to_value()),
        ("parent_policy", value.parent_policy.to_value()),
        ("parent_trace", value.parent_trace.to_value()),
        ("parent_snapshot", value.parent_snapshot.to_value()),
        ("parent_opening", boundary(value.parent_opening)),
        ("at", boundary(value.boundary)),
        ("child_environment", value.child_binding.to_value()),
        ("child_opening", value.child_opening.to_value()),
        ("reference_policy", value.reference_policy.to_value()),
        ("horizon", boundary(value.horizon)),
        ("available_at", value.available_at.to_value()),
        ("inherited_commerce", value.inherited_commerce.to_value()),
        ("child_commerce", value.child_commerce.to_value()),
        // These occurrences remain available as typed immutable evidence.
        // Their complete contents are committed by the actual parent
        // snapshot/book; the child opening commits the inherited copies.
        (
            "inherited_credit_count",
            (value.inherited_credits.len() as u64).to_value(),
        ),
        (
            "inherited_obligation_count",
            (value.inherited_obligations.len() as u64).to_value(),
        ),
    ];
    if let Some(resources) = value.inherited_harvest_resources {
        fields.push(("inherited_harvest_resources", resources.to_value()));
    }
    encode("SuppliedContinuationHandoff", obj(fields))
}
