//! Shared synthetic settlement and guarded annual histories for the episode
//! example and its guarded and continued valuation regressions.
#![allow(dead_code)]

use crate::fixture::{Run, at, control, day, evidence, forest, id, market};
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef, LotId, NodeRef},
    kernelctl::KernelCtl,
    money::{
        RoundingRule,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    time::ForestTime,
    units::{EvidenceClass, ExactQty, MeasUnit, MeasuredQty, Ratio, RuleEditionId},
};
use fforest_growth::{
    cycle::{CycleClock, DatedStepContext},
    state::{PackedOrigin, TreeOrigin, WorldTreeSlab},
};
use fforest_gym::{
    env::{requirements::*, *},
    policy::PolicyState,
    score::{continuation::*, episode::*, terminal::*},
    wire::{SitePrepKind, WastePolicy},
};
use fforest_market::{contracts::*, value::dcf::CarryTreatment, woodflow::*};

fn haul_proof(n: u8) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
fn contract_proof(n: u8) -> ContractEvidence {
    ContractEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}

/// The continuation fixtures supply a $100/tonne sale paid in full.
pub(crate) fn settle_all_lots(run: &mut Run) {
    sell_lots(run, 10_000, [Some(61); 2]);
}

/// Replay from the original harvest ingress, replacing the previous sale.
/// Each delivered lot has a separate measured contract. Only the optional
/// payment events supply actual cash.
pub(super) fn sell_lots(run: &mut Run, cents_per_tonne: u32, payment_days: [Option<u16>; 2]) {
    sell_up_to(run, cents_per_tonne, payment_days, DeliveryLimit::All, None).unwrap();
}

pub(super) fn tonnes(
    market: &market::Fixture,
    q: &MeasuredQty,
) -> Result<i128, Box<dyn std::error::Error>> {
    if q.unit() != MeasUnit(4)
        || q.measurand() != &market.measure
        || q.fraction().denominator().to_i128()? != 1
    {
        return Err("expected whole green tonnes on the harvest scale".into());
    }
    Ok(q.fraction().numerator().to_i128()?)
}

pub(super) struct Pickup<'a> {
    pub day: u16,
    pub capacity: &'a TruckCapacity,
    pub paid: Option<u16>,
    pub pine_degrade: bool,
}

pub(super) enum DeliveryLimit<'a> {
    All,
    Fleet(&'a TruckCapacity),
    /// Quantity exported once by the market, in thousandths of a green tonne.
    Cleared {
        fleet: &'a TruckCapacity,
        kg: i128,
    },
}

pub(super) struct ReturnStock {
    pub first: CustodyState,
    pub pine: Option<PinePricing>,
}

pub(super) struct PinePricing {
    pub reports: Vec<DegradationReport>,
    pub cents_per_tonne: Option<u32>,
}

/// The fixture cuts one product at one instant. Require every actual lot
/// to support the same valuation before using a common return price.
fn pine_pricing(
    run: &Run,
    stock: &CustodyState,
    product: Digest32,
    when: ForestTime,
    base: u32,
) -> Result<PinePricing, Box<dyn std::error::Error>> {
    let units = &run.market.units;
    let mut work = WorkBudget::default();
    let per = HaulDenominator::new(
        run.market.measure.clone(),
        run.market
            .quantity(1)
            .to_exact(0, None, units, &mut work)?
            .0,
    )?;
    let edition = RuleEditionId("supplied-salvage-v1".into());
    // There is no registered lower product or salvage quote in this episode.
    let rules = supplied_southern_pine_salvage_rules(
        edition.clone(),
        product,
        CustodyStage::Landing,
        per,
        None,
        EvidenceRef { digest: id(223) },
        units,
    )?;
    let mut reports = Vec::new();
    let mut common = None;
    for lot in stock.active_lots().values() {
        let report =
            project_degradation_utc(lot, &rules, &edition, when, units, DEFAULT_WORK_LIMIT)?;
        let [cohort] = report.cohorts() else {
            return Err("expected one source cohort per stored lot".into());
        };
        if common.get_or_insert_with(|| cohort.valuation().clone()) != cohort.valuation() {
            return Err("stored lots require different price terms".into());
        }
        reports.push(report);
    }
    let cents_per_tonne = match common {
        Some(DegradeValuation::OriginalProduct { factor }) => {
            let price = factor
                .mul(&WideFrac::integer(i128::from(base)), &mut work)?
                .round(RoundingRule::HalfEven, &mut work)?;
            Some(u32::try_from(price)?).filter(|p| *p > 0)
        }
        None
        | Some(
            DegradeValuation::Expired
            | DegradeValuation::Indeterminate(DegradeIndeterminate::MissingSalvageProduct),
        ) => None,
        _ => return Err("no applicable pine valuation for this episode".into()),
    };
    Ok(PinePricing {
        reports,
        cents_per_tonne,
    })
}

