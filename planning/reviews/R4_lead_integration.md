# Round-4 integration report: `lead` (Parts 0, I, VI, VII, Appendices A–D, G–I, `assemble_plan.py`)

- **Files edited:** `planning/plan_parts/P01_lead.md`, `P6_lead.md`, `P7_lead.md`, `PA_appendixA_lead.md`,
  `PB_appendixB_lead.md`, `PC_appendixC_lead.md`, `PD_appendixD_lead.md`, `PG_glossary_lead.md`, `PH_appendixH_lead.md`,
  `PI_appendixI_lead.md`, `planning/tools/assemble_plan.py`, `planning/repro/appendix_d.py`.
- **Files created:** `planning/repro/r4_lead_checks.py`, `planning/reviews/R4_CROSS_PART_from_lead.md`,
  `planning/reviews/R4_lead_integration.md`.
- **Backups:** `$BUILD_SSD/tmp/r4lead/pre2/` (all 10 lead part files, `assemble_plan.py`, and
  `appendix_d.py` copied before the first edit). No non-lead part file or bead file was edited, and no file was
  deleted.
- **Inputs:** `planning/reviews/R4_cod_lead.md` (21 ranked changes), `planning/reviews/MO/R4_INTEGRATE_lead.md`,
  `planning/reviews/MO/R4_INTEGRATE_COMMON.md`, `planning/reviews/R3_RULES.md`, `planning/reviews/R4_RULES.md`,
  `planning/reviews/VALIDATION_PROBE_R3.md` §9, `planning/reviews/TYPES_R4.md`, `planning/reviews/R3_RECONCILE.md`,
  and `planning/reviews/R2_VERB_MAP.tsv`.
- **Concurrent activity observed:** During this integration, the P3C integrator concurrently updated `P3C.md` and added
  `"KILL-CARB-RENDER": ("GATE-CARB-01", "M3")` to `assemble_plan.py` `ARMS`. `P7_lead.md` §40.5 now cites
  `KILL-CARB-RENDER` directly, and the final verification run is clean (`problems=0`, `xref problems=0`).

---

## 1. Net bytes per part file (R4_RULES §2: ≤ 0 bytes per part)

| File | Part | Before (B) | After (B) | Delta (B) |
|---|---|---:|---:|---:|
| `P01_lead.md` | Part 0 + Part I | 39,767 | 36,682 | **−3,085** |
| `P6_lead.md` | Part VI | 20,186 | 18,992 | **−1,194** |
| `P7_lead.md` | Part VII | 19,495 | 17,157 | **−2,338** |
| `PA_appendixA_lead.md` | Appendix A | 9,161 | 8,968 | **−193** |
| `PB_appendixB_lead.md` | Appendix B | 6,492 | 5,861 | **−631** |
| `PC_appendixC_lead.md` | Appendix C | 21,506 | 21,290 | **−216** |
| `PD_appendixD_lead.md` | Appendix D | 11,149 | 10,468 | **−681** |
| `PG_glossary_lead.md` | Appendix G | 7,707 | 7,694 | **−13** |
| `PH_appendixH_lead.md` | Appendix H | 6,302 | 6,046 | **−256** |
| `PI_appendixI_lead.md` | Appendix I | 965 | 812 | **−153** |
| **Lead parts total** | **All lead parts** | **142,730** | **133,970** | **−8,760** |
| `planning/tools/assemble_plan.py` | Assembly tool | 27,166 | 27,501\* | +335\* |

\* Includes concurrent P3C addition of `"KILL-CARB-RENDER"` in `ARMS` (+45 B).

Every lead part group (and every individual lead part file) is strictly negative: Part 0+I −3,085 B, Part VI −1,194 B,
Part VII −2,338 B, Appendices −2,143 B. Assembled prose without §42 fell from `1,001,232 B` (`11,240` lines) at R4
start to `991,281 B` (`11,168` lines, including concurrent P3C edits), back under the `1,000,000 B` soft cap.

---

## 2. Re-derivations (`planning/repro/r4_lead_checks.py` and `appendix_d.py`)

**Numbers that failed to reproduce:** **None.** Every numeric claim applied from `R4_cod_lead.md` was independently
re-derived in stdlib-only `planning/repro/r4_lead_checks.py` (composite Simpson integration over `V ~ chi2(df)` and an
independent seeded 200,000-rep Monte Carlo for gamma weeks) with `drift=0`:

