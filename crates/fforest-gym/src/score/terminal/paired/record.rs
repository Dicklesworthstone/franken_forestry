use super::*;
use crate::{
    env::{
        EnvMode, EnvironmentSpec, StandSetup,
        requirements::{HarvestRequirementSpec, ReforestationRule},
    },
    wire::{SitePrepKind, WastePolicy},
};
use fforest_growth::{cycle::GrowthBoundary, state::TreeOrigin};

fn encode(value: Value) -> Result<Vec<u8>, TerminalError> {
    let bytes = canonical::encode(&value)
        .map_err(|_| invalid(218, "terminal.pair.record", "canonical encoding failed"))?;
    if bytes.len() > MAX_PAIRED_VALUE_RECORD_BYTES {
        return Err(invalid(
            624,
            "terminal.pair.record",
            "paired record exceeds byte ceiling",
        ));
    }
    Ok(bytes)
}
pub(super) fn digest(kind: &'static str, value: Value) -> Result<Digest32, TerminalError> {
    let bytes = encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1u16.to_value()),
        ("kind", Value::str(kind)),
        ("payload", value),
    ]))?;
    Ok(Digest32::derive("FMT-CAPPROG-1", &bytes))
}
fn list(key: &TreeListKey) -> Value {
    obj([
        ("realization", key.realization.to_value()),
        ("particle", key.particle.to_value()),
        ("stand", key.stand.to_value()),
    ])
}
fn boundary(value: GrowthBoundary) -> Value {
    obj([("at", value.at.to_value()), ("on", value.on.to_value())])
}
fn setup(value: &StandSetup) -> Value {
    obj([
        ("list", list(&value.list)),
        ("rotation_age_y", value.rotation_age_y.to_value()),
        (
            "site_prep",
            Value::str(match value.site_prep {
                SitePrepKind::MechanicalBed => "MechanicalBed",
                SitePrepKind::ShearPile => "ShearPile",
                SitePrepKind::Rip => "Rip",
                SitePrepKind::ChemicalOnly => "ChemicalOnly",
                SitePrepKind::PrescribedBurn => "PrescribedBurn",
                SitePrepKind::None => "None",
            }),
        ),
        ("retention_permille", value.retention_permille.to_value()),
        (
            "thin_waste",
            Value::str(match value.thin_waste {
                WastePolicy::LeaveOnSite => "LeaveOnSite",
                WastePolicy::LopAndScatter => "LopAndScatter",
                WastePolicy::PileAndBurn => "PileAndBurn",
                WastePolicy::BiomassChip => "BiomassChip",
            }),
        ),
        (
            "plant_by",
            value.plant_by.as_ref().map_or(Value::Null, |rule| {
                obj([
                    ("within_days", rule.within_days.to_value()),
                    ("source", rule.source.to_value()),
                ])
            }),
        ),
    ])
}
pub(super) fn environment_spec(value: &EnvironmentSpec) -> Value {
    obj([
        ("source", value.source.to_value()),
        (
            "mode",
            Value::str(match value.mode {
                EnvMode::Discovery => "Discovery",
                EnvMode::Evaluation => "Evaluation",
            }),
        ),
        ("horizon", boundary(value.horizon)),
        (
            "stands",
            Value::Array(value.stands.iter().map(setup).collect()),
        ),
        (
            "limits",
            obj([
                ("stands", (value.limits.max_stands as u64).to_value()),
                ("records", (value.limits.max_records as u64).to_value()),
                ("actions", (value.limits.max_actions as u64).to_value()),
                (
                    "obligations",
                    (value.limits.max_obligations as u64).to_value(),
                ),
                ("epochs", value.limits.max_epochs.to_value()),
                (
                    "step_bytes",
                    (value.limits.max_step_bytes as u64).to_value(),
                ),
            ]),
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
            match value.status {
                PlantByStatus::Open => Value::str("Open"),
                PlantByStatus::Satisfied { at, planting } => obj([
                    ("kind", Value::str("Satisfied")),
                    ("at", at.to_value()),
                    ("planting", planting.to_value()),
                ]),
            },
        ),
    ])
}
fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        result.push(HEX[(b >> 4) as usize] as char);
        result.push(HEX[(b & 15) as usize] as char);
    }
    result
}