// Separate fixture IDs per (shift, original lot), even when a previous
// shift exhausted the first lot and the next starts with the second.
fn delivery_base(index: usize, first: bool) -> u8 {
    match (first, index) {
        (true, 0) => 200,
        (true, _) => 210,
        (false, 0) => 230,
        (false, _) => 240,
    }
}

/// Walk original destinations in order, drawing only from current stock.
/// Split and accept in that order at the same instant.
pub(super) fn ship(
    run: &Run,
    lots: &[HarvestCustodyLot],
    opening: &CustodyState,
    when: ForestTime,
    through: ForestTime,
    mut remaining: ExactQty,
) -> Result<CustodyState, Box<dyn std::error::Error>> {
    let world = run.endpoint.basis.world.clone();
    let mut delivery_events = Vec::new();
    for (index, lot) in lots.iter().enumerate() {
        if remaining.mantissa == 0 {
            break;
        }
        let Some(active) = opening
            .active_lots()
            .values()
            .find(|l| matches!(l.cohorts(), [c] if c.origin() == lot.lot()))
        else {
            continue;
        };
        let n = delivery_base(index, when == day(1));
        let quantity = active.quantity();
        if quantity.unit() != remaining.unit || quantity.measurand() != &run.market.measure {
            return Err("expected the original green tonne coordinate".into());
        }
        let mut work = WorkBudget::default();
        let stock = quantity
            .to_exact(remaining.scale, None, &run.market.units, &mut work)?
            .0
            .value()
            .mantissa;
        let shipped = stock.min(remaining.mantissa);
        let delivered = if shipped == stock {
            active.id()
        } else {
            let LotId(Digest32(parent)) = active.id();
            let mut key = parent.to_vec();
            // Preserve the original whole-tonne split identifiers.
            if remaining.scale != 0 {
                key.push(remaining.scale);
            }
            key.extend_from_slice(&shipped.to_be_bytes());
            let mut share = |amount| {
                MeasuredQty::from_exact(
                    ExactQty::new(amount, remaining.scale, remaining.unit),
                    run.market.measure.clone(),
                    &run.market.units,
                    &mut work,
                )
            };
            let load = LotId(Digest32::derive("episode-cash/load", &key));
            let rest = LotId(Digest32::derive("episode-cash/remainder", &key));
            delivery_events.push(CustodyEvent {
                id: Digest32::derive("episode-cash/split", &key),
                world: world.clone(),
                at: when,
                available_at: when,
                evidence: haul_proof(n + 9),
                action: CustodyAction::Split {
                    lot: active.id(),
                    children: vec![
                        LotShare::new(load, share(shipped)?),
                        LotShare::new(rest, share(stock - shipped)?),
                    ],
                },
            });
            load
        };
        delivery_events.push(CustodyEvent {
            id: id(n),
            world: world.clone(),
            at: when,
            available_at: when,
            evidence: haul_proof(n),
            action: CustodyAction::AcceptedDelivery {
                lot: delivered,
                route: CustodyRoute {
                    digest: id(n + 1),
                    from: NodeRef::new("landing")?,
                    to: NodeRef::new(lot.destination().outlet.as_str())?,
                    evidence: haul_proof(n + 1),
                },
                acceptance: haul_proof(n + 2),
            },
        });
        remaining.mantissa -= shipped;
    }
    Ok(replay_custody(
        opening,
        &CustodyBatch {
            world,
            through,
            as_of: through,
            events: delivery_events,
        },
        &run.market.units,
        DEFAULT_WORK_LIMIT,
    )?
    .into_next_state())
}