- **GATE-VALUE-01 (§2):**
  - 30-year 5% real annuity = `15.372451`; SNR at `$2.1/ac/yr` and paired SD `81.76 $/ac` = `0.394840`.
  - Normal planning: raw `n = 98.562818` → `99` pairs/condition, SE = `0.534540 $/ac/yr`, marginal power `0.975503`,
    joint lower bound `0.804026`, normal futility lower bounds `0.883809 / 0.454106 / 0.077103` at `$0 / $0.7 / $1.4`.
  - Exact `PairedT` (`df = n − 1`, `α_1 = 0.025`, `J = 8`, `α_f = α_1/8`):
    - `n = 99`: joint lower bound `0.785507` (`0.785368` with futility-first overlap) — short of `0.80`.
    - `n = 100`: joint lower bound `0.795228` (`0.795069` with overlap) — still short.
    - `n = 101`: joint lower bound `0.804350` under futility-first precedence (`0.804530` on `LB > 0` alone), design
      SE = `0.529221 $/ac/yr` (`0.529`).
    - At `n = 101`: `P(LB > 0)` at `$0` = `0.025000`; marginal pass bound at `$0.7` = `0.257862` (`0.258`; `0.257563`
      with overlap); union futility bound at `$2.1` = `0.025000`; single-contrast futility lower bounds =
      `0.876817 / 0.444981 / 0.075470` (`0.877 / 0.445 / 0.075`) at `$0 / $0.7 / $1.4`.
- **GATE-OPEX-01 (§2):**
  - `t_{0.95, 11} = 1.795885`; superseded 90% geometric-mean test passes with `P = 0.217310` at arithmetic mean `0.5`.
  - Exact 1D `chi2(11)` integration of Cox's approximate one-sided 95% bounds for 12 IID lognormal weeks (log-SD `0.3`):
    `P(pass) = 0.973079 / 0.061239` at mean `0.35 / 0.50`; `P(kill) = 0.038379 / 0.886167` at mean `1.00 / 1.30`.
  - Independent seeded gamma MC (`seed = 2026112804`, `200,000` reps, CV `0.3`, mean `0.50`): `9,413/200,000 = 0.047065`
    (MC SE `0.000474`), confirming `≈ 0.047`.
- **Tabular WA/BC KAT (§5.2):** `(120,000 − 20,000) / 2,000 = 50 USD/Scribner MBF`; `10,000 × 1.75 = 17,500 CAD`.
- **§1.4 baseline sensitivity & sums:** Gross `$69.60`; net cash `$16.600 / $30.449 / $43.886` across carry `$15–35`,
  reforestation `$300–450`, and `25–28`-year rotations (share multipliers `×1.367` to `×3.614`); robust central `8.56`,
  robust + market `14.26`, highs `55.4`.
- **§36.2 / App. D.6 & App. B.1:** `GATE-CAL-02` rerun alarm caps `83 / 80 / 76` and pass rates verified; CP upper
  bounds `0.049603 / 0.050144`; `0/20` 95% UB `0.139108`; `ESS/N` for `N = 2` is bounded in `[0.5, 1.0]`, reaching `0.5`
  only at degenerate weight `(1, 0)`.

---

## 3. Per-change dispositions (`R4_cod_lead.md` changes 1–21)

