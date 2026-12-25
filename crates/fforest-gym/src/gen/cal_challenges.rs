//! §10.9 `GATE-CAL` challenge conditions and scored targets in sealed worlds (`BD-882`, M1, K4).
//!
//! Applies the frozen `FMT-CALPLAN-1` `legs` in declaration order from period 13 through 24:
//! - `Mortality { hazard: 2/1 }` → `MisspecKind::MortalityHazard { scale, from }`: adds `det::ln(scale)`
//!   to the truth growth member's cloglog mortality intercept so cumulative hazard over 13–24
//!   doubles exactly (`S' = S²`) while periods 1–12 and the agent/stack models stay untouched.
//! - `HaulShock { cost: 5/4 }` → `MisspecKind::HaulCost { factor, from }`: multiplies every
//!   `HaulArc.cost` by `5/4` under §8.4 exact `Money` arithmetic (`WideFrac` + declared `Rounding`);
//!   `cap` and `per` are unchanged.
//! - `MillClosure` → `MisspecKind::MarketStructure(Stress(vec![MarketEvent::MillClosure { node, clock }]))`:
//!   closes the open sawtimber (`Sawlog`) node with the largest **practical** capacity at onset
//!   (ties → lowest raw `MarketNodeId`), never reopening through period 24.
//!
//! Computes exact per-slot `MortalityVolume` (green t) and `Stumpage` (standing-volume-weighted
//! pine sawtimber $/green t net of haul to the best open mill; zero-volume slots sealed `missing`
//! and never scored). Seals realized targets so agent surfaces refuse `FFOREST-REF-601` (exit 7).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::assurance::Verdict;
use fforest_core::canonical::{self, Canonical, Value, obj, unit_variant, variant};
use fforest_core::ids::{
    Digest32, FamilyDigest, LandbaseId, MarketNodeId, MemberId, MethodEditionId, NodeRef,
    Principal, RoundingSiteId, Sha256,
};
use fforest_core::lift::det;
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget};
use fforest_core::money::{
    FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
    PriceLevel, Rounding, RoundingRule, TaxBasis,
};
use fforest_core::refusal::{REF_218, Refusal, RefusalCode};
use fforest_core::sha256::sha256;
use fforest_core::time::{CivilDate, ForestTime, GrowthCalendar};
use fforest_core::units::{BasisSet, ExactQty, MeasurandId, QuantityKind, Ratio};

/// Exact SHA-256 of the frozen `cal-two-mill` KAT fixture (`BD-732` / `BD-882`).
pub const CAL_TWO_MILL_KAT_SHA256: &str =
    "81ea35d9a409fbe125d30a49fdd8b287f8d755b246c713dca0c886b718f9481a";

/// `FMT-CALPLAN-1/members` domain string (`B3D-LEAD-22e`).
pub const FMT_CALPLAN_MEMBERS_DOMAIN: &str = "FMT-CALPLAN-1/members";

/// `FMT-TRUTHFAM-1` domain string for `FamilyDigest` (`B3D-LEAD-22e`).
pub const FMT_TRUTHFAM_DOMAIN: &str = "FMT-TRUTHFAM-1";

/// `FMT-CALPLAN-1` domain string for frozen campaign plans (`B3D-WP-08-82`).
pub const FMT_CALPLAN_DOMAIN: &str = "FMT-CALPLAN-1";

/// Key of the `GATE-CAL` truth family row (`B3D-LEAD-22e`).
pub const GATE_CAL_FAMILY_KEY: &str = "gate-cal-sabinepine-01";

/// Error type supporting both live `Refusal` codes (`218`, `620`) and sealed-access refusal `601`
/// (exit 7, `INV-P1` / `BD-882`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalChallengeError {
    pub code: RefusalCode,
    pub exit: u8,
    pub locator: String,
    pub detail: String,
}

impl CalChallengeError {
    pub fn from_refusal(r: Refusal) -> Self {
        Self {
            code: r.code(),
            exit: r.exit().0,
            locator: r.where_().as_str().to_owned(),
            detail: r.to_string(),
        }
    }

    pub fn ref_218(locator: &str, detail: impl Into<String>) -> Self {
        Self {
            code: REF_218,
            exit: 8,
            locator: locator.to_owned(),
            detail: detail.into(),
        }
    }

    pub fn ref_601(locator: &str, detail: impl Into<String>) -> Self {
        Self {
            code: RefusalCode(601),
            exit: 7,
            locator: locator.to_owned(),
            detail: detail.into(),
        }
    }

    pub fn ref_620(locator: &str, detail: impl Into<String>) -> Self {
        Self {
            code: RefusalCode(620),
            exit: 3,
            locator: locator.into(),
            detail: detail.into(),
        }
    }
}

// ----------------------------------------------------------------------------- §10.9 & §27.6 types

/// §10.9 challenge condition (wire-identical to `fforest_verify::forecast::cal::CalChallenge`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalChallenge {
    Mortality { hazard: Ratio },
    HaulShock { cost: Ratio },
    MillClosure,
}

impl Canonical for CalChallenge {
    fn to_value(&self) -> Value {
        match self {
            Self::Mortality { hazard } => {
                variant("Mortality", obj([("hazard", hazard.to_value())]))
            }
            Self::HaulShock { cost } => variant("HaulShock", obj([("cost", cost.to_value())])),
            Self::MillClosure => unit_variant("MillClosure"),
        }
    }

    fn from_value(_: &Value) -> Result<Self, canonical::Error> {
        Err(canonical::Error::new(0, "use CalRunPlan decoder"))
    }
}

/// §10.9 scored target (wire-identical to `fforest_verify::forecast::cal::CalTarget`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalTarget {
    MortalityVolume,
    Stumpage,
}

impl Canonical for CalTarget {
    fn to_value(&self) -> Value {
        unit_variant(match self {
            Self::MortalityVolume => "MortalityVolume",
            Self::Stumpage => "Stumpage",
        })
    }

    fn from_value(_: &Value) -> Result<Self, canonical::Error> {
        Err(canonical::Error::new(0, "use CalRunPlan decoder"))
    }
}

/// §19.9 market event clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventClock {
    pub effective_at: ForestTime,
    pub document_date: ForestTime,
    pub available_at: ForestTime,
    pub source_snapshot: Digest32,
    pub revision: u32,
}

/// §19.9 market event for `MillClosure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarketEvent {
    MillClosure {
        node: MarketNodeId,
        clock: EventClock,
    },
}

/// §19.9 market stress wrapper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stress(pub Vec<MarketEvent>);

/// §27.4 / §27.6 world misspecification condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MisspecKind {
    CorrectlySpecified,
    MortalityHazard { scale: Ratio, from: ForestTime },
    HaulCost { factor: Ratio, from: ForestTime },
    MarketStructure(Stress),
}

