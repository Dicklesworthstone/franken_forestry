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

### Dry-run and confirm-digest static check (`BD-306`, `INV-SURF-6`)

`xtask check-dry-run` (wired into `xtask ci::CHECKS` under `BD-306`) validates `registries/verbs.toml`
and the generated CLI table: every `kind = "prepare"` row declares `dry_run` in
`{"required", "available"}` and exposes `--dry-run` as a derived switch (never a `[[verb.arg]]`),
and every `kind = "execute"` row declares `confirm_digest_required = true` with `--confirm`
(`grant_flag = false`). Violations emit NDJSON rows and fail with `FFOREST-REF-218` (exit 8).

### MCP cluster projection check (`BD-312`, `§29.4`, `§29.9`)

`xtask check-mcp-clusters` (wired into `xtask ci::CHECKS` under `BD-312`) deterministically computes
the 4-step §29.4 MCP bucket projection from `registries/verbs.toml`, enforces §29.9 profile mappings,
required `[verb.mcp.excluded]` declarations, `grant_flag = true` exclusion, resource projection for
`robot-docs`, and the ≤ 7 tools/cluster and ≤ 40 tools/profile (including the two meta-tools) caps.
Any violation fails with `FFOREST-REF-218` (exit 8).

### Schema-fence extraction and verb documentation checks (`BD-308`, `B3D-WP-09-68`)

`xtask gen verbs` / `xtask check-generated` extract defining `FMT-*` code fences (or App. H.2 row
fallbacks) from `planning/plan_parts/*.md` into deterministic
`crates/fforest-cli/src/verbs/generated/schema_fences.txt`, failing with `FFOREST-REF-528` (exit 8)
on staleness. `xtask check-verbs --static` additionally verifies non-empty `examples` and `mistakes`
on every `registries/verbs.toml` row and resolves every `robot-docs#<anchor>` reference across
`registries/refusals.toml` and `registries/verbs.toml` (`FFOREST-REF-218`, exit 8).

### Claim-ceiling registry generator (`BD-315`, `§40.1`, `§40.7`)

`xtask gen claim-ceiling` and `xtask check-generated` (including `--claim-ceiling-only`) hash each
of the 18 rows in `planning/plan_parts/P7_lead.md` §40.7 with SHA-256, translate every
`(row_sha256, milestone)` cell through the reviewed map (refusing unmapped row edits with
`FFOREST-REF-218`), and emit deterministic sorted §30.6 TOML at `registries/claim_ceiling.toml`
(excluding the six constant-false no-claim flags row; `FFOREST-REF-528` exit 8 on drift).

## Split or retirement

No split planned through M4 (§31.4).
