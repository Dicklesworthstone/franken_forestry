# Review Round 1 (Gemini / `agy_1`) — Part-Level Review of `P2.md` (§7–§12) and `P3C.md` (§21–§25)

- **Reviewer:** Pane `agy_1` (Gemini family; author of `P5B.md` §33 + Appendices E–F, `B5`, `X2`, `X6`, `X7`, `WP-03`/`WP-13` beads)
- **Reviewed parts:** `planning/plan_parts/P2.md` (1,183 lines, post-`GATE-CAL-01` clustering update: §7–§12) and `planning/plan_parts/P3C.md` (1,150 lines, post-`123..129` renumbering & `421/422` retirement: §21–§25)
- **Governing baselines:** `planning/PLAN_SPINE.md`, `planning/brenner/analyses/ADJ_lead_X1-X7.md`, `planning/reviews/R1_rulings.md`, `planning/plan_parts/P3A.md`, `planning/plan_parts/P4.md`, and `planning/plan_parts/P5B.md`
- **Total proposed revisions:** **22** (cap: ≤ 25), ranked strictly most valuable first.
- **Companion P5B update completed first:** Added the verified USFS ECOMAP Ecological Subsections row (`S_USA.EcomapSubsections`, Cleland et al., GTR WO-76, `ECOMAP07`, `T1PublicDomain`, refresh cadence `"As needed"`, `Last-Modified: 2017-05-04`, all four URLs re-fetched live HTTP 200 OK on `2026-11-28`) to `planning/plan_parts/P5B.md` (`MVC-0`, Appendix E.2, and Appendix E.7).

## Executive Summary & Ranked Change Register

Both `P2.md` and `P3C.md` are unusually strong drafts (notably, `P2 §10.9`'s updated `GATE-CAL-01` world-clustered beta-binomial rule `R = max(50, ⌈20.5(1 + 11ρ_U)⌉)` and `P3C`'s renumbering of `140..146 → 123..129` already closed two large earlier issues). Independent re-derivation and full cross-part auditing against `P3A`, `P4`, `P5B`, `PLAN_SPINE`, and `R1_rulings.md` still uncover **high-value defects, verifiable arithmetic/overflow bugs, unresolved refusal/type collisions, and major architectural upgrades**:
1. **Verifiable arithmetic, overflow & factual bugs (all independently re-derived):**
   - `P3C:948` (`GATE-ACCT-02`: 9 classes × `n = 20`, `≥ 95%` catch & `≤ 5%` false) fails a target-performing `(0.95, 0.05)` system **99.6% of the time** ($0.7358^{18} = 0.0040$), and `P3C:737` (`GATE-FIELD-03`: `n = 100`, `≥ 95%` / `≤ 5%`) fails a target system **62.0% of the time** ($0.616^2 = 0.380$).
   - `P2:304` (`ForestTime { num: i64, den: NonZeroU32 }`) cannot represent a single microsecond (`1 / 86,400,000,000` = **20.1× `u32::MAX`**) and **overflows `NonZeroU32` on a single addition** of `1/365` day-count to `1 ms` (`lcm(365, 86,400,000) = 6.31×10⁹ > u32::MAX`).
   - `P3C:43-44` misstates LANDFIRE lag as *"17–21 months after year end"* (actual: `~9 mo` after year end; `17–21 mo` is post-Jan-1 registration `R`) and MTBS whole-year lag as *"24 months"* (actual: `21–33 mo`, `P02-C06`), while `P3C:110` cites `PX-7` (`Price-process arbitrage` in `P4`) instead of `PX-16` (*"No IDS polygon" read as healthy*).
   - `P2:703` (`GATE-CAL-01` pilot estimator `d̂ = 12·s²_w / (p̄(1 − p̄))`) divides by `0` (`NaN`) whenever a pilot has `p̄ ∈ {0, 1}`.