| # | Part | Disposition | Reason and modifications |
|---:|---|---|---|
| 1 | I (`P01_lead.md`) | **Applied with changes** | Applied exact `PairedT` arithmetic (`n = 101`, SE `0.529`, joint `≥ 0.804`, `0.258` at `$0.7`, futility-first `0.877/0.445/0.075`, fresh-world `i = 2` extension) and updated `GATE-VALUE-01` in `P01_lead.md` `PART-REGISTERS` and `appendix_d.py`. **Lead ruling #1:** rejected one-clause BET-6 compression; kept full claim, kill trigger with consequence, and gate. **Lead ruling #3:** cited §27.20 and `r4_lead_checks.py`, routing §27.20's `PairedT` test-law and `n` update to P4. |
| 2 | I (`P01_lead.md`) | **Applied with changes** | Applied frozen 12-week Shadow window, matched scope, pre-registered independence/lognormal model, approximate Cox arithmetic-mean bounds (`0.973/0.061`, gamma `0.047`, kill `0.038/0.886`), removal of post-hoc lag-1 reblocking, and descriptive no-claim fallback; updated `GATE-OPEX-01` and `KILL-OPEX-1` in `P01_lead.md` `PART-REGISTERS`. **Lead ruling #1:** rejected one-clause BET-8 compression; kept full claim, kill trigger with consequence, and gate. |
| 3 | I (`P01_lead.md`) | **Applied with changes** | Applied every Journey A–D verb/flag/refusal fix backed by `R2_VERB_MAP.tsv` and owner tables (`world open --shadow|--sim`, `--plan-line`, `effect status`, `world score card --baseline`, Sim fault fixture for `313/315/328/exit 9`, `decision inspect --one-screen`, `gym tasks`, `--budget`, `--async`, `613/627/610`, `plan packet/diff/status`, `310`, `data corpus build`, `data verify`, `license-check --export-path`, `330` direct promote refusal, `181`). **Lead ruling #2:** did *not* apply invented `--details` on `gym receipt show` or `--plan <draft>` on `fforest-authd authority ratify`; routed both contracts to P4. Kept §3.1 Owner row self-contained. |
| 4 | VII (`P7_lead.md`) | **Applied with changes** | Applied M0–M4 calendar-controlled exit separation, oracle-first M1 deliverables, M3/M4 disposition reporting, and removed redundant `<!-- GEN:KILLS-M0..M4 -->` lines. Kept all 124 exit-gate IDs spelled out verbatim inside `**Exit gates.**` blocks (avoiding `GATE-CARB-01/02`, `GATE-FIELD-01…03`, `GATE-ACCT-01/02`, and keeping `**Not M2 exit gates.**` as a bold terminator before `GATE-FSIM-01` and keeping `GATE-DATA-04` out of M4's exit-gate regex match) so `gen_beads.py` / `gate_beads.tsv` closure stays clean. Cited `KILL-CARB-RENDER` in §40.5 once P3C registered it concurrently. |
| 5 | VI (`P6_lead.md`, `assemble_plan.py`) | **Applied with changes** | Updated lead `PART-REGISTERS` (`GATE-VALUE-01`, `GATE-OPEX-01`, `GATE-LIVE-01` owner `§10.9`), updated `assemble_plan.py` `ARMS` (`KILL-GEO-1` now arms `GATE-GEO-01..03` and `GATE-LB-04` at `M2 (month 9)`; `KILL-GROW-COST` at `M0 M1 M2`; `KILL-DATA-01..03` ongoing clocks), fixed `ALIASES` duplicate note on `GATE-GROW-FAMILY-01`, updated §37 intro, and tightened RISK-12/RISK-14 while retaining self-contained rules/consequences. Routed non-lead `PART-REGISTERS` text updates to P3A, P3B, P3C, P4, P5A, P5B. |
| 6 | VII (`P7_lead.md`) | **Applied with changes** | Applied §40.1 closure/fail-closed `G-CEIL-1` row semantics (`Denied / Allowed / Requires`) and all §40.7 claim-ceiling scope fixes (including aligning Real execution to post-M4 under `INV-AUTH-16`). Preserved the exact `BD-330 closes M0, BD-349 M1, BD-348 M2, BD-499 M3 and BD-529 M4` sentence required by `EXIT_BEADS_RX` in `gen_beads.py` and `assemble_plan.py`, plus `FFOREST-REF-492`/`491` and Carbon `NotCalibratable` self-containment. |
| 7 | Apps (`PD_appendixD_lead.md`) | **Applied with changes** | Applied all Appendix D formula and ownership alignments (D.1 §15.1/§20 ownership + real/nominal matching; D.2 normal planning vs §27.20 `PairedT`; D.3 conditional validity; D.4 equal-size exchangeable clusters; D.5 bounded quarter update unit vs replay screen; D.6 IID trials + CAL-02 sharpness leg + `0.1391`; D.7 removed false hedging rationale and added zero-baseline undefined; D.8 atom-safe quantile optimizer and unseen-event nuance citing `ADR-RISK-01`; D.9 EVSI vs cost; D.10 equal-weight orthogonal arms + zero-denominator undefined; D.11 Doyle domain). Kept `§X, §Y` (never `§§`) and `GATE-GROW-VOI-01` / `BET-GYM-4` cites intact. |
| 8 | 0 (`P01_lead.md`) | **Applied with changes** | Applied implementable `GATE-REG-01` (`xtask check-registries`) bidirectional contract in §0.5 and tightened §0.1/§0.3 without losing scope/substrate/evidence self-containment. Deferred literal `FFOREST-REF-528` token in §0.5 until P5A registers it in §30.9 (`515–549` block) so `check_xrefs.py` remains at 0; routed `FFOREST-REF-528` allocation to P5A and the 6 uncited H.1 registry path literals to P2/P3A/P4/P5B. |
| 9 | VI (`P6_lead.md`) | **Applied with changes** | Applied full §36.1 schema upgrade (`Milestone`, `GateRun`, `GateDef` with `runs`/`arms`/`operating_curve`, `Verdict::NotApplicable`, `GateRecordId`, `GateMeasurementRecord` with `scope`/`milestone`/`command: Vec<String>`/`measurements`/`applicability_evidence`/`dispositions`), §30.6 P-8 JSON, `FFOREST-REF-240`/`259`, fail-closed closure, §36.2 scheduled vs defect reruns + failed-fixture regression retention, and §35.2 `OracleId` + `FFOREST-REF-218`. Placed `pub enum OracleId` (§35.2) and `pub type GateRecordId = Digest32;` (§36.1) in fenced Rust so `check_types.py` resolves them cleanly; kept §35.1 one-claim-type rule and §35.3 `registries/attacks.toml` cite. Updated `FMT-GATE-1` and `FMT-GATEREC-1` in `P6_lead.md` `PART-REGISTERS`. |
| 10 | I (`P01_lead.md`) | **Applied** | Pinned WA DNR (`USD 50/Scribner MBF` net) and BC appraisal (`CAD 17,500`) synthetic tabular KAT for `BD-336` in §5.2 (`r4_lead_checks.py`), with `FFOREST-REF-253` and `FFOREST-REF-107` negatives and `OPEN-FCST-4` / §40 ceiling pointer. |
| 11 | I (`P01_lead.md`) | **Applied with changes** | Removed repeated thesis prose in §1.1, §1.3, §1.4 closing, and §5.2; made `25–28-year rotations [A]` explicit in §1.4; tightened BET-4 while preserving `C062: KILL-FCST-1 is the likelier outcome` and full trigger/consequence. |
| 12 | VI (`P6_lead.md`, `assemble_plan.py`) | **Applied with changes** | Applied §39.2 `Host setup` M0/M2 split, `OPEN-AUTH-10` ownership with week-1 interim witness (`FFOREST-REF-225`), and matched REIT/TIMO G&A schedule for `OPEN-THESIS-2` (also synced in `P01_lead.md` `PART-REGISTERS`). Updated `assemble_plan.py` `GEN:OPEN` to filter `^Alias\b` rows so `OPEN-FCST-1` (and `OPEN-DATA-3` once P5B retires it) do not duplicate live OPENs in §39.3; routed `OPEN-DATA-3` retirement to P5B. |
| 13 | VII (`P7_lead.md`, `assemble_plan.py`) | **Applied with changes** | Tightened §41.1 intro and updated `assemble_plan.py` `critical_path()` to qualify generated §41.2 day estimates as work-only (excluding unlock waits, calendar evidence, and resource queues). Kept `gen_beads.py`'s dynamic computed closure count. |
| 14 | Apps (`PA/PB/PC/PG/PH/PI_*_lead.md`) | **Applied with changes** | Tightened App. A–C, H, I intros; fixed `M6` → `month 6` in App. A (`H-B4-C`) and App. B (#9); fixed reversed two-member `ESS/N` wording in App. B (#1); fixed `Absence class A0–A4` and added `ID families follow spine §S3.` in App. G; removed backticked `RuleId` from App. H.1 (resolving the lead's only `TYPES_R4.md` entry) while preserving `registries/kpis.toml` and `FA` table separation. Routed `FMT-SETTLE-1` to P2, `RuleId` S0 definition to P3A, and `FFOREST-REF-528` to P5A. |
| 15 | VI (`P6_lead.md`) | **Applied** | Scoped §35.4 balance witnesses (sources, sinks, storage), display-relabelling / fixed-per-acre volume doubling, and zero-price hold conditions. |
| 16 | I (`P01_lead.md`) | **Applied** | Stated `OPEN-THESIS-1` and `OPEN-THESIS-2` owners, M1 deadlines, and fail-closed defaults directly in §1.4. |
| 17 | VII (`P7_lead.md`) | **Applied** | Replaced implied wave-unlock ADR in §40.4 with explicit `ADR-SCOPE-02` (§31.4) and `GATE-SCOPE-01` alarm reference. |
| 18 | 0 (`P01_lead.md`) | **Applied** | Specified parseable `xtask check-close-reasons` grammar (`gate=<GateRecordId>` or `output=<hex> command=<nonempty argv JSON array>`) in §0.4. |
| 19 | VI (`P6_lead.md`) | **Applied** | Standardized user-facing end-to-end scripts on repository-root `e2e/` in §35.4. |
| 20 | I (`P01_lead.md`) | **Applied with changes** | Applied calendar-safe pinned `EVALID` + last two expected TTPT issues cutoff in BET-5 and `GATE-WEDGE-01` `PART-REGISTERS`, while retaining `< 20 TX counties / < 200 valid pairs`, `OPEN-DATA-1`, `> 50% suppressed`, and `KILL-DATA-01` fallback for self-containment. |
| 21 | VI (`P6_lead.md`) | **Applied** | Separated §36.2 generic statistical reruns (`2α` cap) from task/lane `α_i` ledgers (`GATE-VALUE-01`, forecast studies) and clarified that re-reading a running study spends nothing. |

---

## 4. Verification checks

| Check | Command | Result |
|---|---|---|
| Registers | `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` | **PASS** (`problems=0`; 1,226 unique IDs) |
| Assembly | `python3 -I planning/tools/assemble_plan.py --check` | **PASS** (`problems=0`; prose `991,239 B` / `11,166` lines) |
| Cross-references | `python3 -I planning/tools/check_xrefs.py --plan $BUILD_SSD/tmp/r4lead/plan_after.md` | **PASS** (`xref problems=0`: refs=0, ids=0, verbs=0, uncited=0) |
| Types | `python3 -I planning/tools/check_types.py --plan $BUILD_SSD/tmp/r4lead/plan_after.md` | **PASS** (`undefined=85`, down from `98` at R4 start; lead eliminated `OracleId` & `RuleId`, defined `GateRecordId`, added `0`; `HumanAct` in §25.4 is from concurrent P3C edit) |
| R4 repro script | `python3 -I planning/repro/r4_lead_checks.py` | **PASS** (`drift=0`, exit 0) |
| Appendix D repro | `python3 -I planning/repro/appendix_d.py` | **PASS** (`drift=0`, exit 0) |
| Width & backticks | `python3 -I $BUILD_SSD/tmp/r4lead/check_metrics.py` | **PASS** (`line/backtick issues=0`; all new/edited lines ≤ 118 chars, zero split backticks) |

---

## 5. Cross-part items routed (`planning/reviews/R4_CROSS_PART_from_lead.md`)

Full proposed text and rationales are in `planning/reviews/R4_CROSS_PART_from_lead.md`:
- **P4 (§27–§29):** §27.20 `PairedT` test-law / futility-first / `n = 101` update (Lead ruling #3); §27.19 `gym receipt show` pre-close detail flag for `610` and §28.15 `fforest-authd authority ratify` argument/approval contract (Lead ruling #2); §29.12 frozen journey templates, §27.15 tier-interaction zero-denominator rule, §28.16 post-M4 Real alignment; `KILL-GYM-7` / `KILL-AUTH-DEVIATE` register text; literal `registries/tasks.toml` and `registries/signature_acts.toml` cites.
- **P5A (§30, §34):** Allocate `FFOREST-REF-528 RegistryCitationMissing (exit 8)` in §30.9 (after which lead §0.5 replaces its prose pointer with `FFOREST-REF-528`); add no-admitted-pin M4 condition to `KILL-FA-BRIDGE` and update `scripts/e2e/fa_pin.sh` → `e2e/fa_pin.sh` in §34.3; confirm §30.6 P-8 covers `FMT-GATEREC-1`.
- **P3C (§22, §24):** Confirm whether `GATE-CARB-02` unpowered branches also arm P3C's newly registered `KILL-CARB-RENDER` (and tighten `KILL-CARB-CFBRANCH` register row); keep synthetic core `GATE-FIELD-01..03` distinct from tenant formats.
- **P2 (§7, §10, §12):** Register `FMT-SETTLE-1`; split `GATE-FCST-01` clocks, define strict due FIA roster + addendum for `GATE-FCST-02`, pin quarter default update unit and reconcile `540`/`546` & single-sale vs block-mean `231` in §10.9; align §12.4 S0 `OracleId`/`Milestone`/`GateRecordId`; cite literal `registries/refclass.toml` and `registries/ids.toml`.
- **P3A (§13–§15):** Expand §13.8 `KILL-GEO-1` prose & register row to cover `GATE-GEO-01..03` and `GATE-LB-04`; align §14.8 `KILL-GROW-LIFT` and `KILL-GROW-COST` M0 disposition; define S0 `RuleId` and cite literal `registries/elicitation_protocols.toml` in §15.4.
- **P3B (§19, §20, §26):** Name explicit CLI/consumer negative path for `FFOREST-REF-181`; record `GATE-MKT-03` no-informative-evidence disposition and `GATE-MKT-01` M4 publication rule; keep full FS-1 DCF fixture in §20; update `GATE-DEC-01` register text.
- **P5B (§33):** Retire `OPEN-DATA-3` into `OPEN-MKT-2` (`Alias of OPEN-MKT-2` prefix so `assemble_plan.py` hides it from §39.3); align `KILL-DATA-01..03` register text and TTPT archived-window cutoff in §33.10; specify Journey D staging/manifest handoff and literal `registries/mirror_identity.toml` cite in §33.7.

---

## 6. Bead items for the lead (no `planning/beads/` files edited)

Consolidating `R4_cod_lead.md`'s 39-bead sweep and `VALIDATION_PROBE_R3.md` §9 lead rows for the bead refresh pass:

- **Gate-record & close-reason verifier beads:**
  - `BD-007`, `BD-270`: update `GateDef` / `GateMeasurementRecord` goldens to the §36.1 schema (`GateRun`, `scope`, `milestone`, `command: Vec<String>`, `measurements: Digest32`, `Verdict::NotApplicable`, `applicability_evidence`, `dispositions`, P-8 canonical JSON, `GateRecordId`, `FFOREST-REF-240` / `259`).
  - `BD-008`, `BD-026`, `BD-300`: bind `xtask check-registries` to §0.5's exact path/owner-file locator and P5A's `FFOREST-REF-528` (exit 8); validate §36.1 scope closure (including `NotApplicable` evidence) in `BD-026` and row/owner/role bindings in `BD-300`.
  - `BD-009`: validate the §0.4 tagged close-reason grammar (`gate=<GateRecordId>` resolving to an actual same-scope record, or `output=<hex> command=<argv JSON>`), adding an open-row pass, well-formed nonexistent record negative, and collision naming both rows.
- **Arithmetic, threshold & fixture beads:**
  - `BD-263` (`GATE-VALUE-01`): update from `n = 99` normal planning to `n = 101` at toy SD under `PairedT`, discovery SD re-estimation before freeze, futility-first precedence (`0.877/0.445/0.075`), fresh-world `i = 2` extension only, and no-claim M2 outcome.
  - `BD-256` (`GATE-GYM-POWER-01`): separate budget-planning normal table from `PairedT` dry-run sizing and known-answer `n` for VALUE.
  - `BD-418` (`GATE-OPEX-01`): replace lag-1 data-dependent reblocking with §2's frozen 12-week model/window, approximate Cox operating curve (`0.973/0.061`, gamma `0.047`, kill `0.038/0.886`), and planted correlated-week + missing-benchmark no-claim negatives.
  - `BD-336`: verify §5.2's synthetic WA DNR (`USD 50/Scribner MBF`) and BC appraisal (`CAD 17,500`) tabular replay KAT with `FFOREST-REF-253` (missing NOTICE) and `FFOREST-REF-107` (unlabelled BF) negatives.
  - `BD-331`, `BD-332`, `BD-335`: align `GATE-WEDGE-01` valid pairs with §14.4 admissibility on pinned `EVALID` and last two expected TTPT issues cutoff.
  - `BD-053`: pin §8.7 calendar table version/fixture, source digest, and leap/year-end/as-of negatives (with P2).
- **Journey, oracle & scope-closure beads:**
  - `BD-087`, `BD-340`: model host/sealer-build invalidation via `GateRun` scope checks while retaining invalidated prior records.
  - `BD-142`: align `KILL-GEO-1` fallback across all four month-9 gates (`GATE-GEO-01..03`, `GATE-LB-04`).
  - `BD-248`: enforce §40.7 task/baseline scope so `FFOREST-REF-492` still fires if a `fs1-value-nipf` receipt is presented for robust headroom after a `GATE-VALUE-01` pass.
  - `BD-269`, `BD-314`, `BD-347`: align Journey B/A–D transcripts with pinned task/corpus IDs, role separation (`qual:admin` vs researcher), `613/627/610` recovery, and M1-only verbs in M1 templates.
  - `BD-271`, `BD-272`: bind testpit capture refusals (`FFOREST-REF-218` digest mismatch, `FFOREST-REF-526` unpinned oracle tool, exit 8 missing/self-oracle).
  - `BD-330`, `BD-348`, `BD-349`, `BD-499`, `BD-527`, `BD-529`: update milestone-exit outcomes to §36.1 scope closure, §40 separated claim vs exit dispositions (`GATE-FCST-02/03`, `GATE-MKT-03`, `GATE-VALUE-01`, `GATE-OPEX-01`, `GATE-REVIEW-01`, `KILL-CARB-RENDER` at M3, tested `KILL-FA-BRIDGE` fallback at M4, and consolidated §37 checked-at recording including `KILL-FIELD-1` in `BD-527`).
  - `BD-343`, `BD-344`, `BD-437`, `BD-495`, `BD-507`: align with §36.2 applicability/regression-fixture retention, §10.9 shared M3/M4 study ID, and §40.6 pin-qualified vs outbox fallback scopes.
- **Probe §9 structural bead items:**
  - Standardize `scripts/e2e/` → root `e2e/` (`§35.4`) in `BD-061`, `BD-067`, `BD-070`, `BD-081` (and any other `scripts/e2e/` rows).
  - Add new beads for `registries/claim_ceiling.toml` + `G-CEIL-1` (`FFOREST-REF-492`, plus `AboveCeiling` test in `BD-052`) and §30.6 P-8 canonical JSON codec (cited by `BD-464`, `BD-501`, `BD-504`).
  - De-duplicate shared test ownership (`504/505/506` recovery in `BD-503`; malformed/`538` in `BD-460`; no-claim `compile_fail` in `BD-052`; work-order/`420` in `BD-402`), fix `BD-065` "six-field" wording, and apply the 21 DAG edges from `ANCESTRY_R4.md`.

## 7. Late-routed items applied by the lead (from R4_CROSS_PART_from_P4.md, after this integration closed)

| Item | Part | Disposition |
|---|---|---|
| Journey B: `gym receipt show --details` before/after close, unchanged index/α/slots/spend on 627, exact retry | P01 §3.3 | Applied (verbs in R2_VERB_MAP rows 220/230; P4 §27.19) |
| Journey C: `fforest-authd authority ratify --plan <draft>`, §28.15 terminal approval, OS denial vs 330 | P01 §3.4 | Applied |
| App. D.3: normal quantiles are distinct from §27.20's exact-t register | PD | Applied (multipliers 1.27/1.69/2.31/2.80/3.30 re-derived) |
| App. D.10: population identity labelled; estimate is §27.15's bias-corrected v_S; zero denominator → Indeterminate | PD | Applied (1/3 known answer re-derived) |
| ADR-RISK-01 Why/Rejected carries retired ADR-GYM-10's evidence (+44.1 reused vs −0.3 fresh, PX-12, C080) | P3C §21.3 | Applied by lead (P3C integration had closed) |
| INV-OBL-3: epoch checked on the fence shared by reserve, release and dispatch, incl. FA Sent | P3C §23.5 | Applied by lead |
