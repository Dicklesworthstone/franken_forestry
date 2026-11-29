# Validation probe R4: self-containment, dependency graph, justification, steady state

This is a read-only probe of the plan as it stands after round 4. It follows the planning-workflow validation loop, graded against `R2_RULES.md` §1–§2 and `R3_RULES.md` §3, using the method and verdict scales of `VALIDATION_PROBE_R3.md`.

- No plan, part, bead or tool file was edited, and no file was deleted.
- No round-4 review, integration, de-duplication or late-routed report was read before or during grading.
- Scratch scripts and frozen outputs live in `$BUILD_SSD/tmp/probe4/`.

**Inputs (frozen at 17:11:02).**
- `$BUILD_SSD/tmp/probe4/plan.md`: assembled with `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/probe4/plan.md` (11,812 lines, 1,281,141 bytes; prose without §42: 11,173 lines, 985,710 bytes; §42: 295,389 bytes; `problems=0`; size warning: prose lines 11,173 > 11,000 cap, bytes 985,710 < 1,000,000 cap). Every `plan:N` citation below refers to this frozen copy.
- `$BUILD_SSD/tmp/probe4/beads.tsv`: 506 beads (up from 503 in R3; new beads `BD-058`, `BD-315`, `BD-316`). §42 matches `beads.tsv` 1-to-1 (0 id diffs).
- Also read: `PLAN_SPINE.md`, `R2_RULES.md` (§1–§2), `R3_RULES.md` (§3), `VALIDATION_PROBE_R2.md`, `VALIDATION_PROBE_R3.md`, `planning/beads/README.md`, `planning/beads/ancestry_allow.tsv`, and repro scripts cited directly by plan prose (`r4_p2_checks.py`, `r4_p3b_checks.py`, `r4_p3c_checks.py`, `r4_p5_checks.py`, `p3a_r2_integration.py`, `p3c_r3_numbers.py`) solely to verify whether the plan is self-contained without them.

**Verdict scale (from R2/R3).**

| Verdict | Meaning |
|---|---|
| **No** | A fresh agent must ask a human, invent a core algorithm or type, or hits a build or layer break. |
| **Partly** | The core is specified, but at least one load-bearing piece must be invented, and two agents would diverge. A load-bearing piece is a cross-bead wire format or type, an output-changing algorithm step, or the `done_when`'s pass predicate. |
| **Yes-with-gaps** | Buildable and provable from the plan. The remaining holes are local: a code to rename, a missing dependency edge, a unit label, a rounding rule. A builder settles them without changing another bead's interface or the tested outcome. |
| **Yes** | No gap found that changes what is built. |

"Pass" means **Yes** or **Yes-with-gaps**.

**ADR scale (R3_RULES §1.3).** **Pass**: real *Why* of 2–4 sentences (or one compound sentence carrying two or more independent reasons, noted) and every rejected alternative has its own reason. **Partial**: real *Why* but a code/label-only rejection or one thin clause. **Fail**: no *Why* or pointer-only *Why*.

**Gap tags:** `EXT` external-only algorithm · `TYPE` undefined type/schema · `DW` non-outcome/broken `done_when` · `CODE` missing/wrong refusal code · `THR` missing/wrong threshold · `LAYER` layer/capability/closure break · `LAG` bead/plan drift · `INCOMPAT` two agents would build incompatible things · `DAG` missing, circular or layer-breaking dependency edge.

---

## 1. Summary

### 1.1 Bead verdicts

| Set | No | Partly | Yes-with-gaps | Yes | Pass rate (95% Wilson CI) |
|---|---:|---:|---:|---:|---|
| (a) Regression: R3's 10 Partly beads | 0 | 5 | 5 | 0 | **5/10 = 50.0%** (0.237–0.763); R3 was 0/10 |
| (b) Fresh random sample (seed 20261129) | 4 | 10 | 2 | 0 | **2/16 = 12.5%** (0.035–0.360); R3 was 7/16 = 44% |
| All 26 | 4 | 15 | 7 | 0 | **7/26 = 26.9%** (0.137–0.461); R3 was 18/28 = 64% |

### 1.2 ADR verdicts

| Set | Fail | Partial | Pass | Pass rate (95% Wilson CI) |
|---|---:|---:|---:|---|
| (a) Regression: R3's 3 Partial ADRs | 0 | 0 | 3 | **3/3 = 100.0%** (0.439–1.000); R3 was 0/3 |
| (b) Fresh random sample (seed 20261129) | 0 | 0 | 12 | **12/12 = 100.0%** (0.758–1.000); R3 was 9/12 = 75% |
| All 15 sampled | 0 | 0 | 15 | **15/15 = 100.0%** (0.796–1.000) |
| Whole-plan sweep (216 active bullet + 3 section-form = 219 active ADRs) | — | — | — | **0** missing *Why*, **0** missing *Rejected*, **0** *Why* < 15 words (R3: 3), **0** *Rejected* < 8 words (R3: 18); single-sentence *Why* cut from 69 to 31 (§6.3). |

### 1.3 DAG

| Check | Result |
|---|---|
| `gen_beads.py` | exit 0; 506 beads; 1,533 dependency edges; 0 cycles; 0 unknown deps; 0 warnings (stderr empty); 124 exit-gate runs closed cleanly under `BD-330/349/348/499/529`; longest chain 88 beads |
| Orphans (own check) | **0** orphans; only `BD-529` has no dependents; 0 beads outside milestone closers; 0 title-vs-closer milestone anomalies |
| `check_ancestry.py --plan <frozen>` | exit 0; `candidates=0 on 0 beads; ambiguous owners=0` (with 160 rows in `ancestry_allow.tsv`) |
| Hand DAG check across 26 sampled beads | **28** missing, circular or layer-breaking semantic edges across **16 of 26** sampled beads (§7.3) — including a circular M1→M2 break (`BD-235 → BD-380`), a spurious K1→K2 layer-breaking edge (`BD-163 → BD-181`), a WP-00 `FMT-GATEREC-1` bootstrap gap (`BD-025`), and R3's still-missing `BD-296 → BD-186` edge. |

### 1.4 Main findings

1. **R4 solved ADR justification, arithmetic precision, and R3's ownership/surface-type lists.**
   - **ADRs are done:** 15/15 sampled pass (100%) and the whole-plan screen finds 0 short *Why*s and 0 short *Rejected*s across all 219 active ADRs.
   - **Every known-answer and gate probability re-derived exact:** all five `FMT-CAS-1` BLAKE3 roots (verified independently via `b3sum --derive-key`), P-8 canonical JSON SHA-256, `KA-ACCT-6`, `campaign_two_blocks`, `CVaR₀.₉₀ = 15`, and all binomial/Clopper–Pearson/χ² operating curves in `BD-168`, `BD-219`, `BD-407`, `BD-484`, and `ADR-SURF-06` match to the last printed digit.
   - **R3 ownership & naming cleanup landed:** `BD-058` owns P-8 canonical JSON, `BD-315` owns `registries/claim_ceiling.toml` + `G-CEIL-1 (492)`, `e2e/` paths are 100% unified (33 `e2e/`, 0 `scripts/e2e/`), `BD-065` is fixed, all 4 double-owned test clusters (`BD-449/460`, `502–504`, `052/303`, `489/402`) have explicit sole owners, and the whole-plan undefined-field-type screen dropped from **165 → 30** (28 of the 30 concentrated in P3A §13–§16).
   - **5 of 10 R3-Partly beads are now buildable (`Yes-with-gaps`):** `BD-061` (FMT-CAS-1), `BD-193` (haul), `BD-431` (resolver verbs & G-PUBAUTH), `BD-478` (`car_fpp_v5_1` + `KILL-CARB-RENDER`), and `BD-432` (campaign settlement).
2. **Why the fresh pass rate fell to 12.5% (2/16) and 5/10 regression beads stayed `Partly`:**
   - **Half-closed R4 cross-bead patches (4 of 5 remaining regression failures):** R4 added types on one side of a cross-bead seam without closing the other side: `AnchorRef` embeds S1 `Anchor` (`FMT-ANCHOR-1`, WP-02) inside S0 `fforest-core::authz` while `BD-030`'s `done_when` still contradicts §7.5 NL-10; `BD-211` projects K2 `fforest-woodflow` `Quota` into K3 `fforest-schedule` `SharedRow::ContractQuota` (K2→K3 `524` break) without a `ResourceId` binding struct or `BoundSide` on `PlanCertificate.shadow`; `BD-489` added `ExactQty` capacity/volume to `Contractor`/`WorkOrder` without `measurand: MeasurandId` despite its `"same measurand (else 414)"` pass predicate; `BD-515` wired `CompanyPeriod.cash_bridge` on `"same period/basis"` though `CompanyPeriod` has neither `period` nor `basis` (and no WP-06 owner bead).
   - **Unschematized cross-bead registries & gate execution contracts (8 of 14 failing fresh beads):** `FMT-DISTTGT-1` (`registries/distribution_targets.toml`, `BD-015`/`BD-106`), `registries/attacks.toml` (`BD-086`/`BD-087`), `registries/rights_compat.toml` (`BD-484`), `registries/truth_families.toml` (`BD-235`), `FMT-GATEREC-1`'s missing `derive_key` context / `ClaimType` / `cargo_lock_sha256: Digest32` / WP-00 bootstrap (`BD-025`/`BD-087`/`BD-436`), and `GATE-REVIEW-01`'s hashed plan cards (`BD-407`) lack wire/TOML schemas. Similarly, `GATE-GROW-RECOVER-01` (`BD-168`), `GATE-WOOD-03` (`BD-219`), and `GATE-FCST-02` (`BD-296`) pin exact binomial/CP math while leaving the data-generating model, 95%-interval producer, or due-plot predicate unspecified.
   - **Hard layer, capability and cross-milestone breaks (4 `No` fresh beads + 2 `Partly` layer breaks):** `BD-163` (K1→K2 `BD-181` break + missing `FluxDecomposition` + 6 detectors with 0 hits in §27), `BD-235` (circular M1→M2 dependency on `BD-380` for `HazardShift`/`ADR-RISK-01` + missing `BD-229` + missing `LandbaseId`), `BD-356` (K3 `INV-CX-1` ban `516` on wall-clock/memory/HiGHS + missing `fsci-opt =0.5.1` dual path + unowned `FF-SCI-00`), and `BD-470` (zero FS-2 basket spec or MVC-1 corpus bead + zero FS-2 growth-member beads for `BET-GROW-6` + 6 missing M2 WP-04 ancestors).
   - **S0 cross-part DTO ownership vacuum:** §8.4 (`plan:761–762`) declares `TimeInterval`, `PackedDamage`, `HazardShift`, `RequirementId`, `PrincipalId`, and `CivilDate` as S0 core-level DTOs owned by later sections, but **zero WP-01 beads build them** — causing M1–M3 beads (`BD-235`, `BD-478`, `BD-489`) to depend on types whose first builder beads sit in M2–M4 (`BD-380`, `BD-501`).
   - **Unowned verbs and crates:** zero beads in `beads.tsv` register `fforest risk *` (`BD-381`), `fforest carbon *` (`BD-484`), `fforest forecast score` (`BD-432`), `registries/ids.toml` (`BD-030`), `registries/kpis.toml` (`BD-515`), `FF-SCI-00` (`BD-356`), `fforest-field` (`BD-489`), `fforest-bench-pnwbc` / FS-2 growth members (`BD-470`), or `xtask deps` (cited by 5 beads including `BD-356`).
3. **Steady state.** `steady_state.py` (`plan_after_R3.md` → frozen R4) reports overall churn **0.379** (up from 0.266 in R3), worst section **0.936** (§37), verdict **STRUCTURAL** (§8).

---

## 2. Pre-registered suspicions and hit rate

Written to `$BUILD_SSD/tmp/probe4/suspicions.md` at 17:13:47, after drawing the sample (17:12:04) and before reading any sampled bead's plan sections or ADR bodies. Basis: `beads.tsv` rows, `PART-REGISTERS` titles, `VALIDATION_PROBE_R3.md` and `PLAN_SPINE.md` only.

| Set | Predicted to fail | Actually failed | Hits | Misses (failed, not predicted) |
|---|---|---|---|---|
| (a) Regression beads (10) | `BD-193`, `BD-211` | `BD-030`, `BD-211`, `BD-296`, `BD-489`, `BD-515` | 1/2 (`BD-211`) | `BD-030`, `BD-296`, `BD-489`, `BD-515` |
| (a) Regression ADRs (3) | none | none | — | — |
| (b) Fresh beads (16) | `BD-086`, `BD-106`, `BD-163`, `BD-235`, `BD-407`, `BD-470` | `BD-015`, `BD-025`, `BD-086`, `BD-087`, `BD-106`, `BD-163`, `BD-168`, `BD-219`, `BD-235`, `BD-356`, `BD-381`, `BD-407`, `BD-470`, `BD-484` | **6/6** | `BD-015`, `BD-025`, `BD-087`, `BD-168`, `BD-219`, `BD-356`, `BD-381`, `BD-484` |
| (b) Fresh ADRs (12) | `ADR-LEDGER-02`, `ADR-OBL-05` | none | 0/2 | — |