2. **Cross-part refusal, type & `R1_rulings.md` collisions:**
   - `P2 §11.4` (`epistemic` block & `Refusal` struct) has not yet absorbed `R1_rulings.md R-01` (`P5B §33.7`'s six provenance fields) or `R-06` (`fix_cmd` / `fix_hint` split).
   - `P2:433` still cites retired `FFOREST-REF-140` (`→ 123`), `P2:789-790` (`ADR-GUARD-02`) still lists `123–139` as free despite `P3C` (`123–129`) and `P3A` (`130–138`), and **9 semantic duplicate refusals with 4 exit-code conflicts** remain (`P3C 417/105–109`, `419/104`, `405/122`, `411/252`, `126/101`; `P2 120/252`, `227/258`, `101/701`, `490–491 vs 404/406/407`).
   - `P3C §24.4` re-declares `VolumeBasis` (conflating mass, stacked volume, solid volume, and Contract board feet in violation of `P2 §8`, and propagating it into `P5B`'s `dialects.toml`!) and a truncated `SendState` missing 4 states of `P4 §28.6` `EffectState`.
3. **High-impact security, correctness & architectural upgrades:** removing 30 m `nominal: CellId` from `P2`'s `FuzzedPoint` (`7 U.S.C. § 2276`); adding `determinism` to `KernelCtl` (`R-14`); returning conserved `StepWitness` & taking `StandSliceMut` in `fforest-hazard::damage`; fixing `Reg. 1.611-3(b)(2)` depletion & `§194` trust/multi-vintage schedules; deterministic byte-budgeted FA Workpaper splitting (`≤ 8,192 B`) with `part_idx` in `SlotKey`; `O(1)` `ProvenanceNode` (preventing DAG serialization blowup); strictly proper left-censored `CensoredAuction` CRPS; and lexical scoping of `G-NOCLAIM-1` to prevent Day-1 self-refusal on `P2`'s own disclaimer.

| Rank | ID | Target File & Section(s) | Category | Core Issue / Value Added |
|---|---|---|---|---|
| 1 | R2-01 | `P3C.md` §25.7, §24.7 | Factual Bug (Math) | Fix `GATE-ACCT-02` (99.6% false fail at spec over 9 classes) and `GATE-FIELD-03` (62% false fail at spec); enforce independent bias draws in `GATE-FIELD-02` |
| 2 | R2-02 | `P2.md` §8.5, §8.3, Register | Factual Bug (Overflow) | Fix `ForestTime { num: i64, den: NonZeroU32 }` overflow (`1 µs` = 20.1× `u32::MAX`; `1/365 + 1 ms` overflows `u32`) via `i64` µs + `ExactDaysRatio` |
| 3 | R2-03 | `P2.md` §11.3–11.5 | R1-Ruling / P5B Sync | Implement `R1_rulings.md R-01` (put `P5B §33.7`'s 6 provenance fields inside `§11.4` `epistemic` block) and `R-06` (`fix_cmd` + `fix_hint` on `Refusal`) |
| 4 | R2-04 | `P3C.md` §21.7, §22.7, §23.5, §24.5; `P2.md` §7.5, §9.4–5, §10.8, §11.3–5 | Cross-Part / Exit Conflicts | Enforce `R1_rulings.md` refusal ownership across 9 duplicates & 4 exit-code conflicts; fix `P2:433` (`140→123`), `P2 ADR-GUARD-02` free range, and `490–491` |
| 5 | R2-05 | `P3C.md` §24.3–24.4 | Cross-Part Type Conflict | Eliminate duplicate `VolumeBasis` (violates `P2 §8` mass/volume/BF split & pollutes `P5B` `dialects.toml`) and truncated `SendState` (drops 4 states of `P4` `EffectState`) |
| 6 | R2-06 | `P2.md` §9.4 | Security / `7 U.S.C. § 2276` | Remove 30 m `nominal: CellId` from `FuzzedPoint` (replace with `CoarseSupport ≥ 2 km` / `Fips`) so main kernels cannot leak FIA plot cells by type |
| 7 | R2-07 | `P3C.md` §21.1, §21.4, §22.3, §23.4, §23.6; `P2.md` §9–11 | Factual / Anchor Bugs | Fix wrong LANDFIRE/MTBS lags (`~9 mo` & `21–33 mo`), `PX-7 → PX-16`, `Sovereign` `§10 → §28.11/App F.3` + `PossessionMode`, and stale `INV-B7/B2`/`OPEN-B7` IDs |
| 8 | R2-08 | `P2.md` §12.4 | Architecture / R-14 Sync | Add `determinism: DeterminismClass` to `KernelCtl` and align §12.4 table with `R1_rulings.md R-14` (`BitwisePortable` via `det/extended.rs` default) |
| 9 | R2-09 | `P3C.md` §21.6, §21.7 | Architecture / F-11 Mass | Return conserved `StepWitness` (live→salvageable/dead/consumed) & accept `StandSliceMut` in `fforest-hazard::damage` so `F-11` closes across disturbances |
| 10 | R2-10 | `P3C.md` §25.1, §25.4, §25.5 | Domain / Tax Accuracy | Fix `depletion_unit` to full-year `Reg. 1.611-3(b)(2)` formula + immature recruitment conservation (`INV-ACCT-4`); fix `§194` trust amortization & multi-vintage tracking |
| 11 | R2-11 | `P3C.md` §25.3, §25.7 | Reliability / Idempotency | Make FA external-subledger Workpaper splitting deterministic & byte-budgeted (`≤ 128` rows AND `≤ 8,192 B`) with `part_idx` in `SlotKey` |
| 12 | R2-12 | `P2.md` §10.6, §10.9, §7.6 | Cross-Part / P5B & P4 Sync | Add `OutcomeVintageRule` to `ForecastRecord`, require `is_observation` on World resolutions, deduplicate `OPEN-FCST-1`/`OPEN-AUTH-10` & `OPEN-CLAIM-1`/`OPEN-RISK-2` |
| 13 | R2-13 | `P2.md` §12.4, §12.5 | Durability / Integrity | Add per-record CRC32C framing to primary `FMT-LEDGER-1` segments + CAS root-pinning rule preventing `DanglingReference` |
| 14 | R2-14 | `P3C.md` §23.4, §23.5 | Architecture / Modeling | Change `Requirement.effect` → `effects: Vec<RequirementEffect>` (multi-effect permits) and link `G-OBL-2` (`ReliefPending`) explicitly to `§28.7` send recheck |
| 15 | R2-15 | `P3C.md` §21.8, §22.4, §23.4, §24.6, §25.5 | Ergonomics / GATE-ENV-01 | Fix unregistered verbs (`hazard placement/vintage show`, `effect release → execute`), split `fix_cmd`/`fix_hint`, link `protocols/requirements/tax_rules.toml` to §29.4 |
| 16 | R2-16 | `P2.md` §7.4; `P3C.md` §22.4 | Perf / Epistemic Consistency | Store `O(1)` `ProvenanceNode` (not recursive `ProvenanceDag`) in `Claim` to avoid exponential bloat; align `Derived` vs `ModelledCalibrated` plot+card class via `NL-2/NL-13` |
| 17 | R2-17 | `P2.md` §10.6 | Statistical Rigor | Specify strictly proper left-censored `CensoredAuction` CRPS (preventing conditional-on-sold CRPS gaming on BCTS/WA DNR) |
| 18 | R2-18 | `P2.md` §11.5 | Reliability / Day-1 Safety | Scope `G-NOCLAIM-1` lexically (narrative prose only; exempt mandatory `NoClaimFlags` disclaimer, schema keys, refusal names) to prevent Day-1 self-refusal |
| 19 | R2-19 | `P3C.md` §21.4, §21.6 | Architecture / P3A Wiring | Pin Generalized Pareto (GPD) POT tail family with shape UU on `ClusteredHazardGenerator` and wire windthrow placement to `P3A`'s `Adjacency.bearing_ddeg` |
| 20 | R2-20 | `P3C.md` §22.6 | Domain Depth / Economics | Track vintage-block buffer balance vs landowner cash-replacement liability (avoidable vs unavoidable reversal asymmetry under CAR v5.1) |
| 21 | R2-21 | `P2.md` §8.4 | Correctness / Auditability | Define explicit `RoundingRule` (`HalfToEven`, `HalfAwayFromZero`, `OutwardBound`, `TruncateTowardZero`) in `fforest-core::money` for `INV-MONEY-1` & `FFOREST-REF-121` |
| 22 | R2-22 | `P2.md` §10.9 | Numerical Edge Case | Guard `GATE-CAL-01`'s brand-new pilot estimator `d̂ = 12·s²_w / (p̄(1 − p̄))` against `0/0` (`NaN`) when `p̄ ∈ {0, 1}` and specify `R_p − 1` unbiased variance |

---

## Detailed Proposed Changes (Ranked Most Valuable First)

### 1. [R2-01] Fix broken statistical gate sizing in `P3C` (`GATE-ACCT-02` 99.6% false fail, `GATE-FIELD-03` 62% false fail, `GATE-FIELD-02` unclustered sales)

- **Target:** `planning/plan_parts/P3C.md:736-743`, `948`
- **Category:** Demonstrably Wrong Gate Arithmetic (Re-Derived by Exact Binomial)
- **Detailed Rationale:**
  Three `P3C` gates commit the classic "acceptance threshold set equal to the target rate" or unclustered-sample error:
  1. **`GATE-ACCT-02` (`P3C:948`):** *"each QoE class caught ≥ 95% (n ≥ 20 per class); false flags ≤ 5% | 9 classes."*
     - At `n = 20`, `≥ 95%` means `≥ 19/20` and `≤ 5%` means `≤ 1/20`.
     - **Exact binomial re-derivation (`verify_p2_p3c.py`):** For a system performing **at spec** (`p_catch = 0.95`, `q_false = 0.05`), one arm passes with $P(X \ge 19 \mid 20, 0.95) = 0.3585 + 0.3774 = 0.7358$. Requiring ALL 9 catch arms AND ALL 9 false-flag arms to pass simultaneously gives **$0.7358^{18} = 0.0040$ (99.6% false-fail probability!!)**. Even an excellent `(0.98, 0.02)` detector passes jointly only **$0.9401^{18} = 0.329$ (67.1% false fail!)**. Worse, `19/20` at `n = 20` only bounds true catch above **`0.784`** (95% Clopper–Pearson) and false rate below **`0.216`**.
     - **Fix:** Split deterministic structural QoE checks (must pass `20/20` catch and `0/20` false per class = `180/180` pooled, 95% UB `< 1.65%`) from noisy/perturbed QoE fixtures (`n = 60` per class, pass `≥ 56/60` [`93.3%`] and `≤ 4/60` [`6.7%`]: at `(0.98, 0.02)`, all-9 catch passes with `0.939`, while a poor `0.80` detector passes a class with only `0.0039`).
  2. **`GATE-FIELD-03` (`P3C:737`):** *"tick-and-flick flags ≥ 95% of planted perfect-pass sets; false flags ≤ 5% | n ≥ 100 per arm."*
     - **Exact binomial re-derivation:** At `(0.95, 0.05)`, $P(X \ge 95 \mid 100, 0.95) = 0.6160$ and $P(Y \le 5 \mid 100, 0.05) = 0.6160$, so **joint pass = `0.380` (62% false fail!)**. At operating point `(0.98, 0.02)`, joint pass = **`0.969`**, while a poor `(0.90, 0.10)` detector passes jointly with **`0.0033`**. State the operating-point arithmetic explicitly!
  3. **`GATE-FIELD-02` (`P3C:736`):** *"90% intervals cover planted biases at 0.85–0.95; unidentifiable splits refused | ≥ 200 sales."*
     - `P([170,190] | 0.90) = 0.987` and `P([170,190] | 0.80) = 0.043` hold **only if the 200 sales have independent planted biases** (one per world / cruiser-mill pair), not 200 sales sharing a single cruiser bias where `n_eff ≈ 1`!

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -736,8 +736,11 @@
-| GATE-FIELD-02 | 90% intervals cover planted biases at 0.85–0.95; unidentifiable splits refused | ≥ 200 sales | M3 |
-| GATE-FIELD-03 | tick-and-flick flags ≥ 95% of planted perfect-pass sets; false flags ≤ 5% | n ≥ 100 per arm | M3 |
+| GATE-FIELD-02 | 90% intervals cover planted biases at 0.85–0.95; unidentifiable splits refused | ≥ 200 independent bias draws (1 per world/cruiser-mill pair; P(pass\|0.90)=0.987, \|0.80=0.043) | M3 |
+| GATE-FIELD-03 | tick-and-flick flags ≥ 95/100 planted perfect-pass sets; ≤ 5/100 false flags | n ≥ 100/arm: P(pass\|0.98,0.02)=0.969; \|0.90,0.10=0.0033 (0.380 at 0.95,0.05) | M3 |
 | GATE-FIELD-04 | alias of GATE-EFFECT-01 (P4 §28): one run, one record, field sends included | as §28 | M2 |
 
 - **Gate notes.** GATE-FIELD-01 also requires report counts to equal input counts. GATE-FIELD-03's realistic arm uses
-  audited pass rates of 88–97% (R6:206). Both run at M3, because harvester and telematics formats are [U]
-  (OPEN-FIELD-1) and need a tenant (OPEN-FIELD-2). GATE-FIELD-04 is an alias of GATE-EFFECT-01: field sends use §28's
+  audited pass rates of 88–97% (R6:206); its threshold targets a ≥ 0.98 catch / ≤ 0.02 false operating point so
+  joint pass probability is 0.969 rather than 0.380 at (0.95, 0.05). GATE-FIELD-02 draws independent planted
+  biases per replicate so sales sharing one cruiser do not collapse `n_eff`. Both run at M3, because harvester
+  and telematics formats are [U] (OPEN-FIELD-1) and need a tenant (OPEN-FIELD-2). GATE-FIELD-04 is an alias of
+  GATE-EFFECT-01: field sends use §28's
   ledger, so one run and one record cover them.
@@ -948,1 +951,1 @@
-| GATE-ACCT-02 | each QoE class caught ≥ 95% (n ≥ 20 per class); false flags ≤ 5% | 9 classes | M4 |
+| GATE-ACCT-02 | deterministic QoE fixtures 20/20 catch & 0/20 false per class (180/180 pooled, 95% UB < 1.65%); noisy/perturbed arm ≥ 56/60 catch & ≤ 4/60 false per class | 9 classes (exact binom: at p=0.98, all-9 catch P=0.939; P(≥56\|0.80)=0.004; n=20 at ≥19/20 fails a 0.95/0.05 system 99.6% of the time) | M4 |
```

---

### 2. [R2-02] Fix `ForestTime { num: i64, den: NonZeroU32 }` denominator overflow bug in `P2 §8.5`

- **Target:** `planning/plan_parts/P2.md:249-250`, `303-304`, `1013`
- **Category:** Demonstrably Wrong Representation / Guaranteed Runtime Overflow
- **Detailed Rationale:**
  `P2.md:303-304` defines `ForestTime` as an exact rational count of days: `pub struct ForestTime { num: i64, den: NonZeroU32 }`.
  **Exact verification (`verify_p2_p3c_part2.py`):** `u32::MAX = 4,294,967,295`.
  1. A **single microsecond timestamp** (e.g., an auction close, RFC 3161 witness, or scale ticket `collected` stamp) is `1 / 86,400,000,000` day — denominator `8.64×10¹⁰` = **`20.12× u32::MAX` (completely unrepresentable in `NonZeroU32`!)**.
  2. Even at **millisecond precision** (`1 / 86,400,000` day), adding a single Act/365 annual fraction (`1/365`) yields $\mathrm{lcm}(365, 86{,}400{,}000) = 6{,}307{,}200{,}000 = \mathbf{1.47\times\text{u32::MAX}}$ — **instant overflow!** Adding a leap-year fraction (`1/366`) yields $5.27\times 10^9 = \mathbf{1.23\times\text{u32::MAX}}$, and combining `1/365`, `1/366`, `1/7`, `1 ms` gives $13.47\times 10^9 = \mathbf{3.14\times\text{u32::MAX}}$!
  3. **Clean Rust fix:** Separate exact **timestamps** from exact **rational discounting ratios**:
     - `pub struct ForestTime(pub i64);` = exact **microseconds** since `1970-01-01T00:00:00 UTC` (covers **`±292,277` years** with `O(1)` exact comparison, zero LCM growth, and exact representation of days, hours, minutes, seconds, ms, and µs!).
     - `pub struct ExactDaysRatio { pub num: i128, pub den: NonZeroU64 }` for Act/365, Act/366, and multi-year discounting intervals (checked arithmetic, never overflows over 60+ year horizons).

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -249,2 +249,4 @@
-- **ADR-TIME-01. `ForestTime` is an exact rational count of days.** Why: exact ordering at any sub-day split and
-  exact duration sums, so replay digests carry no float drift (B3:630).
+- **ADR-TIME-01. `ForestTime` is an exact fixed-quantum integer (`i64` microseconds since 1970-01-01T00:00 UTC),
+  paired with `ExactDaysRatio { num: i128, den: NonZeroU64 }` for day-count discounting fractions.** Why: exact O(1)
+  ordering over ±292,000 years with zero float drift and zero rational-LCM overflow (`1 µs` = `1/8.64e10` day
+  exceeds `u32::MAX` by 20×, and `lcm(365, 86_400_000)` overflows `u32` on a single addition; B3:630).
@@ -303,2 +305,4 @@
-/// Exact days since 1970-01-01T00:00 UTC; normalized num/den; ordered by i128 cross-multiplication.
-pub struct ForestTime { num: i64, den: NonZeroU32 }
+/// Exact microseconds since 1970-01-01T00:00:00 UTC (±292,277 yr); exact O(1) order, zero LCM blowup.
+pub struct ForestTime(pub i64);
+/// Exact rational day fraction (Act/365, Act/366, growth-period ratios); checked arithmetic.
+pub struct ExactDaysRatio { pub num: i128, pub den: NonZeroU64 }
@@ -1013,1 +1017,1 @@
-ADR-TIME-01 | ForestTime is exact rational days; no floats, no chrono | §8.3
+ADR-TIME-01 | ForestTime is exact i64 microseconds + ExactDaysRatio (i128/NonZeroU64); no floats, no chrono | §8.3
```

---

### 3. [R2-03] Implement `R1_rulings.md R-01` (`P5B §33.7` six provenance fields inside `P2 §11.4` `epistemic` block) and `R-06` (`fix_cmd` + `fix_hint` on `Refusal`)

- **Target:** `planning/plan_parts/P2.md:795-805`, `828-830`, `853-855`
- **Category:** Binding `R1_rulings.md` & `P5B §33.7` Cross-Part Integration
- **Detailed Rationale:**
  1. `R1_rulings.md:11` (`R-01`) ruled: *"FMT-ENV-1 places P5B §33.7's six provenance fields inside the envelope's epistemic data summary, which is defined in P2 §11."* Currently `P2:828-829`'s `epistemic` block omits all six (`synthetic`, `mvc_tier`, `license_ceiling`, `confidentiality_join`, `notice_digest`, `coverage_gaps`). Adding them directly into `P2 §11.4` and `INV-ENV-2` ensures every CLI/MCP envelope carries licence, synthetic-origin, confidentiality, and coverage-gap taint automatically.
  2. `R1_rulings.md:16` (`R-06`) ruled: *"Every `fix` command must be a registered verb. Split `fix_cmd` (a parseable command) from `fix_hint` (prose)."* `P2:803` still types `pub fix: Command` with no `fix_hint: String` and no `Option<Command>` for refusals whose lawful fix is `"none"` (e.g., `FFOREST-REF-608`, `603`, `622`). Updating `Refusal` in `P2 §11.4` aligns `fforest-core::refusal` with `R-06` and `GATE-ENV-01`.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -795,2 +795,4 @@
 - **ADR-GUARD-05. The envelope carries an epistemic summary of `data`:** weakest class and colour, states, UU forms,
-  calibration flags, families and absence classes, so an agent need not parse every claim to find an `Assertion`.
+  calibration flags, families, absence classes, and §33.7's six data-provenance fields (`synthetic`, `mvc_tier`,
+  `license_ceiling`, `confidentiality_join`, `notice_digest`, `coverage_gaps`; R1_rulings R-01), so an agent need
+  not parse every claim to detect an `Assertion`, synthetic fixture or `T2` attribution obligation.
@@ -801,3 +803,5 @@
 pub struct Refusal { pub code: RefusalCode,   // FFOREST-REF-nnn; exit comes from the registry row
     pub what: String, pub where_: Locator, pub why: RegistryRef,
-    pub fix: Command, pub alternatives: Vec<Command>, pub docs: DocAnchor }  // fix: cheapest lawful path
+    pub fix_cmd: Option<Command>,             // strictly parses against registries/verbs.toml, or None (GATE-ENV-01)
+    pub fix_hint: String,                     // concise prose guidance; never mixed into fix_cmd (R1_rulings R-06)
+    pub alternatives: Vec<Command>, pub docs: DocAnchor }
@@ -828,2 +831,4 @@
  "epistemic":{"weakest_class":"ModelledUncalibrated","weakest_color":"Estimated","states":["estimated"],
-              "uu":["FlipMargin"],"calibration":["Uncalibrated"],"families":["World"],"absence":[]},
+              "uu":["FlipMargin"],"calibration":["Uncalibrated"],"families":["World"],"absence":[],
+              "synthetic":true,"mvc_tier":"mvc0","license_ceiling":"T1","confidentiality_join":"Public",
+              "notice_digest":null,"coverage_gaps":[]},
@@ -853,2 +858,3 @@
 - **INV-ENV-2.** No bare number appears in `data`; the `epistemic` summary equals the fold of NL-1, NL-2 and NL-5
