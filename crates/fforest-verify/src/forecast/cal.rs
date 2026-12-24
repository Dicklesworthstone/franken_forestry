//! §10.9 `GATE-CAL` world families, `FMT-CALPLAN-1` v1 run plans, and `FMT-CALPLAN-1/result`
//! campaign hand-off codecs (`BD-292`, K4 `fforest-verify::forecast::cal`; `B3D-WP-08-01`,
//! `B3D-WP-08-02`, `B3D-WP-08-82`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-10-37`,
//! `B3D-LEAD-22e`, `B3D-FINAL2-09`).
//!
//! Pure K4 kernel: zero I/O, zero `fforest-ledger`, zero clocks, zero WP-07 imports, and no
//! public constructor or setter that can alter `worlds_per_challenge` (`R = 500`) on a v1 plan:
//!
//! ```compile_fail
//! use fforest_core::ids::{Digest32, FamilyDigest, LandbaseId};
//! use fforest_verify::forecast::cal::CalRunPlan;
//! let mut plan = CalRunPlan::design_v1(
//!     LandbaseId(Digest32([1; 32])),
//!     FamilyDigest(Digest32([2; 32])),
//!     Digest32([3; 32]),
//!     [Digest32([4; 32]), Digest32([5; 32]), Digest32([6; 32])],
//! );
//! plan.worlds_per_challenge = 499;
//! ```
//!
//! ```compile_fail
//! use fforest_core::ids::{Digest32, FamilyDigest, LandbaseId};
//! use fforest_verify::forecast::cal::CalRunPlan;
//! let mut plan = CalRunPlan::design_v1(
//!     LandbaseId(Digest32([1; 32])),
//!     FamilyDigest(Digest32([2; 32])),
//!     Digest32([3; 32]),
//!     [Digest32([4; 32]), Digest32([5; 32]), Digest32([6; 32])],
//! );
//! plan.set_worlds_per_challenge(499);
//! ```

use crate::forecast::UpdateDesign;
use crate::monitors::{MonitorKind, NullBasis, NullContract, alarm_levels};
use crate::scores::ScoringRule;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
use fforest_core::ids::{Digest32, FamilyDigest, LandbaseId, Principal, WorldId};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::{CivilDate, ForestTime, GrowthCalendar};
use fforest_core::units::Ratio;

pub use super::cal_eval::{
    Cal01OperatingPoint, Cal01Result, Cal02Result, KillCal1LaneInput, KillCal1LaneOutcome,
    SuiteBlockInput, SuiteReplay, cal01_band, cal01_r_sweep_firsts, cal01_tally, cal01_verdict,
    cal02_rerun_alpha, cal02_rerun_cutoff, cal02_tally, kill_cal1_count, replay_suite_blocks,
};

/// BLAKE3 `derive_key` domain for `FMT-CALPLAN-1` run-plan digests (`B3D-WP-08-82`).
pub const FORMAT_CALPLAN: &str = "FMT-CALPLAN-1";

/// BLAKE3 `derive_key` domain for `FMT-CALPLAN-1/result` campaign hand-off digests (`B3D-WP-08-83`).
pub const FORMAT_CALPLAN_RESULT: &str = "FMT-CALPLAN-1/result";

/// BLAKE3 `derive_key` domain for deterministic suite-scope binding inside `NullContract`.
pub const SUITE_SCOPE_DOMAIN: &str = "FMT-CALPLAN-1/suite-scope";

/// BLAKE3 `derive_key` domain for deterministic suite document stubs inside `NullContract`.
pub const SUITE_DOC_DOMAIN: &str = "FMT-CALPLAN-1/suite-doc";

/// Fixed M1 `GATE-CAL` run scope (`B3D-WP-08-02`).
pub const GATE_CAL_M1_SCOPE: &str = "sim:analog-sabinepine-01";

/// Number of worlds per challenge frozen in v1 (`R = 500`, §10.9).
pub const V1_WORLDS_PER_CHALLENGE: u32 = 500;
/// Number of annual slots per world frozen in v1 (`24`).
pub const V1_SLOTS: u32 = 24;
/// Challenge onset slot (1-based start of period 13).
pub const V1_ONSET: u32 = 13;
/// Hidden uniform scoring slot range `(13, 24)` inclusive.
pub const V1_HIDDEN_RANGE: (u32, u32) = (13, 24);
/// Number of correctly specified null worlds frozen in v1 (`2,000`).
pub const V1_NULL_WORLDS: u32 = 2_000;
/// Number of blocks per null world frozen in v1 (`24`).
pub const V1_NULL_BLOCKS: u32 = 24;

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, CanonicalError> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| CanonicalError::new(0, format!("missing cal field {field}")))?,
    )
}

fn ratio(num: i64, den: i64) -> Ratio {
    Ratio::new(num, den).expect("valid constant Ratio")
}

/// §10.9 calibration challenge; each holds from the start of period 13 through period 24.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CalChallenge {
    /// Adds `ln(hazard)` to the true growth member's cloglog mortality intercept (`2/1` in v1).
    Mortality { hazard: Ratio },
    /// Multiplies every §19.9 `HaulArc.cost` (`5/4` in v1).
    HaulShock { cost: Ratio },
    /// Closes the largest-capacity sawtimber node (ties by raw `MarketNodeId`); never reopens.
    MillClosure,
}

impl Canonical for CalChallenge {
    fn to_value(&self) -> Value {
        match *self {
            Self::Mortality { hazard } => {
                variant("Mortality", obj([("hazard", hazard.to_value())]))
            }
            Self::HaulShock { cost } => variant("HaulShock", obj([("cost", cost.to_value())])),
            Self::MillClosure => Value::str("MillClosure"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if value.as_str() == Some("MillClosure") {
            return Ok(Self::MillClosure);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid CalChallenge"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "Mortality" => {
                require_fields(payload, &["hazard"])?;
                let hazard = Ratio::from_value(payload.get("hazard").expect("checked"))?;
                if hazard <= Ratio::ZERO {
                    return Err(CanonicalError::new(
                        0,
                        "Mortality.hazard must be strictly positive",
                    ));
                }
                Ok(Self::Mortality { hazard })
            }
            "HaulShock" => {
                require_fields(payload, &["cost"])?;
                let cost = Ratio::from_value(payload.get("cost").expect("checked"))?;
                if cost <= Ratio::ZERO {
                    return Err(CanonicalError::new(
                        0,
                        "HaulShock.cost must be strictly positive",
                    ));
                }
                Ok(Self::HaulShock { cost })
            }
            _ => Err(CanonicalError::new(0, "unknown CalChallenge variant")),
        }
    }
}

/// §10.9 scored target (`Mortality` scores `MortalityVolume`; `HaulShock`/`MillClosure` score `Stumpage`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CalTarget {
    MortalityVolume,
    Stumpage,
}

impl Canonical for CalTarget {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::MortalityVolume => "MortalityVolume",
            Self::Stumpage => "Stumpage",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("MortalityVolume") => Ok(Self::MortalityVolume),
            Some("Stumpage") => Ok(Self::Stumpage),
            _ => Err(CanonicalError::new(0, "unknown CalTarget")),
        }
    }
}

/// Forecasting arm specification frozen inside `FMT-CALPLAN-1` (`B3D-WP-08-82`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalArm {
    /// §7.4 layered epistemic stack `L0..=top` (`top = 5` in v1).
    LayeredStack { top: u8 },
    /// Single-global-posterior foil (`eta = 1/1, h0 = 0/1, l3 = false, l5 = false, central = 4/5`).
    SingleGlobalPosterior {
        eta: Ratio,
        h0: Ratio,
        l3: bool,
        l5: bool,
        central: Ratio,
    },
}

