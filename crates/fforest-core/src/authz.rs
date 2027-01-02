//! Shared world identity, sealed commitments, and M0 confidentiality/sovereignty labels (§28.2, §28.6, §28.11, BD-030).
//!
//! These are pure identity and join-semilattice DTOs (NL-7, NL-10, NL-14). Authority verification
//! and M2 clearance policy remain owned by their corresponding admission boundaries (`BD-400`).

use std::collections::BTreeSet;

pub mod eligibility;
pub mod m1_subset;
pub mod ratify;
pub use eligibility::{
    EligibilityDecision, EligibilityScope, EligibilitySubject, EligibilityUse, EligibilityVerdict,
    FMT_REALELIG_DOMAIN, FMT_REALELIG_SCOPE_DOMAIN, RealEligibility, check_eligibility,
    check_eligibility_traced,
};
pub use ratify::{
    AnchoredTime, FMT_RATIFY_DOMAIN, FMT_RATIFY_PLAN_LINE_DOMAIN, HumanRoot, PlanDigest,
    PlanLineRef, Ratification, Signature,
};

use crate::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
pub use crate::data_contract::{
    AllowedUse, BanReason, IsolationBoundary, LicenceJoinError, LicenceSet, LicenceTier,
    LicenceTierKey, NoticeEntry, SourceObligation, Untrusted,
};
pub use crate::ids::{ClassCommitment, TruthCommitment, WorldKind};
use crate::ids::{BasketId, Digest32, FundId, NationId, NdaId, TenantId, TractId, UnitId, WallId};

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct SubjectScope {
    pub units: Vec<UnitId>,
    pub tracts: Vec<TractId>,
    pub basket: Option<BasketId>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LabelTier {
    #[default]
    Public,
    Internal,
    Venture,
    Mnpi,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PossessionMode {
    Custodial,
    ReferenceOnly { hash: Digest32, locator: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BasketSide {
    Buy,
    Sell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StatutoryFlag {
    FiaTpoProtected,
    ParcelPiiStripped,
    RealEntityAnalog,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OcapEntry {
    pub nation: NationId,
    pub agreement: Option<Digest32>,
    pub mode: PossessionMode,
    pub scope: SubjectScope,
    pub rights: BTreeSet<String>,
}

/// Confidentiality, sovereignty and licence join-semilattice label (NL-7, NL-14; BD-030).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Label {
    pub tier: LabelTier,
    pub tenants: BTreeSet<TenantId>,
    pub funds: BTreeSet<FundId>,
    pub walls: BTreeSet<WallId>,
    pub ndas: BTreeSet<NdaId>,
    pub licences: LicenceSet,
    pub ocap: BTreeSet<OcapEntry>,
    pub basket_sides: BTreeSet<(BasketId, BasketSide)>,
    pub statutory: BTreeSet<StatutoryFlag>,
}

impl Label {
    /// Identity element of `Label::join`.
    pub fn public() -> Self {
        Self::default()
    }

    /// Monotone join: max tier, union of every set, and `LicenceSet::join` for licences.
    pub fn join(&self, other: &Self) -> Result<Self, LicenceJoinError> {
        Ok(Self {
            tier: self.tier.max(other.tier),
            tenants: self.tenants.union(&other.tenants).cloned().collect(),
            funds: self.funds.union(&other.funds).cloned().collect(),
            walls: self.walls.union(&other.walls).cloned().collect(),
            ndas: self.ndas.union(&other.ndas).cloned().collect(),
            licences: self.licences.join(&other.licences)?,
            ocap: self.ocap.union(&other.ocap).cloned().collect(),
            basket_sides: self
                .basket_sides
                .union(&other.basket_sides)
                .cloned()
                .collect(),
            statutory: self.statutory.union(&other.statutory).copied().collect(),
        })
    }
}

impl Canonical for LabelTier {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Public => "Public",
            Self::Internal => "Internal",
            Self::Venture => "Venture",
            Self::Mnpi => "Mnpi",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("Public") => Ok(Self::Public),
            Some("Internal") => Ok(Self::Internal),
            Some("Venture") => Ok(Self::Venture),
            Some("Mnpi") => Ok(Self::Mnpi),
            _ => Err(CanonicalError::new(0, "invalid LabelTier")),
        }
    }
}

impl Canonical for BasketSide {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Buy => "Buy",
            Self::Sell => "Sell",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("Buy") => Ok(Self::Buy),
            Some("Sell") => Ok(Self::Sell),
            _ => Err(CanonicalError::new(0, "invalid BasketSide")),
        }
    }
}

impl Canonical for StatutoryFlag {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::FiaTpoProtected => "FiaTpoProtected",
            Self::ParcelPiiStripped => "ParcelPiiStripped",
            Self::RealEntityAnalog => "RealEntityAnalog",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("FiaTpoProtected") => Ok(Self::FiaTpoProtected),
            Some("ParcelPiiStripped") => Ok(Self::ParcelPiiStripped),
            Some("RealEntityAnalog") => Ok(Self::RealEntityAnalog),
            _ => Err(CanonicalError::new(0, "invalid StatutoryFlag")),
        }
    }
}

