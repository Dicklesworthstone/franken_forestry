//! Exact arithmetic; the policy kernel never rounds or uses floating point.
use super::{CheckedPolicy, PolicyError, exhausted, invalid};
use crate::wire::{CmpOp, Scalar};
use fforest_core::{
    money::wide::{WideError, WideFrac, WideInt, WorkBudget},
    units::{ExactQty, Ratio},
};
use std::cmp::Ordering;

pub(super) const WIDE_WORK_LIMIT: u64 = 1 << 24;

pub(super) fn wide(error: WideError) -> PolicyError {
    match error {
        WideError::WorkLimit { .. } | WideError::LimbLimit | WideError::InvalidWorkLimit => {
            exhausted("arithmetic", "bounded exact arithmetic budget exhausted")
        }
        _ => invalid(
            "arithmetic",
            "zero divisor, overflow or nonrepresentable exact result",
        ),
    }
}
pub(super) fn compare(
    policy: &CheckedPolicy,
    op: CmpOp,
    a: &Scalar,
    b: &Scalar,
) -> Result<bool, PolicyError> {
    let ordering =
        match (a, b) {
            (Scalar::Bool(a), Scalar::Bool(b)) => a.cmp(b),
            (Scalar::Id(a), Scalar::Id(b)) => a.cmp(b),
            (Scalar::Ratio(a), Scalar::Ratio(b)) => a.cmp(b),
            (Scalar::Money(a), Scalar::Money(b)) => a
                .cmp_value(b, &policy.money, &policy.fa)
                .map_err(|_| invalid("arithmetic", "money coordinates differ"))?,
            (Scalar::Qty(a), Scalar::Qty(b)) => policy
                .bind_qty(*a)?
                .cmp_value(&policy.bind_qty(*b)?)
                .map_err(|_| invalid("arithmetic", "quantity coordinates differ"))?,
            _ => return Err(invalid("arithmetic", "comparison kinds differ")),
        };
    Ok(match op {
        CmpOp::Lt => ordering == Ordering::Less,
        CmpOp::Le => ordering != Ordering::Greater,
        CmpOp::Eq => ordering == Ordering::Equal,
        CmpOp::Ne => ordering != Ordering::Equal,
        CmpOp::Ge => ordering != Ordering::Less,
        CmpOp::Gt => ordering == Ordering::Greater,
    })
}

pub(super) fn add_sub(
    policy: &CheckedPolicy,
    a: &Scalar,
    b: &Scalar,
    subtract: bool,
) -> Result<Scalar, PolicyError> {
    let failure = || {
        invalid(
            "arithmetic",
            "exact addition/subtraction overflow or coordinate mismatch",
        )
    };
    match (a, b) {
        (Scalar::Ratio(a), Scalar::Ratio(b)) => {
            let value = if subtract {
                a.checked_sub(*b)
            } else {
                a.checked_add(*b)
            };
            value.map(Scalar::Ratio).ok_or_else(failure)
        }
        (Scalar::Money(a), Scalar::Money(b)) => {
            let value = if subtract {
                a.checked_sub(b, &policy.money, &policy.fa)
            } else {
                a.checked_add(b, &policy.money, &policy.fa)
            };
            value.map(Scalar::Money).map_err(|_| failure())
        }
        (Scalar::Qty(a), Scalar::Qty(b)) => {
            let a = policy.bind_qty(*a)?;
            let b = policy.bind_qty(*b)?;
            let value = if subtract {
                a.checked_sub(&b)
            } else {
                a.checked_add(&b)
            };
            value.map(|v| Scalar::Qty(v.value())).map_err(|_| failure())
        }
        _ => Err(failure()),
    }
}

