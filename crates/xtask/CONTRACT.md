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

### Completed refusal rows (`BD-040`, `§11.4`, `§29.7`)

Once an owner bead has filled a `registries/refusals.toml` row, `xtask check-refusals [--root <dir>]` also requires
non-empty `what` and `fix_hint`, the row's own `docs` anchor, the decided Part II retry values, and well-formed `fix_cmd`
and `alternatives` templates. A `{x}` must follow a flag its verb declares. A template whose verb or flag is not
registered yet passes, because `fforest-core` renders it as null with a hint. One that names a `commit`, `execute` or
`admin` verb exits 8, except rows 135, 136, 138, 221 and 224: the plan gives those a `commit` verb, and they always
render as null.

`xtask gen refusals [--root <dir>] [--print]` writes `crates/fforest-core/src/refusal/rows.rs` from the registry, and
`check-refusals` exits 8 naming the first stale row. A new constant there also changes `fforest-core`'s API listing.

### Claim-ceiling registry generator (`BD-315`, `§40.1`, `§40.7`)

`xtask gen claim-ceiling` and `xtask check-generated` (including `--claim-ceiling-only`) hash each
of the 18 rows in `planning/plan_parts/P7_lead.md` §40.7 with SHA-256, translate every
`(row_sha256, milestone)` cell through the reviewed map (refusing unmapped row edits with
`FFOREST-REF-218`), and emit deterministic sorted §30.6 TOML at `registries/claim_ceiling.toml`
(excluding the six constant-false no-claim flags row; `FFOREST-REF-528` exit 8 on drift).

### Agent task templates and harness (`BD-313`, `BD-314`, `GATE-AGENT-01`)

`xtask check-agent-templates` validates canonical P-8 `tests/agent/templates/<id>.json`, sorted
`tests/agent/templates/set.json` BLAKE3 digests, M1..M4 slice allocations (`72/24/48`) and equal
4-class probe strata, M1-only verbs with `B3D-WP-09-37` WP-09 split-seal oracles, and the
`FMT-ORALIC-1` block in `docs/delivery/OPEN-SURF-3.md` (`FFOREST-REF-218` exit 8 on mismatch).
`xtask gate-agent` runs the `AgentDriver` recording-shim harness, bare/raw harness-side filters,
BLAKE3 XOF Fisher–Yates randomization, exact §29.12 binomial pass probabilities, template-clustered
Hoeffding intervals (`KILL-SURF-ERGO`), and scripted reference drivers (`ref-perfect`, `ref-invent`,
`ref-attempt`).

### Surface parity check (`BD-320`, `GATE-PARITY-01`, `INV-SURF-1`)

`xtask check-parity --allowlist M0 --allowlist M1` verifies generated CLI dispatch table parity,
`< 80`-line `--help` + footer parity, `robot-docs` parity, `LOCKED_ABOVE_CEILING` / allowlist
compliance, `check-mcp-clusters` caps, and `check-generated` / `check-verbs` freshness, emitting a
canonical `FFOREST_GATE_MEASURE` document when run under `xtask gate record`.

## Split or retirement

No split planned through M4 (§31.4).
