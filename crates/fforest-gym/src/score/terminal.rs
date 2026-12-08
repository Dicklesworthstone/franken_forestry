//! Frozen forest continuation and regeneration provisions for supplied episodes.
//!
//! The public evaluator accepts neither a terminal amount nor a horizon. It
//! derives both the handoff date and every table coordinate from the checked
//! annual episode. Supplied table proofs remain assumptions, not calibrated
//! forestry or sealed-harness admission. Unvalued working assets and unsupported
//! states prevent a total-value bound; legal duties remain separate from money.

mod guarded;
pub use guarded::{GuardedEpisodeValue, evaluate_guarded_episode_value};
mod paired;
pub use paired::{
    MAX_PAIRED_VALUE_RECORD_BYTES, PairedEpisodeValue, PairedRequirementHistory,
    PairedStandComparison, PairedStandMethod, evaluate_guarded_paired_episode_value,
    evaluate_paired_episode_value, replay_guarded_paired_episode_value,
    replay_paired_episode_value,
};
mod continued;
pub use continued::{
    ContinuedEpisodeValue, ContinuedRequirementHistory, ContinuedRequirementReport,
    MAX_CONTINUED_VALUE_RECORD_BYTES, evaluate_continued_episode_value,
    evaluate_guarded_continued_episode_value, replay_continued_episode_value,
    replay_guarded_continued_episode_value,
};
mod continued_pair;
pub use continued_pair::{
    MAX_PAIRED_CONTINUED_VALUE_RECORD_BYTES, PairedContinuedEpisodeValue,
    evaluate_guarded_paired_continued_episode_value, evaluate_paired_continued_episode_value,
    replay_guarded_paired_continued_episode_value, replay_paired_continued_episode_value,
};

#[path = "terminal/reader.rs"]
mod reader;
mod record;

use super::{
    BoundedError, ScoreCoordinate, ScoreEnclosure,
    continuation::{
        AxisKind, ContinuationError, ContinuationQuery, ContinuationReport, FrozenContinuation,
    },
    discounted_enclosure,
    episode::{
        ContinuationCashContext, EPISODE_DETERMINISM, EpisodeCarry, EpisodeCashError,
        OperatingCashEndpoint, OperatingCashReport, OperatingCashRequest, evaluate_operating_cash,
        evaluate_operating_cash_scoped,
    },
};
use crate::env::{PlantByObligation, PlantByStatus};
use fforest_core::{
    ids::{Digest32, RightsBundleRef},
    kernelctl::{KernelCtl, KernelStop, WorkBudget as LogicalBudget, WorkMeter},
    money::{
        DatedCash, DiscountOutcome, FaUnitScales, Money, MoneyBasisBook, MoneyError,
        discount::{DiscountError, discount},
        wide::{WideError, WorkBudget},
    },
    refusal::RefusalCode,
    time::ForestTime,
    units::{Ratio, UnitRegistry},
};
use fforest_growth::{projection::StepContext, state::TreeListKey};
use fforest_market::value::dcf::{CarryTreatment, ValueSource};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub const MAX_TERMINAL_STANDS: usize = 4096;
pub const MAX_TERMINAL_RECORD_BYTES: usize = 32 * 1024 * 1024;
pub const MAX_CONTINUATION_SPECIES: usize = 256;

/// A total, nonnegative expense for one future planting action on this stand.
/// One action fulfils all its open duties, so payment is modelled once at their
/// earliest due date, including an exact H date.
/// It prices the assumed fulfilment work; it does not satisfy the requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenRegenerationCost {
    pub amount: Money,
    pub source: ValueSource,
    pub known_at: ForestTime,
}

/// The table covers these declared disjoint forest rights on its total-money
/// basis. Site, model and reference prices are frozen in its context identity.
/// It excludes costs of existing, open handoff obligations; those are charged
/// separately below. The table may include ordinary ongoing future carry.
#[derive(Clone, Debug)]
pub struct StandContinuation {
    pub list: TreeListKey,
    /// Opening world, landbase, calendar and tree-list identity. The context
    /// digest ignores its changing time but pins all immutable coordinates.
    pub physical_context: StepContext,
    /// Live species covered by the table's reviewed applicability statement.
    /// Planting another species makes the terminal mark incomplete. Empty
    /// physical stock is allowed only where the table's axes support it.
    pub supported_species: Vec<u16>,
    pub rights: Vec<RightsBundleRef>,
    pub table: FrozenContinuation,
    pub regeneration_cost: Option<FrozenRegenerationCost>,
}

/// Immutable author-side valuation recipe. Its declaration time is checked but
/// not authenticated. No actor can change this recipe through a TierAction.
#[derive(Clone, Debug)]
pub struct FrozenEpisodeValuation {
    endpoint: OperatingCashEndpoint,
    carry: CarryTreatment,
    stands: Vec<StandContinuation>,
    source: ValueSource,
    known_at: ForestTime,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}
