use super::*;
use crate::wire::{
    Action, AgeWindow, RegenMethod, RetentionKind, SitePrepKind, StockClass, ThinKind, ThinTarget,
    WastePolicy,
};
use fforest_core::{
    canonical::{self, Canonical, obj},
    units::EvidenceClass,
};
use fforest_growth::{
    cycle::{AnnualCycleRequest, Establishment},
    harvest::{
        HarvestLimits, HarvestPrescription, HarvestRequest, ResidualTarget, WasteDisposition,
    },
    regen::{PlantingEntry, PlantingEvidence, PlantingLimits, PlantingRequest, PlantingSpec},
};

pub(super) fn check_guards<E>(log: &mut ActionLog, at: ForestTime) -> Result<(), StepFailure<E>> {
    for (check, expected) in log.checks.iter().zip(CHECK_ORDER) {
        let failure = if check.kind != expected {
            Some((
                612,
                "guard results must use the complete declared check order",
            ))
        } else if check.available_at > at {
            Some((108, "guard evidence is not available at this decision"))
        } else if check.valid_until.is_some_and(|end| at >= end) {
            Some((606, "guard evidence expired before this decision"))
        } else {
            match check.verdict {
                CheckVerdict::Pass => None,
                CheckVerdict::Indeterminate => Some((607, "hard requirement is indeterminate")),
                CheckVerdict::Fail if check.kind == CheckKind::Authority => {
                    Some((305, "action is outside supplied authority"))
                }
                CheckVerdict::Fail => Some((606, "action violates a supplied hard requirement")),
            }
        };
        if let Some((code, detail)) = failure {
            log.refusal = Some(RefusalCode(code));
            return Err(StepFailure::Infeasible {
                code: RefusalCode(code),
                detail,
            });
        }
    }
    Ok(())
}

struct StandWork {
    harvest: Option<HarvestRequest>,
    planting: Vec<PlantingEntry>,
    planting_event: Digest32,
    final_cut: bool,
    regeneration_days: Option<u32>,
}
pub(super) struct PreparedActions {
    stands: Vec<StandWork>,
    opening: GrowthBoundary,
    limits: EnvLimits,
}

fn fail<E>(log: &mut ActionLog, detail: &'static str) -> StepFailure<E> {
    log.refusal = Some(RefusalCode(606));
    StepFailure::Infeasible {
        code: RefusalCode(606),
        detail,
    }
}
fn window_contains(window: AgeWindow, age: u16) -> bool {
    window.min_y <= window.max_y && window.min_y <= age && age <= window.max_y
}
pub(super) fn site_prep(kind: SitePrepKind) -> &'static str {
    match kind {
        SitePrepKind::MechanicalBed => "MechanicalBed",
        SitePrepKind::ShearPile => "ShearPile",
        SitePrepKind::Rip => "Rip",
        SitePrepKind::ChemicalOnly => "ChemicalOnly",
        SitePrepKind::PrescribedBurn => "PrescribedBurn",
        SitePrepKind::None => "None",
    }
}
fn waste(kind: WastePolicy) -> WasteDisposition {
    match kind {
        WastePolicy::LeaveOnSite => WasteDisposition::LeaveOnSite,
        WastePolicy::LopAndScatter => WasteDisposition::LopAndScatter,
        WastePolicy::PileAndBurn => WasteDisposition::PileAndBurn,
        WastePolicy::BiomassChip => WasteDisposition::BiomassChip,
    }
}
fn stock(kind: StockClass) -> fforest_growth::regen::StockClass {
    use fforest_growth::regen::StockClass as GrowthStock;
    match kind {
        StockClass::BareRootOpenPollinated => GrowthStock::BareRootOpenPollinated,
        StockClass::BareRootCmc => GrowthStock::BareRootCmc,
        StockClass::ContainerizedVarietal => GrowthStock::ContainerizedVarietal,
        StockClass::NaturalSeedling => GrowthStock::NaturalSeedling,
    }
}
fn action_id<E>(
    decision: Digest32,
    action: &ProposedAction,
    at: ForestTime,
) -> Result<Digest32, StepFailure<E>> {
    let bytes = canonical::encode(&obj([
        ("decision", decision.to_value()),
        ("at", at.to_value()),
        ("tier", record::tier(action.tier)),
        ("ordinal", action.ordinal.to_value()),
        ("action", record::action(&action.action)),
    ]))
    .map_err(|_| StepFailure::Encoding)?;
    Ok(Digest32::derive("FFOREST-SUPPLIED-ENV-1/action", &bytes))
}

