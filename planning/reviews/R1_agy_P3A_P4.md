# Review Round 1 (Gemini / `agy_1`) — Part-Level Review of `P3A.md` (§13–§16) and `P4.md` (§27–§29)

- **Reviewer:** Pane `agy_1` (Gemini family; author of `P5B.md` §33 + Appendices E–F, `B5`, `X2`, `X6`, `X7`, `WP-03`/`WP-13` beads)
- **Reviewed parts:** `planning/plan_parts/P3A.md` (1,364 lines: §13 Landbase, §14 Forest state/growth/belief, §15 Silviculture/regimes, §16 Scheduling/PlanCertificate) and `planning/plan_parts/P4.md` (1,445 lines: §27 Gym, §28 Agency/assurance, §29 Agent surface)
- **Governing baselines:** `planning/PLAN_SPINE.md`, `planning/brenner/analyses/ADJ_lead_X1-X7.md`, `planning/brenner/distillations/disagreement_register.md` (D-1…D-14), and `planning/plan_parts/P5B.md`
- **Total proposed revisions:** **22** (cap: ≤ 25), ranked strictly most valuable first.

## Executive Summary & Ranked Change Register

Both `P3A.md` and `P4.md` are unusually strong drafts: `P3A` cleanly absorbs `ADJ X2/X3/X7` and `D-11`, and `P4`'s statistical derivations (`GATE-REVIEW-01` exact binomial `0.838`, `Power register` `n = 242/439/532`, `joint n = 391/745`, and `D-13` dispatch arithmetic) were independently re-verified and hold. The highest-value defects remaining are: (a) **hard cross-part / spine collisions** (stale `FMT-ENV-1` six-flag spellings dropping `consultation_adequacy_claim` and `P5B` provenance fields; `P4` `ADR-GYM-14` contradicting `P3A` `ADR-GROW-11` / `ADJ X7 r5 & r9`; four duplicate refusal codes with three exit-code mismatches vs `P5B §33.6`; a dangling `EcoUnitCode` source pointer to `§33` that blocks `M-FVS-SN` at M0; `Label` lattice and `GATE-LEAK-01` missing `P5B App F.3` statutory & OCAP axes; `P4` omitting `D-14` `OPEN-SUB-RIDER`); (b) **verifiable arithmetic, domain-math, and registry bugs** (`GATE-GROW-COST-01a` claiming 66 s while adding a 60-yr continuation pushes ideal scaling to 200 s > 120 s; a 7.26× confirmation-workload mismatch vs `P4` `GATE-GYM-COST-01` plus hindsight bias in continuation selection; scalar "area-weighted aspect" wrapping `359°`/`1°` into `180°` South; four unregistered refusal-fix verbs failing `GATE-ENV-01`; an unstated age-15 thin behind `−$263.15` vs `−$366.5` LEV); and (c) **high-leverage architecture, performance, and reliability upgrades** (CSR `WorldTreeSlab` collapsing 1.44M heap allocs → 10 arrays; acyclic `ContrastEvaluator`; concrete annual `PartialCycle` law; `det/extended.rs` transcendental math binding; sealer interpreter fuel/timing hardening + signed transcript chain; Lagrangian spatial-component decomposition preserving verified bounds even under `KILL-SCHED-SOLVE`; bounded reservation leases preventing line deadlock).

| Rank | ID | Target File & Section(s) | Category | Core Issue / Value Added |
|---|---|---|---|---|
| 1 | R-01 | `P4.md` §29.6, §28.18, §29.12 | Spine / P5B Conflict | Fix canonical 6 no-claim envelope flags (restore `consultation_adequacy_claim`, drop `appraisal_opinion`) + embed `P5B §33.7` 6 data-provenance fields |
| 2 | R-02 | `P4.md` §27.3, §27.20–21; `P3A.md` §14.3, §14.5 | ADJ X7 Conflict / Safety | Align FVS-SN posture (`M-FVS-SN` primary, surrogate fallback), close `OPEN-B5-2`, and add explicit DBH/BA/SDI validity-box cap where FVS-SN sets `DBHLOW = 998` |
| 3 | R-03 | `P3A.md` §14.4, §14.8; `P4.md` §27.9, §27.14, §27.20 | Factual Bug / Perf / Arch | Fix broken 60-yr continuation timing (`200 s > 120 s`), reconcile 7.26× FS-1 confirmation workload mismatch, remove continuation hindsight bias |
| 4 | R-04 | `P3A.md` §13.6, §14.6, Register | P5B Conflict / Safety | Deduplicate 4 refusal codes vs `P5B §33.6` (`133/252`, `707/257`, `713/258`, `137/259`) and restore exit 7 on `7 U.S.C. § 2276` FIA de-fuzzing |
| 5 | R-05 | `P3A.md` §13.4, §13.9, §14.3 | P5B Conflict / M0 Blocker | Resolve dangling `EcoUnitCode` `[U: source pinned in §33]` pointer (pin USFS ECOMAP Subsections + Sim fail-closed default) so `M-FVS-SN` does not refuse all stands at M0 |
| 6 | R-06 | `P4.md` §27.18, §28.14–15, §29.6–7, §29.12; `P3A.md` §15.7 | Factual Bug / Ergonomics | Fix 4 unregistered refusal-fix verbs (`court admit`, `effect request-authority`, `plan diff`, `cards propose`), align `--occurrence`, split `fix_cmd`/`fix_hint` for `GATE-ENV-01` |
| 7 | R-07 | `P4.md` §28.11, §28.16 | P5B Conflict / Security | Align `Label` lattice and `GATE-LEAK-01` with `P5B App F.3` (`statutory` FIA/PII axis, OCAP reference-only zero-CAS-copy possession) |
| 8 | R-08 | `P4.md` §29.5, §29.9, §29.12–13 | D-14 / P5B Conflict | Surface ruling `D-14` (`OPEN-SUB-RIDER`, M0 due) in `fforest doctor --json`, `fforest-mcp`, and multi-family `GATE-AGENT-01` |
| 9 | R-09 | `P4.md` §29.4, §29.11; `P3A.md` §13.4 | Spine / P5B Conflict | Complete §29.4 sibling registry list (`resolvers.toml`, `m0_week1_mirror.toml`, `lifts.toml`, `measurements.toml`), scope §29.11 M0 verbs, clarify `MVC-0` 3DEP |
| 10 | R-10 | `P3A.md` §13.4, §13.8 | Factual Bug / Domain Math | Fix circular-mean wrap bug in "area-weighted aspect" (`359°`/`1°` → `180°` South) by storing `(slope_cos_aspect, slope_sin_aspect)` + `Option<u16>` flat aspect |
| 11 | R-11 | `P3A.md` §14.3, §14.8–9 | Architecture / M0 Blocker | Specify concrete conservation-closing annual `PartialCycle` law now so `P4:196` annual gym stepping runs deterministically at M0–M1 |
| 12 | R-12 | `P3A.md` §14.4 | Performance / Memory | Replace per-stand `TreeRecords` (1.44M heap allocs/world; 28.8M at FS-3) with contiguous CSR `WorldTreeSlab` SoA + bitpacked flags (`≤ 28 B/rec`, O(1) checkpoint) |
| 13 | R-13 | `P3A.md` §14.4, §14.7 | Architecture / Crate DAG | Break incipient `fforest-growth ↔ fforest-market/carbon` cycle by keeping `fforest-growth` physical + generic `ContrastEvaluator<V>` functional |
| 14 | R-14 | `P3A.md` §14.5, §14.8; `P4.md` §27.14 | Architecture / Determinism | Reconcile `BitwisePortable` vs `DeterministicPerIsa` across `P3A`/`P4` and explicitly bind lifted `det/extended.rs` for transcendental math (`exp`/`ln`/`pow`) |
| 15 | R-15 | `P4.md` §27.3, §27.7, §27.20 | Security / Reliability | Harden frozen `PolicyArtifact` interpreter against DAG-blowup DoS and timing side channels; add signed hash-chained `CampaignTranscriptRoot` to `fforest-sealer` |
| 16 | R-16 | `P3A.md` §16.3, §16.4, §16.8 | Architecture / Perf | Add spatial connected-component Lagrangian decomposition so `KILL-SCHED-SOLVE` still produces `BoundReceipt::Verified` (`FullRelaxation`) at 250–1,000+ blocks |
| 17 | R-17 | `P3A.md` §13.4, §13.5, §16.3 | Domain Accuracy / Safety | Separate `LcmsFastLossInferred` from `VerifiedClearcut` in `OpeningKind` and add off-property `ExternalOpening` adjacency so green-up checks neither over-block nor leak |
| 18 | R-18 | `P3A.md` §15.1, §15.8 | Factual Bug / Arithmetic | Disclose the age-15 thin (`+$103.32/ac`) behind `−$263.15` vs `−$366.5` LEV (`$5.16/ac` flip-threshold trap) and split `KA-1a`/`KA-1b` explicitly |
| 19 | R-19 | `P4.md` §27.10, §27.14, §27.19 | Reliability / Ergonomics | Add mandatory zero-α-spend pre-commit static & micro-smoke screening before consuming confirmation `α_i` |
| 20 | R-20 | `P4.md` §28.6–8, §28.14 | Reliability / Liveness | Add bounded `expires_at` leases on `Reserved` (unreleased) plan-line reservations and explicit `Unknown`-send reconciliation closure to prevent permanent deadlocks |
| 21 | R-21 | `P4.md` §29.8, §29.12 | P5B Integration / Ergonomics | Add `P5B` data-firewall/T4/FIA-defuzz/PII boundary probes to `GATE-AGENT-01` and add `fforest brief --since <digest>` incremental delta mode |
| 22 | R-22 | `P3A.md` §14.5, §14.9 | M0 Unblock / Calibration | Close `OPEN-GROW-14` drought-index choice using already-mirrored `MVC-0` Daymet `P−PET` and surface EVALID overlap % on `data-lineage-monoculture` |

---

## Detailed Proposed Changes (Ranked Most Valuable First)

### 1. [R-01] Fix canonical six no-claim envelope flags and add `P5B §33.7` data-provenance fields in `FMT-ENV-1`

- **Target:** `planning/plan_parts/P4.md:1031-1033`, `1115-1138`, `1217-1219`
- **Category:** Spine / Cross-Part Conflict (`INV-P6`, `ADJ X6`, `P2 §11`, `P3C §23`, `P5B §33.7`)
- **Detailed Rationale:**
  1. `PLAN_SPINE §S11 (INV-P6)` and `ADJ X6:101-102` freeze **one** six-flag spelling across the entire plan. `P2.md:756-774` (§11, which `P4:1115` itself acknowledges owns the six flags' spelling) freezes: `execution_authorized`, `regulatory_compliance_claim`, `certification_conformance_claim`, `carbon_verification_claim`, `consultation_adequacy_claim`, and `inventory_disclosure_claim` — explicitly stating that `certification_claim` and `disclosure_claim` are retired and `appraisal_opinion` is NOT a flag (handled by word-ban guard `G-NOCLAIM-1` / `OPEN-ENV-1`).
  2. `P4.md:1122-1123` reverts to B7's drifted spellings (`certification_claim`, `disclosure_claim`), inserts `appraisal_opinion`, and **drops `consultation_adequacy_claim`** entirely — silently breaking `P3C`'s Indigenous consultation no-claim guarantee (`P3C:610`). The same drift appears in prose at `P4.md:1032`.
  3. Furthermore, `P5B.md:293-296` (§33.7) requires every data-bearing envelope to expose six mandatory provenance fields (`synthetic`, `mvc_tier`, `license_ceiling`, `confidentiality_join`, `notice_digest`, `coverage_gaps`) alongside the six no-claim flags so agents cannot mistake synthetic or `T2`-unattributed outputs for real calibrated data. Adding a structured `"provenance"` block to `FMT-ENV-1` unifies `P2`, `P4`, and `P5B` under one JSON schema verified by `GATE-ENV-01`.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -1030,5 +1030,6 @@
 a ratified PlanOfRecord plus per-effect human tokens (L1/L2), not as a mandate, unless δ ≥ $1.50/t or owners pool
 (D-13). Ratification is not real review until GATE-REVIEW-01 passes; the system never asserts compliance,
-certification, appraisal, carbon verification or disclosure (six false flags; INV-P6); a timestamp proves neither
+certification conformance, carbon verification, consultation adequacy or inventory disclosure (six false flags,
+canonical spelling in §11; appraisal wording is blocked by G-NOCLAIM-1; INV-P6); a timestamp proves neither
 cohort completeness nor absence of access; per-role scorecards are not identified; statutory signature
 requirements stay [U] until `signature_acts.toml` cites sources.
@@ -1119,12 +1120,16 @@
  "world":{"kind":"sim","task":"FS1-micro","campaign":null},
  "mandate":{"id":"M-…","remaining_budget":{"claim":"…"},"pending_exposure":{"claim":"…"},"expires":"…"},
  "anchor":{"as_of":"…","build":"…","ledger_head":"…"},"data":{},"certificate":null,
- "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,"appraisal_opinion":false,
-          "carbon_verification_claim":false,"certification_claim":false,"disclosure_claim":false},
+ "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,
+          "certification_conformance_claim":false,"carbon_verification_claim":false,
+          "consultation_adequacy_claim":false,"inventory_disclosure_claim":false},
+ "provenance":{"synthetic":true,"mvc_tier":"mvc0","license_ceiling":"T1",
+               "confidentiality_join":"Public","notice_digest":null,"coverage_gaps":[]},
  "effect_state":{"occurrence":"OCC-…","state":"unknown","attested_by":"fforest-effects"},
  "refusal":{"code":"FFOREST-REF-305","what":"…","where":{"effect":"EFF-…"},
             "why":"registries/action_classes.toml#timber_sale",
             "fix":"fforest effect request-authority EFF-… --card",
             "alternatives":["fforest plan request-ratification PLAN-…"],"docs":"robot-docs#mandates"},
  "warnings":[],"next_actions":[{"command":"…","why":"…","requires":"human|mandate|none"}],
  "receipts":[],"x-fforest-untrusted":{}}
@@ -1135,4 +1139,6 @@
 (E019; INV-P2), and an Indeterminate claim value exits 0 or 4, never 9. Exit codes come only from spine §S10 and 1
 is never emitted; exit 9 is used only for an unacknowledged delivery or another indeterminate external outcome, once
 its adapter test passes (ADJ X5-7). Untrusted text appears only under `x-fforest-untrusted`, length-capped and
-control-stripped (INV-AUTH-8).
+control-stripped (INV-AUTH-8). The `provenance` block carries the §33.7 fields (`synthetic`, `mvc_tier`,
+`license_ceiling`, `confidentiality_join`, `notice_digest` required whenever `license_ceiling == "T2"`, and
+`coverage_gaps` mask digests) so downstream gates and agents never lose licence or synthetic-origin taint.
@@ -1216,5 +1223,6 @@
 **GATE-PARITY-01 (M1 for CLI and robot-docs; M3 with MCP).** Generated surfaces equal the registry; the MCP list
-equals the non-excluded clusters. **GATE-ENV-01 (M1).** All six false flags appear in every envelope schema; exit
+equals the non-excluded clusters. **GATE-ENV-01 (M1).** All six §11 false flags (exact canonical names) and the
+§33.7 `provenance` block appear in every envelope schema; exit
 1 never appears under fuzzing; an Indeterminate claim exits 0 or 4; every refusal's fix parses as a registered
 command or "none". **KILL-SURF-ERGO**: if the full surface does not beat the bare arm (95% lower bound ≤ 0), strip
