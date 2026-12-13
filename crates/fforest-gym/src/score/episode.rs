//! Trace-bound operating cash from supplied annual episodes (partial BD-239).
//!
//! This endpoint values explicit payments and explicit expenses only. Standing
//! trees, unsold wood, receivables and obligations remain visible and unvalued.
//! There is no terminal-mark input, total-owner-value claim or promotion API.

mod commerce;
mod record;

pub use commerce::{RecordedCommercialCosts, recorded_commercial_costs};

use super::{
    BoundedError, ScoreCoordinate, ScoreEnclosure, ScoreNormalization, discounted_enclosure,
};
use crate::{
    env::{AnnualEnvironment, EndKind, PlantByObligation, StepReceipt},
    wire::{DecisionTier, TierAction},
};
use fforest_core::{
    ids::{ContractId, Digest32, EvidenceRef, LotId, RightsBundleRef, ScenarioDrawId, WorldKind},
    kernelctl::{DeterminismClass, KernelCtl, KernelStop, WorkBudget as LogicalBudget},
    money::{
        DatedCash, FaUnitScales, Money, MoneyBasisBook, RateClaim, Rounding,
        wide::{WideError, WideFrac, WorkBudget},
    },
    refusal::RefusalCode,
    time::ForestTime,
    units::{EvidenceClass, MeasuredQty, UnitRegistry},
};
use fforest_growth::state::TreeListKey;
use fforest_market::{
    contracts::{CashReceipt, CashReceiptKind, CashReport, InvoiceRecord},
    value::dcf::{
        CarryTreatment, CashLine, CashPurpose, CashSet, CashTag, DcfBasis, DcfError, DcfRequest,
        DcfValuation, ValueSource, discounted_cash_flow,
    },
    woodflow::{
        CustodyExitKind, CustodyState, DeliveryInvoicingReport, HarvestCustodyReport, HaulError,
        harvest_bucking::HarvestBuckingReport,
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub const MAX_EPISODE_STEPS: usize = 4096;
pub const MAX_EPISODE_CUTS: usize = 256;
pub const MAX_EPISODE_CONTRACTS: usize = 256;
pub const MAX_EPISODE_ROWS: usize = 65_536;
pub const MAX_EPISODE_INPUT_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_EPISODE_RECORD_BYTES: usize = 32 * 1024 * 1024;
/// The report includes native floating-point terminal forest summaries. Its
/// monetary DCF and score enclosure retain their exact/outward arithmetic.
pub const EPISODE_DETERMINISM: DeterminismClass = DeterminismClass::DeterministicPerIsa;

/// The endpoint is frozen before the first decision. It fixes total-money
/// coordinates, rights inventory and discount convention; it never values the
/// rights. No user-defined normalization or terminal mark is accepted here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatingCashEndpoint {
    pub basis: DcfBasis,
    pub draw: ScenarioDrawId,
    pub rights: Vec<RightsBundleRef>,
    pub rate: RateClaim,
    pub rate_source: ValueSource,
    pub rate_available_at: ForestTime,
    pub source: ValueSource,
    pub available_at: ForestTime,
    pub rounding: Rounding,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ActionExpenseKey {
    pub step: Digest32,
    pub tier: DecisionTier,
    pub ordinal: u32,
}
/// One explicit nonnegative expense for each applied non-abstention intent,
/// including zero. Cash is negative and dated at the supplied settlement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionExpense {
    pub action: ActionExpenseKey,
    pub at: ForestTime,
    pub amount: Money,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpisodeCarryCost {
    pub from: ForestTime,
    pub to: ForestTime,
    pub amount: Money,
    pub source: ValueSource,
    pub available_at: ForestTime,
}
#[derive(Clone, Copy)]
pub enum EpisodeCarry<'a> {
    Excluded {
        source: &'a ValueSource,
        available_at: ForestTime,
    },
    /// Exactly one row per annual interval; paid at the interval's closing.
    Included(&'a [EpisodeCarryCost]),
}
/// The original immutable cut and its stock ingress remain tied together even
/// when the standing forest has since grown or been replanted.
pub struct EpisodeHarvest<'a> {
    pub bucking: &'a HarvestBuckingReport,
    pub ingress: &'a HarvestCustodyReport,
}
/// Invoicing was checked against the final custody snapshot. Later payments
/// may extend that replay, preserving every existing invoice and receipt.
pub struct EpisodeContract<'a> {
    pub invoicing: &'a DeliveryInvoicingReport,
    pub cash: &'a CashReport,
}
#[derive(Clone)]
pub struct OperatingCashRequest<'a, S> {
    pub environment: &'a AnnualEnvironment<S>,
    pub steps: &'a [&'a StepReceipt],
    pub harvests: &'a [EpisodeHarvest<'a>],
    pub custody: &'a CustodyState,
    pub contracts: &'a [EpisodeContract<'a>],
    pub action_expenses: &'a [ActionExpense],
    pub carry: EpisodeCarry<'a>,
    pub endpoint: &'a OperatingCashEndpoint,
    /// Retrospective report availability, distinct from each actor decision.
    pub report_at: ForestTime,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerminalStandInventory {
    pub list: TreeListKey,
    pub management_age_y: u16,
    pub records: usize,
    pub trees_per_acre: f64,
    pub basal_area_ft2_ac: f64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalWoodLot {
    pub lot: LotId,
    pub product: Digest32,
    pub quantity: MeasuredQty,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalReceivable {
    pub contract: ContractId,
    pub invoice: Digest32,
    pub delivery: Digest32,
    pub open_principal: Money,
    pub held: Money,
    pub due_at: ForestTime,
}
/// Actual customer cash still awaiting a delivery-backed invoice application.
/// No refund date, legal remedy or value for this obligation is inferred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalAdvance {
    pub contract: ContractId,
    pub unapplied: Money,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TerminalInventory {
    pub at: ForestTime,
    pub forest: Digest32,
    pub clock: Digest32,
    pub custody: Digest32,
    pub stands: Vec<TerminalStandInventory>,
    pub unsold_wood: Vec<TerminalWoodLot>,
    pub uninvoiced_deliveries: Vec<Digest32>,
    pub receivables: Vec<TerminalReceivable>,
    pub unapplied_advances: Vec<TerminalAdvance>,
    pub regeneration: Vec<PlantByObligation>,
}

#[derive(Debug)]
pub struct OperatingCashReport {
    pub(super) world: WorldKind,
    pub(super) draw: ScenarioDrawId,
    pub(super) report_at: ForestTime,
    environment: Digest32,
    policy: Digest32,
    trace: Digest32,
    endpoint: Digest32,
    coordinate: ScoreCoordinate,
    cash: CashSet,
    valuation: DcfValuation,
    enclosure: ScoreEnclosure,
    inventory: TerminalInventory,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}
impl OperatingCashReport {
    pub fn determinism(&self) -> DeterminismClass {
        EPISODE_DETERMINISM
    }
    pub fn environment(&self) -> Digest32 {
        self.environment
    }
    pub fn policy(&self) -> Digest32 {
        self.policy
    }
    pub fn trace_root(&self) -> Digest32 {
        self.trace
    }
    pub fn endpoint(&self) -> Digest32 {
        self.endpoint
    }
    pub fn coordinate(&self) -> &ScoreCoordinate {
        &self.coordinate
    }
    pub fn cash(&self) -> &CashSet {
        &self.cash
    }
    pub fn valuation(&self) -> &DcfValuation {
        &self.valuation
    }
    /// Partial operating-cash endpoint only. This excludes every item in
    /// terminal_inventory; it is never a complete ownership-value enclosure.
    pub fn operating_enclosure(&self) -> &ScoreEnclosure {
        &self.enclosure
    }
    pub fn terminal_inventory(&self) -> &TerminalInventory {
        &self.inventory
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn remaining_budget(&self) -> LogicalBudget {
        self.remaining
    }
}

#[derive(Debug)]
pub enum EpisodeCashError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Dcf(DcfError),
    Haul(HaulError),
    Score(BoundedError),
    Arithmetic(WideError),
    Stopped(KernelStop),
}
fn invalid(code: u16, field: &'static str, detail: &'static str) -> EpisodeCashError {
    EpisodeCashError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}
impl EpisodeCashError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Dcf(e) => e.code(),
            Self::Haul(e) => e.code(),
            Self::Score(e) => e.code(),
            Self::Arithmetic(e) => e.code(),
            Self::Stopped(_) => RefusalCode(624),
        }
    }
}
impl fmt::Display for EpisodeCashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for EpisodeCashError {}
impl From<DcfError> for EpisodeCashError {
    fn from(e: DcfError) -> Self {
        Self::Dcf(e)
    }
}
impl From<HaulError> for EpisodeCashError {
    fn from(e: HaulError) -> Self {
        Self::Haul(e)
    }
}
impl From<BoundedError> for EpisodeCashError {
    fn from(e: BoundedError) -> Self {
        Self::Score(e)
    }
}
impl From<WideError> for EpisodeCashError {
    fn from(e: WideError) -> Self {
        Self::Arithmetic(e)
    }
}
impl From<KernelStop> for EpisodeCashError {
    fn from(e: KernelStop) -> Self {
        Self::Stopped(e)
    }
}