- **Overall precision:** 7/10 = **70.0%** of predicted failures failed (fresh beads: 6/6 = **100%**).
- **Overall recall:** 7/19 = **36.8%** of actual failures were predicted.
- **Per-item accuracy** (predicted pass/fail vs actual): (a) beads 5/10, (a) ADRs 3/3, (b) beads 8/16, (b) ADRs 10/12.

**Lessons.**
- Tightly written `done_when` arithmetic (exact binomial OCs, Clopper–Pearson bounds, KA numbers) gave false confidence on gate beads (`BD-025`, `BD-087`, `BD-168`, `BD-219`, `BD-484`) whose underlying schemas, simulation/interval generators, or WP-00/M0 prerequisites were still missing.
- Similarly, heavily rewritten R4 regression `done_when` rows (`BD-030`, `BD-296`, `BD-489`, `BD-515`) hid one-sided cross-bead seams (`AnchorRef → Anchor`, `WorkOrder` missing `measurand`, `CompanyPeriod` missing `period`/`basis`, `BD-296 → BD-186`).
- Predicting 2 ADR misses from R3 §6.3's short-rejection screen was overly pessimistic: R4 swept every flagged rejection line cleanly.

---

## 3. Sampling script and output

Run as `python3 -I $BUILD_SSD/tmp/probe4/scripts/sample.py $BUILD_SSD/tmp/probe4/plan.md $BUILD_SSD/tmp/probe4/beads.tsv` at 17:12:04. Because R4 compacted §0.6 (`plan:67–74`) into a range-index paragraph generated from `PART-REGISTERS`, the script collects the ADR population from `gen_registers.collect("planning/plan_parts")`, cross-checks 100% identity with the expanded §0.6 index, excludes alias/retired rows, and excludes all 28 beads and 20 ADRs sampled in R2 or R3.

```python
import csv, re, random, sys
sys.path.insert(0, "planning/tools")
import gen_registers

plan_path, beads_tsv = sys.argv[1], sys.argv[2]
rows, problems = gen_registers.collect("planning/plan_parts")
adr_rows = [(part, line, rid, text, ref) for part, line, rid, text, ref in rows if rid.startswith("ADR-")]
all_adrs = [r[2] for r in adr_rows]
excluded_meta = [r[2] for r in adr_rows if re.search(r"\b(Alias of|Retired)\b", r[3], re.I)]
adrs = sorted(set(all_adrs) - set(excluded_meta))
beads = sorted(r["id"] for r in csv.DictReader(open(beads_tsv, newline="", encoding="utf-8"), delimiter="\t"))

R2_BEADS = ["BD-052", "BD-105", "BD-200", "BD-212", "BD-274", "BD-276", "BD-432", "BD-449",
            "BD-464", "BD-504", "BD-512", "BD-522"]
R3_BEADS = ["BD-008", "BD-030", "BD-049", "BD-061", "BD-193", "BD-209", "BD-211", "BD-247",
            "BD-296", "BD-357", "BD-386", "BD-405", "BD-431", "BD-478", "BD-489", "BD-515"]
R2_ADRS = ["ADR-ACCT-04", "ADR-CLAIM-06", "ADR-DATA-04", "ADR-MKT-05", "ADR-OBL-03",
           "ADR-OBL-04", "ADR-SCOPE-02", "ADR-VAL-02"]
R3_ADRS = ["ADR-CARB-05", "ADR-DEC-05", "ADR-FCST-04", "ADR-FIELD-06", "ADR-GUARD-03",
           "ADR-GUARD-04", "ADR-MILL-01", "ADR-MILL-04", "ADR-RISK-01", "ADR-SCHED-02",
           "ADR-SUP-02", "ADR-SURF-06"]

bpop = [b for b in beads if b not in set(R2_BEADS) | set(R3_BEADS)]
apop = [a for a in adrs if a not in set(R2_ADRS) | set(R3_ADRS)]
rng = random.Random(20261129)
bs = sorted(rng.sample(bpop, 16))
as_ = sorted(rng.sample(apop, 12))
```

```
gen_registers problems: 0
ADR register rows: 227; alias/retired excluded: 8 ['ADR-FA-01', 'ADR-FA-02', 'ADR-FA-03', 'ADR-FA-04', 'ADR-FIELD-01', 'ADR-GYM-10', 'ADR-SUB-05', 'ADR-SURF-07']
§0.6 expanded count: 227; diff vs register: only_06=[] only_reg=[]
bead population: 506 - 28 R2/R3 = 478
ADR population: 219 - 20 R2/R3 = 199
fresh beads: BD-013 BD-015 BD-025 BD-086 BD-087 BD-106 BD-163 BD-168 BD-219 BD-235 BD-356 BD-381 BD-407 BD-436 BD-470 BD-484
fresh ADRs: ADR-AUTH-05 ADR-CARB-01 ADR-CARB-03 ADR-DATA-05 ADR-FIELD-03 ADR-GYM-11 ADR-LEDGER-02 ADR-MKT-04 ADR-OBL-05 ADR-OBL-09 ADR-SCOPE-01 ADR-SUB-06
```

All 8 excluded register rows were verified by hand to be genuine `Alias of` or `Retired` pointers (`ADR-FIELD-01 → ADR-DATA-09`, `ADR-GYM-10 → ADR-RISK-01`, `ADR-SURF-07 → ADR-SCOPE-02`, `ADR-SUB-05 → ADR-SURF-02`, `ADR-FA-01..04`).

---

## 4. Regression table (R3 verdict against R4 verdict)

All 10 beads below were graded **Partly** in R3.

| Bead | Owner | R3 | R4 | R3 gaps now closed (evidence) | Remaining / new defects (kind; severity) |
|---|---|---|---|---|---|
| **BD-030** `fforest-core::ids`, `WorldKind` | P2 §8.4, §12.4; P4 §28.6 | Partly | **Partly** | `TruthCommitment`, `ClassCommitment`, `HostId`, `WorldId` (`W-<hex>`), `TenantId` (`TEN-<slug>`), `ForecastId` (`FC`) defined (`plan:1719–1736, 6509, 7239–7242`). `WorldKind` homed in `fforest-core::authz` (`plan:755, 7238`). Plan-level NL-10 vs G-WORLD join table unified (`plan:586, 592–599`). | **Load-bearing:** `AnchorRef` (`plan:7243`, S0 `fforest-core::authz`) embeds `Anchor` (`plan:1650`, §12.4 S1 `fforest-ledger`, `FMT-ANCHOR-1` built in WP-02 `BD-064`, absent from §8.4 S0 table `plan:747–755`, zero byte-layout/sort spec) — S0→S1 layer break and circular dep with `BD-064` (`LAYER/INCOMPAT/DAG`). `BD-030` `done_when` (`plan:10021`: `"any non-Real world operand keeps composition non-Real (NL-10)"`) directly contradicts §7.5 (`plan:599`: mismatched variants refuse `114`) (`LAG/INCOMPAT`). **Local:** §7.5 `plan:598` mentions `tenant scope` on `Replay` though `WorldKind::Replay` has no `tenant` field; `FamilyDigest`/`MethodEditionId` lack `pub struct`; `TenantId` `<slug>` charset unstated; 0 beads own `registries/ids.toml`; stale `ancestry_allow.tsv:3` row (`ForestTime`). |
| **BD-061** `FMT-CAS-1` store (interface bead) | P2 §12.4 | Partly | **Yes-with-gaps** | Full byte-exact wire grammar inline (`plan:1694–1713`): 4 MiB chunks, `"FMT-CAS-1/leaf"` & `"FMT-CAS-1/node"` derive_key, `u8 level ‖ u64le len ‖ child digests`, fanout-16 short groups, 9-zero-byte level-0 empty root, `cas/<hex[0:2]>/<hex>`, fsync publish order. **All 5 golden roots independently reproduced via `b3sum --derive-key`.** Unified `e2e/cas.sh`. | **Local:** Missing edge to `BD-040` for `FFOREST-REF-218` (`Refusal`, exit 8) (`DAG`). `e2e/cas.sh` runs before `BD-070` (`ledger cas`) and `BD-329` (CLI), so it needs a standalone `fforest-ledger` harness (`DAG/LAG`). Explicitly reject 0 B or > 4 MiB leaves and non-rightmost short chunks (`THR`). |
| **BD-193** §17.6 haul | P3B §17.6, §17.9, §17.12 | Partly | **Yes-with-gaps** | `HaulLegKind`, `HaulLeg`, `FreightMode`, `FreightCard` defined (`plan:3743–3747`). E230 formula inline with `$0/t` breakeven default (`OPEN-WOOD-2`, `plan:3619–3621`). All three route dispositions defined (`plan:3617–3619`). M1 verb `fforest woodflow check` named (`plan:3617, 3841`). `BD-195`/`BD-196` added to `deps`. Fermi KA re-derived (`5×3×25×40 = 15,000 t`). | **Local:** `BD-197` (owns `fforest woodflow check`) depends on `BD-193`, inverting `e2e/haul_m1.sh` sequencing (`DAG/LAG`). No Rust struct for `routes[]` entries; `MarketNode` (`plan:4281–4283`) lacks `freight: Vec<FreightCard>` despite `plan:3621`; `FreightCard` unlisted in `FMT-*` (`TYPE/LAG`). `ready_at` lives on M2 `RoadAppraisal` (`BD-212`), not M1 `RouteClaim`; `OPEN-WOOD-2` table (`plan:3882`) omits `$0/t` margin (`LAG`). |
| **BD-211** §17.3 contract forms | P3B §17.3, §17.9; P3A §16.4 | Partly | **Partly** | `AuctionKind` (`plan:3708`), `{1,2,4,8}` stress grid and bid model (`plan:3557–3561`), `CostPlusProposed` refusal order (`308` non-Sim, then `169`, `plan:3564–3565`), `--forms` tokens (`plan:3847`), M4 covenants deferred to `BD-522`, and `BD-389` + `SharedRow::ContractQuota` (`plan:3308–3309`) wired without cycles. KA re-derived (`$242,500` fee; `$35,000` uplift). | **Load-bearing:** §17.3 (`plan:3562, 3706`) homes contract code in **K2** `fforest-woodflow` (`plan:8346`) yet projects into **K3** `fforest-schedule` `SharedRow::ContractQuota` and reports WP-11 duals — forbidden **K2→K3 layer back-edge (`FFOREST-REF-524`)** (`LAYER`). `SharedRow::ContractQuota` (`plan:3308`) carries only `ProductClass` (not `ContractId`/`MarketNodeId`/`ProductSpec`) and `ScheduleProblem` has **no `ResourceId` binding struct** (`TYPE/INCOMPAT`). `PlanCertificate.shadow: Vec<(RowId, Money)>` (`plan:3325`) omits lower/upper bound side despite `plan:3356` & `BD-211` requiring duals by `(RowId, bound)` (`TYPE/INCOMPAT`). **Local:** no `Bidder` struct; `CostPlusProposed.cost_cap: Money` is non-optional; no `e2e/` script named. |
| **BD-296** `GATE-FCST-02` (M1) | P2 §10.9 | Partly | **Partly** | State eligibility aligned with C052 (`GA` default; `AL/SC/VA ≥ 300`; never `TN`/`TX` alone, `plan:1343–1344`). Strict rule restored (`plan:1345`). M1 closes on registration audit with publication addendum (`plan:1346–1349, 9777`). `BD-285` added to `deps`. | **Load-bearing:** `"100% of due plots (forested plots whose (INVYR, CYCLE) falls in the state's next EVALID in the latest pinned FIADB frame) are registered under the strict rule before valid.lo"` (`plan:1344–1346`): (a) the *next* unpublished `EVALID` is absent from the latest pinned FIADB frame (no SQL/panel filter over published FIADB); (b) `before valid.lo` (field measurement date) is unverifiable at M1 registration and contradicted by C052's 34–92% early-measured GA plots (`plan:1064, 10838`) (`TYPE/THR/INCOMPAT`). **`BD-186`**, cited verbatim in `BD-296` `done_when` (`"Use BD-186 FIA registration"`), is **still not an ancestor** (`BD-186` is omitted from `BD-189`) (`DAG`). Missing estimand, `ScoringRule`, `LossSpan`, and baseline for the paired `d̄` sensitivity calculation (`DW/THR`). **Local:** §36.1 has no addendum attachment rule; §33.8 MVC-0 omits `GA` FIADB (`plan:9078`). |
| **BD-431** Resolver verbs & `G-PUBAUTH` | P5B §33.7; P4 §28.11 | Partly | **Yes-with-gaps** | `G-PUBAUTH`, `Label`, `AccessEvent`, `PrivateClearanceRow` and monotonic join fully defined inline (`plan:7418–7431, 7452–7457`; `320/7`). M0 shipping split to `BD-108` (`plan:9042–9047, 10113`). `BD-419` (bringing `BD-400`) added to `deps`; `330/7` and `320/7` verified. | **Local:** Exact CLI verb exercising `G-PUBAUTH` 320/7 is unnamed and no `e2e/` script is named (`DW/INCOMPAT`). `plan:9045` misnames `BD-431` as `"the prospective WP-13 closer"` (should be `BD-439`); `done_when` says `"Record separate M0 exposure and M2 exercise"` though `BD-108` owns M0 (`LAG`). *(Upstream note on `BD-108`: M0 `BD-108` does not reach `BD-420`, `BD-300`, or `BD-391`.)* |
| **BD-478** `car_fpp_v5_1` renderer | P3C §22.4, §22.6, §22.9; Lead §36–§37 | Partly | **Yes-with-gaps** | `KILL-CARB-RENDER` added across §22.4/§22.9/§36/§37/§40.5 (`plan:5063, 5189–5194, 9443, 9592, 9833–9834`), unblocking M3 while `OPEN-CARB-1` stays fail-closed (`125`). `CategoryInput`, `IssuerId`, `ProtocolStatus` defined (`plan:5115–5119`). `car_fpp_v5_0` fixture + `SHA-256(b"car_fpp_v5_0")` re-derived exact (`plan:5057–5059`). 4 oracle classes + 5 mix negatives inline (`plan:5184–5189`). `125` covers pinned-unadmitted (`plan:5158, 11536`). | **Local:** `BD-478` close clause cites `"recorded Fail + KILL-CARB-RENDER"`, which live in **descendants** `BD-482`/`BD-494` (`DAG/DW`). `ProtocolRow.adopted: CivilDate` is owned only in M4 `BD-501` (`BD-478 → BD-501 = False`), and `Url` has no definition (`DAG/TYPE`). CAR v5.1 adoption date drifts (`2023-07-20` `plan:4986` vs `2023-07-14` `BD-477`) (`LAG`). No `e2e/` script named (`DW`). |
| **BD-489** Contractor registry & work-order award | P3C §24.3–§24.6 | Partly | **Partly** | `WorkOrder` gains `contractor`, `volume`, `release_window`; `Contractor` gains `capacity`, `capacity_window`; `CertKind`, `RxId`, `revoked_at` defined (`plan:5513–5534`); award path `workorder prepare` + `330` agent verify + `e2e/field_contractors.sh` fixture (`500/600/400 t`) inline (`plan:5565–5572`); `BD-402` sole owner of M2 outbox + `420`. | **Load-bearing:** `ExactQty` carries `MeasUnit` only, not `MeasurandId` (`plan:779`), and **neither `Contractor` nor `WorkOrder` has `measurand: MeasurandId`** (`plan:5528–5534`) despite `"same measurand (else 414)"` (`plan:5569`) (`TYPE/INCOMPAT`). `WorkOrder` uses undefined `SpecId` (`plan:5533`, 1 hit) and `MillId` (`plan:5516, 5534`, 2 hits vs `MarketNodeId`) (`TYPE`). `"All required certificates and policies"` (`plan:5568`) specifies **no required `CertKind` subset** among the 5 variants (`THR/INCOMPAT`). **Zero beads unlock `fforest-field`** (M2 crate), and `TimeInterval` (first built in WP-11 `BD-380`) is unreachable (`BD-489 → BD-380 = False`) (`DAG/OWNERSHIP`). **Local:** no `FMT-*`/cell for contractor persistence; `contractor verify` flags unstated; `PrincipalId` vs §17 `ContractorId` unmapped. |
| **BD-515** EBITDA → distributable-cash bridge | P3C §25.3–§25.7; P3B §26.8 | Partly | **Partly** | `CashBridge` (19 fields, `plan:5826–5830`), sign conventions (`plan:5719–5722`), `CompanyPeriod.cash_bridge: Option<Digest32>` (`plan:6226`), `KA-ACCT-6` (re-derived exact: OCF `$440k`, FCF `$340k`, dist `$300k`, residuals `$0`/`+$20k`, `plan:6004–6009`), and `512` scope (`plan:5949, 11726`) all landed. | **Load-bearing:** `CompanyPeriod` (`plan:6225–6228`, `FMT-DECCARD-1`) has **NO `period: PeriodId` and NO `basis: MoneyBasisId`** despite `BD-515` requiring `"CompanyPeriod.cash_bridge resolves this digest on the same period/basis"`, and **no WP-06 bead builds `CompanyPeriod`** (`TYPE/INCOMPAT`). No registry or effective-date rule defines `rules_version` as-of compatibility for `FFOREST-REF-512` (`registries/kpis.toml` has 0 beads and no effective range) (`THR/INCOMPAT`). `CashBridge` is addressed by `Digest32` yet has **no `FMT-*` id or BLAKE3 `derive_key` domain** (`TYPE/INCOMPAT`). **Local:** `PeriodId { year, month }` cannot encode annual/quarterly periods; `CashBridge` omits `harvest_cash`/`inventory_decline` inputs; `KA-ACCT-6` omits `delta_value` inputs; no `e2e/` script; §25.6 omits `--rules-version`/`--basis`. |
| **BD-432** Campaign settlement | P5B §33.9; P2 §10.6–§10.7; P5A §31.5 | Partly | **Yes-with-gaps** | Unified `UpdateDesign`/`UpdateUnit` (`plan:1181–1182, 1235–1243`). `SettlementReceipt` + `FMT-SETTLE-1` + exact roster preimage (`plan:1183–1187, 1244–1251, 11442`). U-layer `fforest-cli::forecast_settle` (`plan:8352, 9161`). `SlotWeights` (`plan:1184`). `campaign_two_blocks` KAT named and re-derived (`d_mean 0→1`, `x 0.5→1`, `λ₁=0`; P-8 SHA-256 exact). All DAG edges present. | **Local:** `SettlementReceipt` struct (`plan:1185–1187`) omits `version: u16` mentioned at `plan:1249`; `SlotState` JSON tagging and `monitors` sort order unstated (`TYPE/INCOMPAT`, single internal writer `BD-285`). `UpdateDesign` has no `Study` struct; `SlotState` collides in name with §25.4 (`TYPE`). Reaches `BD-329` only transitively via WP-06; no WP-08 bead registers `forecast score` in `verbs.toml`; no `e2e/` named (`DAG/LAG`). |