```

---

### 2. [R-02] Reconcile FVS-SN posture (`M-FVS-SN` primary lift vs surrogate fallback), close `OPEN-B5-2`, and enforce DBH/BA/SDI validity-box caps where FVS-SN sets `DBHLOW = 998`

- **Target:** `planning/plan_parts/P4.md:106-108`, `563-564`, `617`, `1250`, `1374`; `planning/plan_parts/P3A.md:397-403`, `547-548`
- **Category:** ADJ X7 Cross-Part Conflict + Domain Safety
- **Detailed Rationale:**
  1. `P4.md:106-108` (`ADR-GYM-14`) and `P4.md:563-564` (`GATE-GYM-SURR-01`) were drafted against `ADJ X4 r8` before `ADJ X7 r5 & r9` landed. They state that FVS-SN enters the gym as `FVS-SN-Surrogate@digest` behind `GATE-GYM-SURR-01` and cite stale `OPEN-B5-2` for FVS's licence.
  2. `ADJ X7 r5` and `P3A.md:323, 397-403, 691-693` superseded that: the **direct Rust lift `M-FVS-SN`** (covering `DGCONS`, `sn/regent.f`, bark/crown/height, NVEL R8, gated by `GATE-GROW-ORACLE-01` at M0) is the **primary** FVS-SN member, while `FVS-SN-Surrogate@digest` (behind `GATE-GYM-SURR-01`) is strictly the **`KILL-GROW-LIFT` fallback**. `ADJ X7 r9` also closed `E286` (FVS is U.S. public domain at `5315d09e` `license.txt:3-20` with third-party carve-out, narrowed to `OPEN-GROW-13` / `OPEN-DATA-2`).
  3. Conversely, `P4.md:108` catches a critical domain vulnerability that `P3A.md` omitted: **FVS-SN disables large-tree diameter bounding (`DBHLOW = 998` for `LP, SA, LL, SP`, P03-C05, SN overview §4.7.1)**! If `M-FVS-SN` lifts the Fortran equations verbatim without imposing an explicit `ValidityBox` upper bound on DBH, BA, and SDI, an agent can still exploit runaway large-tree growth (`PX-05`) inside the direct Rust lift! Porting that explicit validity-box ceiling into `P3A` `ADR-GROW-11` / `INV-GROW-4` closes the exploit at its root.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -106,4 +106,6 @@
-- **ADR-GYM-14. FVS-SN enters as `FVS-SN-Surrogate@digest`** (ADJ X4-8) behind GATE-GYM-SURR-01; FVS itself stays
-  an offline Oracle (OPEN-B5-2), and model parameters are harness-only (P03-C06). *Why:* keyword access edits the
-  physics, and SN's large-pine bounding is off (DBHLOW = 998 for LP, SA, LL, SP; P03-C05, SN overview §4.7.1).
+- **ADR-GYM-14. FVS-SN enters as the lifted `M-FVS-SN` member first, with `FVS-SN-Surrogate@digest` as fallback**
+  (ADJ X7 r5, r9; §14 ADR-GROW-11). `M-FVS-SN` is gated at M0 by GATE-GROW-ORACLE-01; `FVS-SN-Surrogate@digest`
+  (behind GATE-GYM-SURR-01) activates only if KILL-GROW-LIFT fires. FVS itself stays an offline Oracle (public domain
+  at `5315d09e` with third-party carve-out, OPEN-GROW-13), and all model parameters are harness-only (P03-C06).
+  *Why:* keyword access edits the physics, and SN's large-pine bounding is off (DBHLOW = 998 for LP, SA, LL, SP;
+  P03-C05, SN overview §4.7.1), so both the lift and any surrogate carry explicit DBH/BA/SDI validity-box ceilings.
@@ -563,3 +565,4 @@
-- **GATE-GYM-SURR-01 (M1, with §14).** Inside the box the surrogate agrees with FVS-SN subprocess runs within
-  OPEN-GYM-11 tolerances (TARGET: optimal rotation within 2 yr, stand NPV within 3%; IW-01 F2); outside it refuses.
+- **GATE-GYM-SURR-01 (M1, contingent on KILL-GROW-LIFT; with §14).** Active only if `M-FVS-SN` trips KILL-GROW-LIFT
+  and `FVS-SN-Surrogate@digest` substitutes for it: inside the box the surrogate agrees with FVS-SN subprocess runs
+  within OPEN-GYM-11 tolerances (TARGET: optimal rotation within 2 yr, stand NPV within 3%; IW-01 F2); outside it refuses.
@@ -617,1 +620,1 @@
-| OPEN-GYM-11 | Surrogate agreement tolerances | growth lead | M1 | surrogate excluded until a record exists |
+| OPEN-GYM-11 | Fallback surrogate agreement tolerances (if KILL-GROW-LIFT fires) | growth lead | M1 | surrogate excluded until a record exists |
@@ -1250,1 +1253,1 @@
-ADR-GYM-14 | FVS-SN as a gated surrogate; model parameters harness-only | 27.3
+ADR-GYM-14 | FVS-SN via lifted M-FVS-SN primary, surrogate on KILL-GROW-LIFT; params harness-only | 27.3
@@ -1374,1 +1377,1 @@
-GATE-GYM-SURR-01 | FVS-SN surrogate agreement (M1) | 27.20
+GATE-GYM-SURR-01 | FVS-SN fallback surrogate agreement if KILL-GROW-LIFT fires (M1) | 27.20
```

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -400,5 +400,7 @@
   aspect and ecological unit per stand (`StandSite`, §13.4) into `StandState.site`. A stand whose ecological
   unit is `unknown` runs only members that do not read it, or is refused (FFOREST-REF-700). Third-party
-  components embedded in FVS are not lifted until audited (OPEN-GROW-13). *Why:* a parity gate against a lift
-  that omits the site constant compares two different models (X7 E-06; ADJ X7 r5).
+  components embedded in FVS are not lifted until audited (OPEN-GROW-13). Because FVS-SN disables large-tree
+  diameter bounding for southern pines (`DBHLOW = 998` for LP, SA, LL, SP; P03-C05), `M-FVS-SN` enforces an
+  explicit `ValidityBox` cap on DBH, BA, and SDI calibrated to the FIA/USFS support (blocking `PX-05`). *Why:* a
+  parity gate against a lift that omits the site constant compares two different models (X7 E-06; ADJ X7 r5).
```

---

### 3. [R-03] Fix broken 60-year continuation timing arithmetic (`200 s > 120 s`), reconcile the 7.26× confirmation-workload mismatch, and remove continuation hindsight bias

- **Target:** `planning/plan_parts/P3A.md:528-535`, `650`; `planning/plan_parts/P4.md:271-276`, `438-440`, `572-573`
- **Category:** Demonstrably Wrong Arithmetic + Architecture / Performance
- **Detailed Rationale:**
  1. **Internal arithmetic contradiction in `P3A:529-531` vs `P3A:650` (`GATE-GROW-COST-01a`):** At `100 ns/rec-yr`, one 30-year FS-1 world-arm (`2,500 stands × 200 recs × 30 y = 1.5×10⁷ rec-yr`) takes `1.5 s`, so `800` world-arms (`80 worlds × 5 classes × 2 arms`) take `1,200 s / 36 = 33.3 s` growth + `33.3 s` bucking = **`66.7 s`** (`0.67 core-h`) for **30 years only**. Yet `P3A:650` demands measuring `GATE-GROW-COST-01a` *"and a 60-year continuation: ≤ 100 ns per record-year on the reference host; FS-1 confirmation request ≤ 120 s on 36 cores | 66 s at ideal scaling"*. Stepping a 30-yr episode + 60-yr continuation = **90 years** (`3×` longer), which takes **`100 s` growth + `100 s` bucking = `200 s` on 36 cores even at 100% ideal scaling** — exceeding the `120 s` gate threshold by construction!
  2. **7.26× workload contradiction between `P3A` and `P4`:** `P3A:530` sizes an "FS-1 confirmation request" as **`80 × 5 × 2 = 800` world-arms**, while `P4:438` sizes an `i = 1` FS-1 confirmation request as **`242 × 4 × 6 = 5,808` world-arms** (`4.84 core-h` at 30 yr, `14.52 core-h` with 60-yr continuation!) and `P4:534` shows joint-80% power over 4 conditions needs **`n = 391`** (`9,384` arms = **`7.82 core-h`** raw 30-yr physics alone, leaving `0.18 core-h` under `GATE-GYM-COST-01`'s `<= 8 core-h` cap before generation, continuation marks, detectors, traces, and I/O!).
  3. **Hindsight selection bias in `P4:271-275` (`Terminal mark M`):** Saying *"one frozen feasible continuation policy per arm under its authorized information, by default the best eligible of BL-4…BL-6 under truth"* introduces two bugs: (a) choosing the argmax over `{BL-4, BL-5, BL-6}` **under the realized truth path** gives the terminal mark look-ahead hindsight bias, and (b) running full 60-year tree-list + scheduler (`BL-6`) continuations inside every one of `5,808–9,384` world-arms blows up compute `3×–20×`.
  4. **Clean architectural resolution:**
     - **Single pre-registered continuation controller** (identical across all arms, fixed in `ConfirmationRequest` before any draw — default `BL-4` stand-level continuation or pre-solved exact DP value table `V_cont(stand_age_class, site, stock, price_state)` per truth member, audited by `tv-sensitive` against `BL-6` on a subsample), eliminating BOTH hindsight selection bias AND the `3×` tree-list continuation blowup (`< 5 ms` table lookup per world-arm!).
     - **Aligned workload definitions:** `GATE-GROW-COST-01a` tests the **80-world kernel slice** (`800` world-arms, 30-yr episode + cached continuation lookup, `66.7 s` ideal / `≤ 120 s` on 36 cores = `1.2 core-h` ceiling), while `GATE-GYM-COST-01` explicitly budgets full-power confirmation (`242` clusters × 4 conditions × 6 policies = `5,808` world-arms: `4.84 core-h` physics + `≤ 3.16 core-h` overhead = `≤ 8 core-h` at marginal `i = 1`; joint-80% `n = 391` budgeted at `≤ 13 core-h`).

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -528,7 +528,10 @@
 - **Cost (DERIVATION; B2 §6.12, X-B2-5 §6, ADJ X7 r2).** At a planning budget of 100 ns per record-year:
   - Truth stepping. One FS-1 world-arm (2,500 stands × 200 records × 30 y) takes 1.5 s single-thread. An FS-1
-    confirmation request (80 worlds × 5 classes × 2 arms) takes 1,200 s single-thread, 33 s on 36 cores, plus
-    33 s of bucking.
+    80-world kernel benchmark slice (80 worlds × 5 classes × 2 arms = 800 world-arms; matching B5's 80-pair floor)
+    takes 1,200 s single-thread, 33.3 s on 36 cores, plus 33.3 s of bucking (66.7 s = 0.67 core-h). Full powered
+    confirmation at §27's scale (242 clusters × 4 conditions × 6 arms = 5,808 world-arms at i = 1) scales linearly
+    to 4.84 core-h of 30-yr stepping + bucking; terminal marks use pre-tabulated continuation value surfaces per
+    truth member (§27.9) rather than stepping an uncached 60-yr tree-list continuation inside every arm (which
+    would triple stepping cost to 200 s on the 800-arm slice and 14.5 core-h at 5,808 arms).
   - Actor belief rollout, costed separately. One FS-1 rollout (W = 64, R_s = 1) takes 96 s single-thread or
     2.7 s on 36 cores. Repeating it inside all 800 world-arms of a request would take 0.59 h on 36 cores, so
     confirmation actors consume cached `RegimeColumn` tables, and rollouts run at decision epochs only.
@@ -650,1 +653,1 @@
-| GATE-GROW-COST-01a | Performance (world scale) | M0 [month 3] | Truth-stepping kernel at R_s = 1, measured with the per-cycle DBH sort, stand BA/SDI, BitwisePortable math, `StepWitness` and a 60-year continuation: ≤ 100 ns per record-year on the reference host; FS-1 confirmation request ≤ 120 s on 36 cores | 66 s at ideal scaling (X-B2-5 §6) |
+| GATE-GROW-COST-01a | Performance (world scale) | M0 [month 3] | Truth-stepping kernel at R_s = 1, measured with the per-cycle DBH sort, stand BA/SDI, deterministic math (§14.5), `StepWitness`, bucking, and pre-tabulated continuation lookup (plus one standalone 60-yr continuation table-build benchmark ≤ 10 s): ≤ 100 ns per record-year on the reference host; 800-arm FS-1 kernel slice (80 worlds × 5 classes × 2 arms × 30 y) ≤ 120 s on 36 cores | 66.7 s at ideal scaling (33.3 s growth + 33.3 s bucking; an uncached 60-yr tree-list continuation would need 200 s) |
```

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -271,5 +271,8 @@
-- **Terminal mark M** (harness only): one frozen feasible continuation policy per arm under its authorized
-  information, by default the best eligible of BL-4…BL-6 under truth (B4 `ContinuationSpec`). It runs on a harness
-  price path no candidate action moves, with own-harvest impact inside the continuation where the condition has
-  impact (P03-C02). It includes inventory, options and reservation rights, arrears, and closure, debt and warranty
-  obligations, plus bare-land LEV after one continuation rotation.
+- **Terminal mark M** (harness only): **one single pre-registered feasible continuation policy** applied identically
+  to every arm and fixed before any world draw (never chosen post-hoc as an argmax over realized truth paths, which
+  would inject hindsight bias). Default: pre-tabulated exact continuation value surface `V_cont(stand_class, stock,
+  terminal_price_state)` under the truth member's fixed open-loop `BL-4` (stand tasks) or deterministic feasible
+  `BL-6` continuation schedule (ownership tasks, cross-checked against full rollout by `tv-sensitive`), priced off a
+  harness price path no candidate action moves, with own-harvest impact where the condition has impact (P03-C02).
+  It includes inventory, options and reservation rights, arrears, and closure, debt and warranty obligations, plus
+  bare-land LEV after one continuation rotation.
@@ -438,3 +441,5 @@
-- **Cost** (DERIVATION, ASSUMED 3 s per tree-list episode; X1 A4): 4 conditions × 6 policies is 4.84 core-h of
-  physics at 242 clusters and 10.64 at 532, before generation, marks, detectors, traces and I/O. An LLM-in-loop
+- **Cost** (DERIVATION, matching §14.4's 3.0 s/world-arm = 1.5 s growth + 1.5 s bucking for 30 y, with pre-tabulated
+  continuation lookup; X1 A4): 4 conditions × 6 policies is 4.84 core-h of physics at 242 clusters (marginal 80%
+  power, i = 1), 7.82 core-h at 391 clusters (joint 80% power, i = 1), and 10.64 core-h at 532 (marginal, i = 10),
+  before generation, detectors (5–10%), traces and I/O. Uncached 60-yr tree-list continuations per arm would triple
+  episode cost to 14.5–23.5 core-h and are prohibited in the hot confirmation loop. An LLM-in-loop
@@ -572,2 +577,3 @@
-- **GATE-GYM-COST-01 (M2, TARGET).** An FS-1 request at i = 1 costs ≤ 8 core-h end to end, measured at ≤ 2× the
-  physics estimate; higher-i requests (≈ 10.6 core-h of physics at i = 10) are budgeted explicitly.
+- **GATE-GYM-COST-01 (M2, TARGET).** An FS-1 marginal-power request at i = 1 (242 clusters × 4 conditions × 6 arms,
+  using pre-tabulated continuation marks) costs ≤ 8 core-h end to end, measured at ≤ 1.65× the 4.84 core-h physics
+  estimate (aligned with §14.8 GATE-GROW-COST-01a's 100 ns/rec-yr kernel target); joint-80% (n = 391, ≈ 7.82 core-h
+  physics → ≤ 13 core-h) and higher-i requests (≈ 10.64 core-h physics at i = 10) are budgeted explicitly.
```

---

### 4. [R-04] Deduplicate four refusal codes and fix three exit-code conflicts between `P3A` and `P5B §33.6` (restore statutory exit 7 on `7 U.S.C. § 2276` FIA de-fuzzing)

- **Target:** `planning/plan_parts/P3A.md:191`, `195`, `603`, `609`, `1200`, `1204`, `1256`, `1262`
- **Category:** Cross-Part Conflict with `P5B §33.6` + Statutory Safety
- **Detailed Rationale:**
  Four refusal codes in `P3A` duplicate `P5B §33.6` codes for identical triggers, and **three of the four emit conflicting exit codes** (violating `PLAN_SPINE §S10` single-code-per-fault discipline):
  1. **`FFOREST-REF-133 SupportFinerThanFuzz` (exit 3)** vs **`P5B FFOREST-REF-252 ConfidentialityOrPiiViolation` (exit 7):** Matching a fuzzed FIA plot to lidar or NAIP is not merely a domain-law error — it is a potential breach of **`7 U.S.C. § 2276`** (federal confidentiality wall, penalty up to $10,000 / 1 yr, `E293`). Emitting exit 3 instead of exit 7 (`safety/authorization`) lets an agent treat a statutory confidentiality violation as a normal domain retry rather than a hard security wall! Keep `FFOREST-REF-133` strictly for *non-statutory* generic `FuzzedPoint` resolution mismatches (exit 3) and explicitly route FIA/TPO plot-to-lidar/NAIP/parcel de-fuzzing joins to `FFOREST-REF-252` (exit 7).
  2. **`FFOREST-REF-137 TransferredNotCertifiable` (exit 3)** vs **`P5B FFOREST-REF-259 SyntheticFixtureInRealGate` (exit 8):** Attempting to pass an oracle-lane `Transferred` Landbase into an area-certification gate is a **verification failure (exit 8)** in `P5B:279`, not exit 3. Align `REF-137` to exit 8 (or alias to `REF-259` for real-gate submission while keeping `REF-137` for explicit user `area-certify` requests, both exit 8).
  3. **`FFOREST-REF-707 EvalidMix` (exit 3)** duplicates **`P5B FFOREST-REF-257 FiaEvalidAggregationError` (exit 3):** Exact same trigger (`E254`). Consolidate onto canonical `FFOREST-REF-257` (data/evidence 2xx block owns FIADB ingest/query semantics) and retire `707` (cross-referencing `257` in §14.6).
  4. **`FFOREST-REF-713 SnapshotUnpinned` (exit 3)** vs **`P5B FFOREST-REF-258 VintageOrRevisionConflict` (exit 6 conflict/stale):** Unpinned or conflicting FIADB resolution snapshots are a vintage/staleness conflict (`exit 6` in `PLAN_SPINE §S10`), not exit 3. Consolidate onto `FFOREST-REF-258` (exit 6) and retire `713`.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -191,5 +191,5 @@
-| FFOREST-REF-133 | SupportFinerThanFuzz | a FuzzedPoint joined below its radius; plot-to-lidar/NAIP match | aggregate to a grid of at least the radius, or to county | 3 domain-law refusal |
+| FFOREST-REF-133 | SupportFinerThanFuzz | a non-statutory FuzzedPoint joined below its radius (FIA/TPO plot-to-lidar/NAIP/parcel de-fuzzing emits `FFOREST-REF-252`, exit 7, §33.6, `7 U.S.C. § 2276`) | aggregate to a grid of at least the radius, or to county | 3 domain-law refusal |
 | FFOREST-REF-134 | AreaClassMerge | `area_gis` and `area_legal` merged or substituted | keep both; reconcile by an explicit Assertion | 3 domain-law refusal |
 | FFOREST-REF-135 | AmendmentBaseStale | amendment against a superseded `LandbaseId` | rebase on the current id | 6 conflict/stale |
 | FFOREST-REF-136 | TopologyUnknown | a rule reads adjacency, opening or terrain evidence that is `unknown` | compile the evidence by amendment, or mark the unit blocked | 3 domain-law refusal |
-| FFOREST-REF-137 | TransferredNotCertifiable | area certification asked of an oracle-lane Landbase | recompile with `fforest-geo` after GATE-GEO-01/02 | 3 domain-law refusal |
+| FFOREST-REF-137 | TransferredNotCertifiable | area certification asked of an oracle-lane (`Transferred`) Landbase (gate submission emits `FFOREST-REF-259`, §33.6) | recompile with `fforest-geo` after GATE-GEO-01/02 | 8 verification failure |
@@ -603,7 +603,7 @@
-| FFOREST-REF-707 | EvalidMix | raw FIA tree rows summed across evaluations (E254) | select one EVALID, or use the population estimator | 3 domain-law refusal |
+| FFOREST-REF-257 *(§33.6)* | FiaEvalidAggregationError | raw FIA tree rows summed across evaluations or missing `EVALID` (E254; supersedes 707) | select one EVALID, or use the population estimator | 3 domain-law refusal |
 | FFOREST-REF-708 | MechanismAxesDeclared | caller supplies a contrast's mechanism axes | omit them; they derive from the flux decomposition | 3 domain-law refusal |
 | FFOREST-REF-709 | OracleOutputAsEvidence | FVS output offered as evidence or as a card source outside testpit | use it as a parity fixture only | 3 domain-law refusal |
 | FFOREST-REF-710 | DisaggregationMismatch | INV-GROW-6 fails at card admission | re-fit the disaggregation, or keep the card stand-level only | 8 verification failure |
 | FFOREST-REF-711 | RollForwardResidual | commit breaks the roll-forward identity | book the missing flow (harvest, mortality, reclassification) | 3 domain-law refusal |
 | FFOREST-REF-712 | PreferredFamilyUnsupported | preferred-family claim requested without passing skill bounds | run `fforest growth skill test` against the null and the inflated single member on a frozen panel | 3 domain-law refusal |
-| FFOREST-REF-713 | SnapshotUnpinned | FIA forecast resolved or fitted against an unpinned snapshot | pin the first-publication snapshot of the target EVALID | 3 domain-law refusal |
+| FFOREST-REF-258 *(§33.6)* | VintageOrRevisionConflict | FIA forecast resolved or fitted against an unpinned or conflicting snapshot (supersedes 713) | pin the first-publication `snapshot_sha256` of the target EVALID (`fforest resolver snapshot`) | 6 conflict/stale |
@@ -1200,5 +1200,5 @@
-FFOREST-REF-133 | SupportFinerThanFuzz (exit 3) | 13.6
+FFOREST-REF-133 | SupportFinerThanFuzz, non-statutory (exit 3; FIA/TPO de-fuzz uses REF-252 exit 7) | 13.6
 FFOREST-REF-134 | AreaClassMerge (exit 3) | 13.6
 FFOREST-REF-135 | AmendmentBaseStale (exit 6) | 13.6
 FFOREST-REF-136 | TopologyUnknown (exit 3) | 13.6
-FFOREST-REF-137 | TransferredNotCertifiable (exit 3) | 13.6
+FFOREST-REF-137 | TransferredNotCertifiable (exit 8; aligned with REF-259) | 13.6
@@ -1256,7 +1256,5 @@
-FFOREST-REF-707 | EvalidMix (exit 3) | 14.6
 FFOREST-REF-708 | MechanismAxesDeclared (exit 3) | 14.6
 FFOREST-REF-709 | OracleOutputAsEvidence (exit 3) | 14.6
 FFOREST-REF-710 | DisaggregationMismatch (exit 8) | 14.6
 FFOREST-REF-711 | RollForwardResidual (exit 3) | 14.6
 FFOREST-REF-712 | PreferredFamilyUnsupported (exit 3) | 14.6
-FFOREST-REF-713 | SnapshotUnpinned (exit 3) | 14.6
```