/// Map a §10.9 [`CalChallenge`] to its exact §27.6 [`MisspecKind`] (`BD-882` Scope §2).
pub fn map_challenge_to_condition(
    challenge: CalChallenge,
    from: ForestTime,
    closure_node: Option<&MarketNodeId>,
    snapshot: Digest32,
) -> Result<MisspecKind, CalChallengeError> {
    match challenge {
        CalChallenge::Mortality { hazard } => Ok(MisspecKind::MortalityHazard {
            scale: hazard,
            from,
        }),
        CalChallenge::HaulShock { cost } => Ok(MisspecKind::HaulCost { factor: cost, from }),
        CalChallenge::MillClosure => {
            let Some(node) = closure_node else {
                return Err(CalChallengeError::ref_218(
                    "gym.gen.cal_challenges.closure_node",
                    "MillClosure requires an open sawtimber node at onset",
                ));
            };
            Ok(MisspecKind::MarketStructure(Stress(vec![
                MarketEvent::MillClosure {
                    node: node.clone(),
                    clock: EventClock {
                        effective_at: from,
                        document_date: from,
                        available_at: from,
                        source_snapshot: snapshot,
                        revision: 1,
                    },
                },
            ])))
        }
    }
}

// ----------------------------------------------------------------------------- Market & world model

/// §19.9 `HaulArc` with exact §8.4 `Money` cost, `per` measurand, and optional `cap`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HaulArc {
    pub from: NodeRef,
    pub to: MarketNodeId,
    pub cost: Money,
    pub per: MeasurandId,
    pub cap: Option<ExactQty>,
    pub route_claim: bool,
}

/// Sawtimber / pulpwood mill node in a campaign or fixture world (`B3D-WP-07b-11`, `B3D-WP-10-37`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MillNode {
    pub id: MarketNodeId,
    /// True iff this node is a pine sawtimber (`Sawlog`) mill (`B3D-WP-10-37`).
    pub is_sawlog: bool,
    /// Practical capacity at onset (`capacity_basis: practical`, EC-23, `B3D-WP-07b-11`).
    pub practical_capacity_t: u64,
    /// Nameplate capacity (never used for `MillClosure` selection).
    pub nameplate_capacity_t: u64,
    /// Delivered clearing price (`$/green t`, exact §8.4 `Money`).
    pub delivered_price: Money,
    pub open: bool,
}

/// Stand state for target computation (`BD-882` Scope §6).
#[derive(Clone, Debug, PartialEq)]
pub struct CalStand {
    pub stand_id: NodeRef,
    /// Standing pine sawtimber green tonnes at slot end (`V_s` for Stumpage weights).
    pub standing_sawtimber_green_t: u64,
    /// Harvested green tonnes in the slot (must NOT alter Stumpage weights when standing volume is fixed).
    pub harvested_green_t: u64,
    /// Cloglog mortality linear predictor `η` for the true growth member.
    pub truth_mortality_eta: f64,
    /// Cloglog mortality linear predictor `η` for the agent/stack model (never shifted by challenge).
    pub model_mortality_eta: f64,
}

/// Select the sawtimber node to close under `MillClosure` (`B3D-WP-07b-11`, `B3D-WP-10-37`):
/// open `Sawlog` node with largest **practical** capacity at onset; ties → lowest raw `MarketNodeId`.
pub fn select_mill_closure_node(mills: &[MillNode]) -> Option<MarketNodeId> {
    mills
        .iter()
        .filter(|m| m.open && m.is_sawlog)
        .min_by(|a, b| {
            b.practical_capacity_t
                .cmp(&a.practical_capacity_t)
                .then_with(|| a.id.as_str().cmp(b.id.as_str()))
        })
        .map(|m| m.id.clone())
}

/// Standard USD/cents §8.4 money context for `HaulArc` & `Stumpage` exact arithmetic.
pub struct UsdMoneyCtx {
    pub unit: FaUnitRef,
    pub basis_id: MoneyBasisId,
    pub book: MoneyBasisBook,
    pub scales: FaUnitScales,
    pub rounding: Rounding,
}

impl UsdMoneyCtx {
    pub fn new() -> Result<Self, CalChallengeError> {
        let unit = FaUnitRef {
            code: "USD".to_owned(),
            version: 1,
        };
        let scales = FaUnitScales::from_rows([(unit.clone(), 2)])
            .map_err(|e| CalChallengeError::ref_218("gym.gen.money.scales", e.to_string()))?;
        let mut book = MoneyBasisBook::default();
        let basis_id = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .map_err(|e| CalChallengeError::ref_218("gym.gen.money.basis", e.to_string()))?;
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("gym.gen.cal_challenges.haul_shock")
                .map_err(|e| CalChallengeError::ref_218("gym.gen.money.site", e.to_string()))?,
        };
        Ok(Self {
            unit,
            basis_id,
            book,
            scales,
            rounding,
        })
    }

    pub fn cents(&self, minor: i128) -> Result<Money, CalChallengeError> {
        Money::from_minor_units(minor, self.unit.clone(), self.basis_id, &self.book, &self.scales)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.money.cents", e.to_string()))
    }

    /// Multiply `Money` by exact rational `factor` under §8.4 `WideFrac` + canonical `HalfEven`
    /// rounding (`BD-882` Scope §4).
    pub fn scale_money(&self, amount: &Money, factor: Ratio) -> Result<Money, CalChallengeError> {
        let mut work = WorkBudget::new(100_000)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.money.budget", e.to_string()))?;
        // Convert minor units (scale=2 -> /100) to exact major-unit WideFrac, multiply by factor,
        // and round back via Money::from_fraction.
        let num = WideInt::from_i128(amount.mantissa)
            .mul(&WideInt::from_i128(i128::from(factor.num())), &mut work)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.money.mul", e.to_string()))?;
        let den = WideInt::from_u128(100)
            .mul(&WideInt::from_u128(u128::from(factor.den())), &mut work)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.money.den", e.to_string()))?;
        let frac = WideFrac::new(num, den, &mut work)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.money.frac", e.to_string()))?;
        let (rounded, _) = Money::from_fraction(
            &frac,
            amount.unit.clone(),
            amount.basis,
            Some(&self.rounding),
            &self.book,
            &self.scales,
            &mut work,
        )
        .map_err(|e| CalChallengeError::ref_218("gym.gen.money.round", e.to_string()))?;
        Ok(rounded)
    }
}

/// Apply `HaulShock` (`cost * factor`) to every `HaulArc` in exact §8.4 `Money`, preserving `cap`
/// and `per` identically (`BD-882` Scope §4).
pub fn apply_haul_shock(
    arcs: &[HaulArc],
    factor: Ratio,
    ctx: &UsdMoneyCtx,
) -> Result<Vec<HaulArc>, CalChallengeError> {
    let mut out = Vec::with_capacity(arcs.len());
    for arc in arcs {
        let scaled_cost = ctx.scale_money(&arc.cost, factor)?;
        out.push(HaulArc {
            from: arc.from.clone(),
            to: arc.to.clone(),
            cost: scaled_cost,
            per: arc.per.clone(),
            cap: arc.cap,
            route_claim: arc.route_claim,
        });
    }
    Ok(out)
}

