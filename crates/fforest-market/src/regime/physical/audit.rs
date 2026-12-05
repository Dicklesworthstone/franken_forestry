//! Canonical retained inputs and physical outputs, without inventing a public
//! FMT-REGIME-1 codec or a legality/qualification receipt.

use super::*;
use fforest_core::canonical::{Value, obj};
use fforest_growth::{harvest::ResidualTarget, regen::SurvivalRow, state::TreeOrigin};

pub(super) fn encode(
    result: &CompiledPhysicalRegime,
    survival: Option<SuppliedSurvival<'_>>,
    ctl: &KernelCtl<'_>,
    draw: Option<Value>,
) -> Result<Vec<u8>, PhysicalCompileError> {
    let spec = &result.spec;
    let mut fields = vec![
        (
            "method",
            Value::str(if draw.is_some() {
                "site-model-physical-regime-v1"
            } else {
                "supplied-physical-regime-v1"
            }),
        ),
        (
            "scope",
            Value::str("conditional physical trajectory; no legality or calibration admission"),
        ),
        ("context", context_value(&spec.context)),
        (
            "boundaries",
            Value::Array(spec.boundaries.iter().map(boundary_value).collect()),
        ),
        ("actions", actions_value(&spec.actions)),
        (
            "plant_by",
            spec.plant_by.as_ref().map_or(Value::Null, |rule| {
                obj([
                    ("source", source_value(&rule.source)),
                    ("within_days", rule.within_days.to_value()),
                ])
            }),
        ),
        (
            "limits",
            obj([
                ("max_records", (spec.limits.max_records as u64).to_value()),
                ("max_record_work", spec.limits.max_record_work.to_value()),
            ]),
        ),
        (
            "survival_input",
            survival.map_or(Value::Null, |input| {
                obj([
                    ("table", digest(input.table.digest())),
                    ("source", input.table.evidence().source.to_value()),
                    ("evidence", input.table.evidence().class.to_value()),
                    ("available_at", input.available_at.to_value()),
                ])
            }),
        ),
        ("as_known_at", ctl.now.to_value()),
        (
            "seed",
            obj([
                ("seed", ctl.seed.seed.to_value()),
                ("kernel", ctl.seed.kernel.to_value()),
                ("tile", ctl.seed.tile.to_value()),
            ]),
        ),
        ("determinism", ctl.determinism.to_value()),
        ("opening", digest(result.opening)),
        ("terminal", digest(result.terminal)),
        ("terminal_context", context_value(&result.terminal_context)),
        (
            "terminal_records",
            Value::Array(result.terminal_records.iter().map(tree_value).collect()),
        ),
        (
            "events",
            Value::Array(result.events.iter().map(event_value).collect()),
        ),
        (
            "obligations",
            Value::Array(result.obligations.iter().map(obligation_value).collect()),
        ),
        ("evidence", result.evidence.to_value()),
        ("record_work", result.record_work.to_value()),
    ];
    if let Some(draw) = draw {
        fields.push(("site_growth_draw", draw));
    }
    let bytes = canonical::encode(&obj(fields)).map_err(PhysicalCompileError::Audit)?;
    if bytes.len() > MAX_RECEIPT_BYTES {
        return Err(PhysicalCompileError::ResourceLimit("receipt bytes"));
    }
    Ok(bytes)
}

fn digest(hash: ContentHash) -> Value {
    Digest32(hash.0).to_value()
}

fn boundary_value(boundary: &SiteBoundary) -> Value {
    obj([
        ("at", boundary.at.to_value()),
        ("on", boundary.on.to_value()),
    ])
}

fn context_value(context: &StepContext) -> Value {
    obj([
        ("world", context.world.to_value()),
        ("landbase", context.landbase.to_value()),
        ("calendar", context.calendar.to_value()),
        ("from", context.from.to_value()),
        ("stand", context.list.stand.to_value()),
        ("realization", context.list.realization.to_value()),
        ("particle", context.list.particle.to_value()),
    ])
}

pub(super) fn source_value(source: &PhysicalSource) -> Value {
    obj([
        ("reference", source.reference.to_value()),
        ("class", source.class.to_value()),
        ("available_at", source.available_at.to_value()),
    ])
}

