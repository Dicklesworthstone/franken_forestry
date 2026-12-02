use super::*;
use fforest_core::canonical::{Value, obj};

pub(super) fn policy(
    policy: &DeclaredHarvestPolicy,
    rules: &[&DatedHarvestRule],
) -> Result<Vec<u8>, PriceReplayError> {
    bounded(
        &obj([
            ("id", policy.id.to_value()),
            ("declared_at", policy.declared_at.to_value()),
            ("source", source(&policy.source)),
            ("source_available_at", policy.source_available_at.to_value()),
            (
                "rules",
                Value::Array(
                    rules
                        .iter()
                        .map(|r| Ok(obj([("at", r.at.to_value()), ("rule", rule(&r.rule)?)])))
                        .collect::<Result<_, PriceReplayError>>()?,
                ),
            ),
        ]),
        MAX_REPLAY_INPUT_BYTES,
    )
}

fn rule(rule: &HarvestRule) -> Result<Value, PriceReplayError> {
    Ok(match rule {
        HarvestRule::Hold => Value::str("Hold"),
        HarvestRule::Cut => Value::str("Cut"),
        HarvestRule::PriceAtLeast(price) => obj([("PriceAtLeast", price.to_value())]),
        HarvestRule::PriceAtMost(price) => obj([("PriceAtMost", price.to_value())]),
        HarvestRule::OneStep(value) => obj([("OneStep", canonical::decode(&value.p8_bytes()?)?)]),
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn inputs(
    request: &PriceReplayRequest<'_>,
    ctl: &KernelCtl<'_>,
    opportunities: &[&HarvestOpportunity],
    policies: &[Vec<u8>],
    key: PhiloxKey,
    context: &MarketContext<'_>,
    rounding: &Rounding,
    exact_work_limit: u64,
) -> Result<Vec<u8>, PriceReplayError> {
    let econ = request.economics;
    bounded(
        &obj([
            ("method", Value::str("observable-price-policy-replay-v1")),
            (
                "information",
                Value::str(
                    "latest effective released quote only; absent quote holds; threshold ties cut",
                ),
            ),
            (
                "scope",
                Value::str(
                    "author diagnostics; simulated supplied policies, not sealed execution or optimality",
                ),
            ),
            ("process", canonical::decode(request.process.inputs_p8())?),
            (
                "identity",
                canonical::hex_bytes(&request.identity.canonical_bytes()?),
            ),
            ("supplied_kernel_word", request.kernel_word.to_value()),
            // This composed draw key supports author replay without publishing the
            // replicate root supplied to KernelCtl.
            ("draw_key", canonical::hex_bytes(&key.canonical_bytes())),
            (
                "initial_position",
                match request.initial_position {
                    ProcessPosition::Scalar => Value::str("Scalar"),
                    ProcessPosition::Regime(k) => obj([("Regime", k.to_value())]),
                    ProcessPosition::Quarter(q) => obj([("Quarter", q.to_value())]),
                },
            ),
            ("first_counter", request.first_counter.to_value()),
            ("opening", release(request.opening)),
            (
                "releases",
                Value::Array(request.releases.iter().map(|r| release(*r)).collect()),
            ),
            ("process_day_count", request.process_day_count.to_value()),
            ("origin", ctl.now.to_value()),
            ("requested_determinism", ctl.determinism.to_value()),
            (
                "control_budget",
                obj([
                    ("stand_years", ctl.budget.stand_years.to_value()),
                    ("solver_iters", ctl.budget.solver_iters.to_value()),
                ]),
            ),
            ("exact_work_limit", exact_work_limit.to_value()),
            ("rounding", rounding.to_value()),
            ("report_at", request.report_at.to_value()),
            ("world", econ.basis.world.to_value()),
            (
                "cash_basis",
                obj([
                    ("support", econ.basis.cash.support.to_value()),
                    (
                        "per",
                        super::super::record::denominator(&econ.basis.cash.per),
                    ),
                ]),
            ),
            ("currency", econ.basis.unit.to_value()),
            (
                "currency_scale",
                context.currency_units.scale(&econ.basis.unit)?.to_value(),
            ),
            (
                "money_basis",
                context.money_bases.get(econ.basis.money)?.to_value(),
            ),
            ("timber_rights", sorted_rights(&econ.timber_rights)),
            (
                "residual",
                econ.residual.as_ref().map_or(Value::Null, |r| {
                    obj([
                        ("rights", sorted_rights(&r.rights)),
                        ("amount", r.amount.to_value()),
                        ("continuation", r.continuation.to_value()),
                    ])
                }),
            ),
            (
                "carry",
                Value::str(match econ.carry {
                    CarryTreatment::Included => "Included",
                    CarryTreatment::Excluded => "Excluded",
                }),
            ),
            ("economics_source", source(&econ.source)),
            ("economics_available_at", econ.available_at.to_value()),
            ("rate", econ.rate.to_value()),
            ("rate_source", source(&econ.rate_source)),
            ("rate_available_at", econ.rate_available_at.to_value()),
            (
                "opportunities",
                Value::Array(
                    opportunities
                        .iter()
                        .map(|o| {
                            Ok(obj([
                                ("at", o.at.to_value()),
                                ("settlement_at", o.settlement_at.to_value()),
                                (
                                    "yield",
                                    quantity_record(&o.yield_quantity, context.quantities)
                                        .map_err(product_error)?,
                                ),
                                ("cut_cost", o.cut_cost.to_value()),
                                ("hold_cost_at_next_opportunity", o.hold_cost.to_value()),
                            ]))
                        })
                        .collect::<Result<_, PriceReplayError>>()?,
                ),
            ),
            (
                "policies",
                Value::Array(
                    policies
                        .iter()
                        .map(|p| canonical::decode(p))
                        .collect::<Result<_, _>>()?,
                ),
            ),
        ]),
        MAX_REPLAY_INPUT_BYTES,
    )
}

pub(super) fn result(
    result: &PricePolicyReplay,
    context: &MarketContext<'_>,
) -> Result<Vec<u8>, PriceReplayError> {
    let mut policies = Vec::with_capacity(result.policies.len());
    let mut bytes_used = result.input_bytes.len();
    for p in &result.policies {
        let value = obj([
            ("policy", p.policy.to_value()),
            ("declaration", p.declaration.to_value()),
            (
                "generated_cash_source",
                canonical::decode(&p.cash_source_bytes)?,
            ),
            (
                "decisions",
                Value::Array(p.decisions.iter().map(decision).collect()),
            ),
            (
                "settlement",
                obj([
                    ("decision_at", p.settlement.decision_at.to_value()),
                    ("settlement_at", p.settlement.settlement_at.to_value()),
                    ("price_release", release(p.settlement.price_release)),
                    (
                        "exact_computed_price",
                        canonical::hex_bytes(&p.settlement.price.fraction().to_bytes()),
                    ),
                    (
                        "quantity",
                        quantity_record(&p.settlement.quantity, context.quantities)
                            .map_err(product_error)?,
                    ),
                    ("gross", p.settlement.gross.to_value()),
                    ("rounding", p.settlement.gross_rounding.to_value()),
                ]),
            ),
            ("dcf", canonical::decode(p.valuation.p8_bytes())?),
        ]);
        // Bound the aggregate before retaining another policy result.
        bytes_used = bytes_used.saturating_add(canonical::encode(&value)?.len());
        if bytes_used > MAX_REPLAY_RECORD_BYTES {
            return Err(limit("replay policy records exceed their byte bound"));
        }
        policies.push(value);
    }
    bounded(
        &obj([
            ("method", Value::str("observable-price-policy-replay-v1")),
            ("calibration", Value::str("NotCalibrated")),
            (
                "scope",
                Value::str(
                    "author diagnostics; not an observation surface or sealed policy receipt",
                ),
            ),
            ("inputs", result.inputs.to_value()),
            ("input_data", canonical::decode(&result.input_bytes)?),
            ("condition", result.condition.0.to_value()),
            ("scenario_draw", result.draw.to_value()),
            ("path", canonical::decode(&result.path.p8_bytes()?)?),
            ("policies", Value::Array(policies)),
            ("evidence", result.evidence.to_value()),
            ("exact_work_used", result.exact_work_used.to_value()),
            ("control_steps", result.control_steps.to_value()),
        ]),
        MAX_REPLAY_RECORD_BYTES,
    )
}

pub(super) fn cash_source(
    inputs: Digest32,
    path: Digest32,
    policy: Digest32,
) -> Result<Vec<u8>, PriceReplayError> {
    bounded(
        &obj([
            ("method", Value::str("observable-price-policy-replay-v1")),
            ("inputs", inputs.to_value()),
            ("price_path", path.to_value()),
            ("policy_declaration", policy.to_value()),
        ]),
        MAX_REPLAY_INPUT_BYTES,
    )
}

fn decision(d: &HarvestDecision) -> Value {
    obj([
        ("at", d.at.to_value()),
        (
            "action",
            Value::str(match d.action {
                HarvestAction::Hold => "Hold",
                HarvestAction::Cut => "Cut",
            }),
        ),
        (
            "reason",
            Value::str(match d.reason {
                DecisionReason::DeclaredHold => "DeclaredHold",
                DecisionReason::DeclaredCut => "DeclaredCut",
                DecisionReason::NoVisibleQuote => "NoVisibleQuote",
                DecisionReason::ThresholdMet => "ThresholdMet",
                DecisionReason::ThresholdNotMet => "ThresholdNotMet",
            }),
        ),
        (
            "quote",
            d.quote.as_ref().map_or(Value::Null, |q| {
                obj([
                    ("release", release(q.release)),
                    ("price", Value::Float(q.price.major_units())),
                    (
                        "exact_opening_money",
                        q.price
                            .exact_opening_money()
                            .map_or(Value::Null, Canonical::to_value),
                    ),
                ])
            }),
        ),
    ])
}
fn source(s: &ValueSource) -> Value {
    obj([
        ("reference", s.reference.digest.to_value()),
        ("class", s.class.to_value()),
    ])
}
fn release(r: PriceRelease) -> Value {
    obj([
        ("effective_at", r.effective_at.to_value()),
        ("available_at", r.available_at.to_value()),
        ("source", r.source.digest.to_value()),
    ])
}
fn sorted_rights(rights: &[RightsBundleRef]) -> Value {
    let mut rights = rights.to_vec();
    rights.sort_unstable();
    rights.to_value()
}
fn bounded(value: &Value, bound: usize) -> Result<Vec<u8>, PriceReplayError> {
    let bytes = canonical::encode(value)?;
    if bytes.len() > bound {
        return Err(limit("canonical replay record exceeds its byte bound"));
    }
    Ok(bytes)
}
