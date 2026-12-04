//! S0 evidence and distribution DTOs (§7.4/§8.4, parts of BD-042/047).
//! These values describe inputs; constructing or decoding one grants no
//! calibration, measurement authority, predictive-law admission or claim class.

use super::{ExactQty, Ratio};
use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use crate::ids::{AoaId, Digest32};
use crate::time::Days;
use std::fmt;

/// Evidence classes form the NL-2 partial order, not a Rust total order.
/// The meet operation belongs to `fforest_claim::claim::evidence`.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub enum EvidenceClass {
    Measured,
    Derived,
    ModelledCalibrated,
    ModelledUncalibrated,
    Transferred { aoa: AoaId },
    Elicited,
    Assumed,
    Assertion,
}

/// S0 measurand-family tag (§8.4, §11.4; BD-052).
/// Declaration order defines canonical ascending set order in `EpistemicFold`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum FamilyKind {
    World,
    Contract,
    Counterfactual,
    PopulationEffect,
    ModelContrast,
}

impl FamilyKind {
    pub const ALL: [Self; 5] = [
        Self::World,
        Self::Contract,
        Self::Counterfactual,
        Self::PopulationEffect,
        Self::ModelContrast,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::World => "World",
            Self::Contract => "Contract",
            Self::Counterfactual => "Counterfactual",
            Self::PopulationEffect => "PopulationEffect",
            Self::ModelContrast => "ModelContrast",
        }
    }
}

impl fmt::Display for FamilyKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Canonical for FamilyKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(v: &Value) -> Result<Self, Error> {
        match v.as_str() {
            Some("World") => Ok(Self::World),
            Some("Contract") => Ok(Self::Contract),
            Some("Counterfactual") => Ok(Self::Counterfactual),
            Some("PopulationEffect") => Ok(Self::PopulationEffect),
            Some("ModelContrast") => Ok(Self::ModelContrast),
            _ => Err(Error::new(0, "unknown FamilyKind")),
        }
    }
}

impl Canonical for EvidenceClass {
    fn to_value(&self) -> Value {
        match self {
            Self::Transferred { aoa } => variant("Transferred", obj([("aoa", aoa.to_value())])),
            Self::Measured => Value::str("Measured"),
            Self::Derived => Value::str("Derived"),
            Self::ModelledCalibrated => Value::str("ModelledCalibrated"),
            Self::ModelledUncalibrated => Value::str("ModelledUncalibrated"),
            Self::Elicited => Value::str("Elicited"),
            Self::Assumed => Value::str("Assumed"),
            Self::Assertion => Value::str("Assertion"),
        }
    }

    fn from_value(v: &Value) -> Result<Self, Error> {
        if let Some(tag) = v.as_str() {
            return match tag {
                "Measured" => Ok(Self::Measured),
                "Derived" => Ok(Self::Derived),
                "ModelledCalibrated" => Ok(Self::ModelledCalibrated),
                "ModelledUncalibrated" => Ok(Self::ModelledUncalibrated),
                "Elicited" => Ok(Self::Elicited),
                "Assumed" => Ok(Self::Assumed),
                "Assertion" => Ok(Self::Assertion),
                _ => Err(Error::new(0, "unknown EvidenceClass")),
            };
        }
        require_fields(v, &["Transferred"])?;
        let p = v.get("Transferred").expect("checked field");
        require_fields(p, &["aoa"])?;
        Ok(Self::Transferred {
            aoa: AoaId::from_value(p.get("aoa").expect("checked field"))?,
        })
    }
}