pub(super) fn actions_value(actions: &[ScheduledAction]) -> Value {
    Value::Array(actions.iter().map(action_value).collect())
}

fn action_value(action: &ScheduledAction) -> Value {
    let operation = match &action.action {
        PhysicalAction::Harvest {
            prescription,
            waste,
        } => obj([
            ("kind", Value::str("Harvest")),
            ("prescription", prescription_value(*prescription)),
            ("waste", waste_value(*waste)),
        ]),
        PhysicalAction::Plant {
            species,
            trees_per_acre,
            stock,
            site_prep,
        } => obj([
            ("kind", Value::str("Plant")),
            ("species", species.to_value()),
            ("trees_per_acre", trees_per_acre.to_value()),
            ("stock", stock_value(*stock)),
            ("site_prep", site_prep.to_value()),
        ]),
    };
    obj([
        ("event", action.event.to_value()),
        ("step_idx", action.step_idx.to_value()),
        ("at", action.at.to_value()),
        ("source", source_value(&action.source)),
        ("action", operation),
    ])
}

fn prescription_value(prescription: HarvestPrescription) -> Value {
    match prescription {
        HarvestPrescription::FromBelow { target } => {
            let (kind, value) = match target {
                ResidualTarget::TreesPerAcre(x) => ("TreesPerAcre", x),
                ResidualTarget::BasalAreaFt2Ac(x) => ("BasalAreaFt2Ac", x),
            };
            obj([
                ("kind", Value::str("FromBelow")),
                ("target", Value::str(kind)),
                ("value", value.to_value()),
            ])
        }
        HarvestPrescription::Proportional { removal_permille } => obj([
            ("kind", Value::str("Proportional")),
            ("removal_permille", removal_permille.to_value()),
        ]),
        HarvestPrescription::FinalHarvest { retention_permille } => obj([
            ("kind", Value::str("FinalHarvest")),
            ("retention_permille", retention_permille.to_value()),
        ]),
    }
}

fn waste_value(waste: WasteDisposition) -> Value {
    Value::str(match waste {
        WasteDisposition::LeaveOnSite => "LeaveOnSite",
        WasteDisposition::LopAndScatter => "LopAndScatter",
        WasteDisposition::PileAndBurn => "PileAndBurn",
        WasteDisposition::BiomassChip => "BiomassChip",
    })
}

fn stock_value(stock: StockClass) -> Value {
    Value::str(match stock {
        StockClass::BareRootOpenPollinated => "BareRootOpenPollinated",
        StockClass::BareRootCmc => "BareRootCmc",
        StockClass::ContainerizedVarietal => "ContainerizedVarietal",
        StockClass::NaturalSeedling => "NaturalSeedling",
    })
}

fn tree_value(tree: &TreeRecord) -> Value {
    obj([
        ("rec_id", tree.rec_id.to_value()),
        ("species", tree.species.to_value()),
        (
            "origin",
            Value::str(match tree.origin.origin() {
                TreeOrigin::Planted => "Planted",
                TreeOrigin::Natural => "Natural",
                TreeOrigin::Ingrowth => "Ingrowth",
            }),
        ),
        ("cohort", tree.origin.cohort().to_value()),
        ("dbh_in", f64::from(tree.dbh_in).to_value()),
        ("ht_ft", f64::from(tree.ht_ft).to_value()),
        ("tpa", f64::from(tree.tpa).to_value()),
        ("cr_pct", tree.cr_pct.to_value()),
        ("defect", tree.defect.to_value()),
        ("damage", tree.damage.to_value()),
    ])
}