impl FrozenEpisodeValuation {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        ctl: &KernelCtl<'_>,
        endpoint: OperatingCashEndpoint,
        carry: CarryTreatment,
        mut stands: Vec<StandContinuation>,
        source: ValueSource,
        known_at: ForestTime,
        bases: &MoneyBasisBook,
        scales: &FaUnitScales,
    ) -> Result<Self, TerminalError> {
        let mut meter = ctl.meter();
        meter.checkpoint()?;
        if stands.is_empty()
            || stands.len() > MAX_TERMINAL_STANDS
            || endpoint.rights.is_empty()
            || endpoint.rights.len() > 64
        {
            return Err(invalid(
                624,
                "terminal.freeze.roster",
                "invalid stand or rights bound",
            ));
        }
        if known_at > endpoint.rate.valuation_at
            || ctl.now != known_at
            || endpoint.available_at > known_at
            || endpoint.rate_available_at > known_at
            || source.reference.digest == Digest32::default()
        {
            return Err(invalid(
                108,
                "terminal.freeze.time",
                "freeze the valuation before the opening decision",
            ));
        }
        if endpoint.basis.cash.per.is_some()
            || endpoint.basis.money != endpoint.rate.basis
            || endpoint.basis.unit.code.len() > 32
        {
            return Err(invalid(
                115,
                "terminal.freeze.basis",
                "a consistent total-money basis is required",
            ));
        }
        let scale = scales.scale(&endpoint.basis.unit)?;
        bases.get(endpoint.basis.money)?;
        if scale != endpoint.rounding.scale {
            return Err(invalid(
                121,
                "terminal.freeze.rounding",
                "rounding differs from the admitted currency scale",
            ));
        }
        meter.charge(LogicalBudget {
            stand_years: 0,
            solver_iters: stands.len() as u64,
        })?;
        stands.sort_by(|a, b| a.list.cmp(&b.list));
        let mut lists = BTreeSet::new();
        let mut rights = BTreeSet::new();
        let mut input_bytes = 0usize;
        for stand in &mut stands {
            meter.checkpoint()?;
            if !lists.insert(stand.list.clone())
                || stand.rights.is_empty()
                || stand.rights.len() > 64
            {
                return Err(invalid(
                    218,
                    "terminal.freeze.stand",
                    "repeated stand or missing forest rights",
                ));
            }
            stand.rights.sort();
            stand.supported_species.sort_unstable();
            for right in &stand.rights {
                if !rights.insert(*right) {
                    return Err(invalid(
                        218,
                        "terminal.freeze.rights",
                        "a forest right is assigned more than once",
                    ));
                }
            }
            let header = stand.table.header();
            if stand.physical_context.list != stand.list
                || stand.physical_context.world != endpoint.basis.world
                || stand.physical_context.from != endpoint.rate.valuation_at
                || header.context
                    != stand_continuation_context(
                        &stand.physical_context,
                        &stand.supported_species,
                    )?
            {
                return Err(invalid(
                    218,
                    "terminal.freeze.context",
                    "continuation does not bind its opening physical context",
                ));
            }
            if header.unit != endpoint.basis.unit
                || header.basis != endpoint.basis.money
                || header.scale != scale
                || header.rate != endpoint.rate
                || header.carry != carry
            {
                return Err(invalid(
                    115,
                    "terminal.freeze.table",
                    "continuation and operating cash use different monetary conventions",
                ));
            }
            if header.known_at > known_at {
                return Err(invalid(
                    108,
                    "terminal.freeze.table",
                    "the table was not available at valuation freeze",
                ));
            }
            input_bytes = input_bytes.saturating_add(stand.table.p8_bytes().len());
            if let Some(cost) = &stand.regeneration_cost {
                if cost.amount.mantissa < 0
                    || cost.amount.unit != endpoint.basis.unit
                    || cost.amount.basis != endpoint.basis.money
                {
                    return Err(invalid(
                        115,
                        "terminal.freeze.regeneration",
                        "planting cost must be nonnegative total money on the frozen basis",
                    ));
                }
                if cost.known_at > known_at || cost.source.reference.digest == Digest32::default() {
                    return Err(invalid(
                        108,
                        "terminal.freeze.regeneration",
                        "planting cost evidence must be known at freeze",
                    ));
                }
            }
        }
        let expected: BTreeSet<_> = endpoint.rights.iter().copied().collect();
        if expected.len() != endpoint.rights.len() || rights != expected {
            return Err(invalid(
                218,
                "terminal.freeze.rights",
                "the disjoint forest assignments must cover the declared endpoint rights",
            ));
        }
        if input_bytes > MAX_TERMINAL_RECORD_BYTES {
            return Err(invalid(
                624,
                "terminal.freeze.bytes",
                "continuation tables exceed the aggregate byte ceiling",
            ));
        }
        let mut value = Self {
            endpoint,
            carry,
            stands,
            source,
            known_at,
            bytes: Vec::new(),
            digest: Digest32::default(),
            remaining: meter.remaining(),
        };
        value.bytes = record::frozen(&value)?;
        value.digest = Digest32::derive("FMT-CAPPROG-1", &value.bytes);
        meter.checkpoint()?;
        Ok(value)
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn stands(&self) -> &[StandContinuation] {
        &self.stands
    }
    pub fn endpoint(&self) -> &OperatingCashEndpoint {
        &self.endpoint
    }
    pub fn remaining_budget(&self) -> LogicalBudget {
        self.remaining
    }

    /// Restore a typed FMT-CAPPROG-1 supplied recipe. Rechecks every child
    /// table, shared logical budget and cross-record invariant, then requires
    /// byte-identical re-encoding. A stored assertion is not authenticated.
    pub fn from_p8(
        ctl: &KernelCtl<'_>,
        bytes: &[u8],
        bases: &MoneyBasisBook,
        scales: &FaUnitScales,
        work_limit: u64,
    ) -> Result<Self, TerminalError> {
        reader::frozen(ctl, bytes, bases, scales, work_limit)
    }
}

