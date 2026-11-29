# Validation probe R7: self-containment, dependency graph, justification, steady state

This is a read-only, independent validation probe of the FrankenForestry plan after rounds 6 and 7. It repeats the
validation loop with the method and verdict scales of `planning/reviews/VALIDATION_PROBE_R5.md` and applies the exit
test of `planning/reviews/R5_RULES.md` §4, as `planning/reviews/MO/R7_VALIDATION_PROBE.md` directs.

- No plan, part, bead, tool or checker file was edited, and no file was deleted. One disclosure: `assemble_plan.py`
  and `verify_all.py` regenerate `planning/beads/beads.tsv` from the bead sources by design. It was byte-identical
  before and after (sha256 `de4dc5d5…ba5e` both times).
- Before the verdicts were recorded, nobody in this probe read `planning/reviews/R6_register_*.md`,
  `R7_lane_*.md`, `R7_probe_*.md`, `R6_AGREEMENT.md` or `planning/STATE.md`. That covers me and the six graders,
  whose brief also barred the R6/R7 patch and bead files and their reason columns. None of them cited such a file.
- Scratch scripts and frozen outputs live in `$BUILD_SSD/tmp/probe7/`.

**Inputs (frozen at 2026-11-28 21:17:01 local).**
- `$BUILD_SSD/tmp/probe7/plan.md` was assembled with `python3 -I planning/tools/assemble_plan.py --out …`.
  - Size: 14,188 lines and 1,580,721 bytes in total. Prose without §42 is 13,425 lines and 1,203,385 bytes; §42 is
    377,336 bytes. The assembler printed `problems=0` with a size warning against its 11,000-line / 1,000,000-byte
    caps.
  - **sha256 `1c9106ed4f145a3646224516cffe8250931e8c55b9eb77395d71260c7ed5235f`, identical to
    `planning/snapshots/plan_after_R7.md`.** `verify_all.py`'s own assembly (`verify/plan.md`) has the same hash.
  - Every `plan:N` below refers to this frozen copy.
- `$BUILD_SSD/tmp/probe7/beads.tsv` holds **602 beads**, up from 516 in R5; 86 ids were added in R6–R7
  (WP-17–WP-20, BD-650+, BD-700+, BD-770+, BD-800+).
  - §42 matches `beads.tsv` one to one (0 id differences).
  - First milestone: M0 182, M1 154, M2 153, M3 62, M4 51.
- Also read: `planning/PLAN_SPINE.md`, `planning/reviews/R5_RULES.md`, `planning/reviews/R7_RULES.md` §1,
  `planning/reviews/VALIDATION_PROBE_R5.md` (and the sample lists of R2–R4), `planning/beads/README.md`, and
  `planning/tools/check_ownership.py` (header and rules) with its allow file.

**Verdict scale (unchanged from R2–R5).**

| Verdict | Meaning |
|---|---|
| **No** | A fresh agent must ask a human, invent a core algorithm or type, or hits a build or layer break. |
| **Partly** | The core is specified, but at least one load-bearing piece must be invented, and two agents would diverge. A load-bearing piece is a cross-bead wire format or type, an output-changing algorithm step, or the `done_when`'s pass predicate. |
| **Yes-with-gaps** | Buildable and provable from the plan. The remaining holes are local: a code to rename, a missing dependency edge, a unit label, a rounding rule. A builder settles them without changing another bead's interface or the tested outcome. |
| **Yes** | No gap found that changes what is built. |

"Pass" means **Yes** or **Yes-with-gaps**. **ADR scale (`R3_RULES` §1.3):**
- **Pass:** a real *Why* of 2–4 sentences (or one compound sentence carrying two or more independent reasons,
  noted), and every rejected alternative has its own reason.
- **Partial:** a real *Why*, but a code- or label-only rejection or one thin clause.
- **Fail:** no *Why*, or a pointer-only *Why*.

**Gap tags:**

| Tag | Meaning |
|---|---|
| `EXT` | external-only algorithm or artifact |
| `TYPE` | undefined or mismatched type or schema |
| `DW` | non-outcome or broken `done_when` |
| `CODE` | missing or wrong refusal code |
| `THR` | missing or wrong threshold |
| `LAYER` | layer, capability or closure break |
| `LAG` | bead/plan drift |
| `INCOMPAT` | two agents would build incompatible things |
| `DAG` | missing, circular, inverted or layer-breaking dependency edge |

---

## 1. Summary

### 1.1 Bead verdicts

| Set | No | Partly | Yes-with-gaps | Yes | Pass rate (95% Wilson CI) |
|---|---:|---:|---:|---:|---|
| (a) Regression: the 27 beads R5 did not pass | 0 | 7 | 20 | 0 | **20/27 = 74.1%** (0.553–0.868). R5 gave the same beads 0/27; R5's own regression set was 9/19. |
| (b) Fresh random sample (seed `20261201`, 20 beads) | **0** | 11 | 9 | 0 | **9/20 = 45.0%** (0.258–0.658). R5 was 3/20 = 15.0% (0.052–0.360); R4 was 2/16 = 12.5%. |
| All 47 sampled | 0 | 18 | 29 | 0 | **29/47 = 61.7%** (0.474–0.742). R5 was 12/39 = 30.8%. |

### 1.2 ADR verdicts

| Set | Fail | Partial | Pass | Pass rate (95% Wilson CI) |
|---|---:|---:|---:|---|
| Fresh random sample (seed `20261201`, 12 ADRs) | 0 | 3 | 9 | **9/12 = 75.0%** (0.468–0.911); R5 was 11/12 |
| Whole-plan screen (231 active ADRs; 222 bullet-form screened) | — | — | — | 0 missing *Why* or *Rejected*. 2 *Why* < 15 words (`ADR-REG-04` 10, `ADR-LEDGER-05` 14). **12 ADRs rewritten in R6–R7 lost the reason clauses on their rejected alternatives** (5 more borderline; §6.2). |

### 1.3 Automated checkers and hand DAG

| Check | Result |
|---|---|
| `verify_all.py --out-dir …/probe7/verify` | **`VERIFY: clean`**, exit 0, with `REQUIRED_OWNERSHIP = True`. assemble `problems=0`; gen_registers `problems=0`; check_xrefs `problems=0`; 21 repro scripts `drift=0`. |
| `check_types` | `defined=3078 used=2560 undefined=0` |
| `gen_beads` | exit 0; 602 beads; 1,900 edges; 0 cycles; 0 warnings |
| `check_ancestry` | `candidates=0`; `ambiguous owners=0` (164-line allow file) |
| `check_edges` | `candidates=0` |
| **`check_ownership`** | **`candidates=0 (crate 0, verb 0, registry 0, layer 0)`**. Five of its six allow rows applied; 37 of 1,055 fenced items carry no layer and are not checked. |
| Orphans and milestone placement (own check) | 0 orphans; only `BD-529` has no dependents; every bead sits under a milestone closer |
| Hand semantic DAG and interface check (47 beads) | **23 of 47** sampled beads have a missing, inverted or unowned-producer semantic edge (§7.3). **4 are load-bearing:** `BD-081`, `BD-197`, `BD-173`, `BD-163`. **No defect found in this probe falls inside a rule `check_ownership.py` checks**; three classes sit just outside its rules (§7.3). |

### 1.4 Main findings

1. **R6–R7 fixed the structural defect classes R5 named, and the fix generalised to unprobed beads.**
   - The fresh pass rate rose from 15% to **45%**, and the fresh `No` count fell from 7 to **0**.
   - 20 of R5's 27 failures now pass, including all six of R5's regression and fresh `No` beads that were structural:
     `BD-381`, `BD-389`, `BD-395`, `BD-447`, `BD-190` and `BD-035`.
   - Every R5 population-wide ownership gap that drove failures is closed or reduced to a local gap (§7.4):
     - the `fforest-hazard` and `fforest-obligations` unlocks (`BD-800`, `BD-801`, `plan:12612–12613`);
     - the `fforest-sealer` layer row (`plan:10060`);
     - `CELL-OBL` as cell 8 (`plan:12222`);
     - `Untrusted<T>` in `BD-030`, and `MemberId`, `RatePathId` and `LandbaseId` as S0 ids
       (`plan:2143`, `2160`, `2348`);
     - an owner for every verb family (`BD-199`, `BD-289`, `BD-364`, `BD-803`–`BD-806`).
   - **None of the 11 failing fresh beads fails on a `check_ownership` class.**
   - Every number the beads state re-derived exactly (§4, §5).
2. **What still fails is semantic, and checkers that pass on structure cannot see it.** The 11 fresh `Partly` beads
   and 7 regression `Partly` beads fall into six recurring patterns:
   - **One-sided seams made by R6–R7 repairs (new instances):**
     - INV-GROW-10 neutralises flux axes (`plan:3225–3228`), but `GrowthModel::step` has no hook for it
       (`plan:2976–2980`).
     - The HOLDOUT-01 measurand became per plot-condition (`plan:3457`), while `FiaPairRow` stayed plot-keyed with no
       condition id (`plan:3049–3059`).
     - The new FMT-DIALECT-1 schema has one `absence` list (`plan:10790`), while its own fixture needs a `Redacted`
       row (`plan:10843`).
     - QoE class 5 is "`Diagnostic`/`PolicyBreach` per rule" (`plan:6980–6981`), but `[[rule_edition]]` has no field
       to choose between them (`plan:7552–7553`).
     - Four "mandatory" FS-04 probes have no pass criterion (`plan:3425–3428`).
   - **Contradictions between plan sections:**
     - "class/calibration equal weakest input" (`plan:712`) against NL-4 "never inherited" (`plan:760`);
     - `contracts` moving to `fforest-woodflow` (`plan:4326–4327`, `4566`) against the atlas keeping it
       (`plan:10033`, `10056`);
     - 322 for an absent verb (`plan:10194`) against 110 for an unknown verb (`plan:9402`);
     - `BD-177` requiring probe-3 recovery against OPEN-GROW-15's refusal-only default (`plan:3493`, `3631–3632`).
   - **Engines, formats or registries nobody owns:**
     - the FIA-pair likelihood operator, which `BD-161` omits (`plan:3147–3148`);
     - the M0 bootstrap chain format (`plan:1597`), with no FMT id;
     - a G-COI-ALLOC registry, absent from App. H.1 (`plan:9031`);
     - session clearance (`plan:8991–8992`);
     - the §631 kernels (`plan:7260–7265`), which no bead builds.
   - **Types owned only at a later milestone:** M0 `BD-081` freezes Quote fixtures whose types are built by M1
     `BD-230`, and M1 `BD-197` needs M2 `BD-351`'s `RowCheckReceipt`. Neither owner is an ancestor.
   - **Schemas that satisfy the checker but lack a field the predicate needs:**
     - `partners.toml` has no grants field for "terms do not grant" (`plan:12004–12020`);
     - FMT-DIALECT-1 has no suppression tokens;
     - `FiaPairRow` cannot hold ingrowth trees (`plan:3056–3060`).
   - **Gate workloads not pinned:**
     - the `BD-177` world σ is implied by P = 0.961 but never stated (`plan:3491`);
     - the BET-LB-1 FS-2 trial has no workload (`plan:2609–2611`);
     - the FS-04 probes, as above.
3. **Two defect classes are new in R6–R7** (§9.3):
   - **R7's verb-registration beads sit downstream of the kernel beads whose `done_when` runs those verbs.**
     `BD-805` depends on `BD-489`, and `BD-806` on `BD-511`/`BD-515`/`BD-516`. In the same class, `BD-196`'s verb is
     registered by its descendant `BD-199`.
   - **R6's ADR rewrites stripped the reasons from rejected alternatives** (12 ADRs, 5 more borderline).
   - The plan also grew 18% in prose bytes, to 1,203,385 B, against R5's soft cap of 1,040,000 B.
