//! §15.4 regime comparison and flip thresholds: [`RegimeComparison`], [`ContrastVerdict`],
//! [`FlipQuantity`], [`FlipThreshold`], and [`CompiledRegimeArm`] (`BD-184`, `ADR-REG-03`,
//! `ADR-REG-06`, `INV-REG-7`, `B3D-WP-05b-16`, `B3D-WP-05b-17`, `B3D-WP-05a-86`,
//! `B3D-WP-05a-91`, `B3D-WP-05a-92`).
//!
//! Pure K2 module:
//! - inherits certification strictly from K1 `fforest-growth::inventory::contrast::RegimeContrast`
//!   (`INV-REG-7`), never upgrading an `Indeterminate` contrast;
//! - copies `BD-885` K1 `ContrastFlip` bytes (scale 14 `TowardZero` `ExactQty`, `FlipBound` with
//!   §14.4 `DocRef::ReferenceOnly`) unchanged into §8.4 `FlipMargin`s bound to a decision
//!   `Digest32` (`B3D-WP-05b-17`), never re-bisecting `MortalityK` or `ResponseBand`;
//! - optionally attaches a checked §7.4 `FMT-ROBUST-1` `DecisionRobustness` digest (`ADR-REG-03`);
//! - reaches cash valuation strictly through caller-supplied `&dyn ContrastEvaluator<V>`
//!   (`ADR-GROW-13`, `B3D-WP-05a-91`) and §20 outputs — holds zero discount factor or LEV function
//!   and never imports `fforest-market::value` (`ADR-REG-06`, `B3D-WP-05b-16`, `FFOREST-REF-524`).

use super::admission::action_treatment_kind;
use super::compile::{
    AnnualGrowthRates, CompileContext, StandCompileInput, compile_one_column_with_override,
};
use super::legality::{SimEditionTable, SyntheticEdition};
use super::types::{LegalityReceipt, RegimeSpec, Sign, read_field};
use fforest_claim::claim::support::SpatialSupport;
use fforest_claim::robust::{Preferred, RobustnessOutcome};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::data_contract::{FvsSnEcoUnit, TerrainThresholds};
use fforest_core::ids::{
    CellId, ClaimId, ClaimRef, Digest32, FootprintRef, LandbaseId, MarketNodeId, MemberId,
    RegimeContrastRef, RegimeId, StandId, UnitId, WorldKind,
};
use fforest_core::kernelctl::KernelCtl;
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget};
use fforest_core::refusal::{REF_147, REF_218, REF_700, REF_702, Refusal};
use fforest_core::time::{ForestTime, GrowthCalendar};
use fforest_core::units::{EvidenceClass, FlipMargin, Known, Ratio, UnknownWhy};
use fforest_growth::cards::{CardSet, GrowthValidity, TreatmentKind};
use fforest_growth::families::{FluxAxis, StepRefusal};
use fforest_growth::inventory::contrast::{
    ArmRun, ArmStepContext, ContrastArm, ContrastFlip, ContrastRequest as GrowthContrastRequest,
    FlipAxis, RegimeContrast, Rule4Outcome, Rule4Point, regime_contrast, rule4_enclosure,
};
use fforest_growth::regen::SurvivalTable;
use fforest_landbase::LandbaseView;
use fforest_landbase::coverage::{
    Adjacency, AreaGis, Coverage, CoverageAtom, ExternalOpening, FaceId, FaceIncidence,
    HarvestUnit, OpeningRecord, UnitRef,
};
use fforest_landbase::manifest::{
    CrsCode, Knownness, LandbaseManifest, LocalMetricSpec, Producer, VerticalRef,
};
use fforest_landbase::network::{MarketAttach, RouteRead};
use fforest_landbase::terrain::{CellTerrain, EcoCrosswalk, StandSite, TerrainRead, UnitTerrain};
use std::cmp::Ordering;
use std::collections::BTreeSet;

/// Domain label for `RegimeComparison` canonical digests.
pub const REGIME_COMPARISON_DOMAIN: &str = "FMT-REGIME-1/comparison";
/// Domain label for `FlipThreshold.basis` canonical digests.
pub const FLIP_THRESHOLD_BASIS_DOMAIN: &str = "FMT-REGIME-1/flip-basis";

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Explicit carry-policy flag on a `regime compare` request (`ADR-REG-06`, `§15.6`, `BD-185`).
///
/// `regime` holds no carry arithmetic; callers MUST state explicitly whether the §20 value layer
/// includes or excludes annual carry. Omitting the flag refuses `FFOREST-REF-147` (`CarryUnstated`,
/// exit 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CarryChoice {
    Included,
    Excluded,
}

impl CarryChoice {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Included => "included",
            Self::Excluded => "excluded",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "included" | "Included" => Some(Self::Included),
            "excluded" | "Excluded" => Some(Self::Excluded),
            _ => None,
        }
    }
}

impl Canonical for CarryChoice {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown CarryChoice"))
    }
}

/// Require an explicit `--carry included|excluded` choice on a `regime compare` request (`§15.6`,
/// `ADR-REG-06`, `BD-185`). Refuses `FFOREST-REF-147` (`CarryUnstated`, exit 2) when omitted.
pub fn require_carry_choice(carry: Option<CarryChoice>) -> Result<CarryChoice, Refusal> {
    carry.ok_or_else(|| {
        Refusal::at(REF_147, "regime.compare.carry_unstated").expect("registered REF_147")
    })
}

fn encode_claim_ref(r: ClaimRef) -> Value {
    obj([
        ("assessment", r.assessment.to_value()),
        ("id", r.id.to_value()),
    ])
}

fn decode_claim_ref(value: &Value) -> Result<ClaimRef, CanonicalError> {
    require_fields(value, &["assessment", "id"])?;
    Ok(ClaimRef {
        id: ClaimId::from_value(value.get("id").expect("checked"))?,
        assessment: Option::<Digest32>::from_value(value.get("assessment").expect("checked"))?,
    })
}

/// §15.4 inherited comparison verdict (`BD-184`, `INV-REG-7`).
///
/// `Certified { sign }` carries strictly `Sign::Positive` or `Sign::Negative` (never `Sign::Zero`)
/// and is constructed only when the underlying K1 `RegimeContrast` is certified under all four
/// `ADR-GROW-04` conditions. Otherwise the verdict is `Indeterminate { margins }` carrying the
/// bound §8.4 `FlipMargin`s copied unchanged from K1 `ContrastFlip`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContrastVerdict {
    Certified { sign: Sign },
    Indeterminate { margins: Vec<FlipMargin> },
}

impl Canonical for ContrastVerdict {
    fn to_value(&self) -> Value {
        match self {
            Self::Certified { sign } => variant("Certified", obj([("sign", sign.to_value())])),
            Self::Indeterminate { margins } => {
                variant("Indeterminate", obj([("margins", margins.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid ContrastVerdict variant"))?;
        match fields[0].0.as_str() {
            "Certified" => {
                require_fields(&fields[0].1, &["sign"])?;
                let sign: Sign = read_field(&fields[0].1, "sign")?;
                if sign == Sign::Zero {
                    return Err(CanonicalError::new(
                        0,
                        "ContrastVerdict::Certified cannot carry Sign::Zero",
                    ));
                }
                Ok(Self::Certified { sign })
            }
            "Indeterminate" => {
                require_fields(&fields[0].1, &["margins"])?;
                let arr = fields[0]
                    .1
                    .get("margins")
                    .and_then(Value::as_array)
                    .ok_or_else(|| CanonicalError::new(0, "margins must be array"))?;
                let mut margins = Vec::with_capacity(arr.len());
                for item in arr {
                    margins.push(FlipMargin::from_value(item)?);
                }
                Ok(Self::Indeterminate { margins })
            }
            _ => Err(CanonicalError::new(0, "unknown ContrastVerdict variant")),
        }
    }
}

/// §15.4 / §15.7 flip quantity selector (`regime flip --quantity age-gross|mortality-k|response-band`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FlipQuantity {
    AgeGross,
    MortalityK,
    ResponseBand,
}

impl FlipQuantity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AgeGross => "AgeGross",
            Self::MortalityK => "MortalityK",
            Self::ResponseBand => "ResponseBand",
        }
    }

    pub const fn cli_name(self) -> &'static str {
        match self {
            Self::AgeGross => "age-gross",
            Self::MortalityK => "mortality-k",
            Self::ResponseBand => "response-band",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "AgeGross" | "age-gross" => Some(Self::AgeGross),
            "MortalityK" | "mortality-k" => Some(Self::MortalityK),
            "ResponseBand" | "response-band" => Some(Self::ResponseBand),
            _ => None,
        }
    }
}

impl Canonical for FlipQuantity {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown FlipQuantity"))
    }
}

/// §15.4 flip threshold record referencing a value claim and basis digest (`BD-184`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlipThreshold {
    pub quantity: FlipQuantity,
    pub value: ClaimRef,
    pub basis: Digest32,
}

