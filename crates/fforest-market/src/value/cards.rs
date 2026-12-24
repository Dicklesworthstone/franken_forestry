//! §26.4 / §26.8 `DecisionCard` (`FMT-DECCARD-1`), `CardTier`, `PricingMode`,
//! `Alternative`, `Headline`, dominance (Pathwise, FSD, weighted SSD, ConditionFragile),
//! tail risk (`VaR95` / `CVaR95` / `Indeterminate`), frozen slate (`G-DEC-SLATE`),
//! and charter-field invariants (`BD-220` / `ff-bd-220-j407`, `ADR-DEC-01`..`04`, `ADR-DEC-09`).
//!
//! Pure Layer-K4/K2 kernel (`#![forbid(unsafe_code)]`, zero `std::fs`/`std::time`/`std::env`,
//! zero authority-bearing fields per `INV-DEC-4`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_claim::{EvidenceClass, claim::evidence};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant,
};
use fforest_core::claim::Track;
use fforest_core::data_contract::{CvarLimit, ObjectiveValue, RiskPreference, ValueBridge};
use fforest_core::ids::{
    CardId, ClaimRef, Digest32, EstimatorId, ForecastRef, GateId, GateRef, MarketEventRef,
    MeasurementId, MonitorRef, ObligationRef, OutletRef, PolicyRef, Principal, QuoteBookId,
    RefusalRef, RightsBundleRef, RoleId, UuTermRef,
};
use fforest_core::money::Money;
use fforest_core::refusal::{self, Refusal, RefusalCode};
use fforest_core::time::ForestTime;
use fforest_core::units::{Color, Ratio};
use fforest_growth::inventory::voi::VoiEstimate;

use crate::market::WorldConditionId;
use super::company::{exact_static_cvar, lower_quantile_integrals, refusal_matches_semantic};

/// BLAKE3 derive_key context for `FMT-DECCARD-1` (`DecisionCard.digest`).
pub const FORMAT_DECCARD_V1: &str = "FMT-DECCARD-1";
/// BLAKE3 derive_key context for frozen slate digests (`Headline.slate`).
pub const FORMAT_DECCARD_SLATE_V1: &str = "FMT-DECCARD-1/slate";
/// Maximum byte length of `DecisionCard.one_screen_summary` (§26.4).
pub const MAX_ONE_SCREEN_SUMMARY_BYTES: usize = 4_096;
/// Fail-closed default quote horizon duration in years (`OPEN-DEC-2`).
pub const DEFAULT_QUOTE_HORIZON_YEARS: u32 = 2;

fn refuse_semantic(semantic_code: u16, fallback: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(RefusalCode(semantic_code), loc).unwrap_or_else(|_| {
        Refusal::at(fallback, format!("{loc}.ref{semantic_code}")).expect("owned fallback code")
    })
}

/// Check whether a refusal carries a target semantic code (promoted in `rows.rs` or via
/// same-exit `.ref<N>` adapter).
pub fn card_refusal_matches(err: &Refusal, semantic_code: u16) -> bool {
    refusal_matches_semantic(err, semantic_code)
}

// ================================================================================================
// §26.8 Core Types (FMT-DECCARD-1)
// ================================================================================================

/// Canonical alternative key within a `DecisionCard` slate.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AltId(pub String);

