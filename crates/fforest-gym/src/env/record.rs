//! Supplied annual identities and a bounded opening-observation commitment.
//! Annual step receipts are not the persisted FMT-GYMTRACE-1 format.
use super::*;
use crate::wire::*;
use fforest_core::canonical::{self, Canonical, Value, obj};

fn digest(domain: &'static str, value: &Value) -> Result<Digest32, canonical::Error> {
    canonical::encode(value).map(|bytes| Digest32::derive(domain, &bytes))
}
pub(super) fn tier(value: DecisionTier) -> Value {
    Value::str(match value {
        DecisionTier::Company => "Company",
        DecisionTier::Ownership => "Ownership",
        DecisionTier::Stand => "Stand",
    })
}
fn scalar(value: &Scalar) -> Value {
    let (kind, value) = match value {
        Scalar::Bool(v) => ("Bool", v.to_value()),
        Scalar::Ratio(v) => ("Ratio", v.to_value()),
        Scalar::Money(v) => ("Money", v.to_value()),
        Scalar::Qty(v) => ("Qty", v.to_value()),
        Scalar::Id(v) => ("Id", v.to_value()),
    };
    obj([("kind", Value::str(kind)), ("value", value)])
}
fn frame(frame: &ActorFrame) -> Value {
    let mut observations: Vec<_> = frame.observations.iter().collect();
    observations.sort_by(|a, b| a.channel.cmp(&b.channel));
    obj([
        ("at", frame.at.to_value()),
        (
            "rung",
            Value::str(match frame.rung {
                Rung::StandTable => "StandTable",
                Rung::TreeList => "TreeList",
            }),
        ),
        (
            "observations",
            Value::Array(
                observations
                    .iter()
                    .map(|o| {
                        obj([
                            ("channel", o.channel.0.to_value()),
                            ("claim", o.claim.to_value()),
                            ("available_at", o.available_at.to_value()),
                            ("value", o.value.as_ref().map_or(Value::Null, scalar)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}
pub(super) fn opening_observation(value: &ActorFrame) -> Result<Digest32, canonical::Error> {
    digest(
        "FMT-GYMTRACE-1",
        &obj([
            ("format", Value::str("FMT-GYMTRACE-1")),
            ("version", 1_u16.to_value()),
            ("kind", Value::str("SuppliedOpeningObservation")),
            ("observation", frame(value)),
        ]),
    )
}
pub(super) fn list(key: &TreeListKey) -> Value {
    obj([
        ("realization", key.realization.to_value()),
        ("particle", key.particle.to_value()),
        ("stand", key.stand.to_value()),
    ])
}
fn boundary(value: GrowthBoundary) -> Value {
    obj([("at", value.at.to_value()), ("on", value.on.to_value())])
}
fn end(value: Option<EndKind>) -> Value {
    match value {
        None => Value::Null,
        Some(EndKind::ExternalTruncation) => Value::str("ExternalTruncation"),
        Some(EndKind::AbsorbingEnd) => Value::str("AbsorbingEnd"),
    }
}
fn waste(value: WastePolicy) -> &'static str {
    match value {
        WastePolicy::LeaveOnSite => "LeaveOnSite",
        WastePolicy::LopAndScatter => "LopAndScatter",
        WastePolicy::PileAndBurn => "PileAndBurn",
        WastePolicy::BiomassChip => "BiomassChip",
    }
}
fn stock(value: StockClass) -> &'static str {
    match value {
        StockClass::BareRootOpenPollinated => "BareRootOpenPollinated",
        StockClass::BareRootCmc => "BareRootCmc",
        StockClass::ContainerizedVarietal => "ContainerizedVarietal",
        StockClass::NaturalSeedling => "NaturalSeedling",
    }
}
fn window(value: AgeWindow) -> Value {
    obj([
        ("min_y", value.min_y.to_value()),
        ("max_y", value.max_y.to_value()),
    ])
}
fn stand_action(value: &Action) -> Value {
    match value {
        Action::SitePrep { kind } => obj([
            ("kind", Value::str("SitePrep")),
            ("site_prep", Value::str(actions::site_prep(*kind))),
        ]),
        Action::Plant {
            species,
            tpa,
            stock: s,
        } => obj([
            ("kind", Value::str("Plant")),
            ("species", species.0.to_value()),
            ("tpa", tpa.to_value()),
            ("stock", Value::str(stock(*s))),
        ]),
        Action::Herbicide { kind } => obj([
            ("kind", Value::str("Herbicide")),
            (
                "herbicide",
                Value::str(match kind {
                    HerbicideKind::SitePrepBroadcast => "SitePrepBroadcast",
                    HerbicideKind::HerbaceousBand => "HerbaceousBand",
                    HerbicideKind::WoodyRelease => "WoodyRelease",
                }),
            ),
        ]),
        Action::Fertilize { n_lb_ac, p_lb_ac } => obj([
            ("kind", Value::str("Fertilize")),
            ("n_lb_ac", n_lb_ac.to_value()),
            ("p_lb_ac", p_lb_ac.to_value()),
        ]),
        Action::Thin {
            kind,
            target,
            window: w,
        } => {
            let (target_kind, value) = match target {
                ThinTarget::ResidualBaFt2Ac(v) => ("ResidualBaFt2Ac", v),
                ThinTarget::ResidualTpa(v) => ("ResidualTpa", v),
                ThinTarget::ResidualSdi(v) => ("ResidualSdi", v),
                ThinTarget::RemovalSharePermille(v) => ("RemovalSharePermille", v),
            };
            obj([
                ("kind", Value::str("Thin")),
                (
                    "thin",
                    Value::str(match kind {
                        ThinKind::Row => "Row",
                        ThinKind::FromBelow => "FromBelow",
                        ThinKind::RowPlusFromBelow => "RowPlusFromBelow",
                        ThinKind::Free => "Free",
                        ThinKind::CommercialSelection => "CommercialSelection",
                    }),
                ),
                (
                    "target",
                    obj([
                        ("kind", Value::str(target_kind)),
                        ("value", value.to_value()),
                    ]),
                ),
                ("window", window(*w)),
            ])
        }
        Action::Prune { lift_ft } => obj([
            ("kind", Value::str("Prune")),
            ("lift_ft", lift_ft.to_value()),
        ]),
        Action::Defer { until } => obj([
            ("kind", Value::str("Defer")),
            (
                "until",
                match until {
                    Trigger::Age(age) => obj([("Age", age.to_value())]),
                    Trigger::Date(at) => obj([("Date", at.to_value())]),
                },
            ),
        ]),
        Action::FinalHarvest {
            window: w,
            waste: disposal,
        } => obj([
            ("kind", Value::str("FinalHarvest")),
            ("window", window(*w)),
            ("waste", Value::str(waste(*disposal))),
        ]),
        Action::Regenerate { method, within_d } => obj([
            ("kind", Value::str("Regenerate")),
            (
                "method",
                Value::str(match method {
                    RegenMethod::Plant => "Plant",
                    RegenMethod::NaturalSeedTree => "NaturalSeedTree",
                    RegenMethod::NaturalShelterwood => "NaturalShelterwood",
                    RegenMethod::Coppice => "Coppice",
                }),
            ),
            ("within_d", within_d.to_value()),
        ]),
        Action::Retain {
            share_permille,
            kind,
        } => obj([
            ("kind", Value::str("Retain")),
            ("share_permille", share_permille.to_value()),
            (
                "retention",
                Value::str(match kind {
                    RetentionKind::Dispersed => "Dispersed",
                    RetentionKind::Aggregated => "Aggregated",
                    RetentionKind::RipSmzBuffer => "RipSmzBuffer",
                    RetentionKind::WildlifeSnags => "WildlifeSnags",
                }),
            ),
        ]),
    }
}
pub(super) fn action(value: &TierAction) -> Value {
    match value {
        TierAction::Stand { stand, action } => obj([
            ("kind", Value::str("Stand")),
            ("stand", stand.to_value()),
            ("action", stand_action(action)),
        ]),
        TierAction::Abstain { code, separating } => obj([
            ("kind", Value::str("Abstain")),
            ("code", code.to_value()),
            ("separating", separating.to_value()),
        ]),
        // Unsupported effect families never reach a successful step receipt.
        // Their full typed intents remain in the error's ActionLog.
        TierAction::Sell { .. } => Value::str("UnsupportedSell"),
        TierAction::Reserve {
            node,
            product,
            volume,
        } => obj([
            ("kind", Value::str("Reserve")),
            ("node", node.to_value()),
            ("product", product.to_value()),
            ("volume", volume.to_value()),
        ]),
        TierAction::Measure { .. } => Value::str("UnsupportedMeasure"),
    }
}
fn setup(value: &StandSetup) -> Value {
    obj([
        ("list", list(&value.list)),
        ("rotation_age_y", value.rotation_age_y.to_value()),
        ("site_prep", Value::str(actions::site_prep(value.site_prep))),
        ("retention_permille", value.retention_permille.to_value()),
        ("thin_waste", Value::str(waste(value.thin_waste))),
        (
            "plant_by",
            value.plant_by.as_ref().map_or(Value::Null, |p| {
                obj([
                    ("within_days", p.within_days.to_value()),
                    ("source", p.source.to_value()),
                ])
            }),
        ),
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
            match &value.status {
                PlantByStatus::Open => Value::str("Open"),
                PlantByStatus::Satisfied { at, planting } => {
                    obj([("at", at.to_value()), ("planting", planting.to_value())])
                }
            },
        ),
    ])
}
fn snapshot_value<S>(state: &Snapshot<S>) -> Value {
    let mut value = obj([
        ("slab", Digest32(state.slab.digest().0).to_value()),
        ("clock", state.clock.digest().to_value()),
        ("controller", state.controller_digest.to_value()),
        ("at", boundary(state.at)),
        ("epochs", state.epochs.to_value()),
        ("ended", end(state.ended)),
        ("observation", frame(&state.observation)),
        (
            "stands",
            Value::Array(state.stands.iter().map(setup).collect()),
        ),
        (
            "obligations",
            Value::Array(state.obligations.iter().map(obligation).collect()),
        ),
    ]);
    if let (Some(book), Value::Object(fields)) = (&state.commerce, &mut value) {
        fields.push(("commerce".into(), book.digest().to_value()));
        fields.sort_by(|a, b| a.0.cmp(&b.0));
    }
    if let (Some(book), Value::Object(fields)) = (&state.harvest_resources, &mut value) {
        fields.push(("harvest_resources".into(), book.digest().to_value()));
        fields.sort_by(|a, b| a.0.cmp(&b.0));
    }
    value
}
pub(super) fn snapshot<S>(state: &Snapshot<S>) -> Result<Digest32, canonical::Error> {
    digest("FFOREST-SUPPLIED-ENV-1/state", &snapshot_value(state))
}
pub(super) fn binding<S>(
    spec: &EnvironmentSpec,
    policy: Digest32,
    state: &Snapshot<S>,
) -> Result<Digest32, canonical::Error> {
    digest(
        "FFOREST-SUPPLIED-ENV-1/binding",
        &obj([
            ("version", 1_u16.to_value()),
            ("source", spec.source.to_value()),
            ("policy", policy.to_value()),
            (
                "mode",
                Value::str(match spec.mode {
                    EnvMode::Discovery => "Discovery",
                    EnvMode::Evaluation => "Evaluation",
                }),
            ),
            ("horizon", boundary(spec.horizon)),
            ("opening", snapshot_value(state)),
            (
                "limits",
                obj([
                    ("stands", (spec.limits.max_stands as u64).to_value()),
                    ("records", (spec.limits.max_records as u64).to_value()),
                    ("actions", (spec.limits.max_actions as u64).to_value()),
                    (
                        "obligations",
                        (spec.limits.max_obligations as u64).to_value(),
                    ),
                    ("epochs", spec.limits.max_epochs.to_value()),
                    ("step_bytes", (spec.limits.max_step_bytes as u64).to_value()),
                ]),
            ),
        ]),
    )
}
pub(super) fn checkpoint<S>(
    binding: Digest32,
    policy: Digest32,
    state: &Snapshot<S>,
) -> Result<Digest32, canonical::Error> {
    digest(
        "FFOREST-SUPPLIED-ENV-1/checkpoint",
        &obj([
            ("version", 1_u16.to_value()),
            ("binding", binding.to_value()),
            ("policy", policy.to_value()),
            ("state", snapshot_value(state)),
            ("trace_root", state.trace.to_value()),
        ]),
    )
}
fn check_kind(value: CheckKind) -> &'static str {
    match value {
        CheckKind::Units => "Units",
        CheckKind::GreenUp => "GreenUp",
        CheckKind::Smz => "Smz",
        CheckKind::Aac => "Aac",
        CheckKind::Capacity => "Capacity",
        CheckKind::Cash => "Cash",
        CheckKind::Authority => "Authority",
    }
}
fn action_log(log: &ActionLog) -> Value {
    obj([
        ("tier", tier(log.proposed.tier)),
        ("ordinal", log.proposed.ordinal.to_value()),
        ("proposed", action(&log.proposed.action)),
        ("applied", log.applied.to_value()),
        ("refusal", log.refusal.to_value()),
        (
            "checks",
            Value::Array(
                log.checks
                    .iter()
                    .map(|c| {
                        obj([
                            ("kind", Value::str(check_kind(c.kind))),
                            ("source", c.source.to_value()),
                            ("available_at", c.available_at.to_value()),
                            ("valid_until", c.valid_until.to_value()),
                            (
                                "verdict",
                                Value::str(match c.verdict {
                                    CheckVerdict::Pass => "Pass",
                                    CheckVerdict::Fail => "Fail",
                                    CheckVerdict::Indeterminate => "Indeterminate",
                                }),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}
#[allow(clippy::too_many_arguments)]
pub(super) fn step<S>(
    binding: Digest32,
    policy: Digest32,
    previous: Digest32,
    opening: Digest32,
    closing: Digest32,
    decision: Digest32,
    actions: &[ActionLog],
    cycle: &CycleBatchReport,
    state: &Snapshot<S>,
    request: &AnnualStep<'_>,
    commerce: Option<&commerce::CommercialStepReceipt>,
    harvest_resources: Option<&harvest_resources::HarvestResourceReceipt>,
    ctl: &KernelCtl<'_>,
) -> Result<Vec<u8>, canonical::Error> {
    let mut seed = Vec::with_capacity(16);
    seed.extend_from_slice(&ctl.seed.seed.to_le_bytes());
    seed.extend_from_slice(&ctl.seed.kernel.to_le_bytes());
    seed.extend_from_slice(&ctl.seed.tile.to_le_bytes());
    let seed_commit = Digest32::derive("FFOREST-SUPPLIED-ENV-1/seed", &seed);
    let mut value = obj([
        ("version", 1_u16.to_value()),
        ("binding", binding.to_value()),
        ("policy", policy.to_value()),
        ("previous_trace", previous.to_value()),
        ("opening", opening.to_value()),
        ("closing", closing.to_value()),
        ("decision", decision.to_value()),
        ("at", ctl.now.to_value()),
        ("next", boundary(request.closing)),
        ("growth_source", request.growth_source.to_value()),
        ("observation_source", request.observation_source.to_value()),
        ("seed_commit", seed_commit.to_value()),
        ("determinism", cycle.determinism().to_value()),
        ("stand_years", cycle.charged_stand_years().to_value()),
        (
            "survival",
            request.survival.map_or(Value::Null, |s| {
                obj([
                    ("table", Digest32(s.table.digest().0).to_value()),
                    ("available_at", s.available_at.to_value()),
                ])
            }),
        ),
        (
            "actions",
            Value::Array(actions.iter().map(action_log).collect()),
        ),
        (
            "growth",
            Value::Array(
                cycle
                    .stands()
                    .iter()
                    .map(|stand| {
                        obj([
                            ("list", list(&stand.opening().context.list)),
                            (
                                "opening",
                                Digest32(stand.growth().projection.opening.0).to_value(),
                            ),
                            ("closing", Digest32(stand.growth().closing.0).to_value()),
                            ("member", stand.growth().projection.member.to_value()),
                            (
                                "harvest",
                                stand
                                    .harvest()
                                    .map_or(Value::Null, |h| h.report().source.to_value()),
                            ),
                            (
                                "planting",
                                stand
                                    .establishment()
                                    .map_or(Value::Null, |p| p.request.event.to_value()),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("final_state", snapshot_value(state)),
    ]);
    if let (Some(commerce), Value::Object(fields)) = (commerce, &mut value) {
        fields.push(("commerce".into(), commerce.digest().to_value()));
        fields.sort_by(|a, b| a.0.cmp(&b.0));
    }
    if let (Some(resources), Value::Object(fields)) = (harvest_resources, &mut value) {
        fields.push(("harvest_resources".into(), resources.digest().to_value()));
        fields.sort_by(|a, b| a.0.cmp(&b.0));
    }
    canonical::encode(&value)
}
