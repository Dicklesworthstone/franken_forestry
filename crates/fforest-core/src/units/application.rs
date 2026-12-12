//! Registered conversion-card point images in explicit, admitted coordinates.
//!
//! The static `Qty<D, B, R>` types do not carry a method edition. `MeasuredQty`
//! supplies that runtime identity without removing the caller's unit admission.
//! Table coordinates come from their encoded quantities. Curve coordinates and
//! a constant's input/output coordinate system must be explicitly bound by the
//! caller; the complete binding has an identity separate from the card's hash.
//!
//! This is the numeric point path of BD-049. Claim support containment, interval
//! images, evidence propagation and persisted claims remain BD-050 work. The
//! wet/dry moisture law remains the exact law in `units::moisture`, not a magic
//! interpretation of a card name or of a finite piecewise-linear curve.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

use super::unit_registry::{MerchSpecRow, RuleEditionRow};
use super::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, ConversionCard, ExactQty, ExactValue,
    MeasUnit, MeasurandId, QuantityKind, Ratio, UnitRegistry, UnitRow, UnitsError,
};
use crate::canonical::{self, Canonical, Value, obj};
use crate::ids::{CardId, CardRef, Digest32};
use crate::money::wide::{WideError, WideFrac, WideInt, WorkBudget};
use crate::money::{Rounding, RoundingInput, RoundingRecord};
use crate::refusal::{
    REF_105, REF_106, REF_107, REF_109, REF_121, REF_210, REF_218, Refusal, RefusalCode,
};

/// The caller owns registry provenance and admission. A lookup alone is not
/// enough: `check_registered` also compares the exact immutable card content.
pub trait CardBook {
    fn get(&self, id: &CardId) -> Option<&ConversionCard>;
}

impl CardBook for BTreeMap<CardId, ConversionCard> {
    fn get(&self, id: &CardId) -> Option<&ConversionCard> {
        BTreeMap::get(self, id)
    }
}

/// In-memory `CardBook` for M0 tests and probes (BD-049; B3D-WP-01b-04).
#[derive(Clone, Debug, Default)]
pub struct MemCardBook(BTreeMap<CardId, ConversionCard>);

impl MemCardBook {
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }
    pub fn insert(&mut self, card: ConversionCard) -> Option<ConversionCard> {
        self.0.insert(card.id().clone(), card)
    }
    pub fn cards(&self) -> impl Iterator<Item = &ConversionCard> {
        self.0.values()
    }
}

impl CardBook for MemCardBook {
    fn get(&self, id: &CardId) -> Option<&ConversionCard> {
        self.0.get(id)
    }
}

/// Require both the requested key and the exact FMT-CONVCARD-1 content identity.
pub fn check_registered(
    book: &dyn CardBook,
    id: &CardId,
    card: &ConversionCard,
) -> Result<(), Refusal> {
    let Some(stored) = book.get(id) else {
        return Err(refusal(REF_109, "card.registration"));
    };
    if id != card.id() || stored.id() != id || stored.card_ref() != card.card_ref() {
        return Err(refusal(REF_109, "card.registration"));
    }
    Ok(())
}

/// Guard refusals retain their catalogue envelope. Arithmetic resource/range
/// errors stay typed: the discount engine's 242/111 mapping is not reused for a
/// physical conversion, and a failed operation never produces an approximate
/// substitute value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CardApplyError {
    Refused(Refusal),
    Arithmetic(WideError),
    Quantity(UnitsError),
}

impl CardApplyError {
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Refused(value) => Some(value),
            Self::Arithmetic(_) | Self::Quantity(_) => None,
        }
    }
}

impl From<Refusal> for CardApplyError {
    fn from(value: Refusal) -> Self {
        Self::Refused(value)
    }
}

impl From<WideError> for CardApplyError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}

