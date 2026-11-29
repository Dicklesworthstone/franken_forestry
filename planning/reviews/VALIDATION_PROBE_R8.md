# Validation probe R8: self-containment, dependency graph, justification, steady state

This is a read-only, independent validation probe of the FrankenForestry plan after round 8. It repeats the
validation loop with the method, verdict scales and report structure of `planning/reviews/VALIDATION_PROBE_R7.md`
and applies the exit test of `planning/reviews/R5_RULES.md` §4, as `planning/reviews/MO/R8_VALIDATION_PROBE.md`
directs. `planning/reviews/R8_RULES.md` §1 says what round 8 targeted: the 20 routed rows of R7 §9.2 and the 7
`verb.order` candidates.

- No plan, part, bead, tool or checker file was edited. One disclosure carries over from R7:
  `assemble_plan.py` and `verify_all.py` regenerate `planning/beads/beads.tsv` from the bead sources by design. The
  file was byte-identical before and after (sha256 `3ec63ac4…d7b753` both times).
- **One deviation, scratch only.** Grader G5 created a stray scratch file inside
  `$BUILD_SSD/tmp/probe8/grading/` and then deleted it. That breaks the brief's "never delete any file" rule
  at scratch level. No project file and no other grader's output was touched, and `G5.md` is intact.
- Before the verdicts were recorded, nobody in this probe read `planning/reviews/R6_register_*.md`,
  `R7_lane_*.md`, `R7_probe_*.md`, `R8_lane_*.md`, `R6_AGREEMENT.md` or `planning/STATE.md`. That covers me and the
  seven graders, whose brief also barred the `patches_R*`/`beads_R*` bead files, `lead_patches.tsv` and
  `planning/repro/`. A grep of all seven grader files for those names finds no citation.
- Scratch scripts and frozen outputs live in `$BUILD_SSD/tmp/probe8/`.

**Inputs (frozen at 2026-11-28 22:51:45 local).**
- `$BUILD_SSD/tmp/probe8/plan.md` was assembled with `python3 -I planning/tools/assemble_plan.py --out …`.
  - Size: 14,396 lines and 1,608,675 bytes in total. Prose without §42 is 13,631 lines (steady_state.py's count) and
    1,224,194 bytes. §42 (`plan:12323–13088`) is 384,482 bytes.
  - **sha256 `ffa1936cde09a77febd84fd525f9fc3e318513d5c9ee5493b0ebeb7567f6dcb9`, identical to
    `planning/snapshots/plan_after_R8.md`.** `verify_all.py`'s own assembly (`verify/plan.md`) has the same hash.
  - Every `plan:N` below refers to this frozen copy.
- `$BUILD_SSD/tmp/probe8/beads.tsv` holds **607 beads**, up from 602 in R7. The five new ids are
  `BD-840` (offline bundle verify), `BD-845` (schedule verb rows), `BD-846` (FIA-pair likelihood), `BD-860` (§631
  kernels) and `BD-865` (M0 sealer socket wire).
  - §42 matches `beads.tsv` one to one (0 id differences).
  - First milestone: M0 184, M1 155, M2 154, M3 62, M4 52.
- Also read: `planning/PLAN_SPINE.md`, `planning/reviews/R5_RULES.md` §4, `planning/reviews/R8_RULES.md` (§1 and the
  §3 lead decisions D1–D6, treated as intent to verify, not evidence), `VALIDATION_PROBE_R7.md` (header, §1–§9) and
  the sample lists of R2–R5, `planning/beads/README.md`, and `planning/tools/check_ownership.py` (header and rules).

**Verdict scale (unchanged from R2–R7).**

| Verdict | Meaning |
|---|---|
| **No** | A fresh agent must ask a human, invent a core algorithm or type, or hits a build or layer break. |
| **Partly** | The core is specified, but at least one load-bearing piece must be invented, and two agents would diverge. A load-bearing piece is a cross-bead wire format or type, an output-changing algorithm step, or the `done_when`'s pass predicate. |
| **Yes-with-gaps** | Buildable and provable from the plan. The remaining holes are local: a code to rename, a missing dependency edge, a unit label, a rounding rule. A builder settles them without changing another bead's interface or the tested outcome. |
| **Yes** | No gap found that changes what is built. |

"Pass" means **Yes** or **Yes-with-gaps**. **ADR scale (`R3_RULES` §1.3):**
- **Pass:** a real *Why* of 2–4 sentences (or one compound sentence carrying two or more independent reasons,
  noted), and every rejected alternative has its own reason.
- **Partial:** a real *Why*, but a code- or label-only rejection, a rejection whose reason lives only in the *Why*,
  or one thin clause.
- **Fail:** no *Why*, or a pointer-only *Why*.

**Gap tags:** `EXT` external-only algorithm or artifact; `TYPE` undefined or mismatched type or schema; `DW`
non-outcome or broken `done_when`; `CODE` missing or wrong refusal code; `THR` missing or wrong threshold; `LAYER`
layer, capability or closure break; `LAG` bead/plan drift; `INCOMPAT` two agents would build incompatible things;
`DAG` missing, circular, inverted or layer-breaking dependency edge.

**Defect class (brief step 7).** *Section-level (S):* a contradiction between plan sections, an engine, format or
data source with no owner, or a wrong milestone or layer. *Bead-local (B):* a missing pinned value, field or test
detail that the bead's own elaboration could add. I also mark **B\*** where a defect is bead-scoped but the plan
holds no text the elaboration could take it from.

---

## 1. Summary

### 1.1 Bead verdicts

| Set | No | Partly | Yes-with-gaps | Yes | Pass rate (95% Wilson CI) |
|---|---:|---:|---:|---:|---|
| (a) Regression: the 18 beads R7 did not pass | 0 | 8 | 10 | 0 | **10/18 = 55.6%** (0.337–0.754). R7 gave all 18 `Partly`. R7 fresh failures: 7/11; R7 regression `Partly`: 3/7. |
| (b) Fresh random sample (seed `20261208`, 20 beads) | **3** | 10 | 7 | 0 | **7/20 = 35.0%** (0.181–0.567). R7 was 9/20 = 45.0% (0.258–0.658) with 0 `No`; R5 was 3/20. |
| All 38 sampled | 3 | 18 | 17 | 0 | **17/38 = 44.7%** (0.301–0.603). R7 was 29/47 = 61.7%. |

The three `No` beads are `BD-214`, `BD-639` and `BD-691`. One verdict is my override of a grader: G7 graded `BD-638`
`No`. I record `Partly`, because App. D.9 defines EVSI for any signal (`plan:13477–13479`), so the exact budgeted
optimum is derivable by enumeration over measurement sets, while the set-valued problem type and the fixtures must
still be invented (§5). Under G7's reading the fresh `No` count is 4; the pass rate and the band do not change.

### 1.2 ADR verdicts

| Set | Fail | Partial | Pass | Pass rate (95% Wilson CI) |
|---|---:|---:|---:|---|
| Fresh random sample (seed `20261208`, 12 ADRs) | 0 | 2 | 10 | **10/12 = 83.3%** (0.552–0.953); R7 was 9/12 |
| R7's three Partials, re-graded | 0 | 1 | 2 | `ADR-REG-04` Pass, `ADR-SCOPE-03` Pass, `ADR-SUB-01` Partial (its *Why* still carries one reason) |
| Whole-plan screen (231 active ADRs; 222 bullet-form screened) | — | — | — | 0 missing *Why* or *Rejected*; 0 *Why* under 15 words (R7: 2). **All 12 ADRs R7 found stripped now give one reason per rejection**, as do the 5 borderline and 4 pre-existing label cases (§6.3). |

### 1.3 Automated checkers and hand DAG

| Check | Result |
|---|---|
| `verify_all.py --out-dir …/probe8/verify` | **`VERIFY: clean`**, exit 0. assemble `problems=0`; gen_registers `problems=0`; check_xrefs `problems=0`; 21 repro scripts `drift=0`. |
| `check_types` | `defined=3117 used=2599 undefined=0` |
| `gen_beads` | exit 0; 607 beads; 1,937 edges; 0 cycles; 0 warnings |
| `check_ancestry` / `check_edges` | `candidates=0`; `ambiguous owners=0` / `candidates=0` |
| **`check_ownership`** | **`candidates=0 (crate 0, verb 0, registry 0, layer 0)`, including the new `verb.order` rule.** Five allow rows applied; 37 of 1,078 fenced items carry no layer and are not checked. |
| R7's 7 `verb.order` inversions | **All fixed** in the DAG: `BD-805` → `BD-489`; `BD-806` → `BD-511`/`515`/`516`; `BD-196` registers its own verb; `BD-845` → `BD-361`/`364`; `BD-222` → `BD-404`; `BD-070` → `BD-067` (§7.4). |
| Orphans and milestone placement (own check) | 0 orphans; only `BD-529` has no dependents; every bead sits under a milestone closer |
| Hand semantic DAG and interface check (38 beads) | **28 of 38** sampled beads have a missing, inverted or unowned-producer edge (§7.3). **12 are load-bearing.** None falls inside a rule `check_ownership.py` checks; three sit just outside a rule (§7.3). |

### 1.4 Main findings

1. **Round 8 did what R8_RULES asked, on both ends.**
   - Every load-bearing R7 defect on the 18 regression beads is closed or narrowed to a smaller seam, with the new
     text cited in §4.
   - Each lead decision produced a passing bead. D1 → `BD-302`, D2 → `BD-210`, D3 → `BD-166` and D4 → `BD-197` are
     all `Yes-with-gaps`. D5 removed every R7 registration inversion. D6 restored the reasons on all 12 stripped ADRs
     and on `ADR-REG-04`'s *Why*.
   - `verify_all` is clean with `verb.order` at 0. The plan has stopped moving: word churn **0.015**, no section at
     or above 0.15.
2. **The sample still fails, and the fresh rate did not rise.** Fresh pass is **7/20 = 35%** with **3 `No`**,
   against R7's 45% with 0 `No`. The two rates are statistically indistinguishable (Fisher two-sided p = 0.75;
   pooled R7+R8 16/40 = 40.0%, 0.263–0.554). But a true rate of 60% would give 7 or fewer passes only 2.1% of the
   time, so the sample is well below the converging bar. Context, not an adjustment: the draw took 3 of the 17 WP-20
   research beads in the frame (expected 0.65; P(≥3) = 0.023). Without them the fresh rate is 7/17 = 41.2%
   (0.216–0.640), still below 60%.
3. **What fails is section-level, and much of it is new text or newly exposed text.**
   - **40 load-bearing defects** sit in the 21 failing beads. **34 are section-level**, 6 bead-scoped (§9.2), and of
     those 6, only 1 (`BD-474`'s z0 rule) can be fixed from text already in the plan.
   - **Repairs that opened the next seam (5 of the 8 regression failures).** The cited text is new in R8 (checked
     against `plan_after_R7.md`):
     - `BD-168`: probe 1 now routes through `HurdleCensoredEiv`, an estimator with no likelihood and no owner
       (`plan:3491`, `3143`).
     - `BD-116`: FMT-BOOTCHAIN-1 is defined, but its payload "uses the FMT-FCST-2 `ForecastRecord` keys and
       encodings" (`plan:1630`), which have no byte-level text, and whose codec bead `BD-277` is a descendant.
     - `BD-163`: `StepOverride` can neutralise an axis but cannot scale mortality or shift accretion, which the
       `ContrastFlip` margins need (`plan:3031–3032`, `2832–2833`, `3080`).
     - `BD-400`: FMT-ALLOCRULE-1 judges "a TIMO fund allocation" that has no type, and binds it into a `Release` that
       has no slot for it (`plan:9131–9133`, `9005–9006`, `8928–8937`).
     - `BD-470`: the new "one source record, one amendment" rule rests on an unselected `RefineFace`-or-envelope
       choice and an undefined LCMS raster record (`plan:2478–2480`, `2649–2652`).
   - **Pre-existing text, exposed once the R7 seam closed (the other 3):** the sealer's "request key" (`BD-081`,
     `plan:8118`); M-FIA's covariates per sub-model (`BD-169`, `plan:2735–2741`); and the family posterior's 80%
     interval (`BD-173`, `plan:3531–3533`).
   - **Fresh failures sit on cross-part seams that no routed row touched:**
     - two sections describe one interface differently: `BD-082` (§12.6 sealed replay against §27.7's four-call
       socket), `BD-502` (two FA commits), `BD-474` (bead row against ADR-LIFT-02), `BD-623` (§40.2 M0 against an M2
       bead) and `BD-157` (an M0 K1 gate timing an M1 K2 bucker);
     - an engine, data source or format with no owner: `BD-113` (the kill fallback), `BD-214` (10-K realizations),
       `BD-260` (challenge laws, foil, and a freeze bead downstream of the run), `BD-422` (ledger record and witness)
       and `BD-467` (the worker parity channel);
     - WP-20 program beads specified by one §5.3 table sentence: `BD-638`, `BD-639` and `BD-691`.
