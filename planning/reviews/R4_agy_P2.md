# Round-4 Review: Part II — The Epistemic Core (`R4_P2.md`, §7–§12)

- **Reviewer:** `agy` (Antigravity / Gemini, new model family for Part II after R2 `cod` and R3 `cc`).
- **Target extract:** `planning/reviews/R4_inputs/R4_P2.md` (`118,279 B`, `1,372` lines, sha256 `fb9675ed644ce7cb`).
- **Rules applied:** `R2_RULES §1–§3`, `R3_RULES §1–§6`, `R4_RULES §1–§4` (**net zero bytes per part**), `VALIDATION_PROBE_R3 §9` (all 13 P2 rows), `TYPES_R4.md`, `R3_RECONCILE.md`, and R4 cross-part handoffs (`R4_CROSS_PART_from_lead.md`, `R4_CROSS_PART_from_P3C.md`, `R4_agy_P4.md`).
- **Result:** **16 ranked changes** (`C01`–`C16`), **net `-5776 B`** (`118,279 B → 112,503 B`; `+6,572 B` of fixes/grammars/types offset by `−12,348 B` of pure duplication/restatement cuts, **0 lost IDs**, **0 lost KATs**, **38/38 P2-owned `TYPES_R4.md` types and 46/46 `probe3` §7–§12 types defined in Rust**).
- **Independent verification scripts** (`python3 -I`, standard library only, zero reuse of `planning/repro/fcst03_registered_bet_check.py`; scratch under `$BUILD_SSD/tmp/r4p2b/`):
  - `$BUILD_SSD/tmp/r4p2b/r4_p2_verify.py` — independent re-derivation of `GATE-FCST-03` (`BettingEProcess` rebuilt from `fs-eproc/src/lib.rs`), F-pivot ICC bounds, 4 anti-gaming stress tests, `GATE-CAL-01`/`02` exact binomials, `DriftMonitor` KAT, all §7–§12 KATs, and pure-Python BLAKE3.
  - `$BUILD_SSD/tmp/r4p2b/r4_p2_precision.py` — 12k–15k-rep `GATE-FCST-03` precision sweeps (`ρ = 0` and `ρ = 0.0068`; 6q vs 8q horizons), `GATE-CAL-01` full `R = 340..500` sawtooth audit, and `FMT-CAS-1` BLAKE3 goldens cross-checked bit-for-bit against all 7 official `fs-blake3` vectors.
  - `$BUILD_SSD/tmp/r4p2b/build_and_verify_diffs.py` — programmatic patch application verifying 100% verbatim `-` lines, 0 overlapping hunks, exact byte accounting, 0 lost IDs, and post-patch type/ADR checks.

### Key Independent Findings & `TYPES_R4.md` Accounting

1. **`§10.9 GATE-FCST-03` math & gaming audit (DERIVATION, `r4_p2_verify.py` / `r4_p2_precision.py`):**
   - **Arithmetic bug:** One quarterly update reaches at most **`1.5⁷ = 17.09 < 40`** in 8 quarters (not `1.5⁸ = 25.6`), because `λ₁ = 0` leaves only 7 active bets (`1.5⁹ = 38.44` at 10q; reaching 40 requires ≥ 11 quarters).
   - **Denominator clash & `540` vs `546`:** Line 932 requires `n_eff ≥ n_req` while line 955 treats `n_req ≈ 394` as raw sales (`425` by mo 18); at `ρ = 0.0068`, `deff = 1.483` would cut 425 raw sales to `n_eff = 287`. Under `ρ = 0.0068`, raw-sale `n_req` for `m_b = 2` rises from `396` (mo 16.8/17.7) to **`422`** (mo 17.9 wk 2, **18.8 wk 6 — past M3**) at `s/SD = 3` and from `546` (mo 23.0) to **`570`** (mo 24.0) at `s/SD = 5`. Reconciles `540` vs `546` (`542` clip vs `546` refusal, within MC SE).
   - **Three registrant exploits proved & closed:** (a) **Unpinned null-replay horizon:** at `m_b = 2, ρ = 0.0068`, alarm rate is `0.03%` (2q), `0.28%` (4q), `0.87%` (6q), **`1.70%` (8q)**, `2.62%` (16q) — pinning `T = max(576 sales [8q], n_req)` tightens the 1.5% bar to **`ρ ≈ 0.0064`** (`≥ 48` archive quarters at `ρ̂ = 0`, vs `44` for `0.0068`); (b) **Skip-on-231 censoring:** skipping `|d_i| > s` under a zero-skill skewed null (`E[d] = 0`) crosses `E ≥ 40` in **`100.0%` (1,000/1,000)** of runs — fixed by per-slot check + disqualifying the study on any live `231`; (c) **`PerSlot` leverage:** tiny `s_i` on easy slots + huge `s_i` on losing slots (`E[d] = −0.198 < 0`) crosses `E ≥ 40` in **`100.0%` (1,000/1,000)** of runs (`98.8%` with raw `d̄ < 0`) — fixed by deterministic `s_i = sup_y |S(B_i, y) − S(F_i, y)|` + requiring raw `d̄ > 0` on the frozen roster.
2. **`GATE-CAL-01` & `GATE-CAL-02` exact binomial audit (DERIVATION, `r4_p2_verify.py` / `r4_p2_precision.py`):** All published numbers at `R = 500` (`0.996`, `0.0077`, whole gate `0.957`, union bound `0.956`, `0.987` at `0.62`, `0.896` at `0.66`, `0.886` at `R = 370`, `41.81 core-h`, `69.7 min`) and `GATE-CAL-02` (`83/2,000` CP `0.0496`, `84` → `0.0501`, `0.998/0.947/0.042`) verified exact; sawtooth check reconciles `R ≥ 368` (monotone stack-alone; first pass `352`) and `R ≥ 488` (monotone whole gate; first pass `466`).
3. **`TYPES_R4.md` complete accounting for all P2-relevant rows (50 rows):**
   - **38 P2-owned types now defined in Rust blocks (`C05`–`C11`):** `AbsenceClass`, `KnowledgeState`, `ProvenanceNode` (§7.4); `OvenDryTons`, `BasisSet`, `NotStated`, `CardForm`, `LogRule`, `MerchSpecId`, `RuleEditionId`, `MoneyBasisId` (§8.4); `RecordTime`, `VintageRef` (§8.5); `DisaggregationRule` (§9.4); `LossSpan`, `BettingEProcess`, `PairwiseRace`, `MondrianConformal`, `DriftMonitor` (§10.6); `DeterminismClass`, `RecordKind`, `RealizationSpaceId`, `QuestionId`, `SnapshotId`, `CaseId`, `SpecHash`, `PolicyDigest`, `EvidenceCutId`, `RefClassId`, `SourceId`, `ContractorId`, `ReservationId`, `ScaleTicketRef`, `GateId`, `KillId`, `BeadId`, `HostId`, `SectionRef` (§12.4).
   - **4 enum variants now inside defined enums:** `PerSlot` (`Span`, `C02`); `AwardPriced`, `AwardUnpriced`, `NoAward` (`AuctionStatus`, `C10`).
   - **5 owned and defined in sibling parts (cited from P2):** `SealedTruth`, `SealKey` (P4 §27.7, `BD-084`, `R4_agy_P4.md` C04); `MemberId` (P4 §27.6, `R4_agy_P4.md` C04); `OracleId` (Lead P6 §35.2, aligned in `C08`); `UnitId` (P3A §13.4, homed in `fforest-core::ids`, `C07`).
   - **3 non-types / prose aliases:** `AgentUpload` (rejected non-type in `ADR-CLAIM-05`), `EvidenceLedger` (killed external candidate in §7.2/§12.2), `ReferenceClass` (cleaned to `RefClass` in `C13`).

---

## 1. Ranked Summary Table