/// Per-period cloglog mortality hazard `exp(η)` and death probability `1 - exp(-exp(η))`
/// using L-02 deterministic `det::exp` & `det::ln` (`BD-882` Scope §3).
pub(crate) fn cloglog_hazard_and_prob(base_eta: f64, scale: Option<Ratio>) -> (f64, f64) {
    let eta = match scale {
        Some(r) => {
            let s = (r.num() as f64) / (r.den() as f64);
            base_eta + det::ln(s)
        }
        None => base_eta,
    };
    let hazard = det::exp(eta);
    let prob = 1.0 - det::exp(-hazard);
    (hazard, prob)
}

/// Realized target value for one slot (`BD-882` Scope §6).
#[derive(Clone, Debug, PartialEq)]
pub struct SlotTargetRealization {
    pub period: u32,
    pub target: CalTarget,
    /// `None` iff `missing == true` (e.g. `Σ V_s == 0` for `Stumpage`).
    pub value: Option<f64>,
    /// Exact cents for `Stumpage` when non-missing.
    pub exact_cents: Option<i128>,
    pub missing: bool,
    pub truth_hazard: f64,
    pub model_hazard: f64,
    pub closed_node: Option<MarketNodeId>,
}

/// Compute standing-volume-weighted pine sawtimber `Stumpage` (`$/green t` in exact cents) for one
/// slot (`B3D-WP-07b-11`): `Σ_s V_s * netback_s / Σ_s V_s` where `netback_s = max` over open
/// sawtimber mills of `(delivered_price - cheapest HaulArc cost from s to mill)`.
/// Returns `Ok(None)` when `Σ V_s == 0` (caller seals `missing = true`).
pub fn compute_stumpage_cents(
    stands: &[CalStand],
    mills: &[MillNode],
    arcs: &[HaulArc],
) -> Result<Option<i128>, CalChallengeError> {
    let total_vol: u128 = stands
        .iter()
        .map(|s| u128::from(s.standing_sawtimber_green_t))
        .sum();
    if total_vol == 0 {
        return Ok(None);
    }

    let open_sawmills: BTreeMap<&str, i128> = mills
        .iter()
        .filter(|m| m.open && m.is_sawlog)
        .map(|m| (m.id.as_str(), m.delivered_price.mantissa))
        .collect();
    if open_sawmills.is_empty() {
        return Ok(None);
    }

    let mut weighted_sum: i128 = 0;
    for stand in stands {
        if stand.standing_sawtimber_green_t == 0 {
            continue;
        }
        // Cheapest HaulArc per open sawtimber mill from this stand.
        let mut cheapest_to_mill: BTreeMap<&str, i128> = BTreeMap::new();
        for arc in arcs {
            if arc.from == stand.stand_id && open_sawmills.contains_key(arc.to.as_str()) {
                let entry = cheapest_to_mill
                    .entry(arc.to.as_str())
                    .or_insert(arc.cost.mantissa);
                if arc.cost.mantissa < *entry {
                    *entry = arc.cost.mantissa;
                }
            }
        }
        let best_netback = cheapest_to_mill
            .iter()
            .filter_map(|(mill_id, haul_cents)| {
                open_sawmills
                    .get(mill_id)
                    .map(|deliv| deliv - haul_cents)
            })
            .max()
            .ok_or_else(|| {
                CalChallengeError::ref_218(
                    "gym.gen.cal_challenges.no_open_route",
                    format!("stand {} has no route to any open sawtimber mill", stand.stand_id.as_str()),
                )
            })?;
        weighted_sum += i128::from(stand.standing_sawtimber_green_t) * best_netback;
    }

    let tv = total_vol as i128;
    // Exact half-even rounding when dividing integer volume-weighted sum by total_vol.
    let q = weighted_sum / tv;
    let r = weighted_sum % tv;
    let rounded = if (r.abs() * 2) > tv || ((r.abs() * 2) == tv && q % 2 != 0) {
        if weighted_sum >= 0 { q + 1 } else { q - 1 }
    } else {
        q
    };
    Ok(Some(rounded))
}

/// Sealed realization store enforcing `INV-P1`: only the sealer capability can read realized
/// targets; agent surfaces always refuse `FFOREST-REF-601` (exit 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SealedTargetStore {
    rows: BTreeMap<(u32, String), SlotTargetRealization>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetAccessRole {
    Sealer,
    Agent,
}

impl SealedTargetStore {
    pub fn seal(&mut self, world_tag: &str, row: SlotTargetRealization) {
        self.rows.insert((row.period, world_tag.to_owned()), row);
    }

    pub fn read(
        &self,
        role: TargetAccessRole,
        world_tag: &str,
        period: u32,
    ) -> Result<&SlotTargetRealization, CalChallengeError> {
        if role != TargetAccessRole::Sealer {
            return Err(CalChallengeError::ref_601(
                "gym.gen.sealed_target.agent_read_forbidden",
                "realized CalTarget is sealed and unreadable from the agent surface",
            ));
        }
        self.rows
            .get(&(period, world_tag.to_owned()))
            .ok_or_else(|| {
                CalChallengeError::ref_218(
                    "gym.gen.sealed_target.missing",
                    format!("no sealed target for ({world_tag}, period {period})"),
                )
            })
    }
}

/// Typed inputs to [`simulate_challenge_leg`] (keeps argument count compact under `-D warnings`).
#[derive(Clone, Copy, Debug)]
pub struct ChallengeLegInput<'a> {
    pub world_tag: &'a str,
    pub challenge: CalChallenge,
    pub target: CalTarget,
    pub slots: u32,
    pub onset_period: u32,
    pub stands: &'a [CalStand],
    pub mills: &'a [MillNode],
    pub arcs: &'a [HaulArc],
}

