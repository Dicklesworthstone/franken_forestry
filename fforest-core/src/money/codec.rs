//! Canonical P-8 money DTOs; decoding does not grant external FA admission.
use super::{
    Compounding, DatedCash, DayCount, DiscountBounds, DiscountRecord, FaUnitRef, Financing, Money,
    MoneyBasis, MoneyBasisId, MoneyRoundingRecord, PriceLevel, RateClaim, RateSource, Rounding,
    TaxBasis,
    wide::{DEFAULT_WORK_LIMIT, MAX_LIMBS, WideFrac, WideInt, WorkBudget},
};
use crate::{
    canonical::{self, Canonical, Error, Value, obj, require_fields, variant},
    ids::{Digest32, MethodEditionId, RefClassId, SourceId},
    time::ForestTime,
    units::{Ratio, RuleEditionId},
};
use std::cmp::Ordering;

fn field<'a>(value: &'a Value, name: &str) -> &'a Value {
    value.get(name).expect("validated field set")
}
fn one_variant(value: &Value) -> Result<(&str, &Value), Error> {
    let fields = value
        .as_object()
        .filter(|v| v.len() == 1)
        .ok_or_else(|| Error::new(0, "expected one-key enum variant"))?;
    Ok((&fields[0].0, &fields[0].1))
}
macro_rules! plain_enum {
    ($ty:ty, $($variant:ident),+ $(,)?) => {
        impl Canonical for $ty {
            fn to_value(&self) -> Value { Value::str(match self { $(Self::$variant => stringify!($variant),)+ }) }
            fn from_value(value: &Value) -> Result<Self, Error> {
                match value.as_str() { $(Some(stringify!($variant)) => Ok(Self::$variant),)+ _ => Err(Error::new(0, concat!("invalid ", stringify!($ty)))) }
            }
        }
    };
}
plain_enum!(Financing, Unlevered, Levered);
plain_enum!(Compounding, Annual, Continuous);
plain_enum!(DayCount, Act365Fixed, Act360, Act366, ActAct, Thirty360);

