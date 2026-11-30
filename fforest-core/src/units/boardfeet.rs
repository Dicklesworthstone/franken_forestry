//! Rule-specific log scale, actual lumber volume and nominal lumber tally.
//!
//! No log-rule table or recovery factor is supplied here. Label-only registry
//! rows admit imports; rendering and empirical recovery still need separately
//! admitted source bytes and conversion cards (OPEN-UNIT-1).

use super::unit_registry::{MerchSpecRow, RuleEditionRow};
use super::wide::{Nat, gcd};
use super::{
    BasisSet, BasisTag, ExactQty, LogRule, MeasUnit, MerchSpecId, QuantityKind, Ratio,
    RuleEditionId, UnitRegistry, UnitRow, UnitsError,
};
use crate::canonical::{self, Canonical, Error, Value, obj, require_fields};
use crate::refusal::{REF_106, REF_107, REF_109, Refusal, RefusalCode};
use std::{fmt, fmt::Write, marker::PhantomData, ops::Add};

const CUBIC_METRES: MeasUnit = MeasUnit(11);
const ACTUAL_BF: MeasUnit = MeasUnit(14);
fn actual_bf_factor() -> Ratio {
    Ratio::new(18_435_447, 7_812_500_000).expect("actual BF definition")
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BoardFeetError {
    Refused(Refusal),
    Numeric(UnitsError),
    Canonical(Error),
}
impl BoardFeetError {
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Refused(refusal) => Some(refusal.code()),
            Self::Numeric(error) => error.code(),
            Self::Canonical(_) => Some(crate::refusal::REF_218),
        }
    }
    pub fn as_refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Refused(refusal) => Some(refusal),
            _ => None,
        }
    }
}
impl From<UnitsError> for BoardFeetError {
    fn from(value: UnitsError) -> Self {
        Self::Numeric(value)
    }
}
impl From<Error> for BoardFeetError {
    fn from(value: Error) -> Self {
        Self::Canonical(value)
    }
}
impl fmt::Display for BoardFeetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(error) => error.fmt(f),
            Self::Numeric(error) => error.fmt(f),
            Self::Canonical(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for BoardFeetError {}

fn refused(code: RefusalCode, fields: &[&str]) -> BoardFeetError {
    let mut location = String::from("units.boardfeet");
    for field in fields {
        location.push('.');
        if field.is_empty() {
            location.push('_');
        }
        for byte in field.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_') {
                location.push(char::from(byte));
            } else {
                write!(&mut location, "%{byte:02X}").expect("String writes cannot fail");
            }
        }
    }
    BoardFeetError::Refused(Refusal::at(code, location).expect("complete board-foot refusal row"))
}

fn unit<'a>(value: ExactQty, registry: &'a UnitRegistry) -> Result<&'a UnitRow, BoardFeetError> {
    registry
        .row(value.unit)
        .ok_or_else(|| refused(REF_107, &["unit", &value.unit.0.to_string()]))
}

