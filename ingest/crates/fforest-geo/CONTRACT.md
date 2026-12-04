# fforest-geo contract

Status: planned (§0.4). Version: none yet. Determinism: stated by the owner bead.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): CRS subset and formats; modules crs, vector, raster, cog, gpkg, shp, las. Layer: V ingest (asupersync-free) (§31.5). Closure: ingest. Unlocked at M0.

## Ownership and exclusions

Planned: the owner bead fills this section when it builds the code.

### vector::predicates (BD-444)

`vector` owns the exact geometric predicates every vector check uses: BD-135's validity checks and BD-137's overlay
call only these, never a float orientation test (B3D-WP-04-12). The predicates are FrankenSim's, lifted (L-05); this
crate adds no predicate of its own.

## Public types and formats

Planned: the owner bead fills this section when it builds the code.

### vector::predicates and vector::expansion (BD-444)

- `vector::predicates`: `Sign { Negative, Zero, Positive }` (`Zero`: the determinant is exactly 0),
  `Stage { Filtered, Adaptive, Exact }`, `orient2d`, `orient3d`, `incircle`, `insphere` and their `*_with_stage`
  forms, and the Simulation-of-Simplicity tie-breakers `orient2d_sos(pa, pb, pc, ia, ib, ic)` and
  `orient3d_sos(pa, pb, pc, pd, [u64; 4])`.
- `vector::expansion` (file `vector/predicates/expansion.rs`): Shewchuk expansion arithmetic on
  `fforest_core::lift::eft` (`two_diff`, `fast_expansion_sum_zeroelim`, `scale_expansion_zeroelim`,
  `expansion_product`, `expansion_diff`, `expansion_sign`, `estimate`, `prod_diff`, `diff_expansion`).

The origin names, signatures and bytes are kept.

## Invariants and guards

Planned: the owner bead fills this section when it builds the code.

### Exact predicates (BD-444)

- A sign is exact for finite inputs whose coordinate differences and their degree-≤5 monomials stay in the normal f64
  range: a float filter with Shewchuk's proven static bound, then (orient2d) the adaptive stages or the exact
  expansion stage. The four origin degeneracies (collinear, cocircular, coplanar, cospherical) give `Zero`.
- Non-finite coordinates and detected intermediate overflow panic before any sign is returned (fail closed).
- `orient2d_sos` and `orient3d_sos` never return `Zero` for distinct indices, are antisymmetric under argument swaps
  and resolve identical ties identically.
- Straight-line IEEE arithmetic: the same bits on every conforming target.

## Refusals

Planned: the owner bead fills this section when it builds the code.

## No claims

Planned: the owner bead fills this section when it builds the code.

### Exact predicates (BD-444)

No claim below the normal range: a computation that underflows to subnormals is outside the certificate (the origin's
no-claim, inherited). No claim of throughput beyond the origin's filter-rate tests.

## Stack, lifts and analogues

Planned: the owner bead fills this section when it builds the code.

### L-05 (BD-444)

`vector::predicates` and `vector::expansion` are lift L-05 (`registries/lifts.toml`, unlock M1): FrankenSim
`crates/fs-ivl/src/predicates.rs` and `crates/fs-ivl/src/expansion.rs` at the FF-SIM-00 pin
`f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` (blobs `1ff2cf9b…` and `7122e623…`). Nothing is excluded. Each file has two
registered patches, the provenance header and one path prefix (`fs_math::eft` → `fforest_core::lift::eft`;
`crate::expansion` → `super::expansion`, with `expansion` declared beside `predicates` in `vector/mod.rs`). Both `mod`
lines carry `#[rustfmt::skip]`; `xtask check-lifts` replays the files, and they are never edited in place
(INV-SCOPE-3). The golden `vector::golden::l05_predicates_match_origin` compares the sign and stage of the origin's
fixtures and of 6 × 10⁴ drawn cases (lattice, ulp-perturbed degeneracies, floats; SeedRoot domain
`GATE-LIFT-01/L-05/v1`) with the origin's at the pin (`tests/golden/lift/L-05/`, origin side from
`crates/xtask/golden_gen`).

The only dependency is `fforest-core` by path (S0, asupersync-free, §30.5). No runtime and no FrankenSim crate enter
the ingest closure.

## Verbs and gates

Planned: the owner bead fills this section when it builds the code.

### GATE-LIFT-01 (BD-444)

L-05 is GATE-LIFT-01's M1 row (§31.10). Its record is made once M1 is the active milestone.

## Split or retirement

No split planned through M4 (§31.4).