impl fmt::Display for CardApplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(value) => value.fmt(f),
            Self::Arithmetic(value) => write!(f, "card arithmetic: {value:?}"),
            Self::Quantity(value) => value.fmt(f),
        }
    }
}
impl std::error::Error for CardApplyError {}

/// Exact runtime quantity, admitted against an immutable unit definition and a
/// complete method-edition identity. There are no mutable field accessors.
/// Nominal lumber tallies need a `DimensionBasis` containing section and sale
/// rule metadata. This adapter cannot carry that context yet and refuses them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MeasuredQty {
    measurand: MeasurandId,
    definition: UnitAdmission,
    value: WideFrac,
    rounding_origin: RoundingOrigin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RoundingOrigin {
    Exact,
    Binary64(u64),
    DerivedFromBinary64,
}

impl MeasuredQty {
    pub fn from_fraction(
        value: WideFrac,
        unit: MeasUnit,
        measurand: MeasurandId,
        registry: &UnitRegistry,
    ) -> Result<Self, CardApplyError> {
        let definition = admitted_unit(registry, unit, &measurand, "quantity.unit")?;
        Ok(Self {
            measurand,
            definition,
            value,
            rounding_origin: RoundingOrigin::Exact,
        })
    }

    pub fn from_exact(
        value: ExactQty,
        measurand: MeasurandId,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<Self, CardApplyError> {
        let definition = admitted_unit(registry, value.unit, &measurand, "quantity.unit")?;
        Ok(Self {
            measurand,
            definition,
            value: decimal(value, work)?,
            rounding_origin: RoundingOrigin::Exact,
        })
    }

    pub fn from_ratio(
        value: Ratio,
        unit: MeasUnit,
        measurand: MeasurandId,
        registry: &UnitRegistry,
    ) -> Result<Self, CardApplyError> {
        Self::from_fraction(WideFrac::from_ratio(value), unit, measurand, registry)
    }

    /// Preserve the exact binary64 value; do not reinterpret its display text
    /// as an exact decimal. No implicit decimal rounding occurs here.
    pub fn from_f64(
        value: f64,
        unit: MeasUnit,
        measurand: MeasurandId,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<Self, CardApplyError> {
        let definition = admitted_unit(registry, unit, &measurand, "quantity.unit")?;
        Ok(Self {
            measurand,
            definition,
            value: binary64(value, work)?,
            rounding_origin: RoundingOrigin::Binary64(value.to_bits()),
        })
    }

    pub fn measurand(&self) -> &MeasurandId {
        &self.measurand
    }
    pub fn unit(&self) -> MeasUnit {
        self.definition.unit.id
    }
    pub fn unit_definition(&self) -> &UnitRow {
        &self.definition.unit
    }
    pub fn fraction(&self) -> &WideFrac {
        &self.value
    }

    /// Whether this value retains a binary64 input or curve in its numerical
    /// lineage. Such a value always needs a logged decimal export, even when
    /// the exact binary fraction already fits the requested decimal scale.
    /// Exact-input consumers can use this guard before rebuilding a fraction
    /// so they cannot accidentally erase that rounding obligation.
    pub fn has_binary64_origin(&self) -> bool {
        self.rounding_origin != RoundingOrigin::Exact
    }

    /// Narrow only when both reduced components fit the public Ratio type.
    pub fn ratio(&self) -> Result<Ratio, CardApplyError> {
        let num = self.value.numerator().to_i128()?;
        let den = self.value.denominator().to_i128()?;
        let num = i64::try_from(num).map_err(|_| CardApplyError::Quantity(UnitsError::Overflow))?;
        let den = u64::try_from(den).map_err(|_| CardApplyError::Quantity(UnitsError::Overflow))?;
        Ratio::from_parts(num, den).map_err(CardApplyError::Quantity)
    }

    /// Export into an explicitly selected decimal scale. A nonzero discarded
    /// fraction requires a rounding rule and produces exactly one record. A
    /// binary64 input or curve always requires a logged rule at this boundary,
    /// including when its exact binary value fits the requested decimal scale.
    /// Reusing the unit id with a different definition refuses before export.
    pub fn to_exact(
        &self,
        scale: u8,
        rounding: Option<&Rounding>,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<(ExactValue, Option<RoundingRecord>), CardApplyError> {
        if admitted_unit(registry, self.unit(), &self.measurand, "quantity.unit")?
            != self.definition
        {
            return Err(refusal(REF_109, "quantity.unit.definition").into());
        }
        if let Some(rounding) = rounding {
            rounding
                .validate()
                .map_err(|e| quantity_error(e, "quantity.rounding"))?;
            if rounding.scale != scale {
                return Err(refusal(REF_121, "quantity.rounding.scale").into());
            }
        }
        let power = WideInt::from_u128(10).pow(u128::from(scale), work)?;
        let scaled = self
            .value
            .mul(&WideFrac::new(power, WideInt::from_u128(1), work)?, work)?;
        let (whole, remainder) = scaled.numerator().div_rem(scaled.denominator(), work)?;
        let record_required = !remainder.is_zero() || self.rounding_origin != RoundingOrigin::Exact;
        let selected = if record_required {
            Some(rounding.ok_or_else(|| refusal(REF_121, "quantity.rounding"))?)
        } else {
            None
        };
        let mantissa = if remainder.is_zero() {
            whole.to_i128()?
        } else {
            scaled.round(
                selected.expect("nonexact result required rounding").rule,
                work,
            )?
        };
        let output = ExactQty::new(mantissa, scale, self.unit());
        let value = registry
            .bind_exact(output, self.measurand.bases.clone())
            .map_err(|e| quantity_error(e, "quantity.unit"))?;
        let record = selected.map(|rounding| RoundingRecord {
            site: rounding.site.clone(),
            rule: rounding.rule,
            scale,
            input: match self.rounding_origin {
                RoundingOrigin::Binary64(bits) => RoundingInput::F64Bits(bits),
                RoundingOrigin::Exact | RoundingOrigin::DerivedFromBinary64 => {
                    RoundingInput::Fraction(self.value.to_bytes())
                }
            },
            output,
        });
        Ok((value, record))
    }
}

/// Explicit coordinate interpretation for one immutable card. This is runtime
/// admission metadata, not a new source-admission or empirical-card corpus.
///
/// Constant coefficients must be registered dimensionless quantities. Their
/// exact SI factor scales the numeric coefficient; the binding states which
/// input/output coordinates it relates. Table units must exactly match the
/// units encoded in its rows. Curve knots use the explicit bound coordinates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CardBinding {
    card: CardRef,
    from: MeasurandId,
    to: MeasurandId,
    input: UnitAdmission,
    output: UnitAdmission,
    coefficient: Option<UnitRow>,
}

impl CardBinding {
    pub fn new(
        card: &ConversionCard,
        input: MeasUnit,
        output: MeasUnit,
        registry: &UnitRegistry,
    ) -> Result<Self, CardApplyError> {
        let input = admitted_unit(registry, input, card.from(), "card.input.unit")?;
        let output = admitted_unit(registry, output, card.to(), "card.output.unit")?;
        require_pinned_log_rule(registry, card.from())?;
        require_pinned_log_rule(registry, card.to())?;
        if let Some((lo, _)) = input_range(card)
            && lo.unit != input.unit.id
        {
            return Err(refusal(REF_109, "card.input.unit").into());
        }
        let coefficient = match card.form() {
            CardForm::Constant(factor) => {
                let row = registry
                    .row(factor.unit)
                    .ok_or_else(|| refusal(REF_107, "card.coefficient.unit"))?;
                if row.dimension != QuantityKind::Dimensionless || row.si.is_none() {
                    return Err(refusal(REF_109, "card.coefficient.unit").into());
                }
                registry
                    .validate_exact(factor, &BasisSet::new())
                    .map_err(|e| quantity_error(e, "card.coefficient.unit"))?;
                Some(row.clone())
            }
            CardForm::Table(rows) => {
                // Immutable ConversionCard construction already established
                // nonempty, same-unit, strictly ascending rows.
                let first = &rows[0];
                if first.0.unit != input.unit.id || first.1.unit != output.unit.id {
                    return Err(refusal(REF_109, "card.coordinates").into());
                }
                None
            }
            CardForm::Curve { .. } => None,
        };
        Ok(Self {
            card: card.card_ref(),
            from: card.from().clone(),
            to: card.to().clone(),
            input,
            output,
            coefficient,
        })
    }

    pub fn input(&self) -> &UnitRow {
        &self.input.unit
    }
    pub fn output(&self) -> &UnitRow {
        &self.output.unit
    }
    pub fn card_ref(&self) -> CardRef {
        self.card
    }

    /// Canonical audit metadata; full unit definitions, not just ids, are bound.
    pub fn p8_bytes(&self) -> Vec<u8> {
        let value = obj([
            ("version", 1_u32.to_value()),
            ("card", self.card.to_value()),
            ("from", self.from.to_value()),
            ("to", self.to.to_value()),
            ("input", self.input.to_value()),
            ("output", self.output.to_value()),
            (
                "coefficient",
                self.coefficient
                    .as_ref()
                    .map(unit_value)
                    .unwrap_or(Value::Null),
            ),
        ]);
        canonical::encode(&value).expect("checked immutable card binding")
    }

    pub fn id(&self) -> Digest32 {
        Digest32::derive("fforest-core.units.CardBinding/v1", &self.p8_bytes())
    }
}

/// A point image retains both identities needed to reproduce its interpretation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CardEvaluation {
    quantity: MeasuredQty,
    card: CardRef,
    binding: CardBinding,
}

impl CardEvaluation {
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn into_quantity(self) -> MeasuredQty {
        self.quantity
    }
    pub fn card_ref(&self) -> CardRef {
        self.card
    }
    pub fn binding_id(&self) -> Digest32 {
        self.binding.id()
    }
    pub fn binding(&self) -> &CardBinding {
        &self.binding
    }
}

/// Apply a registered card at one exact value. No bare-factor entry point is
/// exposed. A failure produces neither a quantity nor a partial evaluation.
pub fn apply_card(
    card: &ConversionCard,
    q: &MeasuredQty,
    binding: &CardBinding,
    book: &dyn CardBook,
    work: &mut WorkBudget,
) -> Result<CardEvaluation, CardApplyError> {
    check_registered(book, card.id(), card)?;
    if card.from().kind != q.measurand.kind {
        return Err(refusal(REF_109, "quantity.measurand.kind").into());
    }
    if card.from().bases != q.measurand.bases {
        return Err(refusal(REF_105, "quantity.measurand.bases").into());
    }
    if card.from().method != q.measurand.method {
        return Err(refusal(REF_106, "quantity.measurand.method").into());
    }
    if binding.card != card.card_ref() || binding.from != *card.from() || binding.to != *card.to() {
        return Err(refusal(REF_109, "card.binding").into());
    }
    if q.definition != binding.input {
        return Err(refusal(REF_109, "quantity.unit.definition").into());
    }
    if let Some((lo, hi)) = input_range(card) {
        let lo = decimal(*lo, work)?;
        let hi = decimal(*hi, work)?;
        if q.value.cmp(&lo, work)? == Ordering::Less || q.value.cmp(&hi, work)? == Ordering::Greater
        {
            return Err(refusal(REF_210, "domain.input").into());
        }
    }

    let value = match card.form() {
        CardForm::Constant(factor) => {
            let coefficient = decimal(*factor, work)?;
            let scale = WideFrac::from_ratio(
                binding
                    .coefficient
                    .as_ref()
                    .and_then(|row| row.si)
                    .expect("constant binding admitted an SI coefficient"),
            );
            q.value.mul(&coefficient.mul(&scale, work)?, work)?
        }
        CardForm::Table(rows) => interpolate(&q.value, rows.len(), work, |at, work| {
            Ok((decimal(rows[at].0, work)?, decimal(rows[at].1, work)?))
        })?,
        CardForm::Curve { knots } => interpolate(&q.value, knots.len(), work, |at, work| {
            Ok((binary64(knots[at].0, work)?, binary64(knots[at].1, work)?))
        })?,
    };
    Ok(CardEvaluation {
        quantity: MeasuredQty {
            measurand: card.to().clone(),
            definition: binding.output.clone(),
            value,
            rounding_origin: if q.rounding_origin != RoundingOrigin::Exact
                || matches!(card.form(), CardForm::Curve { .. })
            {
                RoundingOrigin::DerivedFromBinary64
            } else {
                RoundingOrigin::Exact
            },
        },
        card: binding.card,
        binding: binding.clone(),
    })
}

fn interpolate(
    input: &WideFrac,
    count: usize,
    work: &mut WorkBudget,
    mut point: impl FnMut(usize, &mut WorkBudget) -> Result<(WideFrac, WideFrac), CardApplyError>,
) -> Result<WideFrac, CardApplyError> {
    let mut lo = 0;
    let mut hi = count;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let (x, y) = point(mid, work)?;
        match input.cmp(&x, work)? {
            Ordering::Equal => return Ok(y),
            Ordering::Less => hi = mid,
            Ordering::Greater => lo = mid + 1,
        }
    }
    if lo == 0 || lo == count {
        return Err(refusal(REF_210, "domain.input").into());
    }
    let (x0, y0) = point(lo - 1, work)?;
    let (x1, y1) = point(lo, work)?;
    let t = input.sub(&x0, work)?.div(&x1.sub(&x0, work)?, work)?;
    Ok(y0.add(&y1.sub(&y0, work)?.mul(&t, work)?, work)?)
}