/// A contract estimate tied to one log-rule family, edition and merch spec.
/// It never implies a physical conservation identity.
///
/// ```compile_fail
/// use fforest_core::units::{Doyle, ScribnerDecimalC, LogScaleBoardFeet};
/// fn mix(a: LogScaleBoardFeet<Doyle>, b: LogScaleBoardFeet<ScribnerDecimalC>) {
///     let _ = a + b;
/// }
/// ```
/// ```compile_fail
/// use fforest_core::units::{Doyle, LogScaleBoardFeet, LumberBoardFeet};
/// fn confuse(a: LogScaleBoardFeet<Doyle>) { let _: LumberBoardFeet = a; }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogScaleBoardFeet<R: LogRule> {
    v: ExactQty,
    rule: RuleEditionId,
    merch: MerchSpecId,
    unit: UnitRow,
    rule_row: RuleEditionRow,
    merch_row: MerchSpecRow,
    marker: PhantomData<R>,
}
impl<R: LogRule> LogScaleBoardFeet<R> {
    pub fn new(
        v: ExactQty,
        rule: RuleEditionId,
        merch: MerchSpecId,
        registry: &UnitRegistry,
    ) -> Result<Self, BoardFeetError> {
        let row = unit(v, registry)?;
        if row.dimension != QuantityKind::LogScaleBoardFeet || row.si.is_some() {
            return Err(refused(REF_106, &["log-scale-unit", &v.unit.0.to_string()]));
        }
        let rule_row = registry
            .rule_edition(&rule)
            .ok_or_else(|| refused(REF_107, &["rule", &rule.0]))?;
        let merch_row = registry
            .merch_spec(&merch)
            .ok_or_else(|| refused(REF_107, &["merch", &merch.0]))?;
        if rule_row.family != R::FAMILY {
            return Err(refused(
                REF_106,
                &["family", R::FAMILY, &rule_row.family, &rule.0],
            ));
        }
        if merch_row.rule_edition != rule {
            return Err(refused(
                REF_106,
                &["merch-rule", &rule.0, &merch_row.rule_edition.0, &merch.0],
            ));
        }
        let bases = [BasisTag::Rule(rule.clone()), BasisTag::Merch(merch.clone())].into();
        super::unit_registry::validate_bases(row, &bases)?;
        Ok(Self {
            v,
            rule,
            merch,
            unit: row.clone(),
            rule_row: rule_row.clone(),
            merch_row: merch_row.clone(),
            marker: PhantomData,
        })
    }
    pub fn from_exact(
        v: ExactQty,
        bases: &BasisSet,
        registry: &UnitRegistry,
    ) -> Result<Self, BoardFeetError> {
        registry.validate_log_scale_basis(bases)?;
        if bases.len() != 2 {
            return Err(UnitsError::BasisMismatch.into());
        }
        let rule = bases
            .iter()
            .find_map(|tag| match tag {
                BasisTag::Rule(id) => Some(id.clone()),
                _ => None,
            })
            .expect("validated rule");
        let merch = bases
            .iter()
            .find_map(|tag| match tag {
                BasisTag::Merch(id) => Some(id.clone()),
                _ => None,
            })
            .expect("validated merch");
        Self::new(v, rule, merch, registry)
    }
    pub const fn value(&self) -> ExactQty {
        self.v
    }
    pub fn rule(&self) -> &RuleEditionId {
        &self.rule
    }
    pub fn merch(&self) -> &MerchSpecId {
        &self.merch
    }
    pub fn is_pinned(&self) -> bool {
        self.rule_row.is_pinned()
    }
    pub fn bases(&self) -> BasisSet {
        [
            BasisTag::Rule(self.rule.clone()),
            BasisTag::Merch(self.merch.clone()),
        ]
        .into()
    }
    pub fn checked_add(&self, other: &Self) -> Result<Self, BoardFeetError> {
        if self.rule != other.rule {
            return Err(refused(REF_106, &["rules", &self.rule.0, &other.rule.0]));
        }
        if self.merch != other.merch {
            return Err(refused(REF_106, &["merch", &self.merch.0, &other.merch.0]));
        }
        if self.unit != other.unit
            || self.rule_row != other.rule_row
            || self.merch_row != other.merch_row
        {
            return Err(refused(
                REF_109,
                &[
                    "conflicting-registry-definitions",
                    &self.rule.0,
                    &self.merch.0,
                ],
            ));
        }
        Ok(Self {
            v: self.v.checked_add(other.v)?,
            rule: self.rule.clone(),
            merch: self.merch.clone(),
            unit: self.unit.clone(),
            rule_row: self.rule_row.clone(),
            merch_row: self.merch_row.clone(),
            marker: PhantomData,
        })
    }
    pub fn to_physical(&self, _registry: &UnitRegistry) -> Result<SolidVolume, BoardFeetError> {
        Err(refused(
            REF_109,
            &["recovery-card-required", &self.rule.0, &self.merch.0],
        ))
    }
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&obj([
            ("merch", self.merch.to_value()),
            ("rule", self.rule.to_value()),
            ("v", self.v.to_value()),
        ]))
        .expect("checked log-scale quantity")
    }
    /// Decode with the explicit registry that supplies family and edition
    /// meaning. A stateless Canonical decoder cannot provide that admission.
    pub fn from_p8(bytes: &[u8], registry: &UnitRegistry) -> Result<Self, BoardFeetError> {
        let value = canonical::decode(bytes)?;
        required_basis(&value, &["merch", "rule"], &["merch", "rule", "v"])?;
        let rule = RuleEditionId(String::from_value(value.get("rule").expect("required"))?);
        let merch = MerchSpecId(String::from_value(value.get("merch").expect("required"))?);
        let result = Self::new(
            ExactQty::from_value(value.get("v").expect("required"))?,
            rule,
            merch,
            registry,
        )?;
        if result.p8_bytes() != bytes {
            return Err(Error::new(0, "noncanonical log-scale quantity").into());
        }
        Ok(result)
    }
}
impl<R: LogRule> Add for LogScaleBoardFeet<R> {
    type Output = Result<Self, BoardFeetError>;
    fn add(self, rhs: Self) -> Self::Output {
        self.checked_add(&rhs)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SolidVolume(ExactQty);
impl SolidVolume {
    /// Exact cubic metres; the SolidVolume wrapper supplies the solid basis.
    pub const fn value(&self) -> ExactQty {
        self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DimensionBasis {
    Actual,
    Nominal {
        thickness: ExactQty,
        width: ExactQty,
        sale_rule: RuleEditionId,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LumberBoardFeet {
    v: ExactQty,
    basis: DimensionBasis,
    unit: UnitRow,
    sale_rule: Option<RuleEditionRow>,
}
impl LumberBoardFeet {
    pub fn actual(v: ExactQty, registry: &UnitRegistry) -> Result<Self, BoardFeetError> {
        let row = lumber_unit(v, registry, true)?;
        if row.si != Some(actual_bf_factor()) {
            return Err(refused(REF_109, &["actual-board-foot-definition"]));
        }
        metric_unit(registry)?;
        Ok(Self {
            v,
            basis: DimensionBasis::Actual,
            unit: row.clone(),
            sale_rule: None,
        })
    }
    pub fn nominal(
        v: ExactQty,
        thickness: ExactQty,
        width: ExactQty,
        sale_rule: RuleEditionId,
        registry: &UnitRegistry,
    ) -> Result<Self, BoardFeetError> {
        let row = lumber_unit(v, registry, false)?;
        inch_value(thickness, registry)?;
        inch_value(width, registry)?;
        let rule = registry
            .rule_edition(&sale_rule)
            .ok_or_else(|| refused(REF_107, &["sale-rule", &sale_rule.0]))?;
        Ok(Self {
            v,
            basis: DimensionBasis::Nominal {
                thickness,
                width,
                sale_rule,
            },
            unit: row.clone(),
            sale_rule: Some(rule.clone()),
        })
    }
    pub const fn value(&self) -> ExactQty {
        self.v
    }
    pub fn basis(&self) -> &DimensionBasis {
        &self.basis
    }
    pub fn solid_volume(&self) -> Result<SolidVolume, BoardFeetError> {
        if self.basis != DimensionBasis::Actual {
            return Err(refused(REF_106, &["nominal-is-not-actual-volume"]));
        }
        let factor = self
            .unit
            .si
            .expect("actual quantity has an admitted SI factor");
        let (n, d, negative) = product_fraction(
            &[self.v],
            u128::from(factor.num().unsigned_abs()),
            u128::from(factor.den()),
        );
        Ok(SolidVolume(decimal(n, d, negative, CUBIC_METRES)?))
    }
    /// Exact mathematical BF count; notably, one cubic inch remains 1/144 BF.
    /// This rational result can be retained when an ExactQty decimal would
    /// require an explicitly chosen rounding rule.
    pub fn actual_piece_ratio(
        thickness: ExactQty,
        width: ExactQty,
        length: ExactQty,
        registry: &UnitRegistry,
    ) -> Result<Ratio, BoardFeetError> {
        for dimension in [thickness, width, length] {
            inch_value(dimension, registry)?;
        }
        let (n, d, _) = product_fraction(&[thickness, width, length], 1, 144);
        let common = gcd(n.clone(), d.clone());
        let n = n
            .div_rem(&common)
            .0
            .signed(false)
            .and_then(|x| i64::try_from(x).ok())
            .ok_or(UnitsError::Overflow)?;
        let d = d
            .div_rem(&common)
            .0
            .signed(false)
            .and_then(|x| u64::try_from(x).ok())
            .ok_or(UnitsError::Overflow)?;
        Ok(Ratio::from_parts(n, d)?)
    }
    /// Project the exact piece result into a decimal only when representable.
    /// A repeating decimal refuses 121; no finished-section or rounding guess
    /// is made. Each input must name an admitted inch unit.
    pub fn from_piece_actual(
        thickness: ExactQty,
        width: ExactQty,
        length: ExactQty,
        registry: &UnitRegistry,
    ) -> Result<Self, BoardFeetError> {
        for dimension in [thickness, width, length] {
            inch_value(dimension, registry)?;
        }
        let factor = actual_bf_factor();
        if registry.row(ACTUAL_BF).is_none_or(|row| {
            row.dimension != QuantityKind::LumberBoardFeet
                || row.si != Some(factor)
                || !row.bases.is_empty()
        }) {
            return Err(refused(REF_109, &["actual-board-foot-definition"]));
        }
        let (n, d, negative) = product_fraction(&[thickness, width, length], 1, 144);
        Self::actual(decimal(n, d, negative, ACTUAL_BF)?, registry)
    }
    pub fn p8_bytes(&self) -> Vec<u8> {
        let basis = match &self.basis {
            DimensionBasis::Actual => Value::str("Actual"),
            DimensionBasis::Nominal {
                thickness,
                width,
                sale_rule,
            } => obj([(
                "Nominal",
                obj([
                    ("sale_rule", sale_rule.to_value()),
                    ("thickness", thickness.to_value()),
                    ("width", width.to_value()),
                ]),
            )]),
        };
        canonical::encode(&obj([("basis", basis), ("v", self.v.to_value())]))
            .expect("checked lumber quantity")
    }
    pub fn from_p8(bytes: &[u8], registry: &UnitRegistry) -> Result<Self, BoardFeetError> {
        let value = canonical::decode(bytes)?;
        required_basis(&value, &["basis"], &["basis", "v"])?;
        let v = ExactQty::from_value(value.get("v").expect("required"))?;
        let basis = value.get("basis").expect("required");
        let result = if basis.as_str() == Some("Actual") {
            Self::actual(v, registry)?
        } else {
            require_fields(basis, &["Nominal"])?;
            let nominal = basis.get("Nominal").expect("required");
            required_basis(
                nominal,
                &["sale_rule", "thickness", "width"],
                &["sale_rule", "thickness", "width"],
            )?;
            Self::nominal(
                v,
                ExactQty::from_value(nominal.get("thickness").expect("required"))?,
                ExactQty::from_value(nominal.get("width").expect("required"))?,
                RuleEditionId(String::from_value(
                    nominal.get("sale_rule").expect("required"),
                )?),
                registry,
            )?
        };
        if result.p8_bytes() != bytes {
            return Err(Error::new(0, "noncanonical lumber quantity").into());
        }
        Ok(result)
    }
}

fn required_basis(
    value: &Value,
    basis_fields: &[&str],
    fields: &[&str],
) -> Result<(), BoardFeetError> {
    for field in basis_fields {
        if value.get(field).is_none() {
            return Err(refused(REF_107, &["missing", field]));
        }
    }
    require_fields(value, fields)?;
    Ok(())
}
fn lumber_unit(
    v: ExactQty,
    registry: &UnitRegistry,
    actual: bool,
) -> Result<&UnitRow, BoardFeetError> {
    let row = unit(v, registry)?;
    if row.dimension != QuantityKind::LumberBoardFeet
        || row.si.is_some() != actual
        || !row.bases.is_empty()
    {
        return Err(refused(
            REF_106,
            &[
                "lumber-basis",
                if actual { "actual" } else { "nominal" },
                &v.unit.0.to_string(),
            ],
        ));
    }
    Ok(row)
}
fn metric_unit(registry: &UnitRegistry) -> Result<(), BoardFeetError> {
    if registry.row(CUBIC_METRES).is_none_or(|row| {
        row.dimension != QuantityKind::Volume || row.si != Some(Ratio::ONE) || !row.bases.is_empty()
    }) {
        return Err(refused(REF_109, &["cubic-metre-definition"]));
    }
    Ok(())
}
fn inch_value(v: ExactQty, registry: &UnitRegistry) -> Result<(), BoardFeetError> {
    let row = unit(v, registry)?;
    if row.dimension != QuantityKind::Length
        || row.si != Some(Ratio::new(127, 5000).expect("inch definition"))
        || !row.bases.is_empty()
    {
        return Err(refused(
            REF_107,
            &["stated-inch-dimension", &v.unit.0.to_string()],
        ));
    }
    if v.mantissa < 0 {
        return Err(UnitsError::Domain("piece dimension").into());
    }
    Ok(())
}
fn product_fraction(values: &[ExactQty], numerator: u128, denominator: u128) -> (Nat, Nat, bool) {
    let mut n = Nat::new(numerator);
    let mut d = Nat::new(denominator);
    let mut negative = false;
    for value in values {
        n = n.mul(&Nat::new(value.mantissa.unsigned_abs()));
        d = d.mul(&Nat::pow10(value.scale));
        negative ^= value.mantissa < 0;
    }
    (n, d, negative)
}
fn decimal(mut n: Nat, mut d: Nat, negative: bool, unit: MeasUnit) -> Result<ExactQty, UnitsError> {
    if n.is_zero() {
        return Ok(ExactQty::new(0, 0, unit));
    }
    let common = gcd(n.clone(), d.clone());
    n = n.div_rem(&common).0;
    d = d.div_rem(&common).0;
    let mut powers = [0_u16; 2];
    for (slot, divisor) in powers.iter_mut().zip([2, 5]) {
        loop {
            let (q, remainder) = d.div_rem(&Nat::new(divisor));
            if !remainder.is_zero() {
                break;
            }
            d = q;
            *slot += 1;
        }
    }
    let scale = powers[0].max(powers[1]);
    if d != Nat::new(1) || scale > u16::from(u8::MAX) {
        return Err(UnitsError::UndeclaredRounding);
    }
    n.shl(usize::from(scale - powers[0]));
    for _ in 0..scale - powers[1] {
        n = n.mul(&Nat::new(5));
    }
    Ok(ExactQty::new(
        n.signed(negative).ok_or(UnitsError::Overflow)?,
        scale as u8,
        unit,
    ))
}

#[cfg(test)]
mod tests;