impl AltId {
    pub fn new(s: impl Into<String>) -> Result<Self, Refusal> {
        let s = s.into();
        if s.is_empty() {
            return Err(Refusal::at(refusal::REF_110, "value.cards.alt_id.empty").expect("REF_110"));
        }
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Canonical for AltId {
    fn to_value(&self) -> Value {
        Value::str(&self.0)
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let s = String::from_value(v)?;
        if s.is_empty() {
            return Err(CanonicalError::new(0, "empty AltId"));
        }
        Ok(Self(s))
    }
}

/// Non-authoritative signoff record preserved on a card (§26.8; authority comes solely from §28).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signoff {
    pub role: RoleId,
    pub principal: Principal,
    pub act: Digest32,
    pub at: ForestTime,
}

impl Canonical for Signoff {
    fn to_value(&self) -> Value {
        obj([
            ("act", self.act.to_value()),
            ("at", self.at.to_value()),
            ("principal", self.principal.to_value()),
            ("role", self.role.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["act", "at", "principal", "role"])?;
        Ok(Self {
            role: RoleId::from_value(v.get("role").expect("checked"))?,
            principal: Principal::from_value(v.get("principal").expect("checked"))?,
            act: Digest32::from_value(v.get("act").expect("checked"))?,
            at: ForestTime::from_value(v.get("at").expect("checked"))?,
        })
    }
}

/// Fixed delivered or stumpage outlet price row for `PricingMode::FixedPrice`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedOutletPrice {
    pub outlet: OutletRef,
    pub product: String,
    pub price: Money,
}

impl Canonical for FixedOutletPrice {
    fn to_value(&self) -> Value {
        obj([
            ("outlet", self.outlet.to_value()),
            ("price", self.price.to_value()),
            ("product", Value::str(&self.product)),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["outlet", "price", "product"])?;
        Ok(Self {
            outlet: OutletRef::from_value(v.get("outlet").expect("checked"))?,
            product: String::from_value(v.get("product").expect("checked"))?,
            price: Money::from_value(v.get("price").expect("checked"))?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextExperiment {
    Selected(VoiEstimate),
    NoPositiveVoi {
        reason: String,
        best_checked: Option<VoiEstimate>,
    },
}

impl Canonical for NextExperiment {
    fn to_value(&self) -> Value {
        match self {
            Self::Selected(est) => variant("Selected", est.to_value()),
            Self::NoPositiveVoi {
                reason,
                best_checked,
            } => variant(
                "NoPositiveVoi",
                obj([
                    ("best_checked", best_checked.to_value()),
                    ("reason", Value::str(reason)),
                ]),
            ),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid NextExperiment"))?;
        match fields[0].0.as_str() {
            "Selected" => Ok(Self::Selected(VoiEstimate::from_value(&fields[0].1)?)),
            "NoPositiveVoi" => {
                let p = &fields[0].1;
                require_fields(p, &["best_checked", "reason"])?;
                Ok(Self::NoPositiveVoi {
                    reason: String::from_value(p.get("reason").expect("checked"))?,
                    best_checked: Option::<VoiEstimate>::from_value(
                        p.get("best_checked").expect("checked"),
                    )?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown NextExperiment variant")),
        }
    }
}

/// Advisory release path classification (`INV-DEC-4`: never grants authority).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReleasePath {
    Harness,
    RatifiedPlanLine,
    Mandate,
    Token,
    Dual,
    Blocked,
}

impl ReleasePath {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Harness => "Harness",
            Self::RatifiedPlanLine => "RatifiedPlanLine",
            Self::Mandate => "Mandate",
            Self::Token => "Token",
            Self::Dual => "Dual",
            Self::Blocked => "Blocked",
        }
    }
}

impl Canonical for ReleasePath {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        match v.as_str() {
            Some("Harness") => Ok(Self::Harness),
            Some("RatifiedPlanLine") => Ok(Self::RatifiedPlanLine),
            Some("Mandate") => Ok(Self::Mandate),
            Some("Token") => Ok(Self::Token),
            Some("Dual") => Ok(Self::Dual),
            Some("Blocked") => Ok(Self::Blocked),
            _ => Err(CanonicalError::new(0, "unknown ReleasePath variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DominanceFlag {
    PathwiseDominated { by: AltId },
    FsdDominated { by: AltId },
    SsdDominated { by: AltId },
    ConditionFragile { loss_share: Ratio },
}

impl Canonical for DominanceFlag {
    fn to_value(&self) -> Value {
        match self {
            Self::PathwiseDominated { by } => {
                variant("PathwiseDominated", obj([("by", by.to_value())]))
            }
            Self::FsdDominated { by } => variant("FsdDominated", obj([("by", by.to_value())])),
            Self::SsdDominated { by } => variant("SsdDominated", obj([("by", by.to_value())])),
            Self::ConditionFragile { loss_share } => variant(
                "ConditionFragile",
                obj([("loss_share", loss_share.to_value())]),
            ),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid DominanceFlag"))?;
        let p = &fields[0].1;
        match fields[0].0.as_str() {
            "PathwiseDominated" => {
                require_fields(p, &["by"])?;
                Ok(Self::PathwiseDominated {
                    by: AltId::from_value(p.get("by").expect("checked"))?,
                })
            }
            "FsdDominated" => {
                require_fields(p, &["by"])?;
                Ok(Self::FsdDominated {
                    by: AltId::from_value(p.get("by").expect("checked"))?,
                })
            }
            "SsdDominated" => {
                require_fields(p, &["by"])?;
                Ok(Self::SsdDominated {
                    by: AltId::from_value(p.get("by").expect("checked"))?,
                })
            }
            "ConditionFragile" => {
                require_fields(p, &["loss_share"])?;
                Ok(Self::ConditionFragile {
                    loss_share: Ratio::from_value(p.get("loss_share").expect("checked"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown DominanceFlag variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegretTable {
    pub rows: Vec<(AltId, ClaimRef)>,
}

impl Canonical for RegretTable {
    fn to_value(&self) -> Value {
        let arr: Vec<Value> = self
            .rows
            .iter()
            .map(|(a, c)| obj([("alt", a.to_value()), ("regret", c.to_value())]))
            .collect();
        obj([("rows", Value::Array(arr))])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["rows"])?;
        let arr = v
            .get("rows")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "RegretTable.rows must be array"))?;
        let mut rows = Vec::with_capacity(arr.len());
        for item in arr {
            require_fields(item, &["alt", "regret"])?;
            rows.push((
                AltId::from_value(item.get("alt").expect("checked"))?,
                ClaimRef::from_value(item.get("regret").expect("checked"))?,
            ));
        }
        Ok(Self { rows })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flip {
    pub variable: String,
    pub threshold: ClaimRef,
    pub from_alt: AltId,
    pub to_alt: AltId,
}

impl Canonical for Flip {
    fn to_value(&self) -> Value {
        obj([
            ("from_alt", self.from_alt.to_value()),
            ("threshold", self.threshold.to_value()),
            ("to_alt", self.to_alt.to_value()),
            ("variable", Value::str(&self.variable)),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["from_alt", "threshold", "to_alt", "variable"])?;
        Ok(Self {
            variable: String::from_value(v.get("variable").expect("checked"))?,
            threshold: ClaimRef::from_value(v.get("threshold").expect("checked"))?,
            from_alt: AltId::from_value(v.get("from_alt").expect("checked"))?,
            to_alt: AltId::from_value(v.get("to_alt").expect("checked"))?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EstimatorPath {
    pub required_gate: GateId,
    pub missing_inputs: Vec<String>,
}

impl Canonical for EstimatorPath {
    fn to_value(&self) -> Value {
        obj([
            ("missing_inputs", self.missing_inputs.to_value()),
            ("required_gate", self.required_gate.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["missing_inputs", "required_gate"])?;
        Ok(Self {
            required_gate: GateId::from_value(v.get("required_gate").expect("checked"))?,
            missing_inputs: Vec::<String>::from_value(
                v.get("missing_inputs").expect("checked"),
            )?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PricingMode {
    FixedPrice {
        prices: Vec<FixedOutletPrice>,
        shocks: Vec<MarketEventRef>,
    },
    QuoteBook(QuoteBookId),
}

impl Canonical for PricingMode {
    fn to_value(&self) -> Value {
        match self {
            Self::FixedPrice { prices, shocks } => variant(
                "FixedPrice",
                obj([("prices", prices.to_value()), ("shocks", shocks.to_value())]),
            ),
            Self::QuoteBook(id) => variant("QuoteBook", id.to_value()),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid PricingMode"))?;
        match fields[0].0.as_str() {
            "FixedPrice" => {
                let p = &fields[0].1;
                require_fields(p, &["prices", "shocks"])?;
                Ok(Self::FixedPrice {
                    prices: Vec::<FixedOutletPrice>::from_value(p.get("prices").expect("checked"))?,
                    shocks: Vec::<MarketEventRef>::from_value(p.get("shocks").expect("checked"))?,
                })
            }
            "QuoteBook" => Ok(Self::QuoteBook(QuoteBookId::from_value(&fields[0].1)?)),
            _ => Err(CanonicalError::new(0, "unknown PricingMode variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardTier {
    QuoteHorizon {
        until: ForestTime,
        pricing: PricingMode,
    },
    Strategic {
        conditions: Vec<WorldConditionId>,
    },
}

impl Canonical for CardTier {
    fn to_value(&self) -> Value {
        match self {
            Self::QuoteHorizon { until, pricing } => variant(
                "QuoteHorizon",
                obj([
                    ("pricing", pricing.to_value()),
                    ("until", until.to_value()),
                ]),
            ),
            Self::Strategic { conditions } => variant(
                "Strategic",
                obj([(
                    "conditions",
                    Value::Array(conditions.iter().map(|c| c.0.to_value()).collect()),
                )]),
            ),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid CardTier"))?;
        match fields[0].0.as_str() {
            "QuoteHorizon" => {
                let p = &fields[0].1;
                require_fields(p, &["pricing", "until"])?;
                Ok(Self::QuoteHorizon {
                    until: ForestTime::from_value(p.get("until").expect("checked"))?,
                    pricing: PricingMode::from_value(p.get("pricing").expect("checked"))?,
                })
            }
            "Strategic" => {
                let p = &fields[0].1;
                require_fields(p, &["conditions"])?;
                let arr = p
                    .get("conditions")
                    .and_then(Value::as_array)
                    .ok_or_else(|| CanonicalError::new(0, "Strategic.conditions must be array"))?;
                let mut conditions = Vec::with_capacity(arr.len());
                for item in arr {
                    conditions.push(WorldConditionId(Digest32::from_value(item)?));
                }
                Ok(Self::Strategic { conditions })
            }
            _ => Err(CanonicalError::new(0, "unknown CardTier variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AltKind {
    DoNothing,
    BuyEvidence(MeasurementId),
    Plan,
    Policy,
}

impl Canonical for AltKind {
    fn to_value(&self) -> Value {
        match self {
            Self::DoNothing => Value::str("DoNothing"),
            Self::BuyEvidence(m) => variant("BuyEvidence", m.to_value()),
            Self::Plan => Value::str("Plan"),
            Self::Policy => Value::str("Policy"),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = v.as_str() {
            return match s {
                "DoNothing" => Ok(Self::DoNothing),
                "Plan" => Ok(Self::Plan),
                "Policy" => Ok(Self::Policy),
                _ => Err(CanonicalError::new(0, "unknown AltKind unit variant")),
            };
        }
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid AltKind"))?;
        match fields[0].0.as_str() {
            "BuyEvidence" => Ok(Self::BuyEvidence(MeasurementId::from_value(&fields[0].1)?)),
            _ => Err(CanonicalError::new(0, "unknown AltKind variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alternative {
    pub id: AltId,
    pub kind: AltKind,
    pub recourse: PolicyRef,
    pub obligations: Vec<ObligationRef>,
    pub rights_retained: Vec<RightsBundleRef>,
}

impl Canonical for Alternative {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("kind", self.kind.to_value()),
            ("obligations", self.obligations.to_value()),
            ("recourse", self.recourse.to_value()),
            ("rights_retained", self.rights_retained.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            v,
            &["id", "kind", "obligations", "recourse", "rights_retained"],
        )?;
        Ok(Self {
            id: AltId::from_value(v.get("id").expect("checked"))?,
            kind: AltKind::from_value(v.get("kind").expect("checked"))?,
            recourse: PolicyRef::from_value(v.get("recourse").expect("checked"))?,
            obligations: Vec::<ObligationRef>::from_value(v.get("obligations").expect("checked"))?,
            rights_retained: Vec::<RightsBundleRef>::from_value(
                v.get("rights_retained").expect("checked"),
            )?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadlineChoice {
    Chosen(AltId),
    Blocked { least_tail: AltId },
}

impl Canonical for HeadlineChoice {
    fn to_value(&self) -> Value {
        match self {
            Self::Chosen(id) => variant("Chosen", id.to_value()),
            Self::Blocked { least_tail } => {
                variant("Blocked", obj([("least_tail", least_tail.to_value())]))
            }
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid HeadlineChoice"))?;
        match fields[0].0.as_str() {
            "Chosen" => Ok(Self::Chosen(AltId::from_value(&fields[0].1)?)),
            "Blocked" => {
                require_fields(&fields[0].1, &["least_tail"])?;
                Ok(Self::Blocked {
                    least_tail: AltId::from_value(fields[0].1.get("least_tail").expect("checked"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown HeadlineChoice variant")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headline {
    pub choice: HeadlineChoice,
    pub ev: ClaimRef,
    pub cvar: ClaimRef,
    pub limit: CvarLimit,
    pub loo_stable: Vec<(AltId, bool)>,
    pub slate: Digest32,
}

impl Canonical for Headline {
    fn to_value(&self) -> Value {
        let loo: Vec<Value> = self
            .loo_stable
            .iter()
            .map(|(a, s)| obj([("alt", a.to_value()), ("stable", Value::Bool(*s))]))
            .collect();
        obj([
            ("choice", self.choice.to_value()),
            ("cvar", self.cvar.to_value()),
            ("ev", self.ev.to_value()),
            ("limit", self.limit.to_value()),
            ("loo_stable", Value::Array(loo)),
            ("slate", self.slate.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        require_fields(v, &["choice", "cvar", "ev", "limit", "loo_stable", "slate"])?;
        let arr = v
            .get("loo_stable")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "Headline.loo_stable must be array"))?;
        let mut loo_stable = Vec::with_capacity(arr.len());
        for item in arr {
            require_fields(item, &["alt", "stable"])?;
            loo_stable.push((
                AltId::from_value(item.get("alt").expect("checked"))?,
                bool::from_value(item.get("stable").expect("checked"))?,
            ));
        }
        Ok(Self {
            choice: HeadlineChoice::from_value(v.get("choice").expect("checked"))?,
            ev: ClaimRef::from_value(v.get("ev").expect("checked"))?,
            cvar: ClaimRef::from_value(v.get("cvar").expect("checked"))?,
            limit: CvarLimit::from_value(v.get("limit").expect("checked"))?,
            loo_stable,
            slate: Digest32::from_value(v.get("slate").expect("checked"))?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TailField {
    Estimated {
        risk_preference: RiskPreference,
        var95: Box<ClaimRef>,
        cvar95: Box<ClaimRef>,
        breach_prob: Box<ClaimRef>,
        bounds: Box<ClaimRef>,
        estimator: EstimatorId,
    },
    Indeterminate {
        risk_preference: RiskPreference,
        path: EstimatorPath,
    },
}

impl TailField {
    pub fn risk_preference(&self) -> RiskPreference {
        match self {
            Self::Estimated { risk_preference, .. }
            | Self::Indeterminate { risk_preference, .. } => *risk_preference,
        }
    }

    pub fn is_indeterminate(&self) -> bool {
        matches!(self, Self::Indeterminate { .. })
    }
}

impl Canonical for TailField {
    fn to_value(&self) -> Value {
        match self {
            Self::Estimated {
                risk_preference,
                var95,
                cvar95,
                breach_prob,
                bounds,
                estimator,
            } => variant(
                "Estimated",
                obj([
                    ("bounds", bounds.to_value()),
                    ("breach_prob", breach_prob.to_value()),
                    ("cvar95", cvar95.to_value()),
                    ("estimator", estimator.to_value()),
                    ("risk_preference", risk_preference.to_value()),
                    ("var95", var95.to_value()),
                ]),
            ),
            Self::Indeterminate {
                risk_preference,
                path,
            } => variant(
                "Indeterminate",
                obj([
                    ("path", path.to_value()),
                    ("risk_preference", risk_preference.to_value()),
                ]),
            ),
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonicalError> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid TailField"))?;
        let p = &fields[0].1;
        match fields[0].0.as_str() {
            "Estimated" => {
                require_fields(
                    p,
                    &[
                        "bounds",
                        "breach_prob",
                        "cvar95",
                        "estimator",
                        "risk_preference",
                        "var95",
                    ],
                )?;
                Ok(Self::Estimated {
                    risk_preference: RiskPreference::from_value(
                        p.get("risk_preference").expect("checked"),
                    )?,
                    var95: Box::new(ClaimRef::from_value(p.get("var95").expect("checked"))?),
                    cvar95: Box::new(ClaimRef::from_value(p.get("cvar95").expect("checked"))?),
                    breach_prob: Box::new(ClaimRef::from_value(
                        p.get("breach_prob").expect("checked"),
                    )?),
                    bounds: Box::new(ClaimRef::from_value(p.get("bounds").expect("checked"))?),
                    estimator: EstimatorId::from_value(p.get("estimator").expect("checked"))?,
                })
            }
            "Indeterminate" => {
                require_fields(p, &["path", "risk_preference"])?;
                Ok(Self::Indeterminate {
                    risk_preference: RiskPreference::from_value(
                        p.get("risk_preference").expect("checked"),
                    )?,
                    path: EstimatorPath::from_value(p.get("path").expect("checked"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown TailField variant")),
        }
    }
}

/// Complete §26.8 `DecisionCard` (`FMT-DECCARD-1`).
/// Carries ZERO authority-bearing fields (`INV-DEC-4`).
#[derive(Clone, Debug, PartialEq)]
pub struct DecisionCard {
    pub id: CardId,
    pub track: Track,
    pub question: String,
    pub owner: RoleId,
    pub as_known_at: ForestTime,
    pub tier: CardTier,
    pub parents: Vec<Digest32>,
    pub alternatives: Vec<Alternative>,
    pub headline: Headline,
    pub gross_opportunity: Vec<(AltId, ClaimRef)>,
    pub value_bridges: Vec<(AltId, ValueBridge)>,
    pub implementation_cost: Vec<(AltId, Money)>,
    pub condition_matrix: Vec<(WorldConditionId, AltId, ClaimRef)>,
    pub dominance_flags: Vec<(AltId, DominanceFlag)>,
    pub capital_shadow_price: Option<ClaimRef>,
    pub regret: RegretTable,
    pub flips: Vec<Flip>,
    pub voi: Vec<VoiEstimate>,
    pub next_experiment: NextExperiment,
    pub risk_preference: RiskPreference,
    pub tail: TailField,
    pub evidence_class: EvidenceClass,
    pub uu: Vec<UuTermRef>,
    pub monitors: Vec<MonitorRef>,
    pub kill_gates: Vec<GateRef>,
    pub forecasts: Vec<ForecastRef>,
    pub blocking_obligations: Vec<(AltId, ObligationRef)>,
    pub required_release_path: Vec<(AltId, ReleasePath)>,
    pub one_screen_summary: String,
    pub colour: Color,
    pub signoffs: Vec<Signoff>,
    pub refusals: Vec<RefusalRef>,
    pub digest: Digest32,
}

/// Construction guard context checked when building a `DecisionCard`.
#[derive(Clone, Debug, Default)]
pub struct CardBuildGuard {
    /// Set of parent digests that are currently valid (not superseded). If `Some`, any
    /// parent digest missing from this set refuses `192`/`.ref192` (`ParentDigestSuperseded`).
    pub active_parents: Option<BTreeSet<Digest32>>,
    /// Frozen slate digest committed before evidence; if `Some` and mismatched with the
    /// card's alternatives slate digest, refuses `194`/`.ref194`.
    pub frozen_slate_digest: Option<Digest32>,
    /// Explicit reason when no `BuyEvidence` alternative can arrive in time (`INV-DEC-2`).
    pub no_evidence_in_time_reason: Option<String>,
    /// Whether the cited `QuoteBookId` holds an admitted `GATE-WOOD-05` record (`INV-DEC-6`).
    pub gate_wood_05_admitted: bool,
    /// Whether this card is mandate-eligible (`193`/`.ref193` if `tail` is `Indeterminate`).
    pub mandate_eligible: bool,
    /// Latest availability timestamp of any input evidence (`108` if `> as_known_at`, never `196`).
    pub latest_input_available_at: Option<ForestTime>,
    /// Optional whatif confirmation denial flag (`B3D-WP-07a-49`): attaches `615` RefusalRef
    /// and caps `evidence_class` at discovery (`ModelledUncalibrated`).
    pub whatif_confirmation_requested: bool,
    /// Input evidence classes met together for whatif discovery cap.
    pub whatif_input_evidence: Vec<EvidenceClass>,
}

/// Compute the deterministic frozen-slate digest over sorted alternative IDs & kinds.
pub fn compute_slate_digest(alternatives: &[Alternative]) -> Digest32 {
    let mut rows: Vec<(&str, Value)> = alternatives
        .iter()
        .map(|a| (a.id.as_str(), a.to_value()))
        .collect();
    rows.sort_by_key(|a| a.0);
    let arr: Vec<Value> = rows.into_iter().map(|(_, v)| v).collect();
    let bytes = canonical::encode(&Value::Array(arr)).expect("slate P-8 encode");
    Digest32::derive(FORMAT_DECCARD_SLATE_V1, &bytes)
}

fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Build the §26.4 `<= 4,096`-byte one-screen summary placing blockers and required release
/// paths first; overflow returns blocker/release counts plus an authorized detail reference.
pub fn render_one_screen_summary(
    card_id: &CardId,
    blockers: &[(AltId, ObligationRef)],
    release_paths: &[(AltId, ReleasePath)],
    narrative: &str,
    detail_ref: &str,
) -> String {
    let mut prefix = format!(
        "BLOCKERS={} RELEASES={} card={}",
        blockers.len(),
        release_paths.len(),
        card_id.as_str()
    );
    if !release_paths.is_empty() {
        prefix.push_str(" paths=[");
        for (idx, (alt, path)) in release_paths.iter().enumerate() {
            if idx > 0 {
                prefix.push(',');
            }
            prefix.push_str(alt.as_str());
            prefix.push(':');
            prefix.push_str(path.as_str());
        }
        prefix.push(']');
    }
    let full = if narrative.is_empty() {
        prefix
    } else {
        format!("{prefix} | {narrative}")
    };
    if full.len() <= MAX_ONE_SCREEN_SUMMARY_BYTES {
        return full;
    }
    let footer = format!(
        " ... [OVERFLOW blockers={} releases={} detail={detail_ref}]",
        blockers.len(),
        release_paths.len()
    );
    let budget = MAX_ONE_SCREEN_SUMMARY_BYTES.saturating_sub(footer.len());
    let mut clipped = truncate_utf8(&full, budget).to_owned();
    clipped.push_str(&footer);
    if clipped.len() > MAX_ONE_SCREEN_SUMMARY_BYTES {
        clipped = truncate_utf8(&clipped, MAX_ONE_SCREEN_SUMMARY_BYTES).to_owned();
    }
    clipped
}

/// Draft used to validate and build a sealed `DecisionCard` with required charter fields.
#[derive(Clone, Debug)]
pub struct DecisionCardDraft {
    pub id: CardId,
    pub track: Track,
    pub question: String,
    pub owner: RoleId,
    pub as_known_at: ForestTime,
    pub tier: CardTier,
    pub parents: Vec<Digest32>,
    pub alternatives: Vec<Alternative>,
    pub headline: Headline,
    pub gross_opportunity: Vec<(AltId, ClaimRef)>,
    pub value_bridges: Vec<(AltId, ValueBridge)>,
    pub implementation_cost: Vec<(AltId, Money)>,
    pub condition_matrix: Vec<(WorldConditionId, AltId, ClaimRef)>,
    pub dominance_flags: Vec<(AltId, DominanceFlag)>,
    pub capital_shadow_price: Option<ClaimRef>,
    pub regret: RegretTable,
    pub flips: Vec<Flip>,
    pub voi: Vec<VoiEstimate>,
    /// Required charter field: `None` fails construction (`218`).
    pub next_experiment: Option<NextExperiment>,
    pub risk_preference: RiskPreference,
    pub tail: TailField,
    /// Required charter field: `None` fails construction (`218`).
    pub evidence_class: Option<EvidenceClass>,
    pub uu: Vec<UuTermRef>,
    pub monitors: Vec<MonitorRef>,
    pub kill_gates: Vec<GateRef>,
    pub forecasts: Vec<ForecastRef>,
    pub blocking_obligations: Vec<(AltId, ObligationRef)>,
    pub required_release_path: Vec<(AltId, ReleasePath)>,
    pub one_screen_summary: String,
    pub colour: Color,
    pub signoffs: Vec<Signoff>,
    pub refusals: Vec<RefusalRef>,
}

/// Dedicated refusal digest tag for `FFOREST-REF-615` (`ClaimExceedsLane`) on whatif cards.
pub fn whatif_refusal_615_ref() -> RefusalRef {
    RefusalRef(Digest32::derive("FFOREST-REF-615", b"ClaimExceedsLane:whatif"))
}

impl DecisionCard {
    /// Validate all §26.4/§26.8 invariants, compute canonical self-digest (`FMT-DECCARD-1`),
    /// and construct an immutable `DecisionCard`.
    pub fn build(draft: DecisionCardDraft, guard: &CardBuildGuard) -> Result<Self, Refusal> {
        let mut evidence_class = draft.evidence_class.ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.missing_evidence_class").expect("REF_218")
        })?;
        let next_experiment = draft.next_experiment.ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.missing_next_experiment").expect("REF_218")
        })?;

        // 1. Retrospective lookahead check: 196 is retired -> always emit P2 108!
        if let Some(avail) = guard.latest_input_available_at
            && avail > draft.as_known_at
        {
            return Err(
                Refusal::at(refusal::REF_108, "value.cards.availability_lookahead")
                    .expect("REF_108"),
            );
        }

        // 2. Acyclic parent supersession guard (INV-DEC-1, 192/6).
        if let Some(ref active) = guard.active_parents {
            for p in &draft.parents {
                if !active.contains(p) {
                    return Err(refuse_semantic(
                        192,
                        refusal::REF_214,
                        "value.cards.parent_superseded",
                    ));
                }
            }
        }

        // 3. Quote-tier QuoteBook admission guard (INV-DEC-6, 162/3).
        if let CardTier::QuoteHorizon {
            pricing: PricingMode::QuoteBook(_),
            ..
        } = &draft.tier
            && !guard.gate_wood_05_admitted
        {
            return Err(refuse_semantic(
                162,
                refusal::REF_210,
                "value.cards.quote_book_unadmitted",
            ));
        }

        // 4. Required alternatives guard (INV-DEC-2, 195/3).
        let has_do_nothing = draft
            .alternatives
            .iter()
            .any(|a| matches!(a.kind, AltKind::DoNothing));
        let has_buy_evidence = draft
            .alternatives
            .iter()
            .any(|a| matches!(a.kind, AltKind::BuyEvidence(_)));
        let no_ev_explained = guard
            .no_evidence_in_time_reason
            .as_deref()
            .is_some_and(|s| !s.is_empty());
        if !has_do_nothing || (!has_buy_evidence && !no_ev_explained) {
            return Err(refuse_semantic(
                195,
                refusal::REF_210,
                "value.cards.required_alternative_missing",
            ));
        }

        // 5. Frozen slate check (G-DEC-SLATE, 194/6).
        let computed_slate = compute_slate_digest(&draft.alternatives);
        if let Some(frozen) = guard.frozen_slate_digest
            && frozen != computed_slate
        {
            return Err(refuse_semantic(
                194,
                refusal::REF_214,
                "value.cards.slate_changed_unfrozen",
            ));
        }
        if draft.headline.slate != computed_slate {
            return Err(refuse_semantic(
                194,
                refusal::REF_214,
                "value.cards.headline_slate_mismatch",
            ));
        }

        // 6. Mandate-eligible card without tail estimator refuses 193/3.
        if guard.mandate_eligible && draft.tail.is_indeterminate() {
            return Err(refuse_semantic(
                193,
                refusal::REF_210,
                "value.cards.mandate_no_tail_estimator",
            ));
        }

        // 7. TailField risk preference must agree with card risk_preference.
        if draft.tail.risk_preference() != draft.risk_preference {
            return Err(
                Refusal::at(refusal::REF_218, "value.cards.risk_preference_mismatch")
                    .expect("REF_218"),
            );
        }

        // 8. Reconcile implementation_cost with ValueBridge.costs_and_risk.implementation.
        let bridge_map: BTreeMap<&str, &ValueBridge> = draft
            .value_bridges
            .iter()
            .map(|(a, b)| (a.as_str(), b))
            .collect();
        for (alt, cost) in &draft.implementation_cost {
            if let Some(vb) = bridge_map.get(alt.as_str())
                && &vb.costs_and_risk().implementation != cost
            {
                return Err(
                    Refusal::at(refusal::REF_218, "value.cards.impl_cost_bridge_mismatch")
                        .expect("REF_218"),
                );
            }
        }

        // 9. Summary cap <= 4,096 UTF-8 bytes.
        if draft.one_screen_summary.len() > MAX_ONE_SCREEN_SUMMARY_BYTES {
            return Err(
                Refusal::at(refusal::REF_218, "value.cards.summary_exceeds_4096")
                    .expect("REF_218"),
            );
        }

        // 10. Whatif confirmation denial (B3D-WP-07a-49).
        let mut refusals = draft.refusals;
        if guard.whatif_confirmation_requested {
            let r615 = whatif_refusal_615_ref();
            if !refusals.contains(&r615) {
                refusals.push(r615);
            }
            for ev in &guard.whatif_input_evidence {
                evidence_class = evidence::meet(&evidence_class, ev);
            }
            evidence_class = evidence::meet(&evidence_class, &EvidenceClass::ModelledUncalibrated);
        }

        let mut card = Self {
            id: draft.id,
            track: draft.track,
            question: draft.question,
            owner: draft.owner,
            as_known_at: draft.as_known_at,
            tier: draft.tier,
            parents: draft.parents,
            alternatives: draft.alternatives,
            headline: draft.headline,
            gross_opportunity: draft.gross_opportunity,
            value_bridges: draft.value_bridges,
            implementation_cost: draft.implementation_cost,
            condition_matrix: draft.condition_matrix,
            dominance_flags: draft.dominance_flags,
            capital_shadow_price: draft.capital_shadow_price,
            regret: draft.regret,
            flips: draft.flips,
            voi: draft.voi,
            next_experiment,
            risk_preference: draft.risk_preference,
            tail: draft.tail,
            evidence_class,
            uu: draft.uu,
            monitors: draft.monitors,
            kill_gates: draft.kill_gates,
            forecasts: draft.forecasts,
            blocking_obligations: draft.blocking_obligations,
            required_release_path: draft.required_release_path,
            one_screen_summary: draft.one_screen_summary,
            colour: draft.colour,
            signoffs: draft.signoffs,
            refusals,
            digest: Digest32([0u8; 32]),
        };
        card.digest = card.compute_self_digest();
        Ok(card)
    }

    /// Canonical P-8 JSON object without `digest` (for self-digest hashing).
    fn body_value_without_digest(&self) -> Value {
        let gross: Vec<Value> = self
            .gross_opportunity
            .iter()
            .map(|(a, c)| obj([("alt", a.to_value()), ("claim", c.to_value())]))
            .collect();
        let bridges: Vec<Value> = self
            .value_bridges
            .iter()
            .map(|(a, b)| obj([("alt", a.to_value()), ("bridge", b.to_value())]))
            .collect();
        let impl_costs: Vec<Value> = self
            .implementation_cost
            .iter()
            .map(|(a, m)| obj([("alt", a.to_value()), ("cost", m.to_value())]))
            .collect();
        let conds: Vec<Value> = self
            .condition_matrix
            .iter()
            .map(|(w, a, c)| {
                obj([
                    ("alt", a.to_value()),
                    ("claim", c.to_value()),
                    ("condition", w.0.to_value()),
                ])
            })
            .collect();
        let doms: Vec<Value> = self
            .dominance_flags
            .iter()
            .map(|(a, f)| obj([("alt", a.to_value()), ("flag", f.to_value())]))
            .collect();
        let blocks: Vec<Value> = self
            .blocking_obligations
            .iter()
            .map(|(a, o)| obj([("alt", a.to_value()), ("obligation", o.to_value())]))
            .collect();
        let rels: Vec<Value> = self
            .required_release_path
            .iter()
            .map(|(a, r)| obj([("alt", a.to_value()), ("path", r.to_value())]))
            .collect();

        obj([
            ("alternatives", self.alternatives.to_value()),
            ("as_known_at", self.as_known_at.to_value()),
            ("blocking_obligations", Value::Array(blocks)),
            ("capital_shadow_price", self.capital_shadow_price.to_value()),
            ("colour", self.colour.to_value()),
            ("condition_matrix", Value::Array(conds)),
            ("dominance_flags", Value::Array(doms)),
            ("evidence_class", self.evidence_class.to_value()),
            ("flips", self.flips.to_value()),
            ("forecasts", self.forecasts.to_value()),
            ("gross_opportunity", Value::Array(gross)),
            ("headline", self.headline.to_value()),
            ("id", self.id.to_value()),
            ("implementation_cost", Value::Array(impl_costs)),
            ("kill_gates", self.kill_gates.to_value()),
            ("monitors", self.monitors.to_value()),
            ("next_experiment", self.next_experiment.to_value()),
            ("one_screen_summary", Value::str(&self.one_screen_summary)),
            ("owner", self.owner.to_value()),
            ("parents", self.parents.to_value()),
            ("question", Value::str(&self.question)),
            ("refusals", self.refusals.to_value()),
            ("regret", self.regret.to_value()),
            ("required_release_path", Value::Array(rels)),
            ("risk_preference", self.risk_preference.to_value()),
            ("signoffs", self.signoffs.to_value()),
            ("tail", self.tail.to_value()),
            ("tier", self.tier.to_value()),
            ("track", self.track.to_value()),
            ("uu", self.uu.to_value()),
            ("value_bridges", Value::Array(bridges)),
            ("voi", self.voi.to_value()),
        ])
    }

    pub fn compute_self_digest(&self) -> Digest32 {
        let body = canonical::encode(&self.body_value_without_digest()).expect("card body encode");
        Digest32::derive(FORMAT_DECCARD_V1, &body)
    }

    /// Encode full `FMT-DECCARD-1` canonical P-8 JSON bytes (including `digest`).
    pub fn to_p8_bytes(&self) -> Vec<u8> {
        let Value::Object(mut entries) = self.body_value_without_digest() else {
            unreachable!("body is object");
        };
        entries.push(("digest".to_owned(), self.digest.to_value()));
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        canonical::encode(&Value::Object(entries)).expect("DecisionCard P-8 encode")
    }

    /// Strict `FMT-DECCARD-1` decoder: verifies all required charter fields (`evidence_class`,
    /// `next_experiment`, `track`), canonical byte representation, and self-digest (`218`).
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let v = canonical::decode(bytes)
            .map_err(|_| Refusal::at(refusal::REF_218, "value.cards.decode.p8").expect("REF_218"))?;
        let required = [
            "alternatives",
            "as_known_at",
            "blocking_obligations",
            "capital_shadow_price",
            "colour",
            "condition_matrix",
            "digest",
            "dominance_flags",
            "evidence_class",
            "flips",
            "forecasts",
            "gross_opportunity",
            "headline",
            "id",
            "implementation_cost",
            "kill_gates",
            "monitors",
            "next_experiment",
            "one_screen_summary",
            "owner",
            "parents",
            "question",
            "refusals",
            "regret",
            "required_release_path",
            "risk_preference",
            "signoffs",
            "tail",
            "tier",
            "track",
            "uu",
            "value_bridges",
            "voi",
        ];
        require_fields(&v, &required)
            .map_err(|_| Refusal::at(refusal::REF_218, "value.cards.decode.fields").expect("REF_218"))?;

        let parse_err = |_| Refusal::at(refusal::REF_218, "value.cards.decode.field").expect("REF_218");

        let gross_arr = v.get("gross_opportunity").and_then(Value::as_array).ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.decode.gross").expect("REF_218")
        })?;
        let mut gross_opportunity = Vec::with_capacity(gross_arr.len());
        for item in gross_arr {
            require_fields(item, &["alt", "claim"]).map_err(parse_err)?;
            gross_opportunity.push((
                AltId::from_value(item.get("alt").expect("checked")).map_err(parse_err)?,
                ClaimRef::from_value(item.get("claim").expect("checked")).map_err(parse_err)?,
            ));
        }

        let vb_arr = v.get("value_bridges").and_then(Value::as_array).ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.decode.bridges").expect("REF_218")
        })?;
        let mut value_bridges = Vec::with_capacity(vb_arr.len());
        for item in vb_arr {
            require_fields(item, &["alt", "bridge"]).map_err(parse_err)?;
            let vb_bytes = canonical::encode(item.get("bridge").expect("checked")).map_err(parse_err)?;
            value_bridges.push((
                AltId::from_value(item.get("alt").expect("checked")).map_err(parse_err)?,
                ValueBridge::from_p8(&vb_bytes)?,
            ));
        }

        let ic_arr = v.get("implementation_cost").and_then(Value::as_array).ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.decode.impl_cost").expect("REF_218")
        })?;
        let mut implementation_cost = Vec::with_capacity(ic_arr.len());
        for item in ic_arr {
            require_fields(item, &["alt", "cost"]).map_err(parse_err)?;
            implementation_cost.push((
                AltId::from_value(item.get("alt").expect("checked")).map_err(parse_err)?,
                Money::from_value(item.get("cost").expect("checked")).map_err(parse_err)?,
            ));
        }

        let cm_arr = v.get("condition_matrix").and_then(Value::as_array).ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.decode.conds").expect("REF_218")
        })?;
        let mut condition_matrix = Vec::with_capacity(cm_arr.len());
        for item in cm_arr {
            require_fields(item, &["alt", "claim", "condition"]).map_err(parse_err)?;
            condition_matrix.push((
                WorldConditionId(
                    Digest32::from_value(item.get("condition").expect("checked"))
                        .map_err(parse_err)?,
                ),
                AltId::from_value(item.get("alt").expect("checked")).map_err(parse_err)?,
                ClaimRef::from_value(item.get("claim").expect("checked")).map_err(parse_err)?,
            ));
        }

        let df_arr = v.get("dominance_flags").and_then(Value::as_array).ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.decode.doms").expect("REF_218")
        })?;
        let mut dominance_flags = Vec::with_capacity(df_arr.len());
        for item in df_arr {
            require_fields(item, &["alt", "flag"]).map_err(parse_err)?;
            dominance_flags.push((
                AltId::from_value(item.get("alt").expect("checked")).map_err(parse_err)?,
                DominanceFlag::from_value(item.get("flag").expect("checked")).map_err(parse_err)?,
            ));
        }

        let bo_arr = v.get("blocking_obligations").and_then(Value::as_array).ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.decode.blocks").expect("REF_218")
        })?;
        let mut blocking_obligations = Vec::with_capacity(bo_arr.len());
        for item in bo_arr {
            require_fields(item, &["alt", "obligation"]).map_err(parse_err)?;
            blocking_obligations.push((
                AltId::from_value(item.get("alt").expect("checked")).map_err(parse_err)?,
                ObligationRef::from_value(item.get("obligation").expect("checked"))
                    .map_err(parse_err)?,
            ));
        }

        let rp_arr = v.get("required_release_path").and_then(Value::as_array).ok_or_else(|| {
            Refusal::at(refusal::REF_218, "value.cards.decode.rels").expect("REF_218")
        })?;
        let mut required_release_path = Vec::with_capacity(rp_arr.len());
        for item in rp_arr {
            require_fields(item, &["alt", "path"]).map_err(parse_err)?;
            required_release_path.push((
                AltId::from_value(item.get("alt").expect("checked")).map_err(parse_err)?,
                ReleasePath::from_value(item.get("path").expect("checked")).map_err(parse_err)?,
            ));
        }

        let card = Self {
            id: CardId::from_value(v.get("id").expect("checked")).map_err(parse_err)?,
            track: Track::from_value(v.get("track").expect("checked")).map_err(parse_err)?,
            question: String::from_value(v.get("question").expect("checked")).map_err(parse_err)?,
            owner: RoleId::from_value(v.get("owner").expect("checked")).map_err(parse_err)?,
            as_known_at: ForestTime::from_value(v.get("as_known_at").expect("checked"))
                .map_err(parse_err)?,
            tier: CardTier::from_value(v.get("tier").expect("checked")).map_err(parse_err)?,
            parents: Vec::<Digest32>::from_value(v.get("parents").expect("checked"))
                .map_err(parse_err)?,
            alternatives: Vec::<Alternative>::from_value(v.get("alternatives").expect("checked"))
                .map_err(parse_err)?,
            headline: Headline::from_value(v.get("headline").expect("checked")).map_err(parse_err)?,
            gross_opportunity,
            value_bridges,
            implementation_cost,
            condition_matrix,
            dominance_flags,
            capital_shadow_price: Option::<ClaimRef>::from_value(
                v.get("capital_shadow_price").expect("checked"),
            )
            .map_err(parse_err)?,
            regret: RegretTable::from_value(v.get("regret").expect("checked")).map_err(parse_err)?,
            flips: Vec::<Flip>::from_value(v.get("flips").expect("checked")).map_err(parse_err)?,
            voi: Vec::<VoiEstimate>::from_value(v.get("voi").expect("checked")).map_err(parse_err)?,
            next_experiment: NextExperiment::from_value(v.get("next_experiment").expect("checked"))
                .map_err(parse_err)?,
            risk_preference: RiskPreference::from_value(v.get("risk_preference").expect("checked"))
                .map_err(parse_err)?,
            tail: TailField::from_value(v.get("tail").expect("checked")).map_err(parse_err)?,
            evidence_class: EvidenceClass::from_value(v.get("evidence_class").expect("checked"))
                .map_err(parse_err)?,
            uu: Vec::<UuTermRef>::from_value(v.get("uu").expect("checked")).map_err(parse_err)?,
            monitors: Vec::<MonitorRef>::from_value(v.get("monitors").expect("checked"))
                .map_err(parse_err)?,
            kill_gates: Vec::<GateRef>::from_value(v.get("kill_gates").expect("checked"))
                .map_err(parse_err)?,
            forecasts: Vec::<ForecastRef>::from_value(v.get("forecasts").expect("checked"))
                .map_err(parse_err)?,
            blocking_obligations,
            required_release_path,
            one_screen_summary: String::from_value(v.get("one_screen_summary").expect("checked"))
                .map_err(parse_err)?,
            colour: Color::from_value(v.get("colour").expect("checked")).map_err(parse_err)?,
            signoffs: Vec::<Signoff>::from_value(v.get("signoffs").expect("checked"))
                .map_err(parse_err)?,
            refusals: Vec::<RefusalRef>::from_value(v.get("refusals").expect("checked"))
                .map_err(parse_err)?,
            digest: Digest32::from_value(v.get("digest").expect("checked")).map_err(parse_err)?,
        };

        if card.one_screen_summary.len() > MAX_ONE_SCREEN_SUMMARY_BYTES {
            return Err(
                Refusal::at(refusal::REF_218, "value.cards.decode.summary_too_long")
                    .expect("REF_218"),
            );
        }
        if card.digest != card.compute_self_digest() || card.to_p8_bytes() != bytes {
            return Err(
                Refusal::at(refusal::REF_218, "value.cards.decode.digest_or_canonical")
                    .expect("REF_218"),
            );
        }
        Ok(card)
    }
}

// ================================================================================================
// §26.4 Exact Headline, Dominance, Tail, and ObjectiveUnit Math
// ================================================================================================

/// Evaluated payoffs for one alternative across joint scenario draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlternativeDraws {
    pub id: AltId,
    pub payoffs: Vec<Ratio>,
    /// `true` when this alternative's tail is `Indeterminate` (ranks above every ceiling, INV-DEC-3).
    pub tail_indeterminate: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatedHeadline {
    pub choice: HeadlineChoice,
    pub ev_by_alt: BTreeMap<AltId, Ratio>,
    pub cvar_by_alt: BTreeMap<AltId, Ratio>,
    pub dominance_flags: Vec<(AltId, DominanceFlag)>,
    pub loo_stable: Vec<(AltId, bool)>,
}

/// Exact weighted quantile `Q_x(p)` for sorted discrete distribution `(val, weight)` at `p in (0, 1]`.
pub fn weighted_quantile(vals: &[Ratio], weights: &[Ratio], p: Ratio) -> Result<Ratio, Refusal> {
    if vals.is_empty() || vals.len() != weights.len() || p <= Ratio::ZERO || p > Ratio::ONE {
        return Err(
            Refusal::at(refusal::REF_210, "value.cards.quantile.domain").expect("REF_210"),
        );
    }
    let mut pairs: Vec<(Ratio, Ratio)> = vals.iter().copied().zip(weights.iter().copied()).collect();
    pairs.sort_by_key(|a| a.0);
    let mut cum = Ratio::ZERO;
    for (val, w) in &pairs {
        cum = cum
            .checked_add(*w)
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.quantile.add").expect("REF_210"))?;
        if cum >= p {
            return Ok(*val);
        }
    }
    Ok(pairs.last().expect("non-empty").0)
}

/// Evaluate exact lower-quantile integral `∫_0^p Q(u) du` at arbitrary `p in [0, 1]`,
/// linear between cumulative weight breaks.
fn eval_lqi_at(breaks: &[(Ratio, Ratio)], sorted_vals: &[(Ratio, Ratio)], p: Ratio) -> Result<Ratio, Refusal> {
    if p <= Ratio::ZERO {
        return Ok(Ratio::ZERO);
    }
    let mut prev_p = Ratio::ZERO;
    let mut prev_int = Ratio::ZERO;
    for (idx, &(bp, bint)) in breaks.iter().enumerate() {
        if p <= bp {
            let dp = p
                .checked_sub(prev_p)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.lqi.sub").expect("REF_210"))?;
            let slope = sorted_vals[idx].0;
            let inc = slope
                .checked_mul(dp)
                .and_then(|x| prev_int.checked_add(x))
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.lqi.interp").expect("REF_210"))?;
            return Ok(inc);
        }
        prev_p = bp;
        prev_int = bint;
    }
    Ok(prev_int)
}

/// True iff `b` pathwise-dominates `a` on joint draws (`b >= a` everywhere, strict somewhere).
pub fn pathwise_dominates(b: &[Ratio], a: &[Ratio]) -> bool {
    if b.len() != a.len() || b.is_empty() {
        return false;
    }
    let mut strict = false;
    for (&bv, &av) in b.iter().zip(a.iter()) {
        if bv < av {
            return false;
        }
        if bv > av {
            strict = true;
        }
    }
    strict
}

/// True iff `b` FSD-dominates `a` on weighted draws (`Q_b(p) >= Q_a(p)` at all break points,
/// strict at least once).
pub fn fsd_dominates(b: &[Ratio], a: &[Ratio], weights: &[Ratio]) -> Result<bool, Refusal> {
    if b.len() != a.len() || b.len() != weights.len() || b.is_empty() {
        return Err(Refusal::at(refusal::REF_210, "value.cards.fsd.len").expect("REF_210"));
    }
    let mut bps: BTreeSet<Ratio> = BTreeSet::new();
    for arr in [b, a] {
        let mut pairs: Vec<(Ratio, Ratio)> =
            arr.iter().copied().zip(weights.iter().copied()).collect();
        pairs.sort_by_key(|x| x.0);
        let mut cum = Ratio::ZERO;
        for (_, w) in pairs {
            cum = cum
                .checked_add(w)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.fsd.cum").expect("REF_210"))?;
            bps.insert(cum);
        }
    }
    let mut strict = false;
    for p in bps {
        let qb = weighted_quantile(b, weights, p)?;
        let qa = weighted_quantile(a, weights, p)?;
        if qb < qa {
            return Ok(false);
        }
        if qb > qa {
            strict = true;
        }
    }
    Ok(strict)
}

/// True iff `b` SSD-dominates `a` on weighted draws (`∫_0^p Q_b(u)du >= ∫_0^p Q_a(u)du` at the
/// union of cumulative weight breaks, strict at least once; linear between breaks).
pub fn ssd_dominates(b: &[Ratio], a: &[Ratio], weights: &[Ratio]) -> Result<bool, Refusal> {
    if b.len() != a.len() || b.len() != weights.len() || b.is_empty() {
        return Err(Refusal::at(refusal::REF_210, "value.cards.ssd.len").expect("REF_210"));
    }
    let mut b_sorted: Vec<(Ratio, Ratio)> = b.iter().copied().zip(weights.iter().copied()).collect();
    b_sorted.sort_by_key(|x| x.0);
    let mut a_sorted: Vec<(Ratio, Ratio)> = a.iter().copied().zip(weights.iter().copied()).collect();
    a_sorted.sort_by_key(|x| x.0);

    let b_lqi = lower_quantile_integrals(b, weights)?;
    let a_lqi = lower_quantile_integrals(a, weights)?;

    let mut union_breaks: BTreeSet<Ratio> = BTreeSet::new();
    for &(p, _) in &b_lqi {
        union_breaks.insert(p);
    }
    for &(p, _) in &a_lqi {
        union_breaks.insert(p);
    }

    let mut strict = false;
    for p in union_breaks {
        let ib = eval_lqi_at(&b_lqi, &b_sorted, p)?;
        let ia = eval_lqi_at(&a_lqi, &a_sorted, p)?;
        if ib < ia {
            return Ok(false);
        }
        if ib > ia {
            strict = true;
        }
    }
    Ok(strict)
}

/// Compute exact tail metrics (`VaR_alpha` and `CVaR_alpha`) over discrete weighted losses
/// (`4% × $1m loss` at `α = 95/100` gives `VaR95 = 0` and `CVaR95 = 800,000`).
pub fn exact_var_and_cvar(
    losses: &[Ratio],
    weights: &[Ratio],
    alpha: Ratio,
) -> Result<(Ratio, Ratio), Refusal> {
    let var = weighted_quantile(losses, weights, alpha)?;
    let cvar = exact_static_cvar(losses, weights, alpha)?;
    Ok((var, cvar))
}

/// Check two `ObjectiveValue`s for `ObjectiveUnit` compatibility (reusing S0 `105`/`117`).
pub fn check_objective_unit_compatible(
    lhs: &ObjectiveValue,
    rhs: &ObjectiveValue,
) -> Result<(), Refusal> {
    lhs.check_compatible(rhs)
}

fn pick_headline_choice(
    alts: &[AlternativeDraws],
    ev_by_alt: &BTreeMap<AltId, Ratio>,
    cvar_by_alt: &BTreeMap<AltId, Ratio>,
    weights: &[Ratio],
    cvar_limit: Ratio,
) -> Result<HeadlineChoice, Refusal> {
    let mut qualified: Vec<&AlternativeDraws> = alts
        .iter()
        .filter(|a| !a.tail_indeterminate && cvar_by_alt[&a.id] <= cvar_limit)
        .collect();

    if qualified.is_empty() {
        // Blocked names the least-tail alternative (deterministic: known tails rank strictly
        // below Indeterminate tails per INV-DEC-3; tie-break by lower CVaR then canonical AltId).
        let mut ordered: Vec<&AlternativeDraws> = alts.iter().collect();
        ordered.sort_by(|a, b| {
            a.tail_indeterminate
                .cmp(&b.tail_indeterminate)
                .then_with(|| cvar_by_alt[&a.id].cmp(&cvar_by_alt[&b.id]))
                .then_with(|| a.id.cmp(&b.id))
        });
        return Ok(HeadlineChoice::Blocked {
            least_tail: ordered[0].id.clone(),
        });
    }

    // Highest EV; ties broken by dominance (b dominates a -> b wins), then lower CVaR, then AltId.
    qualified.sort_by(|a, b| {
        let ev_ord = ev_by_alt[&b.id].cmp(&ev_by_alt[&a.id]);
        if ev_ord != std::cmp::Ordering::Equal {
            return ev_ord;
        }
        let a_dom_b = pathwise_dominates(&a.payoffs, &b.payoffs)
            || fsd_dominates(&a.payoffs, &b.payoffs, weights).unwrap_or(false)
            || ssd_dominates(&a.payoffs, &b.payoffs, weights).unwrap_or(false);
        let b_dom_a = pathwise_dominates(&b.payoffs, &a.payoffs)
            || fsd_dominates(&b.payoffs, &a.payoffs, weights).unwrap_or(false)
            || ssd_dominates(&b.payoffs, &a.payoffs, weights).unwrap_or(false);
        if a_dom_b && !b_dom_a {
            return std::cmp::Ordering::Less;
        }
        if b_dom_a && !a_dom_b {
            return std::cmp::Ordering::Greater;
        }
        cvar_by_alt[&a.id]
            .cmp(&cvar_by_alt[&b.id])
            .then_with(|| a.id.cmp(&b.id))
    });

    Ok(HeadlineChoice::Chosen(qualified[0].id.clone()))
}

/// Evaluate EV-under-CVaR headline selection, joint-draw dominance flags (Pathwise / FSD / SSD),
/// and leave-one-out stability (`loo_stable`) across a frozen slate (§26.4).
pub fn evaluate_slate_headline(
    do_nothing_payoffs: &[Ratio],
    alts: &[AlternativeDraws],
    weights: &[Ratio],
    alpha: Ratio,
    cvar_limit: Ratio,
) -> Result<EvaluatedHeadline, Refusal> {
    if alts.is_empty() || do_nothing_payoffs.len() != weights.len() {
        return Err(
            Refusal::at(refusal::REF_210, "value.cards.headline.empty_or_len").expect("REF_210"),
        );
    }
    let mut v0_mean = Ratio::ZERO;
    for (&v, &w) in do_nothing_payoffs.iter().zip(weights.iter()) {
        let term = v
            .checked_mul(w)
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.headline.v0").expect("REF_210"))?;
        v0_mean = v0_mean
            .checked_add(term)
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.headline.v0").expect("REF_210"))?;
    }

    let mut ev_by_alt = BTreeMap::new();
    let mut cvar_by_alt = BTreeMap::new();
    for alt in alts {
        if alt.payoffs.len() != weights.len() {
            return Err(
                Refusal::at(refusal::REF_210, "value.cards.headline.alt_len").expect("REF_210"),
            );
        }
        let mut ev = Ratio::ZERO;
        let mut losses = Vec::with_capacity(weights.len());
        for (&p, &w) in alt.payoffs.iter().zip(weights.iter()) {
            let term = p
                .checked_mul(w)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.headline.ev").expect("REF_210"))?;
            ev = ev
                .checked_add(term)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.headline.ev").expect("REF_210"))?;
            let loss = v0_mean
                .checked_sub(p)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.cards.headline.loss").expect("REF_210"))?;
            losses.push(loss);
        }
        let cvar = exact_static_cvar(&losses, weights, alpha)?;
        ev_by_alt.insert(alt.id.clone(), ev);
        cvar_by_alt.insert(alt.id.clone(), cvar);
    }

    let choice = pick_headline_choice(alts, &ev_by_alt, &cvar_by_alt, weights, cvar_limit)?;

    // Dominance flags (strongest relation per dominated alternative).
    let mut dominance_flags = Vec::new();
    for a in alts {
        for b in alts {
            if a.id == b.id {
                continue;
            }
            if pathwise_dominates(&b.payoffs, &a.payoffs) {
                dominance_flags.push((a.id.clone(), DominanceFlag::PathwiseDominated { by: b.id.clone() }));
            } else if fsd_dominates(&b.payoffs, &a.payoffs, weights)? {
                dominance_flags.push((a.id.clone(), DominanceFlag::FsdDominated { by: b.id.clone() }));
            } else if ssd_dominates(&b.payoffs, &a.payoffs, weights)? {
                dominance_flags.push((a.id.clone(), DominanceFlag::SsdDominated { by: b.id.clone() }));
            }
        }
    }

    // Leave-one-out stability: drop each alternative in turn and re-choose.
    let mut loo_stable = Vec::with_capacity(alts.len());
    for dropped in alts {
        let sub: Vec<AlternativeDraws> = alts
            .iter()
            .filter(|a| a.id != dropped.id)
            .cloned()
            .collect();
        let stable = if sub.is_empty() {
            true
        } else {
            let sub_choice = pick_headline_choice(&sub, &ev_by_alt, &cvar_by_alt, weights, cvar_limit)?;
            sub_choice == choice
        };
        loo_stable.push((dropped.id.clone(), stable));
    }

    Ok(EvaluatedHeadline {
        choice,
        ev_by_alt,
        cvar_by_alt,
        dominance_flags,
        loo_stable,
    })
}

/// Evaluate `ConditionFragile` if an alternative loses to do-nothing in at least half of
/// eligible conditions (§26.4).
pub fn condition_fragility(losses_to_do_nothing: u32, eligible_conditions: u32) -> Option<DominanceFlag> {
    if eligible_conditions == 0 || u64::from(losses_to_do_nothing) * 2 < u64::from(eligible_conditions) {
        return None;
    }
    let share = Ratio::new(i64::from(losses_to_do_nothing), i64::from(eligible_conditions)).ok()?;
    Some(DominanceFlag::ConditionFragile { loss_share: share })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::data_contract::{
        CaptureCosts, CaptureMechanism, CaptureParty, MandateKind, ObjectiveAmount,
        ObjectiveDenominator, ObjectiveUnit, ValueBridgeInput,
    };
    use fforest_core::ids::{ClaimId, GateId, PersonId, SourceId};
    use fforest_core::money::{
        FaUnitRef, Financing, MoneyBasis, MoneyBasisId, PriceLevel, TaxBasis,
    };
    use fforest_core::units::{ExactQty, Interval, MeasUnit};
    use fforest_growth::inventory::voi::{VoiVerdict, VoiWhy};

    fn r(n: i64, d: i64) -> Ratio {
        Ratio::new(n, d).expect("valid ratio")
    }

    fn usd(cents: i128) -> Money {
        Money {
            mantissa: cents,
            unit: FaUnitRef {
                code: "USD".to_owned(),
                version: 1,
            },
            basis: MoneyBasisId(Digest32([0x11; 32])),
        }
    }

    fn sample_unit(denom: ObjectiveDenominator, level: PriceLevel) -> ObjectiveUnit {
        ObjectiveUnit {
            mandate: MandateKind::Reit,
            horizon: Interval::new(ForestTime::from_micros(0), ForestTime::from_micros(1_000))
                .expect("valid interval"),
            basis: MoneyBasis {
                level,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            },
            denominator: denom,
        }
    }

    fn sample_cvar_limit() -> CvarLimit {
        CvarLimit {
            alpha: r(1, 2),
            max_loss: ObjectiveValue {
                unit: sample_unit(ObjectiveDenominator::AggregateEquity, PriceLevel::Nominal),
                amount: ObjectiveAmount::Currency(usd(100_000)),
            },
            cohort_ref_shares: None,
        }
    }

    fn sample_claim(seed: u8) -> ClaimRef {
        ClaimRef {
            id: ClaimId(Digest32([seed; 32])),
            assessment: Some(Digest32([seed.wrapping_add(1); 32])),
        }
    }

    fn sample_voi() -> VoiEstimate {
        VoiEstimate {
            measurement: MeasurementId::new("cruise-20plot").expect("meas"),
            problem: Digest32([0x31; 32]),
            set: fforest_core::ids::RealizationSetId(Digest32([0x32; 32])),
            size: 20,
            n: 64,
            looks: 1,
            evsi: usd(45_000),
            delay: usd(2_000),
            cost: usd(15_000),
            net: usd(28_000),
            se: usd(3_000),
            degenerate: 0,
            verdict: VoiVerdict::Buy,
        }
    }

    fn sample_bridge() -> ValueBridge {
        let zero = usd(0);
        ValueBridge::new(ValueBridgeInput {
            baseline: Digest32([0x51; 32]),
            mechanism: CaptureMechanism::DeliveredSale,
            physical: sample_claim(0x52),
            total_surplus: usd(100_000),
            owner_allocation: usd(100_000),
            owner_cash: usd(100_000),
            costs_and_risk: CaptureCosts {
                implementation: usd(10_000),
                transaction: zero.clone(),
                working_capital: zero.clone(),
                financing: zero.clone(),
                inventory_exposure: zero.clone(),
                counterparty_risk: zero,
            },
            net_after_costs_and_risk: usd(90_000),
            party_splits: vec![(CaptureParty::Landowner, usd(100_000))],
            capture_evidence: EvidenceClass::ModelledUncalibrated,
        })
        .expect("valid ValueBridge")
    }

    fn sample_draft(next_exp: NextExperiment, tier: CardTier, tail: TailField) -> DecisionCardDraft {
        let alts = vec![
            Alternative {
                id: AltId("do_nothing".to_owned()),
                kind: AltKind::DoNothing,
                recourse: PolicyRef(Digest32([0x01; 32])),
                obligations: vec![],
                rights_retained: vec![RightsBundleRef(Digest32([0x02; 32]))],
            },
            Alternative {
                id: AltId("buy_cruise".to_owned()),
                kind: AltKind::BuyEvidence(MeasurementId::new("cruise-20plot").expect("meas")),
                recourse: PolicyRef(Digest32([0x03; 32])),
                obligations: vec![],
                rights_retained: vec![RightsBundleRef(Digest32([0x04; 32]))],
            },
            Alternative {
                id: AltId("alt_c".to_owned()),
                kind: AltKind::Plan,
                recourse: PolicyRef(Digest32([0x05; 32])),
                obligations: vec![ObligationRef(Digest32([0x06; 32]))],
                rights_retained: vec![RightsBundleRef(Digest32([0x07; 32]))],
            },
        ];
        let slate = compute_slate_digest(&alts);
        let voi = sample_voi();
        let vb = sample_bridge();
        DecisionCardDraft {
            id: CardId::new("CARD-KA-01").expect("card id"),
            track: Track::Qualified,
            question: "Thin now or hold?".to_owned(),
            owner: RoleId::new("owner").expect("role"),
            as_known_at: ForestTime::from_micros(1_700_000_000_000_000),
            tier,
            parents: vec![Digest32([0x10; 32])],
            alternatives: alts,
            headline: Headline {
                choice: HeadlineChoice::Chosen(AltId("alt_c".to_owned())),
                ev: sample_claim(0x21),
                cvar: sample_claim(0x22),
                limit: sample_cvar_limit(),
                loo_stable: vec![
                    (AltId("do_nothing".to_owned()), true),
                    (AltId("buy_cruise".to_owned()), true),
                    (AltId("alt_c".to_owned()), false),
                ],
                slate,
            },
            gross_opportunity: vec![(AltId("alt_c".to_owned()), sample_claim(0x23))],
            value_bridges: vec![(AltId("alt_c".to_owned()), vb)],
            implementation_cost: vec![(AltId("alt_c".to_owned()), usd(10_000))],
            condition_matrix: vec![(
                WorldConditionId(Digest32([0x40; 32])),
                AltId("alt_c".to_owned()),
                sample_claim(0x41),
            )],
            dominance_flags: vec![(
                AltId("do_nothing".to_owned()),
                DominanceFlag::SsdDominated {
                    by: AltId("alt_c".to_owned()),
                },
            )],
            capital_shadow_price: None,
            regret: RegretTable {
                rows: vec![(AltId("alt_c".to_owned()), sample_claim(0x42))],
            },
            flips: vec![Flip {
                variable: "sawlog_price".to_owned(),
                threshold: sample_claim(0x43),
                from_alt: AltId("do_nothing".to_owned()),
                to_alt: AltId("alt_c".to_owned()),
            }],
            voi: vec![voi],
            next_experiment: Some(next_exp),
            risk_preference: RiskPreference::MinimaxVsStatusQuo,
            tail,
            evidence_class: Some(EvidenceClass::ModelledUncalibrated),
            uu: vec![UuTermRef(Digest32([0x60; 32]))],
            monitors: vec![MonitorRef(Digest32([0x61; 32]))],
            kill_gates: vec![GateRef::new("GATE-VAL-01").expect("gate ref")],
            forecasts: vec![ForecastRef(Digest32([0x62; 32]))],
            blocking_obligations: vec![(
                AltId("alt_c".to_owned()),
                ObligationRef(Digest32([0x06; 32])),
            )],
            required_release_path: vec![(AltId("alt_c".to_owned()), ReleasePath::Mandate)],
            one_screen_summary: "BLOCKERS=1 RELEASES=1 card=CARD-KA-01 paths=[alt_c:Mandate]"
                .to_owned(),
            colour: Color::Estimated {
                estimator: EstimatorId::new("evt-tail-v1").expect("est"),
                dispersion: None,
            },
            signoffs: vec![Signoff {
                role: RoleId::new("owner").expect("role"),
                principal: Principal::Human {
                    person: PersonId::new("alice").expect("person"),
                    role: RoleId::new("owner").expect("role"),
                },
                act: Digest32([0x70; 32]),
                at: ForestTime::from_micros(1_700_000_000_000_000),
            }],
            refusals: vec![],
        }
    }

    fn estimated_tail() -> TailField {
        TailField::Estimated {
            risk_preference: RiskPreference::MinimaxVsStatusQuo,
            var95: Box::new(sample_claim(0x71)),
            cvar95: Box::new(sample_claim(0x72)),
            breach_prob: Box::new(sample_claim(0x73)),
            bounds: Box::new(sample_claim(0x74)),
            estimator: EstimatorId::new("evt-tail-v1").expect("est"),
        }
    }

    fn indeterminate_tail() -> TailField {
        TailField::Indeterminate {
            risk_preference: RiskPreference::MinimaxVsStatusQuo,
            path: EstimatorPath {
                required_gate: GateId::new("GATE-VAL-01").expect("gate"),
                missing_inputs: vec!["joint_tail_draws".to_owned()],
            },
        }
    }

    #[test]
    fn card_requires_charter_fields() {
        let mut d1 = sample_draft(
            NextExperiment::Selected(sample_voi()),
            CardTier::Strategic {
                conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
            },
            estimated_tail(),
        );
        d1.evidence_class = None;
        assert_eq!(
            DecisionCard::build(d1, &CardBuildGuard::default())
                .unwrap_err()
                .code(),
            refusal::REF_218
        );

        let mut d2 = sample_draft(
            NextExperiment::Selected(sample_voi()),
            CardTier::Strategic {
                conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
            },
            estimated_tail(),
        );
        d2.next_experiment = None;
        assert_eq!(
            DecisionCard::build(d2, &CardBuildGuard::default())
                .unwrap_err()
                .code(),
            refusal::REF_218
        );

        // Decode also refuses when either field is stripped from canonical JSON.
        let card = DecisionCard::build(
            sample_draft(
                NextExperiment::Selected(sample_voi()),
                CardTier::Strategic {
                    conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
                },
                estimated_tail(),
            ),
            &CardBuildGuard::default(),
        )
        .unwrap();
        let val = canonical::decode(&card.to_p8_bytes()).unwrap();
        for strip_key in ["evidence_class", "next_experiment"] {
            let Value::Object(mut fields) = val.clone() else {
                unreachable!();
            };
            fields.retain(|(k, _)| k != strip_key);
            let bad = canonical::encode(&Value::Object(fields)).unwrap();
            assert_eq!(
                DecisionCard::from_p8_bytes(&bad).unwrap_err().code(),
                refusal::REF_218
            );
        }
    }

    #[test]
    fn fmt_deccard_card_golden_roundtrip() {
        let cases = [
            (
                CardTier::Strategic {
                    conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
                },
                estimated_tail(),
                true,
            ),
            (
                CardTier::QuoteHorizon {
                    until: ForestTime::from_micros(1_760_000_000_000_000),
                    pricing: PricingMode::FixedPrice {
                        prices: vec![FixedOutletPrice {
                            outlet: OutletRef::new("MILL-A").expect("outlet"),
                            product: "pine_sawlog".to_owned(),
                            price: usd(5_200),
                        }],
                        shocks: vec![MarketEventRef(Digest32([0x80; 32]))],
                    },
                },
                indeterminate_tail(),
                false,
            ),
            (
                CardTier::QuoteHorizon {
                    until: ForestTime::from_micros(1_760_000_000_000_000),
                    pricing: PricingMode::QuoteBook(QuoteBookId(Digest32([0x81; 32]))),
                },
                estimated_tail(),
                true,
            ),
        ];
        for (tier, tail, admitted) in cases {
            let mut draft = sample_draft(NextExperiment::Selected(sample_voi()), tier, tail);
            if !admitted {
                draft.headline.choice = HeadlineChoice::Blocked {
                    least_tail: AltId("do_nothing".to_owned()),
                };
            }
            let guard = CardBuildGuard {
                gate_wood_05_admitted: admitted,
                ..CardBuildGuard::default()
            };
            let card = DecisionCard::build(draft, &guard).unwrap();
            let bytes = card.to_p8_bytes();
            let decoded = DecisionCard::from_p8_bytes(&bytes).unwrap();
            assert_eq!(decoded, card);
            assert_eq!(decoded.to_p8_bytes(), bytes);
        }
    }

    #[test]
    fn fmt_deccard_golden_voi_cases() {
        let selected = DecisionCard::build(
            sample_draft(
                NextExperiment::Selected(sample_voi()),
                CardTier::Strategic {
                    conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
                },
                estimated_tail(),
            ),
            &CardBuildGuard::default(),
        )
        .unwrap();
        assert!(!selected.voi.is_empty());
        assert_eq!(
            DecisionCard::from_p8_bytes(&selected.to_p8_bytes()).unwrap(),
            selected
        );

        let no_pos = DecisionCard::build(
            sample_draft(
                NextExperiment::NoPositiveVoi {
                    reason: "cost_exceeds_evsi".to_owned(),
                    best_checked: Some(VoiEstimate {
                        verdict: VoiVerdict::Indeterminate {
                            lo: usd(-1_000),
                            hi: usd(2_000),
                            why: VoiWhy::SignUnresolved,
                        },
                        ..sample_voi()
                    }),
                },
                CardTier::Strategic {
                    conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
                },
                estimated_tail(),
            ),
            &CardBuildGuard::default(),
        )
        .unwrap();
        assert!(!no_pos.voi.is_empty());
        assert_eq!(
            DecisionCard::from_p8_bytes(&no_pos.to_p8_bytes()).unwrap(),
            no_pos
        );
    }

    #[test]
    fn risk_preference_is_s0() {
        let tf = estimated_tail();
        let rp: fforest_core::data_contract::RiskPreference = tf.risk_preference();
        assert_eq!(rp, RiskPreference::MinimaxVsStatusQuo);
    }

    #[test]
    fn whatif_confirmation_denial_615() {
        let draft = sample_draft(
            NextExperiment::Selected(sample_voi()),
            CardTier::Strategic {
                conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
            },
            estimated_tail(),
        );
        let guard = CardBuildGuard {
            whatif_confirmation_requested: true,
            whatif_input_evidence: vec![EvidenceClass::Measured],
            ..CardBuildGuard::default()
        };
        let card = DecisionCard::build(draft, &guard).unwrap();
        assert!(card.refusals.contains(&whatif_refusal_615_ref()));
        assert_eq!(card.evidence_class, EvidenceClass::ModelledUncalibrated);
    }

    #[test]
    fn headline_rule_ka_and_dominance_ka() {
        // Pinned KA (4 equal draws, α = 0.5):
        // do-nothing [5,5,5,5]; A [2,10,5,6] EV 5.75 CVaR 1.5; B [9,5,6,0] EV 5.0 CVaR 2.5; C [3,6,6,6] EV 5.25 CVaR 0.5
        let w = [r(1, 4), r(1, 4), r(1, 4), r(1, 4)];
        let dn = [r(5, 1), r(5, 1), r(5, 1), r(5, 1)];
        let alts = vec![
            AlternativeDraws {
                id: AltId("A".to_owned()),
                payoffs: vec![r(2, 1), r(10, 1), r(5, 1), r(6, 1)],
                tail_indeterminate: false,
            },
            AlternativeDraws {
                id: AltId("B".to_owned()),
                payoffs: vec![r(9, 1), r(5, 1), r(6, 1), r(0, 1)],
                tail_indeterminate: false,
            },
            AlternativeDraws {
                id: AltId("C".to_owned()),
                payoffs: vec![r(3, 1), r(6, 1), r(6, 1), r(6, 1)],
                tail_indeterminate: false,
            },
        ];

        let lim1 = evaluate_slate_headline(&dn, &alts, &w, r(1, 2), r(1, 1)).unwrap();
        assert_eq!(lim1.ev_by_alt[&AltId("A".to_owned())], r(23, 4));
        assert_eq!(lim1.cvar_by_alt[&AltId("A".to_owned())], r(3, 2));
        assert_eq!(lim1.ev_by_alt[&AltId("B".to_owned())], r(5, 1));
        assert_eq!(lim1.cvar_by_alt[&AltId("B".to_owned())], r(5, 2));
        assert_eq!(lim1.ev_by_alt[&AltId("C".to_owned())], r(21, 4));
        assert_eq!(lim1.cvar_by_alt[&AltId("C".to_owned())], r(1, 2));
        assert_eq!(lim1.choice, HeadlineChoice::Chosen(AltId("C".to_owned())));

        let lim2 = evaluate_slate_headline(&dn, &alts, &w, r(1, 2), r(2, 1)).unwrap();
        assert_eq!(lim2.choice, HeadlineChoice::Chosen(AltId("A".to_owned())));

        // Even at huge limit, A (EV 5.75) beats B (EV 5.0) -> B never wins!
        let lim10 = evaluate_slate_headline(&dn, &alts, &w, r(1, 2), r(10, 1)).unwrap();
        assert_eq!(lim10.choice, HeadlineChoice::Chosen(AltId("A".to_owned())));

        // Dominance KA: A FSD- (not pathwise-) dominates B; C SSD- (not FSD-) dominates B.
        assert!(!pathwise_dominates(&alts[0].payoffs, &alts[1].payoffs));
        assert!(fsd_dominates(&alts[0].payoffs, &alts[1].payoffs, &w).unwrap());
        assert!(!fsd_dominates(&alts[2].payoffs, &alts[1].payoffs, &w).unwrap());
        assert!(ssd_dominates(&alts[2].payoffs, &alts[1].payoffs, &w).unwrap());

        // Blocked names least-tail alternative (C with CVaR 0.5).
        let blocked = evaluate_slate_headline(&dn, &alts, &w, r(1, 2), r(1, 10)).unwrap();
        assert_eq!(
            blocked.choice,
            HeadlineChoice::Blocked {
                least_tail: AltId("C".to_owned())
            }
        );

        // Leave-one-out recorded for all 3 alternatives.
        assert_eq!(lim1.loo_stable.len(), 3);
    }

    #[test]
    fn headline_tie_breaks_and_indeterminate_above_ceiling() {
        let w = [r(1, 3), r(1, 3), r(1, 3)];
        let dn = [r(1, 1), r(1, 1), r(1, 1)];
        // A=(0,1,3) vs B=(0,2,2): identical EV=4/3 & CVaR=1, B SSD-dominates A -> B wins tie!
        let alts = vec![
            AlternativeDraws {
                id: AltId("A".to_owned()),
                payoffs: vec![r(0, 1), r(1, 1), r(3, 1)],
                tail_indeterminate: false,
            },
            AlternativeDraws {
                id: AltId("B".to_owned()),
                payoffs: vec![r(0, 1), r(2, 1), r(2, 1)],
                tail_indeterminate: false,
            },
        ];
        let res = evaluate_slate_headline(&dn, &alts, &w, r(2, 3), r(1, 1)).unwrap();
        assert_eq!(res.choice, HeadlineChoice::Chosen(AltId("B".to_owned())));

        // Indeterminate tail ranks strictly above every ceiling (INV-DEC-3).
        let indet_alts = vec![AlternativeDraws {
            id: AltId("ONLY".to_owned()),
            payoffs: vec![r(100, 1), r(100, 1), r(100, 1)],
            tail_indeterminate: true,
        }];
        let res_ind = evaluate_slate_headline(&dn, &indet_alts, &w, r(2, 3), r(1_000_000, 1)).unwrap();
        assert_eq!(
            res_ind.choice,
            HeadlineChoice::Blocked {
                least_tail: AltId("ONLY".to_owned())
            }
        );
    }

    #[test]
    fn weighted_ssd_3_4_1_4_and_tail_var95_0_cvar95_800k() {
        // Weighted SSD KA: weights (3/4, 1/4), a=(0,8), b=(1,5).
        let w = [r(3, 4), r(1, 4)];
        let a = [r(0, 1), r(8, 1)];
        let b = [r(1, 1), r(5, 1)];
        assert!(ssd_dominates(&b, &a, &w).unwrap());
        assert!(!ssd_dominates(&a, &b, &w).unwrap());

        // Tail KA: 4% × $1m loss -> VaR95 = $0, CVaR95 = $800,000!
        let (var95, cvar95) = exact_var_and_cvar(
            &[r(0, 1), r(1_000_000, 1)],
            &[r(96, 100), r(4, 100)],
            r(95, 100),
        )
        .unwrap();
        assert_eq!(var95, r(0, 1));
        assert_eq!(cvar95, r(800_000, 1));
    }

    #[test]
    fn objective_unit_mix_refuses_105_117_and_card_refusals_162_192_193_194_195_108() {
        let total = ObjectiveValue {
            unit: sample_unit(ObjectiveDenominator::AggregateEquity, PriceLevel::Nominal),
            amount: ObjectiveAmount::Currency(usd(100)),
        };
        let per_acre = ObjectiveValue {
            unit: sample_unit(
                ObjectiveDenominator::PerAcre {
                    acres: ExactQty {
                        mantissa: 100,
                        scale: 0,
                        unit: MeasUnit(21),
                    },
                },
                PriceLevel::Nominal,
            ),
            amount: ObjectiveAmount::Currency(usd(100)),
        };
        let real_basis = ObjectiveValue {
            unit: sample_unit(
                ObjectiveDenominator::AggregateEquity,
                PriceLevel::Real {
                    base: ForestTime::EPOCH,
                    deflator: SourceId("bls.cpi".into()),
                },
            ),
            amount: ObjectiveAmount::Currency(usd(100)),
        };
        assert_eq!(
            check_objective_unit_compatible(&total, &per_acre).unwrap_err().code(),
            refusal::REF_105
        );
        assert_eq!(
            check_objective_unit_compatible(&total, &real_basis).unwrap_err().code(),
            refusal::REF_117
        );

        let strat = CardTier::Strategic {
            conditions: vec![WorldConditionId(Digest32([0x40; 32]))],
        };

        // 192 stale parent
        let err192 = DecisionCard::build(
            sample_draft(NextExperiment::Selected(sample_voi()), strat.clone(), estimated_tail()),
            &CardBuildGuard {
                active_parents: Some(BTreeSet::new()),
                ..CardBuildGuard::default()
            },
        )
        .unwrap_err();
        assert!(card_refusal_matches(&err192, 192));

        // 193 mandate card with Indeterminate tail
        let err193 = DecisionCard::build(
            sample_draft(NextExperiment::Selected(sample_voi()), strat.clone(), indeterminate_tail()),
            &CardBuildGuard {
                mandate_eligible: true,
                ..CardBuildGuard::default()
            },
        )
        .unwrap_err();
        assert!(card_refusal_matches(&err193, 193));

        // 194 slate changed unfrozen
        let err194 = DecisionCard::build(
            sample_draft(NextExperiment::Selected(sample_voi()), strat.clone(), estimated_tail()),
            &CardBuildGuard {
                frozen_slate_digest: Some(Digest32([0xEE; 32])),
                ..CardBuildGuard::default()
            },
        )
        .unwrap_err();
        assert!(card_refusal_matches(&err194, 194));

        // 195 required alternative missing
        let mut d195 = sample_draft(NextExperiment::Selected(sample_voi()), strat.clone(), estimated_tail());
        d195.alternatives.retain(|a| !matches!(a.kind, AltKind::DoNothing));
        d195.headline.slate = compute_slate_digest(&d195.alternatives);
        let err195 = DecisionCard::build(d195, &CardBuildGuard::default()).unwrap_err();
        assert!(card_refusal_matches(&err195, 195));

        // 162 unadmitted QuoteBook
        let q_tier = CardTier::QuoteHorizon {
            until: ForestTime::from_micros(1_760_000_000_000_000),
            pricing: PricingMode::QuoteBook(QuoteBookId(Digest32([0x99; 32]))),
        };
        let err162 = DecisionCard::build(
            sample_draft(NextExperiment::Selected(sample_voi()), q_tier, estimated_tail()),
            &CardBuildGuard {
                gate_wood_05_admitted: false,
                ..CardBuildGuard::default()
            },
        )
        .unwrap_err();
        assert!(card_refusal_matches(&err162, 162));

        // 108 lookahead (never retired 196)
        let err108 = DecisionCard::build(
            sample_draft(NextExperiment::Selected(sample_voi()), strat, estimated_tail()),
            &CardBuildGuard {
                latest_input_available_at: Some(ForestTime::from_micros(1_700_000_000_000_001)),
                ..CardBuildGuard::default()
            },
        )
        .unwrap_err();
        assert_eq!(err108.code(), refusal::REF_108);
        assert_ne!(err108.code().0, 196);
    }

    #[test]
    fn summary_blockers_first_and_4096_cap_and_decoy_and_dominance_properties() {
        let card_id = CardId::new("CARD-4096").expect("id");
        let blocks = vec![(AltId("alt_c".to_owned()), ObligationRef(Digest32([0x06; 32])))];
        let paths = vec![(AltId("alt_c".to_owned()), ReleasePath::Dual)];
        let s = render_one_screen_summary(
            &card_id,
            &blocks,
            &paths,
            &"🌲".repeat(1_200),
            "decision://detail/card-4096",
        );
        assert!(s.len() <= MAX_ONE_SCREEN_SUMMARY_BYTES);
        assert!(s.starts_with("BLOCKERS=1 RELEASES=1"));
        assert!(s.contains("decision://detail/card-4096"));

        // Decoy property (ADR-DEC-03): adding a dominated alternative never changes EV/CVaR headline.
        let w = [r(1, 4), r(1, 4), r(1, 4), r(1, 4)];
        let dn = [r(5, 1), r(5, 1), r(5, 1), r(5, 1)];
        let base_alts = vec![
            AlternativeDraws {
                id: AltId("A".to_owned()),
                payoffs: vec![r(2, 1), r(10, 1), r(5, 1), r(6, 1)],
                tail_indeterminate: false,
            },
            AlternativeDraws {
                id: AltId("C".to_owned()),
                payoffs: vec![r(3, 1), r(6, 1), r(6, 1), r(6, 1)],
                tail_indeterminate: false,
            },
        ];
        let mut with_decoy = base_alts.clone();
        with_decoy.push(AlternativeDraws {
            id: AltId("DECOY".to_owned()),
            payoffs: vec![r(1, 1), r(2, 1), r(2, 1), r(2, 1)],
            tail_indeterminate: false,
        });
        let h1 = evaluate_slate_headline(&dn, &base_alts, &w, r(1, 2), r(1, 1)).unwrap();
        let h2 = evaluate_slate_headline(&dn, &with_decoy, &w, r(1, 2), r(1, 1)).unwrap();
        assert_eq!(h1.choice, h2.choice);

        // Dominance hierarchy: pathwise => FSD => SSD.
        assert!(pathwise_dominates(&base_alts[1].payoffs, &with_decoy[2].payoffs));
        assert!(fsd_dominates(&base_alts[1].payoffs, &with_decoy[2].payoffs, &w).unwrap());
        assert!(ssd_dominates(&base_alts[1].payoffs, &with_decoy[2].payoffs, &w).unwrap());
    }
}