fn growth_value(
    kind: &'static str,
    from: SiteBoundary,
    to: SiteBoundary,
    advance: &StandAdvance,
    source: &PhysicalSource,
    partial_cycle: Option<PartialCycleLaw>,
    mut fields: Vec<(&'static str, Value)>,
) -> Value {
    let summary = advance.projection.summary;
    let storage = advance.storage;
    fields.extend([
        ("kind", Value::str(kind)),
        ("from", boundary_value(&from)),
        ("to", boundary_value(&to)),
        ("member", advance.projection.member.to_value()),
        (
            "partial_cycle",
            partial_cycle.map_or(Value::Null, |_| {
                Value::str("CompoundSurvivalLinearIncrements")
            }),
        ),
        ("source", source_value(source)),
        ("opening", digest(advance.projection.opening)),
        ("closing", digest(advance.closing)),
        (
            "trees",
            Value::Array(
                advance
                    .projection
                    .trees
                    .iter()
                    .map(|r| {
                        obj([
                            ("rec_id", r.rec_id.to_value()),
                            ("dbh_in", r.dbh_in.to_value()),
                            ("ht_ft", r.ht_ft.to_value()),
                            ("surviving_tpa", r.surviving_tpa.to_value()),
                            ("mortality_tpa", r.mortality_tpa.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "summary",
            obj([
                ("opening_tpa", summary.opening_tpa.to_value()),
                ("mortality_tpa", summary.mortality_tpa.to_value()),
                ("closing_tpa", summary.closing_tpa.to_value()),
                ("opening_ba_ft2_ac", summary.opening_ba_ft2_ac.to_value()),
                (
                    "gross_growth_ba_ft2_ac",
                    summary.gross_growth_ba_ft2_ac.to_value(),
                ),
                (
                    "mortality_ba_ft2_ac",
                    summary.mortality_ba_ft2_ac.to_value(),
                ),
                ("closing_ba_ft2_ac", summary.closing_ba_ft2_ac.to_value()),
            ]),
        ),
        (
            "storage",
            obj([
                ("closing_tpa", storage.closing_tpa.to_value()),
                ("closing_ba_ft2_ac", storage.closing_ba_ft2_ac.to_value()),
                ("tpa_rounding", storage.tpa_rounding.to_value()),
                ("ba_rounding_ft2_ac", storage.ba_rounding_ft2_ac.to_value()),
            ]),
        ),
        (
            "packing",
            Value::Array(
                advance
                    .packing
                    .iter()
                    .map(|p| {
                        obj([
                            ("rec_id", p.rec_id.to_value()),
                            ("dbh_in", p.dbh_in.to_value()),
                            ("ht_ft", p.ht_ft.to_value()),
                            ("tpa", p.tpa.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    obj(fields)
}

fn event_value(event: &PhysicalEvent) -> Value {
    match event {
        PhysicalEvent::Growth(g) => growth_value(
            "Growth",
            g.from,
            g.to,
            &g.advance,
            &g.supplied.source,
            g.supplied.partial_cycle,
            vec![(
                "terms",
                Value::Array(
                    g.supplied
                        .rows
                        .iter()
                        .map(|r| {
                            obj([
                                ("rec_id", r.rec_id.to_value()),
                                ("dds_in2", f64::from(r.dds_in2).to_value()),
                                ("bark_ratio", f64::from(r.bark_ratio).to_value()),
                                (
                                    "height_increment_ft",
                                    f64::from(r.height_increment_ft).to_value(),
                                ),
                                ("mortality_probability", r.mortality_probability.to_value()),
                            ])
                        })
                        .collect(),
                ),
            )],
        ),
        PhysicalEvent::SiteGrowth {
            from,
            to,
            source,
            advance,
        } => growth_value(
            "SiteGrowth",
            *from,
            *to,
            advance,
            source,
            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
            Vec::new(),
        ),
        PhysicalEvent::Harvest { action, report } => {
            let report = report.report();
            let s = report.summary;
            obj([
                ("kind", Value::str("Harvest")),
                ("action", action_value(action)),
                ("context", context_value(&report.context)),
                ("opening", digest(report.opening)),
                ("closing", digest(report.closing)),
                (
                    "summary",
                    obj([
                        ("opening_tpa", s.opening_tpa.to_value()),
                        ("removed_tpa", s.removed_tpa.to_value()),
                        ("residual_tpa", s.residual_tpa.to_value()),
                        ("opening_ba_ft2_ac", s.opening_ba_ft2_ac.to_value()),
                        ("removed_ba_ft2_ac", s.removed_ba_ft2_ac.to_value()),
                        ("residual_ba_ft2_ac", s.residual_ba_ft2_ac.to_value()),
                        ("tpa_rounding", s.tpa_rounding.to_value()),
                        ("ba_rounding_ft2_ac", s.ba_rounding_ft2_ac.to_value()),
                    ]),
                ),
                (
                    "removals",
                    Value::Array(
                        report
                            .removals
                            .iter()
                            .map(|r| {
                                obj([
                                    ("opening", tree_value(&r.opening)),
                                    ("residual_tpa", f64::from(r.residual_tpa).to_value()),
                                    ("removed_tpa", r.removed_tpa.to_value()),
                                ])
                            })
                            .collect(),
                    ),
                ),
                (
                    "packing",
                    Value::Array(
                        report
                            .packing
                            .iter()
                            .map(|p| {
                                obj([("rec_id", p.rec_id.to_value()), ("tpa", p.tpa.to_value())])
                            })
                            .collect(),
                    ),
                ),
            ])
        }
        PhysicalEvent::Establishment { actions, report } => {
            let s = report.summary;
            obj([
                ("kind", Value::str("Establishment")),
                ("actions", actions_value(actions)),
                ("context", context_value(&report.request.context)),
                ("input_digest", digest(report.input_digest)),
                ("event", report.request.event.to_value()),
                ("planted_at", report.request.planted_at.to_value()),
                ("planted_on", report.request.planted_on.to_value()),
                ("established_on", report.request.established_on.to_value()),
                ("survival_table", digest(report.survival_table)),
                ("opening", digest(report.opening)),
                ("closing", digest(report.closing)),
                (
                    "summary",
                    obj([
                        ("planted_tpa", s.planted_tpa.to_value()),
                        (
                            "establishment_loss_tpa",
                            s.establishment_loss_tpa.to_value(),
                        ),
                        (
                            "expected_surviving_tpa",
                            s.expected_surviving_tpa.to_value(),
                        ),
                        ("stored_surviving_tpa", s.stored_surviving_tpa.to_value()),
                        ("packing_tpa", s.packing_tpa.to_value()),
                        ("added_ba_ft2_ac", s.added_ba_ft2_ac.to_value()),
                    ]),
                ),
                (
                    "cohorts",
                    Value::Array(
                        report
                            .cohorts
                            .iter()
                            .map(|c| {
                                obj([
                                    ("step_idx", c.entry.step_idx.to_value()),
                                    ("record", tree_value(&c.record)),
                                    ("survival", survival_value(&c.survival)),
                                    (
                                        "establishment_loss_tpa",
                                        c.establishment_loss_tpa.to_value(),
                                    ),
                                    (
                                        "expected_surviving_tpa",
                                        c.expected_surviving_tpa.to_value(),
                                    ),
                                    ("packing_tpa", c.packing_tpa.to_value()),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ])
        }
    }
}

fn survival_value(row: &SurvivalRow) -> Value {
    obj([
        ("group", row.group.to_value()),
        ("site_prep", row.site_prep.to_value()),
        ("stock", row.stock.map_or(Value::Null, stock_value)),
        ("first_year_survival", row.first_year_survival.to_value()),
        ("stock_dbh_in", f64::from(row.stock_dbh_in).to_value()),
        ("stock_ht_ft", f64::from(row.stock_ht_ft).to_value()),
        ("stock_cr_pct", row.stock_cr_pct.to_value()),
    ])
}

fn obligation_value(obligation: &PlantByObligation) -> Value {
    let status = match &obligation.status {
        PlantByStatus::PendingAtHorizon => Value::str("PendingAtHorizon"),
        PlantByStatus::Satisfied { at, steps } => obj([
            ("kind", Value::str("Satisfied")),
            ("at", at.to_value()),
            ("steps", steps.to_value()),
        ]),
    };
    obj([
        ("harvest", obligation.harvest.to_value()),
        ("created_at", obligation.created_at.to_value()),
        ("due_at", obligation.due_at.to_value()),
        ("requirement", source_value(&obligation.requirement)),
        ("status", status),
    ])
}
