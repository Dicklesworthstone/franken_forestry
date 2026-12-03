//! P-8 forms for the implemented units and rounding DTOs (§10.6, BD-032/033).
//!
//! These codecs preserve wire data and do not grant registry admission.
//! In particular, decoding ExactQty does not validate its unit against a
//! registry or attach a measurement basis. Use UnitRegistry::bind_exact or
//! Qty::from_exact before arithmetic. No Canonical implementation is provided
//! for ExactValue or typed Qty, whose admission requires caller context.
//!
//! BasisTag's P-8 variants deliberately differ from the compact TOML strings:
//! a dynamic tag is {"Merch":"id"} or {"Rule":"id"}, never "Merch:id".

use super::{Canonical, Error, Value, obj, require_fields, unit_variant, variant};
use crate::ids::RoundingSiteId;
use crate::money::{Rounding, RoundingRule};
use crate::units::{
    BasisSet, BasisTag, ExactQty, Interval, MeasUnit, MerchSpecId, MoistureBasis, QtySpec,
    QtyValue, QuantityKind, Ratio, RuleEditionId, VolumeKind,
};

impl Canonical for Ratio {
    fn to_value(&self) -> Value {
        Value::Str(self.to_string())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let text = value
            .as_str()
            .ok_or_else(|| Error::new(0, "Ratio must be a reduced num/den string"))?;
        text.parse()
            .map_err(|e| Error::new(0, format!("invalid canonical Ratio: {e}")))
    }
}

/// MeasUnit is a raw registry reference; resolving that reference is a separate
/// admission step and cannot use an implicit global registry here.
impl Canonical for MeasUnit {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        u32::from_value(value).map(Self)
    }
}

impl Canonical for QuantityKind {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        let text = value
            .as_str()
            .ok_or_else(|| Error::new(0, "QuantityKind must be a variant name"))?;
        text.parse()
            .map_err(|_| Error::new(0, "unknown QuantityKind"))
    }
}

macro_rules! key_newtype {
    ($($ty:ident),+ $(,)?) => {$(
        impl Canonical for $ty {
            fn to_value(&self) -> Value {
                self.0.to_value()
            }

            fn from_value(value: &Value) -> Result<Self, Error> {
                let key = String::from_value(value)?;
                if !crate::ids::valid_key(&key) {
                    return Err(Error::new(0, concat!("invalid ", stringify!($ty), " Key")));
                }
                Ok(Self(key))
            }
        }
    )+};
}
key_newtype!(RuleEditionId, MerchSpecId);