/// Canonical actual stand identity, independent of the policy's past trace.
/// Packed floats use their raw bits, retaining every field rather than an
/// aggregate stock summary. Full setup, clock, rights, table and duty evidence
/// are included. The common condition digest pins the shared growth conventions.
pub(super) fn handoff<S: Clone>(
    request: &OperatingCashRequest<'_, S>,
    rule: &StandContinuation,
    conditions: Digest32,
    obligations: &[&PlantByObligation],
    meter: &mut WorkMeter<'_>,
) -> Result<Digest32, TerminalError> {
    let env = request.environment;
    let index = env
        .stands()
        .binary_search_by(|s| s.list.cmp(&rule.list))
        .map_err(|_| invalid(218, "terminal.pair.stand", "ending stand is missing"))?;
    let clock = env
        .clock()
        .boundary(&rule.list)
        .ok_or_else(|| invalid(218, "terminal.pair.clock", "ending clock is missing"))?;
    let stand = env.slab().stand(&rule.list).ok_or_else(|| {
        invalid(
            218,
            "terminal.pair.forest",
            "ending packed stand is missing",
        )
    })?;
    let count = stand.records().len();
    if count > super::super::super::episode::MAX_EPISODE_ROWS {
        return Err(invalid(
            624,
            "terminal.pair.forest",
            "packed record ceiling",
        ));
    }
    meter.step_solver_iters((count + obligations.len() + 1) as u64)?;
    let mut packed = Vec::with_capacity(count * 28);
    for row in stand.records() {
        meter.checkpoint()?;
        packed.extend_from_slice(&row.rec_id.to_le_bytes());
        packed.extend_from_slice(&row.species.to_le_bytes());
        packed.push(match row.origin.origin() {
            TreeOrigin::Planted => 0,
            TreeOrigin::Natural => 1,
            TreeOrigin::Ingrowth => 2,
        });
        packed.extend_from_slice(&row.origin.cohort().to_le_bytes());
        packed.extend_from_slice(&row.dbh_in.to_bits().to_le_bytes());
        packed.extend_from_slice(&row.ht_ft.to_bits().to_le_bytes());
        packed.extend_from_slice(&row.tpa.to_bits().to_le_bytes());
        packed.push(row.cr_pct);
        packed.extend_from_slice(&row.defect.to_le_bytes());
        packed.extend_from_slice(&row.damage.to_le_bytes());
    }
    let mut duties = obligations.to_vec();
    duties.sort_by_key(|d| d.id);
    digest(
        "SuppliedPairedStandHandoff",
        obj([
            ("conditions", conditions.to_value()),
            ("world", clock.context.world.to_value()),
            ("landbase", clock.context.landbase.to_value()),
            ("calendar", clock.context.calendar.to_value()),
            ("from", clock.context.from.to_value()),
            ("on", clock.on.to_value()),
            ("list", list(&rule.list)),
            ("setup", setup(&env.stands()[index])),
            ("record_count", (count as u64).to_value()),
            ("packed_records_le_hex", Value::str(hex(&packed))),
            ("supported_species", rule.supported_species.to_value()),
            ("rights", rule.rights.to_value()),
            ("table", rule.table.digest().to_value()),
            (
                "commercial_state",
                env.commerce().map(|state| state.digest()).to_value(),
            ),
            (
                "obligations",
                Value::Array(duties.into_iter().map(obligation).collect()),
            ),
        ]),
    )
}

