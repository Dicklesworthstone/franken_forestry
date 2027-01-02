//! Decimal quantities with exact intermediates and one explicit rounding record.
use super::wide::{Nat, fraction_bytes};
use super::{MeasUnit, UnitsError};
use crate::money::{Rounding, RoundingInput, RoundingRecord, RoundingRule};
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Unadmitted exact scalar DTO. Bind it through UnitRegistry::bind_exact or
/// Qty::from_exact before physical arithmetic; a unit id alone carries no basis.
pub struct ExactQty {
    pub mantissa: i128,
    pub scale: u8,
    pub unit: MeasUnit,
}
impl ExactQty {
    pub const fn new(mantissa: i128, scale: u8, unit: MeasUnit) -> Self {
        Self {
            mantissa,
            scale,
            unit,
        }
    }
    pub(crate) fn checked_add(self, rhs: Self) -> Result<Self, UnitsError> {
        self.add_sub(rhs, false)
    }
    pub(crate) fn checked_sub(self, rhs: Self) -> Result<Self, UnitsError> {
        self.add_sub(rhs, true)
    }
    fn add_sub(self, rhs: Self, subtract: bool) -> Result<Self, UnitsError> {
        if self.unit != rhs.unit {
            return Err(UnitsError::UnregisteredConversion);
        }
        let scale = self.scale.max(rhs.scale);
        let a = Nat::new(self.mantissa.unsigned_abs()).mul(&Nat::pow10(scale - self.scale));
        let b = Nat::new(rhs.mantissa.unsigned_abs()).mul(&Nat::pow10(scale - rhs.scale));
        let sign_a = self.mantissa < 0;
        let sign_b = (rhs.mantissa < 0) ^ subtract;
        let (n, negative) = if sign_a == sign_b {
            (a.add(&b), sign_a)
        } else if a >= b {
            (a.sub(&b), sign_a)
        } else {
            (b.sub(&a), sign_b)
        };
        Ok(Self {
            mantissa: n.signed(negative).ok_or(UnitsError::Overflow)?,
            scale,
            unit: self.unit,
        })
    }
    pub(crate) fn cmp_value(&self, rhs: &Self) -> Result<Ordering, UnitsError> {
        if self.unit != rhs.unit {
            return Err(UnitsError::UnregisteredConversion);
        }
        if self.mantissa.signum() != rhs.mantissa.signum() {
            return Ok(self.mantissa.signum().cmp(&rhs.mantissa.signum()));
        }
        let scale = self.scale.max(rhs.scale);
        let a = Nat::new(self.mantissa.unsigned_abs()).mul(&Nat::pow10(scale - self.scale));
        let b = Nat::new(rhs.mantissa.unsigned_abs()).mul(&Nat::pow10(scale - rhs.scale));
        Ok(if self.mantissa < 0 {
            b.cmp(&a)
        } else {
            a.cmp(&b)
        })
    }
    pub(crate) fn eq_value(&self, rhs: &Self) -> Result<bool, UnitsError> {
        Ok(self.cmp_value(rhs)? == Ordering::Equal)
    }
    /// Preserve the declared scale. Any discarded fraction requires round_to.
    pub(crate) fn rescale_exact(self, scale: u8) -> Result<Self, UnitsError> {
        let (n, d) = scaled_decimal(self.mantissa, self.scale, scale);
        let (q, r) = n.div_rem(&d);
        if !r.is_zero() {
            return Err(UnitsError::UndeclaredRounding);
        }
        Ok(Self {
            mantissa: q.signed(self.mantissa < 0).ok_or(UnitsError::Overflow)?,
            scale,
            unit: self.unit,
        })
    }
    pub(crate) fn round_to(
        self,
        rounding: &Rounding,
    ) -> Result<(Self, RoundingRecord), UnitsError> {
        rounding.validate()?;
        let (n, d) = scaled_decimal(self.mantissa, self.scale, rounding.scale);
        let output = Self {
            mantissa: rounded(&n, &d, self.mantissa < 0, rounding.rule)?,
            scale: rounding.scale,
            unit: self.unit,
        };
        Ok((output, record(rounding, RoundingInput::Exact(self), output)))
    }
    /// Round the exact IEEE-754 value, never its shortest decimal rendering.
    pub(crate) fn from_f64(
        value: f64,
        unit: MeasUnit,
        rounding: Option<&Rounding>,
    ) -> Result<(Self, RoundingRecord), UnitsError> {
        if !value.is_finite() {
            return Err(UnitsError::NonFinite);
        }
        let rounding = rounding.ok_or(UnitsError::UndeclaredRounding)?;
        rounding.validate()?;
        let bits = value.to_bits();
        let raw_exponent = ((bits >> 52) & 0x7ff) as i32;
        let fraction = bits & ((1_u64 << 52) - 1);
        let (significand, exponent) = if raw_exponent == 0 {
            (fraction, -1074)
        } else {
            (fraction | (1_u64 << 52), raw_exponent - 1023 - 52)
        };
        let mut n = Nat::new(significand as u128).mul(&Nat::pow10(rounding.scale));
        let mut d = Nat::new(1);
        if exponent >= 0 {
            n.shl(exponent as usize);
        } else {
            d.shl((-exponent) as usize);
        }
        let output = Self {
            mantissa: rounded(&n, &d, bits >> 63 != 0, rounding.rule)?,
            scale: rounding.scale,
            unit,
        };
        Ok((
            output,
            record(rounding, RoundingInput::F64Bits(bits), output),
        ))
    }
}
fn scaled_decimal(mantissa: i128, source: u8, target: u8) -> (Nat, Nat) {
    let mut n = Nat::new(mantissa.unsigned_abs());
    let mut d = Nat::new(1);
    if target >= source {
        n = n.mul(&Nat::pow10(target - source));
    } else {
        d = Nat::pow10(source - target);
    }
    (n, d)
}
fn record(rounding: &Rounding, input: RoundingInput, output: ExactQty) -> RoundingRecord {
    RoundingRecord {
        site: rounding.site.clone(),
        rule: rounding.rule,
        scale: rounding.scale,
        input,
        output,
    }
}
fn rounded(n: &Nat, d: &Nat, negative: bool, rule: RoundingRule) -> Result<i128, UnitsError> {
    let (mut q, r) = n.div_rem(d);
    if !r.is_zero() {
        let compare = r.add(&r).cmp(d);
        let greater = compare == Ordering::Greater;
        let tie = compare == Ordering::Equal;
        let increment = match rule {
            RoundingRule::HalfUp => greater || (tie && !negative),
            RoundingRule::HalfDown => greater || (tie && negative),
            RoundingRule::HalfEven => greater || (tie && q.is_odd()),
            RoundingRule::HalfAwayFromZero => greater || tie,
            RoundingRule::HalfTowardZero => greater,
            RoundingRule::Ceiling => !negative,
            RoundingRule::Floor => negative,
            RoundingRule::TowardZero => false,
            RoundingRule::AwayFromZero => true,
        };
        if increment {
            q = q.add(&Nat::new(1));
        }
    }
    q.signed(negative).ok_or(UnitsError::Overflow)
}

