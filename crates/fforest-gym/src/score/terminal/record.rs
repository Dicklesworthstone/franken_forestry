use super::*;
use fforest_core::canonical::{self, Canonical, Value, obj};

fn encode(value: Value) -> Result<Vec<u8>, TerminalError> {
    let bytes = canonical::encode(&value)
        .map_err(|_| invalid(218, "terminal.record", "canonical encoding failed"))?;
    if bytes.len() > MAX_TERMINAL_RECORD_BYTES {
        return Err(invalid(
            624,
            "terminal.record",
            "record exceeds its byte ceiling",
        ));
    }
    Ok(bytes)
}
fn digest(kind: &'static str, value: Value) -> Result<Digest32, TerminalError> {
    Ok(Digest32::derive(
        "FMT-CAPPROG-1",
        &encode(obj([
            ("format", Value::str("FMT-CAPPROG-1")),
            ("version", 1u16.to_value()),
            ("kind", Value::str(kind)),
            ("payload", value),
        ]))?,
    ))
}
fn source(value: &ValueSource) -> Value {
    obj([
        ("reference", value.reference.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn list(value: &TreeListKey) -> Value {
    obj([
        ("realization", value.realization.to_value()),
        ("particle", value.particle.to_value()),
        ("stand", value.stand.to_value()),
    ])
}
fn embedded(bytes: &[u8]) -> Result<Value, TerminalError> {
    canonical::decode(bytes).map_err(|_| invalid(218, "terminal.record", "invalid child record"))
}
fn bounds(value: &ScoreEnclosure) -> Value {
    obj([
        ("lower", value.lower.to_value()),
        ("upper", value.upper.to_value()),
    ])
}
fn discount_record(value: &DiscountOutcome) -> Value {
    obj([
        ("amount", value.amount.to_value()),
        ("proof", value.record.to_value()),
    ])
}
fn interval(value: &Option<DiscountedInterval>) -> Value {
    value.as_ref().map_or(Value::Null, |value| {
        obj([
            ("bounds", bounds(&value.enclosure)),
            ("lower", discount_record(&value.lower)),
            ("upper", discount_record(&value.upper)),
        ])
    })
}
fn accounting(value: &RegenerationAccounting) -> Value {
    match value {
        RegenerationAccounting::InOperatingCash {
            planted_at,
            planting,
        } => obj([
            ("kind", Value::str("InOperatingCash")),
            ("planted_at", planted_at.to_value()),
            ("planting", planting.to_value()),
        ]),
        RegenerationAccounting::Carried { provision } => obj([
            ("kind", Value::str("CarriedFuturePlantingCost")),
            ("provision", provision.to_value()),
        ]),
        RegenerationAccounting::MissingCost { due_at } => obj([
            ("kind", Value::str("MissingCost")),
            ("due_at", due_at.to_value()),
        ]),
    }
}
fn incomplete(value: &IncompleteValue) -> Value {
    match value {
        IncompleteValue::Continuation { list: key } => obj([
            ("kind", Value::str("ContinuationFallbackRequired")),
            ("list", list(key)),
        ]),
        IncompleteValue::UnrepresentableStock { list: key } => obj([
            ("kind", Value::str("UnrepresentableStock")),
            ("list", list(key)),
        ]),
        IncompleteValue::UnsupportedSpecies { list: key, species } => obj([
            ("kind", Value::str("UnsupportedSpecies")),
            ("list", list(key)),
            ("species", species.to_value()),
        ]),
        IncompleteValue::MissingRegenerationCost { obligation } => obj([
            ("kind", Value::str("MissingRegenerationCost")),
            ("obligation", obligation.to_value()),
        ]),
        IncompleteValue::UnsoldWood { lots } => obj([
            ("kind", Value::str("UnvaluedWood")),
            ("count", (*lots as u64).to_value()),
        ]),
        IncompleteValue::UninvoicedDeliveries { deliveries } => obj([
            ("kind", Value::str("UnvaluedUninvoicedDeliveries")),
            ("count", (*deliveries as u64).to_value()),
        ]),
        IncompleteValue::Receivables { invoices } => obj([
            ("kind", Value::str("UnvaluedReceivables")),
            ("count", (*invoices as u64).to_value()),
        ]),
        IncompleteValue::UnappliedAdvances { contracts } => obj([
            ("kind", Value::str("UnvaluedAdvanceObligations")),
            ("count", (*contracts as u64).to_value()),
        ]),
        IncompleteValue::PendingReservations { reservations } => obj([
            ("kind", Value::str("UnvaluedCapacityCommitments")),
            ("count", (*reservations as u64).to_value()),
        ]),
        IncompleteValue::HarvestResourceWindows { windows } => obj([
            ("kind", Value::str("UnvaluedHarvestResourceWindows")),
            ("count", (*windows as u64).to_value()),
        ]),
        IncompleteValue::MissingHarvestResourceContinuation { resources } => obj([
            ("kind", Value::str("MissingHarvestResourceContinuation")),
            ("count", (*resources as u64).to_value()),
        ]),
    }
}

pub(super) fn frozen(value: &FrozenEpisodeValuation) -> Result<Vec<u8>, TerminalError> {
    let endpoint = &value.endpoint;
    let mut stands = Vec::new();
    for stand in &value.stands {
        stands.push(obj([
            ("list", list(&stand.list)),
            ("supported_species", stand.supported_species.to_value()),
            (
                "physical_context",
                obj([
                    ("world", stand.physical_context.world.to_value()),
                    ("landbase", stand.physical_context.landbase.to_value()),
                    ("calendar", stand.physical_context.calendar.to_value()),
                    ("from", stand.physical_context.from.to_value()),
                    ("list", list(&stand.physical_context.list)),
                ]),
            ),
            ("rights", stand.rights.to_value()),
            ("table", stand.table.digest().to_value()),
            ("table_record", embedded(stand.table.p8_bytes())?),
            (
                "regeneration",
                stand
                    .regeneration_cost
                    .as_ref()
                    .map_or(Value::Null, |cost| {
                        obj([
                            ("amount", cost.amount.to_value()),
                            ("source", source(&cost.source)),
                            ("known_at", cost.known_at.to_value()),
                        ])
                    }),
            ),
        ]));
    }
    encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1u16.to_value()),
        ("kind", Value::str("SuppliedEpisodeValuation")),
        (
            "scope",
            Value::str(
                "Supplied forest continuation; open handoff obligation costs excluded from every table",
            ),
        ),
        ("world", endpoint.basis.world.to_value()),
        ("support", endpoint.basis.cash.support.to_value()),
        ("unit", endpoint.basis.unit.to_value()),
        ("basis", endpoint.basis.money.to_value()),
        ("draw", endpoint.draw.to_value()),
        ("rights", endpoint.rights.to_value()),
        ("rate", endpoint.rate.to_value()),
        ("rate_source", source(&endpoint.rate_source)),
        ("rate_available_at", endpoint.rate_available_at.to_value()),
        ("endpoint_source", source(&endpoint.source)),
        ("endpoint_available_at", endpoint.available_at.to_value()),
        ("rounding", endpoint.rounding.to_value()),
        (
            "carry",
            Value::str(match value.carry {
                CarryTreatment::Included => "Included",
                CarryTreatment::Excluded => "Excluded",
            }),
        ),
        ("source", source(&value.source)),
        ("known_at", value.known_at.to_value()),
        ("stands", Value::Array(stands)),
    ]))
}