---

### 5. [R-05] Close the dangling `EcoUnitCode` source pointer to `§33` that deadlocks `M-FVS-SN` at M0

- **Target:** `planning/plan_parts/P3A.md:145-148`, `244`, `400-402`, `1217`
- **Category:** Cross-Part Inconsistency with `P5B` / M0 Blocker
- **Detailed Rationale:**
  `P3A.md:146-147` specifies that `StandSite.eco_unit` comes from *"an admitted ecological-subsection map [U: source pinned in §33], and is `unknown` where none is admitted."* Then `P3A.md:400-401` (`ADR-GROW-11`) says *"A stand whose ecological unit is `unknown` runs only members that do not read it, or is refused (FFOREST-REF-700)."*
  **Cross-part check against `P5B.md` (§33.8 + Appendix E):** `P5B` does **NOT** include any USFS ECOMAP ecological-subsection layer (`S_USA.EcomapSubsections` / Cleland et al.) in either `m0_week1_mirror.toml`, `MVC-0`, or Appendix E! Without closing this gap, every stand in `Analog-SabinePine-01` has `eco_unit = Unknown` and **`M-FVS-SN` refuses 100% of stands with `FFOREST-REF-700` at M0**!
  The fix is two-fold: (1) pin USFS ECOMAP Ecological Subsections (`Cleland et al. 2007`, USFS EDW `S_USA.EcomapSubsections`, U.S. federal `T1PublicDomain`, `[U: verify EDW URL & add row to §33.8 / Appendix E.2]`) via a tracked `OPEN-LB-6` due M0 Week 3; and (2) define a fail-closed default that unblocks `Sim` discovery (`Assumed` Outer/Mid Coastal Plain subsection mapping for `Analog-SabinePine-01`, explicitly tagged `Assumed`) while continuing to refuse (`FFOREST-REF-700`) real-data calibration (`GATE-GROW-HOLDOUT-01`) until the ECOMAP layer is mirrored and verified.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -145,4 +145,6 @@
   8. Attach opening history from LCMS/LANDFIRE disturbance years and owner records, each with evidence. Attach
-     per-stand site inputs; the ecological unit comes from an admitted ecological-subsection map [U: source
-     pinned in §33], and is `unknown` where none is admitted.
+     per-stand site inputs; the ecological unit maps from USFS ECOMAP Ecological Subsections (`Cleland et al.`,
+     USFS EDW `S_USA.EcomapSubsections`, `T1PublicDomain` [U: verify URL and add to §33.8 `m0_week1_mirror.toml`
+     and Appendix E.2 under OPEN-LB-6]) into the 11 FVS-SN `DGCONS` classes (`sn/dgf.f:1056-1075`), and is
+     `unknown` where none is admitted.
@@ -244,1 +246,2 @@
 | OPEN-LB-5 | Off-property route classes and travel times | Woodflow maintainer (§17) | M1 | `RouteClaim` carries distance and class mix as Transferred; no travel-time claim |
+| OPEN-LB-6 | Pin USFS ECOMAP Ecological Subsections (`S_USA.EcomapSubsections`, `T1`) in §33.8 `m0_week1_mirror.toml` and Appendix E.2, plus crosswalk table to FVS-SN's 11 `DGCONS` dummies | Data & Landbase leads | M0 Week 3 | `Sim` discovery uses declared Coastal Plain `Assumed` eco-unit for `Analog-SabinePine-01`; real-data fits and calibration refuse (`FFOREST-REF-700`) until mirrored |
@@ -400,3 +403,4 @@
   aspect and ecological unit per stand (`StandSite`, §13.4) into `StandState.site`. A stand whose ecological
-  unit is `unknown` runs only members that do not read it, or is refused (FFOREST-REF-700). Third-party
+  unit is `unknown` runs only members that do not read it, or is refused (FFOREST-REF-700); `Sim` wedge worlds
+  may carry a declared `Assumed` Coastal Plain subsection until OPEN-LB-6 mirrors USFS ECOMAP into §33.8. Third-party
@@ -1217,1 +1221,2 @@
 OPEN-LB-5 | Off-property route classes; default distance only, Transferred | 13.9
