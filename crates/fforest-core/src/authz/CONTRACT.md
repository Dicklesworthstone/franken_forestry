# fforest-core::authz contract

Status: implemented M0 S0 authorization DTO and ratification wire slice (BD-030, BD-813). Determinism: exact for `WorldKind`, `Label`, `LicenceSet`, and `FMT-RATIFY-1` P-8 codecs; no signing or verification keys live in this module.

## Purpose, layer, closure and unlock

Boundary module of `fforest-core` (§31.6) owning S0 authorization, confidentiality-label, and world-isolation DTOs (`WorldKind`, `TruthCommitment`, `SubjectScope`, `LabelTier`, `PossessionMode`, `BasketSide`, `StatutoryFlag`, `OcapEntry`, `Label`, and re-exports of `LicenceSet` and `Untrusted`). Layer: S0 core, inside `fforest-core` (§31.5), std only, `#![forbid(unsafe_code)]`. Closure: main. Unlocked at M0.

## Ownership and exclusions

- Owns `WorldKind` and its NL-10 equality join (Sim/Shadow/Replay never join with Real; INV-P3).
- Owns `TruthCommitment`, `SubjectScope`, `LabelTier`, `PossessionMode`, `BasketSide`, `StatutoryFlag`, `OcapEntry`, and `Label` with `Label::public()` and `Label::join()` (monotone join semilattice over tier, scopes, licences, statutory flags, and ocaps; NL-7, NL-14).
- Re-exports `LicenceSet` and `Untrusted<T>` from `fforest-core::data_contract` (`Untrusted<T>` is data only; INV-AUTH-8).
- Excludes all signing keys, verification keys, policy engines, and authority minting (deferred to M2 `fforest-authz` / `fforest-authd`; INV-P1).

### M1 envelope authorization subset (`BD-303`)

`authz::m1_subset` adds the pure S0 P-8 DTOs `SendOutcome`, `EffectState`, `EffectStateView`,
`MandateView`, and `PlanInvalidated`, plus domain-separated preimages `derive_mandate_id`
(`FMT-MANDATE-1`) and `derive_occurrence_id` (`FMT-EFFECT-1/occurrence`). At M1 `Envelope.mandate`
remains `None` and no authority or key material is introduced.

## Public types and formats

- `WorldKind::{Real { tenant }, Shadow { tenant }, Sim { scenario }, Replay { anchor }}` with `WorldKind::join(&self, other) -> Option<Self>`.
- `TruthCommitment::{Sealed, Unsealed}` (`Sealed` joins only with `Sealed`).
- `SubjectScope`, `LabelTier` (`Public < Internal < Venture < Mnpi`), `PossessionMode`, `BasketSide`, `StatutoryFlag`, `OcapEntry`.
- `Label { tier, tenants, funds, walls, ndas, licences, ocap, basket_sides, statutory }` with `Label::public()` (identity element) and `Label::join(&self, other) -> Result<Label, LicenceJoinError>`.
- Re-exports: `LicenceSet`, `Untrusted`.
- `FMT-RATIFY-1` wire types (BD-813): `PlanDigest`, `Signature`, `AnchoredTime`, `HumanRoot` (decode-only in S0), `PlanLineRef` (CLI `<plan>@<v>#<line>` and `derive_key("FMT-RATIFY-1/plan-line")`), and `Ratification` (`derive_key("FMT-RATIFY-1")`).
- `FMT-REALELIG-1` wire types and pure eligibility checker (BD-734): `RealEligibility` (`RealSourceData`, `RealOutcomeClaim`, `RealAction`), `EligibilityVerdict` (`Eligible`, `Denied(RefusalCode)`), `EligibilitySubject`, `EligibilityScope` (`derive_key("FMT-REALELIG-1/scope")`), `EligibilityDecision` (`derive_key("FMT-REALELIG-1")`), `EligibilityUse`, `check_eligibility`, and `check_eligibility_traced` (codes 308, 319, 325, 213, 114 in strict step order 0..=7).

### Frozen M0 public API slice (BD-059)

The 122 authorization items below are part of the M0 public API emitted by
`xtask api-listing fforest-core`. Use `xtask api-listing --check` to verify both digests and the listing.