**Why 5 regression beads stayed Partly:** None failed because R4 ignored them — every one had substantial R4 edits. Four (`BD-030`, `BD-211`, `BD-489`, `BD-515`) stopped halfway across a cross-bead seam (adding a field or projection in one part without updating the partner struct, layer rule, or `done_when` on the other side), and `BD-296` replaced R3's wording with an unverifiable due-plot/`valid.lo` predicate while leaving `BD-186` disconnected.

---

## 5. Fresh-sample table (seed 20261129, 16 beads)

| Bead | WP / owner | Verdict | Defects (kind; severity) and key verified evidence |
|---|---|---|---|
| **BD-013** §30.8 `xtask check-caps` (`516`) | WP-00 / P5A §30.8–§30.9 | **Yes-with-gaps** | Core bans (`asupersync::`, `SystemTime::now`, `Instant::now`, `thread::spawn`, `open_child_region`, S0/K `fs/net/env`), `515`/`516` exits (8), and INV-CX-3 math (`7.5M × 4.4–10.7 µs = 33.0–80.25 s`, `1.07 ms ≤ 1.1 ms`) verified (`plan:8164–8172, 8206–8207`). **Local:** `"OS RNG"` (`plan:8165`) vs `"runtime RNG"` (`BD-013`) has no banned Rust symbol list (`INCOMPAT/LAG`); `"ingest FF-ORA"` is not a Rust module path and `Command` is omitted from the ban clause (`INCOMPAT`); `T`-layer clock (`xtask`, `testpit`) and `#[cfg(test)]` I/O exemptions unstated (`LAYER/INCOMPAT`); re-tests `BD-011`'s `515` (`LAG`); missing `BD-006` edge (`DAG`). |
| **BD-015** §30.7 G-RIDER `xtask check-licences` (`269`) | WP-00 / P5A §30.7, §30.9; P5B §33.6 | **Partly** | **Load-bearing:** `FMT-DISTTGT-1` (`registries/distribution_targets.toml`, `plan:8141, 11425, 11483`) has **0 schema/field definitions** anywhere in `plan.md`, and requires `"owner-signed"` at M0 WP-00 before M2 `OPEN-AUTH-1` signing exists (`TYPE/INCOMPAT`). `"rider without a licence row"` (`518`, `plan:8138–8140, 8209`) has **0 registry/struct schema** (`registries/licences.toml` = 0 hits; `FoundationRow` `plan:8185` is per-repo, not per published crate archive) (`TYPE/INCOMPAT`). Rider byte slice contradicts itself: 73-line `LICENSE` with truncated 16-hex SHA-256 (`plan:8135–8136`) vs 51-line `asupersync/LICENSE:12–62` (`plan:8260, 9017, 11657`) (`THR/INCOMPAT`). **Local:** `xtask check-licences` CLI absent from §30.7 (App. F.4 cites `xtask deny`) (`LAG`); missing `BD-006` edge (`DAG`). |
| **BD-025** `GATE-CONTRACT-01` run and record | WP-00 / P5A §31.6; Lead §36.1 | **Partly** | **Load-bearing:** `BD-025` requires nine headings for `"every crate and boundary module"`, whereas `BD-003` instantiates only `"every crate's CONTRACT.md"`, and §31.6 (`plan:8362–8365`) defines neither boundary-module file layout (`src/<mod>/CONTRACT.md` vs subsections) nor which modules count (7 M2-split vs all 30+) (`INCOMPAT/LAG`). `BD-025` writes `FMT-GATEREC-1` via `BD-007` in WP-00 before `BD-030` (`Digest32`), `BD-058` (P-8 JSON), `BD-440` (BLAKE3), `BD-060` (ledger), or `BD-270` (`gates` validator) exist (circular if added; no WP-00 bootstrap path), AND §36.1 (`plan:9508–9525`) gives **no `derive_key` context for `FMT-GATEREC-1`**, no discipline variant in `ClaimType`, and `cargo_lock_sha256: Digest32` violating `Sha256` (`plan:714`) (`DAG/TYPE/INCOMPAT`). **Local:** `done_when` omits command, `FFOREST-REF-525` (exit 8), and dangling-citation negative (`DW/CODE`). |
| **BD-086** §27.20 `GATE-SEAL-01` attack suite (≥ 20) | WP-02 / P4 §27.7, §27.20; Lead §35.3, App. H.1 | **Partly** | **Load-bearing:** `registries/attacks.toml` (`plan:9355, 11422`, consumed by 6 beads M0–M4) has **0 schema/field definitions** and no `FMT-*` entry in App. H.2 (`TYPE/INCOMPAT`). §27.20 (`plan:6998–7003`) enumerates only ~17 vectors (< 20) and mixes **M1-only** full-sealer attacks (`OPEN-DATA-9` egress, admission/finalization crash/retry, hidden H/class inference — assigned to M1 `BD-252` on `BD-237`/`BD-240`, both `False` in `anc(BD-086)`) into M0 `BD-086` (`LAG/DAG/THR/INCOMPAT`). No deterministic pass/fail predicate for timing/latency/load inference (`THR/INCOMPAT`). **Local:** §27.20 omits literal `registries/attacks.toml` (`GATE-REG-01` `528` hazard); no runner command named (`LAG/DW`). |
| **BD-087** `GATE-SEAL-01` run and record | WP-02 / P4 §27.20; Lead §35.3, §36.1, App. D.6 | **Partly** | CP math exact (`1 − 0.05^(1/20) = 13.91%`, correctly claiming no rate for named tests). **Load-bearing:** M0 vs M1 scope conflict on `"the §27.20 list"` (demands M1 `BD-237`/`BD-240`/`OPEN-DATA-9` attacks in M0) (`LAG/DAG/INCOMPAT`). `"one free-form session"` (`plan:9355, 10085`, absent from §27.20) has **zero protocol, actor, budget, or auditable artifact schema** (`DW/INCOMPAT`). `GateMeasurementRecord` (`plan:9508–9520`) lacks a sealer-build digest field, canonical `HostId`/`GateRun.scope` grammar, `FMT-GATEREC-1` `derive_key` context, valid security `ClaimType`, and uses `cargo_lock_sha256: Digest32` (`TYPE/INCOMPAT`). **Local:** cites `doctor` CLI (`BD-309`, WP-09 `False`) instead of `BD-083` probe (`LAG/DAG`). |
| **BD-106** App. F.1 FVS licence, `OPEN-GROW-13`, `OPEN-SUB-RIDER` | WP-03 / P5B App. F.1; P3A §14.9; P5A §30.7 | **Partly** | Legal facts & fail-closed defaults clear (`plan:2910–2911, 11267–11273`). **Load-bearing:** `BD-106` binds `"the pinned FVS binary"` and `"Internal Oracle receipts"`, yet **`BD-153`** (actual FVS Linux binary build + duplicate `OPEN-GROW-13` owner) and **`BD-271`** (`FMT-ORACLE-1`) are both **`False`** in `anc(BD-106)` (`DAG/INCOMPAT`). **Zero output file paths, schemas, or test outcomes** defined for FVS disposition, `"OPEN-SUB-RIDER log"` (title-only), or App. F.1's `"SBOM entry mandatory"` (`plan:11273`, 1 hit total) (`TYPE/DW/INCOMPAT`). Inherits undefined `FMT-DISTTGT-1` (`BD-015`) and conflates suite-rider `269` with App. F.1's `FFOREST-REF-264` (`T3BoundaryBreach`) and §30.9's `526` (`OracleToolUnpinned`) (`TYPE/CODE`). **Local:** `Pin::Tool.sum: Digest32` (`plan:8184`) should be `Sha256`. |
| **BD-163** §14.4 `RegimeContrast` certification & §27 detectors | WP-05 / P3A §14.4–§14.5 | **No** | **Load-bearing (build/layer break):** K1 `fforest-growth` bead (`INV-GROW-16` forbids `fforest-market` imports, `plan:2599, 8345`) **directly depends on K2 `BD-181`** (`fforest-market::regime`) and uses undefined `RegimeId` (`LAYER/DAG`). **`FluxDecomposition` has 1 hit (`plan:2446`, 0 defs)** and **zero `flux → mechanism_axes` algorithm** (`INV-GROW-10`) (`TYPE/INCOMPAT`). All **6 §14.5 detectors handed to §27 have 0 hits in §27** and zero shared DTO/interface (`TYPE/INCOMPAT`). `RegimeContrast` (`plan:2445–2450`) omits `G-HCAL` (`calibration`/`h_cal`), `G-VBOX` (`out_of_box_value`), and `excluded_mass`, and mismatches §8.4 `FlipMargin` (`plan:738`) (`TYPE/INCOMPAT`). `DataLineage::Fia` stores only `EvalSetHash`, unable to compute `(state, EVALID)` Jaccard; `ContentHash`/`EvaluatorId`/`ProductEnvelopeRef` undefined (`TYPE/INCOMPAT`). **Local:** `contrast_physical_currency_only` wording vs ADR-GROW-13 caller evaluator. |
| **BD-168** `GATE-GROW-RECOVER-01` (M0) | WP-05 / P3A §14.8 | **Partly** | All math exact (`2Φ(2)−1 = 0.9545`; `P(≥90|0.9545)=0.9941`, `0.85→0.0994`, `0.80→0.0057`; `k=2` per-coef `0.7249`, `k=5→0.0034`). **Load-bearing:** Simulation design behind `"100 replicate datasets simulated from M-FVS-SN on FIA's design"` (`plan:2746–2750`) is unspecified: which model(s) (`ln(DDS)` log-OLS vs cloglog mortality), which `k` target coefficients `β`, what stochastic residual + county-cluster noise law `(σ, τ)` is added to deterministic M-FVS-SN (`plan:2738`), real `FiaPairCorpus` vs synthetic covariates, seed root, and M0 runner command (note `growth fit` CLI is M1 `BD-186`) (`INCOMPAT/DW/THR`). **Local:** §14.1 marks `fit` as `M1` (`plan:2136`) vs M0 gate `BD-168` (`LAG`); missing `BD-062`/`BD-089` and `BD-270` ancestors (`DAG`). |
| **BD-219** `GATE-WOOD-03 = B4-DISPATCH` | WP-06 / P3B §17.13 | **Partly** | All math exact (`P(≥21/24|0.95)=0.9702`, `0.70→0.0424`, `0.80→0.2639`; CP 3/24 `= 29.23%`). **Load-bearing:** Pass predicate `"≥ 21/24 accepted volumes inside their pre-registered 95% intervals"` (`plan:3867–3868`) has **no interval-producing model, no registration mechanism, and no aggregation unit** anywhere in §17 or `BD-217` (which builds deterministic quoting/min-cost flow) (`DW/INCOMPAT`). `"12 ordinary, 12 stressed, ≥ 4 compound"`, `"quotes record-proved"`, and `"0 unsupported dispatches"` lack operational predicates (`INCOMPAT/DW`). `"blocked disposition"` (`BD-219`) does not exist in §36.1 `Verdict` (`plan:9513`), and `QuoteBook.admission: GateRecordRef` (`plan:3762`) is undefined (vs `GateRecordId`) (`TYPE/INCOMPAT`). **Local/structural:** `BD-219` sits under M3 closer `BD-499`, contradicting §36 (`—`, `plan:9425`) and §40.5 (`LAG/DAG`); non-IID temporal-window caveat absent (`THR`). |
| **BD-235** §27.6 world generator & `WorldSpec` | WP-07 / P4 §27.4, §27.6 (+ P3C §21, P3B §19) | **No** | **Load-bearing (build-breaking cycle):** M1 `BD-235` requires §21.6 `HazardShift` & `ADR-RISK-01` (`plan:6455, 10261`), built **only in M2 `BD-380`**, which depends on `BD-269` > `BD-235` — **unbreakable cross-milestone cycle** (`DAG/LAYER`). WP-06 `BD-229` (§19.9 `PriceProcess`/`MarketEvent`/`ResponseModel`/`Clearing`) and `BD-300` (`truth_families.toml` validation) are **`False`** in `anc(BD-235)` (`DAG`). `WorldSpec` (`plan:6464–6466`) omits `landbase: LandbaseId` (violating `INV-LB-9` `plan:2013`), embeds **6 undefined types** (`ResponseBand`, `ObsBias`, `RuleChange`, `ClimateShift`, `Share`, `ProbeKind`), and gives no cluster-generation algorithm (`TYPE/INCOMPAT`). `BLAKE3(content‖nonce)` wire format has no content layout, nonce size, or `derive_key` context (`INCOMPAT/TYPE`). `OPEN-GYM-6` (`plan:7088`) defines **no numeric band** for `TreatmentResponse` draws (`THR/INCOMPAT`). `registries/truth_families.toml` (`plan:6572–6576`) gives no §30.6-compliant TOML table schema, mixes single `axis` with multi-axis `conditions`, and mismatches §14 `FluxAxis`/`GrowthValidity` (`TYPE/INCOMPAT`). |
| **BD-356** §16.3 `fsci-opt =0.5.1` MILP adapter; HiGHS lab harness | WP-11 / P3A §16.3–§16.4 | **No** | Caps & dense-basis math verified (`m=805/2200/4060`, `0.123 GiB`). **Load-bearing (build/CI break):** Enforcing 120 s/`wall_ms`, 2 GiB/`peak_bytes`, and the HiGHS subprocess inside **K3** (`fforest-schedule`, `plan:8347`) directly violates **`INV-CX-1` (`FFOREST-REF-516`, `plan:8164–8167`)** banning `Instant::now`, `thread::spawn`, `fs`, and `Command` in K3 (`LAYER`). `fsci-opt =0.5.1` MILP returns **no bound or dual** (`plan:3211`), yet no LP-dual extraction sequence for `RationalDualCheck`, no 250/50 switch persistence, and no HiGHS version/MPS/CLI protocol is defined (`EXT/INCOMPAT`). **`BD-271`** (`fforest-verify::testpit` / `FMT-ORACLE-1`) is `False` in `anc(BD-356)`; **0 beads admit `FF-SCI-00`** under P-7/P-9 (`plan:8078, 8111–8114`); `done_when` tests post-kill tiles before descendant `BD-357` (`DAG/LAG`). **`cargo xtask deps` does not exist** in WP-00 (`LAG`). **Local:** `BoundAbsent` (`plan:3335`) lacks `MemCap`/`NodeCap` variants (`TYPE`). |
| **BD-381** §21.3 hazard claim limits & joint CVaR | WP-11 / P3C §21.3, §21.5–§21.6 | **Partly** | CVaR math & KA (`CVaR₀.₉₀ = 15`), strict breach, and `123`/`490` codes verified (`plan:4826–4829, 4905, 4909`). **Load-bearing:** §21.6 (`plan:4833–4885`) defines **0 portfolio-loss / joint-CVaR DTOs or function signatures** (`TYPE/INCOMPAT`). `plan:4826, 4887` bind K1 `fforest-hazard` (`May depend on: K0, S0`, `plan:8345`) to K4 `fforest-gym` `ScenarioIndex` (`plan:6461, 8348`) — **K1→K4 layer back-edge (`524`)** (`LAYER`). **0 beads register `fforest risk cvar`** (or any §21.8 `fforest risk *` verb) in `verbs.toml`, and `e2e/risk_cvar.sh` NDJSON keys/`--threshold <claim>` syntax are unspecified (`LAG/INCOMPAT`). **Local/borderline:** `EventSetManifest` has no `record_max` field and the `"beyond record maximum"` `490` trigger predicate is unstated (`TYPE/INCOMPAT`); rational CVaR rounding rule unstated (`THR`). |
| **BD-407** §28.16 `GATE-REVIEW-01` battery & reviewers | WP-12 / P4 §28.16 | **Partly** | Exact binomial & CP math verified (`0.05^(1/29)=0.9019`, `0.995/0.98/0.95 → 0.8378`, `reject/approve-all = 0`, 27/29 LB `0.7984 < 0.80`). **Load-bearing:** **0 schema, `FMT-*`, crate home, or Rust types** exist for the 68 hashed plan cards, review battery, or `PlanOfRecord.salted_commitment` hash rule (`plan:6197, 7565–7569`) (`TYPE/INCOMPAT`). Defect-category counts (across `SMZ`, `low reserve`, `duplicate settlement`, `split`), `"ambiguous"` card criteria, and `"Timed"` session limits are unstated (`DW/INCOMPAT`). **4 missing DAG ancestors** required for the cards, defects, and outbox isolation: `BD-220` (`DecisionCard`), `BD-222`/`BD-226` (`PlanOfRecord`), `BD-389` (§23 SMZ), and `BD-397` (§28.8 outbox / duplicate settlement) — all **`False`** (`DAG`). **Local:** conflates empirical single-pass scoring with closed-form `P(pass)=0.838` (`THR`); retains `"unit tests pass"` boilerplate (`DW`). |
| **BD-436** `GATE-LIVE-01` (M2) | WP-13 / P5B §33.10; P2 §10.9 | **Yes-with-gaps** | All DAG ancestors present (`BD-007/058/270/273/283/285/288/299/315/329/419/420..435`); all power/MDE/KAT math re-derived exact (`plan:1144–1146, 9166–9168`). **Local:** Title cites `§33.10` instead of `§10.9` (`LAG`); per-lane field list omits `ρ̂`, `MDE`, `crossings` expected by §10.9/`BD-288`/`BD-437` (`LAG/INCOMPAT`); M2 pass rule on 0 resolved GA strict FIA plots and clean-claim negative control implicit (`DW`); §36.1 `cargo_lock_sha256: Digest32` (`plan:9518`) contradicts `Sha256` (`TYPE`). |
| **BD-470** FS-2 PNW/BC Landbase (`BET-GROW-6`, `BET-LB-1`) | WP-15 / P3A §13, §14 | **No** | **Load-bearing (must ask human / unprovable):** **No FS-2 analog basket specification** (no region, counties/TSA, acreage, CRS split, or manifest) and **no MVC-1 corpus-compilation bead** exist (`MVC-1` = 1 hit in `beads.tsv`, `BD-138` deferral note) (`DW/EXT/INCOMPAT`). **0 beads build FS-2 growth members/cards** (`M-FVS-PN`, `M-ORG`, `M-FIA-West`, `M-FIA-BC`, `fforest-bench-pnwbc` = 0 hits in `beads.tsv`), making **`BET-GROW-6` unprovable** (`LAG/INCOMPAT`). `"schema digests"` (`plan:10536`) has **1 hit total** (`BD-470` itself, 0 defs) (`TYPE/INCOMPAT`). `OPEN-LB-3` terrain-class thresholds have no storage schema, slope statistic (`p50` vs `p90`), or numeric defaults, and `TerrainSource`/`CrsCode` are undefined (`plan:1876, 1897, 2096`) (`THR/TYPE`). **6 missing M2 WP-04 ancestors** (`BD-139`, `BD-142..BD-146`, `BD-348` all **`False`**) plus `BET-LB-1` ownership clash with `BD-146` (`DAG/LAG`). |
| **BD-484** `GATE-CARB-03` | WP-15 / P3C §22.9 (+ §22.5–§22.6) | **Partly** | CP math exact (`1 − 0.05^(1/50) = 5.8155% < 5.82%`), `124` registered, core DAG via `BD-481` sound. **Load-bearing:** `RightsBundle` uses **`GeomRef`** (`plan:5137`, 4 hits, **0 defs**, colliding with `FootprintRef`), leaving spatial overlap undefined (`TYPE/INCOMPAT`). **No `registries/rights_compat.toml`** in App. H.1 (55 non-Timber `RightKind` pairs unspecified), **no registered IID generator spec** or fixed-case catalog, and no API/CLI mode distinguishing advisory `unknown` from forced `124` (plus 0 beads register `fforest carbon *` verbs) (`TYPE/INCOMPAT/DW`). **Zero compatible/disjoint negative controls** in pass predicate — an always-`124` guard passes 50/50 (`DW`). **Local:** §22.6 marks rights types S0 M2 (`plan:5135`) while `BD-481` is M3; `ParcelId`/`BundleId`/`RightsBundleRef` lack `pub struct`; §36.1 `cargo_lock_sha256: Digest32`. |