/// Available only to the checked parent/continuation join. Exact parent
/// payments may fund a later decision without becoming revenue a second time.
/// The original valuation date remains fixed across the physical handoff.
pub(super) struct ContinuationCashContext<'a> {
    pub valuation_at: ForestTime,
    pub opening: ForestTime,
    /// Present only after the cumulative tail passed the immutable custody
    /// extension check against the already evaluated source snapshot.
    pub parent_custody: Option<&'a CustodyState>,
    pub parent_receipts: BTreeMap<(ContractId, Digest32), &'a CashReceipt>,
    pub parent_contracts: BTreeMap<ContractId, ContinuationContract<'a>>,
    pub parent_invoices: BTreeMap<Digest32, ContractId>,
    pub parent_deliveries: BTreeMap<Digest32, ContractId>,
}

/// These reports have already passed the complete source custody/cash join.
/// A tail may collect old invoices or append invoices for additional retained
/// deliveries, while preserving the complete original financial history.
pub(super) struct ContinuationContract<'a> {
    pub invoicing: &'a DeliveryInvoicingReport,
    pub cash: &'a CashReport,
}

/// A pure checked join: no forest, custody, contract or environment mutation.
/// It cannot turn a due date, recognized revenue, invoice or remaining asset
/// into cash. All terminal rights deliberately remain PartialValue in DCF.
pub fn evaluate_operating_cash<S: Clone>(
    ctl: &KernelCtl<'_>,
    request: &OperatingCashRequest<'_, S>,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<OperatingCashReport, EpisodeCashError> {
    evaluate_operating_cash_scoped(ctl, request, bases, units, quantities, work_limit, None)
}

