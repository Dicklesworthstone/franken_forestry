//! M1 authorization & effect envelope subset (§28.6, `BD-303`, `B3D-WP-09-04`, `B3D-WP-12-04`).
//!
//! Pure S0 DTOs with P-8 canonical encoding and domain-separated preimages:
//! - `MandateId = derive_key("FMT-MANDATE-1")` over P-8 `Mandate` without `id`;
//! - `OccurrenceId = derive_key("FMT-EFFECT-1/occurrence")` over P-8 `{"key", "world"}`.
//!
//! At M1 `Envelope.mandate` is always `None` and `effect_state` is emitted only by Sim prepare
//! (`BD-246`); M2 (`BD-390`) consumes these types unchanged.

use crate::authz::AnchoredTime;
use crate::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant};

fn one_variant(value: &Value) -> Result<(&str, &Value), CanonicalError> {
    let fields = value
        .as_object()
        .ok_or_else(|| CanonicalError::new(0, "expected a one-key variant object"))?;
    if fields.len() != 1 {
        return Err(CanonicalError::new(0, "expected a one-key variant object"));
    }
    Ok((fields[0].0.as_str(), &fields[0].1))
}
use crate::ids::{ClaimRef, Digest32, MandateId, OccurrenceId, PlanDigest, ServiceId};
use crate::refusal::StaleRef;

/// Domain-separation context for [`MandateId`] preimages (§28.6, `B3D-WP-12-04`).
pub const FMT_MANDATE_ID_DOMAIN: &str = "FMT-MANDATE-1";

/// Domain-separation context for [`OccurrenceId`] preimages (§28.6, `B3D-WP-12-04`).
pub const FMT_EFFECT_OCCURRENCE_DOMAIN: &str = "FMT-EFFECT-1/occurrence";

/// Derive a [`MandateId`] from the P-8 canonical bytes of a Mandate without its `id` field.
pub fn derive_mandate_id(mandate_without_id_p8: &[u8]) -> MandateId {
    MandateId(Digest32::derive(FMT_MANDATE_ID_DOMAIN, mandate_without_id_p8))
}

/// Derive an [`OccurrenceId`] from `{world, key}` under `derive_key("FMT-EFFECT-1/occurrence")`.
pub fn derive_occurrence_id(world_p8: &Value, key: &str) -> Result<OccurrenceId, CanonicalError> {
    let preimage = canonical::encode(&obj([
        ("key", Value::Str(key.to_owned())),
        ("world", world_p8.clone()),
    ]))?;
    Ok(OccurrenceId(Digest32::derive(
        FMT_EFFECT_OCCURRENCE_DOMAIN,
        &preimage,
    )))
}

/// Outcome of reconciling an `Unknown` effect occurrence (§28.6).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SendOutcome {
    ConfirmedSent,
    ConfirmedNotSent,
}

impl SendOutcome {
    pub const fn as_snake_str(self) -> &'static str {
        match self {
            Self::ConfirmedSent => "confirmed_sent",
            Self::ConfirmedNotSent => "confirmed_not_sent",
        }
    }

    pub fn from_snake_str(s: &str) -> Option<Self> {
        match s {
            "confirmed_sent" => Some(Self::ConfirmedSent),
            "confirmed_not_sent" => Some(Self::ConfirmedNotSent),
            _ => None,
        }
    }
}

impl Canonical for SendOutcome {
    fn to_value(&self) -> Value {
        Value::str(self.as_snake_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = value
            .as_str()
            .ok_or_else(|| CanonicalError::new(0, "SendOutcome must be a string"))?;
        Self::from_snake_str(s).ok_or_else(|| CanonicalError::new(0, "unknown SendOutcome"))
    }
}

/// Lifecycle state of an external effect occurrence (§28.6, snake_case in `FMT-ENV-1`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EffectState {
    Prepared,
    Reserved,
    Released,
    Committed,
    DispatchClaimed,
    Acknowledged,
    Unknown,
    Reconciled(SendOutcome),
    Revoked,
}

impl EffectState {
    pub const fn as_unit_snake_str(self) -> Option<&'static str> {
        match self {
            Self::Prepared => Some("prepared"),
            Self::Reserved => Some("reserved"),
            Self::Released => Some("released"),
            Self::Committed => Some("committed"),
            Self::DispatchClaimed => Some("dispatch_claimed"),
            Self::Acknowledged => Some("acknowledged"),
            Self::Unknown => Some("unknown"),
            Self::Reconciled(_) => None,
            Self::Revoked => Some("revoked"),
        }
    }
}

impl Canonical for EffectState {
    fn to_value(&self) -> Value {
        match self {
            Self::Reconciled(outcome) => variant("reconciled", outcome.to_value()),
            other => Value::str(other.as_unit_snake_str().expect("unit EffectState")),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return match s {
                "prepared" => Ok(Self::Prepared),
                "reserved" => Ok(Self::Reserved),
                "released" => Ok(Self::Released),
                "committed" => Ok(Self::Committed),
                "dispatch_claimed" => Ok(Self::DispatchClaimed),
                "acknowledged" => Ok(Self::Acknowledged),
                "unknown" => Ok(Self::Unknown),
                "revoked" => Ok(Self::Revoked),
                _ => Err(CanonicalError::new(0, "unknown EffectState")),
            };
        }
        let (name, payload) = one_variant(value)?;
        if name != "reconciled" {
            return Err(CanonicalError::new(0, "unknown EffectState variant"));
        }
        Ok(Self::Reconciled(SendOutcome::from_value(payload)?))
    }
}