impl Canonical for BasisTag {
    fn to_value(&self) -> Value {
        match self {
            Self::Merch(id) => variant("Merch", id.to_value()),
            Self::Rule(id) => variant("Rule", id.to_value()),
            tag => unit_variant(tag.to_string()),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match value {
            Value::Str(text) => match text.parse::<Self>() {
                Ok(Self::Merch(_) | Self::Rule(_)) => Err(Error::new(
                    0,
                    "dynamic BasisTag requires its P-8 variant object",
                )),
                Ok(tag) => Ok(tag),
                Err(_) => Err(Error::new(0, "unknown BasisTag")),
            },
            Value::Object(fields) if fields.len() == 1 => {
                let (name, payload) = &fields[0];
                match name.as_str() {
                    "Merch" => MerchSpecId::from_value(payload).map(Self::Merch),
                    "Rule" => RuleEditionId::from_value(payload).map(Self::Rule),
                    _ => Err(Error::new(0, "unknown dynamic BasisTag variant")),
                }
            }
            _ => Err(Error::new(0, "invalid BasisTag variant shape")),
        }
    }
}

// BasisSet is BTreeSet<BasisTag>; the common Canonical implementation checks
// uniqueness and the frozen Rust Ord sequence instead of sorting input.

impl Canonical for ExactQty {
    fn to_value(&self) -> Value {
        obj([
            ("mantissa", self.mantissa.to_value()),
            ("scale", self.scale.to_value()),
            ("unit", self.unit.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["mantissa", "scale", "unit"])?;
        Ok(Self::new(
            i128::from_value(value.get("mantissa").expect("validated field set"))?,
            u8::from_value(value.get("scale").expect("validated field set"))?,
            MeasUnit::from_value(value.get("unit").expect("validated field set"))?,
        ))
    }
}

impl Canonical for QtySpec {
    fn to_value(&self) -> Value {
        obj([
            ("unit", self.unit.to_value()),
            ("bases", self.bases.to_value()),
            ("scale", self.scale.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["unit", "bases", "scale"])?;
        Ok(Self {
            unit: MeasUnit::from_value(value.get("unit").expect("validated field set"))?,
            bases: BasisSet::from_value(value.get("bases").expect("validated field set"))?,
            scale: Option::<u8>::from_value(value.get("scale").expect("validated field set"))?,
        })
    }
}

impl Canonical for QtyValue {
    fn to_value(&self) -> Value {
        obj([
            ("v", self.v.to_value()),
            ("unit", self.unit.to_value()),
            ("bases", self.bases.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["v", "unit", "bases"])?;
        Ok(Self {
            v: f64::from_value(value.get("v").expect("validated field set"))?,
            unit: MeasUnit::from_value(value.get("unit").expect("validated field set"))?,
            bases: BasisSet::from_value(value.get("bases").expect("validated field set"))?,
        })
    }
}

impl<T: Canonical + PartialOrd> Canonical for Interval<T> {
    fn to_value(&self) -> Value {
        obj([("lo", self.lo().to_value()), ("hi", self.hi().to_value())])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["lo", "hi"])?;
        let lo = T::from_value(value.get("lo").expect("validated field set"))?;
        let hi = T::from_value(value.get("hi").expect("validated field set"))?;
        Self::new(lo, hi).map_err(|e| Error::new(0, format!("invalid Interval: {e}")))
    }
}

macro_rules! named_variants {
    ($ty:ident {$($name:ident),+ $(,)?}) => {
        impl Canonical for $ty {
            fn to_value(&self) -> Value {
                unit_variant(match self { $(Self::$name => stringify!($name)),+ })
            }

            fn from_value(value: &Value) -> Result<Self, Error> {
                match value.as_str() {
                    $(Some(stringify!($name)) => Ok(Self::$name),)+
                    _ => Err(Error::new(0, concat!("unknown ", stringify!($ty), " variant"))),
                }
            }
        }
    };
}
named_variants!(MoistureBasis { WetBasis, DryBasis });
named_variants!(VolumeKind { Solid, Stacked });
named_variants!(RoundingRule {
    HalfUp,
    HalfDown,
    HalfEven,
    HalfAwayFromZero,
    HalfTowardZero,
    Ceiling,
    Floor,
    TowardZero,
    AwayFromZero,
});

impl Canonical for Rounding {
    fn to_value(&self) -> Value {
        obj([
            ("rule", self.rule.to_value()),
            ("scale", self.scale.to_value()),
            ("site", self.site.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["rule", "scale", "site"])?;
        let rounding = Self {
            rule: RoundingRule::from_value(value.get("rule").expect("validated field set"))?,
            scale: u8::from_value(value.get("scale").expect("validated field set"))?,
            site: RoundingSiteId::from_value(value.get("site").expect("validated field set"))?,
        };
        rounding
            .validate()
            .map_err(|e| Error::new(0, format!("invalid Rounding: {e}")))?;
        Ok(rounding)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};
    use crate::units::{UnitRegistry, UnitsError};

    fn refuse<T: Canonical>(input: &str) {
        let Err(error) = from_bytes::<T>(input.as_bytes()) else {
            panic!("accepted invalid wire input {input}");
        };
        assert_eq!(error.code(), 218, "{input}");
    }

    fn golden<T: Canonical + PartialEq + std::fmt::Debug>(value: T, bytes: &str) {
        assert_eq!(to_bytes(&value).unwrap(), bytes.as_bytes());
        assert_eq!(from_bytes::<T>(bytes.as_bytes()).unwrap(), value);
    }

    #[test]
    fn ratio_uses_only_reduced_signed_num_den_strings() {
        for text in [
            "4/5",
            "0/1",
            "-3/20",
            "-9223372036854775808/1",
            "1/18446744073709551615",
        ] {
            golden(text.parse::<Ratio>().unwrap(), &format!("\"{text}\""));
        }
        for text in [
            "8/10",
            "+4/5",
            "4/-5",
            "04/5",
            "4 /5",
            "0/5",
            "-0/1",
            "4",
            "0.8",
            "4/0",
            "1/01",
            "9223372036854775808/1",
        ] {
            refuse::<Ratio>(&format!("\"{text}\""));
        }
        refuse::<Ratio>("0.8");
        refuse::<Ratio>(r#"{"den":5,"num":4}"#);
    }

    #[test]
    fn exact_qty_preserves_full_mantissa_and_declared_scale() {
        golden(
            ExactQty::new(3048, 4, MeasUnit(5)),
            r#"{"mantissa":"3048","scale":4,"unit":5}"#,
        );
        for mantissa in [i128::MIN, i128::MAX, 0, -150] {
            golden(
                ExactQty::new(mantissa, 255, MeasUnit(u32::MAX)),
                &format!(r#"{{"mantissa":"{mantissa}","scale":255,"unit":4294967295}}"#),
            );
        }
        let shorter = ExactQty::new(15, 1, MeasUnit(1));
        let declared = ExactQty::new(150, 2, MeasUnit(1));
        assert_ne!(to_bytes(&shorter).unwrap(), to_bytes(&declared).unwrap());
        assert_eq!(
            from_bytes::<ExactQty>(&to_bytes(&declared).unwrap()).unwrap(),
            declared
        );
        // Wire decoding alone never silently chooses or admits a registry.
        let raw =
            from_bytes::<ExactQty>(br#"{"mantissa":"1","scale":0,"unit":4294967295}"#).unwrap();
        assert_eq!(
            UnitRegistry::embedded()
                .unwrap()
                .bind_exact(raw, BasisSet::new()),
            Err(UnitsError::UndeclaredUnitOrBasis),
        );
    }

    #[test]
    fn exact_qty_rejects_alternate_numbers_fields_and_ranges() {
        for input in [
            r#"{"mantissa":3048,"scale":4,"unit":5}"#,
            r#"{"mantissa":"+1","scale":0,"unit":5}"#,
            r#"{"mantissa":"01","scale":0,"unit":5}"#,
            r#"{"mantissa":"-0","scale":0,"unit":5}"#,
            r#"{"mantissa":"1e0","scale":0,"unit":5}"#,
            r#"{"mantissa":"170141183460469231731687303715884105728","scale":0,"unit":5}"#,
            r#"{"mantissa":"1","scale":256,"unit":5}"#,
            r#"{"mantissa":"1","scale":-1,"unit":5}"#,
            r#"{"mantissa":"1","scale":"0","unit":5}"#,
            r#"{"mantissa":"1","scale":0,"unit":"5"}"#,
            r#"{"mantissa":"1","scale":0,"unit":4294967296}"#,
            r#"{"mantissa":"1","scale":0,"unit":-1}"#,
            r#"{"mantissa":"1","scale":0}"#,
            r#"{"extra":null,"mantissa":"1","scale":0,"unit":5}"#,
            r#"{"mantissa":"1","scale":0,"unit":5,"unit":5}"#,
        ] {
            refuse::<ExactQty>(input);
        }
    }

    #[test]
    fn quantity_kind_and_unit_newtype_use_their_declared_forms() {
        for &kind in QuantityKind::ALL {
            golden(kind, &format!("\"{}\"", kind.as_str()));
        }
        golden(MeasUnit(0), "0");
        golden(MeasUnit(u32::MAX), "4294967295");
        for bad in [r#""mass""#, r#""Unknown""#, "0", r#"{"Mass":null}"#] {
            refuse::<QuantityKind>(bad);
        }
        for bad in [r#""1""#, "-1", "1.0", "4294967296"] {
            refuse::<MeasUnit>(bad);
        }
    }

    #[test]
    fn basis_tags_follow_p8_variants_and_frozen_ord() {
        let bases: BasisSet = [
            BasisTag::Rule(RuleEditionId("doyle:2026".into())),
            BasisTag::OutsideBark,
            BasisTag::Merch(MerchSpecId("pulp-8ft".into())),
            BasisTag::Green,
        ]
        .into_iter()
        .collect();
        golden(
            bases,
            r#"["Green","OutsideBark",{"Merch":"pulp-8ft"},{"Rule":"doyle:2026"}]"#,
        );
        for name in [
            "Green",
            "OvenDry",
            "AtMoisture",
            "WetBasis",
            "DryBasis",
            "SgBasic",
            "SgAtMoisture",
            "SgOvenDryVolume",
            "InsideBark",
            "OutsideBark",
            "Solid",
            "Stacked",
        ] {
            golden(name.parse::<BasisTag>().unwrap(), &format!("\"{name}\""));
        }
        golden(
            BasisTag::Rule(RuleEditionId("édition: Québec 2026".into())),
            r#"{"Rule":"édition: Québec 2026"}"#,
        );
        for shorthand in ["Merch:pulp-8ft", "Rule:doyle:2026"] {
            assert_eq!(
                BasisTag::from_value(&Value::str(shorthand))
                    .unwrap_err()
                    .code(),
                218,
            );
        }
        for bad in [
            r#""Merch:pulp-8ft""#,
            r#""Rule:doyle:2026""#,
            r#""green""#,
            r#"{"Green":null}"#,
            r#"{"Merch":""}"#,
            r#"{"Rule":" "}"#,
            r#"{"Rule":"bad\nkey"}"#,
            r#"{"Merch":7}"#,
            r#"{"Merch":"logs","Rule":"doyle"}"#,
        ] {
            refuse::<BasisTag>(bad);
        }
        for bad in [
            r#"["OutsideBark","Green"]"#,
            r#"["Green","Green"]"#,
            r#"[{"Rule":"a"},{"Merch":"z"}]"#,
            r#"[{"Rule":"b"},{"Rule":"a"}]"#,
        ] {
            refuse::<BasisSet>(bad);
        }
    }

    #[test]
    fn quantity_wire_objects_keep_basis_and_explicit_optional_scale() {
        let bases = [BasisTag::Green, BasisTag::OutsideBark]
            .into_iter()
            .collect();
        let spec = QtySpec {
            unit: MeasUnit(7),
            bases,
            scale: None,
        };
        golden(
            spec.clone(),
            std::str::from_utf8(include_bytes!(
                "../../tests/golden/units/qtyspec.json"
            ))
            .unwrap(),
        );
        golden(
            QtySpec {
                scale: Some(4),
                ..spec
            },
            r#"{"bases":["Green","OutsideBark"],"scale":4,"unit":7}"#,
        );
        golden(
            QtyValue {
                v: 0.3048,
                unit: MeasUnit(5),
                bases: BasisSet::new(),
            },
            std::str::from_utf8(include_bytes!(
                "../../tests/golden/units/qtyvalue.json"
            ))
            .unwrap(),
        );
        for bad in [
            r#"{"bases":[],"unit":5}"#,
            r#"{"bases":[],"scale":"4","unit":5}"#,
            r#"{"bases":[],"extra":null,"scale":null,"unit":5}"#,
        ] {
            refuse::<QtySpec>(bad);
        }
        refuse::<QtyValue>(r#"{"bases":[],"unit":5,"v":9007199254740993}"#);
        refuse::<QtyValue>(r#"{"bases":[],"unit":5,"v":"1"}"#);
        let invalid = QtyValue {
            v: f64::NAN,
            unit: MeasUnit(5),
            bases: BasisSet::new(),
        };
        assert_eq!(to_bytes(&invalid).unwrap_err().code(), 218);
    }

    #[test]
    fn interval_wire_is_ordered_and_uses_every_field() {
        golden(
            Interval::new(Ratio::new(-3, 20).unwrap(), Ratio::new(4, 5).unwrap()).unwrap(),
            r#"{"hi":"4/5","lo":"-3/20"}"#,
        );
        golden(Interval::new(10_i64, 20).unwrap(), r#"{"hi":20,"lo":10}"#);
        golden(Interval::new(10_i64, 10).unwrap(), r#"{"hi":10,"lo":10}"#);
        for bad in [
            r#"{"hi":10,"lo":20}"#,
            r#"{"hi":20}"#,
            r#"{"extra":null,"hi":20,"lo":10}"#,
        ] {
            refuse::<Interval<i64>>(bad);
        }
    }

    #[test]
    fn rounding_uses_names_and_never_a_default() {
        let names = [
            "HalfUp",
            "HalfDown",
            "HalfEven",
            "HalfAwayFromZero",
            "HalfTowardZero",
            "Ceiling",
            "Floor",
            "TowardZero",
            "AwayFromZero",
        ];
        for (&rule, name) in RoundingRule::ALL.iter().zip(names) {
            golden(rule, &format!("\"{name}\""));
            refuse::<RoundingRule>(&(rule as u8).to_string());
        }
        golden(
            Rounding {
                rule: RoundingRule::HalfEven,
                scale: 17,
                site: RoundingSiteId::new("test.exact").unwrap(),
            },
            r#"{"rule":"HalfEven","scale":17,"site":"test.exact"}"#,
        );
        for bad in [
            r#"{"scale":17,"site":"test.exact"}"#,
            r#"{"rule":3,"scale":17,"site":"test.exact"}"#,
            r#"{"rule":"HalfEven","scale":17,"site":""}"#,
            r#"{"rule":"HalfEven","scale":256,"site":"test.exact"}"#,
            r#"{"extra":null,"rule":"HalfEven","scale":17,"site":"test.exact"}"#,
        ] {
            refuse::<Rounding>(bad);
        }
        golden(MoistureBasis::WetBasis, r#""WetBasis""#);
        golden(VolumeKind::Stacked, r#""Stacked""#);
    }

    #[test]
    fn outbound_public_tuple_keys_are_checked_recursively() {
        assert_eq!(to_bytes(&RuleEditionId("".into())).unwrap_err().code(), 218);
        assert_eq!(
            to_bytes(&MerchSpecId(" leading".into()))
                .unwrap_err()
                .code(),
            218
        );
        let invalid = BasisTag::Rule(RuleEditionId("bad\nkey".into()));
        assert_eq!(to_bytes(&invalid).unwrap_err().code(), 218);
        let bases: BasisSet = [invalid].into_iter().collect();
        let spec = QtySpec {
            unit: MeasUnit(16),
            bases,
            scale: Some(0),
        };
        assert_eq!(to_bytes(&spec).unwrap_err().code(), 218);
        assert_eq!(to_bytes(&Some(vec![spec])).unwrap_err().code(), 218);
        let rounding = Rounding {
            rule: RoundingRule::Floor,
            scale: 0,
            site: RoundingSiteId("".into()),
        };
        assert_eq!(to_bytes(&rounding).unwrap_err().code(), 218);
    }
}
