//! §36.1 S0 `EvidenceOutcome`, `KillAssessment`, `BandEvidence`, exact rational
//! band classifier, consequence lookup, and `FMT-GATEREC-1` wire domains (BD-733).

use crate::{
    canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields},
    ids::{Digest32, KillId},
    money::Money,
    units::{Interval, Ratio},
};
use std::{fmt, str::FromStr};

/// Wire domain for `KillAssessment` P-8 bytes (§36.1).
pub const KILL_ASSESSMENT_DOMAIN: &str = "FMT-GATEREC-1/kill-assessment";
/// Wire domain for `BandEvidence` P-8 support bytes (B3D-WP-08-12).
pub const SUPPORT_DOMAIN: &str = "FMT-GATEREC-1/support";

/// Six exact §36.1 evidence outcomes (also the spelling for `registries/programs.toml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvidenceOutcome {
    ConfirmedUseful,
    ConfirmedHarmful,
    PracticallyEquivalent,
    InsufficientEvidence,
    BlockedByData,
    InvalidMechanism,
}

impl EvidenceOutcome {
    pub const ALL: &'static [Self] = &[
        Self::ConfirmedUseful,
        Self::ConfirmedHarmful,
        Self::PracticallyEquivalent,
        Self::InsufficientEvidence,
        Self::BlockedByData,
        Self::InvalidMechanism,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConfirmedUseful => "ConfirmedUseful",
            Self::ConfirmedHarmful => "ConfirmedHarmful",
            Self::PracticallyEquivalent => "PracticallyEquivalent",
            Self::InsufficientEvidence => "InsufficientEvidence",
            Self::BlockedByData => "BlockedByData",
            Self::InvalidMechanism => "InvalidMechanism",
        }
    }

    /// §36.1 consequence table entry for exit-bead rendering.
    pub const fn consequence(self) -> &'static str {
        match self {
            Self::ConfirmedUseful => {
                "Eligible to seek production adoption within the measured scope, subject to every gate"
            }
            Self::ConfirmedHarmful => {
                "Stop or remove the affected path; retain the evidence and fallback"
            }
            Self::PracticallyEquivalent => {
                "Choose the lower-overhead feasible option when the interval lies inside the frozen band"
            }
            Self::InsufficientEvidence => {
                "Run the next valued experiment, lower the claim or park with a re-entry condition"
            }
            Self::BlockedByData => {
                "Keep the claim and dependent gate closed pending the specified rights, source or sample"
            }
            Self::InvalidMechanism => {
                "Suspend dependent assurance immediately; repair and verify on fresh and regression fixtures"
            }
        }
    }

    /// True iff consumers must never cite evidence carrying this outcome as support (§36.1).
    pub const fn blocks_evidence_use(self) -> bool {
        matches!(self, Self::InvalidMechanism)
    }
}

impl fmt::Display for EvidenceOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseEvidenceOutcomeError(pub String);

impl fmt::Display for ParseEvidenceOutcomeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown EvidenceOutcome spelling: `{}`", self.0)
    }
}

impl std::error::Error for ParseEvidenceOutcomeError {}

impl FromStr for EvidenceOutcome {
    type Err = ParseEvidenceOutcomeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "ConfirmedUseful" => Ok(Self::ConfirmedUseful),
            "ConfirmedHarmful" => Ok(Self::ConfirmedHarmful),
            "PracticallyEquivalent" => Ok(Self::PracticallyEquivalent),
            "InsufficientEvidence" => Ok(Self::InsufficientEvidence),
            "BlockedByData" => Ok(Self::BlockedByData),
            "InvalidMechanism" => Ok(Self::InvalidMechanism),
            other => Err(ParseEvidenceOutcomeError(other.to_owned())),
        }
    }
}

impl Canonical for EvidenceOutcome {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = value
            .as_str()
            .ok_or_else(|| CanonicalError::new(0, "expected string EvidenceOutcome"))?;
        s.parse()
            .map_err(|_| CanonicalError::new(0, "unknown EvidenceOutcome spelling"))
    }
}

/// §36.1 kill assessment record addressed under `FMT-GATEREC-1/kill-assessment`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KillAssessment {
    pub kill: KillId,
    pub outcome: EvidenceOutcome,
    pub support: Digest32,
    pub material_band: Option<Digest32>,
    pub additional_evidence_cost: Option<Money>,
    pub research_option_value: Option<Money>,
    pub disposition: Digest32,
    pub reentry: Option<Digest32>,
}

impl KillAssessment {
    pub fn digest(&self) -> Result<Digest32, CanonicalError> {
        Ok(Digest32::derive(
            KILL_ASSESSMENT_DOMAIN,
            &canonical::to_bytes(self)?,
        ))
    }
}