/// Simulate one leg `(challenge, target)` across periods `1..=slots` with onset at `onset_period`
/// (`13` in v1), sealing each slot's realized target into `sealed_store`.
pub fn simulate_challenge_leg(
    input: &ChallengeLegInput<'_>,
    ctx: &UsdMoneyCtx,
    sealed_store: &mut SealedTargetStore,
) -> Result<Vec<SlotTargetRealization>, CalChallengeError> {
    let ChallengeLegInput {
        world_tag,
        challenge,
        target,
        slots,
        onset_period,
        stands,
        mills,
        arcs,
    } = *input;
    let mut out = Vec::with_capacity(slots as usize);
    let mut alive_green_t: Vec<f64> = stands
        .iter()
        .map(|s| s.standing_sawtimber_green_t as f64)
        .collect();

    // MillClosure node selected once at onset and never reopens through period `slots`.
    let closed_at_onset = if matches!(challenge, CalChallenge::MillClosure) {
        select_mill_closure_node(mills)
    } else {
        None
    };

    for period in 1..=slots {
        let active = period >= onset_period;
        let active_mills: Vec<MillNode> = mills
            .iter()
            .cloned()
            .map(|mut m| {
                if active && closed_at_onset.as_ref() == Some(&m.id) {
                    m.open = false;
                }
                m
            })
            .collect();
        let active_arcs = match (active, challenge) {
            (true, CalChallenge::HaulShock { cost }) => apply_haul_shock(arcs, cost, ctx)?,
            _ => arcs.to_vec(),
        };
        let mort_scale = match (active, challenge) {
            (true, CalChallenge::Mortality { hazard }) => Some(hazard),
            _ => None,
        };

        let mut total_mort_green_t = 0.0;
        let mut sum_truth_h = 0.0;
        let mut sum_model_h = 0.0;
        for (i, stand) in stands.iter().enumerate() {
            let (th, tp) = cloglog_hazard_and_prob(stand.truth_mortality_eta, mort_scale);
            let (mh, _) = cloglog_hazard_and_prob(stand.model_mortality_eta, None);
            sum_truth_h += th;
            sum_model_h += mh;
            let died = alive_green_t[i] * tp;
            total_mort_green_t += died;
            alive_green_t[i] = (alive_green_t[i] - died).max(0.0);
        }
        let n_stands = stands.len().max(1) as f64;
        let mean_truth_h = sum_truth_h / n_stands;
        let mean_model_h = sum_model_h / n_stands;

        let row = match target {
            CalTarget::MortalityVolume => SlotTargetRealization {
                period,
                target,
                value: Some(total_mort_green_t),
                exact_cents: None,
                missing: false,
                truth_hazard: mean_truth_h,
                model_hazard: mean_model_h,
                closed_node: if active { closed_at_onset.clone() } else { None },
            },
            CalTarget::Stumpage => match compute_stumpage_cents(stands, &active_mills, &active_arcs)?
            {
                Some(cents) => SlotTargetRealization {
                    period,
                    target,
                    value: Some((cents as f64) / 100.0),
                    exact_cents: Some(cents),
                    missing: false,
                    truth_hazard: mean_truth_h,
                    model_hazard: mean_model_h,
                    closed_node: if active { closed_at_onset.clone() } else { None },
                },
                None => SlotTargetRealization {
                    period,
                    target,
                    value: None,
                    exact_cents: None,
                    missing: true,
                    truth_hazard: mean_truth_h,
                    model_hazard: mean_model_h,
                    closed_node: if active { closed_at_onset.clone() } else { None },
                },
            },
        };
        sealed_store.seal(world_tag, row.clone());
        out.push(row);
    }

    Ok(out)
}

/// Gate verdict propagation for missing target slots (`B3D-WP-07b-11`):
/// any `missing` slot leaves `GATE-CAL-01` `Pending` (never scored covered or uncovered).
pub fn verdict_if_any_missing(rows: &[SlotTargetRealization], base_verdict: Verdict) -> Verdict {
    if rows.iter().any(|r| r.missing) {
        Verdict::Pending
    } else {
        base_verdict
    }
}

// ----------------------------------------------------------------------------- Family, members & plan freeze (B3D-LEAD-22e, B3D-WP-10-37)

/// `FMT-TRUTHFAM-1` truth-family row for `gate-cal-sabinepine-01` (`B3D-LEAD-22e`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TruthFamilyRow {
    pub key: String,
    /// Admitted `(axis_name, MemberId)` slate sorted in `(axis, id)` order.
    pub admitted_members: Vec<(String, MemberId)>,
    pub has_correctly_specified: bool,
    pub correctly_specified_payload_absent: bool,
    pub visible_challenges: Vec<String>,
}

impl TruthFamilyRow {
    /// Canonical `gate-cal-sabinepine-01` row (`B3D-LEAD-22e`).
    pub fn gate_cal_sabinepine_01(mut admitted_members: Vec<(String, MemberId)>) -> Self {
        admitted_members.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.as_str().cmp(b.1.as_str())));
        admitted_members.dedup();
        Self {
            key: GATE_CAL_FAMILY_KEY.to_owned(),
            admitted_members,
            has_correctly_specified: true,
            correctly_specified_payload_absent: true,
            visible_challenges: vec![
                "MortalityHazard".to_owned(),
                "HaulCost".to_owned(),
                "MarketStructure(Stress(MillClosure))".to_owned(),
            ],
        }
    }

    /// `FamilyDigest = derive_key("FMT-TRUTHFAM-1")` over canonical P-8 bytes of the row.
    pub fn family_digest(&self) -> Result<FamilyDigest, CalChallengeError> {
        let members_val = Value::Array(
            self.admitted_members
                .iter()
                .map(|(ax, id)| Value::Array(vec![Value::str(ax.as_str()), Value::str(id.as_str())]))
                .collect(),
        );
        let challenges_val = Value::Array(
            self.visible_challenges
                .iter()
                .map(|c| Value::str(c.as_str()))
                .collect(),
        );
        let v = obj([
            ("admitted_members", members_val),
            (
                "correctly_specified_payload_absent",
                Value::Bool(self.correctly_specified_payload_absent),
            ),
            ("has_correctly_specified", Value::Bool(self.has_correctly_specified)),
            ("key", Value::str(self.key.as_str())),
            ("visible_challenges", challenges_val),
        ]);
        let bytes = canonical::encode(&v)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.truthfam.encode", e.to_string()))?;
        Ok(FamilyDigest(Digest32::derive(FMT_TRUTHFAM_DOMAIN, &bytes)))
    }
}

/// Compute `members = derive_key("FMT-CALPLAN-1/members")` over the P-8 list of `(Axis, MemberId)`
/// pairs in `(axis, id)` order (`B3D-LEAD-22e`). Refuses `FFOREST-REF-620` (exit 3) if ANY
/// requested member does not resolve in `family.admitted_members`.
pub fn compute_members_digest(
    family: &TruthFamilyRow,
    roster: &[(String, MemberId)],
) -> Result<Digest32, CalChallengeError> {
    let admitted: BTreeSet<(&str, &str)> = family
        .admitted_members
        .iter()
        .map(|(a, id)| (a.as_str(), id.as_str()))
        .collect();
    let mut sorted: Vec<(&str, &str)> = Vec::with_capacity(roster.len());
    for (axis, id) in roster {
        if !admitted.contains(&(axis.as_str(), id.as_str())) {
            return Err(CalChallengeError::ref_620(
                "gym.gen.cal_challenges.unresolved_member",
                format!(
                    "member ({axis}, {}) does not resolve in family `{}`",
                    id.as_str(),
                    family.key
                ),
            ));
        }
        sorted.push((axis.as_str(), id.as_str()));
    }
    sorted.sort();
    sorted.dedup();
    let arr = Value::Array(
        sorted
            .into_iter()
            .map(|(a, id)| Value::Array(vec![Value::str(a), Value::str(id)]))
            .collect(),
    );
    let bytes = canonical::encode(&arr)
        .map_err(|e| CalChallengeError::ref_218("gym.gen.members.encode", e.to_string()))?;
    Ok(Digest32::derive(FMT_CALPLAN_MEMBERS_DOMAIN, &bytes))
}