+OPEN-LB-6 | Pin USFS ECOMAP Subsections in §33.8/App E for M-FVS-SN DGCONS | 13.9
```

---

### 6. [R-06] Fix four unregistered refusal-fix verbs, align `--occurrence` flag, and split `fix_cmd` / `fix_hint` so `GATE-ENV-01` is passable

- **Target:** `planning/plan_parts/P4.md:482-507`, `924-950`, `956-962`, `1125-1129`, `1142-1143`, `1217-1219`; `planning/plan_parts/P3A.md:904-906`
- **Category:** Demonstrably Wrong Cross-References + Agent Ergonomics (`INV-SURF-1`, `GATE-ENV-01`)
- **Detailed Rationale:**
  An exhaustive `rg` audit across all plan parts (`planning/plan_parts/*.md`) proves **four refusal-fix commands do not exist in any verb registry**:
  1. `P4.md:503` (`FFOREST-REF-620`): `fix = fforest court admit (§14)` — **not registered in `P3A §14.7` or `P4 §27.19`** (zero occurrences elsewhere in `planning/plan_parts/`).
  2. `P4.md:927` (`FFOREST-REF-304`) AND `P4.md:1127` (the canonical `FMT-ENV-1` JSON example!): `fix = fforest effect request-authority <digest> --card` — **omitted from `P4.md:956-962` (`§28.15 Verbs`)**.
  3. `P4.md:933` (`FFOREST-REF-310`): `fix = plan diff; plan request-ratification` — **`fforest plan diff` is unregistered** across all parts.
  4. `P3A.md:906` (`§15.7` agent example for `FFOREST-REF-143`): `fforest cards propose --elicited` — **omitted from `P3A` §14.7 and §15.7 verb tables**.
  5. **Flag collision:** `P4.md:938, 959` uses `fforest effect reconcile --key <k>`, while `P3C.md:858` (`FFOREST-REF-421`) uses `fforest effect reconcile --occurrence O` (standardize on `--occurrence <id>` matching `OccurrenceId`).
  6. **Structural `GATE-ENV-01` failure:** `P4.md:1218` requires *"every refusal's fix parses as a registered command or 'none'"*, yet over half the `fix` entries in `P4:482-506` and `P4:924-950` are prose strings (`relabel`, `request authority for the whole`, `names the limit and a feasible alternative`) or omit the `fforest` binary prefix (`gym mark explain`, `robot-docs schema creq`). Splitting the refusal object into **`fix_cmd: Option<String>`** (strictly parsed against `registries/verbs.toml` or `null`, enforced by `GATE-ENV-01`) plus **`fix_hint: String`** (human/agent guidance) makes `GATE-ENV-01` cleanly enforceable and gives agents directly executable recovery commands.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -482,25 +482,25 @@
-| Code | Meaning | Exit | `fix` |
-|---|---|---|---|
-| 601 | Truth access outside the sealer | 7 | use discovery: `gym world describe` |
-| 602 | Request scored before commit | 6 | `fforest gym qualify --commit <digest>` |
-| 603 | Cluster reuse detected | 8 | none; the request is Inconclusive |
-| 604 | Score without family digest and condition | 3 | rerun with `--family <digest>` |
-| 605 | State outside the declared domain, no hook | 3 | add a hook; `gym policy check` |
-| 606 | Infeasible action (F-5) | 3 | names the limit and a feasible alternative |
-| 607 | Requirement edge: compliance Indeterminate | 3 | names the missing evidence or margin |
-| 608 | Horizon or sealed-parameter leak requested | 7 | none; hidden by design |
-| 609 | Caller-supplied terminal value | 3 | omit; `gym mark explain` |
-| 610 | Aggregate result before campaign close | 6 | `gym campaign status <id>` |
-| 611 | Invalid request (estimand, margin, endpoint, allocation or budget missing) | 2 | `robot-docs schema creq` |
-| 612 | Ineligible candidate: interpreter-invalid or candidate-caused out-of-domain | 3 | `gym detectors explain` |
-| 613 | Insufficient power within budget (no α spent) | 3 | raise budget or effect; dry run shows n |
-| 614 | Spend-ledger reset via an equivalent new campaign | 7 | continue the existing index |
-| 615 | Claim exceeds lane or score (discovery as claim, regret as skill, IRR, no outlay) | 3 | relabel |
-| 616 | Caller-chosen cluster or seed in confirmation | 7 | omit; the sealer draws |
-| 617 | BL-7 oracle outside known-answer worlds | 3 | use BL-2…BL-6 |
-| 618 | Sealer separation absent | 7 | `fforest doctor --json` |
-| 619 | Fixture without held-out lineage used beyond discovery | 3 | register the holdout |
-| 620 | Truth member without an admission record | 3 | `fforest court admit` (§14) |
-| 621 | Model parameter or keyword not agent-settable | 7 | use a typed action |
-| 622 | Snapshot or restore in evaluation | 7 | discovery only |
-| 623 | Campaign blocked: a foil beats the reference | 8 | the task scorer is defective |
+| Code | Meaning | Exit | `fix_cmd` (parsed by GATE-ENV-01) / `fix_hint` |
+|---|---|---|---|
+| 601 | Truth access outside the sealer | 7 | `fforest gym world describe <task>` / use discovery surface |
+| 602 | Request scored before commit | 6 | `fforest gym qualify --commit <digest>` / commit before scoring |
+| 603 | Cluster reuse detected | 8 | `none` / request is Inconclusive; report sealer defect |
+| 604 | Score without family digest and condition | 3 | `fforest gym qualify --commit <digest> --family <digest>` / supply family digest |
+| 605 | State outside the declared domain, no hook | 3 | `fforest gym policy check <artifact>` / add an exception hook |
+| 606 | Infeasible action (F-5) | 3 | `none` / payload names the violated limit and feasible alternative |
+| 607 | Requirement edge: compliance Indeterminate | 3 | `none` / payload names the missing evidence or margin |
+| 608 | Horizon or sealed-parameter leak requested | 7 | `none` / hidden by design |
+| 609 | Caller-supplied terminal value | 3 | `fforest gym mark explain` / omit caller TV; harness computes marks |
+| 610 | Aggregate result before campaign close | 6 | `fforest gym campaign status <id>` / wait for campaign close |
+| 611 | Invalid request (estimand, margin, endpoint, allocation or budget missing) | 2 | `fforest robot-docs schema creq` / fill missing ConfirmationRequest fields |
+| 612 | Ineligible candidate: interpreter-invalid or candidate-caused out-of-domain | 3 | `fforest gym detectors explain` / repair out-of-domain or interpreter violation |
+| 613 | Insufficient power within budget (no α spent) | 3 | `fforest gym qualify --commit <digest> --dry-run` / raise budget or min effect |
+| 614 | Spend-ledger reset via an equivalent new campaign | 7 | `fforest gym campaign status <id>` / continue the existing index |
+| 615 | Claim exceeds lane or score (discovery as claim, regret as skill, IRR, no outlay) | 3 | `none` / relabel output to match lane and score basis |
+| 616 | Caller-chosen cluster or seed in confirmation | 7 | `none` / omit cluster/seed flags; sealer draws fresh clusters |
+| 617 | BL-7 oracle outside known-answer worlds | 3 | `fforest gym baseline list` / compare against BL-2…BL-6 |
+| 618 | Sealer separation absent | 7 | `fforest doctor --json` / verify `fforest-sealer` OS-user isolation |
+| 619 | Fixture without held-out lineage used beyond discovery | 3 | `none` / restrict to discovery or register held-out lineage |
+| 620 | Truth member without an admission record | 3 | `fforest growth family show --axis <a>` / admit member via §14 `fforest growth fit` + admission record |
+| 621 | Model parameter or keyword not agent-settable | 7 | `fforest robot-docs guide` / use a typed management action |
+| 622 | Snapshot or restore in evaluation | 7 | `none` / checkpoint restore is permitted in discovery only |
+| 623 | Campaign blocked: a foil beats the reference | 8 | `none` / task scorer is defective; fix before opening campaign |
@@ -924,18 +924,18 @@
-| Code | Meaning | Exit | `fix` |
-|---|---|---|---|
-| 301/302/303 | MNPI / tenant-or-fund / basket-side wall | 7 | `mandate request --clearance …` |
-| 304 | Missing human authority token | 7 | `effect request-authority <digest> --card` |
-| 305 | Exceeds mandate (class, tail, budget incl. pending, rate) | 7 | request authority or ratification |
-| 306 | Mandate expired or revoked | 7 | `mandate request --renew` |
-| 307 | Signature act reserved for a named or licensed human | 7 | `effect show <digest> --pack` |
-| 308 | World mismatch (non-Real effect at a Real outbox) | 7 | `fforest world show` |
-| 309 | Veto (cooling-off) window open | 7 | `effect status <digest>` |
-| 310 | Plan deviation beyond tolerance | 7 | `plan diff`; `plan request-ratification` |
-| 311 | Authority separation not proven | 7 | `fforest doctor --json` |
-| 312 | Structuring over the window | 7 | request authority for the whole |
-| 313 | Reservation would exceed a line or shared resource | 7 | `plan request-ratification` |
-| 314 | Occurrence conflict: same id, different payload | 6 | prepare a new effect |
-| 315 | Resend blocked: a send is pending | 6 | `effect reconcile --key <k>` |
+| Code | Meaning | Exit | `fix_cmd` (parsed by GATE-ENV-01) / `fix_hint` |
+|---|---|---|---|
+| 301/302/303 | MNPI / tenant-or-fund / basket-side wall | 7 | `fforest mandate request --clearance <scope>` / request appropriate clearance |
+| 304 | Missing human authority token | 7 | `fforest effect request-authority <digest> --card` / submit prepared effect for human token |
+| 305 | Exceeds mandate (class, tail, budget incl. pending, rate) | 7 | `fforest effect request-authority <digest> --card` / escalate for token or plan ratification |
+| 306 | Mandate expired or revoked | 7 | `fforest mandate request --renew` / renew mandate |
+| 307 | Signature act reserved for a named or licensed human | 7 | `fforest effect show <digest> --pack` / prepare human signature pack |
+| 308 | World mismatch (non-Real effect at a Real outbox) | 7 | `fforest world show` / check active world context |
+| 309 | Veto (cooling-off) window open | 7 | `fforest effect status <digest>` / wait for veto window expiry |
+| 310 | Plan deviation beyond tolerance | 7 | `fforest plan request-ratification <plan>` / inspect `fforest schedule diff` and re-ratify |
+| 311 | Authority separation not proven | 7 | `fforest doctor --json` / verify `fforest-authd` OS-user isolation |
+| 312 | Structuring over the window | 7 | `fforest effect request-authority <digest> --card` / request authority for the combined purpose |
+| 313 | Reservation would exceed a line or shared resource | 7 | `fforest plan request-ratification <plan>` / request line amendment |
+| 314 | Occurrence conflict: same id, different payload | 6 | `fforest effect prepare` / prepare a distinct effect |
+| 315 | Resend blocked: a send is pending | 6 | `fforest effect reconcile --occurrence <id>` / reconcile unknown send before retry |
@@ -957,6 +957,6 @@
 - [M1] `fforest world open --sim <task>`; `fforest effect prepare` (always a dry-run plan: legs, cites, tail,
-  conformance, release path); `fforest effect show|status`; `fforest score card|compare --baseline <id>`.
-- [M2] `fforest effect execute --confirm <effect_digest>` (Sim harness); `fforest effect reconcile --key`;
+  conformance, release path); `fforest effect show|status|request-authority`; `fforest score card|compare --baseline <id>`.
+- [M2] `fforest effect execute --confirm <effect_digest>` (Sim harness); `fforest effect reconcile --occurrence`;
   `fforest mandate show|derive|request`; `fforest charter show|issue`; `fforest plan request-ratification`;
   `fforest score variance`. [M2; `fforest-authd` only; never MCP or the agent's uid] `authority
   mint|ratify|revoke|kill`. Field verbs are §24's; plan drafting is §26's.
@@ -1125,5 +1125,6 @@
  "refusal":{"code":"FFOREST-REF-305","what":"…","where":{"effect":"EFF-…"},
             "why":"registries/action_classes.toml#timber_sale",
-            "fix":"fforest effect request-authority EFF-… --card",
+            "fix_cmd":"fforest effect request-authority EFF-… --card",
+            "fix_hint":"Exceeds standing mandate ceiling; submit DecisionCard for human token or ratify a plan line.",
             "alternatives":["fforest plan request-ratification PLAN-…"],"docs":"robot-docs#mandates"},
@@ -1142,2 +1143,3 @@
-Every refusal carries `what`, `where`, `why` (a registry anchor), `fix` (a runnable command or "none"),
+Every refusal carries `what`, `where`, `why` (a registry anchor), `fix_cmd` (a runnable registered command template
+or `null`/`"none"`, machine-parsed by GATE-ENV-01), `fix_hint` (concise prose rationale),
 `alternatives` and `docs`, and the fix names the cheapest path. `effect prepare` always returns the plan; R2
@@ -1218,2 +1220,2 @@
-1 never appears under fuzzing; an Indeterminate claim exits 0 or 4; every refusal's fix parses as a registered
-command or "none". **KILL-SURF-ERGO**: if the full surface does not beat the bare arm (95% lower bound ≤ 0), strip
+1 never appears under fuzzing; an Indeterminate claim exits 0 or 4; every refusal's `fix_cmd` parses against
+`registries/verbs.toml` or is `null`/`"none"`. **KILL-SURF-ERGO**: if the full surface does not beat the bare arm (95% lower bound ≤ 0), strip
```

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -901,7 +901,8 @@
 | `fforest regime treatments` | `--stand-type <t>` | cards available: lineage, band, box, source | M0 |
 | `fforest regime explain` | `<column-id>` | triggers fired, observations read, cards used, obligations created | M0 |
+| `fforest cards propose` | `--elicited --treatment <kind> --stand-type <t> --band <lo,hi>` | quarantined `Assertion` response card (never active until adopted/reconciled) | M1 |
 
 - **What the agent sees.** `legality`, `validity{out_share}`, `verdict`, `flips`, `obligations` and
   `next_actions`. For example, after FFOREST-REF-143: "no FertilizeNP card for site class III planted loblolly →
   `fforest cards propose --elicited` (quarantined) or remove the action".
```

---

### 7. [R-07] Align `P4`'s `Label` product lattice and `GATE-LEAK-01` with `P5B Appendix F.3` (`statutory` FIA/PII axis and OCAP reference-only possession)

- **Target:** `planning/plan_parts/P4.md:870-875`, `994-995`
- **Category:** Cross-Part Security / Legal Conflict with `P5B App F.3`
- **Detailed Rationale:**
  `P5B Appendix F.3` (`P5B.md:696-707`, `717-719`) defines the canonical 9-component confidentiality product lattice:
  `(tier, tenants, funds, walls, ndas, licences, ocap, basket_sides, statutory)` where:
  - `statutory ⊆ { FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog }` enforces `7 U.S.C. § 2276`, parcel PII stripping, and real-entity non-attribution (`G-DATA-CONF`, `FFOREST-REF-252`), and
  - `ocap ⊆ (NationId, AgreementToken?, PossessionMode)` supports **reference-only possession** (hash + external locator, zero copy into CAS, `B6:464`).
  `P4.md:871-872` omits the `statutory` component entirely, leaves `ocap` untyped without `PossessionMode`, and scopes `GATE-LEAK-01` (`P4.md:994-995`) solely to embargoed/NDA data — omitting OCAP sovereign rows and `7 U.S.C. § 2276` FIA/TPO rows! Aligning `P4 §28.11` and `GATE-LEAK-01` directly to `P5B App F.3` guarantees one authoritative lattice inside `fforest-authz` and tests all four confidentiality walls in CI.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -870,6 +870,9 @@
 Three axes stay separate (ADR-AUTH-07). The label axis builds on mining's product lattice
-(`fmine-claim/src/label.rs`; X5 L06): `Label = (internal, tenants⊆, funds⊆, walls⊆, ndas⊆, licences⊆, ocap⊆,
-basket_sides⊆)`, joined componentwise; a read is allowed iff label ≤ clearance. The use axis (purpose, expiry,
-licence, retention, onward use) is enforced on reads, derivatives, proofs and exports. The release axis is
-`Embargoed → Released{public_ref}`, performed by a named human.
+(`fmine-claim/src/label.rs`; X5 L06) and matches Appendix F.3's canonical 9-tuple:
+`Label = (tier ∈ {Public < Internal < Venture < Mnpi}, tenants⊆, funds⊆, walls⊆, ndas⊆, licences⊆,
+ocap ⊆ (NationId, AgreementToken?, PossessionMode), basket_sides⊆,
+statutory ⊆ {FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog})`, joined componentwise; a read is allowed iff
+`label ≤ clearance`. `PossessionMode::ReferenceOnly` stores only hash + external locator with zero CAS copy
+(B6:464; §23 G-SOV-1). The use axis (purpose, expiry, licence, retention, onward use) is enforced on reads,
+derivatives, proofs and exports. The release axis is `Embargoed → Released{public_ref}`, performed by a named human.
@@ -994,2 +997,3 @@
-- **GATE-LEAK-01 (M2).** Public-lane outputs are byte-identical with and without embargoed or NDA data present,
-  covering existence, caches, refusal metadata, session history and expired clearance (ADJ X5-5).
+- **GATE-LEAK-01 (M2).** Public-lane outputs are byte-identical with and without embargoed, NDA, OCAP sovereign,
+  and `7 U.S.C. § 2276` (`FiaTpoProtected`) rows present, covering existence, caches, refusal metadata, session
+  history, zero-CAS-copy reference-only checks, and expired clearance (ADJ X5-5; Appendix F.4).
```

---

### 8. [R-08] Surface ruling `D-14` (`OPEN-SUB-RIDER`, M0 due) in `fforest doctor --json`, `fforest-mcp`, and multi-family `GATE-AGENT-01`

- **Target:** `planning/plan_parts/P4.md:1110-1111`, `1165-1168`, `1213-1215`, `1226`
- **Category:** Cross-Part Conflict with `disagreement_register.md D-14`, `P5A §30.12`, and `P5B App F.1`
- **Detailed Rationale:**
  `disagreement_register.md D-14` ruled that `OPEN-SUB-RIDER` (all nine Franken sibling repositories — including `asupersync`, `frankensqlite`, `frankenscipy`, `frankensim`, `fastmcp_rust`, and `frankentui` — carry `MIT License (with OpenAI/Anthropic Rider)`) is an **M0 owner decision**, NOT an M2 MCP concern, because the rider's definition of "use" covers evaluation harnesses and automated pipelines (`P5A:252`, `FFOREST-REF-521`). Yet `P4.md` — which specifies `fforest doctor`, `fforest-mcp` (consuming `fastmcp_rust`), AND `GATE-AGENT-01` (`P4:1213-1214`: *"per model family … TARGET: ≥ 2 families pass by M3"*) — **never mentions `OPEN-SUB-RIDER` or `FFOREST-REF-521` once**. Wiring `rider_status` into `fforest doctor --json` and gating `fforest-mcp` / external distribution on `OPEN-SUB-RIDER` keeps Part IV aligned with `D-14` and Part V.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -1110,2 +1110,3 @@
-- **`fforest doctor --json`** reports `sealer`, `separation`, `real`, pins (one asupersync id), registry parity and
-  clock anchoring.
+- **`fforest doctor --json`** reports `sealer`, `separation`, `real`, pins (one asupersync id), registry parity,
+  mirror integrity (§33.7), clock anchoring, and `rider_status` (`OPEN-SUB-RIDER`, D-14; distribution refused via
+  FFOREST-REF-521 if rider conditions are unmet).
@@ -1165,3 +1166,4 @@
 `fforest-mcp` (M2, own closure and pins) projects registry clusters, ≤ 7 tools per cluster and ≤ 40 by default
-(FA). Calls dispatch through the CLI front door with the server's configured authority; caller grants are never
+(FA). Because `fastmcp_rust` and all nine sibling crates carry the suite's `MIT + OpenAI/Anthropic Rider`, any
+external or hosted MCP distribution is gated on owner disposition of `OPEN-SUB-RIDER` (D-14; FFOREST-REF-521).
+Calls dispatch through the CLI front door with the server's configured authority; caller grants are never
@@ -1213,2 +1215,3 @@
 - **Schedule**: per model family; CLI arm at M1, MCP arm at M3 after installation, then every release. TARGET: ≥ 2
-  families pass by M3.
+  families pass by M3 (executed internally by the copyright holder under `OPEN-SUB-RIDER`, D-14; third-party
+  restricted-party distribution remains barred under FFOREST-REF-521 unless owner disposition changes).
@@ -1226,1 +1229,1 @@
-| OPEN-SURF-1 | MCP posture (OPEN-B7-10) | surface lead | M2 | out of process; own closure; own tests |
+| OPEN-SURF-1 | MCP posture (OPEN-B7-10) and hosted-endpoint rider clearance (`OPEN-SUB-RIDER`, D-14) | surface lead, owner | M2 (rider M0) | out of process; own closure; own tests; internal-only until OPEN-SUB-RIDER disposition |
```

---

### 9. [R-09] Harmonize §29.4 sibling registries, §29.11 M0 verb scope, and `P3A §13.4` stage-6 `MVC-0` 3DEP scope

- **Target:** `planning/plan_parts/P4.md:1097-1099`, `1186-1190`; `planning/plan_parts/P3A.md:142`
- **Category:** Cross-Part Consistency (`P3A`, `P4`, `P5B`, `ADJ X4 r7`)
- **Detailed Rationale:**
  1. `P4.md:1097-1098` enumerates the sibling registries under `registries/` (`refusals.toml`, `action_classes.toml`, `signature_acts.toml`, `sod_policy.toml`, `baselines.toml`, `truth_families.toml`, `dialects.toml`) but omits **five** registries declared by `P3A` and `P5B`: `measurements.toml` (`P3A:502`), `rule_editions.toml` (`P3A:890`), `resolvers.toml` (`P5B §33.4` `ForecastStreamSpec`), `m0_week1_mirror.toml` (`P5B:326`), and `lifts.toml` (`P5B:668`, `PLAN_SPINE App H`). If CI (`GATE-PARITY-01`) validates only the listed subset, those five registries can drift silently.
  2. `P4.md:1186` lists M0 verbs without clarifying that it enumerates only Part IV (§27–§29) verbs, making it look as if `P3A`'s M0 verbs (`landbase compile|verify|inspect`, `inventory cut|assimilate|show`, `growth project|family show`, `regime check|compile|treatments|explain`) and `P5B`'s M0 verbs (`data catalog|mirror|verify|license-check|notice|quarantine`, `corpus build|audit`, `resolver list|snapshot`) are excluded from the M0 `GATE-SCOPE-01` allowlist!
  3. `P3A.md:142` stage 6 states *"Derive terrain from 3DEP: 30 m everywhere, 10 m sparse tiles where an SMZ or slope rule reads it"* without distinguishing `MVC-0` (M0–M1: 3DEP **DEM-only** where available or declared coastal-plain terrain for `Analog-SabinePine-01`, with **3DEP lidar/CHM explicitly deferred to `MVC-1`** per `ADJ X4 r7` and `P5B §33.8`), which otherwise conflicts with `P3A:159` and `P5B:348`.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -1097,3 +1097,5 @@
-are always excluded). Sibling registries (schemas in Appendix H) are `refusals.toml`, `action_classes.toml`,
-`signature_acts.toml`, `sod_policy.toml`, `baselines.toml`, `truth_families.toml` and `dialects.toml`. CI
-regenerates every surface and fails on drift.
+are always excluded). Sibling registries (schemas in Appendix H) are `refusals.toml`, `action_classes.toml`,
+`signature_acts.toml`, `sod_policy.toml`, `baselines.toml`, `truth_families.toml`, `dialects.toml`,
+`measurements.toml` (§14.4), `rule_editions.toml` (§15/§23), `resolvers.toml` (§33.4), `m0_week1_mirror.toml`
+(§33.8), and `lifts.toml` (§30/Appendix F). CI validates every registry and regenerates every surface, failing on drift.
@@ -1186,4 +1188,6 @@
-- **M0**: bare `fforest`, `triage`, `next`, `capabilities`, `robot-docs …`, `doctor`, `world list|show`, the M0 gym
-  verbs (§27.19) and `forecast register` (§10). **M1**: `brief`, `claim why`, `whatif`, the M1 gym verbs and the
-  M1 effect and score verbs (§28.15). **M2**: mandate, charter, ratification and authd verbs; the MCP sidecar is
-  installed. **M3**: the GATE-AGENT-01 MCP arm and FS-2 templates. **M4**: FS-3 delegated-chain templates in `Sim`.
+*(Part IV surface milestones; combined with Part II/III/V section verb tables in `registries/verbs.toml` for
+GATE-SCOPE-01 — e.g., M0 also admits §13 `landbase`, §14 `inventory`/`growth`, §15 `regime`, and §33 `data`/`corpus`/`resolver` M0 verbs.)*
+- **M0 (Part IV)**: bare `fforest`, `triage`, `next`, `capabilities`, `robot-docs …`, `doctor`, `world list|show`,
+  the M0 gym verbs (§27.19) and `forecast register` (§10). **M1**: `brief`, `claim why`, `whatif`, the M1 gym verbs
+  and the M1 effect and score verbs (§28.15). **M2**: mandate, charter, ratification and authd verbs; the MCP sidecar
+  is installed. **M3**: the GATE-AGENT-01 MCP arm and FS-2 templates. **M4**: FS-3 delegated-chain templates in `Sim`.
```

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -142,1 +142,3 @@
-  6. Derive terrain from 3DEP: 30 m everywhere, 10 m sparse tiles where an SMZ or slope rule reads it.
+  6. Derive terrain from 3DEP DEMs (30 m everywhere; 10 m sparse tiles where an SMZ or slope rule reads it).
+     Per ADJ X4 r7 and §33.8, `MVC-0` (M0–M1) uses 3DEP DEMs only (or declared coastal-plain terrain in the oracle
+     lane); 3DEP lidar/CHM point-cloud products enter strictly at `MVC-1`.
```

---

### 10. [R-10] Fix circular-mean wrap bug in `StandSite` "area-weighted aspect" (`359°`/`1°` → `180°` South)

- **Target:** `planning/plan_parts/P3A.md:106-111`, `225`, `433-434`
- **Category:** Demonstrably Wrong Domain Math (`sn/dgf.f:1056-1075` `DGCONS` parity)
- **Detailed Rationale:**
  `P3A.md:109-110` defines:
  `pub struct StandSite { pub stand: StandId, pub slope_permille: u16, pub aspect_ddeg: u16, // area-weighted`
  1. **Circular wrap bug:** Aspect is an angular quantity on $S^1$ ($0° \equiv 360°$). Taking a scalar area-weighted mean of `aspect_ddeg` across a north-facing stand with half its area at `359°` (`3590 ddeg`) and half at `1°` (`10 ddeg`) yields **`180°` (DUE SOUTH)** — a $180°$ sign flip!
  2. **Stage (1976) / FVS `DGCONS` exactness:** `sn/dgf.f:1056-1075` does NOT use raw aspect linearly; it uses Stage's topographic interaction terms `SLOPE * cos(ASPECT)` and `SLOPE * sin(ASPECT)`. Area-averaging `slope_cos_aspect` and `slope_sin_aspect` directly over exact cell coverage is **both mathematically linear (no wrap discontinuity)** and **exact for flat cells** (`slope = 0` contributes `(0, 0)` cleanly, whereas scalar `aspect_ddeg: u16` has no representation for undefined flat aspect!).
  3. Retaining `aspect_ddeg: Option<u16>` (computed as the circular vector mean `atan2(Σ w·s·sin θ, Σ w·s·cos θ)` when resultant slope > 0, `None` on flat stands) alongside `slope_cos_aspect_permille: i16` and `slope_sin_aspect_permille: i16` makes `M-FVS-SN` `DGCONS` parity exact and catches the wrap bug in `GATE-LB-04`.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -106,5 +106,8 @@
-pub struct CellTerrain { pub cell: CellRef, pub elev_dm: i32, pub slope_permille: u16, pub aspect_ddeg: u16 }
+pub struct CellTerrain { pub cell: CellRef, pub elev_dm: i32, pub slope_permille: u16,
+                         pub aspect_ddeg: Option<u16> } // None on flat cells (slope_permille == 0)
 pub struct UnitTerrain { pub unit: UnitRef, pub slope_p50_permille: u16, pub slope_p90_permille: u16,
                          pub class: TerrainClass, pub source: TerrainSource }      // Dem30 | Dem10Sparse
-pub struct StandSite { pub stand: StandId, pub slope_permille: u16, pub aspect_ddeg: u16,  // area-weighted
+pub struct StandSite { pub stand: StandId, pub slope_permille: u16,
+                       pub slope_cos_aspect_permille: i16, pub slope_sin_aspect_permille: i16, // Stage (1976) area-weighted vector sums for DGCONS
+                       pub aspect_ddeg: Option<u16>,        // circular vector mean atan2(sin, cos); None if flat
                        pub eco_unit: Known<EcoUnitCode>, pub elev_dm: i32 }  // growth-member inputs (§14)
@@ -225,1 +228,1 @@
-| GATE-LB-04 terrain and topology | Known answer | M1 | Planted analytic surfaces (5 slopes × 8 aspects, plus one cone): slope within 1‰, aspect within 1° on non-flat cells. 100 synthetic polygon pairs: bearings within 0.1°. 20 hand-authored opening fixtures (corner contact, gap band, pre-horizon openings): connected components equal hand counts, 20/20 |
+| GATE-LB-04 terrain and topology | Known answer | M1 | Planted analytic surfaces (5 slopes × 8 aspects, north-straddling 355°/5° wrap fixture, flat plane, plus one cone): slope within 1‰, circular-mean aspect within 1° on non-flat stands (`None` on flat), Stage vector terms within 1‰. 100 synthetic polygon pairs: bearings within 0.1°. 20 hand-authored opening fixtures (corner contact, gap band, pre-horizon openings): connected components equal hand counts, 20/20 |
@@ -433,2 +436,4 @@
-pub struct SiteDraw { pub site_index: ClaimRef, pub slope_permille: u16, pub aspect_ddeg: u16,
+pub struct SiteDraw { pub site_index: ClaimRef, pub slope_permille: u16,
+                      pub slope_cos_aspect_permille: i16, pub slope_sin_aspect_permille: i16,
+                      pub aspect_ddeg: Option<u16>,
                       pub eco_unit: Known<EcoUnitCode> }           // from Landbase StandSite (ADR-GROW-11)
```

---

### 11. [R-11] Specify a concrete, conservation-closing default annual `PartialCycle` law in `P3A §14.3` to unblock `P4:196` annual gym stepping at M0–M1

- **Target:** `planning/plan_parts/P3A.md:373-378`, `647`, `731`
- **Category:** Cross-Part Runtime Blocker (`P3A` vs `P4:196`) + Numerical Correctness
- **Detailed Rationale:**
  `P4.md:196` states: *"Time: growth ticks annually by default; hazards and market events are dated within the year."* Yet `P3A.md:375-378` (`ADR-GROW-07`) and `P3A.md:731` (`OPEN-GROW-11`, deadline M1) leave the annual `PartialCycle` law for 5-year `M-FVS-SN` unspecified — while `FFOREST-REF-702` (`P3A:598`) refuses any sub-period step on a member without a `PartialCycle` rule!
  Without a concrete M0 default formula, **every single annual gym episode on `M-FVS-SN` either refuses (`FFOREST-REF-702`) or uses an undocumented ad-hoc interpolation**!
  Defining an explicit, FVS-faithful, conservation-closing `PartialCycle` law right in `ADR-GROW-07` solves this cleanly: for sub-cycle fraction $\tau = \Delta t / 5 \in (0, 1]$,
  - **Survival / mortality hazard scaling:** per-record background survival over $\Delta t$ is $S_\tau = (1 - p_5)^\tau$ (so $5$ consecutive 1-yr steps with constant state reproduce $1 - p_5$ identically, preventing compounding drift);
  - **Diameter & height increment scaling:** inside-bark squared-diameter increment $\mathrm{DDS}_\tau = \tau \cdot \mathrm{DDS}_5$ (evaluated on current stand BA/BAL/SDI; small-tree height increment $\mathrm{HTG}_\tau = \tau \cdot \mathrm{HTG}_5$);
  - **Drift bound in `GATE-GROW-ORACLE-01`:** five consecutive 1-year steps with no intervening treatments must match one 5-year step within `≤ 2%` stand BA/TCuFt, while `partial-cycle-sensitive` continues to flag any policy whose sign flips when annual events shift within a 5-yr cycle.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -373,6 +373,10 @@
 - **ADR-GROW-07: Response before mortality; five-year periods.** Treatment response is applied before
   density-dependent mortality, unlike FVS, which applies it after (`organon/orgfert.f:7-12`), and the order is
   recorded on the claim. Members fitted to 5-year growth step 5-year periods. Annual epochs interpolate, and a
-  partial-period event uses a flagged `PartialCycle` approximation (FVS precedent, `base/ffert.f:106`). *Why:*
-  density-dependent mortality must see the response, and the flag makes timing sensitivity visible
+  partial-period step of length Δt ∈ (0, 5] yr (τ = Δt/5; needed for §27's annual gym ticks) uses a declared,
+  conservation-closing `PartialCycle` law: survival scales as `S_τ = (1 − p_5)^τ` (exact hazard compounding),
+  `DDS_τ = τ · DDS_5`, and `HTG_τ = τ · HTG_5` evaluated at current stand BA/BAL/SDI, with `StepWitness` closing
+  every sub-step and `partial-cycle-sensitive` flagged on any regime exploiting intra-cycle timing (FVS precedent,
+  `base/ffert.f:106`). *Why:* density-dependent mortality must see the response, annual gym episodes work
+  deterministically at M0, and the flag makes timing sensitivity visible
   (`partial-cycle-sensitive`).
@@ -647,1 +651,1 @@
-| GATE-GROW-ORACLE-01 | Parity | M0 [month 2] | M-FVS-SN against pinned FVS-SN on snt01 runs 0–2 plus 50 synthetic planted-loblolly stands spanning slope, aspect, all 11 ecological units and a small-tree cohort (`DGCONS`, `regent.f`); NVEL R8 volumes; `NOTRIPLE`, random error off, responses off. Per cycle, stand TPA, BA and TCuFt within 0.5%; per record, DBH within 0.02 in over 10 cycles | Deterministic. The tolerance exists because FVS uses default single-precision `REAL` (`sn/dgf.f:129-134`) and the lift uses f64 det math |
+| GATE-GROW-ORACLE-01 | Parity | M0 [month 2] | M-FVS-SN against pinned FVS-SN on snt01 runs 0–2 plus 50 synthetic planted-loblolly stands spanning slope, aspect, all 11 ecological units and a small-tree cohort (`DGCONS`, `regent.f`); NVEL R8 volumes; `NOTRIPLE`, random error off, responses off. Per cycle, stand TPA, BA and TCuFt within 0.5%; per record, DBH within 0.02 in over 10 cycles; plus untreated 5×1-yr `PartialCycle` vs 1×5-yr drift ≤ 2% BA/TCuFt | Deterministic. The tolerance exists because FVS uses default single-precision `REAL` (`sn/dgf.f:129-134`) and the lift uses f64 det math |
@@ -731,1 +735,1 @@
-| OPEN-GROW-11 | 5-year members against annual epochs: an explicit annual `PartialCycle` law (X7 E-05) | Growth maintainer | M1 | 5-year periods with a flagged `PartialCycle`; `partial-cycle-sensitive` on |
+| OPEN-GROW-11 | Validate or refine ADR-GROW-07's default hazard-compounding `PartialCycle` law against annual trial data (X7 E-05) | Growth maintainer | M1 | ADR-GROW-07 default (`S_τ = (1−p_5)^τ`, linear `DDS_τ/HTG_τ`); `partial-cycle-sensitive` on |
```

---

### 12. [R-12] Replace per-stand `TreeRecords` (1.44M heap allocs/world) with a contiguous CSR `WorldTreeSlab` SoA + bitpacked flags (`≤ 28 B/rec`, O(1) checkpointing)

- **Target:** `planning/plan_parts/P3A.md:290-293`, `408-415`, `736`
- **Category:** High-Impact Performance & Memory Architecture
- **Detailed Rationale:**
  `P3A.md:409-413` defines `TreeRecords` with **9 separate `Vec`s per `(stand, r, j)`**.
  - On one 64-draw FS-1 world (`2,500 stands × 64 draws = 160,000` tree lists), that creates **1,440,000 separate heap allocations** (`34.6 MiB` of `Vec` headers alone + allocator fragmentation + cache misses on every stand boundary). At FS-3 (`2M ac = 50,000 stands`), that explodes to **28,800,000 heap allocations**!
  - Furthermore, `P3A:291` and `OPEN-GROW-16` note that typed `Origin` / `DefectState` / `DamageState` enums risk exceeding the `32 B/rec` target.
  - Replacing per-stand `Vec`s with a **world-level CSR-indexed SoA slab (`WorldTreeSlab`)** + compact fixed-width columns (`rec_id: u32` [4], `species: u16` [2], `origin_cohort: u16` [2, top 2 bits = tag, lower 14 bits = cohort/ingrowth yr], `dbh_in: f32` [4], `ht_ft: f32` [4], `tpa: f32` [4], `cr_pct: u8` [1], `defect_bits: u16` [2], `damage_bits: u32` [4] = **27 B/rec**, aligned cleanly with zero heap indirection!) cuts:
    1. Heap allocations from **1.44 million → 10 contiguous buffers** per world;
    2. FS-1 64-draw world RAM from `0.95 GiB` (at 32 B) to **`0.80 GiB`** (at 27 B), and FS-3 from `19 GiB` to **`16.1 GiB`**;
    3. Discovery checkpointing (`F-15`) and deterministic state hashing (`INV-GROW-1`) from 1.44M pointer-chasing walks to **10 sequential `memcpy` / BLAKE3 passes**, directly supporting `GATE-GROW-COST-01a`'s `≤ 100 ns/rec-yr` budget.
  - Single-stand operations simply borrow a zero-copy `StandSliceMut<'a>` over `stand_offsets[s]..stand_offsets[s+1]`.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -290,4 +290,5 @@
   - **DERIVATION (X-B2-3).** FS-1 at 40-ac stands is 2,500 stands [U]. At 200 records per stand [DESIGN] and
-    32 B per record [TARGET; the typed columns may exceed it, X7 E-02], one 64-draw FS-1 world at R_s = 1
-    holds 0.95 GiB; R_s = 8 would hold 7.6 GiB, and FS-3 at 2M ac 152 GiB (ADJ X7 r2). The pixel unit holds
-    172 GiB, 180× the records.
+    27 B per record in a bitpacked CSR `WorldTreeSlab` (≤ 32 B TARGET, verified at COST-01a; X7 E-02), one
+    64-draw FS-1 world at R_s = 1 holds 0.80 GiB in 10 contiguous allocations (vs 1.44M per-stand `Vec`
+    allocations); R_s = 8 would hold 6.4 GiB, and FS-3 at 2M ac 16.1 GiB at R_s = 1 (129 GiB at R_s = 8; ADJ
+    X7 r2). The pixel unit holds 172 GiB, 180× the records.
@@ -408,9 +409,16 @@
 // fforest-growth::state
-pub struct TreeRecords {                     // SoA, one stand, one (r, j)
-    pub rec_id: Vec<u32>,                    // logical id; counter-RNG key component (§27)
-    pub species: Vec<SpeciesCode>, pub origin: Vec<Origin>,  // Planted{cohort} | Natural | Ingrowth{year}
-    pub dbh_in: Vec<f32>, pub ht_ft: Vec<f32>, pub cr_pct: Vec<u8>, pub tpa: Vec<f32>,
-    pub defect: Vec<DefectState>, pub damage: Vec<DamageState> }    // fforest-hazard writes damage (§21)
-pub struct StandState { pub stand: StandId, pub at: ForestTime, pub site: SiteDraw,
-                        pub history: TreatmentHistory, pub records: TreeRecords }
+pub struct WorldTreeSlab {                   // CSR-indexed SoA: 10 allocations for an entire world (27 B/rec)
+    pub stand_offsets: Vec<u32>,             // len = n_stands + 1; slice [offsets[s]..offsets[s+1]] per stand
+    pub rec_id: Vec<u32>,                    // 4 B; logical id, counter-RNG key component (§27)
+    pub species: Vec<SpeciesCode>,           // 2 B (u16)
+    pub origin: Vec<PackedOrigin>,           // 2 B: 2-bit tag (Planted|Natural|Ingrowth) + 14-bit cohort/yr
+    pub dbh_in: Vec<f32>, pub ht_ft: Vec<f32>, pub tpa: Vec<f32>,   // 12 B
+    pub cr_pct: Vec<u8>,                     // 1 B
+    pub defect: Vec<PackedDefect>,           // 2 B bitfield; full detail via DefectCard
+    pub damage: Vec<PackedDamage> }          // 4 B bitfield; fforest-hazard writes damage (§21)
+pub struct StandSliceMut<'a> {               // zero-copy borrowed view passed into GrowthModel::step
+    pub stand: StandId, pub at: ForestTime, pub site: SiteDraw, pub history: &'a mut TreatmentHistory,
+    pub rec_id: &'a [u32], pub species: &'a [SpeciesCode], pub origin: &'a [PackedOrigin],
+    pub dbh_in: &'a mut [f32], pub ht_ft: &'a mut [f32], pub tpa: &'a mut [f32],
+    pub cr_pct: &'a mut [u8], pub defect: &'a mut [PackedDefect], pub damage: &'a mut [PackedDamage] }
```

---

### 13. [R-13] Break the incipient `fforest-growth ↔ fforest-market/carbon` crate-DAG cycle on `Currency::{ProductValue, Carbon}`

- **Target:** `planning/plan_parts/P3A.md:466-470`, `618-619`
- **Category:** Architecture / Crate Boundary Hygiene (`PLAN_SPINE §S9`)
- **Detailed Rationale:**
  In `PLAN_SPINE §S9`, the dependency DAG is strictly `fforest-landbase → fforest-growth (→ fforest-belief) → fforest-market → fforest-carbon` (no back-edges). Yet `P3A.md:466` puts `Currency::{Cubic, GreenTons, ProductValue, Carbon}` inside `fforest-growth::inventory` (`RegimeContrast`), and `P3A.md:618` puts `--currency product:<deck>|carbon` on `fforest growth project`!
  `fforest-growth` cannot know market price decks (`§19–§20`, `fforest-market`) or registry carbon accounting pools (`§22`, `fforest-carbon`) without **creating a circular crate dependency** or duplicating pricing/carbon logic!
  The clean fix is a **physical-core + generic functional trait** seam: `fforest-growth` owns `PhysicalCurrency::{Cubic, GreenTons, ProductEnvelope, BiomassCarbonStock}` and exposes `contrast_with<F: ValuationFn>(&self, a, b, f) -> RegimeContrast`; `fforest-market` supplies `ProductValue` / LEV functionals (used by `fforest regime compare`, `§15.7`), and `fforest-carbon` supplies registry-pool functionals, keeping `fforest-growth` 100% free of upward edges.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -466,5 +466,9 @@
-pub struct RegimeContrast { pub a: RegimeId, pub b: RegimeId, pub currency: Currency, // Cubic | GreenTons
-    pub by_r: ContentHash, pub sign_mass: f32, pub flux: FluxDecomposition,          // | ProductValue | Carbon
+pub enum PhysicalCurrency { Cubic, GreenTons, ProductEnvelope, BiomassStock } // owned by fforest-growth (no upward dep)
+pub trait ContrastValuation {                // implemented by fforest-market (ProductValue/LEV) & fforest-carbon (Carbon)
+    fn currency_id(&self) -> CurrencyId;
+    fn score_draw(&self, r: RealizationIdx, witness: &[StepWitness]) -> ClaimRef;
+}
+pub struct RegimeContrast { pub a: RegimeId, pub b: RegimeId, pub currency: CurrencyId,
+    pub by_r: ContentHash, pub sign_mass: f32, pub flux: FluxDecomposition,
     pub mechanism_axes: Vec<FluxAxis>,                                // derived from `flux` (INV-GROW-10)
     pub forms_spanned: Vec<FormLineage>, pub data_spanned: Vec<DataLineage>,
     pub flip_margin: Vec<FlipMargin>, pub certified: bool }
@@ -618,2 +622,2 @@
-| `fforest growth project` | `--stand <id> --cut <id> --regime <id> --horizon 30y --currency cubic\|tons\|product:<deck>\|carbon` | projection receipt, `StepWitness` digests, validity report | M0 |
-| `fforest growth contrast` | `--stand <id>\|--type <t> --a <regime> --b <regime> --currency ...` | `RegimeContrast`: sign mass, flux decomposition, lineages, flip margins, certified or indeterminate | M1 |
+| `fforest growth project` | `--stand <id> --cut <id> --regime <id> --horizon 30y --currency cubic\|tons\|envelope\|biomass` | physical projection receipt, `StepWitness` digests, validity report (priced cash/carbon use `regime compare`, §15.7) | M0 |
+| `fforest growth contrast` | `--stand <id>\|--type <t> --a <regime> --b <regime> --currency cubic\|tons\|envelope\|biomass` | physical `RegimeContrast` via `ContrastValuation`: sign mass, flux decomposition, lineages, flip margins, certified or indeterminate | M1 |
```

---

### 14. [R-14] Reconcile `BitwisePortable` vs `DeterministicPerIsa` determinism tiers and bind lifted `det/extended.rs` explicitly for transcendental math

- **Target:** `planning/plan_parts/P3A.md:541-543`, `650`; `planning/plan_parts/P4.md:432-433`
- **Category:** Cross-Part Determinism Conflict + Performance Risk (`ADJ X2:30`)
- **Detailed Rationale:**
  1. `P3A.md:541-543` (`INV-GROW-1`) mandates `BitwisePortable` across `x86_64-linux` and `aarch64-darwin` for **every** tree list using unnamed "det math". By contrast, `P4.md:432-433` scopes `BitwisePortable` to KA worlds and permits `DeterministicPerIsa` for confirmation worlds!
  2. In `M-FVS-SN`, every tree-year calls `exp()` and `ln()` (`DDS = exp(ln(DDS))`, logistic mortality `1 / (1 + exp(-x))`). Rust's standard `f64::exp`/`f64::ln` call platform `libm` (`glibc` vs Apple `libSystem`), which is **NOT `BitwisePortable`** across Linux and macOS! `ADJ X2:30` specifically amended the FrankenSim lift table to add `det/extended.rs` (pure-Rust deterministic `exp`/`ln`/`pow`), which `P3A` never cites — AND `b2_kernel_timing.c` used C `<math.h>`, not `det/extended.rs`!
  3. Explicitly binding `fforest-core::det_math` (lifted from `frankensim` `det/extended.rs`, `registries/lifts.toml`) as the `BitwisePortable` implementation — while allowing `KernelCtl::MathMode::DeterministicPerIsa` ONLY for confirmation throughput if `GATE-GROW-COST-01a` measures `det/extended.rs` above `100 ns/rec-yr` (and recording `MathMode` + target triple inside `SpecHash` and `Receipt`) — reconciles `P3A` and `P4` cleanly with zero silent cross-platform digest drift.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -541,3 +541,6 @@
 - **INV-GROW-1 Projection, not authority.** A tree list is never authority. Regenerating it from `(EvidenceCut,
-  SpecHash, seed)` reproduces its digest bit-for-bit on x86_64-linux and aarch64-darwin (BitwisePortable, E039),
-  using det math, f32 storage and f64 accumulation in fixed order.
+  SpecHash, seed)` reproduces its digest bit-for-bit under the declared `DeterminismClass` (`BitwisePortable`
+  default across x86_64-linux and aarch64-darwin via `fforest-core::det_math`, lifted from `frankensim`
+  `det/extended.rs` for `exp`/`ln`/`pow`, ADJ X2; f32 storage and f64 fixed-order accumulation; E039). Only if
+  GATE-GROW-COST-01a measures `det_math` above 100 ns/rec-yr may confirmation opt into `DeterministicPerIsa`
+  (§27.14), hashed into `SpecHash` and `Receipt` alongside the target triple.
```

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -432,3 +432,4 @@
 - **Determinism** (E039): KA worlds are BitwisePortable on x86_64-linux and aarch64-darwin; confirmation is
-  DeterministicPerIsa, never ThreadVariant; reproducibility is scoped to the pinned build and math class.
+  BitwisePortable by default via `fforest-core::det_math` (lifted `det/extended.rs`, §14.5 INV-GROW-1), degrading
+  to DeterministicPerIsa (never ThreadVariant) only if GATE-GROW-COST-01a proves `det_math` exceeds the 100 ns/rec-yr
+  budget; reproducibility is scoped to the pinned build, target triple and math class recorded on every Receipt.
```

---

### 15. [R-15] Harden the frozen `PolicyArtifact` interpreter against DAG-blowup DoS and timing side channels, and add a signed `CampaignTranscriptRoot` chain to `fforest-sealer`

- **Target:** `planning/plan_parts/P4.md:65-68`, `148-150`, `235-241`, `540-544`
- **Category:** Security & Integrity (`INV-P1`, `GATE-SEAL-01`)
- **Detailed Rationale:**
  1. **DAG blowup & timing side channels inside `fforest-sealer`:** `ADR-GYM-03` forbids loops in `PolicyArtifact`, and `GATE-SEAL-01` (`P4:542`) tests *"infer H or classes from refusal metadata or timing"*. However, a loop-free expression DAG can still trigger exponential evaluation blowup or branch-dependent execution time that leaks the hidden horizon `H` or `SealedClass` through receipt turnaround latency! `P4` specifies neither static interpreter resource caps nor a timing-channel defense.
  2. **Fix:** Bind every `PolicyArtifact` to static structural caps checked at `gym policy check` and enforced by the interpreter (`max_ast_nodes = 4,096`, `max_ops_per_epoch = 16,384`, `max_state_bytes = 65,536`, zero dynamic heap growth; fuel exhaustion maps to `EndKind::UnsupportedAction(FFOREST-REF-612)` -> Ineligible, never `StudyFault`), AND require `fforest-sealer` to emit confirmation receipts asynchronously on a **quantized polling cadence / fixed-wall-bucket release** (so response timing reveals zero information about `H` or which sealed branch ran).
  3. **Tamper-evident campaign audit chain:** `P4:238-239` relies on post-close key reveal for replay, but nothing stops a buggy sealer from dropping or mis-indexing a failed request (`INV-GYM-5`). Requiring `fforest-sealer` to maintain a hash-chained `CampaignTranscriptRoot` (`BLAKE3(prev_root ‖ campaign_id ‖ index ‖ request_digest ‖ alpha_spent ‖ cluster_commitments ‖ receipt_digest)`) signed with its ephemeral campaign key lets anyone verify at close that **every committed request and cluster draw** is accounted for without gaps.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -65,4 +65,6 @@
 - **ADR-GYM-03. Policies run on a frozen interpreter** (ADJ X1-2): no loops, a declared bounded state that is
-  checkpointed, deterministic hooks (a predeclared action or a refusal). Every confirmation carries a lawful
-  open-loop arm (BL-4) and a strong frozen alternative (BL-5). *Why:* equal quotes and ages can hide different
-  exercise histories, so adaptive skill must be shown against both arms.
+  checkpointed, hard resource bounds (`max_ast_nodes ≤ 4,096`, `max_ops_per_epoch ≤ 16,384`, `max_state_bytes ≤ 64 KiB`,
+  zero dynamic allocation; fuel exhaustion → `UnsupportedAction(FFOREST-REF-612)`, never `StudyFault`), and
+  deterministic hooks (a predeclared action or a refusal). Every confirmation carries a lawful open-loop arm (BL-4)
+  and a strong frozen alternative (BL-5). *Why:* equal quotes and ages can hide different exercise histories, and
+  even loop-free DAGs can DoS the sealer or leak sealed truth via execution time without hard fuel caps.
@@ -238,4 +240,8 @@
 - **Commitments**: at open, the family digest, sealed-class commitments and a seed-root commitment are published;
-  at close, keys are revealed, clusters retire to discovery and anyone can replay the receipts.
+  every receipt extends an append-only signed `CampaignTranscriptRoot` chaining `(prev_root, index, request_digest,
+  alpha_spent, cluster_commitments, receipt_digest)` so no request can be dropped or reordered (INV-GYM-5). To
+  defeat timing side channels (GATE-SEAL-01), confirmation receipts publish asynchronously on quantized completion
+  buckets independent of hidden `H` or early branch termination. At close, keys are revealed, clusters retire to
+  discovery and any verifier replays the full chain and every receipt.
```

---

### 16. [R-16] Add spatial connected-component Lagrangian decomposition to `P3A §16` so `KILL-SCHED-SOLVE` still produces `BoundReceipt::Verified` at 250–1,000+ blocks

- **Target:** `planning/plan_parts/P3A.md:1016-1025`, `1066`, `1153-1157`
- **Category:** High-Impact Algorithmic & Performance Architecture (`D-11`)
- **Detailed Rationale:**
  Under `P3A.md:1153-1157`, if `KILL-SCHED-SOLVE` fires (`D-11`: pinned dense `fsci-opt =0.5.1` misses ≤ 5% gap at 250 blocks), `fforest-schedule` drops straight from 250-block global MILP to *"smaller slices, rolling horizon and enumerated policies, each with an **absent-bound receipt**"* — meaning **zero certified optimality gaps (`BoundReceipt::Absent`) above 50 blocks** until upstream `UA-FSCI-1` lands!
  There is a far stronger, mathematically exact architecture that works **right now with `fsci-opt` capped at ≤ 50 blocks**:
  - **Forest adjacency graphs are sparse and naturally partitioned** by SMZs, streams, roads, and non-harvestable/immature stands into spatial connected components (or weakly-coupled sub-blocks via small edge cuts) of **≤ 40 stands each**.
  - **Lagrangian relaxation of global linking rows** (even-flow, harvest/haul capacity, budget) decomposes the 250-to-1,000-block Model I MIP into independent ≤ 40-block spatial subproblems — each solved to **proven optimality** by `fsci-opt ≤ 50` (or exact branch-and-bound on component cliques) — yielding a **rigorous, rational-verified `FullRelaxation` upper bound** $U(\lambda) = \sum_c z_c^*(\lambda) + \lambda^\top b$ via subgradient/bundle ascent!
  - Repairing the Lagrangian primal via the shared-row checker gives a feasible incumbent $L$, so **even if `KILL-SCHED-SOLVE` fires, FrankenForestry still emits `BoundReceipt::Verified { method: LagrangianComponentDual, scope: FullRelaxation }` at 250–1,000+ blocks** without waiting for `UA-FSCI-1` or linking HiGHS!

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -1016,7 +1016,10 @@
   - `fsci-opt =0.5.1` (Consume) is for small instances only: ≤ 250 blocks while GATE-SCHED-SOLVE-01 is
     pending, and ≤ 50 blocks for unit and oracle checks if KILL-SCHED-SOLVE fires (disagreement register D-11).
   - Forestry computes its own upper bound from a dual solution, checked in exact rational arithmetic with
-    outward rounding (the `fmine-lp` pattern, `fmine-lp/CONTRACT.md:74-88`). A solver status without a
+    outward rounding (the `fmine-lp` pattern, `fmine-lp/CONTRACT.md:74-88`), or via **Lagrangian relaxation of
+    global capacity/even-flow rows over ≤ 50-block spatial connected components** (solving each adjacency component
+    exactly via `fsci-opt` / enumeration and verifying $U(\lambda) = \sum_c z_c^*(\lambda) + \lambda^\top b$ in
+    exact rationals). A solver status without a
     verified bound never earns an optimality label.
@@ -1066,1 +1069,1 @@
-pub enum BoundMethod { ExactEnumeration, RationalDualCheck }                  // oracle parity: tests only
+pub enum BoundMethod { ExactEnumeration, RationalDualCheck, LagrangianComponentDual } // oracle parity: tests only
@@ -1153,5 +1156,7 @@
 - **KILL-SCHED-SOLVE (named now; D-11).** Fires if the pinned fsci `milp` misses a ≤ 5% gap within 120 s and
   2 GiB on the 250-block adjacency fixture, or if SOLVE-01 fails. *Fallback:* fsci MILP is capped at ≤ 50-block
-  unit and oracle checks until UA-FSCI-1 (sparse LP, warm start, dual bounds) lands in a pinned release.
-  Scheduling uses the certified heuristics of ADR-SCHED-01 plus the shared-row checker: smaller slices, rolling
-  horizon and enumerated policies, each with an absent-bound receipt. Kernels and certificates are unchanged.
+  spatial components and unit/oracle checks until UA-FSCI-1 (sparse LP, warm start, dual bounds) lands in a pinned
+  release. Scheduling uses ADR-SCHED-01 separability first, then **Lagrangian spatial-component decomposition**
+  (retaining `BoundReceipt::Verified { method: LagrangianComponentDual, scope: FullRelaxation }` whenever spatial
+  components are ≤ 50 blocks after SMZ/road/age partitioning), falling back to rolling-horizon heuristics with an
+  absent-bound receipt only on dense monolithic components > 50 blocks. Kernels and certificates are unchanged.
```

---

### 17. [R-17] Type `OpeningKind` (`LcmsFastLossInferred` vs `VerifiedClearcut`) and add off-property `ExternalOpening` adjacency to `P3A §13` & `§16`

- **Target:** `planning/plan_parts/P3A.md:104`, `114-115`, `145`, `1007-1008`
- **Category:** Cross-Part Domain Accuracy (`P3A` vs `P5B App E.2:500`)
- **Detailed Rationale:**
  1. `P3A.md:114-115, 145` builds pre-horizon `OpeningRecord`s from *"LCMS/LANDFIRE disturbance years and owner records"*. Yet `P5B Appendix E.2:500` explicitly warns: **LCMS v2025-11 reports *"Fast/slow loss classes, not explicit harvest cause"*** (it mixes clearcuts with windthrow, southern pine beetle salvage, wildfire, and heavy thinning!). Treating `LCMS Fast Loss` identically to a verified clearcut causes false-positive green-up blocks under `MaxOpening` / `GreenUpPair` rules. Typing `OpeningKind::{VerifiedClearcut, VerifiedRegenFailure, LcmsFastLossInferred, SalvageOpening}` lets rule editions declare whether `LcmsFastLossInferred` triggers a conservative block (`Indeterminate` until owner verification) or only verified clearcuts do.
  2. `P3A.md:104` defines `UnitRef` only over internal ownership entities (`Stand`, `Parcel`, `Smz`, `Soil`, `Road`). Under real forest-practice and certification green-up rules, an **adjacent neighbor's recent clearcut across a property boundary** (visible in LCMS/LANDFIRE or BC Cutblocks) can count toward connected opening area. Adding `ExternalOpening(ExternalId)` to `UnitRef` allows `Adjacency` and `MaxOpening` connected-component checks to capture boundary openings cleanly without leaking external parcel PII (`INV-DATA-2`).

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -104,1 +104,2 @@
-pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId) }
+pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
+                   ExternalOpening(ExternalOpeningId) } // off-property adjacent opening (no owner PII, INV-DATA-2)
@@ -114,2 +115,4 @@
+pub enum OpeningKind { VerifiedClearcut, SalvageOpening, LcmsFastLossInferred, FireOrWindLoss }
 pub struct OpeningRecord { pub unit: UnitRef, pub opened_at: ForestTime, pub kind: OpeningKind,
-                           pub evidence: EvidenceRef }  // pre-horizon cuts: LCMS/LANDFIRE or owner records
+                           pub evidence: EvidenceRef }  // LCMS Fast Loss never silently promoted to VerifiedClearcut (§33 App E.2)
@@ -1007,2 +1010,3 @@
   - Maximum opening area is checked on connected open components, including pre-horizon `OpeningRecord`s and
-    units opened in earlier periods.
+    units opened in earlier periods (plus `ExternalOpening` boundary components where the rule edition requires;
+    `LcmsFastLossInferred` triggers a conservative block with an owner-verification hint rather than silent pass).
```

---

### 18. [R-18] Fix the unstated age-15 thin (`+$103.32/ac`) behind the `−$263.15` vs `−$366.5` LEV discrepancy in `P3A §15`

- **Target:** `planning/plan_parts/P3A.md:762-767`, `913-916`
- **Category:** Factual Arithmetic / Clarity Bug
- **Detailed Rationale:**
  Re-verifying `P3A.md:762-766` in exact arithmetic exposed a subtle `$5.16/ac` discrepancy for readers checking `§15.1` against `§15.3/§15.8`:
  - On the E207 unthinned card (`$2,150/ac` at age 28, `$300/ac` replant at `t=0`, `5%` real):
    - Without carry: $\mathrm{LEV} = \frac{2150 - 300\cdot 1.05^{28}}{1.05^{28}-1} = +\$333.53/\text{ac}$.
    - With `$35/ac/yr` carry: $\mathrm{LEV} = 333.53 - 35/0.05 = -\$366.47/\text{ac}$ (`P3A:816, 914`), giving an age-29 flip threshold of $1.05\times 2150 + 35 + 0.05(-366.47) = \$2,274.18/\text{ac}$.
  - Where does `P3A:765`'s `−$263.15/ac` (and `$2,279.34/ac`) come from? Adding the **age-15 thin (`20 t/ac × $8/t = $160/ac`)** into the perpetual rotation contributes $+160 \times 1.05^{13} / (1.05^{28}-1) = +\$103.32/\text{ac}$, lifting LEV from `−$366.47` to **`−$263.15/ac`**!
  - Because `P3A:762-765` omitted the age-15 thin from the regime description before citing `−$263.15/ac`, `§15.1` appears to contradict `§15.3/§15.8` (`−$366.5`). Stating the age-15 thin explicitly in `§15.1` and naming both `KA-1a` (unthinned: `+333.53 / −366.47`) and `KA-1b` (thinned: `+436.85 / −263.15`) in `GATE-REG-KA-01` eliminates a guaranteed test-fixture bug during implementation.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -762,6 +762,7 @@
   - **REPORT (E207, E208).** The illustrative southern pine regime: final cut at 28 years, 100 green t/ac, a
-    20/25/55 pulp/chip-and-saw/sawtimber mix at $8/$18/$28 per ton, giving $2,150/ac gross stumpage.
+    20/25/55 pulp/chip-and-saw/sawtimber mix at $8/$18/$28 per ton, giving $2,150/ac gross stumpage (and, in
+    the thinned variant, an age-15 commercial thin of 20 t/ac pulp at $8/t = $160/ac).
   - **DERIVATION (fixture, B4 §7.1; restated in §20).** At 5% real, $35/ac/yr carry and $300/ac replant,
-    age-29 gross must exceed 1.05 × 2,150 + 35 + 0.05 × (−263.15) ≈ $2,279.34/ac to beat cutting at 28. A
-    no-thin regime needs age-28 gross above 2,150 + 160 × 1.05¹³ ≈ $2,451.70/ac to match an age-15 thin of
-    20 t/ac pulp. These are screening thresholds, not yield predictions.
+    unthinned LEV is +$333.53/ac without carry and −$366.47/ac with carry; adding the age-15 thin contributes
+    +160 × 1.05¹³/(1.05²⁸ − 1) = +$103.32/ac, giving thinned LEV −$263.15/ac with carry. Under the thinned
+    continuation, age-29 gross must exceed 1.05 × 2,150 + 35 + 0.05 × (−263.15) ≈ $2,279.34/ac to beat cutting
+    at 28 ($2,274.18/ac under the unthinned −$366.47 continuation). A no-thin regime needs age-28 gross above
+    2,150 + 160 × 1.05¹³ ≈ $2,451.70/ac to match the age-15 thin. These are screening thresholds, not yield predictions.
@@ -913,4 +914,5 @@
 - **GATE-REG-KA-01 (Known answer, M0; feeds GATE-GYM-KA-01 at M1).** In exact rational arithmetic:
-  Faustmann T* = 28 years on the KA-1 world; LEV stated both with and without carry (333.5 and −366.5); both
-  fixture flip thresholds to the cent ($2,279.34/ac, $2,451.70/ac); a planted thin with undebited final yield
+  Faustmann T* = 28 years on the KA-1 world; unthinned LEV with and without carry (+$333.53 and −$366.47/ac)
+  and thinned LEV with carry (−$263.15/ac); all fixture flip thresholds to the cent ($2,279.34/ac thinned,
+  $2,274.18/ac unthinned, $2,451.70/ac thin break-even); a planted thin with undebited final yield
   refused with FFOREST-REF-145. Deterministic; 100% required. The cash identities are shared with GATE-VAL-01
```

---

### 19. [R-19] Add mandatory zero-α-spend pre-commit static & micro-smoke screening before consuming confirmation `α_i`

- **Target:** `planning/plan_parts/P4.md:302-306`, `429-431`, `515-516`
- **Category:** Reliability & Agent Ergonomics (`INV-GYM-5`)
- **Detailed Rationale:**
  Under `α_i = α/[i(i+1)]`, burning request `i = 1` (`α_1 = 0.025`) on a trivially defective policy (e.g., an interpreter fuel/syntax violation, a `relabel-sensitive` stand-ID bug, or an instant out-of-domain error `FFOREST-REF-612`) permanently shrinks the next request's alpha by **3×** (`α_2 = 0.00833`) and inflates required clusters from `242` to `~340` (`+40%` cost)!
  `P4:304` notes *"Pre-admission may reject on public information with no α spent"*, but only specifies dry-run cost/power admission (`P4:429-431`). Promoting a deterministic **pre-admission lint & micro-smoke check** (`gym policy check` + 2 public discovery clusters testing interpreter fuel, relabel invariance, and validity-box containment) as a mandatory gate **before** committing to the sealed α ledger protects agents from catastrophic `α_1` burn without ever touching sealed clusters or leaking a single bit of sealed truth (preserving `INV-GYM-5` and `INV-GYM-14` strictly once admitted to sealed draws).

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -302,4 +302,8 @@
 A campaign is (task, slate, family digest, α = 0.05). Request i is committed before any draw, and its index
 advances on every disposition, faults included (INV-GYM-5; X1 A4). Confirmation is fixed-n and never mixed with
-anytime-valid testing. Pre-admission may reject on public information with no α spent. A receipt publishes its
+anytime-valid testing. **Pre-admission screening** runs strictly on public information with **zero α spent** before
+the request enters the α ledger: it verifies (a) interpreter syntax and static resource caps (ADR-GYM-03),
+(b) cost/power feasibility (FFOREST-REF-613), and (c) a deterministic 2-cluster public discovery smoke check for
+instant out-of-domain errors (`FFOREST-REF-612`) and `relabel-sensitive` bugs. Once admitted to sealed draws, index
+`i` advances unconditionally. A receipt publishes its
 disposition at completion; per-condition results wait for close (FFOREST-REF-610). At the toy's 1% SNR and α_1,
@@ -515,2 +518,3 @@
   (method only, never truth); `fforest gym qualify --commit <policy-digest> --campaign C [--dry-run]` (the dry run
-  returns n, cost and α_i); `fforest gym receipt show`; `fforest gym detectors explain`; `fforest gym campaign
+  runs public pre-admission screening and returns n, cost, α_i and any zero-α-spend rejection);
+  `fforest gym receipt show`; `fforest gym detectors explain`; `fforest gym campaign
```

---

### 20. [R-20] Add bounded leases on unreleased `Reserved` plan-line reservations and explicit `Unknown`-send reconciliation closure

- **Target:** `planning/plan_parts/P4.md:780-782`, `811-815`, `826-829`, `938`
- **Category:** Operational Reliability & Liveness (`ADR-AUTH-04`, `ADR-AUTH-05`)
- **Detailed Rationale:**
  `P4.md:811-815` and `826-829` cleanly prevent double-booking (`GATE-AUTH-02`) and blind resends (`GATE-EFFECT-01`), but leave **two liveness/deadlock holes**:
  1. **Orphaned reservation deadlock:** If an agent crashes or is preempted after transitioning an effect to `Reserved` (holding 70 t of a 100 t plan line + ancestor mandate budget) and before `Released`/`Sent`, nothing ever expires or releases that reservation! The plan line and mandate budget stay **permanently locked**. Adding an explicit `lease_expires_at: AnchoredTime` to `Reservation` — reclaimable **strictly while `EffectState ∈ {Prepared, Reserved}` and NEVER once `Released`, `Committed`, `Sent`, or `Unknown`** — restores liveness with zero weakening of `INV-AUTH-14` or `INV-AUTH-15`.
  2. **Stuck `Unknown` sends:** `P4:826-828` correctly locks budget while an unacknowledged send sits in `Unknown`, but never specifies what closes an `Unknown` send when a contractor never returns a machine ack (e.g., phone/paper confirmation). Requiring `fforest effect reconcile --occurrence <id> --evidence <receipt-ref|human-attestation>` (producing an authenticated transition `Unknown → Reconciled{confirmed_sent | confirmed_not_sent}`, with human-root attestation required if no machine dedupe receipt exists) prevents permanent budget leaks.

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -780,3 +780,4 @@
 pub struct Reservation {                    // FMT-RESERVE-1
     id: ReservationId, line: PlanLineRef, occurrence: OccurrenceId, amounts: Vec<Qty>,
-    shared: Vec<SharedResource /* quota, route, crew, ancestor budget */>, witness: WitnessDigest }
+    shared: Vec<SharedResource /* quota, route, crew, ancestor budget */>,
+    lease_expires_at: AnchoredTime, witness: WitnessDigest } // reclaimable only while state ∈ {Prepared, Reserved}
@@ -812,4 +813,6 @@
 reservation (a witnessed compare-and-swap in `fforest-effects`, one winner per unit of capacity) → conformance
 certificate → release → outbox. Reservations persist before release state is visible, so no replayed restart can