impl Canonical for CalArm {
    fn to_value(&self) -> Value {
        match *self {
            Self::LayeredStack { top } => variant("LayeredStack", obj([("top", top.to_value())])),
            Self::SingleGlobalPosterior {
                eta,
                h0,
                l3,
                l5,
                central,
            } => variant(
                "SingleGlobalPosterior",
                obj([
                    ("central", central.to_value()),
                    ("eta", eta.to_value()),
                    ("h0", h0.to_value()),
                    ("l3", l3.to_value()),
                    ("l5", l5.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid CalArm"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "LayeredStack" => {
                require_fields(payload, &["top"])?;
                Ok(Self::LayeredStack {
                    top: read(payload, "top")?,
                })
            }
            "SingleGlobalPosterior" => {
                require_fields(payload, &["central", "eta", "h0", "l3", "l5"])?;
                Ok(Self::SingleGlobalPosterior {
                    eta: read(payload, "eta")?,
                    h0: read(payload, "h0")?,
                    l3: read(payload, "l3")?,
                    l5: read(payload, "l5")?,
                    central: read(payload, "central")?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown CalArm variant")),
        }
    }
}

/// Frozen `GATE-CAL-01` and `GATE-CAL-02` pass thresholds (`B3D-WP-08-82`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalThresholds {
    pub s_lo: u32,
    pub s_hi: u32,
    pub foil_max: u32,
    pub null_alarm_max: u32,
    pub sharpness_max: Ratio,
}

impl Canonical for CalThresholds {
    fn to_value(&self) -> Value {
        obj([
            ("foil_max", self.foil_max.to_value()),
            ("null_alarm_max", self.null_alarm_max.to_value()),
            ("s_hi", self.s_hi.to_value()),
            ("s_lo", self.s_lo.to_value()),
            ("sharpness_max", self.sharpness_max.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["foil_max", "null_alarm_max", "s_hi", "s_lo", "sharpness_max"],
        )?;
        Ok(Self {
            s_lo: read(value, "s_lo")?,
            s_hi: read(value, "s_hi")?,
            foil_max: read(value, "foil_max")?,
            null_alarm_max: read(value, "null_alarm_max")?,
            sharpness_max: read(value, "sharpness_max")?,
        })
    }
}

/// Frozen compute quote for the GATE-CAL campaign (`B3D-WP-08-82`, §10.9, §27.14).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalBudget {
    pub worlds: u32,
    pub arm_equivalents: u32,
    pub core_s_per: Ratio,
    pub quote_core_h: Ratio,
}

impl CalBudget {
    /// Display `quote_core_h` rounded to one decimal place (exact `1505/36 -> "41.8"`).
    pub fn quote_core_h_display(&self) -> String {
        // Exact tenths rounding: round(num * 10 / den) using half-up on non-negative ratios.
        let num = i128::from(self.quote_core_h.num());
        let den = i128::from(self.quote_core_h.den());
        let scaled_num = num * 10;
        let tenths = (scaled_num + den / 2) / den;
        format!("{}.{}", tenths / 10, tenths % 10)
    }

    /// Approximate wall-clock minutes on `cores` cores (`1505/36 * 60 / 36 ~= 70`).
    pub fn approx_minutes_on_cores(&self, cores: u32) -> u32 {
        if cores == 0 {
            return 0;
        }
        let num = i128::from(self.quote_core_h.num()) * 60;
        let den = i128::from(self.quote_core_h.den()) * i128::from(cores);
        ((num + den / 2) / den) as u32
    }
}

impl Canonical for CalBudget {
    fn to_value(&self) -> Value {
        obj([
            ("arm_equivalents", self.arm_equivalents.to_value()),
            ("core_s_per", self.core_s_per.to_value()),
            ("quote_core_h", self.quote_core_h.to_value()),
            ("worlds", self.worlds.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["arm_equivalents", "core_s_per", "quote_core_h", "worlds"],
        )?;
        Ok(Self {
            worlds: read(value, "worlds")?,
            arm_equivalents: read(value, "arm_equivalents")?,
            core_s_per: read(value, "core_s_per")?,
            quote_core_h: read(value, "quote_core_h")?,
        })
    }
}

/// Canonical `FMT-CALPLAN-1` v1 run plan (`B3D-WP-08-82`).
///
/// All fields are private outside this module: callers construct a v1 plan exclusively through
/// [`CalRunPlan::design_v1`] (with fixed `R = 500`, 24 slots, onset 13, hidden `(13, 24)`,
/// three challenges in declaration order, both arms, 2,000 × 24 nulls, frozen thresholds, and
/// exact `1505/36` core-h budget) or verify frozen P-8 bytes via [`CalRunPlan::verify_frozen`].
#[derive(Clone, Debug, PartialEq)]
pub struct CalRunPlan {
    version: u16,
    landbase: LandbaseId,
    family: FamilyDigest,
    members: Digest32,
    worlds_per_challenge: u32,
    slots: u32,
    onset: u32,
    hidden: (u32, u32),
    legs: Vec<(CalChallenge, CalTarget)>,
    stack: CalArm,
    foil: CalArm,
    scoring: ScoringRule,
    update: UpdateDesign,
    null_worlds: u32,
    null_blocks: u32,
    suite: Vec<Digest32>,
    thresholds: CalThresholds,
    budget: CalBudget,
}

impl CalRunPlan {
    /// Construct the sole `FMT-CALPLAN-1` v1 design from §10.9 constants (`B3D-WP-08-82`).
    pub fn design_v1(
        landbase: LandbaseId,
        family: FamilyDigest,
        members: Digest32,
        suite: [Digest32; 3],
    ) -> Self {
        Self {
            version: 1,
            landbase,
            family,
            members,
            worlds_per_challenge: V1_WORLDS_PER_CHALLENGE,
            slots: V1_SLOTS,
            onset: V1_ONSET,
            hidden: V1_HIDDEN_RANGE,
            legs: vec![
                (
                    CalChallenge::Mortality {
                        hazard: ratio(2, 1),
                    },
                    CalTarget::MortalityVolume,
                ),
                (
                    CalChallenge::HaulShock { cost: ratio(5, 4) },
                    CalTarget::Stumpage,
                ),
                (CalChallenge::MillClosure, CalTarget::Stumpage),
            ],
            stack: CalArm::LayeredStack { top: 5 },
            foil: CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(0, 1),
                l3: false,
                l5: false,
                central: ratio(4, 5),
            },
            scoring: ScoringRule::Interval { level: ratio(4, 5) },
            update: UpdateDesign::FixedEpisodePeriods,
            null_worlds: V1_NULL_WORLDS,
            null_blocks: V1_NULL_BLOCKS,
            suite: suite.to_vec(),
            thresholds: CalThresholds {
                s_lo: 375,
                s_hi: 425,
                foil_max: 349,
                null_alarm_max: 83,
                sharpness_max: ratio(1, 10),
            },
            budget: CalBudget {
                worlds: 3_500,
                arm_equivalents: 10,
                core_s_per: ratio(43, 10),
                quote_core_h: ratio(1505, 36),
            },
        }
    }

    pub const fn version(&self) -> u16 {
        self.version
    }
    pub const fn landbase(&self) -> LandbaseId {
        self.landbase
    }
    pub const fn family(&self) -> FamilyDigest {
        self.family
    }
    pub const fn members(&self) -> Digest32 {
        self.members
    }
    pub const fn worlds_per_challenge(&self) -> u32 {
        self.worlds_per_challenge
    }
    pub const fn slots(&self) -> u32 {
        self.slots
    }
    pub const fn onset(&self) -> u32 {
        self.onset
    }
    pub const fn hidden(&self) -> (u32, u32) {
        self.hidden
    }
    pub fn legs(&self) -> &[(CalChallenge, CalTarget)] {
        &self.legs
    }
    pub const fn stack(&self) -> CalArm {
        self.stack
    }
    pub const fn foil(&self) -> CalArm {
        self.foil
    }
    pub fn scoring(&self) -> &ScoringRule {
        &self.scoring
    }
    pub const fn update(&self) -> UpdateDesign {
        self.update
    }
    pub const fn null_worlds(&self) -> u32 {
        self.null_worlds
    }
    pub const fn null_blocks(&self) -> u32 {
        self.null_blocks
    }
    pub fn suite(&self) -> &[Digest32] {
        &self.suite
    }
    pub const fn thresholds(&self) -> CalThresholds {
        self.thresholds
    }
    pub const fn budget(&self) -> CalBudget {
        self.budget
    }

    /// Total challenge worlds across all legs (`3 * 500 = 1,500` in v1).
    pub fn challenge_worlds(&self) -> u32 {
        (self.legs.len() as u32).saturating_mul(self.worlds_per_challenge)
    }

    /// Canonical P-8 JSON bytes (contains zero floating-point values).
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_value()).expect("CalRunPlan P-8 encoding is infallible")
    }

    /// Content-addressed plan digest: `derive_key("FMT-CALPLAN-1")` over P-8 bytes (`B3D-WP-08-82`).
    pub fn digest(&self) -> Digest32 {
        Digest32::derive(FORMAT_CALPLAN, &self.p8_bytes())
    }

    /// Single-object `FMT-CAS-1` Merkle root over the canonical P-8 bytes.
    pub fn cas_root(&self) -> Digest32 {
        fforest_core::cas::root(&self.p8_bytes()).expect("CalRunPlan fits in FMT-CAS-1")
    }

    /// Strict canonical P-8 decoder refusing any non-canonical byte, unreduced ratio,
    /// permuted/missing/extra `legs`, or invalid suite length with `218` (exit 8).
    pub fn decode(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref218("forecast.cal.plan.p8"))?;
        let plan = Self::from_value(&val).map_err(|_| ref218("forecast.cal.plan.schema"))?;
        if plan.p8_bytes() != bytes {
            return Err(ref218("forecast.cal.plan.noncanonical"));
        }
        Ok(plan)
    }

    /// Decode strictly and verify that `derive_key("FMT-CALPLAN-1")` matches `expected` (`218` on mismatch).
    pub fn verify_frozen(bytes: &[u8], expected: Digest32) -> Result<Self, Refusal> {
        let plan = Self::decode(bytes)?;
        if plan.digest() != expected {
            return Err(ref218("forecast.cal.plan.digest_mismatch"));
        }
        Ok(plan)
    }

    /// Single-line budget quote JSON emitted at freeze (`BD-292` Scope §5).
    pub fn budget_quote_json(&self) -> String {
        format!(
            "{{\"plan\":\"{}\",\"challenge_worlds\":{},\"worlds\":{},\"arm_equivalents\":{},\"core_s_per\":\"{}\",\"quote_core_h\":\"{}\"}}",
            self.digest().to_hex(),
            self.challenge_worlds(),
            self.budget.worlds,
            self.budget.arm_equivalents,
            self.budget.core_s_per,
            self.budget.quote_core_h
        )
    }
}

fn validate_legs_order(legs: &[(CalChallenge, CalTarget)]) -> Result<(), CanonicalError> {
    if legs.len() != 3 {
        return Err(CanonicalError::new(
            0,
            "CalRunPlan.legs must contain exactly 3 challenge legs",
        ));
    }
    let ok = matches!(
        (&legs[0], &legs[1], &legs[2]),
        (
            (CalChallenge::Mortality { .. }, CalTarget::MortalityVolume),
            (CalChallenge::HaulShock { .. }, CalTarget::Stumpage),
            (CalChallenge::MillClosure, CalTarget::Stumpage),
        )
    );
    if !ok {
        return Err(CanonicalError::new(
            0,
            "CalRunPlan.legs must be in declaration order [(Mortality, MortalityVolume), (HaulShock, Stumpage), (MillClosure, Stumpage)]",
        ));
    }
    Ok(())
}

impl Canonical for CalRunPlan {
    fn to_value(&self) -> Value {
        let hidden = Value::Array(vec![self.hidden.0.to_value(), self.hidden.1.to_value()]);
        let legs = Value::Array(
            self.legs
                .iter()
                .map(|(ch, tgt)| Value::Array(vec![ch.to_value(), tgt.to_value()]))
                .collect(),
        );
        obj([
            ("budget", self.budget.to_value()),
            ("family", self.family.to_value()),
            ("foil", self.foil.to_value()),
            ("hidden", hidden),
            ("landbase", self.landbase.to_value()),
            ("legs", legs),
            ("members", self.members.to_value()),
            ("null_blocks", self.null_blocks.to_value()),
            ("null_worlds", self.null_worlds.to_value()),
            ("onset", self.onset.to_value()),
            ("scoring", self.scoring.to_value()),
            ("slots", self.slots.to_value()),
            ("stack", self.stack.to_value()),
            ("suite", self.suite.to_value()),
            ("thresholds", self.thresholds.to_value()),
            ("update", self.update.to_value()),
            ("version", self.version.to_value()),
            ("worlds_per_challenge", self.worlds_per_challenge.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "budget",
                "family",
                "foil",
                "hidden",
                "landbase",
                "legs",
                "members",
                "null_blocks",
                "null_worlds",
                "onset",
                "scoring",
                "slots",
                "stack",
                "suite",
                "thresholds",
                "update",
                "version",
                "worlds_per_challenge",
            ],
        )?;
        let hidden_arr = value
            .get("hidden")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 2)
            .ok_or_else(|| CanonicalError::new(0, "CalRunPlan.hidden must be a 2-tuple"))?;
        let hidden = (u32::from_value(&hidden_arr[0])?, u32::from_value(&hidden_arr[1])?);
        let raw_legs = value
            .get("legs")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "CalRunPlan.legs must be an array"))?;
        let mut legs = Vec::with_capacity(raw_legs.len());
        for item in raw_legs {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "CalRunPlan leg must be a 2-tuple"))?;
            legs.push((
                CalChallenge::from_value(&pair[0])?,
                CalTarget::from_value(&pair[1])?,
            ));
        }
        validate_legs_order(&legs)?;
        let suite: Vec<Digest32> = read(value, "suite")?;
        if suite.len() != 3 {
            return Err(CanonicalError::new(
                0,
                "CalRunPlan.suite must hold exactly 3 FMT-NULL-1 digests",
            ));
        }
        Ok(Self {
            version: read(value, "version")?,
            landbase: read(value, "landbase")?,
            family: read(value, "family")?,
            members: read(value, "members")?,
            worlds_per_challenge: read(value, "worlds_per_challenge")?,
            slots: read(value, "slots")?,
            onset: read(value, "onset")?,
            hidden,
            legs,
            stack: read(value, "stack")?,
            foil: read(value, "foil")?,
            scoring: read(value, "scoring")?,
            update: read(value, "update")?,
            null_worlds: read(value, "null_worlds")?,
            null_blocks: read(value, "null_blocks")?,
            suite,
            thresholds: read(value, "thresholds")?,
            budget: read(value, "budget")?,
        })
    }
}

