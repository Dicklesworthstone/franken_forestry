//! §14.7 value-of-information wire data types (`VoiEstimate`, `VoiVerdict`, `VoiWhy`;
//! declared by `BD-220` / `ff-bd-220-j407` under `B3D-WP-06b-19` as data only in
//! `fforest-growth::inventory`, to be populated by `BD-221`).

use fforest_core::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
use fforest_core::ids::{Digest32, MeasurementId, RealizationSetId};
use fforest_core::money::Money;

/// Reason a [`VoiVerdict`] remains `Indeterminate` (§14.7, verbatim variants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VoiWhy {
    SignUnresolved,
    ParticleDegenerate,
    RuleIgnoresWeights,
}

impl VoiWhy {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SignUnresolved => "SignUnresolved",
            Self::ParticleDegenerate => "ParticleDegenerate",
            Self::RuleIgnoresWeights => "RuleIgnoresWeights",
        }
    }
}

impl Canonical for VoiWhy {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("SignUnresolved") => Ok(Self::SignUnresolved),
            Some("ParticleDegenerate") => Ok(Self::ParticleDegenerate),
            Some("RuleIgnoresWeights") => Ok(Self::RuleIgnoresWeights),
            _ => Err(CanonicalError::new(0, "unknown VoiWhy variant")),
        }
    }
}

/// Verdict on whether to purchase a candidate measurement (§14.7, verbatim 4 variants).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiVerdict {
    Buy,
    DoNotBuy,
    BreakEven,
    Indeterminate { lo: Money, hi: Money, why: VoiWhy },
}

impl Canonical for VoiVerdict {
    fn to_value(&self) -> Value {
        match self {
            Self::Buy => Value::str("Buy"),
            Self::DoNotBuy => Value::str("DoNotBuy"),
            Self::BreakEven => Value::str("BreakEven"),
            Self::Indeterminate { lo, hi, why } => variant(
                "Indeterminate",
                obj([
                    ("hi", hi.to_value()),
                    ("lo", lo.to_value()),
                    ("why", why.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return match s {
                "Buy" => Ok(Self::Buy),
                "DoNotBuy" => Ok(Self::DoNotBuy),
                "BreakEven" => Ok(Self::BreakEven),
                _ => Err(CanonicalError::new(0, "unknown VoiVerdict unit variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid VoiVerdict"))?;
        match fields[0].0.as_str() {
            "Indeterminate" => {
                let p = &fields[0].1;
                require_fields(p, &["hi", "lo", "why"])?;
                Ok(Self::Indeterminate {
                    lo: Money::from_value(p.get("lo").expect("checked"))?,
                    hi: Money::from_value(p.get("hi").expect("checked"))?,
                    why: VoiWhy::from_value(p.get("why").expect("checked"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown VoiVerdict variant")),
        }
    }
}

/// §14.7 value-of-information estimate wire record (13 fields in verbatim plan order;
/// data-only in `BD-220` per `B3D-WP-06b-19`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiEstimate {
    pub measurement: MeasurementId,
    pub problem: Digest32,
    pub set: RealizationSetId,
    pub size: u32,
    pub n: u32,
    pub looks: u8,
    pub evsi: Money,
    pub delay: Money,
    pub cost: Money,
    pub net: Money,
    pub se: Money,
    pub degenerate: u32,
    pub verdict: VoiVerdict,
}

impl Canonical for VoiEstimate {
    fn to_value(&self) -> Value {
        obj([
            ("cost", self.cost.to_value()),
            ("degenerate", self.degenerate.to_value()),
            ("delay", self.delay.to_value()),
            ("evsi", self.evsi.to_value()),
            ("looks", self.looks.to_value()),
            ("measurement", self.measurement.to_value()),
            ("n", self.n.to_value()),
            ("net", self.net.to_value()),
            ("problem", self.problem.to_value()),
            ("se", self.se.to_value()),
            ("set", self.set.to_value()),
            ("size", self.size.to_value()),
            ("verdict", self.verdict.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "cost",
                "degenerate",
                "delay",
                "evsi",
                "looks",
                "measurement",
                "n",
                "net",
                "problem",
                "se",
                "set",
                "size",
                "verdict",
            ],
        )?;
        Ok(Self {
            measurement: MeasurementId::from_value(value.get("measurement").expect("checked"))?,
            problem: Digest32::from_value(value.get("problem").expect("checked"))?,
            set: RealizationSetId::from_value(value.get("set").expect("checked"))?,
            size: u32::from_value(value.get("size").expect("checked"))?,
            n: u32::from_value(value.get("n").expect("checked"))?,
            looks: u8::from_value(value.get("looks").expect("checked"))?,
            evsi: Money::from_value(value.get("evsi").expect("checked"))?,
            delay: Money::from_value(value.get("delay").expect("checked"))?,
            cost: Money::from_value(value.get("cost").expect("checked"))?,
            net: Money::from_value(value.get("net").expect("checked"))?,
            se: Money::from_value(value.get("se").expect("checked"))?,
            degenerate: u32::from_value(value.get("degenerate").expect("checked"))?,
            verdict: VoiVerdict::from_value(value.get("verdict").expect("checked"))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::canonical;
    use fforest_core::money::{FaUnitRef, MoneyBasisId};

    fn usd(cents: i128) -> Money {
        Money {
            mantissa: cents,
            unit: FaUnitRef {
                code: "USD".to_owned(),
                version: 1,
            },
            basis: MoneyBasisId(Digest32([0x11; 32])),
        }
    }

    #[test]
    fn voi_types_match_s14_7() {
        let est = VoiEstimate {
            measurement: MeasurementId::new("cruise-20plot").expect("valid measurement id"),
            problem: Digest32([0x22; 32]),
            set: RealizationSetId(Digest32([0x33; 32])),
            size: 20,
            n: 64,
            looks: 1,
            evsi: usd(45_000),
            delay: usd(2_000),
            cost: usd(15_000),
            net: usd(28_000),
            se: usd(3_000),
            degenerate: 0,
            verdict: VoiVerdict::Buy,
        };
        let bytes = canonical::to_bytes(&est).expect("encode VoiEstimate");
        let round: VoiEstimate = canonical::from_bytes(&bytes).expect("decode VoiEstimate");
        assert_eq!(round, est);

        // Verify all 4 VoiVerdict variants and all 3 VoiWhy variants round-trip cleanly.
        for why in [
            VoiWhy::SignUnresolved,
            VoiWhy::ParticleDegenerate,
            VoiWhy::RuleIgnoresWeights,
        ] {
            let v = VoiVerdict::Indeterminate {
                lo: usd(-5_000),
                hi: usd(12_000),
                why,
            };
            let b = canonical::to_bytes(&v).expect("encode VoiVerdict");
            let d: VoiVerdict = canonical::from_bytes(&b).expect("decode VoiVerdict");
            assert_eq!(d, v);
        }
        for v in [VoiVerdict::Buy, VoiVerdict::DoNotBuy, VoiVerdict::BreakEven] {
            let b = canonical::to_bytes(&v).expect("encode unit VoiVerdict");
            let d: VoiVerdict = canonical::from_bytes(&b).expect("decode unit VoiVerdict");
            assert_eq!(d, v);
        }
    }
}