**Gap kinds across the 14 failing fresh beads (4 No + 10 Partly):**

| Kind | Beads | Count |
|---|---|---:|
| `TYPE` or `INCOMPAT` | all 14 (`BD-015, 025, 086, 087, 106, 163, 168, 219, 235, 356, 381, 407, 470, 484`) | 14 |
| `DAG` | `BD-015, 025, 086, 087, 106, 163, 168, 219, 235, 356, 407, 470` | 12 |
| `LAG` | `BD-015, 025, 086, 087, 168, 219, 356, 381, 470, 484` | 10 |
| `DW` | `BD-025, 086, 087, 106, 168, 219, 407, 470, 484` | 9 |
| `THR` | `BD-015, 086, 168, 219, 235, 381, 407, 470` | 8 |
| `LAYER` | `BD-163, 235, 356, 381` | 4 |
| `EXT` | `BD-356, 470` | 2 |
| `CODE` | `BD-025, 106` | 2 |

---

## 6. ADR justification

### 6.1 Regression ADRs (R3 Partial → R4 grade)

| ADR | Section, line | R3 | R4 | *Why* (verified) | Rejected (each with reason?) | Note |
|---|---|---|---|---|---|---|
| **ADR-CARB-05** | P3C §22.3, `plan:5022–5031` | Partial | **Pass** | 2 sentences: each member answers a different question; merging lets one stand in for another at release. | 1/1: `"one reconciled carbon balance, which lets a buffer or provision stand in for an issued credit at release (128)."` | Exact R3 fix applied (minor line-wrap artifact at `plan:5024–5030`). |
| **ADR-GUARD-04** | P2 §11.3, `plan:1456–1461` | Partial | **Pass** | 2 sentences: exact key matching; any true-able flag makes the system a party to regulated determinations. | 2/2: superseded spellings `"name a document rather than the act…"`; `appraisal_opinion` `"held for OPEN-ENV-1 while G-NOCLAIM-1 bans appraisal wording"`. | Exact R3 fix applied. |
| **ADR-SURF-06** | P4 §29.3, `plan:7653–7656` | Partial | **Pass** | 1 compound sentence carrying two independent reasons + arithmetic (`P(≥18/20 \| 0.85)=0.405` vs `0.95→0.925`, re-derived exact: `0.4049`, `0.9245`; powered 72/24/48 arms vs security breach failing alone). | 1/1: `"one pooled pass rate mixing breaches with usability (lets a single breach average away among passing tasks)."` | Single compound *Why* sentence noted; both halves and rejection now reasoned. |