- `api-listing fforest-core sha256:7fe282f3816b5d08e8a030dec74233a3d44d6170f9dc8a75ab1fe452f4e2de03`
- `api-listing fforest-core::authz sha256:8080f519fbdfe3de7e31732f0c811d8bdcf00dd92277b01272a5fee349bbb23d`

```api-listing
const fforest_core::authz::AllowedUse::ALL const: [Self; 5]
const fforest_core::authz::FMT_RATIFY_DOMAIN const: &str
const fforest_core::authz::FMT_RATIFY_PLAN_LINE_DOMAIN const: &str
const fforest_core::authz::FMT_REALELIG_DOMAIN const: &str
const fforest_core::authz::FMT_REALELIG_SCOPE_DOMAIN const: &str
const fforest_core::authz::eligibility::FMT_REALELIG_DOMAIN const: &str
const fforest_core::authz::eligibility::FMT_REALELIG_SCOPE_DOMAIN const: &str
const fforest_core::authz::m1_subset::FMT_EFFECT_OCCURRENCE_DOMAIN const: &str
const fforest_core::authz::m1_subset::FMT_MANDATE_ID_DOMAIN const: &str
const fforest_core::authz::ratify::FMT_RATIFY_DOMAIN const: &str
const fforest_core::authz::ratify::FMT_RATIFY_PLAN_LINE_DOMAIN const: &str
enum fforest_core::authz::AllowedUse enum { Ingest, Fit, Derive, PublicRelease, RawRedistribute }
enum fforest_core::authz::BanReason enum { PaidProprietarySeries, TmsRepublishedExtension, ExchangeMarketDataNoLic, ShareAlikeDatabaseTaint, NonCommercialPlatformTos, RestrictedProvincialLicence }
enum fforest_core::authz::BasketSide enum { Buy, Sell }
enum fforest_core::authz::EligibilitySubject enum { Snapshot(fforest_core::ids::Digest32), Claim(fforest_core::ids::ClaimId), TrialIntent(fforest_core::ids::Digest32) }
enum fforest_core::authz::EligibilityVerdict enum { Eligible, Denied(fforest_core::refusal::RefusalCode) }
enum fforest_core::authz::IsolationBoundary enum { SubprocessOnly, FactsOnlyNoRawExport, OracleLaneTransferred }
enum fforest_core::authz::LabelTier enum { Public, Internal, Venture, Mnpi }
enum fforest_core::authz::LicenceJoinError enum { ConflictingObligation { source_id: alloc::string::String } }
enum fforest_core::authz::LicenceTier enum { T1PublicDomain, T2OpenAttribution { licence_id: alloc::string::String, required_notice: alloc::string::String, change_note_required: bool }, T3IsolatedOrFactsOnly { boundary: fforest_core::data_contract::IsolationBoundary, max_verbatim_bytes: usize }, T4Banned { reason: fforest_core::data_contract::BanReason } }
enum fforest_core::authz::LicenceTierKey enum { T1, T2, T3, T4 }
enum fforest_core::authz::PossessionMode enum { Custodial, ReferenceOnly { hash: fforest_core::ids::Digest32, locator: alloc::string::String } }
enum fforest_core::authz::RealEligibility enum { RealSourceData, RealOutcomeClaim, RealAction }
enum fforest_core::authz::StatutoryFlag enum { FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog }
enum fforest_core::authz::WorldKind enum { Sim { world: fforest_core::ids::WorldId, truth: fforest_core::ids::context::TruthCommitment }, Replay { as_of: fforest_core::ids::context::AnchorRef }, Shadow { tenant: fforest_core::ids::TenantId }, Real { tenant: fforest_core::ids::TenantId } }
enum fforest_core::authz::eligibility::EligibilitySubject enum { Snapshot(fforest_core::ids::Digest32), Claim(fforest_core::ids::ClaimId), TrialIntent(fforest_core::ids::Digest32) }
enum fforest_core::authz::eligibility::EligibilityVerdict enum { Eligible, Denied(fforest_core::refusal::RefusalCode) }
enum fforest_core::authz::eligibility::RealEligibility enum { RealSourceData, RealOutcomeClaim, RealAction }
enum fforest_core::authz::m1_subset::EffectState enum { Prepared, Reserved, Released, Committed, DispatchClaimed, Acknowledged, Unknown, Reconciled(fforest_core::authz::m1_subset::SendOutcome), Revoked }
enum fforest_core::authz::m1_subset::SendOutcome enum { ConfirmedSent, ConfirmedNotSent }
fn fforest_core::authz::ClassCommitment::digest fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::authz::ClassCommitment::id fn(&self) -> &str
fn fforest_core::authz::ClassCommitment::new fn(id: impl core::convert::Into<alloc::string::String>, digest: fforest_core::ids::Digest32) -> Self
fn fforest_core::authz::EligibilityDecision::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::EligibilityScope::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::HumanRoot::at fn(&self) -> fforest_core::authz::ratify::AnchoredTime
fn fforest_core::authz::HumanRoot::key fn(&self) -> fforest_core::ids::KeyId
fn fforest_core::authz::HumanRoot::sig fn(&self) -> &fforest_core::authz::ratify::Signature
fn fforest_core::authz::HumanRoot::signer fn(&self) -> &fforest_core::ids::HumanId
fn fforest_core::authz::HumanRoot::terms fn(&self) -> fforest_core::ids::CanonicalTermsDigest
fn fforest_core::authz::Label::join fn(&self, other: &Self) -> core::result::Result<Self, fforest_core::data_contract::LicenceJoinError>
fn fforest_core::authz::Label::public fn() -> Self
fn fforest_core::authz::LicenceJoinError::code const fn(&self) -> fforest_core::refusal::RefusalCode
fn fforest_core::authz::LicenceSet::allowed_uses fn(&self) -> alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::AllowedUse>
fn fforest_core::authz::LicenceSet::empty fn() -> Self
fn fforest_core::authz::LicenceSet::has_t4_banned fn(&self) -> bool
fn fforest_core::authz::LicenceSet::join fn(&self, other: &Self) -> core::result::Result<Self, fforest_core::data_contract::LicenceJoinError>
fn fforest_core::authz::LicenceTier::key const fn(&self) -> fforest_core::data_contract::LicenceTierKey
fn fforest_core::authz::PlanDigest::from_hex_full fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::PlanDigest::to_hex fn(self) -> alloc::string::String
fn fforest_core::authz::PlanLineRef::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::PlanLineRef::new fn(plan: fforest_core::authz::ratify::PlanDigest, version: u32, line: fforest_core::ids::PlanLineId) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::PlanLineRef::parse_cli fn(input: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::PlanLineRef::render_cli fn(&self) -> alloc::string::String
fn fforest_core::authz::Ratification::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::RealEligibility::as_str const fn(self) -> &'static str
fn fforest_core::authz::Signature::to_hex fn(&self) -> alloc::string::String
fn fforest_core::authz::TruthCommitment::family fn(&self) -> fforest_core::ids::FamilyDigest
fn fforest_core::authz::TruthCommitment::new fn(family: fforest_core::ids::FamilyDigest, seed_commit: fforest_core::ids::Digest32, sealed_classes: alloc::vec::Vec<fforest_core::ids::context::ClassCommitment>, sealer: fforest_core::ids::HostId) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::TruthCommitment::sealed_classes fn(&self) -> &[fforest_core::ids::context::ClassCommitment]
fn fforest_core::authz::TruthCommitment::sealer fn(&self) -> &fforest_core::ids::HostId
fn fforest_core::authz::TruthCommitment::seed_commit fn(&self) -> fforest_core::ids::Digest32
fn fforest_core::authz::WorldKind::join fn(&self, other: &Self) -> core::option::Option<Self>
fn fforest_core::authz::check_eligibility fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> fforest_core::authz::eligibility::EligibilityVerdict
fn fforest_core::authz::check_eligibility_traced fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> (fforest_core::authz::eligibility::EligibilityVerdict, alloc::vec::Vec<fforest_core::refusal::RefusalCode>)
fn fforest_core::authz::eligibility::EligibilityDecision::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::eligibility::EligibilityScope::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::eligibility::RealEligibility::as_str const fn(self) -> &'static str
fn fforest_core::authz::eligibility::check_eligibility fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> fforest_core::authz::eligibility::EligibilityVerdict
fn fforest_core::authz::eligibility::check_eligibility_traced fn(d: &fforest_core::authz::eligibility::EligibilityDecision, u: &fforest_core::authz::eligibility::EligibilityUse<'_>) -> (fforest_core::authz::eligibility::EligibilityVerdict, alloc::vec::Vec<fforest_core::refusal::RefusalCode>)
fn fforest_core::authz::m1_subset::EffectState::as_unit_snake_str const fn(self) -> core::option::Option<&'static str>
fn fforest_core::authz::m1_subset::SendOutcome::as_snake_str const fn(self) -> &'static str
fn fforest_core::authz::m1_subset::SendOutcome::from_snake_str fn(s: &str) -> core::option::Option<Self>
fn fforest_core::authz::m1_subset::derive_mandate_id fn(mandate_without_id_p8: &[u8]) -> fforest_core::ids::MandateId
fn fforest_core::authz::m1_subset::derive_occurrence_id fn(world_p8: &fforest_core::canonical::Value, key: &str) -> core::result::Result<fforest_core::ids::OccurrenceId, fforest_core::canonical::Error>
fn fforest_core::authz::ratify::HumanRoot::at fn(&self) -> fforest_core::authz::ratify::AnchoredTime
fn fforest_core::authz::ratify::HumanRoot::key fn(&self) -> fforest_core::ids::KeyId
fn fforest_core::authz::ratify::HumanRoot::sig fn(&self) -> &fforest_core::authz::ratify::Signature
fn fforest_core::authz::ratify::HumanRoot::signer fn(&self) -> &fforest_core::ids::HumanId
fn fforest_core::authz::ratify::HumanRoot::terms fn(&self) -> fforest_core::ids::CanonicalTermsDigest
fn fforest_core::authz::ratify::PlanDigest::from_hex_full fn(s: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::ratify::PlanDigest::to_hex fn(self) -> alloc::string::String
fn fforest_core::authz::ratify::PlanLineRef::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::ratify::PlanLineRef::new fn(plan: fforest_core::authz::ratify::PlanDigest, version: u32, line: fforest_core::ids::PlanLineId) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::ratify::PlanLineRef::parse_cli fn(input: &str) -> core::result::Result<Self, fforest_core::ids::IdError>
fn fforest_core::authz::ratify::PlanLineRef::render_cli fn(&self) -> alloc::string::String
fn fforest_core::authz::ratify::Ratification::digest fn(&self) -> core::result::Result<fforest_core::ids::Digest32, fforest_core::canonical::Error>
fn fforest_core::authz::ratify::Signature::to_hex fn(&self) -> alloc::string::String
mod fforest_core::authz mod authz
mod fforest_core::authz::eligibility mod eligibility
mod fforest_core::authz::m1_subset mod m1_subset
mod fforest_core::authz::ratify mod ratify
struct fforest_core::authz::AnchoredTime struct { pub at: fforest_core::time::ForestTime, pub witness: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_core::authz::ClassCommitment struct { .. }
struct fforest_core::authz::EligibilityDecision struct { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: fforest_core::ids::context::WorldKind, pub basis: fforest_core::ids::Digest32, pub approved_by: fforest_core::ids::Principal, pub expires_at: fforest_core::authz::ratify::AnchoredTime, pub verdict: fforest_core::authz::eligibility::EligibilityVerdict }
struct fforest_core::authz::EligibilityScope struct { pub tenant: fforest_core::ids::TenantId, pub purpose: alloc::string::String, pub subject: fforest_core::authz::eligibility::EligibilitySubject }
struct fforest_core::authz::EligibilityUse struct<'a> { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: &'a fforest_core::ids::context::WorldKind, pub implicit_real: bool, pub effect: bool, pub now: fforest_core::authz::ratify::AnchoredTime, pub rights_current: bool, pub revoked: bool, pub deployment_open: bool, pub decision_grade: bool, pub within_tolerance: core::option::Option<bool>, pub evidence_synthetic: bool, pub signer_verified: core::option::Option<bool>, pub approver_authorized: core::option::Option<bool> }
struct fforest_core::authz::HumanRoot struct { .. }
struct fforest_core::authz::Label struct { pub tier: fforest_core::authz::LabelTier, pub tenants: alloc::collections::btree::set::BTreeSet<fforest_core::ids::TenantId>, pub funds: alloc::collections::btree::set::BTreeSet<fforest_core::ids::FundId>, pub walls: alloc::collections::btree::set::BTreeSet<fforest_core::ids::WallId>, pub ndas: alloc::collections::btree::set::BTreeSet<fforest_core::ids::NdaId>, pub licences: fforest_core::data_contract::LicenceSet, pub ocap: alloc::collections::btree::set::BTreeSet<fforest_core::authz::OcapEntry>, pub basket_sides: alloc::collections::btree::set::BTreeSet<(fforest_core::ids::BasketId, fforest_core::authz::BasketSide)>, pub statutory: alloc::collections::btree::set::BTreeSet<fforest_core::authz::StatutoryFlag> }
struct fforest_core::authz::LicenceSet struct { pub tiers: alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::LicenceTierKey>, pub sources: alloc::collections::btree::map::BTreeMap<alloc::string::String, fforest_core::data_contract::SourceObligation> }
struct fforest_core::authz::NoticeEntry struct { pub source_id: alloc::string::String, pub licence_id: alloc::string::String, pub text: alloc::string::String, pub change_note: core::option::Option<alloc::string::String> }
struct fforest_core::authz::OcapEntry struct { pub nation: fforest_core::ids::NationId, pub agreement: core::option::Option<fforest_core::ids::Digest32>, pub mode: fforest_core::authz::PossessionMode, pub scope: fforest_core::authz::SubjectScope, pub rights: alloc::collections::btree::set::BTreeSet<alloc::string::String> }
struct fforest_core::authz::PlanDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::authz::PlanLineRef struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub line: fforest_core::ids::PlanLineId }
struct fforest_core::authz::Ratification struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub roots: alloc::vec::Vec<fforest_core::authz::ratify::HumanRoot>, pub at: fforest_core::authz::ratify::AnchoredTime }
struct fforest_core::authz::Signature struct(pub [u8; 64]);
struct fforest_core::authz::SourceObligation struct { pub terms_sha256: fforest_core::ids::Sha256, pub terms_version: alloc::string::String, pub tier: fforest_core::data_contract::LicenceTierKey, pub uses: alloc::collections::btree::set::BTreeSet<fforest_core::data_contract::AllowedUse>, pub isolation: core::option::Option<(fforest_core::data_contract::IsolationBoundary, usize)>, pub notice: core::option::Option<fforest_core::data_contract::NoticeEntry>, pub entitlement: core::option::Option<fforest_core::ids::Digest32>, pub lineage: alloc::vec::Vec<alloc::string::String> }
struct fforest_core::authz::SubjectScope struct { pub units: alloc::vec::Vec<fforest_core::ids::UnitId>, pub tracts: alloc::vec::Vec<fforest_core::ids::TractId>, pub basket: core::option::Option<fforest_core::ids::BasketId> }
struct fforest_core::authz::TruthCommitment struct { .. }
struct fforest_core::authz::Untrusted struct<T>(pub T);
struct fforest_core::authz::eligibility::EligibilityDecision struct { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: fforest_core::ids::context::WorldKind, pub basis: fforest_core::ids::Digest32, pub approved_by: fforest_core::ids::Principal, pub expires_at: fforest_core::authz::ratify::AnchoredTime, pub verdict: fforest_core::authz::eligibility::EligibilityVerdict }
struct fforest_core::authz::eligibility::EligibilityScope struct { pub tenant: fforest_core::ids::TenantId, pub purpose: alloc::string::String, pub subject: fforest_core::authz::eligibility::EligibilitySubject }
struct fforest_core::authz::eligibility::EligibilityUse struct<'a> { pub kind: fforest_core::authz::eligibility::RealEligibility, pub scope: fforest_core::ids::Digest32, pub world: &'a fforest_core::ids::context::WorldKind, pub implicit_real: bool, pub effect: bool, pub now: fforest_core::authz::ratify::AnchoredTime, pub rights_current: bool, pub revoked: bool, pub deployment_open: bool, pub decision_grade: bool, pub within_tolerance: core::option::Option<bool>, pub evidence_synthetic: bool, pub signer_verified: core::option::Option<bool>, pub approver_authorized: core::option::Option<bool> }
struct fforest_core::authz::m1_subset::EffectStateView struct { pub occurrence: fforest_core::ids::OccurrenceId, pub state: fforest_core::authz::m1_subset::EffectState, pub attested_by: fforest_core::ids::ServiceId }
struct fforest_core::authz::m1_subset::MandateView struct { pub id: fforest_core::ids::MandateId, pub remaining_budget: fforest_core::ids::ClaimRef, pub pending_exposure: fforest_core::ids::ClaimRef, pub expires: fforest_core::authz::ratify::AnchoredTime }
struct fforest_core::authz::m1_subset::PlanInvalidated struct { pub changed: alloc::vec::Vec<fforest_core::refusal::StaleRef>, pub fresh_plan: core::option::Option<fforest_core::ids::PlanDigest> }
struct fforest_core::authz::ratify::AnchoredTime struct { pub at: fforest_core::time::ForestTime, pub witness: core::option::Option<fforest_core::ids::Digest32> }
struct fforest_core::authz::ratify::HumanRoot struct { .. }
struct fforest_core::authz::ratify::PlanDigest struct(pub fforest_core::ids::Digest32);
struct fforest_core::authz::ratify::PlanLineRef struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub line: fforest_core::ids::PlanLineId }
struct fforest_core::authz::ratify::Ratification struct { pub plan: fforest_core::authz::ratify::PlanDigest, pub version: u32, pub roots: alloc::vec::Vec<fforest_core::authz::ratify::HumanRoot>, pub at: fforest_core::authz::ratify::AnchoredTime }
struct fforest_core::authz::ratify::Signature struct(pub [u8; 64]);
```