/// Invoice only after final custody is known. For two shifts, return the
/// intermediate snapshot so the caller can reconcile each shift separately.
pub(super) fn sell_up_to(
    run: &mut Run,
    cents_per_tonne: u32,
    payment_days: [Option<u16>; 2],
    limit: DeliveryLimit<'_>,
    pickup: Option<Pickup<'_>>,
) -> Result<Option<ReturnStock>, Box<dyn std::error::Error>> {
    if run.ingresses.is_empty() {
        return Ok(None);
    }
    let [ingress] = run.ingresses.as_slice() else {
        return Err("expected one commercial harvest".into());
    };
    let lots = ingress.lots();
    if lots.len() != payment_days.len()
        || lots
            .iter()
            .any(|l| l.destination().outlet != lots[0].destination().outlet)
    {
        return Err("expected two lots for the same mill".into());
    }
    let unit = ingress.commercial_quantity().unit();
    let dispatch = match limit {
        DeliveryLimit::All => {
            ExactQty::new(tonnes(&run.market, ingress.commercial_quantity())?, 0, unit)
        }
        DeliveryLimit::Fleet(cap) => {
            ExactQty::new(tonnes(&run.market, cap.total_capacity())?, 0, unit)
        }
        DeliveryLimit::Cleared { fleet, kg } => {
            let stock = tonnes(&run.market, ingress.commercial_quantity())?;
            let room = tonnes(&run.market, fleet.total_capacity())?;
            if kg < 0
                || kg
                    > stock
                        .min(room)
                        .checked_mul(1000)
                        .ok_or("quantity overflow")?
                || pickup.is_some()
                || (kg > 0 && cents_per_tonne == 0)
            {
                return Err("invalid cleared shipment for this cut and shift".into());
            }
            if kg % 1000 == 0 {
                ExactQty::new(kg / 1000, 0, unit)
            } else {
                ExactQty::new(kg, 3, unit)
            }
        }
    };
    let horizon = at(2031);
    let first = ship(
        run,
        lots,
        ingress.state(),
        day(1),
        if pickup.is_some() { day(1) } else { horizon },
        dispatch,
    )?;
    let (custody, intermediate) = if let Some(next) = &pickup {
        let when = day(i64::from(next.day));
        if when <= first.at()
            || when >= horizon
            || next
                .paid
                .is_some_and(|d| d < next.day || day(i64::from(d)) > horizon)
        {
            return Err("invalid return delivery or settlement date".into());
        }
        let pine = next
            .pine_degrade
            .then(|| {
                pine_pricing(
                    run,
                    &first,
                    lots[0].destination().product,
                    when,
                    cents_per_tonne,
                )
            })
            .transpose()?;
        let mut limit = tonnes(&run.market, next.capacity.total_capacity())?;
        if pine.as_ref().is_some_and(|p| p.cents_per_tonne.is_none()) {
            limit = 0;
        }
        let final_state = ship(
            run,
            lots,
            &first,
            when,
            horizon,
            ExactQty::new(limit, 0, unit),
        )?;
        final_state.check_replay_extension(&first, DEFAULT_WORK_LIMIT)?;
        (final_state, Some(ReturnStock { first, pine }))
    } else {
        (first, None)
    };
    let accepted = custody.exits();
    if accepted.len() > lots.len() * if pickup.is_some() { 2 } else { 1 }
        || accepted
            .iter()
            .any(|e| e.kind() != CustodyExitKind::Delivered)
        || (matches!(limit, DeliveryLimit::All) && !custody.active_lots().is_empty())
    {
        return Err("expected only the scheduled deliveries from this harvest".into());
    }
    let mut sales = Vec::new();
    for exit in accepted {
        let [cohort] = exit.lot().cohorts() else {
            return Err("expected one origin for each delivery".into());
        };
        let index = lots
            .iter()
            .position(|l| l.lot() == cohort.origin())
            .ok_or("unknown harvest origin")?;
        let lot = &lots[index];
        let first = exit.at() == day(1);
        let n = delivery_base(index, first);
        if exit.event() != id(n) {
            return Err("delivery does not match the original payment position".into());
        }
        let (contract, paid_day) = if first {
            (format!("guarded-sale-{index}"), payment_days[index])
        } else {
            let next = pickup
                .as_ref()
                .filter(|p| exit.at() == day(i64::from(p.day)))
                .ok_or("delivery outside the pickup schedule")?;
            (format!("guarded-return-{index}"), next.paid)
        };
        let mut price = cents_per_tonne;
        let mut proof = contract_proof(n + 3);
        let mut quoted_at = day(0);
        if !first && let Some(pine) = intermediate.as_ref().and_then(|s| s.pine.as_ref()) {
            let projection = pine
                .reports
                .iter()
                .find(|r| matches!(r.cohorts(), [c] if c.origin() == cohort.origin()))
                .ok_or("return invoice has no stored cohort projection")?;
            price = pine
                .cents_per_tonne
                .ok_or("return invoice lacks a saleable price")?;
            proof.source.digest = projection.digest();
            quoted_at = projection.at();
        }
        sales.push(DeliveryTerms {
            n,
            contract,
            outlet: NodeRef::new(lot.destination().outlet.as_str())?,
            price,
            paid_day,
            quoted_at,
            proof,
        });
    }
    settle_deliveries(run, custody, &sales)?;
    Ok(intermediate)
}