/// Lightweight frozen campaign plan representation in K4 `gym::gen` carrying `legs` in
/// declaration order and its `FMT-CALPLAN-1` digest (`B3D-WP-08-82`, `B3D-LEAD-22e`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenCalPlan {
    pub landbase: LandbaseId,
    pub family: FamilyDigest,
    pub members: Digest32,
    pub legs: Vec<(CalChallenge, CalTarget)>,
    pub slots: u32,
    pub onset: u32,
    pub plan_digest: Digest32,
}

impl FrozenCalPlan {
    /// Standard v1 plan legs (`B3D-WP-08-82`):
    /// `[(Mortality { 2/1 }, MortalityVolume), (HaulShock { 5/4 }, Stumpage), (MillClosure, Stumpage)]`.
    pub fn design_v1_legs() -> Vec<(CalChallenge, CalTarget)> {
        vec![
            (
                CalChallenge::Mortality {
                    hazard: Ratio::new(2, 1).expect("2/1"),
                },
                CalTarget::MortalityVolume,
            ),
            (
                CalChallenge::HaulShock {
                    cost: Ratio::new(5, 4).expect("5/4"),
                },
                CalTarget::Stumpage,
            ),
            (CalChallenge::MillClosure, CalTarget::Stumpage),
        ]
    }

    pub fn freeze(
        landbase: LandbaseId,
        family: FamilyDigest,
        members: Digest32,
        legs: Vec<(CalChallenge, CalTarget)>,
    ) -> Result<Self, CalChallengeError> {
        let legs_val = Value::Array(
            legs.iter()
                .map(|(c, t)| Value::Array(vec![c.to_value(), t.to_value()]))
                .collect(),
        );
        let v = obj([
            ("family", family.to_value()),
            ("landbase", landbase.to_value()),
            ("legs", legs_val),
            ("members", members.to_value()),
            ("onset", Value::Int(13)),
            ("slots", Value::Int(24)),
        ]);
        let bytes = canonical::encode(&v)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.plan.encode", e.to_string()))?;
        let plan_digest = Digest32::derive(FMT_CALPLAN_DOMAIN, &bytes);
        Ok(Self {
            landbase,
            family,
            members,
            legs,
            slots: 24,
            onset: 13,
            plan_digest,
        })
    }
}

/// Build the `B3D-WP-10-37` / `B3D-LEAD-22e` §36.1 decision entry binding `(plan_digest,
/// LandbaseId, manifest_digest, analog_mill_universe_digest)` at freeze time before any draw.
pub fn build_wedge_freeze_decision_entry(
    date: CivilDate,
    plan: &FrozenCalPlan,
    manifest_digest: Digest32,
    analog_mill_universe_digest: Digest32,
    author: &Principal,
) -> Result<Vec<u8>, CalChallengeError> {
    let mut inputs = vec![
        plan.plan_digest,
        plan.landbase.0,
        manifest_digest,
        analog_mill_universe_digest,
    ];
    inputs.sort();
    inputs.dedup();
    let v = obj([
        ("author", author.to_value()),
        ("bead", Value::str("BD-882")),
        ("date", Value::str(date.to_string())),
        ("id", Value::str(format!("{date}-gate-cal-plan-freeze"))),
        (
            "inputs",
            Value::Array(inputs.iter().map(Canonical::to_value).collect()),
        ),
        (
            "outcome",
            Value::str(format!(
                "Frozen GATE-CAL plan {} on Landbase {}",
                plan.plan_digest.to_hex(),
                plan.landbase.0.to_hex()
            )),
        ),
        ("subject", Value::str("GATE-CAL-PLAN-FREEZE")),
        ("supersedes", Value::Null),
    ]);
    canonical::encode(&v)
        .map_err(|e| CalChallengeError::ref_218("gym.gen.decision.encode", e.to_string()))
}

/// Compute the 24 annual `GrowthCalendar` period boundaries starting at the first boundary at or
/// after `horizon_start` (`B3D-WP-10-37`).
pub fn growth_calendar_slots(
    calendar: &GrowthCalendar,
    horizon_start: ForestTime,
    slots: u32,
) -> Vec<(u32, CivilDate, CivilDate)> {
    let (h_date, micros) = horizon_start.to_civil();
    let b = calendar.year_boundary();
    let mut y = h_date.year();
    let cmp = (h_date.month(), h_date.day()).cmp(&(b.month(), b.day()));
    if cmp.is_gt() || (cmp.is_eq() && micros > 0) {
        y += 1;
    }
    (0..slots)
        .map(|i| {
            let y0 = y + i as i32;
            (i + 1, b.in_year(y0), b.in_year(y0 + 1))
        })
        .collect()
}

// ----------------------------------------------------------------------------- `cal-two-mill` KAT loader

/// Parsed `cal-two-mill` known-answer fixture (`BD-732` / `BD-882`).
#[derive(Clone, Debug, PartialEq)]
pub struct CalTwoMillKat {
    pub fixture_sha256: Sha256,
    pub slots: u32,
    pub onset_period: u32,
    pub mortality_eta_base: f64,
    pub mills: Vec<MillNode>,
    pub stands: Vec<CalStand>,
    pub arcs: Vec<HaulArc>,
    pub expected_unshifted_cents: i128,
    pub expected_haul_shock_cents: i128,
    pub expected_mill_closure_cents: i128,
}