| Rank | Change | Section(s) | Scope / Defect Closed | Net Bytes |
|---:|---|---|---|---:|
| 1 | **C01** | §10.9 | Harden §10.9 GATE-FCST-03 (anti-gaming, 1.5⁷, raw n, 546, 8q horizon, shared study_id) | `+475 B` |
| 2 | **C02** | §10.3, §10.6, §10.7 | Unify UpdateUnit, complete SettlementReceipt (FMT-SETTLE-1), add SlotWeights, fix ADR-FCST-04 | `+722 B` |
| 3 | **C03** | §12.4 | Specify byte-exact FMT-CAS-1 Merkle grammar, write order, path layout, and 4 BLAKE3 goldens | `+923 B` |
| 4 | **C04** | §10.9 | Fix GATE-FCST-02 (strict due roster, C052, non-blocking addendum), split FCST-01 SLA, check CAL-01, alias OPEN-FCST-1 | `-338 B` |
| 5 | **C05** | §10.6 | Rename Disposition→CaseDisposition, define ProbeRef/Correction/catch_all, and spec DriftMonitor/Aoa/Race/Cadence | `+183 B` |
| 6 | **C06** | §7.4, §7.5 | Resolve NL-10 vs G-WORLD join table, fold INV-RISK-3 into INV-CLAIM-2, define §7.4 types, cite refclass.toml | `+443 B` |
| 7 | **C07** | §8.4, §8.5 | Define map(claim,card), QuantityKind, RecordTime, TileId, P3C S0 DTO cites, and all §8.4–§8.5 types | `+1941 B` |
| 8 | **C08** | §12.4 | Define DeterminismClass (4 classes), RecordKind, WitnessKind, EvidenceRef, HumanAct, TEN/IDs, align §35.2/§36.1, cite ids.toml | `+948 B` |
| 9 | **C09** | §9.4, §9.5 | Make INV-SUP-3 the unidirectional fuzz-rule home (R4_RULES §3 #16) and define §9.4 types | `+337 B` |
| 10 | **C10** | §10.6 | Define remaining §10.6 forecast/monitor types (LossSpan, BettingEProcess, PairwiseRace, DriftMonitor, etc.) | `+448 B` |
| 11 | **C11** | §11.4 | Home Epistemic/NoClaimFlags in fforest-claim::envelope_summary and define CeilingId + §11.4 types | `+326 B` |
| 12 | **C12** | §11.3, §12.3 | Fix ADR-GUARD-04 label-only rejection and expand short ADR rejections/Whys (§11.3, §12.3) | `+164 B` |
| 13 | **C13** | §7.1, §7.4, §7.6 | Net-zero cut pass A (§7): trim restated Decisions served/FACTs, duplicated prose examples, and Does-not-claim | `-2515 B` |
| 14 | **C14** | §8.1, §8.4–§8.7, §9.1, §9.4, §9.6 | Net-zero cut pass B (§8–§9): trim restated FACTs, ADR restatements, and duplicated support prose | `-2642 B` |
| 15 | **C15** | §10.1, §10.4–§10.9 | Net-zero cut pass C (§10): trim restated FACTs, table-duplicated FIA/power prose, and repeated refusal/honesty text | `-3622 B` |
| 16 | **C16** | §11.1, §11.4–§11.5, §12.1, §12.4–§12.6 | Net-zero cut pass D (§11–§12): cite Spine §S10 exits, tighten G-NOCLAIM-1 & §12.4/§12.5 duplications | `-3569 B` |
| — | **Total** | **§7–§12** | **16 disjoint, verified diffs (net ≤ 0 per `R4_RULES §2`)** | **`-5776 B`** |

---

## 2. Detailed Changes

### C01. Harden §10.9 GATE-FCST-03 (anti-gaming, 1.5⁷, raw n, 546, 8q horizon, shared study_id) (`+475 B`)

**Priority:** 1 (Correctness / Anti-gaming — Weighted #1, Lead cross-part #2, R3_RECONCILE).
**Independent re-derivation** (`python3 -I $BUILD_SSD/tmp/r4p2b/r4_p2_verify.py` and `r4_p2_precision.py`, 12k–15k reps, stdlib only, written from `fs-eproc/src/lib.rs` without reusing `fcst03_registered_bet_check.py`):

| Quantity | R4_P2 text | Independent DERIVATION | Verdict / fix |
|---|---:|---:|---|
| One update/quarter max wealth in 8 quarters | `1.5⁸ = 25.6` | **`1.5⁷ = 17.09`** (λ₁ = 0 leaves only **7** active bets; reaching 40 needs ≥ 11 quarters: `1.5⁹ = 38.44`, `1.5¹⁰ = 57.67`) | **Bug fixed** |
| `n_req` (δ = 0.2, α₁ = 0.025, ρ = 0, clipped, s/SD = 3, m_b = 1/2/4) | `329 / 394 / 624` | `334 / 396 / 628` (12k reps; within MC SE) | Confirmed (updated to 12k-rep values) |
| `n_req` (ρ = 0, s/SD = 5, m_b = 1/2/4) | `356 / 540 / 936` (L940) vs `546` (L958) | `359 / 542 / 940` (clip); `546` (refusal on `\|d_i\| > 5`) | **Reconciled** (`542` clip vs `546` refusal; `P(\|d_i\|>5)=10⁻⁶`, MC SE ~±3) |
| `n_req` (`m_b = 2`, refusal on `\|d_i\| > s`, s/SD = 3/4/5, ρ = 0) | stalls / `482` / `546` | stalls (38.6% power; 72.7% breach in 400 sales) / `484` (mo 20.4) / `546` (mo 23.0) | Confirmed |
| `n_req` at archive ρ limit `0.0068` (`m_b = 2`, s/SD = 3 / 5) | *omitted* (L932 wrote `n_eff ≥ n_req` while L955 used raw `n`) | **`422`** (mo 17.9 wk 2, **18.8 wk 6 — past M3!**) at s/SD = 3; **`570`** (mo 24.0) at s/SD = 5 | **Unit mismatch fixed:** `n_req` is raw settled sales `n`, evaluated at the archive's ρ limit (requiring `n_eff ≥ n_req` would double-count `deff = 1.483` and demand 584 sales) |
| Null alarm rate over 8q (576 sales, s/SD = 3, thr = 40) | `1.0%/0.3%/0%` (ρ=0); `5.7%/1.9%/0.03%` (ρ=0.01); 1.5% near `0.0017` / `0.0068` | `0.98%/0.32%/0.02%` (ρ=0); `5.17%/2.49%/0.15%` (ρ=0.01); 1.5% crosses near **`0.0017` (`m_b = 1`)** and **`0.0064` (`m_b = 2`, 8q)** (`1.70%` at `0.0068` over 8q vs `0.84%` over 6q) | **Horizon pinned:** T = max(576 sales [8q], n_req) |
| 95% exact F-pivot upper bound on ρ (m = 72/q, ρ̂ = 0) | `0.0072` (40q), `0.0062` (50q); `P(≤0.0068\|0)` = 50% (40q), 66% (60q) | `0.00718` (40q), `0.00672` (44q), `0.00634` (48q), `0.00617` (50q), `0.00547` (60q); `P(≤0.0068)` = 49.7%/58.8%/66.5%; `P(≤0.0064)` = 46.3%/54.9%/62.5% | Confirmed; at 8q bar `0.0064`, archive needs **≥ 48 quarters** |
| Null replay pass rule (`≤ 38 / 2,000`) | 95% bound `< 0.025`; P(pass) `0.94` at 1.5% | Exact CP upper(38) = `0.02483 < 0.025` (39 → `0.02539`); P(≤38\|0.015) = `0.9366` | Confirmed |
| Calendar months at `290.7` sales/yr (wk 2 = 0.46 mo, wk 6 = 1.38 mo) | `394` → `16.7 / 17.6`; `482` → `20.4`; `546` → `23.0`; `558` → `23.5`; `624` → `26.2`; mo 18 holds `425 / 403` | Exact match (`396` → `16.8 / 17.7`; `422` → `17.9 / 18.8`; `546` → `23.00`; `570` → `23.99`) | Confirmed |
| Later `i = 2, 3, 5` (`m_b = 2, s/SD = 3`, thr 120/240/600) | `492 / 552 / 626` | `494 / 560 / 622` | Confirmed |

**Four registrant gaming vectors proved & closed (DERIVATION, `r4_p2_verify.py` §4):**
1. **Horizon gaming on null replays:** At `m_b = 2, ρ = 0.0068`, null alarm rate is `0.03%` (2q), `0.28%` (4q), `0.87%` (6q), **`1.70%` (8q)**, `2.15%` (12q), `2.62%` (16q). Without pinning T = max(576 sales [8q], n_req), a registrant can pass `≤ 38/2,000` by replaying a short horizon while exceeding α₁ over M4.
2. **Skip-on-231 censoring exploit:** `fs-eproc::PairwiseRace::observe` leaves wealth unchanged on `DifferenceOutOfRange`. Under a zero-skill skewed null (`d = +0.5` w.p. ¾, `−1.5` w.p. ¼; `E[d] = 0`, `s = 1`), skipping out-of-span slots crosses `E ≥ 40` in **`1,000/1,000` (100.0%)** of runs! Fix: check `|d_i| > s` per slot (matching the 72.7% Gaussian calculation; block-mean breach for `m_b = 2` is only 0.81%), and specify that any live `231` **freezes and disqualifies the study** (spending α_i; restarting opens study `i + 1` on fresh future sales).
3. **`PerSlot` leverage exploit:** Choosing tiny `s_i = 0.01` on easy slots (`d_i ≈ +0.002`) and large `s_i = 10` on losing slots (`d_i = −4.0` w.p. 5%) yields true mean `E[d] = −0.198 < 0` (strictly worse than baseline) yet `E[d_i/s_i] = +0.17 > 0`, crossing `E ≥ 40` in **`1,000/1,000` (100.0%)** of runs, **`988/1,000` (98.8%) with negative raw `d̄ < 0`**! Fix: `s_i = sup_y |S(B_i, y) − S(F_i, y)|` is scorer-computed deterministically (never caller-chosen; `s_i = 0` contributes 0), `max s_i / median s_i` is reported, and a `PerSlot` skill claim requires positive raw unnormalized `d̄ > 0` on the frozen roster with worst-case missingness.
4. **Block-pairing & double-spend hygiene:** Pin `SubQuarterSlice(m_b)` to strict consecutive chunks in `ResolutionOrder` within a quarter (blocking adversarial pairing to shrink `σ̂²`), require conditional-null evidence plus passing replays (replays screen generator rejection rates; they do not prove Ville on live data), and share one `study_id` across M3 (`GATE-FCST-03`) and M4 (`GATE-MKT-02` / `KILL-FCST-1`) so M4 re-check spends no extra α.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -930,31 +930,36 @@
   at its worst bound (§10.6), and whether d̄ keeps its sign between them (C057, C12).
-- **GATE-FCST-03 (M3; i = 1).** The first test charged to the auction lane's α budget, at α_1 = α/2 = 0.025. Pass: one
-  author's BCTS + WA DNR process (ADR-FCST-04) holds n_eff ≥ n_req, the 80%-power count of that registered design at δ
-  = 0.2 and α_1 (below), its race report against the reference forecaster exists with each stream also reported alone
-  (INV-FCST-5), and in 2,000 seeded null replays from a registered generator with a lane-wide quarter shock at the
-  archive's one-sided 95% upper limit on ρ (OPEN-FCST-2) and informative missingness ≤ 38 alarm (one-sided 95% bound <
-  α_1; P(pass) 0.94 at a 1.5% rate). A skill claim also needs the process to cross 1/α_1 = 40. Otherwise the lane
-  stays descriptive (G-FCST-3 refuses a claim on it) and KILL-FCST-1 applies.
-  - **The registered process** (DERIVATION; `python3 -I planning/repro/fcst03_registered_bet_check.py`). The lifted
-    bet is capped (§10.6), so n_req depends on m_b, the sales per update, and on s/SD, the span over SD[d]: at
-    δ = 0.2 with d clipped to the span it is 329, 394 and 624 for m_b = 1, 2 and 4 at s/SD = 3, and 356, 540 and
-    936 at s/SD = 5. Multiplying a quarter's updates under a lane-wide shock of correlation ρ alarms in 1.0%, 0.3%
-    and 0% of null runs at ρ = 0 and 5.7%, 1.9% and 0.03% at ρ = 0.01; the 1.5% admission rate is crossed near
-    ρ = 0.0017 for single sales and 0.0068 for two-sale updates. One averaged update a quarter is valid at any ρ but
-    reaches at most 1.5⁸ = 25.6 < 40 in 8 quarters. The normal-mixture n of 368–375 (`fcst03_alpha_spending.py`)
-    assumes a known variance and no span, so it is a benchmark only.
-  - **Design rule.** The registration takes the smallest m_b whose replay rate at the archive's ρ limit is ≤ 1.5%, and
-    a span no archived sale exceeds; if that is four sales or a quarter, the lane is descriptive through M4. `fforest
-    forecast lanes` reports m_b, s/SD, the ρ limit, the archive's rate of 231 and n_req with its month.
-  - **M3 is reachable only if all four hold.** (i) Two-sale updates: single sales need a ρ limit ≤ 0.0017, which no
-    archive of this lane can show, and four-sale blocks need about 624 (month 26.2, past M4). (ii) An archive whose
-    one-sided 95% F-pivot limit on ρ is ≤ 0.0068: at ρ̂ = 0 that takes more than 40 quarters of about 72 sales (the
-    limit is 0.0072 at 40 and 0.0062 at 50), and a true ρ = 0 meets it in only 50% of 40-quarter and 66% of
-    60-quarter archives. (iii) s/SD ≤ 3 with no out-of-span d, which needs d bounded near 3 SD: a Gaussian-tailed d
-    breaches a constant 3 SD span with probability 0.73 over 400 sales, and a 4 SD span gives 482 (month 20.4).
-    (iv) A true δ ≥ 0.2. Then n_req ≈ 394 arrives in month 16.7 from week 2 and 17.6 from week 6 (425 and 403 are
-    held by month 18; BCTS about 280, WA DNR about 145, so neither alone suffices). For one illustrative
-    heavy-tailed d a constant 3 or 4 SD span stalls, and a `PerSlot` span gives 558 (month 23.5). With (i), (ii) and
-    s/SD ≤ 5, M4 is reachable at 546 (month 23.0). **KILL-FCST-1 is the likelier outcome**; BET-FCST-1 bets against
-    it. A later i moves the gate (two-sale, s/SD 3): 492 at i = 2 (month 20.8), 552 at i = 3, 626 at i = 5.
+- **GATE-FCST-03 (M3; i = 1).** First test charged to the auction lane's α budget at α_1 = α/2 = 0.025 (shared
+  `study_id` with M4 GATE-MKT-02 and KILL-FCST-1, so an M4 re-check spends no extra α). Pass: one author's BCTS +
+  WA DNR process (ADR-FCST-04) holds settled raw sales n ≥ n_req (the 80%-power raw-sale count of that registered
+  design at δ = 0.2, α_1 and the archive's ρ limit; b_req = ⌈n_req/m_b⌉ updates), its race report against the
+  reference forecaster exists with each stream reported alone (INV-FCST-5), and in 2,000 seeded null replays over
+  the full study horizon T = max(576 sales [8 quarters], n_req) with a lane-wide quarter shock at the archive's
+  one-sided 95% F-pivot upper limit on ρ (OPEN-FCST-2) and worst-case archive-rate missingness ≤ 38 alarm (95% CP
+  bound 0.0248 < α_1; P(pass) 0.937 at 1.5%). A skill claim also needs E ≥ 1/α_1 = 40, zero live 231 breaches (a
+  live 231 freezes and disqualifies the study, spending α_i; restarting opens i + 1 on fresh future sales), and
+  under `PerSlot` positive raw mean d̄ > 0 on the frozen roster with worst-case missingness. Else descriptive
+  (G-FCST-3) and KILL-FCST-1 applies.
+  - **The registered process** (DERIVATION; `r4_p2_verify.py` / `r4_p2_precision.py`, 12k–15k reps, stdlib only).
+    Because the lifted bet is capped (§10.6) with λ_1 = 0, raw-sale n_req at ρ = 0, δ = 0.2 (d clipped to ±s) is
+    334, 396 and 628 for m_b = 1, 2 and 4 at s/SD = 3, and 359, 542 and 940 at s/SD = 5 (refusal on |d_i| > s gives
+    484 at s/SD = 4 and 546 at s/SD = 5; at the archive ρ = 0.0068 limit, m_b = 2 needs n_req = 422 at s/SD = 3 and
+    570 at s/SD = 5). Multiplying a quarter's updates over 8 quarters (576 sales) under quarter shock ρ alarms in
+    1.0%, 0.3% and 0.02% of null runs at ρ = 0, and 5.2%, 2.5% and 0.15% at ρ = 0.01; the 1.5% bar crosses near ρ =
+    0.0017 (m_b = 1) and ρ = 0.0064 (m_b = 2; 1.70% at 0.0068 over 8q vs 0.84% over 6q, why T is pinned). One
+    quarterly update is valid at any ρ but reaches at most 1.5⁷ = 17.1 < 40 in 8 quarters (λ_1 = 0 leaves 7 active
+    bets; reaching 40 needs ≥ 11 quarters). Normal-mixture n = 368–375 is a known-variance benchmark only.
+  - **Design rule.** Default is `QuarterMerge`. Finer `SubQuarterSlice(m_b)` needs conditional-null evidence plus
+    the smallest m_b whose 2,000 replays over T at the ρ limit alarm ≤ 1.5%, and a span no archived sale exceeds;
+    if that is m_b ≥ 4 or quarterly, the lane is descriptive through M4. `fforest forecast lanes` reports m_b,
+    s/SD, the ρ limit, archive 231 rate, max s_i/median s_i (PerSlot) and n_req with its month.
+  - **M3 is reachable only if all four hold.** (i) `m_b = 2` consecutive-order updates (`m_b = 1` needs ρ ≤ 0.0017;
+    `m_b = 4` needs ~628, mo 26.4, past M4). (ii) Archive 95% F-pivot ρ limit ≤ 0.0064 (8q bar; ≤ 0.0068 at 6q): at
+    ρ̂ = 0 (m = 72/q) that takes ≥ 48 quarters (0.0072 at 40, 0.0062 at 50; 44 for 0.0068), and true ρ = 0 meets
+    0.0064 in 46%/55%/62% of 40/50/60-quarter archives (50%/59%/67% for 0.0068). (iii) s/SD ≤ 3 with zero live 231
+    (Gaussian d breaches |d_i| > 3 SD in 72.7% of 400-sale runs; s/SD = 4 gives 484, mo 20.4). (iv) True δ ≥ 0.2.
+    At 290.7 sales/yr, n_req = 396 (ρ = 0) arrives mo 16.8 from wk 2 (17.7 wk 6), and n_req = 422 (at ρ = 0.0068)
+    mo 17.9 from wk 2 (18.8 wk 6, past M3; 425/403 held by mo 18; BCTS ~280, WA DNR ~145). At s/SD = 5, M4 is
+    reachable at n_req = 546 (mo 23.0 at ρ = 0; 570, mo 24.0 at ρ = 0.0068), or 558 (mo 23.5) under `PerSlot`.
+    **KILL-FCST-1 is the likelier outcome**; BET-FCST-1 bets against it. Later i (m_b = 2, s/SD = 3): 494 (i = 2,
+    mo 20.9), 560 (i = 3), 622 (i = 5).
 - **GATE-CAL-01 (M1).** For each of §27's three frozen challenges (unmodelled mortality, a haul-cost shock, a mill
```

### C02. Unify UpdateUnit, complete SettlementReceipt (FMT-SETTLE-1), add SlotWeights, fix ADR-FCST-04 (`+722 B`)

**Priority:** 2 (Structural wire/interface fix — Weighted #3 / `VALIDATION_PROBE_R3 §9` rows 2, 3, 4; Lead cross-part #1; `BD-432`, `BD-274`, `BD-285`).
`VALIDATION_PROBE_R3` kept `BD-432` **Partly** because the forecast settlement update unit was defined three incompatible ways (quarter-merged blocks at R3 plan:1320, per-snapshot blocks at plan:1482, and `m_b`-sale blocks at plan:1589), `SettlementReceipt` omitted `snapshots`, per-slot states and resolution refs and lacked an `FMT` id, `ScoringRule` lacked the `weights` option cited in ADR-FCST-04, and ADR-FCST-04 wrote `up`/`down` missing-slot semantics on a one-sided `PairwiseRace`.
This change introduces one canonical `UpdateUnit` enum (`QuarterMerge` default; `SubQuarterSlice` only with conditional-null evidence and passing `GATE-FCST-03` replays), adds `SlotState`, `SlotWeights`, `snapshots`, `slots` and the `derive_key("FMT-SETTLE-1/roster", sorted ForecastIds)` preimage to `SettlementReceipt` (`FMT-SETTLE-1`), keys `ResolutionOrder` and §10.7 step 2 on `UpdateUnit`, enforces per-slot `|d_i| ≤ s` / disqualifying `231` and `PerSlot` `d̄ > 0` inside `ADR-FCST-04`, and separates one-sided `PairwiseRace` missingness (`d_i = −s` / `−1`) from two-sided `BlockPair` (`0` on `up`, `1` on `down`).

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -671,18 +671,19 @@
 - **ADR-FCST-04. Real-world skill uses a registered block e-process; gym confirmation uses fixed-n; never both in one
-  study** (E087). Registration freezes the block design, loss span, predictable bets, composite null (the reference's
-  conditional expected loss is no larger than the author's), missing-slot rule and α allocation. Each closed block, by
-  default (stream, business area or region, quarter of close) in `ResolutionOrder` (§10.6, merge rule included), gives
-  one bounded update on its mean over a frozen roster, sales weighted equally unless the `ScoringRule` registers
-  volume weights. Blocks closing in one quarter share its shock, so they enter as one update on the mean of their x
-  unless the registration declares them conditionally independent and GATE-FCST-03's null replays pass at the
-  archive's ρ upper limit. The span is a constant `LossSpan` s or a per-slot s_i, the largest |d_i| any outcome could
-  give, computed from the two registered forecasts before resolution; x = (mean d_i/s_i + 1)/2. A missing slot takes d
-  = −s on the `up` arm and +s on the `down` arm (KAT: s = 1 and d = (0.2, 0.1, −0.1, missing) give d̄ = −0.2, x =
-  0.4); a score outside the span refuses with 231, never clipped. The count is then n_eff ≈ n/deff. Why: everyone
-  looks continuously, so the bound must hold under monitoring; Ville needs bounded bets and the null given the past at
-  each update, and factors sharing a quarter shock do not multiply into an e-process (two null factors both equal to E
-  ∈ {0, 2} with probability ½: E[E] = 1 but E[E²] = 2). Worst-value imputation and a predictable span keep validity:
-  with λ ≥ 0 a smaller x never raises a factor, and E[d_i | past] ≤ 0 gives E[d_i/s_i | past] ≤ 0. Rejected: per-row
-  updates with an estimated ICC (it fixes a variance, not validity); fixed-n tests on sequential data (looking after
-  every block voids a fixed-n α; E087–E089).
+  study** (E087). Registration freezes the `UpdateUnit` design, `Span`, `SlotWeights`, predictable bets, composite
+  null (reference conditional expected loss ≤ author's), missing-slot rule and α allocation. The default update unit
+  is `QuarterMerge` (all resolutions closing in one quarter per stream/region merged into one update on the frozen
+  roster); a finer `SubQuarterSlice(m_b)` slices consecutive sales in `ResolutionOrder` (§10.6) within a quarter
+  only when registered with conditional-null evidence and passing GATE-FCST-03 replays at the archive's ρ limit.
+  Each `UpdateUnit` emits one bounded update on its weighted mean (`Equal` default, or registered `Volume`).
+  `Span::Constant(s)` checks |d_i| ≤ s per slot; `Span::PerSlot` computes s_i = sup_y |S(B_i, y) − S(F_i, y)|
+  deterministically from the frozen `(F_i, B_i)` before resolution (`s_i = 0` contributes 0), with x = (mean d_i/s_i
+  + 1)/2. Any slot outside its span refuses 231 (never clipped or skipped) and disqualifies the study from gate
+  eligibility (spending α_i). On one-sided `PairwiseRace`, a missing slot takes d_i = −s (or d_i/s_i = −1; KAT: s =
+  1, d = (0.2, 0.1, −0.1, missing) → d̄ = −0.2, x = 0.4); on two-sided `BlockPair`, missing takes 0 on `up` and 1 on
+  `down`. Under `PerSlot`, a skill claim also requires raw unnormalized mean d̄ > 0 on the frozen roster (blocking
+  tiny-s_i leverage). Why: continuous peeking breaks fixed-n α, and Ville needs bounded predictable bets with
+  conditionally valid factors; factors sharing a quarter shock do not multiply (two identical null factors E ∈ {0,2}
+  have E[E] = 1, E[E²] = 2). Worst-case missingness, disqualifying 231, and deterministic predictable spans preserve
+  validity and block selective censoring or PerSlot leverage. Rejected: per-row updates with estimated ICC (fixes
+  variance, not sequential validity); fixed-n tests on sequential data (peeking voids α; E087–E089).
 - **ADR-FCST-05. Lane power screens eligibility; a skill claim needs a valid block process that crosses its registered

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -784,10 +784,15 @@
     conditional: Option<ClaimId> /* price, AwardPriced only */, kind: ResolutionKind }  // First | Restated(n) | Void
-pub struct SettlementReceipt { lane: LaneId, block: SnapshotId, segment: SegmentKey, roster: Digest32, slots: u32,
-    missing: u32, d_mean: f64, x: f64, lambda: f64, log_e: f64, monitors: Vec<(MonitorKey, f64)> }  // per block
-pub enum ScoringRule { Crps { span: Span }, Interval { level: Ratio }, Brier, LogDiagnostic,
-    AuctionOutcome { statuses: StatusSet, norm: PriceNorm, w: Ratio, span: Span } }
-pub enum Span { Constant(LossSpan /* fs-eproc's checked s > 0 */), PerSlot }   // ADR-FCST-04
-pub struct BlockPair { m: Ratio, up: BettingEProcess /* H₀ mean ≤ m on x */,
-    down: BettingEProcess /* H₀ mean ≤ 1 − m on 1 − x */ }   // e = (up + down)/2
-pub struct ResolutionOrder { lane: LaneId, blocks: Vec<SnapshotId> }
+pub enum UpdateUnit { QuarterMerge { quarter: PeriodId, blocks: Vec<SnapshotId> },
+    SubQuarterSlice { quarter: PeriodId, slice: u16, m_b: u16, blocks: Vec<SnapshotId> } } // ADR-FCST-04
+pub enum SlotState { Resolved { resolution: ClaimId }, Missing, Void, Redacted }
+pub enum SlotWeights { Equal, Volume }                        // default Equal
+pub struct SettlementReceipt { pub lane: LaneId, pub unit: UpdateUnit, pub segment: SegmentKey,
+    pub snapshots: Vec<SnapshotId>, pub roster: Digest32,     // derive_key("FMT-SETTLE-1/roster", sorted ForecastIds)
+    pub slots: Vec<(ForecastId, SlotState)>, pub missing: u32, pub d_mean: f64, pub x: f64, pub lambda: f64,
+    pub log_e: f64, pub monitors: Vec<(MonitorKey, f64)> }    // FMT-SETTLE-1; one per distinct (lane, unit, roster)
+pub enum ScoringRule { Crps { span: Span, weights: SlotWeights }, Interval { level: Ratio }, Brier, LogDiagnostic,
+    AuctionOutcome { statuses: StatusSet, norm: PriceNorm, w: Ratio, span: Span, weights: SlotWeights } }
+pub enum Span { Constant(LossSpan), PerSlot }                 // ADR-FCST-04; |d_i| > s refuses 231
+pub struct BlockPair { m: Ratio, up: BettingEProcess /* H₀ mean ≤ m */, down: BettingEProcess /* H₀ ≤ 1 − m */ }
+pub struct ResolutionOrder { pub lane: LaneId, pub units: Vec<UpdateUnit> }
 pub enum Monitor { Coverage { level: Ratio, e: BlockPair }, Race(PairwiseRace), Cusum { k: f64, h: f64 },

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -862,8 +862,8 @@
    later only where the witness time precedes availability.
-2. **Resolve and score** under each record's `OutcomeVintageRule` (ADR-FCST-03), per author and segment, one
-   update per block over the frozen roster (ADR-FCST-04); publish e-process paths and block counts, not p-values.
-   Settlement is one batch, `fforest forecast score --lane <l>`: per closed block it resolves from mirrored
-   snapshots, scores through `fforest-verify::scores`, advances each monitor once and commits a
-   `SettlementReceipt` (`RecordKind::Settlement`); P5B's campaign runner (§33.9) calls it and holds no scorer. KAT:
-   a first block has λ = 0, so `log_e` = 0; a re-run on the same snapshots gives a byte-identical receipt digest.
+2. **Resolve and score** under each record's `OutcomeVintageRule` (ADR-FCST-03), per author and segment, once per
+   `UpdateUnit` over the frozen roster (ADR-FCST-04); publish e-process paths and unit counts, not p-values.
+   `fforest forecast score --lane <l>` runs the batch: per closed `UpdateUnit` it resolves mirrored snapshots,
+   scores via `fforest-verify::scores`, advances each monitor once and commits a `FMT-SETTLE-1` `SettlementReceipt`
+   (`RecordKind::Settlement`, idempotent on `(lane, unit, roster)`); P5B §33.9 calls it and holds no scorer. KAT:
+   first unit has λ = 0, `log_e` = 0; re-run on identical snapshots gives a byte-identical receipt digest.
 3. **Feed the gym.** A member that loses on a powered lane loses weight, w_j ∝ w_j⁰ · exp(−Σ_b S_j,b) over its
```

### C03. Specify byte-exact FMT-CAS-1 Merkle grammar, write order, path layout, and 4 BLAKE3 goldens (`+923 B`)

**Priority:** 3 (Structural wire-format fix — Weighted #3 / `VALIDATION_PROBE_R3 §9` row 1; `BD-061` named interface bead).
`BD-061` is a named interface bead shared with the ingest closure ("Exchange files are FMT-CAS-1"), yet `R4_P2.md` had only one comment (`FMT-CAS-1: 4 MiB chunks, fanout 16, root last`). Two implementers would diverge on leaf/node domain separation, empty/single-chunk root encoding, length framing, short-group handling, and on-disk layout.
This change specifies the complete byte-exact `FMT-CAS-1` grammar: 4 MiB (`4,194,304` B) chunking; `leaf = derive_key("FMT-CAS-1/leaf", chunk)`; fanout-16 internal nodes `derive_key("FMT-CAS-1/node", u8 level ‖ u64le sub_len ‖ concat(1..=16 child digests))` with short last groups unpadded; empty `0 B` = `node(level=0, sub_len=0, [])`; 1-chunk objects (`1..=4 MiB`) wrapped as `node(level=1, sub_len, [leaf])` so every root is uniformly a node carrying exact total payload length (avoiding leaf/node ambiguity on disk); write order leaves → internal nodes bottom-up → root last (atomic temp + fsync + rename) at `cas/<hex[0:2]>/<hex>`.
**DERIVATION (`r4_p2_precision.py`, verified bit-for-bit against all 7 official `fs-blake3` vectors 0..4,097 B):**
- `0 B`: `299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d`
- `1 B (0x00)`: `a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b`
- `4 MiB (0x00)`: `b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097`
- `4 MiB + 1 B (0x00)`: `0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b`.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1254,3 +1254,3 @@
 pub struct Anchor(pub Vec<(LedgerCell, u64, Digest32)>);       // FMT-ANCHOR-1: high-water marks
-pub struct CasObject { root: Digest32, chunks: Vec<Digest32> } // FMT-CAS-1: 4 MiB chunks, fanout 16, root last
+pub struct CasObject { pub root: Digest32, pub len: u64, pub chunks: Vec<Digest32> } // FMT-CAS-1 below
 pub enum DocRef { Stored { cas: Digest32, locator: Url, licence: LicenceTier },

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1299,10 +1299,20 @@
   `KernelCtl`), human acts and `DocRef`s. Unknown knowns are its set difference against the asset registry (§7.4).
-- **Segment commit and pinning.** Each record sits in a length-prefixed `Frame` with a CRC32C trailer (KAT: CRC32C
-  of "123456789" is 0xE3069283); the hash chain covers the record bytes, never the CRC. A commit persists its
-  staged CAS objects and frames, fsyncs, atomically replaces the checksummed `CommittedHead` (temp file, fsync,
-  rename), then acknowledges. Frames past the head are an uncommitted tail; a torn tail is cut off and kept for
-  diagnosis. A bad frame or head at or below the head is 218 (exit 8), even at end of file, never repaired in
-  place; frames without a readable head fail closed with 218. Staged objects are protected until their transaction
-  resolves, and everything reachable from a retained anchor is pinned, so 217 never arises from collection. A
-  `ReferenceOnly` document's absence is P5B §33.6's refusal, not 217.
+- **FMT-CAS-1 grammar (BD-061).** Split payload into 4 MiB (`4,194,304` B) chunks (short last chunk as-is). Hash
+  each chunk as `leaf = derive_key("FMT-CAS-1/leaf", chunk)`. Build a fanout-16 Merkle tree bottom-up: each node at
+  `level ≥ 1` groups up to 16 child digests in order (short last group as-is, no padding) with `sub_len` = sum of
+  children's payload bytes, body `u8 level ‖ u64le sub_len ‖ concat(child digests)`, and digest
+  `derive_key("FMT-CAS-1/node", body)`; stop when one node remains (`root`). An empty 0 B object is
+  `node(level=0, sub_len=0, [])`; a 1-chunk object (`1..=4 MiB`) is `node(level=1, sub_len, [leaf])`, so every root
+  is a node carrying exact total byte length. Store raw leaves and node bodies at `cas/<hex[0:2]>/<hex>`, writing
+  leaves → internal nodes bottom-up → root last (each temp file, fsync, atomic rename). Independent BLAKE3 goldens
+  (all-`0x00` payloads; `r4_p2_precision.py`): `0 B` =
+  `299109d14365c27f34dcef9501631fdc3f6c8a9cfc06b62e67ca789468bda43d`; `1 B` =
+  `a6f97302a5c93efe4df75f1988b951537022c17b3cd8b7685023f53e5467570b`; `4 MiB` =
+  `b54eedea1b9f54ac167f710017b0f12c6704fe928e491753bfd76293867fd097`; `4 MiB + 1 B` =
+  `0f4eb5848b4648240006754cc9203d52abf4df3c95a0c54e46affa5a2759fc5b`.
+- **Segment commit and pinning.** Records sit in CRC32C-framed `Frame`s (KAT: `"123456789"` → `0xE3069283`); the
+  hash chain covers record bytes only. Commit writes staged CAS + frames, fsyncs, atomically swaps `CommittedHead`
+  (temp, fsync, rename), then acks. Torn tails past head are cut and kept; corruption at/below head or unreadable
+  head fails closed with 218 (exit 8), never repaired. Staged objects and retained-anchor reachables stay pinned
+  (no GC 217); absent `ReferenceOnly` docs use P5B §33.6's code.
 - **Typed ids** (`fforest-core::ids`). A persisted handle renders as `PREFIX-body`, prefixes registered in
```

### C04. Fix GATE-FCST-02 (strict due roster, C052, non-blocking addendum), split FCST-01 SLA, check CAL-01, alias OPEN-FCST-1 (`-338 B`)

**Priority:** 4 (Milestone calendar safety + Weighted #2 + Weighted #5 — `VALIDATION_PROBE_R3 §9` row 7, `R4_RULES §4`, Lead cross-part #2; `BD-291`, `BD-296`, `BD-293`).
- **`GATE-FCST-01` (`BD-291`):** Splits the calendar-safe M0 registration/availability/witness audit from the 7-day post-publication resolver SLA (targets first published ≥ 7 d before the M0 cut), so late external publishers cannot hang M0.
- **`GATE-FCST-02` (`BD-296`, Partly in probe3):** Defines "due plot" (forested plots whose `(INVYR, CYCLE)` falls in the state's next `EVALID` in the latest pinned FIADB frame), aligns state selection with `C052` (`GA` default, or `AL`/`SC`/`VA` ≥ 300 annual strict plots; never `TN` or `TX` alone), switches from availability to the **strict** rule (fixing the contradiction with `C052`), and passes M1 on the 100% pre-publication registration audit with publication-time resolution rate and best/worst-bound sign sensitivity filed as a dated addendum (preventing FIA release lag from hanging M1).
- **`GATE-CAL-01` & `GATE-CAL-02` exact binomial re-derivation (Weighted #2; DERIVATION `r4_p2_verify.py` & `r4_p2_precision.py`):** Confirmed every published figure (`R = 500`: stack `0.9957 → 0.996` at 0.80, `0.00765 → 0.0077` at 0.70; foil `0.9898` at 0.65; whole gate `(0.9957×0.9898)³ = 0.9572 → 0.957`, global union bound `0.9564 → 0.956`, `0.9867 → 0.987` at 0.62, `0.8957 → 0.896` at 0.66, **`0.1078 → 0.108` if foil stays at 0.70**; `R = 370` gives `0.886`; `GATE-CAL-02` `83/2,000` CP `0.04960`, `84` → `0.05014`, `P(pass)` `0.9983/0.9467/0.0423`; cost `3,500 × 10 × 4.30 / 3,600 = 41.81 core-h`, `69.7 min` on 36 cores). Exact integer-sawtooth sweep over `R = 340..500` reconciles first-pass vs monotone floors: stack-alone first passes at `R = 352` and holds for **all `R ≥ 368`** (last failure `367`); whole gate at foil `0.65` first passes at `R = 466` and holds for **all `R ≥ 488`** (last failure `487`).
- **`OPEN-FCST-1` (`R4_RULES §4`):** Collapses into a one-line retired-alias citation pointing to P4 §28.17 `OPEN-AUTH-10`.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -922,10 +922,12 @@
   close a case.
-- **GATE-FCST-01 (M0, "the clock starts").** (a) ≥ 3 lane families registering (TTPT, PPI and the WA DNR + BCTS
-  auction lane; FIA panels optional) with same-transaction baselines by week 6; (b) GATE-ANCHOR-01 passes; (c) 0
-  registrations after availability; (d) every target published during M0 resolves from a pinned snapshot within 7
-  days. An exact audit, independent of publisher speed.
-- **GATE-FCST-02 (M1).** For one wedge state's next FIA panel, 100% of due plots in the latest pinned FIADB frame are
-  registered under the availability rule before publication; at publication the resolution rate and a
-  selection-sensitivity check are reported: the cohort's mean score with every unresolved due plot at its best and
-  at its worst bound (§10.6), and whether d̄ keeps its sign between them (C057, C12).
+- **GATE-FCST-01 (M0, "the clock starts").** (a) ≥ 3 lane families registering (TTPT, PPI and WA DNR + BCTS
+  auction lane; FIA optional) with same-transaction baselines by wk 6; (b) GATE-ANCHOR-01 passes; (c) 0 accepted
+  post-availability registrations. Separate resolver SLA (logged, non-blocking on late external publication): every
+  target first published ≥ 7 d before the M0 cut resolves from a pinned snapshot within 7 d.
+- **GATE-FCST-02 (M1).** Strict-rule due-roster audit for one C052-qualified state (`GA` default, or `AL`/`SC`/`VA`
+  with ≥ 300 annual strict plots; never `TN` or `TX` alone, C052): 100% of due plots (forested plots whose
+  `(INVYR, CYCLE)` falls in the state's next `EVALID` in the latest pinned FIADB frame) are registered under the
+  **strict** rule before publication. M1 passes on the pre-publication registration audit; at publication the
+  resolution rate and best/worst-bound selection-sensitivity check (whether paired d̄ keeps sign, §10.6) are filed
+  as a dated addendum so external FIA release lag never hangs M1 (C052, C057).
 - **GATE-FCST-03 (M3; i = 1).** The first test charged to the auction lane's α budget, at α_1 = α/2 = 0.025. Pass: one

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -965,15 +965,11 @@
   natural alarm latency are recorded; a missing forecast makes the verdict Pending; R is fixed before the run.
-  - **Why one slot.** A world's 12 indicators share a recalibrator. One uniform slot is Bernoulli in the world's
-    mean coverage μ whatever that dependence, so S is exactly Binomial(R, μ) and the exact binomial is the tightest
-    valid bound. The stack leg alone needs R ≥ 368 for joint P(pass) ≥ 0.95 at μ = 0.80 with P(pass | 0.70) ≤ 0.05,
-    against 612 (KL-Chernoff) and 955 (Hoeffding on world means) (`python3 -I planning/repro/cal_gates.py`). The
-    foil leg is part of the pass, and R = 370 would give the whole gate only 0.886 with a foil at 0.65. At R = 500
-    the stack passes 0.996 per challenge and 0.0077 at μ = 0.70, and the whole gate 0.957 with the foil at 0.65
-    (union bound 0.956 under any stack–foil dependence), 0.987 at 0.62 but 0.896 at 0.66, so the gate presumes the
-    foil's coverage falls to about 0.65 (DERIVATION; `python3 -I planning/repro/p2_r3_integration_checks.py`).
-  - **Cost.** 3 × 500 + 2,000 (GATE-CAL-02) = 3,500 worlds × 10 arm-equivalents (ASSUMED; truth, foil and an
-    8-member stack over 24 of P4 §27.14's 43 periods is 5.6) × 4.30 core-s ≈ 42 core-h, 70 min on 36 cores.
-    This one-time gate run has its own budget, apart from GATE-GYM-COST-01's (P4 §27.20). If the calibration run
-    does not fit, its verdict stays
-    Pending into M2 and R stays fixed.
+  - **Why one slot.** A world's 12 slots share a recalibrator, so one uniform slot is exact Binomial(R, μ)
+    whatever that dependence. Stack alone needs R ≥ 368 (monotone; first pass 352) for joint P(pass) ≥ 0.95 at 0.80
+    and ≤ 0.05 at 0.70, vs 612 (KL-Chernoff) and 955 (Hoeffding). With the foil leg at 0.65, R = 370 gives only
+    0.886 and R ≥ 488 is the monotone 0.95 floor (first pass 466); at R = 500 stack passes 0.996 (0.0077 at 0.70),
+    whole gate passes 0.957 (union bound 0.956 under any stack–foil dependence), 0.987 at 0.62, 0.896 at 0.66 and
+    0.108 if foil stays at 0.70 (DERIVATION; `r4_p2_verify.py`).
+  - **Cost.** 3 × 500 + 2,000 (GATE-CAL-02) = 3,500 worlds × 10 arm-equivalents (ASSUMED; 24/43 of P4 §27.14 is
+    5.6) × 4.30 core-s = 41.8 core-h (~70 min on 36 cores), budgeted apart from GATE-GYM-COST-01 (P4 §27.20). If
+    unaffordable, verdict stays Pending into M2 with R fixed.
 - **GATE-CAL-02 (M1).** N = 2,000 independent correctly specified null worlds and T = 24 blocks are fixed before the

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1000,5 +1000,3 @@
   shifts (mining KILL-PLUMB-6 pattern).
-- **OPEN-FCST-1** Alias of P4's OPEN-AUTH-10 (§28.17), owned there. Until it closes by M2, the M0 witness is a git
-  remote the agent account cannot write, counted only with a signed receive receipt (commit dates are client-set);
-  a non-Sim registration without a conclusive receipt is gate-ineligible (225).
+- **OPEN-FCST-1** Retired alias of P4 §28.17 `OPEN-AUTH-10` (owned there; default M0 git receive receipt, else 225).
 - **OPEN-FCST-2** Registered δ prior range and SD[d] per lane. Owner: §10 lane owner. M1. Default: no skill claim;
```

### C05. Rename Disposition→CaseDisposition, define ProbeRef/Correction/catch_all, and spec DriftMonitor/Aoa/Race/Cadence (`+183 B`)

**Priority:** 5 (Drift ruling #15 + Monitor/Case self-containment — Weighted #3 / `VALIDATION_PROBE_R3 §9` rows 8–9, Weighted #5 / `R4_RULES §3 #15`; `BD-274`, `BD-276`).
- **`CaseDisposition` (`R4_RULES §3 #15`):** Renames P2 §10.6 `Disposition` → `CaseDisposition` in type definition, `InvestigationCase.disposition`, and prose so P4 keeps `Disposition` unambiguously.
- **`InvestigationCase` self-containment (`BD-276`):** Defines `ProbeRef { measurement, proposed_by, doc }` and `Correction { target, model_or_offset, basis }`, adds `catch_all: Option<ClaimId>` so `HypothesisAdded` explicitly supersedes the targeted catch-all claim and refreshes `ClaimAssessment`, and replaces the hard-coded `0.05` floor with the family's registered floor `h_min` (default `0.05`), matching §7.4.
- **Monitor specifications (`BD-274`):** Quotes the exact lifted `fs-eproc::hardening::DriftMonitor` algorithm inline (PIT rank `u = (count(train < x) + 0.5)/(n_t + 1)` against frozen sorted calibration residuals `train`, two `BettingEProcess` arms on `u` and `1 − u` at composite null `m = min(0.5 + max(1/√n_t, 0.02), 0.9)` over the full post-calibration stream with no sliding window, averaged via `combine_average`, alarming at `e ≥ 1/α`; **DERIVATION** KAT in `r4_p2_verify.py`: `n_t = 100, α = 0.01, x > max(train)` alarms at obs `20`, `e = 111.99`). Sets `Aoa` default equal feature weights + `k = 5` spatial-block CV folds, states `PairwiseRace` is one-sided at `m = ½`, and adds the explicit `Cadence → Days` map (`Monthly 31`, `Bimonthly 61`, `Quarterly 92`, `Annual 366`, reproducing TTPT `133 d` and LDAF `242 d`).

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -796,11 +796,13 @@
 // fforest-verify::forecast (K): keys and the UU → KU investigation automaton
-pub struct SegmentKey { family: FamilyKind, estimand: MeasurandId, lane: LaneId, region: RegionId, horizon: Days,
-    author: Principal, correction: CorrectionTag }   // CorrectionTag = Raw | Corrected { correction: ClaimId }
-pub struct MonitorKey { segment: SegmentKey, monitor: MonitorKind /* a `Monitor` variant */, epoch: u32 }
-pub struct InvestigationCase { id: CaseId, key: MonitorKey, state: InvestigationState, opened_by: Principal,
-    probes: Vec<ProbeRef>, disposition: Option<Disposition>, closed_by: Option<HumanActId> }
+pub struct SegmentKey { pub family: FamilyKind, pub estimand: MeasurandId, pub lane: LaneId, pub region: RegionId,
+    pub horizon: Days, pub author: Principal, pub correction: CorrectionTag }
+pub struct MonitorKey { pub segment: SegmentKey, pub monitor: MonitorKind, pub epoch: u32 }
+pub struct ProbeRef { pub measurement: MeasurementId, pub proposed_by: Principal, pub doc: DocRef }
+pub struct Correction { pub target: SegmentKey, pub model_or_offset: Digest32, pub basis: DocRef }
+pub struct InvestigationCase { pub id: CaseId, pub key: MonitorKey, pub state: InvestigationState,
+    pub opened_by: Principal, pub catch_all: Option<ClaimId>, pub probes: Vec<ProbeRef>,
+    pub disposition: Option<CaseDisposition>, pub closed_by: Option<HumanActId> }
 pub enum InvestigationState { Armed, Alarmed { e: f64, block: SnapshotId }, Open, Closed, Rearmed }
-pub enum Disposition { HypothesisAdded { member: MemberId, debit: Ratio }, Recalibrated { correction: ClaimId },
-    DataDefect { superseded: Vec<ClaimId> }, FalseAlarmLogged { note: DocRef } }
-```
+pub enum CaseDisposition { HypothesisAdded { member: MemberId, debit: Ratio }, Recalibrated { correction: ClaimId },
+    DataDefect { superseded: Vec<ClaimId> }, FalseAlarmLogged { note: DocRef } } // P4 keeps `Disposition`
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -817,38 +817,35 @@
   unpublished result.
-- **Monitors** come from the lifted `fs-eproc` crate (X2 A-15), each updated once per block (ADR-FCST-04):
-  - `BettingEProcess`, H₀ mean ≤ m on x ∈ [0, 1]: after n updates μ̂ = (Σx + m)/(n + 1), σ̂² = max((Σx² + m²)/(n + 1)
-    − μ̂², 10⁻⁴), λ = clip((μ̂ − m)/σ̂², 0, 0.5/max(m, 1 − m)) and wealth × (1 + λ(x − m)); the first bet is 0, and a
-    factor is at most 1.5 at m = ½.
-  - `BlockPair`, valid under any dependence between its arms. KAT: coverage 0.5 every block at nominal 0.8 gives e =
-    26.5 at block 24 and 100 at block 32; a `down` built at m never bets.
-  - `PairwiseRace`: x = (d̄/s + 1)/2 at m = ½ (`PerSlot`: x = (mean d_i/s_i + 1)/2); |d̄| > s refuses 231; alarm at
-    1/α = 100, or 1/α_i in a gate.
-  - `Aoa`: di = the minimum weighted standardized distance to `train` ÷ its mean pairwise distance; threshold Q75 +
-    1.5 IQR of the cross-validated di (Meyer and Pebesma 2021 [U]); above it, or with no `train`, G-AOA (212).
-  - `Staleness`: max_age = cadence + the upper `expected_lag_days` of the `ResolverSourceSpec` (TTPT 61 + 72 = 133 d,
-    LDAF 92 + 150 = 242 d); past it with no new first-publication snapshot, the stream and its dependants are `stale`.
-  - `MondrianConformal`: half-width = the k-th smallest of a stratum's n residuals, k = ⌈(n + 1)(1 − α)⌉; n < 19 (no
-    finite 95% band) gives 213, and strata not registered exchangeable, or rejected by the lifted `DriftMonitor` at α
-    = 0.01, refuse with 237.
-- **`ResolutionOrder` and `SequentialPit`** (DESIGN). A block is one lane's resolutions from one first-publication
-  snapshot (an auction day, an FIA release), ordered by availability `lo`, ties by `SnapshotId`; a block holding a
-  forecast registered before an earlier block's availability `hi` merges into it, so each forecast's information
-  includes all earlier blocks. A resolution gives a randomized PIT u = F(y⁻) + V(F(y) − F(y⁻)), V uniform from
-  Philox keyed by `QuestionId`. `loc` is a `BlockPair` at m = ½ on the block mean of u, `disp` one at m = 1/3 on
-  the block mean of 4(u − ½)²; under calibration both have conditional mean m, so each pair is an e-process.
-- **Alarm levels** per lane and author over T = 24 blocks, α = 0.01 each: `Coverage` (a `BlockPair` at the nominal
-  level on block coverage) alarms at 100; `SequentialPit` when `loc` or `disp` reaches 2/α = 200; a two-sided
-  `Cusum` on z_b = √(12 m_b)(ū_b − ½), for m_b PITs with mean ū_b, at k = 0.5 and h = 6.25 (0.01 over 24 blocks
-  if a block's PITs are independent). The suite total ≤ 0.03 is tested with real dependence by GATE-CAL-02. At m_b
-  = 12, planted shifts alarm in a median 49 blocks (location 0.5 sd), 28 (1 sd) and 65 (forecast sd 0.7 × truth);
-  0 of 4,000 null runs alarm (DERIVATION; `python3 -I planning/repro/cal_gates.py`). Real-lane latency is a
-  HYPOTHESIS until GATE-CAL-01 logs it.
-- **InvestigationCase**, one per alarmed `MonitorKey`, each transition an `Investigation` record in `CELL-FCST`: Armed
-  → Alarmed at the monitor's alarm level → Open (`forecast investigate open`, any principal, idempotent; agents add
-  probes) → Closed only by a Human act with a `Disposition` (an agent's close refuses with P4's 330 RoleRequired,
-  exit 7) → Rearmed, which increments `epoch` and restarts the monitor at wealth 1 on later blocks, the old path kept.
-  `HypothesisAdded` debits the catch-all by half its excess, (h₀ − 0.05)/2, by default; a declared debit leaving h₀ <
-  0.05 refuses with 490, never renormalized (KAT: 3/20 → 1/10; 6/100 at 1/10 refuses). `Recalibrated` adds a visible
-  `Correction` scored as `Corrected`, apart from the raw segment. The epoch is on the monitor key, so a closed case
-  restarts a monitor, never the author's record.
+- **Monitors** (lifted `fs-eproc`, X2 A-15), updated once per `UpdateUnit` (ADR-FCST-04):
+  - `BettingEProcess` (H₀ mean ≤ m on x ∈ [0,1]): μ̂ = (Σx + m)/(n + 1), σ̂² = max((Σx² + m²)/(n + 1) − μ̂², 10⁻⁴),
+    λ = clip((μ̂ − m)/σ̂², 0, 0.5/max(m, 1 − m)), wealth × (1 + λ(x − m)); first bet 0, max factor 1.5 at m = ½.
+  - `BlockPair`: two arms (`up` at m on x; `down` at 1 − m on 1 − x), e = (up + down)/2, valid under any dependence
+    (KAT: x = 0.5 at m = 0.8 gives e = 26.5 at unit 24, 103.4 ≥ 100 at unit 32; `down` built at m never bets).
+  - `PairwiseRace`: one-sided `BettingEProcess` at m = ½ on x = (d̄/s + 1)/2 (`PerSlot`: mean d_i/s_i); any slot
+    outside span refuses 231; alarms at 1/α = 100 (or 1/α_i in a gate).
+  - `Aoa`: di = min weighted standardized distance to `train` ÷ mean pairwise distance of `train` (equal feature
+    weights default, or registered importance weights); threshold = Q75 + 1.5 IQR over k = 5 spatial-block CV folds
+    (deterministic 5-fold by `train` digest if non-spatial; Meyer & Pebesma 2021 [U]); breach or no `train` → 212.
+  - `Staleness`: `max_age = cadence_days + expected_lag_days.1` (`Cadence` map: `Monthly` 31, `Bimonthly` 61,
+    `Quarterly` 92, `Annual` 366 d; KATs: TTPT 61 + 72 = 133 d, LDAF 92 + 150 = 242 d); past it → `stale`.
+  - `MondrianConformal` & `DriftMonitor`: half-width = k-th smallest stratum residual, k = ⌈(n+1)(1−α)⌉ (n < 19 at
+    95% → 213). Unregistered strata or `DriftMonitor` rejection at α = 0.01 → 237. `DriftMonitor` ranks each new
+    residual x against frozen sorted calibration residuals `train` (len n_t) via u = (count(train < x) + 0.5)/(n_t +
+    1), updates two `BettingEProcess` arms (`u` and `1 − u`) at composite null m = min(0.5 + max(1/√n_t, 0.02), 0.9)
+    over the full post-calibration stream (no sliding window), averages e = (up + down)/2 and alarms at e ≥ 1/α
+    (KAT: n_t = 100, α = 0.01, x > max(train) alarms at obs 20, e = 111.99; `r4_p2_verify.py`).
+- **`ResolutionOrder` and `SequentialPit`.** Snapshot blocks order by availability `lo` (ties `SnapshotId`); any
+  block holding a forecast registered before an earlier block's availability `hi` merges into it before grouping
+  into `UpdateUnit`s. Randomized PIT u = F(y⁻) + V(F(y) − F(y⁻)), V uniform from Philox keyed by `QuestionId`.
+  `loc` (`BlockPair` m = ½ on block mean u) and `disp` (m = 1/3 on block mean 4(u − ½)²) are valid e-processes.
+- **Alarm levels** (T = 24 units, α = 0.01 each): `Coverage` at 100; `SequentialPit` (`loc` or `disp`) at 2/α = 200;
+  two-sided `Cusum` on z_b = √(12 m_b)(ū_b − ½) at k = 0.5, h = 6.25 (0.01 if block PITs independent; suite ≤ 0.03
+  verified by GATE-CAL-02). At m_b = 12, median delays are 49 (0.5 sd), 28 (1 sd) and 65 (0.7× sd); 0/4,000 null
+  alarms (`cal_gates.py`). Real-lane latency is HYPOTHESIS until GATE-CAL-01 logs it.
+- **InvestigationCase** (one per alarmed `MonitorKey`; transitions logged as `RecordKind::Investigation` in
+  `CELL-FCST`): Armed → Alarmed → Open (`forecast investigate open`, any principal, idempotent; agents add
+  `ProbeRef`s) → Closed by Human act with `CaseDisposition` (agent close refuses P4 330, exit 7) → Rearmed (`epoch`
+  + 1, wealth reset to 1 on later units, old path kept, author record unchanged). `HypothesisAdded` debits the
+  case's `catch_all` claim (superseding it and refreshing `ClaimAssessment`) by half its excess above the family's
+  registered catch-all floor h_min (default 0.05): (h₀ − h_min)/2; a debit below h_min refuses 490 (KAT at h_min =
+  0.05: 3/20 → 1/10; 6/100 at 1/10 refuses). `Recalibrated` emits a visible `Correction` scored as `Corrected`.
 - **Resolution inputs** come only from mirrored snapshots in the ingest closure (§33), which the agent account cannot
```

### C06. Resolve NL-10 vs G-WORLD join table, fold INV-RISK-3 into INV-CLAIM-2, define §7.4 types, cite refclass.toml (`+443 B`)

**Priority:** 6 (Epistemic soundness + R4 merges + Types — Weighted #3 / `VALIDATION_PROBE_R3 §9` row 5, Weighted #4, Weighted #5 / `R4_RULES §4`, Lead cross-part #4, P3C handoff #1; `BD-030`, `BD-044`, `BD-045`, `BD-047`, `BD-050`, `BD-051`).
- **`NL-10` vs `G-WORLD` (`BD-030` Partly in probe3):** Resolves the contradiction cleanly: joining within one non-Real world instance/tenant preserves that `WorldKind`; any join crossing world kinds (including `Real + Sim`), instances or tenants refuses `114 ClaimWorldMismatch` (`G-WORLD`).
- **`INV-RISK-3` → `INV-CLAIM-2` (`R4_RULES §4`):** Extends `INV-CLAIM-2` to explicitly cover decision-facing loss claims beyond the observed historical record maximum, absorbing P3C's retired `INV-RISK-3`.
- **§7.4 Rust definitions (`TYPES_R4` & `probe3`):** Defines `EpistemicStatus`, `AbsenceClass { A0, A1, A2, A3, A4 }` (also satisfying P3C handoff #1), `KnowledgeState`, `IntervalKind`, `NotCalibReason`, `EdgeKind`, `ProvenanceEdge`, `ProvenanceNode`, and `Authority` in Rust.
- **Bidirectional `GATE-REG-01` (`R4_CROSS_PART_from_lead.md` #4):** Cites literal `registries/refclass.toml` in §7.4.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -77,6 +77,6 @@
     pub id: ClaimId,                    // BLAKE3 of the canonical body
-    pub world: WorldKind,               // P4 §28.6; its variant names the instance or tenant; absorbing (NL-10)
+    pub world: WorldKind,               // P4 §28.6; one instance/tenant per join (NL-10, G-WORLD)
     pub subject: SubjectRef, pub measurand: MeasurandId, pub family: MeasurandFamily,
     pub qty: QtySpec, pub support: Support, pub additivity: Additivity,     // §8, §9
-    pub repr: Representation, pub epistemic: EpistemicStatus,     // KnownKnown | KnownUnknown | Unmodelled
+    pub repr: Representation, pub epistemic: EpistemicStatus,
     evidence: EvidenceClass,            // set from NL-2 by the constructor
@@ -84,3 +84,3 @@
     pub provenance: ProvenanceNode,     // bounded, typed edges; never ancestors
-    pub confidentiality: Label, pub origin: Principal,   // P4 §28.11 value; §12.4 (homes: §8.4)
+    pub confidentiality: Label, pub origin: Principal,   // P4 §28.11; §12.4
     pub forecast: Option<ForecastRef>, pub time: TemporalStamp, pub determinism: DeterminismClass,
@@ -88,5 +88,16 @@
 }
+pub enum EpistemicStatus { KnownKnown, KnownUnknown, Unmodelled }
+pub enum AbsenceClass { A0, A1, A2, A3, A4 }   // A0/A1 not_observable; A2 decays (§7.4, P3C §21.5)
+pub enum KnowledgeState { Known, Estimated, Unknown, Conflicted, Stale, NotObservable, Redacted,
+    Indeterminate, NotApplicable }      // E021; rendered as state when not Known/Estimated (G-EXEC)
+pub enum IntervalKind { Enclosure, Credible, Manski }
+pub enum NotCalibReason { HorizonBeyondRecord, NeverObserved, UniqueEvent }
+pub enum EdgeKind { Value, Selection, Audit }
+pub struct ProvenanceEdge { pub input: ClaimId, pub kind: EdgeKind }        // 33 B canonical
+pub struct ProvenanceNode { pub edges: Vec<ProvenanceEdge>, pub cas_edges: Option<Digest32>, // >64 inputs → CAS
+    pub transform: Digest32, pub human_acts: Vec<HumanActId>, pub docs: Vec<DocRef> }
+pub struct Authority { pub attestations: Vec<HumanActId>, pub attested: bool } // computed; NL-3
 pub struct ClaimAssessment { claim: ClaimId, as_of: ForestTime, anchor: Anchor, policy: PolicyDigest,
     color: Color, state: KnowledgeState, calibration: CalibrationFlag, authority: Authority }  // computed only
-pub enum UuTerm { RefClass { class: RefClassId, eps: Ratio }, CatchAll { h0: Ratio /* ≥ 0.05 */ },
+pub enum UuTerm { RefClass { class: RefClassId, eps: Ratio }, CatchAll { h0: Ratio /* ≥ family floor */ },
     FlipMargin(FlipMargin), NotDecisionRelevant { why: JustificationId } }   // FlipMargin: §8.4
@@ -96,3 +107,3 @@
 pub enum Representation { Closed(DistSpec), Ensemble { space: RealizationSpaceId, artifact: Digest32 },
-    Quantiles(Vec<(f64, f64)>), Interval { lo: f64, hi: f64, kind: IntervalKind }, // Enclosure|Credible|Manski
+    Quantiles(Vec<(f64, f64)>), Interval { lo: f64, hi: f64, kind: IntervalKind },
     Category(CodeClass) /* never a probability */, Projected { value: ExactQty, policy: ProjectionPolicyId },
@@ -101,19 +112,12 @@
     Miscalibrated { record: CalibRecordId }, HindcastOnly { split: VintageSplitId },            // NL-12
-    NotCalibratable { reason: NotCalibReason } }   // HorizonBeyondRecord | NeverObserved | UniqueEvent
+    NotCalibratable { reason: NotCalibReason } }
 ```
 
-**UU terms.** A claim is *decision-facing* when a DecisionCard, PlanCertificate, effect receipt or gate consumes it,
-or a verb renders it under `--require decision-grade`; G-UU checks at that use. h₀ ≥ 0.05 is a DESIGN default that
-a family may raise. `FlipMargin.margin` is the signed distance from the claim's value to the consuming decision's
-flip point, in the claim's unit; `Bounded` names the largest move a registered source supports, so |margin| above
-that ceiling shows the decision robust to the claim, and `Unbounded` says no source limits it. Reference-class
-registry rows: `id`, `measurand`,
-`population` (selection-rule digest), `n`, `error_q` (5/50/95% quantiles of realized minus predicted), `eps`,
-`source`, `vintage`, `owner`.
+**UU terms and provenance.** A claim is *decision-facing* when consumed by a DecisionCard, PlanCertificate, effect
+receipt or gate, or rendered under `--require decision-grade` (G-UU). `CatchAll.h0` respects the family's
+registered floor (DESIGN default 0.05). `FlipMargin.margin` is the signed distance to the consuming decision's flip
+point; `Bounded` names the largest source-supported move (|margin| above it shows robustness) and `Unbounded` says
+none limits it. `registries/refclass.toml` rows hold `id`, `measurand`, `population` (selection-rule digest), `n`,
+`error_q` (5/50/95% realized − predicted), `eps`, `source`, `vintage`, `owner`. `ProvenanceNode` holds direct input
+edges only; past 64 inputs (2,112 B, DESIGN), edges move to a CAS-stored sorted set in `cas_edges`.
 
-**Provenance is bounded and typed.** A claim never embeds its ancestors. Its `ProvenanceNode` holds direct inputs
-by `ClaimId`, each edge `Value` (its number enters), `Selection` (it chose inputs) or `Audit` (compared only); one
-transform reference (code rev, parameter digest, seed plan); human-act ids and `DocRef`s. Past FMT-CLAIM-1's fan-in
-bound of 64 direct inputs (2,112 B of 33-B edges; DESIGN), inputs move to a CAS-stored sorted id set cited by
-digest, so a claim's size is independent of its depth and breadth.
-

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -205,9 +205,10 @@
 | NL-9 | Family changes only through a registered renderer; Counterfactual inputs are absorbing |
-| NL-10 | One world instance and tenant per join; any Sim, Replay or Shadow input makes the output non-Real |
+| NL-10 | One world/tenant per join; same non-Real keeps it; any cross-world (incl. Real+Sim) or cross-instance join → 114 |
 | NL-11 | A0/A1 never become "absent"; A2 decays to A1 under its `DecayLaw` and never upgrades |
 | NL-12 | Hindcast scores yield `HindcastOnly`, never `Calibrated` (C014/C064/C065; X1 A6) |
-| NL-13 | A conversion card never raises class: output ≤ min(input, card) (§8.4) |
+| NL-13 | A conversion card never raises class: output = meet(input, card) (§8.4) |
 | NL-14 | Sovereign and licence tags never declassify under derivation (B6 G-SOV-1/2) |
 
-- **INV-CLAIM-2.** A decision-facing claim carries exactly one `UuTerm`, and every ε cites a `RefClassId`.
+- **INV-CLAIM-2.** Every decision-facing claim — including loss claims beyond the observed historical record
+  maximum (absorbing P3C's retired INV-RISK-3) — carries exactly one `UuTerm`, and every ε cites a `RefClassId`.
 - **INV-CLAIM-3.** A `ClaimAssessment` is computed at (claim, as-of, anchor, policy), never passed in; uses are gated

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -225,3 +225,3 @@
 | G-MEAS | Families mixed without renderer, or editions without `MeasurandMapping` (R2:163) | 113 MeasurandFamilyMix |
-| G-WORLD | World kind differs from the verb's, or world instances or tenants are joined | 114 ClaimWorldMismatch |
+| G-WORLD | Verb world ≠ claim world, or join crosses world kinds (incl. Real+Sim), instances or tenants | 114 ClaimWorldMismatch |
 | G-DISC | Disclosure export with `Assertion`/`Assumed` inputs or no `Attested` record | 234 DisclosureGradeRefused |
```

### C07. Define map(claim,card), QuantityKind, RecordTime, TileId, P3C S0 DTO cites, and all §8.4–§8.5 types (`+1941 B`)

**Priority:** 7 (Core types & `map` contract — Weighted #3 / `VALIDATION_PROBE_R3 §9` rows 10 & 12, Weighted #4, `R3_RECONCILE` `TileId`, P3C handoff #2; `BD-032`, `BD-035`, `BD-037`, `BD-038`, `BD-039`, `BD-042`, `BD-049`, `BD-449`).
- **`map(claim, card)` (`BD-049`):** Adds explicit Rust signature `pub fn map(claim: &Claim, card: &ConversionCard) -> Result<Claim, Refusal>`, fixes output class to exact NL-2 `meet(claim.evidence, card.evidence)` (removing the partial-order `≤ min` ambiguity), defines "typed-in factor" (conversion citing neither a `registries/units.toml` constant nor a `CardId` → `109`), and pins validity-box failure rendering to `domain.<axis>` (`210`).
- **Missing cross-part S0 types:** Defines `QuantityKind` (`BD-449`), `pub type RecordTime = TimeBounds;` in §8.5 (matching P5B §33.4 `retrieved: RecordTime`), adds `TileId` to §8.4's `fforest-core::ids` S0 homes table (`R3_RECONCILE`), and cross-cites P3C's S0 domain DTOs (§21.6, §23.4, §24.4, §25.4).
- **Complete §8.4/§8.5 Rust definitions (`TYPES_R4` & `probe3`):** Defines `BasisSet`, `NotStated`, `Dim`/`Basis`/`Repr`/`LogRule` marker traits, `GreenTons`/`OvenDryTons` (`BD-032`), `RuleEditionId`/`MerchSpecId` (`BD-035`), `CardSupport`/`CardForm` (`BD-042`), `FaUnitRef`/`MoneyBasisId`/`PriceLevel`/`TaxBasis`/`Financing`/`Compounding`/`DayCount`/`RateSource` (`BD-039`), and `RecordRef`/`VintageRef`/`TimeSource`/`ZoneRulesRef`/`DayOfYear`/`PeriodRule` (`BD-037`, `BD-038`).

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -335,3 +335,5 @@
 pub enum BasisTag { Green, OvenDry, AtMoisture, WetBasis, DryBasis, SgBasic, SgAtMoisture, SgOvenDryVolume,
-    InsideBark, OutsideBark, Solid, Stacked, Merch(MerchSpecId), Rule(RuleEditionId) }   // BasisSet: a BTreeSet
+    InsideBark, OutsideBark, Solid, Stacked, Merch(MerchSpecId), Rule(RuleEditionId) }
+pub type BasisSet = BTreeSet<BasisTag>;
+pub struct NotStated;                          // zero-sized marker: FlipMargin carries no probability
 pub struct QtyValue { pub v: f64, pub unit: MeasUnit, pub bases: BasisSet }   // untyped: cards, imports

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -358,40 +358,54 @@
 |---|---|
-| `ids` | `Digest32`, `Sha256`, `ClaimId`, `ClaimRef`, `LedgerCell`, `Principal` (§12.4); P3A's `CellId`, `UnitId` |
-| `units` | `Ratio`, `Interval`, `DistSpec`, `MeasUnit`, `BasisTag`, `QtyValue`, `QtySpec`, `ValidityBox`, `Known` |
-| `units` | `ExactQty`, `ProductClass`; `EvidenceClass`, `Color`, `FlipMargin`, `DecayLaw` (set by `fforest-claim`) |
-| `units` | §11.4's payload-free `FamilyKind`, `UuKind`, `CalibKind`, shared by the envelope and `SegmentKey` |
-| `time`, `rand` | `Days`, `DayOffset`, `SeasonMask`; `PhiloxKey` |
-| `authz` | P4's `WorldKind` and `Label` value (§28.6, §28.11); the lattice logic moves to `fforest-authz` at M2 |
+| `ids` | `Digest32`, `Sha256`, `ClaimId`, `ClaimRef`, `LedgerCell`, `Principal`, §12.4 typed ids; P3A `CellId`, `TileId`, `UnitId` |
+| `units` | `Ratio`, `Interval`, `DistSpec`, `MeasUnit`, `BasisTag`, `BasisSet`, `NotStated`, `QtyValue`, `QtySpec`, `ValidityBox` |
+| `units` (cont.) | `Known`, `ExactQty`, `ProductClass`, `QuantityKind`, `EvidenceClass`, `Color`, `FlipMargin`, `DecayLaw`, §11.4 `*Kind` |
+| `time`, `rand`, `authz` | `Days`, `DayOffset`, `SeasonMask`, `RecordTime`; `PhiloxKey`; P4's `WorldKind` & `Label` (§28.6, §28.11) |
 
-- **Shared semantics.** A point is in a `ValidityBox` when every declared axis holds; a query lacking a declared
-  axis refuses with 210 naming it, and undeclared axes are free. A card declares at least one axis. A
+- **Shared semantics & cross-part S0 DTOs.** A point is in a `ValidityBox` when every declared axis holds; a
+  missing axis or out-of-box query refuses 210 naming `domain.<axis>`. A card declares ≥ 1 axis. A
   `MeasurandMapping` is a `ConversionCard` whose measurands differ only in `method` edition (else G-MEAS, 113).
-  `MeasUnit` is a measurement unit; P3A's `UnitRef` is spatial, and §14's growth box is its `GrowthValidity`.
+  `MeasUnit` is measurement unit; P3A `UnitRef` is spatial; §14's growth box is `GrowthValidity`. Core-level domain
+  DTOs stay owned by their sections: P3C §21.6 (`TimeInterval`, `PackedDamage`, `HazardShift`), §23.4
+  (`RequirementId`), §24.4 (`PrincipalId`), §25.4 (`CivilDate`).
 
 ```rust
+pub trait Dim {} pub trait Basis {} pub trait Repr {} pub trait LogRule {} // marker traits; sealed in core
+pub struct Mass; pub struct MassGreen; pub struct MassOvenDry; impl Dim for Mass {}
+pub type GreenTons = Qty<Mass, MassGreen>; pub type OvenDryTons = Qty<Mass, MassOvenDry>;
 pub struct Qty<D: Dim, B: Basis, R: Repr = f64> { v: R, _p: PhantomData<(D, B)> }
+pub enum QuantityKind { Mass, Volume, Area, Length, Density, Moisture, Energy, Price, Rate, Count, BoardFeet,
+    Carbon, Dimensionless }
 pub enum MassBasis { Green, OvenDry, AtMoisture { mc: ClaimId } }
-pub enum MoistureBasis { WetBasis, DryBasis }   // MC_db = MC_wb / (1 − MC_wb): an exact law, not a card
-pub enum SgBasis { Basic, AtMoisture { mc: Ratio }, OvenDryVolume }   // a basis change needs a shrinkage card
-pub enum VolumeKind { Solid, Stacked }          // cords are stacked volume: wood, bark and air
+pub enum MoistureBasis { WetBasis, DryBasis }   // MC_db = MC_wb / (1 − MC_wb): exact law, not a card
+pub enum SgBasis { Basic, AtMoisture { mc: Ratio }, OvenDryVolume }   // basis change needs a shrinkage card
+pub enum VolumeKind { Solid, Stacked }          // cords are stacked: wood, bark and air
+pub struct RuleEditionId(pub String); pub struct MerchSpecId(pub String); // registries/protocols.toml & units.toml
 pub struct BoardFeet<R: LogRule> { v: ExactQty, rule: RuleEditionId, merch: MerchSpecId, _r: PhantomData<R> }
-pub struct MeasurandId { kind: QuantityKind, method: MethodEditionId, bases: BasisSet }
-pub struct ExactQty { mantissa: i128, scale: u8, unit: MeasUnit }    // ledger, money, Contract outputs
-pub struct ConversionCard { id: CardId, from: MeasurandId, to: MeasurandId,
-    support: CardSupport,   // species group, product, region, diameter class, season, mill
-    form: CardForm,         // Constant | Table | Curve(size); edition-pinned
-    dispersion: Option<DistSpec>, evidence: EvidenceClass, validity: ValidityBox, source: DocRef }
-pub struct Money { unit: FaUnitRef /* code + version; scale from FA */, basis: MoneyBasisId, mantissa: i128 }
+pub struct MeasurandId { pub kind: QuantityKind, pub method: MethodEditionId, pub bases: BasisSet }
+pub struct ExactQty { pub mantissa: i128, pub scale: u8, pub unit: MeasUnit } // ledger, money, Contract outputs
+pub struct CardSupport { pub species_group: CodeId, pub product: Option<ProductClass>, pub region: RegionId,
+    pub diameter_class: Option<Interval<ExactQty>>, pub season: SeasonMask, pub mill: Option<String> }
+pub enum CardForm { Constant(ExactQty), Table(Vec<(ExactQty, ExactQty)>), Curve { knots: Vec<(f64, f64)> } }
+pub struct ConversionCard { pub id: CardId, pub from: MeasurandId, pub to: MeasurandId, pub support: CardSupport,
+    pub form: CardForm, pub dispersion: Option<DistSpec>, pub evidence: EvidenceClass, pub validity: ValidityBox,
+    pub source: DocRef }
+pub struct FaUnitRef { pub code: String, pub version: u16 }               // FA immutable unit + scale
+pub struct MoneyBasisId(pub Digest32);                                    // BLAKE3 of canonical MoneyBasis
+pub struct Money { pub unit: FaUnitRef, pub basis: MoneyBasisId, pub mantissa: i128 }
 pub enum RoundingRule { HalfUp = 1, HalfDown = 2, HalfEven = 3, HalfAwayFromZero = 4, HalfTowardZero = 5,
-    Ceiling = 6, Floor = 7, TowardZero = 8, AwayFromZero = 9 }   // ids = FA rounding law ids
-pub struct Rounding { rule: RoundingRule, scale: u8, site: RoundingSiteId }   // logged once per value (121)
-pub struct MoneyBasis { level: PriceLevel,   // Nominal | Real { base, deflator }; MoneyBasisId is its digest
-    tax: TaxBasis,                           // PreTax | AfterTax { entity, regime: RuleEditionId }
-    financing: Financing }                   // Unlevered | Levered
-pub struct DatedCash { amount: Money, settlement_at: ForestTime }
-pub struct RateClaim { value: Ratio, basis: MoneyBasisId, valuation_at: ForestTime, compounding: Compounding,
-    day_count: DayCount, source: RateSource }  // Act365Fixed default; OwnerHurdle | Market | RefClass | Assumed
-pub struct FxClaim { pair: (FaUnitRef, FaUnitRef), rate: ExactQty, date: ForestTime, source: DocRef }
+    Ceiling = 6, Floor = 7, TowardZero = 8, AwayFromZero = 9 }            // ids = FA rounding law ids
+pub struct Rounding { pub rule: RoundingRule, pub scale: u8, pub site: RoundingSiteId } // logged once (121)
+pub enum PriceLevel { Nominal, Real { base: ForestTime, deflator: SourceId } }
+pub enum TaxBasis { PreTax, AfterTax { entity: String, regime: RuleEditionId } }
+pub enum Financing { Unlevered, Levered }
+pub struct MoneyBasis { pub level: PriceLevel, pub tax: TaxBasis, pub financing: Financing }
+pub struct DatedCash { pub amount: Money, pub settlement_at: ForestTime }
+pub enum Compounding { Annual, Continuous }
+pub enum DayCount { Act365Fixed, Act360, Act366, ActAct, Thirty360 }      // Act365Fixed default
+pub enum RateSource { OwnerHurdle, Market, RefClass(RefClassId), Assumed }
+pub struct RateClaim { pub value: Ratio, pub basis: MoneyBasisId, pub valuation_at: ForestTime,
+    pub compounding: Compounding, pub day_count: DayCount, pub source: RateSource }
+pub struct FxClaim { pub pair: (FaUnitRef, FaUnitRef), pub rate: ExactQty, pub date: ForestTime, pub source: DocRef }
+pub fn map(claim: &Claim, card: &ConversionCard) -> Result<Claim, Refusal>; // class = NL-2 meet(claim, card)
 ```
-
 - **Laws in types.** `GreenTons + OvenDryTons` does not compile. Given a lot moisture claim, one green ton at 50%

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -400,8 +400,8 @@
   over a `BasisSet`; P5B's `unit_basis` names one.
-- **Cards.** `map(claim, card)` refuses outside the card's validity box (210) and yields class ≤ min(input, card)
-  (NL-13). Typical cards: green tons per cord or per MBF (by rule, diameter class, product), cords to solid cubic,
-  SG basis change, mill overrun against a log rule (§18), carbon fraction (matdb; BET-7, P01:164). A card built
-  from the loblolly rows above inherits `unstated` uncertainty, so its colour is `Estimated`.
-- **Log rules are size-dependent.** The Doyle-to-cubic ratio changes with diameter (Doyle's (D − 4)² form [U]), so
-  no single factor exists. Renderer known answers come from a pinned published table (OPEN-UNIT-1).
+- **Cards and log rules.** `map(claim, card)` refuses out-of-box queries with 210 (rendering the failing edge as
+  `domain.<axis>`) and sets output class = exact NL-2 `meet(claim.evidence, card.evidence)` (NL-13). Any conversion
+  citing neither a `registries/units.toml` definitional constant nor a registered `CardId` is a "typed-in factor"
+  and refuses 109. Cards (t/cord, t/MBF, SG, overrun, matdb carbon fraction BET-7) built from `unstated` rows (such
+  as §8.1's loblolly shrinkage) get colour `Estimated`. Doyle `(D − 4)²` is diameter-dependent so no constant
+  MBF → m³ exists; renderer KAs come from OPEN-UNIT-1.
 - **Imports and rounding.** Untyped numbers enter only through a dialect row (§33) declaring unit, basis, support,

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -433,10 +433,17 @@
     pub available: TimeBounds,         // first relevant visibility (publication, QA release, earliest access)
-    pub recorded: RecordRef,           // (cell, seq) plus its `TimeBounds`; virtual in Sim (§12)
+    pub recorded: RecordRef,           // (cell, seq) plus its `RecordTime`; virtual in Sim (§12)
     pub vintage: Option<VintageRef>,   // product edition: EVALID snapshot, LANDFIRE release, TTPT issue
 }
-pub struct TimeBounds { lo: ForestTime, hi: ForestTime, evidence: TimeEvidence }   // lo ≤ true time ≤ hi
-pub struct TimeEvidence { source: TimeSource, receipt: Option<Digest32> } // HostClock | Witness | Publisher | Mirror
-pub struct SiteCalendar { zone: ZoneRulesRef /* IANA rules as data */, day_boundary: DayOffset }
-pub struct GrowthCalendar { year_boundary: DayOfYear, region: RegionId }   // growth ticks; no 365-day year
-pub struct ReportingCalendar { source: SourceId, periods: PeriodRule }     // TTPT bimonthly, LDAF quarterly
+pub type RecordTime = TimeBounds;      // P5B §33.4 fetch/record time; lo ≤ true time ≤ hi
+pub struct RecordRef { pub cell: LedgerCell, pub seq: u64, pub at: RecordTime }
+pub struct VintageRef { pub source: SourceId, pub tag: String }
+pub struct TimeBounds { pub lo: ForestTime, pub hi: ForestTime, pub evidence: TimeEvidence }
+pub enum TimeSource { HostClock, Witness, Publisher, Mirror }
+pub struct TimeEvidence { pub source: TimeSource, pub receipt: Option<Digest32> }
+pub struct ZoneRulesRef { pub tzdata_release: String, pub zone: String }  // IANA rules pinned as data
+pub struct DayOfYear { pub month: u8, pub day: u8 }                       // 1..=12, 1..=31
+pub enum PeriodRule { Monthly, Bimonthly, Quarterly, Annual, Custom(Vec<(DayOfYear, DayOfYear)>) }
+pub struct SiteCalendar { pub zone: ZoneRulesRef, pub day_boundary: DayOffset }
+pub struct GrowthCalendar { pub year_boundary: DayOfYear, pub region: RegionId } // no 365-day year
+pub struct ReportingCalendar { pub source: SourceId, pub periods: PeriodRule }
 ```
```

### C08. Define DeterminismClass (4 classes), RecordKind, WitnessKind, EvidenceRef, HumanAct, TEN/IDs, align §35.2/§36.1, cite ids.toml (`+948 B`)

**Priority:** 8 (Ledger/ID type closure — Weighted #3 / `VALIDATION_PROBE_R3 §9` row 6, Weighted #4, Lead cross-part #3 & #4, P3C handoff #3, P4 handoff; `BD-030`, `BD-050`, `BD-060`, `BD-066`, `BD-068`).
- **`DeterminismClass` (`E039`, 4 variants):** Defines `pub enum DeterminismClass { Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant }` in §12.4 — explicitly preserving the canonical 4-class table (and flagging in §4 that `R4_CROSS_PART_from_P3C.md`'s 3-variant suggestion `DeterministicFloat`/`SeededStochastic` is wrong).
- **Ledger & shared P3C/P4 types:** Defines `RecordKind` (matching §10.6 `Investigation`/`Settlement`), `WitnessKind`, `EvidenceRef { digest: Digest32 }`, and `HumanAct` in §12.4.
- **Typed IDs, `TEN` prefix & `registries/ids.toml`:** Adds `TEN` (`TenantId`) to §12.4's prefix list (`BD-030`), cites literal `registries/ids.toml` for bidirectional `GATE-REG-01`, defines all 21 §12.4 S0 newtypes in Rust (`ForecastId`, `WorldId`, `SnapshotId`, `QuestionId`, `RealizationSpaceId`, `CaseId`, `SpecHash`, `PolicyDigest`, `EvidenceCutId`, `RealizationSetId`, `TenantId`, `RefClassId`, `SourceId`, `ContractorId`, `ReservationId`, `ScaleTicketRef`, `GateId`, `KillId`, `BeadId`, `HostId`, `SectionRef`), and aligns `OracleId` (§35.2), `Milestone` and `GateRecordId` (§36.1) with Lead P6.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1246,8 +1246,13 @@
 ```rust
+pub enum DeterminismClass { Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant } // E039; never 3-variant
+pub enum RecordKind { ClaimCommit, Supersede, Registration, Resolution, HumanAct, Witness, Amend,
+    Investigation, Settlement, Custom(u16) }    // Custom: cell owner registers (P4 §27)
+pub enum WitnessKind { GitReceive, Rfc3161Tsa, HarnessVirtual }
+pub struct EvidenceRef { pub digest: Digest32 } // addresses retained evidence envelope in CAS (P3C/P4 shared)
+pub struct HumanAct { pub actor: Principal /* Human */, pub scope: Digest32, pub subject: SubjectRef,
+    pub effective: Interval<ForestTime>, pub act: String, pub sig: Vec<u8> } // logged as RecordKind::HumanAct
 pub struct LedgerRecord {                       // FMT-LEDGER-1, stored in segment files
     pub cell: LedgerCell, pub epoch: u64, pub seq: u64, pub prev: Digest32, pub body: Digest32,
-    pub kind: RecordKind,   // ClaimCommit | Supersede | Registration | Resolution | HumanAct | Witness | Amend
-                            // | Investigation | Settlement (§10.6), or a kind the cell's owner registers (P4 §27)
-    pub recorded: TimeBounds }                  // §8.5; virtual in Sim
-pub struct Frame { len: u32, record: Vec<u8> /* LedgerRecord bytes */, crc32c: u32 /* over len and record */ }
+    pub kind: RecordKind, pub recorded: TimeBounds }
+pub struct Frame { len: u32, record: Vec<u8>, crc32c: u32 } // CRC32C over len and record
 pub struct CommittedHead { cell: LedgerCell, epoch: u64, seq: u64, digest: Digest32, crc32c: u32 }

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1307,11 +1307,18 @@
   `ReferenceOnly` document's absence is P5B §33.6's refusal, not 217.
-- **Typed ids** (`fforest-core::ids`). A persisted handle renders as `PREFIX-body`, prefixes registered in
-  the id registry with type and explainer: `C` claim, `FC` forecast, `W` world, `LB` Landbase, `CUT`, `COL`,
-  `CERT`, `CARD`, `POL`, `PLAN`, `EFF` effect, `OCC` occurrence, `M` mandate, `REC` receipt, `REQ`, `OBL`, `SLOT`,
-  `JOB`, `CTR` (`ContractorId`), `RSV` (`ReservationId`), `TKT` (`ScaleTicketRef`); refusals keep `FFOREST-REF-nnn`.
-  The body is the lower-case hex BLAKE3 digest (a unique prefix of ≥ 12 digits is accepted) or the owner's serial.
-  Each id is a newtype: over `Digest32` when content-addressed (`SpecHash`, `PolicyDigest`, `EvidenceCutId`,
-  `RealizationSetId`, `CaseId`), else over its registry row id (`GateId`, `KillId`, `BeadId`, `HostId`, `OracleId`,
-  `Milestone`, `SectionRef`).
-  A wrong-kind id refuses with 110 naming both prefixes; P4's `explain` dispatches on the prefix (§29.8).
+- **Typed ids** (`fforest-core::ids`, `registries/ids.toml`). Handles render `PREFIX-body`: `C` (`ClaimId`), `FC`
+  (`ForecastId`), `W` (`WorldId`), `TEN` (`TenantId`), `LB` (`LandbaseId`), `CUT`, `COL`, `CERT`, `CARD`, `POL`,
+  `PLAN`, `EFF`, `OCC`, `M`, `REC`, `REQ`, `OBL`, `SLOT`, `JOB`, `CTR` (`ContractorId`), `RSV` (`ReservationId`),
+  `TKT` (`ScaleTicketRef`); refusals keep `FFOREST-REF-nnn`. Content-addressed ids wrap `Digest32` (lower-case hex,
+  unique prefix ≥ 12 digits); registry/serial ids wrap validated `String`; `OracleId` (§35.2), `Milestone` and
+  `GateRecordId` (§36.1, P-8 JSON digest) live there. Wrong-kind id refuses 110; P4 `explain` dispatches on prefix:
 
+```rust
+pub struct ForecastId(pub Digest32); pub struct WorldId(pub Digest32); pub struct SnapshotId(pub Digest32);
+pub struct QuestionId(pub Digest32); pub struct RealizationSpaceId(pub Digest32); pub struct CaseId(pub Digest32);
+pub struct SpecHash(pub Digest32); pub struct PolicyDigest(pub Digest32); pub struct EvidenceCutId(pub Digest32);
+pub struct RealizationSetId(pub Digest32); pub struct TenantId(pub String); pub struct RefClassId(pub String);
+pub struct SourceId(pub String); pub struct ContractorId(pub String); pub struct ReservationId(pub String);
+pub struct ScaleTicketRef(pub String); pub struct GateId(pub String); pub struct KillId(pub String);
+pub struct BeadId(pub String); pub struct HostId(pub String); pub struct SectionRef(pub String);
+```
+
```

### C09. Make INV-SUP-3 the unidirectional fuzz-rule home (R4_RULES §3 #16) and define §9.4 types (`+337 B`)

**Priority:** 9 (Drift ruling #16 + §9.4 types — Weighted #5 / `R4_RULES §3 #16`, Weighted #4; `BD-043`).
Removes `INV-SUP-3`'s backward parenthetical citations to `(P3A INV-LB-4)` and `(P3A INV-GROW-8)` so P2 `INV-SUP-3` is the unidirectional general home for the fuzz-floor rule (`P3A INV-LB-4` and `INV-GROW-8` apply and cite it, never back). Defines §9.4's remaining undefined types (`TemporalSupport`, `ExtBy`, `WeightKind`, `DisaggregationRule`) in Rust.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -553,2 +553,3 @@
                      pub cluster: Option<ClusterId> }    // unit of independent resolution (§10)
+pub enum TemporalSupport { Instant(ForestTime), Span(Interval<ForestTime>), Period(PeriodId), Atemporal }
 pub enum SpatialSupport { Cell(CellId), Stand(StandId), Unit(UnitId), Parcel(ParcelId), Smz(SmzId),  // P3A §13.4
@@ -557,5 +558,6 @@
     SealedWorld { family: FamilyDigest, draw: DrawId } }  // never on a real subject (INV-CLAIM-4)
-pub enum Additivity { Extensive { by: ExtBy },  // Area | Mass | Volume | Count | Money
-    Intensive { weight: WeightKind },           // weighted mean with a declared weight only
-    NonAdditive { rule: Option<MixRuleId> },    // QMD by its quadratic rule; site index: None, so refuse
+pub enum ExtBy { Area, Mass, Volume, Count, Money }
+pub enum WeightKind { Area, Mass, Volume, Count, Revenue }
+pub enum Additivity { Extensive { by: ExtBy }, Intensive { weight: WeightKind },
+    NonAdditive { rule: Option<MixRuleId> },    // QMD: quadratic rule; site index: None → refuse 103
     Population { evalid: EvalId },              // FIA design-based, within one evaluation
@@ -563,3 +565,5 @@
 pub enum CoarseSupport { Grid { grid: GridId, cell: u32 },  // registered grid, side ≥ max(2,000 m, radius_m)
-    County(Fips) }                                            // the only form for a swapped private plot
+    County(Fips) }                                          // only form for a swapped private plot
+pub struct DisaggregationRule { pub id: RuleEditionId, pub measurand: MeasurandId,
+    pub conserves: ExtBy, pub evidence: EvidenceClass, pub source: DocRef } // OPEN-SUP-1
 ```

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -594,4 +594,4 @@
 - **INV-SUP-3.** A `FuzzedPoint` is never joined to a support finer than its coarse support, which is never finer
-  than its radius (P3A INV-LB-4); FIA covariates come from grids of at least 2 km, and swapped private plots from
-  counties only (P3A INV-GROW-8).
+  than its fuzz radius; FIA covariates come from grids of at least 2 km, and swapped private plots from counties
+  only (general support home; P3A INV-LB-4 and INV-GROW-8 apply and cite this invariant).
```

### C10. Define remaining §10.6 forecast/monitor types (LossSpan, BettingEProcess, PairwiseRace, DriftMonitor, etc.) (`+448 B`)

**Priority:** 10 (§10.6 type closure — Weighted #4 & `probe3/undef_types.txt` §10; `BD-273`, `BD-274`, `BD-277`, `BD-281`).
Defines the remaining §10.6 forecast and lifted-monitor types in Rust (`RegistrationRule`, `ResolutionKind`, `AuctionStatus` with `AwardPriced`/`AwardUnpriced`/`NoAward`/`Withdrawn`, `StatusSet`, `PriceNorm`, `LossSpan`, `BettingEProcess`, `PairwiseRace`, `MondrianConformal`, `DriftMonitor`, `CorrectionTag`, `MonitorKind`), clearing every §10 entry in `TYPES_R4.md` and `probe3/undef_types.txt`.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -771,15 +771,22 @@
 ```rust
+pub enum RegistrationRule { Strict, Availability }
+pub enum ResolutionKind { First, Restated(u32), Void }
+pub enum AuctionStatus { AwardPriced, AwardUnpriced, NoAward, Withdrawn }
+pub struct StatusSet(pub BTreeSet<AuctionStatus>);              // frozen at registration
+pub enum PriceNorm { UpsetRate, PublishedAppraisal }
+pub struct LossSpan(f64);                                       // fs-eproc checked finite s > 0
+pub struct BettingEProcess { m: f64, log_w: f64, n: u64, sx: f64, sx2: f64, aggr: f64 } // L-04 (aggr = 0.5)
+pub struct PairwiseRace { proc: BettingEProcess, span: Span }   // one-sided m = ½
+pub struct MondrianConformal { min_n: usize, buckets: BTreeMap<String, Vec<f64>> } // L-04; n < 19 @95% → 213
+pub struct DriftMonitor { train: Vec<f64>, up: BettingEProcess, down: BettingEProcess, alpha: f64 } // L-04
+pub enum CorrectionTag { Raw, Corrected { correction: ClaimId } }
+pub enum MonitorKind { Coverage, Race, Cusum, SequentialPit, Aoa, Staleness, Conformal }
 pub struct ForecastRecord {                     // FMT-FCST-1; BLAKE3-addressed; immutable
-    pub question: QuestionId,                   // estimand + subject + resolver + horizon
-    pub estimand: MeasurandId,                  // bound to release, region, basis, product, weighting (X1 A6)
-    pub support: Support, pub dist: Representation,           // cluster id inside support; a point refuses 239
-    pub info_set: InputManifestDigest,          // sources and vintages read; shared with its baselines
-    pub rule: RegistrationRule, pub resolver: ResolverId,     // Strict | Availability; first-publication snapshot
-    pub vintage: OutcomeVintageRule,            // copied from P5B §33.4 ResolverSourceSpec at registration
-    pub window: Interval<ForestTime>,           // expected availability, from the lag prior (§10.4)
-    pub scoring: ScoringRule, pub baselines: Vec<ForecastId>, // both fixed at registration
-    pub author: Principal, pub segment: SegmentKey, pub world: WorldKind, pub lane: LaneId,
-}   // witness receipt and gate eligibility are separate ledger records, joined at read time
-pub struct Resolution { question: QuestionId, snapshot: SnapshotId /* FMT-SNAP-1 */, outcome: ClaimId,
-    conditional: Option<ClaimId> /* price, AwardPriced only */, kind: ResolutionKind }  // First | Restated(n) | Void
+    pub question: QuestionId, pub estimand: MeasurandId, pub support: Support, pub dist: Representation,
+    pub info_set: InputManifestDigest, pub rule: RegistrationRule, pub resolver: ResolverId,
+    pub vintage: OutcomeVintageRule, pub window: Interval<ForestTime>, pub scoring: ScoringRule,
+    pub baselines: Vec<ForecastId>, pub author: Principal, pub segment: SegmentKey, pub world: WorldKind,
+    pub lane: LaneId }   // witness receipt and gate eligibility are separate ledger records, joined at read time
+pub struct Resolution { pub question: QuestionId, pub snapshot: SnapshotId, pub outcome: ClaimId,
+    pub conditional: Option<ClaimId> /* AwardPriced price */, pub kind: ResolutionKind }
 pub struct SettlementReceipt { lane: LaneId, block: SnapshotId, segment: SegmentKey, roster: Digest32, slots: u32,
```

### C11. Home Epistemic/NoClaimFlags in fforest-claim::envelope_summary and define CeilingId + §11.4 types (`+326 B`)

**Priority:** 11 (Envelope crate home & §11.4 type closure — Weighted #3 / `VALIDATION_PROBE_R3 §9` row 11, `probe3/undef_types.txt` §11; `BD-052`, `BD-303`).
Assigns `Epistemic`, `NoClaimFlags`, `NonDecisionReason`, `UuKind`, `CalibKind` and `FamilyKind` explicitly to `fforest-claim::envelope_summary` (re-exported by `fforest-cli::envelope`, closing the minor LAYER gap in `BD-052`), and defines `CeilingId` plus all 13 `probe3/undef_types.txt` §11 types (`RefusalCode`, `Locator`, `DocAnchor`, `ArgName`, `IdPrefix`, `SemVer`, `Status`, `ExitCode`, `ViewKind`, `Requires`, `AnchorView`, `Data`, `UntrustedMap`) in Rust.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1065,31 +1065,39 @@
 
+`Refusal` lives in `fforest-core::refusal`; `Epistemic`, `NoClaimFlags`, `NonDecisionReason`, `UuKind`, `CalibKind`
+and `FamilyKind` live in `fforest-claim::envelope_summary` (re-exported by `fforest-cli::envelope`, which owns
+`Envelope`).
+
 ```rust
-pub struct Refusal { pub code: RefusalCode,   // FFOREST-REF-nnn; exit and retryable from the registry row
-    pub retryable: bool, pub retry_after_s: Option<u32>, pub what: String, pub where_: Locator, pub why: RegistryRef,
-    pub stale_refs: Vec<StaleRef>,            // exit 6: what moved since the caller's anchor
-    pub fix_cmd: Option<CommandRef>,          // runnable by the receiving role at the active milestone, or None
-    pub requires_input: Vec<InputNeed>,       // what fix_cmd lacks, or the role that must act instead
-    pub fix_hint: String,                     // display prose; never executed
-    pub alternatives: Vec<CommandRef>, pub docs: DocAnchor }
-pub struct CommandRef { verb: VerbId, argv: Vec<Arg> }   // registries/verbs.toml verb, typed validated arguments
+pub struct RefusalCode(pub u16);                              // FFOREST-REF-nnn; validated vs refusals.toml
+pub struct Locator(pub String); pub struct DocAnchor(pub String); pub struct ArgName(pub String);
+pub struct IdPrefix(pub String); pub struct CeilingId(pub String); // claim_ceiling.toml milestone key ("M1")
+pub struct SemVer { pub major: u16, pub minor: u16, pub patch: u16 }
+pub enum Status { Ok, Degraded, Refused }
+pub struct ExitCode(pub u8);                                  // {0,2,3,4,5,6,7,8,9}; never 1
+pub enum ViewKind { Sim, Replay, Shadow, Real, Unbound }
+pub enum Requires { None, Human, Mandate }
+pub struct AnchorView { pub as_of: ForestTime, pub build: BuildDigest, pub cells: Anchor, pub data_hash: Digest32,
+    pub freshness: String, pub stale_parents: Vec<StaleRef> }
+pub enum Data { Claims(Vec<Claim>), Cards(Vec<ClaimCard>), Empty } // INV-ENV-2: no bare numbers
+pub struct UntrustedMap(pub BTreeMap<String, String>);        // JSON key "x-fforest-untrusted" (P4 INV-AUTH-8)
+pub struct Refusal { pub code: RefusalCode, pub retryable: bool, pub retry_after_s: Option<u32>, pub what: String,
+    pub where_: Locator, pub why: RegistryRef, pub stale_refs: Vec<StaleRef>, pub fix_cmd: Option<CommandRef>,
+    pub requires_input: Vec<InputNeed>, pub fix_hint: String, pub alternatives: Vec<CommandRef>, pub docs: DocAnchor }
+pub struct CommandRef { pub verb: VerbId, pub argv: Vec<Arg> } // registries/verbs.toml verb, validated args
 pub enum InputNeed { Arg { name: ArgName, kind: IdPrefix }, Role { role: RoleId, verb: VerbId } }
-pub struct StaleRef { id: TypedId, expected: Digest32, current: Digest32 }
-pub struct NoClaimFlags;                      // zero-sized; serializes six constant `false` fields; no setter
-pub struct Envelope { v: u16, contract_version: SemVer, event: SchemaId, verb: VerbId,   // FMT-ENV-1, key order
-    status: Status /* Ok | Degraded | Refused */, exit: ExitCode,   // event: the verb's result schema,
-    world: WorldView,                         // or `job.accepted` | `batch.summary` (P4 §29)
-    mandate: Option<MandateView>,             // P4 §28
-    anchor: AnchorView,                       // as_of, build, cells, data_hash, freshness, stale_parents
-    data: Data, pagination: Option<Page>,     // Claims or ClaimCards (INV-ENV-2); P4 §29.8
-    certificate: Option<CertRef>, fallbacks_active: Vec<Fallback>,   // component, preferred, unlocked_by
-    epistemic: Epistemic, flags: NoClaimFlags, effect_state: Option<EffectStateView>,   // P4 §28.8
-    refusal: Option<Refusal>, warnings: Vec<Warning>, next_actions: Vec<NextAction>, receipts: Vec<ReceiptRef>,
-    untrusted: UntrustedMap }                 // key "x-fforest-untrusted" (P4 INV-AUTH-8)
-pub struct WorldView { kind: ViewKind /* Sim | Replay | Shadow | Real | Unbound */, instance: Option<WorldId>,
-    tenant: Option<TenantId>, campaign: Option<CampaignId>, effects_real: bool }   // Unbound: P4 §28.6 unbound
-pub struct Epistemic { decision_grade: bool, active_claim_ceiling: CeilingId /* claim_ceiling.toml row, "M1" */,
-    non_decision_reasons: Vec<NonDecisionReason>, weakest_class: EvidenceClass, weakest_color: Color,
-    states: Vec<KnowledgeState>, uu: Vec<UuKind>, calibration: Vec<CalibKind>, families: Vec<FamilyKind>,
-    absence: Vec<AbsenceClass>, provenance: DataLaneProvenance }   // struct P5B §33.4; fold rules §33.7
-pub enum UuKind { RefClass, CatchAll, FlipMargin, NotDecisionRelevant }   // payload-free mirrors, snake_case
+pub struct StaleRef { pub id: TypedId, pub expected: Digest32, pub current: Digest32 }
+pub struct NoClaimFlags;                                      // zero-sized; serializes 6 false fields; no setter
+pub struct Envelope { pub v: u16, pub contract_version: SemVer, pub event: SchemaId, pub verb: VerbId,
+    pub status: Status, pub exit: ExitCode, pub world: WorldView, pub mandate: Option<MandateView>,
+    pub anchor: AnchorView, pub data: Data, pub pagination: Option<Page>, pub certificate: Option<CertRef>,
+    pub fallbacks_active: Vec<Fallback>, pub epistemic: Epistemic, pub flags: NoClaimFlags,
+    pub effect_state: Option<EffectStateView>, pub refusal: Option<Refusal>, pub warnings: Vec<Warning>,
+    pub next_actions: Vec<NextAction>, pub receipts: Vec<ReceiptRef>, pub untrusted: UntrustedMap } // FMT-ENV-1
+pub struct WorldView { pub kind: ViewKind, pub instance: Option<WorldId>, pub tenant: Option<TenantId>,
+    pub campaign: Option<CampaignId>, pub effects_real: bool }
+pub struct Epistemic { pub decision_grade: bool, pub active_claim_ceiling: CeilingId,
+    pub non_decision_reasons: Vec<NonDecisionReason>, pub weakest_class: EvidenceClass, pub weakest_color: Color,
+    pub states: Vec<KnowledgeState>, pub uu: Vec<UuKind>, pub calibration: Vec<CalibKind>,
+    pub families: Vec<FamilyKind>, pub absence: Vec<AbsenceClass>, pub provenance: DataLaneProvenance }
+pub enum UuKind { RefClass, CatchAll, FlipMargin, NotDecisionRelevant }
 pub enum CalibKind { Calibrated, Uncalibrated, Miscalibrated, HindcastOnly, NotCalibratable }
@@ -1097,10 +1105,9 @@
 pub enum NonDecisionReason { WorldNotReal, EmptyData, StateNotUsable, UuMissing, ClassTooWeak,
-    CalibrationInadmissible, AboveCeiling, Unsealed /* P4 KILL-GYM-SEAL label */ }   // one per failure
-pub struct NextAction { cmd: CommandRef, why: String, requires: Requires, destructive: bool,
-    requires_input: Vec<InputNeed> }          // requires: None | Human | Mandate
+    CalibrationInadmissible, AboveCeiling, Unsealed /* P4 KILL-GYM-SEAL */ }
+pub struct NextAction { pub cmd: CommandRef, pub why: String, pub requires: Requires, pub destructive: bool,
+    pub requires_input: Vec<InputNeed> }
 ```
 
-A `registries/refusals.toml` row holds `code`, `name`, `exit`, `retryable`, `retry_after_s`, `owner` (section),
-`fix_cmd` template and `docs`; a `Refusal` takes its exit and retry fields from it (INV-ENV-3).
-
+`registries/refusals.toml` rows hold `code`, `name`, `exit`, `retryable`, `retry_after_s`, `owner`, `fix_cmd`
+template and `docs` (INV-ENV-3).
 **Computed fields.** No envelope field comes from a caller or an adapter. `effects_real` is true only for `Real` with
```

### C12. Fix ADR-GUARD-04 label-only rejection and expand short ADR rejections/Whys (§11.3, §12.3) (`+164 B`)

**Priority:** 12 (ADR justification sweep — `VALIDATION_PROBE_R3 §6.2–§6.3` & §9 row 13; `R3_RULES §1.3`).
Fixes `ADR-GUARD-04`'s label-only rejection (`superseded spellings; X6:42`) by stating why the current spelling won ("they name a document rather than the act of conformance or inventory disclosure, risking confusion with input records"), and expands the five other P2 ADRs flagged by `probe3 §6.3` (`ADR-GUARD-01`, `ADR-GUARD-02`, `ADR-GUARD-05`, `ADR-LEDGER-02`, `ADR-LEDGER-03`) so all 36/36 P2 ADRs carry multi-reason *Why* paragraphs and substantive rejection reasons.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1037,27 +1037,26 @@
 - **ADR-GUARD-01. Refusals are typed values from one registry.** `registries/refusals.toml` generates robot-docs,
-  Appendix I and CLI tables; GATE-REG-01 compares them both ways. Why: agents branch on codes and run `fix_cmd`, so a
-  code must mean one thing everywhere. Mining's plan, registry and catalogue agreed in 4 of 25 cases until a CI check
-  existed (E072); one generating registry checked both ways makes drift a build failure. Rejected: errors as strings
-  (no machine remedy; E025).
-- **ADR-GUARD-02. Part II's codes are 101–122, 157–159, 201–249 and 490–499.** In use: 101–111, 113–122, 210–240 and
-  490–492. Other parts hold 123–129 (P3C), 130–156 (P3A), 160–199
-  (P3B) and 250–299 (P5B). Why: one owner per code, so no condition carries two (spine
-  §S10), and fixed blocks let parts allocate without coordinating and show the owner in the number. Rejected: one
-  global sequence (concurrent edits collide).
-- **ADR-GUARD-03. Knowledge states are results; exits 0, 4 and 9 never overlap.** Exit 0 is a complete result, an
-  empty list (`total: 0`, `empty_hint`) or an `unknown`, `not_observable` or `indeterminate` claim included (`refusal:
-  null`, `decision_grade: false`). Exit 4 is a usable partial or fallback result (`data`, a refusal whose registry
-  exit is 4, `fallbacks_active`). Exit 3 is a contract demanding more (`--require decision-grade`); exit 9 only an
-  unknown external outcome. Why: agents branch on the exit code alone; an honest unknown sent as a refusal would be
-  retried or escalated although complete, and a partial result sent as exit 0 would be acted on as whole. Rejected:
-  refusals for unknown states (an honest unknown is an answer).
-- **ADR-GUARD-04. Six flags, one spelling, frozen** (X6:75; P01:207–208; INV-P6). Why: consumers match keys exactly,
-  so a renamed or added flag silently breaks them, and a flag that could ever be true would make the system a party to
-  a claim only a regulator, certifier, verifier or professional may make. Rejected: `certification_claim`,
-  `disclosure_claim` (superseded spellings; X6:42); an `appraisal_opinion` flag (pending OPEN-ENV-1, while G-NOCLAIM-1
-  bans appraisal wording).
-- **ADR-GUARD-05. The envelope carries an epistemic summary of `data`** (§11.4), with P5B §33.7's six data-lane
-  `provenance` fields, whose meanings P5B owns. Why: an agent must find an `Assertion` or a Sim input without parsing
-  every claim, and the summary is the fold of the NL rules over `data` (INV-ENV-2), so it never reads better than its
-  contents. Rejected: per-claim inspection only (agents skip it).
+  Appendix I and CLI tables; GATE-REG-01 checks both ways. Why: agents branch on codes and run `fix_cmd`, so a code
+  must mean one thing everywhere. Mining's plan, registry and catalogue agreed in 4/25 cases before CI (E072); one
+  generating registry checked both ways makes drift a build failure. Rejected: untyped error strings (no stable
+  machine code or typed `fix_cmd` for agents to branch on; E025).
+- **ADR-GUARD-02. Part II codes are 101–122, 157–159, 201–249, 490–499** (live: 101–111, 113–122, 210–240,
+  490–492; others: 123–129 P3C, 130–156 P3A, 160–199 P3B, 250–299 P5B). Why: one owner per code prevents one
+  condition carrying two codes (spine §S10). Fixed blocks let parts allocate independently and make ownership
+  readable from the number. Rejected: one shared global sequence (concurrent part edits collide and hide the owner).
+- **ADR-GUARD-03. Knowledge states are results; exits 0, 4 and 9 never overlap.** Exit 0 covers complete results,
+  empty lists (`total: 0`, `empty_hint`) and `unknown`/`not_observable`/`indeterminate` claims (`refusal: null`,
+  `decision_grade: false`); exit 4 partial/fallback results; exit 3 contract refusals (`--require decision-grade`);
+  exit 9 unknown external outcomes. Why: agents branch on exit code alone. Sending an honest unknown as a refusal
+  triggers useless retries or escalation, and sending a partial result as exit 0 lets callers act on it as whole.
+  Rejected: refusals for unknown states (an honest unknown is a valid answer, not an error).
+- **ADR-GUARD-04. Six flags, one spelling, frozen** (X6:75; INV-P6). Why: consumers match keys exactly, so renaming
+  or adding a flag breaks downstream checks silently. Any flag that could ever be true would make the system a party
+  to determinations only a regulator, certifier, verifier or licensed professional may make. Rejected:
+  `certification_claim` and `disclosure_claim` (they name a document rather than the act of conformance or
+  inventory disclosure, risking confusion with input records); an `appraisal_opinion` flag (held for OPEN-ENV-1
+  while G-NOCLAIM-1 bans appraisal wording).
+- **ADR-GUARD-05. The envelope carries an epistemic summary of `data`** (§11.4), including P5B §33.7's six
+  `provenance` fields. Why: agents must spot an `Assertion`, stale datum or Sim input without walking every nested
+  claim. Computing the summary as the NL fold over `data` (INV-ENV-2) guarantees it never overstates its payload.
+  Rejected: per-claim inspection only (agents skip nested fields under token pressure and act on weak claims).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1211,13 +1211,14 @@
   chain).
-- **ADR-LEDGER-02. BLAKE3 inside, SHA-256 at the edge.** BLAKE3 (lifted `fs-blake3`) addresses claims, CAS objects,
-  certificates and forecasts, each format in its own `derive_key` domain (its FMT id); SHA-256 identifies fetched
-  external bytes (snapshots, terms pages, witness tokens). Why: each format hashes in its own domain, so two formats'
-  digests are apart by construction, and BLAKE3 is fast enough to address every claim and chunk; publishers and
-  witnesses give SHA-256, so fetched bytes keep a digest others can check. Rejected: SHA-256 inside (slower, no keyed
-  domains).
-- **ADR-LEDGER-03. Formats are hand-written, little-endian and versioned in our crates.** Readers accept N and N−1; a
-  migration is a journaled rewrite with golden fixtures and a fuzz target per decoder. No persisted type comes from
-  asupersync, FrankenSim, fsqlite or FA (B1 P-4); serde appears only in FMT-ENV-1 (mining:5942). Why: persisted bytes
-  are what digests, certificates and witness receipts commit to, so a dependency upgrade must never change them.
-  Rejected: serde-derived storage (the format would follow a dependency's version and derive output).
+- **ADR-LEDGER-02. BLAKE3 inside, SHA-256 at the edge.** BLAKE3 (lifted `fs-blake3`) addresses claims, CAS,
+  certificates and forecasts in per-format `derive_key` domains; SHA-256 identifies external fetched bytes. Why:
+  keyed format domains keep different record types' digests disjoint by construction, and BLAKE3 hashes chunks at
+  memory speed. External publishers and witnesses publish SHA-256, so keeping SHA-256 at the edge preserves
+  third-party verifiability. Rejected: SHA-256 internally (slower on 4 MiB CAS chunks and lacks standard keyed
+  domain separation).
+- **ADR-LEDGER-03. Hand-written little-endian versioned formats in our crates.** Readers accept N and N−1;
+  migrations are journaled rewrites with goldens and per-decoder fuzz targets; no persisted type comes from
+  asupersync, FrankenSim, fsqlite or FA (B1 P-4), and serde appears only in FMT-ENV-1. Why: digests, certificates
+  and witness receipts commit to exact persisted bytes, so a dependency upgrade or derive-macro change must never
+  alter encodings. Hand-written little-endian codecs keep N/N−1 compatibility auditable in one file. Rejected:
+  serde-derived storage (wire bytes drift silently across dependency upgrades and derive attributes).
 - **ADR-LEDGER-04. Sealed truth has its own cell and process.** `CELL-GYM` lives under the `fforest-sealer` OS user
```

### C13. Net-zero cut pass A (§7): trim restated Decisions served/FACTs, duplicated prose examples, and Does-not-claim (`-2515 B`)

**Priority:** 13 (Net-zero cut pass A, §7 — `R4_RULES §2`, `R3_RULES §1.4`).
Pays for C06's additions by tightening pure duplication and lineage restatements in §7.1, §7.4 prose (removing prose restatements of `KnowledgeState` variants now in Rust, duplicated Contract/Counterfactual bullets already in the family table, and verbose examples), and §7.6's restated `Does not claim` clause. Preserves 100% of IDs, refusal codes, KATs (`70 t`, `50 t`, `0.6%`, `5%`, `3/38`), and rules.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -10,14 +10,7 @@
 
-- **Owns.** The `Claim`, the only way a number crosses a module boundary, an envelope or a report (INV-P2; E019),
-  with evidence classes, knowledge states, calibration flags, measurand families, absence classes A0–A4, UU terms,
-  reference classes, unknown knowns and the no-laundering rules. Home: `fforest-claim` (`claim`, `measurand`,
-  `absence`, `uu`, `guards`).
-- **Decisions served.** Every DecisionCard (§26), gym receipt (§27), forecast (§10) and report. It settles what
-  judgement gets wrong under pressure: a 30-year yield is never shown as calibrated (NL-4); "no IDS polygon"
-  outside the survey extent is A0, `not_observable` (E270); a credit count is a Contract quantity under a rule
-  edition; LEV is a Counterfactual and never observed (C014/C064/C065).
-- FACT: mining specifies the Claim, 8 evidence classes, 9 knowledge states, NL-1…NL-8 and three UU forms (E018,
-  E020–E023; `fmine-claim`, 10,738 non-blank lines, B1:451). The Decision Contract's second loss item is numbers
-  laundered from assumed to measured (MOR_CASE.md:47).
-
+- **Owns.** `Claim` (the sole cross-boundary number carrier; INV-P2, E019), evidence classes, knowledge states,
+  calibration flags, measurand families, A0–A4 absence, UU terms, reference classes, unknown knowns and NL-1…14.
+  Home: `fforest-claim` (`claim`, `measurand`, `absence`, `uu`, `guards`).
+- **Decisions served.** Every DecisionCard (§26), gym receipt (§27), forecast (§10) and report; blocks laundering
+  assumed figures into measured ones (MOR_CASE.md:47; mining `fmine-claim` lineage E018, E020–E023).
 ### 7.2 Verdicts on method

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -119,30 +119,22 @@
 
-**Evidence classes** (E020), with the NL-2 order Measured > Derived > ModelledCalibrated > {ModelledUncalibrated,
-Transferred, Elicited} > Assumed > Assertion (two different braced classes meet at `ModelledUncalibrated`).
-Examples: `Measured`, a plot tally in a passing check cruise or a scale ticket; `Derived`, a design-based stand total
-from those plots, capped by any card's class (a fitted taper card typically gives `ModelledCalibrated`; NL-13);
-`ModelledCalibrated`, a growth member inside its validity box at a horizon with resolved remeasurements;
-`ModelledUncalibrated`, growth beyond it; `Elicited`, a forester's stored and scored prior; `Transferred{aoa}`,
-TreeMap tree lists or LANDFIRE fuels; `Assumed`, a stipulated carry cost; `Assertion`, agent output, an LLM
-extraction from a data-room PDF or a seller's cruise summary.
+**Evidence classes** (E020; NL-2 order): `Measured` (check-cruised tally, scale ticket) > `Derived` (design-based
+stand total, capped by cards via NL-13) > `ModelledCalibrated` (in-box growth at resolved horizon) >
+{`ModelledUncalibrated` (beyond horizon), `Transferred{aoa}` (TreeMap, LANDFIRE), `Elicited` (scored prior)} >
+`Assumed` (stipulated carry) > `Assertion` (agent/LLM extraction, seller summary); distinct braced classes meet at
+`ModelledUncalibrated`.
 
-**Colour** (NL-1; `Color`, §8.4): Verified > Validated > Estimated, and composition never ranks above the weaker
-operand. Verified with Verified stays Verified over the transform's certified enclosure; any Validated operand
-gives Validated on the intersection of the regimes (Estimated, unbounded, if it is empty); any Estimated operand
-gives Estimated. `Validated` comes only from §10.7 step 5.
+**Colour** (NL-1; `Color`, §8.4): `Verified` > `Validated` > `Estimated`, never above the weaker operand.
+`Verified`×`Verified` keeps `Verified` over the certified enclosure; any `Validated` operand yields `Validated` on
+the regime intersection (`Estimated`, unbounded, if empty); any `Estimated` yields `Estimated`. `Validated` comes
+only from §10.7 step 5.
 
-**Knowledge states** (E021): `known`, `estimated`, `unknown`, `conflicted`, `stale`, `not_observable`, `redacted`,
-`indeterminate`, `not_applicable`. `not_observable` covers A0/A1 cells and fuzzed plots below the query support
-(E253); `redacted` covers publisher-suppressed cells (6 of 15 LDAF pine cells in 2026 Q1; X4:23) and MNPI;
-`stale` covers a cruise past its window, a superseded `LandbaseId`, an A2 negative past decay and a revised source
-(C055/C056); `conflicted` means two claims on one measurand, support and time (cruise, harvester head and scale, say)
-break the conflict law; `indeterminate` means a decision's sign depends on an unresolved band (B2:408). Where the
-state is not `known` or `estimated`, renderers show the state instead of a number (G-EXEC).
+**Knowledge states** (§7.4 `KnowledgeState`): `NotObservable` (A0/A1, sub-support fuzzed plots, E253), `Redacted`
+(suppressed cells e.g. 6/15 LDAF 2026 Q1 pine cells X4:23, MNPI), `Stale` (expired cruise, superseded `LandbaseId`,
+decayed A2, revised source C055/C056), `Conflicted` (same measurand/support/time breaks conflict law),
+`Indeterminate` (decision sign straddles unresolved band). Non-`Known`/`Estimated` states render as state (G-EXEC).
 
-**Conflict law.** Claims a and b conflict when |a − b| > h_a + h_b, h being each 95% half-width; the sum holds under
-any dependence, and √(h_a² + h_b²) replaces it only when their error models are registered independent. An
-`Assertion` counts h = 0, and Exact and Contract quantities conflict on any difference after declared rounding. A
-conflict opens 215, and §17's hop bound is this law per hop. KAT: a 1,000 t lot at ±3% and ±4% conflicts beyond
-70 t (50 t if independent); an honest independent pair falsely conflicts in 0.6% of cases under the sum and 5%
-under the root sum of squares (DERIVATION; `python3 -I planning/repro/p2_r3_integration_checks.py`).
+**Conflict law.** Claims a, b conflict when |a − b| > h_a + h_b (95% half-widths; √(h_a² + h_b²) only if error
+models are registered independent). `Assertion` has h = 0; Exact/Contract conflict on any post-rounding difference.
+Conflict opens 215 (§17's hop bound). KAT: 1,000 t at ±3% and ±4% conflicts > 70 t (50 t independent); false
+conflict 0.6% sum, 5% RSS (`p2_r3_integration_checks.py`).
 
@@ -152,39 +144,30 @@
 |---|---|---|---|
-| World | Stocks, growth, mortality, realized prices and costs, burned area | `Measured` | Registered forecasts |
-| Contract | Log-rule board feet, credits, buffer, AAC, SMZ width, depletion, tax | Weakest input | Determination |
+| World | Stocks, growth, mortality, realized prices/costs, burned area | `Measured` | Registered forecasts |
+| Contract | Log-rule BF, credits, buffer, AAC, SMZ width, depletion, tax | Weakest input | Determination only |
 | Counterfactual | LEV, policy regret, additionality, true leakage | `Derived` (sealed) | `NotCalibratable` |
 
-- A Contract renderer is Exact, but the claim's class and calibration are its weakest input's (X6 E-02): a credit
-  built on a modelled 100-year baseline is at best `Assumed`. Forecasting a rule body's determination (credits
-  issued, AAC set) calibrates the forecaster of the determination, never the determination as a world fact.
-- A Counterfactual has a value only in a sealed world, as a paired common-random-number branch with `support =
-  SealedWorld{family, draw}`. In `Real` it is `Refused(CounterfactualNotObservable)` (P3C FFOREST-REF-401, §22) or
-  `Assumed`/`Elicited` with a `FlipMargin`.
+Contract renderers are Exact, but class/calibration equal weakest input (X6 E-02; forecasting a determination
+calibrates the forecaster, not a world fact). Counterfactuals exist only on `SealedWorld{family, draw}` CRN
+branches; in `Real`, `Refused(CounterfactualNotObservable)` (P3C FFOREST-REF-401, §22) or `Assumed`/`Elicited` +
+`FlipMargin`.
 
-**Absence classes** (mining:1151–1159; B6:399):
+**Absence classes** (B6:399; P3C §21.5 uses same A0–A4 and q_min = 0.5 default):
 
-| Class | Enters the likelihood as | State | Forestry example |
+| Class | Enters likelihood as | State | Example |
 |---|---|---|---|
-| A0 Not looked | Nothing | `not_observable` | Stand outside the 2025 IDS survey extent (E270) |
-| A1 Insensitive | Nothing; hazard logged | `not_observable` | Aerial survey for a root disease |
-| A2 Sensitive, nothing found | 1 − q·g(t) if present, else 1 | `estimated` | Last season's ground beetle survey |
-| A3 Sub-threshold | Positive point, bounded mark | `known` | Trap count below the outbreak threshold |
-| A4 Unrecorded effort | Manski bounds | `unknown` | "Cruised in 2019" in a data room, with no plots |
+| A0 Not looked | Nothing | `NotObservable` | Outside 2025 IDS extent (E270) |
+| A1 Insensitive | Nothing; hazard logged | `NotObservable` | Aerial survey for root disease |
+| A2 Sensitive, none found | 1 − q·g(t) if present, else 1 | `Estimated` | Last-season ground beetle survey |
+| A3 Sub-threshold | Positive point, bounded mark | `Known` | Trap count below outbreak bar |
+| A4 Unrecorded effort | Manski bounds | `Unknown` | "Cruised 2019" with no plots |
 
-An A2 negative needs the survey's registered detection probability q for the agent to reach q_min = 0.5 (DESIGN
-default; a survey card may raise it); below it the negative is A1. It enters as the likelihood of finding nothing,
-1 − q·g(t) if present and 1 if absent, g being the survey's `DecayLaw` weight (§8.4): 1 at `observed`, 0 once the
-negative is A1 (NL-11); the default is `StepAfterSeasons(1)` on the site's `GrowthCalendar` (OPEN-CLAIM-1). KAT:
-q = 0.8 and prior 0.3 give a posterior of 3/38 (DERIVATION; `planning/repro/p2_r3_integration_checks.py`).
+A2 needs registered detection q ≥ q_min = 0.5 (DESIGN default; else A1); g(t) is `DecayLaw` (§8.4, 1 at `observed`,
+0 once decayed to A1, default `StepAfterSeasons(1)` on `GrowthCalendar`, OPEN-CLAIM-1). KAT: q = 0.8, prior 0.3 →
+posterior 3/38 (`p2_r3_integration_checks.py`).
 
-**Default UU forms** (mining §9.3 pattern): CatchAll over growth families for yield; ReferenceClass where one is
-registered, else FlipMargin, for prices and disturbance; FlipMargin for rule changes, listings and Counterfactuals.
+**Default UU forms:** `CatchAll` (yield); `RefClass` if registered else `FlipMargin` (prices, disturbance);
+`FlipMargin` (rules, listings, Counterfactuals). **Layered stack:** L0 measurement error (§14, §24) · L1 per-member
+tempered Bayes (η ≤ 1 fitted) · L2 stacking + floored catch-all h₀ · L3 visible `Correction` claims (scored apart)
+· L4 UU · L5 monitors (§10.6) · L6 state/colour (§11) · L7 decisions (§26); no two adaptive layers write one
+parameter. **Unknown knowns:** registered assets intersecting support/validity minus provenance, ranked by EVOI/cost.
 
-**Layered stack** (mining §9.2): L0 measurement with error models (§14, §24) · L1 each family member's tempered
-Bayes (η ≤ 1, fitted, never hand-set) · L2 stacking plus a catch-all h₀ with a floor · L3 visible `Correction`
-claims, raw and corrected scored apart · L4 the UU term · L5 anytime-valid monitors (§10.6) · L6 projection to
-state and colour (§11) · L7 decisions (§26). No two adaptive layers write the same parameter.
-
-**Unknown knowns** (mining §9.4): registered assets intersecting a claim's support and validity, minus its
-provenance, ranked by EVOI of ingest over cost; typically an unscanned data-room cruise (an A4 cell).
-

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -254,5 +254,4 @@
   Owner: §10 and §14. Deadline: M1. Fail-closed default: no ε form is admissible; FlipMargin only.
-- **Does not claim** that `Calibrated` transfers across lanes, regions or horizons (NL-4), that a Contract number
-  is a world fact, that a Counterfactual is observable, that `not_observable` means absent, or that a signature
-  makes a quantity better known (NL-3).
+- **Does not claim** cross-lane/horizon calibration (NL-4), Contract as world fact, Counterfactual observability,
+  `NotObservable` as absence, or signature class lift (NL-3).
```

### C14. Net-zero cut pass B (§8–§9): trim restated FACTs, ADR restatements, and duplicated support prose (`-2642 B`)

**Priority:** 14 (Net-zero cut pass B, §8–§9 — `R4_RULES §2`, `R3_RULES §1.4`).
Pays for C07/C09's Rust type additions by trimming restated `Decisions served`/ADR-duplicated `FACT` bullets in §8.1 and §9.1, condensing §8.4/§8.5 prose that repeated ADR-UNIT/MONEY/TIME without losing any KAT (`4.8%/7.4%/12.3%`, `1¢`, `L = 138,506,112,000,000,000`, `17,617/L`, `ForestTime::MAX`, `11.42%`), and compacting §9.4's repeated prose above the change-of-support table while keeping every rule and refusal code verbatim.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -262,12 +262,8 @@
 
-- **Owns.** Quantities with dimension and basis, conversion cards, log-rule renderers, money and its bases,
+- **Owns.** Quantities with dimension and basis, conversion cards, log-rule renderers, money and bases,
   discount-rate claims, `ForestTime`, temporal stamps, calendars and vintages. Home: `fforest-core` (`units`,
-  `money`, `time`); cards and renderers live in `fforest-growth::cards` until `fforest-cards` unlocks at M2.
-- **Decisions served.** Every price, volume, recovery, haul and cash figure in the gym, the registry and the FA
-  bridge. A wrong basis gives a believable number wrong by a few percent, the size of the signals sought (a
-  HYPOTHESIS in mining:5625–5632).
-- FACT: "Do not apply universal conversions where none are valid" (E191, owner); log scales "are estimates of
-  potential board-foot output, not physical volume identities" (E217). LDAF reports $/MBF Doyle and $/cord, TTPT
-  $/ton (X4:126). matdb's loblolly pack gives green-to-ovendry shrinkage of 4.8% radial, 7.4% tangential and 12.3%
-  volumetric, uncertainty `unstated` (`frankensim/data/matdb/seed-v1/pine-loblolly-fpl-gtr282/properties.tsv`).
+  `money`, `time`); cards/renderers in `fforest-growth::cards` until `fforest-cards` unlocks at M2.
+- **Decisions served.** Every price, volume, recovery, haul and cash figure in gym, registry and FA bridge. FACT:
+  LDAF reports $/MBF Doyle and $/cord, TTPT $/ton (X4:126); matdb loblolly green-to-ovendry shrinkage is 4.8%
+  radial, 7.4% tangential, 12.3% volumetric, uncertainty `unstated` (`pine-loblolly-fpl-gtr282/properties.tsv`).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -396,6 +396,5 @@
 
-- **Laws in types.** `GreenTons + OvenDryTons` does not compile. Given a lot moisture claim, one green ton at 50%
-  wet-basis moisture is 0.5 ovendry tons by algebra (`deep-research-result-chatgpt.md:376`). Per-acre intensive
-  quantities combine only through area weights (§9.4). A rate unit such as USD per green short ton is a `MeasUnit`
-  over a `BasisSet`; P5B's `unit_basis` names one.
+- **Laws in types.** `GreenTons + OvenDryTons` fails compilation; 1 green ton at 50% wet-basis MC = 0.5 ovendry
+  tons by algebra; intensive per-acre values combine only by area weights (§9.4); P5B's `unit_basis` names a
+  `MeasUnit` + `BasisSet`.
 - **Cards.** `map(claim, card)` refuses outside the card's validity box (210) and yields class ≤ min(input, card)

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -406,17 +406,11 @@
   no single factor exists. Renderer known answers come from a pinned published table (OPEN-UNIT-1).
-- **Imports and rounding.** Untyped numbers enter only through a dialect row (§33) declaring unit, basis, support,
-  zone and, for board feet, the rule; otherwise the column is `UNREGISTERED`, viewable and never combinable (107).
-  Engine f64 values reaching the ledger, money or a Contract output become `ExactQty` through one logged `Rounding`
-  with a declared rule (121); no rule is a default. `RoundingRule` mirrors FA's law ids one to one
-  (`franken_accounting/registries/rounding_laws.toml:10–53`). Money posted to FA takes its conversion law's rule
-  (`HalfEven` in all 8 rows of `conversion_laws.toml`); a tax pack's rule edition declares its own (§25); a bound
-  rounds outward, `lo` by `Floor` and `hi` by `Ceiling` (§16 dual bounds). Intermediates stay exact; a posting
-  rounds its total once and allocates legs by largest remainder of absolute fractional parts, ties by leg id (KAT:
-  two 0.5¢ legs post 1¢, not HalfEven's 0 + 0). A mandated line rounding is its own site with a recorded residual.
-  A value beyond FA's scale refuses with 111 MoneyOutOfRange.
-- **Money.** Addition checks unit and basis; rebasing needs a dated `FxClaim`, deflator or tax claim. After-tax
-  amounts are Contract outputs of the tax pack (§25). `DatedCash` discounts to the rate's `valuation_at`:
-  integer-year annual compounding replays exactly in rationals (X3:145); continuous exp(−ρt) uses `det::exp`
-  (BitwisePortable). Deflator and FX series are OPEN-MONEY-1. FA receives money-only legs with memo quantities;
-  volumes and tCO₂e stay in the forestry subledger (E077, E081).
+- **Imports, rounding and money.** Untyped columns enter via a §33 dialect declaring unit, basis, support, zone
+  and rule, else stay `UNREGISTERED` (viewable, 107 on combine). Engine f64 → `ExactQty` takes one logged
+  `Rounding` (121; no default; ids mirror FA `registries/rounding_laws.toml:10–53`). FA postings take conversion-law rules
+  (`HalfEven` across all 8 rows of `conversion_laws.toml`); tax packs declare theirs (§25); bounds round outward
+  (`lo` Floor, `hi` Ceiling). Intermediates stay exact; postings round total once and allocate legs by largest
+  absolute fractional remainder, ties by leg id (KAT: two 0.5¢ legs → 1¢, not 0 + 0); overflow refuses 111. Money
+  addition checks unit/basis; rebasing uses `FxClaim`, deflator or tax claim (§25). `DatedCash` discounts to
+  `valuation_at` (rational for integer-year annual, `det::exp` BitwisePortable for continuous; OPEN-MONEY-1). FA
+  takes money-only legs; volumes/tCO₂e stay in forestry subledger (E077, E081).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -443,14 +443,9 @@
 
-- **Bounds (DESIGN).** An
-  uncertain, coarse or sub-µs time is a `TimeBounds` widened outward; precedence holds only when earlier.hi <
-  later.lo (INV-FCST-1).
-- **Day counts.** A `YearFraction` denominator divides L = lcm(360, 365, 366) × 86,400,000,000 =
-  138,506,112,000,000,000, 133 times below u64::MAX, so Act/360, Act/365, Act/366, Act/Act splits and whole-day
-  30/360 counts sum without widening it; over L any i64 span's numerator is below 2⁶⁴ × 4,453 ≈ 8.2 × 10²².
-- **KATs (GATE-TIME-01).** `ForestTime::MAX` renders as 294247-01-10T04:00:54.775807Z and MAX + 1 µs is an error;
-  1 µs at Act/360 + 2 × 1 µs at Act/365 + 1 µs at Act/366 = 17,617/L in lowest terms, the worst case.
-- **Query modes.** `as_of_decision(t, anchor)` keeps a record only if `available.hi ≤ t` and it lies at or below the
-  anchor (mining INV-016); `for_period([t₀, t₁), anchor)` groups by `valid` as known at the anchor;
-  `as_published(source, vintage)` returns exactly what a release contained (§10). Leap seconds are not represented.
-  Source lags (§10.4) schedule work and never fill `available` (X1 A6).
+- **Bounds, day counts and query modes.** Coarse/sub-µs times widen outward into `TimeBounds`; precedence needs
+  `earlier.hi < later.lo` (INV-FCST-1). `YearFraction` denominators divide L = lcm(360,365,366) × 86,400,000,000 =
+  138,506,112,000,000,000 (u64::MAX / 133), so Act/360, Act/365, Act/366, Act/Act and whole-day 30/360 sum without
+  widening (i64 span num < 8.2×10²²). KATs (GATE-TIME-01): `ForestTime::MAX` = 294247-01-10T04:00:54.775807Z (MAX+1
+  errors); 1 µs Act/360 + 2 µs Act/365 + 1 µs Act/366 = 17,617/L. Modes: `as_of_decision(t, anchor)` (`available.hi
+  ≤ t` at/below anchor; mining INV-016); `for_period([t₀,t₁), anchor)` (by `valid`); `as_published(source, vintage)`. No leap
+  seconds; §10.4 lags schedule work, never fill `available` (X1 A6).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -508,4 +508,3 @@
   per-currency reporting only (115, 116 otherwise).
-- **Does not claim** that any cord, ton, cubic or board-foot conversion is universal, that board feet measure wood,
-  or that a publication's stated date is its availability time unless the availability was observed.
+- **Does not claim** universal volume/weight conversions, board feet as wood volume, or stated date as `available`.
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -515,12 +515,7 @@
 
-- **Owns.** Support semantics: which spatial and temporal unit a claim is about, which aggregations are lawful, and
-  how claims refer to the sealed Landbase. The compilation (grid, polygons, coverage, terrain, network, amendments)
-  is §13's. Home: `fforest-claim::claim` over `fforest-landbase` identifiers.
-- **Decisions served.** Stand-to-ownership roll-ups, SMZ areas in harvest units, plot-to-stand estimates, cell
-  fuels for hazard draws, FIA-based calibration and the unit of independent resolution in §10.
-- FACT (B1:320, DERIVATION): centre-in rasterization at 30 m gives a p95 SMZ area error of 11.42%; exact cm²
-  coverage removes it. FACT (E253): public FIA coordinates are perturbed (most within 0.5 mile, some up to 1 mile)
-  and up to ~20% of private-land plots are swapped within a county; (E254) expansion factors depend on the
-  evaluation, so raw tree rows are never summed across evaluations. FACT (B3:414): stands in one wood-basket world
-  share one price path and hazard field and are not independent replicates.
+- **Owns.** Spatial/temporal support semantics, lawful aggregations and sealed-Landbase refs (§13 compiles the
+  Landbase). Home: `fforest-claim::claim` over `fforest-landbase` ids.
+- **Decisions served.** Roll-ups, SMZ areas, plot-to-stand estimates, cell fuels, FIA calibration and §10 clusters.
+  FACT (B1:320): 30 m centre-in rasterization gives 11.42% p95 SMZ error, removed by cm² coverage; FIA coordinates
+  are perturbed ≤ 1 mi, ~20% private plots county-swapped (E253), and expansion factors bind one evaluation (E254).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -566,23 +566,18 @@
 
-- **No sub-km location in a claim (7 U.S.C. 2276 via P5B INV-DATA-2).** A `FuzzedPoint` carries only coarse support
-  (INV-SUP-3), so no main-closure consumer, agent included, can read a plot's 30 m cell; the public coordinate and
-  any `PLT_CN` join stay in the ingest closure (§33), and a sub-radius join is unrepresentable, not just refused.
+- **Fuzzed FIA and coverage algebra** (7 U.S.C. 2276, P5B INV-DATA-2). `FuzzedPoint` carries `CoarseSupport` only
+  (INV-SUP-3), keeping `PLT_CN`/coordinates inside ingest (§33). Coverage uses §13's integer cm² atoms (P3A
+  INV-LB-1): roll-ups prove disjointness/completeness or merge via common atoms (else 102); area fractions never
+  split extensive observations without a rule (100 t in 1 ha of 2 ha ≠ 50 t/ha). External-oracle Landbases yield
+  `Transferred` geometry claims.
 
-| From → to | Lawful when | Result class |
+| From → to | Lawful when | Result |
 |---|---|---|
-| Units → their union | Disjoint atoms, same time and basis; extensive sum, intensive declared weights | ≤ inputs |
-| Stand → cells | A registered `DisaggregationRule` that conserves the aggregate (OPEN-SUP-1) | ≤ min(input, rule) |
-| Plots → stand | A design- or model-based estimator with its variance | `Derived`; model-based ≤ model (NL-13) |
-| A `FuzzedPoint` below its coarse support | Never | 120 |
-| An FIA plot matched to imagery, lidar, a pixel or a parcel | Never | P5B 252 (exit 7), never also 120 |
-| FIA tree rows summed across evaluations, or queried without an EVALID | Never | P5B 257, never also 102 |
-| Per-stand quantiles → ownership quantile | Never; joint draws on r only | §21 (FFOREST-REF-123) |
-| Landbase A → Landbase B | An amendment map proving support and measurand unchanged, else re-estimate | ≤ inputs |
+| Units → union | Disjoint atoms, same time/basis; extensive sum, intensive weights | ≤ inputs |
+| Stand → cells | Registered conserving `DisaggregationRule` (OPEN-SUP-1) | meet(input, rule) |
+| Plots → stand | Design- or model-based estimator with variance | `Derived`; model ≤ model (NL-13) |
+| `FuzzedPoint` < coarse | Never | 120 |
+| FIA plot ↔ imagery/lidar/pixel/parcel | Never | P5B 252 (exit 7), never 120 |
+| FIA trees across EVALIDs / no EVALID | Never | P5B 257, never 102 |
+| Stand quantiles → ownership quantile | Never; joint draws on r only | §21 (FFOREST-REF-123) |
+| Landbase A → B | Amendment map proving unchanged support/measurand, else re-estimate | ≤ inputs |
 
-**Coverage algebra as claims see it.** Coverage is §13's integer cm² atoms (P3A INV-LB-1). A roll-up proves its
-parts disjoint and
-complete, or lists the gaps, at one time; overlapping parts aggregate through common atoms or refuse with 102. An
-area fraction never splits an extensive observation without an allocation rule: 100 t in one hectare of a 2 ha
-stand is not 50 t per hectare. While the Landbase comes from the external oracle lane, every geometry-derived
-claim is `Transferred`.
-

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -620,4 +620,3 @@
   Fail-closed default: refuse; cells carry the stand claim by reference only.
-- **Does not claim** that GIS area equals legal area, that a disaggregated cell value was observed, or that fuzzed
-  FIA plots locate anything below their radius.
+- **Does not claim** GIS = legal area, disaggregated cells as observed, or FIA location below fuzz radius.
```

### C15. Net-zero cut pass C (§10): trim restated FACTs, table-duplicated FIA/power prose, and repeated refusal/honesty text (`-3622 B`)

**Priority:** 15 (Net-zero cut pass C, §10 — `R4_RULES §2`, `R3_RULES §1.4`).
Pays for C01/C02/C05/C10's structural and type additions by trimming restated `FACT`s in §10.1, collapsing §10.4–§10.5 prose that echoed table rows and ADR-FCST-03/-04, and tightening §10.6–§10.9 prose restatements while keeping every lane count, KAT (`0.0280/0.0230`, `0.119`, `n_eff ≥ 34`), refusal code (`221–239`, `256`, `258`, `270`), alias, bet, kill, and OPEN default intact.

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -627,13 +627,8 @@
 
-- **Owns.** Registration of resolvable forecasts before their outcomes exist (INV-P4), resolution from pinned
-  snapshots, proper scores, anytime-valid monitors, author-segmented calibration records, lane power accounting,
-  the UU → KU investigation automaton, and the honesty loop that keeps or prunes gym misspecification classes.
-  Homes: `fforest-ledger::forecast_registry`; `fforest-verify` (`scores`, `monitors`, `forecast`).
-- **Decisions served.** Whether any real-world skill or calibration claim may be made, by whom and in which lane;
-  whether an action class has the record earned autonomy requires (§28); whether a gym class stays (§27).
-- FACT (E027, E028): mining registers distribution, scoring rule, resolution source, horizon, segment and author
-  before the outcome; its monthly coverage monitor takes a median 26 months to alarm when 80% coverage slips to
-  about 58%. FACT (E087–E089): "anytime-valid or fixed-n, never both" (gym α spending: P4 §27.1). FACT (X1 A6): "A
-  known TTPT outcome is
-  historical even if the test is written before reading it."
+- **Owns.** Register-before-resolve forecasts (INV-P4), snapshot resolutions, proper scores, anytime-valid
+  monitors, author-segmented calibration, lane power, UU → KU investigations and the honesty loop. Homes:
+  `fforest-ledger::forecast_registry`; `fforest-verify` (`scores`, `monitors`, `forecast`).
+- **Decisions served.** Real-world skill/calibration eligibility, earned-autonomy evidence (§28), gym class pruning
+  (§27). FACT (E028): monthly coverage alarms take median 26 mo for 80% → 58% slip; known history is never
+  prospective (X1 A6).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -732,15 +732,7 @@
 
-- **FIA counts** (C052, C057): Georgia forested plots, strict rule, 2015–2024: none by 12 months in 7 of 10 years
-  (at most 519); 374–1,660 by 24; AL 304–1,065, SC 311–759, VA 414–1,253 by 24 every year. Georgia has ~960
-  forested plots per INVYR; availability-rule plots resolve 7–14 months after registration.
-- **Auction counts** (C062): BCTS ≈ 177 licences + 13 no-bid a year (133 and 10 in April–December 2025), WA DNR
-  ≈ 100 sales; 30% of BCTS licences drew one bidder.
-- **Not resolvable in program time:** 30-year yield and catastrophe frequency (C061, C10). **Never resolvable
-  observationally:** LEV or rotation value and carbon additionality (Counterfactual).
-- **FIA caveats.** State GRM estimates are moving windows (Georgia 2025 spans time-2 2016–2025; P02:137), so a true
-  5% change in the new panel moves the estimate by about 5%/k, about 1.0% at k ≈ 5 (C054); persistence is hard to
-  beat and a "win" mostly measures sampling noise (C053/C054). Plot panels test projection skill on unpublished
-  remeasurements, not 30-year yield (C057).
-- **Revisions** are logged as restated (P5B 270), never re-scored (ADR-FCST-03). PPI and HOUST forecast 1 and 3
-  releases ahead.
+- **Counts & caveats.** FIA strict forested plots by 24 mo (C052, C057): GA 374–1,660 (~960/INVYR; 0 by 12 mo in
+  7/10 yr, ≤ 519), AL 304–1,065, SC 311–759, VA 414–1,253; availability plots resolve 7–14 mo. Auctions (C062):
+  BCTS ~177 licences + 13 no-bid/yr (30% single-bidder), WA DNR ~100/yr. Unresolvable in 24 mo: 30-yr yield,
+  catastrophe frequency (C061); never observable: LEV, additionality. State GRM moving windows dilute a 5% shift to
+  ~1% at k ≈ 5 (C053/C054). Revisions log as restated (P5B 270; ADR-FCST-03); PPI/HOUST target 1 & 3 releases ahead.
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -763,6 +763,4 @@
 
-Under equicorrelation a lane's n_eff is periods × m/(1 + (m − 1)ρ), planning arithmetic only (ADR-FCST-04).
-TTPT stays a monitor, and its 80% → 58% alarm reaches 80% power only if cross-product ρ ≤ about 0.1 (C059, C099).
-A statewide FIA shock with ICC 0.01–0.05 gives a design effect of 10–50 and n_eff of 20–90 per state-year (C057,
-C066), so FIA gates pool states.
+Planning arithmetic only (ADR-FCST-04): n_eff = periods·m/(1+(m−1)ρ). TTPT's 80%→58% alarm reaches 80% power only
+if ρ ≤ ~0.1 (C059/C099); FIA state shocks (ICC 0.01–0.05) give deff 10–50 (n_eff 20–90/state-yr), so gates pool states.
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -806,13 +806,8 @@
 
-- **Scores.** CRPS (for races ÷ the registered outcome-support width, so s = 1 covers every d, at a large s/SD;
-  GATE-FCST-03) for bids, stumpage and growth, with PIT histograms and 50/80/95%
-  coverage; interval score for quantile bands; Brier for events, the exact log score as a diagnostic only (a floor
-  is improper: at p = 0.005 and floor 0.01 the truth loses 0.0280 nats, a report of 0 only 0.0230). Cohorts are
-  frozen at registration; overdue and missing outcomes are shown with best and worst bounds.
-- **Auction lots** (C062): Brier over the frozen statuses (`AwardPriced`, `AwardUnpriced`, `NoAward`, and
-  `Withdrawn` only where the estimand has it) plus w × 1{AwardPriced} × CRPS of price ÷ the published upset or
-  appraisal (`norm`; w = 1 by default). Each term is proper, so the sum is. An award at the upset is an award; WA
-  DNR's appraisal is a predictor unless the resolver shows it is a reserve [U]. A withdrawal outside the statuses is
-  `Void`, kept in the cohort table with its rate shown. KATs separate award at upset, no award, withdrawal and an
-  unpublished result.
+- **Scores.** CRPS (races ÷ registered support width, so s = 1 covers every d at large s/SD; GATE-FCST-03), PIT
+  histograms and 50/80/95% coverage; interval score; Brier; exact log score diagnostic-only (floor 0.01 at p =
+  0.005 penalizes truth 0.0280 vs report 0 at 0.0230 nats). Frozen cohorts report overdue/missing with best/worst
+  bounds. **Auction lots** (C062): Brier over frozen `StatusSet` + w·1{AwardPriced}·CRPS(price ÷ `PriceNorm`, w = 1
+  default; proper sum). Award at upset is an award; WA DNR appraisal is predictor unless resolver confirms reserve
+  [U]; out-of-set withdrawal is `Void` (kept in cohort). KATs cover award-at-upset, no-award, withdrawal, unpublished.
 - **Monitors** come from the lifted `fs-eproc` crate (X2 A-15), each updated once per block (ADR-FCST-04):

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -853,5 +853,4 @@
   restarts a monitor, never the author's record.
-- **Resolution inputs** come only from mirrored snapshots in the ingest closure (§33), which the agent account cannot
-  write; an agent may request a resolution run, never supply an outcome. A World outcome needs a source with
-  `is_observation == true`; a modelled prior refuses with P5B's FFOREST-REF-256 (G-DATA-OBS).
+- **Resolution inputs** come solely from mirrored ingest snapshots (§33; agent account cannot write; non-obs World
+  input refuses P5B FFOREST-REF-256, G-DATA-OBS).
 
@@ -859,5 +858,4 @@
 
-1. **Register** from week 2 on every §10.4 lane the data lane mirrors, with baselines and witnessing, first through
-   a bootstrap registrar outside every Cargo graph (a hash-chained file anchored daily to the M0 witness), imported
-   later only where the witness time precedes availability.
+1. **Register** from week 2 on every mirrored §10.4 lane (baselines + witness; M0 bootstrap hash-chained file
+   outside Cargo graphs, imported later only where witness precedes availability).
 2. **Resolve and score** under each record's `OutcomeVintageRule` (ADR-FCST-03), per author and segment, one

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -868,12 +868,9 @@
    a first block has λ = 0, so `log_e` = 0; a re-run on the same snapshots gives a byte-identical receipt digest.
-3. **Feed the gym.** A member that loses on a powered lane loses weight, w_j ∝ w_j⁰ · exp(−Σ_b S_j,b) over its
-   settled range-normalized scores (η = 1, DESIGN; KAT: 0.05 worse a block for 40 blocks takes ½ to 0.119), never
-   to zero; a class is removed only under ADR-FCST-06. Until then claims read "robust across family F at digest d"
-   (B3:68).
-4. **Feed authority.** A class's resolved, calibrated record is required evidence for earned autonomy (§28).
-5. **Promote colour.** Resolved, in-band forecasts in one region and lane earn a regime-bound
-   `Validated{regime, dataset}` colour there, the only route to it (IW #4; NL-4).
+3. **Feed the gym.** Losing members decay w_j ∝ w_j⁰·exp(−Σ_b S_j,b) over range-normalized scores (η = 1; KAT:
+   0.05 worse × 40 blocks takes 0.5 → 0.119), never to zero; exclusion follows ADR-FCST-06 (until then: "robust
+   across family F at digest d").
+4. **Feed authority** (§28 earned autonomy) and **5. Promote colour** (sole route to regime-bound `Validated`, NL-4).
 
-Real-world skill claims have one wording: "registered forecasts of X in lane L beat baseline B by Δ with e-value E
-over b blocks (n resolutions)" (C014/C064/C065). Anything else is refused (FFOREST-REF-226).
+Real-world skill wording is fixed: "registered forecasts of X in lane L beat baseline B by Δ with e-value E over b
+updates (n resolutions)" (C065); any other wording refuses FFOREST-REF-226.
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -902,10 +902,7 @@
 
-Also: 223 ForecastAmendmentForbidden (exit 6; register a new forecast); 224 BaselineMissing (`--baseline
-persistence|seasonal|reference:<id>`); 225 UnanchoredForGate (scored, gate-ineligible); 229 PooledAuthors (add
-`--author`); 231 ScoreOutsideLossSpan (declare a covering span before resolution); 232 HandEnteredCalibration; 237
-NonExchangeableStrata (register exchangeable strata); 239 PointForecast (a point or zero-width `dist`; register a
-distribution). 221 tells the agent to register now, since past outputs stay `Uncalibrated`; 226 shows the block count,
-n_req and the projected date. An unpinned or conflicting first-publication snapshot raises P5B's 258 or 270 (exit 6;
-remedy in §33.6). 227 is retired
-into 258.
+Also (exit 3 unless noted): 223 ForecastAmendmentForbidden (exit 6); 224 BaselineMissing (`--baseline
+persistence|seasonal|reference:<id>`); 225 UnanchoredForGate; 229 PooledAuthors (`--author`); 231
+ScoreOutsideLossSpan; 232 HandEnteredCalibration; 237 NonExchangeableStrata; 239 PointForecast. Unpinned/conflicting
+snapshots use P5B 258/270 (exit 6; 227 retired into 258). 221 tells agent to register now; 226 shows count, n_req
+and projected date.
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -982,17 +982,10 @@
   < 0.10. P(pass) is 0.998 at the suite's 3%, 0.947 at 3.5% and 0.042 at 5%.
-- **Aliases.** GATE-GYM-RESTORE-01 and GATE-GYM-NULL-01 (P4 §27.20, which supplies worlds and sealer campaign)
-  are these gates: one run, one record, known-answer claims (§35.1). A pass licenses no real-world calibration
-  wording (§10.7).
-- **GATE-LIVE-01 content (M2–M4; ID registered in Part I).** Per lane: roster and block counts, missingness, n, ρ̂,
-  n_req, MDE and threshold crossings, published with the producing command; an audit finds 0 claims beyond their
-  lane's power.
-- **BET-FCST-1 (M3).** The BCTS + WA DNR auction lane passes GATE-FCST-03 at α_1 for δ = 0.2. Falsifier:
-  GATE-FCST-03 fails. The bet is on the lane, not a stream.
-- **KILL-FCST-1 (M4; BET-4 falsifier).** No lane passes: real-world reporting becomes
-  descriptive scores and e-process paths, every real-world claim stays `Uncalibrated`, and gym claims stay "skill in
-  world family W".
-- **KILL-FCST-2 (end of M0).** If WA DNR and BCTS pre-sale information is too thin to forecast bids (DESIGN: under
-  half of either agency's last 100 archived pre-sale packages give cruise volume by species or grade;
-  IDEA_WIZARD_30_5_15.md:403), the auction lane forecasts bids conditional on the published appraisal, or closes;
-  FIA panels then become the only candidate skill lane.
+- **Aliases.** GATE-GYM-RESTORE-01 and GATE-GYM-NULL-01 (P4 §27.20) alias GATE-CAL-01/02 (one run, one record;
+  no real-world calibration wording). **GATE-LIVE-01 content (M2–M4; Part I id):** per-lane roster/unit counts,
+  missingness, n, ρ̂, n_req, MDE, crossings + command; 0 claims beyond lane power.
+- **BET-FCST-1 (M3).** BCTS + WA DNR passes GATE-FCST-03 at α_1, δ = 0.2 (falsifier: gate fails).
+- **KILL-FCST-1 (M4; BET-4 falsifier).** No lane passes → descriptive scores/e-paths only; real claims stay
+  `Uncalibrated`; gym claims stay "skill in world family W".
+- **KILL-FCST-2 (M0 end).** If < 50 of either WA DNR's or BCTS's last 100 archived pre-sale packages carry cruise
+  volume by species/grade → condition auction bids on appraisal, or close lane (FIA becomes sole candidate).
 - **KILL-CAL-1.** If more than 83 of GATE-CAL-02's 2,000 null worlds alarm when replayed through one real lane's

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1003,15 +1003,10 @@
   a non-Sim registration without a conclusive receipt is gate-ineligible (225).
-- **OPEN-FCST-2** Registered δ prior range and SD[d] per lane. Owner: §10 lane owner. M1. Default: no skill claim;
-  SD[d], the archive's d tails and its ρ upper limit are first estimated on archived WA DNR and BCTS sales,
-  spending no prospective resolution (C066).
-- **OPEN-FCST-3** Source parameters: TTPT products and per-average counts; whether WA DNR and BCTS pre-sale
-  documents carry cruise detail. Owner: §33 (with §19). M0. Default: 5 products and ρ = 0.8; KILL-FCST-2's
-  fallback. FIA lags are closed (C052): median 17.7 months after the last INVYR in Louisiana, 29.4 in Texas.
-- **OPEN-FCST-4** A Southern sale-level public lane: published bids of USFS sales in East Texas and Louisiana
-  (Sabine, Angelina, Davy Crockett, Kisatchie) and Mississippi 16th-section sealed bids [U]. Owner: §33. M0 week 6.
-  Default: none, so the wedge is Gulf South while the only lane powered within 24 months is PNW/BC auctions, which
-  say nothing about Southern private stumpage (C062). A lane near 100 resolutions a year joins as a segment.
-- **Does not claim** that auction-lane skill transfers South (OPEN-FCST-4), real-world management skill (real data
-  score the forecasts that drive decisions, not the decisions), calibration of 30-year yield, catastrophe
-  frequency, LEV or additionality, or that a hindcast, however carefully split, is register-before-resolve evidence.
+- **OPEN-FCST-2** Registered δ prior and SD[d] per lane (§10 owner, M1; default: no skill claim; archive-estimated
+  without spending prospective resolutions, C066).
+- **OPEN-FCST-3** TTPT products/counts and auction pre-sale cruise detail (§33/§19, M0; default: 5 products, ρ =
+  0.8, KILL-FCST-2 fallback; FIA lags closed C052: median LA 17.7 mo, TX 29.4 mo).
+- **OPEN-FCST-4** Southern public sale lane: USFS East TX/LA & MS 16th-section sealed bids [U] (§33, M0 wk 6;
+  default: none; PNW/BC auctions do not transfer South, C062; ~100/yr lane joins as a segment).
+- **Does not claim** auction-to-South transfer, real-world management skill, 30-yr yield/catastrophe/LEV/carbon
+  calibration, or hindcast as prospective evidence.
```

### C16. Net-zero cut pass D (§11–§12): cite Spine §S10 exits, tighten G-NOCLAIM-1 & §12.4/§12.5 duplications (`-3569 B`)

**Priority:** 16 (Net-zero cut pass D, §11–§12 — `R4_RULES §2`, `R3_RULES §1.4`).
Pays for C03/C08/C11/C12's additions by replacing §11.4's verbatim copy of Spine §S10 exit-code meanings with a citation while keeping Part II's exact exit map and `110` rule, tightening `G-NOCLAIM-1` and §11.5 bullets without dropping a single banned word, exempt category, or allowlist table, and removing §12.1's restated lift `FACT`s (owned by P5A §31.7) and §12.4's duplicated provenance-DAG description (owned by §7.4).

```diff
--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1021,8 +1021,7 @@
 
-- **Owns.** The refusal type and registry discipline, Part II's codes, the exit-code mapping, the guard register,
-  the six hard-wired false no-claim flags and the epistemic fields of the envelope; transport, verb registry and
-  full schema are §29's. Homes: `fforest-core::refusal`, `registries/refusals.toml`, `fforest-cli::envelope`.
-- **Decisions served.** Every agent turn: what failed, why, what to run next, and what the system will never say.
-- FACT: mining's envelope carries its flags as a constant with no setter (`const FLAGS_JSON`,
-  `franken_mining/crates/fmine-cli/src/lib.rs:323`).
+- **Owns.** Refusal type/registry discipline, Part II codes, exit-code map, guard register, six false no-claim
+  flags and envelope epistemic fields (§29 owns transport, verb registry, full schema). Homes:
+  `fforest-core::refusal`, `registries/refusals.toml`, `fforest-claim::envelope_summary`, `fforest-cli::envelope`.
+- **Decisions served.** Every agent turn: what failed, why, next action, and non-claims (mining `const FLAGS_JSON`,
+  `fmine-cli/src/lib.rs:323`).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1105,34 +1105,26 @@
 
-**Computed fields.** No envelope field comes from a caller or an adapter. `effects_real` is true only for `Real` with
-separation proven (P4 §28); `freshness` is `stale` when a parent was superseded after `as_of`. `decision_grade` is
-true only when the world is Real, `data` holds at least one claim, and every claim in it is `known` or `estimated`,
-has an admissible UU term, a class above `Assumed`, a calibration flag other than `Uncalibrated`, `Miscalibrated` or
-`HindcastOnly` (`NotCalibratable` only with a `FlipMargin` term), and lies within `active_claim_ceiling`
-(`registries/claim_ceiling.toml`, P7 §40.7); `non_decision_reasons` names each failure. `fallbacks_active` lists each
-degraded mode in force (an oracle-lane Landbase, a surrogate growth model). P4 §29.6's populated example must validate
-against this type (GATE-ENV-01).
+**Computed fields.** No envelope field is caller- or adapter-set. `effects_real` holds only for `Real` with proven
+separation (§28); `freshness` is `stale` if a parent was superseded after `as_of`. `decision_grade` holds iff world
+is `Real`, `data` is non-empty, and every claim is `Known`/`Estimated`, has an admissible UU term, class > `Assumed`,
+calibration ∉ {`Uncalibrated`, `Miscalibrated`, `HindcastOnly`} (`NotCalibratable` needs `FlipMargin`), and sits
+within `active_claim_ceiling` (`registries/claim_ceiling.toml`, P7 §40.7); `non_decision_reasons` lists each
+failure. `fallbacks_active` lists active degraded modes. P4 §29.6's example validates here (GATE-ENV-01).
 
-**Exit codes** (spine §S10): 0 OK · 2 usage · 3 domain-law refusal · 4 degraded (partial result, reasons listed) · 5
-foundation I/O · 6 conflict/stale · 7 safety/authorization · 8 verification failure · 9 outcome unknown (an external
-effect may have happened; reconcile, never retry blindly). Exit 1 is never emitted. `retryable` defaults to true for
-5, and for 6 after a refresh; a row may set `retry_after_s` (a veto window). Part II codes map to exit 3 except 110
-(2), 214, 217, 223, 238 (6) and 101, 218, 219, 233, 240 (8); missing files are exit 5 (§33). A condition another part
-owns raises that part's code and exit (P5B 252, exit 7, for an FIA plot matched to imagery). 110 UsageError covers a
-parse failure, an unknown verb or flag, a missing argument and a wrong-kind id; its `fix_cmd` is the registry match at
-edit distance 1 or the verb's id-discovery command, never a mutating verb (P4 §29.7).
+**Exit codes** follow spine §S10 (0, 2–9; never 1; `retryable` defaults true on 5 and refreshed 6). Part II codes
+exit 3 except 110 (2), 214/217/223/238 (6) and 101/218/219/233/240 (8); missing files exit 5 (§33); other-part
+conditions use the owner's code/exit (e.g. P5B 252, exit 7). `110 UsageError` covers parse/verb/flag/arg/id-kind
+errors; `fix_cmd` is an edit-distance-1 registry match or id-discovery command, never mutating (P4 §29.7).
 
-| Flag (constant false) | The system never asserts | Who may, recorded in `receipts` |
+| Flag (constant false) | Never asserted | Who may (`receipts`) |
 |---|---|---|
-| `execution_authorized` | That an effect is authorized | An authority token from `fforest-authd` (§28) |
-| `regulatory_compliance_claim` | Compliance with a law, rule or permit | A regulator; a licensed professional |
-| `certification_conformance_claim` | Conformance to a certification standard | A certification body |
-| `carbon_verification_claim` | That credits are verified or issuable | A verification body; a registry |
-| `consultation_adequacy_claim` | That consultation was adequate | The Crown, the courts, the Nation |
-| `inventory_disclosure_claim` | A disclosure-grade inventory statement | Forester of record; issuer officers |
+| `execution_authorized` | Effect is authorized | `fforest-authd` token (§28) |
+| `regulatory_compliance_claim` | Law/rule/permit compliance | Regulator; licensed professional |
+| `certification_conformance_claim` | Certification conformance | Certification body |
+| `carbon_verification_claim` | Credits verified/issuable | Verification body; registry |
+| `consultation_adequacy_claim` | Adequate consultation | Crown, courts, Nation |
+| `inventory_disclosure_claim` | Disclosure-grade inventory | Forester of record; issuer officers |
 
 Every report prints: "This output makes no execution authorization, regulatory compliance, certification
-conformance, carbon verification, consultation adequacy or inventory disclosure claim."
-
-Imported text appears only under `x-fforest-untrusted` and a human signature only in
-`receipts`. Rendered shell text is display only.
+conformance, carbon verification, consultation adequacy or inventory disclosure claim." Imported text goes only
+under `x-fforest-untrusted`, signatures only in `receipts`; shell text is display-only.
 
@@ -1140,38 +1132,26 @@
 
-Part II's guards are in §7.5, §8.6, §9.5, §10.8 and §12.5; the two envelope guards are here:
+Part II guards live in §7.5, §8.6, §9.5, §10.8, §12.5; envelope guards here:
 
-- **G-NOCLAIM-1.** System-authored text never states or implies the words banned by B6's G-OBL-1 ("compliant",
-  "certified", "conformant", "verified", "additional", "consulted"; B6:458) or G-RISK-1 ("fire-safe", "low risk",
-  "resilient"; B6:446), nor "appraised value" or "fair market value". Source wording appears only as an attributed
-  `Assertion`. Refusal: FFOREST-REF-491 NoClaimWording (exit 3); §21's G-RISK-1 and §23's G-OBL-1 cite it.
-  - **Scope.** The check is lexical: listed words and phrases as whole words, case-insensitive, in
-    system-authored narrative and summary text only. System prose comes from the `[[template]]` table of
-    `registries/noclaim_allowlist.toml` (verb, template id, text digest), linted at build time and again as
-    rendered text. "Implies" is
-    enforced by review of that catalogue, not by the scanner; templates use "more" or "further" for the everyday
-    sense of "additional".
-  - **Exempt:** the six flag keys and the §11.4 disclaimer; typed schema, enum and refusal identifiers (P4's
-    `Compliant`); quoted `Untrusted<Text>` and attributed `Assertion` payloads; and
-    technical phrases in its `[[phrase]]` table (`phrase`, `technical_object`, `rationale`), each naming its
-    technical object ("digest verified", "replay matched"). An allowlisted phrase never has a stand, credit, plan or
-    person as its subject.
-- **G-ENV-1.** An envelope received from an adapter, projection or sidecar with any flag not false fails
-  verification: FFOREST-REF-233 EnvelopeFlagViolation (exit 8); the adapter's output is quarantined.
-- **492 ClaimAboveCeiling** (exit 3) is what P7's G-CEIL-1 raises when a claim or its wording exceeds the active
-  milestone's row in `registries/claim_ceiling.toml` (P7 §40.7); `fix_cmd` `fforest robot-docs ceiling` prints the
-  ceiling and the milestone that lifts it.
-- **INV-ENV-1.** The six flags are constant false in every envelope and report; no type has a setter.
-- **INV-ENV-2.** No bare number appears in `data`; the `epistemic` summary equals the fold of NL-1, NL-2 and NL-5
-  over the claims in `data` plus §11.4's computed fields, and its `provenance` object equals P5B's INV-DATA-1 join
-  over those claims' sources, with `notice_digest` present whenever `license_ceiling` is T2.
-- **INV-ENV-3.** Every refusal's exit code comes from its registry row; an unknown code is a build failure.
-- **INV-ENV-4.** In `--json`, `--ndjson` or non-TTY mode stdout carries only `FMT-ENV-1` JSON or NDJSON, refusals
-  and usage errors included; progress, alias notices and diagnostics go to stderr; stdout carries no ANSI escapes.
-- **Verbs.** `fforest robot-docs refusals|exit-codes|flags|ceiling` (generated); `fforest explain <code>`
-  (example, `fix_cmd`, `fix_hint` and raising guard). **Gates:** GATE-REG-01 (Part 0) and GATE-ENV-01 (§29).
-- **OPEN-ENV-1** A seventh flag for appraisal opinions. Owner: project owner. Deadline: M2, before §20 valuation
-  outputs ship. Fail-closed default: no flag; G-NOCLAIM-1 bans appraisal wording, and §20 prints "model value under
-  stated assumptions; not an appraisal".
-- **Does not claim** that the absence of a refusal makes a result decision-grade; the claim's own class, state,
-  calibration and UU term decide that.
+- **G-NOCLAIM-1.** System-authored narrative/summary text never states/implies B6 G-OBL-1 words ("compliant",
+  "certified", "conformant", "verified", "additional", "consulted"), G-RISK-1 ("fire-safe", "low risk",
+  "resilient"), or "appraised value"/"fair market value" (source text only as attributed `Assertion`). Refusal:
+  FFOREST-REF-491 NoClaimWording (exit 3; §21 G-RISK-1 and §23 G-OBL-1 cite it). Lexical whole-word
+  case-insensitive check over `registries/noclaim_allowlist.toml` `[[template]]` (verb, template id, digest; linted
+  at build and render; "implies" policed by template review; templates use "more"/"further"). Exempt: the six flag
+  keys and §11.4 disclaimer; typed identifiers (e.g. P4 `Compliant`); quoted `Untrusted<Text>`/`Assertion`
+  payloads; `[[phrase]]` rows (`phrase`, `technical_object`, `rationale`, e.g. "digest verified", "replay matched",
+  never targeting stands, credits, plans or persons).
+- **G-ENV-1.** Received envelope with any non-false flag → FFOREST-REF-233 EnvelopeFlagViolation (exit 8; output
+  quarantined). **492 ClaimAboveCeiling** (exit 3; P7 G-CEIL-1, `registries/claim_ceiling.toml`; `fix_cmd`
+  `fforest robot-docs ceiling`).
+- **INV-ENV-1.** Six flags constant false everywhere; no setter.
+- **INV-ENV-2.** No bare numbers in `data`; `epistemic` = NL-1/2/5 fold + §11.4 computed fields; `provenance` =
+  P5B INV-DATA-1 join (`notice_digest` required at T2).
+- **INV-ENV-3.** Every refusal exit code comes from `registries/refusals.toml`; unknown code fails build.
+- **INV-ENV-4.** `--json`/`--ndjson`/non-TTY stdout emits `FMT-ENV-1` only (no ANSI); diagnostics go to stderr.
+- **Verbs.** `fforest robot-docs refusals|exit-codes|flags|ceiling`; `fforest explain <code>`. **Gates:**
+  GATE-REG-01 (Part 0), GATE-ENV-01 (§29).
+- **OPEN-ENV-1** Seventh flag for appraisal opinions (owner, M2 before §20; default: no flag, G-NOCLAIM-1 bans
+  appraisal wording, §20 prints "model value under stated assumptions; not an appraisal").
+- **Does not claim** refusal-free output is decision-grade (claim class, state, calibration and UU decide).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1181,14 +1181,8 @@
 
-- **Owns.** The one authority mechanism (an append-only ledger in single-writer cells plus a content-addressed
-  store), persisted formats, anchors, certificates, replay, external witnessing, author principals, segmentation,
-  and the determinism class every certificate records. Homes: `fforest-ledger` (`cas`, `ledger`, `witness`,
-  `replay`, `forecast_registry`); `fforest-core` (`hash`, `det`, `rand`, `kernelctl`).
-- **Decisions served.** Whether a number can be reproduced, who said it and when, whether a forecast was frozen
-  before its outcome, and whether a gym receipt is what the sealer computed.
-- FACT (E031): mining has one authority mechanism, ledger cells plus a CAS, and every
-  database is a rebuildable projection. FACT (E039): four determinism classes, recorded on every
-  certificate; ThreadVariant is "Never certified".
-- FACT (X2 A-15): the `fs-math` det lift needs `det/extended.rs` (`fs-math/src/det.rs:24`); `fs-rand` QMC is
-  capped at `MAX_SOBOL_DIM = 10` (`fs-rand/src/qmc.rs:31`); `fs-blake3` and `fs-eproc` lift cleanly.
-
+- **Owns.** Single authority mechanism (append-only single-writer ledger cells + CAS), persisted formats, anchors,
+  certificates, replay, witnessing, author principals, segmentation and determinism classes. Homes:
+  `fforest-ledger` (`cas`, `ledger`, `witness`, `replay`, `forecast_registry`); `fforest-core` (`hash`, `det`,
+  `rand`, `kernelctl`).
+- **Decisions served.** Reproducibility, attribution, register-before-resolve proof and gym-receipt integrity
+  (mining E031, E039; lifted `fs-blake3`, `fs-math` det, `fs-rand`, `fs-eproc`, P5A §31.7).
 ### 12.2 Verdicts on method

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1285,16 +1285,9 @@
 
-- **`KernelCtl.determinism`.** A kernel picks its math path from it: `det`, `det/extended.rs` included, for
-  BitwisePortable, or ISA math only where its `registries/kernels.toml` row allows it. The certificate records the
-  same value, so `Certificate.class` is checked against what ran. A request above the kernel's row refuses with 220
-  (G-DET).
-
-- **Numerics** (mining §29). A BitwisePortable module's kernel row pins its arithmetic profile: transcendentals only
-  through `det`, FMA use, rounding mode and finite encoding (NaN and signed zero). Reductions use fixed chunks in
-  fixed order by replicate id (P5A INV-CX-3); no `HashMap` iteration feeds an output; ties break by key. A class is
-  capped by transitive dependencies; a stored per-ISA or external result is checked by digest, never recomputed
-  (mining GB-37). Work checkpoints at logical units; a cancelled output is partial and uncertified, and a resume
-  gives the same output. Sobol stops at 10 dimensions; larger designs use Philox or a direction table added by bead.
-- **Provenance DAG.** The union of the claims' bounded `ProvenanceNode`s (§7.4), walked lazily by content address
-  in `CELL-CLAIM` (`claim why|trace`): typed input edges, transforms (code rev, parameter digest, seed plan,
-  `KernelCtl`), human acts and `DocRef`s. Unknown knowns are its set difference against the asset registry (§7.4).
+- **Numerics & provenance.** `KernelCtl.determinism` selects `det` (incl. `det/extended.rs`) for BitwisePortable
+  or ISA math where `registries/kernels.toml` permits; certificate records the same class (higher request → 220,
+  G-DET). BitwisePortable rows pin transcendentals (`det`), FMA, rounding and NaN/−0 encoding; reductions run in
+  fixed replicate-id order (P5A INV-CX-3; no `HashMap` order; ties by key). Transitive deps cap class; stored
+  per-ISA/external results check by digest (mining GB-37). Cancelled work is partial/uncertified; resume is
+  identical. Sobol caps at 10 dims (P5A L-06; larger designs use Philox or beaded direction tables). Provenance DAG
+  walks §7.4 `ProvenanceNode`s lazily in `CELL-CLAIM` (`claim why|trace`).
 - **Segment commit and pinning.** Each record sits in a length-prefixed `Frame` with a CRC32C trailer (KAT: CRC32C

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1336,8 +1336,6 @@
 
-217 DanglingReference (exit 6) and 218 DigestMismatch (exit 8) are never repaired in place; 235 (exit 3) names the
-record kind; 238 WriterFenced (exit 6) names the current epoch, and the fenced writer reopens the cell, never
-retrying the batch; 220 asks for a re-run in the required class or stored outputs. Also: 214 StaleBasis (exit 6;
-recompute at a fresh anchor; names the superseded dependency), 219 ReplayDivergence (exit 8; shows the first
-diverging kernel and its class) and 240 GateRecordRejected (exit 8), which §36.1 raises for a gate record whose
-definition digest differs from its registry row, whose command did not run or that lacks its arithmetic.
+217 DanglingReference (exit 6) and 218 DigestMismatch (exit 8) are never repaired in place; 235 (exit 3) names
+record kind; 238 WriterFenced (exit 6) names current epoch (reopen, never retry); 220 asks for higher-class re-run;
+214 StaleBasis (exit 6) names superseded dep; 219 ReplayDivergence (exit 8) names first diverging kernel/class;
+240 GateRecordRejected (exit 8; §36.1 bad definition digest, unrun command or missing arithmetic).
 

--- a/planning/reviews/R4_inputs/R4_P2.md
+++ b/planning/reviews/R4_inputs/R4_P2.md
@@ -1369,4 +1369,2 @@
   Default: scalar and fixed-order; a kernel without a row cannot enter a certificate.
-- **Does not claim** that a record time proves anything in Shadow or Real without its witness receipt, that a
-  projection is authoritative, or that a replay match proves correctness: it proves reproducibility within the
-  recorded class (§35.1).
+- **Does not claim** unwitnessed Shadow/Real timestamps, projection authority, or replay = correctness (§35.1).
```

---

## 3. Full-Coverage Sweep Tables

**Coverage:** **ADRs checked 36/36; beads checked 98/98** (all 93 beads in `planning/beads/beads.tsv` citing §7–§12 in title or `done_when`, plus the 5 WP-01/02/08 exit and gate beads `BD-059`, `BD-078`, `BD-079`, `BD-089`, `BD-299`; cross-part P2-referencing beads `BD-084`, `BD-090`, `BD-105`, `BD-422`, `BD-436`, `BD-449`, `BD-527` were also verified).

### 3.1 ADR Sweep (`ADRs checked 36/36`)

All 36 ADRs in `R4_P2.md` (`ADR-CLAIM-01…07`, `ADR-UNIT-01…03`, `ADR-TIME-01…02`, `ADR-MONEY-01…02`, `ADR-SUP-01…03`, `ADR-FCST-01…07`, `ADR-GUARD-01…05`, `ADR-LEDGER-01…05`, `ADR-DET-01…02`) were audited against `R3_RULES §1.3` and `VALIDATION_PROBE_R3 §6.2–§6.3`. **30/36 pass unchanged** (`ADR-FCST-04` is also updated for technical correctness in `C02`). The **6 failing/partial ADRs** are fixed in **C12**:

| ADR | Section | Defect (`R3_RULES §1.3` / `probe3 §6`) | Fix |
|---|---|---|---|
| `ADR-GUARD-01` | §11.3 | Short 7-word rejection (`no machine remedy; E025`) | **C12:** Expand rejection to explain why untyped strings lack a stable machine code or typed `fix_cmd`. |
| `ADR-GUARD-02` | §11.3 | Short 6-word rejection (`concurrent edits collide`) & 1-sentence *Why* | **C12:** Split *Why* into 2 sentences and explain both edit collision and owner opacity in *Rejected*. |
| `ADR-GUARD-04` | §11.3 | **Partial (`probe3 §6.2`):** `certification_claim` / `disclosure_claim` rejected with history label (`superseded spellings; X6:42`) only | **C12:** Replace history label with real reason ("name a document rather than the act of conformance or disclosure") and split *Why* into 2 sentences. |
| `ADR-GUARD-05` | §11.3 | Short 6-word rejection (`agents skip it`) & 1-sentence *Why* | **C12:** Split *Why* into 2 sentences and explain that agents skip nested claims under token pressure and act on weak claims. |
| `ADR-LEDGER-02` | §12.3 | Short 6-word rejection (`slower, no keyed domains`) & 1-sentence *Why* | **C12:** Split *Why* into 2 sentences and state SHA-256 is slower on 4 MiB CAS chunks and lacks standard keyed domain separation. |
| `ADR-LEDGER-03` | §12.3 | Thin 19-word 1-sentence *Why* | **C12:** Expand *Why* to 2 sentences covering digest/witness byte commitments and single-file N/N−1 auditability. |

### 3.2 Bead Sweep (`beads checked 98/98`)

All 98 P2 beads were audited against `R3_RULES §3` and `R4_BRIEF.md` (bead text and plan gaps only; DAG edges are handled in `ANCESTRY_R4.md`). **61/98 pass** unchanged. The **37 beads with plan gaps or bead-text lag** are detailed below:

| Bead | WP | Gap kind(s) | Plan gap / bead-text lag | Fix (plan change + R4 bead refresh) |
|---|---|---|---|---|
| `BD-030` | WP-01 | `TYPE`, `INCOMPAT`, `LAG` | `ForecastId`, `WorldId`, `TenantId` (`TEN`) undefined; `NL-10` vs `G-WORLD` (114) unsettled; `done_when` puts `WorldKind` in `ids` vs §8.4 `authz` and says non-Real composes instead of 114. | **C06**, **C07**, **C08** (plus P4 C05 for `TruthCommitment`/`AnchorRef`). Refresh `BD-030` to keep `WorldKind` in `authz`, test `TEN`, and assert `114` on cross-world (`Real+Sim`) / cross-instance joins. |
| `BD-032` | WP-01 | `TYPE` | `GreenTons`, `OvenDryTons`, `Dim`/`Basis`/`Repr` undefined (`TYPES_R4`). | **C07** defines `GreenTons`, `OvenDryTons` and marker traits in §8.4. |
| `BD-035` | WP-01 | `TYPE` | `LogRule`, `RuleEditionId`, `MerchSpecId` undefined (`TYPES_R4`). | **C07** defines all three in §8.4. |
| `BD-037` | WP-01 | `TYPE` | `RecordRef`, `VintageRef`, `TimeSource`, `RecordTime` undefined (`TYPES_R4`). | **C07** defines all four in §8.5. |
| `BD-038` | WP-01 | `TYPE` | `ZoneRulesRef`, `DayOfYear`, `PeriodRule` undefined (`probe3`). | **C07** defines all three in §8.5. |
| `BD-039` | WP-01 | `TYPE` | `FaUnitRef`, `MoneyBasisId`, `PriceLevel`, `TaxBasis`, `Financing`, `Compounding`, `DayCount`, `RateSource` undefined (`TYPES_R4`/`probe3`). | **C07** defines all eight in §8.4. |
| `BD-042` | WP-01 | `TYPE` | `CardForm`, `CardSupport`, `QuantityKind` undefined (`TYPES_R4`/`probe3`). | **C07** defines all three in §8.4 (also unblocking P5A `BD-449`). |
| `BD-043` | WP-01 | `TYPE`, `LAG` | `TemporalSupport`, `ExtBy`, `WeightKind`, `DisaggregationRule` undefined; `INV-SUP-3` cited P3A back (`R4_RULES §3 #16`). | **C09** defines all four types and makes `INV-SUP-3` the unidirectional fuzz home. |
| `BD-044` | WP-01 | `TYPE` | `EpistemicStatus`, `IntervalKind`, `NotCalibReason`, `ProvenanceNode` undefined (`TYPES_R4`/`probe3`). | **C06** defines all four in §7.4. |
| `BD-045` | WP-01 | `TYPE` | `KnowledgeState`, `Authority` undefined in Rust (`TYPES_R4`/`probe3`). | **C06** defines both in §7.4. |
| `BD-047` | WP-01 | `TYPE` | `AbsenceClass` defined only in prose table, not Rust (`TYPES_R4`, P3C handoff). | **C06** defines `pub enum AbsenceClass { A0, A1, A2, A3, A4 }` in §7.4. |
| `BD-049` | WP-01 | `INCOMPAT`, `LAG` | `map(claim, card)` signature absent; `≤ min(input, card)` ambiguous on NL-2 partial order; "typed-in factor" and validity edge format unnamed (`probe3`). | **C07** pins `fn map(&Claim, &ConversionCard) -> Result<Claim, Refusal>`, exact `meet`, typed-in factor `109`, and `domain.<axis>` `210`. Refresh `BD-049` `done_when` to test `meet` and `domain.<axis>`. |
| `BD-050` | WP-01 | `TYPE` | `RealizationSpaceId` undefined in Rust (`TYPES_R4`). | **C08** defines `pub struct RealizationSpaceId(pub Digest32);` in §12.4. |
| `BD-051` | WP-01 | `INCOMPAT` | `G-WORLD` vs `NL-10` join semantics on `Real+Sim` unsettled. | **C06** pins the join table (`Real+Sim` → `114`). |
| `BD-052` | WP-01 | `LAYER`, `TYPE`, `LAG` | Crate home for `Epistemic`/`NoClaimFlags` unstated; `CeilingId` and 13 §11.4 types undefined; no `AboveCeiling` (492) fixture (`probe3`). | **C11** homes summary types in `fforest-claim::envelope_summary` and defines `CeilingId` + §11.4 types. Refresh `BD-052` to add `AboveCeiling` fixture once Lead adds a `claim_ceiling.toml` / `G-CEIL-1` bead (§4). |
| `BD-060` | WP-02 | `TYPE`, `DW` | `RecordKind` undefined in Rust; trailing bare `unit tests pass` boilerplate. | **C08** defines `RecordKind`. Refresh `BD-060` to drop bare `unit tests pass`. |
| `BD-061` | WP-02 | `TYPE`, `INCOMPAT`, `LAG` | **Partly (`probe3`):** `FMT-CAS-1` grammar absent on named interface bead; uses `scripts/e2e/cas.sh` instead of `e2e/`. | **C03** specifies full byte-exact `FMT-CAS-1` grammar + 4 BLAKE3 goldens. Refresh `BD-061` to cite the 4 goldens and standardize `e2e/cas.sh`. |
| `BD-065` | WP-02 | `LAG` | `done_when` contradicts itself: says both "six-field SegmentKey" and "seven §10.6 fields" (`probe3`). | Refresh `BD-065` to remove the stale "six-field" sentence and keep seven §10.6 fields (`correction` included). |
| `BD-066` | WP-02 | `TYPE`, `DW` | `DeterminismClass` undefined in Rust; trailing bare `unit tests pass`. | **C08** defines 4-variant `DeterminismClass`. Refresh `BD-066` to drop bare `unit tests pass`. |
| `BD-067` | WP-02 | `LAG` | Uses `scripts/e2e/replay.sh` instead of standardized `e2e/` root. | Refresh `BD-067` to `e2e/replay.sh`. |
| `BD-068` | WP-02 | `TYPE`, `DW` | `WitnessKind` undefined in Rust; trailing bare `unit tests pass`. | **C08** defines `WitnessKind`. Refresh `BD-068` to assert specific tampered-token refusal `218`/`225` and drop bare `unit tests pass`. |
| `BD-070` | WP-02 | `LAG` | Uses `scripts/e2e/ledger.sh` instead of standardized `e2e/` root. | Refresh `BD-070` to `e2e/ledger.sh`. |
| `BD-078` | WP-02 | `LAG` | Says "every reserve, commit and publish boundary" vs §12.6 "CAS, frame, head and acknowledgement boundary" and omits 218 final-frame corruption & GC-during-commit checks. | Refresh `BD-078` to align crash boundaries with §12.6 and include committed-corruption `218` and GC-pinning assertions. |
| `BD-079` | WP-02 | `LAG` | Says "earliest expected availability" vs §12.6 `available.lo` and tests only one late receipt instead of §12.6's 4 planted attacks. | Refresh `BD-079` to cite `at.hi < available.lo` and all 4 §12.6 attacks (backdated git commit, witness outage, overlapping bounds, later-vintage resolution → `225`). |
| `BD-082` | WP-02 | `DW` | Trailing bare `unit and e2e tests pass` with no named script. | Refresh `BD-082` to name `e2e/sealed_replay.sh` and assert OS permission denial + `match`/`219`. |
| `BD-274` | WP-08 | `EXT`, `THR`, `INCOMPAT`, `TYPE` | `DriftMonitor` statistic/window external; `Aoa` weights/folds unstated; `Cadence → Days` implicit; `PairwiseRace` vs `up/down` mismatch; monitor types undefined (`probe3`). | **C05** & **C10** inline exact `DriftMonitor` + KAT (obs 20, `e = 111.99`), `Aoa` defaults, `Cadence → Days`, one-sided `PairwiseRace`, and Rust types. Refresh `BD-274` to key on `UpdateUnit` and add `DriftMonitor` obs-20 KAT. |
| `BD-276` | WP-08 | `TYPE`, `THR`, `INCOMPAT`, `DW`, `LAG` | Uses `Disposition` instead of `CaseDisposition` (`R4_RULES §3 #15`); `ProbeRef`/`Correction` undefined; debit target unnamed; floor hard-coded at 0.05; no e2e script named (`probe3`). | **C05** renames to `CaseDisposition`, defines `ProbeRef`/`Correction`, adds `catch_all`, and uses family floor `h_min`. Refresh `BD-276` to use `CaseDisposition`, test custom `h_min`, and name `e2e/investigate.sh`. |
| `BD-277` | WP-08 | `TYPE` | `QuestionId`, `ForecastId`, `RegistrationRule` undefined (`TYPES_R4`/`probe3`). | **C08** & **C10** define all three. |
| `BD-281` | WP-08 | `TYPE` | `SnapshotId`, `ResolutionKind` undefined (`TYPES_R4`/`probe3`). | **C08** & **C10** define both. |
| `BD-285` | WP-08 | `INCOMPAT`, `LAG` | Missing-slot KAT says `−s on up and +s on down` on one-sided race; omits `UpdateUnit`, `SlotWeights`, `PerSlot` `d̄ > 0` and disqualifying `231`. | **C01** & **C02** fix race missingness, `UpdateUnit`, `SlotWeights`, `231` disqualification, and `PerSlot` `d̄ > 0`. Refresh `BD-285` accordingly. |
| `BD-286` | WP-08 | `LAG` | Title cites `§10.7 honesty-loop steps 3–6`, but §10.7 has only 5 steps (1–5). | Refresh `BD-286` title to `steps 3–5`. |
| `BD-291` | WP-08 | `THR`, `LAG` | Mixes M0 registration audit with 7-day publication SLA (late publisher can hang M0; Lead cross-part #2). | **C04** splits registration/witness audit from 7-day SLA on targets published ≥ 7 d before cut. Refresh `BD-291` to match. |
| `BD-296` | WP-08 | `TYPE`, `THR`, `INCOMPAT`, `DW` | **Partly (`probe3`):** "due plot" & "one wedge state" undefined; says "availability rule" contradicting `C052` strict rule; waits on FIA publication which can hang M1. | **C04** defines due plot, C052 state rule (`GA` default; never `TN`/`TX` alone), **strict** rule, and M1 pass on 100% pre-pub registration + dated publication addendum. Refresh `BD-296` to match. |
| `BD-401` | WP-12 | `LAG` | Calls the fixture `AgentUpload` (a rejected non-type in `ADR-CLAIM-05`, causing a `TYPES_R4` hit). | Refresh `BD-401` to name the fixture `agent_assertion_fixture` (`Assertion` with `Principal::Agent`). |
| `BD-432` | WP-13 | `INCOMPAT`, `TYPE`, `DW`, `LAG` | **Partly (`probe3`):** Update unit defined 3 ways; `SettlementReceipt` lacks `snapshots`, `slots`, `FMT-SETTLE-1`; `ScoringRule` lacks `weights`; KAT quantity unnamed. | **C02** unifies `UpdateUnit`, completes `SettlementReceipt` (`FMT-SETTLE-1`), and adds `SlotWeights`. Refresh `BD-432` to key on `UpdateUnit`, assert `FMT-SETTLE-1`, and name `d_mean = 0 then 1 (x = 0.5 then 1)` (with P5B §33.9). |
| `BD-495` | WP-15 | `THR`, `INCOMPAT`, `LAG` | Requires `n_eff ≥ n_req` vs raw `n`; unpinned null-replay horizon; `ρ ≤ 0.0068` (6q) vs `0.0064` (8q); omits `231` study disqualification & `PerSlot` `d̄ > 0`. | **C01** fixes raw `n ≥ n_req` (`396` at `ρ = 0`, `422` at `ρ = 0.0068`), pins 8q/576-sale horizon (`ρ ≤ 0.0064`), disqualifies on live `231`, requires `PerSlot` `d̄ > 0`, and shares `study_id` with M4. Refresh `BD-495`. |
| `BD-526` | WP-16 | `THR`, `LAG` | Reports `n_eff` against `n_req ≈ 546` without stating `ρ = 0` (`546`) vs `ρ = 0.0068` (`570`) raw-sale basis and shared M3/M4 `study_id`. | **C01** reconciles raw `n_req = 546` (`ρ = 0`) / `570` (`ρ = 0.0068`) and shared `study_id`. Refresh `BD-526`. |

---

## 4. Items for Other Parts

1. **`P2.md` `PART-REGISTERS` and Lead (`§2 BET-4`, `§36`, `§39.3`, `§40.5`, `App. D.5`, `App. H.2`):**
   - **Add `FMT-SETTLE-1`** to `P2.md` `PART-REGISTERS` (`C02`, Lead cross-part #1): `FMT-SETTLE-1 | SettlementReceipt: frozen UpdateUnit roster, snapshots and slot states | §10.6`.
   - **Update `P2.md` `PART-REGISTERS`:** `OPEN-FCST-1 | Alias of OPEN-AUTH-10 (§28.17) | §10.9` (so `assemble_plan.py` filters it from §39.3); update `GATE-FCST-02` (strict due-plot audit; addendum at publication) and `GATE-FCST-03` (raw sales `n ≥ n_req` at archive ρ limit, 8q/576-sale horizon, shared M3/M4 `study_id`).
   - **Align Lead `§2 BET-4`, `§36`, `§40.5` and `App. D.5` with `C01`/`C04`:** raw `n ≥ n_req` (`396` at `ρ = 0`, `422` at `ρ = 0.0068`; `546`/`570` at `s/SD = 5`), `1.5⁷ = 17.1` max 8-quarter wealth (not `1.5⁸ = 25.6`), `ρ ≤ 0.0064` (`≥ 48` quarters at `ρ̂ = 0`) for the pinned 8-quarter/576-sale horizon, `231` study disqualification, `PerSlot` `d̄ > 0`, shared M3/M4 `study_id`, and calendar-safe `GATE-FCST-01`/`02` splits.
   - **Add an owning bead for `registries/claim_ceiling.toml` and `G-CEIL-1 (492)`** (`VALIDATION_PROBE_R3 §9`), then add an `AboveCeiling` fixture to `BD-052`.
2. **P3C (`§21.5`, `§21.7`, `§22.3`, `R4_CROSS_PART_from_P3C.md`):**
   - **Correct `R4_CROSS_PART_from_P3C.md` item 3 (`DeterminismClass`):** P3C's handoff requested `DeterminismClass { Exact, DeterministicFloat, SeededStochastic }`, which contradicts P2 §12.1/§12.4 (`E039` four classes: `Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant`) and P4/P5A (`§27.4`, `§30.8`, `BD-041`, `BD-066`). P2 defines the canonical 4-variant enum (`C08`); P3C must use those 4 variants (`Exact` for `ADR-CARB-02` is unchanged).
   - **Confirmed handoffs:** P2 absorbed P3C's retired `INV-RISK-3` into `INV-CLAIM-2` (`C06`), defined `AbsenceClass { A0..A4 }` with `q_min = 0.5` (`C06`/`C13`), cross-cited P3C's S0 DTOs in §8.4 (`C07`), and defined `EvidenceRef` and `HumanAct` in §12.4 (`C08`).
3. **P3A (`§13.4–§13.5`, `§14.5`):**
   - Confirmed `TileId` added to P2 §8.4 `fforest-core::ids` (`C07`, `R3_RECONCILE`) and `INV-SUP-3` stripped of backward cites to `INV-LB-4`/`INV-GROW-8` (`C09`, `R4_RULES §3 #16`); confirm P3A `INV-LB-4` and `INV-GROW-8` cite P2 `INV-SUP-3`.
4. **P3B (`§19.13`):**
   - Align `GATE-MKT-02` with `C01`: shared `study_id` with `GATE-FCST-03` (no second α spend), raw `n_req = 546` (`ρ = 0`) / `570` (`ρ = 0.0068`) for `s/SD = 5, m_b = 2` (reconciling `540` vs `546`), and align `GATE-MKT-03` mismatch count with `ADR-FCST-06` (`8` consecutive at `λ = 1.8, K = 5`).
5. **P4 (`§27.7`, `§28.6`, `§28.17`, `§29`):**
   - Confirmed `CaseDisposition` rename in §10.6 (`C05`, `R4_RULES §3 #15`; P4 keeps `Disposition`), `OPEN-FCST-1` retired into P4 `OPEN-AUTH-10` (`C04`), `TEN` (`TenantId`) added to §12.4 (`C08`), `WorldKind` kept in `fforest-core::authz` with `WorldId`/`TenantId`/`ForecastId` in `ids` (`C07`/`C08`), and `SealKey`/`SealedTruth<T>` owned by P4 §27.7 (`BD-084`, `R4_agy_P4.md` C04).
   - Confirm `fforest forecast investigate close` (Human role; agent → `330`) and `fforest forecast lanes` are registered in §29 / `R2_VERB_MAP.tsv`.
6. **P5A (`§31.5`, `§32.5`):**
   - Confirmed `QuantityKind` defined in P2 §8.4 (`C07`, unblocking `BD-449`).
   - Confirm §31.5 layer table homes `BD-432`'s settlement driver at layer E/U (`fforest-cli::forecast_settle`) so `fforest-verify` (K) never imports S1.
   - Optional upstream ask to FrankenSim (`fs-eproc`): expose `BettingEProcess.aggressiveness` as a checked constructor argument (any registered value still clears the same null replays).
7. **P5B (`§33.4`, `§33.9`):**
   - Confirmed `RecordTime` defined in P2 §8.5 (`pub type RecordTime = TimeBounds;`, `C07`).
   - Update §33.9 (`BD-432`) to update once per P2 `UpdateUnit` (`C02`), emit `FMT-SETTLE-1`, and name `d_mean = 0 then 1 (x = 0.5 then 1)` in `campaign_two_blocks`.
8. **R4 Bead Refresh (`planning/beads/beads.tsv`):** Apply all bead-text updates in §3.2 (`BD-030`, `BD-049`, `BD-052`, `BD-060`, `BD-061`, `BD-065`, `BD-066`, `BD-067`, `BD-068`, `BD-070`, `BD-078`, `BD-079`, `BD-082`, `BD-274`, `BD-276`, `BD-285`, `BD-286`, `BD-291`, `BD-296`, `BD-401`, `BD-432`, `BD-495`, `BD-526`).