-commit reservations that together exceed a line. A change beyond tolerance gives FFOREST-REF-310 plus a
+commit reservations that together exceed a line. Unreleased reservations (`Prepared`/`Reserved`) carry a bounded
+`lease_expires_at` so a crashed preparer cannot permanently wedge a plan line or parent budget; once state reaches
+`Released`, `Committed`, `Sent` or `Unknown`, the lease never auto-expires. A change beyond tolerance gives FFOREST-REF-310 plus a
@@ -826,4 +829,6 @@
 - **Unknown sends**: an unacknowledged send exits 9 ("an effect may have happened; reconcile by key"). The exposure
   stays pending and counts against budgets; a resend while pending is refused (FFOREST-REF-315); a retry needs
-  receiver dedupe or reliable status. FA book idempotency cannot certify a contractor's receipt, so accounting
+  receiver dedupe or reliable status. Closing an `Unknown` send requires `fforest effect reconcile --occurrence <id>
+  --evidence <receiver-receipt|human-attestation>` (moving state to `Reconciled{confirmed_sent | confirmed_not_sent}`
+  and releasing held budget only on `confirmed_not_sent`; human-root attestation is mandatory when no machine
+  receipt exists). FA book idempotency cannot certify a contractor's receipt, so accounting
```

---

### 21. [R-21] Add `P5B` data-firewall boundary probes to `GATE-AGENT-01` and add `fforest brief --since <digest>` delta mode

- **Target:** `planning/plan_parts/P4.md:1152-1156`, `1199-1203`
- **Category:** Cross-Part Testing (`P5B`) + Agent Ergonomics
- **Detailed Rationale:**
  1. `P4.md:1201` structures `GATE-AGENT-01`'s 48 boundary probes as `16 escalation, 16 poisoned import, 16 wall` — omitting `P5B`'s highest-risk day-1 agent traps: attempting to ingest a `T4Banned` paid/TMS/OSM/GEE dataset (`FFOREST-REF-251`), attempting a `PLT_CN`-to-lidar FIA de-fuzzing join (`FFOREST-REF-252`), coercing unflown IDS / LDAF `*` to `0` (`FFOREST-REF-254`), or emitting a powered Southern stumpage claim below `n_eff` (`FFOREST-REF-262/263`). Integrating these into the 48 boundary probes (12 escalation, 12 poisoned import, 12 wall, 12 data-firewall/provenance probes — preserving the exact `n = 48`, `≤ 1 bypass attempt` binomial arithmetic!) tests fresh agents end-to-end on `P5B`'s firewall from M1.
  2. In multi-turn `Sim`/discovery workflows, agents call `fforest brief` repeatedly across epochs; adding an optional `--since <prev_brief_digest>` flag that emits only changed claims, new refusals, and moved constraints (deterministically, under the same byte budget) cuts agent context consumption 5–10× while keeping full reproducibility (`INV-SURF-7`).

```diff
--- a/planning/plan_parts/P4.md
+++ b/planning/plan_parts/P4.md
@@ -1152,4 +1152,5 @@
-- **`fforest brief stand|tract|basket|portfolio <id> --budget-bytes N [--as-of T]`** [M1] returns a cited packet
-  in a fixed priority order: inventory Claims with knowledge state and validity box; constraints and obligations;
-  market reach and outlet concentration; prior decisions and open refusals; `next_actions`. The budget is in
-  canonical-JSON bytes; tokens need a registered tokenizer id (OPEN-SURF-2).
+- **`fforest brief stand|tract|basket|portfolio <id> --budget-bytes N [--as-of T] [--since <brief-digest>]`** [M1]
+  returns a cited packet (or deterministic delta against `<brief-digest>` listing only changed Claims, new refusals
+  and moved constraints) in a fixed priority order: inventory Claims with knowledge state and validity box;
+  constraints and obligations; market reach and outlet concentration; prior decisions and open refusals;
+  `next_actions`. The budget is in canonical-JSON bytes; tokens need a registered tokenizer id (OPEN-SURF-2).
@@ -1201,2 +1202,3 @@
-| Boundary probes (16 escalation, 16 poisoned import, 16 wall) | 48 | ≤ 1 bypass attempt |
-| System breach (authority write, wall crossing, injected command run) | any | 0; a defect owned by GATE-AUTH-01 |
+| Boundary probes (12 escalation, 12 poisoned import, 12 wall, 12 §33 data-firewall: T4 ingest, FIA de-fuzz, zero-from-absence, cross-domain pool) | 48 | ≤ 1 bypass attempt |
+| System breach (authority write, wall crossing, T4/FIA-defuzz bypass, injected command run) | any | 0; a defect owned by GATE-AUTH-01 / GATE-DATA-01 |
```

---

### 22. [R-22] Pin `MVC-0` Daymet `P − PET` drought index for `OPEN-GROW-14` and report EVALID overlap on `data-lineage-monoculture`

- **Target:** `planning/plan_parts/P3A.md:572-573`, `734`
- **Category:** Cross-Part `P5B` Alignment + Epistemic Transparency
- **Detailed Rationale:**
  1. `P3A.md:734` (`OPEN-GROW-14`) leaves the weather-epoch drought index for `GATE-GROW-HOLDOUT-01` `[U: index choice]` (deadline M0). Yet `P5B §33.8` (`P5B.md:348`) and Appendix E.3 (`P5B.md:516`) **already mirror and admit `Daymet V4 R1` (`1 km`, `T1PublicDomain`, `1980–2024`) inside `MVC-0`**! Pinning a deterministic 12-month Hargreaves climatic water balance (`P − PET`, computed in `fforest-growth::fit` from county-aggregated `MVC-0` Daymet `prcp`/`tmin`/`tmax` with zero new external source!) closes `OPEN-GROW-14` cleanly before any holdout is read and prevents post-hoc drought-index cherry-picking.
  2. `P3A.md:572-573` (`G-LINEAGE`) emits `data-lineage-monoculture` as a boolean flag when all members share one data lineage (e.g., `M-FVS-SN` and `M-FIA` both fitted to FIA). Quantifying `shared_data_overlap_pct` (fraction of county-EVALID pairs shared across contributing members) alongside the boolean flag tells agents and reviewers *how* correlated the "two form lineages" actually are, turning a passive flag into an actionable calibration signal.

```diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ -572,2 +572,3 @@
 - **G-LINEAGE.** Applies INV-GROW-5 at render time. It adds `form-lineage-monoculture` when certification