4. **Steady state and `R5_RULES.md` §4 band.**
   - Word churn against `plan_after_R5.md` is **0.117**, with 14 of 52 sections at or above 0.15 and 2 at or above
     0.40. Line churn is 0.170, `STRUCTURAL`. As the brief anticipated, this reflects R6's external-review
     integration; additions outnumber removals 4.4 to 1.
   - Judged on the bead sample, as the brief directs: 45% fresh pass with 0 `No` beads lands in **`Not converging`**
     (below the 60% converging bar).
   - This is the first round whose fresh pass rate moved materially: 12.5% → 15.0% → 45.0%, with the 95% CI upper
     bound at 65.8%.
   - §9.1 records a literal reading of §4's "or" under which the churn alone would read `Converging`.

---

## 2. Pre-registered suspicions and hit rate

Written to `$BUILD_SSD/tmp/probe7/suspicions.md` at **2026-11-28 21:22:15**. That was after the sample
was drawn (21:21:23) and before any sampled bead's plan sections or any sampled ADR body was read. Basis: the sampled
`beads.tsv` rows, `VALIDATION_PROBE_R5.md`, `PLAN_SPINE.md`, `beads/README.md` and the section churn in `steady.md`.

| Set | Predicted to fail | Actually failed | Hits | Misses (failed, not predicted) | False alarms |
|---|---|---|---|---|---|
| (a) Regression (27) | `BD-163`, `168`, `173`, `219`, `385`, `516`, `425`, `430` | `BD-097`, `163`, `168`, `173`, `470`, `484`, `516` | 4/8 | `BD-097`, `BD-470`, `BD-484` | `BD-219`, `385`, `425`, `430` |
| (b) Fresh beads (20) | `BD-046`, `081`, `116`, `166`, `169`, `177`, `197`, `275`, `368`, `392`, `400`, `620` | `BD-046`, `081`, `116`, `166`, `169`, `177`, `197`, `210`, `302`, `400`, `620` | **9/12** | `BD-210`, `BD-302` | `BD-275`, `368`, `392` |
| (b) Fresh ADRs (12) | `ADR-SUB-01`, `ADR-SUB-09` | `ADR-REG-04`, `ADR-SCOPE-03`, `ADR-SUB-01` | 1/2 | `ADR-REG-04`, `ADR-SCOPE-03` | `ADR-SUB-09` |

- **Precision:** 14/22 = 63.6% of predicted failures failed (fresh beads 9/12 = 75.0%).
- **Recall:** 14/21 = 66.7% of actual failures were predicted (fresh beads 9/11 = 81.8%).
- **Per-item accuracy:** regression 20/27, fresh beads 15/20, ADRs 9/12; overall 44/59 = **74.6%**.
- I predicted 8/20 fresh passes; the actual was 9/20.

**Lessons.**
- One prediction was right for the wrong reason. I suspected `BD-197` of registering `fforest mill outlet show` at
  M1 ahead of the M2 `fforest-mill` crate. The verb table tags it M1 (`plan:5088`), which is legitimate. `BD-197`
  failed instead on G-SEP-1's M2 receipt.
