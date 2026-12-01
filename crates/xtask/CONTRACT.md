# xtask contract

Status: planned (§0.4). Version: none yet. Determinism: stated by the owner bead.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): allowlist, lifts, caps, registries, gate records. Layer: T (verification; §31.5: may depend on everything, links no forestry crate) (§31.5). Closure: main. Unlocked at M0.

## Ownership and exclusions

Planned: the owner bead fills this section when it builds the code.

## Public types and formats

Planned: the owner bead fills this section when it builds the code.

## Invariants and guards

Planned: the owner bead fills this section when it builds the code.

## Refusals

Planned: the owner bead fills this section when it builds the code.

## No claims

Planned: the owner bead fills this section when it builds the code.

## Stack, lifts and analogues

Lift L-08 (registries/lifts.toml): `xtask::blake3` is FrankenSim `crates/fs-blake3/src/lib.rs` at the FF-SIM-00 pin with `pub mod identity` (origin line 29) and the `#[ignore]`d timing A/B test (origin lines 642–761, kept identical to L-01's transform) removed and the four-line provenance header added, by the one patch the row names. It is never edited in place (INV-SCOPE-3); `xtask check-lifts` replays it and runs its golden `blake3_b3sum::golden_l08`. The owner bead fills the rest of this section when it builds the code.

## Verbs and gates

Planned: the owner bead fills this section when it builds the code.

## Split or retirement

No split planned through M4 (§31.4).