fn opt_to_value<T: Canonical>(opt: &Option<T>) -> Value {
    match opt {
        Some(v) => v.to_value(),
        None => Value::Null,
    }
}

fn opt_from_value<T: Canonical>(value: &Value) -> Result<Option<T>, CanonicalError> {
    if matches!(value, Value::Null) {
        Ok(None)
    } else {
        T::from_value(value).map(Some)
    }
}

impl Canonical for KillAssessment {
    fn to_value(&self) -> Value {
        obj([
            (
                "additional_evidence_cost",
                opt_to_value(&self.additional_evidence_cost),
            ),
            ("disposition", self.disposition.to_value()),
            ("kill", self.kill.to_value()),
            ("material_band", opt_to_value(&self.material_band)),
            ("outcome", self.outcome.to_value()),
            ("reentry", opt_to_value(&self.reentry)),
            (
                "research_option_value",
                opt_to_value(&self.research_option_value),
            ),
            ("support", self.support.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "additional_evidence_cost",
                "disposition",
                "kill",
                "material_band",
                "outcome",
                "reentry",
                "research_option_value",
                "support",
            ],
        )?;
        Ok(Self {
            kill: KillId::from_value(value.get("kill").expect("validated"))?,
            outcome: EvidenceOutcome::from_value(value.get("outcome").expect("validated"))?,
            support: Digest32::from_value(value.get("support").expect("validated"))?,
            material_band: opt_from_value(value.get("material_band").expect("validated"))?,
            additional_evidence_cost: opt_from_value(
                value.get("additional_evidence_cost").expect("validated"),
            )?,
            research_option_value: opt_from_value(
                value.get("research_option_value").expect("validated"),
            )?,
            disposition: Digest32::from_value(value.get("disposition").expect("validated"))?,
            reentry: opt_from_value(value.get("reentry").expect("validated"))?,
        })
    }
}

/// Default frozen practical equivalence band: closed `[-1/20, +1/20]` (B3D-WP-01b-25).
pub fn default_practical_band() -> Interval<Ratio> {
    Interval::new(
        Ratio::new(-1, 20).expect("-1/20"),
        Ratio::new(1, 20).expect("1/20"),
    )
    .expect("valid default band")
}

/// Classifier input for band-based evidence decisions (LEAD DECISION B3D-WP-08-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BandEvidence {
    pub interval: Interval<Ratio>,
    pub band: Interval<Ratio>,
    pub controls_usable: bool,
    pub mechanism_valid: bool,
    pub data_available: bool,
}

fn ratio_interval_to_value(iv: &Interval<Ratio>) -> Value {
    obj([("hi", iv.hi().to_value()), ("lo", iv.lo().to_value())])
}

fn ratio_interval_from_value(value: &Value) -> Result<Interval<Ratio>, CanonicalError> {
    require_fields(value, &["hi", "lo"])?;
    let lo = Ratio::from_value(value.get("lo").expect("validated"))?;
    let hi = Ratio::from_value(value.get("hi").expect("validated"))?;
    Interval::new(lo, hi).map_err(|_| CanonicalError::new(0, "inverted Ratio interval"))
}

fn read_bool(value: &Value, field: &str) -> Result<bool, CanonicalError> {
    match value.get(field) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(CanonicalError::new(0, "expected boolean field")),
    }
}