pub(super) fn prepare<S, E>(
    staged: &mut Snapshot<S>,
    logs: &mut [ActionLog],
    decision: Digest32,
    _closing: GrowthBoundary,
    survival: Option<SuppliedSurvival<'_>>,
    limits: EnvLimits,
) -> Result<PreparedActions, StepFailure<E>> {
    let mut prepared = PreparedActions {
        stands: staged
            .stands
            .iter()
            .map(|_| StandWork {
                harvest: None,
                planting: Vec::new(),
                planting_event: Digest32::default(),
                final_cut: false,
                regeneration_days: None,
            })
            .collect(),
        opening: staged.at,
        limits,
    };
    for log in logs {
        let TierAction::Stand { stand, action } = &log.proposed.action else {
            if matches!(log.proposed.action, TierAction::Abstain { .. }) {
                continue;
            }
            // The owned book has already checked and staged this reservation.
            // Its effect is capacity commitment, not a physical harvest.
            if staged.commerce.is_some()
                && matches!(log.proposed.action, TierAction::Reserve { .. })
            {
                continue;
            }
            return Err(fail(
                log,
                "this annual physical environment does not execute Sell, Reserve or Measure",
            ));
        };
        let Some(index) = staged.stands.iter().position(|s| &s.list.stand == stand) else {
            return Err(fail(log, "action names an absent stand"));
        };
        let id = action_id(decision, &log.proposed, staged.at.at)?;
        let setup = &mut staged.stands[index];
        let work = &mut prepared.stands[index];
        let context = &staged.clock.entries()[index].context;
        match action.clone() {
            Action::SitePrep { kind } => {
                if !work.planting.is_empty() {
                    return Err(fail(log, "site preparation must precede planting"));
                }
                setup.site_prep = kind;
            }
            Action::Retain {
                share_permille,
                kind: RetentionKind::Dispersed,
            } => {
                if share_permille > 1000 || work.harvest.is_some() {
                    return Err(fail(
                        log,
                        "valid dispersed retention must be declared before this epoch's cut",
                    ));
                }
                setup.retention_permille = share_permille;
            }
            Action::Thin {
                kind: ThinKind::FromBelow,
                target,
                window,
            } => {
                if work.harvest.is_some()
                    || !work.planting.is_empty()
                    || !window_contains(window, setup.rotation_age_y)
                {
                    return Err(fail(
                        log,
                        "thinning requires its age window and one cut before any planting",
                    ));
                }
                let target = match target {
                    ThinTarget::ResidualBaFt2Ac(value) if value > 0 => {
                        ResidualTarget::BasalAreaFt2Ac(f64::from(value))
                    }
                    ThinTarget::ResidualTpa(value) if value > 0 => {
                        ResidualTarget::TreesPerAcre(f64::from(value))
                    }
                    _ => {
                        return Err(fail(
                            log,
                            "from-below thinning requires a positive residual TPA or basal-area target",
                        ));
                    }
                };
                work.harvest = Some(HarvestRequest {
                    context: context.clone(),
                    prescription: HarvestPrescription::FromBelow { target },
                    waste: waste(setup.thin_waste),
                    source: id,
                    limits: HarvestLimits {
                        max_records: limits.max_records,
                    },
                });
            }
            Action::FinalHarvest {
                window,
                waste: disposal,
            } => {
                if work.harvest.is_some()
                    || !work.planting.is_empty()
                    || !window_contains(window, setup.rotation_age_y)
                {
                    return Err(fail(
                        log,
                        "final harvest requires its age window and one cut before any planting",
                    ));
                }
                work.harvest = Some(HarvestRequest {
                    context: context.clone(),
                    prescription: HarvestPrescription::FinalHarvest {
                        retention_permille: setup.retention_permille,
                    },
                    waste: waste(disposal),
                    source: id,
                    limits: HarvestLimits {
                        max_records: limits.max_records,
                    },
                });
                work.final_cut = true;
            }
            Action::Plant {
                species,
                tpa,
                stock: stock_class,
            } => {
                if tpa == 0 {
                    return Err(fail(log, "planting requires a positive dose"));
                }
                if !work.final_cut
                    && !staged
                        .obligations
                        .iter()
                        .any(|o| o.list == setup.list && o.status == PlantByStatus::Open)
                    && staged
                        .slab
                        .stand(&setup.list)
                        .expect("setup roster")
                        .density()
                        .trees_per_acre
                        > 0.0
                {
                    return Err(fail(
                        log,
                        "planting into a live rotation requires a final cut or an open regeneration obligation",
                    ));
                }
                let supplied = survival.ok_or_else(|| {
                    fail(
                        log,
                        "planting requires an explicitly supplied survival table",
                    )
                })?;
                if supplied.available_at > staged.at.at {
                    log.refusal = Some(RefusalCode(108));
                    return Err(StepFailure::Infeasible {
                        code: RefusalCode(108),
                        detail: "survival evidence was unavailable at planting",
                    });
                }
                if work.planting.is_empty() {
                    work.planting_event = id;
                }
                // Global canonical action ordinal is not necessarily unique
                // across tiers; insertion position is a unique cohort index.
                work.planting.push(PlantingEntry {
                    step_idx: work.planting.len() as u32,
                    species: species.0,
                    trees_per_acre: f64::from(tpa),
                    stock: stock(stock_class),
                });
            }
            Action::Regenerate {
                method: RegenMethod::Plant,
                within_d,
            } => {
                if within_d == 0
                    || (!work.final_cut
                        && !staged
                            .obligations
                            .iter()
                            .any(|o| o.list == setup.list && o.status == PlantByStatus::Open))
                {
                    return Err(fail(
                        log,
                        "a positive plant-by deadline must follow a final cut or tighten an open obligation",
                    ));
                }
                work.regeneration_days = Some(
                    work.regeneration_days
                        .map_or(within_d, |old| old.min(within_d)),
                );
            }
            _ => {
                return Err(fail(
                    log,
                    "treatment requires an unsupported physical response or geometry",
                ));
            }
        }
    }
    Ok(prepared)
}

