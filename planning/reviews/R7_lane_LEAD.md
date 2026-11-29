# R7 lane report — lead (in progress, 2026-11-28)

## Candidates fixed

| Rule | Subject | Fix |
|---|---|---|
| registry.schema | `registries/programs.toml` | §5.3 fenced `[[program]]` schema (bridge stage, evidence class, track, real-world eligibility, stop/park outcomes) |
| registry.owner | `registries/programs.toml` | BD-635 title names it |
| registry.schema | `registries/capabilities.toml` | §5.3 fenced `[[capability]]` schema |
| registry.owner | `registries/capabilities.toml` | BD-645 title names it |
| registry.schema | `registries/partners.toml` | §40.8 fenced `[[partner]]` schema (three eligibilities separate, agreement clock fields) |
| registry.owner | `registries/gates.toml` | BD-007 title names FMT-GATE-1 and the registry |
| registry.schema, registry.owner | FMT-GATEADD-1 | §36.1 caption comment on `GateAddendum`; BD-270 title names it |
| registry.schema | FMT-ADVCASE-1 | §35.5 lead-in now introduces the fenced `AdversarialCase` record |
| crate.contract | `fforest-slice` | BD-601 writes `experimental/fforest-slice/CONTRACT.md` and its §31.5 row |

| P5 handoff | BD-751 M1 FA probe | BD-349 `depends+ BD-751`; BD-751 closes on a recorded 529 receipt when the pin is not yet retrievable, so M1 never waits on the owner's push |
| P5 handoff | §36.1 `GateMeasurementRecord.commit` | now `commit`/`tree: GitObjectId` and `xtask_sha256` (P-10, ADR-SCOPE-05); dirty or mismatched tree refuses 240; BD-007 binds them |
| P5 handoff | §6.1 ADR-NAME-01 | states the `xtask` Tooling exception and the per-milestone bin allowlist (§31.8, BD-002) |
| P5 handoff | §40.1 ADR-TRACK-01 | points at the §30.5 `experimental` closure row |

| P4 handoff | verb milestone tags | §27.19 `gym tasks`/`world describe`/`policy check|compile`, §28.15 `world list|show` and `doctor`, §29.8 `explain` retagged [M1] (verbs are generated from the M1 registry, BD-301; the M0 probes are library code); `effect list|revoke` retagged [M2] with `--reserve` (BD-404) |
| P4 handoff | `registries/claim_ceiling.toml` | §40.1 fenced `[[ceiling]]` schema |
| P4 handoff | FMT-GATEREC-1, FMT-ORACLE-1 owners | BD-270 and BD-271 titles name them |

| ancestry (from BD-271 owner title) | FMT-ORACLE-1 | BD-153 `depends+ BD-271` (format before its first M0 producer; BD-271 moves to M0, deps M0 only); BD-271 added to the named interface beads (beads/README.md) |

| P5 handoff | BD-820 GATE-FSIM-01 run (optional simbridge) | BD-529 `depends+ BD-820`: M4 records the verdict either way (no orphan bead), never waits on a pass |

| P3B handoff (probe row 8) | BD-190 / BD-180 | BD-190 added to named interface beads; BD-180 `depends+ BD-190` (regime module after the crate skeleton) |
| P3B handoff (probe row 8) | code 308 | BD-040 registers 308 at M0 (world binding); P4 §28.14 sentence matches |
| P3B handoff | §33.8 fringe HHI | figures labelled as the unperturbed frame |
| verb.late | `doctor` | BD-083 retitled: it builds the M0 probe library; BD-309 exposes the verb at M1 |

## Allowed

| Subject | Reason |
|---|---|
| `registries/gates.toml#schema` | the §36.1 FMT-GATE-1 prose list types every field (LD7-3) |

## Checker corrections (lead-reviewed, self-test passes)

- Sentences no longer split inside parentheses, so a parenthetical governed by "rejects" stays a negative test
  (BD-002's allowlist rule named M2 binaries as if it used them at M0).
- A schedule statement ("… arrive at M2", "reserved") is not a use (BD-004 caused three false `crate.unlock-late`).
- Net effect on the current plan: 3 false `unlock-late` rows removed, no row added.
- A bare verb (no sub-key) now registers by its literal `` `fforest <verb>` `` spelling in a registration sentence;
  the five P4 allow rows for `triage`, `next`, `capabilities`, `doctor` and `explain` were removed (backup
  `$BUILD_SSD/tmp/lead_verify/allow_before_bare_fix.tsv`).
- Allow rows reviewed: gates, baselines, truth_families, signature_acts, attacks and units each type every field (kept).

## Tooling

- `verify_all.py` printed check_types but never failed on an undefined type; it now does (R7).

## Handed to other lanes

- P5: `fforest-slice#layer` needs the §31.5 row (layer U, experimental workspace) in `P5A.md`.