/// All variants remain visible. Paying a provision never changes the physical
/// regeneration status or grants permission to breach a hard requirement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegenerationAccounting {
    /// The checked physical trace records planting, and the operating endpoint
    /// already requires a cost (including explicit zero) for every applied act.
    InOperatingCash {
        planted_at: ForestTime,
        planting: Digest32,
    },
    /// Economic cost is retained once in the referenced provision. Several
    /// duties satisfied by one planting action share that same provision.
    Carried {
        provision: Digest32,
    },
    MissingCost {
        due_at: ForestTime,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationAccount {
    pub obligation: Digest32,
    pub list: TreeListKey,
    pub due_at: ForestTime,
    pub accounting: RegenerationAccounting,
    /// A hard obligation still open at H; distinct from any monetary amount.
    pub outstanding: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegenerationProvision {
    pub id: Digest32,
    pub list: TreeListKey,
    pub obligations: Vec<Digest32>,
    pub due_at: ForestTime,
    pub amount: Money,
    pub source: ValueSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IncompleteValue {
    Continuation {
        list: TreeListKey,
    },
    UnrepresentableStock {
        list: TreeListKey,
    },
    UnsupportedSpecies {
        list: TreeListKey,
        species: Vec<u16>,
    },
    MissingRegenerationCost {
        obligation: Digest32,
    },
    UnsoldWood {
        lots: usize,
    },
    UninvoicedDeliveries {
        deliveries: usize,
    },
    Receivables {
        invoices: usize,
    },
    /// Customer cash remains unapplied, with no assumed refund date or remedy.
    UnappliedAdvances {
        contracts: usize,
    },
    /// Capacity commitments affect feasible continuation and are not priced by
    /// the current separable supplied forest tables.
    PendingReservations {
        reservations: usize,
    },
    /// Known physical limits extending beyond H couple the feasible harvest
    /// continuation; independent standing-forest tables do not cover them.
    HarvestResourceWindows {
        windows: usize,
    },
    /// Expired windows do not supply a supported future resource regime. The
    /// owned book still refuses a later cut without a current declared window.
    MissingHarvestResourceContinuation {
        resources: usize,
    },
}

#[derive(Debug)]
pub struct StandValue {
    pub list: TreeListKey,
    pub live_species: Vec<u16>,
    pub query: Option<ContinuationReport>,
}

/// Both endpoints use the core discount proof; neither substitutes a rounded
/// display amount for the conservative score bounds.
#[derive(Clone, Debug)]
pub struct DiscountedInterval {
    lower: DiscountOutcome,
    upper: DiscountOutcome,
    enclosure: ScoreEnclosure,
}
impl DiscountedInterval {
    pub fn enclosure(&self) -> &ScoreEnclosure {
        &self.enclosure
    }
    pub fn lower_proof(&self) -> &DiscountOutcome {
        &self.lower
    }
    pub fn upper_proof(&self) -> &DiscountOutcome {
        &self.upper
    }
}

#[derive(Debug)]
pub struct EpisodeValueReport {
    frozen: Digest32,
    operating: OperatingCashReport,
    coordinate: ScoreCoordinate,
    stands: Vec<StandValue>,
    obligations: Vec<ObligationAccount>,
    provisions: Vec<RegenerationProvision>,
    incomplete: Vec<IncompleteValue>,
    mark: Option<DiscountedInterval>,
    liabilities: DiscountOutcome,
    liability_enclosure: ScoreEnclosure,
    total: Option<DiscountedInterval>,
    bytes: Vec<u8>,
    digest: Digest32,
    remaining: LogicalBudget,
}
impl EpisodeValueReport {
    pub fn operating(&self) -> &OperatingCashReport {
        &self.operating
    }
    pub fn coordinate(&self) -> &ScoreCoordinate {
        &self.coordinate
    }
    pub fn stands(&self) -> &[StandValue] {
        &self.stands
    }
    pub fn obligations(&self) -> &[ObligationAccount] {
        &self.obligations
    }
    pub fn provisions(&self) -> &[RegenerationProvision] {
        &self.provisions
    }
    pub fn incomplete(&self) -> &[IncompleteValue] {
        &self.incomplete
    }
    pub fn mark_pv(&self) -> Option<&DiscountedInterval> {
        self.mark.as_ref()
    }
    /// Known future planting provisions only. Missing provisions are separately
    /// named in incomplete(); this value is never an estimate of missing costs.
    pub fn known_liability_pv(&self) -> &ScoreEnclosure {
        &self.liability_enclosure
    }
    /// A bound on the supplied forest model only when every terminal asset in
    /// this endpoint is covered. Hard outstanding requirements remain separate.
    pub fn total(&self) -> Option<&DiscountedInterval> {
        self.total.as_ref()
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
pub enum TerminalError {
    Invalid {
        code: RefusalCode,
        field: &'static str,
        detail: &'static str,
    },
    Episode(EpisodeCashError),
    Continuation(ContinuationError),
    Execution(crate::env::continuation::ContinuationError),
    Requirements(crate::env::requirements::RequirementError),
    Score(BoundedError),
    Discount(DiscountError),
    Money(MoneyError),
    Arithmetic(WideError),
    Stopped(KernelStop),
}
fn invalid(code: u16, field: &'static str, detail: &'static str) -> TerminalError {
    TerminalError::Invalid {
        code: RefusalCode(code),
        field,
        detail,
    }
}
impl TerminalError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Invalid { code, .. } => *code,
            Self::Episode(e) => e.code(),
            Self::Continuation(e) => e.code(),
            Self::Execution(e) => e.code(),
            Self::Requirements(e) => e.code(),
            Self::Score(e) => e.code(),
            Self::Discount(e) => e.code(),
            Self::Money(e) => e.code(),
            Self::Arithmetic(e) => e.code(),
            Self::Stopped(_) => RefusalCode(624),
        }
    }
}
impl fmt::Display for TerminalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for TerminalError {}
macro_rules! from_error {
    ($ty:ty, $variant:ident) => {
        impl From<$ty> for TerminalError {
            fn from(value: $ty) -> Self {
                Self::$variant(value)
            }
        }
    };
}
from_error!(EpisodeCashError, Episode);
from_error!(ContinuationError, Continuation);
from_error!(crate::env::continuation::ContinuationError, Execution);
from_error!(crate::env::requirements::RequirementError, Requirements);
from_error!(BoundedError, Score);
from_error!(DiscountError, Discount);
from_error!(MoneyError, Money);
from_error!(WideError, Arithmetic);
from_error!(KernelStop, Stopped);

/// Execute the checked operating path, read actual terminal physical stock,
/// evaluate the frozen continuation and assign each regeneration duty once.
/// Native stock summaries retain DeterministicPerIsa; money is exact/outward.
pub fn evaluate_episode_value<S: Clone>(
    ctl: &KernelCtl<'_>,
    request: &OperatingCashRequest<'_, S>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<EpisodeValueReport, TerminalError> {
    evaluate_episode_value_scoped(
        ctl, request, frozen, bases, scales, quantities, work_limit, None,
    )
}

#[allow(clippy::too_many_arguments)]
fn evaluate_episode_value_scoped<S: Clone>(
    ctl: &KernelCtl<'_>,
    request: &OperatingCashRequest<'_, S>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
    continuation: Option<&ContinuationCashContext<'_>>,
) -> Result<EpisodeValueReport, TerminalError> {
    if request.endpoint != &frozen.endpoint {
        return Err(invalid(
            218,
            "terminal.endpoint",
            "operating endpoint differs from the frozen valuation",
        ));
    }
    let carry = match request.carry {
        EpisodeCarry::Included(_) => CarryTreatment::Included,
        EpisodeCarry::Excluded { .. } => CarryTreatment::Excluded,
    };
    if carry != frozen.carry {
        return Err(invalid(
            115,
            "terminal.carry",
            "operating and continuation carry conventions differ",
        ));
    }
    let operating = evaluate_operating_cash_scoped(
        ctl,
        request,
        bases,
        scales,
        quantities,
        work_limit,
        continuation,
    )?;
    let child_ctl = KernelCtl {
        budget: operating.remaining_budget(),
        ..*ctl
    };
    let mut meter = child_ctl.meter();
    meter.checkpoint()?;
    let inventory = operating.terminal_inventory();
    let roster: Vec<_> = inventory.stands.iter().map(|s| &s.list).collect();
    if roster != frozen.stands.iter().map(|s| &s.list).collect::<Vec<_>>() {
        return Err(invalid(
            218,
            "terminal.roster",
            "frozen continuations must match the complete ending forest",
        ));
    }
    for (entry, stand) in request
        .environment
        .clock()
        .entries()
        .iter()
        .zip(&frozen.stands)
    {
        if stand_continuation_context(&entry.context, &stand.supported_species)?
            != stand.table.header().context
        {
            return Err(invalid(
                218,
                "terminal.context",
                "ending world, landbase or calendar differs from the frozen continuation",
            ));
        }
    }
    meter.charge(LogicalBudget {
        stand_years: 0,
        solver_iters: (inventory.stands.len() + inventory.regeneration.len()) as u64,
    })?;
    let mut arithmetic = WorkBudget::new(work_limit)?;
    let zero = Money {
        mantissa: 0,
        unit: frozen.endpoint.basis.unit.clone(),
        basis: frozen.endpoint.basis.money,
    };
    let mut lower_marks = Vec::new();
    let mut upper_marks = Vec::new();
    let mut stands = Vec::new();
    let mut incomplete = Vec::new();
    for (state, rule) in inventory.stands.iter().zip(&frozen.stands) {
        meter.checkpoint()?;
        let physical = request
            .environment
            .slab()
            .stand(&state.list)
            .ok_or_else(|| {
                invalid(
                    218,
                    "terminal.stock",
                    "ending stand is missing from the physical slab",
                )
            })?;
        meter.charge(LogicalBudget {
            stand_years: 0,
            solver_iters: physical.records().len() as u64,
        })?;
        let live_species: Vec<_> = physical
            .records()
            .filter(|tree| tree.tpa > 0.0)
            .map(|tree| tree.species)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let unsupported: Vec<_> = live_species
            .iter()
            .copied()
            .filter(|species| rule.supported_species.binary_search(species).is_err())
            .collect();
        if !unsupported.is_empty() {
            incomplete.push(IncompleteValue::UnsupportedSpecies {
                list: state.list.clone(),
                species: unsupported,
            });
            stands.push(StandValue {
                list: state.list.clone(),
                live_species,
                query: None,
            });
            continue;
        }
        let values: Option<Vec<_>> = rule
            .table
            .axes()
            .iter()
            .map(|axis| {
                let value = match axis.kind {
                    AxisKind::ManagementAgeYears => {
                        Some(Ratio::new(i64::from(state.management_age_y), 1).expect("u16 age"))
                    }
                    AxisKind::TreesPerAcre => exact_binary64_ratio(state.trees_per_acre),
                    AxisKind::BasalAreaFt2PerAcre => exact_binary64_ratio(state.basal_area_ft2_ac),
                };
                value.map(|value| (axis.kind, value))
            })
            .collect();
        let Some(values) = values else {
            incomplete.push(IncompleteValue::UnrepresentableStock {
                list: state.list.clone(),
            });
            stands.push(StandValue {
                list: state.list.clone(),
                live_species,
                query: None,
            });
            continue;
        };
        let query = ContinuationQuery {
            context: rule.table.header().context,
            handoff: record::handoff(&operating, &state.list)?,
            at: inventory.at,
            values,
        };
        let table_ctl = KernelCtl {
            budget: meter.remaining(),
            ..*ctl
        };
        let report = rule.table.evaluate(&table_ctl, &query, work_limit)?;
        // The table's logical work reservation is charged to the same episode
        // budget rather than granting a fresh allowance to each stand.
        let consumed = table_ctl
            .budget
            .solver_iters
            .checked_sub(report.remaining_budget().solver_iters)
            .ok_or_else(|| invalid(218, "terminal.budget", "table returned a larger budget"))?;
        meter.charge(LogicalBudget {
            stand_years: 0,
            solver_iters: consumed,
        })?;
        if let Some(bounds) = report.bounds() {
            lower_marks.push(DatedCash {
                amount: bounds.lower.clone(),
                settlement_at: inventory.at,
            });
            upper_marks.push(DatedCash {
                amount: bounds.upper.clone(),
                settlement_at: inventory.at,
            });
        } else {
            incomplete.push(IncompleteValue::Continuation {
                list: state.list.clone(),
            });
        }
        stands.push(StandValue {
            list: state.list.clone(),
            live_species,
            query: Some(report),
        });
    }
    let costs: BTreeMap<_, _> = frozen
        .stands
        .iter()
        .map(|s| (s.list.clone(), s.regeneration_cost.as_ref()))
        .collect();
    let accounted = account_regeneration(
        inventory.at,
        operating.trace_root(),
        frozen.digest,
        &inventory.regeneration,
        &costs,
        &mut meter,
    )?;
    let mut liability_cash = accounted.cash;
    incomplete.extend(accounted.incomplete);
    if !inventory.unsold_wood.is_empty() {
        incomplete.push(IncompleteValue::UnsoldWood {
            lots: inventory.unsold_wood.len(),
        });
    }
    if !inventory.uninvoiced_deliveries.is_empty() {
        incomplete.push(IncompleteValue::UninvoicedDeliveries {
            deliveries: inventory.uninvoiced_deliveries.len(),
        });
    }
    if !inventory.receivables.is_empty() {
        incomplete.push(IncompleteValue::Receivables {
            invoices: inventory.receivables.len(),
        });
    }
    if !inventory.unapplied_advances.is_empty() {
        incomplete.push(IncompleteValue::UnappliedAdvances {
            contracts: inventory.unapplied_advances.len(),
        });
    }
    if let Some(book) = request.environment.commerce()
        && !book.pending_reservations().is_empty()
    {
        incomplete.push(IncompleteValue::PendingReservations {
            reservations: book.pending_reservations().len(),
        });
    }
    if let Some(resources) = request.environment.harvest_resources() {
        let declared = &resources.specification().resources;
        meter.step_solver_iters(2 * declared.len() as u64 + 1)?;
        let declared_windows = declared
            .iter()
            .map(|resource| resource.windows.len())
            .sum::<usize>();
        meter.step_solver_iters(declared_windows as u64)?;
        let windows = resources.outstanding_windows(inventory.at);
        if windows != 0 {
            incomplete.push(IncompleteValue::HarvestResourceWindows { windows });
        }
        let missing = declared
            .iter()
            .filter(|resource| {
                resource
                    .windows
                    .last()
                    .is_none_or(|window| window.window.end() <= inventory.at)
            })
            .count();
        if missing != 0 {
            incomplete
                .push(IncompleteValue::MissingHarvestResourceContinuation { resources: missing });
        }
    }
    if liability_cash.is_empty() {
        liability_cash.push(DatedCash {
            amount: zero.clone(),
            settlement_at: inventory.at,
        });
    }
    let liabilities = discount_flows(&liability_cash, frozen, bases, scales, work_limit)?;
    let liability_enclosure = discounted_enclosure(&liabilities, bases, scales, &mut arithmetic)?;
    let mark_complete = lower_marks.len() == frozen.stands.len();
    let mark = if mark_complete {
        Some(discount_interval(
            &lower_marks,
            &upper_marks,
            frozen,
            bases,
            scales,
            work_limit,
            &mut arithmetic,
        )?)
    } else {
        None
    };
    meter.checkpoint()?;
    let total = if incomplete.is_empty() {
        let mut lower: Vec<_> = operating
            .cash()
            .lines()
            .iter()
            .map(|line| line.cash.clone())
            .collect();
        let mut upper = lower.clone();
        lower.extend(lower_marks);
        upper.extend(upper_marks);
        for cost in liability_cash {
            let amount =
                Money {
                    mantissa: cost.amount.mantissa.checked_neg().ok_or_else(|| {
                        invalid(111, "terminal.liability", "expense sign overflow")
                    })?,
                    ..cost.amount
                };
            let flow = DatedCash {
                amount,
                settlement_at: cost.settlement_at,
            };
            lower.push(flow.clone());
            upper.push(flow);
        }
        Some(discount_interval(
            &lower,
            &upper,
            frozen,
            bases,
            scales,
            work_limit,
            &mut arithmetic,
        )?)
    } else {
        None
    };
    let coordinate = ScoreCoordinate {
        valuation_rule: record::rule(frozen.digest, operating.endpoint())?,
        ..operating.coordinate().clone()
    };
    let mut result = EpisodeValueReport {
        frozen: frozen.digest,
        operating,
        coordinate,
        stands,
        obligations: accounted.obligations,
        provisions: accounted.provisions,
        incomplete,
        mark,
        liabilities,
        liability_enclosure,
        total,
        bytes: Vec::new(),
        digest: Digest32::default(),
        remaining: meter.remaining(),
    };
    result.bytes = record::report(&result)?;
    result.digest = Digest32::derive("FMT-CAPPROG-1", &result.bytes);
    meter.checkpoint()?;
    Ok(result)
}

/// Validate a recorded supplied evaluation by replaying its checked physical
/// and financial inputs. Persisted report bytes alone cannot create a score.
/// Use the original control budget because its remainder is part of the record.
#[allow(clippy::too_many_arguments)]
pub fn replay_episode_value<S: Clone>(
    ctl: &KernelCtl<'_>,
    recorded: &[u8],
    request: &OperatingCashRequest<'_, S>,
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    quantities: &UnitRegistry,
    work_limit: u64,
) -> Result<EpisodeValueReport, TerminalError> {
    if recorded.len() > MAX_TERMINAL_RECORD_BYTES {
        return Err(invalid(
            624,
            "terminal.record",
            "record exceeds its byte ceiling",
        ));
    }
    let _ = fforest_core::canonical::decode(recorded)
        .map_err(|_| invalid(218, "terminal.record", "noncanonical evaluation record"))?;
    let report =
        evaluate_episode_value(ctl, request, frozen, bases, scales, quantities, work_limit)?;
    if report.p8_bytes() != recorded {
        return Err(invalid(
            218,
            "terminal.record",
            "record differs from replayed episode value",
        ));
    }
    Ok(report)
}

/// Bind a table to immutable physical coordinates, independent of the mutable
/// projection boundary. Model/source/reference-price identities remain in its
/// frozen statement and externally reviewed applicability premise.
pub fn stand_continuation_context(
    context: &StepContext,
    species: &[u16],
) -> Result<Digest32, TerminalError> {
    if species.is_empty() || species.len() > MAX_CONTINUATION_SPECIES {
        return Err(invalid(
            624,
            "terminal.species",
            "a bounded nonempty supported species roster is required",
        ));
    }
    let mut species = species.to_vec();
    species.sort_unstable();
    if species[0] == 0 || species.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(invalid(
            218,
            "terminal.species",
            "supported species must be distinct nonzero identifiers",
        ));
    }
    record::physical_context(context, &species)
}

struct AccountedRegeneration {
    obligations: Vec<ObligationAccount>,
    provisions: Vec<RegenerationProvision>,
    cash: Vec<DatedCash>,
    incomplete: Vec<IncompleteValue>,
}

fn account_regeneration(
    at: ForestTime,
    trace: Digest32,
    frozen: Digest32,
    duties: &[PlantByObligation],
    costs: &BTreeMap<TreeListKey, Option<&FrozenRegenerationCost>>,
    meter: &mut WorkMeter<'_>,
) -> Result<AccountedRegeneration, TerminalError> {
    let mut result = AccountedRegeneration {
        obligations: Vec::new(),
        provisions: Vec::new(),
        cash: Vec::new(),
        incomplete: Vec::new(),
    };
    let mut seen = BTreeSet::new();
    let mut open: BTreeMap<&TreeListKey, Vec<&PlantByObligation>> = BTreeMap::new();
    for duty in duties {
        meter.checkpoint()?;
        if !seen.insert(duty.id) || !costs.contains_key(&duty.list) {
            return Err(invalid(
                218,
                "terminal.obligation",
                "repeated or foreign regeneration duty",
            ));
        }
        if duty.status == PlantByStatus::Open {
            if duty.due_at < at {
                return Err(invalid(
                    606,
                    "terminal.obligation",
                    "an unmet regeneration duty is overdue",
                ));
            }
            open.entry(&duty.list).or_default().push(duty);
        }
    }
    let mut assigned = BTreeMap::new();
    for (list, duties) in open {
        meter.checkpoint()?;
        let Some(cost) = costs[list] else {
            continue;
        };
        let mut ids: Vec<_> = duties.iter().map(|duty| duty.id).collect();
        ids.sort();
        let due_at = duties
            .iter()
            .map(|duty| duty.due_at)
            .min()
            .expect("nonempty duty group");
        let id = record::provision(frozen, trace, list, &ids, due_at)?;
        for duty in &ids {
            assigned.insert(*duty, id);
        }
        result.cash.push(DatedCash {
            amount: cost.amount.clone(),
            settlement_at: due_at,
        });
        result.provisions.push(RegenerationProvision {
            id,
            list: list.clone(),
            obligations: ids,
            due_at,
            amount: cost.amount.clone(),
            source: cost.source.clone(),
        });
    }
    for duty in duties {
        meter.checkpoint()?;
        let accounting = match duty.status {
            PlantByStatus::Satisfied { at, planting } => RegenerationAccounting::InOperatingCash {
                planted_at: at,
                planting,
            },
            PlantByStatus::Open => match assigned.get(&duty.id) {
                Some(provision) => RegenerationAccounting::Carried {
                    provision: *provision,
                },
                None => {
                    result
                        .incomplete
                        .push(IncompleteValue::MissingRegenerationCost {
                            obligation: duty.id,
                        });
                    RegenerationAccounting::MissingCost {
                        due_at: duty.due_at,
                    }
                }
            },
        };
        result.obligations.push(ObligationAccount {
            obligation: duty.id,
            list: duty.list.clone(),
            due_at: duty.due_at,
            accounting,
            outstanding: duty.status == PlantByStatus::Open,
        });
    }
    Ok(result)
}

fn discount_flows(
    flows: &[DatedCash],
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    work_limit: u64,
) -> Result<DiscountOutcome, TerminalError> {
    Ok(discount(
        flows,
        &frozen.endpoint.rate,
        bases,
        scales,
        Some(&frozen.endpoint.rounding),
        work_limit,
    )?)
}
#[allow(clippy::too_many_arguments)]
fn discount_interval(
    lower: &[DatedCash],
    upper: &[DatedCash],
    frozen: &FrozenEpisodeValuation,
    bases: &MoneyBasisBook,
    scales: &FaUnitScales,
    work_limit: u64,
    work: &mut WorkBudget,
) -> Result<DiscountedInterval, TerminalError> {
    let lower = discount_flows(lower, frozen, bases, scales, work_limit)?;
    let upper = discount_flows(upper, frozen, bases, scales, work_limit)?;
    let enclosure = ScoreEnclosure {
        lower: discounted_enclosure(&lower, bases, scales, work)?.lower,
        upper: discounted_enclosure(&upper, bases, scales, work)?.upper,
    };
    if enclosure.lower.mantissa > enclosure.upper.mantissa {
        return Err(invalid(
            218,
            "terminal.bounds",
            "reversed discounted bounds",
        ));
    }
    Ok(DiscountedInterval {
        lower,
        upper,
        enclosure,
    })
}

/// Exact representation of the native terminal summary. There is no decimal
/// rounding or clamping at a table edge. Extremely small/large summaries that
/// cannot fit the bounded Ratio type remain unsupported.
fn exact_binary64_ratio(value: f64) -> Option<Ratio> {
    if !value.is_finite() || value < 0.0 {
        return None;
    }
    if value == 0.0 {
        return Some(Ratio::ZERO);
    }
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let mut mantissa = bits & ((1u64 << 52) - 1);
    let mut shift = if exponent == 0 {
        -1074
    } else {
        mantissa |= 1u64 << 52;
        exponent - 1023 - 52
    };
    let trailing = mantissa.trailing_zeros();
    mantissa >>= trailing;
    shift += trailing as i32;
    if shift >= 0 {
        if shift >= 63 {
            return None;
        }
        let n = u128::from(mantissa).checked_shl(shift as u32)?;
        Ratio::from_parts(i64::try_from(n).ok()?, 1).ok()
    } else {
        let den = 1u64.checked_shl((-shift) as u32)?;
        Ratio::from_parts(i64::try_from(mantissa).ok()?, den).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::{
        ids::{EvidenceRef, StandId},
        kernelctl::{DeterminismClass, NeverCancel},
        money::{FaUnitRef, MoneyBasisId},
        rand::PhiloxKey,
        units::EvidenceClass,
    };

    #[test]
    fn physical_summary_conversion_is_exact_and_never_wraps_or_clamps() {
        for value in [0.0, 0.5, 81.0, 376.20001220703125] {
            assert_eq!(exact_binary64_ratio(value).unwrap().as_f64(), value);
        }
        assert_eq!(exact_binary64_ratio(0.5), Some(Ratio::new(1, 2).unwrap()));
        for value in [
            -1.0,
            f64::NAN,
            f64::INFINITY,
            f64::MAX,
            2f64.powi(128),
            f64::MIN_POSITIVE,
            f64::from_bits(1),
        ] {
            assert_eq!(exact_binary64_ratio(value), None);
        }
    }

    #[test]
    fn one_planting_provision_covers_overlapping_duties_at_the_earliest_due_date() {
        let list = TreeListKey {
            realization: 0,
            particle: 0,
            stand: StandId::new("north").unwrap(),
        };
        let id = |n| Digest32([n; 32]);
        let at = ForestTime::EPOCH;
        let amount = Money {
            unit: FaUnitRef {
                code: "USD".into(),
                version: 0,
            },
            basis: MoneyBasisId(id(1)),
            mantissa: 200_000,
        };
        let cost = FrozenRegenerationCost {
            amount: amount.clone(),
            known_at: at,
            source: ValueSource {
                reference: EvidenceRef { digest: id(2) },
                class: EvidenceClass::Assumed,
            },
        };
        let duty = |n, days| PlantByObligation {
            id: id(n),
            list: list.clone(),
            created_at: at,
            due_at: at.checked_add_days(days).unwrap(),
            source: id(3),
            status: PlantByStatus::Open,
        };
        let mut duties = vec![duty(4, 730), duty(5, 365), duty(6, 30)];
        duties[2].status = PlantByStatus::Satisfied {
            at,
            planting: id(7),
        };
        let costs = BTreeMap::from([(list.clone(), Some(&cost))]);
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: 0,
                kernel: 0,
                tile: 0,
            },
            now: at,
            budget: LogicalBudget {
                stand_years: 0,
                solver_iters: 100,
            },
            determinism: DeterminismClass::DeterministicPerIsa,
            cancel: &NeverCancel,
        };
        let result =
            account_regeneration(at, id(8), id(9), &duties, &costs, &mut ctl.meter()).unwrap();
        assert_eq!(result.provisions.len(), 1);
        assert_eq!(result.provisions[0].obligations, vec![id(4), id(5)]);
        assert_eq!(
            result.provisions[0].due_at,
            at.checked_add_days(365).unwrap()
        );
        assert_eq!(
            result.cash,
            vec![DatedCash {
                amount,
                settlement_at: at.checked_add_days(365).unwrap()
            }]
        );
        assert_eq!(
            result.obligations[0].accounting,
            result.obligations[1].accounting
        );
        assert!(matches!(
            result.obligations[2].accounting,
            RegenerationAccounting::InOperatingCash { .. }
        ));
        assert!(result.incomplete.is_empty());
        // Canonical grouping is independent of obligation input order, and a
        // previously satisfied duty does not enter the future provision.
        duties.reverse();
        let reversed =
            account_regeneration(at, id(8), id(9), &duties, &costs, &mut ctl.meter()).unwrap();
        assert_eq!(reversed.provisions, result.provisions);
        duties.push(duties[0].clone());
        assert_eq!(
            account_regeneration(at, id(8), id(9), &duties, &costs, &mut ctl.meter())
                .err()
                .unwrap()
                .code()
                .0,
            218
        );
    }
}
