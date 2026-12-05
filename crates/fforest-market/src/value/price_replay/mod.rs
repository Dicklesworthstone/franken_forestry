//! Execute frozen harvest rules on common, identity-keyed price scenarios.
//!
//! Decisions receive only the most recent effective quote whose release has
//! occurred. Hidden current prices may settle a sale, but never select it.
//! Prices are multiplied by admitted yield before one cash rounding; dated
//! proceeds, explicit holding costs and residual rights then pass through DCF.
//!
//! This is an author-side scenario replay, not a sealed policy runtime, a
//! calibrated forecast, an optimizer, or a continuous-price timing certificate.
//! Supplied declaration dates and evidence references are retained, not
//! authenticated. The complete result contains future path diagnostics and
//! must not be given to a live policy as its observation surface.

mod record;

use super::{
    CashBasis, OneStepTiming, TimingDecision, ValuationError,
    dcf::{
        CarryTreatment, CashLine, CashPurpose, CashSet, CashTag, DcfBasis, DcfError, DcfRequest,
        DcfValuation, TerminalMark, ValueSource, discounted_cash_flow,
    },
};
use crate::market::{
    ExactPrice, MarketContext, NotCalibrated, WorldConditionId,
    process::{
        PricePath, PriceProcess, PriceRelease, ProcessError, ProcessPosition, ProcessPrice,
        SuppliedDrawKey,
    },
    products::{ProductError, quantity_record, same_coordinate},
};
use fforest_claim::{EvidenceClass, claim::evidence};
use fforest_core::{
    canonical::{self, Canonical},
    ids::{ContinuationDigest, Digest32, EvidenceRef, RightsBundleRef, ScenarioDrawId, WorldKind},
    kernelctl::{self, DeterminismClass, KernelCtl, KernelStop},
    money::{
        DatedCash, DayCount, Money, MoneyError, MoneyRoundingRecord, RateClaim, Rounding,
        RoundingRule,
        wide::{WideError, WideFrac, WideInt, WorkBudget},
    },
    rand::{DrawIdentity, DrawIdentityError, PhiloxKey},
    refusal::{self, RefusalCode},
    time::ForestTime,
    units::MeasuredQty,
};
use std::{cmp::Ordering, collections::BTreeSet, fmt};

pub const MAX_REPLAY_STEPS: usize = 512;
pub const MAX_REPLAY_OPPORTUNITIES: usize = 256;
pub const MAX_REPLAY_POLICIES: usize = 64;
pub const MAX_REPLAY_RIGHTS: usize = 64;
pub const MAX_REPLAY_INPUT_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_REPLAY_RECORD_BYTES: usize = 64 * 1024 * 1024;

/// The supplied yield and costs are on the common cash support/denominator.
/// A sale fixes its price at at, then settles at settlement_at. cut_cost is a
/// nonnegative expense at settlement. hold_cost is a nonnegative expense at
/// the NEXT opportunity, incurred only if this opportunity is passed.
///
/// Holding costs are explicit per interval: no annual rate or proration is
/// inferred. The final opportunity has no next interval and must have zero
/// hold_cost. Cutting ends all later costs and opportunities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestOpportunity {
    pub at: ForestTime,
    pub settlement_at: ForestTime,
    pub yield_quantity: MeasuredQty,
    pub cut_cost: Money,
    pub hold_cost: Money,
}

/// A residual asset after timber disposal, marked once at sale settlement.
/// Its rights must be disjoint from timber_rights. The amount is supplied on
/// the cash basis and already uses the declared carry treatment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidualValue {
    pub rights: Vec<RightsBundleRef>,
    pub amount: Money,
    pub continuation: ContinuationDigest,
}

/// Common assumptions known at the replay's origin. Only Sim worlds are
/// accepted: generated scenarios cannot masquerade as actual receipts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestEconomics {
    pub basis: DcfBasis,
    pub timber_rights: Vec<RightsBundleRef>,
    pub residual: Option<ResidualValue>,
    pub carry: CarryTreatment,
    pub source: ValueSource,
    pub available_at: ForestTime,
    pub rate: RateClaim,
    pub rate_source: ValueSource,
    pub rate_available_at: ForestTime,
}

/// Ties at a threshold cut. A threshold without a visible quote holds.
/// OneStep uses the exact algebraic crossing, including its direction, and
/// retains the entire source timing result. It does not assert that the
/// supplied affine timing law is the true law of the simulated price process.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum HarvestRule {
    Hold,
    Cut,
    PriceAtLeast(Money),
    PriceAtMost(Money),
    OneStep(OneStepTiming),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedHarvestRule {
    pub at: ForestTime,
    pub rule: HarvestRule,
}