fn input_range(card: &ConversionCard) -> Option<(&ExactQty, &ExactQty)> {
    card.validity()
        .axes()
        .iter()
        .find_map(|(axis, bound)| match (axis, bound) {
            (AxisKey::Measurand(id), AxisBound::Range { lo, hi }) if id == card.from() => {
                Some((lo, hi))
            }
            _ => None,
        })
}

fn admitted_unit(
    registry: &UnitRegistry,
    unit: MeasUnit,
    measurand: &MeasurandId,
    where_: &str,
) -> Result<UnitAdmission, CardApplyError> {
    measurand
        .validate()
        .map_err(|_| refusal(REF_218, "quantity.measurand"))?;
    let row = registry.row(unit).ok_or_else(|| refusal(REF_107, where_))?;
    if row.dimension != measurand.kind {
        return Err(refusal(REF_105, where_).into());
    }
    if row.dimension == QuantityKind::LumberBoardFeet && row.si.is_none() {
        // A nominal tally is not fully specified by its unit and MeasurandId:
        // its thickness, width and sale-rule edition must survive admission.
        // Until a checked DimensionBasis bridge exists, refuse bare nominal
        // values instead of bypassing LumberBoardFeet::nominal's contract.
        return Err(refusal(REF_107, where_).into());
    }
    let log_scale = if measurand.kind == QuantityKind::LogScaleBoardFeet {
        registry
            .validate_log_scale_basis(&measurand.bases)
            .map_err(|e| quantity_error(e, where_))?;
        let rule = measurand
            .bases
            .iter()
            .find_map(|basis| match basis {
                BasisTag::Rule(id) => registry.rule_edition(id),
                _ => None,
            })
            .expect("validated rule binding")
            .clone();
        let merch = measurand
            .bases
            .iter()
            .find_map(|basis| match basis {
                BasisTag::Merch(id) => registry.merch_spec(id),
                _ => None,
            })
            .expect("validated merchandising binding")
            .clone();
        Some((rule, merch))
    } else {
        None
    };
    registry
        .validate_exact(&ExactQty::new(0, 0, unit), &measurand.bases)
        .map_err(|e| quantity_error(e, where_))?;
    Ok(UnitAdmission {
        unit: row.clone(),
        log_scale,
    })
}