- The regression misses (`BD-097`, `BD-470`, `BD-484`) were beads whose R5 structural defect was fixed, but whose
  fix (`BD-097`, `BD-470`) or surviving R5 defect (`BD-484`'s `check_bundle`) leaves a semantic gap.
- The fresh false alarms were beads R6–R7 tightened directly: `BD-368`'s cycle is gone, `BD-392`'s schemas are
  typed, and `BD-275`'s numbers reproduce.

---

## 3. Sampling script and output

Run as `python3 -I $BUILD_SSD/tmp/probe7/scripts/sample.py $BUILD_SSD/tmp/probe7/beads.tsv` from
the repo root at 2026-11-28 21:21:23. As in R5, the ADR population comes from
`gen_registers.collect("planning/plan_parts")`, minus alias and retired rows. Excluded:
- every bead sampled in R2 (12), R3 (16), R4 (16) and R5 (20 fresh), 64 in all. R5's regression beads are R3/R4
  beads, and the 27-bead regression set is a subset of these;
- every ADR sampled in R2 (8), R3 (12), R4 (12) and R5 (12), 44 in all.

The R2–R4 lists were checked against those reports (`VALIDATION_PROBE_R3.md:156–157`, `VALIDATION_PROBE_R4.md:138–139`,
the R2 tables at `VALIDATION_PROBE_R2.md:40–51` and `:28`).

```python
R5_BEADS = ["BD-035", "BD-054", "BD-080", "BD-097", "BD-173", "BD-179", "BD-190", "BD-199", "BD-345", "BD-375",
            "BD-385", "BD-389", "BD-395", "BD-425", "BD-430", "BD-447", "BD-472", "BD-493", "BD-511", "BD-516"]
R5_ADRS = ["ADR-ACCT-01", "ADR-AUTH-11", "ADR-CLAIM-01", "ADR-FCST-03", "ADR-FSIM-01", "ADR-GROW-02",
           "ADR-GYM-06", "ADR-LB-02", "ADR-SCOPE-04", "ADR-SURF-03", "ADR-TIME-02", "ADR-UNIT-02"]
# R2/R3/R4 lists exactly as in VALIDATION_PROBE_R5.md §3; REG = the 27 regression beads of the brief
bex = set(R2_BEADS) | set(R3_BEADS) | set(R4_BEADS) | set(R5_BEADS) | set(REG)
aex = set(R2_ADRS) | set(R3_ADRS) | set(R4_ADRS) | set(R5_ADRS)
rng = random.Random(20261201)
bs = sorted(rng.sample([b for b in beads if b not in bex], 20))
as_ = sorted(rng.sample([a for a in adrs if a not in aex], 12))
```

```
gen_registers problems: 0
ADR register rows: 239; unique: 239; alias/retired excluded: 8 ['ADR-FA-01', 'ADR-FA-02', 'ADR-FA-03', 'ADR-FA-04', 'ADR-FIELD-01', 'ADR-GYM-10', 'ADR-SUB-05', 'ADR-SURF-07']
bead population: 602 - 64 excluded = 538; of which >= BD-600: 86
ADR population: 231 - 44 excluded = 187; excluded not found: []
fresh beads: BD-046 BD-081 BD-102 BD-116 BD-166 BD-169 BD-177 BD-196 BD-197 BD-210 BD-231 BD-275 BD-280 BD-299 BD-302 BD-368 BD-392 BD-400 BD-483 BD-620
fresh ADRs: ADR-ACCT-10 ADR-CLAIM-04 ADR-GROW-01 ADR-GYM-14 ADR-MILL-07 ADR-MONEY-02 ADR-REG-04 ADR-RISK-08 ADR-SCOPE-03 ADR-SUB-01 ADR-SUB-09 ADR-WOOD-07
```

The frame included the 86 R6–R7 beads, 16% of the population; one was drawn (`BD-620`).

---

## 4. Regression table (R5 verdict against R7 verdict, 27 beads)

| Bead | Owner | R5 | **R7** | R5 gaps now closed (evidence) | Remaining or new defects (kind; severity) |
|---|---|---|---|---|---|
| **BD-296** GATE-FCST-02 (M1) | P2 §10.9; Lead §36.1 | Partly | **Yes-with-gaps** | S0 `FiaSlot` (`plan:1472–1474`). The roster crosses as a FMT-SNAP-1 resolver snapshot (`plan:1681`, `9704`). `GateAddendum` and FMT-GATEADD-1 exist (`plan:11505–11532`), owned by ancestor `BD-270`. `BD-560` now depends on `BD-278/279/281`. | **Local:** custody of the keyed BLAKE3 for `PLOT.CN` (`plan:1473`); FiaSlot payload layout inside FMT-SNAP-1; no `BD-560` signature; GA still MVC-1 (`plan:10962`) (`TYPE/LAG`). |
| **BD-489** contractor registry and M3 award | P3C §24.3–§24.6 | Partly | **Yes-with-gaps** | `FieldPrescription.required_certs` (`plan:6691–6692`), `RxId` (`plan:6687`), FMT-CONTRACTOR-1 CAS (`plan:13810`), the `workorder prepare` flags (`plan:6755–6756`) and the 64-hex `ContractorId` (`plan:2186`). | **Local:** **NEW-in-R7 inverted edge:** `BD-805`, which registers `fforest field *`, depends on `BD-489`, yet the `BD-489` e2e needs the generated CLI (`plan:12515`, `10194`). No verb sets `Contractor.capacity`/`data_terms` (`plan:6709–6711`) (`DAG/DW`). |
| **BD-163** `RegimeContrast` and §27 detectors | P3A §14.4–§14.5 | Partly | **Partly** | `MemberId` is an S0 id (`plan:2160`). The `FluxDecomposition` algorithm (INV-GROW-10, `plan:3220–3232`), the `DataLineageMonoculture` and one-sided `ValidityEdge` thresholds (`plan:3260–3272`) and a physical `out_of_box_value` (`plan:3032–3033`) are all in. | **Load-bearing (NEW in R6–R7 seam):** (1) INV-GROW-10 re-steps each arm "with only α neutralized" (`plan:3225–3228`). Neither `GrowthModel::step`, `WorldDraw` nor `KernelCtl` carries that override (`plan:2974–2980`, `9832–9834`), so `BD-151`'s trait and `BD-154`/`BD-155`'s members must change. Those members are not related to `BD-163` in the DAG (`TYPE/INCOMPAT`). (2) Certification rule 4, "supported same-sign enclosure under joint sensitivity" (`plan:2777–2778`), has no K1 procedure (`THR/INCOMPAT`). **Local:** `RuleId` is housed in the K2 block with a trailing `// S0` (`plan:3810`) and is absent from `BD-030`'s tables (`plan:936–954`). |
| **BD-235** world generator | P4 §27.4, §27.6 | Partly | **Yes-with-gaps** | Condition sidecar `registries/truth_families/<digest>.json` with `derive_key("FMT-TRUTHFAM-1/condition")`, exactly one `CorrectlySpecified` row with no payload, and bytes checked by `BD-300` (`plan:7923–7926`). `MemberId` and `RatePathId` are S0 (`plan:2143`, `2160`). | **Local:** the `done_when`'s "rate path" and "paired exogenous seed" have no `WorldSpec` field (`plan:7790–7793`). §21.4 still says "§21.6's HazardShift" though the type is S0 (`plan:5866` vs `960`) (`LAG/TYPE`). |
| **BD-470** FS-2 PNW/BC Landbase, BET-LB-1 | P3A §13, §14 | Partly | **Partly** | `BD-544` is no longer hollow: it has types, API and modules (`plan:3087–3099`). FS2-ORACLE pins FVS `5315d09e` with 40 stands and tolerances (`plan:3580–3585`). FMT-BCCORPUS-1 (`plan:3067–3072`), `EPSG:26910` (`plan:10952`), `BD-090` `TerrainThresholds` (`plan:10744–10749`). | **Load-bearing:** the BET-LB-1 FS-2 trial has only falsifier thresholds (`plan:2609–2611`): no simulated workload, no event driver, no rule for what counts as an amendment. Batching yearly versus amending per harvest gives opposite verdicts (`DW/THR`). **Local:** "additive-v2" contents (`plan:3085–3086`); `BD-543` and `BD-470` both compile FMT-LB-1. |
| **BD-015** G-RIDER `check-licences` | P5A §30.7 | Partly | **Yes-with-gaps** | `approval_path` (`plan:9822`). `--artifact` is one tar/zip archive whose root `LICENSE` lines 12–62 hash to the rider (`plan:9809–9810`). The Restricted-Party rule: the owner records it, and xtask screens no names (`plan:9811`). Both SHA-256 values re-derived. | **Local:** no `ArchiveLicenceRow` struct, with prose fields only (`plan:9801–9803`); `BD-007`, the xtask SHA-256, is not an ancestor (`TYPE/DAG`). |
| **BD-168** GATE-GROW-RECOVER-01 (M0) | P3A §14.8 | Partly | **Partly** | All 7 β pinned (`plan:3417`, `3423`); the DGP is the aligned 4+3 form (`plan:3409–3424`); ECOMAP07 `232Fb` (`plan:3414`); `BD-270` is an ancestor. Arithmetic exact: χ²₇(0.9545) = 14.3371, P(PASS) = 0.9941/0.0994/0.0057. | **Load-bearing (NEW in R6–R7):** four "mandatory FS-04 probes" (μ = 0, μ = 0.05 in, changed measurement height, informative mortality; `plan:3425–3428`) have no pass predicate, replicate count or DGP parameters. μ = 0 cannot be drawn from the pinned lognormal `ln(DDS_5*)` latent (`plan:3416`) (`DW/THR/INCOMPAT`). |
| **BD-219** GATE-WOOD-03 = B4-DISPATCH | P3B §17.7, §17.13 | Partly | **Yes-with-gaps** | The scored unit is the window total, `cell: None` (`plan:4484`, `4663–4665`). Quantile [x₍₂₎, x₍₆₃₎] and widening by 1 ∓ ε (`plan:4486–4490`); the CELL-FCST lane, resolver, vintage and baseline, else 224 (`plan:4490–4493`); the [0.80, 0.90) deadband (`plan:4784`). Bin(24) and CP 3/24 = 0.2923 re-derived. | **Local:** the `crew_avail`/`road_blocked_share` stratum formulas are named only (`plan:4782–4784`); interval endpoint inclusivity (`THR`). |
| **BD-381** UU tail and joint CVaR | P3C §21.3–§21.8 | **No** | **Yes-with-gaps** | `BD-580` is M2-only (`plan:12611`), the M3 verbs move to `BD-804` with their kernels (`plan:12759`), and `BD-800` unlocks `fforest-hazard` with its CONTRACT.md (`plan:12612`). CVaR = 15/1 re-derived. | **Local:** `TailSummary.cvar: Ratio` (i64) against i128 `ExactQty` (`plan:903`, `5980`, `998`); per-hazard `record_max` collapsed to one value (`plan:5938` vs `5978`) (`TYPE/LAG`). |
| **BD-484** GATE-CARB-03 rights bundles | P3C §22.5–§22.9 | **No** | **Partly** | The S0→K0 `524` break is gone: `LandbaseId` and `FootprintRef` are in `fforest-core::ids` (`plan:2343–2351`). Timber×Mineral is present. CP 5.8155% and 13.911% re-derived. | **Load-bearing (R5 carryover):** `check_bundle(bundle, matrix, mode)` (`plan:6305–6306`) has no atom resolver. `FootprintRef.atoms` is a `Digest32` (`plan:2351`), yet intersection needs the sorted `(CellId, idx)` atom sets (`plan:6247–6248`), and K2 may not do fs/CAS I/O (`plan:9853–9854`) (`TYPE/INCOMPAT`). **Local:** the S0 rights DTOs (`plan:6288`) have no M0–M2 owner; the IID battery gives counts only (`plan:6355–6357`). |
| **BD-035** `BoardFeet` and G-UNIT-2 | P2 §8.4 | **No** | **Yes-with-gaps** | `RuleEditionId`/`MerchSpecId` live in `units.toml`, and FMT-UNITS-1 has `[[rule_edition]]`/`[[merch_spec]]` (`plan:973–977`, `992`). `protocols.toml` is carbon-only (`plan:13724`). `BD-040` is a dependency. 106 is cross-rule; 109 is no card or an unpinned renderer (`plan:977`, `1129`). 1 BF = 0.002359737216 m³ exact. | **Local:** no `LogRule` marker struct names (`plan:980`); `LumberBoardFeet::Actual` carries no edition (`plan:995–996`) against INV-UNIT-2 (`plan:1115–1116`) (`TYPE`). |
| **BD-054** GATE-UNIT-01 | P2 §8.7 | Partly | **Yes-with-gaps** | The 111 bound is a checked-i128 mantissa at the FA unit's scale (`plan:1050–1051`); 106/109 split as above; renderers are S0 `fforest-core::{units,money,time}` (`plan:837–838`). The half-cent KAT re-derived. | **Local:** no per-category quota for the ≥ 50 planted operations; bark and SG cross-basis mixes have no named code (`plan:1128`) (`THR/CODE`). |
| **BD-080** `fforest-sealer` binary | P4 §27.7; P5A §31.5 | Partly | **Yes-with-gaps** | `sealer-user.sh` covers Linux/macOS, user and group, a 0700 store, and a 0660 socket in a group-only directory (`plan:7971–7973`). The E-layer `fforest-gym::fforest-sealer` row (`plan:10060`). The close uses "L5 output digest and argv" (`plan:7974–7975`). | **Local:** the "separation probe" in the `done_when` is descendant `BD-083`'s library (`plan:12243`); group and paths are unpinned (`DAG/DW`). |
| **BD-097** `ImportQuarantineRegion`, FMT-DIALECT-1 | P5B §33.4–§33.6 | **No** | **Partly** | FMT-DIALECT-1 TOML schema (`plan:10779–10799`); `QuarantineReport` vendor, version, `input_sha256`, caps and notices (`plan:10754–10760`); `Untrusted<T>` in `BD-030`; `BD-094`/`BD-095` are dependencies. | **Load-bearing (NEW in R7 seam):** the dialect has a single `absence` token list "read as absent (§7)" (`plan:10790`) and no suppression-token field. Yet the `quarantine_one_each` fixture needs one `Redacted` and one `NotObservable` row (`plan:10843`), and LDAF `*` must stay Redacted (`plan:13389`). Sibling `BD-096` decides the same cells independently (`plan:12267`) (`TYPE/INCOMPAT`). **Local:** `Text` in `Untrusted<Text>` is undefined (`plan:10793`). |
| **BD-173** GATE-GROW-HOLDOUT-01 (M1) | P3A §14.8 | Partly | **Partly** | Split rule, target measurand and evaluated models (`plan:3453–3462`); pair years and an outcome-free manifest (`plan:3049–3055`); `BD-160 → BD-446`. PET 6.68477 mm/day, n_eff 200.0 and joint 0.9797 re-derived. | **Load-bearing:** (1) PASS needs "the M1 family posterior" (`plan:3460–3461`), but the FIA-pair likelihood that "updates untreated axis weights" (`plan:3147–3148`) is built by no bead. `BD-161`'s operator list omits it (`plan:12341`) (`DAG/INCOMPAT`). (2) **NEW R6–R7 seam:** the measurand is per plot-condition (`plan:3457`), while `FiaPairRow`/`FiaPairTree` have no condition id or proportion (`plan:3049–3059`) (`TYPE`). (3) Whether removals count in "net change" is unstated (`DW`). |
| **BD-190** `fforest-market` skeleton and refusal rows | P3B §17.11, §26.10, App. I | **No** | **Yes-with-gaps** | Tombstones match App. I: 164→313/327/214 and 168→210 (`plan:13940`, `13944`). §17.11 and §26.10 list 164, 168 and 196 (`plan:4747`, `7583`). `BD-180` now depends on `BD-190`; 308 is `BD-040`'s M0 row (`plan:9080`). 29 live codes re-counted. | **Local:** no `layers.toml` row places the M1 modules `fforest-market::woodflow`/`::value` (`plan:10056`, `10079–10080`) (`LAYER`). |
| **BD-199** basket network and HHI | P3B §19.3; P5B §33.8 | Partly | **Yes-with-gaps** | The bead and §19.3 now assert sawlog HHI = 10⁴(a²+b²)/(a+b)² ∈ [5,000, 5,112.5] (`plan:5160–5162`, `BD-199` row). This is consistent with independent equal-arm draws, because conservation holds only before perturbation (`plan:11054–11057`). `PartialEq` moves to `BD-200`; the `market` verbs are registered at M1 (`plan:5379–5383`). Fringe 1360.95 ∈ [1183.43, 1479.29] re-derived. | **Local:** HHI is "over reachable capacity" (`plan:5159`) while the fixture nodes carry `capacity: None` (`plan:11035–11040`) (`THR`). |
| **BD-345** wedge forecasts against TTPT | P2 §10.9 | Partly | **Yes-with-gaps** | `BD-289` registers `forecast register` at M0 (`plan:1663`, `12494`). `<f>` is a P-8 JSON `Representation` (`plan:1666`). A persistence baseline may declare a Dirac law, so it is not 239 (`plan:1496–1499`). Power 0.389/0.741/0.833 re-derived. | **Local:** §19.12 still shows `--question ttpt:<product>:<release>` (`plan:5381`), against §10.9's QuestionId or P-8 question (`plan:1664–1665`) (`LAG`). |
| **BD-385** GATE-RISK-ABS-01 | P3C §21.9 | Partly | **Yes-with-gaps** | 20 lawful A2 controls (`plan:6065–6068`); Philox `"GATE-RISK-ABS-01/v1"` with four strata (`plan:6057–6064`); `held_out_content_digests` (`plan:5937`); 619/3 (`plan:5997–6001`); `BD-800`. Posteriors 3/8, 9/34, 3/38, 5/19 and CP 1.4867% re-derived. | **Local:** the correlated-group joint likelihood is only "use their joint likelihood" (`plan:740`); `EffortRecord` has no coverage field (`plan:5957–5959`) (`EXT/TYPE`). |
| **BD-389** WP-11 exit | Lead §40.4 | **No** | **Yes-with-gaps** | Active crates come from `substrate scope status --json` (`plan:10198`), and `doctor` reports health only. `BD-800`/`BD-801` unlocks and `BD-803` obligations verbs; `CELL-OBL` = 8 (`plan:1937–1939`); `BD-580` is M2-only. | **Local:** the sentence break "disposition); For FS-1" (`plan:12609`); "FS-1 at 100k acres" has no predicate beyond the gate list (`DW`). |
| **BD-395** release rule | P4 §28.6 | **No** | **Yes-with-gaps** | `Release` has 4 variants plus a gym-private `EpisodeRelease` (`plan:8789–8793`, `8825`). S0 `ReleaseFenceInput` with K0 `verify_release` importing no plan, obligation or ledger crate (`plan:8794–8798`, `8816–8820`, `10073`). **The cycle is gone:** `BD-395` depends only on `BD-394`, and neither bead is an ancestor of the other. The FMT-ACLASS-1 and FMT-SIGACT-1 schemas (`plan:8807–8814`). | **Local:** no bead owns the S1/E producer of `ReleaseFenceInput` (`plan:8816–8817`); the "cheapest authority path" order is undefined (`plan:8841`); `checked_guards` digest derivation (`DAG/TYPE/CODE`). |
| **BD-425** BCTS shadow-bidder lane | P5B §33.9 | Partly | **Yes-with-gaps** | Baseline: frequencies over a frozen `StatusSet` and a Dirac at normalised price 1, so not 239 (`plan:1493–1494`); stream `bc.bcts.auction` (`plan:11092`); `QuestionId` typed (`plan:1435`); `BD-421`. | **Local:** the three volume `MeasurandId`s are unnamed; "offered" appears only in the bead (`plan:11092`) (`TYPE/LAG`). |
| **BD-430** annual disturbance lane | P5B §33.9 | Partly | **Yes-with-gaps** | Streams `us.landfire.dist`, `ca.nbac.burned`, `us.mtbs.burned` and `us.ids.extent` (`plan:11095`); unflown IDS settles `Void` via a resolver NotObservable (`plan:1494–1495`); capture through ancestors `BD-420`/`BD-422`. | **Local:** §40.8 says these clocks "start in month 0" (`plan:11996`) while the lane is M2 (`LAG`). |
| **BD-447** analogue rows A-01…A-05 | P5A §31.7 | **No** | **Yes-with-gaps** | The bead is now M2; A-02 is cited "at the M2 hazard unlock" owned by `BD-800`; A-05 has `unlock = "none"` and no citation (`plan:10138`, `10160`); `OPEN-GROW-7` (`plan:10160`). | **Local:** `BD-800`, `BD-780` and `BD-210` are not ancestors, so A-03/A-04 targets depend on schedule order (`plan:10158–10159`) (`DAG`). |
| **BD-472** FS-2 adjacency and opening | P3A §16 | Partly | **Yes-with-gaps** | Both synthetic editions pin `RuleEditionId`, limit, `window_y`, `gap_mm` and the counted kinds (`plan:4155–4164`, `4310–4312`). `operability` and `UnitColumn.system` are bound (`plan:4071`, `4092–4094`, `4146–4154`). | **Local:** 120 ac = 4,856,227,706.88 cm² needs a rounding rule; boundary strictness is undeclared (`plan:3998`) (`THR`). |
| **BD-511** depletion register and §194 | P3C §25.4–§25.7 | Partly | **Yes-with-gaps** | `BD-806` registers the `acct *` verbs (`plan:12800`). KA-ACCT-2 $114,285.71/$485,714.29 and KA-ACCT-1's half-even cumulative cents $15,000.00 re-derived. | **Local:** **NEW-in-R7 inverted edge:** `BD-806` depends on `BD-511`. **R5 carryover, load-bearing for `BD-513`, not for `BD-511`:** no bead builds the §631(a)/(b) kernels behind KA-ACCT-3/4 (`plan:7260–7265`); only `BD-509` mentions §631 (`DAG/TYPE`). |
| **BD-516** nine QoE checks | P3C §25.3; P3B §26.8 | **No** | **Partly** | The K4 back-edge is gone: the QoE DTOs are S0, built by `BD-700` at M0 (`plan:7541–7549`, `12209`). Class 5 uses 60 monthly values and n−1 (`plan:6979–6981`). Need-side DTOs exist (`plan:7031–7040`); `BD-506` and `BD-520` are dependencies. | **Load-bearing:** (1) **NEW:** class 5 is "`Diagnostic`/`PolicyBreach` per rule" (`plan:6980–6981`), but `[[rule_edition]]` holds only id, kind and dates (`plan:7552–7553`), so nothing decides whether 198 fires (`THR/DW`). (2) Indeterminate is "never a flag" (`plan:6989–6990`) while `classes` reads "empty = clear" (`plan:7549`) (`TYPE/INCOMPAT`). (3) Actual-spend inputs for classes 4/9, the class 7 acquisition attribution and the class 8 "valued on spot earnings" input are prose only (`plan:6977–6988`) (`TYPE/EXT`). **Local:** `BD-806` is inverted, as for `BD-511`. |

Every load-bearing R5 defect is closed in 20 of the 27 beads. Of the 7 still at `Partly`:
- 2 keep an R5 defect: `BD-484` (`check_bundle`) and `BD-173` (the unbuilt posterior).
- 5 fail on new seams introduced by R6–R7 repairs: `BD-097`, `BD-163`, `BD-168`, `BD-173` and `BD-516`.
- 1 fails on an unpinned workload R5 did not test: `BD-470`.

`BD-173` falls in both of the first two groups.

---

## 5. Fresh-sample table (seed `20261201`, 20 beads)

| Bead | WP / 1st MS / owner | Verdict | Defects (kind; severity) and key verified evidence |
|---|---|---|---|
| **BD-046** `MeasurandFamily`, NL-9, G-MEAS, FMT-CAUSAL-1 | WP-01 / M0 / P2 §7.4–§7.5 | **Partly** | **Load-bearing:** (1) the `done_when`'s "a Contract claim's … calibration equal[s] its weakest input's" follows `plan:712`, but NL-4 says calibration is "computed … from the claim's own resolved outcomes, never inherited" (`plan:760`), and `CalibrationFlag` has no order to define "weakest" (`plan:638–641`) (`INCOMPAT/TYPE`). (2) `CausalEvidence.assignment/interference/identification` are bare `Digest32`s (`plan:630–632`), yet the 104 refusals for unmeasured confounding and spillovers (`plan:723–725`) need a typed design schema (`TYPE/INCOMPAT`). (3) NL-9's "registered transform" has no registry, id or App. H row (`plan:765`). **Local:** `BranchSpec` is M3 (`plan:6287`), so the M0 golden carries an opaque `BranchRef`; `BD-058` is not an ancestor. Paired (9,7),(12,8) → 3 re-derived. |
| **BD-081** sealer socket protocol | WP-02 / M0 / P4 §27.7 | **Partly** | **Load-bearing:** (1) M0 `BD-081` must "freeze the sealer-issued canonical quote/receipt protocol fixtures" and test 613/627. `Quote`, `Receipt`/FMT-RECEIPT-1 and rows 601–628 are built by **M1** `BD-230` (`plan:12429`), which is neither ancestor nor descendant, so two beads freeze one wire and the M0 bead runs ahead of its type owner (`DAG/INCOMPAT`). (2) Both beads name a quote "issuer", but `Quote` has no issuer or attestation field (`plan:7824–7825`; `Receipt` has `SealerAttestation`, `plan:7829`) (`TYPE/LAG`). **Local:** the framing of the four socket requests is unspecified (`plan:7970`); `QuoteId` derivation. |
| **BD-102** Week-1 at-risk federal mirror | WP-03 / M0 / P5B §33.8 | **Yes-with-gaps** | Every named field exists: FMT-MIRROR-WEEK1-1 (`plan:10943–10948`), `MirrorReceipt` (`plan:10721–10725`), Pending → 268 (`plan:10870`). **Local:** "pre-2025 IDS" has no year range (`plan:10938`); the Treesearch items and RDA datasets are chosen by ancestor `BD-115`; "Pending" is untyped. |
| **BD-116** Week-2 bootstrap registrar and M0 witness | WP-03 / M0 / P2 §10.7 | **Partly** | **Load-bearing:** `BD-289` must "import the `BD-116` chain … and preserve the original registration and witness bounds" (`plan:12494`), and ADR-LEDGER-03 keeps historical bytes. Yet the chain is a single clause, "M0 bootstrap hash-chained file outside Cargo graphs, anchored daily" (`plan:1597`). There is no line schema, hash or link rule, info-set digest or M0 witness-receipt format, and no FMT id or App. H.2 row (`TYPE/INCOMPAT`). **Local:** the F-pivot uses the lower 5% quantile, which the notation obscures; the simulated coverage is 0.950/0.956/0.944. The ρ̂ estimator is unnamed. |
| **BD-166** FIADB → `FiaPairCorpus` | WP-05 / M0 / P3A §14.1, §14.4 | **Partly** | **Load-bearing:** (1) S0 `FiaPairRow` is plot-keyed with no condition id or proportion (`plan:3049–3050`), while its consumer `BD-173` scores per plot-condition (`plan:3457`) (`TYPE/INCOMPAT`). (2) `FiaPairTree.prev_dbh: Qty` is mandatory and `FiaTreeStatus` has no ingrowth state (`plan:3056–3060`), while consumer `BD-169` fits ingrowth forms (`plan:2756`); crown ratio, slope, aspect and eco unit are also absent (`TYPE`). (3) `FiaPairCorpus` crosses ingest → main (`plan:2670`) in no INV-SUB-1 format (`plan:9699–9707`); `ValidationCorpusManifest` has no slot for it (`plan:10745–10750`), and G-XCHG refuses unlisted formats with 522 (`plan:9711`) (`TYPE/LAYER`). PET 6.68477 mm/day re-derived. |
| **BD-169** M-FIA member | WP-05 / M1 / P3A §14.3 | **Partly** | **Load-bearing:** "re-selects variables" and "fits its own … height … ingrowth forms" have no selection criterion or functional form (`plan:2755–2756`, `3122–3131`). Only the EIV growth estimator, cloglog mortality, CV and inflation are pinned (`plan:2680–2694`), and the M-FIA member is an evaluated model in HOLDOUT-01 (`plan:3460`) (`EXT/INCOMPAT`). Inherits `BD-166`'s DTO gaps; `SITREE` for the height refit (`plan:3127`) is not in the corpus (`TYPE`). |
| **BD-177** GATE-GROW-RECON-01 | WP-05 / M1 / P3A §14.8 | **Partly** | **Load-bearing:** (1) probe 1's sealed-world noise and case count are never stated. "P = 0.961 at n = 40" (`plan:3491`) implies σ ≈ 0.092, which a builder must back-solve, and the pass outcome depends on it (`THR`). (2) The `done_when` requires that "probe 3 recovers both biases only with stem-volume or moisture-basis samples", but the plan defers that half to OPEN-GROW-15, whose default is "refusal half only" (`plan:3493`, `3631–3632`) (`DW/LAG`). |
| **BD-196** FMT-MKTOBS-1 market types | WP-06 / M1 / P3B §19.9 | **Yes-with-gaps** | AD+CVD 24.75/20.02/25.55% re-derived (`plan:5138–5139`). **Local:** `market trade show` is registered only by descendant `BD-199`; `observation_into_offer_does_not_compile` has no M1 target, because `OutletOffer` is M2 `BD-215` (`DAG/DW`). |
| **BD-197** T-Outlet fixed prices, fixed-price check | WP-06 / M1 / P3B §17.7, §18.1 | **Partly** | **Load-bearing:** (1) G-SEP-1 needs "a passing every-draw shared-row checker receipt (INV-SCHED-8)" (`plan:4727–4730`, `4191–4195`). `RowCheckReceipt` and the checker are M2 `BD-350`/`BD-351` (`plan:12570–12571`), not ancestors, so "tight-but-feasible … passes" is unprovable at M1 without inventing a checker (`DAG/DW/INCOMPAT`). (2) `unmatched_volume` and `stranded_lots` are names only (`plan:4711`) (`THR/TYPE`). The pre-registered suspicion about `mill outlet show` was refuted: the verb is tagged M1 (`plan:5088`). |
| **BD-210** M2 woodflow/value unlock, FF-NX-00 | WP-06 / M2 / P5A §31; P3B §17 | **Partly** | **Load-bearing:** (1) §17 moves `fforest-market::{woodflow,contracts}` → `fforest-woodflow` (`plan:4326–4327`, `4566`), while the atlas and the §31.5 K2 row keep `contracts` in `fforest-market` (`plan:10033`, `10056`). "M2 moves the modules" does not choose, and the choice sets downstream import paths (`LAG/INCOMPAT`). (2) If `FixedOutletPrice` moves, `MillOutlet` in `market::market` embeds it (`plan:4996–4997`) while it embeds `ProductSpec`. That makes a market → woodflow → market cycle, and no K2 order between the two is pinned (`LAYER/DAG`). |
| **BD-231** env kernel F-1…F-9 | WP-07 / M1 / P4 §27.5 | **Yes-with-gaps** | KA-8 mean −49.5 (`plan:8176–8178`); 606 exit 3 and 612 Ineligible (`plan:8353`, `8359`). **Local:** the leak refusal code is unnamed (601 or 608), and no access-class or channel type exists in §27.4 (`plan:7889–7890`) (`CODE/TYPE`). |
| **BD-275** `SequentialPit` monitor | WP-08 / M1 / P2 §10.6 | **Yes-with-gaps** | **The grader reproduced every number from the plan text:** e = 26.53 at unit 24 and 103.45 at unit 32; median delays 49/28/65 blocks; 0/4,000 null alarms at m_b = 12; E[4(u−½)²] = 1/3. **Local:** the delay sentence sits inside the CUSUM clause (`plan:1580–1582`), and read as CUSUM it gives 6/3/228 and 45/4,000; `UpdateUnit`'s owner `BD-285` is not an ancestor (`LAG/DAG`). |
| **BD-280** author segments, 229/221 | WP-08 / M1 / P2 §10.8 | **Yes-with-gaps** | `ForecasterIdentity` → `SegmentKey.procedure` (`plan:1462–1465`, `1541–1546`); INV-FCST-5 (`plan:1623`); 229/221 (`plan:13987`, `13995`). **Local:** the `pooling_rule` digest content and the "execution manifest" have no schema. |
| **BD-299** WP-08 exit | WP-08 / M1 / P2 §10.9 | **Yes-with-gaps** | Every named gate has an ancestor builder (`BD-272`, `291`, `287`, `283`, `288`). **Local:** the GATE-LIVE-01 field lists differ across `BD-288`, §10.9 and `BD-436` (`plan:12493`, `1747–1748`, `12678`); "every WP-08 bead close" includes descendants `BD-292–295` (`DW`). |
| **BD-302** milestone-locked verb allowlist, 322/323 | WP-09 / M1 / P4 §29.3; P5A §31.3 | **Partly** | **Load-bearing:** the `done_when` needs "the registered dispatcher gives 322/2 … on a locked verb without publishing it". Future verbs are "absent from the build" (`plan:9478`), and a `verbs.toml` row above `verb_milestone_ceiling` fails (`plan:10172`), so no artifact supplies the locked names. Meanwhile "unknown verb/flag returns 110" (`plan:9402`) against "an absent verb at run time is P4 322" (`plan:10194`). Builders diverge between a hidden name table and sending every unknown name to 322 (`CODE/INCOMPAT`). |
| **BD-368** obligation automaton | WP-11 / M2 / P3C §23.4 | **Yes-with-gaps** | The transition table, states and idempotence are specified (`plan:6510–6536`); epochs use S0 `(UnitId, u64)` (`plan:8787`, `8796`); **R5's `BD-368`/`BD-395` cycle is gone.** **Local:** no bead owns the S1 `CELL-OBL` compare-and-swap writer (`plan:6544`, `10067`); consumers `BD-396`/`BD-397` do not descend from it; "FMT-REQSET-1 transitions" misnames the format (`plan:13809`) (`LAYER/DAG/LAG`). Miss bounds 0.0798/0.0206 re-derived. |
| **BD-392** action_classes, signature_acts, sod_policy | WP-12 / M2 / P4 §28.5–§28.9 | **Yes-with-gaps** | Typed schemas: FMT-ACLASS-1 (`plan:8807–8810`), FMT-SIGACT-1 (`plan:8811–8813`) and `sod_policy.toml` `[[rule]]` (`plan:8932–8941`). **Local (borderline):** no FS-1 `intent_schema` body exists at M2 (`plan:8749`). Every consumer descends from `BD-392`, so no other interface changes. Codes 318/307 come from non-ancestor `BD-391` (`TYPE/DAG`). |
| **BD-400** label, use and release axes | WP-12 / M2 / P4 §28.11 | **Partly** | **Load-bearing:** (1) "Read requires label ≤ clearance" (`plan:8991–8992`), and walls refuse 301/302/303 with `--clearance` (`plan:9084`, `9127`), but no clearance type exists. `Mandate`/`SubjectScope` carry no tier, wall or NDA scope (`plan:8757–8767`) (`TYPE`). (2) G-COI-ALLOC's "registered rule" (`plan:9031`, `8866`) has no App. H.1 registry (0 hits in `plan:13709–13758`), and `BD-396` and `BD-400` implement it with no DAG relation (`INCOMPAT/TYPE`). (3) 252/265/266 are V-ingest content scans (`plan:10855`, `10867–10868`); the K0 predicate from `Label` flags alone must be invented (`DW/LAYER`). |
| **BD-483** GATE-CARB-02 | WP-15 / M3 / P3C §22.4, §22.9 | **Yes-with-gaps** | χ²₀.₀₅,₄₉ = 33.9303 → factor 1.2017224; N = 625 and 903; P(χ²₆₂₄ ≤ 624) = 0.5075 ≈ 0.508. All match `plan:6220–6227`. **Local:** which case and C to freeze (`plan:6220`); the "registered budget" has no owner (OPEN-CARB-5) (`DW/THR`). The per-case pass rule is defined (`plan:6227`). |
| **BD-620** partner and data-rights register (R6 bead) | WP-19 / M0 / P7_lead §40.8; PH H.1 | **Partly** | **Load-bearing:** the pass predicate "requesting an eligibility its terms do not grant → exit 8" has no machine-readable grant. `terms` is a SHA-256 (`plan:12008`), and the row holds only the *requested* booleans (`plan:12015–12017`). `worlds` (`plan:12011`) bounds at most RealAction, because RealSourceData applies in research and read-only Shadow (`plan:8692`) (`TYPE/DW`). **Local:** OPEN-PARTNER-1 has no OPEN row (owner, default). |

**Gap kinds across the 11 failing fresh beads (0 `No`, 11 `Partly`):**

| Kind | Failing fresh beads | Count (of 11) |
|---|---|---:|
| `TYPE` or `INCOMPAT` | `BD-046, 081, 116, 166, 169, 197, 210, 302, 400, 620` | **10** |
| `DW` | `BD-177, 197, 400, 620` | 4 |
| `DAG` | `BD-081, 197, 210` | 3 |
| `LAYER` | `BD-166, 210, 400` | 3 |
| `LAG` | `BD-081, 177, 210` | 3 |
| `THR` | `BD-177, 197` | 2 |
| `EXT` | `BD-169` | 1 |
| `CODE` | `BD-302` | 1 |

R5 had `DAG` in 13 and `LAYER` in 7 of its 17 failing fresh beads. In R7 they appear in 3 each, and none of those is
a crate, verb, registry-presence or field-embedding defect.

---

## 6. ADR justification

### 6.1 Fresh ADRs (seed `20261201`, 12 ADRs)

| ADR | Section, line | Grade | *Why* (verified) | Rejected (each with its own reason?) | Changed since R5? |
|---|---|---|---|---|---|
| **ADR-ACCT-10** | P3C §25.3, `plan:6959–6964` | **Pass** | 2 sentences. A dry run applies FA's posting laws and aborts, so nothing commits that FA has not planned. Once commit may have started, only a verified `plan_committed` or a positive lookup settles it. There is no evidence anchor; the reasoning is FA's own protocol. | 2/2: one direct `fa post` (timeout leaves no plan); blind commit replay (bypasses current authority). | — |
| **ADR-CLAIM-04** | P2 §7.3, `plan:557–562` | **Pass** | 2 sentences with anchor E023. A model's probabilities cover only admitted cases, and one mandatory typed term is checkable at the guard (G-UU, 490). | 2/2: free-text caveat (uncheckable); several optional terms (a consumer picks the most flattering). | — |
| **ADR-GROW-01** | P3A §14.3, `plan:2739–2749` | **Pass** | 2 sentences. Cruise, harvester, scorch and bucking act per stem, and authority in ledger plus spec regenerates every projection bit-for-bit (INV-GROW-1). | 2/2: 30 m pixel (TreeMap is valid only in aggregate, E255); class tables (lose grade thresholds and stem-level assimilation). | — |
| **ADR-GYM-14** | P4 §27.3, `plan:7745–7749` | **Pass** | 2 sentences. FVS keywords let agents fake yield (PX-06) and an unbounded lift extrapolates (PX-05); sealer-held parameters and a gated surrogate keep growth honest. | 2/2: keywords as actions (edits physics under test); unvalidated surrogate (reopens out-of-domain extrapolation). | — |
| **ADR-MILL-07** | P3B §18.8, `plan:4976–4979` | **Pass** | 2 sentences with E237. Below-market internal transfers make the mill look profitable while the forest underearns, and both values show the gap §25.3 class 3 flags. | 1/1: reported-only books (omit the foregone sale, hide an uneconomic mill). | — |
| **ADR-MONEY-02** | P2 §8.3, `plan:885–889` | **Pass** | 2 sentences with numbers. The rate dominates value: NPV −$126.95m at $2,000/ac, which matches §20.3's −$126.952m at a $200m ask over 100,000 ac (`plan:5435`; X3:137). A claim makes the source auditable and checks its basis (117). | 1/1: configured constant rate (hides a dominant driver, unchecked for basis). | — |
| **ADR-REG-04** | P3A §15.3, `plan:3710–3721` | **Partial** *(regressed)* | 1 sentence of 10 words: "FIA reflects observed management mixtures, not identified treatment effects (X-B2-7)". The body cites supporting evidence (Haywood et al. 2003, `plan:3714`), but the *Why* is one single-reason sentence. | **0/4 have a reason:** "silent zero; FVS plantation dummy; naive multiplication of uncalibrated cards; agent-set Elicited cards" (`plan:3721`). | **Yes.** In `plan_after_R5.md` the *Why* was 2 sentences ("a silent zero is a claim, and an agent-set band can let the agent choose how its policy is scored"), and all 3 rejections had reasons. The R6–R7 rewrite dropped them. |
| **ADR-RISK-08** | P3C §21.3, `plan:5833–5837` | **Pass** | 2 sentences with anchors (report:199; B6 §3.7). Retention is unavoidable and no free premium data exist, so a declared scenario reproduces the trade-off without inventing a price. | 2/2: fitted premium model (nothing to fit); loss fully transferred (hides the retained part). | — |
| **ADR-SCOPE-03** | P5A §31.3, `plan:9988–9991` | **Partial** | 1 compound sentence with two anchored reasons: the owner's quote (`BUDGET-AMEND-017-fmine-cli.md:34`), and 17 standing amendments (E059/E061/E064). | **1/2:** per-crate LOC amendments has a reason (churn without an interface test). **"LOC ceilings (B1 SCOPE-3)"** is a bare history label. The mildest Partial: the ADR negates LOC ceilings, so its *Why* is the implicit reason. R5 graded the same pattern Partial (`ADR-FSIM-01`). | No; R5's regex missed it. |
| **ADR-SUB-01** | P5A §30.3, `plan:9618–9620` | **Partial** | 1 compound sentence with one reason: three asupersync versions on three toolchains make a one-runtime-id closure the checkable unit. | **0/1 with its own reason:** "mining's one graph, 0.6.2 patched to git `a5d23e8` (H-B1-A; C003, C004; its lock, lifts and `deny.toml` stay Pattern)". These are labels plus a scope note; the reason is only implicit in the *Why*. | No (pre-existing). |
| **ADR-SUB-09** | P5A §30.3, `plan:9651–9656` | **Pass** | 2 sentences with `LICENSE:34–39`. The rider's "use" covers harnesses; its application is a legal reading, so the default is the most conservative. | 3/3: blocking M0 (no release needs it); SPDX-only (frankenscipy says MIT over a rider); by name only (contents drift). | — |
| **ADR-WOOD-07** | P3B §17.8, `plan:4545–4548` | **Pass** | 2 sentences. Stand optima are jointly optimal only when no shared row binds; the §16 checker proves that or names the row. | 1/1: early joint MILP (exceeds the wedge budget, no in-process certifying solver, X3). | — |

### 6.2 Whole-plan ADR screen

Scripts `$BUILD_SSD/tmp/probe7/scripts/adr_screen.py` and `adr_screen2.py` compare `plan_after_R5.md` with the
frozen plan. Outputs are in `adr_screen.txt` and `adr_screen2.txt`. The population is 239 register rows; 231 are
active, and the 222 bullet-form ADRs were screened.
- **Missing *Why* or *Rejected*:** 0 among active ADRs. The only hit is `ADR-SUB-05`, a retired alias (`plan:9635`).
- ***Why* under 15 words:** `ADR-REG-04` has 10 words and `ADR-LEDGER-05` has 14 (`plan:1969`, "repeated sessions can run one
  evaluated procedure, and a single session can change procedure").
- **Churn:** 56 ADR bullets changed since R5 and 5 are new (`ADR-AUTH-12`, `ADR-LEDGER-06`, `ADR-MONEY-03`, `ADR-SCOPE-05`,
  `ADR-SUB-11`). 11 *Why*s shrank by 30% or more.
- **NEW in R6–R7: rejected alternatives rewritten as bare noun phrases.** Each case below was confirmed by reading
  the R5 and R7 text side by side. **12 ADRs lost reason clauses that R5 had, and their *Why* does not restore them:**
  - `ADR-REG-03` (`plan:3699`): "bare point T*; 1D-only sensitivity certificates; canceling independent terms with equal
    numbers". R5 had "which hides that T* moves with the table".
  - `ADR-REG-04` (`plan:3710`), above.
  - `ADR-REG-05` (`plan:3722`): R5's first item had "which double-count a thin's volume".
  - `ADR-GROW-02` (`plan:2750`): "FVS as the engine (H-B2-A)"; R5 had "one model that cannot vary that flux".
  - `ADR-GROW-03` (`plan:2765`): "sampling stands independently of r"; R5 had "which drops the common mode".
  - `ADR-GROW-05` (`plan:2783`): "duplicate simulator code".
  - `ADR-SCHED-06` (`plan:4053`): "unweighted invented probabilities; 1D-only perturbation checks".
  - `ADR-MILL-04` (`plan:4964`): "Board-foot yields (173)"; R5 had "cannot close mass".
  - `ADR-VAL-07` (`plan:5583`): "Blended returns"; R5 had "hide which gains came from cash".
  - `ADR-FCST-06` (`plan:1341`): "pruning on hindcasts (X1 A6); fixed mismatch counts".
  - `ADR-TIME-01` (`plan:870`): "`chrono`/`time` persistence (ADR-LEDGER-03; E030)".
  - `ADR-LEDGER-05` (`plan:1969`): "pooling by display name or treating session identity as the evaluated policy version".
- **Borderline (5):** the *Why* carries the reason. `ADR-LB-01` (`plan:2296`), `ADR-RISK-05` (`plan:5805`),
  `ADR-RISK-06` (`plan:5815`), `ADR-OBL-02` (`plan:6421`), and `ADR-FIELD-04` (`plan:6647`). R5's "which invent
  a single-unit origin" is gone, but the R7 *Why* says single-unit and blended origins "obey different likelihoods".
- **Pre-existing bare labels:** `ADR-SCOPE-03` and `ADR-SUB-01` (graded above), plus screen-flagged `ADR-DATA-02`
  (`plan:10563`), `ADR-DATA-08` (`plan:10622`) and `ADR-SUB-04` (`plan:9630`).
- **R5 §6.2's bare-label rows are fixed.** `ADR-SUB-02` now reads "(fsci v0.5.1 resolves 0.7.0; C004)"
  (`plan:9624`). `ADR-LIFT-01/03` and `ADR-FSIM-02/06` now carry reasons.

---

## 7. DAG and type-checker results

### 7.1 Automated checkers (`$BUILD_SSD/tmp/probe7/verify_all.out`)

```
$ python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/probe7/verify     # exit 0
assemble --out: problems=0 | assemble --check: problems=0 | gen_registers: problems=0
check_xrefs: xref problems=0 (refs=0 ids=0 verbs=0 uncited=0)
r4_* (9), r5_* (3), r6_* (6), r6_lead_review, appendix_d: drift=0
check_types: types: defined=3078 used=2560 undefined=0 (in beads 0; in code 0)
gen_beads: exit 0; 602 beads, 1900 edges, 0 cycles; warnings 0
check_ancestry: ancestry: candidates=0 on 0 beads; ambiguous owners=0
check_edges: edges: candidates=0 (cite 0, ref 0, layer 0)
check_ownership: ownership: candidates=0 (crate 0, verb 0, registry 0, layer 0)
VERIFY: clean
```

`check_ownership` notes (`verify/ownership.md`):
- `fforest-fsim-worker` is exempt from `crate.layer` (it has its own workspace).
- `fforest-sealer` is exempt from `crate.contract` (it is a bin target).
- Five of the six allow rows applied. Each is a typed-prose schema citing its line, as LD7-3 permits.
- Layer coverage: 1,055 fenced items, of which 1,018 have a layer. The other 37 are not checked.

### 7.2 Orphans and milestone placement (own check)

Script `$BUILD_SSD/tmp/probe7/scripts/prep.py` writes `dag.json`, `ms.json` and `headings.tsv`. Results:
- §42 against `beads.tsv`: 602/602 exact.
- Beads with no dependents: `['BD-529']`.
- Beads under no closer: 0.
- First milestone: M0 182, M1 154, M2 153, M3 62, M4 51.

### 7.3 Hand semantic DAG and layer check

For each of the 47 sampled beads, every type, code, engine, registry and verb its `done_when` needs was checked
against `dag.json` ancestry (`q.py isanc`) and against first milestones. **23 of 47 beads** have a semantic edge
problem; R5 found 22 of 39. Four are load-bearing (marked **LB**); the rest are local.

| Bead | Missing, inverted or unowned edge | Kind | Should `check_ownership.py` have caught it? |
|---|---|---|---|
| **`BD-081`** LB | M1 `BD-230` builds `Quote`/FMT-RECEIPT-1/601–628, which M0 `BD-081` freezes (`plan:12429`); no DAG relation in either direction | Type owner at a later milestone | **No.** No rule checks the milestone or ancestry of a type's owner; `registry.owner` only confirms that FMT-RECEIPT-1 has some owner. |
| **`BD-197`** LB | M2 `BD-350`/`BD-351` (`RowCheckReceipt`, checker) needed by M1 G-SEP-1 (`plan:4727–4730`) | Type owner at a later milestone | **No.** Same gap. |
| **`BD-173`** LB | The FIA-pair likelihood operator (`plan:3147–3148`) is built by no bead (`BD-161`, `plan:12341`) | Unowned engine | **No.** Engines are not a rule subject. |
| **`BD-163`** LB | `BD-151` trait and `BD-154`/`BD-155` members must add the neutralisation hook, and neither is related to `BD-163` | One-sided interface | **No.** |
| `BD-166` | `FiaPairCorpus` crossing ingest → main is missing from INV-SUB-1 (`plan:9699–9707`) | Unlisted crossing (522) | **No.** `registry.*` checks only App. H rows, and the crossing has no FMT id. |
| `BD-046` | `BD-058` (P-8 codec) is not an ancestor; `BranchSpec` is M3 `BD-479` | Missing / later milestone (local) | No |
| `BD-196` | `market trade show` is registered by descendant `BD-199`; `OutletOffer` comes from descendant `BD-215` | Inverted verb registration | **Just outside `verb.late`.** That rule compares milestones only, and both beads are M1. |
| `BD-489` | `BD-805` (`field *` rows) depends on `BD-489` | **NEW (R7): inverted verb registration** | **Just outside `verb.late`** (both M3). |
| `BD-511` | `BD-806` (`acct *` rows) depends on `BD-511`; §631 kernels have no owner | **NEW (R7): inverted verb registration** / unowned kernel | **Just outside `verb.late`** (both M4). |
| `BD-516` | `BD-806` depends on `BD-516` | **NEW (R7): inverted verb registration** | **Just outside `verb.late`** (both M4). |
| `BD-015` | `BD-007` (xtask SHA-256) is not an ancestor | Missing (local) | No |
| `BD-080` | "Separation probe" is descendant `BD-083`'s | Inverted (local) | No |
| `BD-097` | Sibling `BD-096` classifies the same cells | Missing (local) | No |
| `BD-447` | `BD-800`, `BD-780`, `BD-210` are not ancestors | Missing (local) | No. `crate.*` holds for `fforest-hazard`. |
| `BD-302` | `BD-303` is not an ancestor; `BD-307` (`capabilities`) is a descendant | Missing / inverted (local) | No |
| `BD-210` | `BD-365` (schedule move) is unordered; market ↔ woodflow crate cycle risk | Same-layer order | **No.** `layer.field` sees only upward embedding. |
| `BD-275` | `UpdateUnit` owner `BD-285` is not an ancestor | Missing (local) | **No.** `layer.field` accepts any allowed reading of the split S1/K4 home. |
| `BD-395` | S1/E producer of `ReleaseFenceInput` is unowned; `BD-382`/`BD-368`/`BD-222` are not ancestors (adding them is cycle-free) | Unowned producer (local) | No |
| `BD-368` | S1 `CELL-OBL` writer is unowned; consumers `BD-396`/`BD-397` are not descendants; `BD-390` | Unowned producer (local) | No |
| `BD-392` | `BD-391` (318/307) is not an ancestor | Missing (local) | No |
| `BD-400` | `BD-392`, `BD-393`, `BD-395` are not ancestors; G-COI-ALLOC is built by both `BD-396` and `BD-400` | Missing / dual owner | **No.** G-COI-ALLOC has no App. H row for `registry.*` to see. |
| `BD-190` | No owner for the M1 `layers.toml` rows of `fforest-market::woodflow`/`::value` | Module layer row (local) | **No.** `crate.layer` checks crates only, not modules. |
| `BD-484` | S0 rights DTOs (`plan:6288`) have no M0–M2 owner | Unowned S0 DTO (local) | **No.** No rule checks S0 ownership by a WP-01 bead (R5 §9.1 item iv). |

**Conclusion on the checkers.** No defect in this probe falls inside the four rule families `check_ownership.py`
implements, so its clean exit is honest. Three classes sit just outside them:
- `verb.late` compares milestones, not DAG order. That lets a registration bead sit downstream of the kernel bead
  that runs the verb: `BD-196`, `BD-489`, `BD-511` and `BD-516`.
- `registry.*` sees only App. H rows. That misses undeclared crossings and registries: the `BD-166` corpus, the
  `BD-116` chain and the `BD-400` G-COI-ALLOC rule.
- `layer.field` trusts a trailing `// S0` tag. `RuleId` passes from inside a K2 block (`plan:3810`) with no WP-01
  owner.

Two items from R5 §9.1's enforcement list are still not implemented:
- (iv): every S0 type is owned by a WP-01 bead;
- a check that a type's owner bead is an ancestor in an allowed milestone (`BD-081`, `BD-197`).

### 7.4 R5 §7.4 population-wide ownership gaps, re-checked

| R5 gap | Status in R7 | Evidence |
|---|---|---|
| 1. `fforest-hazard`/`-obligations` unlocks and CONTRACT.md; `fforest-sealer` layer row | **Closed** | `BD-800`, `BD-801` (`plan:12612–12613`); `plan:10060` |
| 2. `verbs.toml` owners for `market`, `forecast`, `schedule`, `obligations`, `field`, `acct` | **Closed, but with a NEW ordering defect** | `BD-199`/`201` (M1), `BD-289` (M0)/`770` (M1), `BD-364` (M2), `BD-803` (M2), `BD-805` (M3), `BD-806` (M4). `BD-805`/`806` are downstream of their kernel beads (§7.3). |
| 3. S0 DTOs omitted from WP-01 | **Mostly closed** | Closed: `Untrusted` (`BD-030`), `MemberId`/`RatePathId` S0 ids (`plan:2143`, `2160`), `LandbaseId` (`plan:937`, `2348`), `PeriodId`/`PeriodKind` (`BD-031`, `plan:7043–7044`). Still open (local): `RuleId` (`plan:3810`) and the S0 rights DTOs (`plan:6288`). |
| 4. `CELL-OBL` | **Closed** | Cell 8 (`plan:1937–1939`; `BD-062`). The S1 writer has no owner (local, `BD-368`). |
| 5. §631(a)/(b) kernels | **Open** | KA-ACCT-3/4 are specified (`plan:7260–7265`), but only gate bead `BD-513` tests them and only `BD-509` mentions §631. |
| 6. `RxId` prescription payload | **Closed** | `FieldPrescription` (`plan:6691–6692`) |
| 7. M2 NBAC/MTBS capture | **Closed** | `BD-420`/`BD-422` capture, `BD-430` streams (`plan:11095`) |
| 8. QoE inputs | **Partly closed** | Need-side DTOs (`plan:7031–7040`); actual-spend and class 7/8 inputs still prose (`plan:6977–6988`) |

---

## 8. Steady state

### 8.1 Line churn (`steady_state.py`: `plan_after_R5.md` → frozen R7, prose without §42)

Output: `$BUILD_SSD/tmp/probe7/steady.md`.
- **Size:** 11,514 → 13,428 prose lines (+16.6%; 1,158 removed, 3,072 added). Prose bytes 1,017,734 → 1,203,385 B
  (+185,651 B, +18.2%). That is above R5's 1,040,000 B soft cap (`R5_RULES.md` LD-4) and the assembler's legacy
  1,000,000 B warning. §42 grew 303,897 → 377,336 B.
- **Overall line churn: 0.170** (R5: 0.068); worst section **0.648** (§2). Tool verdict: **`STRUCTURAL`**.
- **Sections at or above 0.15 by lines: 28 of 52; 3 at or above 0.40.** In order: §2 0.648, §5 0.460, App. F 0.404,
  §41 0.363, §7 0.296, §17 0.256, §34 0.254, §1 0.245, §33 0.244, §10 0.241, §19 0.236, §12 0.221, §18 0.220,
  §14 0.219, §40 0.203, §35 0.203, §21 0.199, §31 0.196, §8 0.191, §39 0.188, §28 0.186, §13 0.180, §36 0.170,
  §26 0.165, §24 0.162, §30 0.155, §25 0.153, §20 0.153.

### 8.2 Word churn (`word_churn.py`: `plan_after_R5.md` → frozen R7, prose without §42)

- Tool line: `word churn overall 0.117; worst 0.556`. The full table is in
  `$BUILD_SSD/tmp/probe7/word_churn_full.txt`.
- **Overall word churn: 0.117** (0.1167). 6,812 words removed and 29,771 added out of 313,475; the plan went from
  145,258 to 168,217 words (+15.8%). R5 was 0.038.
- **Every section at or above 0.15 by words (14 of 52; 2 at or above 0.40):**

| Section | Old words | New words | Removed | Added | Word churn | Line churn | Main driver |
|---|---:|---:|---:|---:|---:|---:|---|
| §5 Flagships and the wedge | 555 | 1,943 | 0 | 1,388 | **0.556** | 0.460 | new §5.3 expansion programs A–J (ADR-EXPAND-01) |
| §2 Program bets | 1,061 | 883 | 482 | 304 | **0.404** | 0.648 | bets rewritten (net shrink) |
| App. F Licensing | 522 | 734 | 51 | 263 | 0.250 | 0.404 | licence and confidentiality rows |
| §7 Claims and measurands | 2,821 | 3,562 | 378 | 1,119 | 0.235 | 0.296 | causal evidence, calibration, robustness |
| §12 Ledger, CAS, ids | 3,197 | 4,106 | 337 | 1,246 | 0.217 | 0.221 | typed ids, recovery |
| §40 Milestones | 1,960 | 2,933 | 0 | 973 | 0.199 | 0.203 | §40.8 partner and agreement clocks |
| §1 What solving means | 1,382 | 1,825 | 90 | 533 | 0.194 | 0.245 | evidence on the size of the prize |
| §41 Work packages | 1,167 | 1,565 | 50 | 448 | 0.182 | 0.363 | WP-17–WP-20 |
| §19 Markets | 2,611 | 3,109 | 257 | 755 | 0.177 | 0.236 | HHI and fringe, event clocks |
| §10 Forecast registry | 5,639 | 6,678 | 532 | 1,571 | 0.171 | 0.241 | slots, roster, baselines |
| §21 Risk | 3,539 | 4,277 | 266 | 1,004 | 0.162 | 0.199 | absence generator, occupancy |
| §35 Verification doctrine | 768 | 1,063 | 0 | 295 | 0.161 | 0.203 | additions |
| §17 Woodflow | 4,705 | 5,420 | 416 | 1,131 | 0.153 | 0.256 | dispatch scoring, contract wires |
| §8 Units, money, time | 3,414 | 3,976 | 276 | 838 | 0.151 | 0.191 | rule editions, money bounds |

Next highest by words: §28 0.148, §18 0.139, §14 0.137, §31 0.135, §13 0.131, §27 0.129, §33 0.126, App. H 0.123.
Additions outnumber removals 4.4 to 1, so this churn mostly measures R6's external-review growth, not rewriting.

---

## 9. Verdict (`R5_RULES.md` §4) and routing table

### 9.1 Exit-test application

| `R5_RULES.md` §4 criterion | Converged bar | Converging bar | R7 measured | Meets |
|---|---|---|---|---|
| Overall word churn vs the last probed plan (`plan_after_R5.md`, as the brief directs) | < 0.05 | 0.05–0.15 | **0.117** | Converging |
| Every-section word churn | every section < 0.15 | — | **14 sections ≥ 0.15** (2 ≥ 0.40) | Fails Converged |
| Fresh bead pass rate (Yes or Yes-with-gaps) | ≥ 80% | 60–80% | **9/20 = 45.0%** (95% Wilson 25.8%–65.8%) | **Fails Converged and Converging** |
| Fresh bead `No` count | 0 | — | **0** | Meets Converged |

**Band that holds, judged on the bead sample as the brief directs (churn reported): `Not converging`.** The fresh pass
rate of 45% is below the 60% floor of the converging band.

Two facts the owner should weigh with the band:
1. **Literal reading of §4.** §4 defines Converging as "word churn 0.05–0.15, *or* the sample passes at 60–80%".
   Read literally, churn of 0.117 alone satisfies it. R5 escaped the same reading only because its churn (0.038)
   was below 0.05. Under that reading, a round with more churn would grade better than one with less, so I apply the
   brief's instruction and the evident intent: the bead sample decides.
2. **Trajectory.** This is the first round whose fresh result moved materially:
   - fresh pass 12.5% (R4) → 15.0% (R5) → **45.0%** (R7);
   - fresh `No` 4 → 7 → **0**;
   - R5's failures, re-graded, pass at 74.1%.
   The upper CI bound (65.8%) reaches into the converging band, so with n = 20 a true rate of 60% cannot be excluded.

**Diagnosis: what keeps failing.**
- R7's structural sweep worked. Zero of the 11 failing fresh beads fail on a crate, verb, registry-presence or
  field-layer defect.
- The remaining failures are semantic, and each needs reading both ends of an interface, not keyword matching:
  1. seams where a repair added a requirement on one side only;
  2. contradictions between two sections;
  3. engines, formats and registries with no owner;
  4. types owned only at a later milestone;
  5. schemas that pass the checker but lack the field the predicate needs;
  6. gate workloads that are not pinned.
- The routing table below closes every load-bearing defect found. The R4→R5 lesson still applies: fixing only these
  rows would lift these beads, but not unprobed beads with the same patterns.
- **The two mechanisable patterns are worth a checker before another prose round:**
  - an owner-ancestry rule: every type, format or verb a `done_when` names is built by an ancestor no later than the
    bead's milestone (this catches `BD-081`, `BD-197`, `BD-196`, `BD-489`, `BD-511` and `BD-516`);
  - an INV-SUB-1 rule: every S0 DTO that an ingest bead writes and a main bead reads has a listed crossing format
    (this catches `BD-166`).

### 9.2 Routing table: load-bearing defects, ranked by beads blocked (of 602)

"Blocked" is the exact union of the seed beads and their transitive descendants in the frozen `beads.tsv`, computed
with `scripts/stats.py blocked`, the same method as R5 §9.2. Early beads block most of the DAG, because every
milestone closer descends from them. "New in R6–R7" marks defects introduced by R6–R7 text or beads.

| Rank | Part | Blocked | New in R6–R7? | `plan:N` | Defect (kind) | Fix | Direct bead(s) |
|---:|---|---:|---|---|---|---|---|
| 1 | **P2** | **515** | No | 638–641, 630–632, 712, 723–725, 760, 765 | `BD-046`: "calibration equal weakest input" (712) contradicts NL-4 "never inherited" (760), and `CalibrationFlag` has no order. `CausalEvidence` design fields are bare digests, so the 104 tests cannot be typed. NL-9's "registered transform" has no registry (`INCOMPAT/TYPE`). | State whether Contract claims are the NL-4 exception and define a `CalibrationFlag` meet. Type `assignment`/`interference`/`identification` (enum plus fields). Name the transform registry or drop "registered". | `BD-046`, `BD-045`, `BD-050` |
| 2 | **P5B** | **410** | **Yes** (R7 schema) | 10779–10799, 10790, 10843, 12267, 13389 | `BD-097`: FMT-DIALECT-1 has one `absence` list and no suppression tokens, so the `Redacted` vs `NotObservable` partition the fixture needs cannot be derived; `BD-096` decides the same cells independently (`TYPE/INCOMPAT`). | Add `suppressed = [...]` (read as Redacted) beside `absence` and make `BD-096` consume it. | `BD-097`, `BD-096` |
| 3 | **P2 + PH** | **391** | No | 1597, 11993, 12287, 12494 | `BD-116`/`BD-289`: the M0 bootstrap hash-chained file has no line schema, hash or link rule, info-set digest or witness-receipt format, no FMT id and no App. H.2 row, yet `BD-289` must import it byte-faithfully (`TYPE/INCOMPAT`). | Define `FMT-BOOTCHAIN-1` (FMT-FCST-2 line subset, BLAKE3 link, info-set digest, M0 witness receipt) in §10.7, add an H.2 row, and name it in both beads. | `BD-116`, `BD-289` |
| 4 | **P4** | **368** | No | 7824–7825, 7829, 7970, 12235, 12429 | `BD-081`: M0 bead freezes quote/receipt fixtures whose types (`Quote`, FMT-RECEIPT-1, 601–628) are built by unrelated M1 `BD-230`. `Quote` has no "issuer" field (`DAG/INCOMPAT/TYPE`). | Move the socket-protocol types to an M0 WP-02 bead that both depend on (or move the `BD-081` fixture freeze to M1 under `BD-230`). Add `issuer`/attestation to `Quote` or drop it from both beads. | `BD-081`, `BD-230`, `BD-245` |
| 5 | **P3A** | **317** | **Yes** (R6–R7 INV-GROW-10) | 2777–2778, 2974–2980, 3225–3228, 9832–9834 | `BD-163`: flux decomposition re-steps "with only α neutralized", but no trait, `WorldDraw` or `KernelCtl` field carries the override. Certification rule 4's "same-sign enclosure" has no K1 procedure (`TYPE/INCOMPAT/THR`). | Add `neutralize: Option<FluxAxis>` (or a null-member selection in `AxisSelection`) to `GrowthModel::step`/`WorldDraw` in `BD-151` and the members. Define the enclosure check (joint domain, endpoint and monotonicity rule). | `BD-163`, `BD-151`, `BD-154`, `BD-155` |
| 6 | **P4 + P5A** | **305** | No | 9402, 9478, 9523, 10172, 10194 | `BD-302`: 322 for a "locked verb" while future verbs are absent from the build; 110 for an unknown verb (9402) against 322 for an absent verb (10194). No artifact holds the locked names (`CODE/INCOMPAT`). | Pick one: a generated locked-name table from `verbs.toml` rows above the ceiling (names only) → 322, all other unknowns → 110. Fix the §31.9 523 row text to match. | `BD-302`, `BD-329`, `BD-004` |
| 7 | **P3A + P5A** | **297** | **Yes** (R7 measurand) + pre-existing | 2670, 2756, 3049–3060, 3457, 9699–9711, 10745–10750 | `BD-166`: S0 `FiaPairRow` has no condition id or proportion (HOLDOUT-01 is per plot-condition). `FiaPairTree` cannot hold ingrowth and lacks CR, slope, aspect and eco unit. `FiaPairCorpus`/`FiaHoldoutManifest` cross ingest → main in no INV-SUB-1 format (522) (`TYPE/INCOMPAT/LAYER`). | Add `cond_id`/`condprop` and an `Ingrowth` status with an optional `prev_dbh`, plus the FVS-SN covariates. Register `FMT-FIAPAIR-1` in INV-SUB-1 (P5A §30.5) and App. H.2. | `BD-166`, `BD-169`, `BD-173` |
| 8 | **P3A** | **296** | No | 3147–3148, 3460–3461, 12341 | `BD-173`: "the M1 family posterior" needs the FIA-pair population likelihood, which no bead builds; `BD-161`'s operator list omits it (`DAG/INCOMPAT`). Also: removals in "net change" (`DW`). | Add the FIA-pair operator to `BD-161` (or a new WP-05 bead) as an ancestor of `BD-173`; state the removal rule in §14.8. | `BD-173`, `BD-161` |
| 9 | **P3A** | **292** | No | 2680–2694, 2755–2756, 3122–3131 | `BD-169`: no variable re-selection criterion, and no M-FIA height or ingrowth form; `SITREE` is absent from the corpus (`EXT/INCOMPAT/TYPE`). | Pin the selection rule (e.g. county-blocked CV over a listed covariate set) and the height and ingrowth model families; add the site-tree input. | `BD-169`, `BD-166` |
| 10 | **P3C + P3B** | **290** | **Yes (R7 beads)** | 10194, 12515, 12760, 12800; `BD-199` row | Verb-registration beads downstream of the kernels that run the verbs: `BD-805` after `BD-489`; `BD-806` after `BD-511`/`515`/`516`; `BD-199` after `BD-196`. The generated CLI refuses unregistered verbs (322), so those kernels' e2e cannot run at close (`DAG`). | Invert the edges: each registration bead depends only on `BD-329` and its family's kernel types, and the kernel beads depend on it (LD7-2: "the bead that implements the family's first leaf"). | `BD-805`, `BD-806`, `BD-489`, `BD-511`, `BD-516`, `BD-196` |
| 11 | **P3A** | **289** | **Yes** (R6 FS-04) | 3416, 3425–3428 | `BD-168`: four "mandatory FS-04 probes" have no pass criterion, replicate count or DGP parameters; μ = 0 is impossible under the lognormal latent (`DW/THR/INCOMPAT`). | Give each probe a DGP (with a zero-mass or hurdle latent for μ = 0), replicate count and pass rule, or mark them diagnostic outside PASS. | `BD-168` |
| 12 | **P3A** | **288** | No | 3156–3159, 3487–3493, 3631–3632 | `BD-177`: probe 1's world noise is not stated (P = 0.961 implies σ ≈ 0.092). The `done_when` requires probe-3 recovery that OPEN-GROW-15's default excludes (`THR/DW/LAG`). | State σ (and the case count) in §14.8; align `BD-177` with OPEN-GROW-15's refusal-only default (or close OPEN-GROW-15 with a recovery tolerance). | `BD-177` |
| 13 | **P3B + P3A** | **281** | No | 4191–4195, 4545–4547, 4711, 4727–4730, 12570–12571 | `BD-197`: M1 G-SEP-1 needs the M2 `RowCheckReceipt`/checker (`BD-350`/`351`, not ancestors). `unmatched_volume`/`stranded_lots` are undefined (`DAG/DW/THR`). | Either scope `BD-197` to `not_certified` only at M1 (moving "tight-but-feasible passes" to `BD-354`), or hoist a minimal fixed-price row checker to M1. Define both outputs. | `BD-197`, `BD-351`, `BD-354` |
| 14 | **P7_lead + PH** | **213** | **Yes** (R6 bead) | 8692, 12001–12020, 13755 | `BD-620`: `partners.toml` has no machine-readable grant, so "requests an eligibility its terms do not grant" is uncheckable. OPEN-PARTNER-1 has no OPEN row (`TYPE/DW`). | Add `granted = [RealEligibility…]` (owner-ratified from the terms) and test requested ⊆ granted; add the OPEN-PARTNER-1 row with owner and default. | `BD-620`, `BD-621`, `BD-634` |
| 15 | **P4 + PH** | **84** | No | 8757–8767, 8866, 8991–8994, 9031, 9084, 10855, 13709–13758 | `BD-400`: no clearance type for "label ≤ clearance"; G-COI-ALLOC's "registered rule" has no registry and two unrelated implementers (`BD-396`, `BD-400`); the K0 predicate for 252/265/266 is unstated (`TYPE/INCOMPAT/DW/LAYER`). | Define `Clearance` (tier, wall, tenant, NDA set; ≤ rule) and its carrier (mandate or session); add an `allocation_rules.toml` H.1 row owned by one bead; give `Label` the statutory markers V-ingest sets. | `BD-400`, `BD-396` |
| 16 | **P3B + P5A** | **67** | No (R5 noted it as local for `BD-211`) | 4326–4327, 4566, 4996–4997, 10033, 10056 | `BD-210`: §17 moves `contracts` to `fforest-woodflow`; the §31.4 atlas and §31.5 keep it. A moved `FixedOutletPrice` creates a market ↔ woodflow cycle (`LAG/INCOMPAT/LAYER`). | Decide the `contracts` home in §31.4 and sync §17; pin the K2 order `market < woodflow` and keep `FixedOutletPrice` in `market` (or move `MillOutlet`). | `BD-210`, `BD-211`, `BD-350` |
| 17 | **P3A** | **37** | No | 2609–2611 | `BD-470`: the BET-LB-1 FS-2 trial has no workload, event driver or amendment-counting rule (`DW/THR`). | Pin the simulated horizon, harvest and event generator, and the batching rule for what counts as one amendment. | `BD-470` |
| 18 | **P3C** | **33** | No (R5 carryover) | 2351, 6247–6248, 6305–6306, 9853–9854 | `BD-484`: `check_bundle` has no atom resolver while `FootprintRef.atoms` is a digest and K2 has no I/O (`TYPE/INCOMPAT`). | Pass resolved atoms (`&BTreeMap<Digest32, Vec<(CellId, u16)>>` or a K0 `LandbaseView`) into `check_bundle`, as R5 §9.2 row 23 proposed. | `BD-484`, `BD-481` |
| 19 | **P3C** | **8** | **Yes** (R6–R7 class 5) + pre-existing | 6977–6991, 7549, 7552–7553 | `BD-516`: class 5's `Diagnostic`/`PolicyBreach` "per rule" has no rule field; Indeterminate "never a flag" against `classes` "empty = clear"; actual-spend, acquisition-attribution and spot-earnings inputs are prose (`THR/DW/TYPE/INCOMPAT/EXT`). | Add the class 5 severity to the QoePack `[[rule_edition]]`; give Indeterminate its own slot in `QoeCheckReport`; type the class 4/7/8/9 inputs. | `BD-516`, `BD-518`, `BD-700` |
| 20 | **P3A, P2, P3B (+P3C, P5A)** | **0** | **Yes** (R6 rewrites) | §6.2 list | Rejected alternatives of 12 ADRs lost their reason clauses (P3A 7, P2 3, P3B 2); 5 more are borderline (P3A 1, P3C 4). `ADR-REG-04`'s *Why* shrank to 10 words. P5A keeps 2 pre-existing labels (`ADR-SCOPE-03`, `ADR-SUB-01`). | Restore one short reason per rejection; R5's text is in `plan_after_R5.md`. | — |
| — | **All parts** | **0** | **Yes** | assembler output | Prose 1,203,385 B, +18.2% over R5 and above the 1,040,000 B soft cap | Pay for growth from duplication (several beads restate gate predicates, e.g. `BD-237`/`BD-081`, `BD-215`/`BD-196`, `BD-354`/`BD-197`, `BD-479`/`BD-483`). | — |

**Rows by part file** (the 11 parts named in the brief):

| Part | Rows | Notes |
|---|---|---|
| `P01_lead` | — | No failing-bead defect routed. |
| `P2` | 1, 3, 20 | |
| `P3A` | 5, 7, 8, 9, 11, 12, 17, 20; §16 side of 13 | The heaviest load: 7 of 11 failing fresh or regression P3A-area beads. |
| `P3B` | 10 (`BD-199`), 13, 16, 20 | |
| `P3C` | 10 (`BD-805`/`806`), 18, 19, 20 (borderline only) | Plus the §631 kernel owner for `BD-513` (§7.4). |
| `P4` | 4, 6, 15 | |
| `P5A` | 6 (§31.9 row), 7 (INV-SUB-1), 16 (atlas) | Plus pre-existing ADR labels. |
| `P5B` | 2 | |
| `P6_lead` | — | No failing-bead defect routed. The §36 register matches the beads checked. |
| `P7_lead` | 14 | Plus the §40.8 month-0 clock lag for `BD-430` (local, `plan:11996`). |
| `PH_appendixH_lead` | 3 (H.2 bootstrap chain), 7 (H.2 crossing format), 14 (H.1 partners grants), 15 (H.1 allocation rules) | |

### 9.3 Defect classes: new against persisting

**New in R6–R7:**
1. **Inverted verb registration** (rank 10). R7's LD7-2 sweep added registration beads (`BD-805`, `BD-806`) that
   depend on the kernel beads whose `done_when` runs the verbs. `check_ownership`'s `verb.late` is
   milestone-granular, so it cannot see this.
2. **ADR rejection reasons stripped in R6 rewrites** (rank 20). R5's whole-plan screen had cleared everything except
   6 P5A labels; R7 has 12 new cases in P3A/P2/P3B, plus 5 borderline.
3. **One-sided seams made by R6–R7 repairs** (ranks 2, 5, 7, 11, 19). This is R5_RULES §5 class (1) recurring, with
   new instances: a repair added a consumer requirement without updating its producer type.
   - plot-condition measurand vs `FiaPairRow`;
   - INV-GROW-10 neutralisation vs `GrowthModel::step`;
   - FMT-DIALECT-1 `absence` vs the `Redacted` fixture;
   - QoE class 5 "per rule" vs `[[rule_edition]]`;
   - FS-04 probes with no criteria.
4. **Schemas that pass `registry.schema` but lack the field the `done_when` tests** (ranks 2, 14). This became
   visible once R7 made every registry carry a schema: `partners.toml` has no grants and FMT-DIALECT-1 has no
   suppression list.
5. **Plan size over cap** (+18.2% prose bytes).

**Persisting from R5's classes, reduced in count:**
- Types, verbs or engines owned only at a later milestone, or by no bead (R5 class 3/5; ranks 4, 8, 13, 18; §631).
- Section-to-section contradictions (ranks 1, 6, 12, 16).
- Unpinned gate workloads and predicates (R5 class 5; ranks 11, 12, 17).
- Formats and registries with no FMT id or App. H row (R5 class 2; ranks 3, 7, 15).

---

## Method and reproducibility

- **Scripts** are in `$BUILD_SSD/tmp/probe7/scripts/`, all run with `python3 -I`:
  - `sample.py`: the uniform draw (seed `20261201`).
  - `prep.py`: exact transitive ancestor and descendant maps (`dag.json`), first milestones (`ms.json`), the §42 line
    index and the heading index.
  - `q.py`: the shared read-only query helper (bead, ancestors, sections, definitions, grep) used by every grader.
  - `adr_screen.py` and `adr_screen2.py`: the whole-plan ADR screens against `plan_after_R5.md`.
  - `word_churn_full.py`: per-section word counts.
  - `stats.py`: Wilson intervals and blocked-bead unions. It reproduces R5's 3/20 → 0.052–0.360.
- **Frozen outputs and timestamps (local):**

  | Output | Time |
  |---|---|
  | `plan.md`, `beads.tsv` | 21:17:01–02 |
  | `verify_all.out` (with `verify/`) | 21:19:49 |
  | `steady.md`, `word_churn.txt` | 21:20 |
  | `sample_out.txt` | 21:21:23 |
  | `suspicions.md` | 21:22:15, before any sampled section or ADR body was read |
  | `adr_screen*.txt`, `word_churn_full.txt` | 21:26–21:27 |
  | grader files `grading/A.md`–`F.md` | 21:39–21:46 |
- **Grading:**
  - Bead grading was split across six read-only graders, briefed in `grading/BRIEF.md` with the verdict scale, the
    independence rules and the `check_ownership` rule list.
  - Regression beads went to the grader covering their domain, with R5's findings; fresh beads were graded from
    scratch.
  - I graded the 12 ADRs myself.
  - I re-checked every load-bearing defect behind each `Partly` verdict against the frozen plan at the lines cited
    above, including the refutation greps. Examples: no `issuer` in `Quote` (`plan:7824–7825`), no FIA-pair
    operator in `BD-161` (`plan:12341`), no grants in `partners.toml` (`plan:12004–12020`), and both ends of the
    322/110 conflict (`plan:9402`, `10194`).
  - I also re-checked the closure evidence behind each verdict change from R5's `No`, and the inverted
    verb-registration edges in `dag.json`.
  - Local gaps reported by graders were spot-checked, not all re-verified.
  - The pre-registered `mill outlet show` suspicion was refuted (`plan:5088`) and is not counted as a defect.