impl Canonical for FlipThreshold {
    fn to_value(&self) -> Value {
        obj([
            ("basis", self.basis.to_value()),
            ("quantity", self.quantity.to_value()),
            ("value", encode_claim_ref(self.value)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["basis", "quantity", "value"])?;
        Ok(Self {
            quantity: read_field(value, "quantity")?,
            value: decode_claim_ref(value.get("value").expect("checked"))?,
            basis: read_field(value, "basis")?,
        })
    }
}

/// §15.4 paired regime comparison inheriting K1 `RegimeContrast` certification (`BD-184`,
/// `INV-REG-7`, `ADR-REG-03`, `ADR-REG-06`, `B3D-WP-05a-92`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegimeComparison {
    pub a: RegimeId,
    pub b: RegimeId,
    pub contrast: RegimeContrastRef,
    pub cash_delta: ClaimRef,
    pub robustness: Option<Digest32>,
    pub flips: Vec<FlipThreshold>,
    pub verdict: ContrastVerdict,
}

impl RegimeComparison {
    /// Encode to canonical P-8 JSON bytes.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value()).map_err(|_| ref_218("regime.compare.encode"))
    }

    /// Decode and verify canonical P-8 JSON bytes.
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref_218("regime.compare.decode"))?;
        let cmp = Self::from_value(&val).map_err(|_| ref_218("regime.compare.schema"))?;
        if cmp.to_p8_bytes()?.as_slice() != bytes {
            return Err(ref_218("regime.compare.noncanonical"));
        }
        Ok(cmp)
    }

    /// Domain-separated BLAKE3 digest of this comparison.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(
            REGIME_COMPARISON_DOMAIN,
            &self.to_p8_bytes()?,
        ))
    }
}

impl Canonical for RegimeComparison {
    fn to_value(&self) -> Value {
        obj([
            ("a", self.a.to_value()),
            ("b", self.b.to_value()),
            ("cash_delta", encode_claim_ref(self.cash_delta)),
            ("contrast", self.contrast.to_value()),
            ("flips", self.flips.to_value()),
            ("robustness", self.robustness.to_value()),
            ("verdict", self.verdict.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "a",
                "b",
                "cash_delta",
                "contrast",
                "flips",
                "robustness",
                "verdict",
            ],
        )?;
        let flips_arr = value
            .get("flips")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "RegimeComparison.flips must be array"))?;
        let mut flips = Vec::with_capacity(flips_arr.len());
        for item in flips_arr {
            flips.push(FlipThreshold::from_value(item)?);
        }
        Ok(Self {
            a: read_field(value, "a")?,
            b: read_field(value, "b")?,
            contrast: read_field(value, "contrast")?,
            cash_delta: decode_claim_ref(value.get("cash_delta").expect("checked"))?,
            robustness: read_field(value, "robustness")?,
            flips,
            verdict: read_field(value, "verdict")?,
        })
    }
}

/// Bind each `BD-885` K1 [`ContrastFlip`] to `decision: Digest32`, copying `margin` (scale 14
/// `TowardZero` `ExactQty`, unit `MeasUnit(21)`) and `bound` (`FlipBound` with §14.4
/// `DocRef::ReferenceOnly`) **unchanged** (`B3D-WP-05b-17`).
pub fn bind_flip_margins(decision: Digest32, flips: &[ContrastFlip]) -> Vec<FlipMargin> {
    flips
        .iter()
        .map(|cf| FlipMargin::new(decision, cf.margin, cf.bound.clone()))
        .collect()
}

/// Derive the §15.4 [`ContrastVerdict`] strictly inheriting K1 [`RegimeContrast::certified`]
/// (`INV-REG-7`).
///
/// Guarantees:
/// - If `!contrast.certified`, ALWAYS returns `ContrastVerdict::Indeterminate` carrying the exact
///   K1 `flip_margin`s bound to `decision` — certification is NEVER upgraded downstream.
/// - If `sign` is `None` or `Some(Sign::Zero)`, returns `Indeterminate`.
/// - If an optional §7.4 `RobustnessOutcome` is supplied and is `Indeterminate` (or certifies the
///   opposite sign to `sign`), returns `Indeterminate`.
pub fn inherit_verdict(
    contrast: &RegimeContrast,
    sign: Option<Sign>,
    decision: Digest32,
    robustness: Option<&RobustnessOutcome>,
) -> ContrastVerdict {
    let margins = || bind_flip_margins(decision, &contrast.flip_margin);
    if !contrast.certified {
        return ContrastVerdict::Indeterminate { margins: margins() };
    }
    let Some(s) = sign.filter(|&s| s != Sign::Zero) else {
        return ContrastVerdict::Indeterminate { margins: margins() };
    };
    if let Some(rob) = robustness {
        match rob {
            RobustnessOutcome::Certified { preferred, .. } => {
                // Contrast delta is B - A (`sign == Positive` means B > A, i.e. Preferred::B;
                // `sign == Negative` means A > B, i.e. Preferred::A).
                let rob_sign = match preferred {
                    Preferred::B => Sign::Positive,
                    Preferred::A => Sign::Negative,
                };
                if rob_sign != s {
                    return ContrastVerdict::Indeterminate { margins: margins() };
                }
            }
            RobustnessOutcome::Indeterminate { .. } => {
                return ContrastVerdict::Indeterminate { margins: margins() };
            }
        }
    }
    ContrastVerdict::Certified { sign: s }
}

/// Construct a [`RegimeComparison`] inheriting `contrast` (`B3D-WP-05a-92`, `INV-REG-7`,
/// `ADR-REG-03`).
///
/// Copies `contrast.contrast_ref()?` (`derive_key("FMT-BELIEF-1/contrast")`) verbatim, attaches
/// `certificate.digest()?` (`FMT-ROBUST-1`) when `robustness` is `Some(RobustnessOutcome::Certified)`,
/// and enforces strict `INV-REG-7` verdict inheritance.
pub fn build_regime_comparison(
    decision: Digest32,
    contrast: &RegimeContrast,
    sign: Option<Sign>,
    cash_delta: ClaimRef,
    flips: Vec<FlipThreshold>,
    robustness: Option<&RobustnessOutcome>,
) -> Result<RegimeComparison, Refusal> {
    let contrast_ref = contrast.contrast_ref()?;
    let robustness_digest = match robustness {
        Some(RobustnessOutcome::Certified { certificate, .. }) => Some(certificate.digest()?),
        Some(RobustnessOutcome::Indeterminate { .. }) | None => None,
    };
    let verdict = inherit_verdict(contrast, sign, decision, robustness);
    Ok(RegimeComparison {
        a: contrast.a,
        b: contrast.b,
        contrast: contrast_ref,
        cash_delta,
        robustness: robustness_digest,
        flips,
        verdict,
    })
}

/// Execute K1 `fforest_growth::inventory::contrast::regime_contrast` — passing `req.evaluator`
/// (`Option<&dyn ContrastEvaluator<V>>`) through unchanged without naming any concrete §20 type
/// (`B3D-WP-05a-91`, `ADR-REG-06`) — and wrap the result into a [`RegimeComparison`].
pub fn compare_regimes_via_growth<V>(
    ctl: &KernelCtl<'_>,
    req: &GrowthContrastRequest<'_, V>,
    decision: Digest32,
    sign: Option<Sign>,
    cash_delta: ClaimRef,
    flips: Vec<FlipThreshold>,
    robustness: Option<&RobustnessOutcome>,
) -> Result<(RegimeContrast, RegimeComparison), Refusal> {
    let contrast = regime_contrast(ctl, req)?;
    let comparison =
        build_regime_comparison(decision, &contrast, sign, cash_delta, flips, robustness)?;
    Ok((contrast, comparison))
}

/// Full-domain joint sensitivity sign enclosure check (`ADR-GROW-04 (4)`, FS-14A foil guard).
///
/// Delegates to K1 `fforest_growth::inventory::contrast::rule4_enclosure`, refusing endpoint-only
/// sign certification whenever an interior point flips sign, hits zero, is non-monotone, or goes
/// out of box (such as the planted FS-14A quadratic foil `f(x) = (x - 0.5)^2 - 0.1` on `[0, 1]`).
pub fn check_full_domain_sign_enclosure<F>(
    bands: &[TreatmentKind],
    eval: &mut F,
) -> Result<Rule4Outcome, Refusal>
where
    F: FnMut(&[(TreatmentKind, Ratio)]) -> Result<Rule4Point, Refusal>,
{
    rule4_enclosure(bands, eval)
}

/// Input for [`flip_age_gross`] (§15.1 closed form vs §20 repricing; `ADR-REG-06`).
///
/// `regime` holds no discount factor or LEV function: when continuation is fixed and cash lines
/// are unchanged, the caller supplies the exact §20 `continuation_lev` and `flip_age_gross`
/// evaluates the §15.1 closed form `(1 + r) * current_gross + annual_carry + r * continuation_lev`
/// in exact `WideFrac` arithmetic; whenever cash lines change, the caller passes
/// [`Self::RepriceThroughValue`] to reprice through §20.
pub enum AgeGrossInput<'a> {
    FixedContinuation {
        current_gross: &'a WideFrac,
        annual_carry: &'a WideFrac,
        real_rate: &'a WideFrac,
        continuation_lev: &'a WideFrac,
    },
    RepriceThroughValue {
        reprice: &'a dyn Fn() -> Result<WideFrac, Refusal>,
    },
}

/// Exact rational `AgeGross` flip threshold together with its HalfEven cent display value and
/// canonical [`FlipThreshold`] record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgeGrossFlip {
    pub exact: WideFrac,
    pub cents_half_even: i128,
    pub used_closed_form: bool,
    pub threshold: FlipThreshold,
}