/// Admission includes every registry row that changes interpretation. Keeping
/// just a numeric unit id or log-rule label would permit conflicting registries
/// to silently reinterpret an existing quantity or card binding.
#[derive(Clone, Debug, Eq, PartialEq)]
struct UnitAdmission {
    unit: UnitRow,
    log_scale: Option<(RuleEditionRow, MerchSpecRow)>,
}

impl UnitAdmission {
    fn to_value(&self) -> Value {
        let (rule, merch) = match &self.log_scale {
            Some((rule, merch)) => (
                obj([
                    ("id", rule.id.to_value()),
                    ("family", rule.family.to_value()),
                    ("source", rule.source.to_value()),
                    ("sha256", rule.sha256.to_value()),
                ]),
                obj([
                    ("id", merch.id.to_value()),
                    ("rule_edition", merch.rule_edition.to_value()),
                    ("limits", merch.limits.to_value()),
                    ("deductions", merch.deductions.to_value()),
                ]),
            ),
            None => (Value::Null, Value::Null),
        };
        obj([
            ("unit", unit_value(&self.unit)),
            ("rule", rule),
            ("merch", merch),
        ])
    }
}

fn require_pinned_log_rule(
    registry: &UnitRegistry,
    measurand: &MeasurandId,
) -> Result<(), CardApplyError> {
    if measurand.kind == QuantityKind::LogScaleBoardFeet {
        for basis in &measurand.bases {
            if let BasisTag::Rule(id) = basis
                && !registry.rule_edition(id).is_some_and(|row| row.is_pinned())
            {
                return Err(refusal(REF_109, "card.rule_edition").into());
            }
        }
    }
    Ok(())
}