pub(super) fn evaluate_operating_cash_scoped<S: Clone>(
    ctl: &KernelCtl<'_>,
    request: &OperatingCashRequest<'_, S>,
    bases: &MoneyBasisBook,
    units: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
    continuation: Option<&ContinuationCashContext<'_>>,
) -> Result<OperatingCashReport, EpisodeCashError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    if !EPISODE_DETERMINISM.satisfies(ctl.determinism) {
        return Err(invalid(
            612,
            "episode.determinism",
            "native terminal summaries cannot claim stronger determinism",
        ));
    }
    let mut arithmetic = WorkBudget::new(work_limit)?;
    let env = request.environment;
    let endpoint = request.endpoint;
    if env.continuation().is_some() != continuation.is_some() {
        return Err(invalid(
            612,
            "episode.continuation",
            "a continued environment requires its checked parent cash and handoff",
        ));
    }
    if request.steps.is_empty()
        || request.steps.len() > MAX_EPISODE_STEPS
        || request.harvests.len() > MAX_EPISODE_CUTS
        || request.contracts.len() > MAX_EPISODE_CONTRACTS
        || request.action_expenses.len() > MAX_EPISODE_ROWS
        || endpoint.rights.len() > 64
    {
        return Err(invalid(
            624,
            "episode.rows",
            "episode roster exceeds its bound",
        ));
    }
    let mut rows = request.steps.len() + request.harvests.len() + request.action_expenses.len();
    // Density summaries visit every terminal physical record, including hold
    // forests with no merchandising. Charge them before any large allocation.
    rows = rows.saturating_add(
        env.slab()
            .keys()
            .iter()
            .map(|k| env.slab().stand(k).expect("private roster").records().len())
            .sum::<usize>(),
    );
    let mut input_bytes = 0usize;
    for step in request.steps {
        rows = rows
            .saturating_add(step.actions().len())
            .saturating_add(step.growth().stands().len());
        input_bytes = input_bytes.saturating_add(step.supplied_bytes().len());
    }
    for h in request.harvests {
        rows = rows
            .saturating_add(h.ingress.lots().len())
            .saturating_add(h.ingress.waste().len());
        input_bytes = input_bytes
            .saturating_add(h.bucking.inputs_p8().len())
            .saturating_add(h.ingress.p8_bytes().len());
    }
    for c in request.contracts {
        rows = rows
            .saturating_add(c.cash.invoices().len())
            .saturating_add(c.cash.receipts().len())
            .saturating_add(c.cash.recognitions().len());
        input_bytes = input_bytes
            .saturating_add(c.cash.p8_bytes().len())
            .saturating_add(c.invoicing.p8_bytes().len())
            .saturating_add(c.cash.inputs_p8().len())
            .saturating_add(c.invoicing.cash_report().inputs_p8().len());
    }
    rows = rows
        .saturating_add(request.custody.origin_lots().len())
        .saturating_add(request.custody.active_lots().len())
        .saturating_add(request.custody.history().len())
        .saturating_add(request.custody.exits().len());
    if let EpisodeCarry::Included(costs) = &request.carry {
        rows = rows.saturating_add(costs.len());
    }
    if rows > MAX_EPISODE_ROWS || input_bytes > MAX_EPISODE_INPUT_BYTES {
        return Err(invalid(
            624,
            "episode.rows",
            "joined inputs exceed row or byte ceiling",
        ));
    }
    meter.charge(LogicalBudget {
        stand_years: 0,
        solver_iters: rows as u64,
    })?;
    check_source(&endpoint.source)?;
    check_source(&endpoint.rate_source)?;
    if endpoint.rounding.site.as_str().len() > 1024 {
        return Err(invalid(
            624,
            "episode.rounding",
            "rounding site exceeds text bound",
        ));
    }
    if ctl.now != request.report_at || env.end() != Some(EndKind::ExternalTruncation) {
        return Err(invalid(
            612,
            "episode.end",
            "a completed external-horizon episode and current report time are required",
        ));
    }
    let horizon = env.boundary().at;
    let first = request.steps[0];
    let opening = first.growth().stands()[0].opening().context.from;
    let valuation_at = continuation.map_or(opening, |context| context.valuation_at);
    if request.report_at < horizon
        || endpoint.available_at > opening
        || endpoint.rate_available_at > opening
        || endpoint.rate.valuation_at != valuation_at
        || continuation
            .is_some_and(|context| context.opening != opening || context.valuation_at >= opening)
        || endpoint.basis.cash.per.is_some()
        || endpoint.basis.unit.code.len() > 32
        || !matches!(endpoint.basis.world, WorldKind::Sim { .. })
        || endpoint.basis.world != env.clock().entries()[0].context.world
    {
        return Err(invalid(
            108,
            "episode.endpoint",
            "freeze a total-cash Sim endpoint at the physical opening",
        ));
    }
    let scale = units
        .scale(&endpoint.basis.unit)
        .map_err(BoundedError::from)?;
    if endpoint.rounding.scale != scale || endpoint.rate.basis != endpoint.basis.money {
        return Err(invalid(
            115,
            "episode.endpoint",
            "discount, money and rounding coordinates differ",
        ));
    }
    let mut trace = env.binding();
    let mut previous = None;
    let mut cuts = BTreeMap::new();
    let mut actions = BTreeSet::new();
    let mut intervals = Vec::new();
    for (index, step) in request.steps.iter().enumerate() {
        meter.checkpoint()?;
        if step.environment_binding() != env.binding()
            || previous.is_some_and(|p| p != step.opening())
            || (index + 1 < request.steps.len() && step.end().is_some())
        {
            return Err(invalid(
                612,
                "episode.trace",
                "foreign, omitted, duplicated or reordered annual step",
            ));
        }
        let mut chain = Vec::with_capacity(64);
        chain.extend_from_slice(&trace.0);
        chain.extend_from_slice(&step.digest().0);
        trace = Digest32::derive("FFOREST-SUPPLIED-ENV-1/trace", &chain);
        if trace != step.trace_root() {
            return Err(invalid(
                612,
                "episode.trace",
                "incomplete annual trace chain",
            ));
        }
        previous = Some(step.closing());
        let stand = &step.growth().stands()[0];
        intervals.push((stand.opening().context.from, stand.closing().context.from));
        for stand in step.growth().stands() {
            if let Some(cut) = stand.harvest().filter(|h| !h.report().removals.is_empty())
                && cuts.insert(cut.report().source, cut).is_some()
            {
                return Err(invalid(
                    218,
                    "episode.harvest",
                    "physical cut occurrence appears twice",
                ));
            }
        }
        for action in step.actions() {
            if !action.applied {
                return Err(invalid(
                    606,
                    "episode.action",
                    "unapplied intent in successful trace",
                ));
            }
            if !matches!(action.proposed.action, TierAction::Abstain { .. }) {
                actions.insert(ActionExpenseKey {
                    step: step.digest(),
                    tier: action.proposed.tier,
                    ordinal: action.proposed.ordinal,
                });
            }
        }
    }
    let last = request.steps.last().expect("nonempty steps");
    if trace != env.trace_root()
        || last.end() != env.end()
        || last.observation() != env.observation()
        || last.growth().closing_slab() != env.slab().digest()
        || last.growth().closing_clock() != env.clock().digest()
    {
        return Err(invalid(
            612,
            "episode.trace",
            "annual trace does not close at the supplied environment",
        ));
    }
    // Costs and funding already committed by the annual commercial kernel
    // cannot be replaced by cheaper or unrelated retrospective scoring inputs.
    commerce::validate(request, continuation, &mut meter, work_limit)?;
    if request.custody.context().world() != &endpoint.basis.world
        || request.custody.at() != horizon
        || request.custody.as_of() > request.report_at
        || !request.custody.harvest_admissions().is_empty()
    {
        return Err(invalid(
            114,
            "episode.custody",
            "custody must close at the same world/horizon using this harvest ingress path",
        ));
    }
    let custody_bytes = request.custody.p8_bytes()?;
    if input_bytes.saturating_add(custody_bytes.len()) > MAX_EPISODE_INPUT_BYTES {
        return Err(invalid(
            624,
            "episode.custody",
            "custody input exceeds byte ceiling",
        ));
    }
    let custody_digest = request.custody.digest()?;
    let mut harvest_sources = BTreeSet::new();
    let parent_custody = continuation.and_then(|context| context.parent_custody);
    let mut origin_lots: BTreeSet<_> = parent_custody
        .into_iter()
        .flat_map(|custody| custody.origin_lots().keys().copied())
        .collect();
    let mut ingresses: BTreeSet<_> = parent_custody
        .into_iter()
        .flat_map(|custody| custody.harvest_receipts().keys().copied())
        .collect();
    for h in request.harvests {
        meter.checkpoint()?;
        let source = h.bucking.harvest().source;
        if !harvest_sources.insert(source)
            || cuts.get(&source).map(|cut| cut.report()) != Some(h.bucking.harvest())
            || h.ingress.bucking() != h.bucking.digest()
            || !ingresses.insert(h.ingress.occurrence())
        {
            return Err(invalid(
                214,
                "episode.harvest",
                "every immutable physical cut must match exactly one bucking/ingress receipt",
            ));
        }
        if let Some(resources) = env.harvest_resources() {
            let cut = cuts[&source];
            let acres = resources
                .stand_acres(&cut.report().context.list.stand)
                .ok_or_else(|| {
                    invalid(
                        214,
                        "episode.harvest_resources",
                        "the actual cut must retain its frozen stand-area declaration",
                    )
                })?;
            let physical = cut
                .exact_use(
                    acres,
                    quantities,
                    work_limit.min(meter.remaining().solver_iters),
                )
                .map_err(|error| {
                    invalid(
                        error.code().0,
                        "episode.harvest_resources",
                        "the actual cut's frozen physical quantity could not be checked",
                    )
                })?;
            meter.step_solver_iters(physical.work_used())?;
            let mut comparison = WorkBudget::new(work_limit.min(meter.remaining().solver_iters))?;
            let mut merchandised = WideFrac::integer(0);
            for row in h.bucking.lineage() {
                meter.checkpoint()?;
                merchandised = merchandised.add(
                    &WideFrac::from_ratio(row.represented_stems()),
                    &mut comparison,
                )?;
            }
            let same = merchandised.cmp(physical.represented_stems(), &mut comparison)?;
            meter.step_solver_iters(comparison.used())?;
            if !same.is_eq() {
                return Err(invalid(
                    214,
                    "episode.harvest_resources",
                    "merchandising must use the same stand area and actual removed stems as operational resource accounting",
                ));
            }
        }
        let stored = request
            .custody
            .harvest_receipts()
            .get(&h.ingress.occurrence())
            .ok_or_else(|| {
                invalid(
                    218,
                    "episode.custody",
                    "cut ingress is missing from final custody history",
                )
            })?;
        if stored.digest() != h.ingress.ingress()
            || stored.bucking() != h.bucking.digest()
            || stored.harvest() != h.ingress.harvest()
        {
            return Err(invalid(
                214,
                "episode.custody",
                "final custody changed the committed cut ingress",
            ));
        }
        for link in h.ingress.lots() {
            if !origin_lots.insert(link.lot()) {
                return Err(invalid(
                    218,
                    "episode.lot",
                    "one original cut lot was counted twice",
                ));
            }
            let original = request
                .custody
                .origin_lots()
                .get(&link.lot())
                .ok_or_else(|| {
                    invalid(
                        218,
                        "episode.lot",
                        "final custody omitted an original cut lot",
                    )
                })?;
            if original.product() != link.destination().product
                || original.quantity() != link.quantity()
            {
                return Err(invalid(
                    214,
                    "episode.lot",
                    "origin stock differs from selected harvest output",
                ));
            }
        }
    }
    if harvest_sources.len() != cuts.len()
        || ingresses.len() != request.custody.harvest_receipts().len()
        || origin_lots.len() != request.custody.origin_lots().len()
    {
        return Err(invalid(
            218,
            "episode.harvest",
            "source plus current cut/ingress/origin-stock rosters must cover custody exactly",
        ));
    }
    let delivered: BTreeSet<_> = request
        .custody
        .exits()
        .iter()
        .filter(|e| e.kind() == CustodyExitKind::Delivered)
        .map(|e| e.event())
        .collect();
    let mut invoices = BTreeSet::new();
    let mut receipt_sources = BTreeSet::new();
    let mut invoiced_deliveries = BTreeSet::new();
    let mut contract_ids = BTreeSet::new();
    let mut cash_sets = Vec::new();
    let mut receivables = Vec::new();
    let mut unapplied_advances = Vec::new();
    for c in request.contracts {
        meter.checkpoint()?;
        let inherited =
            continuation.and_then(|context| context.parent_contracts.get(c.cash.contract()));
        if let Some(context) =
            continuation.filter(|context| context.parent_custody.is_some() && inherited.is_none())
            && (c
                .cash
                .invoices()
                .iter()
                .any(|invoice| invoice.issued_at() <= context.opening)
                || c.cash
                    .receipts()
                    .iter()
                    .any(|receipt| receipt.cash().settlement_at <= context.opening)
                || c.cash
                    .recognitions()
                    .iter()
                    .any(|recognition| recognition.at() <= context.opening))
        {
            return Err(invalid(
                108,
                "episode.contract.cutoff",
                "new contracts on inherited custody require financial occurrences strictly after the source horizon",
            ));
        }
        let refreshed =
            inherited.is_some_and(|parent| c.invoicing.digest() != parent.invoicing.digest());
        let admitted = if refreshed {
            c.invoicing.cash_report()
        } else {
            inherited.map_or(c.invoicing.cash_report(), |parent| parent.cash)
        };
        if let Some(parent) = inherited
            && ((c.invoicing.digest() != parent.invoicing.digest()
                && (parent_custody.is_none() || c.invoicing.custody() != custody_digest))
                || c.cash.through() != horizon)
        {
            return Err(invalid(
                218,
                "episode.contract.inherited",
                "refreshed inherited invoicing requires checked cumulative custody and a complete final replay",
            ));
        }
        if ((inherited.is_none() || refreshed) && c.invoicing.custody() != custody_digest)
            || !contract_ids.insert(c.cash.contract().clone())
            || c.cash.contract() != admitted.contract()
            || c.cash.world() != &endpoint.basis.world
            || c.cash.through() != horizon
            || c.cash.as_of() > request.report_at
            || admitted.as_of() > c.cash.as_of()
            || admitted.through() > c.cash.through()
            || c.cash.unit() != &endpoint.basis.unit
            || c.cash.money_basis() != endpoint.basis.money
            || c.cash.currency_scale() != scale
            || c.cash.invoices().len() != admitted.invoices().len()
        {
            return Err(invalid(
                214,
                "episode.contract",
                "foreign, duplicate, incomplete or differently denominated contract replay",
            ));
        }
        if let Some(parent) = inherited {
            if refreshed {
                let used = record::check_continuation_extension(
                    parent.cash,
                    admitted,
                    work_limit.min(meter.remaining().solver_iters),
                )?;
                meter.step_solver_iters(used)?;
            }
            let used = record::check_continuation_extension(
                parent.cash,
                c.cash,
                work_limit.min(meter.remaining().solver_iters),
            )?;
            meter.step_solver_iters(used)?;
        }
        let replay_work = record::check_replay_extension(
            admitted,
            c.cash,
            work_limit.min(meter.remaining().solver_iters),
        )?;
        meter.step_solver_iters(replay_work)?;
        let initial: BTreeMap<_, _> = admitted
            .invoices()
            .iter()
            .map(|i| (i.invoice(), i))
            .collect();
        for invoice in c.cash.invoices() {
            let old = initial.get(&invoice.invoice()).ok_or_else(|| {
                invalid(
                    214,
                    "episode.invoice",
                    "cash replay added an unlinked invoice",
                )
            })?;
            if !same_invoice(old, invoice)
                || ((inherited.is_none() || refreshed)
                    && !delivered.contains(&invoice.operational_source()))
                || continuation.is_some_and(|context| {
                    context
                        .parent_invoices
                        .get(&invoice.invoice())
                        .is_some_and(|owner| owner != c.cash.contract())
                        || context
                            .parent_deliveries
                            .get(&invoice.operational_source())
                            .is_some_and(|owner| owner != c.cash.contract())
                })
                || !invoices.insert(invoice.invoice())
                || !invoiced_deliveries.insert(invoice.operational_source())
            {
                return Err(invalid(
                    214,
                    "episode.invoice",
                    "invoice is detached, changed or duplicated",
                ));
            }
            if invoice.open_principal().mantissa != 0 || invoice.held().mantissa != 0 {
                receivables.push(TerminalReceivable {
                    contract: c.cash.contract().clone(),
                    invoice: invoice.invoice(),
                    delivery: invoice.operational_source(),
                    open_principal: invoice.open_principal().clone(),
                    held: invoice.held().clone(),
                    due_at: invoice.due_at(),
                });
            }
        }
        if c.cash.totals().unapplied_advance.mantissa != 0 {
            unapplied_advances.push(TerminalAdvance {
                contract: c.cash.contract().clone(),
                unapplied: c.cash.totals().unapplied_advance.clone(),
            });
        }
        let prior_receipts: BTreeMap<_, _> = admitted
            .receipts()
            .iter()
            .map(|r| (r.source_id(), r))
            .collect();
        let mut retained = BTreeSet::new();
        for receipt in c.cash.receipts() {
            let linked = receipt.invoice().and_then(|invoice| initial.get(&invoice));
            let admitted_receipt = match receipt.kind() {
                CashReceiptKind::Advance => {
                    receipt.invoice().is_none() && receipt.operational_source().is_none()
                }
                CashReceiptKind::InvoicePayment => linked.is_some_and(|invoice| {
                    receipt.operational_source() == Some(invoice.operational_source())
                        && (inherited.is_some()
                            || delivered.contains(&invoice.operational_source()))
                }),
            };
            if !admitted_receipt || !receipt_sources.insert(receipt.source_id()) {
                return Err(invalid(
                    218,
                    "episode.payment",
                    "cash requires unique occurrences and either an actual advance or an accepted-delivery invoice payment",
                ));
            }
            if let Some(old) = prior_receipts.get(&receipt.source_id()) {
                if *old != receipt {
                    return Err(invalid(
                        214,
                        "episode.payment",
                        "previously admitted payment changed",
                    ));
                }
                retained.insert(receipt.source_id());
            }
        }
        if retained.len() != prior_receipts.len() {
            return Err(invalid(
                214,
                "episode.payment",
                "later replay omitted an already admitted payment",
            ));
        }
        cash_sets.push(if let Some(parent) = inherited {
            let cash = CashSet::from_contract_extension(
                parent.cash,
                c.cash,
                endpoint.basis.cash.clone(),
                bases,
                units,
                work_limit.min(meter.remaining().solver_iters),
            )?;
            let extension = cash.contract_extension().ok_or_else(|| {
                invalid(
                    218,
                    "episode.contract.extension",
                    "continued cash lacks its immutable source and cutoff proof",
                )
            })?;
            meter.step_solver_iters(extension.work_used())?;
            cash
        } else {
            CashSet::from_contract(c.cash, endpoint.basis.cash.clone(), bases, units)?
        });
    }
    let mut expense_rows = Vec::new();
    let mut supplied_actions = BTreeSet::new();
    for cost in request.action_expenses {
        if !actions.contains(&cost.action) || !supplied_actions.insert(cost.action.clone()) {
            return Err(invalid(
                218,
                "episode.expense",
                "cost names a missing or duplicate applied intent",
            ));
        }
        check_cost(
            &cost.amount,
            cost.at,
            cost.available_at,
            opening,
            horizon,
            request.report_at,
            endpoint,
        )?;
        check_source(&cost.source)?;
        let contribution = record::action_expense_id(env.binding(), cost)?;
        expense_rows.push(expense_line(
            &cost.amount,
            cost.at,
            cost.available_at,
            &cost.source,
            contribution,
            endpoint.draw,
            CashPurpose::Operating,
        ));
    }
    if supplied_actions != actions {
        return Err(invalid(
            218,
            "episode.expense",
            "every applied non-abstention intent needs an explicit cost, including zero",
        ));
    }
    let carry = match &request.carry {
        EpisodeCarry::Excluded {
            source,
            available_at,
        } => {
            check_source(source)?;
            if *available_at > opening {
                return Err(invalid(
                    108,
                    "episode.carry",
                    "carry exclusion must be declared at opening",
                ));
            }
            CarryTreatment::Excluded
        }
        EpisodeCarry::Included(costs) => {
            let mut costs: Vec<_> = costs.iter().collect();
            costs.sort_by_key(|c| (c.from, c.to));
            if costs.len() != intervals.len()
                || costs
                    .iter()
                    .zip(&intervals)
                    .any(|(c, &(from, to))| (c.from, c.to) != (from, to))
            {
                return Err(invalid(
                    218,
                    "episode.carry",
                    "explicit carry must cover every annual interval exactly once",
                ));
            }
            for cost in costs {
                check_cost(
                    &cost.amount,
                    cost.to,
                    cost.available_at,
                    opening,
                    horizon,
                    request.report_at,
                    endpoint,
                )?;
                check_source(&cost.source)?;
                let contribution = record::carry_expense_id(env.binding(), cost)?;
                expense_rows.push(expense_line(
                    &cost.amount,
                    cost.to,
                    cost.available_at,
                    &cost.source,
                    contribution,
                    endpoint.draw,
                    CashPurpose::Carry,
                ));
            }
            CarryTreatment::Included
        }
    };
    let endpoint_digest = record::endpoint(endpoint, carry, horizon)?;
    let expense_source = ValueSource {
        reference: EvidenceRef {
            digest: record::expenses(request, endpoint_digest)?,
        },
        class: EvidenceClass::Assumed,
    };
    cash_sets.push(CashSet::scenario_costs(
        endpoint.basis.clone(),
        endpoint.draw,
        expense_rows,
        expense_source,
        request.report_at,
        bases,
        units,
        work_limit,
    )?);
    meter.checkpoint()?;
    let parents: Vec<_> = cash_sets.iter().collect();
    let cash = CashSet::merge_checked(&parents, bases, units, work_limit)?;
    let valuation = discounted_cash_flow(
        &DcfRequest {
            cash: &cash,
            rights: &endpoint.rights,
            terminal: &[],
            carry,
            rate: &endpoint.rate,
            rate_source: &endpoint.rate_source,
            rate_available_at: endpoint.rate_available_at,
            horizon_end: horizon,
            as_known_at: request.report_at,
            require_complete: false,
        },
        bases,
        units,
        &endpoint.rounding,
        work_limit,
    )?;
    let enclosure = discounted_enclosure(valuation.total(), bases, units, &mut arithmetic)?;
    let coordinate = ScoreCoordinate {
        unit: endpoint.basis.unit.clone(),
        scale,
        basis: endpoint.basis.money,
        normalization: ScoreNormalization::PortfolioTotal,
        support: endpoint.basis.cash.support.0,
        valuation_at: endpoint.rate.valuation_at,
        valuation_rule: endpoint_digest,
    };
    // A fully settled source contract need not be replayed solely to cover its
    // old delivered exit in cumulative custody. The checked source already
    // admitted these invoices; retaining that coverage creates no tail cash.
    if let Some(context) = continuation.filter(|context| context.parent_custody.is_some()) {
        invoiced_deliveries.extend(context.parent_deliveries.keys().copied());
    }
    let mut inventory = TerminalInventory {
        at: horizon,
        forest: Digest32(env.slab().digest().0),
        clock: env.clock().digest(),
        custody: custody_digest,
        stands: env
            .stands()
            .iter()
            .map(|s| {
                let stand = env
                    .slab()
                    .stand(&s.list)
                    .expect("private environment roster");
                let density = stand.density();
                TerminalStandInventory {
                    list: s.list.clone(),
                    management_age_y: s.rotation_age_y,
                    records: stand.records().len(),
                    trees_per_acre: density.trees_per_acre,
                    basal_area_ft2_ac: density.basal_area_ft2_ac,
                }
            })
            .collect(),
        unsold_wood: request
            .custody
            .active_lots()
            .values()
            .map(|l| TerminalWoodLot {
                lot: l.id(),
                product: l.product(),
                quantity: l.quantity().clone(),
            })
            .collect(),
        uninvoiced_deliveries: delivered
            .difference(&invoiced_deliveries)
            .copied()
            .collect(),
        receivables,
        unapplied_advances,
        regeneration: env.obligations().to_vec(),
    };
    inventory.receivables.sort_by_key(|r| r.invoice);
    inventory
        .unapplied_advances
        .sort_by(|a, b| a.contract.cmp(&b.contract));
    let mut result = OperatingCashReport {
        world: endpoint.basis.world.clone(),
        draw: endpoint.draw,
        report_at: request.report_at,
        environment: env.binding(),
        policy: env.policy_identity(),
        trace,
        endpoint: endpoint_digest,
        coordinate,
        cash,
        valuation,
        enclosure,
        inventory,
        bytes: Vec::new(),
        digest: Digest32::default(),
        remaining: meter.remaining(),
    };
    result.bytes = record::report(&result, request, quantities)?;
    if result.bytes.len() > MAX_EPISODE_RECORD_BYTES {
        return Err(invalid(
            624,
            "episode.record",
            "episode report exceeds byte ceiling",
        ));
    }
    result.digest = Digest32::derive("FFOREST-SUPPLIED-OPERATING-CASH-1/report", &result.bytes);
    meter.checkpoint()?;
    Ok(result)
}

