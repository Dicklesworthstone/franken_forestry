//! Debited physical trajectories to dated, supplied scenario owner proceeds.
//!
//! Selected bucking quantities already include cohort expansion. They are
//! aggregated by product and priced at explicit owner rates, independently of
//! the optimizer's netbacks. Aggregate sale cash is rounded once; cumulative
//! HalfEven allocation conserves that amount across the supplied payment dates.
//! All cash is Scenario/Operating or Scenario/Carry. No scale ticket, invoice,
//! actual receipt, title transfer or right disposal is inferred.

mod record;

use super::{
    CashBasis, ValuationError,
    dcf::{CarryTreatment, CashLine, CashPurpose, CashSet, CashTag, DcfBasis, ValueSource},
};
use crate::{
    market::{
        MarketContext, NotCalibrated, WorldConditionId,
        products::{ProductError, ProductRegistry, quantity_record, same_coordinate},
    },
    regime::physical::{CompiledPhysicalRegime, PhysicalEvent},
    woodflow::harvest_bucking::HarvestBuckingReport,
};
use fforest_claim::{EvidenceClass, claim::evidence};
use fforest_core::{
    canonical::{self, Canonical, Value},
    ids::{Digest32, EvidenceRef, ScenarioDrawId, WorldKind},
    money::{
        DatedCash, Money, MoneyRoundingRecord, Rounding, RoundingRule,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    refusal,
    time::ForestTime,
    units::{MeasUnit, MeasuredQty, QuantityKind, Ratio, UnitRegistry},
};
use std::collections::BTreeMap;

pub const MAX_CASH_CUTS: usize = 256;
pub const MAX_CASH_PRODUCTS: usize = 128;
pub const MAX_CASH_PAYMENTS: usize = 128;
pub const MAX_CASH_COSTS: usize = 4096;
pub const MAX_CASH_ARCS: usize = 65_536;
pub const MAX_CASH_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_CASH_RECORD_BYTES: usize = 32 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectionSource {
    pub reference: EvidenceRef,
    pub class: EvidenceClass,
    pub available_at: ForestTime,
}

/// Supplied owner sale rate, not a log optimizer's gross/netback or mill bid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductOwnerPrice {
    pub product: Digest32,
    pub amount: Money,
    pub per: MeasuredQty,
    pub source: ProjectionSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaymentShare {
    pub at: ForestTime,
    pub share: Ratio,
}

/// Every nonzero compiler cut must appear once, including an all-waste cut.
/// Pricing exactly covers selected sale products; waste receives no price.
/// Dates and payment shares are supplied forecasts, never inferred from terms.
pub struct CutSale<'a> {
    pub event: Digest32,
    pub harvest: &'a HarvestBuckingReport,
    pub owner_prices: &'a [ProductOwnerPrice],
    pub settlements: &'a [PaymentShare],
    pub source: &'a ProjectionSource,
}

/// Every scheduled intervention needs one explicit cost, including zero.
/// amount is a nonnegative total expense; the emitted cash has negative sign.
/// Settlement may precede the action when explicitly supplied as a prepayment,
/// but cannot precede the physical regime opening or exceed its cash horizon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionCost {
    pub event: Digest32,
    pub at: ForestTime,
    pub amount: Money,
    pub source: ProjectionSource,
}

/// Total interval expense, explicitly paid at to; no annualization is inferred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntervalCarry {
    pub from: ForestTime,
    pub to: ForestTime,
    pub amount: Money,
    pub source: ProjectionSource,
}

pub enum PhysicalCarry<'a> {
    Excluded {
        source: &'a ProjectionSource,
    },
    /// One row for every consecutive physical boundary interval, plus a
    /// terminal-to-financial-horizon interval if settlement extends beyond it.
    /// A zero-duration horizon needs one explicit zero row.
    Included(&'a [IntervalCarry]),
}