impl Canonical for SubjectScope {
    fn to_value(&self) -> Value {
        obj([
            ("basket", self.basket.to_value()),
            ("tracts", self.tracts.to_value()),
            ("units", self.units.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["basket", "tracts", "units"])?;
        Ok(Self {
            units: Vec::<UnitId>::from_value(value.get("units").expect("checked"))?,
            tracts: Vec::<TractId>::from_value(value.get("tracts").expect("checked"))?,
            basket: Option::<BasketId>::from_value(value.get("basket").expect("checked"))?,
        })
    }
}

impl Canonical for PossessionMode {
    fn to_value(&self) -> Value {
        match self {
            Self::Custodial => Value::str("Custodial"),
            Self::ReferenceOnly { hash, locator } => variant(
                "ReferenceOnly",
                obj([("hash", hash.to_value()), ("locator", locator.to_value())]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if value.as_str() == Some("Custodial") {
            return Ok(Self::Custodial);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid PossessionMode"))?;
        match fields[0].0.as_str() {
            "ReferenceOnly" => {
                require_fields(&fields[0].1, &["hash", "locator"])?;
                Ok(Self::ReferenceOnly {
                    hash: Digest32::from_value(fields[0].1.get("hash").expect("checked"))?,
                    locator: String::from_value(fields[0].1.get("locator").expect("checked"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown PossessionMode variant")),
        }
    }
}

impl Canonical for OcapEntry {
    fn to_value(&self) -> Value {
        obj([
            ("agreement", self.agreement.to_value()),
            ("mode", self.mode.to_value()),
            ("nation", self.nation.to_value()),
            ("rights", self.rights.to_value()),
            ("scope", self.scope.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["agreement", "mode", "nation", "rights", "scope"])?;
        Ok(Self {
            nation: NationId::from_value(value.get("nation").expect("checked"))?,
            agreement: Option::<Digest32>::from_value(value.get("agreement").expect("checked"))?,
            mode: PossessionMode::from_value(value.get("mode").expect("checked"))?,
            scope: SubjectScope::from_value(value.get("scope").expect("checked"))?,
            rights: BTreeSet::<String>::from_value(value.get("rights").expect("checked"))?,
        })
    }
}

impl Canonical for Label {
    fn to_value(&self) -> Value {
        let basket_sides = Value::Array(
            self.basket_sides
                .iter()
                .map(|(b, s)| Value::Array(vec![b.to_value(), s.to_value()]))
                .collect(),
        );
        obj([
            ("basket_sides", basket_sides),
            ("funds", self.funds.to_value()),
            ("licences", self.licences.to_value()),
            ("ndas", self.ndas.to_value()),
            ("ocap", self.ocap.to_value()),
            ("statutory", self.statutory.to_value()),
            ("tenants", self.tenants.to_value()),
            ("tier", self.tier.to_value()),
            ("walls", self.walls.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "basket_sides",
                "funds",
                "licences",
                "ndas",
                "ocap",
                "statutory",
                "tenants",
                "tier",
                "walls",
            ],
        )?;
        let raw_pairs = value
            .get("basket_sides")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "Label.basket_sides must be an array"))?;
        let mut pairs = Vec::with_capacity(raw_pairs.len());
        for item in raw_pairs {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "basket_sides entry must be [basket, side]"))?;
            pairs.push((
                BasketId::from_value(&pair[0])?,
                BasketSide::from_value(&pair[1])?,
            ));
        }
        if pairs.windows(2).any(|w| w[0] >= w[1]) {
            return Err(CanonicalError::new(
                0,
                "Label.basket_sides must be unique and ascending by Ord",
            ));
        }
        Ok(Self {
            tier: LabelTier::from_value(value.get("tier").expect("checked"))?,
            tenants: BTreeSet::<TenantId>::from_value(value.get("tenants").expect("checked"))?,
            funds: BTreeSet::<FundId>::from_value(value.get("funds").expect("checked"))?,
            walls: BTreeSet::<WallId>::from_value(value.get("walls").expect("checked"))?,
            ndas: BTreeSet::<NdaId>::from_value(value.get("ndas").expect("checked"))?,
            licences: LicenceSet::from_value(value.get("licences").expect("checked"))?,
            ocap: BTreeSet::<OcapEntry>::from_value(value.get("ocap").expect("checked"))?,
            basket_sides: pairs.into_iter().collect(),
            statutory: BTreeSet::<StatutoryFlag>::from_value(
                value.get("statutory").expect("checked"),
            )?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_tier_order() {
        assert!(LabelTier::Public < LabelTier::Internal);
        assert!(LabelTier::Internal < LabelTier::Venture);
        assert!(LabelTier::Venture < LabelTier::Mnpi);
    }

    #[test]
    fn label_public_is_identity() {
        let mut x = Label::public();
        x.tier = LabelTier::Venture;
        x.tenants.insert(TenantId::new("syn-a").unwrap());
        x.statutory.insert(StatutoryFlag::FiaTpoProtected);
        assert_eq!(Label::public().join(&x).unwrap(), x);
        assert_eq!(x.join(&Label::public()).unwrap(), x);
    }

    #[test]
    fn label_join_max_tier_unions() {
        let mut a = Label::public();
        a.tier = LabelTier::Internal;
        a.tenants.insert(TenantId::new("syn-a").unwrap());
        a.statutory.insert(StatutoryFlag::FiaTpoProtected);

        let mut b = Label::public();
        b.tier = LabelTier::Mnpi;
        b.tenants.insert(TenantId::new("syn-b").unwrap());
        b.statutory.insert(StatutoryFlag::ParcelPiiStripped);

        let j = a.join(&b).unwrap();
        assert_eq!(j.tier, LabelTier::Mnpi);
        assert_eq!(j.tenants.len(), 2);
        assert_eq!(j.statutory.len(), 2);
    }

    #[test]
    fn join_semilattice_properties() {
        let mut s = 0x5eed_0030_a742_u64;
        fn next(state: &mut u64) -> u64 {
            *state ^= *state << 13;
            *state ^= *state >> 7;
            *state ^= *state << 17;
            *state
        }
        let tiers = [
            LabelTier::Public,
            LabelTier::Internal,
            LabelTier::Venture,
            LabelTier::Mnpi,
        ];
        let flags = [
            StatutoryFlag::FiaTpoProtected,
            StatutoryFlag::ParcelPiiStripped,
            StatutoryFlag::RealEntityAnalog,
        ];
        let mk = |state: &mut u64| -> Label {
            let mut l = Label::public();
            l.tier = tiers[(next(state) as usize) % tiers.len()];
            if next(state) & 1 != 0 {
                l.tenants.insert(TenantId::new("syn-a").unwrap());
            }
            if next(state) & 1 != 0 {
                l.tenants.insert(TenantId::new("syn-b").unwrap());
            }
            if next(state) & 1 != 0 {
                l.statutory.insert(flags[(next(state) as usize) % flags.len()]);
            }
            l
        };
        for _ in 0..10_000 {
            let a = mk(&mut s);
            let b = mk(&mut s);
            let c = mk(&mut s);
            let ab = a.join(&b).unwrap();
            let ba = b.join(&a).unwrap();
            assert_eq!(ab, ba);
            assert_eq!(a.join(&a).unwrap(), a);
            assert_eq!(ab.join(&c).unwrap(), a.join(&b.join(&c).unwrap()).unwrap());
            assert!(ab.tier >= a.tier && ab.tier >= b.tier);
            assert!(a.tenants.is_subset(&ab.tenants));
            assert!(a.statutory.is_subset(&ab.statutory));
        }
    }
}