-  over the claims in `data`.
+  plus the §33.5 licence/confidentiality/synthetic join (`INV-DATA-1`) over the claims in `data` (`notice_digest`
+  required whenever `license_ceiling == "T2"`).
```

---

### 4. [R2-04] Enforce `R1_rulings.md` refusal ownership across 9 semantic duplicates & 4 exit-code conflicts, fix `P2:433` (`140→123`) & `ADR-GUARD-02` free range, and assign `490–491`

- **Target:** `planning/plan_parts/P3C.md:194-196`, `396`, `565-569`, `712-717`; `planning/plan_parts/P2.md:1-4`, `173`, `433`, `454-459`, `650-651`, `789-790`, `809-810`, `849`, `1097`, `1113`, `1133`
- **Category:** Cross-Part Refusal Deduplication & Exit-Code Conflicts (`R1_rulings.md`, `PLAN_SPINE §S10`, `INTEGRATION_NOTES #15`)
- **Detailed Rationale:**
  While `P3C` already renumbered `140..146 → 123..129` and retired `421/422` into `P4 315/314`, two stale references remain in `P2`, AND **9 semantic duplicates with 4 exit-code conflicts** still violate `R1_rulings.md:38-43` (Data lane = `P5B`; Units/cards = `P2 §8`; Authority/effects = `P4`; FA bridge = `P3C 501–512`):
  1. **Stale `P2` references to `P3C` & `P3A` blocks:** `P2:433` still cites `§21 (FFOREST-REF-140)` (which is `P3A IllegalActionSequence`, not `P3C 123 TailFromMarginals`!), and `P2:789-790` (`ADR-GUARD-02`) still claims `123–139` stay free even though `P3C` holds `123–129` and `P3A` holds `130–138`!
  2. **`P3C 417 VolumeBasisConversion`** duplicates `P2 §8`'s **`105/106/109`** (`R1_rulings.md:41`); **`P3C 419 LoadJoinNotIdentified`** duplicates `P2 104 NonIdentifiable`; **`P3C 405 NegativeOutsideSurveyExtent`** duplicates `P2 122 AbsenceNotEvidence`; **`P3C 126 CarbonPoolNotConserved` (exit 3)** duplicates `P2 101 ConservationResidual` (**exit 8** verification failure, aligned with `P3A 130/701`!).
  3. **`P3C 411 RealNationInSyntheticWorld` (exit 3) vs `P5B 252` (exit 7):** Attributing synthetic harvests/tenures to a real First Nation is a **safety/sovereignty wall breach (exit 7)** in `P5B:257, 272`, never exit 3! Upgrade `411` to **exit 7**.
  4. **`P2 120 SubFuzzJoin` (`P2:454`: *"plot-to-imagery match"*, exit 3) vs `P5B 252` (exit 7):** `R1_rulings.md R-04` ruled statutory `7 U.S.C. § 2276` FIA plot-to-imagery/lidar de-fuzzing emits `P5B 252` (**exit 7**)! Scope `120` strictly to non-statutory fuzzed supports.
  5. **`P2 227 ResolutionSnapshotUnpinned` (exit 3) vs `P5B 258 VintageOrRevisionConflict` (exit 6):** Same trigger, conflicting exit (`3` vs `6`). Retire `227` in favor of `P5B 258` (**exit 6**).
  6. **4xx Part II / III consolidation:** Assign `FFOREST-REF-490 UnbudgetedUnknowns` and `FFOREST-REF-491 NoClaimWording` (`INTEGRATION_NOTES #15`) and subsume `P3C 404/406/407` cleanly.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -194,3 +194,3 @@
-| FFOREST-REF-404 | G-RISK-7 | TailWithoutUu | 3 | attach a REFCLASS row or a flip margin |
-| FFOREST-REF-405 | G-RISK-3 | NegativeOutsideSurveyExtent | 3 | ingest the survey extent layer |
-| FFOREST-REF-406 | G-RISK-1 | SafetyLabelRefused | 3 | render the hazard claim with its state |
+| FFOREST-REF-490 *(§7.5)* | G-RISK-7 / G-UU | UnbudgetedUnknowns *(tail)* | 3 | `none` / attach a registered REFCLASS row or FlipMargin |
+| FFOREST-REF-122 *(§7.5)* | G-RISK-3 / G-ABS | AbsenceNotEvidence | 3 | `fforest data quarantine` / ingest the survey extent layer |
+| FFOREST-REF-491 *(§11.5)* | G-RISK-1 / G-NOCLAIM-1 | NoClaimWording *(safety label)* | 3 | `fforest claim show <id>` / render hazard claim with its state |
@@ -396,1 +396,1 @@
-| FFOREST-REF-126 | G-CARB-5 | CarbonPoolNotConserved | 3 | show the pool residual |
+| FFOREST-REF-101 *(§9.5)* | G-CARB-5 | ConservationResidual *(carbon pool; supersedes 126)* | 8 | `none` / inspect pool residual in refusal payload |
@@ -565,5 +565,5 @@
-| FFOREST-REF-407 | G-OBL-1 | ComplianceWordRefused | 3 | `fforest req matrix --unit U` |
+| FFOREST-REF-491 *(§11.5)* | G-OBL-1 / G-NOCLAIM-1 | NoClaimWording *(compliance word)* | 3 | `fforest req matrix --unit U` / render evidence states, never verdicts |
 | FFOREST-REF-408 | G-OBL-3 | LegalConstraintPriced | 3 | declare it as a hard constraint |
 | FFOREST-REF-409 | G-OBL-3 | PlanCrossesRequirement | 7 | replan, or record a variance HumanAct |
 | FFOREST-REF-410 | G-SOV-1 | SovereignDataWithoutAgreement | 7 | obtain a Nation-issued agreement token |
-| FFOREST-REF-411 | G-SOV-2 | RealNationInSyntheticWorld | 3 | use a synthetic Nation id |
+| FFOREST-REF-411 | G-SOV-2 | RealNationInSyntheticWorld *(aligned with §33.6 REF-252)* | 7 | `none` / use a synthetic Nation id (`Analog-Nation-*`) |
@@ -712,4 +712,4 @@
-| FFOREST-REF-417 | VolumeBasisConversion | 3 | cite a registered conversion claim |
+| FFOREST-REF-105/106/109 *(§8.6)* | BasisMismatch / LogRuleMix / UnregisteredConversion | 3 | `fforest units cards --from <m> --to <m>` / cite a registered card |
 | FFOREST-REF-418 | AgentExtractionNotReconciled | 3 | adopt it, or reconcile against a source |
-| FFOREST-REF-419 | LoadJoinNotIdentified | 3 | take the named separating measurement |
+| FFOREST-REF-104 *(§7.5)* | NonIdentifiable *(load join)* | 3 | `fforest field reconcile --sale <S>` / take the named separating measurement |
 | FFOREST-REF-420 | MachineCommandRefused | 7 | issue a work-order document |
```

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -1,4 +1,4 @@
-SPINE-CONFLICT (ownership gap, not a contradiction): spine §S10 puts "unbudgeted unknowns" and "no-claim flags" in
-the 4xx block owned by Part III, while §S8 puts the UU guard (§7) and the six flags (§11) in Part II. This part
-defines G-UU and G-NOCLAIM-1 but allocates no 4xx number. It names the refusals `UnbudgetedUnknowns` and
-`NoClaimWording` and leaves their numbers to §21–§23 and Appendix I. Suggested: reserve 490–499 for Part II limits.
+NOTE (reconciled per INTEGRATION_NOTES #15): sub-block 490–499 inside spine §S10's 4xx claim-limit block is
+reserved for Part II global claim-limit guards (`FFOREST-REF-490 UnbudgetedUnknowns`, `FFOREST-REF-491
+NoClaimWording`); §21–§23 domain guards (`G-RISK-1/7`, `G-OBL-1`) cite them.
@@ -173,1 +173,1 @@
-| G-UU | A decision-facing claim lacks one admissible UU term, or an ε lacks a RefClass | `UnbudgetedUnknowns` (4xx) |
+| G-UU | A decision-facing claim lacks one admissible UU term, or an ε lacks a RefClass | 490 UnbudgetedUnknowns |
@@ -433,1 +433,1 @@
-| Per-stand quantiles → ownership quantile | Never; joint draws on r only | §21 (FFOREST-REF-140) |
+| Per-stand quantiles → ownership quantile | Never; joint draws on r only | §21 (FFOREST-REF-123) |
@@ -454,5 +454,6 @@
-| G-LB | Landbase ids mixed without a map; sub-radius join; plot-to-imagery match | 119 LandbaseVersionMismatch; 120 |
-| G-CONS | A commit breaks conservation (mass, volume, roll-forward, coverage) | 101 ConservationResidual |
+| G-LB | Landbase ids mixed without a map; non-statutory sub-radius join (FIA/TPO plot-to-imagery emits §33.6 `FFOREST-REF-252`, exit 7, `7 U.S.C. § 2276`; R1_rulings R-04) | 119 LandbaseVersionMismatch; 120 |
+| G-CONS | A commit breaks conservation (mass, volume, carbon pool, roll-forward, coverage) | 101 ConservationResidual (exit 8) |
 
 102 names the lawful aggregation path; 103 names the mix rule; 119 points to `fforest landbase diff` (§13); 120
-SubFuzzJoin asks for aggregation to at least the fuzz radius; 101 shows residual and tolerance and opens a
+SubFuzzJoin (non-statutory) asks for aggregation to at least the fuzz radius; 101 (exit 8 verification failure) shows residual and tolerance and opens a
@@ -650,2 +651,2 @@
-persistence|seasonal|reference:<id>`); 225 UnanchoredForGate (scored, gate-ineligible); 227
-ResolutionSnapshotUnpinned (`fforest data mirror`, §33); 229 PooledAuthors (add `--author`); 231
+persistence|seasonal|reference:<id>`); 225 UnanchoredForGate (scored, gate-ineligible); §33.6 `FFOREST-REF-258`
+VintageOrRevisionConflict (exit 6; `fforest resolver snapshot`, supersedes 227); 229 PooledAuthors (add `--author`); 231
@@ -789,2 +790,3 @@
-- **ADR-GUARD-02. Part II's sub-blocks are 101–109, 113–122 and 210–234.** Other parts hold 140–199 and 251–264;
-  110–112, 123–139, 200–209 and 235–250 stay free for Appendix I (spine §S10 blocks are shared).
+- **ADR-GUARD-02. Part II's sub-blocks are 101–109, 113–122, 210–234 and 490–499.** Other parts hold 123–129
+  (P3C), 130–156 (P3A), 160–199 (P3B) and 251–264 (P5B); 110–112, 139, 157–159, 200–209 and 235–250 stay free for
+  Appendix I (spine §S10 blocks are shared).
@@ -809,2 +811,3 @@
-retry blindly (includes an unacknowledged outbox delivery). Exit 1 is never emitted. Part II codes map to exit 3
-except 214, 217, 223 (6) and 218, 219, 233 (8). Missing files and unreadable stores are exit 5 (§33's codes).
+retry blindly (includes an unacknowledged outbox delivery). Exit 1 is never emitted. Part II codes map to exit 3
+except 214, 217, 223 (6) and 101, 218, 219, 233 (8). Statutory confidentiality breaches use §33.6 `FFOREST-REF-252`
+(exit 7), and missing files/unreadable stores use exit 5 (§33's codes).
@@ -1097,1 +1100,1 @@
-FFOREST-REF-101 | ConservationResidual (exit 3) | §9.5
+FFOREST-REF-101 | ConservationResidual (exit 8; kernel/ledger verification failure) | §9.5
@@ -1113,1 +1116,1 @@
-FFOREST-REF-120 | SubFuzzJoin (exit 3) | §9.5
+FFOREST-REF-120 | SubFuzzJoin, non-statutory (exit 3; FIA/TPO de-fuzz uses §33.6 REF-252 exit 7) | §9.5
@@ -1133,1 +1136,0 @@
-FFOREST-REF-227 | ResolutionSnapshotUnpinned (exit 3) | §10.8
```

---

### 5. [R2-05] Eliminate duplicate, incompatible `VolumeBasis` and truncated `SendState` types in `P3C §24.3–§24.4` (`fforest-field`)