fn same_invoice(a: &InvoiceRecord, b: &InvoiceRecord) -> bool {
    a.invoice() == b.invoice()
        && a.event() == b.event()
        && a.operational_source() == b.operational_source()
        && a.issued_at() == b.issued_at()
        && a.due_at() == b.due_at()
        && a.basis() == b.basis()
        && a.exact_gross() == b.exact_gross()
        && a.gross() == b.gross()
        && a.holdback() == b.holdback()
        && a.gross_rounding() == b.gross_rounding()
        && a.holdback_rounding() == b.holdback_rounding()
        && a.advance_offset() == b.advance_offset()
        && a.evidence() == b.evidence()
}
fn check_cost(
    amount: &Money,
    at: ForestTime,
    available: ForestTime,
    opening: ForestTime,
    horizon: ForestTime,
    report_at: ForestTime,
    endpoint: &OperatingCashEndpoint,
) -> Result<(), EpisodeCashError> {
    if amount.mantissa < 0
        || amount.unit != endpoint.basis.unit
        || amount.basis != endpoint.basis.money
    {
        return Err(invalid(
            115,
            "episode.cost",
            "explicit expenses must be nonnegative in the endpoint money coordinate",
        ));
    }
    if at < opening || at > horizon || available > report_at {
        return Err(invalid(
            108,
            "episode.cost",
            "expense settlement or availability is outside its admitted interval",
        ));
    }
    Ok(())
}
fn check_source(source: &ValueSource) -> Result<(), EpisodeCashError> {
    // EvidenceRef and AoaId are fixed-width digests, not unbounded labels.
    fforest_core::canonical::to_bytes(&source.class)
        .map_err(|_| invalid(218, "episode.source", "invalid evidence class"))?;
    Ok(())
}
fn expense_line(
    amount: &Money,
    at: ForestTime,
    available_at: ForestTime,
    source: &ValueSource,
    id: Digest32,
    draw: ScenarioDrawId,
    purpose: CashPurpose,
) -> CashLine {
    let mut negative = amount.clone();
    negative.mantissa = -negative.mantissa;
    CashLine {
        cash: DatedCash {
            amount: negative,
            settlement_at: at,
        },
        available_at,
        source: ValueSource {
            reference: EvidenceRef { digest: id },
            class: source.class.clone(),
        },
        tag: CashTag::Scenario { draw },
        purpose,
    }
}