pub(super) struct DeliveryTerms {
    pub n: u8,
    pub contract: String,
    pub outlet: NodeRef,
    pub price: u32,
    pub paid_day: Option<u16>,
    pub quoted_at: ForestTime,
    pub proof: ContractEvidence,
}

/// Both single and competing buyers invoice only accepted lots, against
/// the same closing snapshot that goes into the guarded score.
pub(super) fn settle_deliveries(
    run: &mut Run,
    custody: CustodyState,
    sales: &[DeliveryTerms],
) -> Result<(), Box<dyn std::error::Error>> {
    let replay = replay_deliveries(run, &custody, sales)?;
    run.custody = custody;
    run.invoicing = replay.invoicing;
    run.cash = replay.cash;
    Ok(())
}

pub(super) struct DeliveryReplay {
    invoicing: Vec<DeliveryInvoicingReport>,
    pub cash: Vec<CashReport>,
}

/// Reprice an existing delivery history without changing the guarded run.
pub(super) fn replay_deliveries(
    run: &Run,
    custody: &CustodyState,
    sales: &[DeliveryTerms],
) -> Result<DeliveryReplay, Box<dyn std::error::Error>> {
    if custody.exits().len() != sales.len() {
        return Err("expected exactly one contract per delivery".into());
    }
    let ctx = ContractContext {
        products: Some(&run.market.products),
        quantities: &run.market.units,
        money_bases: &run.market.bases,
        currency_units: &run.market.currencies,
    };
    let mut invoicing = Vec::new();
    let mut cash = Vec::new();
    for (exit, sale) in custody.exits().iter().zip(sales) {
        let n = sale.n;
        if exit.kind() != CustodyExitKind::Delivered
            || exit.event() != id(n)
            || exit.route().to != sale.outlet
        {
            return Err("contract does not match the accepted delivery".into());
        }
        let terms = ContractTerms {
            contract: ContractId::new(sale.contract.clone())?,
            world: run.endpoint.basis.world.clone(),
            form: SaleForm::Delivered,
            price: ContractPrice::Measured {
                product: exit.lot().product(),
                amount: run.market.money(i128::from(sale.price)),
                per: run.market.quantity(1),
            },
            payment: PaymentTerms {
                net_days: 60,
                holdback: Ratio::ZERO,
            },
            valid_from: sale.quoted_at,
            valid_until: at(2031),
            available_at: sale.quoted_at,
            evidence: sale.proof.clone(),
        };
        let billed = invoice_deliveries(
            &DeliveryInvoicingRequest {
                custody,
                terms: &terms,
                outlet: &sale.outlet,
                outlet_evidence: &contract_proof(n + 3),
                prior_events: &[],
                invoices: &[DeliveryInvoiceInstruction {
                    delivery_event: exit.event(),
                    invoice: id(n + 4),
                    event: id(n + 5),
                    issued_at: exit.at(),
                    available_at: exit.at(),
                    advance_offset: run.market.money(0),
                    evidence: contract_proof(n + 6),
                }],
                through: at(2031),
                as_of: at(2031),
            },
            &ctx,
            DEFAULT_WORK_LIMIT,
        )?;
        let mut events = billed.generated_events().to_vec();
        if let Some(payment_day) = sale.paid_day {
            let settled_at = day(i64::from(payment_day));
            events.push(ContractEvent {
                id: id(n + 7),
                source_id: id(n + 8),
                at: settled_at,
                available_at: settled_at,
                evidence: contract_proof(n + 8),
                action: ContractAction::Payment {
                    invoice: id(n + 4),
                    principal: billed.cash_report().invoices()[0].open_principal().clone(),
                    holdback_release: run.market.money(0),
                },
            });
        }
        let paid = replay_contract_cash(
            &CashReplayRequest {
                terms: &terms,
                events: &events,
                through: at(2031),
                as_of: at(2031),
            },
            &ctx,
            DEFAULT_WORK_LIMIT,
        )?;
        invoicing.push(billed);
        cash.push(paid);
    }
    Ok(DeliveryReplay { invoicing, cash })
}