impl Canonical for BandEvidence {
    fn to_value(&self) -> Value {
        obj([
            ("band", ratio_interval_to_value(&self.band)),
            ("controls_usable", Value::Bool(self.controls_usable)),
            ("data_available", Value::Bool(self.data_available)),
            ("interval", ratio_interval_to_value(&self.interval)),
            ("mechanism_valid", Value::Bool(self.mechanism_valid)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "band",
                "controls_usable",
                "data_available",
                "interval",
                "mechanism_valid",
            ],
        )?;
        Ok(Self {
            band: ratio_interval_from_value(value.get("band").expect("validated"))?,
            controls_usable: read_bool(value, "controls_usable")?,
            data_available: read_bool(value, "data_available")?,
            interval: ratio_interval_from_value(value.get("interval").expect("validated"))?,
            mechanism_valid: read_bool(value, "mechanism_valid")?,
        })
    }
}

/// Evaluate instrument/contract validity first, source adequacy second, then
/// exact rational comparison against the closed frozen practical band (§36.1, B3D-WP-01b-25).
pub fn classify(e: &BandEvidence) -> EvidenceOutcome {
    if !e.mechanism_valid {
        return EvidenceOutcome::InvalidMechanism;
    }
    if !e.controls_usable || !e.data_available {
        return EvidenceOutcome::BlockedByData;
    }
    if e.interval.lo() > e.band.hi() {
        EvidenceOutcome::ConfirmedUseful
    } else if e.interval.hi() < e.band.lo() {
        EvidenceOutcome::ConfirmedHarmful
    } else if e.interval.lo() >= e.band.lo() && e.interval.hi() <= e.band.hi() {
        EvidenceOutcome::PracticallyEquivalent
    } else {
        EvidenceOutcome::InsufficientEvidence
    }
}

/// `derive_key("FMT-GATEREC-1/support")` over the P-8 bytes of `BandEvidence` (B3D-WP-08-12).
pub fn support_digest(e: &BandEvidence) -> Result<Digest32, CanonicalError> {
    Ok(Digest32::derive(SUPPORT_DOMAIN, &canonical::to_bytes(e)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::money::{FaUnitRef, MoneyBasisId};

    fn iv(lo_n: i64, lo_d: i64, hi_n: i64, hi_d: i64) -> Interval<Ratio> {
        Interval::new(Ratio::new(lo_n, lo_d).unwrap(), Ratio::new(hi_n, hi_d).unwrap()).unwrap()
    }

    fn ev(interval: Interval<Ratio>) -> BandEvidence {
        BandEvidence {
            interval,
            band: default_practical_band(),
            controls_usable: true,
            mechanism_valid: true,
            data_available: true,
        }
    }

    #[test]
    fn evidence_outcome_roundtrip_six() {
        for &o in EvidenceOutcome::ALL {
            let bytes = canonical::to_bytes(&o).unwrap();
            assert_eq!(bytes, format!("\"{}\"", o.as_str()).as_bytes());
            assert_eq!(canonical::from_bytes::<EvidenceOutcome>(&bytes).unwrap(), o);
            assert_eq!(o.as_str().parse::<EvidenceOutcome>().unwrap(), o);
            assert!(!o.consequence().is_empty());
        }
    }

    #[test]
    fn evidence_outcome_reject_unknown_spelling() {
        for bad in [
            "confirmeduseful",
            "confirmed_useful",
            "Useful",
            "CONFIRMED_USEFUL",
            "",
        ] {
            assert!(bad.parse::<EvidenceOutcome>().is_err(), "{bad}");
            assert!(
                canonical::from_bytes::<EvidenceOutcome>(format!("\"{bad}\"").as_bytes()).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn kill_assessment_golden_and_unknown_cost_explicit() {
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let basis = MoneyBasisId(Digest32([0x11; 32]));
        let full = KillAssessment {
            kill: KillId("KILL-SURF-ERGO".into()),
            outcome: EvidenceOutcome::InsufficientEvidence,
            support: Digest32([0x22; 32]),
            material_band: Some(Digest32([0x33; 32])),
            additional_evidence_cost: Some(Money {
                unit: usd.clone(),
                basis,
                mantissa: 50_000,
            }),
            research_option_value: Some(Money {
                unit: usd,
                basis,
                mantissa: 120_000,
            }),
            disposition: Digest32([0x44; 32]),
            reentry: Some(Digest32([0x55; 32])),
        };
        let full_bytes = canonical::to_bytes(&full).unwrap();
        assert_eq!(
            canonical::from_bytes::<KillAssessment>(&full_bytes).unwrap(),
            full
        );
        assert_eq!(
            full.digest().unwrap(),
            Digest32::derive(KILL_ASSESSMENT_DOMAIN, &full_bytes)
        );

        let minimal = KillAssessment {
            kill: KillId("KILL-SURF-ERGO".into()),
            outcome: EvidenceOutcome::BlockedByData,
            support: Digest32([0x22; 32]),
            material_band: None,
            additional_evidence_cost: None,
            research_option_value: None,
            disposition: Digest32([0x44; 32]),
            reentry: None,
        };
        let min_bytes = canonical::to_bytes(&minimal).unwrap();
        let min_str = std::str::from_utf8(&min_bytes).unwrap();
        assert!(min_str.contains("\"additional_evidence_cost\":null"));
        assert!(min_str.contains("\"research_option_value\":null"));
        assert!(min_str.contains("\"material_band\":null"));
        assert!(min_str.contains("\"reentry\":null"));
        assert_eq!(
            canonical::from_bytes::<KillAssessment>(&min_bytes).unwrap(),
            minimal
        );
    }

    #[test]
    fn ka_surf_evidence_and_edge_kats() {
        // Three KA-SURF-EVIDENCE known answers
        assert_eq!(classify(&ev(iv(3, 50, 1, 10))), EvidenceOutcome::ConfirmedUseful);
        assert_eq!(classify(&ev(iv(-1, 25, 3, 25))), EvidenceOutcome::InsufficientEvidence);
        assert_eq!(classify(&ev(iv(-1, 50, 1, 50))), EvidenceOutcome::PracticallyEquivalent);
        // Harmful and contains-whole-band
        assert_eq!(classify(&ev(iv(-3, 20, -3, 50))), EvidenceOutcome::ConfirmedHarmful);
        assert_eq!(classify(&ev(iv(-1, 10, 1, 10))), EvidenceOutcome::InsufficientEvidence);
        // B3D-WP-01b-25 edge KATs (exact Ratio)
        assert_eq!(classify(&ev(iv(1, 20, 1, 10))), EvidenceOutcome::InsufficientEvidence);
        assert_eq!(classify(&ev(iv(-1, 20, 1, 20))), EvidenceOutcome::PracticallyEquivalent);
        assert_eq!(classify(&ev(iv(-1, 10, -1, 20))), EvidenceOutcome::InsufficientEvidence);
        assert_eq!(
            classify(&ev(iv(50_001, 1_000_000, 1, 10))),
            EvidenceOutcome::ConfirmedUseful
        );
    }

    #[test]
    fn invalid_mechanism_first_and_blocked_by_data_second() {
        let mut e = ev(iv(3, 50, 1, 10));
        e.mechanism_valid = false;
        e.controls_usable = false;
        e.data_available = false;
        assert_eq!(classify(&e), EvidenceOutcome::InvalidMechanism);

        let mut no_ctrl = ev(iv(3, 50, 1, 10));
        no_ctrl.controls_usable = false;
        assert_eq!(classify(&no_ctrl), EvidenceOutcome::BlockedByData);

        let mut no_data = ev(iv(3, 50, 1, 10));
        no_data.data_available = false;
        assert_eq!(classify(&no_data), EvidenceOutcome::BlockedByData);
    }

    #[test]
    fn support_digest_golden_and_custom_band_and_blocks_use() {
        let e = ev(iv(3, 50, 1, 10));
        let bytes = canonical::to_bytes(&e).unwrap();
        assert_eq!(
            std::str::from_utf8(&bytes).unwrap(),
            r#"{"band":{"hi":"1/20","lo":"-1/20"},"controls_usable":true,"data_available":true,"interval":{"hi":"1/10","lo":"3/50"},"mechanism_valid":true}"#
        );
        assert_eq!(canonical::from_bytes::<BandEvidence>(&bytes).unwrap(), e);
        let d1 = support_digest(&e).unwrap();
        assert_eq!(d1, Digest32::derive(SUPPORT_DOMAIN, &bytes));
        let mut e2 = e;
        e2.data_available = false;
        assert_ne!(d1, support_digest(&e2).unwrap());

        let custom_band = iv(-1, 10, 1, 10);
        let eq_case = BandEvidence {
            interval: iv(-1, 20, 1, 20),
            band: custom_band,
            ..e
        };
        let useful_case = BandEvidence {
            interval: iv(3, 20, 1, 5),
            band: custom_band,
            ..e
        };
        assert_eq!(classify(&eq_case), EvidenceOutcome::PracticallyEquivalent);
        assert_eq!(classify(&useful_case), EvidenceOutcome::ConfirmedUseful);

        for &o in EvidenceOutcome::ALL {
            assert_eq!(o.blocks_evidence_use(), o == EvidenceOutcome::InvalidMechanism);
        }
    }

    #[test]
    fn classify_props_negation_and_shrinking_monotonicity() {
        let pts: Vec<Ratio> = (-8..=8).map(|k| Ratio::new(k, 40).unwrap()).collect();
        for &lo in &pts {
            for &hi in &pts {
                if lo > hi {
                    continue;
                }
                let e = ev(Interval::new(lo, hi).unwrap());
                let out = classify(&e);
                assert_eq!(out, classify(&e)); // deterministic
                // Negating swaps Useful <-> Harmful and fixes others (symmetric band).
                let neg_iv = Interval::new(
                    Ratio::new(-hi.num(), hi.den() as i64).unwrap(),
                    Ratio::new(-lo.num(), lo.den() as i64).unwrap(),
                )
                .unwrap();
                let neg_out = classify(&ev(neg_iv));
                let want_neg = match out {
                    EvidenceOutcome::ConfirmedUseful => EvidenceOutcome::ConfirmedHarmful,
                    EvidenceOutcome::ConfirmedHarmful => EvidenceOutcome::ConfirmedUseful,
                    other => other,
                };
                assert_eq!(neg_out, want_neg);
                // Shrinking inside a conclusive region stays conclusive with the same outcome.
                if matches!(
                    out,
                    EvidenceOutcome::ConfirmedUseful
                        | EvidenceOutcome::ConfirmedHarmful
                        | EvidenceOutcome::PracticallyEquivalent
                ) {
                    for &slo in &pts {
                        for &shi in &pts {
                            if lo <= slo && slo <= shi && shi <= hi {
                                assert_eq!(classify(&ev(Interval::new(slo, shi).unwrap())), out);
                            }
                        }
                    }
                }
            }
        }
    }
}