### 6.2 Fresh ADRs (seed 20261129, 12 ADRs)

| ADR | Section, line | Grade | *Why* | Rejected (each with reason?) | Note |
|---|---|---|---|---|---|
| **ADR-AUTH-05** | P4 §28.3, `plan:7147–7151` | **Pass** | 2 sentences: mandate-keyed ids duplicate across renewal; business-derived id separates duplicates from legitimate sends. | 1/1: content-hash re-keys edits and collides identical legitimate settlements. | `ADR-FIELD-06` (`plan:5493`) now cleanly cites `ADR-AUTH-05` instead of duplicating it. |
| **ADR-CARB-01** | P3C §22.3, `plan:5001–5005` | **Pass** | 2 sentences: protocol number ≠ climate fact; distinct questions/supports keep separate ceilings. | 1/1: one carbon figure mixes the three. | — |
| **ADR-CARB-03** | P3C §22.3, `plan:5011–5014` | **Pass** | 2 sentences: v5.1 is CAR's current edition; pinned hash makes edition change a new row; v5.0 catches mixes. | 1/1: ACR, VM0045, WA texts unread (`OPEN-CARB-2`). | — |
| **ADR-DATA-05** | P5B §33.3, `plan:8800–8808` | **Pass** | 1 compound sentence with statutory citation (`7 U.S.C. § 2276`) and concrete FIA perturbation facts (`0.5–1 mi`, `~20%` swap). | 2/2: `"plot finder"` joins (statutory breach); exact coords by agreement (outside M0–M4, `OPEN-DATA-8`). | Single compound *Why* carrying two reasons, noted. |
| **ADR-FIELD-03** | P3C §24.3, `plan:5473–5476` | **Pass** | 2 sentences: agent cannot be its own evidence; adoption/reconciliation adds independent observation. | 1/1: `AgentUpload` class — origin proves nothing. | — |
| **ADR-GYM-11** | P4 §27.3, `plan:6412–6415` | **Pass** | 2 sentences with quantitative evidence: pulse gains flip at `η×share ≈ 0.015–0.02`, 6% share doesn't identify `η`. | 2/2: price-taking only (ignores impact flip); one fixed `η` (unidentified). | — |
| **ADR-LEDGER-02** | P2 §12.3, `plan:1598–1602` | **Pass** | 2 sentences: `derive_key` contexts + streamed chunk tree mode; SHA-256 preserves external verification. | 1/1: SHA-256 internally needs a separately specified domain-framing convention. | Repaired from R3 §6.3 short-rejection screen. |
| **ADR-MKT-04** | P3B §19.8, `plan:4258–4261` | **Pass** | 2 sentences: announced duty may never take effect; implemented changes cash only from effective date. | 1/1: applying unimplemented measures in Real fabricates cash (`180`, verified in App. I `plan:11588`). | — |
| **ADR-OBL-05** | P3C §23.3, `plan:5276–5280` | **Pass** | 2 sentences: damage re-opens continuing duties, never discharged ones; typed authority separates system vs human transitions. | 1/1: open/closed flag cannot separate continuing vs discharged or system vs human. | Repaired from R3 §6.3 short-rejection screen. |
| **ADR-OBL-09** | P3C §23.3, `plan:5305–5310` | **Pass** | 2 sentences: seller retention set by indemnity terms and credit; clean price hides post-cap exposure. | 1/1: netting exposure against indemnity assumes full collection. | Nit: `(report:492–494)` is a lineage cite; substance is inline. |
| **ADR-SCOPE-01** | P5A §31.3, `plan:8278–8281` | **Pass** | 2 sentences: boundary-clean modules split mechanically; early crates stay open until neighbours close. | 2/2: 14 phase-A crates (splits before loop stabilizes); crate per concept (integrates before loop exists). | — |
| **ADR-SUB-06** | P5A §30.3, `plan:8001–8005` | **Pass** | 1 compound sentence carrying two reasons + facts: FA links asupersync `0.5.0` and was RED; process boundary removes coupling + pins freeze contract. | 3/3: linking FA crates (pulls `0.5.0`/RED, `563`); building GL (duplicates accounting, `KILL-FA-BRIDGE`); `fad` before M4 (daemon lifecycle before FA stabilizes). | Single compound *Why* carrying two reasons, noted. |

### 6.3 Whole-plan ADR screen

Script: `$BUILD_SSD/tmp/probe4/scripts/adr_sweep_and_undef.py` over §0–§41 of the frozen plan, plus manual check of the 3 section-form ADRs (`ADR-WEDGE-01` `plan:342`, `ADR-NAME-01` `plan:388`, `ADR-UA-01` `plan:9282`) and `ADR-DATA-09` (`plan:8833`). Total active ADRs: **216** bullets + **3** section-form = **219** (plus 8 retired/alias register pointers = 227 total, matching §0.6).

- Missing *Why* or *Rejected* label: **0** (R3: 0).
- *Why* under 15 words: **0** (R3: 3 — `ADR-AUTH-04`, `ADR-AUTH-10`, `ADR-GYM-14` all expanded).
- *Rejected* under 8 words: **0** (R3: 18 — all 18 expanded).
- Single-sentence *Why*s (heuristic): **31** (down from 69 in R3; spot-checked examples all carry multiple independent reasons).

**Verdict on ADR justification:** **Complete.** No further ADR justification sweep is needed in R5.

---

## 7. DAG results

### 7.1 Generator & ancestry tool

```
$ python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md
exit=0   (stderr empty: 0 warnings, including 0 §41.2 cross-WP warnings)
- 506 beads; 1,533 dependency edges; 0 cycles; 0 unknown dependencies.
- Milestone closure: 124 exit-gate runs (gate_beads.tsv) match §40's exit-gate lists; each run bead is under
  its milestone's exit bead (BD-330, BD-349, BD-348, BD-499, BD-529) and under no earlier one.
- Root beads (no dependencies): BD-001, BD-115.
- Longest dependency chain: 88 beads (BD-001 → BD-028 → BD-010 → … → BD-523 → BD-529).

$ python3 -I planning/beads/check_ancestry.py --plan $BUILD_SSD/tmp/probe4/plan.md
exit=0
ancestry: candidates=0 on 0 beads; ambiguous owners=0
```

### 7.2 Orphans and milestone placement (own check)

Script: `$BUILD_SSD/tmp/probe4/scripts/dag_checks.py`.
- `beads with no dependents`: 1 (`['BD-529']`).
- `orphans` (non-exit, no dependents, not under any closer): **0**.
- `beads not under any milestone closer`: **0**; `WP exits not under a closer`: **0**.
- First-milestone distribution: M0 = 166, M1 = 139, M2 = 130, M3 = 40, M4 = 31 (total 506).
- Title-vs-closer anomalies: **0**. (Note one §36-vs-closer lag: `BD-219` `GATE-WOOD-03` sits under M3 closer `BD-499`, while §36 `plan:9425` lists its milestone as `—` and §40.5 omits it.)

### 7.3 Hand semantic DAG check (why `check_ancestry.py` exited 0 while 16/26 sampled beads have broken edges)

`check_ancestry.py` only catches backticked CamelCase names that appear in a single bead's title, and skips 160 rows in `ancestry_allow.tsv`. Checking every sampled bead by hand against `$BUILD_SSD/tmp/probe4/sample_ancestors.json` found **28 confirmed missing, circular, or layer-breaking semantic edges across 16 of 26 sampled beads**:

| Bead | Missing / broken edge | Kind | What the bead needs (and why `check_ancestry.py` missed it) |
|---|---|---|---|
| `BD-030` | `BD-064` (`FMT-ANCHOR-1` / `Anchor`) | **Circular / LAYER** | `AnchorRef` embeds `Anchor` (`FMT-ANCHOR-1`), built in WP-02 `BD-064`; cannot add edge without cycle (`BD-064 →* BD-030`). Hoist `Anchor` to S0 `BD-030`. (Also stale `ancestry_allow.tsv:3` for `ForestTime`.) |
| `BD-061` | `BD-040` (`Refusal`, `218`) | Missing | Tests `"refuses 218/8"` (`218` written bare, not `FFOREST-REF-218`). |
| `BD-296` | **`BD-186`** (FIA registration) | **Missing (R3 carryover!)** | `done_when` literally says `"Use BD-186 FIA registration"`, yet `BD-186` is omitted from `BD-189` and sits under `BD-349` directly (0 cycles if added!). |
| `BD-478` | `BD-501` (`CivilDate`) | Cross-milestone | `ProtocolRow.adopted: CivilDate` is declared S0 (`plan:762`) yet built only in M4 `BD-501`. Assign `CivilDate` to WP-01 `BD-031`. |
| `BD-489` | `BD-380` (`TimeInterval`) | Cross-WP | `Contractor`/`WorkOrder` use S0 `TimeInterval`, built only in WP-11 `BD-380`. Assign `TimeInterval` to WP-01 `BD-031`. |
| `BD-013` | `BD-006` (`refusals.toml`) | Missing | Emits `FFOREST-REF-515`/`516` (exits sourced from `refusals.toml`). |
| `BD-015` | `BD-006` (`refusals.toml`); M2 `OPEN-AUTH-1` | Missing / M0↔M2 | Emits `518`/`269`; `"owner-signed"` `FMT-DISTTGT-1` needs M2 signing at M0. |
| `BD-025` | `BD-030`, `BD-058`, `BD-440`, `BD-060` (`FMT-GATEREC-1`) | **WP-00 bootstrap** | Runs `xtask gate record` (`BD-007`) in WP-00 before `Digest32`, P-8 JSON, BLAKE3, or ledger exist (circular if added; needs explicit WP-00 bootstrap path). |
| `BD-086`, `BD-087` | `BD-237`, `BD-240` (full sealer); `BD-309` (`doctor`) | M0↔M1 scope | M0 beads demand M1 §27.20 attacks (`OPEN-DATA-9` egress, admission/finalization crash, H/class inference) owned by `BD-252` on `BD-237`/`BD-240`; `BD-087` cites `doctor` CLI (`BD-309`). |
| `BD-106` | `BD-153` (FVS binary), `BD-271` (`FMT-ORACLE-1`) | Missing / dual-owner | Binds FVS binary & Oracle receipts, but `BD-153` builds the binary (and duplicates `OPEN-GROW-13`) and `BD-271` owns `FMT-ORACLE-1`. |
| `BD-163` | **`BD-181`** (K2 `fforest-market::regime`) | **Spurious LAYER break** | K1 `fforest-growth` directly depends on K2 `BD-181`, violating `INV-GROW-16` (`524`); removing it requires direct `BD-160`/`BD-171` edges. |
| `BD-168` | `BD-062` (ledger), `BD-270` (`verify::gates`) | Missing | Writes and validates `FMT-GATEREC-1` ledger entry at M0 without reaching ledger or gate validator. |
| `BD-235` | **`BD-380`** (`HazardShift`/`ADR-RISK-01`), **`BD-229`** (§19.9), `BD-300` | **Circular M1→M2 + missing** | `BD-380` (M2) depends on `BD-269` > `BD-235` (M1), so `HazardShift` must move to WP-01 and `ADR-RISK-01` fitted generator must defer to M2; `BD-229` supplies `WorldSpec`'s `PriceProcess`/`MarketEvent`/`ResponseModel`/`Clearing`. |
| `BD-356` | `BD-271`/`BD-299` (`testpit`/`FMT-ORACLE-1`), `BD-357` (tiles) | Missing / order | HiGHS lab harness needs `testpit` (`INV-CX-1`) and `FMT-ORACLE-1`; post-kill tile clause belongs to descendant `BD-357`. |
| `BD-407` | `BD-220`, `BD-222`/`BD-226`, `BD-389`, `BD-397` (4 edges) | **Missing** | Needs `DecisionCard`, `PlanOfRecord`/`salted_commitment`, §23 SMZ obligations, and §28.8 outbox isolation / duplicate-settlement semantics. |
| `BD-470` | `BD-139`, `BD-142`, `BD-143`, `BD-144`, `BD-145`, `BD-146` (`BD-348`) (6 edges) | **Missing** | Compiles FS-2 (including `EPSG:3005`), checks FS-1 parity, and claims `BET-LB-1` while bypassing M2 exit `BD-348` and all M2 WP-04 gates (`GATE-GEO-01..03`, `GATE-LB-04`, `KILL-GEO-1`). |

*Note on `ancestry_allow.tsv` (160 rows):* Most rows legitimately suppress shared-section hits (`§8.4`, `§10.6`, `§13.4`, `§14.4`), and `BD-163`'s `FiaPairCorpus` row holds. However, line 3 (`BD-030 | ForestTime`) is stale (`BD-030` now uses `ForestTime` and depends on `BD-031`), and the broader `check_ancestry.py` heuristic misses: (i) bare refusal numbers (`218`, `414`, `515`), (ii) S0 types whose only builder sits in M2–M4 (`HazardShift`, `TimeInterval`, `CivilDate`), (iii) unowned features/registries/verbs, and (iv) prose/bead references (`"Use BD-186"`).

### 7.4 Ownership gaps found in R4

R4 closed all 6 ownership/duplication gaps R3 listed (`BD-058` P-8 JSON, `BD-315` `claim_ceiling.toml`/G-CEIL-1, and the 4 double-owned clusters). This sample uncovered **9 remaining unowned or dual-owned items**:

| Feature / artifact | Problem |
|---|---|
| S0 core DTOs (`TimeInterval`, `PackedDamage`, `HazardShift`, `CivilDate`, `PrincipalId`, `RegimeId`, `ScenarioIndexRef`) | Declared S0 in §8.4/parts (`plan:761–762`) but owned by **0 WP-01 beads** (first built in M2 `BD-380`, M4 `BD-501`, or never). |
| FS-2 analog basket, MVC-1 corpus & FS-2 growth members (`M-FVS-PN/WC`, `M-ORG`, `M-FIA-West`, `M-FIA-BC`, `fforest-bench-pnwbc`) | **0 beads** in `beads.tsv` build MVC-1 or any FS-2 growth member/crate (`BD-470` cannot compile FS-2 or decide `BET-GROW-6`). |
| `FF-SCI-00` (`fsci-opt =0.5.1`) P-7/P-9 admission | **0 beads** run stack-lock admission, `deny.toml` duplicate skips, and 1/4-thread replay check (`plan:8078, 8111–8114`). |
| `fforest-field` M2 crate unlock & `CONTRACT.md` | **0 beads** mention `fforest-field` (`plan:8331`). |
| `CompanyPeriod` type construction | Referenced in `BD-515`/`BD-524` (`§26.8`), built by **0 WP-06 beads**. |
| Verb registrations (`fforest risk *`, `fforest carbon *`, `fforest forecast score`) & registries (`registries/ids.toml`, `registries/kpis.toml`, `registries/rights_compat.toml`) | **0 beads** own authoring/registering these verbs or registry files. |
| `cargo xtask deps` | Cited by 5 beads (`BD-124, 150, 151, 350, 356`) but **0 WP-00 beads** build it. |
| `OPEN-GROW-13` decision entry | Dual-owned by `BD-106` (WP-03) and `BD-153` (WP-05) with no edge between them. |
| `BET-LB-1` decision entry | Dual-owned by `BD-146` (M2) and `BD-470` (M3) with no edge between them. |

---

## 8. Steady state

### 8.1 `steady_state.py` (`plan_after_R3.md` → frozen R4, prose without §42)

- **Size:** 11,751 → 11,176 lines (−4.9%; 4,627 removed, 4,052 added). Prose bytes fell below the 1,000,000 B cap (`985,710 B`), though prose lines (`11,173`) slightly exceed the 11,000-line soft cap.
- **Churn:** Overall churn **0.379** (R3 was 0.266); worst section **0.936** (§37). Tool verdict: **STRUCTURAL**.
- **Highest churn sections:**

  | Section | Old | New | Churn | Driver |
  |---|---:|---:|---:|---|
  | §37 Kill criteria | 62 | 63 | **0.936** | Rewritten/compacted kill register (`KILL-CARB-RENDER` etc.) |
  | §2 Program bets | 47 | 45 | **0.804** | Alignment rewrite |
  | §11 Guards/refusals | 161 | 147 | **0.779** | De-dup & `G-CEIL-1`/envelope updates |
  | §0 Document control | 307 | 73 | **0.753** | §0.6 ADR table compacted to range index |
  | §3 Readers/journeys | 75 | 76 | **0.735** | Compaction/rewrite |
  | §39 OPEN register | 183 | 48 | **0.732** | Compacted to summary/pointer |
  | §10 Forecast/monitors | 398 | 394 | **0.619** | `UpdateUnit`, `FMT-SETTLE-1`, `GATE-FCST-02` |
  | App. F Licensing | 53 | 40 | **0.613** | Rider/FVS compaction |
  | §29 Agent surface | 312 | 343 | **0.600** | MCP/brief/envelope rewrites |
  | App. E Public data | 249 | 243 | **0.569** | Catalog rewrite |

- **Middle:** Every Part II–V core technical section still churned **0.23–0.47** (§12 0.466, §27 0.459, §19 0.446, §20 0.428, §22 0.418, §25 0.411, §30 0.411, §9 0.408, §21 0.403, §16 0.399, §28 0.398, §8 0.385, §7 0.372).
- **Stable:** front (0.000), §4 (0.000), §6 (0.000), App. C (0.026), App. I (0.041), App. A (0.053), App. H (0.080), App. G (0.089), §38 (0.105), §34 (0.112).

### 8.2 Whole-plan screens (context for R5)

- **Lineage cites in prose §0–§41** (compared to R3):
  - `B<n>:<line>`: **27** (down from 44 in R3);
  - sibling `file:line`: **57** (down from 106 in R3);
  - `mining §` / `FM plan`: **6** (unchanged);
  - `[U]` markers: **69** (down from 92 in R3).
- **Undefined CamelCase field types in Rust code blocks** (excluding `*Id`, `*Ref`, `*Digest`, `*Hash`, `$BUILD_SSD/tmp/probe4/undef_types_refined.txt`):
  - **30** total (down from **165** in R3 — an 82% reduction!).
  - **28 of 30 are in P3A:** §15 (13: `AgeWindow`, `HerbicideKind`, `ObsSource`, `RegenMethod`, `RegimeEvent`, `RetentionKind`, `SitePrepKind`, `StockClass`, `SuccessorTrigger`, `ThinKind`, `ThinTarget`, `WastePolicy`, `RealizationIdx`), §14 (12: `AxisSelection`, `ClimateClassSet`, `FluxDecomposition`, `PackedDefect`, `PackedOrigin`, `ProductVec`, `RealizationIdx`, `RecordStage`, `RegimeClassSet`, `SeedRoot`, `SpeciesCode`, `StateCode`), §13 (3: `AgentCode`, `CrsCode`, `TerrainSource`), §16 (1: `RealizationIdx`).
  - Only **3** outside P3A: §27 (`ExceptionHook`, `TierPolicy`) and §28 (`SharedResource`).
  - Note: our sample also caught undefined `*Id`/`*Ref`/`*Hash` and single-word types outside that filter (`RegimeId`, `GeomRef`, `SpecId`, `MillId`, `GateRecordRef`, `ContentHash`, `EvaluatorId`, `ProductEnvelopeRef`, `ResponseBand`, `ObsBias`, `RuleChange`, `ClimateShift`, `Share`, `ProbeKind`, `Url`).

---

## 9. Verdict and Round 5 routing table

### 9.1 Is the plan ready for bead conversion?