/// Load and verify the `cal-two-mill` fixture bytes against its expected SHA-256 (`FFOREST-REF-218`
/// on any byte mismatch, `BD-882` `cal_two_mill_binds_row`).
pub fn load_cal_two_mill_kat(
    bytes: &[u8],
    expected_sha256_hex: &str,
    ctx: &UsdMoneyCtx,
) -> Result<CalTwoMillKat, CalChallengeError> {
    let got_sha = sha256(bytes);
    if got_sha.to_hex() != expected_sha256_hex {
        return Err(CalChallengeError::ref_218(
            "gym.gen.cal_two_mill.sha256_mismatch",
            format!(
                "cal-two-mill fixture sha256 {} != pinned {}",
                got_sha.to_hex(),
                expected_sha256_hex
            ),
        ));
    }
    let val = canonical::decode(bytes)
        .map_err(|e| CalChallengeError::ref_218("gym.gen.cal_two_mill.p8", e.to_string()))?;
    let slots = val
        .get("slots")
        .and_then(Value::as_int)
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.slots", "missing slots"))?
        as u32;
    let onset_period = val
        .get("onset_period")
        .and_then(Value::as_int)
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.onset", "missing onset"))?
        as u32;
    let mortality_eta_base = f64::from_value(
        val.get("mortality_eta_base")
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.eta", "missing eta"))?,
    )
    .map_err(|e| CalChallengeError::ref_218("gym.gen.cal_two_mill.eta", e.to_string()))?;

    let mut mills = Vec::new();
    for m in val
        .get("mills")
        .and_then(Value::as_array)
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.mills", "missing mills"))?
    {
        let nid = m
            .get("node_id")
            .and_then(Value::as_str)
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.node_id", "node_id"))?;
        let practical = m
            .get("practical_cap_t")
            .and_then(Value::as_int)
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.pcap", "pcap"))?
            as u64;
        let nameplate = m
            .get("nameplate_cap_t")
            .and_then(Value::as_int)
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.ncap", "ncap"))?
            as u64;
        let deliv = m
            .get("delivered_cents")
            .and_then(Value::as_int)
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.deliv", "deliv"))?;
        let sawlog = m
            .get("sawlog")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        mills.push(MillNode {
            id: MarketNodeId::new(nid)
                .map_err(|e| CalChallengeError::ref_218("gym.gen.cal_two_mill.nid", e.to_string()))?,
            is_sawlog: sawlog,
            practical_capacity_t: practical,
            nameplate_capacity_t: nameplate,
            delivered_price: ctx.cents(deliv)?,
            open: true,
        });
    }

    let per = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("pine.sawtimber.green_t")
            .map_err(|e| CalChallengeError::ref_218("gym.gen.cal_two_mill.per", e.to_string()))?,
        BasisSet::new(),
    )
    .map_err(|e| CalChallengeError::ref_218("gym.gen.cal_two_mill.per", e.to_string()))?;
    let mut stands = Vec::new();
    let mut arcs = Vec::new();
    for s in val
        .get("stands")
        .and_then(Value::as_array)
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.stands", "stands"))?
    {
        let sid = s
            .get("stand_id")
            .and_then(Value::as_str)
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.sid", "sid"))?;
        let standing = s
            .get("standing_green_t")
            .and_then(Value::as_int)
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.vol", "vol"))?
            as u64;
        let harvested = s
            .get("harvested_green_t")
            .and_then(Value::as_int)
            .unwrap_or(0) as u64;
        let stand_ref = NodeRef::new(sid)
            .map_err(|e| CalChallengeError::ref_218("gym.gen.cal_two_mill.sref", e.to_string()))?;
        stands.push(CalStand {
            stand_id: stand_ref.clone(),
            standing_sawtimber_green_t: standing,
            harvested_green_t: harvested,
            truth_mortality_eta: mortality_eta_base,
            model_mortality_eta: mortality_eta_base,
        });
        for pair in s
            .get("haul_cents")
            .and_then(Value::as_array)
            .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.haul", "haul"))?
        {
            let arr = pair
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.pair", "pair"))?;
            let to_str = arr[0]
                .as_str()
                .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.to", "to"))?;
            let cents = arr[1]
                .as_int()
                .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.hc", "hc"))?;
            arcs.push(HaulArc {
                from: stand_ref.clone(),
                to: MarketNodeId::new(to_str)
                    .map_err(|e| CalChallengeError::ref_218("gym.gen.cal_two_mill.toid", e.to_string()))?,
                cost: ctx.cents(cents)?,
                per: per.clone(),
                cap: None,
                route_claim: true,
            });
        }
    }

    let exp = val
        .get("stumpage_expected_cents")
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.exp", "exp"))?;
    let expected_unshifted_cents = exp
        .get("unshifted")
        .and_then(Value::as_int)
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.exp_u", "unshifted"))?;
    let expected_haul_shock_cents = exp
        .get("haul_shock_5_4")
        .and_then(Value::as_int)
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.exp_h", "haul_shock"))?;
    let expected_mill_closure_cents = exp
        .get("mill_closure")
        .and_then(Value::as_int)
        .ok_or_else(|| CalChallengeError::ref_218("gym.gen.cal_two_mill.exp_m", "mill_closure"))?;

    Ok(CalTwoMillKat {
        fixture_sha256: got_sha,
        slots,
        onset_period,
        mortality_eta_base,
        mills,
        stands,
        arcs,
        expected_unshifted_cents,
        expected_haul_shock_cents,
        expected_mill_closure_cents,
    })
}

// ----------------------------------------------------------------------------- Unit & metamorphic tests (BD-882)

#[cfg(test)]
pub mod tests {
    use super::*;
    use fforest_core::ids::{PersonId, RegionId, RoleId};
    use fforest_core::time::DayOfYear;
    use fforest_core::units::MeasUnit;

    const KAT_BYTES: &[u8] =
        include_bytes!("../../tests/fixtures/cal_two_mill/cal_two_mill_kat.json");

    fn load_kat() -> (UsdMoneyCtx, CalTwoMillKat) {
        let ctx = UsdMoneyCtx::new().expect("ctx");
        let kat = load_cal_two_mill_kat(KAT_BYTES, CAL_TWO_MILL_KAT_SHA256, &ctx).expect("kat");
        (ctx, kat)
    }

    fn run_kat_leg(
        world_tag: &str,
        challenge: CalChallenge,
        target: CalTarget,
        kat: &CalTwoMillKat,
        ctx: &UsdMoneyCtx,
        store: &mut SealedTargetStore,
    ) -> Vec<SlotTargetRealization> {
        simulate_challenge_leg(
            &ChallengeLegInput {
                world_tag,
                challenge,
                target,
                slots: kat.slots,
                onset_period: kat.onset_period,
                stands: &kat.stands,
                mills: &kat.mills,
                arcs: &kat.arcs,
            },
            ctx,
            store,
        )
        .expect("simulate leg")
    }

    #[test]
    fn cal_mortality_cumhazard_doubles() {
        let (ctx, kat) = load_kat();
        let mut store_base = SealedTargetStore::default();
        let mut store_mort = SealedTargetStore::default();
        let base_rows = run_kat_leg(
            "base",
            CalChallenge::HaulShock {
                cost: Ratio::new(1, 1).expect("1"),
            },
            CalTarget::MortalityVolume,
            &kat,
            &ctx,
            &mut store_base,
        );
        let mort_rows = run_kat_leg(
            "mort",
            CalChallenge::Mortality {
                hazard: Ratio::new(2, 1).expect("2"),
            },
            CalTarget::MortalityVolume,
            &kat,
            &ctx,
            &mut store_mort,
        );

        // Periods 1..=12 are byte-identical.
        for (base, mort) in base_rows[..12].iter().zip(&mort_rows[..12]) {
            assert_eq!(base.truth_hazard, mort.truth_hazard);
            assert_eq!(base.value, mort.value);
        }
        // Cumulative hazard over periods 13..=24 doubles exactly; S' = S^2.
        let cum_base: f64 = base_rows[12..24].iter().map(|r| r.truth_hazard).sum();
        let cum_mort: f64 = mort_rows[12..24].iter().map(|r| r.truth_hazard).sum();
        assert!((cum_mort - 2.0 * cum_base).abs() < 1e-12);
        let s_base = det::exp(-cum_base);
        let s_mort = det::exp(-cum_mort);
        assert!((s_mort - s_base * s_base).abs() < 1e-12);
    }

    #[test]
    fn cal_mortality_truth_only() {
        let (ctx, kat) = load_kat();
        let mut store = SealedTargetStore::default();
        let rows = run_kat_leg(
            "mort",
            CalChallenge::Mortality {
                hazard: Ratio::new(2, 1).expect("2"),
            },
            CalTarget::MortalityVolume,
            &kat,
            &ctx,
            &mut store,
        );
        let expected_model_h = det::exp(kat.mortality_eta_base);
        for row in &rows {
            assert!((row.model_hazard - expected_model_h).abs() < 1e-14);
        }
    }