- **Target:** `planning/plan_parts/P3C.md:647-652`, `678-696`
- **Category:** Cross-Part Type Collision (`P3C` vs `P2 §8`, `P4 §28.6`, and `P5B §33.4`)
- **Detailed Rationale:**
  `P3C` re-declares two core domain types inside `fforest-field` that directly contradict their canonical definitions — and the recent `P3C:649-650` edit even propagated `VolumeBasis` into `P5B`'s `registries/dialects.toml`:
  1. `pub enum VolumeBasis { GreenTon, MbfDoyle, MbfScribner, MbfInternational, Cord, CubicMetre }` (`P3C:679`) conflates **mass** (`GreenTon`), **stacked volume** (`Cord`), **solid volume** (`CubicMetre`), and **Contract log rules** (`MbfDoyle/Scribner/International`) into one flat enum called `VolumeBasis` — violating `P2 §8.3 ADR-UNIT-01/03` (mass has `MassBasis`, volume has `VolumeKind::{Solid, Stacked}`, board feet are `BoardFeet<R>` Contract measurands with `RuleEditionId` + `MerchSpecId`, and `GreenTon` is NOT a volume!).
  2. `pub enum SendState { Prepared, Committed, Sent, Acknowledged, Unknown }` (`P3C:693`) duplicates and **truncates** `P4 §28.6`'s canonical `EffectState { Prepared, Reserved, Released, Committed, Sent, Acknowledged, Unknown, Reconciled, Revoked }` — dropping `Reserved`, `Released`, `Reconciled`, and `Revoked`!
  Replacing both with imports of `fforest_core::units::{MeasurandId, ExactQty}` and `fforest_core::authz::{OccurrenceId, EffectState}` enforces one authoritative type across the entire workspace.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -647,6 +647,6 @@
 - **ADR-FIELD-01 — Everything enters through quarantine.** Files pass through an `ImportQuarantineRegion` and a
   bounded pure-Rust parser. Each column maps to a row of P5B's `registries/dialects.toml` (FMT-DIALECT-1, §33: unit,
   basis, support, CRS, time zone) or is marked `UNREGISTERED`. Field dialects add two columns, `vendor` and `version`