impl Canonical for PriceLevel {
    fn to_value(&self) -> Value {
        match self {
            Self::Nominal => Value::str("Nominal"),
            Self::Real { base, deflator } => variant(
                "Real",
                obj([("base", base.to_value()), ("deflator", deflator.to_value())]),
            ),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("Nominal") {
            return Ok(Self::Nominal);
        }
        let (name, payload) = one_variant(value)?;
        if name != "Real" {
            return Err(Error::new(0, "invalid PriceLevel"));
        }
        require_fields(payload, &["base", "deflator"])?;
        Ok(Self::Real {
            base: ForestTime::from_value(field(payload, "base"))?,
            deflator: SourceId::from_value(field(payload, "deflator"))?,
        })
    }
}
impl Canonical for TaxBasis {
    fn to_value(&self) -> Value {
        match self {
            Self::PreTax => Value::str("PreTax"),
            Self::AfterTax { entity, regime } => variant(
                "AfterTax",
                obj([("entity", entity.to_value()), ("regime", regime.to_value())]),
            ),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("PreTax") {
            return Ok(Self::PreTax);
        }
        let (name, payload) = one_variant(value)?;
        if name != "AfterTax" {
            return Err(Error::new(0, "invalid TaxBasis"));
        }
        require_fields(payload, &["entity", "regime"])?;
        let entity = String::from_value(field(payload, "entity"))?;
        if !crate::ids::valid_key(&entity) {
            return Err(Error::new(0, "invalid tax entity"));
        }
        Ok(Self::AfterTax {
            entity,
            regime: RuleEditionId::from_value(field(payload, "regime"))?,
        })
    }
}
impl Canonical for MoneyBasis {
    fn to_value(&self) -> Value {
        obj([
            ("level", self.level.to_value()),
            ("tax", self.tax.to_value()),
            ("financing", self.financing.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["financing", "level", "tax"])?;
        Ok(Self {
            level: PriceLevel::from_value(field(value, "level"))?,
            tax: TaxBasis::from_value(field(value, "tax"))?,
            financing: Financing::from_value(field(value, "financing"))?,
        })
    }
}
impl Canonical for MoneyBasisId {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        Digest32::from_value(value).map(Self)
    }
}
impl Canonical for FaUnitRef {
    fn to_value(&self) -> Value {
        obj([
            ("code", self.code.to_value()),
            ("version", self.version.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["code", "version"])?;
        let code = String::from_value(field(value, "code"))?;
        if !crate::ids::valid_key(&code) {
            return Err(Error::new(0, "invalid FA unit code"));
        }
        Ok(Self {
            code,
            version: u16::from_value(field(value, "version"))?,
        })
    }
}
impl Canonical for Money {
    fn to_value(&self) -> Value {
        obj([
            ("unit", self.unit.to_value()),
            ("basis", self.basis.to_value()),
            ("mantissa", self.mantissa.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["basis", "mantissa", "unit"])?;
        Ok(Self {
            unit: FaUnitRef::from_value(field(value, "unit"))?,
            basis: MoneyBasisId::from_value(field(value, "basis"))?,
            mantissa: i128::from_value(field(value, "mantissa"))?,
        })
    }
}
impl Canonical for DatedCash {
    fn to_value(&self) -> Value {
        obj([
            ("amount", self.amount.to_value()),
            ("settlement_at", self.settlement_at.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["amount", "settlement_at"])?;
        Ok(Self {
            amount: Money::from_value(field(value, "amount"))?,
            settlement_at: ForestTime::from_value(field(value, "settlement_at"))?,
        })
    }
}
impl Canonical for RateSource {
    fn to_value(&self) -> Value {
        match self {
            Self::OwnerHurdle => Value::str("OwnerHurdle"),
            Self::Market => Value::str("Market"),
            Self::Assumed => Value::str("Assumed"),
            Self::RefClass(id) => variant("RefClass", id.to_value()),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("OwnerHurdle") => return Ok(Self::OwnerHurdle),
            Some("Market") => return Ok(Self::Market),
            Some("Assumed") => return Ok(Self::Assumed),
            _ => {}
        }
        let (name, payload) = one_variant(value)?;
        if name != "RefClass" {
            return Err(Error::new(0, "invalid RateSource"));
        }
        Ok(Self::RefClass(RefClassId::from_value(payload)?))
    }
}
impl Canonical for RateClaim {
    fn to_value(&self) -> Value {
        obj([
            ("value", self.value.to_value()),
            ("basis", self.basis.to_value()),
            ("valuation_at", self.valuation_at.to_value()),
            ("compounding", self.compounding.to_value()),
            ("day_count", self.day_count.to_value()),
            ("source", self.source.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "basis",
                "compounding",
                "day_count",
                "source",
                "valuation_at",
                "value",
            ],
        )?;
        Ok(Self {
            value: Ratio::from_value(field(value, "value"))?,
            basis: MoneyBasisId::from_value(field(value, "basis"))?,
            valuation_at: ForestTime::from_value(field(value, "valuation_at"))?,
            compounding: Compounding::from_value(field(value, "compounding"))?,
            day_count: DayCount::from_value(field(value, "day_count"))?,
            source: RateSource::from_value(field(value, "source"))?,
        })
    }
}
fn read_fraction(value: &Value, work: &mut WorkBudget) -> Result<Vec<u8>, Error> {
    let text = value
        .as_str()
        .ok_or_else(|| Error::new(0, "fraction must be hex"))?;
    if text.len() > 2 * (6 + 8 * MAX_LIMBS) {
        return Err(Error::new(0, "fraction exceeds limb cap"));
    }
    let bytes = canonical::read_hex_bytes(value)?;
    WideFrac::from_bytes(&bytes, work).map_err(|e| Error::new(0, e.to_string()))?;
    Ok(bytes)
}
impl Canonical for MoneyRoundingRecord {
    fn to_value(&self) -> Value {
        obj([
            ("rounding", self.rounding.to_value()),
            ("input", canonical::hex_bytes(&self.input)),
            ("output", self.output.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["rounding", "input", "output"])?;
        let rounding = Rounding::from_value(field(value, "rounding"))?;
        let output = Money::from_value(field(value, "output"))?;
        let mut work = WorkBudget::default();
        let input = read_fraction(field(value, "input"), &mut work)?;
        let factor = WideInt::from_u128(10)
            .pow(u128::from(rounding.scale), &mut work)
            .map_err(|e| Error::new(0, e.to_string()))?;
        let factor = WideFrac::new(factor, WideInt::from_u128(1), &mut work)
            .map_err(|e| Error::new(0, e.to_string()))?;
        let rounded = WideFrac::from_bytes(&input, &mut work)
            .and_then(|v| v.mul(&factor, &mut work))
            .and_then(|v| v.round(rounding.rule, &mut work))
            .map_err(|e| Error::new(0, e.to_string()))?;
        if rounded != output.mantissa {
            return Err(Error::new(
                0,
                "money rounding record does not prove its output",
            ));
        }
        Ok(Self {
            rounding,
            input,
            output,
        })
    }
}
impl Canonical for DiscountBounds {
    fn to_value(&self) -> Value {
        match self {
            Self::Exact(bytes) => variant("Exact", canonical::hex_bytes(bytes)),
            Self::Outward { lo, hi } => variant(
                "Outward",
                obj([
                    ("lo", canonical::hex_bytes(lo)),
                    ("hi", canonical::hex_bytes(hi)),
                ]),
            ),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let (name, payload) = one_variant(value)?;
        let mut work = WorkBudget::default();
        match name {
            "Exact" => Ok(Self::Exact(read_fraction(payload, &mut work)?)),
            "Outward" => {
                require_fields(payload, &["hi", "lo"])?;
                let lo = read_fraction(field(payload, "lo"), &mut work)?;
                let hi = read_fraction(field(payload, "hi"), &mut work)?;
                let low = WideFrac::from_bytes(&lo, &mut work)
                    .map_err(|e| Error::new(0, e.to_string()))?;
                let high = WideFrac::from_bytes(&hi, &mut work)
                    .map_err(|e| Error::new(0, e.to_string()))?;
                if low
                    .cmp(&high, &mut work)
                    .map_err(|e| Error::new(0, e.to_string()))?
                    == Ordering::Greater
                {
                    return Err(Error::new(0, "inverted discount bounds"));
                }
                Ok(Self::Outward { lo, hi })
            }
            _ => Err(Error::new(0, "invalid DiscountBounds")),
        }
    }
}
impl Canonical for DiscountRecord {
    fn to_value(&self) -> Value {
        obj([
            ("inputs", self.inputs.to_value()),
            ("compounding", self.compounding.to_value()),
            ("method", self.method.to_value()),
            ("work_limit", self.work_limit.to_value()),
            ("work_used", self.work_used.to_value()),
            ("bounds", self.bounds.to_value()),
            ("rounding", self.rounding.to_value()),
            ("mantissa", self.mantissa.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "bounds",
                "compounding",
                "inputs",
                "mantissa",
                "method",
                "rounding",
                "work_limit",
                "work_used",
            ],
        )?;
        let record = Self {
            inputs: Digest32::from_value(field(value, "inputs"))?,
            compounding: Compounding::from_value(field(value, "compounding"))?,
            method: MethodEditionId::from_value(field(value, "method"))?,
            work_limit: u64::from_value(field(value, "work_limit"))?,
            work_used: u64::from_value(field(value, "work_used"))?,
            bounds: DiscountBounds::from_value(field(value, "bounds"))?,
            rounding: Rounding::from_value(field(value, "rounding"))?,
            mantissa: i128::from_value(field(value, "mantissa"))?,
        };
        if record.method.as_str() != "discount-v1"
            || record.work_limit > DEFAULT_WORK_LIMIT
            || record.work_used > record.work_limit
        {
            return Err(Error::new(0, "invalid discount method or work evidence"));
        }
        let mut work = WorkBudget::default();
        let factor = WideFrac::new(
            WideInt::from_u128(10)
                .pow(u128::from(record.rounding.scale), &mut work)
                .map_err(|e| Error::new(0, e.to_string()))?,
            WideInt::from_u128(1),
            &mut work,
        )
        .map_err(|e| Error::new(0, e.to_string()))?;
        let endpoints = match &record.bounds {
            DiscountBounds::Exact(bytes) => vec![bytes],
            DiscountBounds::Outward { lo, hi } => vec![lo, hi],
        };
        for bytes in endpoints {
            let value = WideFrac::from_bytes(bytes, &mut work)
                .and_then(|v| v.mul(&factor, &mut work))
                .and_then(|v| v.round(record.rounding.rule, &mut work))
                .map_err(|e| Error::new(0, e.to_string()))?;
            if value != record.mantissa {
                return Err(Error::new(
                    0,
                    "discount bounds do not prove the posted mantissa",
                ));
            }
        }
        Ok(record)
    }
}