/// Round an exact rational dollar amount to exact cents (`i128`, scale 2) using `HalfEven`
/// (banker's rounding) strictly at display/settlement.
pub fn round_wide_frac_cents_half_even(value: &WideFrac) -> Result<i128, Refusal> {
    let mut work = WorkBudget::new(1_000_000).map_err(|e| e.refusal())?;
    let neg = value.is_negative();
    let abs_val = value.abs();
    let hundred = WideInt::from_i128(100);
    let num100 = abs_val
        .numerator()
        .mul(&hundred, &mut work)
        .map_err(|e| e.refusal())?;
    let den = abs_val.denominator();
    let (q, rem) = num100.div_rem(den, &mut work).map_err(|e| e.refusal())?;
    let two = WideInt::from_i128(2);
    let two_rem = rem.mul(&two, &mut work).map_err(|e| e.refusal())?;
    let cmp_half = two_rem.cmp(den, &mut work).map_err(|e| e.refusal())?;
    let mut q_i128 = q.to_i128().map_err(|e| e.refusal())?;
    let round_up = match cmp_half {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => q_i128 % 2 != 0,
    };
    if round_up {
        q_i128 = q_i128
            .checked_add(1)
            .ok_or_else(|| ref_218("regime.compare.cents_overflow"))?;
    }
    if neg {
        q_i128 = q_i128
            .checked_neg()
            .ok_or_else(|| ref_218("regime.compare.cents_neg_overflow"))?;
    }
    Ok(q_i128)
}

/// Compute the `AgeGross` flip threshold (`BD-184`, §15.1, `ADR-REG-06`).
pub fn flip_age_gross(
    input: AgeGrossInput<'_>,
    value_claim: ClaimRef,
    basis_context: Digest32,
) -> Result<AgeGrossFlip, Refusal> {
    let mut work = WorkBudget::new(1_000_000).map_err(|e| e.refusal())?;
    let (exact, used_closed_form) = match input {
        AgeGrossInput::FixedContinuation {
            current_gross,
            annual_carry,
            real_rate,
            continuation_lev,
        } => {
            // Exact §15.1 closed form: (1 + r) * G + carry + r * LEV.
            let one = WideFrac::integer(1);
            let d = one.add(real_rate, &mut work).map_err(|e| e.refusal())?;
            let term1 = d.mul(current_gross, &mut work).map_err(|e| e.refusal())?;
            let term2 = term1
                .add(annual_carry, &mut work)
                .map_err(|e| e.refusal())?;
            let r_lev = real_rate
                .mul(continuation_lev, &mut work)
                .map_err(|e| e.refusal())?;
            let total = term2.add(&r_lev, &mut work).map_err(|e| e.refusal())?;
            (total, true)
        }
        AgeGrossInput::RepriceThroughValue { reprice } => (reprice()?, false),
    };
    let cents_half_even = round_wide_frac_cents_half_even(&exact)?;
    let basis_doc = obj([
        ("cents_half_even", Value::Int(cents_half_even)),
        ("closed_form", Value::Bool(used_closed_form)),
        ("context", basis_context.to_value()),
        ("quantity", FlipQuantity::AgeGross.to_value()),
    ]);
    let basis_bytes =
        canonical::encode(&basis_doc).map_err(|_| ref_218("regime.compare.flip_basis_encode"))?;
    let basis = Digest32::derive(FLIP_THRESHOLD_BASIS_DOMAIN, &basis_bytes);
    Ok(AgeGrossFlip {
        exact,
        cents_half_even,
        used_closed_form,
        threshold: FlipThreshold {
            quantity: FlipQuantity::AgeGross,
            value: value_claim,
            basis,
        },
    })
}

/// K1 `ContrastFlip` copied directly into a §15.4 [`FlipThreshold`] without re-bisection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopiedK1Flip {
    pub flip: ContrastFlip,
    pub threshold: FlipThreshold,
}

fn copy_k1_flip(
    contrast: &RegimeContrast,
    axis: FlipAxis,
    quantity: FlipQuantity,
    value_claim: ClaimRef,
) -> Result<CopiedK1Flip, Refusal> {
    let cf = contrast
        .flip_margin
        .iter()
        .find(|f| f.axis == axis)
        .ok_or_else(|| ref_218("regime.compare.missing_k1_flip_axis"))?
        .clone();
    let contrast_ref = contrast.contrast_ref()?;
    let basis_doc = obj([
        ("contrast", contrast_ref.to_value()),
        ("k1_flip", cf.to_value()),
        ("quantity", quantity.to_value()),
    ]);
    let basis_bytes =
        canonical::encode(&basis_doc).map_err(|_| ref_218("regime.compare.k1_flip_basis"))?;
    let basis = Digest32::derive(FLIP_THRESHOLD_BASIS_DOMAIN, &basis_bytes);
    Ok(CopiedK1Flip {
        flip: cf,
        threshold: FlipThreshold {
            quantity,
            value: value_claim,
            basis,
        },
    })
}

/// Copy K1 `FlipAxis::MortalityScale` directly from `contrast.flip_margin` into
/// `FlipQuantity::MortalityK` — NEVER re-bisected (`BD-184`).
pub fn flip_mortality_k(
    contrast: &RegimeContrast,
    value_claim: ClaimRef,
) -> Result<CopiedK1Flip, Refusal> {
    copy_k1_flip(
        contrast,
        FlipAxis::MortalityScale,
        FlipQuantity::MortalityK,
        value_claim,
    )
}

/// Copy K1 `FlipAxis::ResponseEdge` directly from `contrast.flip_margin` into
/// `FlipQuantity::ResponseBand` — NEVER re-bisected (`BD-184`).
pub fn flip_response_band(
    contrast: &RegimeContrast,
    value_claim: ClaimRef,
) -> Result<CopiedK1Flip, Refusal> {
    copy_k1_flip(
        contrast,
        FlipAxis::ResponseEdge,
        FlipQuantity::ResponseBand,
        value_claim,
    )
}

/// Lightweight in-memory `LandbaseView` carrying one stand's already-checked footprint so
/// [`CompiledRegimeArm`] shares `BD-181`'s exact `compile_one_column_with_override` loop.
struct SingleFootprintLandbase {
    id: LandbaseId,
    manifest: LandbaseManifest,
    stand: StandId,
    footprint: Option<FootprintRef>,
}

impl SingleFootprintLandbase {
    fn new(id: LandbaseId, stand: StandId, footprint: Option<FootprintRef>) -> Self {
        Self {
            id,
            manifest: LandbaseManifest {
                crs: CrsCode("EPSG:5070".into()),
                vertical_ref: VerticalRef {
                    datum: "NAVD88".into(),
                    units: "m".into(),
                    epoch: None,
                },
                metric: LocalMetricSpec {
                    max_scale_anisotropy_ppm: 500,
                    max_tile_convergence_var_ddeg: 10,
                    slope_err_permille: 5,
                },
                cell_m: 30,
                tile_cells: 1024,
                terrain_subgrid_m: None,
                convergence: Vec::new(),
                inputs: Vec::new(),
                producer: Producer::FforestGeo {
                    version: "0.1.0".into(),
                },
                grid_origin_mm: [0, 0],
                transforms: Vec::new(),
                tolerances: [10, 10, 100, 100],
                horizon_start: ForestTime::EPOCH,
            },
            stand,
            footprint,
        }
    }
}