/// Build the three canonical §10.6 / `B3D-WP-08-84` calibration-suite `FMT-NULL-1` contracts
/// in exact order: `[Coverage (4/5, alpha=1/100 -> alarm 100), SequentialPit (loc/disp,
/// alpha=1/100 -> alarm 200), Cusum (k=0.5, h=6.25, Diagnostic)]`.
pub fn calibration_suite_contracts(
    landbase: LandbaseId,
    family: FamilyDigest,
    members: Digest32,
) -> [NullContract; 3] {
    let scope_bytes = canonical::encode(&obj([
        ("family", family.to_value()),
        ("landbase", landbase.to_value()),
        ("members", members.to_value()),
    ]))
    .expect("suite scope P-8");
    let order_and_scope = Digest32::derive(SUITE_SCOPE_DOMAIN, &scope_bytes);
    let levels = alarm_levels(ratio(1, 100)).expect("alpha=1/100 alarm levels");
    let make = |monitor: MonitorKind, basis: NullBasis, alpha: Option<Ratio>| {
        let name = match monitor {
            MonitorKind::Coverage => "Coverage",
            MonitorKind::SequentialPit => "SequentialPit",
            MonitorKind::Cusum => "Cusum",
            _ => unreachable!("calibration suite monitors are Coverage/SequentialPit/Cusum"),
        };
        let doc = |field: &str| {
            Digest32::derive(SUITE_DOC_DOMAIN, format!("{name}:{field}").as_bytes())
        };
        NullContract {
            monitor,
            basis,
            order_and_scope,
            filtration: doc("filtration"),
            predictable_bets: doc("predictable_bets"),
            moment_or_exchangeability: doc("moment_or_exchangeability"),
            missingness: doc("missingness"),
            randomization: doc("randomization"),
            dependence: doc("dependence"),
            validity_review: None,
            alpha,
        }
    };
    [
        make(
            MonitorKind::Coverage,
            NullBasis::ConditionalMoments,
            Some(ratio(1, 100)),
        ),
        make(
            MonitorKind::SequentialPit,
            NullBasis::ConditionalMoments,
            Some(ratio(1, 100)),
        ),
        make(MonitorKind::Cusum, levels.cusum_basis, None),
    ]
}