impl PreparedActions {
    pub(super) fn requests<'a, E>(
        &self,
        clock: &CycleClock,
        setups: &[StandSetup],
        closing: GrowthBoundary,
        survival: Option<SuppliedSurvival<'a>>,
    ) -> Result<Vec<AnnualCycleRequest<'a>>, StepFailure<E>> {
        self.stands
            .iter()
            .zip(clock.entries())
            .zip(setups)
            .map(|((work, entry), setup)| {
                let establishment = if work.planting.is_empty() {
                    None
                } else {
                    let table = survival
                        .ok_or(StepFailure::Invalid("missing survival table"))?
                        .table;
                    let mut context = entry.context.clone();
                    context.from = closing.at;
                    Some(Establishment {
                        request: PlantingRequest {
                            context,
                            event: work.planting_event,
                            evidence: PlantingEvidence {
                                source: work.planting_event,
                                class: EvidenceClass::Assumed,
                            },
                            planted_at: self.opening.at,
                            planted_on: self.opening.on,
                            established_on: closing.on,
                            spec: PlantingSpec {
                                entries: work.planting.clone(),
                                site_prep: site_prep(setup.site_prep).into(),
                            },
                            limits: PlantingLimits {
                                max_cohorts: self.limits.max_actions,
                                max_stand_records: self.limits.max_records,
                                max_world_records: self.limits.max_records,
                            },
                        },
                        survival: table,
                    })
                };
                Ok(AnnualCycleRequest {
                    list: entry.context.list.clone(),
                    closing,
                    harvest: work.harvest.clone(),
                    establishment,
                })
            })
            .collect()
    }
}