impl LandbaseView for SingleFootprintLandbase {
    fn landbase_id(&self) -> LandbaseId {
        self.id
    }
    fn manifest(&self) -> &LandbaseManifest {
        &self.manifest
    }
    fn knownness(&self, u: UnitRef) -> Knownness {
        Knownness::absent(u)
    }
    fn coverage(&self, _u: UnitRef) -> Known<Vec<Coverage>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn atoms(&self, _c: CellId) -> Known<Vec<CoverageAtom>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn area_gis(&self, _u: UnitRef) -> Known<AreaGis> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn footprint_atoms(&self, _f: &FootprintRef) -> Known<Vec<(CellId, u16, u32)>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn resolve_support(&self, _s: &SpatialSupport) -> Result<Vec<(CellId, u16, u32)>, Refusal> {
        Err(ref_218("regime.compare.arm.resolve_support"))
    }
    fn cell_terrain(&self, _c: CellId) -> Known<CellTerrain> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn unit_terrain(&self, _u: UnitRef) -> Known<UnitTerrain> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn terrain_class(
        &self,
        _u: UnitRef,
        _w: &WorldKind,
        _t: Option<&TerrainThresholds>,
    ) -> Known<TerrainRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn stand_site(&self, _s: StandId) -> Known<StandSite> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn harvest_unit(&self, _id: UnitId) -> Known<HarvestUnit> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn harvest_unit_class(
        &self,
        _id: UnitId,
        _w: &WorldKind,
        _t: Option<&TerrainThresholds>,
    ) -> Known<TerrainRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn stand_footprint(&self, s: StandId) -> Known<FootprintRef> {
        if s == self.stand
            && let Some(fp) = self.footprint
        {
            Known::Is(fp)
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
    }
    fn fvs_sn_eco_unit(
        &self,
        _s: StandId,
        _x: &EcoCrosswalk,
        _w: &WorldKind,
    ) -> Known<(FvsSnEcoUnit, EvidenceClass)> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn adjacency(&self, _u: UnitRef) -> Known<Vec<Adjacency>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn face_incidence(&self, _f: FaceId) -> Known<Vec<FaceIncidence>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn openings(&self, _u: UnitRef) -> Known<Vec<OpeningRecord>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn external_openings(&self) -> Known<Vec<ExternalOpening>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn market_attach(&self, _n: MarketNodeId) -> Known<MarketAttach> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
    fn route(&self, _from: UnitId, _to: MarketNodeId, _month: u8) -> Known<RouteRead> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
}

/// Configuration for constructing a [`CompiledRegimeArm`] (`B3D-WP-05a-86`).
#[derive(Clone, Debug)]
pub struct CompiledRegimeArmConfig {
    pub spec: RegimeSpec,
    pub receipt: LegalityReceipt,
    pub edition: SyntheticEdition,
    pub editions: SimEditionTable,
    pub world: WorldKind,
    pub landbase_id: LandbaseId,
    pub stand_input: StandCompileInput,
    pub stand_footprint: Option<FootprintRef>,
    pub calendar: GrowthCalendar,
    pub start_year: i32,
    pub horizon_years: u16,
    pub active_member: MemberId,
    pub supports_counterfactual_covariates: bool,
    pub member_validity: GrowthValidity,
    pub growth_rates: AnnualGrowthRates,
    pub cards: CardSet,
    pub survival: SurvivalTable,
}

/// K2 implementer of `fforest_growth::inventory::contrast::ContrastArm` for a `BD-181` compiled
/// regime (`BD-184`, `B3D-WP-05a-86`).
///
/// Steps the regime's triggered actions for one draw identically to `BD-181`'s `compile` under the
/// passed `StepOverride`, returning exact `StepWitness`es, per-period `in_box`/`partial_cycle`
/// flags, and the draw's `ProductEnvelopeRef`.
#[derive(Clone, Debug)]
pub struct CompiledRegimeArm {
    cfg: CompiledRegimeArmConfig,
    applied_treatments: Vec<TreatmentKind>,
}

impl CompiledRegimeArm {
    /// Validate spec/receipt/edition binding and construct a [`CompiledRegimeArm`].
    pub fn new(cfg: CompiledRegimeArmConfig) -> Result<Self, Refusal> {
        if cfg.receipt.spec != cfg.spec.id || cfg.receipt.edition != cfg.spec.edition {
            return Err(ref_218("regime.compare.arm.receipt_mismatch"));
        }
        if cfg.spec.recomputed_id()? != cfg.spec.id {
            return Err(ref_218("regime.compare.arm.spec_id_mismatch"));
        }
        if cfg.edition.id != cfg.spec.edition {
            return Err(ref_218("regime.compare.arm.edition_mismatch"));
        }
        if cfg.stand_input.belief.stand != cfg.stand_input.stand {
            return Err(ref_218("regime.compare.arm.belief_stand_mismatch"));
        }
        let mut seen = BTreeSet::new();
        let mut applied_treatments = Vec::new();
        for (_, action) in &cfg.spec.steps {
            if let Some(tk) = action_treatment_kind(action)
                && let Some(pos) = FluxAxis::ALL
                    .iter()
                    .position(|ax| *ax == FluxAxis::Response(tk))
                && seen.insert(pos)
            {
                applied_treatments.push(tk);
            }
        }
        Ok(Self {
            cfg,
            applied_treatments,
        })
    }

    pub fn class_key(&self) -> &str {
        &self.cfg.stand_input.class_key
    }

    pub fn spec(&self) -> &RegimeSpec {
        &self.cfg.spec
    }
}

impl ContrastArm for CompiledRegimeArm {
    fn regime(&self) -> RegimeId {
        self.cfg.spec.id
    }

    fn applied_treatments(&self) -> &[TreatmentKind] {
        &self.applied_treatments
    }