/// A complete rule table frozen before replay. Every opportunity has exactly
/// one dated rule and the last is explicitly Cut. A missing quote is not an
/// implicit sale, and an omitted row is not an implicit hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredHarvestPolicy {
    pub id: Digest32,
    pub declared_at: ForestTime,
    pub source: ValueSource,
    pub source_available_at: ForestTime,
    pub rules: Vec<DatedHarvestRule>,
}

pub struct PriceReplayRequest<'a> {
    pub process: &'a PriceProcess,
    /// Caller supplies the canonical logical identity, including replicate r.
    /// KernelCtl.seed must already be that replicate's key; this boundary
    /// cannot authenticate an external replicate roster or seed commitment.
    pub identity: &'a DrawIdentity,
    /// Supplied kernel word, retained without claiming registry admission.
    pub kernel_word: u32,
    pub initial_position: ProcessPosition,
    pub first_counter: u64,
    pub opening: PriceRelease,
    pub releases: &'a [PriceRelease],
    /// Admitted mapping from dated releases to the process's exact step.
    pub process_day_count: DayCount,
    pub opportunities: &'a [HarvestOpportunity],
    pub economics: &'a HarvestEconomics,
    pub policies: &'a [DeclaredHarvestPolicy],
    /// Retrospective knowledge time for the author report, after all release
    /// and possible settlement dates. This is separate from each action time.
    pub report_at: ForestTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarvestAction {
    Hold,
    Cut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionReason {
    DeclaredHold,
    DeclaredCut,
    NoVisibleQuote,
    ThresholdMet,
    ThresholdNotMet,
}

/// The complete observation used by a threshold rule, without random keys,
/// counters, innovations, latent regimes or any unreleased observation.
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionQuote {
    release: PriceRelease,
    price: ProcessPrice,
}
impl DecisionQuote {
    pub fn release(&self) -> PriceRelease {
        self.release
    }
    pub fn price(&self) -> &ProcessPrice {
        &self.price
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HarvestDecision {
    at: ForestTime,
    action: HarvestAction,
    reason: DecisionReason,
    quote: Option<DecisionQuote>,
}
impl HarvestDecision {
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn action(&self) -> HarvestAction {
        self.action
    }
    pub fn reason(&self) -> DecisionReason {
        self.reason
    }
    pub fn quote(&self) -> Option<&DecisionQuote> {
        self.quote.as_ref()
    }
}

/// Settlement uses the actual same-date scenario price, which may still have
/// been hidden at decision time. The quote used to act remains in decisions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestSettlement {
    decision_at: ForestTime,
    settlement_at: ForestTime,
    price_release: PriceRelease,
    price: ExactPrice,
    quantity: MeasuredQty,
    gross: Money,
    gross_rounding: MoneyRoundingRecord,
}
impl HarvestSettlement {
    pub fn decision_at(&self) -> ForestTime {
        self.decision_at
    }
    pub fn settlement_at(&self) -> ForestTime {
        self.settlement_at
    }
    pub fn price_release(&self) -> PriceRelease {
        self.price_release
    }
    pub fn price(&self) -> &ExactPrice {
        &self.price
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn gross(&self) -> &Money {
        &self.gross
    }
    pub fn gross_rounding(&self) -> &MoneyRoundingRecord {
        &self.gross_rounding
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PolicyReplay {
    policy: Digest32,
    declaration: Digest32,
    decisions: Vec<HarvestDecision>,
    settlement: HarvestSettlement,
    cash: CashSet,
    terminal: Vec<TerminalMark>,
    cash_source_bytes: Vec<u8>,
    valuation: DcfValuation,
}
impl PolicyReplay {
    pub fn policy(&self) -> Digest32 {
        self.policy
    }
    pub fn declaration(&self) -> Digest32 {
        self.declaration
    }
    pub fn decisions(&self) -> &[HarvestDecision] {
        &self.decisions
    }
    pub fn settlement(&self) -> &HarvestSettlement {
        &self.settlement
    }
    pub fn cash(&self) -> &CashSet {
        &self.cash
    }
    pub fn terminal(&self) -> &[TerminalMark] {
        &self.terminal
    }
    /// Preimage of each generated cash source reference. It binds the frozen
    /// assumptions, complete scenario path and the policy declaration.
    pub fn cash_source_p8(&self) -> &[u8] {
        &self.cash_source_bytes
    }
    pub fn valuation(&self) -> &DcfValuation {
        &self.valuation
    }
}

/// All policies share exactly one generated path and ScenarioDrawId. Results
/// are ordered by policy identity, independent of input order. This report
/// exposes author diagnostics, so it is not a policy observation DTO.
#[derive(Clone, Debug, PartialEq)]
pub struct PricePolicyReplay {
    condition: WorldConditionId,
    draw: ScenarioDrawId,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    path: PricePath,
    policies: Vec<PolicyReplay>,
    evidence: EvidenceClass,
    exact_work_used: u64,
    control_steps: u64,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl PricePolicyReplay {
    pub fn world_condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn draw(&self) -> ScenarioDrawId {
        self.draw
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn path(&self) -> &PricePath {
        &self.path
    }
    pub fn policies(&self) -> &[PolicyReplay] {
        &self.policies
    }
    pub fn policy(&self, id: Digest32) -> Option<&PolicyReplay> {
        self.policies
            .binary_search_by_key(&id, |p| p.policy)
            .ok()
            .map(|i| &self.policies[i])
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn calibration(&self) -> NotCalibrated {
        NotCalibrated
    }
    pub fn exact_work_used(&self) -> u64 {
        self.exact_work_used
    }
    pub fn control_steps(&self) -> u64 {
        self.control_steps
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PriceReplayError {
    Invalid(ValuationError),
    Process(ProcessError),
    DiscountedCash(DcfError),
    Control(KernelStop),
    Identity(DrawIdentityError),
}
impl PriceReplayError {
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Invalid(e) => Some(e.code()),
            Self::Process(e) => e.code(),
            Self::DiscountedCash(e) => Some(e.code()),
            Self::Control(KernelStop::Refused(e)) => Some(e.code()),
            Self::Control(_) | Self::Identity(_) => None,
        }
    }
}
impl fmt::Display for PriceReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(e) => e.fmt(f),
            Self::Process(e) => e.fmt(f),
            Self::DiscountedCash(e) => e.fmt(f),
            Self::Control(e) => e.fmt(f),
            Self::Identity(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for PriceReplayError {}
impl From<ValuationError> for PriceReplayError {
    fn from(e: ValuationError) -> Self {
        Self::Invalid(e)
    }
}
impl From<ProcessError> for PriceReplayError {
    fn from(e: ProcessError) -> Self {
        Self::Process(e)
    }
}
impl From<DcfError> for PriceReplayError {
    fn from(e: DcfError) -> Self {
        Self::DiscountedCash(e)
    }
}
impl From<KernelStop> for PriceReplayError {
    fn from(e: KernelStop) -> Self {
        Self::Control(e)
    }
}
impl From<DrawIdentityError> for PriceReplayError {
    fn from(e: DrawIdentityError) -> Self {
        Self::Identity(e)
    }
}
impl From<MoneyError> for PriceReplayError {
    fn from(e: MoneyError) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<WideError> for PriceReplayError {
    fn from(e: WideError) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<canonical::Error> for PriceReplayError {
    fn from(e: canonical::Error) -> Self {
        Self::Invalid(e.into())
    }
}

struct PreparedPolicy {
    id: Digest32,
    declaration: Digest32,
    decisions: Vec<HarvestDecision>,
    settlement: HarvestSettlement,
    cash: CashSet,
    terminal: Vec<TerminalMark>,
    cash_source_bytes: Vec<u8>,
}

#[derive(Clone)]
enum CompiledRule {
    Hold,
    Cut,
    Threshold { price: WideFrac, cut_above: bool },
}

/// Generate once, execute observable rules, settle cash, then value complete
/// paths. Exact arithmetic uses one total allowance across every policy and
/// all DCF calls. Kernel control uses one meter with bounded logical batches;
/// any stop or refusal discards the entire invocation, including earlier
/// policies. Every stochastic transition uses the deterministic math path.
pub fn replay_price_policies(
    request: &PriceReplayRequest<'_>,
    ctl: &KernelCtl<'_>,
    context: &MarketContext<'_>,
    rounding: &Rounding,
    exact_work_limit: u64,
) -> Result<PricePolicyReplay, PriceReplayError> {
    let mut meter = ctl.meter();
    meter.checkpoint()?;
    let mut work = WorkBudget::new(exact_work_limit)?;
    bounds(request)?;
    if ctl.determinism == DeterminismClass::Exact {
        return Err(invalid(
            210,
            "determinism",
            "floating price scenarios cannot satisfy Exact",
        ));
    }
    if rounding.rule != RoundingRule::HalfEven || rounding.validate().is_err() {
        return Err(invalid(
            121,
            "rounding",
            "replay cash requires explicit HalfEven rounding",
        ));
    }
    let econ = request.economics;
    if !matches!(econ.basis.world, WorldKind::Sim { .. }) {
        return Err(invalid(
            114,
            "world",
            "generated price outcomes require an explicit Sim world",
        ));
    }
    WorldKind::from_value(&econ.basis.world.to_value())?;
    if ctl.now != econ.rate.valuation_at || request.opening.effective_at != ctl.now {
        return Err(invalid(
            108,
            "origin",
            "control, opening effective time and valuation origin must match",
        ));
    }
    available(econ.available_at, ctl.now, "economics.available_at")?;
    available(econ.rate_available_at, ctl.now, "rate.available_at")?;
    if request.report_at < ctl.now || request.opening.available_at < request.opening.effective_at {
        return Err(invalid(
            108,
            "opening",
            "opening release and report dates are inconsistent",
        ));
    }
    available(
        request.opening.available_at,
        request.report_at,
        "opening.available_at",
    )?;
    if request.process.price_basis().support() != econ.basis.cash.support {
        return Err(invalid(
            102,
            "support",
            "price and cash support require an explicit common scope",
        ));
    }
    check_cash_basis(&econ.basis.cash, context)?;
    canonical::to_bytes(&econ.rate)?;
    canonical::to_bytes(&econ.source.class)?;
    canonical::to_bytes(&econ.rate_source.class)?;
    if econ.rate.basis != econ.basis.money {
        return Err(invalid(
            117,
            "rate",
            "discount rate and cash economic bases differ",
        ));
    }
    let zero = Money::from_minor_units(
        0,
        econ.basis.unit.clone(),
        econ.basis.money,
        context.money_bases,
        context.currency_units,
    )?;
    let identity_key = PhiloxKey::derive(request.identity, request.kernel_word)?;
    let key = kernelctl::draw_key(&ctl.seed, &identity_key);
    let opening = request.process.start(
        SuppliedDrawKey {
            seed: key.seed,
            tile: key.tile,
            kernel: key.kernel,
        },
        request.initial_position,
        request.first_counter,
    )?;
    let opening_price = request
        .process
        .exact_price(opening.price(), context, &mut work)?;
    if opening_price.unit() != &econ.basis.unit || opening_price.money_basis() != econ.basis.money {
        return Err(invalid(
            115,
            "money",
            "process prices and cash require the same currency version and basis",
        ));
    }
    let scale = opening_price.accounting_scale();
    let rights = admit_rights(econ)?;
    if let Some(residual) = &econ.residual {
        check_money(&residual.amount, &zero, context)?;
    }
    let mut previous = request.opening.effective_at;
    for release in request.releases {
        if release.effective_at <= previous || release.available_at < release.effective_at {
            return Err(invalid(
                108,
                "releases",
                "effective dates must increase and release cannot precede effective time",
            ));
        }
        let span = request
            .process_day_count
            .year_fraction(previous, release.effective_at)
            .map_err(|e| invalid(108, "releases", &e.to_string()))?;
        if span != request.process.step_years() {
            return Err(invalid(
                108,
                "releases",
                "dated release interval differs from the declared process step",
            ));
        }
        available(
            release.available_at,
            request.report_at,
            "releases.available_at",
        )?;
        previous = release.effective_at;
    }
    let mut opportunities: Vec<_> = request.opportunities.iter().collect();
    opportunities.sort_by_key(|o| o.at);
    if opportunities.windows(2).any(|p| p[0].at == p[1].at) {
        return Err(invalid(218, "opportunities", "duplicate decision date"));
    }
    if econ.carry == CarryTreatment::Included && opportunities[0].at != ctl.now {
        return Err(invalid(
            108,
            "opportunities.origin",
            "included carry requires an opportunity at the valuation origin; supply its explicit holding interval before a future first cut",
        ));
    }
    let effective: BTreeSet<_> = std::iter::once(request.opening.effective_at)
        .chain(request.releases.iter().map(|r| r.effective_at))
        .collect();
    let mut yields = Vec::with_capacity(opportunities.len());
    for opportunity in &opportunities {
        meter.step_solver_iters(1)?;
        if !effective.contains(&opportunity.at) || opportunity.settlement_at < opportunity.at {
            return Err(invalid(
                108,
                "opportunity.at",
                "decision needs a same-date process price and a non-earlier settlement",
            ));
        }
        available(
            opportunity.settlement_at,
            request.report_at,
            "opportunity.settlement_at",
        )?;
        same_coordinate(
            &opportunity.yield_quantity,
            request.process.price_basis().per(),
            context.quantities,
        )
        .map_err(product_error)?;
        if opportunity.yield_quantity.fraction().is_negative() {
            return Err(invalid(
                110,
                "yield",
                "harvestable yield must be nonnegative",
            ));
        }
        yields.push(
            opportunity
                .yield_quantity
                .fraction()
                .div(request.process.price_basis().per().fraction(), &mut work)?,
        );
        for amount in [&opportunity.cut_cost, &opportunity.hold_cost] {
            check_money(amount, &zero, context)?;
            if amount.mantissa < 0 {
                return Err(invalid(
                    110,
                    "cost",
                    "cut and holding costs must be nonnegative",
                ));
            }
        }
        if econ.carry == CarryTreatment::Excluded && opportunity.hold_cost.mantissa != 0 {
            return Err(invalid(
                110,
                "carry",
                "excluded carry cannot contain holding costs",
            ));
        }
    }
    if opportunities.last().unwrap().hold_cost.mantissa != 0 {
        return Err(invalid(
            110,
            "hold_cost",
            "the terminal opportunity has no later holding interval",
        ));
    }
    let mut policies: Vec<_> = request.policies.iter().collect();
    policies.sort_by_key(|p| p.id);
    if policies.windows(2).any(|p| p[0].id == p[1].id) {
        return Err(invalid(218, "policies", "policy identities must be unique"));
    }
    let mut compiled = Vec::with_capacity(policies.len());
    let mut policy_records = Vec::with_capacity(policies.len());
    let mut policy_bytes = 0usize;
    let mut class = evidence::meet(request.process.evidence(), &econ.source.class);
    class = evidence::meet(&class, &econ.rate_source.class);
    for policy in &policies {
        meter.step_solver_iters(1)?;
        available(policy.declared_at, ctl.now, "policy.declared_at")?;
        available(
            policy.source_available_at,
            policy.declared_at,
            "policy.source_available_at",
        )?;
        canonical::to_bytes(&policy.source.class)?;
        if policy.rules.len() != opportunities.len() {
            return Err(invalid(
                218,
                "policy.rules",
                "every opportunity needs one explicit dated rule",
            ));
        }
        let mut rules: Vec<_> = policy.rules.iter().collect();
        rules.sort_by_key(|r| r.at);
        if rules.iter().zip(&opportunities).any(|(r, o)| r.at != o.at) {
            return Err(invalid(
                218,
                "policy.rules",
                "rule dates must equal the complete opportunity roster",
            ));
        }
        if !matches!(rules.last().unwrap().rule, HarvestRule::Cut) {
            return Err(invalid(
                110,
                "policy.terminal",
                "the terminal rule must explicitly cut",
            ));
        }
        let mut row = Vec::with_capacity(rules.len());
        for rule in &rules {
            meter.step_solver_iters(1)?;
            let (c, rule_class) =
                compile_rule(&rule.rule, request, &zero, scale, context, &mut work)?;
            class = evidence::meet(&class, &rule_class);
            row.push(c);
        }
        class = evidence::meet(&class, &policy.source.class);
        let bytes = record::policy(policy, &rules)?;
        policy_bytes = policy_bytes.saturating_add(bytes.len());
        if policy_bytes > MAX_REPLAY_INPUT_BYTES {
            return Err(limit("policy declarations exceed the input byte bound"));
        }
        policy_records.push(bytes);
        compiled.push(row);
    }
    // Freeze and validate the complete declarations before generating outcomes.
    let input_bytes = record::inputs(
        request,
        ctl,
        &opportunities,
        &policy_records,
        key,
        context,
        rounding,
        exact_work_limit,
    )?;
    let inputs = Digest32::derive("fforest-market/value/price-replay-inputs-v1", &input_bytes);
    meter.step_solver_iters(request.releases.len() as u64)?;
    let path = request
        .process
        .path(&opening, request.releases, context, MAX_REPLAY_STEPS)?;
    meter.checkpoint()?;
    let path_digest = path.digest()?;
    let draw = ScenarioDrawId(Digest32::derive(
        "fforest-market/value/price-replay-draw-v1",
        &path_digest.0,
    ));
    let mut prepared = Vec::with_capacity(policies.len());
    for ((policy, rules), policy_bytes) in policies.iter().zip(&compiled).zip(&policy_records) {
        let mut decisions = Vec::new();
        let mut held = Vec::new();
        let mut cut_index = None;
        for (i, (opportunity, rule)) in opportunities.iter().zip(rules).enumerate() {
            meter.step_solver_iters(1)?;
            let quote = visible_quote(&path, request.opening, opportunity.at);
            let observed = quote
                .as_ref()
                .map(|q| request.process.exact_price(&q.price, context, &mut work))
                .transpose()?;
            // The evaluator receives no path, key, current hidden price or
            // other opportunity's outcome; its complete inputs are explicit.
            let (action, reason) = decide(rule, observed.as_ref(), &mut work)?;
            decisions.push(HarvestDecision {
                at: opportunity.at,
                action,
                reason,
                quote,
            });
            if action == HarvestAction::Cut {
                cut_index = Some(i);
                break;
            }
            held.push(i);
        }
        let i = cut_index
            .ok_or_else(|| invalid(101, "policy", "admitted terminal cut was not reached"))?;
        let opportunity = opportunities[i];
        let (price, release) = actual_price(&path, request.opening, opportunity.at)
            .ok_or_else(|| invalid(101, "price", "admitted decision price disappeared"))?;
        meter.step_solver_iters(1)?;
        let price = request.process.exact_price(price, context, &mut work)?;
        let gross_fraction = price.fraction().mul(&yields[i], &mut work)?;
        let (gross, gross_rounding) = Money::from_fraction(
            &gross_fraction,
            econ.basis.unit.clone(),
            econ.basis.money,
            Some(rounding),
            context.money_bases,
            context.currency_units,
            &mut work,
        )?;
        let settlement = HarvestSettlement {
            decision_at: opportunity.at,
            settlement_at: opportunity.settlement_at,
            price_release: release,
            price,
            quantity: opportunity.yield_quantity.clone(),
            gross: gross.clone(),
            gross_rounding,
        };
        let declaration = Digest32::derive("fforest-market/value/harvest-policy-v1", policy_bytes);
        let cash_source_bytes = record::cash_source(inputs, path_digest, declaration)?;
        let source = ValueSource {
            reference: EvidenceRef {
                digest: Digest32::derive(
                    "fforest-market/value/generated-harvest-cash-source-v1",
                    &cash_source_bytes,
                ),
            },
            class: evidence::meet(&class, &policy.source.class),
        };
        let tag = CashTag::Scenario { draw };
        let mut lines = vec![
            CashLine {
                cash: DatedCash {
                    amount: gross,
                    settlement_at: opportunity.settlement_at,
                },
                available_at: release.available_at.max(opportunity.settlement_at),
                source: source.clone(),
                tag,
                purpose: CashPurpose::Disposal {
                    rights: econ.timber_rights.clone(),
                },
            },
            CashLine {
                cash: DatedCash {
                    amount: negative(&opportunity.cut_cost),
                    settlement_at: opportunity.settlement_at,
                },
                available_at: econ.available_at,
                source: source.clone(),
                tag,
                purpose: CashPurpose::Operating,
            },
        ];
        for &held_index in &held {
            lines.push(CashLine {
                cash: DatedCash {
                    amount: negative(&opportunities[held_index].hold_cost),
                    settlement_at: opportunities[held_index + 1].at,
                },
                available_at: econ.available_at,
                source: source.clone(),
                tag,
                purpose: CashPurpose::Carry,
            });
        }
        if econ.carry == CarryTreatment::Excluded {
            lines.retain(|line| line.purpose != CashPurpose::Carry);
        } else if held.is_empty() {
            // An explicit zero records that this included-carry policy held
            // for no interval. It never implies an unobserved paid expense.
            lines.push(CashLine {
                cash: DatedCash {
                    amount: zero.clone(),
                    settlement_at: ctl.now,
                },
                available_at: econ.available_at,
                source: source.clone(),
                tag,
                purpose: CashPurpose::Carry,
            });
        }
        let terminal = econ.residual.as_ref().map_or_else(Vec::new, |r| {
            vec![TerminalMark {
                rights: r.rights.clone(),
                at: opportunity.settlement_at,
                amount: r.amount.clone(),
                continuation: r.continuation,
                draw: Some(draw),
                carry: econ.carry,
                available_at: econ.available_at,
                source,
            }]
        });
        prepared.push(PreparedPolicy {
            id: policy.id,
            declaration,
            decisions,
            settlement,
            cash: CashSet::supplied(econ.basis.clone(), lines),
            terminal,
            cash_source_bytes,
        });
    }
    // All pricing and comparison arithmetic is complete. DCF consumes only
    // the remainder of that same total allowance, across the entire roster.
    let mut exact_work_used = work.used();
    let mut outcomes = Vec::with_capacity(prepared.len());
    for p in prepared {
        meter.step_solver_iters((p.cash.lines().len() + p.terminal.len() + 1) as u64)?;
        let valuation = discounted_cash_flow(
            &DcfRequest {
                cash: &p.cash,
                rights: &rights,
                terminal: &p.terminal,
                carry: econ.carry,
                rate: &econ.rate,
                rate_source: &econ.rate_source,
                rate_available_at: econ.rate_available_at,
                horizon_end: p.settlement.settlement_at,
                as_known_at: request.report_at,
                require_complete: true,
            },
            context.money_bases,
            context.currency_units,
            rounding,
            exact_work_limit - exact_work_used,
        )?;
        exact_work_used += valuation.work_used();
        outcomes.push(PolicyReplay {
            policy: p.id,
            declaration: p.declaration,
            decisions: p.decisions,
            settlement: p.settlement,
            cash: p.cash,
            terminal: p.terminal,
            cash_source_bytes: p.cash_source_bytes,
            valuation,
        });
    }
    meter.checkpoint()?;
    let mut result = PricePolicyReplay {
        condition: request.process.world_condition(),
        draw,
        inputs,
        input_bytes,
        path,
        policies: outcomes,
        evidence: class,
        exact_work_used,
        control_steps: meter.completed_steps(),
        bytes: Vec::new(),
        digest: Digest32([0; 32]),
    };
    result.bytes = record::result(&result, context)?;
    result.digest = Digest32::derive("fforest-market/value/price-policy-replay-v1", &result.bytes);
    meter.checkpoint()?;
    Ok(result)
}

fn bounds(r: &PriceReplayRequest<'_>) -> Result<(), PriceReplayError> {
    if r.releases.len() > MAX_REPLAY_STEPS
        || r.opportunities.is_empty()
        || r.opportunities.len() > MAX_REPLAY_OPPORTUNITIES
        || r.policies.is_empty()
        || r.policies.len() > MAX_REPLAY_POLICIES
        || r.policies
            .iter()
            .any(|p| p.rules.len() > MAX_REPLAY_OPPORTUNITIES)
    {
        return Err(limit("step, opportunity or policy bound exceeded"));
    }
    Ok(())
}

fn admit_rights(e: &HarvestEconomics) -> Result<Vec<RightsBundleRef>, PriceReplayError> {
    let count = e
        .timber_rights
        .len()
        .saturating_add(e.residual.as_ref().map_or(0, |r| r.rights.len()));
    if e.timber_rights.is_empty()
        || count > MAX_REPLAY_RIGHTS
        || e.residual.as_ref().is_some_and(|r| r.rights.is_empty())
    {
        return Err(invalid(
            218,
            "rights",
            "supply nonempty bounded timber and residual scopes",
        ));
    }
    let mut rights = e.timber_rights.clone();
    if let Some(r) = &e.residual {
        rights.extend_from_slice(&r.rights);
    }
    rights.sort_unstable();
    if rights.windows(2).any(|p| p[0] == p[1]) {
        return Err(invalid(
            218,
            "rights",
            "timber disposal and residual rights must be distinct",
        ));
    }
    Ok(rights)
}

fn compile_rule(
    rule: &HarvestRule,
    request: &PriceReplayRequest<'_>,
    template: &Money,
    scale: u8,
    context: &MarketContext<'_>,
    work: &mut WorkBudget,
) -> Result<(CompiledRule, EvidenceClass), PriceReplayError> {
    let result = match rule {
        HarvestRule::Hold => CompiledRule::Hold,
        HarvestRule::Cut => CompiledRule::Cut,
        HarvestRule::PriceAtLeast(price) | HarvestRule::PriceAtMost(price) => {
            check_money(price, template, context)?;
            if price.mantissa < 0 {
                return Err(invalid(
                    210,
                    "threshold",
                    "price threshold must be nonnegative",
                ));
            }
            CompiledRule::Threshold {
                price: major_units(price, scale, work)?,
                cut_above: matches!(rule, HarvestRule::PriceAtLeast(_)),
            }
        }
        HarvestRule::OneStep(value) => {
            let cash = value.cut();
            if value.world_condition() != request.process.world_condition()
                || cash.cash_basis() != &request.economics.basis.cash
            {
                return Err(invalid(
                    102,
                    "timing",
                    "timing policy has a different condition or cash support",
                ));
            }
            if cash.unit() != &template.unit
                || cash.basis() != template.basis
                || cash.scale() != scale
            {
                return Err(invalid(
                    115,
                    "timing",
                    "timing policy has a different monetary coordinate",
                ));
            }
            if let Some(threshold) = value.threshold() {
                same_coordinate(
                    threshold.per(),
                    request.process.price_basis().per(),
                    context.quantities,
                )
                .map_err(product_error)?;
                if threshold.per().fraction() != request.process.price_basis().per().fraction() {
                    return Err(invalid(
                        105,
                        "timing",
                        "timing threshold uses a different price denominator",
                    ));
                }
                return Ok((
                    CompiledRule::Threshold {
                        price: threshold.fraction().clone(),
                        cut_above: threshold.cut_above(),
                    },
                    value.evidence().clone(),
                ));
            }
            return Ok((
                if value.decision() == TimingDecision::Hold {
                    CompiledRule::Hold
                } else {
                    CompiledRule::Cut
                },
                value.evidence().clone(),
            ));
        }
    };
    Ok((result, EvidenceClass::Assumed))
}

fn visible_quote(path: &PricePath, opening: PriceRelease, at: ForestTime) -> Option<DecisionQuote> {
    let mut quote = (opening.available_at <= at).then(|| DecisionQuote {
        release: opening,
        price: path.opening().price().clone(),
    });
    for value in path.as_known_at(at) {
        if quote
            .as_ref()
            .is_none_or(|q| value.release().effective_at > q.release.effective_at)
        {
            quote = Some(DecisionQuote {
                release: value.release(),
                price: value.price().clone(),
            });
        }
    }
    quote
}

/// Deliberately has no reference to a scenario, policy roster or future date.
fn decide(
    rule: &CompiledRule,
    quote: Option<&ExactPrice>,
    work: &mut WorkBudget,
) -> Result<(HarvestAction, DecisionReason), PriceReplayError> {
    match rule {
        CompiledRule::Hold => Ok((HarvestAction::Hold, DecisionReason::DeclaredHold)),
        CompiledRule::Cut => Ok((HarvestAction::Cut, DecisionReason::DeclaredCut)),
        CompiledRule::Threshold { price, cut_above } => {
            let Some(quote) = quote else {
                return Ok((HarvestAction::Hold, DecisionReason::NoVisibleQuote));
            };
            let ordering = quote.fraction().cmp(price, work)?;
            let cut = if *cut_above {
                ordering != Ordering::Less
            } else {
                ordering != Ordering::Greater
            };
            Ok(if cut {
                (HarvestAction::Cut, DecisionReason::ThresholdMet)
            } else {
                (HarvestAction::Hold, DecisionReason::ThresholdNotMet)
            })
        }
    }
}

fn actual_price(
    path: &PricePath,
    opening: PriceRelease,
    at: ForestTime,
) -> Option<(&ProcessPrice, PriceRelease)> {
    if at == opening.effective_at {
        return Some((path.opening().price(), opening));
    }
    path.observations()
        .binary_search_by_key(&at, |p| p.release().effective_at)
        .ok()
        .map(|i| {
            let p = &path.observations()[i];
            (p.price(), p.release())
        })
}

fn negative(value: &Money) -> Money {
    // Admission required nonnegative costs, so negation cannot overflow.
    Money {
        mantissa: -value.mantissa,
        ..value.clone()
    }
}

fn major_units(
    value: &Money,
    scale: u8,
    work: &mut WorkBudget,
) -> Result<WideFrac, PriceReplayError> {
    Ok(WideFrac::new(
        WideInt::from_i128(value.mantissa),
        WideInt::from_u128(10).pow(u128::from(scale), work)?,
        work,
    )?)
}

fn check_money(
    value: &Money,
    zero: &Money,
    context: &MarketContext<'_>,
) -> Result<(), PriceReplayError> {
    if value.basis != zero.basis {
        return Err(invalid(
            117,
            "money",
            "cash and prices require the same economic basis",
        ));
    }
    value.cmp_value(zero, context.money_bases, context.currency_units)?;
    Ok(())
}

fn check_cash_basis(
    basis: &CashBasis,
    context: &MarketContext<'_>,
) -> Result<(), PriceReplayError> {
    if let Some(per) = &basis.per {
        let current = context
            .quantities
            .bind_exact(per.quantity().value(), per.quantity().bases().clone())
            .map_err(|e| invalid(109, "cash.per", &e.to_string()))?;
        if &current != per.quantity() {
            return Err(invalid(
                109,
                "cash.per",
                "cash denominator definition changed",
            ));
        }
    }
    Ok(())
}

fn available(at: ForestTime, known: ForestTime, field: &str) -> Result<(), PriceReplayError> {
    if at > known {
        Err(invalid(
            108,
            field,
            "source was unavailable at the declared knowledge time",
        ))
    } else {
        Ok(())
    }
}
fn invalid(code: u16, field: &str, detail: &str) -> PriceReplayError {
    ValuationError::new(
        refusal::code(code),
        &format!("value.price_replay.{field}"),
        detail,
    )
    .into()
}
fn limit(detail: &str) -> PriceReplayError {
    invalid(242, "bounds", detail)
}
fn product_error(e: ProductError) -> PriceReplayError {
    ValuationError::new(e.code(), "value.price_replay.quantity", e.to_string()).into()
}