pub(super) fn finish<S, E>(
    staged: &mut Snapshot<S>,
    prepared: &PreparedActions,
    cycle: &CycleBatchReport,
    closing: GrowthBoundary,
    limits: EnvLimits,
) -> Result<(), StepFailure<E>> {
    for ((setup, work), report) in staged
        .stands
        .iter_mut()
        .zip(&prepared.stands)
        .zip(cycle.stands())
    {
        let removed = report
            .harvest()
            .is_some_and(|h| h.report().summary.removed_tpa > 0.0);
        let emptied = report
            .harvest()
            .is_some_and(|h| h.report().summary.residual_tpa == 0.0);
        if removed && (work.final_cut || emptied) {
            let days = match (&setup.plant_by, work.regeneration_days) {
                (Some(rule), Some(days)) => Some(rule.within_days.min(days)),
                (Some(rule), None) => Some(rule.within_days),
                (None, days) => days,
            };
            if let Some(days) = days {
                let harvest = report.harvest().expect("removed harvest").report();
                let due_at = prepared
                    .opening
                    .at
                    .checked_add_days(i64::from(days))
                    .ok_or(StepFailure::Invalid("plant-by date overflow"))?;
                let source = setup.plant_by.as_ref().map_or(harvest.source, |p| p.source);
                let bytes = canonical::encode(&obj([
                    ("harvest", harvest.source.to_value()),
                    ("list", record::list(&setup.list)),
                    ("created_at", prepared.opening.at.to_value()),
                    ("due_at", due_at.to_value()),
                    ("source", source.to_value()),
                ]))
                .map_err(|_| StepFailure::Encoding)?;
                staged.obligations.push(PlantByObligation {
                    id: Digest32::derive("FFOREST-SUPPLIED-ENV-1/plant-by", &bytes),
                    list: setup.list.clone(),
                    created_at: prepared.opening.at,
                    due_at,
                    source,
                    status: PlantByStatus::Open,
                });
            }
        }
        // A Regenerate action may only tighten an old obligation. Its original
        // identity/source stay fixed; passing years cannot extend the deadline.
        if let Some(days) = work.regeneration_days {
            let proposed = prepared
                .opening
                .at
                .checked_add_days(i64::from(days))
                .ok_or(StepFailure::Invalid("plant-by date overflow"))?;
            for obligation in &mut staged.obligations {
                if obligation.list == setup.list && obligation.status == PlantByStatus::Open {
                    obligation.due_at = obligation.due_at.min(proposed);
                }
            }
        }
        if !work.planting.is_empty() {
            for obligation in &mut staged.obligations {
                if obligation.list == setup.list && obligation.status == PlantByStatus::Open {
                    if prepared.opening.at > obligation.due_at {
                        return Err(StepFailure::RegenerationOverdue {
                            obligation: obligation.id,
                            due_at: obligation.due_at,
                        });
                    }
                    obligation.status = PlantByStatus::Satisfied {
                        at: prepared.opening.at,
                        planting: work.planting_event,
                    };
                }
            }
            setup.rotation_age_y = 1;
        } else {
            setup.rotation_age_y = setup
                .rotation_age_y
                .checked_add(1)
                .ok_or(StepFailure::Invalid("rotation age overflow"))?;
        }
    }
    if staged.obligations.len() > limits.max_obligations {
        return Err(StepFailure::Resource("regeneration obligations"));
    }
    staged.obligations.sort_by_key(|o| o.id);
    for obligation in &staged.obligations {
        if obligation.status == PlantByStatus::Open && obligation.due_at < closing.at {
            return Err(StepFailure::RegenerationOverdue {
                obligation: obligation.id,
                due_at: obligation.due_at,
            });
        }
    }
    Ok(())
}