    fn run(&self, ctl: &KernelCtl<'_>, step: &ArmStepContext<'_>) -> Result<ArmRun, StepRefusal> {
        let _ = ctl;
        let lb = SingleFootprintLandbase::new(
            self.cfg.landbase_id,
            self.cfg.stand_input.stand.clone(),
            self.cfg.stand_footprint,
        );
        let rs = [step.draw.r];
        let ctx = CompileContext {
            world: self.cfg.world.clone(),
            landbase_id: self.cfg.landbase_id,
            landbase: &lb,
            calendar: self.cfg.calendar.clone(),
            start_year: self.cfg.start_year,
            horizon_years: self.cfg.horizon_years,
            realizations: &rs,
            active_member: self.cfg.active_member.clone(),
            supports_counterfactual_covariates: self.cfg.supports_counterfactual_covariates,
            member_validity: &self.cfg.member_validity,
            growth_rates: self.cfg.growth_rates,
            editions: &self.cfg.editions,
            cards: &self.cfg.cards,
            survival: &self.cfg.survival,
        };
        let col = compile_one_column_with_override(
            &self.cfg.spec,
            &self.cfg.receipt,
            &self.cfg.edition,
            &self.cfg.stand_input,
            step.draw.r,
            &ctx,
            step.ov,
        )
        .map_err(|err| match err.code() {
            REF_700 => StepRefusal::OutsideValidity {
                axis: FluxAxis::DiameterGrowth,
                member: self.cfg.active_member.clone(),
            },
            REF_702 => StepRefusal::PartialCycleUnsupported {
                member: self.cfg.active_member.clone(),
            },
            _ => StepRefusal::GrowthStepResidual(f64::NAN),
        })?;
        Ok(ArmRun::new(
            col.step_witnesses,
            col.step_in_box,
            col.step_partial_cycle,
            col.envelope,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regime::compile::{StandBeliefRef, compile_regime_columns};
    use crate::regime::legality::{self, SIM_EDITION_DEFAULT};
    use crate::regime::types::{
        Action, AgeWindow, RegenMethod, RegimeCurrency, ThinKind, ThinTarget, Trigger, WastePolicy,
    };
    use fforest_claim::claim::CalibrationFlag;
    use fforest_claim::claim::interval::{IntervalMetadata, IntervalScope};
    use fforest_claim::claim::support::{Support, TemporalSupport};
    use fforest_claim::robust::{
        AffineTerm, AffineTotal, ContrastRequest as RobustContrastRequest, ExactBoxInterval,
        JointBoxDomain, bound_contrast, normalize_contrast,
    };
    use fforest_core::data_contract::{DbhProtocol, EcoUnitCode, SpeciesCode};
    use fforest_core::ids::{
        CardRef, CorpusId, EvaluatorId, FamilyDigest, FootprintGranularity, HostId, ParamVecRef,
        ProductEnvelopeRef, RealizationIdx, RealizationSetId, RegionId, SourceRef, SpecHash,
        SupportRef, TruthCommitment, WorldId,
    };
    use fforest_core::kernelctl::{DeterminismClass, NeverCancel, WorkBudget as KtlWorkBudget};
    use fforest_core::money::{RoundingInput, RoundingRecord, RoundingRule};
    use fforest_core::rand;
    use fforest_core::time::{DayOfYear, TimeInterval};
    use fforest_core::units::{
        BasisSet, ExactQty, FlipBound, Interval, MeasUnit, NotStated, RuleEditionId,
    };
    use fforest_growth::cards::{
        CardLineage, ClimateClassSet, InteractionRule, RegimeClassSet, ReleaseSupport,
        ResponseCard, ResponseCardEnvelope, ResponseForm, ResponseTarget, UNIT_DIMENSIONLESS,
    };
    use fforest_growth::families::{
        AxisMember, AxisSelection, CoherenceMode, DataLineage, FormLineage, StepOverride,
        ValidityReport as GrowthValidityReport, WorldDraw,
    };
    use fforest_growth::inventory::RealizationSet;
    use fforest_growth::inventory::contrast::{
        ContrastCurrency, ContrastEvaluator, FluxDecomposition, PhysicalCurrency,
    };
    use fforest_growth::inventory::contrast_flip::{
        FLIP_SCALE, UNIT_DIMENSIONLESS as FLIP_UNIT_DIM, exact_flip_ceiling, flip_grid_source,
        quantize_flip_margin,
    };
    use fforest_growth::regen::{PlantingEvidence, SurvivalRow, record_id_for};
    use fforest_growth::state::{
        ObsBiasDraw, PackedOrigin, ProductVec, SiteDraw, StandMeta, StepWitness, StockClass,
        TreatmentHistory, TreeListKey, TreeOrigin, TreeRecord, Variant, WorldTreeSlab,
    };
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

    const TEST_CLASS: &str = "loblolly|si60-80|age0-35|planted";
    const TEST_CLIMATE: &str = "gulf-coastal-plain";
    const TEST_MEMBER_A: &str = "m-fvs-sn-v1";
    const TEST_MEMBER_B: &str = "m-fia-refit-v1";

    fn d32(tag: &str) -> Digest32 {
        Digest32::derive("test/bd184", tag.as_bytes())
    }

    fn claim_ref(tag: &str) -> ClaimRef {
        ClaimRef {
            id: ClaimId(d32(tag)),
            assessment: None,
        }
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(d32("world")),
            truth: TruthCommitment::new(
                FamilyDigest(d32("family")),
                d32("truth"),
                Vec::new(),
                HostId::new("sim-bd184").unwrap(),
            )
            .unwrap(),
        }
    }

    fn test_calendar() -> GrowthCalendar {
        GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("gulf-south-utc").unwrap(),
        )
        .unwrap()
    }

    fn test_footprint(lb: LandbaseId, tag: &str) -> FootprintRef {
        FootprintRef {
            landbase: lb,
            atoms: Digest32::derive("test/bd184/fp-atoms", tag.as_bytes()),
            granularity: FootprintGranularity::ExactFaces {
                faces: Digest32::derive("test/bd184/fp-faces", tag.as_bytes()),
            },
        }
    }

    fn test_validity(age_lo: f64, age_hi: f64) -> GrowthValidity {
        let mut climate = BTreeSet::new();
        climate.insert(TEST_CLIMATE.to_owned());
        let release_bins: Vec<(i32, i32)> = (0..=200).map(|d_ba| (d_ba, 0)).collect();
        GrowthValidity {
            site_index: Interval::new(60.0, 80.0).unwrap(),
            age_y: Interval::new(age_lo, age_hi).unwrap(),
            dbh_in_max: 28.0,
            ba_ft2_ac: Interval::new(0.0, 260.0).unwrap(),
            sdi_max: 500.0,
            release: ReleaseSupport::new(release_bins, d32("release")).unwrap(),
            regimes: RegimeClassSet([TEST_CLASS.to_owned()].into_iter().collect()),
            climate: ClimateClassSet(climate),
            support: SupportRef(d32("support")),
        }
    }

    fn test_cards() -> CardSet {
        let member = MemberId::new(TEST_MEMBER_A).unwrap();
        let card = ResponseCard::new(
            TreatmentKind::Thin,
            ResponseTarget::ResidualOverReference { ref_model: member },
            None,
            InteractionRule::AdditiveBand,
            ResponseForm::DdsMultiplierPath(vec![(0, 1.15), (5, 1.0)]),
            Interval::new(1.05, 1.25).unwrap(),
            6,
            None,
            test_validity(10.0, 25.0),
            SourceRef(d32("card-src")),
            EvidenceClass::Assumed,
            None,
        )
        .unwrap();
        let entry = ResponseCardEnvelope::new(card, CardLineage::Assumed, Vec::new())
            .unwrap()
            .into_entry()
            .unwrap();
        CardSet::new(vec![entry]).unwrap()
    }

    fn test_survival() -> SurvivalTable {
        SurvivalTable::new(
            PlantingEvidence {
                source: d32("surv"),
                class: EvidenceClass::Assumed,
            },
            vec![],
            vec![SurvivalRow {
                group: "131".into(),
                site_prep: "None".into(),
                stock: None,
                first_year_survival: 0.90,
                stock_dbh_in: 0.6,
                stock_ht_ft: 3.5,
                stock_cr_pct: 75,
            }],
        )
        .unwrap()
    }

    fn make_spec(steps: Vec<(Trigger, Action)>) -> RegimeSpec {
        RegimeSpec::new(
            steps,
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Physical(PhysicalCurrency::Cubic),
            d32("continuation"),
        )
        .unwrap()
    }

    fn sample_contrast_flip(axis: FlipAxis, diff: Ratio, edge: Ratio, x0: Ratio) -> ContrastFlip {
        let (margin, _) = quantize_flip_margin(diff).unwrap();
        let ceiling = exact_flip_ceiling(edge, x0).unwrap();
        ContrastFlip {
            axis,
            margin,
            bound: FlipBound::Bounded {
                ceiling,
                source: flip_grid_source(),
            },
            p: NotStated,
        }
    }

    fn make_contrast(certified: bool, flips: Vec<ContrastFlip>) -> RegimeContrast {
        let a = RegimeId(d32("reg-a"));
        let b = RegimeId(d32("reg-b"));
        let zero_qty = ExactQty::new(0, 0, MeasUnit(1));
        RegimeContrast {
            a,
            b,
            currency: ContrastCurrency::Physical(PhysicalCurrency::Cubic),
            by_r: d32("by-r"),
            sign_mass: if certified { 0.95 } else { 0.55 },
            flux: FluxDecomposition {
                shares: Vec::new(),
                total_abs_flux: 0.0,
            },
            mechanism_axes: vec![FluxAxis::BackgroundMortality],
            forms_spanned: vec![
                FormLineage::FvsLift {
                    variant: Variant("SN".into()),
                },
                FormLineage::ProcessPhysiology,
            ],
            data_spanned: vec![DataLineage::OwnerPlots {
                set: CorpusId(d32("owner-plots-1")),
            }],
            data_overlap: Known::Is(Ratio::ZERO),
            calibration: CalibrationFlag::Uncalibrated,
            h_cal_y: 25,
            validity: GrowthValidityReport {
                out: Vec::new(),
                out_share: Ratio::ZERO,
            },
            out_of_box_value: zero_qty,
            out_of_box_rounding: RoundingRecord {
                site: fforest_core::ids::RoundingSiteId::new("growth.contrast.oob").unwrap(),
                rule: RoundingRule::HalfEven,
                scale: 0,
                input: RoundingInput::Exact(zero_qty),
                output: zero_qty,
            },
            excluded_mass: Ratio::ZERO,
            detectors: Vec::new(),
            flip_margin: flips,
            certified,
            convergence: None,
        }
    }

    fn make_affine_term(dep_tag: &str, coef: Ratio) -> AffineTerm {
        let world = sim_world();
        let t0 = ForestTime::EPOCH;
        let t1 = ForestTime::from_micros(86_400_000_000);
        AffineTerm {
            dep: d32(dep_tag),
            claim_id: ClaimId(d32(dep_tag)),
            realization: d32("real-0"),
            coef,
            unit: UNIT_DIMENSIONLESS,
            bases: BasisSet::new(),
            world,
            support: Support {
                landbase: None,
                space: SpatialSupport::NonSpatial,
                time: TemporalSupport::Atemporal,
                cluster: None,
            },
            timing: TimeInterval::new(t0, t1).unwrap(),
            expression_id: d32("expr-id"),
        }
    }

    fn test_interval_meta() -> IntervalMetadata {
        let t0 = ForestTime::EPOCH;
        let t1 = ForestTime::from_micros(86_400_000_000);
        IntervalMetadata {
            target: d32("target"),
            population: d32("pop"),
            horizon: TimeInterval::new(t0, t1).unwrap(),
            conditioning: d32("cond"),
            method: d32("method"),
            scope: IntervalScope::Marginal,
        }
    }

    /// Helper computing exact §15.1 KA-1a/KA-1b LEV(28) in `WideFrac` ONLY inside tests (acting as
    /// the external §20 caller supplying `continuation_lev` into K2 `regime::compare`).
    fn test_value_layer_ka_lev_with_carry(thin_at_15: i128) -> WideFrac {
        let mut w = WorkBudget::new(1_000_000).unwrap();
        let d = WideFrac::from_ratio(Ratio::new(21, 20).unwrap());
        let d28 = d.pow(28, &mut w).unwrap();
        let d13 = d.pow(13, &mut w).unwrap();
        let g28 = WideFrac::integer(2150);
        let thin_fv = WideFrac::integer(thin_at_15).mul(&d13, &mut w).unwrap();
        let replant_fv = WideFrac::integer(300).mul(&d28, &mut w).unwrap();
        let num = g28
            .add(&thin_fv, &mut w)
            .unwrap()
            .sub(&replant_fv, &mut w)
            .unwrap();
        let den = d28.sub(&WideFrac::integer(1), &mut w).unwrap();
        let lev_no_carry = num.div(&den, &mut w).unwrap();
        // With $35/ac end-year carry at 5% real: subtract 35 / 0.05 = 700.
        lev_no_carry.sub(&WideFrac::integer(700), &mut w).unwrap()
    }

    #[test]
    fn comparison_inherits_certification() {
        let decision = d32("dec-cert");
        let cert_contrast = make_contrast(true, Vec::new());
        let cmp_cert = build_regime_comparison(
            decision,
            &cert_contrast,
            Some(Sign::Positive),
            claim_ref("cash-delta"),
            Vec::new(),
            None,
        )
        .unwrap();
        assert_eq!(
            cmp_cert.verdict,
            ContrastVerdict::Certified {
                sign: Sign::Positive
            }
        );
        // Canonical P-8 round-trip preserves comparison byte-for-byte.
        let bytes = cmp_cert.to_p8_bytes().unwrap();
        assert_eq!(RegimeComparison::from_p8_bytes(&bytes).unwrap(), cmp_cert);

        // Uncertified contrast is NEVER upgraded even when Positive sign is supplied.
        let k1_flip = sample_contrast_flip(
            FlipAxis::MortalityScale,
            Ratio::new(-548, 1000).unwrap(),
            Ratio::new(1, 10).unwrap(),
            Ratio::ONE,
        );
        let uncert = make_contrast(false, vec![k1_flip]);
        let cmp_uncert = build_regime_comparison(
            decision,
            &uncert,
            Some(Sign::Positive),
            claim_ref("cash-delta"),
            Vec::new(),
            None,
        )
        .unwrap();
        assert!(matches!(
            cmp_uncert.verdict,
            ContrastVerdict::Indeterminate { ref margins } if margins.len() == 1
        ));
    }

    #[test]
    fn indeterminate_carries_margins() {
        let decision = d32("dec-indet");
        let u = make_affine_term("dep-u", Ratio::ONE);
        let v = make_affine_term("dep-v", Ratio::ONE);

        // 1. Exact symbolic cancellation: (12 + u) vs (10 + u) -> exact constant +2 (no retained dep!).
        let total_a_cancel =
            AffineTotal::new(ExactQty::new(12, 0, UNIT_DIMENSIONLESS), vec![u.clone()]);
        let total_b_cancel =
            AffineTotal::new(ExactQty::new(10, 0, UNIT_DIMENSIONLESS), vec![u.clone()]);
        let norm_cancel = normalize_contrast(&total_a_cancel, &total_b_cancel).unwrap();
        assert!(!norm_cancel.cancelled_roots.is_empty());
        assert!(norm_cancel.expression.terms.is_empty());
        assert_eq!(norm_cancel.expression.constant.mantissa, 2);
        let rob_req = RobustContrastRequest {
            decision,
            a: claim_ref("a-cancel"),
            b: claim_ref("b-cancel"),
            threshold: Ratio::ZERO,
            interval_metadata: test_interval_meta(),
        };
        let empty_domain = JointBoxDomain::new(BTreeMap::new()).unwrap();
        let rob_cancel =
            bound_contrast(&rob_req, &norm_cancel.expression, &empty_domain, true, true).unwrap();
        assert!(matches!(
            rob_cancel,
            RobustnessOutcome::Certified {
                preferred: Preferred::A,
                exact_cancellation: true,
                ..
            }
        ));

        // 2. Numerically equal independent terms NEVER cancel (distinct dep provenance -> 2 retained terms).
        let u_indep = make_affine_term("dep-u-independent", Ratio::ONE);
        let total_b_indep =
            AffineTotal::new(ExactQty::new(10, 0, UNIT_DIMENSIONLESS), vec![u_indep]);
        let norm_indep = normalize_contrast(&total_a_cancel, &total_b_indep).unwrap();
        assert!(norm_indep.cancelled_roots.is_empty());
        assert_eq!(norm_indep.expression.terms.len(), 2);

        // 3. Joint perturbation 3 - 2u - 2v over u, v in [0, 1]:
        //    1D slices (3 - 2u at v=0 -> [1, 3] > 0; 3 - 2v at u=0 -> [1, 3] > 0) stay positive,
        //    yet the joint corner (u=1, v=1) hits 3 - 2 - 2 = -1 < 0 -> Indeterminate!
        let mut u_neg2 = u.clone();
        u_neg2.coef = Ratio::new(-2, 1).unwrap();
        let mut v_neg2 = v.clone();
        v_neg2.coef = Ratio::new(-2, 1).unwrap();
        let total_a_joint = AffineTotal::new(
            ExactQty::new(3, 0, UNIT_DIMENSIONLESS),
            vec![u_neg2, v_neg2],
        );
        let total_b_joint = AffineTotal::new(ExactQty::new(0, 0, UNIT_DIMENSIONLESS), vec![]);
        let norm_joint = normalize_contrast(&total_a_joint, &total_b_joint).unwrap();
        let mut bounds = BTreeMap::new();
        let unit_iv = ExactBoxInterval::new(
            ExactQty::new(0, 0, UNIT_DIMENSIONLESS),
            ExactQty::new(1, 0, UNIT_DIMENSIONLESS),
        )
        .unwrap();
        bounds.insert(u.dep, unit_iv);
        bounds.insert(v.dep, unit_iv);
        let joint_domain = JointBoxDomain::new(bounds).unwrap();
        let rob_joint =
            bound_contrast(&rob_req, &norm_joint.expression, &joint_domain, true, true).unwrap();
        match &rob_joint {
            RobustnessOutcome::Indeterminate {
                enclosure: Some((lo, hi)),
                ..
            } => {
                assert_eq!(*lo, Ratio::new(-1, 1).unwrap());
                assert_eq!(*hi, Ratio::new(3, 1).unwrap());
            }
            other => panic!("expected Indeterminate with enclosure [-1, 3], got {other:?}"),
        }

        // Passing the Indeterminate joint robustness into build_regime_comparison yields
        // Indeterminate with K1 FlipMargins bound to `decision`, even if K1 certified were true.
        let k1_mort = sample_contrast_flip(
            FlipAxis::MortalityScale,
            Ratio::new(-548, 1000).unwrap(),
            Ratio::new(1, 10).unwrap(),
            Ratio::ONE,
        );
        let contrast = make_contrast(false, vec![k1_mort.clone()]);
        let cmp = build_regime_comparison(
            decision,
            &contrast,
            Some(Sign::Negative),
            claim_ref("cash-joint"),
            Vec::new(),
            Some(&rob_joint),
        )
        .unwrap();
        assert!(cmp.robustness.is_none());
        match cmp.verdict {
            ContrastVerdict::Indeterminate { margins } => {
                assert_eq!(margins.len(), 1);
                assert_eq!(margins[0].decision(), decision);
                assert_eq!(margins[0].margin(), k1_mort.margin);
                assert_eq!(margins[0].bound(), &k1_mort.bound);
            }
            ContrastVerdict::Certified { .. } => {
                panic!("Indeterminate contrast + joint corner must never certify")
            }
        }
    }

    #[test]
    fn flip_age_gross_ka1a_2274_18() {
        let lev_ka1a = test_value_layer_ka_lev_with_carry(0);
        let current_gross = WideFrac::integer(2150);
        let annual_carry = WideFrac::integer(35);
        let real_rate = WideFrac::from_ratio(Ratio::new(1, 20).unwrap());
        let res = flip_age_gross(
            AgeGrossInput::FixedContinuation {
                current_gross: &current_gross,
                annual_carry: &annual_carry,
                real_rate: &real_rate,
                continuation_lev: &lev_ka1a,
            },
            claim_ref("ka1a-age29-flip"),
            d32("ka1a-basis"),
        )
        .unwrap();
        assert!(res.used_closed_form);
        assert_eq!(res.cents_half_even, 227_418);
        assert_eq!(res.threshold.quantity, FlipQuantity::AgeGross);
    }

    #[test]
    fn flip_age_gross_ka1b_2279_34() {
        let lev_ka1b = test_value_layer_ka_lev_with_carry(160);
        let current_gross = WideFrac::integer(2150);
        let annual_carry = WideFrac::integer(35);
        let real_rate = WideFrac::from_ratio(Ratio::new(1, 20).unwrap());
        let res = flip_age_gross(
            AgeGrossInput::FixedContinuation {
                current_gross: &current_gross,
                annual_carry: &annual_carry,
                real_rate: &real_rate,
                continuation_lev: &lev_ka1b,
            },
            claim_ref("ka1b-age29-flip"),
            d32("ka1b-basis"),
        )
        .unwrap();
        assert!(res.used_closed_form);
        assert_eq!(res.cents_half_even, 227_934);
        assert_eq!(res.threshold.quantity, FlipQuantity::AgeGross);
    }

    #[test]
    fn flip_age_gross_reprices_when_cash_lines_change() {
        let calls = AtomicUsize::new(0);
        let repricer = || -> Result<WideFrac, Refusal> {
            calls.fetch_add(1, AtomicOrdering::SeqCst);
            Ok(WideFrac::from_ratio(Ratio::new(231_045, 100).unwrap()))
        };
        let res = flip_age_gross(
            AgeGrossInput::RepriceThroughValue { reprice: &repricer },
            claim_ref("changed-cash-flip"),
            d32("changed-cash-basis"),
        )
        .unwrap();
        assert_eq!(calls.load(AtomicOrdering::SeqCst), 1);
        assert!(!res.used_closed_form);
        assert_eq!(res.cents_half_even, 231_045);
    }

    #[test]
    fn flip_mortality_k_copies_k1() {
        let k1 = sample_contrast_flip(
            FlipAxis::MortalityScale,
            Ratio::new(-548, 1000).unwrap(),
            Ratio::new(1, 10).unwrap(),
            Ratio::ONE,
        );
        let contrast = make_contrast(false, vec![k1.clone()]);
        let copied = flip_mortality_k(&contrast, claim_ref("mort-k")).unwrap();
        assert_eq!(copied.flip, k1);
        assert_eq!(copied.threshold.quantity, FlipQuantity::MortalityK);
    }

    #[test]
    fn flip_mortality_k_never_rebisected() {
        // Prove `flip_mortality_k` takes only `&RegimeContrast` (no arm, no model, no bisection
        // callback) and returns the exact K1 `ContrastFlip` verbatim without altering its bits.
        let custom_margin = ExactQty::new(-54_781_234_567_891, FLIP_SCALE, FLIP_UNIT_DIM);
        let k1 = ContrastFlip {
            axis: FlipAxis::MortalityScale,
            margin: custom_margin,
            bound: FlipBound::Bounded {
                ceiling: exact_flip_ceiling(Ratio::new(1, 10).unwrap(), Ratio::ONE).unwrap(),
                source: flip_grid_source(),
            },
            p: NotStated,
        };
        let contrast = make_contrast(false, vec![k1.clone()]);
        let copied = flip_mortality_k(&contrast, claim_ref("mort-k-exact")).unwrap();
        assert_eq!(copied.flip.margin, custom_margin);
        assert_eq!(copied.flip.bound, k1.bound);
    }

    #[test]
    fn flip_response_band_copies_k1() {
        let k1 = sample_contrast_flip(
            FlipAxis::ResponseEdge,
            Ratio::new(1, 4).unwrap(),
            Ratio::ONE,
            Ratio::new(1, 2).unwrap(),
        );
        let contrast = make_contrast(false, vec![k1.clone()]);
        let copied = flip_response_band(&contrast, claim_ref("resp-band")).unwrap();
        assert_eq!(copied.flip, k1);
        assert_eq!(copied.threshold.quantity, FlipQuantity::ResponseBand);
    }

    #[test]
    fn fs14a_foil_refused_sign_certification() {
        // FS-14A planted foil: f(x) = (x - 0.5)^2 - 0.1 on [0, 1].
        // Endpoints f(0) = f(1) = +0.15 > 0, yet interior f(0.5) = -0.10 < 0!
        let foil_outcome = check_full_domain_sign_enclosure(&[TreatmentKind::Thin], &mut |pt| {
            let x = pt[0].1.as_f64();
            let val = (x - 0.5) * (x - 0.5) - 0.1;
            let sign = if val > 0.0 {
                1
            } else if val < 0.0 {
                -1
            } else {
                0
            };
            Ok(Rule4Point {
                sign,
                scalar: Some(val),
                out_of_box: false,
            })
        })
        .unwrap();
        assert!(
            !foil_outcome.passed,
            "FS-14A quadratic foil must be refused sign certification"
        );
        assert!(foil_outcome.any_zero_or_flip);

        // Construct corresponding uncertified contrast and verify verdict stays Indeterminate.
        let contrast = make_contrast(false, Vec::new());
        let cmp = build_regime_comparison(
            d32("dec-fs14a"),
            &contrast,
            Some(Sign::Positive),
            claim_ref("cash-fs14a"),
            Vec::new(),
            None,
        )
        .unwrap();
        assert!(matches!(cmp.verdict, ContrastVerdict::Indeterminate { .. }));

        // Positive ADR-GROW-04 (4) KAT: 1 + u/2 - v/2 on [0, 1]^2 has hull [1/2, 3/2] > 0.
        let pass_outcome = check_full_domain_sign_enclosure(
            &[TreatmentKind::Thin, TreatmentKind::FertilizeNP],
            &mut |pt| {
                let u = pt[0].1.as_f64();
                let v = pt[1].1.as_f64();
                let val = 1.0 + 0.5 * u - 0.5 * v;
                Ok(Rule4Point {
                    sign: if val > 0.0 { 1 } else { -1 },
                    scalar: Some(val),
                    out_of_box: false,
                })
            },
        )
        .unwrap();
        assert!(pass_outcome.passed);
        let (lo, hi) = pass_outcome.hull.unwrap();
        assert!((lo - 0.5).abs() < 1e-12 && (hi - 1.5).abs() < 1e-12);
    }

    #[test]
    fn flip_margin_copies_k1_exactqty_unchanged() {
        let decision = d32("dec-copy");
        let flips = vec![
            sample_contrast_flip(
                FlipAxis::MortalityScale,
                Ratio::new(-548, 1000).unwrap(),
                Ratio::new(1, 10).unwrap(),
                Ratio::ONE,
            ),
            sample_contrast_flip(
                FlipAxis::ResponseEdge,
                Ratio::new(1, 2).unwrap(),
                Ratio::ONE,
                Ratio::new(1, 2).unwrap(),
            ),
        ];
        let margins = bind_flip_margins(decision, &flips);
        assert_eq!(margins.len(), 2);
        for (fm, cf) in margins.iter().zip(flips.iter()) {
            assert_eq!(fm.decision(), decision);
            assert_eq!(fm.margin(), cf.margin);
            assert_eq!(fm.margin().scale, FLIP_SCALE);
            assert_eq!(fm.margin().unit, FLIP_UNIT_DIM);
            assert_eq!(fm.bound(), &cf.bound);
            assert_eq!(
                canonical::to_bytes(&fm.margin()).unwrap(),
                canonical::to_bytes(&cf.margin).unwrap()
            );
            assert_eq!(
                canonical::to_bytes(fm.bound()).unwrap(),
                canonical::to_bytes(&cf.bound).unwrap()
            );
            match fm.bound() {
                FlipBound::Bounded { ceiling, source } => {
                    assert_eq!(ceiling.scale, FLIP_SCALE);
                    assert_eq!(ceiling.unit, FLIP_UNIT_DIM);
                    assert_eq!(source, &flip_grid_source());
                }
                other => panic!("expected Bounded ceiling, got {other:?}"),
            }
        }
    }

    #[test]
    fn compiled_regime_arm_matches_compile() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let stand_id = StandId::new("S-ARM").unwrap();
        let lb_id = LandbaseId(d32("arm-lb"));
        let fp = test_footprint(lb_id, "S-ARM");
        let cal = test_calendar();
        let (_, at0) = (
            cal.year_boundary().in_year(2026),
            ForestTime::from_civil(cal.year_boundary().in_year(2026), 0).unwrap(),
        );
        let key = TreeListKey {
            realization: 0,
            particle: 0,
            stand: stand_id.clone(),
        };
        let slab = WorldTreeSlab::new(vec![(
            key,
            vec![TreeRecord {
                rec_id: record_id_for(2012, 0).unwrap(),
                species: 131,
                origin: PackedOrigin::from_year(TreeOrigin::Planted, 2012).unwrap(),
                dbh_in: 10.5,
                ht_ft: 58.0,
                tpa: 200.0,
                cr_pct: 48,
                defect: 0,
                damage: 0,
            }],
        )])
        .unwrap();
        let meta = StandMeta {
            stand: stand_id.clone(),
            at: at0,
            site: SiteDraw {
                site_index: claim_ref("si"),
                site_index_ft: Known::Is(70.0),
                slope_permille: 20,
                slope_cos_aspect_permille: 1000,
                slope_sin_aspect_permille: 0,
                eco_unit: Known::Is(EcoUnitCode("232F".into())),
                fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".into())),
            },
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            history: TreatmentHistory::default(),
        };
        let stand_in = StandCompileInput {
            stand: stand_id.clone(),
            class_key: TEST_CLASS.to_owned(),
            climate_class: TEST_CLIMATE.to_owned(),
            opening_slab: slab.clone(),
            opening_meta: meta,
            belief: StandBeliefRef {
                stand: stand_id.clone(),
                cut: fforest_core::ids::EvidenceCutId(d32("cut")),
                spec: SpecHash(d32("spec")),
                set: RealizationSetId(d32("rset")),
            },
            observations: Vec::new(),
            thinning_endogenous_release: None,
            external_final_yield_claim: None,
        };
        let spec = make_spec(vec![
            (
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 500,
                    stock: StockClass::BareRootCmc,
                },
            ),
            (
                Trigger::Age(14),
                Action::Thin {
                    kind: ThinKind::FromBelow,
                    target: ThinTarget::RemovalSharePermille(300),
                    window: AgeWindow::new(12, 18).unwrap(),
                },
            ),
            (
                Trigger::Age(18),
                Action::Defer {
                    until: Trigger::Age(20),
                },
            ),
            (
                Trigger::Age(19),
                Action::FinalHarvest {
                    window: AgeWindow::new(18, 30).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(20),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ]);
        let receipt = legality::check(&spec, &world, &editions).unwrap();
        let edition = editions.get(&spec.edition).unwrap().clone();
        let mv = test_validity(0.0, 40.0);
        let cards = test_cards();
        let surv = test_survival();
        let lb = SingleFootprintLandbase::new(lb_id, stand_id.clone(), Some(fp));
        let ctx = CompileContext {
            world: world.clone(),
            landbase_id: lb_id,
            landbase: &lb,
            calendar: cal.clone(),
            start_year: 2026,
            horizon_years: 6,
            realizations: &[RealizationIdx(3)],
            active_member: MemberId::new(TEST_MEMBER_A).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: &mv,
            growth_rates: AnnualGrowthRates::default(),
            editions: &editions,
            cards: &cards,
            survival: &surv,
        };
        let compiled =
            compile_regime_columns(&spec, &receipt, std::slice::from_ref(&stand_in), &ctx).unwrap();
        let col = &compiled.columns[0];

        let arm = CompiledRegimeArm::new(CompiledRegimeArmConfig {
            spec,
            receipt,
            edition,
            editions,
            world,
            landbase_id: lb_id,
            stand_input: stand_in,
            stand_footprint: Some(fp),
            calendar: cal,
            start_year: 2026,
            horizon_years: 6,
            active_member: MemberId::new(TEST_MEMBER_A).unwrap(),
            supports_counterfactual_covariates: true,
            member_validity: mv,
            growth_rates: AnnualGrowthRates::default(),
            cards,
            survival: surv,
        })
        .unwrap();
        assert_eq!(arm.applied_treatments(), &[TreatmentKind::Thin]);

        let cancel = NeverCancel;
        let mut budget = KtlWorkBudget::ZERO;
        budget.stand_years = 10_000;
        let ctl = KernelCtl {
            seed: rand::seed_root("bd184/arm", 1).1,
            now: at0,
            budget,
            determinism: DeterminismClass::BitwisePortable,
            cancel: &cancel,
        };
        let draw = WorldDraw {
            r: RealizationIdx(3),
            members: AxisSelection::default(),
            coherence: CoherenceMode::CoherentJoint,
            params: ParamVecRef(d32("params")),
            biases: ObsBiasDraw::default(),
            spatial: None,
        };
        let ov = StepOverride::default();
        let view = slab.stand(&slab.keys()[0]).unwrap();
        let arm_run = arm
            .run(
                &ctl,
                &ArmStepContext {
                    stand: &stand_id,
                    model: None,
                    view: &view,
                    draw: &draw,
                    ov: &ov,
                    env: &[],
                },
            )
            .unwrap();
        assert_eq!(arm_run.witnesses, col.step_witnesses);
        assert_eq!(arm_run.in_box, col.step_in_box);
        assert_eq!(arm_run.partial_cycle, col.step_partial_cycle);
        assert_eq!(arm_run.envelope, col.envelope);
    }

    #[test]
    fn comparison_contrast_is_regime_contrast_ref() {
        let contrast = make_contrast(true, Vec::new());
        let expected_ref = contrast.contrast_ref().unwrap();
        let cmp = build_regime_comparison(
            d32("dec-ref"),
            &contrast,
            Some(Sign::Positive),
            claim_ref("cash-ref"),
            Vec::new(),
            None,
        )
        .unwrap();
        assert_eq!(cmp.contrast, expected_ref);
    }

    struct OpaqueTestEvaluator {
        id: EvaluatorId,
        eval_calls: AtomicUsize,
        sub_calls: AtomicUsize,
    }

    impl ContrastEvaluator<i64> for OpaqueTestEvaluator {
        fn id(&self) -> EvaluatorId {
            self.id
        }
        fn eval(
            &self,
            _r: RealizationIdx,
            witnesses: &[StepWitness],
            _envelope: &ProductEnvelopeRef,
        ) -> i64 {
            self.eval_calls.fetch_add(1, AtomicOrdering::SeqCst);
            let total_cuft: f64 = witnesses
                .iter()
                .map(|w| w.closing.0.iter().sum::<f64>() + w.removals.0.iter().sum::<f64>())
                .sum();
            (total_cuft * 100.0).round() as i64
        }
        fn sub(&self, b: &i64, a: &i64) -> Result<i64, Refusal> {
            self.sub_calls.fetch_add(1, AtomicOrdering::SeqCst);
            Ok(b - a)
        }
        fn add(&self, x: &i64, y: &i64) -> Result<i64, Refusal> {
            Ok(x + y)
        }
        fn signum(&self, v: &i64) -> i8 {
            if *v > 0 {
                1
            } else if *v < 0 {
                -1
            } else {
                0
            }
        }
        fn digest(&self, v: &i64) -> Digest32 {
            Digest32::derive("test/bd184/opaque-eval", &v.to_le_bytes())
        }
    }

    struct ConstStepArm {
        id: RegimeId,
        closing_vol: f64,
    }

    impl ContrastArm for ConstStepArm {
        fn regime(&self) -> RegimeId {
            self.id
        }
        fn run(
            &self,
            _ctl: &KernelCtl<'_>,
            step: &ArmStepContext<'_>,
        ) -> Result<ArmRun, StepRefusal> {
            let scale = if step.ov.neutralize == Some(FluxAxis::BackgroundMortality) {
                1.0
            } else {
                step.ov.mortality_scale.as_f64()
            };
            let close = self.closing_vol * scale;
            let open = 100.0;
            let w = StepWitness {
                opening: ProductVec([open, 0.0, 0.0, 0.0, 0.0, 0.0]),
                accretion: ProductVec([(close - open).max(0.0), 0.0, 0.0, 0.0, 0.0, 0.0]),
                mortality: ProductVec([(open - close).max(0.0), 0.0, 0.0, 0.0, 0.0, 0.0]),
                removals: ProductVec::ZERO,
                reclass_in: ProductVec::ZERO,
                reclass_out: ProductVec::ZERO,
                closing: ProductVec([close, 0.0, 0.0, 0.0, 0.0, 0.0]),
            };
            Ok(ArmRun::new(
                vec![w],
                vec![true],
                vec![false],
                ProductEnvelopeRef(Digest32::derive(
                    "test/bd184/const-arm",
                    format!("{}:{}", self.id.0.to_hex(), step.draw.r.0).as_bytes(),
                )),
            ))
        }
    }

    #[test]
    fn evaluated_currency_passes_evaluator_through() {
        let arm_a = ConstStepArm {
            id: RegimeId(d32("eval-arm-a")),
            closing_vol: 120.0,
        };
        let arm_b = ConstStepArm {
            id: RegimeId(d32("eval-arm-b")),
            closing_vol: 160.0,
        };
        let eval_id = EvaluatorId(d32("test-value-evaluator-v1"));
        let evaluator = OpaqueTestEvaluator {
            id: eval_id,
            eval_calls: AtomicUsize::new(0),
            sub_calls: AtomicUsize::new(0),
        };
        let m_a = MemberId::new(TEST_MEMBER_A).unwrap();
        let m_b = MemberId::new(TEST_MEMBER_B).unwrap();
        let members = vec![
            AxisMember {
                axis: FluxAxis::BackgroundMortality,
                id: m_a.clone(),
                form: FormLineage::FvsLift {
                    variant: Variant("SN".into()),
                },
                data: DataLineage::OwnerPlots {
                    set: CorpusId(d32("owner-a")),
                },
                validity: test_validity(0.0, 40.0),
                card: CardRef(d32("card-a")),
                evidence: EvidenceClass::ModelledCalibrated,
                reads_site_index: false,
                reads_eco_unit: false,
            },
            AxisMember {
                axis: FluxAxis::BackgroundMortality,
                id: m_b.clone(),
                form: FormLineage::ProcessPhysiology,
                data: DataLineage::OwnerPlots {
                    set: CorpusId(d32("owner-b")),
                },
                validity: test_validity(0.0, 40.0),
                card: CardRef(d32("card-b")),
                evidence: EvidenceClass::ModelledCalibrated,
                reads_site_index: false,
                reads_eco_unit: false,
            },
        ];
        let mut draws = Vec::new();
        for r_idx in 0..4u32 {
            let sel = AxisSelection::new(vec![(
                FluxAxis::BackgroundMortality,
                if r_idx % 2 == 0 {
                    m_a.clone()
                } else {
                    m_b.clone()
                },
            )])
            .unwrap();
            draws.push(WorldDraw {
                r: RealizationIdx(r_idx),
                members: sel,
                coherence: CoherenceMode::CoherentJoint,
                params: ParamVecRef(d32(&format!("p-{r_idx}"))),
                biases: ObsBiasDraw::default(),
                spatial: None,
            });
        }
        let spec_hash = SpecHash(d32("eval-spec"));
        let set_id = RealizationSet::compute_id(spec_hash, &draws);
        let stands = vec![StandId::new("S-EVAL").unwrap()];
        let cancel = NeverCancel;
        let mut budget = KtlWorkBudget::ZERO;
        budget.stand_years = 100_000;
        let ctl = KernelCtl {
            seed: rand::seed_root("bd184/eval", 1).1,
            now: ForestTime::EPOCH,
            budget,
            determinism: DeterminismClass::BitwisePortable,
            cancel: &cancel,
        };
        let req = GrowthContrastRequest {
            arm_a: &arm_a,
            arm_b: &arm_b,
            spec_hash,
            set: set_id,
            draws: &draws,
            members: &members,
            stands: &stands,
            slab: None,
            model: None,
            env: &[],
            currency: ContrastCurrency::Evaluated { evaluator: eval_id },
            physical_unit: MeasUnit(1004),
            evaluator: Some(&evaluator),
            conversions: None,
            horizon_y: 1,
            h_cal_y: 10,
            h_cal_record: None,
            mechanism_axes: None,
            convergence: None,
        };
        let (contrast, cmp) = compare_regimes_via_growth(
            &ctl,
            &req,
            d32("dec-eval"),
            Some(Sign::Positive),
            claim_ref("cash-eval"),
            Vec::new(),
            None,
        )
        .unwrap();
        assert!(evaluator.eval_calls.load(AtomicOrdering::SeqCst) >= 8);
        assert!(evaluator.sub_calls.load(AtomicOrdering::SeqCst) >= 4);
        assert_eq!(
            contrast.currency,
            ContrastCurrency::Evaluated { evaluator: eval_id }
        );
        assert_eq!(cmp.contrast, contrast.contrast_ref().unwrap());
    }

    #[test]
    fn indeterminate_verdict_never_upgraded_property() {
        // Property test: across 64 deterministic Indeterminate contrasts with varying flip sets,
        // signs, and certified robustness outcomes, verdict is ALWAYS Indeterminate and its
        // `margins` equal BD-885's K1 `flip_margin`s verbatim.
        let signs = [
            None,
            Some(Sign::Positive),
            Some(Sign::Negative),
            Some(Sign::Zero),
        ];
        for i in 0..64u32 {
            let decision = d32(&format!("prop-dec-{i}"));
            let k1_flips = vec![
                sample_contrast_flip(
                    FlipAxis::MortalityScale,
                    Ratio::new(-((i as i64 % 7) + 1), 10).unwrap(),
                    Ratio::new(1, 10).unwrap(),
                    Ratio::ONE,
                ),
                sample_contrast_flip(
                    FlipAxis::ResponseEdge,
                    Ratio::new((i as i64 % 4) + 1, 8).unwrap(),
                    Ratio::ONE,
                    Ratio::new(1, 2).unwrap(),
                ),
            ];
            let contrast = make_contrast(false, k1_flips.clone());
            let sign = signs[(i as usize) % signs.len()];
            let cmp = build_regime_comparison(
                decision,
                &contrast,
                sign,
                claim_ref(&format!("prop-cash-{i}")),
                Vec::new(),
                None,
            )
            .unwrap();
            match cmp.verdict {
                ContrastVerdict::Indeterminate { margins } => {
                    assert_eq!(margins, bind_flip_margins(decision, &k1_flips));
                }
                ContrastVerdict::Certified { .. } => {
                    panic!("property violated at case {i}: Indeterminate contrast was upgraded");
                }
            }
        }
    }
}