/// Replay the existing physical/cash fixture through real guarded decisions.
/// Stock, cuts, bucking, custody and settlement remain the actual kernel
/// artifacts; only action-expense references follow the guarded step digests.
pub(crate) struct GuardedRun {
    pub(crate) cash: Run,
    pub(crate) environment: AnnualEnvironment<PolicyState>,
    pub(crate) rules: CheckedHarvestRequirements,
    pub(crate) steps: Vec<GuardedStep>,
    pub(crate) expenses: Vec<ActionExpense>,
}
/// Price both complete histories under a single supplied continuation.
pub(crate) fn guarded_pair(
    a: &GuardedRun,
    b: &GuardedRun,
    recipe: &FrozenEpisodeValuation,
) -> Result<PairedEpisodeValue, TerminalError> {
    a.with_request(|a_request, a_history| {
        b.with_request(|b_request, b_history| {
            evaluate_guarded_paired_episode_value(
                &control(),
                a_request,
                b_request,
                recipe,
                PairedRequirementHistory {
                    rules: &a.rules,
                    history: a_history,
                },
                PairedRequirementHistory {
                    rules: &b.rules,
                    history: b_history,
                },
                &a.cash.market.bases,
                &a.cash.market.currencies,
                &a.cash.market.units,
                DEFAULT_WORK_LIMIT,
            )
        })
    })
}

impl GuardedRun {
    pub(crate) fn new(cut: bool, plant: bool, plant_by_days: u32) -> Self {
        Self::with_sale(
            cut,
            plant,
            plant_by_days,
            10_000,
            [Some(61); 2],
            Ratio::ZERO,
        )
    }

