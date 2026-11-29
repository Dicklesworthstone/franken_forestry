# FrankenForestry R4 Bead Ancestry, Ownership & Integration Resolution

2026-11-28 · `agy_2` (continuing from Batch 1's 17 prior `R4 ancestry` rows) · inputs: `planning/reviews/MO/R4_ANCESTRY.md`, `planning/reviews/VALIDATION_PROBE_R3.md` (§1.3, §7.3, §9), `planning/reviews/R4_lead_integration.md` (§6), and `planning/reviews/R4_P3C_integration.md`.

## Summary

- **Mechanism (append-only, no deletions):**
  - Appended **2 new owner beads** to their owning WP writer files at free IDs: `BD-058` (`planning/beads/beads_WP-01.tsv`) and `BD-315` (`planning/beads/beads_WP-09.tsv`).
  - Appended **107 field-patch rows** to `planning/beads/lead_patches.tsv` in this continuation (on top of Batch 1's **17** `depends+` rows = **124 total R4 rows**: 34 `depends+`, 11 `title`, 79 `done_when`).
  - Appended **148 reviewed non-dependency rows** to `planning/beads/ancestry_allow.tsv`.
  - Rebuilt `planning/beads/beads.tsv` via `assemble_beads.py` (**505 beads**, **1,518 edges**, delta **+2 beads / +43 edges** vs `$BUILD_SSD/tmp/anc_r4/orig/`).
- **Protected files untouched:** `planning/beads/README.md`, `planning/beads/gate_beads.tsv`, `planning/beads/wps.tsv`, all other `planning/beads/beads_*.tsv` files, and all `planning/plan_parts/*.md` files were not edited; no file was deleted. Pre-continuation backups live at `$BUILD_SSD/tmp/anc_r4/pre_agy2/` (pre-pass originals preserved intact at `$BUILD_SSD/tmp/anc_r4/orig/`).
- **Append-only prefix audit:** `lead_patches.tsv` (`470,094 → 472,342 → 543,812 B`), `ancestry_allow.tsv` (`17 → 17 → 21,881 B`), `beads_WP-01.tsv` (`13,697 → 13,697 → 14,331 B`), and `beads_WP-09.tsv` (`8,971 → 8,971 → 9,775 B`) are exact byte-prefix extensions of both `orig/` and `pre_agy2/`.
- **Targets met:** `check_ancestry.py` exits **0** with **0 candidates** and **0 ambiguous owners** against both `planning/snapshots/plan_R4_input.md` and the freshly assembled live plan; `gen_beads.py` exits **0** with **0 warnings**, **0 cycles**, **0 orphans**, and **124/124** milestone exit-gate closures; `assemble_plan.py` exits **0** (`problems=0`); `check_xrefs.py` exits **0** (`xref problems=0`); longest `done_when` is **795 chars** (`BD-397`, 0 rows > 800); **0** `scripts/e2e/` paths remain.

---

## 1. Edges added by work package (+43 edges total)

Total graph edges grew from `1,475` to `1,518` (**+43**): 20 edges from Batch 1 (`B1`, 17 `depends+` rows), 18 edges from this continuation (`agy_2`, 17 `depends+` rows), plus 5 outgoing edges declared on the two new beads (`BD-058` → `BD-030` [1]; `BD-315` → `BD-089, BD-299, BD-303, BD-308` [4]). Every cross-WP edge routes through the owner WP's exit bead or an existing named interface bead (`0` §41.2 warnings).

| WP | Edges | Batch | User → Added dep(s) | Rationale |
|---|---:|---|---|---|
| WP-00 | 2 | B1 | `BD-008 → BD-028` | Probe §7.3: `check-registries` uses M0 std-only TOML subset (527) |
| | | B1 | `BD-013 → BD-011` | Planted second asupersync id returning `FFOREST-REF-515` is `BD-011`'s `check-runtime-ids` |
| WP-01 | 8 | B1 | `BD-036 → BD-049` | Fail-closed renderer test expects `FFOREST-REF-109` from `BD-049`'s `map(claim, card)` |
| | | B1 | `BD-039 → BD-037` | §8.4 `FxClaim` carries `source: DocRef` (`BD-037`) |
| | | B1 | `BD-042 → BD-033` | §8.4 `ValidityBox` `AxisBound::Range` holds `ExactQty` (`BD-033`) |
| | | B1 | `BD-046 → BD-045` | Contract claim calibration equals weakest input's `CalibrationFlag` (`BD-045`) |
| | | B1 | `BD-047 → BD-045` | A0/A1 render `not_observable` `KnowledgeState` (`BD-045`) |
| | | agy_2 | `BD-058 → BD-030` | New owner bead (`§30.6` P-8 canonical JSON codec in `fforest-core`) depends on `fforest-core::ids` |
| | | agy_2 | `BD-059 → BD-058` | WP-01 exit covers `BD-058` (transitively wires `BD-464`, `BD-501`, `BD-504`, `BD-105`, `BD-270`) |
| | | agy_2 | `BD-041 → BD-040` | §30.8 `Kernel::run` returns `Result<Self::Out, Refusal>` (`BD-040`) |
| WP-02 | 2 | agy_2 | `BD-060 → BD-059` | §12.4 `LedgerRecord.recorded` uses `TimeBounds`/`ForestTime` via WP-01 exit (covers `BD-064`, `BD-068`; 0 critical-path growth) |
| | | agy_2 | `BD-066 → BD-059` | §12.4 `FMT-CERT-1` `Certificate.class` uses `DeterminismClass` (`BD-041`) via WP-01 exit (0 critical-path growth) |
| WP-03 | 1 | agy_2 | `BD-105 → BD-059` | Probe §7.3: §33.8 `AnalogMillUniverse` uses `ExactQty`, `EvidenceClass`, `ForestTime` and P-8 JSON via WP-01 exit (covers `BD-107`, `BD-114`) |
| WP-04 | 2 | agy_2 | `BD-135 → BD-059` | §13.4 `fforest-geo` vector stages consume WP-01 core types via WP-01 exit (0 critical-path growth) |
| | | agy_2 | `BD-136 → BD-059` | §13.4 `fforest-geo` CRS transforms emit `Claim` records and use WP-01 core types via WP-01 exit (0 critical-path growth) |
| WP-05 | 1 | agy_2 | `BD-180 → BD-159` | §15.4 `RegimeColumn` and `RegimeSearchReport` use `StandBeliefRef` and `RealizationSetId` (`BD-159`) |
| WP-06 | 5 | B1 | `BD-193 → BD-195, BD-196` | Probe §7.3: haul routes read `MarketNode`/`opened_at` (`BD-196`) and price legs with logging cards (`BD-195`) |
| | | B1 | `BD-212 → BD-221` | Probe §7.3: `FFOREST-REF-166` names separating measurement via `BD-221`'s `decision voi` engine |
| | | B1 | `BD-211 → BD-389` | Probe §7.3: committed shared-row duals come from WP-11 scheduler (`BD-350/351`), routed via WP-11 exit |
| | | agy_2 | `BD-196 → BD-119` | §19.9 `ObservationKey` uses `OutcomeVintageRule` (`BD-090`) and `MarketNode/Event` project §33.8 DTOs (`BD-105`) via WP-03 exit (covers `BD-198`) |
| WP-08 | 4 | B1 | `BD-296 → BD-285` | Probe §7.3: `GATE-FCST-02` reports cohort means and paired `d̄` from `BD-285` |
| | | agy_2 | `BD-270 → BD-059` | Probe §9: `FMT-GATEREC-1` uses §30.6 P-8 canonical JSON (`BD-058`) and WP-01 types via WP-01 exit |
| | | agy_2 | `BD-277 → BD-119, BD-273` | §10.6 `ForecastRecord` carries `OutcomeVintageRule` (`BD-090` via WP-03 exit) and `ScoringRule` (`BD-273`) |
| WP-09 | 7 | agy_2 | `BD-315 → BD-089, BD-299, BD-303, BD-308` | New owner bead (`claim_ceiling.toml` + `G-CEIL-1`/`FFOREST-REF-492`) depends on ledger anchors (`BD-089`), gate verification (`BD-299`), envelope (`BD-303`) and `robot-docs` (`BD-308`) |
| | | agy_2 | `BD-321 → BD-315` | `GATE-ENV-01` verifies render-time `G-CEIL-1` (`FFOREST-REF-492`) and `claim_ceiling.toml` |
| | | agy_2 | `BD-329 → BD-315` | WP-09 exit covers `BD-315` (transitively wires `BD-248` and M1–M4 closers) |
| | | agy_2 | `BD-303 → BD-119` | Probe §7.3: `FMT-ENV-1` tests §33.4/§33.7 S0 `DataLaneProvenance` fold (`BD-090` via WP-03 exit) |
| WP-10 | 1 | B1 | `BD-335 → BD-330` | Wedge cards cite `GATE-CARD-01a` (`BD-453`) digest via same-WP M0 closer `BD-330` |
| WP-13 | 1 | agy_2 | `BD-431 → BD-419` | Probe §7.3: `G-PUBAUTH` (`320`) and mirror role check (`330`) from `BD-400` via WP-12 exit `BD-419` |
| WP-14 | 3 | B1 | `BD-444 → BD-446` | M1 `GATE-LIFT-01` record matches preceding M0 rows filed by `BD-446` |
| | | B1 | `BD-464 → BD-059, BD-061` | Probe §7.3: `MeasUnit`/`EvidenceClass`/`Digest32`/P-8 JSON via WP-01 exit `BD-059`; `FMT-CAS-1` via interface `BD-061` |
| WP-15 | 1 | agy_2 | `BD-494 → BD-482` | P3C R4: M3 kills bead evaluates `KILL-CARB-RENDER` from `BD-482` (`GATE-CARB-01`) |
| WP-16 | 5 | B1 | `BD-504 → BD-502, BD-503` | Probe §7.3: slot protocol calls `BD-502` `fa --json` client/pin and follows `BD-503` §25.4 outcome table |
| | | B1 | `BD-512 → BD-509` | Probe §7.3: §857 arithmetic and `509` refusal come from `BD-509` tax-rule registry |
| | | B1 | `BD-522 → BD-518` | Probe §7.3: `G-QOE-1` class 1 refusing `198` is `BD-518`'s lint |
| | | agy_2 | `BD-513 → BD-515` | P3C R4: `GATE-ACCT-01` verifies `KA-ACCT-1…6` including `BD-512` elimination and `BD-515` `CashBridge` |

### Probe §7.3 row-by-row disposition (all 13 rows / 21 edges)

- **Added directly or via WP exit (9 rows / 15 edges):** `BD-008 → BD-028`, `BD-193 → BD-195, BD-196`, `BD-211 → BD-389`, `BD-212 → BD-221`, `BD-296 → BD-285`, `BD-431 → BD-419` (covers `BD-400`), `BD-464 → BD-059, BD-061`, `BD-504 → BD-502, BD-503`, `BD-512 → BD-509`, `BD-522 → BD-518`, plus `BD-105 → BD-059` (covers `BD-031, BD-033, BD-042` and `BD-058` for `BD-105`).
- **Resolved by moving duplicated clause per Probe §9 (1 row / 2 edges):** `BD-200 → BD-274, BD-286` — Probe §9 explicitly directs *"Move BD-200's e-value clause to BD-206."* `BD-206` (`GATE-MKT-03`) already reaches `BD-274`, `BD-286`, and `BD-299`; `BD-200`'s `done_when` now consumes `BD-206`'s `GATE-MKT-03` record instead of duplicating the WP-08 e-process test.
- **Deferred as Lead Items due to §41.2 no-warning / no-cycle / Week-1 timing constraints (3 partial items):**
  1. **`BD-090 → BD-031` (`ForestTime`/`RecordTime`):** §33.4 `BD-090` uses `RecordTime` (from `BD-031`) and does *not* use `ExactQty` (`BD-033`) or `EvidenceClass` (`BD-042`), which live only in `BD-105`'s §33.8 `AnalogMillUniverse` (now wired via `BD-105 → BD-059`). Routing `BD-090 → BD-059` would push the M0 Week-1 mirror sub-exit `BD-114` from depth 20 to 30 and `BD-330` from 27 to 37; adding `BD-090 → BD-031` directly causes a §41.2 warning because `BD-031` is not in `README.md`. **Proposed lead item:** add `BD-031` to `README.md` named interface beads, then wire `BD-090 → BD-031`.
  2. **`BD-052 → BD-090` (`DataLaneProvenance`):** `BD-090` is an internal WP-03 bead (direct edge causes a §41.2 warning), and routing `BD-052 → BD-119` would form a cycle with `BD-105 → BD-059` (`BD-059 → BD-052 → BD-119 → BD-105 → BD-059`). Moreover, `BD-052` delegates the S0 provenance fold test to `BD-303`, which is now wired `BD-303 → BD-119` (reaching `BD-090` cleanly). **Proposed lead item:** if `BD-052` itself must compile against `DataLaneProvenance` before WP-01 freeze, add `BD-090` (alongside `BD-031`) to `README.md` named interface beads so `BD-052 → BD-090` is acyclic and warning-free.
  3. **`BD-296 → BD-186` (FIA registration verb):** `BD-186` is a post-exit WP-05 bead (`BD-186 → BD-184 → BD-189`, `BD-186 → BD-299`, `BD-186 → BD-329`) sitting directly under `BD-349`, so no WP-05 exit bead contains `BD-186`. A direct `BD-296 → BD-186` edge is acyclic (`BD-296` sits outside `BD-299`), but triggers a §41.2 warning until `BD-186` is listed in `README.md`. **Proposed lead item:** add `BD-186` to `README.md` named interface beads, then add `BD-296 → BD-186`.

---

## 2. Reviewed `ancestry_allow.tsv` rows by reason class (148 rows)

Every remaining `check_ancestry.py` candidate was verified against the user bead's `done_when` and the actual Rust structs in the cited section. Note that adding `BD-060 → BD-059`, `BD-066 → BD-059`, `BD-303 → BD-119`, and `BD-277 → BD-119, BD-273` satisfied five of the six original `done_when`-level candidates (`BD-037`/`FMT-ANCHOR-1`, `BD-041`/`FMT-CERT-1`, `BD-108`/`FMT-ENV-1`, `BD-116`/`FFOREST-REF-225`, and `BD-273`/`ForecastRecord`) via true DAG direction without needing allow rows.

| Reason class | Rows | Beads | Explanation |
|---|---:|---:|---|
| `shared-section sibling type` | 138 | 38 | `--plan` scans every CamelCase type in all fenced code of `§X.Y` named in a bead's title, even when `§X.Y` is split across independent/parallel beads: `§8.4` (`BD-032/033/034/035/039/042/049`, 50 rows), `§13.4` (`BD-126/127/128/135/136`, 30 rows), `§33.8` Week-1 mirrors (`BD-098/099/101/102/103/104`, 18 rows; only `BD-105` builds §33.8 Rust types), `§7.4` parallel claim aspects under `BD-044` (`BD-045..048`, 9 rows), `§14.4/§15.4` (`BD-161/170/171/172`, 9 rows), `§10.6` (`BD-274/275/276/277/285`, 9 rows), `§12.4` (`BD-030/041/061`, 6 rows), `§8.5` (`BD-037/038`, 5 rows), `§11.4` (`BD-040`, 1 row), `§26.8` (`BD-222`, 1 row). |
| `non-code decision bead` | 4 | 1 | `BD-179` runs M0 month-2 FIADB snapshot fact checks citing `§14.4` prose and builds no `§14.4` Rust types (`BeliefSpec`, `EvidenceCut`, `RealizationSetId`, `RegimeContrast`). |
| `outside-Cargo capture` | 3 | 1 | `BD-115` (`deps=-`) is raw Week-1 federal download capture outside every Cargo graph and builds no `§33.8` `AnalogMillUniverse` types (`EvidenceClass`, `ExactQty`, `ForestTime`). |
| `comment-only mention` | 2 | 2 | `BD-196` and `BD-198`: `§19.9` `MarketNode.haul_cell: CellId /* §13.4 MarketAttach binds here */` has `MarketAttach` only in a block comment not stripped by `check_ancestry.py`; `BD-193` binds `MarketAttach` via `BD-149`. |
| `policy-schema cite` | 1 | 1 | `BD-027` (`GATE-SUB-02`, under WP-00 exit `BD-029`): its `RePin` fixture schema cites `GATE-LIFT-01` alongside `GATE-SUB-01` and `GATE-CARD-01a` (both descendants of `BD-029`); WP-00 does not wait on WP-14. |
| **Total** | **148** | **43** | **0 remaining candidates (`check_ancestry.py` exit 0).** |

---

## 3. New owner beads (2)

WP-00 (`BD-001–BD-029`) had 0 free IDs, WP-01 had 1 free ID (`BD-058`), and WP-09 had 12 free IDs (`BD-315–BD-319`, `BD-322–BD-328`).

| Bead | File / WP | Depends | Outcome (`done_when` length) and wiring |
|---|---|---|---|
| `BD-058` | `beads_WP-01.tsv` / WP-01 | `BD-030` | **§30.6 P-8 canonical JSON codec in `fforest-core`** (`570` chars). UTF-8 byte-sorted keys, array order preserved, `-0 → 0`, duplicate-key and `NaN`/`Inf` rejection, shortest round-trip finite floats, compact UTF-8, quote/backslash/control escaping (lower-case hex), cross-ISA KAT vectors feeding `FMT-GATEREC-1`, `FMT-SURF-1`, `FMT-FAINTENT-1`, zero asupersync/sibling imports. **Wired:** `BD-059 → BD-058` (transitively reaches `BD-464`, `BD-501`, `BD-504`, `BD-105`), plus `BD-270 → BD-059`. Cited explicitly in `BD-270`, `BD-464`, `BD-501`, and `BD-504`. |
| `BD-315` | `beads_WP-09.tsv` / WP-09 | `BD-089, BD-299, BD-303, BD-308` | **§40.1, §40.7 `registries/claim_ceiling.toml` and render-time `G-CEIL-1` guard (`FFOREST-REF-492`)** (`658` chars). Generates `registries/claim_ceiling.toml` from §40.7 (`Denied / Allowed / Requires(pass gate scopes)`, missing row Denies), consults committed milestone and applicable `Pass` `FMT-GATEREC-1` records at the report anchor, refuses `FFOREST-REF-492` (exit 3, `fix_cmd` `` `fforest robot-docs ceiling` ``) on above-ceiling, missing-gate, or `fs1-value-nipf`-as-robust-headroom renders even after `GATE-VALUE-01` Pass, separate from `G-NOCLAIM-1` (`491`), with `e2e/claim_ceiling.sh`. **Wired:** `BD-321 → BD-315` and `BD-329 → BD-315` (transitively reaches `BD-248` and M1–M4 exits). `BD-052` gained the `NonDecisionReason::AboveCeiling` fold test in WP-01. |

---

## 4. Ambiguous-owner title narrowings (8 names → 0 ambiguous)

| Name | Single owner | Narrowed bead(s) | Title change |
|---|---|---|---|
| `BeliefSpec`, `EvidenceCut` | `BD-159` | `BD-334` | Removed backticked CamelCase in title (`(evidence cut, belief spec and realization set)`). |
| `FFOREST-REF-531` | `BD-449` | `BD-450` | Kept `FFOREST-REF-532` on `BD-450` (`basis via BD-449`); also narrowed `BD-449` title to `(FFOREST-REF-531)` since `BD-460` owns `538`/`539`. |
| `FMT-CORPUS-1` | `BD-090` | `BD-107` | Dropped `(FMT-CORPUS-1, ...)` from `BD-107` title (kept in `done_when`; reaches `BD-090`). |
| `FMT-DIALECT-1` | `BD-097` | `BD-487` | Dropped `FMT-DIALECT-1` from `BD-487` title and replaced retired `ADR-FIELD-01` with canonical `ADR-DATA-09` (per P3C R4). |
| `FMT-POLICY-1` | `BD-230` | `BD-339` | Dropped `(FMT-POLICY-1)` from `BD-339` title (reaches `BD-230`). |
| `FMT-SNAP-1` | `BD-037` | `BD-281` | Narrowed `BD-281` title to ``§10.3 ADR-FCST-03 `Resolution` from first-publication snapshots under vintage rules (P5B 256, 258; 227 retired)`` — also eliminated false ownership of P5B's `OutcomeVintageRule` (`BD-090`) and `FFOREST-REF-258` (`BD-092`). |
| `RouteClaim` | `BD-128` | `BD-193` | Replaced `` `RouteClaim` `` with `route-claim` in `BD-193` title (kept `` `RouteClaim` `` in `done_when`; reaches `BD-128`). |

---

## 5. Single-owner rulings, `BD-065`, `BD-200`, and `e2e/` standardization

- **`BD-449` / `BD-460`:** `BD-449` owns the well-formed `material-tsv-v1` parser, GTR-190/Sitka basis mapping, and `FFOREST-REF-531`; `BD-460` is the sole owner of malformed-row `FFOREST-REF-539` and forbidden spatial-key `FFOREST-REF-538` fixtures.
- **`BD-502` / `BD-503` / `BD-504`:** `BD-502` owns the FA pin, `fa --json` subprocess client (`call-seq` exclusive work dir, book/world scope, untrusted paths, UA-FA-9 lookup surface); `BD-503` is the sole owner of §25.4 FA exit and pre-/post-Sent lost-reply (`504`/`505`/`506`/`507`, `cause.fa_exit`/`fa_ref`) mapping; `BD-504` (`deps` includes `BD-502, BD-503`) owns `e2e/fa_slots.sh` durable slot/phase automaton, `FMT-FAKEY-1`, §30.6 P-8 `FMT-FAINTENT-1`, `--against` (`FFOREST-REF-502`), same-key Replan, validated `HumanAct` absence proof with zero auto-resend, `SlotFamily::Reversal`, `318`/`331`, caps, `FFOREST-REF-503`, and `OPEN-ACCT-4` stub hold.
- **`BD-052` / `BD-303`:** `BD-052` is the sole owner of `NoClaimFlags` zero-sized `compile_fail` (no setter), `empty_data`, `G-ENV-1` (`233`), `G-NOCLAIM-1` (`491`), and gains the `NonDecisionReason::AboveCeiling` fold test; `BD-303` drops the duplicated `compile_fail` and `empty_data` tests and owns `FMT-ENV-1` wire-schema validation, `GATE-ENV-01`, S0 `DataLaneProvenance` fold (wired to `BD-119`), `fix_cmd`, Claim-only numeric `data`, and `10⁵` fuzzing.
- **`BD-402` / `BD-489`:** `BD-402` is the sole owner of M2 outbox work-order/dispatch documents (prerequisite for `BD-489` via `BD-419`), `FFOREST-REF-420`, `326`, and `INV-AUTH-7`; `BD-489` drops `FFOREST-REF-420` from its title and `done_when` and owns M3 contractor registry, qualification, work-order award, `FFOREST-REF-414`, agent `contractor verify` → `330`, one reservation per occurrence + release-time recheck, and `e2e/field_contractors.sh` (500 t/600 t pass, 400 t or expired insurance → `414`, agent verify → `330`).
- **`BD-065`:** Reconciled contradictory "six-field" vs "seven §10.6 fields" wording to the single exact seven-field §10.6 `SegmentKey` (`family, estimand, lane, region, horizon, exact author Principal, correction`).
- **`BD-200`:** Moved the §10.3 `E = Π(1 + λ(x − ½)) ≥ K/0.05` exclusion test clause to `BD-206` (`GATE-MKT-03`, which already owns it and reaches WP-08 `BD-274/286`).
- **`scripts/e2e/` → `e2e/` (§35.4):** Standardized all four remaining occurrences (`BD-061` `e2e/cas.sh`, `BD-067` `e2e/replay.sh`, `BD-070` `e2e/ledger.sh`, `BD-081` `e2e/sealer.sh`).

---

## 6. R4 lead (§6) and R4 P3C integration bead updates applied

### From `planning/reviews/R4_lead_integration.md` §6 (all items applied)

- **Gate-record & close-reason verifiers:** `BD-007`, `BD-270` (§36.1 `GateDef`/`GateMeasurementRecord` with `GateRun`, `scope`, `milestone`, `command: Vec<String>`, `measurements: Digest32`, `Verdict::NotApplicable`, `applicability_evidence`, `dispositions`, §30.6 P-8 canonical JSON, `GateRecordId`, `FFOREST-REF-240`/`259`); `BD-008`, `BD-026`, `BD-300` (§0.5 exact path/owner-file locator under `planning/plan_parts/`, literal `registries/*.toml` scan, §36.1 scope closure incl. `NotApplicable` evidence, row/owner/role bindings, citing the §30.9 registry-citation refusal exit 8 — literal `FFOREST-REF-528` deferred until P5A registers it so `check_xrefs.py` remains 0); `BD-009` (§0.4 `gate=<GateRecordId>` resolving to same-scope record or `output=<hex> command=<nonempty argv JSON array>`, open-row pass, well-formed nonexistent record negative, collision naming both rows).
- **Arithmetic, thresholds & fixtures:** `BD-263` (`GATE-VALUE-01` exact `PairedT` df=`n−1`, discovery SD re-estimation, `n=101` at toy SD `81.76`, floor `80`, SE `0.529`, joint `≥0.804`, `0.025`/`0.258`, futility-first `0.877/0.445/0.075`, fresh-world `i=2` extension only, no-claim M2 outcome); `BD-256` (`GATE-GYM-POWER-01` separating normal budget-planning table from `PairedT` dry-run sizing and VALUE `n=101`); `BD-418` (`GATE-OPEX-01` frozen 12-week Shadow window & independence/lognormal model, approximate Cox arithmetic-mean bounds `0.973/0.061`, gamma `0.047`, kill `0.038/0.886`, removal of post-hoc lag-1 reblocking, descriptive no-claim negatives); `BD-336` (§5.2 WA DNR `USD 50/Scribner MBF` and BC appraisal `CAD 17,500` tabular KAT via `r4_lead_checks.py` with `FFOREST-REF-253` and `FFOREST-REF-107` — fixing prior `106`); `BD-331`, `BD-332`, `BD-335` (§14.4 valid pairs on pinned `EVALID` and last two expected TTPT issues cutoff); `BD-053` (§8.7 pinned calendar table version/source digest and leap/year-end/as-of negatives).
- **Journey, oracle & scope closure:** `BD-087`, `BD-340` (§36.1 `GateRun` host/sealer-build invalidation retaining prior records); `BD-142` (`KILL-GEO-1` aligned across all four month-9 gates `GATE-GEO-01..03`, `GATE-LB-04`); `BD-248` (§40.7 task/baseline scope keeping `FFOREST-REF-492` active on `fs1-value-nipf` even after `GATE-VALUE-01` Pass); `BD-269`, `BD-314`, `BD-347` (Journey A–D / B pinned IDs, `qual:admin` vs researcher role separation, `613/627/610` recovery, M1-only verbs); `BD-271`, `BD-272` (§35.2 `OracleId`, `FFOREST-REF-218`, `FFOREST-REF-526`, exit 8 missing/self-oracle); `BD-330`, `BD-349`, `BD-348`, `BD-499`, `BD-527` (title + `done_when` adding `KILL-FIELD-1` & §37), `BD-529` (§36.1 scope closure, §40 separated claim vs exit dispositions, §37 consolidated checked-at kills, `KILL-CARB-RENDER` at M3, tested `KILL-FA-BRIDGE` fallback at M4, post-M4 Real under `INV-AUTH-16`); `BD-343`, `BD-344` (§36.2 applicability & regression retention); `BD-437`, `BD-495` (§10.9 shared M3/M4 study ID, no-spend re-read, §36.1 `NotApplicable`); `BD-507` (§40.6 pin-qualified vs `KILL-FA-BRIDGE` fallback scope); `BD-464` (explicit §30.6 P-8 cite via `BD-058`).

### From `planning/reviews/R4_P3C_integration.md` (all bead-text/edge items applied)

- **Hazard & obligations:** `BD-367` (inclusive `q ≥ q_min = 0.5`, `DecayLaw`, §21.6 `TimeInterval`/`EffortRecord`), `BD-380` (§21.6 shared time & hazard types), `BD-381` (§21.6 hazard DTOs & P2 §7.5 `INV-CLAIM-2` beyond-record UU ownership), `BD-382` (§23.4 obligation enums & `SeasonWindow::Months` vs day-level `Dated(TimeInterval)`), `BD-386` (independently seeded obligation strata across 3 seeds, 6 ineligible disturbed cases, idempotent replay), `BD-474` (FrankenSim `f2cc89fb85` wind-profile validation rejection for `z0`/`d` > 1.0 m), `BD-475` (§21.6 `TransmissionKernel`, `InsuranceTerms`, `LossTriple`, `CapacityPath`, `TimeInterval`).
- **Carbon:** `BD-476` (distinguishes real-support Counterfactual disclosure refusal `FFOREST-REF-234` / `INV-CARB-1` from verification wording refusal `FFOREST-REF-491` / `G-NOCLAIM-1` and `401`), `BD-477` (concrete `car_fpp_v5_0` fixture & `125` scope), `BD-478`, `BD-482`, `BD-494` (title + `done_when` + `BD-494 → BD-482` edge), `BD-499` (four §22.9 oracle classes, five `125` mixed-edition negatives, close via recorded Fail + `KILL-CARB-RENDER` retaining held render `125` while preserving typed carbon and independent `GATE-CARB-02/03`), `BD-479`, `BD-480`, `BD-481`, `BD-483` (disjoint 50-pair pilot, `N_min = 50`, unrounded χ² factor `1.201722`, `N = 625/903`, sample-SE gate, disjoint space/`TimeInterval` rights rule).
- **Field:** `BD-402`, `BD-487` (canonical `ADR-DATA-09`), `BD-489` (M3 contractor award, `414`/`330`, one reservation per occurrence + release-time recheck, `e2e/field_contractors.sh`, downstream of `BD-402` via `BD-419`).
- **FA bridge & accounting:** `BD-501` (§30.6 P-8 `FMT-FAINTENT-1` via `BD-058` + typed §25.4 DTOs), `BD-502`, `BD-503`, `BD-504` (`BD-504 → BD-502, BD-503`, same-key Replan, zero auto-resend on absence, validated `HumanAct` proof, `318`/`331`, distinct `Reversal` key, `--against` `FFOREST-REF-502`, `FFOREST-REF-503`), `BD-505` (fixed `feed='fforest1'`, 52-byte `batch_key`, true grade, FA BLAKE3 document commitment & book-scoped OID `505`), `BD-506` (posting-plan `plan_cert` distinct from FA report certificate), `BD-507` (fault gate + `UA-FA-9`/`OPEN-ACCT-4` Real lookup hold + §40.6 fallback scope), `BD-509` (`§25.6 → §25.5` refusal cite), `BD-510` (perimeter & cost-flow policy objects in `ADR-ACCT-06`), `BD-511` (`INV-ACCT-4` depletion conservation + Sim Feb 29 fixture), `BD-512` (`§25.4/§25.7`, active control `votes > 1/2`, matched gross `FFOREST-REF-511`, explicit-lot then FIFO, `FFOREST-REF-510`/`514`/`509`), `BD-513` (`KA-ACCT-1…6` incl. `CashBridge` & `512` + `BD-513 → BD-515` edge), `BD-515` (exact `CashBridge` & `KA-ACCT-6` arithmetic/residuals), `BD-516` (`§16.4 SustainedYieldClaim` & `§17.5 RoadCostCard` maintenance).

---

## 7. Lead items (no `README.md`, `gate_beads.tsv`, or plan parts edited)

1. **Named interface beads proposed for `planning/beads/README.md`:**
   - `BD-031` (`ForestTime`, `TimeBounds` — WP-01): enables direct `BD-090 → BD-031` without routing WP-03's Week-1 root through `BD-059` (which would delay `BD-114` by 10 beads).
   - `BD-090` (`DataLaneProvenance` & S0 data-contract DTOs — WP-03): enables direct `BD-052 → BD-090` (Probe §7.3) without a WP-01↔WP-03 exit cycle once `BD-090` uses `BD-031` instead of `BD-059`.
   - `BD-186` (M1 inventory/growth/regime verbs & FIA forecast registration — WP-05 post-exit): enables direct `BD-296 → BD-186` (Probe §7.3) without a §41.2 warning (`BD-186` sits downstream of `BD-189`, `BD-299`, and `BD-329`).
2. **Literal `FFOREST-REF-528` token (`BD-008`, `BD-026`, `BD-300`):** Once P5A registers `FFOREST-REF-528 RegistryCitationMissing` in §30.9, replace the prose pointer `"the §30.9 registry-citation refusal"` in `BD-008`, `BD-026`, `BD-300` (and `P01_lead.md` §0.5) with literal `FFOREST-REF-528`.
3. **Conditional M4 carbon re-admission bead (`KILL-CARB-RENDER`):** `R4_P3C_integration.md` specifies adding an M4 re-admission bead downstream of `OPEN-CARB-1` evidence and the M3 disposition *if* `KILL-CARB-RENDER` fires at M3. Not pre-created here because it is contingent on M3 execution and WP-16 (`BD-500–BD-529`) currently has 0 free IDs (extending WP-16's ID range in `README.md` will be needed if triggered).

---

## 8. Final checker outputs

```text
$ python3 -I planning/beads/assemble_beads.py planning/beads
assembled 505 beads -> planning/beads/beads.tsv
exit=0

$ python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md
exit=0   (stderr: 0 lines / 0 warnings)
- 505 beads; 1518 dependency edges; 0 cycles; 0 unknown dependencies.
- Milestone closure: 124 exit-gate runs (`gate_beads.tsv`) match §40's exit-gate lists; each run bead
  is under its milestone's exit bead (BD-330, BD-349, BD-348, BD-499, BD-529) and under no earlier one.
- Root beads (no dependencies): BD-001, BD-115.
- Longest dependency chain: 85 beads (BD-001 → … → BD-529).

$ python3 -I planning/beads/check_ancestry.py --plan planning/snapshots/plan_R4_input.md --out $BUILD_SSD/tmp/anc_r4/anc.md
ancestry: candidates=0 on 0 beads; ambiguous owners=0 -> $BUILD_SSD/tmp/anc_r4/anc.md
exit=0

$ python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/anc_r4/plan_after3.md
plan lines=11831 -> $BUILD_SSD/tmp/anc_r4/plan_after3.md
size: 1,268,075 bytes total; prose without §42 11,192 lines, 991,394 bytes; §42 276,681 bytes
problems=0
exit=0

$ python3 -I planning/tools/check_xrefs.py --plan $BUILD_SSD/tmp/anc_r4/plan_after3.md --out $BUILD_SSD/tmp/anc_r4/xrefs_after3.md
xref problems=0 (refs=0 ids=0 verbs=0 uncited=0) -> $BUILD_SSD/tmp/anc_r4/xrefs_after3.md
exit=0

$ python3 -I planning/beads/check_ancestry.py --plan $BUILD_SSD/tmp/anc_r4/plan_after3.md --out $BUILD_SSD/tmp/anc_r4/anc_after3.md
ancestry: candidates=0 on 0 beads; ambiguous owners=0 -> $BUILD_SSD/tmp/anc_r4/anc_after3.md
exit=0
```