/// A converted quantity keeps its full measurement basis, including log rule
/// and merchandising edition, alongside any declared rounding operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactConversion {
    pub value: ExactQty,
    pub bases: super::BasisSet,
    pub rounding: Option<RoundingRecord>,
}
impl super::UnitRegistry {
    pub fn convert_exact(
        &self,
        value: ExactQty,
        bases: &super::BasisSet,
        constant: &str,
        scale: u8,
        rounding: Option<&Rounding>,
    ) -> Result<ExactConversion, UnitsError> {
        self.convert_exact_direction(value, bases, constant, scale, rounding, false)
    }
    pub fn invert_exact(
        &self,
        value: ExactQty,
        bases: &super::BasisSet,
        constant: &str,
        scale: u8,
        rounding: Option<&Rounding>,
    ) -> Result<ExactConversion, UnitsError> {
        self.convert_exact_direction(value, bases, constant, scale, rounding, true)
    }
    fn convert_exact_direction(
        &self,
        value: ExactQty,
        bases: &super::BasisSet,
        constant: &str,
        scale: u8,
        rounding: Option<&Rounding>,
        inverse: bool,
    ) -> Result<ExactConversion, UnitsError> {
        let row = self
            .constant(constant)
            .ok_or(UnitsError::UnregisteredConversion)?;
        let (from, to, a, b) = if inverse {
            (
                row.to,
                row.from,
                row.factor.den() as u128,
                row.factor.num() as u128,
            )
        } else {
            (
                row.from,
                row.to,
                row.factor.num() as u128,
                row.factor.den() as u128,
            )
        };
        if value.unit != from {
            return Err(UnitsError::UnregisteredConversion);
        }
        let unit = self.row(from).ok_or(UnitsError::UndeclaredUnitOrBasis)?;
        super::unit_registry::validate_bases(unit, bases)?;
        if let Some(edition) = &row.rule_edition
            && !bases.contains(&super::BasisTag::Rule(edition.clone()))
        {
            return Err(UnitsError::UndeclaredUnitOrBasis);
        }
        if let Some(r) = rounding {
            r.validate()?;
            if r.scale != scale {
                return Err(UnitsError::UndeclaredRounding);
            }
        }
        // n/d is the unrounded quantity in the destination unit.
        let original_n = Nat::new(value.mantissa.unsigned_abs()).mul(&Nat::new(a));
        let original_d = Nat::new(b).mul(&Nat::pow10(value.scale));
        let scaled_n = original_n.mul(&Nat::pow10(scale));
        let (q, remainder) = scaled_n.div_rem(&original_d);
        let (mantissa, rounding_record) = if remainder.is_zero() {
            (
                q.signed(value.mantissa < 0).ok_or(UnitsError::Overflow)?,
                None,
            )
        } else {
            let rounding = rounding.ok_or(UnitsError::UndeclaredRounding)?;
            let mantissa = rounded(&scaled_n, &original_d, value.mantissa < 0, rounding.rule)?;
            let output = ExactQty {
                mantissa,
                scale,
                unit: to,
            };
            let input = RoundingInput::Fraction(fraction_bytes(
                &original_n,
                &original_d,
                value.mantissa < 0,
            ));
            (mantissa, Some(record(rounding, input, output)))
        };
        Ok(ExactConversion {
            value: ExactQty {
                mantissa,
                scale,
                unit: to,
            },
            bases: bases.clone(),
            rounding: rounding_record,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::RoundingSiteId;
    use crate::units::{
        Basis, BasisSet, BasisTag, MassGreen, MerchSpecId, RuleEditionId, UnitRegistry,
    };
    fn policy(rule: RoundingRule, scale: u8) -> Rounding {
        Rounding {
            rule,
            scale,
            site: RoundingSiteId::new("test.rounding").unwrap(),
        }
    }
    #[test]
    fn signed_ties_follow_all_nine_laws() {
        let plus = [3, 2, 2, 3, 2, 3, 2, 2, 3];
        let minus = [-2, -3, -2, -3, -2, -2, -3, -2, -3];
        for (i, &rule) in RoundingRule::ALL.iter().enumerate() {
            let r = policy(rule, 0);
            assert_eq!(
                ExactQty::from_f64(2.5, MeasUnit(21), Some(&r))
                    .unwrap()
                    .0
                    .mantissa,
                plus[i]
            );
            assert_eq!(
                ExactQty::from_f64(-2.5, MeasUnit(21), Some(&r))
                    .unwrap()
                    .0
                    .mantissa,
                minus[i]
            );
        }
    }
    #[test]
    fn binary_point_one_is_not_decimal_point_one() {
        let r = policy(RoundingRule::HalfEven, 17);
        let (q, record) = ExactQty::from_f64(0.1, MeasUnit(21), Some(&r)).unwrap();
        assert_eq!(q.mantissa, 10000000000000001);
        assert_eq!(record.input, RoundingInput::F64Bits(0.1_f64.to_bits()));
        assert_eq!(record.output, q);
        let r = policy(RoundingRule::Floor, 17);
        assert_eq!(
            ExactQty::from_f64(0.1, MeasUnit(21), Some(&r))
                .unwrap()
                .0
                .mantissa,
            10000000000000000
        );
    }
    #[test]
    fn binary_boundaries_zero_subnormals_and_overflow() {
        let unit = MeasUnit(21);
        let even = policy(RoundingRule::HalfEven, 0);
        for zero in [0.0, -0.0] {
            let (q, r) = ExactQty::from_f64(zero, unit, Some(&even)).unwrap();
            assert_eq!(q.mantissa, 0);
            assert_eq!(r.input, RoundingInput::F64Bits(zero.to_bits()));
        }
        let tiny = f64::from_bits(1);
        assert_eq!(
            ExactQty::from_f64(tiny, unit, Some(&even))
                .unwrap()
                .0
                .mantissa,
            0
        );
        assert_eq!(
            ExactQty::from_f64(tiny, unit, Some(&policy(RoundingRule::Ceiling, 0)))
                .unwrap()
                .0
                .mantissa,
            1
        );
        assert_eq!(
            ExactQty::from_f64(-tiny, unit, Some(&policy(RoundingRule::Floor, 0)))
                .unwrap()
                .0
                .mantissa,
            -1
        );
        assert_eq!(
            ExactQty::from_f64(f64::MAX, unit, Some(&even)),
            Err(UnitsError::Overflow)
        );
        assert_eq!(
            ExactQty::from_f64(-(2.0_f64).powi(127), unit, Some(&even))
                .unwrap()
                .0
                .mantissa,
            i128::MIN
        );
        assert_eq!(
            ExactQty::from_f64((2.0_f64).powi(127), unit, Some(&even)),
            Err(UnitsError::Overflow)
        );
        assert_eq!(
            ExactQty::from_f64(1.0, unit, None),
            Err(UnitsError::UndeclaredRounding)
        );
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                ExactQty::from_f64(bad, unit, Some(&even)),
                Err(UnitsError::NonFinite)
            );
        }
    }
    #[test]
    fn exact_arithmetic_preserves_declared_scale_and_cancels_before_narrowing() {
        let u = MeasUnit(5);
        assert_eq!(
            ExactQty::new(15, 1, u).checked_add(ExactQty::new(25, 2, u)),
            Ok(ExactQty::new(175, 2, u))
        );
        assert_eq!(
            ExactQty::new(15, 1, u).eq_value(&ExactQty::new(150, 2, u)),
            Ok(true)
        );
        assert_eq!(
            ExactQty::new(i128::MIN, 0, u).checked_sub(ExactQty::new(i128::MIN, 0, u)),
            Ok(ExactQty::new(0, 0, u))
        );
        assert_eq!(
            ExactQty::new(i128::MAX, 0, u).checked_add(ExactQty::new(1, 0, u)),
            Err(UnitsError::Overflow)
        );
        assert_eq!(
            ExactQty::new(0, 255, u).checked_add(ExactQty::new(0, 0, u)),
            Ok(ExactQty::new(0, 255, u))
        );
        assert_eq!(
            ExactQty::new(1, 0, u).checked_add(ExactQty::new(1, 0, MeasUnit(6))),
            Err(UnitsError::UnregisteredConversion)
        );
        let q = ExactQty::new(12345, 4, u);
        let (out, r) = q.round_to(&policy(RoundingRule::HalfEven, 2)).unwrap();
        assert_eq!(out, ExactQty::new(123, 2, u));
        assert_eq!(r.input, RoundingInput::Exact(q));
        assert_eq!(
            ExactQty::new(3048, 4, u).rescale_exact(3),
            Err(UnitsError::UndeclaredRounding)
        );
    }
    #[test]
    fn definitional_conversions_are_exact_and_preserve_basis() {
        let reg = UnitRegistry::embedded().unwrap();
        let none = BasisSet::new();
        let ft = reg
            .convert_exact(ExactQty::new(1, 0, MeasUnit(6)), &none, "ft-to-m", 4, None)
            .unwrap();
        assert_eq!(ft.value, ExactQty::new(3048, 4, MeasUnit(5)));
        assert!(ft.rounding.is_none());
        let lb = reg
            .convert_exact(
                ExactQty::new(1, 0, MeasUnit(2)),
                &MassGreen::tags(),
                "lb-to-kg",
                8,
                None,
            )
            .unwrap();
        assert_eq!(lb.value, ExactQty::new(45359237, 8, MeasUnit(1)));
        let inches = reg
            .convert_exact(
                ExactQty::new(12, 0, MeasUnit(7)),
                &none,
                "in-to-ft",
                0,
                None,
            )
            .unwrap();
        assert_eq!(inches.value, ExactQty::new(1, 0, MeasUnit(6)));
        assert_eq!(
            reg.convert_exact(ExactQty::new(1, 0, MeasUnit(7)), &none, "in-to-ft", 0, None),
            Err(UnitsError::UndeclaredRounding)
        );
        let bases = [
            BasisTag::Rule(RuleEditionId("doyle.v1".into())),
            BasisTag::Merch(MerchSpecId("logs.16ft".into())),
        ]
        .into_iter()
        .collect();
        let bf = reg
            .convert_exact(
                ExactQty::new(1, 0, MeasUnit(17)),
                &bases,
                "mbf-to-bf",
                0,
                None,
            )
            .unwrap();
        assert_eq!(bf.value, ExactQty::new(1000, 0, MeasUnit(16)));
        assert_eq!(bf.bases, bases);
        assert!(
            reg.convert_exact(
                ExactQty::new(1, 0, MeasUnit(17)),
                &none,
                "mbf-to-bf",
                0,
                None
            )
            .is_err()
        );
    }
    #[test]
    fn conversion_rounding_is_explicit_and_replayable() {
        let reg = UnitRegistry::embedded().unwrap();
        let bases = BasisSet::new();
        let r = policy(RoundingRule::HalfEven, 4);
        let out = reg
            .convert_exact(
                ExactQty::new(1, 0, MeasUnit(7)),
                &bases,
                "in-to-ft",
                4,
                Some(&r),
            )
            .unwrap();
        assert_eq!(out.value.mantissa, 833);
        let record = out.rounding.unwrap();
        // Canonical 1/12 fraction, positive sign and one u32 limb each.
        assert_eq!(
            record.input,
            RoundingInput::Fraction(vec![0, 1, 0, 1, 0, 0, 0, 0, 1, 0, 12, 0, 0, 0])
        );
        assert_eq!(record.output, out.value);
    }
    #[test]
    fn exact_and_rounded_inverse_conversions_preserve_declared_precision() {
        let reg = UnitRegistry::embedded().unwrap();
        let none = BasisSet::new();
        for n in -200_i128..=200 {
            let ft = ExactQty::new(n, 0, MeasUnit(6));
            let metres = reg.convert_exact(ft, &none, "ft-to-m", 4, None).unwrap();
            assert_eq!(
                reg.invert_exact(metres.value, &none, "ft-to-m", 0, None)
                    .unwrap()
                    .value,
                ft
            );
            let inches = ExactQty::new(n, 2, MeasUnit(7));
            let feet = reg
                .convert_exact(
                    inches,
                    &none,
                    "in-to-ft",
                    12,
                    Some(&policy(RoundingRule::HalfEven, 12)),
                )
                .unwrap();
            let back = reg
                .invert_exact(
                    feet.value,
                    &none,
                    "in-to-ft",
                    2,
                    Some(&policy(RoundingRule::HalfEven, 2)),
                )
                .unwrap();
            assert_eq!(back.value, inches);
        }
    }
    #[test]
    fn invalid_rounding_site_and_adversarial_scales_fail_closed() {
        let u = MeasUnit(5);
        let invalid = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId(" ".into()),
        };
        assert_eq!(
            ExactQty::from_f64(1.0, u, Some(&invalid)),
            Err(UnitsError::UndeclaredRounding)
        );
        assert_eq!(
            ExactQty::from_f64(1.0, u, Some(&policy(RoundingRule::HalfEven, 255))),
            Err(UnitsError::Overflow)
        );
        assert_eq!(
            ExactQty::new(i128::MIN, 255, u)
                .round_to(&policy(RoundingRule::Floor, 0))
                .unwrap()
                .0
                .mantissa,
            -1
        );
        assert_eq!(
            ExactQty::new(i128::MAX, 0, u).checked_add(ExactQty::new(i128::MIN, 0, u)),
            Ok(ExactQty::new(-1, 0, u))
        );
        assert_eq!(
            ExactQty::new(10_i128.pow(37), 37, u).checked_sub(ExactQty::new(1, 0, u)),
            Ok(ExactQty::new(0, 37, u))
        );
    }
    /// Round `value` from its exact decimal expansion, or `None` outside i128. A finite f64
    /// `m * 2^-k` has exactly `k` fractional decimal digits, so that precision prints it in full.
    fn rounded_expansion(value: f64, scale: usize, rule: RoundingRule) -> Option<i128> {
        let exponent = ((value.to_bits() >> 52) & 0x7ff).max(1) as usize;
        let digits = 1075_usize.saturating_sub(exponent);
        let text = format!("{:.digits$}", value.abs());
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let (kept, rest) = fraction.split_at(scale.min(fraction.len()));
        let truncated = format!("{whole}{kept}{}", "0".repeat(scale - kept.len()));
        let inexact = rest.bytes().any(|b| b != b'0');
        let half = match rest.as_bytes() {
            [b'5', tail @ ..] if tail.iter().all(|&b| b == b'0') => Ordering::Equal,
            [b'5'..=b'9', ..] => Ordering::Greater,
            _ => Ordering::Less,
        };
        let negative = value.is_sign_negative();
        let away = match rule {
            RoundingRule::HalfUp => half.is_gt() || half.is_eq() && !negative,
            RoundingRule::HalfDown => half.is_gt() || half.is_eq() && negative,
            RoundingRule::HalfEven => {
                half.is_gt() || half.is_eq() && truncated.ends_with(['1', '3', '5', '7', '9'])
            }
            RoundingRule::HalfAwayFromZero => half.is_ge(),
            RoundingRule::HalfTowardZero => half.is_gt(),
            RoundingRule::Ceiling => inexact && !negative,
            RoundingRule::Floor => inexact && negative,
            RoundingRule::TowardZero => false,
            RoundingRule::AwayFromZero => inexact,
        };
        let magnitude = truncated
            .parse::<u128>()
            .ok()?
            .checked_add(u128::from(away))?;
        if negative {
            0_i128.checked_sub_unsigned(magnitude)
        } else {
            i128::try_from(magnitude).ok()
        }
    }
    #[test]
    fn from_f64_matches_the_exact_decimal_expansion_100k() {
        let mut s: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = || -> u64 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let (mut rounded, mut overflowed) = (0_u32, 0_u32);
        for i in 0..100_000_usize {
            let bits = next();
            let value = match i % 4 {
                // Any finite bit pattern: subnormals, both zeros and values far beyond i128.
                0 if i % 1_000 == 0 => f64::from_bits(bits & (1 << 63)),
                0 if i % 100 == 0 => f64::from_bits(bits & !(0x7ff << 52)),
                0 => f64::from_bits(bits),
                // Ties: a few odd sixteenths.
                1 => ((bits % 4_001) as f64 - 2_000.0) / 16.0,
                // Magnitudes from 2^-70 to 2^129.
                _ => {
                    let exponent = 1023 - 70 + next() % 200;
                    f64::from_bits(bits & !(0x7ff << 52) | exponent << 52)
                }
            };
            if !value.is_finite() {
                continue;
            }
            let rule = RoundingRule::ALL[(next() % 9) as usize];
            let scale = (next() % 25) as u8;
            let got = ExactQty::from_f64(value, MeasUnit(21), Some(&policy(rule, scale)));
            if let Some(mantissa) = rounded_expansion(value, usize::from(scale), rule) {
                let expected = ExactQty::new(mantissa, scale, MeasUnit(21));
                assert_eq!(got.unwrap().0, expected, "{value:e} {rule:?} at {scale}");
                rounded += 1;
            } else {
                assert_eq!(got, Err(UnitsError::Overflow), "{value:e} at {scale}");
                overflowed += 1;
            }
        }
        assert!(
            rounded > 70_000 && overflowed > 5_000,
            "{rounded} {overflowed}"
        );
    }
    #[test]
    fn dyadic_values_match_an_independent_i128_rounding_oracle() {
        for n in -100_i128..=100 {
            for power in 1..=10 {
                for scale in 0..=6_u8 {
                    let den = 1_i128 << power;
                    let scaled = n.unsigned_abs() * 10_u128.pow(scale as u32);
                    let q = scaled / den as u128;
                    let rem = scaled % den as u128;
                    let rounded = q + u128::from(
                        rem * 2 > den as u128 || (rem * 2 == den as u128 && q % 2 == 1),
                    );
                    let expected = if n < 0 {
                        -(rounded as i128)
                    } else {
                        rounded as i128
                    };
                    let v = n as f64 / den as f64;
                    assert_eq!(
                        ExactQty::from_f64(
                            v,
                            MeasUnit(21),
                            Some(&policy(RoundingRule::HalfEven, scale))
                        )
                        .unwrap()
                        .0
                        .mantissa,
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn tc_to_tco2e_round_trip_and_rules() {
        let reg = UnitRegistry::embedded().unwrap();
        let row = reg.constant("tc-to-tco2e").expect("tc-to-tco2e row");
        assert_eq!(row.from, MeasUnit(19));
        assert_eq!(row.to, MeasUnit(20));
        assert_eq!(row.factor, crate::units::Ratio::new(11, 3).unwrap());
        let ed = row.rule_edition.clone().expect("edition required");
        let with_rule: BasisSet = [BasisTag::Rule(ed)].into_iter().collect();
        let no_rule = BasisSet::new();

        // 3 tC -> 11 tCO2e exact, and back to 3 tC exact.
        let tc = ExactQty::new(3, 0, MeasUnit(19));
        let co2 = reg
            .convert_exact(tc, &with_rule, "tc-to-tco2e", 0, None)
            .expect("exact with edition");
        assert_eq!(co2.value, ExactQty::new(11, 0, MeasUnit(20)));
        assert!(co2.rounding.is_none());
        let back = reg
            .invert_exact(co2.value, &with_rule, "tc-to-tco2e", 0, None)
            .expect("exact inverse");
        assert_eq!(back.value, tc);

        // Missing Rule basis refuses 107.
        assert_eq!(
            reg.convert_exact(tc, &no_rule, "tc-to-tco2e", 0, None),
            Err(UnitsError::UndeclaredUnitOrBasis)
        );

        // Combining tC + tCO2e refuses 109.
        let a = reg.bind_exact(tc, with_rule.clone()).unwrap();
        let b = reg.bind_exact(co2.value, with_rule).unwrap();
        assert_eq!(a.checked_add(&b), Err(UnitsError::UnregisteredConversion));
    }

    #[test]
    fn p8_exact_scale_golden() {
        use crate::canonical;
        use crate::units::{BasisTag, QtySpec};
        let q = ExactQty::new(3048, 4, MeasUnit(5));
        let bytes = canonical::to_bytes(&q).unwrap();
        assert_eq!(
            bytes.as_slice(),
            include_bytes!("../../tests/golden/units/exact_qty.json").as_slice()
        );
        let decoded: ExactQty = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, q);

        let spec = QtySpec {
            unit: MeasUnit(7),
            bases: [BasisTag::Green, BasisTag::OutsideBark]
                .into_iter()
                .collect(),
            scale: Some(4),
        };
        let sbytes = canonical::to_bytes(&spec).unwrap();
        assert_eq!(
            sbytes.as_slice(),
            include_bytes!("../../tests/golden/units/exact_qtyspec.json").as_slice()
        );
        let sdecoded: QtySpec = canonical::from_bytes(&sbytes).unwrap();
        assert_eq!(sdecoded, spec);
    }

    #[test]
    fn constant_roundtrip_within_one_unit_10k() {
        let reg = UnitRegistry::embedded().unwrap();
        let mut s: u64 = 0x517c_c1b7_2722_0a95;
        let mut next = || -> u64 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        // For contractive factors (factor < 1), inverting a rounded intermediate scales forward
        // rounding error by den/num; carrying `extra` digits where 10^extra >= ceil(den/num)
        // bounds total round-trip deviation strictly to <= 1 unit at the declared source scale.
        let cases: &[(&str, u8, BasisSet)] = &[
            ("ft-to-m", 1, BasisSet::new()),
            ("lb-to-kg", 1, MassGreen::tags()),
            ("in-to-ft", 2, BasisSet::new()),
            (
                "mbf-to-bf",
                0,
                [
                    BasisTag::Rule(RuleEditionId("doyle.v1".into())),
                    BasisTag::Merch(MerchSpecId("logs.16ft".into())),
                ]
                .into_iter()
                .collect(),
            ),
            (
                "tc-to-tco2e",
                0,
                [BasisTag::Rule(RuleEditionId("ipcc-ar6-molar-44-12".into()))]
                    .into_iter()
                    .collect(),
            ),
        ];
        for (cid, extra, bases) in cases {
            let row = reg.constant(cid).expect("constant row");
            for i in 0..2_000_u32 {
                let scale = (i % 13) as u8;
                let mid_scale = scale + *extra;
                let mag = (next() % 1_000_000) as i128;
                let mantissa = if next() & 1 == 0 { mag } else { -mag };
                let src = ExactQty::new(mantissa, scale, row.from);
                let rf = policy(RoundingRule::HalfEven, mid_scale);
                let rr = policy(RoundingRule::HalfEven, scale);
                let fwd = reg
                    .convert_exact(src, bases, cid, mid_scale, Some(&rf))
                    .expect("forward");
                let rev = reg
                    .invert_exact(fwd.value, bases, cid, scale, Some(&rr))
                    .expect("inverse");
                let dev = (rev.value.mantissa - src.mantissa).abs();
                assert!(
                    dev <= 1,
                    "constant {cid} scale {scale} mantissa {mantissa} deviated by {dev}"
                );
            }
        }
    }
}