    pub(crate) fn with_sale(
        cut: bool,
        plant: bool,
        plant_by_days: u32,
        cents_per_tonne: u32,
        payment_days: [Option<u16>; 2],
        rate: Ratio,
    ) -> Self {
        let mut run = Self::before_sale(cut, plant, plant_by_days, rate);
        sell_lots(&mut run.cash, cents_per_tonne, payment_days);
        run
    }

    pub(crate) fn before_sale(cut: bool, plant: bool, plant_by_days: u32, rate: Ratio) -> Self {
        let cash = Run::before_sale(cut, plant, plant_by_days, rate);
        let context = cash.steps[0].growth().stands()[0].opening().context.clone();
        let mut tree = market::tree(1, 100.0);
        tree.origin = PackedOrigin::new(TreeOrigin::Planted, 100).unwrap();
        let slab = WorldTreeSlab::new(vec![(context.list.clone(), vec![tree])]).unwrap();
        let clock = CycleClock::new(
            &slab,
            vec![DatedStepContext {
                context: context.clone(),
                on: forest::date(2029),
            }],
        )
        .unwrap();
        let mut environment = AnnualEnvironment::new(
            &cash.policy,
            slab,
            clock,
            forest::frame(2029, 30),
            EnvironmentSpec {
                source: id(42),
                mode: EnvMode::Discovery,
                horizon: forest::boundary(2031),
                stands: vec![StandSetup {
                    list: context.list.clone(),
                    rotation_age_y: 30,
                    site_prep: SitePrepKind::None,
                    retention_permille: 0,
                    thin_waste: WastePolicy::LeaveOnSite,
                    plant_by: Some(PlantByRule {
                        within_days: plant_by_days,
                        source: id(43),
                    }),
                }],
                limits: EnvLimits::default(),
            },
        )
        .unwrap();
        let rules = CheckedHarvestRequirements::freeze(
            HarvestRequirementSpec {
                source: id(180),
                available_at: at(2029),
                green_up_years: 3,
                annual_clearcut_limit: 1,
                adjacency: Some(vec![]),
                opening_history: Some(OpeningHarvestHistory {
                    source: id(181),
                    available_at: at(2029),
                    from_year: 2026,
                    through: forest::boundary(2029),
                    clearcuts: vec![],
                }),
                stands: vec![StandRequirement {
                    stand: context.list.stand,
                    minimum_residual_ba_permille: Some(0),
                    reforestation: ReforestationRule::PlantWithinDays(plant_by_days),
                }],
            },
            &environment,
        )
        .unwrap();
        let survival = forest::survival();
        let mut steps = Vec::new();
        for year in [2029, 2030] {
            let history: Vec<_> = steps.iter().collect();
            let mut ctl = forest::control(year, 1);
            ctl.budget.solver_iters = 100_000;
            let transition = environment
                .step_with_requirements(
                    &ctl,
                    &cash.policy,
                    forest::request(year, &survival),
                    RequirementContext {
                        rules: &rules,
                        history: &history,
                        exact_work_limit: DEFAULT_WORK_LIMIT,
                    },
                    forest::allow,
                    forest::terms,
                    forest::observe,
                )
                .unwrap();
            let GuardedTransition::Advanced(step) = transition else {
                panic!("expected guarded annual step");
            };
            steps.push(step);
        }
        assert_eq!(
            environment.slab().digest(),
            cash.environment.slab().digest()
        );
        assert_eq!(
            environment.clock().digest(),
            cash.environment.clock().digest()
        );
        for (raw, guarded) in cash.steps.iter().zip(&steps) {
            let original = raw.growth().stands()[0].harvest().map(|h| h.report());
            let actual = guarded.step().growth().stands()[0]
                .harvest()
                .map(|h| h.report());
            assert_eq!(original.map(|h| h.source), actual.map(|h| h.source));
            assert_eq!(original.map(|h| h.closing), actual.map(|h| h.closing));
        }
        let mut expenses = cash.expenses.clone();
        for expense in &mut expenses {
            let index = cash
                .steps
                .iter()
                .position(|step| step.digest() == expense.action.step)
                .unwrap();
            expense.action.step = steps[index].step().digest();
        }
        Self {
            cash,
            environment,
            rules,
            steps,
            expenses,
        }
    }