    #[test]
    fn cal_haulshock_exact() {
        let (ctx, mut kat) = load_kat();
        let cap = ExactQty::new(100, 0, MeasUnit(1));
        kat.arcs[0].cap = Some(cap);
        let factor = Ratio::new(5, 4).expect("5/4");
        let shocked = apply_haul_shock(&kat.arcs, factor, &ctx).expect("shock");
        assert_eq!(shocked[0].cost.mantissa, 1000); // $8.00 * 5/4 = $10.00
        assert_eq!(shocked[1].cost.mantissa, 1250); // $10.00 * 5/4 = $12.50
        assert_eq!(shocked[2].cost.mantissa, 1500); // $12.00 * 5/4 = $15.00
        assert_eq!(shocked[3].cost.mantissa, 1000); // $8.00 * 5/4 = $10.00
        assert_eq!(shocked[0].cap, Some(cap));
        assert_eq!(shocked[0].per, kat.arcs[0].per);
    }

    #[test]
    fn cal_millclosure_largest_node() {
        let (_ctx, kat) = load_kat();
        // mill-alpha has larger PRACTICAL capacity (500k vs 300k), even though mill-beta has
        // larger NAMEPLATE capacity (600k vs 520k) -> mill-alpha must close.
        assert_eq!(
            select_mill_closure_node(&kat.mills).expect("node").as_str(),
            "mill-alpha"
        );
        // Tie in practical capacity -> lowest raw MarketNodeId wins.
        let mut tied = kat.mills.clone();
        tied[0].id = MarketNodeId::new("mill-z").expect("z");
        tied[1].id = MarketNodeId::new("mill-a").expect("a");
        tied[1].practical_capacity_t = tied[0].practical_capacity_t;
        assert_eq!(
            select_mill_closure_node(&tied).expect("tied").as_str(),
            "mill-a"
        );
    }

    #[test]
    fn cal_millclosure_never_reopens() {
        let (ctx, kat) = load_kat();
        let mut store = SealedTargetStore::default();
        let rows = run_kat_leg(
            "close",
            CalChallenge::MillClosure,
            CalTarget::Stumpage,
            &kat,
            &ctx,
            &mut store,
        );
        for row in &rows[..12] {
            assert_eq!(row.closed_node, None);
        }
        for row in &rows[12..24] {
            assert_eq!(
                row.closed_node.as_ref().map(MarketNodeId::as_str),
                Some("mill-alpha")
            );
            assert_eq!(row.exact_cents, Some(kat.expected_mill_closure_cents));
        }
    }

    #[test]
    fn cal_target_mortality_volume() {
        let (ctx, kat) = load_kat();
        let mut store = SealedTargetStore::default();
        let rows = run_kat_leg(
            "mort",
            CalChallenge::Mortality {
                hazard: Ratio::new(2, 1).expect("2"),
            },
            CalTarget::MortalityVolume,
            &kat,
            &ctx,
            &mut store,
        );
        let p_base = 1.0 - det::exp(-det::exp(kat.mortality_eta_base));
        let p_shift = 1.0 - det::exp(-2.0 * det::exp(kat.mortality_eta_base));
        let expected_slot1 = 200.0 * p_base;
        assert!((rows[0].value.expect("v1") - expected_slot1).abs() < 1e-12);
        let alive_after_12 = 200.0 * (1.0 - p_base).powi(12);
        let expected_slot13 = alive_after_12 * p_shift;
        assert!((rows[12].value.expect("v13") - expected_slot13).abs() < 1e-10);
    }

    #[test]
    fn cal_target_stumpage_two_mill() {
        let (ctx, kat) = load_kat();
        let mut store_h = SealedTargetStore::default();
        let rows_h = run_kat_leg(
            "haul",
            CalChallenge::HaulShock {
                cost: Ratio::new(5, 4).expect("5/4"),
            },
            CalTarget::Stumpage,
            &kat,
            &ctx,
            &mut store_h,
        );
        assert_eq!(rows_h[0].exact_cents, Some(kat.expected_unshifted_cents)); // 3520
        assert_eq!(rows_h[12].exact_cents, Some(kat.expected_haul_shock_cents)); // 3320

        let mut store_c = SealedTargetStore::default();
        let rows_c = run_kat_leg(
            "close",
            CalChallenge::MillClosure,
            CalTarget::Stumpage,
            &kat,
            &ctx,
            &mut store_c,
        );
        assert_eq!(rows_c[11].exact_cents, Some(kat.expected_unshifted_cents)); // 3520
        assert_eq!(rows_c[12].exact_cents, Some(kat.expected_mill_closure_cents)); // 3280
    }

    #[test]
    fn cal_stumpage_standing_volume_weights() {
        let (_ctx, mut kat) = load_kat();
        let s1 = compute_stumpage_cents(&kat.stands, &kat.mills, &kat.arcs).expect("s1");
        // Change harvested volume dramatically while keeping standing volume fixed.
        kat.stands[0].harvested_green_t = 999;
        kat.stands[1].harvested_green_t = 0;
        let s2 = compute_stumpage_cents(&kat.stands, &kat.mills, &kat.arcs).expect("s2");
        assert_eq!(s1, s2);
    }

    #[test]
    fn cal_zero_volume_slot_missing() {
        let (ctx, mut kat) = load_kat();
        for s in &mut kat.stands {
            s.standing_sawtimber_green_t = 0;
        }
        let mut store = SealedTargetStore::default();
        let rows = run_kat_leg(
            "zero",
            CalChallenge::MillClosure,
            CalTarget::Stumpage,
            &kat,
            &ctx,
            &mut store,
        );
        assert!(rows.iter().all(|r| r.missing && r.value.is_none()));
        assert_eq!(verdict_if_any_missing(&rows, Verdict::Pass), Verdict::Pending);
    }

    #[test]
    fn cal_legs_from_plan() {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        let p1 = FrozenCalPlan::freeze(lb, fam, mem, FrozenCalPlan::design_v1_legs()).expect("p1");
        let mut reordered = FrozenCalPlan::design_v1_legs();
        reordered.swap(0, 1);
        let p2 = FrozenCalPlan::freeze(lb, fam, mem, reordered).expect("p2");
        assert_ne!(p1.plan_digest, p2.plan_digest);
        assert_eq!(p1.legs.len(), 3);
    }

    #[test]
    fn cal_two_mill_binds_row() {
        let ctx = UsdMoneyCtx::new().expect("ctx");
        let mut tampered = KAT_BYTES.to_vec();
        tampered[0] = b' ';
        let err = load_cal_two_mill_kat(&tampered, CAL_TWO_MILL_KAT_SHA256, &ctx)
            .expect_err("tampered fixture must refuse 218");
        assert_eq!(err.code, REF_218);
    }