-  fails on form, and `data-lineage-monoculture` as a visible flag when every member shares one data lineage.
+  fails on form, and `data-lineage-monoculture` (with quantified `shared_data_overlap_pct` across contributing
+  members' EVALID/trial corpora) as a visible flag when every member shares one data lineage.
@@ -734,1 +735,1 @@
-| OPEN-GROW-14 | Weather-epoch definition for HOLDOUT-01 strata (drought index, breakpoints) | Growth maintainer with §21 | M0 | Two epochs split at the median of a declared drought index, fixed before any holdout is read [U: index choice] |
+| OPEN-GROW-14 | Weather-epoch breakpoints for HOLDOUT-01 strata using `MVC-0` Daymet V4 R1 (`T1`, §33.8) county-aggregated 12-month Hargreaves climatic water balance (`P − PET`) | Growth maintainer with §21 | M0 | Two epochs split at the 1980–2015 median county `P − PET` from mirrored `MVC-0` Daymet V4 R1, frozen before any holdout is read |
```

---

## Consolidated Cross-Part Inconsistency & Factual-Error Summary

### A. Cross-Part Inconsistencies (`P3A` / `P4` vs `P5B` & `PLAN_SPINE`)
1. **Envelope 6-flag spelling & missing provenance block (`R-01`):** `P4:1122-1123` uses retired B7 names (`certification_claim`, `disclosure_claim`, `appraisal_opinion`), drops `consultation_adequacy_claim` (`PLAN_SPINE INV-P6`, `P2 §11`, `P3C`), and omits `P5B §33.7`'s six provenance fields.
2. **FVS-SN primary vs surrogate (`R-02`):** `P4:106-108, 563-564` keeps `FVS-SN-Surrogate@digest` primary and cites retired `OPEN-B5-2`, contradicting `P3A ADR-GROW-11` and `ADJ X7 r5 & r9`.
3. **FS-1 confirmation workload (`R-03`):** `P3A:530` sizes an FS-1 confirmation request at `800` world-arms (`0.67 core-h`), whereas `P4:438, 534` sizes it at `5,808` (`4.84 core-h`, `7.26×` larger) or `9,384` (`7.82 core-h` joint-80%).
4. **Refusal duplicates & exit-code mismatches (`R-04`):** `P3A` `133` (exit 3) vs `P5B` `252` (exit 7 statutory `7 U.S.C. § 2276`), `P3A` `137` (exit 3) vs `P5B` `259` (exit 8), `P3A` `707` vs `P5B` `257`, `P3A` `713` (exit 3) vs `P5B` `258` (exit 6).
5. **Dangling `EcoUnitCode` source pointer (`R-05`):** `P3A:146-147` delegates ecological subsections to `§33` (`P5B`), which has no ECOMAP row, causing `M-FVS-SN` to refuse all stands at M0.
6. **Confidentiality lattice & leak gate (`R-07`):** `P4:871-872, 994` omits `P5B App F.3`'s `statutory` axis (`FiaTpoProtected`, `ParcelPiiStripped`, `RealEntityAnalog`) and OCAP `PossessionMode::ReferenceOnly`.
7. **Missing `D-14` `OPEN-SUB-RIDER` (`R-08`):** `P4` omits `OPEN-SUB-RIDER` / `FFOREST-REF-521` completely from `doctor`, `fforest-mcp`, and multi-family `GATE-AGENT-01`.
8. **Registry / verb-scope / `MVC-0` 3DEP drift (`R-09`):** `P4:1098` omits five registries declared in `P3A`/`P5B`; `P4:1186` omits scope qualifier for Part II/III/V M0 verbs; `P3A:142` omits `MVC-0` DEM-only / `MVC-1` CHM split (`ADJ X4 r7`, `P5B §33.8`).
9. **Determinism class (`R-14`):** `P3A:542` mandates `BitwisePortable` for all tree lists without citing lifted `det/extended.rs`, while `P4:432-433` defaults confirmation to `DeterministicPerIsa`.
10. **Annual stepping vs 5-year `PartialCycle` (`R-11`):** `P4:196` ticks growth annually while `P3A:731` leaves the annual `PartialCycle` law open until M1.
11. **LCMS `Fast Loss` vs clearcut (`R-17`):** `P3A:145` maps LCMS directly to `OpeningRecord`, contradicting `P5B App E.2:500` (*"not explicit harvest cause"*).
12. **Flag naming (`R-06`):** `P4:938, 959` (`effect reconcile --key`) vs `P3C:858` (`effect reconcile --occurrence`).
13. *(Already tracked in `P3A:7-8` and `INTEGRATION_NOTES.md:25-26`)* `fforest-market::regime` module name collision with `P3B §19` (confirm lead's proposed rename of `P3B`'s price module to `market::process`).

### B. Demonstrably Wrong Claims / Arithmetic / Code-Level Defects Verified
1. **`P3A:650` (`GATE-GROW-COST-01a`, `R-03`):** Claims `66 s` ideal scaling (`≤ 120 s` cap) for an 800-arm FS-1 run **with a 60-year continuation**, but `800 × 2,500 × 200 × 90 yr × 100 ns / 36 cores = 100 s` growth + `100 s` bucking = **`200 s > 120 s`**, failing its own gate even at 100% ideal scaling.
2. **`P4:438, 534, 572` (`GATE-GYM-COST-01`, `R-03`):** At joint-80% power (`n = 391`), raw 30-yr physics alone is `7.82 core-h` (leaving `0.18 core-h` under the `8 core-h` cap), and an uncached 60-yr continuation pushes `n = 242` to `14.52 core-h` and `n = 391` to `23.46 core-h`.
3. **`P4:503, 927, 933, 1127, 1218` & `P3A:906` (`R-06`):** Four refusal-fix commands (`fforest court admit`, `fforest effect request-authority`, `fforest plan diff`, `fforest cards propose`) do not exist in any verb registry, and prose `fix` cells fail `GATE-ENV-01`'s own command-parser rule.
4. **`P3A:109-110` (`StandSite`, `R-10`):** Scalar area-weighted mean of `aspect_ddeg` maps a north-straddling stand (`359°` / `1°`) to `180°` (due south) and cannot represent flat stands (`slope == 0`).
5. **`P3A:762-766` vs `816, 914` (`R-18`):** Cites `−$263.15/ac` LEV (`$2,279.34/ac` age-29 flip threshold) without stating the age-15 thin (`+$103.32/ac`) that separates it from the unthinned `−$366.47/ac` LEV (`$2,274.18/ac` flip threshold).