/// Structural distribution specification. Zero scales are deliberately
/// representable here; forecast admission must reject them as predictive laws
/// unless a point mass is explicitly declared with a `Dirac` basis.
#[derive(Clone, Debug, PartialEq)]
pub enum DistSpec {
    Normal { mu: f64, sd: f64 },
    LogNormal { mu: f64, sigma: f64 },
    Gamma { k: f64, theta: f64 },
    Beta { a: f64, b: f64 },
    StudentT { mu: f64, s: f64, nu: f64 },
    Uniform { lo: f64, hi: f64 },
    Dirac { at: ExactQty, basis: Digest32 },
    Bernoulli { p: Ratio },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DistSpecError {
    NonFinite { field: &'static str },
    NegativeScale { field: &'static str },
    NonPositiveShape { field: &'static str },
    UniformInverted,
    BernoulliOutOfRange,
}

impl fmt::Display for DistSpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite { field } => write!(f, "{field} must be finite"),
            Self::NegativeScale { field } => write!(f, "{field} must be nonnegative"),
            Self::NonPositiveShape { field } => write!(f, "{field} must be positive"),
            Self::UniformInverted => f.write_str("Uniform endpoints are inverted"),
            Self::BernoulliOutOfRange => f.write_str("Bernoulli probability must lie in [0,1]"),
        }
    }
}
impl std::error::Error for DistSpecError {}

impl DistSpec {
    pub fn check(&self) -> Result<(), DistSpecError> {
        fn finite(x: f64, field: &'static str) -> Result<(), DistSpecError> {
            if x.is_finite() {
                Ok(())
            } else {
                Err(DistSpecError::NonFinite { field })
            }
        }
        fn scale(x: f64, field: &'static str) -> Result<(), DistSpecError> {
            finite(x, field)?;
            if x >= 0.0 {
                Ok(())
            } else {
                Err(DistSpecError::NegativeScale { field })
            }
        }
        fn shape(x: f64, field: &'static str) -> Result<(), DistSpecError> {
            finite(x, field)?;
            if x > 0.0 {
                Ok(())
            } else {
                Err(DistSpecError::NonPositiveShape { field })
            }
        }
        match *self {
            Self::Normal { mu, sd } => {
                finite(mu, "mu")?;
                scale(sd, "sd")
            }
            Self::LogNormal { mu, sigma } => {
                finite(mu, "mu")?;
                scale(sigma, "sigma")
            }
            Self::Gamma { k, theta } => {
                shape(k, "k")?;
                scale(theta, "theta")
            }
            Self::Beta { a, b } => {
                shape(a, "a")?;
                shape(b, "b")
            }
            Self::StudentT { mu, s, nu } => {
                finite(mu, "mu")?;
                scale(s, "s")?;
                shape(nu, "nu")
            }
            Self::Uniform { lo, hi } => {
                finite(lo, "lo")?;
                finite(hi, "hi")?;
                if lo <= hi {
                    Ok(())
                } else {
                    Err(DistSpecError::UniformInverted)
                }
            }
            Self::Dirac { .. } => Ok(()),
            Self::Bernoulli { p } => {
                if (Ratio::ZERO..=Ratio::ONE).contains(&p) {
                    Ok(())
                } else {
                    Err(DistSpecError::BernoulliOutOfRange)
                }
            }
        }
    }
}

impl Canonical for DistSpec {
    fn to_value(&self) -> Value {
        match self {
            Self::Normal { mu, sd } => variant(
                "Normal",
                obj([("mu", mu.to_value()), ("sd", sd.to_value())]),
            ),
            Self::LogNormal { mu, sigma } => variant(
                "LogNormal",
                obj([("mu", mu.to_value()), ("sigma", sigma.to_value())]),
            ),
            Self::Gamma { k, theta } => variant(
                "Gamma",
                obj([("k", k.to_value()), ("theta", theta.to_value())]),
            ),
            Self::Beta { a, b } => variant("Beta", obj([("a", a.to_value()), ("b", b.to_value())])),
            Self::StudentT { mu, s, nu } => variant(
                "StudentT",
                obj([
                    ("mu", mu.to_value()),
                    ("s", s.to_value()),
                    ("nu", nu.to_value()),
                ]),
            ),
            Self::Uniform { lo, hi } => variant(
                "Uniform",
                obj([("lo", lo.to_value()), ("hi", hi.to_value())]),
            ),
            Self::Dirac { at, basis } => variant(
                "Dirac",
                obj([("at", at.to_value()), ("basis", basis.to_value())]),
            ),
            Self::Bernoulli { p } => variant("Bernoulli", obj([("p", p.to_value())])),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        let fields = v
            .as_object()
            .filter(|x| x.len() == 1)
            .ok_or_else(|| Error::new(0, "DistSpec needs one variant"))?;
        let (tag, p) = &fields[0];
        let read = |name| f64::from_value(p.get(name).expect("checked field"));
        let dist = match tag.as_str() {
            "Normal" => {
                require_fields(p, &["mu", "sd"])?;
                Self::Normal {
                    mu: read("mu")?,
                    sd: read("sd")?,
                }
            }
            "LogNormal" => {
                require_fields(p, &["mu", "sigma"])?;
                Self::LogNormal {
                    mu: read("mu")?,
                    sigma: read("sigma")?,
                }
            }
            "Gamma" => {
                require_fields(p, &["k", "theta"])?;
                Self::Gamma {
                    k: read("k")?,
                    theta: read("theta")?,
                }
            }
            "Beta" => {
                require_fields(p, &["a", "b"])?;
                Self::Beta {
                    a: read("a")?,
                    b: read("b")?,
                }
            }
            "StudentT" => {
                require_fields(p, &["mu", "s", "nu"])?;
                Self::StudentT {
                    mu: read("mu")?,
                    s: read("s")?,
                    nu: read("nu")?,
                }
            }
            "Uniform" => {
                require_fields(p, &["lo", "hi"])?;
                Self::Uniform {
                    lo: read("lo")?,
                    hi: read("hi")?,
                }
            }
            "Dirac" => {
                require_fields(p, &["at", "basis"])?;
                Self::Dirac {
                    at: ExactQty::from_value(p.get("at").expect("checked field"))?,
                    basis: Digest32::from_value(p.get("basis").expect("checked field"))?,
                }
            }
            "Bernoulli" => {
                require_fields(p, &["p"])?;
                Self::Bernoulli {
                    p: Ratio::from_value(p.get("p").expect("checked field"))?,
                }
            }
            _ => return Err(Error::new(0, "unknown DistSpec")),
        };
        dist.check().map_err(|e| Error::new(0, e.to_string()))?;
        Ok(dist)
    }
}

/// Clearance metadata only; never a decay law for the historical likelihood.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecayLaw {
    StepAfterSeasons(u8),
    LinearToZero(Days),
}
impl Canonical for DecayLaw {
    fn to_value(&self) -> Value {
        match self {
            Self::StepAfterSeasons(n) => variant("StepAfterSeasons", n.to_value()),
            Self::LinearToZero(days) => variant("LinearToZero", days.0.to_value()),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        let f = v
            .as_object()
            .filter(|x| x.len() == 1)
            .ok_or_else(|| Error::new(0, "DecayLaw needs one variant"))?;
        match f[0].0.as_str() {
            "StepAfterSeasons" => u8::from_value(&f[0].1).map(Self::StepAfterSeasons),
            "LinearToZero" => u32::from_value(&f[0].1).map(|n| Self::LinearToZero(Days(n))),
            _ => Err(Error::new(0, "unknown DecayLaw")),
        }
    }
}

/// Zero-sized marker: a [`FlipMargin`] carries no probability (BD-042; B3D-WP-01a-40).
///
/// ```compile_fail
/// use fforest_core::units::NotStated;
/// let _p: f64 = NotStated.into();
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct NotStated;

impl Canonical for NotStated {
    fn to_value(&self) -> Value {
        Value::Object(Vec::new())
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        if v.as_object().is_some_and(|f| f.is_empty()) {
            Ok(Self)
        } else {
            Err(Error::new(0, "NotStated must be empty object {}"))
        }
    }
}

/// Bound on a [`FlipMargin`] (BD-042 data-only; checks belong to BD-048).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FlipBound {
    Unbounded,
    Bounded {
        ceiling: ExactQty,
        source: crate::snapshot::DocRef,
    },
    Joint {
        proof: Digest32,
    },
}

impl Canonical for FlipBound {
    fn to_value(&self) -> Value {
        match self {
            Self::Unbounded => Value::str("Unbounded"),
            Self::Bounded { ceiling, source } => variant(
                "Bounded",
                obj([
                    ("ceiling", ceiling.to_value()),
                    ("source", source.to_value()),
                ]),
            ),
            Self::Joint { proof } => variant("Joint", obj([("proof", proof.to_value())])),
        }
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        if v.as_str() == Some("Unbounded") {
            return Ok(Self::Unbounded);
        }
        let f = v
            .as_object()
            .filter(|x| x.len() == 1)
            .ok_or_else(|| Error::new(0, "FlipBound needs one variant"))?;
        match f[0].0.as_str() {
            "Bounded" => {
                require_fields(&f[0].1, &["ceiling", "source"])?;
                Ok(Self::Bounded {
                    ceiling: ExactQty::from_value(f[0].1.get("ceiling").expect("checked"))?,
                    source: crate::snapshot::DocRef::from_value(
                        f[0].1.get("source").expect("checked"),
                    )?,
                })
            }
            "Joint" => {
                require_fields(&f[0].1, &["proof"])?;
                Ok(Self::Joint {
                    proof: Digest32::from_value(f[0].1.get("proof").expect("checked"))?,
                })
            }
            _ => Err(Error::new(0, "unknown FlipBound")),
        }
    }
}

/// Decision-specific flip margin carrying no probability (BD-042 data-only; B3D-WP-01a-40).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FlipMargin {
    decision: Digest32,
    margin: ExactQty,
    bound: FlipBound,
    p: NotStated,
}

