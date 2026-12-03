# fforest-core::authz contract

Status: implemented M0 S0 authorization DTO and ratification wire slice (BD-030, BD-813). Determinism: exact for `WorldKind`, `Label`, `LicenceSet`, and `FMT-RATIFY-1` P-8 codecs; no signing or verification keys live in this module.

## Purpose, layer, closure and unlock

Boundary module of `fforest-core` (§31.6) owning S0 authorization, confidentiality-label, and world-isolation DTOs (`WorldKind`, `TruthCommitment`, `SubjectScope`, `LabelTier`, `PossessionMode`, `BasketSide`, `StatutoryFlag`, `OcapEntry`, `Label`, and re-exports of `LicenceSet` and `Untrusted`). Layer: S0 core, inside `fforest-core` (§31.5), std only, `#![forbid(unsafe_code)]`. Closure: main. Unlocked at M0.

## Ownership and exclusions

- Owns `WorldKind` and its NL-10 equality join (Sim/Shadow/Replay never join with Real; INV-P3).
- Owns `TruthCommitment`, `SubjectScope`, `LabelTier`, `PossessionMode`, `BasketSide`, `StatutoryFlag`, `OcapEntry`, and `Label` with `Label::public()` and `Label::join()` (monotone join semilattice over tier, scopes, licences, statutory flags, and ocaps; NL-7, NL-14).
- Re-exports `LicenceSet` and `Untrusted<T>` from `fforest-core::data_contract` (`Untrusted<T>` is data only; INV-AUTH-8).
- Excludes all signing keys, verification keys, policy engines, and authority minting (deferred to M2 `fforest-authz` / `fforest-authd`; INV-P1).

## Public types and formats

- `WorldKind::{Real { tenant }, Shadow { tenant }, Sim { scenario }, Replay { anchor }}` with `WorldKind::join(&self, other) -> Option<Self>`.
- `TruthCommitment::{Sealed, Unsealed}` (`Sealed` joins only with `Sealed`).
- `SubjectScope`, `LabelTier` (`Public < Internal < Venture < Mnpi`), `PossessionMode`, `BasketSide`, `StatutoryFlag`, `OcapEntry`.
- `Label { tier, tenants, funds, walls, ndas, licences, ocap, basket_sides, statutory }` with `Label::public()` (identity element) and `Label::join(&self, other) -> Result<Label, LicenceJoinError>`.
- Re-exports: `LicenceSet`, `Untrusted`.
- `FMT-RATIFY-1` wire types (BD-813): `PlanDigest`, `Signature`, `AnchoredTime`, `HumanRoot` (decode-only in S0), `PlanLineRef` (CLI `<plan>@<v>#<line>` and `derive_key("FMT-RATIFY-1/plan-line")`), and `Ratification` (`derive_key("FMT-RATIFY-1")`).
- `FMT-REALELIG-1` wire types and pure eligibility checker (BD-734): `RealEligibility` (`RealSourceData`, `RealOutcomeClaim`, `RealAction`), `EligibilityVerdict` (`Eligible`, `Denied(RefusalCode)`), `EligibilitySubject`, `EligibilityScope` (`derive_key("FMT-REALELIG-1/scope")`), `EligibilityDecision` (`derive_key("FMT-REALELIG-1")`), `EligibilityUse`, `check_eligibility`, and `check_eligibility_traced` (codes 308, 319, 325, 213, 114 in strict step order 0..=7).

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