pub struct PhysicalCashRequest<'a> {
    pub regime: &'a CompiledPhysicalRegime,
    pub cuts: &'a [CutSale<'a>],
    /// Total cash only. Support/stand/area association is supplied, retained
    /// provenance, not a spatial or ownership derivation.
    pub cash_basis: &'a CashBasis,
    pub money_template: &'a Money,
    /// Positive quantity in the immutable admitted acre coordinate (unit 9).
    pub stand_acres: &'a MeasuredQty,
    pub condition: WorldConditionId,
    pub draw: ScenarioDrawId,
    pub action_costs: &'a [ActionCost],
    pub carry: PhysicalCarry<'a>,
    pub source: &'a ProjectionSource,
    pub as_known_at: ForestTime,
    pub horizon_end: ForestTime,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PricedHarvestProduct {
    event: Digest32,
    product: Digest32,
    quantity: MeasuredQty,
    price: ProductOwnerPrice,
    exact_proceeds: WideFrac,
    evidence: EvidenceClass,
}
impl PricedHarvestProduct {
    pub fn event(&self) -> Digest32 {
        self.event
    }
    pub fn product(&self) -> Digest32 {
        self.product
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn owner_price(&self) -> &ProductOwnerPrice {
        &self.price
    }
    pub fn exact_proceeds(&self) -> &WideFrac {
        &self.exact_proceeds
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllocatedPayment {
    at: ForestTime,
    share: Ratio,
    amount: Money,
    cumulative_rounding: MoneyRoundingRecord,
}
impl AllocatedPayment {
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn share(&self) -> Ratio {
        self.share
    }
    pub fn amount(&self) -> &Money {
        &self.amount
    }
    pub fn cumulative_rounding(&self) -> &MoneyRoundingRecord {
        &self.cumulative_rounding
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutCashProjection {
    event: Digest32,
    cut_at: ForestTime,
    harvest: Digest32,
    products: Vec<PricedHarvestProduct>,
    gross: Money,
    rounding: MoneyRoundingRecord,
    payments: Vec<AllocatedPayment>,
    evidence: EvidenceClass,
}
impl CutCashProjection {
    pub fn event(&self) -> Digest32 {
        self.event
    }
    pub fn cut_at(&self) -> ForestTime {
        self.cut_at
    }
    pub fn harvest(&self) -> Digest32 {
        self.harvest
    }
    pub fn products(&self) -> &[PricedHarvestProduct] {
        &self.products
    }
    pub fn gross(&self) -> &Money {
        &self.gross
    }
    pub fn rounding(&self) -> &MoneyRoundingRecord {
        &self.rounding
    }
    pub fn payments(&self) -> &[AllocatedPayment] {
        &self.payments
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalCashProjection {
    cash: CashSet,
    cuts: Vec<CutCashProjection>,
    carry: CarryTreatment,
    evidence: EvidenceClass,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl PhysicalCashProjection {
    pub fn cash(&self) -> &CashSet {
        &self.cash
    }
    pub fn cuts(&self) -> &[CutCashProjection] {
        &self.cuts
    }
    pub fn carry(&self) -> CarryTreatment {
        self.carry
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn calibration(&self) -> NotCalibrated {
        NotCalibrated
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

/// Project owner cash from exact linked physical removals. An invalid cut,
/// missing cost/interval, unavailable source or arithmetic limit yields no
/// partial projection. DCF still requires explicit terminal rights and marks.
pub fn project_regime_cash(
    request: &PhysicalCashRequest<'_>,
    products: &ProductRegistry,
    context: &MarketContext<'_>,
    rounding: &Rounding,
    work_limit: u64,
) -> Result<PhysicalCashProjection, ValuationError> {
    WorkBudget::new(work_limit)?;
    let spec = request.regime.spec();
    if request.cash_basis.per.is_some() {
        return Err(error(
            102,
            "cash_basis",
            "expanded harvest proceeds are totals, not per-area cash",
        ));
    }
    if !matches!(spec.context.world, WorldKind::Sim { .. }) {
        return Err(error(
            114,
            "world",
            "physical cash projection requires a Sim trajectory",
        ));
    }
    if rounding.rule != RoundingRule::HalfEven || rounding.validate().is_err() {
        return Err(error(
            121,
            "rounding",
            "owner cash projection requires explicit HalfEven rounding",
        ));
    }
    if request.cuts.len() > MAX_CASH_CUTS || request.action_costs.len() > MAX_CASH_COSTS {
        return Err(limit("cut or action-cost roster"));
    }
    if request.horizon_end < request.regime.terminal_context().from {
        return Err(error(
            108,
            "horizon",
            "cash horizon cannot omit part of the physical trajectory",
        ));
    }
    if request.regime.p8_bytes().len() > MAX_CASH_INPUT_BYTES {
        return Err(limit("physical input bytes"));
    }
    let physical_record = canonical::decode(request.regime.p8_bytes())?;
    available(request.regime.as_known_at(), request.as_known_at)?;
    check_source(request.source, request.as_known_at)?;
    products
        .check_context(context.quantities)
        .map_err(product_error)?;
    request.money_template.cmp_value(
        request.money_template,
        context.money_bases,
        context.currency_units,
    )?;
    let mut zero = request.money_template.clone();
    zero.mantissa = 0;
    let scale = context.currency_units.scale(&zero.unit)?;
    admit_area(request.stand_acres, context.quantities)?;

    let mut physical_cuts = BTreeMap::new();
    for event in request.regime.events() {
        if let PhysicalEvent::Harvest { action, report } = event {
            if !report.report().removals.is_empty() {
                physical_cuts.insert(action.event, report.report());
            }
        }
    }
    let mut cuts: Vec<_> = request.cuts.iter().collect();
    cuts.sort_by_key(|c| c.event);
    if cuts.len() != physical_cuts.len() || cuts.windows(2).any(|p| p[0].event == p[1].event) {
        return Err(error(
            218,
            "cuts",
            "every nonzero physical cut needs exactly one merchandising result",
        ));
    }
    let mut shape = cuts.len().saturating_add(request.action_costs.len());
    let mut arcs = 0usize;
    let mut class = evidence::meet(&EvidenceClass::Assumed, request.regime.evidence());
    class = evidence::meet(&class, &request.source.class);
    for cut in &cuts {
        let physical = physical_cuts.get(&cut.event).ok_or_else(|| {
            error(
                218,
                "cuts",
                "merchandising names an absent or zero-removal cut",
            )
        })?;
        if cut.harvest.harvest() != *physical {
            return Err(error(
                214,
                "cut.binding",
                "merchandising does not match the committed world, list, date, source and removal records",
            ));
        }
        if cut.harvest.bucking().condition() != request.condition {
            return Err(error(
                218,
                "condition",
                "cut merchandising belongs to a different price condition",
            ));
        }
        if cut.owner_prices.len() > MAX_CASH_PRODUCTS
            || cut.settlements.is_empty()
            || cut.settlements.len() > MAX_CASH_PAYMENTS
        {
            return Err(limit("product or payment roster"));
        }
        check_source(cut.source, request.as_known_at)?;
        class = evidence::meet(
            &class,
            &evidence::meet(cut.harvest.evidence(), &cut.source.class),
        );
        shape = shape
            .saturating_add(cut.owner_prices.len())
            .saturating_add(cut.settlements.len())
            .saturating_add(cut.harvest.lineage().len());
        arcs = arcs.saturating_add(
            cut.harvest
                .bucking()
                .stems()
                .iter()
                .map(|s| s.optimal().arcs().len())
                .sum::<usize>(),
        );
    }
    if arcs > MAX_CASH_ARCS {
        return Err(limit("selected arc roster"));
    }
    shape = shape.saturating_add(arcs);
    let mut costs: Vec<_> = request.action_costs.iter().collect();
    costs.sort_by_key(|c| c.event);
    let actions: BTreeMap<_, _> = spec.actions.iter().map(|a| (a.event, a)).collect();
    if costs.len() != actions.len() || costs.windows(2).any(|p| p[0].event == p[1].event) {
        return Err(error(
            218,
            "action_costs",
            "every scheduled action needs one explicit cost, including zero",
        ));
    }
    for cost in &costs {
        if !actions.contains_key(&cost.event) {
            return Err(error(218, "action_costs", "cost names an absent action"));
        }
        if cost.at < spec.context.from || cost.at > request.horizon_end {
            return Err(error(
                108,
                "action_costs.at",
                "action cost settlement lies outside the regime opening-to-horizon interval",
            ));
        }
        check_cost(&cost.amount, &zero, context)?;
        check_source(&cost.source, request.as_known_at)?;
        class = evidence::meet(&class, &cost.source.class);
    }
    let mut carry_rows = Vec::new();
    let carry = match &request.carry {
        PhysicalCarry::Excluded { source } => {
            check_source(source, request.as_known_at)?;
            class = evidence::meet(&class, &source.class);
            CarryTreatment::Excluded
        }
        PhysicalCarry::Included(rows) => {
            if rows.len() > MAX_CASH_COSTS {
                return Err(limit("carry intervals"));
            }
            carry_rows = rows.iter().collect();
            carry_rows.sort_by_key(|c| (c.from, c.to));
            let mut intervals: Vec<_> = spec
                .boundaries
                .windows(2)
                .map(|p| (p[0].at, p[1].at))
                .collect();
            let terminal = request.regime.terminal_context().from;
            if request.horizon_end > terminal {
                intervals.push((terminal, request.horizon_end));
            }
            if intervals.is_empty() {
                intervals.push((terminal, terminal));
            }
            if carry_rows.len() != intervals.len()
                || carry_rows
                    .iter()
                    .zip(&intervals)
                    .any(|(c, &(from, to))| (c.from, c.to) != (from, to))
            {
                return Err(error(
                    218,
                    "carry",
                    "included carry must cover every physical interval and settlement tail, including explicit zeros",
                ));
            }
            for cost in &carry_rows {
                check_cost(&cost.amount, &zero, context)?;
                if cost.from == cost.to && cost.amount.mantissa != 0 {
                    return Err(error(
                        110,
                        "carry",
                        "zero-duration carry must explicitly be zero",
                    ));
                }
                check_source(&cost.source, request.as_known_at)?;
                class = evidence::meet(&class, &cost.source.class);
            }
            CarryTreatment::Included
        }
    };
    shape = shape.saturating_add(carry_rows.len());
    let remaining = work_limit
        .checked_sub(shape as u64)
        .ok_or_else(|| limit("work"))?;
    let mut work = WorkBudget::new(remaining)?;
    let mut projected = Vec::with_capacity(cuts.len());
    for cut in &cuts {
        let physical = cut.harvest.harvest();
        let mut cut_class = evidence::meet(&class, cut.harvest.evidence());
        let lineages: BTreeMap<_, _> = cut
            .harvest
            .lineage()
            .iter()
            .map(|l| (l.stem(), l))
            .collect();
        if lineages.len() != cut.harvest.lineage().len()
            || lineages.len() != cut.harvest.bucking().stems().len()
        {
            return Err(error(
                218,
                "lineage",
                "selected stems and physical lineages must match exactly",
            ));
        }
        for lineage in lineages.values() {
            let represented = lineage
                .removed_tpa()
                .mul(request.stand_acres.fraction(), &mut work)?;
            if represented != WideFrac::from_ratio(lineage.represented_stems()) {
                return Err(error(
                    102,
                    "stand_acres",
                    "cut expansion differs from the common supplied acre area",
                ));
            }
        }
        let mut quantities: BTreeMap<Digest32, (MeasuredQty, EvidenceClass)> = BTreeMap::new();
        for selected in cut.harvest.bucking().stems() {
            let pattern = selected.optimal();
            let lineage = lineages
                .get(&pattern.stem())
                .ok_or_else(|| error(218, "lineage", "selected stem has no removal lineage"))?;
            if pattern.draw() != physical.context.list.realization
                || pattern.weight() != lineage.represented_stems()
            {
                return Err(error(
                    218,
                    "draw",
                    "selected pattern draw or expansion differs from its physical cut",
                ));
            }
            for arc in pattern.arcs() {
                quantity_record(arc.quantity(), context.quantities).map_err(product_error)?;
                let Some(destination) = arc.destination() else {
                    continue;
                };
                // BuckedArc.quantity is already multiplied by represented
                // stems in optimize_bucking. Multiplying again fabricates wood.
                match quantities.get_mut(&destination.product) {
                    None => {
                        quantities.insert(
                            destination.product,
                            (arc.quantity().clone(), arc.evidence().clone()),
                        );
                    }
                    Some((quantity, quality)) => {
                        same_coordinate(quantity, arc.quantity(), context.quantities)
                            .map_err(product_error)?;
                        *quantity = MeasuredQty::from_fraction(
                            quantity
                                .fraction()
                                .add(arc.quantity().fraction(), &mut work)?,
                            quantity.unit(),
                            quantity.measurand().clone(),
                            context.quantities,
                        )
                        .map_err(|e| error(109, "quantity", e.to_string()))?;
                        *quality = evidence::meet(quality, arc.evidence());
                    }
                }
            }
        }
        let prices: BTreeMap<_, _> = cut.owner_prices.iter().map(|p| (p.product, p)).collect();
        if prices.len() != cut.owner_prices.len()
            || prices.len() != quantities.len()
            || prices.keys().ne(quantities.keys())
        {
            return Err(error(
                218,
                "owner_prices",
                "supply exactly one owner price per selected sale product; no waste prices",
            ));
        }
        let mut priced = Vec::with_capacity(prices.len());
        let mut exact = WideFrac::integer(0);
        for (product, (quantity, quality)) in quantities {
            let price = prices[&product];
            check_cost(&price.amount, &zero, context)?;
            check_source(&price.source, request.as_known_at)?;
            let admitted = products.spec_current(product).map_err(product_error)?;
            same_coordinate(&quantity, &price.per, context.quantities).map_err(product_error)?;
            same_coordinate(admitted.coordinate(), &price.per, context.quantities)
                .map_err(product_error)?;
            if price.per.fraction().is_zero() {
                return Err(error(
                    110,
                    "owner_price.per",
                    "owner price denominator must be positive",
                ));
            }
            let amount = major(&price.amount, scale, &mut work)?.mul(
                &quantity.fraction().div(price.per.fraction(), &mut work)?,
                &mut work,
            )?;
            exact = exact.add(&amount, &mut work)?;
            let product_class = evidence::meet(
                &evidence::meet(&cut_class, &quality),
                &evidence::meet(
                    &price.source.class,
                    &products
                        .effective_evidence(product)
                        .map_err(product_error)?,
                ),
            );
            cut_class = evidence::meet(&cut_class, &product_class);
            priced.push(PricedHarvestProduct {
                event: cut.event,
                product,
                quantity,
                price: price.clone(),
                exact_proceeds: amount,
                evidence: product_class,
            });
        }
        let (gross, gross_rounding) = Money::from_fraction(
            &exact,
            zero.unit.clone(),
            zero.basis,
            Some(rounding),
            context.money_bases,
            context.currency_units,
            &mut work,
        )?;
        let gross_exact = major(&gross, scale, &mut work)?;
        let mut schedule: Vec<_> = cut.settlements.iter().collect();
        schedule.sort_by_key(|p| p.at);
        if schedule.windows(2).any(|p| p[0].at == p[1].at) {
            return Err(error(218, "settlements", "payment dates must be unique"));
        }
        let mut cumulative = WideFrac::integer(0);
        let mut paid = 0i128;
        let mut payments = Vec::with_capacity(schedule.len());
        for payment in schedule {
            if payment.at < physical.context.from
                || payment.at > request.horizon_end
                || payment.share <= Ratio::ZERO
                || payment.share > Ratio::ONE
            {
                return Err(error(
                    110,
                    "settlements",
                    "supply positive shares and dates from cut through cash horizon",
                ));
            }
            cumulative = cumulative.add(&WideFrac::from_ratio(payment.share), &mut work)?;
            if cumulative.cmp(&WideFrac::integer(1), &mut work)? == std::cmp::Ordering::Greater {
                return Err(error(110, "settlements", "payment shares exceed one"));
            }
            let target = gross_exact.mul(&cumulative, &mut work)?;
            let (rounded, cumulative_rounding) = Money::from_fraction(
                &target,
                zero.unit.clone(),
                zero.basis,
                Some(rounding),
                context.money_bases,
                context.currency_units,
                &mut work,
            )?;
            let mut amount = rounded.clone();
            amount.mantissa = rounded
                .mantissa
                .checked_sub(paid)
                .ok_or_else(|| error(111, "settlements", "allocated payment overflows"))?;
            if amount.mantissa < 0 {
                return Err(error(
                    101,
                    "settlements",
                    "monotone payment allocation became negative",
                ));
            }
            paid = rounded.mantissa;
            payments.push(AllocatedPayment {
                at: payment.at,
                share: payment.share,
                amount,
                cumulative_rounding,
            });
        }
        if cumulative != WideFrac::integer(1) || paid != gross.mantissa {
            return Err(error(
                110,
                "settlements",
                "payment shares must sum exactly to one and conserve rounded gross",
            ));
        }
        class = evidence::meet(&class, &cut_class);
        projected.push(CutCashProjection {
            event: cut.event,
            cut_at: physical.context.from,
            harvest: cut.harvest.digest(),
            products: priced,
            gross,
            rounding: gross_rounding,
            payments,
            evidence: cut_class,
        });
    }
    let input_bytes = record::inputs(
        request,
        &cuts,
        &costs,
        &carry_rows,
        physical_record,
        context,
        rounding,
    )?;
    let inputs = Digest32::derive("fforest-market/value/physical-cash-inputs-v1", &input_bytes);
    let value_source = ValueSource {
        reference: EvidenceRef { digest: inputs },
        class: class.clone(),
    };
    let tag = CashTag::Scenario { draw: request.draw };
    let mut lines = Vec::new();
    for cut in &projected {
        for payment in &cut.payments {
            lines.push(CashLine {
                cash: DatedCash {
                    amount: payment.amount.clone(),
                    settlement_at: payment.at,
                },
                available_at: request.as_known_at,
                source: value_source.clone(),
                tag,
                purpose: CashPurpose::Operating,
            });
        }
    }
    for cost in costs {
        lines.push(CashLine {
            cash: DatedCash {
                amount: expense(&cost.amount),
                settlement_at: cost.at,
            },
            available_at: request.as_known_at,
            source: value_source.clone(),
            tag,
            purpose: CashPurpose::Operating,
        });
    }
    for cost in carry_rows {
        lines.push(CashLine {
            cash: DatedCash {
                amount: expense(&cost.amount),
                settlement_at: cost.to,
            },
            available_at: request.as_known_at,
            source: value_source.clone(),
            tag,
            purpose: CashPurpose::Carry,
        });
    }
    if lines.is_empty() {
        lines.push(CashLine {
            cash: DatedCash {
                amount: zero.clone(),
                settlement_at: spec.context.from,
            },
            available_at: request.as_known_at,
            source: value_source.clone(),
            tag,
            purpose: CashPurpose::Operating,
        });
    }
    // Equal-date source order is already canonical: cut ID, action ID, interval.
    lines.sort_by_key(|line| line.cash.settlement_at);
    let mut result = PhysicalCashProjection {
        cash: CashSet::admitted_scenario(
            DcfBasis {
                world: spec.context.world.clone(),
                cash: request.cash_basis.clone(),
                unit: zero.unit,
                money: zero.basis,
            },
            lines,
            inputs,
            request.as_known_at,
            class.clone(),
            scale,
            request.draw,
            vec![Digest32::derive(
                "fforest-market/value/physical-cash-list-source-v1",
                &canonical::encode(&fforest_core::canonical::obj([
                    ("world", spec.context.world.to_value()),
                    (
                        "list",
                        fforest_core::canonical::obj([
                            ("realization", spec.context.list.realization.to_value()),
                            ("particle", spec.context.list.particle.to_value()),
                            ("stand", spec.context.list.stand.to_value()),
                        ]),
                    ),
                ]))?,
            )],
        ),
        cuts: projected,
        carry,
        evidence: class,
        inputs,
        input_bytes,
        bytes: Vec::new(),
        digest: Digest32([0; 32]),
        work_used: shape as u64 + work.used(),
    };
    result.bytes = record::result(&result)?;
    result.digest = Digest32::derive(
        "fforest-market/value/physical-cash-projection-v1",
        &result.bytes,
    );
    Ok(result)
}

fn admit_area(area: &MeasuredQty, registry: &UnitRegistry) -> Result<(), ValuationError> {
    quantity_record(area, registry).map_err(product_error)?;
    let reference =
        UnitRegistry::embedded().map_err(|e| error(109, "stand_acres", e.to_string()))?;
    if area.unit() != MeasUnit(9)
        || area.measurand().kind != QuantityKind::Area
        || !area.measurand().bases.is_empty()
        || area.fraction().is_zero()
        || registry.row(MeasUnit(9)) != reference.row(MeasUnit(9))
    {
        return Err(error(
            109,
            "stand_acres",
            "supply positive area in the immutable admitted acre coordinate",
        ));
    }
    Ok(())
}
fn check_cost(
    value: &Money,
    template: &Money,
    context: &MarketContext<'_>,
) -> Result<(), ValuationError> {
    value.cmp_value(template, context.money_bases, context.currency_units)?;
    if value.mantissa < 0 {
        return Err(error(
            110,
            "amount",
            "owner prices and expenses must be nonnegative",
        ));
    }
    Ok(())
}
fn major(value: &Money, scale: u8, work: &mut WorkBudget) -> Result<WideFrac, ValuationError> {
    Ok(WideFrac::new(
        WideInt::from_i128(value.mantissa),
        WideInt::from_u128(10).pow(u128::from(scale), work)?,
        work,
    )?)
}
fn expense(value: &Money) -> Money {
    Money {
        mantissa: -value.mantissa,
        ..value.clone()
    }
}
fn available(at: ForestTime, as_of: ForestTime) -> Result<(), ValuationError> {
    if at > as_of {
        Err(error(
            108,
            "availability",
            "input was unavailable at the projection knowledge cutoff",
        ))
    } else {
        Ok(())
    }
}
fn check_source(source: &ProjectionSource, as_of: ForestTime) -> Result<(), ValuationError> {
    canonical::to_bytes(&source.class)?;
    available(source.available_at, as_of)
}
fn error(code: u16, field: &str, detail: impl Into<String>) -> ValuationError {
    ValuationError::new(
        refusal::code(code),
        &format!("value.physical_cash.{field}"),
        detail,
    )
}
fn limit(detail: &str) -> ValuationError {
    error(242, "bound", detail)
}
fn product_error(e: ProductError) -> ValuationError {
    error(e.code().0, e.field(), e.detail())
}