-  (the vendor's export edition), and their `basis` takes a `VolumeBasis` value. Evidence cites a CAS digest and is
+  (the vendor's export edition), and their `(unit, basis)` binds a canonical §8 `MeasurandId` (keeping mass, solid/stacked volume, and Contract board-foot log rules typed apart). Evidence cites a CAS digest and is
   labelled. The import report covers every input row; quantities from an `UNREGISTERED` column meet P5B's
   FFOREST-REF-260 (UnregisteredDialect, §33.6).
@@ -678,18 +678,17 @@
-// DESIGN — fforest-field (M2). DialectRow = a row of P5B's registries/dialects.toml (FMT-DIALECT-1, §33).
-pub enum VolumeBasis { GreenTon, MbfDoyle, MbfScribner, MbfInternational, Cord, CubicMetre } // no implicit conversion
-pub struct ScaleTicket { ticket: TicketNo, mill: MillId, load: LoadId, basis: VolumeBasis, gross: Quantity,
-    tare: Quantity, net: Quantity, product: ProductClass, join: UnitJoin,
+// DESIGN — fforest-field (M2). Uses canonical MeasurandId/ExactQty (§8) and OccurrenceId/EffectState (§28).
+// DialectRow extends P5B's registries/dialects.toml (FMT-DIALECT-1, §33); send records live in fforest-effects (§28).
+pub struct ScaleTicket { ticket: TicketNo, mill: MillId, load: LoadId,
+    measurand: MeasurandId /* mass, solid/stacked volume, or Contract BF rule + merch (§8) */,
+    gross: ExactQty, tare: ExactQty, net: ExactQty, product: ProductClass, join: UnitJoin,
     times: TimeTriple /* sensor, ingest, anchor */, source: EvidenceRef }
 pub enum UnitJoin { Exact(UnitId), Mixed(Vec<(UnitId, Prob)>), Unknown }
 pub struct DialectRow { id: DialectId, vendor: VendorId /* §24 column */, version: String /* §24 column */,
-    columns: Vec<ColumnSpec> /* P5B: unit, basis (a VolumeBasis here), support, CRS, tz */ }  // sends: §28
+    columns: Vec<ColumnSpec> /* P5B: §8 MeasurandId (unit + basis + rule), support, CRS, tz */ }  // sends: §28
 pub struct ImportReport { rows_in: u64, rows_accepted: u64, rows_quarantined: Vec<RowRef>,
     unregistered_columns: Vec<ColumnRef>, untrusted: Vec<UntrustedRef> }   // rows_in == accepted + quarantined
 pub struct Contractor { principal: PrincipalId, certs: Vec<CertRecord>, insurance: Vec<CertRecord>,
     data_terms: DocRef }                       // CertRecord { kind, issuer, expires, verified: Option<EvidenceRef> }
 pub enum FieldEffectClass { WorkOrder, Dispatch, ContractOffer, PaymentPrep /* FA draft, §25 */,
     Notification /* signature act */ }
-pub struct OccurrenceId(Digest);
-pub enum SendState { Prepared, Committed, Sent, Acknowledged, Unknown }
-pub struct WorkOrder { occurrence: OccurrenceId, unit: UnitId, maps: Vec<DocRef>, smz: GeomRef, rx: RxId,
-    bucking: SpecId, destinations: Vec<MillId> }
+pub struct WorkOrder { occurrence: OccurrenceId /* §28 */, state: EffectState /* §28 */, unit: UnitId,
+    maps: Vec<DocRef>, smz: GeomRef, rx: RxId, bucking: SpecId, destinations: Vec<MillId> }
```

---

### 6. [R2-06] Remove 30 m `nominal: CellId` from `SpatialSupport::FuzzedPoint` in `P2 §9.4` to enforce `7 U.S.C. § 2276` by type construction

- **Target:** `planning/plan_parts/P2.md:416-419`
- **Category:** Security / Statutory Confidentiality (`7 U.S.C. § 2276`, `P5B INV-DATA-2`, `P3A INV-GROW-8`)
- **Detailed Rationale:**
  `P2.md:418` exposes `SpatialSupport::FuzzedPoint { nominal: CellId, radius_m: u32, swap_probability_ppm: u32 }` inside `fforest-claim` (main closure!). Because `CellId` identifies a **30 m Landbase cell**, any main-closure consumer or agent reading a `FuzzedPoint` claim sees the exact 30 m nominal pixel of a fuzzed FIA plot — undermining `P5B App F.3:717` (*"Keep `PLT_CN`-to-TreeMap joins internal to `ingest/`"*) and `P3A INV-GROW-8` (*"FIA covariates are taken on grids coarser than the fuzz radius (≥ 2 km); swapped private plots get county-level covariates only"*).
  Replacing `nominal: CellId` with `coarse: CoarseSupport /* CoarseGrid { min_m >= 2000, id } | County(Fips) */` makes sub-radius plot recovery **unrepresentable in the main closure**!

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -416,4 +416,5 @@
 pub enum SpatialSupport { Cell(CellId), Stand(StandId), Unit(HarvestUnitId), Parcel(ParcelId), Smz(SmzId),
     Ownership(OwnershipId), Basket(BasketId), County(Fips), Region(RegionId), NonSpatial,
-    FuzzedPoint { nominal: CellId, radius_m: u32, swap_probability_ppm: u32 },
+    FuzzedPoint { coarse: CoarseSupport /* CoarseGrid{min_m>=2000, id} | County(Fips) */,
+                  radius_m: u32, swap_probability_ppm: u32 }, // never holds a 30 m CellId (7 U.S.C. § 2276)
     SealedWorld { family: FamilyDigest, draw: DrawId } }  // never on a real subject (INV-CLAIM-4)
```

---

### 7. [R2-07] Fix wrong LANDFIRE/MTBS lags, wrong exploit ID `PX-7 → PX-16`, wrong `Sovereign` section ref + missing `PossessionMode`, and stale Brenner IDs in `P3C` & `P2`

- **Target:** `planning/plan_parts/P3C.md:43-44`, `61`, `110`, `313`, `488`, `542`, `583`; `planning/plan_parts/P2.md:396-398`, `448-449`, `502`, `510`, `526`, `839`
- **Category:** Demonstrably Wrong Facts & Broken Cross-Part Anchors
- **Detailed Rationale:**
  1. **Wrong lags (`P3C:43-44`):** Claims *"LANDFIRE lags 17–21 months after year end, and a whole MTBS year 24 months (P02-C06)."* Cross-checking `P2:322-323, 541, 543` and `P5B:389-390, 476` (`P02-C06`): LANDFIRE annual disturbance lags **`~9 months` after year end** (`2026-09-30` for year 2025); `17–21 months` is elapsed time **post-Jan-1 registration `R`** (`12 + 5 mo NBAC` = `17 mo`, `12 + 9 mo LANDFIRE` = `21 mo`)! And whole MTBS fire years take **`21–33 months`**, not `24 months`.
  2. **Wrong planted-exploit ID (`P3C:110`):** `absence-exploit` cites **`PX-7`**, which in `P4:383` is `Price-process arbitrage`! The canonical ID in `P4:404` is **`PX-16`** (*"No IDS polygon" read as healthy*).
  3. **Wrong section ref + missing `PossessionMode` (`P3C:542`):** `pub struct Sovereign { nation, agreement } // label component (§10)` points to `§10` (Forecast Registry!) instead of `§28.11` / `Appendix F.3`, and omits `possession: PossessionMode` (`ReferenceOnly` default, adopted in `R1_rulings.md R-07` and `P3C`'s own `ADR-OBL-08`!).
  4. **Stale Brenner IDs:** `P3C` writes `INV-GYM-06`/`INV-GYM-04` (`→ INV-GYM-6`/`INV-GYM-4`), `OPEN-B7-8` (`→ OPEN-AUTH-8`), `OPEN-B7-2` (`→ OPEN-AUTH-2`); `P2` writes `INV-B7-8/10/11` (`→ INV-AUTH-8/10/11`), `INV-B2-6/8` (`→ INV-GROW-6/8`), and `INV-LB-5` (`P2:396` means `INV-LB-6` *"No coordinates outside the manifest"*!).

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -43,2 +43,2 @@
-0.3 give n_eff = 5/(1 + 4 × 0.3) = 2.27 (P§8). LANDFIRE lags 17–21 months after year end, and a whole MTBS year 24
-months (P02-C06).
+0.3 give n_eff = 5/(1 + 4 × 0.3) = 2.27 (P§8). LANDFIRE lags ~9 months after year end (17–21 months post-Jan-1
+registration across NBAC/LANDFIRE), and a whole MTBS year 21–33 months (P02-C06; §10.4).
@@ -61,1 +61,1 @@
-  breaks freshness (INV-GYM-06; ADJ X1 #5).
+  breaks freshness (INV-GYM-6; ADJ X1 #5).
@@ -110,1 +110,1 @@
-`block-sensitive`, and `absence-exploit`. The last catches harvest in, or skipped treatment of, A0 cells (PX-7).
+`block-sensitive`, and `absence-exploit`. The last catches harvest in, or skipped treatment of, A0 cells (PX-16).
@@ -313,1 +313,1 @@
-  requires it) (B7 T5; a one-owner deployment has no dual classes, OPEN-B7-8). *Why:* commitments run for decades.
+  requires it) (B7 T5; a one-owner deployment has no dual classes, OPEN-AUTH-8). *Why:* commitments run for decades.
@@ -488,1 +488,1 @@
-  HumanAct that changes the requirement, never a cost. *Why:* priced law teaches fine arbitrage (H-B6-F; INV-GYM-04).
+  HumanAct that changes the requirement, never a cost. *Why:* priced law teaches fine arbitrage (H-B6-F; INV-GYM-4).
@@ -542,1 +542,2 @@
-pub struct Sovereign { nation: NationId, agreement: Option<AgreementToken> }   // label component (§10)
+pub struct Sovereign { nation: NationId, agreement: Option<AgreementToken>,
+                       possession: PossessionMode /* ReferenceOnly default */ } // label component (§28.11, App F.3)
@@ -583,1 +584,1 @@
-data, or file a notification. Unregistered statutory acts are signature acts (OPEN-B7-2 default; §28).
+data, or file a notification. Unregistered statutory acts are signature acts (OPEN-AUTH-2 default; §28).
```

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -396,3 +396,3 @@
-| Coordinates inside claims and kernels | KILL (H-B1-F; B1 INV-LB-5) | Only the Landbase manifest holds a CRS |
+| Coordinates inside claims and kernels | KILL (H-B1-F; §13 INV-LB-6) | Only the Landbase manifest holds a CRS |
 | Centre-in cell membership | KILL (B1:320) | Exact cm² coverage per (cell, unit) |
-| Free disaggregation (stand value copied to cells) | KILL (B2 INV-B2-6) | Registered rules with a check |
+| Free disaggregation (stand value copied to cells) | KILL (§14 INV-GROW-6) | Registered rules with a check |
@@ -448,2 +448,2 @@
-- **INV-SUP-3.** A `FuzzedPoint` is never joined to a support finer than its radius (B1 INV-LB-4); FIA covariates
-  are aggregated at ≥ 2 km (B2 INV-B2-8).
+- **INV-SUP-3.** A `FuzzedPoint` is never joined to a support finer than its radius (§13 INV-LB-4); FIA covariates
+  are aggregated at ≥ 2 km (§14 INV-GROW-8).
@@ -502,1 +502,1 @@
-| Host clock as registration proof | KILL (THREAT-MODEL-M0.md:62) | External witness (INV-B7-11) |
+| Host clock as registration proof | KILL (THREAT-MODEL-M0.md:62) | External witness (§28 INV-AUTH-11) |
@@ -510,1 +510,1 @@
-  difference d_i = S(B,i) − S(F,i), and authors are never pooled (INV-B7-10; P02-C11).
+  difference d_i = S(B,i) − S(F,i), and authors are never pooled (§28 INV-AUTH-10; P02-C11).
@@ -526,1 +526,1 @@
-  world except Sim, where the harness owns virtual time (INV-B7-11). Why: an agent operating the host could
+  world except Sim, where the harness owns virtual time (§28 INV-AUTH-11). Why: an agent operating the host could
@@ -839,1 +839,1 @@
-`next_actions`, verb arguments or paths (INV-B7-8). A human signature is recorded in `receipts`, apart from the flags.
+`next_actions`, verb arguments or paths (§28 INV-AUTH-8). A human signature is recorded in `receipts`, apart from the flags.
```

---

### 8. [R2-08] Put `determinism: DeterminismClass` on `KernelCtl` and align `P2 §12.4`'s determinism table with `R1_rulings.md R-14`

- **Target:** `planning/plan_parts/P2.md:937-946`
- **Category:** Architecture / Cross-Part Alignment (`R1_rulings.md R-14`, `P3A INV-GROW-1`, `P4 §27.14`)
- **Detailed Rationale:**
  `R1_rulings.md R-14` confirmed that **`P2 §12` owns determinism-class assignments** and that transcendentals bind the lifted `det/extended.rs`. Two gaps remain in `P2 §12.4`:
  1. `KernelCtl` (`P2:937-938`) contains `{ seed, now, budget, cancel }` — **it lacks `pub determinism: DeterminismClass`**, so a pure kernel cannot know whether to dispatch `det/extended.rs` (`BitwisePortable`) or ISA math (`DeterministicPerIsa`), nor can `Certificate.class` be verified against what the kernel executed!
  2. `P2:944-945` unconditionally assigns *"Confirmation runs"* to `DeterministicPerIsa`, whereas `R-14` defaults confirmation stepping to `BitwisePortable` via `det/extended.rs` and degrades to `DeterministicPerIsa` only if `GATE-GROW-COST-01a` measures `det/extended.rs` above `100 ns/rec-yr`.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -937,2 +937,3 @@
 pub struct KernelCtl<'a> { pub seed: PhiloxKey, pub now: ForestTime, pub budget: WorkBudget,
-    pub cancel: &'a dyn CancelProbe }           // B1 INV-CX-2; kernels never name a Cx (B1 INV-CX-1)
+    pub determinism: DeterminismClass,          // selects det/extended.rs vs ISA math; mirrored in Certificate
+    pub cancel: &'a dyn CancelProbe }           // B1 INV-CX-2; kernels never name a Cx (B1 INV-CX-1)
@@ -944,2 +945,2 @@
-| BitwisePortable | Same on x86_64-linux and aarch64-darwin | Known-answer worlds; tree-list regen (B2 INV-B2-1) |
-| DeterministicPerIsa | Same on one ISA and OS | Confirmation runs; schedules (certified by gap) |
+| BitwisePortable | Same on x86_64-linux and aarch64-darwin | Known-answer worlds; tree-list regen (§14 INV-GROW-1); default confirmation stepping via `det/extended.rs` |
+| DeterministicPerIsa | Same on one ISA and OS | Schedules (certified by gap); confirmation fallback only if GATE-GROW-COST-01a proves `det/extended.rs` > 100 ns/rec-yr (R1_rulings R-14) |
```

---

### 9. [R2-09] Emit a conserved `StepWitness` and accept `StandSliceMut` in `fforest-hazard::damage` (`P3C §21.6`) so `F-11` mass balance closes on disturbance events

- **Target:** `planning/plan_parts/P3C.md:173-174`, `186`
- **Category:** Cross-Part Interface & Conservation Integrity (`P3A R-12`, `P4 F-11`, `INV-GYM-10`)
- **Detailed Rationale:**
  `P3C.md:173` defines `pub fn damage(state: &StandState, ev: &DisturbanceEvent, ctl: &KernelCtl) -> Result<DamageClaim, Refusal>;`.
  Two integration defects:
  1. Per `R1_rulings.md R-12`, `P3A` passes zero-copy `StandSliceMut<'a>` into kernels over CSR `WorldTreeSlab` (writing `PackedDamage` directly without cloning whole stands).
  2. Under `P4 F-11` (`INV-GYM-10`) and `P3A INV-GROW-2`, **every transition on a stand must emit a `StepWitness`** closing `opening + growth − mortality − removals ± reclassification = closing` within `10⁻⁶` relative error per product class, or `F-11` aborts the episode with a `StudyFault`! When fire, wind, or beetles strike, `fforest-hazard::damage` must explicitly conserve mass across `(live_surviving, standing_dead_salvageable, unrecoverable_mortality, fire_consumed)` and return `(DamageClaim, StepWitness)`!

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -171,1 +171,2 @@
-pub fn damage(state: &StandState, ev: &DisturbanceEvent, ctl: &KernelCtl) -> Result<DamageClaim, Refusal>;
+pub fn damage(stand: &mut StandSliceMut<'_>, ev: &DisturbanceEvent, ctl: &KernelCtl)
+    -> Result<(DamageClaim, StepWitness), Refusal>; // mutates PackedDamage; StepWitness closes F-11 mass balance
@@ -184,1 +185,2 @@
 - **INV-RISK-4.** A survey negative changes belief only inside its extent and season, and only above q_min.
+- **INV-RISK-5.** Every `damage()` transition emits a conserved `StepWitness` (live → surviving + salvageable_dead + unrecoverable_mortality + consumed; residual ≤ 10⁻⁶, FFOREST-REF-101) so §27 F-11 closes across disturbances.
```

---

### 10. [R2-10] Fix `depletion_unit` to full-year 26 CFR § 1.611-3(b)(2), include immature-basis recruitment in `INV-ACCT-4`, and fix `§194` trust amortization & multi-vintage tracking

- **Target:** `planning/plan_parts/P3C.md:796-799`, `869-873`, `902`
- **Category:** Domain / Tax-Statute Accuracy (`26 CFR § 1.611-3`, `26 U.S.C. § 194`)
- **Detailed Rationale:**
  1. **`Reg. 1.611-3(b)(2)` depletion unit (`P3C:871`):** The statutory depletion unit for the taxable year is NOT static `opening_basis / opening_units` — it is `(opening_basis + acquired_basis + capitalized_additions + immature_reclass_in) / (opening_units + acquired_units + growth_and_corrections + immature_reclass_units)`! And when a plantation grows from `immature_basis` into merchantable timber (`Reg. 1.611-3(d)(3)`), basis transfers between `immature_basis` and `basis`, which `INV-ACCT-4` (`P3C:902`) omits — causing a false conservation failure on recruitment!
  2. **`IRC §194` trusts & multi-vintage schedules (`P3C:797`, `872-873`):** Under `26 U.S.C. § 194(b)(3)`, trusts are excluded from the **`$10,000` expensing deduction (`§194(b)`)**, **NOT from 84-month amortization (`§194(a)`)**! Also, `ReforestationSchedule` needs `tax_year: u16` and explicit half-year tranche lengths (**6 months in Year 1, 12 in Years 2–7, 6 in Year 8 = 84 months**, from July 1 for calendar-year filers) so concurrent planting vintages aggregate cleanly.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -796,4 +796,5 @@
 - **§194** (`https://www.law.cornell.edu/uscode/text/26/194`). $10,000 per qualified timber property per year is
-  deductible ($5,000 if married filing separately; zero for trusts). The excess is amortized over 84 months, from "the
-  first day of the first month of the second half of the taxable year". A QTP lies in the United States and will
-  "contain trees in significant commercial quantities".
+  deductible under §194(b) ($5,000 if married filing separately; $0 expensing for trusts under §194(b)(3), which
+  still qualify for 84-month amortization under §194(a)). Excess expenditures amortize over 84 months from "the
+  first day of the first month of the second half of the taxable year" (half-year convention: 6 mo Yr 1, 12 mo
+  Yrs 2–7, 6 mo Yr 8). A QTP lies in the United States and will "contain trees in significant commercial quantities".
@@ -869,5 +870,8 @@
 pub struct DepletionAccount { id: AccountId, block: BlockId, basis: Money, units: Quantity /* typed basis */,
     immature_basis: Money, policy: PolicyRef /* tax block vs GAAP pool never mixed: 129 */ }
-pub fn depletion_unit(basis: Money, units: Quantity) -> Result<RatePerUnit, Refusal>; // Reg. 1.611-3(b)(2)
-pub struct ReforestationSchedule { qtp: QtpId, filer: FilerKind, expensed: Money /* cap by filer kind */,
-    amortized: Vec<(YearMonth, Money)> /* 84 months from the second-half start */ }
+pub struct DepletionPeriodInputs { opening_basis: Money, acquired_basis: Money, capitalized_add: Money,
+    immature_reclass_basis: Money, opening_units: Quantity, acquired_units: Quantity,
+    growth_and_reclass_units: Quantity }
+pub fn depletion_unit(inp: &DepletionPeriodInputs) -> Result<RatePerUnit, Refusal>; // Reg. 1.611-3(b)(2); ref if units<=0
+pub struct ReforestationSchedule { qtp: QtpId, tax_year: u16, filer: FilerKind,
+    expensed: Money /* §194(b) cap by filer */, amortized: Vec<(YearMonth, Money)> /* 84 mo: 6/12×6/6 */ }
@@ -902,1 +906,1 @@
-- **INV-ACCT-4.** Depletion conserves basis per account: Σ depletion + remaining basis = opening basis + additions.
+- **INV-ACCT-4.** Depletion conserves combined basis per account: Σ depletion + remaining (merchantable + immature) basis = opening (merchantable + immature) basis + acquisitions + capitalized additions; immature recruitment transfers basis identically between sub-accounts (Reg. 1.611-3(d)(3)).
```

---

### 11. [R2-11] Make FA external-subledger Workpaper splitting deterministic & byte-budgeted (`≤ 128` rows AND `≤ 8,192 B`) with `part_idx` in `SlotKey`

- **Target:** `planning/plan_parts/P3C.md:825-830`, `937`
- **Category:** Reliability & Idempotency (`INV-ACCT-3`, `GATE-FA-03`)
- **Detailed Rationale:**
  `P3C:780` notes FA enforces **both** `≤ 128 detail rows` AND `≤ 8,192 detail bytes` per external-subledger payload, and `P3C:825` splits overflow *"by party, product or region leaf"*. Two failure modes arise at scale:
  1. **Byte-limit overflow inside one leaf:** A single `(party, product, region)` leaf with 95 rows at `95 B/row` fits `≤ 128` rows yet exceeds **`8,192 bytes`** (`9,025 B`), failing FA ingest!
  2. **Non-deterministic split drift on crash/retry:** If an `Unknown` timeout occurs during overflow splitting, any change in row ordering shifts rows across parts, breaking `SlotKey` idempotency (`INV-ACCT-3`) and risking double-posting!
  **Fix:** Canonically sort detail rows by `(party_id, product_id, unit_id, source_doc_digest)`, bin-pack deterministically under **both** `rows ≤ 128` AND `serialized_bytes ≤ 8,192`, and append `:p<part>` to `SlotKey` (`fforest1:<book>:<slot_kind>:<leaf>:<family>:<period>:g<gen>:p<part>`), tested in `GATE-FA-03`!

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -825,6 +825,9 @@
-  be noise in a book. The members are: a Workpaper of ≤ 128 detail rows, with overflow split by party, product or
-  region leaf; a non-self-sourced document (buyer scale summary, appraisal, recorded deed, registry statement, Crown
-  invoice); an independent human review.
+  be noise in a book. The members are: a Workpaper obeying both FA caps (≤ 128 detail rows AND ≤ 8,192 detail
+  bytes), with overflow split deterministically by `(party_id, product_id, region_id)` and then canonical
+  bin-packing over sorted `(unit_id, doc_digest)` into numbered parts `p0, p1, …`; a non-self-sourced document
+  (buyer scale summary, appraisal, recorded deed, registry statement, Crown invoice); an independent human review.
 - **ADR-ACCT-03 — Slot automaton and keys** (R4 §4.2). Key:
-  `fforest1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>`. States: `Planned` → `Prepared` → `Imported`
+  `fforest1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>:p<part>`. States: `Planned` → `Prepared` → `Imported`
@@ -937,1 +940,1 @@
-| GATE-FA-03 | 0 double posts or lost slots over ≥ 200 planted timeouts, drifts, replans | 0/200 < 1.5% | M4 |
+| GATE-FA-03 | 0 double posts, byte-cap overflows (> 8,192 B), or lost slots over ≥ 200 planted timeouts, drifts, overflow splits, replans | 0/200 < 1.5% | M4 |
```

---

### 12. [R2-12] Add `OutcomeVintageRule` & `is_observation` enforcement to `P2 §10`, and deduplicate `OPEN-FCST-1`/`OPEN-AUTH-10` & `OPEN-CLAIM-1`/`OPEN-RISK-2`

- **Target:** `planning/plan_parts/P2.md:200-201`, `583-591`, `750-752`
- **Category:** Cross-Part Alignment (`P2` vs `P5B §33.4`, `P4 §28.17`, `P3C §21.10`)
- **Detailed Rationale:**
  1. `P5B §33.4` (`ForecastStreamSpec.outcome_vintage_rule`, `ADJ X4 #1`) binds every resolving stream to an immutable `OutcomeVintageRule` (`FirstPublicationSnapshot` vs `LatestRevision`) to defend against LDAF's `-28%` prior-quarter revisions and FIA `MODIFIED_DATE` edits. `P2:583` (`ForecastRecord`) omits `vintage_rule: OutcomeVintageRule` as a typed field!
  2. `P2:590` (`Resolution`) does not explicitly require `snapshot.is_observation == true` for `World` outcomes — enforcing `P5B G-DATA-OBS` (`FFOREST-REF-256`) here prevents modelled priors (TreeMap, FSim, NIDRM, VDYP) from ever resolving World forecasts.
  3. **Duplicate OPEN items with conflicting deadlines/defaults:** `P2:750` (`OPEN-FCST-1`, due **M0**, default = operator-held signed remote) duplicates `P4:1022` (`OPEN-AUTH-10`, due **M2**, default = Shadow/Real uncounted) — M0 governs because `GATE-ANCHOR-01` runs at M0! Similarly `P2:200` (`OPEN-CLAIM-1`) duplicates `P3C:240` (`OPEN-RISK-2`). Cross-alias both cleanly so §39 has one row per question.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -200,2 +200,2 @@
-- **OPEN-CLAIM-1** A2 decay law per agent. Owner: §21 with an elicited entomologist. Deadline: M2. Fail-closed
-  default: A2 → A1 one growing season after `observed` (B6:535).
+- **OPEN-CLAIM-1** (canonical alias of §21.10 `OPEN-RISK-2`) A2 decay law per agent. Owner: §21 with an elicited
+  entomologist. Deadline: M2. Fail-closed default: A2 → A1 one growing season after `observed` (B6:535).
@@ -583,9 +583,10 @@
     pub rule: RegistrationRule, pub resolver: ResolverId,     // Strict | Availability; first-publication snapshot
+    pub vintage_rule: OutcomeVintageRule,                     // FirstPublicationSnapshot default (§33.4; immutable)
     pub window: Interval<ForestTime>,           // expected availability, from the lag prior (§8.5)
     pub scoring: ScoringRule, pub baselines: Vec<ForecastId>, // both fixed at registration
     pub author: Principal, pub segment: SegmentKey, pub world: WorldKind, pub lane: LaneId,
     pub gate_eligible: bool,                    // computed from lane power, never set by the author
     pub anchor_receipt: Option<WitnessReceiptId>,
 }
 pub struct Resolution { question: QuestionId, snapshot: SnapshotId /* FMT-SNAP-1 */, outcome: ClaimId,
-                        kind: ResolutionKind }  // First | Restated(n) | Censored
+                        kind: ResolutionKind }  // World outcomes require snapshot.is_observation == true (§33.5 REF-256)
@@ -750,3 +751,4 @@
-- **OPEN-FCST-1** External witness: RFC 3161 timestamp authority, OpenTimestamps, or a signed commit to a remote the
-  agent cannot write [U]. Owner: lead. M0. Default: operator-held signed remote per batch; unanchored batches are
-  gate-ineligible (225).
+- **OPEN-FCST-1** (supersedes §28.17 `OPEN-AUTH-10` deadline; M0 governs because GATE-ANCHOR-01 runs at M0) External
+  witness: RFC 3161 timestamp authority, OpenTimestamps, or a signed commit to a remote the agent cannot write [U].
+  Owner: lead. M0. Default: operator-held signed remote per batch; unanchored non-Sim batches are gate-ineligible
+  (225) and Shadow/Real registrations remain uncounted.
```

---

### 13. [R2-13] Add per-record CRC32C framing to primary `FMT-LEDGER-1` segments and CAS root-pinning in `P2 §12`

- **Target:** `planning/plan_parts/P2.md:920-925`, `958-959`
- **Category:** Storage Durability & Crash-Recovery Architecture
- **Detailed Rationale:**
  `P2:991` (`KILL-LEDGER-1`) puts a per-record CRC in the *fallback* journal, yet the primary `FMT-LEDGER-1` segment format (`P2:920-923`) specifies neither a length-prefixed frame + CRC32C trailer (required to separate torn crash tails from silent bitrot during `GATE-LEDGER-01` crash-at-every-boundary tests!) nor a **CAS retention/GC pin rule** prohibiting deletion of any `LandbaseId`, `Snapshot`, `Receipt`, `PlanOfRecord`, or `HumanAct` object reachable from any ledger cell (preventing `FFOREST-REF-217 DanglingReference`).

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -920,6 +920,7 @@
 pub struct LedgerRecord {                       // FMT-LEDGER-1, stored in segment files
     pub cell: CellId, pub epoch: u64, pub seq: u64, pub prev: Digest32, pub body: Digest32,
     pub kind: RecordKind,   // ClaimCommit | Supersede | Registration | Resolution | HumanAct | Witness | Amend
-    pub recorded: RecordTime }                  // ForestTime + TimeEvidence{source, offset_bound}; virtual in Sim
+    pub recorded: RecordTime,                   // ForestTime + TimeEvidence{source, offset_bound}; virtual in Sim
+    pub frame_crc32c: u32 }                     // length-prefixed frame trailer for torn-tail detection on crash
 pub struct Anchor(pub Vec<(CellId, u64, Digest32)>);           // FMT-ANCHOR-1: high-water marks
 pub struct CasObject { root: Digest32, chunks: Vec<Digest32> } // FMT-CAS-1: 4 MiB chunks, fanout 16, root last
@@ -958,2 +959,4 @@
-- **INV-LEDGER-1.** Authority records are append-only and hash-chained; corrections supersede.
+- **INV-LEDGER-1.** Authority records are append-only, frame-checksummed and hash-chained; corrections supersede,
+  and any CAS object reachable from a ledger cell (Landbase, Snapshot, Receipt, PlanOfRecord, HumanAct) is
+  pinned against deletion (`INV-DATA-6`, preventing `217 DanglingReference`).
 - **INV-LEDGER-2.** Each cell has one writer per epoch; lower-epoch batches are refused (mining PO-BED-1).
```

---

### 14. [R2-14] Change `Requirement.effect` to `Vec<RequirementEffect>` and wire `G-OBL-2` (`ReliefPending`) explicitly to `P4 §28.7` send recheck

- **Target:** `planning/plan_parts/P3C.md:524-525`, `558-559`
- **Category:** Domain Modeling & Cross-Part Safety (`P3C §23` ↔ `P4 §28.7`)
- **Detailed Rationale:**
  1. `P3C:525` allows only one `effect: RequirementEffect` per `Requirement`. Real forestry permits/statutes (ESA §10(a) HCPs, Oregon/Washington FPA riparian rules, BC FRPA cutblock permits) routinely impose **multiple coupled effects** (`AreaExclusion` buffer + `Season` window + `Notification` + `Monitoring`). Splitting one statute into 4 disconnected rows fragments `EvidenceState` and creates partial-satisfaction bugs; `effects: Vec<RequirementEffect>` (non-empty) models permits faithfully.
  2. `P4:815` relies on *"a §21 `ReliefPending` shock [staling] a line before delivery, so the line rechecks at send"*, yet `P3C:558-559` (`INV-OBL-3`) never emits a `PlanLineStaleNotice` event to `fforest-effects`! Naming that event closes the §23 → §28.7 seam cleanly.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -524,2 +524,2 @@
 pub struct Requirement { id: RequirementId, set: RequirementSet, edition: RuleEditionId, binding: Binding,
-    locator: Url, applies: Predicate, effect: RequirementEffect, commitment: EsCommitment }
+    locator: Url, applies: Predicate, effects: Vec<RequirementEffect> /* non-empty */, commitment: EsCommitment }
@@ -558,2 +558,3 @@
 - **INV-OBL-3.** A footprint intersecting an `Open`, continuing `Satisfied` or `Stale` obligation moves it to