fn decimal(value: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, CardApplyError> {
    Ok(WideFrac::new(
        WideInt::from_i128(value.mantissa),
        WideInt::from_u128(10).pow(u128::from(value.scale), work)?,
        work,
    )?)
}

/// Exact rational image of a finite binary64 magnitude. Callers retain
/// responsibility for the unit, basis and physical meaning of the value.
pub fn binary64(value: f64, work: &mut WorkBudget) -> Result<WideFrac, CardApplyError> {
    if !value.is_finite() {
        return Err(refusal(REF_218, "quantity.value").into());
    }
    let bits = value.to_bits();
    let raw_exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    let (significand, exponent) = if raw_exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1_u64 << 52), raw_exponent - 1023 - 52)
    };
    let mut n = WideInt::from_u128(u128::from(significand));
    let mut d = WideInt::from_u128(1);
    if exponent >= 0 {
        n = n.shl(exponent as usize, work)?;
    } else {
        d = d.shl((-exponent) as usize, work)?;
    }
    if bits >> 63 != 0 {
        n = n.negated();
    }
    Ok(WideFrac::new(n, d, work)?)
}

fn unit_value(row: &UnitRow) -> Value {
    obj([
        ("id", row.id.to_value()),
        ("dimension", row.dimension.to_value()),
        ("si", row.si.to_value()),
        ("bases", row.bases.to_value()),
    ])
}

fn refusal(code: RefusalCode, where_: &str) -> Refusal {
    Refusal::at(code, where_).expect("registered refusal code and fixed locator")
}

fn quantity_error(error: UnitsError, where_: &str) -> CardApplyError {
    match error.code() {
        Some(code) => refusal(code, where_).into(),
        None => CardApplyError::Quantity(error),
    }
}

#[cfg(test)]
mod tests;
