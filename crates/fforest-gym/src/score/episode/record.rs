use super::*;
use fforest_core::canonical::{self, Canonical, Value, obj};

fn quantity_record(q: &MeasuredQty, registry: &UnitRegistry) -> Result<Value, EpisodeCashError> {
    if q.has_binary64_origin()
        || q.fraction().is_negative()
        || q.measurand().method.as_str().len() > 1024
        || q.measurand().bases.len() > 128
    {
        return Err(invalid(
            109,
            "episode.inventory",
            "terminal quantity has an unadmitted origin or metadata bound",
        ));
    }
    let current = MeasuredQty::from_fraction(
        q.fraction().clone(),
        q.unit(),
        q.measurand().clone(),
        registry,
    )
    .map_err(|_| {
        invalid(
            109,
            "episode.inventory",
            "invalid terminal quantity coordinate",
        )
    })?;
    if current != *q {
        return Err(invalid(
            109,
            "episode.inventory",
            "terminal quantity definition changed",
        ));
    }
    Ok(obj([
        ("unit", q.unit().to_value()),
        ("measurand", q.measurand().to_value()),
        (
            "fraction",
            Value::str(
                q.fraction()
                    .to_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>(),
            ),
        ),
    ]))
}

fn encode(value: &Value) -> Result<Vec<u8>, EpisodeCashError> {
    let bytes = canonical::encode(value)
        .map_err(|_| invalid(218, "episode.encoding", "invalid canonical input"))?;
    if bytes.len() > MAX_EPISODE_RECORD_BYTES {
        return Err(invalid(
            624,
            "episode.encoding",
            "canonical record exceeds ceiling",
        ));
    }
    Ok(bytes)
}
fn digest(domain: &'static str, value: Value) -> Result<Digest32, EpisodeCashError> {
    Ok(Digest32::derive(domain, &encode(&value)?))
}
fn source(value: &ValueSource) -> Value {
    obj([
        ("reference", value.reference.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn key(value: &ActionExpenseKey) -> Value {
    obj([
        ("step", value.step.to_value()),
        (
            "tier",
            Value::str(match value.tier {
                DecisionTier::Company => "Company",
                DecisionTier::Ownership => "Ownership",
                DecisionTier::Stand => "Stand",
            }),
        ),
        ("ordinal", value.ordinal.to_value()),
    ])
}
fn cost(value: &ActionExpense) -> Value {
    obj([
        ("action", key(&value.action)),
        ("at", value.at.to_value()),
        ("amount", value.amount.to_value()),
        ("source", source(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn carry_cost(value: &EpisodeCarryCost) -> Value {
    obj([
        ("from", value.from.to_value()),
        ("to", value.to.to_value()),
        ("amount", value.amount.to_value()),
        ("source", source(&value.source)),
        ("available_at", value.available_at.to_value()),
    ])
}
fn carry(value: &EpisodeCarry<'_>) -> Value {
    match value {
        EpisodeCarry::Excluded {
            source: evidence,
            available_at,
        } => obj([
            ("treatment", Value::str("Excluded")),
            ("source", source(evidence)),
            ("available_at", available_at.to_value()),
        ]),
        EpisodeCarry::Included(rows) => {
            let mut rows: Vec<_> = rows.iter().collect();
            rows.sort_by_key(|r| (r.from, r.to));
            obj([
                ("treatment", Value::str("Included")),
                (
                    "intervals",
                    Value::Array(rows.into_iter().map(carry_cost).collect()),
                ),
            ])
        }
    }
}
pub(super) fn action_expense_id(
    environment: Digest32,
    value: &ActionExpense,
) -> Result<Digest32, EpisodeCashError> {
    digest(
        "FFOREST-SUPPLIED-OPERATING-CASH-1/action-expense",
        obj([
            ("environment", environment.to_value()),
            ("action", key(&value.action)),
        ]),
    )
}
pub(super) fn carry_expense_id(
    environment: Digest32,
    value: &EpisodeCarryCost,
) -> Result<Digest32, EpisodeCashError> {
    digest(
        "FFOREST-SUPPLIED-OPERATING-CASH-1/carry-expense",
        obj([
            ("environment", environment.to_value()),
            ("from", value.from.to_value()),
            ("to", value.to.to_value()),
        ]),
    )
}
/// The same endpoint across candidate/comparator and paired replicates has one
/// coordinate: world, draw, policy and individual cash do not change this rule.
pub(super) fn endpoint(
    value: &OperatingCashEndpoint,
    carry: CarryTreatment,
    horizon: ForestTime,
) -> Result<Digest32, EpisodeCashError> {
    let mut rights = value.rights.clone();
    rights.sort();
    digest(
        "FFOREST-SUPPLIED-OPERATING-CASH-1/endpoint",
        obj([
            (
                "scope",
                Value::str("PartialOperatingCash; all terminal rights unvalued"),
            ),
            ("support", value.basis.cash.support.to_value()),
            ("unit", value.basis.unit.to_value()),
            ("money", value.basis.money.to_value()),
            ("rights", rights.to_value()),
            ("rate", value.rate.to_value()),
            ("rate_source", source(&value.rate_source)),
            ("rate_available_at", value.rate_available_at.to_value()),
            ("source", source(&value.source)),
            ("available_at", value.available_at.to_value()),
            ("horizon", horizon.to_value()),
            (
                "carry",
                Value::str(if carry == CarryTreatment::Included {
                    "Included"
                } else {
                    "Excluded"
                }),
            ),
            ("rounding", value.rounding.to_value()),
        ]),
    )
}
pub(super) fn expenses<S: Clone>(
    request: &OperatingCashRequest<'_, S>,
    endpoint: Digest32,
) -> Result<Digest32, EpisodeCashError> {
    let mut costs: Vec<_> = request.action_expenses.iter().collect();
    costs.sort_by_key(|c| c.action.clone());
    digest(
        "FFOREST-SUPPLIED-OPERATING-CASH-1/expenses",
        obj([
            ("environment", request.environment.binding().to_value()),
            ("trace", request.environment.trace_root().to_value()),
            ("endpoint", endpoint.to_value()),
            ("draw", request.endpoint.draw.to_value()),
            (
                "action_costs",
                Value::Array(costs.into_iter().map(cost).collect()),
            ),
            ("carry", carry(&request.carry)),
            ("available_at", request.report_at.to_value()),
        ]),
    )
}
fn list(value: &TreeListKey) -> Value {
    obj([
        ("realization", value.realization.to_value()),
        ("particle", value.particle.to_value()),
        ("stand", value.stand.to_value()),
    ])
}
fn obligation(value: &PlantByObligation) -> Value {
    obj([
        ("id", value.id.to_value()),
        ("list", list(&value.list)),
        ("created_at", value.created_at.to_value()),
        ("due_at", value.due_at.to_value()),
        ("source", value.source.to_value()),
        (
            "status",
            match value.status {
                crate::env::PlantByStatus::Open => {
                    Value::str("Open; hard requirement remains unpriced")
                }
                crate::env::PlantByStatus::Satisfied { at, planting } => {
                    obj([("at", at.to_value()), ("planting", planting.to_value())])
                }
            },
        ),
    ])
}
fn inventory(
    value: &TerminalInventory,
    registry: &UnitRegistry,
) -> Result<Value, EpisodeCashError> {
    let mut lots = Vec::new();
    for l in &value.unsold_wood {
        lots.push(obj([
            ("lot", l.lot.to_value()),
            ("product", l.product.to_value()),
            ("quantity", quantity_record(&l.quantity, registry)?),
        ]));
    }
    let mut fields = vec![
        ("at", value.at.to_value()),
        ("forest", value.forest.to_value()),
        ("clock", value.clock.to_value()),
        ("custody", value.custody.to_value()),
        (
            "valuation",
            Value::str(
                "Unvalued: inventory and obligations are excluded from the operating endpoint",
            ),
        ),
        (
            "stands",
            Value::Array(
                value
                    .stands
                    .iter()
                    .map(|s| {
                        obj([
                            ("list", list(&s.list)),
                            ("management_age_y", s.management_age_y.to_value()),
                            ("records", (s.records as u64).to_value()),
                            ("trees_per_acre", Value::Float(s.trees_per_acre)),
                            ("basal_area_ft2_ac", Value::Float(s.basal_area_ft2_ac)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("unsold_wood", Value::Array(lots)),
        (
            "uninvoiced_deliveries",
            value.uninvoiced_deliveries.to_value(),
        ),
        (
            "receivables",
            Value::Array(
                value
                    .receivables
                    .iter()
                    .map(|r| {
                        obj([
                            ("contract", r.contract.to_value()),
                            ("invoice", r.invoice.to_value()),
                            ("delivery", r.delivery.to_value()),
                            ("open_principal", r.open_principal.to_value()),
                            ("held", r.held.to_value()),
                            ("due_at", r.due_at.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "regeneration",
            Value::Array(value.regeneration.iter().map(obligation).collect()),
        ),
    ];
    // Preserve the existing canonical records when no customer credit remains.
    if !value.unapplied_advances.is_empty() {
        fields.push((
            "unapplied_advances",
            Value::Array(
                value
                    .unapplied_advances
                    .iter()
                    .map(|advance| {
                        obj([
                            ("contract", advance.contract.to_value()),
                            ("unapplied", advance.unapplied.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ));
    }
    Ok(obj(fields))
}
fn decoded(bytes: &[u8]) -> Result<Value, EpisodeCashError> {
    canonical::decode(bytes)
        .map_err(|_| invalid(218, "episode.record", "invalid checked child record"))
}
pub(super) fn check_replay_extension(
    original: &CashReport,
    later: &CashReport,
    work_limit: u64,
) -> Result<u64, EpisodeCashError> {
    let used = (original.inputs_p8().len() as u64)
        .saturating_add(later.inputs_p8().len() as u64)
        .saturating_mul(2)
        .saturating_add(original.receipts().len() as u64)
        .saturating_add(later.receipts().len() as u64);
    if used > work_limit {
        return Err(invalid(
            242,
            "episode.contract.work",
            "contract ancestry exceeds the remaining replay comparison budget",
        ));
    }
    later.check_replay_extension(original).map_err(|error| {
        invalid(
            error.code().0,
            "episode.contract",
            "later cash replay must retain the original terms, definitions, event prefix and receipts",
        )
    })?;
    Ok(used)
}
pub(super) fn check_continuation_extension(
    original: &CashReport,
    later: &CashReport,
    work_limit: u64,
) -> Result<u64, EpisodeCashError> {
    later
        .check_continuation_extension(original, work_limit)
        .map_err(|error| {
            invalid(
                error.code().0,
                "episode.contract.continuation",
                "continued invoicing and cash must retain original declarations and history with new events strictly after the handoff",
            )
        })
}
pub(super) fn report<S: Clone>(
    report: &OperatingCashReport,
    request: &OperatingCashRequest<'_, S>,
    registry: &UnitRegistry,
) -> Result<Vec<u8>, EpisodeCashError> {
    let mut harvests: Vec<_> = request.harvests.iter().collect();
    harvests.sort_by_key(|h| h.bucking.harvest().source);
    let mut contracts: Vec<_> = request.contracts.iter().collect();
    contracts.sort_by_key(|c| c.cash.contract().clone());
    let mut costs: Vec<_> = request.action_expenses.iter().collect();
    costs.sort_by_key(|c| c.action.clone());
    encode(&obj([
        ("version", 1_u16.to_value()),
        ("determinism", report.determinism().to_value()),
        (
            "scope",
            Value::str(
                "PartialOperatingCash; supplied discovery execution, no complete owner value or promotion",
            ),
        ),
        ("environment", report.environment.to_value()),
        ("policy", report.policy.to_value()),
        ("trace", report.trace.to_value()),
        ("endpoint", report.endpoint.to_value()),
        ("world", request.endpoint.basis.world.to_value()),
        ("draw", request.endpoint.draw.to_value()),
        ("report_at", request.report_at.to_value()),
        (
            "annual_steps",
            request
                .steps
                .iter()
                .map(|s| s.digest())
                .collect::<Vec<_>>()
                .to_value(),
        ),
        (
            "harvests",
            Value::Array(
                harvests
                    .iter()
                    .map(|h| {
                        obj([
                            ("physical_source", h.bucking.harvest().source.to_value()),
                            ("bucking", h.bucking.digest().to_value()),
                            ("ingress", h.ingress.ingress().to_value()),
                            ("occurrence", h.ingress.occurrence().to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "contracts",
            Value::Array(
                contracts
                    .iter()
                    .map(|c| {
                        obj([
                            ("contract", c.cash.contract().to_value()),
                            ("invoicing", c.invoicing.digest().to_value()),
                            ("cash", c.cash.digest().to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "action_costs",
            Value::Array(costs.into_iter().map(cost).collect()),
        ),
        ("carry", carry(&request.carry)),
        ("dcf_inputs", decoded(report.valuation.inputs_p8())?),
        ("dcf", decoded(report.valuation.p8_bytes())?),
        ("operating_lower", report.enclosure.lower.to_value()),
        ("operating_upper", report.enclosure.upper.to_value()),
        (
            "terminal_inventory",
            inventory(&report.inventory, registry)?,
        ),
    ]))
}