/// Return the exact three `FMT-NULL-1` digests for the `B3D-WP-08-84` calibration suite.
pub fn calibration_suite_digests(
    landbase: LandbaseId,
    family: FamilyDigest,
    members: Digest32,
) -> [Digest32; 3] {
    let [c0, c1, c2] = calibration_suite_contracts(landbase, family, members);
    [
        c0.digest().expect("valid Coverage NullContract"),
        c1.digest().expect("valid SequentialPit NullContract"),
        c2.digest().expect("valid Cusum NullContract"),
    ]
}

/// Per-world result row inside `FMT-CALPLAN-1/result` (`B3D-WP-08-83`).
#[derive(Clone, Debug, PartialEq)]
pub struct CalWorldRow {
    pub world: WorldId,
    pub challenge: Option<CalChallenge>,
    pub j: Option<u32>,
    pub stack: Vec<(f64, f64, bool)>,
    pub foil: Vec<(f64, f64, bool)>,
    pub realized: Vec<f64>,
    pub pit: Vec<f64>,
    pub true_width: Vec<f64>,
    pub missing: Vec<bool>,
    pub first_alarm: Vec<(MonitorKind, Option<u32>)>,
}

fn encode_interval_triples(items: &[(f64, f64, bool)]) -> Value {
    Value::Array(
        items
            .iter()
            .map(|(lo, hi, cov)| {
                Value::Array(vec![lo.to_value(), hi.to_value(), cov.to_value()])
            })
            .collect(),
    )
}

fn decode_interval_triples(v: &Value, field: &str) -> Result<Vec<(f64, f64, bool)>, CanonicalError> {
    let arr = v
        .as_array()
        .ok_or_else(|| CanonicalError::new(0, format!("CalWorldRow.{field} must be an array")))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let tup = item
            .as_array()
            .filter(|a| a.len() == 3)
            .ok_or_else(|| CanonicalError::new(0, format!("{field} entry must be [lo,hi,cov]")))?;
        let lo = f64::from_value(&tup[0])?;
        let hi = f64::from_value(&tup[1])?;
        let cov = bool::from_value(&tup[2])?;
        if !lo.is_finite() || !hi.is_finite() {
            return Err(CanonicalError::new(0, "nonfinite interval bound"));
        }
        out.push((lo, hi, cov));
    }
    Ok(out)
}

fn decode_finite_vec(v: &Value, field: &str) -> Result<Vec<f64>, CanonicalError> {
    let arr = v
        .as_array()
        .ok_or_else(|| CanonicalError::new(0, format!("CalWorldRow.{field} must be an array")))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let x = f64::from_value(item)?;
        if !x.is_finite() {
            return Err(CanonicalError::new(0, format!("nonfinite {field}")));
        }
        out.push(x);
    }
    Ok(out)
}

impl Canonical for CalWorldRow {
    fn to_value(&self) -> Value {
        let first_alarm = Value::Array(
            self.first_alarm
                .iter()
                .map(|(mk, ord)| Value::Array(vec![mk.to_value(), ord.to_value()]))
                .collect(),
        );
        obj([
            ("challenge", self.challenge.to_value()),
            ("first_alarm", first_alarm),
            ("foil", encode_interval_triples(&self.foil)),
            ("j", self.j.to_value()),
            ("missing", self.missing.to_value()),
            ("pit", self.pit.to_value()),
            ("realized", self.realized.to_value()),
            ("stack", encode_interval_triples(&self.stack)),
            ("true_width", self.true_width.to_value()),
            ("world", self.world.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "challenge",
                "first_alarm",
                "foil",
                "j",
                "missing",
                "pit",
                "realized",
                "stack",
                "true_width",
                "world",
            ],
        )?;
        let raw_alarms = value
            .get("first_alarm")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "CalWorldRow.first_alarm must be an array"))?;
        let mut first_alarm = Vec::with_capacity(raw_alarms.len());
        for item in raw_alarms {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "first_alarm entry must be a 2-tuple"))?;
            first_alarm.push((
                MonitorKind::from_value(&pair[0])?,
                Option::<u32>::from_value(&pair[1])?,
            ));
        }
        Ok(Self {
            world: read(value, "world")?,
            challenge: read(value, "challenge")?,
            j: read(value, "j")?,
            stack: decode_interval_triples(value.get("stack").expect("checked"), "stack")?,
            foil: decode_interval_triples(value.get("foil").expect("checked"), "foil")?,
            realized: decode_finite_vec(value.get("realized").expect("checked"), "realized")?,
            pit: decode_finite_vec(value.get("pit").expect("checked"), "pit")?,
            true_width: decode_finite_vec(
                value.get("true_width").expect("checked"),
                "true_width",
            )?,
            missing: read(value, "missing")?,
            first_alarm,
        })
    }
}

/// Campaign leg kind inside `FMT-CALPLAN-1/result` (`B3D-WP-08-83`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CalCampaignKind {
    Challenge,
    Null,
}

impl Canonical for CalCampaignKind {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Challenge => "Challenge",
            Self::Null => "Null",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("Challenge") => Ok(Self::Challenge),
            Some("Null") => Ok(Self::Null),
            _ => Err(CanonicalError::new(0, "unknown CalCampaignKind")),
        }
    }
}

