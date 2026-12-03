//! Shared world identity, sealed commitments, and M0 confidentiality/sovereignty labels (§28.2, §28.6, §28.11, BD-030).
//!
//! These are pure identity and join-semilattice DTOs (NL-7, NL-10, NL-14). Authority verification
//! and M2 clearance policy remain owned by their corresponding admission boundaries (`BD-400`).

use std::collections::BTreeSet;

pub mod eligibility;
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
        for _ in 0..2_000 {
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