fn requirements(value: &HarvestRequirementSpec) -> Value {
    obj([
        ("source", value.source.to_value()),
        ("available_at", value.available_at.to_value()),
        ("green_up_years", value.green_up_years.to_value()),
        (
            "annual_clearcut_limit",
            value.annual_clearcut_limit.to_value(),
        ),
        (
            "adjacency",
            value.adjacency.as_ref().map_or(Value::Null, |edges| {
                Value::Array(
                    edges
                        .iter()
                        .map(|edge| {
                            obj([
                                ("left", edge.left.to_value()),
                                ("right", edge.right.to_value()),
                            ])
                        })
                        .collect(),
                )
            }),
        ),
        (
            "opening_history",
            value.opening_history.as_ref().map_or(Value::Null, |h| {
                obj([
                    ("source", h.source.to_value()),
                    ("available_at", h.available_at.to_value()),
                    ("from_year", h.from_year.to_value()),
                    ("through", boundary(h.through)),
                    (
                        "clearcuts",
                        Value::Array(
                            h.clearcuts
                                .iter()
                                .map(|cut| {
                                    obj([
                                        ("occurrence", cut.occurrence.to_value()),
                                        ("stand", cut.stand.to_value()),
                                        ("at", boundary(cut.at)),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                ])
            }),
        ),
        (
            "stands",
            Value::Array(
                value
                    .stands
                    .iter()
                    .map(|stand| {
                        obj([
                            ("stand", stand.stand.to_value()),
                            (
                                "minimum_residual_ba_permille",
                                stand.minimum_residual_ba_permille.to_value(),
                            ),
                            (
                                "reforestation",
                                match stand.reforestation {
                                    ReforestationRule::NotRequired => Value::str("NotRequired"),
                                    ReforestationRule::Unknown => Value::str("Unknown"),
                                    ReforestationRule::PlantWithinDays(days) => obj([
                                        ("kind", Value::str("PlantWithinDays")),
                                        ("days", days.to_value()),
                                    ]),
                                },
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}
fn arm(value: &ArmValue) -> Result<Value, TerminalError> {
    let report = value.value();
    let audit = match value.requirements() {
        None => Value::Null,
        Some(audit) => obj([
            (
                "rules",
                digest("SuppliedPairedRequirements", requirements(audit.rules()))?.to_value(),
            ),
            ("environment", audit.environment().to_value()),
            ("trace", audit.trace_root().to_value()),
            ("at", boundary(audit.at())),
            ("history", audit.history().to_vec().to_value()),
            ("compliant", audit.is_compliant().to_value()),
            ("findings", (audit.findings().len() as u64).to_value()),
        ]),
    };
    Ok(obj([
        ("episode_value", report.digest().to_value()),
        ("operating_cash", report.operating().digest().to_value()),
        ("environment", report.operating().environment().to_value()),
        ("policy", report.operating().policy().to_value()),
        ("trace", report.operating().trace_root().to_value()),
        ("complete", report.total().is_some().to_value()),
        ("requirements", audit),
    ]))
}
fn interval(value: &DiscountedInterval) -> Value {
    obj([
        ("lower", value.enclosure().lower.to_value()),
        ("upper", value.enclosure().upper.to_value()),
        (
            "lower_discount",
            obj([
                ("amount", value.lower_proof().amount.to_value()),
                ("proof", value.lower_proof().record.to_value()),
            ]),
        ),
        (
            "upper_discount",
            obj([
                ("amount", value.upper_proof().amount.to_value()),
                ("proof", value.upper_proof().record.to_value()),
            ]),
        ),
    ])
}
pub(super) fn report(value: &PairedEpisodeValue) -> Result<Vec<u8>, TerminalError> {
    encode(obj([
        ("format", Value::str("FMT-CAPPROG-1")),
        ("version", 1u16.to_value()),
        ("kind", Value::str("SuppliedPairedEpisodeValue")),
        (
            "scope",
            Value::str(
                "Actual supplied episodes and common frozen continuation; no calibrated model, sealed admission or promotion",
            ),
        ),
        ("frozen", value.frozen.to_value()),
        ("conditions", value.conditions.to_value()),
        ("candidate", arm(&value.candidate)?),
        ("comparator", arm(&value.comparator)?),
        (
            "stands",
            Value::Array(
                value
                    .stands
                    .iter()
                    .map(|stand| {
                        obj([
                            ("list", list(&stand.list)),
                            ("table", stand.table.to_value()),
                            ("candidate_handoff", stand.candidate_handoff.to_value()),
                            ("comparator_handoff", stand.comparator_handoff.to_value()),
                            (
                                "method",
                                Value::str(match stand.method {
                                    PairedStandMethod::CancelledIdenticalHandoff => {
                                        "CancelledIdenticalHandoff"
                                    }
                                    PairedStandMethod::BoundedDifferentHandoff => {
                                        "BoundedDifferentHandoff"
                                    }
                                    PairedStandMethod::MissingBounds => "MissingBounds",
                                }),
                            ),
                            (
                                "comparator_deduction_minor",
                                stand
                                    .comparator_deduction_minor
                                    .as_ref()
                                    .map_or(Value::Null, |width| {
                                        Value::str(hex(&width.to_bytes()))
                                    }),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "contrast",
            value.contrast.as_ref().map_or(Value::Null, interval),
        ),
        (
            "compliant_contrast",
            value.compliant_contrast().is_some().to_value(),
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