/// Sealed campaign hand-off object (`FMT-CALPLAN-1/result`, `B3D-WP-08-83`, retained for `KILL-CAL-1`).
#[derive(Clone, Debug, PartialEq)]
pub struct CalCampaignResult {
    pub plan: Digest32,
    pub kind: CalCampaignKind,
    pub transcript: Digest32,
    pub rows: Vec<CalWorldRow>,
    pub stated: Vec<(String, u64)>,
}

impl CalCampaignResult {
    /// Encode to canonical P-8 JSON bytes (`218` on non-finite values).
    pub fn p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| ref218("forecast.cal.result.encode"))
    }

    /// Content-addressed digest under `derive_key("FMT-CALPLAN-1/result")`.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(FORMAT_CALPLAN_RESULT, &self.p8_bytes()?))
    }

    /// Strict canonical P-8 decoder refusing any non-canonical byte or schema mismatch with `218`.
    pub fn decode(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref218("forecast.cal.result.p8"))?;
        let out = Self::from_value(&val).map_err(|_| ref218("forecast.cal.result.schema"))?;
        if out.p8_bytes()? != bytes {
            return Err(ref218("forecast.cal.result.noncanonical"));
        }
        Ok(out)
    }
}

impl Canonical for CalCampaignResult {
    fn to_value(&self) -> Value {
        let stated = Value::Array(
            self.stated
                .iter()
                .map(|(k, v)| Value::Array(vec![k.to_value(), v.to_value()]))
                .collect(),
        );
        obj([
            ("kind", self.kind.to_value()),
            ("plan", self.plan.to_value()),
            ("rows", self.rows.to_value()),
            ("stated", stated),
            ("transcript", self.transcript.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["kind", "plan", "rows", "stated", "transcript"])?;
        let raw_stated = value
            .get("stated")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "CalCampaignResult.stated must be an array"))?;
        let mut stated = Vec::with_capacity(raw_stated.len());
        for item in raw_stated {
            let pair = item
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "stated entry must be [name, count]"))?;
            stated.push((String::from_value(&pair[0])?, u64::from_value(&pair[1])?));
        }
        Ok(Self {
            plan: read(value, "plan")?,
            kind: read(value, "kind")?,
            transcript: read(value, "transcript")?,
            rows: read(value, "rows")?,
            stated,
        })
    }
}

/// One annual Sim period on the wedge region's §8.5 `GrowthCalendar` (`B3D-WP-10-37`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WedgeCalSlot {
    /// 1-based slot index (`1..=24`; onset is period `13`).
    pub period: u32,
    /// Inclusive period start date (an exact `GrowthCalendar` year boundary).
    pub start: CivilDate,
    /// Exclusive period end date (the next `GrowthCalendar` year boundary; leap years span 366 days).
    pub end_exclusive: CivilDate,
}

/// Compute `count` (24 in v1) annual `GrowthCalendar` periods starting at the first year boundary
/// at or after `horizon_start` (`B3D-WP-10-37`: never a 365-day shift; onset is start of period 13).
pub fn wedge_slots_on_growth_calendar(
    calendar: &GrowthCalendar,
    horizon_start: ForestTime,
    count: u32,
) -> Result<Vec<WedgeCalSlot>, Refusal> {
    if count == 0 {
        return Err(ref218("forecast.cal.wedge_slots.zero_count"));
    }
    let (h_date, h_micros_of_day) = horizon_start.to_civil();
    let boundary = calendar.year_boundary();
    let mut start_year = h_date.year();
    let cmp = (h_date.month(), h_date.day()).cmp(&(boundary.month(), boundary.day()));
    if cmp.is_gt() || (cmp.is_eq() && h_micros_of_day > 0) {
        start_year = start_year
            .checked_add(1)
            .ok_or_else(|| ref218("forecast.cal.wedge_slots.year_overflow"))?;
    }
    let mut out = Vec::with_capacity(count as usize);
    for idx in 0..count {
        let y0 = start_year
            .checked_add(idx as i32)
            .ok_or_else(|| ref218("forecast.cal.wedge_slots.year_overflow"))?;
        let y1 = y0
            .checked_add(1)
            .ok_or_else(|| ref218("forecast.cal.wedge_slots.year_overflow"))?;
        let start = boundary.in_year(y0);
        let end_exclusive = boundary.in_year(y1);
        out.push(WedgeCalSlot {
            period: idx + 1,
            start,
            end_exclusive,
        });
    }
    Ok(out)
}

/// Inputs for the §36.1 wedge-binding decision entry written at plan freeze (`B3D-WP-10-37`,
/// `B3D-LEAD-22e`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WedgeBindingSpec {
    pub id: String,
    pub date: CivilDate,
    pub bead: String,
    pub subject: String,
    pub outcome: String,
    pub author: Principal,
    pub supersedes: Option<String>,
    pub plan_digest: Digest32,
    pub landbase: LandbaseId,
    pub manifest_digest: Digest32,
    pub analog_mill_universe: Digest32,
}