## Invariants and guards

- INV-P3: `WorldKind::join` is strict equality; `Shadow { t }` and `Real { t }` return `None`.
- NL-7 / NL-14: `Label::join` takes the maximum `LabelTier`, unions `tenants`, `funds`, `walls`, `ndas`, `ocap`, `basket_sides`, and `statutory`, and joins `licences` without dropping sovereignty (`ocap`) or `T4Banned` obligations; conflicting obligations for the same source ID return `Err(LicenceJoinError::ConflictingObligation { source_id })` rather than picking a side.
- INV-AUTH-8: `Untrusted<T>` carries raw untrusted data and confers no verification or authority.
- INV-CX-1: zero `std::{fs,net,env,time}` or runtime imports.

## Refusals

- `WorldKind` / scope mismatches surface as FFOREST-REF-114 downstream (BD-051); `Label::join` propagates `LicenceJoinError::ConflictingObligation { source_id }` without attaching a code (callers surface FFOREST-REF-276 ConflictingSourceObligation, exit 7; B3D-WP-03-66).
- Core ID and FMT-ANCHOR-1 parsing refusals remain FFOREST-REF-110 (exit 2) and FFOREST-REF-218 (exit 8) in `fforest-core::ids`.

## No claims

- No M2 authorization policy enforcement (BD-400), no Ed25519 or asymmetric signature verification, no signing or verification key material, and no authority minting (BD-390 / `fforest-authd`; INV-P1, OPEN-AUTH-1, LEAD DECISION B3D-LEAD-06). `HumanRoot` has no public constructor in S0.
- Constructing a `Label` or `WorldKind` value proves nothing about external custody or identity attestation.

## Stack, lifts and analogues

Pure Rust `std` only; no external crates. Uses `fforest-core::ids` (L-01 BLAKE3 via `Digest32`) and `fforest-core::data_contract`. No lift or analogue row directly owned by this module.

## Verbs and gates

Serves no CLI verb directly. Verified by `cargo test -p fforest-core` (`authz::tests::*`, `authz::label_props::join_semilattice`), `e2e/wp01_ids.sh` (BD-030), `xtask check-contracts` (GATE-CONTRACT-01), and `xtask check-caps`.

## Split or retirement

At M2 this boundary becomes `fforest-authz` (K0, verification only; §31.4, §31.5); move this contract with it.