-  `ReliefPending` in the same commit (G-OBL-2).
+  `ReliefPending` in the same commit (G-OBL-2) and emits a `PlanLineStaleNotice` so any §28.7 ratified plan line
+  touching that unit rechecks and halts before delivery.
```

---

### 15. [R2-15] Repair three unregistered verbs in `P3C`, align refusal tables to `R-06`, and link `protocols/requirements/tax_rules.toml` to `§29.4`

- **Target:** `planning/plan_parts/P3C.md:202-206`, `319`, `517`, `724`, `904-918`
- **Category:** Ergonomics & `GATE-ENV-01` / `GATE-PARITY-01` Compliance (`R1_rulings.md R-06, R-09`)
- **Detailed Rationale:**
  Our automated audit (`verify_p2_p3c.py` §6) proved three verb defects in `P3C`:
  1. `P3C:191` (`fforest hazard placement show <event>`) and `P3C:193` (`fforest hazard vintage show --unit U`) are cited in `§21.7` refusals but **absent from `§21.8 Verbs` (`P3C:202-206`)**!
  2. `P3C:724` cites `fforest effect release|status|reconcile`, which **does not exist in `P4 §28.15`** (the canonical verb is `fforest effect execute --confirm <effect_digest>`!).
  3. Over 20 refusal `fix` cells across `P3C` (`906-918`, etc.) are prose strings violating `R1_rulings.md R-06` (`fix_cmd` vs `fix_hint` for `GATE-ENV-01`). And `registries/protocols.toml`, `registries/requirements.toml`, and `registries/tax_rules.toml` should explicitly bind into `§29.4`'s CI parity checks.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -202,4 +202,5 @@
 **Verbs.** `fforest hazard eventset build --region R --window 1984-2025 --block 2|3`; `fforest hazard eventset show