/// Envelope view of an effect occurrence's state (§28.6, §29.6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectStateView {
    pub occurrence: OccurrenceId,
    pub state: EffectState,
    pub attested_by: ServiceId,
}

impl Canonical for EffectStateView {
    fn to_value(&self) -> Value {
        obj([
            ("attested_by", self.attested_by.to_value()),
            ("occurrence", self.occurrence.to_value()),
            ("state", self.state.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["attested_by", "occurrence", "state"])?;
        Ok(Self {
            occurrence: OccurrenceId::from_value(
                value.get("occurrence").expect("validated field"),
            )?,
            state: EffectState::from_value(value.get("state").expect("validated field"))?,
            attested_by: ServiceId::from_value(
                value.get("attested_by").expect("validated field"),
            )?,
        })
    }
}

/// Envelope view of an active mandate (§28.6; always `None` at M1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MandateView {
    pub id: MandateId,
    pub remaining_budget: ClaimRef,
    pub pending_exposure: ClaimRef,
    pub expires: AnchoredTime,
}

impl Canonical for MandateView {
    fn to_value(&self) -> Value {
        obj([
            ("expires", self.expires.to_value()),
            ("id", self.id.to_value()),
            ("pending_exposure", self.pending_exposure.to_value()),
            ("remaining_budget", self.remaining_budget.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["expires", "id", "pending_exposure", "remaining_budget"],
        )?;
        Ok(Self {
            id: MandateId::from_value(value.get("id").expect("validated field"))?,
            remaining_budget: ClaimRef::from_value(
                value.get("remaining_budget").expect("validated field"),
            )?,
            pending_exposure: ClaimRef::from_value(
                value.get("pending_exposure").expect("validated field"),
            )?,
            expires: AnchoredTime::from_value(value.get("expires").expect("validated field"))?,
        })
    }
}

/// Plan invalidation payload (`Data::Plan`, §28.6, `BD-303`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlanInvalidated {
    pub changed: Vec<StaleRef>,
    pub fresh_plan: Option<PlanDigest>,
}

impl Canonical for PlanInvalidated {
    fn to_value(&self) -> Value {
        obj([
            ("changed", self.changed.to_value()),
            ("fresh_plan", self.fresh_plan.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["changed", "fresh_plan"])?;
        Ok(Self {
            changed: Vec::<StaleRef>::from_value(value.get("changed").expect("validated field"))?,
            fresh_plan: Option::<PlanDigest>::from_value(
                value.get("fresh_plan").expect("validated field"),
            )?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{ClaimId, TypedId};
    use crate::time::ForestTime;

    #[test]
    fn authz_m1_subset_roundtrip_and_preimages() {
        let mid = derive_mandate_id(b"{\"scope\":\"sim\"}");
        let occ = derive_occurrence_id(&Value::str("sim:w1"), "idem-001").unwrap();
        assert_eq!(mid, derive_mandate_id(b"{\"scope\":\"sim\"}"));
        assert_eq!(
            occ,
            derive_occurrence_id(&Value::str("sim:w1"), "idem-001").unwrap()
        );
        assert_ne!(
            occ,
            derive_occurrence_id(&Value::str("sim:w1"), "idem-002").unwrap()
        );

        for st in [
            EffectState::Prepared,
            EffectState::Reserved,
            EffectState::Released,
            EffectState::Committed,
            EffectState::DispatchClaimed,
            EffectState::Acknowledged,
            EffectState::Unknown,
            EffectState::Reconciled(SendOutcome::ConfirmedSent),
            EffectState::Reconciled(SendOutcome::ConfirmedNotSent),
            EffectState::Revoked,
        ] {
            let bytes = canonical::to_bytes(&st).unwrap();
            let back: EffectState = canonical::from_bytes(&bytes).unwrap();
            assert_eq!(back, st);
        }

        let esv = EffectStateView {
            occurrence: occ,
            state: EffectState::Prepared,
            attested_by: ServiceId::new("fforest-effects").unwrap(),
        };
        let bytes = canonical::to_bytes(&esv).unwrap();
        assert_eq!(
            canonical::from_bytes::<EffectStateView>(&bytes).unwrap(),
            esv
        );

        let mv = MandateView {
            id: mid,
            remaining_budget: ClaimRef {
                id: ClaimId(Digest32([0x11; 32])),
                assessment: None,
            },
            pending_exposure: ClaimRef {
                id: ClaimId(Digest32([0x22; 32])),
                assessment: Some(Digest32([0x33; 32])),
            },
            expires: AnchoredTime {
                at: ForestTime::from_micros(1_767_225_600_000_000),
                witness: None,
            },
        };
        let mv_bytes = canonical::to_bytes(&mv).unwrap();
        assert_eq!(
            canonical::from_bytes::<MandateView>(&mv_bytes).unwrap(),
            mv
        );

        let pi = PlanInvalidated {
            changed: vec![StaleRef {
                id: TypedId::new("CLM-1111111111111111111111111111111111111111111111111111111111111111")
                    .unwrap(),
                expected: Digest32([0xaa; 32]),
                current: Digest32([0xbb; 32]),
            }],
            fresh_plan: Some(PlanDigest(Digest32([0xcc; 32]))),
        };
        let pi_bytes = canonical::to_bytes(&pi).unwrap();
        assert_eq!(
            canonical::from_bytes::<PlanInvalidated>(&pi_bytes).unwrap(),
            pi
        );
    }
}
