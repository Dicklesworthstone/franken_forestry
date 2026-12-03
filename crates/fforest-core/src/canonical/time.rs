//! Canonical S0 time forms (§8.5, §10.6, BD-031/BD-058).

use super::{Canonical, Error, Value, obj, require_fields, variant};
use crate::time::{ForestTime, PeriodId, PeriodKind, TimeInterval, YearFraction};

/// ForestTime's persisted form is its exact signed microsecond count.
pub fn forest_time(value: ForestTime) -> Value {
    Value::Int(i128::from(value.as_micros()))
}

impl Canonical for ForestTime {
    fn to_value(&self) -> Value {
        forest_time(*self)
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        i64::from_value(value).map(Self::from_micros)
    }
}

impl Canonical for YearFraction {
    fn to_value(&self) -> Value {
        obj([
            ("num", self.num().to_value()),
            ("den", self.den().to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["num", "den"])?;
        let num = i128::from_value(value.get("num").expect("validated field set"))?;
        let den = u64::from_value(value.get("den").expect("validated field set"))?;
        let fraction = Self::new_checked(num, den)
            .map_err(|e| Error::new(0, format!("invalid YearFraction: {e}")))?;
        if fraction.num() != num || fraction.den() != den {
            return Err(Error::new(0, "YearFraction is not reduced"));
        }
        Ok(fraction)
    }
}

impl Canonical for TimeInterval {
    fn to_value(&self) -> Value {
        obj([
            ("start", self.start().to_value()),
            ("end", self.end().to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["start", "end"])?;
        let start = ForestTime::from_value(value.get("start").expect("validated field set"))?;
        let end = ForestTime::from_value(value.get("end").expect("validated field set"))?;
        Self::new(start, end).map_err(|e| Error::new(0, format!("invalid TimeInterval: {e}")))
    }
}

impl Canonical for PeriodKind {
    fn to_value(&self) -> Value {
        match self {
            Self::Month(m) => variant("Month", m.to_value()),
            Self::Quarter(q) => variant("Quarter", q.to_value()),
            Self::Year => Value::str("Year"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("Year") {
            return Ok(Self::Year);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| Error::new(0, "PeriodKind must be Year or a one-key variant"))?;
        let kind = match fields[0].0.as_str() {
            "Month" => Self::Month(u8::from_value(&fields[0].1)?),
            "Quarter" => Self::Quarter(u8::from_value(&fields[0].1)?),
            _ => return Err(Error::new(0, "unknown PeriodKind variant")),
        };
        if !kind.is_valid() {
            return Err(Error::new(0, "invalid PeriodKind value"));
        }
        Ok(kind)
    }
}

impl Canonical for PeriodId {
    fn to_value(&self) -> Value {
        obj([
            ("kind", self.kind.to_value()),
            ("year", self.year.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["kind", "year"])?;
        let id = Self {
            year: u16::from_value(value.get("year").expect("validated field set"))?,
            kind: PeriodKind::from_value(value.get("kind").expect("validated field set"))?,
        };
        id.validate()
            .map_err(|e| Error::new(0, format!("invalid PeriodId: {e}")))?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};

    #[test]
    fn forest_time_exact_integer_goldens() {
        for micros in [0, -1, 1735689600000000, i64::MAX, i64::MIN] {
            let value = ForestTime::from_micros(micros);
            let bytes = to_bytes(&value).unwrap();
            assert_eq!(bytes, micros.to_string().as_bytes());
            assert_eq!(from_bytes::<ForestTime>(&bytes).unwrap(), value);
        }
        for input in [
            r#""0""#,
            "0.0",
            "9223372036854775808",
            "-9223372036854775809",
        ] {
            assert_eq!(
                from_bytes::<ForestTime>(input.as_bytes())
                    .unwrap_err()
                    .code(),
                218
            );
        }
    }

    #[test]
    fn year_fraction_exact_reduced_goldens() {
        for input in [
            r#"{"den":31104000000000,"num":"1"}"#,
            r#"{"den":138506112000000000,"num":"17617"}"#,
            r#"{"den":1,"num":"0"}"#,
            r#"{"den":1,"num":"-170141183460469231731687303715884105728"}"#,
        ] {
            let value = from_bytes::<YearFraction>(input.as_bytes()).unwrap();
            assert_eq!(to_bytes(&value).unwrap(), input.as_bytes());
            assert_eq!(YearFraction::from_value(&value.to_value()).unwrap(), value);
        }
    }

    #[test]
    fn year_fraction_alternate_spellings_and_invalid_bounds_refuse() {
        for input in [
            r#"{"den":4,"num":"2"}"#,
            r#"{"den":2,"num":"0"}"#,
            r#"{"den":1,"num":1}"#,
            r#"{"den":"1","num":"1"}"#,
            r#"{"den":1,"num":"01"}"#,
            r#"{"den":1,"num":"-0"}"#,
            r#"{"den":0,"num":"1"}"#,
            r#"{"den":7,"num":"1"}"#,
            r#"{"den":1,"num":"170141183460469231731687303715884105728"}"#,
            r#"{"den":1,"extra":null,"num":"1"}"#,
            r#"{"den":1}"#,
        ] {
            assert_eq!(
                from_bytes::<YearFraction>(input.as_bytes())
                    .unwrap_err()
                    .code(),
                218,
                "{input}"
            );
        }
    }

    #[test]
    fn time_interval_is_strictly_increasing_and_has_exact_fields() {
        let input = br#"{"end":20,"start":-1}"#;
        let value = from_bytes::<TimeInterval>(input).unwrap();
        assert_eq!(value.start().as_micros(), -1);
        assert_eq!(value.end().as_micros(), 20);
        assert_eq!(to_bytes(&value).unwrap(), input);
        for input in [
            r#"{"end":0,"start":0}"#,
            r#"{"end":-1,"start":0}"#,
            r#"{"end":20,"extra":null,"start":-1}"#,
            r#"{"end":20}"#,
        ] {
            assert!(
                from_bytes::<TimeInterval>(input.as_bytes()).is_err(),
                "{input}"
            );
        }
    }
}
