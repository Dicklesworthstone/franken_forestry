# ADR-NAME-01: names

Status: decided by default (§0.3 decision register: due M0, week 1; default until decided: the names of the §6.1
decision; blocks crate publication only). Source: plan §6.1, spine §S1, lesson L10. Enforced by `xtask check-names`
(BD-002).

## Decision

Crates are `fforest-*`, the binary is `fforest`, environment variables are `FFOREST_*` and refusal codes are
`FFOREST-REF-nnn` (spine §S1). The one Tooling exception is `xtask`. Further binaries are allowlisted per milestone
and closure in §31.8 FMT-ALLOW-1 (`registries/allowlist.toml` `bins`): at M0 `xtask`, `fforest`, `fforest-sealer`
(the bin target of `fforest-gym`) and `fforest-ingest` (the bin target of `fforest-ingest`, ingest closure only;
B3D-WP-03-40); at M2 `fforest-authd`, `fforest-mcp` and `fforest-fsim-worker`; `fforest-slice` in the experimental
workspace (§40.1). `fforestd` stays reserved until an amendment admits it.

## Why

franken_mining's first names (`fm-*`, `fmd`, `fm`, `fmn`) were already taken (L10). On 2026-11-28 `fforest` and
`fforest-core` were free on crates.io; one short prefix shared by crates, binary, variables and codes makes every
string in a log or a `grep` attributable to this project.

## Rejected

- `ffor-*`: `ffor` 0.0.7 is already published on crates.io (an unrelated "primitive counter library").
- `ffs-*`: the sibling frankenfs uses it.
- `franken-forestry-*`: free, but long in every import, command and refusal code, and no less ambiguous.

The early design passes (B3–B7) wrote `ffor-*` crates and `FFOR-REF-` codes; spine §S1 renamed every one.

## crates.io check (2026-11-28, spine §S1)

| Name | Result |
|---|---|
| `ffor` | taken: `ffor` 0.0.7, "primitive counter library" (unrelated) |
| `fforest` | free (404) |
| `fforest-core` | free (404) |
| `franken-forestry` | free (404) |

This entry records the check as spine §S1 states it (FACT, checked 2026-11-28); BD-002 did not re-run it. Re-check
before the first crate publication, which this decision blocks.

## Enforcement

`xtask check-names` refuses FFOREST-REF-523 NotOnAllowlist (exit 8), naming the file, line and name or string, for:
a Product, Worker or Research package without the `fforest-` prefix; a Tooling package or bin other than `xtask`; a
bin not on the active FMT-ALLOW-1 row's `bins` for its package and closure; and a retired-prefix string in a tracked
`Cargo.toml`, `*.rs`, `registries/*.toml`, `CONTRACT.md` or `.cargo/config.toml` (never `planning/`, other `docs/`
files such as this one, or `tests/planted/`; B3D-WP-00-02). Environment-variable names are covered by the decision
but not checked.

A change to this decision is a superseding ADR that names what it replaces and why (§0.5).