    pub(crate) fn with_request<T>(
        &self,
        run: impl FnOnce(&OperatingCashRequest<'_, PolicyState>, &[&GuardedStep]) -> T,
    ) -> T {
        let history: Vec<_> = self.steps.iter().collect();
        let steps: Vec<_> = self.steps.iter().map(GuardedStep::step).collect();
        self.cash.with_request(|request| {
            let joined = OperatingCashRequest {
                environment: &self.environment,
                steps: &steps,
                action_expenses: &self.expenses,
                ..request.clone()
            };
            run(&joined, &history)
        })
    }

    pub(crate) fn frozen(&self, reviewed: bool) -> FrozenEpisodeValuation {
        let context = self.cash.steps[0].growth().stands()[0]
            .opening()
            .context
            .clone();
        let mut ctl = control();
        ctl.now = at(2029);
        let spec = ContinuationSpec {
            header: ContinuationHeader {
                source: evidence(91),
                context: stand_continuation_context(&context, &[131]).unwrap(),
                known_at: at(2029),
                rate: self.cash.endpoint.rate.clone(),
                unit: self.cash.endpoint.basis.unit.clone(),
                scale: self.cash.endpoint.rounding.scale,
                basis: self.cash.endpoint.basis.money,
                carry: CarryTreatment::Included,
            },
            axes: vec![
                ContinuationAxis {
                    kind: AxisKind::ManagementAgeYears,
                    knots: [0, 2, 32, 40].map(|n| Ratio::new(n, 1).unwrap()).to_vec(),
                    direction: AxisDirection::Increasing,
                },
                ContinuationAxis {
                    kind: AxisKind::TreesPerAcre,
                    knots: [0, 81, 405, 500]
                        .map(|n| Ratio::new(n, 1).unwrap())
                        .to_vec(),
                    direction: AxisDirection::Increasing,
                },
            ],
            // Explicit synthetic continuation: cents = age * TPA * 100.
            corners: [0, 2, 32, 40]
                .into_iter()
                .flat_map(|age| {
                    [0, 81, 405, 500].map(|stock| self.cash.market.money(age * stock * 100))
                })
                .collect(),
            corner_kind: CornerKind::Exact,
            separable: true,
        };
        let margin = self.cash.market.money(0);
        let review = reviewed.then(|| ReviewedContinuationError {
            statement: spec.error_statement(&margin).unwrap(),
            artifact: id(92),
            max_abs_error: margin,
        });
        let table = FrozenContinuation::new(
            &ctl,
            spec,
            review,
            &self.cash.market.bases,
            &self.cash.market.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        FrozenEpisodeValuation::new(
            &ctl,
            self.cash.endpoint.clone(),
            CarryTreatment::Included,
            vec![StandContinuation {
                list: context.list.clone(),
                physical_context: context,
                supported_species: vec![131],
                rights: self.cash.endpoint.rights.clone(),
                table,
                regeneration_cost: Some(FrozenRegenerationCost {
                    amount: self.cash.market.money(200_000),
                    source: evidence(93),
                    known_at: at(2029),
                }),
            }],
            evidence(94),
            at(2029),
            &self.cash.market.bases,
            &self.cash.market.currencies,
        )
        .unwrap()
    }

    pub(crate) fn evaluate(
        &self,
        ctl: &KernelCtl<'_>,
        request: &OperatingCashRequest<'_, PolicyState>,
        history: &[&GuardedStep],
        frozen: &FrozenEpisodeValuation,
    ) -> Result<GuardedEpisodeValue, TerminalError> {
        evaluate_guarded_episode_value(
            ctl,
            request,
            frozen,
            &self.rules,
            history,
            &self.cash.market.bases,
            &self.cash.market.currencies,
            &self.cash.market.units,
            DEFAULT_WORK_LIMIT,
        )
    }
}
