//! Explicit knownness (§8.4). A missing observation never supplies a zero,
//! an empty collection, or a negative finding.
use crate::canonical::{Canonical, Error, Value, variant};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Known<T> {
    Is(T),
    Unknown(UnknownWhy),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnknownWhy {
    NoEvidence,
    NoCrosswalkRow,
    OutsideMirror,
    Unrecorded,
}

impl Canonical for UnknownWhy {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::NoEvidence => "NoEvidence",
            Self::NoCrosswalkRow => "NoCrosswalkRow",
            Self::OutsideMirror => "OutsideMirror",
            Self::Unrecorded => "Unrecorded",
        })
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("NoEvidence") => Ok(Self::NoEvidence),
            Some("NoCrosswalkRow") => Ok(Self::NoCrosswalkRow),
            Some("OutsideMirror") => Ok(Self::OutsideMirror),
            Some("Unrecorded") => Ok(Self::Unrecorded),
            _ => Err(Error::new(0, "unknown knownness reason")),
        }
    }
}

impl<T: Canonical> Canonical for Known<T> {
    fn to_value(&self) -> Value {
        match self {
            Self::Is(value) => variant("Is", value.to_value()),
            Self::Unknown(reason) => variant("Unknown", reason.to_value()),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let fields = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "Known needs one variant"))?;
        match fields[0].0.as_str() {
            "Is" => Ok(Self::Is(T::from_value(&fields[0].1)?)),
            "Unknown" => Ok(Self::Unknown(UnknownWhy::from_value(&fields[0].1)?)),
            _ => Err(Error::new(0, "unknown Known variant")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};

    #[test]
    fn known_empty_and_zero_are_distinct_from_every_unknown_reason() {
        assert_eq!(to_bytes(&Known::Is(0_u32)).unwrap(), br#"{"Is":0}"#);
        assert_eq!(
            to_bytes(&Known::Is(Vec::<u32>::new())).unwrap(),
            br#"{"Is":[]}"#
        );
        for reason in [
            UnknownWhy::NoEvidence,
            UnknownWhy::NoCrosswalkRow,
            UnknownWhy::OutsideMirror,
            UnknownWhy::Unrecorded,
        ] {
            let absent = Known::<Vec<u32>>::Unknown(reason);
            assert_ne!(absent, Known::Is(Vec::new()));
            let bytes = to_bytes(&absent).unwrap();
            assert_eq!(from_bytes::<Known<Vec<u32>>>(&bytes).unwrap(), absent);
        }
    }

    #[test]
    fn codec_rejects_ambiguous_missing_or_unknown_tags() {
        for bytes in [
            br#"null"#.as_slice(),
            br#"{}"#,
            br#"{"Is":0,"Unknown":"NoEvidence"}"#,
            br#"{"Unknown":"missing"}"#,
            br#"{"Is":null}"#,
        ] {
            assert!(from_bytes::<Known<u32>>(bytes).is_err());
        }
        assert_eq!(
            from_bytes::<Known<Vec<u32>>>(br#"{"Unknown":"NoEvidence"}"#).unwrap(),
            Known::Unknown(UnknownWhy::NoEvidence)
        );
    }
}