-<digest>` (blocks, A0 cells, held-out lineage keys but not content). `fforest hazard generator fit --manifest
-<digest>` (fidelity versus GATE-RISK-BACKBONE-01); `fforest hazard contrast --treatment A --vs B --draw D`. `fforest
-hazard absence show --agent X --unit U`; `fforest risk cvar --world W --alpha 0.90 --threshold <claim>`. `fforest risk
+<digest>` (blocks, A0 cells, held-out lineage keys but not content); `fforest hazard placement show <event>`;
+`fforest hazard vintage show --unit U`. `fforest hazard generator fit --manifest <digest>` (fidelity versus
+GATE-RISK-BACKBONE-01); `fforest hazard contrast --treatment A --vs B --draw D`. `fforest hazard absence show
+--agent X --unit U`; `fforest risk cvar --world W --alpha 0.90 --threshold <claim>`. `fforest risk
@@ -319,1 +320,1 @@
-**Protocol registry** (`registries/protocols.toml`, FMT-PROTOCOL-1). Rows hold id, issuer, edition, adoption date,
+**Protocol registry** (`registries/protocols.toml`, FMT-PROTOCOL-1; validated by §29.4 GATE-PARITY-01). Rows hold id, issuer, edition, adoption date,
@@ -517,1 +518,1 @@
-// DESIGN — fforest-obligations (M2). Every struct below is persisted; Requirement rows are FMT-REQSET-1.
+// DESIGN — fforest-obligations (M2). Every struct below is persisted; Requirement rows live in registries/requirements.toml (FMT-REQSET-1, §29.4).
@@ -724,1 +725,1 @@
-Release and status use §28's `fforest effect release|status|reconcile`.
+Execution, status and reconciliation use §28's `fforest effect execute|status|reconcile --occurrence`.
@@ -904,15 +905,15 @@
-| Code | Name | Exit | Fix named in the refusal |
-|---|---|---|---|
-| FFOREST-REF-129 | PoolBlockBasisMix | 3 | compute per tax block or per GAAP pool |
-| FFOREST-REF-501 | FaBalanceNotAuthoritative | 3 | cite the FA certificate for the balance |
-| FFOREST-REF-502 | EvidenceTripleIncomplete | 7 | attach the missing member; slot stays `Prepared` |
-| FFOREST-REF-503 | PostingGranularityRefused | 3 | monthly money summary; no per-load or quantity legs |
-| FFOREST-REF-504 | FaUnavailable | 5 | `fa doctor`; the outbox holds the intent |
-| FFOREST-REF-505 | FaContractMismatch | 8 | `fforest fa pin show`; re-run conformance |
-| FFOREST-REF-506 | FaOutcomeUnknown | 9 | `fforest fa slot reconcile <key>` |
-| FFOREST-REF-507 | FaRejected | 3, 6 or 7 | the FA fix in `cause.fa_ref` |
-| FFOREST-REF-508 | PolicyObjectMissing | 7 | adopt the named policy (HumanAct) |
-| FFOREST-REF-509 | UnverifiedTaxRule | 3 | Sim only, or verify the rule |
-| FFOREST-REF-510 | AfterTaxWithoutEntityGraph | 3 | supply the `EntityGraph` |
-| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period P` |
-| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | cite `rules_version` and basis |
+| Code | Name | Exit | `fix_cmd` (parsed by GATE-ENV-01) / `fix_hint` |
+|---|---|---|---|
+| FFOREST-REF-129 | PoolBlockBasisMix | 3 | `fforest acct depletion show --block <B>` / compute per tax block or GAAP pool separately |
+| FFOREST-REF-501 | FaBalanceNotAuthoritative | 3 | `fforest fa slot show <key>` / cite the FA certificate for the balance |
+| FFOREST-REF-502 | EvidenceTripleIncomplete | 7 | `fforest fa slot show <key>` / attach missing Workpaper, external doc, or review; slot stays `Prepared` |
+| FFOREST-REF-503 | PostingGranularityRefused | 3 | `fforest fa slot prepare <key>` / emit monthly money summary; no per-load or quantity legs |
+| FFOREST-REF-504 | FaUnavailable | 5 | `fforest doctor --json` / check `fa doctor`; outbox holds the intent |
+| FFOREST-REF-505 | FaContractMismatch | 8 | `fforest fa pin show` / re-run FA conformance against pinned version |
+| FFOREST-REF-506 | FaOutcomeUnknown | 9 | `fforest fa slot reconcile <key>` / reconcile slot by key before retry |
+| FFOREST-REF-507 | FaRejected | 3, 6 or 7 | `fforest fa slot show <key>` / inspect translated FA fix in `cause.fa_ref` |
+| FFOREST-REF-508 | PolicyObjectMissing | 7 | `none` / adopt the named policy object via HumanAct (`fforest-authd`) |
+| FFOREST-REF-509 | UnverifiedTaxRule | 3 | `fforest tax rule list --status unverified` / run in Sim only or verify rule in `registries/tax_rules.toml` |
+| FFOREST-REF-510 | AfterTaxWithoutEntityGraph | 3 | `none` / supply typed `EntityGraph` before requesting after-tax scoring |
+| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period <P>` / compute REIT→TRS inventory profit elimination |
+| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | `fforest acct bridge --period <P>` / cite `rules_version` and basis |
```

---

### 16. [R2-16] Store `O(1)` `ProvenanceNode` (not recursive `ProvenanceDag`) in `Claim` and reconcile `Derived` vs `ModelledCalibrated` plot+card class across `P2`, `P3A`, and `P3C`

- **Target:** `planning/plan_parts/P2.md:73`, `92-94`; `planning/plan_parts/P3C.md:327-328`
- **Category:** Performance / Storage Scalability + Cross-Part Epistemic Consistency
- **Detailed Rationale:**
  1. **`O(1)` provenance storage (`P2:73`):** Typing `Claim.provenance` as `ProvenanceDag` invites serializing the full ancestor graph inside every `Claim`, causing quadratic/exponential CAS blowup over 30-year stepped simulations (`2,500 stands × 30 steps`). Storing `ProvenanceNode` (immediate parent `Vec<ClaimId>`, one `TransformRef`, immediate `HumanActId`s, and `DocRef`s) keeps `FMT-CLAIM-1` $O(1)$ while `fforest claim why|trace` walks the content-addressed DAG lazily in `CELL-CLAIM`.
  2. **Plot + card evidence class (`P2:93` vs `P3C:327`):** `P2:93` calls *"stand volume from plots and a taper card"* `Derived`, whereas `P3C:327` caps *"Stocks from plots plus allometry"* at `ModelledCalibrated`. Under `NL-2` and `NL-13` (`output ≤ min(input, card)`), **both** obey the same rule: design-based plot totals / measured local tables yield `Derived`, whereas fitted taper/allometry model cards cap output at `min(Measured, card.evidence)` (`ModelledCalibrated` or `ModelledUncalibrated`).

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -73,1 +73,1 @@
-    pub provenance: ProvenanceDag,      // inputs, transforms {code rev, params, seed plan}, human acts, DocRefs
+    pub provenance: ProvenanceNode,     // O(1) immediate parents (Vec<ClaimId>), transform, human acts, DocRefs; DAG walked lazily
@@ -92,3 +92,4 @@
 Transferred, Elicited} > Assumed > Assertion. Examples: `Measured`, a plot tally inside a passing check cruise or a
-scale ticket; `Derived`, stand volume from plots and a taper card; `ModelledCalibrated`, a growth member inside its
-validity box at a horizon with resolved remeasurements; `ModelledUncalibrated`, growth beyond that horizon;
+scale ticket; `Derived`, stand total from plots via a design-based estimator or measured local volume table (note:
+combining plots with a fitted taper or allometry model card caps at `min(Measured, card.evidence)` per NL-2/NL-13,
+typically `ModelledCalibrated`); `ModelledCalibrated`, a growth member inside its validity box at a horizon with
+resolved remeasurements; `ModelledUncalibrated`, growth beyond that horizon;
```

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -327,2 +327,2 @@
-at best. **Reversals.** These are kept per vintage block: from §21 draws in sealed worlds, and from observed stock
+at best (per §7 NL-2/NL-13: `min(Measured plot, allometry_card.evidence)`). **Reversals.** These are kept per vintage block: from §21 draws in sealed worlds, and from observed stock
 declines in reality. **Permanence exposure** (DERIVATION, P§6, illustrative). 1 − (1 − p)^T is 0.260 at 0.3%/yr over
```

---

### 17. [R2-17] Specify a strictly proper left-censored `CensoredAuction` scoring rule in `P2 §10.6` to prevent conditional-on-sold CRPS gaming on BCTS/WA DNR

- **Target:** `planning/plan_parts/P2.md:592-593`, `599-602`
- **Category:** Statistical Correctness & Anti-Gaming (`GATE-FCST-03`)
- **Detailed Rationale:**
  On BCTS and WA DNR timber auctions (`P5B App E.5:549`), **reserve/upset prices censor bids from below**: lots with true willingness-to-pay below upset $u$ resolve as `no_sale`. Scoring `bid: Crps` naively on sold lots only (`P2:593`) is NOT strictly proper for the joint outcome and requires an arbitrary weight against `no_sale: Brier`. Defining `CensoredAuction` explicitly as the **strictly proper left-censored CRPS** on $Y^* = \max(Y, u)$ (where point mass $F(u) = P(\text{no sale})$ sits at the published upset price $u$, plus diagnostic Brier on $I_{\text{no-sale}}$) makes `GATE-FCST-03` mathematically strictly proper and ungameable with zero arbitrary trade-off weights!

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -592,2 +592,2 @@
 pub enum ScoringRule { Crps { span: LossSpan }, Interval { level: Ratio }, LogFloored { p_min: Ratio }, Brier,
-                       CensoredAuction { no_sale: Brier, bid: Crps } }
+                       CensoredAuction { upset_censor_crps: LossSpan, diagnostic_no_sale_brier: bool } }
@@ -599,4 +599,6 @@
 - **Scores.** CRPS (range-normalized for races) for bids, stumpage and growth, with PIT histograms and 50/80/95%
   coverage; interval score for quantile bands; Brier and a log score floored at a recorded p_min for events. Unsold
-  auction lots are scored through P(no sale), never dropped (P02-C08). Cohorts are frozen at registration; overdue
+  auction lots are never dropped (P02-C08): `CensoredAuction` scores the joint outcome strictly properly via
+  left-censored CRPS on `max(winning_bid, upset_price)` (so `F(upset) = P(no sale)` enters directly without an
+  arbitrary Brier/CRPS trade-off weight, with Brier on `I(no sale)` reported alongside as a diagnostic). Cohorts are frozen at registration; overdue
```

---

### 18. [R2-18] Scope `G-NOCLAIM-1` lexically in `P2 §11.5` so it does not self-refuse `P2`'s own disclaimer, schema keys, or refusal names on Day 1

- **Target:** `planning/plan_parts/P2.md:846-849`
- **Category:** Reliability / Day-1 Implementation Bug Prevention
- **Detailed Rationale:**
  `P2.md:846-849` bans `"compliant"`, `"certified"`, `"conformant"`, `"verified"`, `"additional"`, `"consulted"`, `"fire-safe"`, `"low risk"`, `"resilient"`, `"appraised value"`, and `"fair market value"`. If implemented as a naive substring scanner over rendered output, **`G-NOCLAIM-1` immediately deadlocks the entire CLI on Day 1** because:
  1. `P2:822-823`'s own mandatory report disclaimer contains `"compliance"`, `"certification"`, `"verification"`, and `"consultation"`;
  2. `FMT-ENV-1`'s JSON keys include `"regulatory_compliance_claim"`, `"carbon_verification_claim"`, and `"certification_conformance_claim"`;
  3. `P3A:470` (`RegimeContrast.certified`), `P3A:1063` (`BoundReceipt::Verified`), `P4:281` (`Requirement::Compliant`), and `P3C:710` (`ContractorQualificationUnverified`) use those tokens in typed schema identifiers and refusal names!
  Explicitly scoping `G-NOCLAIM-1` to **system-authored narrative/summary prose fields** while exempting constant `NoClaimFlags` keys/disclaimer, typed schema/refusal IDs, `Untrusted<Text>`/`Assertion` quotes, and explicitly qualified technical proofs (`"digest verified"`, `"dual bound verified"`, `"paired contrast sign certified"`) makes `G-NOCLAIM-1` robust and false-positive-free.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -846,4 +846,8 @@
 - **G-NOCLAIM-1.** System-authored text never states or implies the words banned by B6's G-OBL-1 ("compliant",
   "certified", "conformant", "verified", "additional", "consulted"; B6:458) or G-RISK-1 ("fire-safe", "low risk",
   "resilient"; B6:446), nor "appraised value" or "fair market value". Source wording appears only as an attributed
-  `Assertion`. Refusal: `NoClaimWording` (4xx, numbered by §23).
+  `Assertion`. Scope: enforced on system-authored narrative and summary text fields; exempts (a) the constant
+  `NoClaimFlags` JSON keys and mandatory §11.4 disclaimer, (b) typed refusal/schema identifiers, (c) quoted
+  `Untrusted<Text>`/`Assertion` payloads, and (d) explicitly qualified technical proofs ("digest verified", "dual
+  bound verified", "paired contrast sign certified"). Refusal: `FFOREST-REF-491 NoClaimWording` (exit 3; subsumes
+  §21 G-RISK-1 and §23 G-OBL-1).
```

---

### 19. [R2-19] Pin the Generalized Pareto (GPD) POT tail family with shape UU and wire `ClusteredHazardGenerator` windthrow placement to `P3A`'s `Adjacency.bearing_ddeg`

- **Target:** `planning/plan_parts/P3C.md:99-103`, `159-162`
- **Category:** Architecture / Cross-Part `P3A` Wiring (`ADJ X2`, `ADJ X6`)
- **Detailed Rationale:**
  1. `P3C:100` calls for *"a body-fitted size law that turns parametric, with mandatory UU, beyond the record maximum"* without naming the parametric family or threshold. Pinning a **Peaks-Over-Threshold Generalized Pareto Distribution (GPD)** above the pre-registered empirical 90th-percentile size (with `UuTerm` bracketing shape $\xi \in [\xi_{\text{lo}}, \xi_{\text{hi}}]$ beyond the 42-year record max) is standard extreme-value theory and directly parameterizes `MisspecKind::DisturbanceRegime(HeavierFireSizeTail)`.
  2. `P3A §13.3 ADR-LB-04` (`ADJ X2`) pre-computed **true-north edge bearings (`Adjacency.bearing_ddeg`)** specifically for windthrow edge exposure, yet `P3C:101, 159` (`PlacementMatch`) only reads `region, cover, terrain class`! Adding `edge_bearing_exposure` closes that cross-part seam.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -99,5 +99,6 @@
 **Confirmation generator** (`ClusteredHazardGenerator`). It has these parts: occurrence per hazard × region, with
-multi-year persistence; a body-fitted size law that turns parametric, with mandatory UU, beyond the record maximum;
-footprints placed by matched class: region, cover and Landbase terrain class; a block-fitted copula for cross-hazard,
-cross-region and lagged dependence (hurricane at t → stain and beetle at t+1 and t+2; drought → beetle); an optional
-`TrendFamily{k}`, and held-out lineage that only scores fidelity (ADJ X1 #5).
+multi-year persistence; a spliced body + Peaks-Over-Threshold Generalized Pareto (GPD) size law above the empirical
+90th percentile, carrying mandatory `UuTerm` on GPD shape `ξ` beyond the record maximum; footprints placed by
+matched class (region, cover, Landbase terrain class, and §13 `Adjacency.bearing_ddeg` newly-exposed edge bearings
+for windthrow); a block-fitted copula for cross-hazard, cross-region and lagged dependence (hurricane at t → stain
+and beetle at t+1 and t+2; drought → beetle); an optional `TrendFamily{k}`, and held-out lineage that only scores
+fidelity (ADJ X1 #5).
@@ -159,4 +160,4 @@
-    placement: PlacementMatch /* region, cover, terrain class */, lagged_from: Option<EventId> }
+    placement: PlacementMatch /* region, cover, terrain class, windward edge bearing (§13) */, lagged_from: Option<EventId> }
 pub struct ClusteredHazardGenerator {  // confirmation worlds only (ADR-RISK-01)
-    occurrence: Vec<OccurrenceProcess> /* hazard x region, persistent */, size: Vec<SizeLaw> /* tail: UuTerm */,
+    occurrence: Vec<OccurrenceProcess> /* hazard x region, persistent */, size: Vec<SizeLaw> /* body + GPD POT + ξ UuTerm */,
```

