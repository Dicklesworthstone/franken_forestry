//! Data-only supplied policy inputs, typed action intents, and M0 sealer socket wire (§27.4, §27.7).
//!
//! The supplied policy/action records are an in-process kernel boundary, not the
//! authoritative FMT-POLICY-1 binary format. Claims, action feasibility and
//! permissions must already be admitted by the caller. An emitted intent
//! executes no action.
//!
//! The M0 sealer socket wire (`FMT-CREQ-1`, `FMT-RECEIPT-1`, `FMT-TRANSCRIPT-1`,
//! and §27.7 u32le frames; BD-865) is frozen below using S0 types only and §12
//! versioned canonical bytes.

mod sealer;
pub use sealer::*;

#[cfg(test)]
mod tests;

use fforest_core::{
    ids::{ClaimRef, MarketNodeId, MeasurementId, Principal, SchemaId, StandId},
    money::{FaUnitRef, Money, MoneyBasisId},
    refusal::RefusalCode,
    time::ForestTime,
    units::{AxisKey, ExactQty, Interval, MeasUnit, MeasurandId, ProductClass, Ratio, ValidityBox},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Scalar {
    Bool(bool),
    Ratio(Ratio),
    Money(Money),
    Qty(ExactQty),
    Id(String),
}

/// Numeric coordinates are part of a scalar's static type. A unit ID is bound
/// to one explicit measurand in CheckContext; no conversion is inferred.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScalarType {
    Bool,
    Ratio,
    Money {
        unit: FaUnitRef,
        basis: MoneyBasisId,
    },
    Qty {
        unit: MeasUnit,
    },
    Id,
}
impl Scalar {
    pub fn kind(&self) -> ScalarType {
        match self {
            Self::Bool(_) => ScalarType::Bool,
            Self::Ratio(_) => ScalarType::Ratio,
            Self::Money(m) => ScalarType::Money {
                unit: m.unit.clone(),
                basis: m.basis,
            },
            Self::Qty(q) => ScalarType::Qty { unit: q.unit },
            Self::Id(_) => ScalarType::Id,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CmpOp {
    Lt,
    Le,
    Eq,
    Ne,
    Ge,
    Gt,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Node {
    Const(Scalar),
    Obs(ChannelId),
    State(u16),
    Cmp(CmpOp, u32, u32),
    And(u32, u32),
    Or(u32, u32),
    Not(u32),
    Add(u32, u32),
    Sub(u32, u32),
    Mul(u32, u32),
    Div(u32, u32),
    Select(u32, u32, u32),
    Emit {
        action: TierActionKind,
        args: Vec<u32>,
    },
    Refuse(RefusalCode),
    SetState(u16, u32),
    Seq(Vec<u32>),
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ChannelId(pub String);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccessClass {
    Actor,
    CriticOnly,
    EvaluationOnly,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChannelSpec {
    pub id: ChannelId,
    pub access: AccessClass,
    pub kind: ScalarType,
    /// Domain binding, if any. Only actor channels can supply domain axes.
    pub axis: Option<AxisKey>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuantityBinding {
    pub unit: MeasUnit,
    pub measurand: MeasurandId,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActorObservation {
    pub channel: ChannelId,
    pub claim: ClaimRef,
    pub available_at: ForestTime,
    /// None is an explicit unavailable observation, never a zero.
    pub value: Option<Scalar>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActorFrame {
    pub at: ForestTime,
    pub rung: Rung,
    pub observations: Vec<ActorObservation>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecisionTier {
    Stand,
    Ownership,
    Company,
}
impl Ord for DecisionTier {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let rank = |tier: Self| match tier {
            Self::Company => 0_u8,
            Self::Ownership => 1,
            Self::Stand => 2,
        };
        rank(*self).cmp(&rank(*other))
    }
}
impl PartialOrd for DecisionTier {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TierActionKind {
    Stand,
    Sell,
    Reserve,
    Measure,
    Abstain,
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Rung {
    StandTable,
    TreeList,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TierPolicy {
    pub tier: DecisionTier,
    pub entry: u32,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExceptionHook {
    pub trigger: RefusalCode,
    pub entry: u32,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclaredDomain {
    pub boxes: Vec<ValidityBox>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundedState {
    pub max_bytes: u32,
    pub schema: SchemaId,
    pub slots: Vec<Scalar>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InterpreterLimits {
    pub dag_nodes: u32,
    pub depth: u16,
    pub steps_per_epoch: u32,
    pub state_bytes: u32,
}
impl Default for InterpreterLimits {
    fn default() -> Self {
        Self {
            dag_nodes: 4096,
            depth: 64,
            steps_per_epoch: 16384,
            state_bytes: 65536,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyProgram {
    pub author: Principal,
    pub tiers: Vec<TierPolicy>,
    pub domain: DeclaredDomain,
    pub state: BoundedState,
    pub hooks: Vec<ExceptionHook>,
    pub limits: InterpreterLimits,
    pub rung_min: Rung,
    pub dag: Vec<Node>,
}

// Exact §15.4 physical action fields. SpeciesCode is the FIA integer code,
// carried here until the planned shared S0 FIA DTO owns this data-only tag.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SpeciesCode(pub u16);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StockClass {
    BareRootOpenPollinated,
    BareRootCmc,
    ContainerizedVarietal,
    NaturalSeedling,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SitePrepKind {
    MechanicalBed,
    ShearPile,
    Rip,
    ChemicalOnly,
    PrescribedBurn,
    None,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HerbicideKind {
    SitePrepBroadcast,
    HerbaceousBand,
    WoodyRelease,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThinKind {
    Row,
    FromBelow,
    RowPlusFromBelow,
    Free,
    CommercialSelection,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThinTarget {
    ResidualBaFt2Ac(u16),
    ResidualTpa(u16),
    ResidualSdi(u16),
    RemovalSharePermille(u16),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AgeWindow {
    pub min_y: u16,
    pub max_y: u16,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WastePolicy {
    LeaveOnSite,
    LopAndScatter,
    PileAndBurn,
    BiomassChip,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegenMethod {
    Plant,
    NaturalSeedTree,
    NaturalShelterwood,
    Coppice,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetentionKind {
    Dispersed,
    Aggregated,
    RipSmzBuffer,
    WildlifeSnags,
}

/// Only the exact Age and Date trigger forms are supported in this slice.
/// Observed/PriceBand require the separate observation/interval contracts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trigger {
    Age(u16),
    Date(ForestTime),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    SitePrep {
        kind: SitePrepKind,
    },
    Plant {
        species: SpeciesCode,
        tpa: u16,
        stock: StockClass,
    },
    Herbicide {
        kind: HerbicideKind,
    },
    Fertilize {
        n_lb_ac: u16,
        p_lb_ac: u16,
    },
    Thin {
        kind: ThinKind,
        target: ThinTarget,
        window: AgeWindow,
    },
    Prune {
        lift_ft: u8,
    },
    Defer {
        until: Trigger,
    },
    FinalHarvest {
        window: AgeWindow,
        waste: WastePolicy,
    },
    Regenerate {
        method: RegenMethod,
        within_d: u32,
    },
    Retain {
        share_permille: u16,
        kind: RetentionKind,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuctionKind {
    SealedBidFirstPrice,
    OralAscending,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContractForm {
    LumpSumStanding,
    PayAsCut,
    Delivered,
    Auction(AuctionKind),
    Negotiated,
    LongTermSupply {
        term: Interval<ForestTime>,
    },
    CostPlusProposed {
        fee_rate: Ratio,
        cost_cap: Option<Money>,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TierAction {
    Stand {
        stand: StandId,
        action: Action,
    },
    Sell {
        stands: Vec<StandId>,
        contract: ContractForm,
    },
    Reserve {
        node: MarketNodeId,
        product: ProductClass,
        volume: ExactQty,
    },
    Measure {
        measurement: MeasurementId,
        stands: Vec<StandId>,
    },
    Abstain {
        code: RefusalCode,
        separating: Option<MeasurementId>,
    },
}