    #[test]
    fn cal_target_sealed() {
        let (ctx, kat) = load_kat();
        let mut store = SealedTargetStore::default();
        let _ = run_kat_leg(
            "sealed",
            CalChallenge::MillClosure,
            CalTarget::Stumpage,
            &kat,
            &ctx,
            &mut store,
        );
        let sealer_read = store.read(TargetAccessRole::Sealer, "sealed", 13).expect("sealer ok");
        assert_eq!(sealer_read.exact_cents, Some(kat.expected_mill_closure_cents));
        let agent_err = store
            .read(TargetAccessRole::Agent, "sealed", 13)
            .expect_err("agent must refuse 601");
        assert_eq!(agent_err.code, RefusalCode(601));
        assert_eq!(agent_err.exit, 7);
    }

    #[test]
    fn cal_condition_mapping() {
        let from = ForestTime::from_micros(1_800_000_000_000_000);
        let snap = Digest32([0x44; 32]);
        let node = MarketNodeId::new("mill-alpha").expect("node");
        assert!(matches!(
            map_challenge_to_condition(
                CalChallenge::Mortality { hazard: Ratio::new(2, 1).expect("2") },
                from,
                None,
                snap
            )
            .expect("mort"),
            MisspecKind::MortalityHazard { scale, from: f } if scale == Ratio::new(2, 1).expect("2") && f == from
        ));
        assert!(matches!(
            map_challenge_to_condition(
                CalChallenge::HaulShock { cost: Ratio::new(5, 4).expect("5/4") },
                from,
                None,
                snap
            )
            .expect("haul"),
            MisspecKind::HaulCost { factor, from: f } if factor == Ratio::new(5, 4).expect("5/4") && f == from
        ));
        assert!(matches!(
            map_challenge_to_condition(CalChallenge::MillClosure, from, Some(&node), snap)
                .expect("close"),
            MisspecKind::MarketStructure(Stress(ref evs))
                if matches!(evs.as_slice(), [MarketEvent::MillClosure { node: n, clock }] if *n == node && clock.effective_at == from)
        ));
    }

    #[test]
    fn cal_family_row_registered() {
        let fam = TruthFamilyRow::gate_cal_sabinepine_01(vec![
            ("BackgroundMortality".to_owned(), MemberId::new("m-fia-v1").expect("id")),
            ("DiameterGrowth".to_owned(), MemberId::new("m-fia-v1").expect("id")),
        ]);
        assert_eq!(fam.key, GATE_CAL_FAMILY_KEY);
        assert!(fam.has_correctly_specified && fam.correctly_specified_payload_absent);
        assert_eq!(fam.visible_challenges.len(), 3);
        let fd = fam.family_digest().expect("fd");
        let plan = FrozenCalPlan::freeze(
            LandbaseId(Digest32([0x10; 32])),
            fd,
            Digest32([0x20; 32]),
            FrozenCalPlan::design_v1_legs(),
        )
        .expect("plan");
        assert_eq!(plan.family, fd);
    }

    #[test]
    fn cal_members_digest_and_unresolved_620() {
        let fam = TruthFamilyRow::gate_cal_sabinepine_01(vec![
            ("BackgroundMortality".to_owned(), MemberId::new("m-fia-v1").expect("id")),
            ("DiameterGrowth".to_owned(), MemberId::new("m-fia-v1").expect("id")),
        ]);
        let roster_a = vec![
            ("DiameterGrowth".to_owned(), MemberId::new("m-fia-v1").expect("id")),
            ("BackgroundMortality".to_owned(), MemberId::new("m-fia-v1").expect("id")),
        ];
        let roster_b = vec![
            ("BackgroundMortality".to_owned(), MemberId::new("m-fia-v1").expect("id")),
            ("DiameterGrowth".to_owned(), MemberId::new("m-fia-v1").expect("id")),
        ];
        assert_eq!(
            compute_members_digest(&fam, &roster_a).expect("a"),
            compute_members_digest(&fam, &roster_b).expect("b")
        );
        let err = compute_members_digest(
            &fam,
            &[("DiameterGrowth".to_owned(), MemberId::new("unadmitted-x").expect("id"))],
        )
        .expect_err("unresolved member must refuse 620");
        assert_eq!(err.code, RefusalCode(620));
        assert_eq!(err.exit, 3);
    }

    #[test]
    fn cal_plan_frozen_with_decision_entry() {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        let manifest_dig = Digest32([0x44; 32]);
        let univ_dig = Digest32([0x55; 32]);
        let plan = FrozenCalPlan::freeze(lb, fam, mem, FrozenCalPlan::design_v1_legs()).expect("p");
        let author = Principal::Human {
            person: PersonId::new("gym-lead").expect("p"),
            role: RoleId::new("lead").expect("r"),
        };
        let bytes = build_wedge_freeze_decision_entry(
            CivilDate::new(2026, 12, 24).expect("d"),
            &plan,
            manifest_dig,
            univ_dig,
            &author,
        )
        .expect("entry");
        let text = String::from_utf8(bytes).expect("utf8");
        assert!(text.contains(&plan.plan_digest.to_hex()));
        assert!(text.contains(&lb.0.to_hex()));
        assert!(text.contains(&manifest_dig.to_hex()));
        assert!(text.contains(&univ_dig.to_hex()));
    }

    #[test]
    fn cal_wedge_pins() {
        let (ctx, mut kat) = load_kat();
        // Add a larger non-Sawlog (pulpwood) mill; MillClosure must ignore it and still close mill-alpha.
        kat.mills.push(MillNode {
            id: MarketNodeId::new("mill-pulp-giant").expect("pulp"),
            is_sawlog: false,
            practical_capacity_t: 9_999_999,
            nameplate_capacity_t: 9_999_999,
            delivered_price: ctx.cents(2000).expect("20"),
            open: true,
        });
        assert_eq!(
            select_mill_closure_node(&kat.mills).expect("sawlog").as_str(),
            "mill-alpha"
        );
        assert!(kat.arcs.iter().all(|a| a.route_claim));

        let cal = GrowthCalendar::new(
            DayOfYear::new(10, 1).expect("oct1"),
            RegionId::new("us-south").expect("reg"),
        )
        .expect("cal");
        let slots = growth_calendar_slots(&cal, ForestTime::from_micros(1_767_225_600_000_000), 24);
        assert_eq!(slots.len(), 24);
        assert_eq!(slots[0].0, 1);
        assert_eq!(slots[12].0, 13);
        assert_eq!(slots[23].0, 24);
    }

    #[test]
    fn meta_haul_factor_one_identity() {
        let (ctx, kat) = load_kat();
        let mut store_one = SealedTargetStore::default();
        let rows_one = run_kat_leg(
            "id",
            CalChallenge::HaulShock {
                cost: Ratio::new(1, 1).expect("1/1"),
            },
            CalTarget::Stumpage,
            &kat,
            &ctx,
            &mut store_one,
        );
        for row in &rows_one {
            assert_eq!(row.exact_cents, Some(kat.expected_unshifted_cents));
        }
    }
}