/// Encode a §36.1 wedge-binding decision entry (`B3D-WP-10-37`, `B3D-WP-06b-01`):
/// exact 8 fields (`author, bead, date, id, inputs, outcome, subject, supersedes`) with `inputs`
/// holding the exact 4 strictly ascending lowercase-hex digests
/// `{plan_digest, landbase, manifest_digest, analog_mill_universe}`.
pub fn encode_wedge_binding_entry(spec: &WedgeBindingSpec) -> Result<Vec<u8>, Refusal> {
    if spec.id.trim().is_empty()
        || spec.bead.trim().is_empty()
        || spec.subject.trim().is_empty()
        || spec.outcome.trim().is_empty()
    {
        return Err(ref218("forecast.cal.wedge_binding.empty_field"));
    }
    let mut inputs = vec![
        spec.plan_digest.to_hex(),
        spec.landbase.0.to_hex(),
        spec.manifest_digest.to_hex(),
        spec.analog_mill_universe.to_hex(),
    ];
    inputs.sort();
    inputs.dedup();
    if inputs.len() != 4 {
        return Err(ref218("forecast.cal.wedge_binding.duplicate_input_digest"));
    }
    let date_str = format!(
        "{:04}-{:02}-{:02}",
        spec.date.year(),
        spec.date.month(),
        spec.date.day()
    );
    let val = obj([
        ("author", spec.author.to_value()),
        ("bead", spec.bead.to_value()),
        ("date", date_str.to_value()),
        ("id", spec.id.to_value()),
        (
            "inputs",
            Value::Array(inputs.into_iter().map(Value::str).collect()),
        ),
        ("outcome", spec.outcome.to_value()),
        ("subject", spec.subject.to_value()),
        ("supersedes", spec.supersedes.to_value()),
    ]);
    canonical::encode(&val).map_err(|_| ref218("forecast.cal.wedge_binding.encode"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::{PersonId, RegionId, RoleId};
    use fforest_core::time::DayOfYear;
    use std::collections::BTreeSet;

    fn fixture_ids() -> (LandbaseId, FamilyDigest, Digest32) {
        (
            LandbaseId(Digest32([0x11; 32])),
            FamilyDigest(Digest32([0x22; 32])),
            Digest32([0x33; 32]),
        )
    }

    fn fixture_plan() -> CalRunPlan {
        let (lb, fam, mem) = fixture_ids();
        let suite = calibration_suite_digests(lb, fam, mem);
        CalRunPlan::design_v1(lb, fam, mem, suite)
    }

    #[test]
    fn cal_challenge_p8_forms() {
        let cases: &[(&str, Value)] = &[
            (
                r#"{"Mortality":{"hazard":"2/1"}}"#,
                CalChallenge::Mortality {
                    hazard: ratio(2, 1),
                }
                .to_value(),
            ),
            (
                r#"{"HaulShock":{"cost":"5/4"}}"#,
                CalChallenge::HaulShock { cost: ratio(5, 4) }.to_value(),
            ),
            (r#""MillClosure""#, CalChallenge::MillClosure.to_value()),
            (
                r#""MortalityVolume""#,
                CalTarget::MortalityVolume.to_value(),
            ),
            (r#""Stumpage""#, CalTarget::Stumpage.to_value()),
        ];
        for (expected, val) in cases {
            let bytes = canonical::encode(val).expect("encode");
            assert_eq!(std::str::from_utf8(&bytes).unwrap(), *expected);
        }
        assert_eq!(
            canonical::from_bytes::<CalChallenge>(br#"{"Mortality":{"hazard":"2/1"}}"#).unwrap(),
            CalChallenge::Mortality {
                hazard: ratio(2, 1)
            }
        );
        assert_eq!(
            canonical::from_bytes::<CalChallenge>(br#"{"HaulShock":{"cost":"5/4"}}"#).unwrap(),
            CalChallenge::HaulShock { cost: ratio(5, 4) }
        );
        assert_eq!(
            canonical::from_bytes::<CalChallenge>(br#""MillClosure""#).unwrap(),
            CalChallenge::MillClosure
        );
        assert_eq!(
            canonical::from_bytes::<CalTarget>(br#""MortalityVolume""#).unwrap(),
            CalTarget::MortalityVolume
        );
        assert_eq!(
            canonical::from_bytes::<CalTarget>(br#""Stumpage""#).unwrap(),
            CalTarget::Stumpage
        );

        // Unreduced / decimal / integer spellings refuse 218.
        for bad in [
            br#"{"Mortality":{"hazard":"2"}}"#.as_slice(),
            br#"{"Mortality":{"hazard":"4/2"}}"#.as_slice(),
            br#"{"HaulShock":{"cost":"10/8"}}"#.as_slice(),
            br#"{"HaulShock":{"cost":"1.25"}}"#.as_slice(),
        ] {
            assert!(canonical::from_bytes::<CalChallenge>(bad).is_err());
        }
    }

    #[test]
    fn cal_plan_design_values() {
        let plan = fixture_plan();
        assert_eq!(plan.version(), 1);
        assert_eq!(plan.worlds_per_challenge(), 500);
        assert_eq!(plan.slots(), 24);
        assert_eq!(plan.onset(), 13);
        assert_eq!(plan.hidden(), (13, 24));
        assert_eq!(
            plan.legs(),
            &[
                (
                    CalChallenge::Mortality {
                        hazard: ratio(2, 1)
                    },
                    CalTarget::MortalityVolume,
                ),
                (
                    CalChallenge::HaulShock { cost: ratio(5, 4) },
                    CalTarget::Stumpage,
                ),
                (CalChallenge::MillClosure, CalTarget::Stumpage),
            ]
        );
        assert_eq!(plan.stack(), CalArm::LayeredStack { top: 5 });
        assert_eq!(
            plan.foil(),
            CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(0, 1),
                l3: false,
                l5: false,
                central: ratio(4, 5),
            }
        );
        assert_eq!(plan.scoring(), &ScoringRule::Interval { level: ratio(4, 5) });
        assert_eq!(plan.update(), UpdateDesign::FixedEpisodePeriods);
        assert_eq!(plan.null_worlds(), 2_000);
        assert_eq!(plan.null_blocks(), 24);
        assert_eq!(
            plan.thresholds(),
            CalThresholds {
                s_lo: 375,
                s_hi: 425,
                foil_max: 349,
                null_alarm_max: 83,
                sharpness_max: ratio(1, 10),
            }
        );
        assert_eq!(
            plan.budget(),
            CalBudget {
                worlds: 3_500,
                arm_equivalents: 10,
                core_s_per: ratio(43, 10),
                quote_core_h: ratio(1505, 36),
            }
        );
    }

    #[test]
    fn cal_plan_digest_context() {
        let plan = fixture_plan();
        let bytes = plan.p8_bytes();
        let expected = Digest32::derive("FMT-CALPLAN-1", &bytes);
        assert_eq!(plan.digest(), expected);
        assert_eq!(plan.cas_root(), fforest_core::cas::root(&bytes).unwrap());
    }

    #[test]
    fn cal_plan_suite_digests() {
        let (lb, fam, mem) = fixture_ids();
        let contracts = calibration_suite_contracts(lb, fam, mem);
        assert_eq!(contracts[0].monitor, MonitorKind::Coverage);
        assert_eq!(contracts[0].basis, NullBasis::ConditionalMoments);
        assert_eq!(contracts[0].alpha, Some(ratio(1, 100)));
        assert_eq!(contracts[1].monitor, MonitorKind::SequentialPit);
        assert_eq!(contracts[1].basis, NullBasis::ConditionalMoments);
        assert_eq!(contracts[1].alpha, Some(ratio(1, 100)));
        assert_eq!(contracts[2].monitor, MonitorKind::Cusum);
        assert_eq!(contracts[2].basis, NullBasis::Diagnostic);
        assert_eq!(contracts[2].alpha, None);

        let levels = alarm_levels(ratio(1, 100)).unwrap();
        assert_eq!(levels.coverage, 100.0);
        assert_eq!(levels.seqpit, 200.0);
        assert_eq!(levels.cusum_k, 0.5);
        assert_eq!(levels.cusum_h, 6.25);

        let plan = fixture_plan();
        assert_eq!(plan.suite().len(), 3);
        assert_eq!(plan.suite()[0], contracts[0].digest().unwrap());
        assert_eq!(plan.suite()[1], contracts[1].digest().unwrap());
        assert_eq!(plan.suite()[2], contracts[2].digest().unwrap());
    }

    #[test]
    fn cal_arm_foil_typed() {
        let plan = fixture_plan();
        let expected = CalArm::SingleGlobalPosterior {
            eta: ratio(1, 1),
            h0: ratio(0, 1),
            l3: false,
            l5: false,
            central: ratio(4, 5),
        };
        assert_eq!(plan.foil(), expected);
        assert_ne!(
            plan.foil(),
            CalArm::SingleGlobalPosterior {
                eta: ratio(9, 10),
                h0: ratio(0, 1),
                l3: false,
                l5: false,
                central: ratio(4, 5),
            }
        );
        assert_ne!(
            plan.foil(),
            CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(1, 20),
                l3: false,
                l5: false,
                central: ratio(4, 5),
            }
        );
        assert_ne!(
            plan.foil(),
            CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(0, 1),
                l3: true,
                l5: false,
                central: ratio(4, 5),
            }
        );
        assert_ne!(
            plan.foil(),
            CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(0, 1),
                l3: false,
                l5: true,
                central: ratio(4, 5),
            }
        );
    }

    #[test]
    fn cal_result_codec_golden() {
        let golden_bytes = include_bytes!("../../tests/golden/cal_plan/cal_result_v1.json");
        let golden_dig = include_str!("../../tests/golden/cal_plan/cal_result_v1.digest").trim();
        let plan = fixture_plan();
        let res = CalCampaignResult {
            plan: plan.digest(),
            kind: CalCampaignKind::Challenge,
            transcript: Digest32([0x66; 32]),
            rows: vec![
                CalWorldRow {
                    world: WorldId(Digest32([0x44; 32])),
                    challenge: Some(CalChallenge::Mortality {
                        hazard: ratio(2, 1),
                    }),
                    j: Some(17),
                    stack: vec![(9.25, 22.5, true)],
                    foil: vec![(10.5, 19.5, false)],
                    realized: vec![21.25],
                    pit: vec![0.25],
                    true_width: vec![12.5],
                    missing: vec![false],
                    first_alarm: vec![
                        (MonitorKind::Coverage, Some(16)),
                        (MonitorKind::SequentialPit, Some(17)),
                        (MonitorKind::Cusum, None),
                    ],
                },
                CalWorldRow {
                    world: WorldId(Digest32([0x55; 32])),
                    challenge: None,
                    j: None,
                    stack: vec![(10.5, 19.5, true)],
                    foil: vec![(11.0, 19.0, true)],
                    realized: vec![15.5],
                    pit: vec![0.5],
                    true_width: vec![9.0],
                    missing: vec![false],
                    first_alarm: vec![
                        (MonitorKind::Coverage, None),
                        (MonitorKind::SequentialPit, None),
                        (MonitorKind::Cusum, None),
                    ],
                },
            ],
            stated: vec![("foil_covered".into(), 1), ("stack_covered".into(), 2)],
        };
        let encoded = res.p8_bytes().expect("encode result");
        assert_eq!(encoded.as_slice(), golden_bytes);
        let decoded = CalCampaignResult::decode(&encoded).expect("decode result");
        assert_eq!(decoded, res);
        let dig = res.digest().expect("digest");
        assert_eq!(dig, Digest32::derive("FMT-CALPLAN-1/result", &encoded));
        assert_eq!(dig.to_hex(), golden_dig);

        // Non-canonical whitespace refuses 218.
        let mut bad = vec![b' '];
        bad.extend_from_slice(&encoded);
        let err = CalCampaignResult::decode(&bad).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn cal_plan_golden_bytes() {
        let golden_bytes = include_bytes!("../../tests/golden/cal_plan/cal_plan_v1.json");
        let golden_dig = include_str!("../../tests/golden/cal_plan/cal_plan_v1.digest").trim();
        let plan = fixture_plan();
        assert_eq!(plan.p8_bytes().as_slice(), golden_bytes);
        assert_eq!(plan.digest().to_hex(), golden_dig);
        let decoded = CalRunPlan::decode(golden_bytes).expect("decode golden");
        assert_eq!(decoded, plan);
    }

    #[test]
    fn cal_plan_changed_field_changes_digest() {
        let base = fixture_plan();
        // Exhaustive destructuring: compilation FAILS if any field is added to CalRunPlan
        // without also adding a mutation case below.
        let CalRunPlan {
            version: _,
            landbase: _,
            family: _,
            members: _,
            worlds_per_challenge: _,
            slots: _,
            onset: _,
            hidden: _,
            legs: _,
            stack: _,
            foil: _,
            scoring: _,
            update: _,
            null_worlds: _,
            null_blocks: _,
            suite: _,
            thresholds:
                CalThresholds {
                    s_lo: _,
                    s_hi: _,
                    foil_max: _,
                    null_alarm_max: _,
                    sharpness_max: _,
                },
            budget:
                CalBudget {
                    worlds: _,
                    arm_equivalents: _,
                    core_s_per: _,
                    quote_core_h: _,
                },
        } = &base;

        let base_dig = base.digest();
        let mut variants: Vec<(&str, CalRunPlan)> = Vec::new();
        let mut add = |label: &'static str, f: fn(&mut CalRunPlan)| {
            let mut p = base.clone();
            f(&mut p);
            variants.push((label, p));
        };

        add("version", |p| p.version = 2);
        add("landbase", |p| p.landbase = LandbaseId(Digest32([0x99; 32])));
        add("family", |p| p.family = FamilyDigest(Digest32([0x98; 32])));
        add("members", |p| p.members = Digest32([0x97; 32]));
        add("worlds_per_challenge", |p| p.worlds_per_challenge = 499);
        add("slots", |p| p.slots = 23);
        add("onset", |p| p.onset = 14);
        add("hidden.0", |p| p.hidden.0 = 14);
        add("hidden.1", |p| p.hidden.1 = 23);
        add("legs[0].hazard", |p| {
            p.legs[0].0 = CalChallenge::Mortality {
                hazard: ratio(3, 1),
            }
        });
        add("legs[0].target", |p| p.legs[0].1 = CalTarget::Stumpage);
        add("legs[1].cost", |p| {
            p.legs[1].0 = CalChallenge::HaulShock { cost: ratio(6, 5) }
        });
        add("legs[1].target", |p| p.legs[1].1 = CalTarget::MortalityVolume);
        add("legs[2].target", |p| p.legs[2].1 = CalTarget::MortalityVolume);
        add("stack.top", |p| p.stack = CalArm::LayeredStack { top: 4 });
        add("foil.eta", |p| {
            p.foil = CalArm::SingleGlobalPosterior {
                eta: ratio(9, 10),
                h0: ratio(0, 1),
                l3: false,
                l5: false,
                central: ratio(4, 5),
            }
        });
        add("foil.h0", |p| {
            p.foil = CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(1, 20),
                l3: false,
                l5: false,
                central: ratio(4, 5),
            }
        });
        add("foil.l3", |p| {
            p.foil = CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(0, 1),
                l3: true,
                l5: false,
                central: ratio(4, 5),
            }
        });
        add("foil.l5", |p| {
            p.foil = CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(0, 1),
                l3: false,
                l5: true,
                central: ratio(4, 5),
            }
        });
        add("foil.central", |p| {
            p.foil = CalArm::SingleGlobalPosterior {
                eta: ratio(1, 1),
                h0: ratio(0, 1),
                l3: false,
                l5: false,
                central: ratio(9, 10),
            }
        });
        add("scoring.level", |p| {
            p.scoring = ScoringRule::Interval { level: ratio(9, 10) }
        });
        add("update", |p| p.update = UpdateDesign::QuarterMerge);
        add("null_worlds", |p| p.null_worlds = 1_999);
        add("null_blocks", |p| p.null_blocks = 23);
        add("suite[0]", |p| p.suite[0] = Digest32([0xa0; 32]));
        add("suite[1]", |p| p.suite[1] = Digest32([0xa1; 32]));
        add("suite[2]", |p| p.suite[2] = Digest32([0xa2; 32]));
        add("thresholds.s_lo", |p| p.thresholds.s_lo = 376);
        add("thresholds.s_hi", |p| p.thresholds.s_hi = 424);
        add("thresholds.foil_max", |p| p.thresholds.foil_max = 350);
        add("thresholds.null_alarm_max", |p| {
            p.thresholds.null_alarm_max = 84
        });
        add("thresholds.sharpness_max", |p| {
            p.thresholds.sharpness_max = ratio(1, 9)
        });
        add("budget.worlds", |p| p.budget.worlds = 3_499);
        add("budget.arm_equivalents", |p| p.budget.arm_equivalents = 9);
        add("budget.core_s_per", |p| p.budget.core_s_per = ratio(44, 10));
        add("budget.quote_core_h", |p| {
            p.budget.quote_core_h = ratio(1506, 36)
        });

        let mut seen = BTreeSet::new();
        seen.insert(base_dig);
        for (label, mutated) in variants {
            let d = mutated.digest();
            assert_ne!(d, base_dig, "mutating {label} did not change plan digest");
            assert!(
                seen.insert(d),
                "mutating {label} collided with another variant digest"
            );
        }
    }

    #[test]
    fn cal_plan_noncanonical_refuses_218() {
        let base_str = String::from_utf8(fixture_plan().p8_bytes()).unwrap();
        // 1. Extra whitespace
        let ws = format!(" {base_str}");
        // 2. Unreduced ratio
        let unreduced = base_str.replace(r#""hazard":"2/1""#, r#""hazard":"4/2""#);
        // 3. Permuted legs
        let permuted = base_str.replace(
            r#"[{"Mortality":{"hazard":"2/1"}},"MortalityVolume"],[{"HaulShock":{"cost":"5/4"}},"Stumpage"]"#,
            r#"[{"HaulShock":{"cost":"5/4"}},"Stumpage"],[{"Mortality":{"hazard":"2/1"}},"MortalityVolume"]"#,
        );
        // 4. Fourth leg
        let fourth = base_str.replace(
            r#"["MillClosure","Stumpage"]]"#,
            r#"["MillClosure","Stumpage"],["MillClosure","Stumpage"]]"#,
        );
        // 5. Duplicate key
        let dup_key = base_str.replace(r#""version":1"#, r#""version":1,"version":1"#);
        // 6. Missing leg
        let missing = base_str.replace(r#",["MillClosure","Stumpage"]]"#, "]");

        for (label, bad) in [
            ("whitespace", ws),
            ("unreduced", unreduced),
            ("permuted", permuted),
            ("fourth", fourth),
            ("dup_key", dup_key),
            ("missing", missing),
        ] {
            let err = CalRunPlan::decode(bad.as_bytes()).unwrap_err();
            assert_eq!(err.code(), REF_218, "case {label}");
            assert_eq!(err.exit().0, 8, "case {label}");
        }
    }

    #[test]
    fn cal_plan_verify_frozen() {
        let plan = fixture_plan();
        let bytes = plan.p8_bytes();
        let dig = plan.digest();
        assert_eq!(CalRunPlan::verify_frozen(&bytes, dig).unwrap(), plan);

        let mut flipped = bytes.clone();
        flipped[10] ^= 0x01;
        let err = CalRunPlan::verify_frozen(&flipped, dig).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn cal_plan_world_source() {
        let (lb, fam, mem) = fixture_ids();
        let suite = calibration_suite_digests(lb, fam, mem);
        let p0 = CalRunPlan::design_v1(lb, fam, mem, suite);
        let p_lb = CalRunPlan::design_v1(LandbaseId(Digest32([0x12; 32])), fam, mem, suite);
        let p_fam = CalRunPlan::design_v1(lb, FamilyDigest(Digest32([0x23; 32])), mem, suite);
        assert_eq!(p0.landbase(), lb);
        assert_eq!(p0.family(), fam);
        assert_ne!(p0.digest(), p_lb.digest());
        assert_ne!(p0.digest(), p_fam.digest());
    }

    #[test]
    fn cal_plan_wedge_slots_on_growth_calendar() {
        // GrowthCalendar with April 1 regional year boundary (Gulf South).
        let cal = GrowthCalendar::new(
            DayOfYear::new(4, 1).expect("Apr 1"),
            RegionId::new("gulf-south").expect("region"),
        )
        .expect("growth calendar");
        // Mid-year horizon_start: 2026-07-15 -> first boundary at or after is 2027-04-01.
        let horizon =
            ForestTime::from_civil(CivilDate::new(2026, 7, 15).expect("date"), 0).expect("ts");
        let slots = wedge_slots_on_growth_calendar(&cal, horizon, V1_SLOTS).expect("slots");
        assert_eq!(slots.len(), 24);
        assert_eq!(slots[0].period, 1);
        assert_eq!(slots[0].start, CivilDate::new(2027, 4, 1).unwrap());
        assert_eq!(slots[0].end_exclusive, CivilDate::new(2028, 4, 1).unwrap());
        // Period 1 spans 2027-04-01..2028-04-01 (contains Feb 29, 2028 -> 366 calendar days = 1 period).
        let leap_days =
            slots[0].end_exclusive.days_from_epoch() - slots[0].start.days_from_epoch();
        assert_eq!(leap_days, 366);
        // Period 2 spans 2028-04-01..2029-04-01 (365 calendar days = 1 period).
        let non_leap_days =
            slots[1].end_exclusive.days_from_epoch() - slots[1].start.days_from_epoch();
        assert_eq!(non_leap_days, 365);
        // Onset is start of period 13 (index 12): 2039-04-01.
        assert_eq!(slots[12].period, V1_ONSET);
        assert_eq!(slots[12].start, CivilDate::new(2039, 4, 1).unwrap());
        // Null blocks are the exact same 24 periods.
        let null_blocks =
            wedge_slots_on_growth_calendar(&cal, horizon, V1_NULL_BLOCKS).expect("nulls");
        assert_eq!(slots, null_blocks);
    }

    #[test]
    fn cal_plan_wedge_binding_entry() {
        let plan = fixture_plan();
        let author = Principal::Human {
            person: PersonId::new("lead").expect("person"),
            role: RoleId::new("fforest-lead").expect("role"),
        };
        let spec_a = WedgeBindingSpec {
            id: "2026-12-24-gate-cal-wedge-bind".into(),
            date: CivilDate::new(2026, 12, 24).unwrap(),
            bead: "BD-292".into(),
            subject: GATE_CAL_M1_SCOPE.into(),
            outcome: "frozen".into(),
            author: author.clone(),
            supersedes: None,
            plan_digest: plan.digest(),
            landbase: plan.landbase(),
            manifest_digest: Digest32([0xaa; 32]),
            analog_mill_universe: Digest32([0xbb; 32]),
        };
        let bytes_a = encode_wedge_binding_entry(&spec_a).expect("encode entry");
        let val_a = canonical::decode(&bytes_a).expect("decode entry");
        let inputs = val_a.get("inputs").unwrap().as_array().unwrap();
        assert_eq!(inputs.len(), 4);
        let hexes: Vec<&str> = inputs.iter().map(|v| v.as_str().unwrap()).collect();
        let mut sorted = hexes.clone();
        sorted.sort();
        assert_eq!(hexes, sorted);
        assert!(hexes.contains(&plan.digest().to_hex().as_str()));
        assert!(hexes.contains(&plan.landbase().0.to_hex().as_str()));
        assert!(hexes.contains(&Digest32([0xaa; 32]).to_hex().as_str()));
        assert!(hexes.contains(&Digest32([0xbb; 32]).to_hex().as_str()));

        // Changing analog_mill_universe changes the entry bytes and digest.
        let mut spec_b = spec_a;
        spec_b.analog_mill_universe = Digest32([0xbc; 32]);
        let bytes_b = encode_wedge_binding_entry(&spec_b).expect("encode entry b");
        assert_ne!(bytes_a, bytes_b);
    }

    #[test]
    fn cal_plan_budget_quote() {
        let plan = fixture_plan();
        assert_eq!(plan.challenge_worlds(), 1_500);
        assert_eq!(plan.budget().worlds, 3_500);
        assert_eq!(plan.budget().arm_equivalents, 10);
        assert_eq!(plan.budget().core_s_per, ratio(43, 10));
        assert_eq!(plan.budget().quote_core_h, ratio(1505, 36));
        assert_eq!(plan.budget().quote_core_h_display(), "41.8");
        assert_eq!(plan.budget().approx_minutes_on_cores(36), 70);
        let line = plan.budget_quote_json();
        assert!(line.contains(r#""challenge_worlds":1500"#));
        assert!(line.contains(r#""worlds":3500"#));
        assert!(line.contains(r#""arm_equivalents":10"#));
        assert!(line.contains(r#""core_s_per":"43/10""#));
        assert!(line.contains(r#""quote_core_h":"1505/36""#));
    }

    include!("cal_eval_tests.rs");
}