4. **Checkers.** No load-bearing defect falls inside a `check_ownership` rule. Three local or load-bearing defects
   sit just outside one, and each is mechanisable (§7.3):
   - a done_when that names a descendant bead as a producer (`BD-627` → `BD-623`);
   - `layer.field` accepting a split home that is illegal at the consumer's milestone (`BD-691`'s `crew_cap`);
   - `verb.order` missing bare root names (`BD-302`'s `capabilities`).
5. **Steady state and `R5_RULES.md` §4 band.**
   - Line churn against `plan_after_R7.md` is 0.038 (`STEADY`), word churn 0.015, with 0 of 52 sections at or above
     0.15. The churn half of the converged bar is met.
   - Prose is 1,224,194 B, **17.7% over the 1,040,000 B cap**. It grew 20,766 B in R8; every lane stayed under its
     +4 KB budget, but no part shrank.
   - On the bead sample, **`Not converging`**: 35% fresh pass and 3 `No`, below the 60% floor. The literal "or" of
     §4 does not rescue it this time, because the churn sits below the converging band rather than inside it (§9.1).
   - What keeps failing: closing the sampled rows works, but each fresh draw finds new section-level seams at about
     the same rate (11 failing fresh beads in R7, 13 in R8). Of the 40 load-bearing defects, 34 need plan text, so
     bead-elaboration lanes alone would have to invent them.

---

## 2. Pre-registered suspicions and hit rate

Written to `$BUILD_SSD/tmp/probe8/suspicions.md` at **2026-11-28 22:53:17**. That was after the sample
was drawn (22:52:34) and before any sampled bead's plan sections or any sampled ADR body was read. Basis: the sampled
`beads.tsv` rows, `VALIDATION_PROBE_R7.md`, `PLAN_SPINE.md`, `beads/README.md`, `R8_RULES.md` and the line churn in
`steady.md`.

| Set | Predicted to fail | Actually failed | Hits | Misses (failed, not predicted) | False alarms |
|---|---|---|---|---|---|
| (a) Regression beads (18) | `BD-163`, `169`, `173`, `516` | `BD-081`, `116`, `163`, `168`, `169`, `173`, `400`, `470` | 3/4 | `BD-081`, `116`, `168`, `400`, `470` | `BD-516` |
| (b) Fresh beads (20) | `BD-085`, `214`, `260`, `406`, `474`, `638`, `639`, `691` | `BD-082`, `113`, `157`, `214`, `260`, `422`, `467`, `474`, `502`, `623`, `638`, `639`, `691` | **6/8** | `BD-082`, `113`, `157`, `422`, `467`, `502`, `623` | `BD-085`, `406` |
| (c) Fresh ADRs (12) | `ADR-CARB-09`, `ADR-FCST-07` | `ADR-AUTH-01`, `ADR-AUTH-09` | 0/2 | `ADR-AUTH-01`, `ADR-AUTH-09` | `ADR-CARB-09`, `ADR-FCST-07` |
| (d) R7 Partial ADRs (3) | none (`REG-04` Pass; `SCOPE-03`, `SUB-01` Pass if relabelled, and both were) | `ADR-SUB-01` | 0/0 | `ADR-SUB-01` | — |

- **Precision:** 9/14 = 64.3% of predicted failures failed (fresh beads 6/8 = 75.0%).
- **Recall:** 9/24 = 37.5% of actual failures were predicted (fresh beads 6/13 = 46.2%).
- **Per-item accuracy:** regression beads 12/18, fresh beads 11/20, fresh ADRs 8/12, R7 ADRs 2/3; overall
  33/53 = **62.3%** (R7: 74.6%).
- I predicted 12/20 fresh passes; the actual was 7/20.

**Lessons.**
- Some hits were right for a neighbouring reason:
  - `BD-260`: I suspected the BD-260 → BD-293 hand-off was inverted. It is not (`BD-260` is an ancestor of
    `BD-293`), but the freeze bead `BD-292` is a descendant of `BD-260`.
  - `BD-474`: I suspected the Raupach member. It is cited and implementable; the failure is the z0 rule and the
    windthrow model.
  - `BD-691`: I suspected missing field types. `FuelTreatmentSpec` is typed; the failure is ownership, layer and the
    §21.5 coupling.
- I predicted that the 14 regression beads with a routed row and a named fix would pass. The 5 misses are the beads
  whose repair added a new requirement without a lead decision behind it. Every bead backed by a lead decision
  (D1–D4) passed.
- All 7 fresh misses are beads on a cross-part seam, which I had rated safe because the bead row looked specific:
  - `BD-082`: §12 against §27;
  - `BD-113`: §30 against §36/§37;
  - `BD-157`: §14 against §17;
  - `BD-422`: §33 against §12/§30.5;
  - `BD-467`: §32 against §30.5;
  - `BD-502`: §25 against §34;
  - `BD-623`: §40 against §41.
- **False alarms.** `BD-085` and `BD-406` have thin `done_when`s, but the plan supplies the rest: the toy world
  crosses no bead boundary, and §28.16 holds the goldens.
- **ADR misses.** The two failing fresh ADRs are unchanged since R7 and share the §28 style "Rejected: X, or Y",
  whose reasons live only in the *Why*. My suspicion was aimed at recently rewritten ADRs, which are clean.

---

## 3. Sampling script and output

Run as `python3 -I $BUILD_SSD/tmp/probe8/scripts/sample.py $BUILD_SSD/tmp/probe8/beads.tsv` from
the repo root at 2026-11-28 22:52:34. As in R5 and R7, the ADR population comes from
`gen_registers.collect("planning/plan_parts")`, minus alias and retired rows. Excluded:
- every bead sampled in R2 (12), R3 (16), R4 (16), R5 (20 fresh) and R7 (20 fresh), 84 in all. The 18-bead
  regression set is a subset of these;
- every ADR sampled in R2 (8), R3 (12), R4 (12), R5 (12) and R7 (12), 56 in all.

The R2–R5 lists are copied from `VALIDATION_PROBE_R5.md` §3, as R7 did. The R7 lists are copied from
`VALIDATION_PROBE_R7.md:217–218`.

```python
R7_BEADS = ["BD-046", "BD-081", "BD-102", "BD-116", "BD-166", "BD-169", "BD-177", "BD-196", "BD-197", "BD-210",
            "BD-231", "BD-275", "BD-280", "BD-299", "BD-302", "BD-368", "BD-392", "BD-400", "BD-483", "BD-620"]
R7_ADRS = ["ADR-ACCT-10", "ADR-CLAIM-04", "ADR-GROW-01", "ADR-GYM-14", "ADR-MILL-07", "ADR-MONEY-02",
           "ADR-REG-04", "ADR-RISK-08", "ADR-SCOPE-03", "ADR-SUB-01", "ADR-SUB-09", "ADR-WOOD-07"]
REG8 = ["BD-046", "BD-081", "BD-116", "BD-166", "BD-169", "BD-177", "BD-197", "BD-210", "BD-302", "BD-400",
        "BD-620", "BD-097", "BD-163", "BD-168", "BD-173", "BD-470", "BD-484", "BD-516"]
# R2/R3/R4/R5 lists exactly as in VALIDATION_PROBE_R5.md §3
bex = set(R2_BEADS) | set(R3_BEADS) | set(R4_BEADS) | set(R5_BEADS) | set(R7_BEADS) | set(REG8)
aex = set(R2_ADRS) | set(R3_ADRS) | set(R4_ADRS) | set(R5_ADRS) | set(R7_ADRS)
rng = random.Random(20261208)
bs = sorted(rng.sample([b for b in beads if b not in bex], 20))
as_ = sorted(rng.sample([a for a in adrs if a not in aex], 12))
```

```
gen_registers problems: 0
ADR register rows: 239; unique: 239; alias/retired excluded: 8 ['ADR-FA-01', 'ADR-FA-02', 'ADR-FA-03', 'ADR-FA-04', 'ADR-FIELD-01', 'ADR-GYM-10', 'ADR-SUB-05', 'ADR-SURF-07']
bead population: 607 - 84 excluded = 523; of which >= BD-600: 90; excluded not found: []
ADR population: 231 - 56 excluded = 175; excluded not found: []
fresh beads: BD-039 BD-070 BD-082 BD-085 BD-113 BD-144 BD-157 BD-214 BD-260 BD-293 BD-339 BD-406 BD-422 BD-467 BD-474 BD-502 BD-623 BD-638 BD-639 BD-691
fresh ADRs: ADR-AUTH-01 ADR-AUTH-09 ADR-CARB-09 ADR-DEC-01 ADR-DEC-06 ADR-DEC-07 ADR-DET-02 ADR-FCST-07 ADR-GYM-02 ADR-GYM-08 ADR-SURF-02 ADR-WOOD-02
fresh beads >= BD-600: ['BD-623', 'BD-638', 'BD-639', 'BD-691']
```

The frame included the 90 R6–R8 beads still unsampled, 17% of the frame; four were drawn. The fresh sample's first
milestones are M0 6, M1 3, M2 6, M3 1, M4 4.

---

## 4. Regression table (R7 verdict against R8 verdict)

### 4.1 Beads (18)

Each bead's R7 defects were taken from its R7 §5 or §4 row and §9.2 routing row and checked one by one.
"S"/"B" marks the defect class (§9.2).

| Bead | Owner | R7 | **R8** | R7 gaps now closed (evidence) | Remaining or new defects (kind; class) |
|---|---|---|---|---|---|
| **BD-046** `MeasurandFamily`, NL-9, FMT-CAUSAL-1 | WP-01 / M0 / P2 §7.4–§7.5 | Partly | **Yes-with-gaps** | A defined **calibration meet** as "NL-4's one exception", with an absorbing order (`plan:719–725`); NL-4 now reads "only Contract inherits (§7.4)" (`plan:775`). `Assignment`, `AssignUnit`, `Interference`, `Identification` are typed enums (`plan:631–639`), and the 104 conditions are stated on them (`plan:735–739`). NL-9 cites "a §7.4 family transform (113)" with four listed transforms (`plan:719–721`, `780`). `BD-058` is a direct dependency. | **Local:** `Identification::Adjustment{overlap: Digest32}` names an artifact with no schema, so "outside `overlap` refuses 104" cannot be evaluated (`TYPE`; S, `plan:638`, `737–738`). Also B: `SealedWorld` construction has no refusal code (`plan:800`); `BD-044` encodes `Claim.family` before `BD-046` introduces the type (`plan:592`, `12391`); `BranchRef` derive-key domain (`plan:2225`). |
| **BD-081** sealer socket protocol | WP-02 / M0 / P4 §27.7 | Partly | **Partly** | New M0 `BD-865` (an ancestor) owns `Quote`, `ConfirmationRequest`, `Receipt` and FMT-CREQ-1/RECEIPT-1/TRANSCRIPT-1 (`plan:7999–8001`, `12455`); `BD-230` consumes it "unchanged" (`plan:12632`). "The store is the issuer" (`plan:8122`). QuoteId is `derive_key("FMT-CREQ-1/quote")` (`plan:8121–8122`). Frames are u32le-length-prefixed (`plan:8104–8107`). | **Load-bearing:** the "request key" decides 625 against 627, but is never defined: §27.7 says "look up the authenticated request key first" (`plan:8118–8119`), `ConfirmationRequest` has no key field (`plan:7935–7938`), and the verbs.toml `idempotency` rule is a placeholder (`plan:9468`). Keyed by (principal, campaign, index), a used quote at a new index is 627; keyed by QuoteId it is 625 (`TYPE/INCOMPAT`; S). **Local (B):** no call discriminant or refusal reply frame; ledger beads for the durable store are not ancestors; 613 is a toy rule at M0; no M0 campaign verb. |
| **BD-116** week-2 bootstrap registrar | WP-03 / M0 / P2 §10.7 | Partly | **Partly** (narrower) | FMT-BOOTCHAIN-1 is defined: LF-ended P-8 `BootLine{seq,prev,body}`, `derive_key("FMT-BOOTCHAIN-1/line")`, the seq/prev rules, the info-set digest and `BootReceipt` (`plan:1627–1646`), an H.2 row (`plan:13995`), and both beads name it (`plan:12489`, `12697`). The F-pivot and ρ̂ are stated (`plan:1736–1739`) and re-derive. | **Load-bearing (new in R8 text):** a `Forecast` line's `record` "uses the FMT-FCST-2 `ForecastRecord` keys and encodings" (`plan:1630`, `1643`). FMT-FCST-2 is only "the same immutable-body encoding as FMT-FCST-1" (`plan:1561`), FMT-FCST-1 has no encoding text, its codec bead `BD-277` is a descendant (`plan:12685`), and `Ratio` appears in two forms (`plan:681` vs `8064`). The week-2 writer, outside Cargo, must invent the JSON forms of nested types and enum tags (`TYPE/INCOMPAT`; S). **Local:** the `GitReceive` token format is undefined here and in FMT-WITNESS-1 (S, `plan:1634`, `2051–2052`); B: baseline digest → `ForecastId` mapping (`plan:1631` vs `1454`); no FMT-SNAP-1 records at week 2; F-pivot N/A for TTPT/PPI. |
| **BD-166** FIADB → `FiaPairCorpus` | WP-05 / M0 / P3A §14.1, §14.4 | Partly | **Yes-with-gaps** | D3 carried on both ends: `FiaPairRow.conds: Vec<FiaPairCond>` with `cond_id`, `condprop`, `trtcd` (`plan:3111–3114`); `prev_dbh: Option`, `FiaTreeStatus::Ingrowth`, CR, slope, aspect, eco unit (`plan:3110–3126`); FMT-FIAPAIR-1 at `plan:3104–3105`, the INV-SUB-1 row (`plan:9871`), H.2 (`plan:14001`), the `pair_corpora` slot (`plan:10924`). | **Local (S):** `FiaPairCorpus` has no edition field although 258 refuses an edition mismatch on it (`plan:3107–3108`, `11050`); no subplot id for FVS-SN's point PBAL (`plan:2920`); `EcoUnitCode` has two definitions (`plan:2392`, `10878`); consumers `BD-167`/`BD-169` block held-out lineage with no lineage key in the DTO (`plan:3103`, `12549`, `12551`). B: `condition_ba` visit; `evalids` type tag. |
| **BD-169** M-FIA member | WP-05 / M1 / P3A §14.1, §14.3 | Partly | **Partly** (narrowed) | Forward selection over 12 listed terms by county-blocked 5-fold CV NLL with the one-SE rule (`plan:2735–2738`); Wykoff height (`plan:2738–2739`); Poisson ingrowth with offset (`plan:2739–2741`); `FiaPairCond.site_trees` (`plan:3114–3115`). | **Load-bearing:** the selection names one path, then specifies three sub-models. Mortality covariates are never given (`plan:2806`); tree-level terms cannot enter a plot-condition ingrowth model; height's "b0 linear in the selected terms" cannot be fit on site trees, which carry species, dbh, ht, age only (`plan:3115`). These change HOLDOUT-01 and SKILL-01 predictions (`plan:3527–3529`) (`INCOMPAT`; S). **Local:** lineage key (S, shared with `BD-166`); B: ln(REMPER) offset in the bead against ln(`at_risk_y`) in §14.1 (`plan:12551`, `2727–2728`); `PopEvalHash` vs `Sha256`; no `GrowthModel`/`PartialCycleLaw` test; OOF inflation sits in `BD-172`. |
| **BD-177** GATE-GROW-RECON-01 | WP-05 / M1 / P3A §14.8 | Partly | **Yes-with-gaps** | σ = 0.0918 and 40 stands stated (`plan:3556–3557`, `12559`); probe 3's recovery half is "logged outside PASS" under OPEN-GROW-15's default (`plan:3562–3563`, `3698–3699`). P re-derives. | **Local:** probe 2 plants a growth bias, but the §14.4 equations carry only β_c and β_conv (`plan:3222–3224`); the 704 outcome is fixed by `plan:8096` (`TYPE`; S). B: the world generator `BD-235` is a descendant, so a fixture from `BD-161`'s spec is used; "±3%" scale (ratio scale gives P = 0.944); what varies across "10/10". |
| **BD-197** T-Outlet fixed prices | WP-06 / M1 / P3B §17.7, §18.1 | Partly | **Yes-with-gaps** | D4 on both ends: `BD-197` covers only `not_certified` (`plan:12589`); `BD-354` owns the moved tight-but-feasible pass (`plan:12777`); INV-SCHED-7, G-SEP-1 and ADR-WOOD-07 agree (`plan:4262–4264`, `4818–4822`, `4630`). `unmatched_volume` and `stranded_lots` are defined with the greedy fill (`plan:4547–4559`). | **Local (B):** `DegradeRule` clock day (`plan:4555`); feed-band test assertion (`plan:4549`, `4913–4915`); curtailment denominator when `Curtailed`/`Idle` (`plan:4550`, `5092–5093`); the `as_known_at` filter lives in unrelated `BD-199`. |
| **BD-210** M2 woodflow/value unlock | WP-06 / M2 / P5A §31; P3B §17 | Partly | **Yes-with-gaps** | D2 in all four places (`plan:4396–4398`, `4649–4650`, `10205`, `10228`); `FixedOutletPrice` in `market::contracts` (`plan:4697`); `BD-005` pins `market < woodflow` with a planted 524 (`plan:12343`). A grep of 37 woodflow type names in the contracts, mill and market blocks finds 0 hits. | **Local:** the FF-NX-00 stack row still confines fnx to `fforest-market::woodflow`, which no longer exists at M2 (`plan:9895` vs `10205`) (`LAG`; S); `LotId` and seven ids commented "S0" inside the contracts block, absent from the §12.4 table (`plan:4651–4654`) (S). B: `BD-365` unordered (R7 carry-over). |
| **BD-302** locked-verb allowlist, 322/323 | WP-09 / M1 / P4 §29.4; P5A §31.9 | Partly | **Yes-with-gaps** | D1 throughout: the §29.4 names-only table (`plan:9496–9499`), §29.7 (`plan:9565`), INV-SURF-8 (`plan:9641`), §28.14 (`plan:9259`), FMT-ALLOW-1 (`plan:10344`), the §31.9 523 row (`plan:10367`) and `BD-004` (`plan:12342`). `BD-303` is now an ancestor. | **Local:** §17.9 calls `woodflow quote|reserve` locked names before M2, but under D5 `BD-217` registers them at M3, so they hit 110 at M1/M2 (`plan:4802` vs `12609`) (`LAG`; S). B: the `capabilities` fix row comes from descendant `BD-307` (`plan:12724`). |
| **BD-400** label, use, release axes; G-COI-ALLOC | WP-12 / M2 / P4 §28.11 | Partly | **Partly** (3 → 1) | `Clearance {tier, tenants, funds, walls, ndas, basket_sides}` carried as `Mandate.clearance` (`plan:9128–9129`, `8898`), with ≤ and 301/302/303 (`plan:9136–9140`). FMT-ALLOCRULE-1 has one owner, `BD-400` (`plan:12837`), and an H.2 row (`plan:14042`); `BD-396` consumes it (`plan:12833`). The K0 marker predicate is stated (`plan:9143–9145`). | **Load-bearing (new in R8 text):** G-COI-ALLOC judges "a TIMO fund allocation" that has no type or unit, and the pro-rata remainder needs an integer unit that is never named (`plan:9131–9133`, `9188–9192`). §28.7 binds "the allocation into the release", but `Release`/`ReleaseFenceInput` have no such field (`plan:9005–9006`, `8928–8937`) (`TYPE/INCOMPAT`; S). **Local:** no ledger cell or signing path for FMT-ALLOCRULE-1 editions (S); B: the marker → code map is implicit; rotation state has no home. |
| **BD-620** partner and data-rights register | WP-19 / M0 / §40.8, §39.2, App. H.1 | Partly | **Yes-with-gaps** | `granted = []` (`plan:12217`), with exit 8 when a `real_*` flag's kind is not granted (`plan:12196–12197`); OPEN-PARTNER-1 has a §39.2 row with owner, due date and default (`plan:11903`). | **Local:** the H.1 row cites §40.1 and omits `granted`, `requested`, `lead_time_days`, `ratified` (`plan:13960`), and GATE-REG-01 wants the literal owner section (528) (S); `worlds` cannot express the research slice for consumer `BD-621` (`plan:12210`, `8831`, `8879–8880`) (S). B: the "missing one" list; whether `granted` binds an unratified row. |
| **BD-097** `ImportQuarantineRegion`, FMT-DIALECT-1 | WP-03 / M0 / P5B §33.4 | Partly | **Yes-with-gaps** | `suppressed = ["*"]` beside `absence` (`plan:10977–10978`); the classification rule (`plan:10951–10953`); fixture rows (`plan:11032–11033`); `BD-096` consumes and never re-decides (`plan:10953–10954`, `12469`); `Untrusted<String>` (`plan:10981`). | **Local (S):** P-8 has no rule for enums with payloads (`plan:9931–9939`, `11706`); the 260 trigger text and its M0-absent fix_cmd (`plan:11052`, `6860`); §24 per-row quarantine against §33.4 whole-publication refusal (`plan:6817`, `10949–10951`); `Untrusted<Text>` persists elsewhere (`plan:9220`, `6748`). B: the over-cap outcome; two PII sources; the qty cell grammar; tokens beyond qty cells; the `BD-090` row omits the quarantine types. |
| **BD-163** `RegimeContrast` certification | WP-05 / M1 / P3A §14.3–§14.5 | Partly | **Partly** | `StepOverride { neutralize, response_at }` on `GrowthModel::step` (`plan:3031–3036`), tested in `BD-151`/`154`/`155`, all now ancestors (`plan:12533–12537`). Rule 4's enclosure procedure is given (`plan:2827–2832`), and its three KATs check out. | **Load-bearing (new seam in R8 text):** ADR-GROW-04 asks for flip margins on "mortality multiplier k\*, response band and climate class" (`plan:2832–2833`), `FlipAxis` is `{MortalityScale, ResponseEdge, AccretionShift}` (`plan:3080`), and `StepOverride` can neither scale mortality nor shift accretion (`plan:3031–3032`). The only bisection rule lives in K2 `BD-184`, which consumes `ContrastFlip` (`plan:3876`) (`TYPE/INCOMPAT`; S). **Local:** `RuleId` still defined only in a K2 block as "// S0" (`plan:3881`) (S); B: `MortalityCapture` metric; response-card application vs `StepOverride` untested; Climate/M-FIA members not ancestors; two unstated predicates. |
| **BD-168** GATE-GROW-RECOVER-01 | WP-05 / M0 / P3A §14.8 | Partly | **Partly** | The four FS-04 probes now have 100 replicates, DGPs and predicates (`plan:3490–3496`); μ = 0 uses a hurdle point mass (`plan:3491`). | **Load-bearing (new in R8 text):** probe 1's predicate runs `HurdleCensoredEiv` (`plan:3491–3492`), which is a field-less enum variant (`plan:3143`) and an "or" in prose (`plan:2723`), with no likelihood. `BD-167` builds only `LatentEndpointEiv` and `PositiveOnlyFoil` (`plan:12549`) (`EXT/INCOMPAT/DW`; S). **Local (B):** the "0.994 each, 0.982 joint" note covers the wrong tests (`plan:3498–3499`); the foil-mean reading; probe 3's endpoint and order; a testpit-only foil under `cargo test`; "month 3" against "month 2". |
| **BD-173** GATE-GROW-HOLDOUT-01 | WP-05 / M1 / P3A §14.8 | Partly | **Partly** | New `BD-846` builds the FIA-pair likelihood and is a direct dependency (`plan:12574`, `2742–2745`); condition keys exist (`plan:3111–3114`); removals are excluded and counted (`plan:3524–3525`). | **Load-bearing:** PASS needs "the M1 family posterior" to reach 80% coverage in [0.72, 0.88] (`plan:3531–3533`), but the plan gives only weights w_m (`plan:2742–2744`). It never says how the mixture forms an 80% interval (over the 64 world draws or analytically), whether members enter inflated, or what spread the deterministic M-FVS-SN lift carries (`DW/INCOMPAT`; S). **Local:** holdout window 1980–2024 against App. E's 1980–2025 (`plan:3523`, `13581`) (S); B: `BD-172` (inflation) is not an ancestor, and adding the edge is cycle-free; `T_cut`; `Unmatched` stems. |
| **BD-470** FS-2 Landbase, BET-LB-1 | WP-15 / M3 / P3A §13, §14 | Partly | **Partly** | The trial workload exists: a 30-year event replay per basket, with "one source record, at most one amendment, never batched" and rate and latency formulas (`plan:2648–2655`), repeated in `BD-146` (`plan:12523`). | **Load-bearing (new rule exposes an old choice):** §13.4 lets a split face become `RefineFace` *or* `ConservativeEnvelope` with no selection rule (`plan:2478–2480`); always choosing the envelope makes every event an append, with rate ≈ 0. "One source record" is undefined for the 30 m LCMS raster (`plan:2326`, `13561`) (`DW/INCOMPAT`; S). **Local:** `BD-543` and `BD-470` both compile FMT-LB-1 (`plan:12960`, `12930`) (S); B: no KILL-fired oracle recipe for FS-2 sources; recompile-time measurement; additive-v2 contents (R7 local, still open). |
| **BD-484** GATE-CARB-03 rights bundles | WP-15 / M3 / P3C §22.5–§22.9 | Partly | **Yes-with-gaps** | `check_bundle(bundle, resolved: &ResolvedFootprints, …)` (`plan:6407–6410`); the §22.8 handler resolves through K0 `LandbaseView` (`plan:6405–6406`, `6345–6347`); S0 DTOs built by M0 `BD-700` (`plan:6386`, `12409`); IID generator domain given (`plan:6459–6465`). | **Local:** `LandbaseView` has no footprint-atom lookup, and `BD-132` lists none (`plan:2467`, `12510`) (S). B: the mode for "conflicting instruments" (124 refuses only in `Enforce`); IID sizes; compatibility defaults. |
| **BD-516** nine QoE checks | WP-16 / M4 / P3C §25.3; §26.8 | Partly | **Yes-with-gaps** | Class 5 is decided by a typed predicate (`plan:7093–7096`, `7218–7223`); Indeterminate is "one non-refusing flag" (`plan:7104–7106`); the class 4/7/8/9 inputs are typed (`plan:7153–7169`); `BD-516` depends on `BD-806`. | **Local:** no producer for `MillSpreadSeries`, `EbitdaAttribution`, `SameAssetCohortRoic` (`plan:7153`) (S). B: the class 3 input sits outside the block (`plan:5129`); "$10/$15 clears" against §25.3's `Diagnostic` (`plan:7096–7099`); thresholds hard-coded (`plan:7083`, `7682–7683`). |

Every number these beads state re-derived exactly, including `BD-046`'s matched pairs, `BD-116`'s F-pivot, `BD-168`
and `BD-177`'s P values, and `BD-169`'s TPA constant.

### 4.2 R7's Partial ADRs (3)

| ADR | Line | R7 | **R8** | Evidence |
|---|---|---|---|---|
| **ADR-REG-04** | P3A §15.3, `plan:3778` | Partial (regressed) | **Pass** | *Why* is 2 sentences, 39 words, with X-B2-7 and Haywood et al. 2003: FIA reflects mixtures, not identified effects, so a band needs trials or named experts; a silent zero is a claim, and an agent-set band lets the agent choose how it is scored. **4/4 rejections reasoned:** silent zero ("that claim", referring to the *Why*); FVS dummy ("confounds origin with treatment"); naive multiplication ("misses measured interactions"); agent-set cards ("bypass named expert accountability"). |
| **ADR-SCOPE-03** | P5A §31.3, `plan:10159` | Partial | **Pass** | One compound sentence with two anchored reasons (the owner's quote at `BUDGET-AMEND-017-fmine-cli.md:34`; 17 standing amendments, E059/E061/E064). **2/2 reasoned:** "LOC ceilings (… they meter typing speed, not closure, X-B1-10)"; "per-crate LOC amendments (churn without an interface test)". |
| **ADR-SUB-01** | P5A §30.3, `plan:9782` | Partial | **Partial** (borderline) | The rejection now has its own reason: "(it forces one runtime on siblings that resolve 0.7.0 and 0.5.0; …)". The *Why* is still one sentence with one reason, 22 words: "the suite resolves asupersync 0.7.0, 0.6.2 and 0.5.0 on three toolchains, so the checkable unit is a closure with one runtime id." By the scale that is one thin clause. |

---

## 5. Fresh-sample table (seed `20261208`, 20 beads)

| Bead | WP / 1st MS / owner | Verdict | Defects (kind; class) and key verified evidence |
|---|---|---|---|
| **BD-039** ADR-MONEY-01 Money, RateClaim, FxClaim, RoundingRule | WP-01 / M0 / P2 §8.4, §8.6 | **Yes-with-gaps** | Fully typed, with codes 111/115/116/117/121 (`plan:14098–14107`). The KATs re-derive exactly from Fractions: 100,000¢ at 5% gives 23,138 / 18,129 / 5,354 / 760 / 97,590¢ (`plan:1088`); 21^29 needs 128 bits (`plan:908–909`). **Local (B):** pinned copy of FA `rounding_laws.toml` (`EXT`, `plan:1062`); `MoneyBasisId` encoding (`plan:1023`); 115 must name a field that `Money`'s digest cannot show (`plan:1154`); the `RuleEditionId` owner `BD-034` is not an ancestor. |
| **BD-070** §12.6 ledger, CAS, certificate, replay verb rows | WP-02 / M0 / P2 §12.6 | **Yes-with-gaps** | **D5 carried out:** every bead naming a registered `ledger` key descends from `BD-070` (`BD-067`, `840`, `082`, `269`, `314`, `342`, `419`, `496`); no ancestor runs its verbs; it does not depend on M1 `BD-329`. **Local (B):** the id-taking rows have no `id_discovery` command, which `BD-300` rejects at M1 (`plan:2262–2265`, `12717`); no M0 dispatcher for `e2e/ledger.sh`; output-schema ids. |
| **BD-082** CELL-GYM sealer-only; sealed replay | WP-02 / M0 / P2 §12.3; P4 §27.7 | **Partly** | CELL-GYM is cell 7, written only by the sealer (`plan:1975–1977`, `1999–2003`). **Load-bearing:** "the sealer returns only the result for sealed worlds" for `ledger replay` (`plan:2264`), but the agent reaches "only the commit, estimate, receipt and status socket endpoints" (`plan:8104–8107`), and `BD-865` freezes frames "for all four socket calls" (`plan:12455`). A builder must add a fifth call to a frozen M0 wire or invent a side path (`INCOMPAT/TYPE`; S). **Local (B):** the sealed toy world `BD-085` is a descendant; the sealed 219 redaction. |
| **BD-085** toy deterministic world and canaries | WP-02 / M0 / P4 §27.7 | **Yes-with-gaps** | Internals cross no bead boundary except receipts on `BD-865`'s wire and fixture bytes `BD-086` hashes itself (`plan:8572–8574`). **Local (B):** the toy dynamics; secret-dependent work so T17–T20 are not vacuous (`plan:8583–8587`); the canary absence oracle (`plan:8574–8582`); which replay is meant (`plan:7807`). |
| **BD-113** GATE-INT-FSQL-02 fsqlite vs sqlite3 parity | WP-03 / M0 / P5A §30.11 | **Partly** | **Load-bearing:** (1) KILL-SUB-FSQL's fallback, "pinned Oracle export to CSV/NDJSON, `Transferred`" (`plan:10119`), has no implementing bead (`beads.tsv` names the kill only in `BD-113`). §36.1 closes a required run on Fail only "with fired kill and verified fallback" (`plan:11732`), and this is an M0 exit gate (`plan:12028`) (`DW/DAG`; S). (2) "Declared columns … hashed/counted" (`plan:10108`) leaves the table scope (`sqlite_*`, GPKG R-tree shadow tables) and exact REAL extraction from an unlinked sqlite3 open, so Pass and KILL can both be reached on the same data (`INCOMPAT/THR`; B\*). **Local:** no bead owns the sqlite3 FF-ORA pin (`plan:9901`) (S); 553's trigger covers neither case (`plan:11066`, `14337`) (S); B: hash encoding bytes, the over-budget-but-under-2× gap, which GPKG. |
| **BD-144** GATE-GEO-03 producer parity | WP-04 / M2 / P3A §13.8 | **Yes-with-gaps** | The producer, oracle lane, comparison rows and KILL-GEO-1 wiring are traced on both ends (`plan:2427`, `12508`, `12516`, `12523`, `12764`). **Local:** §13.8 says "M1, grace to month 9", §40.3 says M2 (`plan:2628`, `12067–12068`) (`LAG`; S). B: the relative-difference denominator and stand-set rule; the oracle capture record (`BD-271` not an ancestor); which FS-1 basket. |
| **BD-157** GATE-GROW-COST-01a per-record kernel terms | WP-05 / M0 / P3A §14.8, §14.4 | **Partly** | The arithmetic is exact; c_rec, memory and slice are buildable. **Load-bearing:** c_buck ≤ 2.0 µs and `t_table = 975·200·(60·c_rec + 9·c_buck)` need the §17.4 bucking DP (`plan:3510–3511`, `2988–2989`), whose only builder is M1 K2 `BD-192` (`plan:12584`), unrelated to this M0 bead; a K1 test cannot import K2 (`plan:10227–10228`). KILL-GROW-COST is decided on these terms (`plan:3622–3626`) (`DAG/LAYER`; S). **Local:** the M1 kill evaluation has no M1 owner (`plan:11802`, `12560`) (S); B: "classes" undefined; slab rebuilds; `BD-446` not an ancestor. |
| **BD-214** KILL-WOOD-2 Southern logging-cost check | WP-06 / M2 / P3B §17.5, §17.13 | **No** | **Load-bearing:** (1) "product-mix-bridged" 10-K realizations are defined nowhere: no weights, no "delivered-only" selection, no haul netting, no "miss" rule. The text points to external "B5:146" (`plan:4501–4502`, `4885`, `12606`) (`EXT/DW/INCOMPAT`; S). (2) REIT-MACRO-CHECK and the 10-K snapshots have no bead: "P5B REIT-MACRO-CHECK, M2+" names a part (`plan:4502`, `4886`, `10744–10746`), and no bead row mentions 10-K, EDGAR or REIT-MACRO (`DAG/EXT`; S). **Local (B):** TTPT is East Texas only; the elicited fallback has no width. |
| **BD-260** §27.20 sealed-world campaign for GATE-CAL-01 | WP-07 / M1 / P4 §27.20 → P2 §10.9 | **Partly** | The budget re-derives: 3,500 worlds, 41.8 core-h (`plan:1777–1778`). **Load-bearing:** (1) the three challenges are names only (`plan:1764`, `8641`). No `MisspecKind`, `HazardShift` or `MarketEvent` variant expresses a haul-cost shock (`plan:7905–7911`, `977–979`, `5392–5395`), and the mill-closure node and duration are unpinned, yet they decide S and S′ (`TYPE/INCOMPAT`; S). (2) The "single-global-posterior foil" exists only as ADR-CLAIM-06's rejected alternative (`plan:574–578`, `1767`); no bead builds it, and the scored quantity at J is unnamed (`TYPE`; S). (3) The freeze bead `BD-292` (500 worlds, onset, J; `plan:12700`) descends from `BD-260` via `BD-269`, against "R is fixed before the run" (`plan:1769`, `11674–11675`) (`DAG/INCOMPAT`; S). **Local (B):** the full sealer `BD-237`/`BD-252` are not ancestors; the hand-off to `BD-293` is untyped; "+25%" appears only in §27.20. |
| **BD-293** §10.9 GATE-CAL-01 run and record | WP-08 / M1 / P2 §10.9 | **Yes-with-gaps** | Predicate, Pending rule, record fields and alias are exact (`plan:1764–1769`, `1784`). Exact binomials re-derive: stack P(375 ≤ S ≤ 425) = 0.996; whole gate 0.957 / 0.987 / 0.896 / 0.108; union bound 0.956. **Local (B):** who executes the registered run; per-slot coverage and latency must come from `BD-260`'s untyped hand-off; the latency aggregation; the R-sweep figures hold only as whole-gate power (`plan:1771–1773`). It inherits `BD-260`'s three defects without having to invent them. |
| **BD-339** thinning/rotation policy with discovery results | WP-10 / M1 / P4 §27 | **Yes-with-gaps** | FMT-POLICY-1 (`BD-230`), the interpreter (`BD-234`, limits `plan:8696`), trigger forms (`plan:3849–3851`), the eligibility screen (`BD-240`, `plan:8246–8251`) and the discovery label (`plan:8237`) all have M1 ancestors. **Local:** the policy IR's node grammar is never written (`plan:7931–7932`, `306`); this is load-bearing for `BD-230`/`BD-234`, not for this bead (`TYPE`; S). B: the evidence size; the wedge task row is frozen by descendant `BD-341`; the discovery-result record. |
| **BD-406** GATE-PROMOTE arithmetic and D-13 | WP-12 / M2 / P4 §28.16 | **Yes-with-gaps** | The sizing re-derives (283–785, 343–951, 681–1,891, 39–106; `plan:9353–9357`), and KA-PILOT-ATE is typed through FMT-CAUSAL-1 (`plan:732–734`, `9350`). **Local (B):** "Print … admission sizing" needs goldens and a D-13 test, both in §28.16 (`plan:9353–9359`); the SD and load-rate sources; pilot-record loss/stopping fields (`plan:9343`); the D-13 outcome code; a missing edge to `BD-404`'s printer (`plan:9285–9286`, `12841`). |
| **BD-422** first-publication snapshotter, anchoring | WP-13 / M2 / P5B §33.7, §33.9 | **Partly** | The crossing (`plan:9870`), H.2 row (`plan:13983`) and `BD-108` lineage are sound. **Load-bearing:** (1) main appends "the snapshot event" (`plan:11264–11265`, `12868`), but `RecordKind` has no snapshot variant and `Custom(u16)` names no cell (`plan:2032–2033`, `1975–1977`); descendants `BD-432` and `BD-435` must find these events (`TYPE`; S). (2) `Snapshot.witness: Option<Digest32>` points at no type (`plan:2053–2055`). The only witness type, FMT-WITNESS-1, binds a ledger anchor that ingest cannot reach (`plan:2051–2052`, `9860–9861`), and RFC 3161 is only an M2 OPEN (`plan:9384–9387`) (`TYPE/INCOMPAT`; S). **Local:** the FMT-SNAP-1 bundle layout (S, set by ancestor `BD-108`); `BD-108` tests `rfc3161` at M0 (S); B: the meaning of 270; the mirror `Principal` variant; the main-side import entry. |
| **BD-467** GATE-CARD-01b worker parity | WP-14 / M2 / P5A §32.13 | **Partly** | The Eq. 4-9 and 5-3 analogues and the completeness rule are defined (`plan:10513–10522`, `10629–10638`). **Load-bearing:** (1) the comparison has no place to run. The worker stages only FMT-SURF-1 (`plan:12915`, `9873`), FrankenSim is never in main (`plan:9858`), and worker path deps reach only S0/K0 (`plan:9860–9861`), while the readers are K1 until `BD-781`, which is unrelated (`plan:12573`) (`LAYER/INCOMPAT/DAG`; S). (2) The `fs-matdb-store` answer interface and the meaning of "equals" (bitwise or tolerance, unit mapping into `CardClaim`) are undefined (`plan:10676`, `12919`, `10620–10627`) (`EXT/TYPE`; S). **Local (B):** the 10³ grid and the 0/0 at M_fs; Eq. 5-3's property set; entry points cited by file line; `BD-270`/`540` not ancestors. |
| **BD-474** physics contrast lane, KILL-RISK-PHYS | WP-15 / M3 / P3C §21.3, §21.5, §21.9 | **Partly** | Gate arithmetic and fallback are sound; Raupach is cited (`plan:5903–5905`); the FF-SIM-00 pins agree (`plan:5908`, `9898`). **Load-bearing:** (1) the bead "rejects out-of-range z0 or d (> 1.0 m)" (`plan:12934`), but ADR-LIFT-02 has `fforest-hazard` write the log law with d, z0 > 1 m (`plan:10182–10184`), and 15–25 m loblolly has z0 = 1.5–2.5 m (`plan:5908–5909`) (`LAG/INCOMPAT/CODE`; B, fixable from that text). (2) The windthrow load model and the `WindExposureSpec` field semantics are deferred to OPEN-RISK-7 (`plan:5986`, `6049–6050`, `6180`), whose row covers only the §21.4 generator (`plan:6204`) (`EXT/DW`; S). **Local:** §21.5 couples the M3 lane to M4 `BD-691`'s action (`plan:5984–5987`) (S); B: λ input definition (`plan:6048`). |
| **BD-502** `fa --json` client and the FA pin | WP-16 / M4 / P3C §25.1, §25.4; P5A §34.2 | **Partly** | Client, call order, `FaPin` and 505 are owned (`plan:7248–7249`, `12973`). **Load-bearing:** the FF-FA-00 row pins `b91345bc…` (`plan:9900`); §34.2 calls public `f32c64a610…` "a re-pin, not a correction" that must pass GATE-SUB-02 (`plan:11343–11351`); ADR-SUB-11 rejects silent repinning to origin/main (`plan:9832`). The bead nevertheless asserts the manifest "verify public f32c64a610…" (`plan:12974`), and the manifest classifies "at pin" (`plan:7191`) (`INCOMPAT/LAG`; S). **Local (B):** the manifest key vocabulary (`plan:11431`); `e2e/fa_pin.sh` is shared with `BD-508`. |
| **BD-623** data-agreement clock and schedule risk | WP-19 / M2 / §40.8, §41.2 | **Partly** | **Load-bearing:** (1) "dependent beads" per agreement (`plan:13058`) have no field: `partners.toml` holds `requested` and `lead_time_days` only (`plan:12203–12220`), and `xtask schedule` reads per-bead and per-edge data (`plan:12287–12291`) (`TYPE/INCOMPAT`; S). (2) M0 `BD-627` must already pass "a planted late data agreement (BD-623) moves its dependents' P90" (`plan:12369`), yet it is an ancestor of `BD-620` and `BD-623` (`DAG/INCOMPAT`; S). (3) §40.2 lists the clock as an M0 deliverable and §40.8 starts it in month 0 (`plan:12016–12017`, `12179`), but the bead is M2 (`LAG/DAG`; S). (4) "Late" and the map from a `[30, 120]`-day range onto agent-day p50/p90 durations are undefined (`plan:12219`, `12288`) (`DW/THR`; B\*). **Local:** the H.1 row omits `requested`/`lead_time_days` (S). |
| **BD-638** program C: budgeted measurement portfolio | WP-20 / M4 / §5.3 (C), §14.7–§14.8 | **Partly** *(G7: No; overridden)* | **Load-bearing:** (1) the VOI engine values one measurement per problem (`VoiEstimate{measurement}`, `plan:3417`, `3425`) with two decision times (`plan:3415–3416`); its exact oracle covers single-measurement two-action menus (`plan:3567–3574`). There is no budget, set-valued EVSI or contingent second acquisition. The objective is derivable from App. D.9's EVSI over a joint signal (`plan:13477–13479`), so an exact enumeration oracle can be built, but the problem type must be invented (`TYPE/INCOMPAT`; S). (2) Fixtures, costs, correlations and the "biased mill scale" action are unregistered (`plan:441`) (`DW`; B\*). (3) `EvidenceOutcome` (`plan:11681–11682`) has no program container: `programs.toml` has no outcome field (`plan:453–467`), and `BD-649` consumes "a recorded first-experiment outcome" (`plan:13082`) (`TYPE`; S). **Local:** depends on neither `BD-221` nor `BD-348` (B); M4 against §5.3's M2 target (`plan:441`, `12176`) (S). |
| **BD-639** program D: exact small cooperative case | WP-20 / M4 / §5.3 (D) | **No** | **Load-bearing:** no owner set, coalition, characteristic function, allocation rule, participation constraint or failure model is defined anywhere; the only text is `plan:442` and `plan:13073` (`TYPE/EXT/INCOMPAT`; S). There is no multi-owner world: FS-1 is one ownership (`plan:118`) (S). The `EvidenceOutcome` container is missing, as for `BD-638` (S). There is no pass test for "held-out costs" (B\*). **Local:** M4 against the M3 target (S). |
| **BD-691** program H: fuel-treatment grammar and §21.5 coupling | WP-20 / M4 / §15.4, §21.5, §32.8 | **No** | `FuelTreatmentKind`/`FuelTreatmentSpec` are fenced (`plan:3837–3840`); the FMT-SURF-1 reader `BD-464` is an ancestor. **Load-bearing:** (1) the types sit in K2 `fforest-market::regime` (`plan:3822`), whose types and FMT-REGIME-1 are `BD-180`'s at M1 (`plan:12562`, `14002`), while research beads add no production edge (`plan:422–423`, `11971–11977`). Either reading builds an incompatible FMT-REGIME-1 (`LAYER/INCOMPAT`; S). (2) `crew_cap: ResourceId` is defined in a block that moves to K3 `fforest-schedule` at M2 (`plan:4137`, `4186`), and K2 may not import K3 (`plan:10228–10229`) (`LAYER`; S). (3) The §21.5 coupling is prose plus "USDA Treesearch 32484" (`plan:5982–5988`, `3840`). It has no fuel-stratum state, transition or decay law, and `ResponseModifier` is keyed by `TreatmentKind`, which has one fuel variant (`plan:6051`, `2992`) (`EXT/TYPE/INCOMPAT`; S). (4) The contrast-lane owner `BD-474` is unrelated (`DAG`; S). (5) The six fixtures have no expected sign or interval (`plan:13084`) (`DW`; B). **Local:** the WS-CHAR study has no owner (S); M4 against the M3 target (S); B: no §28 action class for a real burn; the `BD-468` citation. |

**Gap tags among the 13 failing fresh beads** (load-bearing defects only):

| Tag | Beads | Count |
|---|---|---:|
| `INCOMPAT` | `BD-082`, `113`, `214`, `260`, `422`, `467`, `474`, `502`, `623`, `638`, `639`, `691` | 12 |
| `TYPE` | `BD-082`, `260`, `422`, `467`, `623`, `638`, `639`, `691` | 8 |
| `DW` | `BD-113`, `214`, `474`, `623`, `638`, `639`, `691` | 7 |
| `DAG` | `BD-113`, `157`, `214`, `260`, `467`, `623`, `691` | 7 |
| `EXT` | `BD-214`, `467`, `474`, `638`, `639`, `691` | 6 |
| `LAYER` | `BD-157`, `467`, `691` | 3 |
| `LAG` | `BD-474`, `502`, `623` | 3 |
| `THR` | `BD-113`, `623` | 2 |
| `CODE` | `BD-474` | 1 |

R7 found `DAG` in 3 and `LAYER` in 3 of its 11 failing fresh beads; R8 has 7 and 3. None is a crate, verb,
registry-presence or field-embedding defect of the kind `check_ownership` sees.

---

## 6. ADR justification

### 6.1 Fresh ADRs (seed `20261208`, 12 ADRs)

I graded these myself. None changed since R7 except `ADR-FCST-07`.

| ADR | Section, line | Grade | *Why* (verified) | Rejected (each with its own reason?) |
|---|---|---|---|---|
| **ADR-AUTH-01** | P4 §28.3, `plan:8728` | **Partial** (mild) | 2 sentences, anchored DESIGN / spine §S7.9: authenticated records allow timely partner feedback while an unaudited act can outlive revocation; a scoped trial gives evidence without authorizing ordinary operation. | **1/2.** "treating a tenant agreement or Sim pass as action authority" has no reason of its own (only the *Why* implies one); "per-world release protocols that bypass shared checks" carries one. Unchanged since R7. |
| **ADR-AUTH-09** | P4 §28.3, `plan:8766` | **Partial** (mild) | 2 sentences, anchored H-B7-B, X5 B: Shadow scores a modelled unchosen ticket, while a randomized pilot identifies an average effect on realized endpoints; interference and selection bound the claim. | **0/2 with their own clause.** "promoting from Shadow scores or treating the unchosen ticket as measured because the population effect is identified": both reasons live only in the *Why*. R7 graded the same pattern Partial (`ADR-SCOPE-03`, `ADR-SUB-01`). Unchanged since R7. |
| **ADR-CARB-09** | P3C §22.3, `plan:6288` | **Pass** | 2 sentences (OPEN-CARB-3): the class decides who pays and the registry decides it; the candidate cause still helps the operator. | 1/1: "a modelled class, which would shift liability without authority". |
| **ADR-DEC-01** | P3B §26.7, `plan:7527` | **Pass** | 2 sentences: one-way dependence stores parents' digests only, and a superseded parent stales every descendant (192). | 2/2: mutable plans change under their signature; cyclic digests cannot be computed. |
| **ADR-DEC-06** | P3B §26.7, `plan:7546` | **Pass** | 2 sentences with E194: owner types maximize different quantities; typing makes the target explicit, and a missing term refuses (199). | 1/1: one fixed objective hides whose economics the solver optimizes. |
| **ADR-DEC-07** | P3B §26.7, `plan:7550` | **Pass** | 2 sentences with E237: recurring earnings can be raised by liquidation; running the nine checks first removes that reward. | 1/1: advisory flags leave the reward in place (198). |
| **ADR-DET-02** | P2 §12.3, `plan:2021` | **Pass** | 2 sentences: common random numbers need the same draw per branch; identity keys make draws independent of order and thread count. | 1/1: runtime RNG stream (draw order follows execution order; E173). |
| **ADR-FCST-07** | P2 §10.3, `plan:1375` | **Pass** | 2 sentences (INV-AUTH-11, INV-FCST-6): register-before-resolve needs independently witnessed time; in Sim the harness owns the clock. | 2/2: the host clock (`THREAT-MODEL-M0.md:62`, "Nothing external attests them"); git commit dates (client-set). |
| **ADR-GYM-02** | P4 §27.3, `plan:7810` | **Pass** | 2 sentences (ADJ X1-1, X1 A1): value comes from a threshold policy over one transition, and every receipt replays through it. | 1/1: batch VecEnv first (it fixes the wrong step boundary and same-date order). |
| **ADR-GYM-08** | P4 §27.3, `plan:7849` | **Pass** | 2 sentences with arithmetic I re-derived: Σα/[i(i+1)] = α(1 − 1/(N+1)) holds only on one sequence; joint power covers all J components. | 1/1: per-author or per-campaign ledgers (k·α; two 0.05 campaigns give 1 − 0.95² = 0.0975). |
| **ADR-SURF-02** | P4 §29.3, `plan:9417` | **Pass** | 2 sentences (ADJ X5-7, INV-P7): the CLI is the authority entry point; the closure isolates fastmcp's `=0.6.2` runtime. | 2/2: in-process MCP (a second runtime id and authority path); waiting for UA-FMCP-1 (stalls M2). |
| **ADR-WOOD-02** | P3B §17.8, `plan:4607` | **Pass** | 2 sentences: log value depends on every cut, and a DP over stations is exact ($29 against greedy's $23, matching `plan:4487`). | 3/3: greedy misses combinations; static tables ignore live netbacks; upstream DP rebuilds the graph per price change. |

### 6.2 R7's Partial ADRs

See §4.2: `ADR-REG-04` and `ADR-SCOPE-03` now Pass; `ADR-SUB-01` stays Partial on its single-reason *Why*.

### 6.3 Whole-plan ADR screen

Scripts `$BUILD_SSD/tmp/probe8/scripts/adr_screen_all.py` and `adr.py` compare `plan_after_R7.md` with the
frozen plan. The output is in `adr_screen.txt`. The population is 239 register rows; 231 are active, and the 222
bullet-form ADRs were screened.
- **Missing *Why* or *Rejected*:** 0. ***Why* under 15 words:** 0 (R7 had `ADR-REG-04` at 10 and `ADR-LEDGER-05` at
  14; they are now 39 and 32).
- **Churn:** 30 ADR bullets changed since R7, and none is new.
- **R7 §6.2's 12 stripped ADRs all carry one reason per rejection again.** I read each side by side with R7:
  - `ADR-REG-03` (`plan:3766`): "which hides that T\* moves with the table".
  - `ADR-REG-04` (`plan:3778`): see §4.2.
  - `ADR-REG-05` (`plan:3793`): "which double-count a thin's volume".
  - `ADR-GROW-02` (`plan:2801`): "one model that cannot vary that flux".
  - `ADR-GROW-03` (`plan:2815`): "which drops the common mode".
  - `ADR-GROW-05` (`plan:2837`): "whose separate sensors can reward gym-only exploits".
  - `ADR-SCHED-06` (`plan:4123`): "an unregistered belief shown as a probability"; "which miss joint flips".
  - `ADR-MILL-04` (`plan:5056`): "Board-foot yields cannot close mass (173)".
  - `ADR-VAL-07` (`plan:5676`): "Blended returns hide which gains came from cash and which from a mark".
  - `ADR-FCST-06` (`plan:1358`): every item is now parenthesised with a reason.
  - `ADR-TIME-01` (`plan:886`): "(their types would enter persisted bytes, against ADR-LEDGER-03; E030)".
  - `ADR-LEDGER-05` (`plan:2008`): "(two procedures under one name share a score)"; "(it splits one procedure and
    merges two)".
- **R7's 5 borderline ADRs now have explicit clauses:** `ADR-LB-01` (`plan:2336`), `ADR-RISK-05` (`plan:5901`),
  `ADR-RISK-06` (`plan:5912`), `ADR-OBL-02` (`plan:6528`), `ADR-FIELD-04` (`plan:6756`).
- **Pre-existing labels are fixed:** `ADR-SCOPE-03`, `ADR-DATA-02` (`plan:10736`), `ADR-DATA-08` (`plan:10796`) and
  `ADR-SUB-04` (`plan:9795`). `ADR-SUB-01`'s rejection is fixed, but not its *Why*.
- **What the screen cannot see.** It flags rejected items of 6 words or fewer with no reason verb (101 items). My
  spot-checks found each to be a parenthetical reason split by the screen or a sentence-form rejection. Examples:
  `ADR-LEDGER-01`, `-03`, `ADR-SCHED-02`, `ADR-CLAIM-05`, `ADR-DATA-05`, `ADR-LB-02`. It does not see long
  rejections whose reason lives only in the *Why*. By hand I found three in §28, all unchanged since R7:
  `ADR-AUTH-01`, `ADR-AUTH-09` (graded above) and `ADR-AUTH-12` (`plan:8780`). §28 was not screened further.

---

## 7. DAG and type-checker results

### 7.1 Automated checkers (`$BUILD_SSD/tmp/probe8/verify_all.out`)

```
$ python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/probe8/verify     # exit 0, 66 s
assemble --out: problems=0 | assemble --check: problems=0 | gen_registers: problems=0
check_xrefs: xref problems=0 (refs=0 ids=0 verbs=0 uncited=0)
r4_* (9), r5_* (3), r6_* (5), r6_lead_review, r8_P2, r8_P3B, appendix_d: drift=0
check_types: types: defined=3117 used=2599 undefined=0 (in beads 0; in code 0)
gen_beads: exit 0; 607 beads, 1937 edges, 0 cycles; warnings 0
check_ancestry: ancestry: candidates=0 on 0 beads; ambiguous owners=0
check_edges: edges: candidates=0 (cite 0, ref 0, layer 0)
check_ownership: ownership: candidates=0 (crate 0, verb 0, registry 0, layer 0)
VERIFY: clean
```

`check_ownership` notes (`verify/ownership.md`):
- `fforest-fsim-worker` is exempt from `crate.layer` (own workspace).
- `fforest-sealer` is exempt from `crate.contract` (bin target).
- Five allow rows applied.
- Layer coverage: 1,078 fenced items, of which 1,041 have a layer. The other 37 are not checked.

### 7.2 Orphans and milestone placement (own check)

Script `$BUILD_SSD/tmp/probe8/scripts/dagstats.py` (reusing `q.py`'s exact transitive closures):
- §42 against `beads.tsv`: 607/607 exact.
- Beads with no dependents: `['BD-529']`.
- Beads under no closer: 0.
- First milestone: M0 184, M1 155, M2 154, M3 62, M4 52. This matches `check_ownership`'s own count.
- Edges: 1,937 real edges. My raw count of 1,939 includes two `-` placeholders (`BD-001` and `BD-115` have no
  dependencies).

### 7.3 Hand semantic DAG and layer check

For each of the 38 sampled beads, every type, code, engine, data source, registry and verb its `done_when` needs was
checked against `q.py` ancestry and first milestones, and both ends of each interface were read: producer and
consumer types, the §31.5 layer, the App. H row and both bead rows. **28 of 38 beads** have a missing, inverted or
unowned-producer edge; R7 found 23 of 47. **12 are load-bearing (LB)**; the rest are local.

| Bead | Missing, inverted or unowned edge | Kind | Should a checker have caught it? |
|---|---|---|---|
| **`BD-623`** LB | M0 `BD-627` runs "a planted late data agreement (BD-623)" (`plan:12369`) but is an ancestor of `BD-623` and `BD-620` | Inverted producer | **Yes, mechanisably.** A rule "a `done_when` that names a bead id as a producer needs it as an ancestor" fires here. Run raw over the frozen DAG it finds 102 descendant-id pairs on 74 beads, most of them consumer references (`BD-070` → `BD-067`, `BD-260` → `BD-293`), so it needs a producer/consumer marker. |
| **`BD-691`** LB | (a) `BD-180` builds the §15.4 enum and FMT-REGIME-1; (b) `BD-474` (lane owner) is unrelated; (c) `crew_cap: ResourceId` lives in K3 from M2 (`plan:4137`, `4186`) | Dual owner / missing / layer break at milestone | **(c) just outside `layer.field`:** that rule passes a split home when any reading allows it, so the K2 reading (M0–M1) hides the K3 home at M4. Resolving split homes by the consumer's milestone would fire. (a) and (b): no rule. |
| **`BD-157`** LB | The §17.4 bucking DP's only builder, M1 K2 `BD-192`, is unrelated to the M0 K1 gate (`plan:12584`) | Engine owned at a later milestone and higher layer | **No.** `check_ancestry` keys on title-introduced names, and "bucking DP" is none. |
| **`BD-260`** LB | Freeze bead `BD-292` descends from `BD-260` (`plan:12700`) | Inverted (freeze after run) | **No.** No rule orders freezes before runs, and neither row names the other's title name. |
| **`BD-467`** LB | `BD-781` (K0 cards move) unrelated; the worker → main comparison has no INV-SUB-1 row (`plan:9873`) | Missing / unlisted crossing | **No.** R7 §9.1's INV-SUB-1 rule was not implemented, and the worker crate is exempt from `crate.layer`. |
| **`BD-116`** LB | FMT-FCST-2 codec owner `BD-277` is a descendant (`plan:12685`) | Format owner downstream | **No.** `BD-116`'s row names only FMT-BOOTCHAIN-1. The FMT-FCST-2 dependency sits in §10.7 prose, which `check_ancestry` does not read. |
| **`BD-168`** LB | `HurdleCensoredEiv` has no likelihood and no builder (`BD-167` builds the others, `plan:12549`) | Unowned engine | **No.** `check_types` sees a defined variant. |
| **`BD-214`** LB | REIT-MACRO-CHECK and the 10-K snapshots have no capture bead (`plan:4502`, `10746`) | Unowned data source | **No.** Data sources are not rule subjects. |
| **`BD-113`** LB | KILL-SUB-FSQL's fallback has no implementer; the sqlite3 FF-ORA pin has no owner (`plan:10119`, `9901`) | Unowned fallback / stack row | **No.** Kill fallbacks and §30.6 stack rows are not rule subjects. |
| **`BD-422`** LB | The snapshot ledger record and the snapshot witness have no type or owner (`plan:2032–2033`, `2053–2055`) | Unowned formats | **No.** `registry.*` sees only App. H ids, and these have none. |
| **`BD-638`** LB | The VOI engine `BD-221` and gate `BD-228` are not ancestors; the portfolio engine and the `EvidenceOutcome` container are unowned | Missing / unowned | **No.** The `done_when` names no VOI type, so `check_ancestry` has no name to key on. |
| **`BD-639`** LB | `EvidenceOutcome` program container unowned (`plan:453–467`, `13082`) | Unowned format | **No.** |
| `BD-046` | `BD-044` encodes `Claim.family` but is an ancestor of the bead that introduces `MeasurandFamily` (`plan:12391`) | Inverted (local) | No. `BD-044`'s row does not name the type. |
| `BD-081` | Ledger beads `BD-060`/`BD-062` (durable store) are not ancestors | Missing (local) | No |
| `BD-082` | The sealed toy world `BD-085` is a descendant (`plan:12445`) | Inverted (local) | No |
| `BD-163` | Members `BD-169`/`BD-170` are not ancestors; `BD-171` does not test `StepOverride` | Missing (local) | No |
| `BD-169`, `BD-173` | Inflation owner `BD-172` is not an ancestor of `BD-173`; adding the edge is cycle-free | Missing (local) | No |
| `BD-177` | World generator `BD-235` is a descendant | Inverted (local) | No |
| `BD-197` | `BD-199`'s `as_known_at` filter is unrelated | Missing (local) | No |
| `BD-210` | `BD-365` (schedule move) unordered (R7 carry-over) | Same-layer order | No |
| `BD-302` | The `capabilities` fix row is registered by descendant `BD-307` (`plan:12724`) | Inverted verb (local) | **Just outside `verb.order`.** The matcher (`check_ownership.py` `keys_in`) needs `fforest <verb>` or a backticked `verb sub`; the row says bare "capabilities". |
| `BD-470` | `BD-130`'s oracle recipe is not extended to FS-2 sources (`plan:12508`) | Unowned producer (local) | No |
| `BD-474` | §21.5 couples the M3 lane to the M4 `BD-691` action (`plan:5984–5987`) | Later-milestone dependency | No |
| `BD-144` | FMT-ORACLE-1 owner `BD-271` is not an ancestor | Missing (local) | No; the bead names no FMT-ORACLE-1 token |
| `BD-157` (also) | GATE-LIFT-01 `BD-446` is not an ancestor | Missing (local) | No |
| `BD-260` (also) | Full sealer `BD-237`/`BD-252` are not ancestors | Missing (local) | No |
| `BD-339` | The wedge task row is frozen by descendant `BD-341` (`plan:12757`) | Inverted (local) | No |
| `BD-406` | `BD-404`'s `--dry-run` printer is unrelated (`plan:9285–9286`) | Missing (local) | No; the row names no verb key |
| `BD-039` | `RuleEditionId` owner `BD-034` is not an ancestor | Missing (local) | No |
| `BD-467`, `BD-691` (also) | `BD-270`/`540`; `BD-419`, `BD-468` not ancestors | Missing (local) | No |

**Interfaces confirmed on both ends** (no defect): `BD-166` → `BD-167`/`158`/`169`/`846`/`173` (FMT-FIAPAIR-1,
INV-SUB-1 `plan:9871`, H.2 `plan:14001`); `BD-097` → `BD-096`; `BD-865` → `BD-081` → `BD-237` for the frames (not
the key); `BD-210`'s `market < woodflow`; `BD-484`'s `ResolvedFootprints`; `BD-302`'s FMT-ALLOW-1 chain; `BD-144`'s
producer, oracle and KILL-GEO-1 chain; `BD-516`'s QoE DTOs; `BD-293` → FMT-GATEREC-1.

**Conclusion on the checkers.** The clean exit is honest: no defect in this probe falls inside the rules
`check_ownership.py` implements, and `verb.order` did its job on the R7 inversions. Three classes sit just outside a
rule and are worth mechanising:
1. a producer-id rule for `done_when`s that name a bead (`BD-623`);
2. milestone-resolved split homes in `layer.field` (`BD-691`);
3. bare root verb names in `verb.order` (`BD-302`).

Two R7 recommendations remain unimplemented: the INV-SUB-1 crossing rule (`BD-467` would need it), and an
owner-ancestry rule for formats cited in a bead's own section prose rather than its row (`BD-116`). Most LB defects
here are an unowned engine, data source or fallback (`BD-113`, `BD-168`, `BD-214`, `BD-260`, `BD-422`, `BD-638`).
No name-keyed rule can see those.

### 7.4 R7 §7.4 population-wide gaps, re-checked

| R7 gap | Status in R8 | Evidence |
|---|---|---|
| 2. `verbs.toml` owners with registration downstream of kernels | **Closed** | `verb.order` 0. `BD-805` anc `BD-489`; `BD-806` anc `BD-511`/`515`/`516`; `BD-196` registers `fforest market trade` itself (its row); new `BD-845` (M2) anc `BD-361`/`364`; `BD-222` anc `BD-404`; `BD-070` anc `BD-067` (all `q.py rel`). Residual: bare root names (`BD-302`). |
| 3. S0 DTOs omitted from WP-01 | **Mostly closed** | Rights DTOs built by M0 `BD-700` (`plan:6386`, `12409`). Open (local): `RuleId` (`plan:3881`); newly seen, `LotId` and seven ids commented S0 in the contracts block (`plan:4651–4654`). |
| 4. `CELL-OBL` S1 writer | **Open (local)** | The `BD-368` row is unchanged since R7 and names no writer. |
| 5. §631(a)/(b) kernels | **Closed** | New `BD-860` (M4) reproduces KA-ACCT-3/4 and is an ancestor of gate bead `BD-513`. |
| 8. QoE inputs | **Closed as types** | Typed at `plan:7153–7169`; three have no producer (`BD-516` local). |
| New screen: kill fallbacks | **Not graded** | 59 KILL ids in prose; 5 are named by no bead (`KILL-FF-GYM`, `KILL-FREE-1`, `KILL-HEAD-1`, `KILL-PLUMB-6`, `KILL-RISK-BACKBONE`). Some may be historical labels. Named-but-unbuilt fallbacks, such as `BD-113`'s, are not counted by this screen. |

---

## 8. Steady state

### 8.1 Line churn (`steady_state.py`: `plan_after_R7.md` → frozen R8, prose without §42)

Output: `$BUILD_SSD/tmp/probe8/steady.md`.
- **Overall line churn: 0.038** (R7: 0.170). 13,428 → 13,631 prose lines; 407 removed, 610 added. Tool verdict:
  **`STEADY`**.
- **Sections at or above 0.15 by lines: 0 of 52.** Highest: §14 0.147, §17 0.142, §41 0.100, §7 0.093, §15 0.090.
  25 sections are untouched (0.000).

### 8.2 Word churn (`word_churn.py`: `plan_after_R7.md` → frozen R8, prose without §42)

- Tool line: `word churn overall 0.015; worst 0.098`. The full table is in
  `$BUILD_SSD/tmp/probe8/word_churn_full.txt`.
- **Overall word churn: 0.015** (0.0152). 1,036 words removed and 4,121 added out of 339,519; the plan went from
  168,217 to 171,302 words (+1.8%). R7 was 0.117.
- **Every section at or above 0.15 by words: none (0 of 52).** Highest, with byte deltas:

| Section | Old words | New words | Removed | Added | Word churn | Line churn | Bytes Δ |
|---|---:|---:|---:|---:|---:|---:|---:|
| §17 Woodflow | 5,420 | 5,771 | 371 | 722 | 0.098 | 0.142 | +2,314 |
| §7 Claims and measurands | 3,562 | 3,768 | 67 | 273 | 0.046 | 0.093 | +1,508 |
| §39 OPEN register | 690 | 753 | 0 | 63 | 0.044 | 0.020 | +381 |
| §14 Forest state and growth | 12,613 | 13,082 | 165 | 634 | 0.031 | 0.147 | +3,103 |
| §24 Field operations | 2,077 | 2,143 | 31 | 97 | 0.030 | 0.057 | +397 |
| §10 Forecast registry | 6,678 | 6,969 | 35 | 326 | 0.026 | 0.045 | +1,901 |
| §22 Carbon | 3,023 | 3,161 | 12 | 150 | 0.026 | 0.046 | +994 |
| §25 Accounting | 6,331 | 6,535 | 58 | 262 | 0.025 | 0.046 | +1,356 |

Additions outnumber removals 4.0 to 1.

### 8.3 Size against the soft cap

- **Prose without §42: 1,224,194 B**, against R5's 1,040,000 B soft cap (`R5_RULES.md` LD-4): **184,194 B (17.7%)
  over**. Both figures use `word_churn_full.py`'s count, which gives 1,203,428 B for `plan_after_R7.md`; R7 reported
  1,203,385 B by a different count. R8 added **+20,766 B (+1.7%)**. §42 grew 377,336 → 384,482 B (+7,146).
- By part file, prose bytes grew: P2 +3,732; P3A +3,990; P3B +2,532; P3C +3,375; P4 +3,008; P5A +1,083 and P5B
  +1,533 (one lane, +2,616); P6 +381; P7 +743; App. H +385; App. I +4.
- **Every lane stayed under R8_RULES §5's +4 KB budget, but no part shrank.** The deduplication that §5 asked to pay
  for growth did not happen in net terms.

---

## 9. Verdict (`R5_RULES.md` §4), defect classes and routing table

### 9.1 Exit-test application

| `R5_RULES.md` §4 criterion | Converged bar | Converging bar | R8 measured | Meets |
|---|---|---|---|---|
| Overall word churn vs the last probed plan (`plan_after_R7.md`) | < 0.05 | 0.05–0.15 | **0.015** | Converged |
| Every-section word churn | every section < 0.15 | — | **0 sections ≥ 0.15** (max 0.098) | Converged |
| Fresh bead pass rate (Yes or Yes-with-gaps) | ≥ 80% | 60–80% | **7/20 = 35.0%** (95% Wilson 18.1%–56.7%) | **Fails Converged and Converging** |
| Fresh bead `No` count | 0 | — | **3** (4 under G7's reading of `BD-638`) | Fails Converged |

**Band that holds: `Not converging`.** The fresh pass rate of 35% is below the 60% floor, and the sample has 3 `No`
beads.

Facts the owner should weigh with the band:
1. **The literal reading of §4 does not change it.** Converging is "word churn 0.05–0.15, *or* the sample passes at
   60–80%". Churn of 0.015 is below that band, not inside it, and the sample is below 60%. Read literally, a noisier
   round with churn of 0.06 would grade `Converging` and this quieter one would not. That is R7's paradox, inverted.
   So I apply the evident intent: the bead sample decides, and churn is reported.
2. **The plan is steady but not yet self-contained.** Both churn criteria of the converged bar are met. The text has
   stopped moving, but the sample has not reached the 60% bar. The trajectory:
   - fresh pass 12.5% (R4) → 15.0% (R5) → 45.0% (R7) → **35.0%** (R8);
   - fresh `No` 4 → 7 → 0 → **3**;
   - the previous probe's failures, re-graded, passed at 74.1% in R7 and **55.6%** in R8.

   R7 and R8 are not distinguishable at n = 20 (Fisher p = 0.75). A true rate of 60% would produce ≤ 7/20 only 2.1%
   of the time.
3. **`R5_RULES.md` §4 says that on `Not converging` the lead should stop and report to the owner what keeps failing,
   not loop.** `R8_RULES.md` §6 instead plans to send bead-level residuals to the br conversion's elaboration lanes.
   §9.2 bears on that choice. **34 of the 40 load-bearing defects are section-level**, and 4 of the 6 bead-scoped
   ones have no plan text to elaborate from. Elaboration lanes working bead by bead would have to invent them, which
   is the failure the verdict scale measures.

**Diagnosis: what keeps failing.**
- The routed-row method works on what it samples. All 20 R7 rows and all D1–D6 decisions are carried out on both
  ends.
- It does not lower the population rate of seams:
  - about half of each fresh draw fails (11/20 in R7, 13/20 in R8);
  - 5 of 8 regression failures sit on text the R8 repair itself added.
- The defects that remain need someone to read two sections side by side, or to notice that nothing builds a named
  engine. Their classes are:
  1. contradictions between sections, often between a bead row and its section, or between two parts;
  2. engines, data sources, fallbacks and formats with no owner;
  3. milestone or layer inversions on engines that are not type names;
  4. repair seams: a new consumer requirement whose producer type was not extended;
  5. WP-20 research beads specified only by a §5.3 table sentence.
- Classes 2 and 3 are partly mechanisable (§7.3); classes 1, 4 and 5 are not.

### 9.2 Section-level vs bead-local classification of every remaining defect

**Load-bearing defects (40).** Class S is section-level and B bead-local. "Text in plan?" says whether the fix can be
taken from existing text.

| Bead | Load-bearing defect | Class | Text in plan? | New in R8 text? |
|---|---|---|---|---|
| `BD-081` | Sealer request key undefined (`plan:8118`, `7935`, `9468`) | S (unowned wire field) | No | No (exposed) |
| `BD-116` | Boot-chain payload points to FMT-FCST-1/2 encoding with no text; codec downstream (`plan:1630`, `1561`, `12685`) | S (format without text or upstream owner) | No | **Yes** |
| `BD-163` | `ContrastFlip` margins: no K1 procedure, no `StepOverride` hook, ADR vs `FlipAxis` (`plan:2832`, `3080`, `3031`) | S (contradiction + one-sided interface) | Partly (K2 bisection at `plan:3876`) | **Yes** (hook) |
| `BD-168` | `HurdleCensoredEiv` undefined and unowned (`plan:3491`, `3143`) | S (unowned engine) | No | **Yes** |
| `BD-169` | M-FIA selection scope and predictors (`plan:2735–2741`, `2806`) | S (§14.1 model form) | No | No |
| `BD-173` | Family posterior's 80% interval rule (`plan:3531–3533`, `2742–2744`) | S (§14.1/§14.8 rule) | No | No (exposed) |
| `BD-400` | Allocation input untyped; no release slot (`plan:9131`, `9188–9192`, `9005`, `8928`) | S (one-sided type) | No | **Yes** |
| `BD-470` | `RefineFace` vs envelope selection; LCMS record (`plan:2478–2480`, `2649–2652`) | S (§13.4 rule §13.8 counts on) | No | **Yes** (rule) |
| `BD-082` | Sealed replay vs four-call socket (`plan:2264`, `8104`, `12455`) | S (§12.6 vs §27.7) | — | No |
| `BD-113` | KILL-SUB-FSQL fallback has no implementer (`plan:10119`, `11732`) | S (unowned fallback) | No | No |
| `BD-113` | Comparison scope and exact extraction (`plan:10108`) | B\* | No | No |
| `BD-157` | M0 K1 gate times the M1 K2 bucker (`plan:3510`, `12584`, `10227`) | S (milestone/layer) | Partly (X-B2-1 synthetic kernel, `plan:2760`) | No |
| `BD-214` | Product-mix bridge undefined (`plan:4501–4502`, `4885`) | S (external-only engine) | No (B5:146) | No |
| `BD-214` | REIT-MACRO-CHECK / 10-K data has no owner (`plan:4502`, `10746`) | S (unowned data source) | No | No |
| `BD-260` | Challenge laws untyped (`plan:1764`, `8641`, `7905–7911`) | S | No | No |
| `BD-260` | Foil and scored quantity unowned (`plan:1767`, `574–578`) | S (unowned engine) | Partly (ADR-CLAIM-06) | No |
| `BD-260` | Freeze bead `BD-292` downstream of the run (`plan:12700`, `1769`) | S (DAG order) | — | No |
| `BD-422` | Snapshot ledger record type (`plan:2032–2033`, `11264`) | S (unowned format) | No | No |
| `BD-422` | Snapshot witness type vs ingest closure (`plan:2053–2055`, `9860–9861`) | S (format vs closure) | No | No |
| `BD-467` | Parity channel and closure (`plan:12915`, `9873`, `9858`) | S (closure/layer) | No | No |
| `BD-467` | `fs-matdb-store` interface and equality (`plan:10676`, `10620–10627`) | S (external interface) | No | No |
| `BD-474` | z0/d rejection contradicts ADR-LIFT-02 (`plan:12934` vs `10182–10184`) | B | **Yes** | No |
| `BD-474` | Windthrow model deferred to an OPEN row that does not cover it (`plan:5986`, `6180`, `6204`) | S (unowned engine) | No | No |
| `BD-502` | Two FA commits in conflicting roles (`plan:9900`, `11343–11351`, `12974`) | S (§30.6/§34.2 vs bead) | — | No |
| `BD-623` | Agreement → dependent-bead link has no field (`plan:13058`, `12203–12220`) | S (unowned field) | No | No |
| `BD-623` | `BD-627` inversion (`plan:12369`) | S (DAG) | — | No |
| `BD-623` | §40.2 M0 vs M2 bead (`plan:12016`, `12179`) | S (milestone) | — | No |
| `BD-623` | "Late" and duration mapping (`plan:12219`, `12288`) | B\* | No | No |
| `BD-638` | Portfolio problem type and oracle (`plan:3417`, `3425`, `3567–3574`) | S (unowned engine) | Partly (D.9, `plan:13477`) | No |
| `BD-638` | Fixtures and mill-scale action (`plan:441`) | B\* | No | No |
| `BD-638`, `BD-639` | `EvidenceOutcome` has no program container (`plan:453–467`, `11681`, `13082`) | S (unowned format), counted twice | No | No |
| `BD-639` | No cooperative-game model (`plan:442`, `13073`) | S | No | No |
| `BD-639` | No multi-owner world (`plan:118`) | S | No | No |
| `BD-639` | No pass test (`plan:13073`) | B\* | No | No |
| `BD-691` | Owner/track conflict with `BD-180`'s frozen enum (`plan:3822`, `12562`, `422–423`) | S (dual owner) | — | No |
| `BD-691` | `crew_cap: ResourceId` K3 from M2 (`plan:4137`, `4186`, `10228`) | S (layer) | — | No |
| `BD-691` | §21.5 coupling prose + external only (`plan:5982–5988`, `6051`) | S (external engine) | No | No |
| `BD-691` | Lane owner `BD-474` unrelated | S (DAG) | — | No |
| `BD-691` | Six fixtures have no pass criteria (`plan:13084`) | B | Partly (41-case table, `plan:6178–6183`) | No |

**Totals: 40 load-bearing defects, 34 S and 6 B.** Of the 6 B, 1 (`BD-474`) can be fixed from text already in the
plan and 1 (`BD-691`'s fixtures) partly; 4 are B\*. **5 of the 40 sit on text new in R8**, all in regression beads.

**Local gaps (144), counted per bead; S items named, B items listed in §4 and §5.**

| Bead | S | B | Section-level local items |
|---|---:|---:|---|
| `BD-046` | 1 | 4 | `overlap` digest has no schema (FMT-CAUSAL-1) |
| `BD-081` | 0 | 4 | — |
| `BD-116` | 1 | 3 | `GitReceive` token format (FMT-WITNESS-1) |
| `BD-166` | 4 | 2 | no edition field; no subplot PBAL; two `EcoUnitCode`s; consumer lineage key |
| `BD-169` | 1 | 4 | lineage key (shared with `BD-166`) |
| `BD-177` | 1 | 3 | β_grow missing from §14.4 |
| `BD-197` | 0 | 4 | — |
| `BD-210` | 2 | 1 | stale FF-NX-00 path; S0 ids inside a K2 block |
| `BD-302` | 1 | 1 | §17.9 locked names vs D5 timing |
| `BD-400` | 1 | 2 | no ledger cell or signing path for FMT-ALLOCRULE-1 |
| `BD-620` | 2 | 2 | H.1 row section and fields; `worlds` vs research slice |
| `BD-097` | 4 | 5 | P-8 payload enums; 260 trigger and fix_cmd; §24 vs §33.4 quarantine; `Untrusted<Text>` lag |
| `BD-163` | 1 | 4 | `RuleId` S0 inside K2 block |
| `BD-168` | 0 | 5 | — |
| `BD-173` | 1 | 3 | holdout years vs App. E |
| `BD-470` | 1 | 3 | dual FMT-LB-1 compile (`BD-543`/`BD-470`) |
| `BD-484` | 1 | 3 | `LandbaseView` has no atom lookup |
| `BD-516` | 1 | 3 | no producer for three QoE inputs |
| `BD-039` | 0 | 4 | — |
| `BD-070` | 0 | 3 | — |
| `BD-082` | 0 | 2 | — |
| `BD-085` | 0 | 4 | — |
| `BD-113` | 2 | 3 | sqlite3 FF-ORA pin unowned; 553 trigger mismatch |
| `BD-144` | 1 | 3 | §13.8 M1 label vs §40.3 M2 |
| `BD-157` | 1 | 3 | M1 KILL-GROW-COST evaluation has no M1 owner |
| `BD-214` | 0 | 2 | — |
| `BD-260` | 0 | 3 | — |
| `BD-293` | 0 | 4 | — |
| `BD-339` | 1 | 3 | policy IR node grammar (owners `BD-230`/`BD-234`) |
| `BD-406` | 0 | 5 | — |
| `BD-422` | 2 | 3 | FMT-SNAP-1 bundle layout; `BD-108` tests RFC 3161 at M0 |
| `BD-467` | 0 | 4 | — |
| `BD-474` | 1 | 1 | M3 lane coupled to an M4 action |
| `BD-502` | 0 | 2 | — |
| `BD-623` | 1 | 0 | H.1 row omits fields |
| `BD-638` | 1 | 1 | M4 vs §5.3 M2 target |
| `BD-639` | 1 | 0 | M4 vs §5.3 M3 target |
| `BD-691` | 2 | 2 | WS-CHAR study has no owner; M4 vs M3 target |
| **Total** | **36** | **108** | |

**All 184 remaining defects: 70 section-level (38%), 114 bead-local (62%).** The bead-local share is large among
local gaps (75%), but the defects that decide verdicts are 85% section-level.

### 9.3 Routing table: load-bearing defects, ranked by beads blocked (of 607)

"Blocked" is the exact union of the seed beads and their transitive descendants in the frozen `beads.tsv`, computed
with `q.py blocked` (the method of R5 and R7 §9.2). Early beads block most of the DAG, because every milestone closer
descends from them.

| Rank | Part(s) | Blocked | New in R8? | `plan:N` | Defect (kind) | Fix | Seed bead(s) |
|---:|---|---:|---|---|---|---|---|
| 1 | **P7_lead + PH** | **569** | No | 12016–12017, 12179, 12189–12190, 12203–12220, 12287–12291, 12369, 13058, 13960 | `BD-623`: no agreement → dependent-bead field; M0 `BD-627` tests a fixture its descendant produces; the clock is M0 in §40.2/§40.8 but its bead is M2; "late" undefined (`TYPE/DAG/LAG/DW`). | Add `dependents` (or a legal edge naming a partner id) to the `partners.toml` schema and H.1 row. Put the planted late-agreement fixture in `BD-620` (M0), or drop `BD-627`'s reference. Place the clock at one milestone in §40.2 and the DAG. Define "late" and map the day range onto schedule durations. | `BD-623`, `BD-627`, `BD-620` |
| 2 | **P5B + P2 + P5A** | **409** | No | 1975–1977, 2032–2033, 2051–2055, 9860–9861, 11088, 11261–11265, 12868 | `BD-422`: the "snapshot event" has no `RecordKind` or cell; `Snapshot.witness` points at no type, and FMT-WITNESS-1 needs a ledger anchor ingest cannot reach (`TYPE/INCOMPAT`). | Name the record (variant or registered `Custom` code, cell, body) in §12.4. Define an ingest-side witness over the FMT-SNAP-1 digest (a git receipt or a TSA token) with a main-side verify rule, or witness at import in main. Give it an FMT id. | `BD-422`, `BD-108`, `BD-432`, `BD-435` |
| 3 | **P2 + PH** | **396** | **Yes** | 681, 1450–1455, 1561, 1630, 1643, 8064, 12685 | `BD-116`: the boot-chain `record` uses FMT-FCST-2 "keys and encodings", which have no byte-level text; codec bead `BD-277` is downstream; `Ratio` has two forms (`TYPE/INCOMPAT`). | Write FMT-FCST-1/2's encoding (P-8 JSON forms of `Representation`, `Support`, `ScoringRule`, `Principal`, `SegmentKey`, `Interval<ForestTime>`, `Ratio`; the enum tag shape) in §10.6, or inline the line payload in FMT-BOOTCHAIN-1. Unify `Ratio`. | `BD-116`, `BD-277`, `BD-289` |
| 3 | **P5A + P6_lead + P5B** | **396** | No | 9901, 10108, 10119, 11066, 11732, 11837, 12028, 12486 | `BD-113`: KILL-SUB-FSQL's fallback has no implementer, so the Fail branch cannot close under §36.1; table scope and exact REAL extraction are open; no owner for the sqlite3 FF-ORA pin; 553 trigger mismatch (`DW/DAG/INCOMPAT/CODE`). | Give the fallback a bead (sqlite3 export → CSV/NDJSON through quarantine, `Transferred`), or state in §36.1/§37 that a recorded decision closes it. Pin the scope (user tables; exclude `sqlite_*` and GPKG R-tree shadow tables) and extraction (`quote()`/hex). Name the pin owner. Fix 553. | `BD-113` |
| 5 | **P2 + P4** | **375** | No | 2264, 8104–8107, 12441, 12455 | `BD-082`: §12.6 sealed replay goes "through the sealer", but §27.7's socket has four calls and `BD-865` froze them (`INCOMPAT/TYPE`). | Either add a fifth `replay` call to §27.7 and `BD-865`'s frames, or make sealed replay an in-service path that reports only match/219 through `status`. | `BD-082`, `BD-865`, `BD-067` |
| 6 | **P4** | **374** | No | 7935–7938, 8118–8124, 8511, 8581, 9468, 12638 | `BD-081`: "request key" undefined, yet it decides 625 vs 627 and the "wrong caller" outcome (`TYPE/INCOMPAT`). | Define the key in §27.7 (fields, and whether the principal is part of it), add it to `ConfirmationRequest` or derive it, and fill the verbs.toml `idempotency` rule. | `BD-081`, `BD-865`, `BD-237` |
| 7 | **P3A** | **320** | **Yes** | 2832–2833, 3031–3036, 3080, 3873–3876, 12566 | `BD-163`: `ContrastFlip` margins have no K1 procedure; `StepOverride` cannot scale mortality or shift accretion; ADR-GROW-04's "climate class" ≠ `AccretionShift` (`TYPE/INCOMPAT`). | Align ADR-GROW-04 with `FlipAxis`. Either add `mortality_scale`/`accretion_shift` to `StepOverride` (`BD-151` and members), or move `ContrastFlip` margins to K2 `BD-184` and drop them from `BD-163`. | `BD-163`, `BD-151`, `BD-184` |
| 8 | **P3A** | **299** | **Yes** | 2723, 3143, 3491–3492, 12549 | `BD-168`: probe 1 runs `HurdleCensoredEiv`, which has no likelihood and no builder (`EXT/INCOMPAT/DW`). | Define it (zero-mass form, coupling with endpoint error and 0.1 in rounding, which ΔDBH is scored) and add it to `BD-167`, or restate probe 1 on `LatentEndpointEiv`. | `BD-168`, `BD-167` |
| 9 | **P3A + P3B** | **295** | No | 2760–2762, 2988–2989, 3245–3246, 3510–3511, 3622–3626, 10227–10228, 12584 | `BD-157`: an M0 K1 gate measures c_buck and t_table on the M1 K2 bucking DP (`DAG/LAYER`). | Time those terms on the X-B2-1 synthetic K1 kernel at M0 and state that, or move them to an M1 bead under `BD-192`. Give the M1 KILL-GROW-COST evaluation an M1 owner. | `BD-157`, `BD-192` |
| 9 | **P3A** | **295** | No | 2735–2741, 2806, 3115, 3527–3529 | `BD-169`: selection scope; mortality and ingrowth predictors; height b0 on site trees (`INCOMPAT`). | State whether selection runs per sub-model; list the mortality and plot-condition ingrowth covariates; say what b0 may use on site trees. | `BD-169` |
| 11 | **P3A** | **294** | No | 2734, 2742–2744, 3528, 3531–3533, 12554, 12574 | `BD-173`: no rule for the family posterior's 80% interval; inflation owner `BD-172` is not an ancestor (`DW/INCOMPAT`). | State the mixture interval (over the 64 draws or analytic; inflated members or not; the M-FVS-SN spread on FIA pairs). Add `BD-172` → `BD-173`. | `BD-173`, `BD-846`, `BD-172` |
| 12 | **P3A + P3B + P3C + P01** | **292** | No | 422–423, 2992, 3822, 3837–3845, 4137, 4186, 5982–5988, 6051, 6180, 10228–10229, 12562, 13084 | `BD-691`: a research bead builds a frozen K2 production enum that `BD-180` owns; `crew_cap: ResourceId` is K3 at M4; the §21.5 coupling is prose and an external citation; the lane owner is unrelated; no fixture criteria (`LAYER/INCOMPAT/EXT/DAG/DW`). | Decide the `FuelTreatment` owner (`BD-180` at M1, or an `experimental/` type with no FMT-REGIME-1 change). Use an S0 id for the crew. Define the fuel-stratum state, transition and decay, or scope `BD-691` out of §21.5. Depend on `BD-499`. Give each fixture an expected sign or interval. | `BD-691`, `BD-180`, `BD-643` |
| 13 | **P2 + P4** | **228** | No | 574–578, 977–979, 1764–1769, 5392–5395, 7905–7911, 8641–8642, 11674–11675, 12700 | `BD-260`: challenges are names only; the foil and the scored quantity have no spec or owner; freeze bead `BD-292` runs after the campaign (`TYPE/INCOMPAT/DAG`). | Type the three challenges (variant, magnitude, node and duration). Specify the single-global-posterior foil and the quantity scored at J, with an owner bead. Make `BD-292` an ancestor of `BD-260`, or fold the freeze into it. | `BD-260`, `BD-292`, `BD-293` |
| 14 | **P5A + P3C** | **200** | No | 7191, 9774, 9832, 9900, 11343–11351, 11361, 12974 | `BD-502`: the FA pin is `b91345bc…`, but the bead asserts the manifest at public `f32c64a610…`, a re-pin that must pass GATE-SUB-02 (`INCOMPAT/LAG`). | Pick one: assert the manifest at the pinned commit, or run the re-pin through GATE-SUB-02 before `BD-502` and update FF-FA-00 and §34.2. | `BD-502`, `BD-751`, `BD-508` |
| 15 | **P5A + PH** | **131** | No | 9858–9861, 9873, 9877–9878, 10405, 10620–10627, 10676, 12573, 12915, 12919 | `BD-467`: the worker ↔ forestry comparison has no closure-legal place or INV-SUB-1 crossing; `fs-matdb-store` and "equals" are undefined; `BD-781` is unrelated (`LAYER/INCOMPAT/DAG/EXT`). | State where the comparison runs and add its INV-SUB-1 row and FMT id (e.g. the worker emits a claim table that main compares). Add `BD-781` as an ancestor. Define the store query and the equality (bitwise or tolerance, unit mapping). | `BD-467`, `BD-463`, `BD-781` |
| 16 | **P4** | **90** | **Yes** | 8928–8937, 9005–9006, 9131–9133, 9188–9192 | `BD-400`: G-COI-ALLOC judges an untyped allocation and binds it into a release with no slot (`TYPE/INCOMPAT`). | Type the allocation (opportunity, funds, integer shares) and the cross-fund trade input; add the slot to `Release`/`ReleaseFenceInput`. | `BD-400`, `BD-396` |
| 17 | **P01 + P3A + PD** | **53** | No | 441, 3065–3067, 3415–3432, 3567–3574, 13072, 13477–13479 | `BD-638`: the VOI engine is single-measurement; no budget, set-valued or contingent problem type or exact oracle; unregistered fixtures; missing edge to the VOI beads (`TYPE/INCOMPAT/DW`). | Extend `VoiProblem` to a measurement set with a budget and a two-stage acquisition. Define the exact oracle as enumeration with D.9's EVSI. Register the mill-scale repair. Pin the fixtures. Depend on `BD-348`. | `BD-638`, `BD-221` |
| 18 | **P3B + P5B** | **49** | No | 4498–4504, 4885–4887, 10744–10746, 12606, 13605 | `BD-214`: the product-mix bridge is external-only (B5:146); REIT-MACRO-CHECK and the 10-K data have no bead (`EXT/DW/DAG`). | Write the bridge in §17.5 (weights, delivered-only selection, haul netting, the miss rule), and give REIT-MACRO-CHECK a capture bead (FMT-SNAP-1) as an ancestor. | `BD-214` |
| 19 | **P3A** | **48** | **Yes** | 2326, 2478–2480, 2649–2655, 13561 | `BD-470`: the event-count rule depends on an unselected `RefineFace` vs envelope choice and an undefined LCMS record (`DW/INCOMPAT`). | Give §13.4 a selection rule (e.g. refine when the envelope's area error bound exceeds a stated limit), and define an LCMS source record (connected patch per year, minimum size). | `BD-470`, `BD-146` |
| 20 | **P3C + beads** | **35** | No | 5908–5909, 5986, 6049–6050, 6180, 6204, 10182–10184, 12934 | `BD-474`: the bead's z0/d rejection contradicts ADR-LIFT-02; the windthrow model is deferred to an OPEN row that covers only the generator (`LAG/INCOMPAT/EXT/DW`). | Correct the bead: the 1 m cap is fs-atmo's. Give the windthrow equations and `WindExposureSpec` semantics their own OPEN row or §21.5 text. | `BD-474` |
| 21 | **P01 + P6_lead** | **4** | No | 453–467, 11681–11688, 13082 | WP-20 programs record an `EvidenceOutcome` with no container: no gate, no `KillId` and no `programs.toml` field (`TYPE`). | Add an outcome record (program, experiment, outcome, evidence) to `programs.toml` or a FMT id with an owner bead. | `BD-638`, `BD-639`, `BD-649` |
| 22 | **P01** | **3** | No | 118, 442, 13073 | `BD-639`: no cooperative-game model, multi-owner world or pass test (`TYPE/EXT/INCOMPAT`). | Specify the game, allocation rule, constraints and failure model plus a fixture world, or hold program D without a build bead until specified. | `BD-639` |
| 23 | **P4, P5A** | **0** | No | 8728, 8766, 8780, 9782 | `ADR-AUTH-01`, `ADR-AUTH-09` (and screen-found `ADR-AUTH-12`) give rejections without their own reasons; `ADR-SUB-01`'s *Why* carries one reason. | One short reason clause per rejection; a second reason in `ADR-SUB-01`'s *Why*. | — |
| — | **All parts** | **0** | Continuing | §8.3 | Prose 1,224,194 B, 17.7% over the 1,040,000 B soft cap; +20,766 B in R8 | Net reduction needs deduplication with a byte target; no part shrank in R8. | — |

**Rows by part file:**

| Part | Rows | Notes |
|---|---|---|
| `P01_lead` | 12 (§5.3 H), 17, 21, 22 | The WP-20 program rows in §5.3 carry three of the four `No`-grade defects. |
| `P2` | 2 (§12.4 record kind), 3, 5, 13 (§10.9) | |
| `P3A` | 7, 8, 9 (`BD-157`), 9 (`BD-169`), 11, 12 (§15.4), 17 (§14.8 VOI), 19 | The heaviest load again: 6 of 8 failing regression beads. |
| `P3B` | 9 (§17.4 side), 12 (§16.4 `ResourceId`), 18 | |
| `P3C` | 12 (§21.5), 14 (§25.1), 20 | |
| `P4` | 5, 6, 13 (§27.20), 16, 23 (§28 ADRs) | |
| `P5A` | 2 (§30.5 closure), 3 (§30.6, §30.11), 14 (§30.6, §34.2), 15, 23 (`ADR-SUB-01`) | |
| `P5B` | 2, 3 (§33.6 553 row), 18 (REIT-MACRO-CHECK) | |
| `P6_lead` | 3 (§36.1/§37 fallback rule), 21 (§36.1 `EvidenceOutcome`) | |
| `P7_lead` | 1 | |
| `PD_appendixD_lead` | 17 (D.9 as the oracle basis; no change needed) | |
| `PH_appendixH_lead` | 1 (H.1 `partners.toml` fields), 2 and 15 (new FMT ids), 3 (H.2 FMT-FCST-1/2 note) | |

### 9.4 Defect classes: new against persisting

**New in R8:**
1. **Repair seams on R8 text** (ranks 3, 7, 8, 16, 19). Each R8 fix added a consumer requirement or a rule whose
   producer side was not extended: `HurdleCensoredEiv`, the FMT-FCST-2 payload pointer, `StepOverride` without
   k/accretion, FMT-ALLOCRULE-1's untyped input, and the source-record rule. This is R5_RULES §5 class (1) again.
2. **Bead rows that contradict their section** (`BD-474` z0, `BD-502` pin, `BD-623` milestone). The bead text has
   drifted from §21/§31.3, §34.2 and §40.2.

**Persisting from R7's classes:**
- Engines, data sources, fallbacks and formats with no owner (ranks 2, 3, 13, 15, 17, 18, 21). This is now the
  largest class. No name-keyed checker sees it.
- Section-to-section contradictions (ranks 1, 5, 14, 20).
- Types or engines owned only at a later milestone or higher layer (ranks 9, 12).
- Unpinned gate predicates (ranks 9, 11, 19).

**Closed since R7:**
- inverted verb registration (R7 §9.3 class 1);
- stripped ADR reasons (R7 class 2), except three §28 ADRs that predate R6;
- schemas missing the field a test needs, for the two R7 cases (`partners.toml` grants; FMT-DIALECT-1 suppression).

---

## Method and reproducibility

- **Scripts** are in `$BUILD_SSD/tmp/probe8/scripts/`, all run with `python3 -I`:
  - `sample.py`: the uniform draw (seed `20261208`), with the R2–R5 and R7 lists and the regression set.
  - `q.py`: the shared read-only query helper (bead, ancestors, descendants, relation, grep, lines, sections,
    definitions, headings, blocked-bead unions). Milestones come from closer ancestry.
  - `dagstats.py`: orphans, closer coverage, first milestones, edge count, §42 id match.
  - `adr.py`, `adr_screen.py`, `adr_screen_all.py`: ADR text extraction and the whole-plan screen against
    `plan_after_R7.md`.
  - `word_churn_full.py`: per-section words and bytes.
  - `stats.py`: Wilson intervals. It reproduces R5's 3/20 → 0.052–0.360 and R7's 9/20 → 0.258–0.658.
- **Frozen outputs and timestamps (local, 2026-11-28):**

  | Output | Time |
  |---|---|
  | `plan.md`, `beads.tsv` | 22:51:45 |
  | `steady.md`, `word_churn.txt` | 22:51:53–54 |
  | `sample_out.txt` | 22:52:34 |
  | `verify_all.out` (with `verify/`) | 22:52:56 |
  | `suspicions.md` | 22:53:17, before any sampled section or ADR body was read |
  | `grading/BRIEF.md` | 22:54:45 |
  | `adr_screen.txt`, `word_churn_full.txt` | 22:57:08–24 |
  | grader files `grading/G1.md`–`G7.md` | 23:06:05–23:10:30 |
- **Grading:**
  - Bead grading was split across seven read-only graders, briefed in `grading/BRIEF.md` with the verdict scale, the
    independence rules, the `check_ownership` rule list and a "grep before calling it missing" rule.
  - Regression beads went to the grader covering their domain, with their R7 rows; fresh beads were graded from
    scratch. G1: `BD-046`, `116`, `039`, `070`, `260`, `293`. G2: `BD-157`, `163`, `166`, `169`, `173`. G3: `BD-168`,
    `177`, `470`, `144`. G4: `BD-081`, `302`, `400`, `082`, `085`, `339`, `406`. G5: `BD-197`, `210`, `484`, `516`,
    `214`, `474`, `502`. G6: `BD-097`, `113`, `422`, `467`. G7: `BD-620`, `623`, `638`, `639`, `691`.
  - I graded the 15 ADRs myself.
  - I re-checked every load-bearing defect behind each `Partly` and `No` verdict against the frozen plan, including
    the refutation greps. Examples:
    - no 10-K, EDGAR or REIT-MACRO bead (`BD-214`);
    - `BD-292` a descendant of `BD-260`, and no haul-shock variant (`plan:7905–7911`);
    - FMT-FCST-2 with no encoding text, and `BD-277` downstream of `BD-116`;
    - `RecordKind` and `Snapshot.witness` (`plan:2032–2033`, `2053–2055`);
    - the INV-SUB-1 rows and `BD-781` unrelated (`BD-467`);
    - `BD-627` an ancestor of `BD-623`;
    - `ResourceId`'s split block and `BD-474` unrelated (`BD-691`);
    - `BD-192` unrelated to `BD-157`.
  - I checked which defect texts are new in R8 by grepping `plan_after_R7.md` against the frozen plan (§9.2 column).
  - Local gaps reported by graders were spot-checked, not all re-verified.
  - The one grader verdict I changed is `BD-638` (No → Partly; reason in §1.1).
- **Deviation:** grader G5 deleted a scratch file it had created in `grading/` (header). No project file was touched.