fn fraction(value: &Scalar, work: &mut WorkBudget) -> Result<WideFrac, PolicyError> {
    match value {
        Scalar::Ratio(r) => Ok(WideFrac::from_ratio(*r)),
        Scalar::Money(m) => Ok(WideFrac::integer(m.mantissa)),
        Scalar::Qty(q) => WideFrac::new(
            WideInt::from_i128(q.mantissa),
            WideInt::from_u128(10)
                .pow(u128::from(q.scale), work)
                .map_err(wide)?,
            work,
        )
        .map_err(wide),
        _ => Err(invalid("arithmetic", "numeric scalar required")),
    }
}
fn exact_integer(value: &WideFrac, work: &mut WorkBudget) -> Result<i128, PolicyError> {
    let (q, r) = value
        .numerator()
        .div_rem(value.denominator(), work)
        .map_err(wide)?;
    if !r.is_zero() {
        return Err(invalid(
            "arithmetic",
            "money result requires undeclared rounding",
        ));
    }
    q.to_i128().map_err(wide)
}
fn ratio(value: &WideFrac) -> Result<Ratio, PolicyError> {
    let n = i64::try_from(value.numerator().to_i128().map_err(wide)?)
        .map_err(|_| invalid("arithmetic", "ratio numerator overflow"))?;
    let d = u64::try_from(value.denominator().to_i128().map_err(wide)?)
        .map_err(|_| invalid("arithmetic", "ratio denominator overflow"))?;
    Ratio::from_parts(n, d).map_err(|_| invalid("arithmetic", "invalid exact ratio"))
}
fn decimal(
    value: &WideFrac,
    original: ExactQty,
    work: &mut WorkBudget,
) -> Result<ExactQty, PolicyError> {
    // A reduced fraction has a finite decimal iff its denominator is 2^a 5^b.
    let mut remainder = value.denominator().clone();
    let mut places = 0_u16;
    for factor in [2_u128, 5] {
        let divisor = WideInt::from_u128(factor);
        let mut count = 0_u16;
        loop {
            let (q, r) = remainder.div_rem(&divisor, work).map_err(wide)?;
            if !r.is_zero() {
                break;
            }
            remainder = q;
            count = count
                .checked_add(1)
                .ok_or_else(|| invalid("arithmetic", "quantity scale overflow"))?;
            if count > u16::from(u8::MAX) {
                return Err(invalid("arithmetic", "quantity scale overflow"));
            }
        }
        places = places.max(count);
    }
    if remainder.to_i128().map_err(wide)? != 1 {
        return Err(invalid(
            "arithmetic",
            "quantity result requires undeclared rounding",
        ));
    }
    let scale = original
        .scale
        .max(u8::try_from(places).map_err(|_| invalid("arithmetic", "quantity scale overflow"))?);
    let power = WideInt::from_u128(10)
        .pow(u128::from(scale), work)
        .map_err(wide)?;
    let numerator = value.numerator().mul(&power, work).map_err(wide)?;
    let (mantissa, rem) = numerator.div_rem(value.denominator(), work).map_err(wide)?;
    if !rem.is_zero() {
        return Err(invalid("arithmetic", "non-exact quantity export"));
    }
    Ok(ExactQty::new(
        mantissa.to_i128().map_err(wide)?,
        scale,
        original.unit,
    ))
}
pub(super) fn multiply(
    policy: &CheckedPolicy,
    a: &Scalar,
    b: &Scalar,
    work: &mut WorkBudget,
) -> Result<Scalar, PolicyError> {
    let Scalar::Ratio(left) = a else {
        return Err(invalid(
            "arithmetic",
            "multiplication requires Ratio on the left",
        ));
    };
    if let Scalar::Ratio(right) = b {
        return left
            .checked_mul(*right)
            .map(Scalar::Ratio)
            .ok_or_else(|| invalid("arithmetic", "ratio multiplication overflow"));
    }
    let result = WideFrac::from_ratio(*left)
        .mul(&fraction(b, work)?, work)
        .map_err(wide)?;
    export_scaled(policy, &result, b, work)
}
pub(super) fn divide(
    policy: &CheckedPolicy,
    a: &Scalar,
    b: &Scalar,
    work: &mut WorkBudget,
) -> Result<Scalar, PolicyError> {
    if let (Scalar::Ratio(a), Scalar::Ratio(b)) = (a, b) {
        return a
            .checked_div(*b)
            .map(Scalar::Ratio)
            .ok_or_else(|| invalid("arithmetic", "ratio division overflow or zero divisor"));
    }
    let result = fraction(a, work)?
        .div(&fraction(b, work)?, work)
        .map_err(wide)?;
    if matches!(b, Scalar::Ratio(_)) {
        export_scaled(policy, &result, a, work)
    } else if a.kind() == b.kind() {
        Ok(Scalar::Ratio(ratio(&result)?))
    } else {
        Err(invalid("arithmetic", "division coordinates differ"))
    }
}
fn export_scaled(
    policy: &CheckedPolicy,
    value: &WideFrac,
    model: &Scalar,
    work: &mut WorkBudget,
) -> Result<Scalar, PolicyError> {
    match model {
        Scalar::Money(model) => {
            let mut result = model.clone();
            result.mantissa = exact_integer(value, work)?;
            Ok(Scalar::Money(result))
        }
        Scalar::Qty(model) => {
            let value = decimal(value, *model, work)?;
            policy.bind_qty(value)?;
            Ok(Scalar::Qty(value))
        }
        Scalar::Ratio(_) => Ok(Scalar::Ratio(ratio(value)?)),
        _ => Err(invalid("arithmetic", "numeric scalar required")),
    }
}