---

### 20. [R2-20] Track vintage-block buffer balance vs landowner cash-replacement liability (avoidable vs unavoidable reversal asymmetry) in `P3C §22`

- **Target:** `planning/plan_parts/P3C.md:366-372`
- **Category:** Domain Economics & Risk Modeling (`CAR v5.1`)
- **Detailed Rationale:**
  Under CAR U.S. Forest Protocol v5.0/v5.1, an **unavoidable reversal** (wildfire/hurricane) draws down the registry's shared buffer pool with zero direct landowner cash replacement, whereas an **avoidable reversal** (over-harvesting or early exit) triggers **direct cash/credit replacement liability on the landowner** plus forfeiture of buffer contributions. `P3C:366-372` defines `CarbonProject` and `ReversalTriple` without per-vintage buffer balances or `avoidable_cash_liability`, leaving §20/§26 DecisionCards blind to the option-cost asymmetry of carbon lock-in.

```diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ -366,7 +366,9 @@
 pub struct CarbonProject { id: ProjectId, parcels: Vec<ParcelId>, protocol: RuleEditionId, start: ForestTime,
-    commitment: Duration, bundle: BundleId }
+    commitment: Duration, bundle: BundleId, vintage_blocks: Vec<VintageBlockRef> /* credits + buffer posted per yr */ }
 pub struct CreditTriple { stock_change: ClaimRef /* World */, credits: ClaimRef /* Contract */,
     additional: Option<ClaimRef> /* Counterfactual; Some only with SealedWorld support */ }
 pub struct ReversalTriple { buffer: ClaimRef /* Contract */, stochastic: ClaimRef /* §21 joint draws */,
-    provision: Option<ClaimRef> /* §25, FA-certified */ }
+    provision: Option<ClaimRef> /* §25, FA-certified */,
+    avoidable_cash_liability: ClaimRef /* landowner replacement cost if avoidable; 0 if unavoidable buffer-covered */ }
 pub enum ReversalClass { Avoidable, Unavoidable, Pending { candidate: ClaimRef } }  // reality: registry act
```

---

### 21. [R2-21] Define explicit `RoundingRule` in `P2 §8.4` (`fforest-core::money`) for `INV-MONEY-1` & `FFOREST-REF-121`

- **Target:** `planning/plan_parts/P2.md:273-274`
- **Category:** Determinism & Auditability (`INV-MONEY-1`, `P3A §16.3`, `P3C §25`)
- **Detailed Rationale:**
  `P2:293-294` mandates *"Engine f64 values reaching the ledger, money or a Contract output become `ExactQty` through one logged rounding with a declared rule (121)"*, yet `P2 §8.4` never defines `RoundingRule` in its Rust types! GAAP/FA postings (`§25`) require `HalfToEven`, IRS tax schedules (`§25`) require `HalfAwayFromZero`, and rational dual bounds (`P3A §16.3`) require `OutwardBound`. Defining `RoundingRule` once in `fforest-core::money` eliminates ad-hoc `.round()` drift.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -273,2 +273,4 @@
 pub struct Money { unit: FaUnitRef /* code + version; scale from FA */, mantissa: i128 }
+pub enum RoundingRule { HalfToEven /* GAAP/FA default */, HalfAwayFromZero /* tax schedules */,
+                        OutwardBound /* dual bounds, §16 */, TruncateTowardZero }
 pub struct MoneyBasis { level: PriceLevel,   // Nominal | Real { base, deflator }
```

---

### 22. [R2-22] Guard `GATE-CAL-01`'s pilot estimator `d̂ = 12·s²_w / (p̄(1 − p̄))` against `0/0` (`NaN`) when `p̄ ∈ {0, 1}`

- **Target:** `planning/plan_parts/P2.md:702-705`
- **Category:** Numerical Edge Case in Brand-New `GATE-CAL-01` Rule
- **Detailed Rationale:**
  `P2.md:702-704`'s newly added clustered pilot estimator is mathematically sound for interior `p̄ ∈ (0, 1)`, but computes `d̂ = 12·s²_w / (p̄(1 − p̄))` without a boundary guard. If a 30-world discovery pilot happens to achieve `100%` coverage (`p̄ = 1`, `s²_w = 0`) or `0%` coverage (`p̄ = 0`), `d̂` evaluates to `0/0 = NaN`, crashing or bypassing step 4 (`R = max(50, ⌈20.5(1 + 11ρ_U)⌉)`)! Adding an explicit fail-closed degenerate-pilot guard (`p̄ ∈ {0, 1} ⇒ ρ_U = 1`, i.e., conservative `R = 246`, and specifying unbiased `R_p − 1` denominator for `s²_w`) makes `GATE-CAL-01` fail-closed on every possible pilot realization.

```diff
--- a/planning/plan_parts/P2.md
+++ b/planning/plan_parts/P2.md
@@ -702,4 +702,5 @@
   2. **Estimate the design effect.** Take it from the spread of world-level post-alarm coverage:
-     d̂ = 12·s²_w / (p̄(1 − p̄)), and ρ̂ = (d̂ − 1)/11 clipped to [0, 1]. Because it works through the variance of the
-     world mean, this estimator holds for autocorrelated as well as exchangeable indicators.
+     d̂ = 12·s²_w / (p̄(1 − p̄)) (with unbiased `R_p − 1` variance `s²_w`), and ρ̂ = (d̂ − 1)/11 clipped to [0, 1];
+     if a pilot is degenerate (`p̄ ∈ {0, 1}`), fail closed to `ρ_U = 1` (`R = 246`). Because it works through the
+     variance of the world mean, this estimator holds for autocorrelated as well as exchangeable indicators.
```

---

## Consolidated Cross-Part Inconsistency & Factual-Error Summary

### A. Cross-Part Inconsistencies (`P2` / `P3C` vs `P5B`, `P4`, `P3A`, `PLAN_SPINE`, `R1_rulings.md`)
1. **Unresolved `R1_rulings.md` `R-01` & `R-06` in `P2 §11` (`R2-03`):** `P2:828-829` omits `P5B §33.7`'s six provenance fields inside `epistemic`; `P2:803` lacks `fix_cmd: Option<Command>` + `fix_hint: String`.
2. **Stale `P2` refusal pointers + 9 duplicates & 4 exit conflicts (`R2-04`):** `P2:433` still cites `FFOREST-REF-140` (`→ P3C 123`); `P2:789-790` still lists `123–139` as free despite `P3C 123–129` and `P3A 130–138`; exit/ownership conflicts across `P3C 417/P2 105–109`, `P3C 419/P2 104`, `P3C 405/P2 122`, `P3C 411/P5B 252` (exit 3 vs 7), `P2 120/P5B 252` (exit 3 vs 7, `R-04`), `P2 227/P5B 258` (exit 3 vs 6), `P2 101 & P3C 126/P3A 130,701` (exit 3 vs 8), and `P3C 404,406,407/P2 490,491`.
3. **Duplicate incompatible types in `P3C §24.3–24.4` (`R2-05`):** `VolumeBasis` contradicts `P2 §8` (`MassBasis`/`VolumeKind`/`BoardFeet<R>`) and pollutes `P5B` `dialects.toml`; `SendState` drops 4 states of `P4 §28.6` `EffectState`.
4. **`FuzzedPoint` 30 m `CellId` leak (`R2-06`):** `P2:418` exposes 30 m `nominal: CellId` in main closure, conflicting with `P5B INV-DATA-2` and `P3A INV-GROW-8`.
5. **Determinism & `KernelCtl` (`R2-08`):** `P2:937` omits `determinism` from `KernelCtl`; `P2:945` conflicts with `R1_rulings.md R-14` on default confirmation `BitwisePortable`.
6. **`fforest-hazard::damage` vs `P3A` / `P4 F-11` (`R2-09`):** `P3C:173` takes `&StandState` (not `StandSliceMut`, `R-12`) and omits conserved `StepWitness` (`INV-GYM-10`).
7. **Duplicate OPEN items & missing `OutcomeVintageRule` (`R2-12`):** `P2 OPEN-FCST-1` (M0) vs `P4 OPEN-AUTH-10` (M2); `P2 OPEN-CLAIM-1` vs `P3C OPEN-RISK-2`; `P2:583` lacks `P5B §33.4` `OutcomeVintageRule`.
8. **Unregistered verbs & registries (`R2-15`):** `P3C:191, 193` (`hazard placement/vintage show`) missing from `§21.8`; `P3C:724` (`effect release`) does not exist in `P4 §28.15` (`effect execute`); `protocols/requirements/tax_rules.toml` unlinked from `§29.4`.
9. **Stale/wrong anchors (`R2-07`):** `P3C:110` `PX-7` (`→ PX-16`); `P3C:542` `Sovereign` cites `§10` (`→ §28.11/App F.3`) and omits `PossessionMode` (`R-07`); stale `INV-B7-*`/`INV-B2-*`/`OPEN-B7-*`/`INV-LB-5`/`INV-GYM-04,06` IDs.
10. **Plot + card evidence class (`R2-16`):** `P2:93` (`Derived`) vs `P3C:327` (`ModelledCalibrated` at best) reconciled via `NL-2/NL-13`.

### B. Demonstrably Wrong Claims / Re-Derived Math / Code-Level Bugs
1. **`P3C:948` (`GATE-ACCT-02`, `R2-01`):** Requiring `≥ 19/20` catch and `≤ 1/20` false flags across 9 classes gives a target `(0.95, 0.05)` system a joint pass probability of **$0.7358^{18} = 0.0040$ (99.6% false fail!)** and only `0.329` at `(0.98, 0.02)`.
2. **`P3C:737` (`GATE-FIELD-03`, `R2-01`):** Requiring `≥ 95/100` catch and `≤ 5/100` false flags gives a target `(0.95, 0.05)` system a joint pass probability of **$0.616^2 = 0.380$ (62% false fail!)**.
3. **`P2:304` (`ForestTime { num: i64, den: NonZeroU32 }`, `R2-02`):** Cannot represent `1 µs` (`den = 8.64×10¹⁰ = 20.12× u32::MAX`) and overflows `u32` on a single addition `1/365 + 1 ms` (`lcm = 6.31×10⁹ = 1.47× u32::MAX`).
4. **`P3C:43-44` (`LANDFIRE`/`MTBS` lags, `R2-07`):** States LANDFIRE lags `17–21 mo` *"after year end"* (actual: `~9 mo` after year end; `17–21 mo` is post-Jan-1 registration `R`) and MTBS whole year `24 mo` (actual: `21–33 mo`, `P02-C06`).
5. **`P3C:797, 871, 902` (`IRC §194` & `Reg. 1.611-3`, `R2-10`):** `§194(b)(3)` bars trusts from the `$10,000` expensing deduction, NOT 84-month `§194(a)` amortization; `depletion_unit(basis, units)` omits full-year `Reg. 1.611-3(b)(2)` additions/growth/recruitment and `INV-ACCT-4` omits `immature_basis` transfer conservation.
6. **`P2:703` (`GATE-CAL-01` pilot estimator, `R2-22`):** `d̂ = 12·s²_w / (p̄(1 − p̄))` divides by `0` (`NaN`) whenever a discovery pilot yields `p̄ ∈ {0, 1}`.