**No — not yet.** R4 did real, high-value work (ADR justification is 100%, arithmetic is 100% verified, R3's undefined-type backlog fell 82%, and all R3 ownership/e2e/double-testing issues closed), **but the plan fails every conversion gate R3 set**:
- Fresh uniform pass rate is **12.5%** (2/16; 95% CI 3.5%–36.0%), vs the ≥ 80% exit bar, with **4 `No` beads** (`BD-163`, `BD-235`, `BD-356`, `BD-470`).
- Regression pass rate is **50.0%** (5/10), because 4 of R4's cross-bead fixes closed only one side of the interface (`BD-030`, `BD-211`, `BD-489`, `BD-515`) and `BD-296` remained broken.
- Hand DAG verification found **28 missing, circular, or layer-breaking semantic edges across 16/26 beads**, despite `check_ancestry.py` reporting 0 candidates.
- Churn is still **0.379 (STRUCTURAL)**.

Converting now would stall a swarm immediately at M0/M1 on WP-00 (`FMT-GATEREC-1` bootstrap, `FMT-DISTTGT-1`, boundary-module `CONTRACT.md`), WP-01 (`AnchorRef` S0→S1, missing S0 DTOs), WP-02 (`attacks.toml` / M0–M1 seal split), WP-05 (`BD-163` K1→K2 layer break), and WP-07 (`BD-235 → BD-380` circular M1→M2 break).

### 9.2 Round 5 routing table — by part, ranked by downstream beads blocked

"Blocked" gives the exact transitive descendant count in `beads.tsv` (including the seed bead(s), out of 506 total) for the primary defect(s) in each row. Parts are ordered by highest blast radius first, and defects within each part are ranked by blocked beads descending.

| Rank | Part | Blocked (of 506) | `plan:N` | Defect (kind) | Exact fix for Round 5 | Direct bead(s) |
|---:|---|---:|---|---|---|---|
| 1 | **P5A** | **487** | 8312–8325, 8362–8365, 9987, 10009 | Boundary-module `CONTRACT.md` layout & scope undefined and mismatched with `BD-003` (`INCOMPAT/LAG`) | Name the exact 7 M2-split boundary modules at M0, fix file vs section layout and the exact 9 canonical heading strings in §31.6, and align `BD-003` + `BD-025` (adding `FFOREST-REF-525` exit 8 and dangling-citation negative). | `BD-003`, `BD-025` |
| 2 | **Lead P6 / tools / beads** | **484** | 9507–9529, 714, 9991, 10009, 10085 | `FMT-GATEREC-1` lacks `derive_key` context, discipline/security `ClaimType`, sealer host+build scope encoding, `cargo_lock_sha256: Sha256`, and WP-00 bootstrap path (`DAG/TYPE/INCOMPAT`) | In §36.1: pin `derive_key("FMT-GATEREC-1")`, change `cargo_lock_sha256` to `Sha256`, add `Discipline`/`Security` to `ClaimType`, define canonical `(host_id, binary_sha256, uid_gid_mode)` binding for `GATE-SEAL-01`, and specify WP-00's standalone `xtask` P-8/BLAKE3 export to `docs/delivery/gates/` ingested at WP-02. | `BD-007`, `BD-025`, `BD-087`, `BD-436` (+ all gate beads) |
| 3 | **P5A** | **483** | 8135–8142, 8185–8187, 8209, 8260, 9017, 11425, 11483 | `FMT-DISTTGT-1` (`distribution_targets.toml`) & per-archive licence rows have 0 schema; `"owner-signed"` needs M2 `OPEN-AUTH-1` at M0; 73-line vs 51-line rider byte slice conflict (`TYPE/THR/INCOMPAT`) | Define `FMT-DISTTGT-1` (TOML subset + M0 fail-closed empty-allowlist rule) and a per-crate archive-licence table in `FMT-STACK-1` (or `registries/licences.toml`); settle 73-line vs `LICENSE:12–62` and publish its full 64-hex SHA-256; document `xtask check-licences` CLI and fix App. F.4 + `Pin::Tool.sum: Sha256`. | `BD-015`, `BD-106`, `BD-014` |
| 4 | **P5A** | **483** | 8164–8167, 8243–8245, 9997 | `INV-CX-1` `check-caps`: unenumerated banned RNG symbols, non-module `"ingest FF-ORA"`, missing `Command` in ban clause, unstated `T`-layer clock & `#[cfg(test)]` I/O exemptions (`INCOMPAT/LAYER`) | List exact banned RNG paths, add `std::process::Command` to the ban list, replace `"ingest FF-ORA"` with concrete `fforest-ingest::{mirror,quarantine,compile}` paths, and state `T`-layer clock & `#[cfg(test)]` rules. | `BD-013` |
| 5 | **Lead beads + P2** | **457** | 747–762, 1719–1737, 4835–4840, 5511, 5765, 2445 | S0 cross-part DTO ownership vacuum: `TimeInterval`, `PackedDamage`, `HazardShift`, `CivilDate`, `PrincipalId`, `RegimeId`, `ScenarioIndexRef` declared S0 but built by 0 WP-01 beads (`DAG/TYPE`) | Assign all S0 cross-part DTOs (plus `Url`, `FamilyDigest`, `Anchor`) explicitly to WP-01 `BD-030`/`BD-031` and list them in §8.4's S0 table + `registries/ids.toml` (assigning `ids.toml` to `BD-030`). | `BD-030`, `BD-031`, `BD-163`, `BD-235`, `BD-478`, `BD-489`, `BD-381` |
| 6 | **P2 + P4** | **455** | 7238–7245, 1650, 586–599, 10021, 10041 | `BD-030`: S0 `AnchorRef` embeds S1 `Anchor` (`FMT-ANCHOR-1`, WP-02 `BD-064`, zero wire/sort grammar); `BD-030`/`BD-050` `done_when` contradicts §7.5 NL-10 join table (`LAYER/LAG/INCOMPAT`) | Hoist `Anchor` into S0 `fforest-core::ids` (`BD-030`), specify `FMT-ANCHOR-1` canonical sort & byte framing in §12.4, fix `BD-030`/`BD-050` `done_when` to match §7.5 (`114` on mismatch), remove `tenant scope` on `Replay` at `plan:598`, and drop stale `ancestry_allow.tsv:3`. | `BD-030`, `BD-044`, `BD-050`, `BD-064` |
| 7 | **P2** | **385** | 1694–1713, 10059 | `BD-061` (local polish): missing `BD-040` edge for `218/8`; `e2e/cas.sh` before `BD-070`/`BD-329` (`DAG/LAG`) | Promote `BD-040` as interface bead (or return `CasError::DigestMismatch` mapped in `BD-060`); specify standalone `fforest-ledger` harness for `e2e/cas.sh`. | `BD-061` |
| 8 | **P5B + P3A** | **325** | 11265–11275, 2910–2911, 10111, 10167 | `BD-106`: missing `BD-153`/`BD-271` ancestors + dual `OPEN-GROW-13` ownership; zero output paths/schemas (`OPEN-SUB-RIDER log`, `SBOM`); `269` conflated with `264`/`526` (`DAG/TYPE/DW/CODE`) | Split `BD-106` (source terms/licence binding + `264`/`526` checks + concrete paths for `docs/delivery/OPEN-GROW-13.md`, `OPEN-SUB-RIDER.md`, and SPDX/TOML SBOM) from `BD-153` (Linux binary build receipt, removing duplicate `OPEN-GROW-13` clause), or make `BD-153` an ancestor. | `BD-106`, `BD-153`, `BD-155` |
| 9 | **P4 + Lead P6** | **260** | 6998–7004, 9354–9356, 10084–10085, 10278, 11422 | `GATE-SEAL-01` (`BD-086`/`BD-087`): `registries/attacks.toml` has 0 schema/FMT; §27.20 lists < 20 attacks and mixes M1 `BD-237`/`BD-240`/`OPEN-DATA-9` into M0; timing predicate & `"one free-form session"` protocol undefined (`TYPE/LAG/DAG/DW/THR`) | Define `FMT-ATTACK-1` (`registries/attacks.toml`, §30.6 TOML subset) in §27.20 + App. H.2; enumerate `≥ 20` tagged M0 toy-sealer attacks with deterministic predicates (deferring M1 full-sealer/egress/crash attacks to `BD-252`); define the free-form session protocol + transcript binding; cite `BD-083` probe instead of `BD-309` `doctor` in `BD-087`. | `BD-086`, `BD-087`, `BD-252` |
| 10 | **P3A** | **228** | 2136, 2149–2153, 2746–2750, 10182 | `BD-168` (`GATE-GROW-RECOVER-01`): simulation design unspecified (model(s), `k`, `β`, stochastic residual/county noise `(σ, τ)` over deterministic M-FVS-SN, covariates, seed, M0 command); §14.1 `fit` M1 lag; missing `BD-062`/`BD-270` (`INCOMPAT/DW/THR/DAG`) | Specify in §14.8: exact models (`ln(DDS)` + cloglog mortality), fixed `(k, β)`, residual + county-cluster noise law, `FiaPairCorpus` vs synthetic covariates, Philox seed root, M0 `xtask` invocation; mark `fit` M0 core in §14.1; add `BD-062` (or `BD-089`) edge. | `BD-168`, `BD-167` |
| 11 | **P3A + P4** | **227** | 2445–2450, 2571–2620, 8345–8346, 10177 | **`BD-163` (No):** K1→K2 layer break (`BD-163 → BD-181`, `RegimeId`); `FluxDecomposition` undefined (0 defs) + no `flux → mechanism_axes` rule; 6 §14.5 detectors have 0 hits in §27; `RegimeContrast` lacks G-HCAL/G-VBOX/excluded-mass fields & mismatches `FlipMargin`; `DataLineage::Fia` cannot compute Jaccard (`LAYER/TYPE/INCOMPAT/DAG`) | Drop `BD-181` from `BD-163` (add `BD-160`, `BD-171`; move `RegimeId` to S0); define `FluxDecomposition` + deterministic `mechanism_axes` rule; define `GrowthDetectorKind`/`GrowthDetectorFinding` in §14.4 and wire all 6 into §27.11/`BD-242`; add `calibration`/`validity`/`out_of_box_value`/`excluded_mass` + physical `ContrastFlip` to `RegimeContrast`; resolve `(state, EVALID)` sets in `DataLineage::Fia` + state multi-member Jaccard; sweep the 28 P3A undefined types (`undef_types_refined.txt`). | `BD-163`, `BD-184`, `BD-242` |
| 12 | **P3B** | **214** | 3617–3621, 3743–3747, 4281–4283, 10214 | `BD-193` (local polish): `BD-197` (`woodflow check`) depends on `BD-193`; no `routes[]` struct; `MarketNode` lacks `freight` (`DAG/TYPE/LAG`) | Clarify `BD-193` wires the initial route-check slice of `woodflow check` (or local CLI harness); add 2-line `RouteDisposition`/`RouteEntry` DTO; add `freight` to `MarketNode` or drop `"and §19 nodes"`; sync `OPEN-WOOD-2` table. | `BD-193`, `BD-197` |
| 13 | **P4 + P3C + P3B** | **197** | 6450–6466, 6509, 6520–6528, 6572–6576, 7088, 10261 | **`BD-235` (No):** M1→M2 **circular dep on `BD-380`** (`HazardShift`/`ADR-RISK-01`); missing `BD-229` & `BD-300`; `WorldSpec` omits `landbase: LandbaseId` (INV-LB-9) + 6 undefined types + no cluster-gen algorithm; `BLAKE3(content‖nonce)` wire format undefined; `OPEN-GYM-6` has no numeric band; `truth_families.toml` schema broken (`DAG/LAYER/TYPE/THR/INCOMPAT`) | Hoist `HazardShift` to S0 WP-01 and defer real `ClusteredHazardGenerator` to M2; add `BD-229` (or hoist §19.9 wire enums) and `BD-300` to `BD-235`; add `landbase: LandbaseId` + define all 6 payload types + cluster-gen algorithm; define `SealedClassPayload`, 32-byte nonce, and `derive_key("FMT-SEALED-CLASS-1")`; give `OPEN-GYM-6` explicit synthetic `Assumed` numeric intervals; write §30.6-subset TOML schema for `truth_families.toml` and map `FluxAxis`/`GrowthValidity`. | `BD-235`, `BD-236`, `BD-237`, `BD-332` |
| 14 | **P2 + Lead beads** | **145** | 1343–1349, 1064, 10838, 10328 | `BD-296` (`GATE-FCST-02`): `"next EVALID in latest pinned FIADB"` & `"before valid.lo"` unverifiable/contradicted by C052; **`BD-186` still unreachable**; missing estimand, `ScoringRule`, `LossSpan`, baseline (`TYPE/THR/DAG/DW`) | Define exact FIADB SQL/panel predicate for due plots (`PLOT_STATUS_CD=1`, rotating `SUBCYCLE` due for `max_invyr+1`); pass M1 on 100% pre-season/pre-publication registration and filter strict `at.hi < meas_date` in the publication addendum; promote `BD-186` to interface bead and add to `BD-296`; pin estimand, `ScoringRule`, `LossSpan`, and baseline. | `BD-296`, `BD-186` |
| 15 | **P4 + Lead beads** | **90** | 7565–7569, 6197, 10455 | `BD-407` (`GATE-REVIEW-01`): 0 schema/FMT/crate home for 68 hashed plan cards or `salted_commitment`; missing defect counts, ambiguity criteria, time limits; **4 missing ancestors** (`BD-220`, `BD-222`/`BD-226`, `BD-389`, `BD-397`) (`TYPE/DW/DAG/INCOMPAT`) | Define `FMT-REVIEW-1` (`ReviewCard`, `ReviewLabel`, `ReviewDecision`, `salted_commitment = derive_key("FMT-REVIEW-1/label")(salt‖card‖label)`), exact 4-class counts summing to 29, ambiguity triggers, and per-card time limit; add `BD-226`, `BD-389`, `BD-397` to `BD-407`; separate empirical pass from exact-binomial OC check. | `BD-407`, `BD-416` |
| 16 | **P3A + P5A + Lead** | **68** | 3211, 3334–3335, 3404–3405, 8078, 8111–8114, 8164–8167, 10402 | **`BD-356` (No):** K3 `INV-CX-1` (`516`) break on 120 s/`wall_ms`, 2 GiB/`peak_bytes`, HiGHS subprocess; `fsci-opt =0.5.1` dual-extraction path & 250/50 switch undefined; **0 beads admit `FF-SCI-00`**; missing `BD-271`; **`cargo xtask deps` nonexistent**; post-kill tile clause precedes `BD-357` (`LAYER/EXT/DAG/LAG/INCOMPAT`) | Keep deterministic block/memory/iter caps in K3, wrap wall-time/RSS in S1 `fforest-runtime`, home HiGHS harness in `fforest-verify::testpit` (add `BD-299`/`BD-271`); specify `linprog` LP-dual extraction → `RationalDualCheck` + `MilpCapPolicy` + pinned HiGHS version/MPS/FMT-ORACLE-1; add `FF-SCI-00` P-7/P-9 admission; replace `xtask deps` across all 5 beads; move post-kill tile clause to `BD-357`; add `MemCap`/`NodeCap` to `BoundAbsent`. | `BD-356`, `BD-357`, `BD-362` (+ 4 beads citing `xtask deps`) |
| 17 | **P3C + P2** | **66** | 4826–4845, 4887, 4896, 4921, 8345, 8348, 10422 | `BD-381`: 0 portfolio-loss/CVaR DTOs or signatures in §21.6; **K1→K4 `ScenarioIndex` layer back-edge (`524`)**; **0 beads register `fforest risk *` verbs**; `record_max` predicate unstated (`TYPE/LAYER/LAG/INCOMPAT`) | Define `JointLossTable`, `TailSummary`, `portfolio_cvar`, and marginal-input rejection in §21.6; use S0 `ScenarioIndexRef`/`ScenarioDrawId` in K1; assign §21.8 `fforest risk *` verb registration to WP-11 + define `e2e/risk_cvar.sh` keys and `--threshold`; add `record_max` to `EventSetManifest` + explicit `490` predicate + rational rounding rule. | `BD-381`, `BD-383` |
| 18 | **P5B + P2** | **40** | 9042–9047, 1185–1187, 1249, 10113, 10484–10485 | `BD-431`/`BD-432` (local polish + upstream `BD-108`): `G-PUBAUTH` CLI command & `e2e/` unnamed; `BD-108` M0 missing `BD-420`/`300`/`391`; `SettlementReceipt` missing `version: u16`; no bead owns `forecast score` in `verbs.toml` (`LAG/TYPE/DAG`) | Name `G-PUBAUTH` CLI verb + `e2e/resolver_verbs.sh` in `BD-431`, fix `plan:9045` closer id (`BD-439`), reconcile `BD-108` M0 deps; add `pub version: u16` + `monitors` sort order to `SettlementReceipt`, direct `BD-329` dep to `BD-432`, and `forecast *` verb registration to WP-08. | `BD-431`, `BD-432`, `BD-108` |
| 19 | **P3C** | **36** | 4986, 5057–5060, 5117, 10543–10544 | `BD-478` (local polish): close clause cites descendant `BD-482`/`BD-494`; CAR v5.1 adoption date drift (`2023-07-20` vs `2023-07-14`) (`DAG/LAG`) | Let `BD-478` ship the fail-closed `125` + `v5_0` mix-negative guard without waiting on descendants `BD-482`/`BD-494`; align `car_fpp_v5_1` `adopted` date across `plan:4986` and `BD-477`. | `BD-478`, `BD-477` |
| 20 | **P3A + P5B + Lead** | **34** | 335–337, 1876, 1897, 2084–2097, 2483, 2878–2879, 9079, 10536 | **`BD-470` (No):** 0 FS-2 analog basket spec or MVC-1 corpus bead; **0 beads build FS-2 growth members/cards or `fforest-bench-pnwbc`** (`BET-GROW-6` unprovable); `schema digest` undefined; `OPEN-LB-3` thresholds + `TerrainSource`/`CrsCode` undefined; **6 missing M2 WP-04 ancestors** (`BD-139, 142..146` / `BD-348`) + `BET-LB-1` clash (`DW/EXT/TYPE/THR/DAG/LAG`) | Write concrete FS-2 PNW & BC Crown analog specs (§5/§33.8) + add MVC-1 corpus bead and FS-2 growth-member/`fforest-bench-pnwbc` beads in WP-15; define canonical schema digest (or golden round-trip); define `TerrainSource`, `CrsCode`, `TerrainThresholds` schema + slope statistic + default bounds; depend `BD-470` on `BD-348` and separate M2 (`BD-146`) vs M3 FS-2 `BET-LB-1`. | `BD-470`, `BD-499` (+ new WP-15 beads) |
| 21 | **P3C + Lead** | **33** | 5511–5534, 5565–5572, 8331, 10555 | `BD-489`: `Contractor` & `WorkOrder` omit `measurand: MeasurandId` despite `"same measurand (else 414)"`; undefined `SpecId`/`MillId`; required `CertKind` subset unspecified; **0 beads unlock `fforest-field`** (`TYPE/THR/INCOMPAT/DAG`) | Add `measurand: MeasurandId` to `Contractor` and `WorkOrder`, replace `MillId` with `MarketNodeId`, define `SpecId`; specify required `CertKind` subset; assign `fforest-field` M2 unlock + `CONTRACT.md` to a WP-12 bead; define contractor ledger cell/FMT and `verify` flags. | `BD-489`, `BD-402`, `BD-493` |
| 22 | **P3B + P3A + P5A** | **33** | 3308–3309, 3325, 3354–3356, 3562, 3706, 8346–8347, 10232 | `BD-211`: **K2→K3 layer break** (`fforest-woodflow` → `fforest-schedule`, `524`); `ScheduleProblem` lacks `ResourceId → (ContractId, MarketNodeId, ProductSpec)` binding; `PlanCertificate.shadow` omits lower/upper `BoundSide` (`LAYER/TYPE/INCOMPAT`) | Home the `Quota → ContractQuota` + dual-reporting adapter in K3 `fforest-schedule` (admitting `K3 → K2 woodflow` in §31.5) or K4 `fforest-value`/U `fforest-cli`; add `QuotaBinding` to `ScheduleProblem` (or fields to `ContractQuota`); change `PlanCertificate.shadow` to `Vec<(RowId, BoundSide, Money)>`. | `BD-211`, `BD-350`, `BD-351` |
| 23 | **P3C** | **30** | 5087–5106, 5135–5138, 5182, 10550, 11391–11428 | `BD-484` (`GATE-CARB-03`): `GeomRef` undefined (4 hits, collides with `FootprintRef`); no `registries/rights_compat.toml`; no registered IID generator spec or advisory-vs-forced API mode; **0 negative controls**; 0 beads register `fforest carbon *` verbs (`TYPE/INCOMPAT/DW/LAG`) | Replace `GeomRef` with `FootprintRef` (same-Landbase atom intersection; mismatch `119`); register `registries/rights_compat.toml` in App. H.1 (explicit unlisted=`unknown` rule); define `check_bundle(&RightsBundle, CheckMode)` + seeded IID generator + fixed cases + ≥ 10 compatible/disjoint negative controls; assign `carbon *` verb registration. | `BD-484`, `BD-481`, `BD-476` |
| 24 | **P3B + Lead** | **30** | 3762, 3866–3870, 9425, 9513, 9830–9840, 10240 | `BD-219` (`GATE-WOOD-03`): no model, registration, or unit produces `"registered 95% intervals"` for accepted volumes; `ordinary/stressed/compound`, `record-proved`, `unsupported dispatch` undefined; `"blocked disposition"` absent from `Verdict` (`GateRecordRef` undefined); M3 `BD-499` vs §36 `—` (`DW/TYPE/INCOMPAT/LAG`) | Define accepted-volume forecast unit, 95%-interval model, and §10 `ForecastRecord` registration in §17.7/§17.13/`BD-217`; add operational predicate table for strata, `record-proved`, and `unsupported dispatch`; replace `"blocked"` with `Verdict::NotApplicable` + `GateRecordId`; align §36/§40.5/`BD-499`. | `BD-219`, `BD-217`, `BD-216` |
| 25 | **P3C + P3B** | **9** | 5719–5725, 5826–5830, 6225–6236, 10581, 11460–11462 | `BD-515`: `CompanyPeriod` lacks `period` and `basis` (and has 0 WP-06 owner beads); no registry or effective-date predicate for `rules_version` `512`; `CashBridge` lacks `FMT-*` derive-key domain (`TYPE/THR/INCOMPAT`) | Add `period: PeriodId` (extending `PeriodId` for quarterly/annual) and `basis: MoneyBasisId` to `CompanyPeriod` (`plan:6225`) and assign construction to `BD-222`/`BD-501`; register `CashBridge`/QoE rule editions with `effective: DateRange` in `registries/kpis.toml` (assigned to a bead); register `FMT-CASHBRIDGE-1` (`derive_key`, P-8 JSON) in §25.4 + App. H.2. | `BD-515`, `BD-524`, `BD-501` |

### 9.3 Structural rules for Round 5 (to avoid repeating R4's failure modes)

1. **Close both ends of every cross-bead patch:** whenever a section adds a field, format, or projection, verify its producer struct, consumer struct, §31.5 layer edge, App. H.1/H.2 row, and both beads' `done_when`s in the same commit.
2. **Whole-plan sweep of all remaining registries & gates:** audit every App. H.1 `registries/*.toml` file to verify an explicit §30.6-subset TOML schema + `FMT-*` id + owning bead, and every gate bead to verify its generator/fixture/negative-controls/`ClaimType`/`Verdict` match §36.1.
3. **Extend `check_ancestry.py`:** scan bare refusal numbers (`\b[1-7]\d{2}\b` near `refuse|exit`), prose `BD-\d{3}` citations (`"Use BD-186"`), and S0-declared types whose builder sits in M2–M4; add a layer-edge check mirroring §31.5 onto bead-level dependencies (`K1 → K2`, `K2 → K3`, `S0 → S1`).
4. **Exit test for R5:** fresh uniform sample of ≥ 16 beads at **≥ 80% pass** with **0 `No` beads**, 0 `LAYER`/`TYPE`/`INCOMPAT` breaks on WP-00/WP-01/WP-02 interface beads, steady-state churn trending below structural, and extended `gen_beads.py` + `check_ancestry.py` at exit 0.

---

## Method and reproducibility

- **Scripts** (in `$BUILD_SSD/tmp/probe4/scripts/`, all run with `python3 -I`):
  - `sample.py`: uniform sampling (seed `20261129`) over `beads.tsv` (506 − 28 = 478) and active ADRs (219 − 20 = 199).
  - `dag_checks.py`: orphan, milestone-closer, and title-vs-closer checks.
  - `screens.py` & `adr_sweep_and_undef.py`: section index, ADR extraction, whole-plan ADR length/label sweep, lineage-cite census, refined undefined-field-type screen, R3→R4 bead diff, and R3 ownership-gap verification.
  - `ancestors_dump.py`: exact transitive ancestor sets for all 26 sampled beads.
  - `verify_all.py`: lead-prober independent refutation greps, line-citation checks, DAG ancestry matrix, Wilson CIs, and math re-derivations.
- **Frozen outputs & timestamps (local):** `plan.md` (17:11:02), `beads.tsv` (17:11:02), `steady.md` (17:11:15), `sample_out.txt` (17:12:04), `suspicions.md` (17:13:47, strictly prior to reading any sampled section or ADR body), `section_index.txt`, `sampled_adrs.txt`, `undef_types_refined.txt`, `sample_ancestors.json`.
- **Grading & independent verification:** Deep bead grading was split across five read-only, strictly blinded sub-probes; every load-bearing claim, `plan:N` citation, refutation grep, DAG edge, and verdict boundary across all 26 beads and 15 ADRs was re-checked directly against frozen `plan.md` and `beads.tsv` by the lead prober.
- **Arithmetic & cryptographic re-derivations:** all five `FMT-CAS-1` all-zero roots independently hashed with `b3sum --derive-key` (`0 B`, `1 B`, `4 MiB`, `4 MiB + 1 B`, `100 MiB`); `SHA-256(b"car_fpp_v5_0")`; P-8 canonical JSON 137 B SHA-256; `BD-168` (`2Φ(2)−1`, `Bin(100, p) ≥ 90`, `k=2/5` per-coef); `BD-219` (`Bin(24, p) ≥ 21`, CP 3/24); `BD-381` (`CVaR₀.₉₀ = 15`); `BD-407` (`0.05^(1/29)`, exact binomial `0.8378`); `BD-484` (CP 0/50 `5.8155%`); `BD-087` (CP 0/20 `13.91%`); `BD-013` (INV-CX-3 `33.0–80.25 s`, `1.07 ms`); `BD-193` (`15,000 t`); `BD-211` (`$242,500`, `$35,000`); `BD-515` (`KA-ACCT-6`); `BD-432` (`campaign_two_blocks`); `ADR-SURF-06` (`0.4049`, `0.9245`).