impl FlipMargin {
    pub const fn new(decision: Digest32, margin: ExactQty, bound: FlipBound) -> Self {
        Self {
            decision,
            margin,
            bound,
            p: NotStated,
        }
    }
    pub const fn decision(&self) -> Digest32 {
        self.decision
    }
    pub const fn margin(&self) -> ExactQty {
        self.margin
    }
    pub const fn bound(&self) -> &FlipBound {
        &self.bound
    }
    pub const fn p(&self) -> NotStated {
        self.p
    }
}

impl Canonical for FlipMargin {
    fn to_value(&self) -> Value {
        obj([
            ("bound", self.bound.to_value()),
            ("decision", self.decision.to_value()),
            ("margin", self.margin.to_value()),
            ("p", self.p.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["bound", "decision", "margin", "p"])?;
        let _ = NotStated::from_value(v.get("p").expect("checked"))?;
        Ok(Self::new(
            Digest32::from_value(v.get("decision").expect("checked"))?,
            ExactQty::from_value(v.get("margin").expect("checked"))?,
            FlipBound::from_value(v.get("bound").expect("checked"))?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{canonical, units::MeasUnit};

    #[test]
    fn flip_types_data_only() {
        assert_eq!(std::mem::size_of::<NotStated>(), 0);
        let d = Digest32([0x11; 32]);
        let m = ExactQty::new(-25, 1, MeasUnit(5));
        let bounds = [
            FlipBound::Unbounded,
            FlipBound::Bounded {
                ceiling: ExactQty::new(100, 0, MeasUnit(5)),
                source: crate::snapshot::DocRef::ReferenceOnly {
                    locator: crate::ids::Url::parse("urn:fixture:flip-bound").unwrap(),
                    sha256: crate::ids::Sha256([0x33; 32]),
                    licence: crate::data_contract::LicenceTier::T1PublicDomain,
                },
            },
            FlipBound::Joint {
                proof: Digest32([0x22; 32]),
            },
        ];
        for bound in bounds {
            let fm = FlipMargin::new(d, m, bound.clone());
            assert_eq!(fm.decision(), d);
            assert_eq!(fm.margin(), m);
            assert_eq!(fm.bound(), &bound);
            assert_eq!(fm.p(), NotStated);
            let bytes = canonical::to_bytes(&fm).unwrap();
            assert!(std::str::from_utf8(&bytes).unwrap().contains("\"p\":{}"));
            assert_eq!(canonical::from_bytes::<FlipMargin>(&bytes).unwrap(), fm);
        }
    }

    #[test]
    fn every_distribution_roundtrips_without_computing_a_density() {
        let laws = [
            DistSpec::Normal { mu: -1.0, sd: 2.0 },
            DistSpec::LogNormal {
                mu: 3.0,
                sigma: 0.0,
            },
            DistSpec::Gamma { k: 0.5, theta: 1.0 },
            DistSpec::Beta { a: 1.0, b: 2.0 },
            DistSpec::StudentT {
                mu: 0.0,
                s: 1.0,
                nu: 3.0,
            },
            DistSpec::Uniform { lo: 4.0, hi: 4.0 },
            DistSpec::Dirac {
                at: ExactQty::new(123, 1, MeasUnit(5)),
                basis: Digest32([7; 32]),
            },
            DistSpec::Bernoulli {
                p: Ratio::new(3, 4).unwrap(),
            },
        ];
        for law in laws {
            let bytes = canonical::to_bytes(&law).unwrap();
            assert_eq!(canonical::from_bytes::<DistSpec>(&bytes).unwrap(), law);
        }
    }

    #[test]
    fn invalid_public_dtos_cannot_bypass_validation_at_encoding() {
        for bad in [
            DistSpec::Normal {
                mu: f64::NAN,
                sd: 1.0,
            },
            DistSpec::Normal { mu: 0.0, sd: -1.0 },
            DistSpec::Gamma { k: 0.0, theta: 1.0 },
            DistSpec::StudentT {
                mu: 0.0,
                s: 1.0,
                nu: -1.0,
            },
            DistSpec::Uniform { lo: 2.0, hi: 1.0 },
            DistSpec::Bernoulli {
                p: Ratio::new(11, 10).unwrap(),
            },
        ] {
            assert!(bad.check().is_err());
            assert_eq!(canonical::to_bytes(&bad).unwrap_err().code(), 218);
        }
        assert!(
            canonical::from_bytes::<DistSpec>(br#"{"Normal":{"mu":0,"sd":1,"unknown":0}}"#)
                .is_err()
        );
        assert!(canonical::from_bytes::<DistSpec>(br#"{"Bernoulli":{"p":"2/4"}}"#).is_err());
    }

    #[test]
    fn evidence_aoa_identity_and_clearance_metadata_roundtrip() {
        let e = EvidenceClass::Transferred {
            aoa: AoaId(Digest32([3; 32])),
        };
        assert_eq!(
            canonical::from_bytes::<EvidenceClass>(&canonical::to_bytes(&e).unwrap()).unwrap(),
            e
        );
        assert_ne!(
            e,
            EvidenceClass::Transferred {
                aoa: AoaId(Digest32([4; 32]))
            }
        );
        for law in [
            DecayLaw::StepAfterSeasons(1),
            DecayLaw::LinearToZero(Days(90)),
        ] {
            assert_eq!(
                canonical::from_bytes::<DecayLaw>(&canonical::to_bytes(&law).unwrap()).unwrap(),
                law
            );
        }
    }
}

#[cfg(test)]
mod class_codec_regressions {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};
    use crate::ids::Digest32;

    #[test]
    fn every_class_round_trips_and_transferred_binds_aoa() {
        for class in [
            EvidenceClass::Measured,
            EvidenceClass::Derived,
            EvidenceClass::ModelledCalibrated,
            EvidenceClass::ModelledUncalibrated,
            EvidenceClass::Transferred {
                aoa: AoaId(Digest32([0xab; 32])),
            },
            EvidenceClass::Elicited,
            EvidenceClass::Assumed,
            EvidenceClass::Assertion,
        ] {
            assert_eq!(
                from_bytes::<EvidenceClass>(&to_bytes(&class).unwrap()).unwrap(),
                class
            );
        }
        let class = EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0xab; 32])),
        };
        assert_eq!(
            to_bytes(&class).unwrap(),
            format!("{{\"Transferred\":{{\"aoa\":\"{}\"}}}}", "ab".repeat(32)).as_bytes()
        );
    }

    #[test]
    fn malformed_classes_cannot_enter_storage() {
        for wire in [
            r#""measured""#,
            r#""Transferred""#,
            r#"{"Transferred":{"aoa":"ab"}}"#,
            r#"{"Measured":null}"#,
            r#"{"Transferred":{},"other":null}"#,
        ] {
            assert_eq!(
                from_bytes::<EvidenceClass>(wire.as_bytes())
                    .unwrap_err()
                    .code(),
                218
            );
        }
    }
}

#[cfg(test)]
mod distribution_regressions {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};
    use crate::units::MeasUnit;

    #[test]
    fn all_distribution_variants_round_trip() {
        for spec in [
            DistSpec::Normal { mu: -1.5, sd: 2.0 },
            DistSpec::LogNormal {
                mu: 0.0,
                sigma: 0.5,
            },
            DistSpec::Gamma { k: 2.0, theta: 1.0 },
            DistSpec::Beta { a: 0.1, b: 0.25 },
            DistSpec::StudentT {
                mu: -2.0,
                s: 3.0,
                nu: 0.5,
            },
            DistSpec::Uniform { lo: -5.0, hi: 10.0 },
            DistSpec::Dirac {
                at: ExactQty::new(i128::MAX, u8::MAX, MeasUnit(1)),
                basis: Digest32([0xab; 32]),
            },
            DistSpec::Bernoulli {
                p: Ratio::new(3, 4).unwrap(),
            },
        ] {
            let bytes = to_bytes(&spec).unwrap();
            assert_eq!(from_bytes::<DistSpec>(&bytes).unwrap(), spec);
        }
        assert_eq!(
            to_bytes(&DistSpec::Normal { mu: -1.5, sd: 2.0 }).unwrap(),
            br#"{"Normal":{"mu":-1.5,"sd":2}}"#
        );
        assert_eq!(
            to_bytes(&DistSpec::Bernoulli {
                p: Ratio::new(3, 4).unwrap()
            })
            .unwrap(),
            br#"{"Bernoulli":{"p":"3/4"}}"#
        );
    }

    #[test]
    fn exact_probability_boundaries_and_zero_scales_are_preserved() {
        for spec in [
            DistSpec::Normal { mu: 0.0, sd: 0.0 },
            DistSpec::LogNormal {
                mu: 0.0,
                sigma: 0.0,
            },
            DistSpec::Gamma { k: 1.0, theta: 0.0 },
            DistSpec::StudentT {
                mu: 0.0,
                s: 0.0,
                nu: 1.0,
            },
            DistSpec::Uniform { lo: 2.0, hi: 2.0 },
            DistSpec::Bernoulli { p: Ratio::ZERO },
            DistSpec::Bernoulli { p: Ratio::ONE },
        ] {
            assert!(spec.check().is_ok());
            assert!(to_bytes(&spec).is_ok());
        }
        for p in [
            Ratio::from_parts(-1, u64::MAX).unwrap(),
            Ratio::new(i64::MAX, i64::MAX - 1).unwrap(),
        ] {
            assert_eq!(
                DistSpec::Bernoulli { p }.check(),
                Err(DistSpecError::BernoulliOutOfRange)
            );
        }
    }

    #[test]
    fn invalid_shapes_scales_and_bounds_refuse_at_both_boundaries() {
        for (spec, expected) in [
            (
                DistSpec::Normal { mu: 0.0, sd: -1.0 },
                DistSpecError::NegativeScale { field: "sd" },
            ),
            (
                DistSpec::LogNormal {
                    mu: 0.0,
                    sigma: -1.0,
                },
                DistSpecError::NegativeScale { field: "sigma" },
            ),
            (
                DistSpec::Gamma { k: 0.0, theta: 1.0 },
                DistSpecError::NonPositiveShape { field: "k" },
            ),
            (
                DistSpec::Gamma {
                    k: 1.0,
                    theta: -1.0,
                },
                DistSpecError::NegativeScale { field: "theta" },
            ),
            (
                DistSpec::Beta { a: 0.0, b: 1.0 },
                DistSpecError::NonPositiveShape { field: "a" },
            ),
            (
                DistSpec::Beta { a: 1.0, b: -1.0 },
                DistSpecError::NonPositiveShape { field: "b" },
            ),
            (
                DistSpec::StudentT {
                    mu: 0.0,
                    s: -1.0,
                    nu: 1.0,
                },
                DistSpecError::NegativeScale { field: "s" },
            ),
            (
                DistSpec::StudentT {
                    mu: 0.0,
                    s: 1.0,
                    nu: 0.0,
                },
                DistSpecError::NonPositiveShape { field: "nu" },
            ),
            (
                DistSpec::Uniform { lo: 2.0, hi: 1.0 },
                DistSpecError::UniformInverted,
            ),
            (
                DistSpec::Bernoulli {
                    p: Ratio::new(2, 1).unwrap(),
                },
                DistSpecError::BernoulliOutOfRange,
            ),
        ] {
            assert_eq!(spec.check(), Err(expected));
            assert_eq!(to_bytes(&spec).unwrap_err().code(), 218);
            let wire = crate::canonical::encode(&spec.to_value()).unwrap();
            assert_eq!(from_bytes::<DistSpec>(&wire).unwrap_err().code(), 218);
        }
    }

    #[test]
    fn every_float_field_rejects_nonfinite_values() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for spec in [
                DistSpec::Normal { mu: bad, sd: 1.0 },
                DistSpec::Normal { mu: 0.0, sd: bad },
                DistSpec::LogNormal {
                    mu: bad,
                    sigma: 1.0,
                },
                DistSpec::LogNormal {
                    mu: 0.0,
                    sigma: bad,
                },
                DistSpec::Gamma { k: bad, theta: 1.0 },
                DistSpec::Gamma { k: 1.0, theta: bad },
                DistSpec::Beta { a: bad, b: 1.0 },
                DistSpec::Beta { a: 1.0, b: bad },
                DistSpec::StudentT {
                    mu: bad,
                    s: 1.0,
                    nu: 1.0,
                },
                DistSpec::StudentT {
                    mu: 0.0,
                    s: bad,
                    nu: 1.0,
                },
                DistSpec::StudentT {
                    mu: 0.0,
                    s: 1.0,
                    nu: bad,
                },
                DistSpec::Uniform { lo: bad, hi: 1.0 },
                DistSpec::Uniform { lo: 0.0, hi: bad },
            ] {
                assert!(matches!(spec.check(), Err(DistSpecError::NonFinite { .. })));
                assert_eq!(to_bytes(&spec).unwrap_err().code(), 218);
            }
        }
    }

    #[test]
    fn decoding_requires_exact_variant_fields_and_canonical_probabilities() {
        for wire in [
            r#"{"Normal":{"mu":0}}"#,
            r#"{"Normal":{"extra":0,"mu":0,"sd":1}}"#,
            r#"{"Unknown":{"mu":0,"sd":1}}"#,
            r#"{"Normal":{"mu":0,"sd":1},"Uniform":{"hi":1,"lo":0}}"#,
            r#"{"Bernoulli":{"p":"2/4"}}"#,
            r#"{"Bernoulli":{"p":0.5}}"#,
        ] {
            assert_eq!(
                from_bytes::<DistSpec>(wire.as_bytes()).unwrap_err().code(),
                218
            );
        }
    }
}