pub(super) fn handoff(
    operating: &OperatingCashReport,
    stand: &TreeListKey,
) -> Result<Digest32, TerminalError> {
    let inventory = operating.terminal_inventory();
    digest(
        "EpisodeValueHandoff",
        obj([
            ("environment", operating.environment().to_value()),
            ("trace", operating.trace_root().to_value()),
            ("at", inventory.at.to_value()),
            ("forest", inventory.forest.to_value()),
            ("clock", inventory.clock.to_value()),
            ("custody", inventory.custody.to_value()),
            ("stand", list(stand)),
        ]),
    )
}
pub(super) fn physical_context(
    context: &StepContext,
    species: &[u16],
) -> Result<Digest32, TerminalError> {
    digest(
        "StandContinuationContext",
        obj([
            ("world", context.world.to_value()),
            ("landbase", context.landbase.to_value()),
            ("calendar", context.calendar.to_value()),
            ("list", list(&context.list)),
            ("supported_species", species.to_vec().to_value()),
        ]),
    )
}
pub(super) fn provision(
    frozen: Digest32,
    trace: Digest32,
    stand: &TreeListKey,
    obligations: &[Digest32],
    due_at: ForestTime,
) -> Result<Digest32, TerminalError> {
    digest(
        "EpisodeRegenerationProvision",
        obj([
            ("frozen", frozen.to_value()),
            ("trace", trace.to_value()),
            ("list", list(stand)),
            ("obligations", obligations.to_vec().to_value()),
            ("due_at", due_at.to_value()),
        ]),
    )
}
pub(super) fn rule(frozen: Digest32, operating: Digest32) -> Result<Digest32, TerminalError> {
    digest(
        "EpisodeValueCoordinate",
        obj([
            ("frozen", frozen.to_value()),
            ("operating", operating.to_value()),
        ]),
    )
}
pub(super) fn report(value: &EpisodeValueReport) -> Result<Vec<u8>, TerminalError> {
    let mut stands = Vec::new();
    for stand in &value.stands {
        stands.push(obj([
            ("list", list(&stand.list)),
            ("live_species", stand.live_species.to_value()),
            (
                "continuation",
                match &stand.query {
                    Some(report) => embedded(report.p8_bytes())?,
                    None => Value::Null,
                },
            ),
        ]));
    }
    encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1u16.to_value()),
        ("kind", Value::str("SuppliedEpisodeValue")),
        (
            "scope",
            Value::str(
                "Supplied model bounds; no calibrated continuation, feasibility admission, sealing or promotion",
            ),
        ),
        ("frozen", value.frozen.to_value()),
        ("operating", value.operating.digest().to_value()),
        ("operating_record", embedded(value.operating.p8_bytes())?),
        ("determinism", EPISODE_DETERMINISM.to_value()),
        ("valuation_rule", value.coordinate.valuation_rule.to_value()),
        ("stands", Value::Array(stands)),
        (
            "obligations",
            Value::Array(
                value
                    .obligations
                    .iter()
                    .map(|obligation| {
                        obj([
                            ("id", obligation.obligation.to_value()),
                            ("list", list(&obligation.list)),
                            ("due_at", obligation.due_at.to_value()),
                            ("accounting", accounting(&obligation.accounting)),
                            (
                                "hard_requirement_outstanding",
                                obligation.outstanding.to_value(),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "provisions",
            Value::Array(
                value
                    .provisions
                    .iter()
                    .map(|provision| {
                        obj([
                            ("id", provision.id.to_value()),
                            ("list", list(&provision.list)),
                            ("obligations", provision.obligations.to_value()),
                            ("due_at", provision.due_at.to_value()),
                            ("amount", provision.amount.to_value()),
                            ("source", source(&provision.source)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "incomplete",
            Value::Array(value.incomplete.iter().map(incomplete).collect()),
        ),
        ("pv_cash", bounds(value.operating.operating_enclosure())),
        ("pv_mark", interval(&value.mark)),
        ("pv_known_liabilities", bounds(&value.liability_enclosure)),
        ("liability_proof", discount_record(&value.liabilities)),
        ("total", interval(&value.total)),
        (
            "remaining_solver_iters",
            value.remaining.solver_iters.to_value(),
        ),
        (
            "remaining_stand_years",
            value.remaining.stand_years.to_value(),
        ),
    ]))
}
