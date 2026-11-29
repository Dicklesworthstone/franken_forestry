# Review Round 3 — Lead Chunk (`R3_lead.md`)

**Reviewer:** `agy_1` · **Date:** 2026-11-28 · **Input:** `planning/reviews/R3_inputs/R3_lead.md` (sha256 `b472bcf39f798b5d`, 2,325 lines) + `planning/beads/beads.tsv` (493 beads) + `MOR_CLAIMS.jsonl` (104 claims) + `planning/snapshots/plan_after_R2.md`.
**Verification script:** `python3 -I $BUILD_SSD/tmp/r3_lead_audit/r3_lead_verify.py` (stdlib only; every re-derived number below is marked `DERIVATION` and reproduced by that script).
**Coverage:** **ADRs checked 2/2; beads checked 55/55** (all 55 beads citing sections/IDs in `R3_lead.md`, all WP-10 wedge/exit beads, and all 5 milestone closers `BD-330`, `BD-349`, `BD-348`, `BD-499`, `BD-529`, plus full-graph checks across all 493 beads and 117 `gate_beads.tsv` entries).
**R3 Priority Applied:** `correctness > self-containment > justification > size` (`R3_RULES.md` §1). No plan, part, or bead file was edited; no file was deleted.

## Executive Assessment of the Four Heavily-Weighted Criteria

1. **Thesis honesty, owner-goal alignment, and `MOR_CLAIMS.jsonl` parity (§1.4, Appendix C).** Every one of the 104 claims in `MOR_CLAIMS.jsonl` (55 `VERIFIED`, 46 `PARTIALLY_SUPPORTED`, 2 `HYPOTHESIS`, 1 `REJECTED`) is accounted for in Appendix C with zero status errors and zero missing IDs; every §1.4 base figure matches `C033–C044` and `p01_table.out.txt` (including the unrounded Robust central `$1.20 + $2.11 + $5.25 = $8.56 ≈ $8.6/ac/yr`). However, two thesis-level defects remain: (a) `C024` (VERIFIED) requires disclosing the lead-proposed loss-function order—which places the owner's verbatim emphasis ("most productive use and money over the long term", "massive performance improvements") at the bottom—and naming every place the plan trades upside for guard strength when sending `OPEN-THESIS-1`, which §1.4 omits; and (b) the product claim (§1.4) reduces FrankenForestry to "competent operator's level, with a fraction of the overhead", underselling the biological-productivity and full-chain discovery engine while `BET-6` (`GATE-VALUE-01`) sets default delivered share `θ = 0` against a `$2.1/ac/yr` futility bar—which `C044` shows is self-defeating under Layer-2 oligopsony (C01, C05).
2. **Feasibility and falsifiability of milestones, gates, kills, and critical path (§2, §35–§41).** Four mathematical/structural defects undermine program falsifiability or schedule feasibility:
   - `GATE-VALUE-01` (§2) claims to use "P4's joint form" at `n = 82`, but `82` uses `0.80^(1/4)` (assuming 4 *independent* conditions; union-bound joint power is `0.788 < 0.80`). P4 §27.20's union-bound form requires **`n = 84`** at `J = 4` or **`n = 99`** at P4's `J = 8` strong-slate contrasts (`DERIVATION`, C01).
   - `GATE-OPEX-01` (§2) runs a 90% t-test on weekly **log ratios** (geometric mean). By Jensen's inequality (`E[X]/geom = exp(σ²/2) = 1.046` at `σ = 0.3`), when the true **arithmetic** cost ratio sits on the null boundary `0.50`, actual false-PASS probability is **`21.7%`** (not `10%`), exploding to **`32.7%`** at `σ = 0.5` and **`45.4%`** at `σ = 0.7`, while mild AR(1) autocorrelation (`ρ = 0.5`) inflates variance `2.67×` and any zero-cost week hits `log(0)` (`DERIVATION`, C02).
   - `RISK-11` (§38.2) still states `> 22.4 core-h` against `GATE-GYM-COST-01`'s `≤ 27.12 core-h` (C10); `GATE-LIVE-01`, `GATE-LIFT-01` (M2 L-07), and `GATE-SUB-02` are absent from §40 exit gates and `gate_beads.tsv` (C11); 8 kills have milestone-arming mismatches (`KILL-LEDGER-1` armed by M0 `GATE-LEDGER-01` but checked at M1; `KILL-DATA-03` missing at M2 `GATE-LEAK-01`; `KILL-GYM-5` M1 vs §27.20 M2; etc.) and 7 kills have zero beads checking them (C12); `§40.5`'s `deff ≤ 1.13` leaves near-zero clustering slack (`m = 4, ρ = 0.05` already gives `deff = 1.15`, month 18.1; `ρ = 0.10` gives month 20.4, C14).
   - `§41.2` contradicts itself 15 lines apart on cross-WP dependencies ("never on their package's exit" vs "depends on its exit bead"), and the M0 critical path sits at **28 work beads = day 84/91** (only 7 days slack) because `BD-440..442` still depend on `BD-029` (WP-00 exit) and `BD-120` depends on `BD-059` (WP-01 exit); re-routing via `BD-017` and `BD-043` cuts M0 to **23 work beads = day 69** (22 days slack, `DERIVATION`, C13).
3. **Journeys A and B (§3) verbatim compliance.** Neither journey runs verbatim as written: Journey A cites the wrong `fix_cmd` for `FFOREST-REF-313` (`plan request-ratification` vs registered `fforest plan status <plan>`), uses stale `71 loads/workday` instead of harmonized `66 loads/workday` (`§24`, `§28.1`), omits required `--class`/`--intent`/`--plan-line`/`--dry-run`→`--reserve` and `--world shadow` flags on `effect prepare`, and §3.1 assigns the agent verb `plan request-ratification` to the human ratifier (C03). Journey B omits `fforest gym policy compile` (leaving `<POL-…>` undefined), omits `async_job` polling (`fforest job status|result`), and directly contradicts `§27.10`/`FFOREST-REF-610` by showing per-condition effects and attribution on `fforest gym receipt show` before `fforest gym campaign close`; Journey D conflates `fforest data mirror` (`MirrorReceipt`) with `fforest data quarantine` (`QuarantineReport`) and omits `fforest data exchange promote` (C04).
4. **Appendix D fidelity to its uses.** Three substantive mismatches: D.1 defines terminal mark as `V_H = Σ_stands m(s_H)` at a commit-fixed spot price, directly contradicting `ADR-GYM-05`, `§27.9` (feasible ownership `ContinuationSpec`), and `KA-10`, and omits `KA-1b`'s `$160/ac` thin revenue (C07); D.9 gives only `EVPI` while claiming noisy measurements are priced against it, omitting the `EVSI` formula actually computed by `§14.7`/`GATE-GROW-VOI-01` (C08); D.10 uses `K = 6` (`64` subsets) and an **L1 summed-magnitude** interaction share while `§27.15`/`BD-417` use `k = 5` (`32` arms) and `§27.20` (`BET-GYM-4`) uses **L2 variance share**—a counterexample proves L1 (`28.6%`) fires the kill while L2 (`7.4%`) passes on the same factorial (`DERIVATION`, C08).

---

## 1. Ranked Summary Table

| Rank | ID | Target in `R3_lead.md` | Priority axis | Summary of change | Net bytes |
|---|---|---|---|---|---:|
| 1 | C01 | §2, §36 (`GATE-VALUE-01`, `BET-6`) | Correctness | Fix independence bug (`n = 82` → P4 union-bound `J = 8, n = 99` / `J = 4, n = 84`); replace self-defeating `θ = 0` default with `θ = 0.5 [A]` (`C044`) + `θ = 0, 1.0` sensitivity | +562 |
| 2 | C02 | §2, §36 (`GATE-OPEX-01`, `BET-8`) | Correctness | Replace biased weekly log-ratio 90% test (`21.7%` actual false-PASS at arith `0.50`) with unbiased 95% arithmetic-ratio t-test + burst/autocorrelation rules | +545 |
| 3 | C03 | §3.1, §3.2 (Journey A) | Correctness | Fix `313` `fix_cmd` (`plan status`), `71` → `66` loads/workday (`§28.1`), complete `effect prepare --dry-run`→`--reserve` + `--world shadow` flags, fix Owner row in §3.1 | +526 |
| 4 | C04 | §3.3 (Journey B), §3.5 (Journey D) | Correctness | Add `gym policy compile/check`, `async_job` poll, and `FFOREST-REF-610` pre-close vs post-close split in Journey B; split `data mirror` / `quarantine` / `exchange promote` in Journey D | +944 |
| 5 | C05 | §1.4 (Thesis & Value Case) | Correctness / Owner goal | Disclose lead-proposed loss order + guard/upside trade-offs (`C024`), note `C033` `$65` / `C040` `$8.56` precision, and elevate biological-productivity compounding in product claim | +1,173 |
| 6 | C06 | §0.6, §5.2 (`ADR-WEDGE-01`), §6 (`ADR-NAME-01`) | Self-containment / Justification | Add 4 reasoned rejected alternatives + `C025` trade-off to `ADR-WEDGE-01`; inline full `ADR-NAME-01` in new §6.1 (removing external `spine S1` dependency) | +2,160 |
| 7 | C07 | App. D.1 (Discounting & Terminal Mark) | Correctness / Self-containment | Align `Terminal mark` with `ADR-GYM-05`/`§27.9`/`KA-10` (`ContinuationSpec` + enclosure, not `Σ m(s_H)`); add `KA-1b` `$160/ac` input; align `×3.23` (`C070`) | +516 |
| 8 | C08 | App. D.9 (VOI), D.10 (Attribution) | Correctness | Add `EVSI` formula matching `§14.7`/`GATE-GROW-VOI-01`; reconcile D.10 `K = 6` lever waterfall vs `k = 5` role factorial and pin L2 variance share (`BET-GYM-4`) | +948 |
| 9 | C09 | App. D.2, D.5, D.8, D.11 | Correctness / Alignment | Add `2.486/√n_eff` MDE (`§33.9`), D.5 normal-mixture vs `BettingEProcess` + `deff` note, D.8 discrete RU CVaR (`§20.4`), D.11 exact `π/576` constant | +676 |
| 10 | C10 | §38.2 (`RISK-11`) | Correctness | Fix stale `22.4 core-h` threshold to `27.12 core-h` matching `GATE-GYM-COST-01` (§36, §14.8, §27.20, `BD-262`) | +1 |
| 11 | C11 | §36, §40.2, §40.4, §40.6 (Exit Gates) | Correctness / Closure | Add `GATE-SUB-02` to M0, `GATE-LIVE-01` + `GATE-LIFT-01` (L-07) to M2, `GATE-LIVE-01` to M4; clarify M1→M2 month-9 grace on `GATE-GEO-*` | +441 |
| 12 | C12 | §40.2–§40.5 (Kill-Arming Schedule) | Correctness / Closure | Move `KILL-LEDGER-1` to M0, add `KILL-DATA-03` to M2, `KILL-GYM-7` to M1, `KILL-CLAIM-1`/`UNIT-1`/`SURF-ERGO` to M3; flag `KILL-GYM-5` M1/M2 parity | +254 |
| 13 | C13 | §41.1, §41.2 (Critical Path & Cross-WP Rule) | Correctness / Feasibility | Resolve internal §41.2 cross-WP contradiction; re-route `BD-440..442 → BD-017` and `BD-120 → BD-043` to cut M0 critical path 28→23 work beads (day 84→69); explain WP cycles | +385 |
| 14 | C14 | §40.1 (`G-CEIL-1`), §40.5 (`GATE-FCST-03`) | Self-containment / Feasibility | Name registered refusal `FFOREST-REF-492 ClaimAboveCeiling` in §40.1; disclose §40.5 `deff ≤ 1.13` knife-edge (`m = 4, ρ = 0.05` → mo 18.1, `ρ = 0.10` → mo 20.4) | +319 |
| 15 | C15 | App. H.1 (Registries) | Self-containment / Probe R2 #12 | Add `registries/noclaim_allowlist.toml`, `registries/truth_families.toml`, and `registries/sod_policy.toml` (disambiguated from FA's pinned `sod_policy.toml`) | +597 |
| 16 | C16 | §39.2 (Owner Decisions) | Correctness / Consistency | Align `OPEN-AUTH-8`, split `OPEN-WOOD-1`/`OPEN-AUTH-11`/`OPEN-FIELD-2` to match §39.3 deadlines/defaults, and point `ADR-NAME-01` to §6.1 | +397 |
| 17 | C17 | §40.7 (Claim Ceiling) | Correctness | Exclude mill KAs from M1 row (`GATE-MILL-01/03` are M2), add condition gate to `fs1-value-nipf`, allow descriptive Southern stumpage from M2 (`BD-436`) | +144 |
| 18 | C18 | §36.1 (`FMT-GATE-1`/`GATEREC-1`), §41.3 (`BD-432`) | Self-containment / Probe R2 #7 | Add typed `GateDef` and `GateMeasurementRecord` structs in §36.1 (unblocking `BD-007`/`BD-270`); codify WP-08 sole scorer → WP-13 orchestrator handoff in §41.3 | +1,377 |
| 19 | C19 | §0.4, §35.2, App. H.2 & App. I (`BD-006`, `009`, `271`) | Self-containment | Define `xtask check-close-reasons` JSONL predicate + exit 8 (§0.4), `OracleCaptureRecord` (`FMT-ORACLE-1`) + `e2e/testpit.sh` (§35.2), and inline spine §S10 refusal blocks + `FMT-REFUSAL-1` (App. I) | +2,142 |

**Total changes:** 19 (limit 25) · **Total net bytes:** +14,107 B (+13.8 KB, within `R3_RULES.md` §4's +18 KB lead growth budget and §2's 1,000,000 B prose cap from 915,678 B).

---

## 2. Detailed Changes

### C01 — Fix `GATE-VALUE-01` (§2) union-bound sample-size bug and `θ = 0` self-defeating futility trap (`BET-6`)

**Rationale.**
1. **Arithmetic bug against P4 §27.20 and Appendix D.2 (`DERIVATION`, `$BUILD_SSD/tmp/r3_lead_audit/r3_lead_verify.py`).** §2 claims *"P4's joint form needs 82 pairs per condition"*. Inspection of `planning/repro/appendix_d.py:94–96` shows `82` was computed with `per = 0.8 ** 0.25 = 0.94574` (`z = 1.6049`), which silently assumes the 4 conditions are *independent*. Under P4 §27.20 and Appendix D.2's actual union-bound formula (which refuses any independence assumption: `n = ⌈((z_{1-α_1} + z_{1-0.20/J}) · SD / gap)²⌉` at `α_1 = 0.025`, `SD = 81.76 $/ac`, `annuity = 15.372451`, `gap = 2.1 × 15.372451 = 32.282 $/ac`, `SNR = 0.39484`):
   - At `n = 82`, the union-bound joint power lower bound for `J = 4` is `1 − 4(1 − 0.9469) = 0.788 < 0.80` (underpowered).
   - For `J = 4` (one contrast per condition), `z_{1-0.20/4} = 1.6449` gives **`n = 84`** (`se = 0.580 $/ac/yr`, union-bound joint power `≥ 0.806`).
   - For P4 §27.20's full strong-slate intersection-union definition (`ADR-GYM-07`: **`J = 8`** mandatory contrasts—5 superiority contrasts vs `BL-2..BL-6` in `CorrectlySpecified` plus 3 non-inferiority contrasts vs `BL-2` in the other 3 conditions—matching BET-6's text *"beats the strong slate"*), `z_{1-0.20/8} = 1.9600` gives **`n = 99`** paired worlds per condition (`se = 0.535 $/ac/yr`; PASS cut `d > 1.048 $/ac/yr`; union-bound joint power `≥ 0.804` at `$2.1/ac/yr`, `≤ 0.025` per condition at `$0`, `0.258` per condition at `$0.7`; futility cut `d < 0.765 $/ac/yr` at `α_1/4` gives `P(futility) = 1.00` at `$0`, `0.958` indep / `≤ 1.00` union at `$0.7`, `0.393` indep / `≤ 0.470` union at `$1.4`, and `0.025` at `$2.1`).
2. **Economic design trap (`C044`).** `GATE-VALUE-01` tests only logging/haul (`$0/2.1/9.2`, `C040`) and rotation (`~$0` vs Faustmann slate, `C042`) while setting default delivered share `θ = 0 [A]` (pure stumpage) and placing the futility kill at `$2.1/ac/yr` (100% of the central prior). `C044` (VERIFIED) proves that under stumpage sales cut-and-haul savings belong mostly to the buyer unless markets are perfectly competitive (`PriceTaker`), and notes that the sole verified large Southern comparator (Rayonier) runs a large delivered-sales share (`$33.4/t` sales vs `$17.57/t` stumpage). Under `θ = 0` in any Layer-2 oligopsony condition (`η > 0`), landowner capture falls well below `$2.1/ac/yr`, causing `KILL-VALUE-1` to fire with >90% probability even when the agent is genuinely optimizing. Setting FS-1's primary `GATE-VALUE-01` decision to a REIT-representative delivered share `θ = 0.5 [A]` (with `θ = 0` and `θ = 1.0` reported as sensitivity, while retaining both `θ = 0` known-answer checks) aligns `BET-6` with `C044`.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -425,18 +425,21 @@
 | BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | TX planted loblolly < 20 counties or < 200 valid pairs (OPEN-DATA-1), or TTPT > 50% suppressed in 2 consecutive issues → KILL-DATA-01: East-Texas-only, or pooled Gulf South FIA if TX FIA fails (§33.10) | GATE-WEDGE-01, M0 |
-| BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats the strong slate with one-sided lower bound > 0 | Futility, some condition's upper bound below $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-8); neither bound decisive → INDETERMINATE and one registered extension | GATE-VALUE-01, M2 |
+| BET-6 Value is measurable | In calibrated FS-1 worlds (delivered share θ = 0.5 [A], C044) with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats the strong slate (J = 8) with one-sided lower bound > 0 | Futility, some condition's upper bound below $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-8); neither bound decisive → INDETERMINATE and one registered extension | GATE-VALUE-01, M2 |
 | BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
 | BET-8 Autonomy cuts operating cost | In the FS-1 Shadow world, cost per acre-year (compute, tokens, owner and ratifier minutes) is at most half the OPEN-THESIS-2 benchmark for the same functions, with 0 authority breaches | GATE-OPEX-01's lower bound on the ratio > 1 → KILL-OPEX-1: no operating-cost claim | GATE-OPEX-01, M3 |
 
-**GATE-VALUE-01 arithmetic (DERIVATION, `planning/repro/appendix_d.py`, `r2_lead_checks.py`).** It scores logging
-and haul ($0/2.1/9.2 per ac/yr, C040) and rotation, near zero against a Faustmann-optimal slate (C042); overhead is
-BET-8's. A stumpage seller captures logging and haul value only through competition, sale format or delivered sales
-(C044), so FS-1 declares its delivered share θ (default 0 [A]). The gate decides at θ, reports θ = 0.3 and 0.6 as
-sensitivity, and first passes two θ = 0 known answers: owner headroom equals the buyer's saving under `PriceTaker`
-(stumpage = delivered price less cut-and-haul) and is 0 with one bidder at the reserve. Task `fs1-value-robust` has
-its own ledger at i = 1
-(α_1 = 0.025, one-sided); headroom is PV over 30 years at 5% real (annuity 15.372); the paired SD is 81.76 $/ac
-[A: P4's toy SD, re-measured on FS-1 worlds before the freeze]. P4's joint form needs 82 pairs per condition (SNR
-0.395 at $2.1/ac/yr; se 0.587 $/ac/yr). PASS (every condition's lower bound > 0) has P 0.80 at $2.1, ≤ 0.025 at zero
-and 0.22 per condition at $0.7; futility (some condition's upper bound at α_1/4 below $2.1) has P 1.00 at zero,
-0.91 at $0.7, 0.33 at $1.4 and 0.025 at $2.1 everywhere.
+**GATE-VALUE-01 arithmetic (DERIVATION, `r3_lead_verify.py`, to replace stale independence form in `appendix_d.py` and
+`r2_lead_checks.py`).** It scores logging and haul ($0/2.1/9.2 per ac/yr, C040) and rotation, near zero against a
+Faustmann-optimal slate (C042); overhead is BET-8's. A pure stumpage seller captures logging and haul value only
+through competition or sale format (C044), whereas Rayonier's verified sales imply a large delivered share (C044);
+setting θ = 0 would therefore fire futility by construction in oligopsony worlds. FS-1 declares its delivered share θ
+(default 0.5 [A]; owner may reset under OPEN-THESIS-1), decides at θ, reports θ = 0 and 1.0 as sensitivity, and first
+passes two θ = 0 known answers: owner headroom equals the buyer's saving under `PriceTaker` (stumpage = delivered
+price less cut-and-haul) and is 0 with one bidder at the reserve. Task `fs1-value-robust` has its own ledger at i = 1
+(α_1 = 0.025, one-sided); headroom is PV over 30 years at 5% real (annuity 15.372); the paired SD is 81.76 $/ac
+[A: P4's toy SD, re-measured on FS-1 worlds before the freeze]. Under P4 §27.20's union-bound joint form (no
+independence assumption) for J = 8 strong-slate contrasts (ADR-GYM-07; 5 superiority + 3 non-inferiority), n = 99
+pairs per condition (n = 84 if J = 4 single-comparator; SNR 0.395 at $2.1/ac/yr; se 0.535 $/ac/yr at n = 99). PASS
+(all J lower bounds > 0) has union-bound joint P ≥ 0.804 at $2.1 (per-contrast 0.976), ≤ 0.025 per contrast at zero
+and 0.258 at $0.7; futility (some condition's upper bound at α_1/4 below $2.1) has P 1.00 at zero, 0.958 (indep) at
+$0.7, 0.393 (indep) / ≤ 0.470 (union) at $1.4, and ≤ 0.025 at $2.1 everywhere.
 INDETERMINATE makes no headroom claim and gets one registered extension at i = 2, sized from the re-measured SD.
@@ -653,3 +656,3 @@
 | GATE-REG-01 | registry ↔ plan/catalogue both-direction CI check | M0 | 0.5 | — |
-| GATE-VALUE-01 | logging/haul + rotation over the slate, 82 pairs: P(pass) 0.80, P(futility) 0.025 at $2.1 (M2) | M2 | 2 | KILL-VALUE-1 |
+| GATE-VALUE-01 | logging/haul + rotation over the strong slate (θ = 0.5, J = 8), 99 pairs: union-bound P(pass) ≥ 0.804, P(futility) ≤ 0.025 at $2.1 (M2) | M2 | 2 | KILL-VALUE-1 |
 | GATE-OPEX-01 | ≥ 12 weeks Shadow cost ÷ 10-K benchmark: 90% UB ≤ 0.5, 0 breaches; P(pass) 0.996 at 0.35 (M3) | M3 | 2 | KILL-OPEX-1 |
```

---

### C02 — Replace `GATE-OPEX-01` (§2) biased weekly log-ratio 90% test with unbiased 95% arithmetic-ratio t-test + burst/autocorrelation controls (`BET-8`)

**Rationale.**
1. **Jensen's inequality / geometric-mean bias (`DERIVATION`, `$BUILD_SSD/tmp/r3_lead_audit/r3_lead_verify.py`).** An owner pays the **total (arithmetic mean)** operating cost over the year `E[C/B]`, not the geometric mean `exp(E[log(C/B)])`. For log-normal weekly ratios with `log-SD = σ`, `E[X] = exp(σ²/2) · geom`. At `σ = 0.3 [A]`, `E[X]/geom = 1.0460`: when the **true arithmetic cost ratio is `0.50`** (on the null boundary), the log-ratio 90% t-test (`t_{0.90,11} = 1.363`) passes with probability **`0.217`**—more than double its stated `0.10`! If bursty weekly costs push `σ` to `0.5` or `0.7`, the false-PASS rate at true arithmetic ratio `0.50` rises to **`0.327`** and **`0.454`**. Furthermore, any zero-cost week gives `log(0) = -∞`.
2. **Autocorrelation and seasonality.** Even moderate AR(1) weekly correlation (`ρ = 0.5`) inflates variance of a 12-week mean by **`2.67×`** (`n_eff = 4.5` weeks; at `ρ = 0.7`, `4.39×`, `n_eff = 2.7` weeks), and a bare 12-week Shadow window can omit periodic bursts (confirmation campaigns, plan re-ratifications, quarterly accounting close, annual planting/cruise planning).
3. **Weak `α = 0.10`.** Every other statistical gate in the plan uses `α = 0.05` (95% one-sided).
4. **Fix (`DERIVATION`, `r3_lead_verify.py`).** Test the **arithmetic** weekly cost ratio `r_w = cost_w / bench_w` with a one-sided **95% (`α = 0.05`, `t_{0.95,11} = 1.796`)** t-bound (zero Jensen bias, handles zero-cost weeks cleanly). At `n = 12` weeks and planning `SD = 0.15 [A]` (`SE = 0.0433`, ~30% CV at `r = 0.50`): `P(PASS: UB ≤ 0.50)` is **`0.945`** at true arithmetic ratio `0.35` and exactly **`0.050`** at `0.50`; `P(KILL: LB > 1.00)` is exactly **`0.050`** at `1.00` and **`1.000`** at `1.30`. Require the ≥ 12-week window to include prorated annual/quarterly tasks (at least one confirmation campaign, one plan-amendment cycle, and one quarterly close), and if lag-1 sample autocorrelation `ρ̂ > 0.25`, apply the Kish/Newey-West effective-`df` variance adjustment before declaring PASS.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -429,3 +429,3 @@
 | BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
-| BET-8 Autonomy cuts operating cost | In the FS-1 Shadow world, cost per acre-year (compute, tokens, owner and ratifier minutes) is at most half the OPEN-THESIS-2 benchmark for the same functions, with 0 authority breaches | GATE-OPEX-01's lower bound on the ratio > 1 → KILL-OPEX-1: no operating-cost claim | GATE-OPEX-01, M3 |
+| BET-8 Autonomy cuts operating cost | In the FS-1 Shadow world, total (arithmetic mean) cost per acre-year (compute, tokens, owner and ratifier minutes, including prorated quarterly/annual cycles) is at most half the OPEN-THESIS-2 benchmark for the same functions, with 0 authority breaches | GATE-OPEX-01's 95% lower bound on the arithmetic ratio > 1 → KILL-OPEX-1: no operating-cost claim | GATE-OPEX-01, M3 |
 
@@ -446,6 +446,11 @@
 
-**GATE-OPEX-01 arithmetic (DERIVATION, `r2_lead_checks.py`).** Weekly cost per acre-year (compute and tokens at
-invoiced prices; owner and ratifier minutes from the authority log at a registered rate, §28) over the OPEN-THESIS-2
-benchmark, for ≥ 12 weeks from M2, with one-sided 90% t-bounds on the mean log ratio (log-SD 0.3 [A]). PASS needs
-the upper bound ≤ 0.5 [A; the owner may reset it under OPEN-THESIS-1], 0 breaches and GATE-REVIEW-01 passed:
-P 0.996 at a true ratio of 0.35, 0.10 at 0.5. A lower bound > 1 fires KILL-OPEX-1: P 0.10 at 1.0, 0.95 at 1.3.
+**GATE-OPEX-01 arithmetic (DERIVATION, `r3_lead_verify.py`).** Weekly arithmetic cost ratio `r_w = cost_w / bench_w`
+(compute and tokens at invoiced prices; owner and ratifier minutes from the authority log at a registered rate, §28;
+prorating quarterly close, plan-amendment and confirmation-campaign costs over the window) over the OPEN-THESIS-2
+benchmark, for ≥ 12 weeks from M2, with one-sided 95% t-bounds on the arithmetic mean ratio (avoiding geometric-mean
+bias, which inflates false-PASS at arithmetic ratio 0.5 to 0.217 at log-SD 0.3, and handling zero-cost weeks). At
+planning SD = 0.15 [A] (SE 0.0433, t_{0.95,11} = 1.796), PASS needs upper bound ≤ 0.5 [A; owner may reset under
+OPEN-THESIS-1], 0 breaches and GATE-REVIEW-01 passed: P(pass) 0.945 at true arithmetic ratio 0.35 and 0.050 at 0.50.
+A 95% lower bound > 1.0 fires KILL-OPEX-1: P(kill) 0.050 at 1.00 and 1.000 at 1.30. If lag-1 autocorrelation ρ̂ > 0.25,
+the Newey-West variance and effective df govern PASS (never assuming i.i.d. weeks).
 
@@ -655,3 +655,3 @@
 | GATE-VALUE-01 | logging/haul + rotation over the slate, 82 pairs: P(pass) 0.80, P(futility) 0.025 at $2.1 (M2) | M2 | 2 | KILL-VALUE-1 |
-| GATE-OPEX-01 | ≥ 12 weeks Shadow cost ÷ 10-K benchmark: 90% UB ≤ 0.5, 0 breaches; P(pass) 0.996 at 0.35 (M3) | M3 | 2 | KILL-OPEX-1 |
+| GATE-OPEX-01 | ≥ 12 weeks Shadow arithmetic cost ÷ 10-K benchmark: 95% UB ≤ 0.5, 0 breaches; P(pass) 0.945 at 0.35 (M3) | M3 | 2 | KILL-OPEX-1 |
 | GATE-LIVE-01 | honesty-loop resolution count per stream | — | 2 | KILL-FCST-1 |
```

---

### C03 — Fix Journey A (§3.2) verbatim CLI flags, refusal `313` `fix_cmd`, dispatch count, and §3.1 Owner surface

**Rationale.** Checking every verb, flag, number, and refusal in §3.1 and §3.2 against `§24.6`, `§26.11`, `§28.1`, `§28.5`, `§28.7`, `§28.14`, `§28.15`, and `R2_VERB_MAP.tsv` reveals four verbatim defects:
1. **Wrong `fix_cmd` for `FFOREST-REF-313`:** §3.2 step 2 says `fix_cmd` is `fforest plan request-ratification <plan>`, but §28.14 registers `fforest plan status <plan>` (with `fix_hint` "amend, then ratify"). Requesting ratification on the *existing* plan cannot resolve an exceeded plan line; the agent must inspect status, draft an amendment, and ratify the amended plan.
2. **Stale dispatch count (`71` vs `66`) and load/effect conflation:** §3.2 step 2 says *"Dispatch (about 71 loads a workday, B7)"*, contradicting R2-harmonized `§24` and `§28.1` (`428,571 t / 16,484 loads/yr = 66 loads/workday`) and `§28.5` (`~66/workday` for delivered/pay-as-cut load destinations, while `§28.1` notes scale tickets themselves are observations, not effects).
3. **Incomplete `effect prepare` → `effect execute` sequence and missing `--world shadow`:** Per `§28.7` and `§28.15`, `fforest effect prepare` requires `--class <c> --intent <file|-> [--plan-line <ref>]` plus `--dry-run` (no lease) followed by `--reserve` (acquires lease before `effect execute --confirm <effect_digest>`), and non-Sim worlds require explicit `--world shadow` (`FFOREST-REF-308`).
4. **Reversed Owner/ratifier verb in §3.1:** `fforest plan request-ratification` is the *agent* verb (used in Journey A step 5 and §28.15); the human Owner/ratifier uses `fforest plan packet <plan-digest>`, `fforest decision inspect <id> --one-screen`, `authority ratify` (under `fforest-authd`), and `fforest world mandate show`.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -458,5 +458,5 @@
 |---|---|---|
-| Operating agent (an AI running a timberland company) | Know what needs doing, act within authority, explain itself | `fforest triage`, `next`, `decision card build`, `effect prepare`, `plan draft` |
-| Policy researcher (human or agent) | Submit a policy, get an honest verdict, understand where value came from | `fforest gym discover run`, `gym qualify`, receipts, attribution |
-| Owner / ratifier (human) | Approve plans and signature acts with a small, sufficient reading load | `plan request-ratification`, decision cards, `world mandate show` |
+| Operating agent (an AI running a timberland company) | Know what needs doing, act within authority, explain itself | `fforest triage`, `next`, `decision card build`, `effect prepare`, `plan draft`, `plan request-ratification` |
+| Policy researcher (human or agent) | Submit a policy, get an honest verdict, understand where value came from | `fforest gym discover run`, `gym policy compile`, `gym qualify`, `gym receipt show` |
+| Owner / ratifier (human) | Approve plans and signature acts with a small, sufficient reading load | `fforest plan packet`, `decision inspect --one-screen`, `authority ratify` (`fforest-authd`), `world mandate show` |
 | Analyst (acquisition, valuation, audit) | Underwrite a property or company with typed uncertainty | `fforest value …`, `value capital …` (M4), claims with evidence class |
@@ -467,21 +467,23 @@
 
-1. `fforest triage` returns the day's queue in one envelope: 9 load tickets to reconcile, a contractor delay on
-   tract T-114, a bid deadline on sale S-2027-04 in 3 days, a pine beetle report near three stands. Each item
-   carries `next_actions` with the exact command, why, and the authority it requires; `fforest next` gives the first.
-2. `fforest field import tickets.csv --dialect <dialect>` quarantines the tickets (an `ImportReport`) and
-   `fforest field reconcile --sale S-2027-01` matches them to the cruise (§24). Dispatch (about 71 loads a workday,
-   B7) needs a registered VaR estimator before a standing mandate; until then each load is an effect,
-   `fforest effect prepare` (the dry-run plan) then `fforest effect execute --confirm <effect_digest>`, released by
-   plan-line conformance (§28). A load beyond its line refuses 313 (exit 7), `fix_cmd`
-   `fforest plan request-ratification <plan>`; an `Unknown` send (exit 9) is never resent and closes by
-   `fforest effect reconcile --occurrence <id> --evidence <ref>`.
-3. For the bid, `fforest decision card build --tier quote --pricing fixed` compares contingent policies (sell now as
-   pay-as-cut, hold, delivered sale to mill B) at fixed prices under outlet shocks (quote-book pricing waits on a
-   GATE-WOOD-05 pass, D-12), and prints value, `var95` or an explicit Indeterminate with its estimator path, and
-   what would change the ranking.
-4. The beetle report enters quarantine as an assertion; `fforest claim absence <stand> --agent <pest>` reports
-   absence class A2 for neighbouring stands (surveyed, decaying) and A0 beyond the survey extent (unknown, not
-   absent).
+1. `fforest triage --world shadow` returns the day's queue in one envelope: 9 load tickets to reconcile, a contractor
+   delay on tract T-114, a bid deadline on sale S-2027-04 in 3 days, a pine beetle report near three stands. Each item
+   carries `next_actions` with the exact command, why, and the authority it requires; `fforest next --world shadow`
+   gives the first.
+2. `fforest field import tickets.csv --dialect <dialect>` quarantines the scale tickets (observations, not effects,
+   emitting an `ImportReport`) and `fforest field reconcile --sale S-2027-01` matches them to the cruise (§24).
+   Delivered/pay-as-cut load dispatch (~66 loads/workday on FS-1, §28.1/§28.5) needs a registered tail estimator
+   before a standing mandate; until then each dispatch runs `fforest effect prepare --world shadow --class <c>
+   --intent <file> --plan-line <ref> --dry-run`, then `--reserve` (acquiring the line lease, §28.7), then
+   `fforest effect execute --world shadow --confirm <effect_digest>` released by plan-line conformance (§28). A load
+   beyond its line refuses 313 (exit 7), `fix_cmd` `fforest plan status <plan>` (`fix_hint`: amend, then ratify); an
+   `Unknown` send (exit 9) is never resent (315 if retried) and closes only by
+   `fforest effect reconcile --occurrence <id> --evidence <ref>`.
+3. For the bid, `fforest decision card build --tier quote --pricing fixed` compares contingent policies (sell now as
+   pay-as-cut, hold, delivered sale to mill B) at fixed prices under outlet shocks (quote-book pricing waits on a
+   GATE-WOOD-05 pass, D-12), and prints value, `var95` or an explicit Indeterminate with its estimator path, and
+   what would change the ranking.
+4. The beetle report enters quarantine via `fforest field import` as an `Assertion`; `fforest claim absence <stand>
+   --agent <pest>` (or `fforest risk absence show --agent <pest> --unit <stand>`, §21.8) reports absence class A2 for
+   neighbouring stands (surveyed, decaying) and A0 beyond the survey extent (unknown, not absent).
 5. The agent drafts the salvage-plus-buffer-thin amendment (`fforest plan draft --from-policy <digest>`), checks it
    (`fforest plan check --plan <digest>`) and files `fforest plan request-ratification <plan>`; the human sees a
-   one-screen decision card, not the model.
+   one-screen decision card and `fforest plan packet <plan>` (capped at 4,096 B), not the model.
```

---

### C04 — Fix Journey B (§3.3) verbatim verb chain & `FFOREST-REF-610` seal contradiction, and Journey D (§3.5) verb conflation

**Rationale.**
1. **Journey B (`§3.3`) skips policy compilation and contradicts `§27.10` / `FFOREST-REF-610`:**
   - Starts with `thin_v3.pol` in `gym discover run`, then jumps to `fforest gym qualify --commit <POL-…>` without running `fforest gym policy compile thin_v3.pol` (and `fforest gym policy check <POL-…>`, `§27.19`) to produce the hashed `FMT-POLICY-1` `<POL-…>` artifact.
   - `fforest gym qualify` without `--dry-run` is an `async_job` (`§27.19`, `§29.7`; 13.56–27.12 core-h on FS-1), returning a `JobId` polled via `fforest job status|result`.
   - Most critically, Journey B says `fforest gym receipt show <REC-…>` returns *"promoted / not promoted / inconclusive / ineligible, per-condition effects with intervals, and an attribution waterfall by lever"* and then states *"Outcomes stay sealed until the campaign closes."* That directly contradicts `§27.10` (*"A receipt publishes its disposition at its release deadline (§27.7); condition detail waits for close (FFOREST-REF-610)"*) and `§27.18` `FFOREST-REF-610` (exit 6, `fix_cmd` `fforest gym campaign status <c>`). Pre-close `gym receipt show` returns disposition only; per-condition effects, intervals, and attribution release only after `fforest gym campaign close <c>` (`qual:admin`).
2. **Journey D (`§3.5`) conflates `data mirror` with `data quarantine` and omits `data exchange promote`:** Per `§33.7`, `fforest data mirror` (`admin`, `fforest-mirror`) fetches raw public bytes into CAS with `terms_sha256` and emits a `MirrorReceipt`—it does NOT parse dialects or emit a `QuarantineReport`. Parsing through `registries/dialects.toml` is `fforest data quarantine --file <p> --dialect <id> --source <id>`, followed by `fforest data license-check` and `fforest data exchange promote` (`§30.5`). Also note `la-ldaf-quarterly` is not yet pinned as a slug in Appendix E (`registries/sources.toml` owns exact slugs).

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -490,10 +490,14 @@
 
-`fforest gym discover run --task fs1-thin --policy thin_v3.pol --seeds 64 --budget B` gives fast diagnostics in
-open worlds, never decision grade. `fforest gym qualify --commit <POL-…> --campaign C --dry-run` screens the frozen
-artifact and returns n, cost at H_max and α_i with no α spent; a request its budget cannot power refuses 613 (exit 3)
-before any α is spent. Without `--dry-run` the harness draws sealed worlds across the family, pairs the policy with
-the baseline slate on common random numbers, spends α_i, and files a receipt (`fforest gym receipt show <REC-…>`):
-promoted / not promoted / inconclusive / ineligible, per-condition effects with intervals, and an attribution
-waterfall by lever. Each effect is conditional on the declared treatment-response family (§1.4). Outcomes stay
-sealed until the campaign closes.
+`fforest gym discover run --task fs1-thin --policy thin_v3.pol --seeds 64 --budget B` gives fast diagnostics in open
+worlds, never decision grade. The researcher freezes and validates the policy (`fforest gym policy compile
+thin_v3.pol` → `<POL-…>`, then `fforest gym policy check <POL-…>`). `fforest gym qualify --commit <POL-…> --campaign
+C --dry-run` screens the frozen artifact and returns n, cost at H_max and α_i with no α spent; a request its budget
+cannot power refuses 613 (exit 3) before any α is spent. Without `--dry-run`, `gym qualify` submits an `async_job`
+(polled via `fforest job status|result`, §29.5/§29.7): the sealer draws sealed worlds across the family, pairs the
+policy with the baseline slate on common random numbers, spends α_i, and publishes a receipt (`fforest gym receipt
+show <REC-…>`) at its release deadline carrying the disposition only (promoted / not promoted / inconclusive /
+ineligible); requesting per-condition detail before campaign close refuses 610 (exit 6, `fix_cmd` `fforest gym
+campaign status C`, §27.10/§27.18). Once `fforest gym campaign close C` (`qual:admin`) closes the campaign,
+`fforest gym receipt show <REC-…>` unlocks per-condition effects with intervals and the lever attribution waterfall,
+each conditional on the declared treatment-response family (§1.4).
 
@@ -508,5 +512,9 @@
 
-`fforest data mirror --source la-ldaf-quarterly` fetches into staging, records licence tier and confidentiality class,
-parses through a bounded dialect, stores CAS evidence, and emits an import report. Suppressed cells stay `Redacted`
-with their own basis; the stream is admitted as validation, not calibration, until its revision behaviour is
-characterized (§33).
+Running as `fforest-mirror`, `fforest data mirror --source <la-ldaf-id>` (the `registries/sources.toml` slug for LA
+LDAF quarterly) fetches raw public bytes into CAS, snapshots `terms_sha256`, and emits a `MirrorReceipt` (§33.7).
+Next, `fforest data quarantine --file <p> --dialect <id> --source <la-ldaf-id>` parses through a registered dialect
+in `registries/dialects.toml`, strips PII, wraps free text in `Untrusted<Text>`, and emits a zero-drop
+`QuarantineReport`; `fforest data license-check` verifies T1–T3 compliance and `fforest data exchange promote`
+(§30.5) promotes the compiled artifact to main. Suppressed `*` cells stay `Redacted` with their own basis; the stream
+is admitted as validation, not calibration, because its suppression and −28% revisions invalidate calibration (ADR-MKT-02,
+§33).
```

---

### C05 — Strengthen §1.4 thesis for the owner goal: disclose `C024` loss order, clarify `C033`/`C040` numbers, and articulate the biological-productivity compounding engine

**Rationale.**
1. **`C024` compliance.** `C024` (VERIFIED) explicitly requires: *"Synthesis must present the loss order as lead-proposed. Where a recommendation trades upside (item 7) for guard strength (items 1–2), it should say so and send one closed ratification question to the owner."* Right now §1.4 cites `OPEN-THESIS-1` in passing without stating the lead-proposed loss order or where the plan trades upside for guard strength (`MinimaxVsStatusQuo` over `WeightedFamily`, `θ = 0`, excluding uncalibrated silviculture from `GATE-VALUE-01`, killing M6 MILP at M2).
2. **Owner goal ("most productive use of forests, and the most money from them, over the long term").** Reducing the product claim to *"runs a timberland company at a competent operator's level, with a fraction of the overhead"* is honest about the floor, but leaves half of the owner's goal—*most productive use of forests*—unarticulated. Without claiming uncalibrated gains upfront, §1.4 should separate three testable tiers: (a) the **operating-cost and assurance floor** (`BET-8`), (b) **near-term measurable headroom** (`BET-6` on delivered/haul/rotation, `fs1-value-nipf` against weak family baselines, and `FS-3` mill value recovery `$3.0–8.9/supplying-ac/yr`, `C041`), and (c) the **biological-productivity compounding engine**—using `M-FIA` calibration, `GATE-GROW-CONTRAST-01`, `VoiEstimate`, and `FS-2` salvage/hazard coupling to convert the currently uncalibrated silvicultural levers (`$5.2/ac/yr` central, `$10.3/ac/yr` high) from blind assumptions into measured productivity gains as FIA/trial/tenant data arrive.
3. **Exact `C033`/`C040` arithmetic transparency.** Add `C033`'s input-envelope central (`$65/ac/yr`, `6 × $17.43 − $25 − $375/26.5 = $65.43/ac/yr`, `DERIVATION`) beside the `$60/ac/yr` judgment central, and note the unrounded Robust sum (`$5.25 + $2.11 + $1.20 = $8.56 ≈ $8.6/ac/yr`, `p01_table.out.txt`) so readers summing `C040`'s rounded `5.2 + 2.1 + 1.2 = 8.5` see zero discrepancy.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -360,4 +360,5 @@
     verified: the Q3-2026 South-wide TMS mix of 25/25/50 gives $17.43/t); carry $15–35/ac/yr [A]; reforestation
-    $300–450/ac per rotation [A]. Net cash spans about $7–134/ac/yr; the design figure of $60/ac/yr (about
-    $6.0M/yr) is a judgment central, not the input envelope.
+    $300–450/ac per rotation [A]. Net cash spans about $7–134/ac/yr (input-envelope central $65/ac/yr, C033); the
+    design figure of $60/ac/yr (about $6.0M/yr) is a judgment central, not the input envelope.
   - The one verified comparator, Rayonier Southern Timber in 2025, earned EBITDA of $74–77/ac/yr (at or above the
@@ -371,3 +372,3 @@
   |---|---|---|---|---|
-  | Robust, meaning price-independent rather than evidence-grounded (overhead and labour, logging and haul, rotation) | $2.3 | $8.6 | $29.8 | 14.3% |
+  | Robust, meaning price-independent rather than evidence-grounded (overhead/labour $5.25, logging/haul $2.11, rotation $1.20; sum $8.56 ≈ $8.6) | $2.3 | $8.6 | $29.8 | 14.3% |
   | Market-model (merchandising and destination, sale format) | $1.0 | $5.7 | $25.6 | 9.5% |
@@ -395,4 +396,8 @@
       per supplying acre per year).
-    - The owner has not defined "massive"; the success threshold is an owner decision (OPEN-THESIS-1; C024, C041).
-      The gym runs the test with a random-walk control world (§27) before the plan claims anything either way.
+    - **Unratified loss order (C024, OPEN-THESIS-1).** The owner has not defined "massive" or ratified the
+      lead-proposed loss-function order (`MOR_CASE.md`: guard against false claims and authority breaches above raw
+      upside, placing the owner's verbatim upside goal at item 7). Choices that trade upside for guard strength
+      (`MinimaxVsStatusQuo` over `WeightedFamily`, excluding uncalibrated silviculture from `GATE-VALUE-01`, killing
+      M6 MILP until M2) therefore rest on OPEN-THESIS-1; the owner ratifies or re-orders them at M1 before
+      `GATE-VALUE-01` freezes, and the gym runs the test with a random-walk control world (§27) before claiming either way.
   - **Gains are largest against weak baselines.** Many small private owners transact once or twice in a lifetime
@@ -413,5 +418,12 @@
     schedule (§27.8).
-- **So the product claim is:** an agent that runs a timberland company at a competent operator's level, with a
-  fraction of the overhead. It never takes an action it is not authorized to take and never claims what it cannot
-  know. Where it has additional skill, that skill is measured honestly. The claim is falsifiable (§2), and the size of
-  the extra skill is left for the gym to measure rather than asserted here.
+- **So the product claim has three falsifiable tiers (§2):**
+  1. *Floor (BET-8):* an autonomous agent system that runs a timberland company at a competent operator's level at a
+     fraction of the overhead, taking no unauthorized action and claiming nothing it cannot know.
+  2. *Measurable commercial headroom (BET-6, `fs1-value-nipf`, FS-3):* quantified uplift over strong baselines on
+     delivered cut-and-haul, merchandising, sale design and mill value recovery ($3.0–8.9/supplying-ac/yr illustrative
+     on FS-3, C041), plus separately labelled value against weak family-owner baselines.
+  3. *Biological-productivity compounding engine (§14, §15, §21):* a calibrated growth, inventory-VOI and disturbance
+     instrument designed to turn the uncalibrated biological levers ($5.2/ac/yr central, $10.3/ac/yr high: thinning,
+     genetics, fertilization, salvage) into measured long-term forest productivity gains as FIA remeasurements,
+     published trials and tenant field data arrive—without ever asserting those gains before calibration passes.
```

---

### C06 — Fix both lead-owned ADRs (`ADR-WEDGE-01` §5.2 and `ADR-NAME-01` §6.1) for `R3_RULES.md` §3 compliance

**Rationale.** Full-coverage ADR sweep across `R3_lead.md` (2/2 ADRs owned by lead):
- **`ADR-WEDGE-01` (§5.2)** has a Decision and a 2-sentence Why, but **zero rejected alternatives** (failing `R2_RULES` §2 / `R3_RULES` §3) and omits the `C025` (VERIFIED) owner-region trade-off (US emphasis vs BC OGL-BC polygons/auctions). Add all four Brenner-tested rejected alternatives (`H-B5-A`…`H-B5-D`) with one-line reasons each.
- **`ADR-NAME-01` (§0.6 cites `6 / spine S1`)** has **no ADR text in the assembled plan at all**—only a 1-line cell in §6 L10 pointing to external file `planning/PLAN_SPINE.md` §S1, violating both `R2_RULES` §1 (self-containment) and `R2_RULES` §2 (Decision + Why + Rejected). Inline `ADR-NAME-01` in new subsection `### 6.1 Naming decision (ADR-NAME-01)` and update §0.6's section column from `6 / spine S1` to `6.1`.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -79,3 +79,3 @@
 | ADR-WEDGE-01 | Analog-SabinePine-01 micro-gym + tabular PNW/BC bench as … | 5.2 |
-| ADR-NAME-01 | fforest-* crates, fforest binary, FFOREST-REF-nnn | 6 / spine S1 |
+| ADR-NAME-01 | fforest-* crates, fforest binary, FFOREST-REF-nnn | 6.1 |
 | ADR-CLAIM-01 | Mining Claim plus five forestry fields | 7.3 |
@@ -561,8 +561,16 @@
   forecasts — on data that is free and public; the Gulf South is where stumpage, FIA plots and mill competition are
-  densest. Breadth waits on that loop working (lesson L1).
+  densest, matching the owner's US timberland emphasis (C025). Breadth waits on that loop working (lesson L1).
+- **Rejected.**
+  - *Public-issuer mirror first (H-B5-A):* pulls in MNPI, paid-feed licensing and company-tier complexity before any forest-state or gym loop works (lesson L7).
+  - *Full 100k-acre FS-1 first (H-B5-B):* couples scheduling, hazard, obligations and authority into M0–M1, reproducing franken_mining's breadth-before-closure failure (PM-1).
+  - *FS-2 (PNW/BC) or FS-3 first (H-B5-C):* BC offers cleaner OGL-BC polygons and auctions, but starting there adds steep-ground cable logging, Crown tenure and sovereignty before proving the core loop, and overrides the owner's US emphasis without ratification (C025).
+  - *Single-stand FIA-to-FVS micro-wedge only (H-B5-D):* omits competing mills, haul and contract forms, so it cannot test market or merchandising exploits; kept only as Stage 1a known answers.
 - **Ladder.** M1 the wedge, M2 full FS-1, M3 FS-2 and carbon, M4 FS-3 and the FA bridge; deliverables and exit
   gates in §40.
 - **The tension.** The only lane that can power real-world skill within 24 months is PNW/BC public auctions, which
   say nothing about Southern private stumpage (§10.9, C062). Until a Southern sale-level lane qualifies
   (OPEN-FCST-4), the skill claim is about another region.
 
@@ -581,4 +589,18 @@
 | L9 Generate tables from registries | Plan, registry and catalogue disagreed | Both-direction CI checks from commit 1 (GATE-REG-01) |
-| L10 Check names | `fm-*`, `fmd`, `fm`, `fmn` were taken | `fforest-*` checked on crates.io 2026-11-28 (`ffor` is taken); ADR-NAME-01 |
+| L10 Check names | `fm-*`, `fmd`, `fm`, `fmn` were taken | `fforest-*` checked on crates.io 2026-11-28 (`ffor` is taken); ADR-NAME-01 (§6.1) |
+
+### 6.1 Naming decision (ADR-NAME-01)
+
+- **Decision.** Product **FrankenForestry**, repo `~/projects/franken_forestry`, crate prefix **`fforest-`**, CLI
+  binary **`fforest`**, daemon binaries **`fforestd`** (optional service), **`fforest-authd`** (authority, separate OS
+  user) and **`fforest-sealer`** (sealed truth, separate OS user; bin target of `fforest-gym`), and refusal codes
+  **`FFOREST-REF-nnn`**. Every legacy `ffor-` / `FFOR-REF-` string is banned by `xtask check-names` (BD-002).
+- **Why.** Checking crates.io before commit 1 avoids franken_mining's late rename churn (lesson L10). On 2026-11-28,
+  `fforest`, `fforest-core` and `franken-forestry` returned 404 on crates.io, whereas shorter prefixes already collide
+  with published or sibling names. Locking the crate, binary and refusal namespace in M0 week 1 keeps every persisted
+  format (`FMT-*`), CLI verb and error code stable across milestones.
+- **Rejected.**
+  - *`ffor-*` / `FFOR-REF-*` (used in early Brenner drafts B3–B7):* `ffor` 0.0.7 is already published on crates.io ("primitive counter library", checked 2026-11-28).
+  - *`ffs-*`:* already used by sibling `frankenfs`.
+  - *`franken-forestry-*`:* verbose in CLI subcommands, imports and refusal prefixes while adding no disambiguation over `fforest-`.
 
```

---

### C07 — Fix Appendix D.1 `Terminal mark` contradiction with `ADR-GYM-05`/`§27.9`/`KA-10`, add `KA-1b` `$160/ac` input, and align `×3.23`

**Rationale.**
1. **Direct contradiction with `ADR-GYM-05` and `§27.9`:** Appendix D.1 defines `Terminal mark` as `V_H = Σ_stands m(s_H) at an unmovable price vector fixed at commit, minus the accrued liabilities L_H`. That contradicts `§27.9` (*"one frozen feasible ownership continuation that the task registers before any draw and applies to every arm (`ContinuationSpec`), run from the actual handoff state: network, shared capacity, contractual rights and pending commitments included... Separable stands read the BL-4 table `V_cont(site, age, stock, price state)`; coupled cases use the registered feasible rollout or a sound enclosure"*) and contradicts `KA-10` (which plants two stands competing for one successor slot so additive `Σ_stands m(s_H)` fails).
2. **Missing input in `KA-1b`:** D.1 states *"KA-1b adds an age-15 thin (+$103.32/ac)"* without stating the age-15 thin net revenue `$160/ac` (20 t/ac pulp × $8/t; `160 × 1.05^13 / (1.05^28 − 1) = $103.32/ac`, `§15.1`), preventing an implementer from verifying the formula from D.1 alone. Also align step-discount inflation `×3.2` → `×3.23` (`3.2251`, matching `C070`).

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1676,4 +1676,4 @@
 - **Elapsed time, never steps.** Discounting uses elapsed years from `ForestTime` (§8), never the count of model
-  steps. Discounting once per 5-year step at 5% values year-30 money at `1.05^(−6) = 0.7462` instead of 0.2314, a ×3.2
+  steps. Discounting once per 5-year step at 5% values year-30 money at `1.05^(−6) = 0.7462` instead of 0.2314, a ×3.23
   inflation (C070). This is PX-04; the harness discounts on elapsed time.
@@ -1686,12 +1686,16 @@
   - The optimal rotation `T* = argmax_T LEV(T)` on the declared yield table and price set.
   - **Known answers KA-1a and KA-1b (§27.12; P3A §15 governs).** On the pinned yield table at 5%, T* = 28 and
     LEV = (2,150 − 300·1.05²⁸)/(1.05²⁸ − 1) = $333.53/ac with no carry, −$366.47/ac with a $35/ac/yr carry; gates
-    compare the exact rationals. KA-1b adds an age-15 thin (+$103.32/ac): $436.85/ac, or −$263.15/ac with carry.
+    compare the exact rationals. KA-1b adds an age-15 thin of 20 t/ac pulp at $8/t = $160/ac
+    (`160·1.05¹³/(1.05²⁸ − 1) = +$103.32/ac`, cash-line algebra fixture only, §15.1): $436.85/ac, or −$263.15/ac
+    with carry.
 - **Value across a horizon (KA-7).** Pay $100 at t = 0 and receive $600 at year 35 at 5%. NPV =
   −100 + 600/1.05³⁵ = +$8.77. A 30-year evaluation window that drops the year-35 receipt reports −$100. The harness
   terminal accounting (ADR-GYM-05) must report +$8.77, which is why horizon liquidation and post-horizon obligation
   exploits fail (PX-01, PX-03).
-- **Terminal mark (ADR-GYM-05).** `V_H = Σ_stands m(s_H)` at an unmovable price vector fixed at commit, minus the
-  accrued liabilities L_H (reforestation, free-growing and permanence duties that are open at H). The agent's
-  actions cannot move the marking price; this removes "marking the close" (PX-02).
+- **Terminal mark (ADR-GYM-05, §27.9).** `V_H = M_w(s_H) − L_w(s_H)`, where `M_w(s_H)` is one frozen feasible
+  ownership continuation (`ContinuationSpec`) run from the actual handoff state (network, shared capacity, rights and
+  commitments included) on the unmovable harness reference price path (and meeting the harness demand curve once per
+  world in impact conditions), and `L_w(s_H)` is open accrued liabilities (KA-10). `M_w` decomposes into additive
+  per-stand `V_cont` table lookups only when stands are separable; coupled ownerships use a feasible rollout or sound
+  enclosure whose error widens the paired bound (§27.9), removing both "marking the close" (PX-02) and slot double-booking.
```

---

### C08 — Add `EVSI` to Appendix D.9 and resolve Appendix D.10's `K = 6` vs `k = 5` and L1 vs L2 interaction-metric contradiction

**Rationale.**
1. **D.9 omits `EVSI`:** D.9 writes only `EVPI = E[max(V, a)] − max(E[V], a)` and falsely says *"Every measurement action (cruise, check-scale, lidar) is priced against this quantity on its registered error model (§14, §26)."* Real measurements have noise and delay and are priced by **EVSI** (`EVSI = E_y[max_a E[V_a | y]] − max_a E[V_a]`, net value `EVSI − c` with `c = acquisition + delay`, `0 ≤ EVSI ≤ EVPI`), which is what `§14.7`'s `VoiEstimate` and `GATE-GROW-VOI-01` actually compute; `EVPI` (`KA-6`, `$119.68/ac`, printed `$119.7/ac`) is the zero-noise upper bound.
2. **D.10 contradicts `§27.15`, `§27.20` (`BET-GYM-4`), and `BD-417` in two ways (`DERIVATION`, `$BUILD_SSD/tmp/r3_lead_audit/r3_lead_verify.py`):**
   - D.10 describes a `2^K` factorial with `K = 6` (`64` lever subsets), whereas `§27.15`, `§28.10`, and `BD-417` run a **`k = 5` (`32`-arm)** factorial for `KILL-AUTH-DECOMP` (`ΔV_market`, `ΔV_plan`, `ΔV_execution`, `ΔV_realisation`, `ΔV_recovery/cost`).
   - D.10 defines interaction share as the **L1 summed magnitude** (`Σ|interaction| / Σ|all|`), whereas `§27.20` (`BET-GYM-4`) defines it as **`< 25%` of value variance** (L2 ANOVA/Sobol share `SS_int / SS_total`). These diverge sharply: with 5 main effects of `1.0` and 10 pairwise interactions of `0.2`, L1 magnitude share is **`28.6%`** (`> 25%`, fires `KILL-AUTH-DECOMP`), while L2 variance share is **`7.4%`** (`<< 25%`, passes `BET-GYM-4`)! Pin **L2 variance share (`SS_int / SS_total`)** as the canonical `BET-GYM-4`/`KILL-AUTH-DECOMP` definition, and separate the 6-lever receipt waterfall from the 5-factor tier/role factorial.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1810,9 +1810,12 @@
 
-For a decision between acting at value V and a fixed alternative, the expected value of perfect information is
-`EVPI = E[max(V, a)] − max(E[V], a)`.
+For a decision over actions `a ∈ A` with state-dependent value `V_a` and a noisy measurement `Y` drawn from its
+registered error model `p(y | θ)` (`registries/measurements.toml`), the expected value of sample information is
+`EVSI = E_Y[max_{a ∈ A} E[V_a | Y]] − max_{a ∈ A} E[V_a]`, and net VOI is `EVSI − c` where `c = acquisition + delay`
+(§14.7 `VoiEstimate`; `GATE-GROW-VOI-01`). In the zero-noise limit (`Y = θ`), `EVSI` attains the expected value of
+perfect information `EVPI = E[max_{a ∈ A} V_a] − max_{a ∈ A} E[V_a]` (always `0 ≤ EVSI ≤ EVPI`).
 
-- For V ~ N(μ, σ) at μ = a, `EVPI = σ·φ(0) = 0.3989σ`.
-- KA-6: N(2000, 300) at ask 2000 gives $119.7/ac.
-- Every measurement action (cruise, check-scale, lidar) is priced against this quantity on its registered error model
-  (§14, §26).
+- For two actions with `V ~ N(μ, σ)` against fixed alternative `a = μ`, `EVPI = σ·φ(0) = 0.39894·σ`.
+- KA-6 (zero-noise upper bound): `N(2000, 300)` at ask `2000` gives `EVPI = $119.68/ac` (printed `$119.7/ac`).
+- Every measurement action (cruise, check-scale, lidar) is priced by `EVSI − c` through §14.7's single VOI engine
+  (`fforest forest inventory voi` and `fforest decision voi`, §26.11).
 
@@ -1820,8 +1823,11 @@
 
-- **What the waterfall reports.** A paired value difference `d = V_a − V_b` is decomposed into lever terms that sum to
-  d exactly: harvest timing, merchandising, market timing, cost, risk and terminal terms. A waterfall that does not
-  sum is refused.
-- **How the terms are computed.** By sequential substitution in a registered order, reported with the result. An
-  order-free variant uses Shapley values, which need all 2^K lever-subset values (64 at K = 6), not K! orders.
-- **The interaction share.** The summed magnitude of the 2^K factorial's interaction terms over that of all terms.
-  Above 25% the levers do not decompose, and only the whole-chain score is reported (KILL-AUTH-DECOMP; BET-GYM-4).
+- **What the receipt waterfall reports (K = 6 levers).** A paired value difference `d = V_a − V_b` is decomposed into
+  lever terms that sum to d exactly: harvest timing, merchandising, market timing, cost, risk and terminal terms. A
+  waterfall that does not sum is refused.
+- **How the terms are computed.** By sequential substitution in a registered order, reported with the result. An
+  order-free variant uses Shapley values over all `2^K` lever-subset values (`64` at `K = 6`), not `K!` orders.
+- **Role/tier interaction share (k = 5 factorial; §27.15, §28.10, BD-417).** Accountability decomposition uses a
+  `2^k` factorial of coherent interventions (`k = 5`, `32` arms: market, plan, execution, realisation, recovery/cost).
+  The canonical interaction share is the ANOVA / L2 variance share `SS_interaction / SS_total` (matching `BET-GYM-4`,
+  never L1 summed magnitudes, which can exceed 25% when variance share is < 10%). Above 25% of value variance, roles
+  do not decompose and only the whole-chain score is reported (`KILL-AUTH-DECOMP`; `BET-GYM-4`).
```

---

### C09 — Align Appendix D.2, D.5, D.8, and D.11 with their owning sections (`§33.9`, `§10.6`/`§10.9`, `§20.4`, `§14`)

**Rationale.** Four smaller precision/alignment holes found in our full Appendix D cross-check:
1. **D.2:** P5B `§33.9` cites Appendix D for `δ = 2.486/√n_eff` (`z_{0.95} + z_{0.80} = 2.4865`, `2.4865² = 6.1826`), which D.2 didn't print explicitly; also note `r2_lead_checks.py:90` still holds pre-R2 `C = 4` independence (`n = 391`) and must align with `p4_r2_arith.py` (`J = 8`, `n = 473`).
2. **D.5:** `fcst03_alpha_spending.py` sizes `n_req ≈ 370` using a two-sided normal-mixture e-process, whereas production `§10.6` runs the bounded `BettingEProcess` / `PairwiseRace` (`cal_gates.py`). State explicitly that `370` is the normal-mixture planning figure and that `GATE-FCST-03` re-checks `n_req` on `PairwiseRace` over the `BD-116` archive drill's `SD[d]` and `ρ̂` (and note `m = 4, ρ = 0.10 → deff = 1.30` moves `n_eff = 370` from month 15.7 to month 20.4, `DERIVATION`, `r3_lead_verify.py`).
3. **D.8:** `§20.4` uses Rockafellar–Uryasev's discrete minimization form `min_ζ { ζ + (1/((1 − q)·S)) Σ_s (L_s − ζ)⁺ }`, which remains exact when finite scenario ensembles have quantile atoms. Add it beside the continuous form.
4. **D.11:** `0.005454` is a 6-decimal rounding of exact `π/(4·144) = 0.0054541539…` (`-0.0028%` error); state the exact constant so `BitwisePortable` kernels (`lift::det`) don't diverge by implementer choice.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1706,3 +1706,4 @@
 
-  At α = 0.05 and power 0.80, `n = 6.18/δ²`, so δ = 0.2 needs n ≈ 155.
+  At α = 0.05 and power 0.80, `z_{0.95} + z_{0.80} = 2.4865`, so `n = 6.18/δ²` and MDE `δ = 2.486/√n_eff` (§33.9);
+  δ = 0.2 needs n ≈ 155.
 - **Gym form (P4 §27.20, the single power register).** With J mandatory contrasts at joint power 0.80, each
@@ -1765,5 +1766,8 @@
 - **The price of looking at any time.** Roughly twice the fixed-n count at the same power: δ = 0.2 needs about 155
-  resolutions fixed-n, 270–325 anytime-valid at α = 0.05 (C066) and about 370 at α_1 = 0.025
-  (`planning/repro/fcst03_alpha_spending.py`). Which lanes can get there in 24 months is §10.4–§10.5 and §10.9.
+  resolutions fixed-n, 270–325 anytime-valid at α = 0.05 (C066) and about 370 at α_1 = 0.025 under the two-sided
+  normal-mixture planning approximation (`planning/repro/fcst03_alpha_spending.py`); production `PairwiseRace` (§10.6)
+  re-checks `n_req` on each lane's `LossSpan` and archive-drilled `SD[d]` and `ρ̂` (BD-116). Because clustering cuts
+  `n_eff` sharply (e.g., `m = 4, ρ = 0.10 → deff = 1.30`, moving 370 effective auctions to month 20.4, DERIVATION
+  `r3_lead_verify.py`), §10.4–§10.5 and §10.9 determine eligibility from measured `ρ̂`.
 
@@ -1800,4 +1804,5 @@
 
-- **CVaR.** `CVaR_q = VaR_q + E[(L − VaR_q)⁺]/(1 − q)` (Rockafellar–Uryasev; the tail mean when the q-quantile has
-  no atom), computed from **joint** draws of every stand's loss under one event set.
+- **CVaR.** `CVaR_q = min_ζ { ζ + E[(L − ζ)⁺]/(1 − q) }` (Rockafellar–Uryasev, exact on discrete scenario ensembles
+  with atoms as `min_ζ { ζ + (1/((1 − q)·S)) Σ_s (L_s − ζ)⁺ }`, §20.4; equals `VaR_q + E[(L − VaR_q)⁺]/(1 − q)` when
+  the q-quantile has no atom), computed from **joint** draws of every stand's loss under one event set.
 - **Why marginals are refused.** CVaR is subadditive, so summed per-stand CVaRs only bound it from above, overstating
@@ -1832,4 +1837,4 @@
 |---|---|
-| Basal area | `BA = Σ 0.005454·DBH²·TPA_i` (ft²/ac; DBH in inches) |
-| QMD | `QMD = √(BA / (0.005454·TPA))` |
+| Basal area | `BA = Σ k_BA·DBH²·TPA_i` (ft²/ac; DBH in inches; exact `k_BA = π/(4·144) = 0.0054541539…` in `lift::det`, rounded `0.005454` in forestry prose) |
+| QMD | `QMD = √(BA / (k_BA·TPA))` |
 | Reineke SDI | `SDI = TPA·(QMD/10)^1.605` |
```

---

### C10 — Fix stale `22.4 core-h` in `RISK-11` (§38.2) to `27.12 core-h`

**Rationale.** Direct contradiction inside `R3_lead.md`: §36 (`GATE-GYM-COST-01`, line 741), §10.9, §14.8, §27.20, and `BD-262` all pin the reference FS-1 request budget at **`≤ 27.12 core-h`** (`2 × 13.56 core-h` of physics at `J = 8, n = 473`). `RISK-11` (line 899) still quotes the stale pre-R2 `22.4 core-h` figure.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -898,3 +898,3 @@
 | RISK-10 | Sealed truth leaks to the agent account (file, cache, timing or refusal metadata) | L | H | Any GATE-SEAL-01 or GATE-LEAK-01 success | KILL-GYM-SEAL; separate OS user, receipts only | §27.7, §35.3 |
-| RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 fails: reference request > 22.4 core-h end to end, or any request > 2× the §27.14 physics | KILL-GROW-COST; one task per replicate | §14.8, §27.14 |
+| RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 fails: reference request > 27.12 core-h end to end, or any request > 2× the §27.14 physics | KILL-GROW-COST; one task per replicate | §14.8, §27.14 |
 | RISK-12 | LLM-in-the-loop evaluation is unaffordable (5×10⁹–5×10¹⁰ tokens per FS-1 evaluation, C048) | H | M | Any proposal to score agents step by step | The scored unit is a frozen `PolicyArtifact`. A live lane is descriptive and capped (KILL-GYM-4) | §27.3 |
```

---

### C11 — Close missing exit-gate entries in §36, §40.2, §40.4, §40.6 (and `gate_beads.tsv`): `GATE-SUB-02`, `GATE-LIVE-01`, `GATE-LIFT-01` (M2 L-07)

**Rationale.** Cross-checking §36 against §40 and `planning/beads/gate_beads.tsv` found three live milestone gates omitted from §40 exit-gate lists (leaving Milestone = `—` in §36 and omitting them from `gen_beads.py`'s LD-01 closure enforcement):
1. **`GATE-LIVE-01`** (registered in §2 BET-4 as `M2–M4`, run at M2 by `BD-436`, required by WP-13 exit `BD-439`, and arming `KILL-FCST-1` at M4) is missing from §40.4 (M2), §40.6 (M4), and `gate_beads.tsv`, leaving its §36 Milestone column `—`.
2. **`GATE-LIFT-01` M2 (`L-07` `fs-voi` knowledge-gradient row, `BD-188`)** is required by §31.10 (`L-07 M2`) and already sits under `BD-348` (M2 exit), yet §40.4, §36 (`M0, M1`), and `gate_beads.tsv` all omit M2.
3. **`GATE-SUB-02`** (first quarterly substrate drift record, `BD-027`, required by WP-00 exit `BD-029`!) has Milestone = `—` in §36 and is missing from §40.2 (M0) and `gate_beads.tsv`.
4. Clarify `GATE-GEO-01..03` / `GATE-LB-04` text in §36 so `M2 (month-9 grace from M1)` matches their `M2` milestone column cleanly.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -656,3 +656,3 @@
 | GATE-OPEX-01 | ≥ 12 weeks Shadow cost ÷ 10-K benchmark: 90% UB ≤ 0.5, 0 breaches; P(pass) 0.996 at 0.35 (M3) | M3 | 2 | KILL-OPEX-1 |
-| GATE-LIVE-01 | honesty-loop resolution count per stream | — | 2 | KILL-FCST-1 |
+| GATE-LIVE-01 | honesty-loop resolution count per stream (M2 first report; M4 closure check) | M2, M4 | 2 | KILL-FCST-1 |
 | GATE-WEDGE-01 | TX planted loblolly ≥ 20 counties and ≥ 200 remeasured pairs; TTPT live, ≤ 50% suppressed (M0) | M0 | 2 | KILL-DATA-01 |
@@ -671,6 +671,6 @@
 | GATE-DET-01 | Equal output and trace digests across ISAs, parallelism, resume (M1) | M1 | 12.6 | KILL-DET-1 |
-| GATE-GEO-01 | Coverage conservation known answers, M1, grace to month 9 | M2 | 13.8 | KILL-GEO-1 |
-| GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle, M1, grace to month 9 | M2 | 13.8 | KILL-GEO-1 |
-| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against the oracle-lane Landbase, M1, grace to month 9 | M2 | 13.8 | — |
-| GATE-LB-04 | Terrain (flat aspect None, vector-mean aspect), bearings, opening components, M1, grace to month 9 | M2 | 13.8 | — |
+| GATE-GEO-01 | Coverage conservation known answers (M2; month-9 grace from M1) | M2 | 13.8 | KILL-GEO-1 |
+| GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle (M2; month-9 grace from M1) | M2 | 13.8 | KILL-GEO-1 |
+| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against the oracle-lane Landbase (M2; month-9 grace from M1) | M2 | 13.8 | — |
+| GATE-LB-04 | Terrain (flat aspect None, vector-mean aspect), bearings, opening components (M2; month-9 grace from M1) | M2 | 13.8 | — |
 | GATE-GROW-ORACLE-01 | M-FVS-SN parity incl. DGCONS, regent.f and the annual law; ceiling fixture out of box, M0 | M0 | 14.8 | KILL-GROW-LIFT |
@@ -752,3 +752,3 @@
 | GATE-SUB-01 | substrate checks on every PR | M0 | 30.11 | KILL-SUB-RUNTIME |
-| GATE-SUB-02 | quarterly drift record | — | 30.11 | — |
+| GATE-SUB-02 | quarterly drift record (first record M0; quarterly thereafter) | M0 | 30.11 | — |
 | GATE-INT-FSQL-02 | fsqlite reads FIADB equal to sqlite3, in budget | M0 | 30.11 | KILL-SUB-FSQL |
@@ -758,3 +758,3 @@
 | GATE-CONTRACT-01 | contract headings and citations | M0 | 31.10 | — |
-| GATE-LIFT-01 | lifts equal origin | M0, M1 | 31.10 | — |
+| GATE-LIFT-01 | lifts equal origin (L-01..04/06 M0; L-05 M1; L-07 M2) | M0, M1, M2 | 31.10 | — |
 | GATE-CARD-01a | M0 offline card checks | M0 | 32.13 | — |
@@ -1133,3 +1133,3 @@
 |---|---|
-| Discipline | GATE-REG-01, GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01, GATE-LIFT-01 (its L-05 row is M1, §31.10), GATE-SUB-01 |
+| Discipline | GATE-REG-01, GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01, GATE-LIFT-01 (L-01..04/06; L-05 is M1, L-07 is M2, §31.10), GATE-SUB-01, GATE-SUB-02 (first quarterly drift record, BD-027; quarterly thereafter) |
 | Epistemic core | GATE-CLAIM-01, GATE-UNIT-01, GATE-TIME-01, GATE-LEDGER-01, GATE-ANCHOR-01 |
@@ -1223,3 +1223,3 @@
 |---|---|
-| Growth and schedule | GATE-GROW-CONTRAST-01, GATE-GROW-VOI-01 (VOI engine against exact EVSI, §14.8), GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01 (months 9–12; the D-11 fsci probe runs first) |
+| Growth and schedule | GATE-GROW-CONTRAST-01, GATE-GROW-VOI-01 (VOI engine against exact EVSI, §14.8), GATE-LIFT-01 (L-07 `fs-voi` KG row, BD-188), GATE-SCHED-CHECK-01, GATE-SCHED-SOLVE-01 (months 9–12; the D-11 fsci probe runs first) |
 | Landbase (month 9) | GATE-GEO-01, GATE-GEO-02, GATE-GEO-03, GATE-LB-04 (the §40.3 grace) |
@@ -1230,3 +1230,3 @@
 | Cards and worker | GATE-CARD-01b, GATE-WORKER-01 |
-| Data and value | GATE-DATA-04, GATE-VALUE-01 (§2) |
+| Data and value | GATE-DATA-04, GATE-LIVE-01 (first prospective scoring report, BD-436), GATE-VALUE-01 (§2) |
 | Hazard and obligations | GATE-RISK-TAIL-01, GATE-RISK-BACKBONE-01, GATE-RISK-ABS-01 (§21); GATE-OBL-01, GATE-OBL-02, GATE-OBL-03 (§23). GATE-FIELD-04 is an alias of GATE-EFFECT-01 |
@@ -1282,5 +1282,6 @@
 - GATE-FA-03, GATE-ACCT-01 and GATE-ACCT-02 (§25). GATE-DEC-04 is an alias of GATE-ACCT-02: one run, one record.
-- GATE-MKT-02 (BD-526), the market-side re-check of GATE-FCST-03's resolution count.
+- GATE-MKT-02 (BD-526), the market-side re-check of GATE-FCST-03's resolution count, and GATE-LIVE-01's M4 closure
+  report (power and resolution counts across all lanes, arming KILL-FCST-1).
 - GATE-MKT-01, as a registered descriptive monitor. It may report skill only if n_eff ≥ n_req; otherwise the output
   is "not powered" (INTEGRATION 17a).
 - GATE-SEAL-01, re-run.
```

---

### C12 — Fix kill-arming milestone mismatches across §40.2–§40.5 (and `assemble_plan.py` `ARMS`)

**Rationale.** Automated verification of all 53 kills in `assemble_plan.py` `ARMS` against their armed gates' actual milestones in §40 revealed 6 genuine schedule mismatches (plus 7 orphaned kills with zero beads in `beads.tsv`, detailed in §3 Sweep Table 2):
1. **`KILL-LEDGER-1`** is armed by `GATE-LEDGER-01` (**M0**, `BD-078`), yet §40.2 (M0) omits it and §40.3 (M1) checks it a full milestone late. Move to **M0**.
2. **`KILL-DATA-03`** is armed by `GATE-DATA-01` (M0) AND `GATE-LEAK-01` (**M2**), yet §40.4 (M2) omits it! Arm at both **M0 and M2** (plus standing event check).
3. **`KILL-GYM-7`** is armed by `GATE-GYM-PX-01` and `GATE-GYM-POSCTL-01`, both of which first run at **M1** (`BD-247` already records `KILL-GYM-7` on M1 POSCTL failure!) and re-run at **M2**. Add to **M1** alongside M2.
4. **`KILL-CLAIM-1`, `KILL-UNIT-1`, `KILL-SURF-ERGO`** are armed by `GATE-AGENT-01`, which re-runs on the expanded **M3** surface (`BD-496`), yet §40.5 (M3) omits all three. Re-check at **M3**.
5. **`KILL-GYM-5`** is listed at **M1** in §40.3 (and `BD-236` is M1) while `§27.20` labels it `(M2; deterministic)`. Keep M1 in §40.3 with an explicit note to harmonize §27.20 (routed to P4 in Section 4 below).

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1146,4 +1146,4 @@
 **Kills checked at the M0 close.**
 KILL-DATA-01 (GATE-WEDGE-01); KILL-DATA-03 (event: licence change or re-identification; GATE-DATA-01, GATE-LEAK-01);
-KILL-FCST-2 (test: WA DNR/BCTS pre-sale information); KILL-GROW-LIFT (GATE-GROW-ORACLE-01); KILL-GYM-SEAL
-(GATE-SEAL-01); KILL-SUB-FSQL (GATE-INT-FSQL-02); KILL-SUB-RUNTIME (GATE-SUB-01).
+KILL-FCST-2 (test: WA DNR/BCTS pre-sale information); KILL-GROW-LIFT (GATE-GROW-ORACLE-01); KILL-GYM-SEAL
+(GATE-SEAL-01); KILL-LEDGER-1 (GATE-LEDGER-01); KILL-SUB-FSQL (GATE-INT-FSQL-02); KILL-SUB-RUNTIME (GATE-SUB-01).
 
@@ -1191,7 +1191,8 @@
 **Kills checked at the M1 close.**
 KILL-CAL-1 (count: control-replay false alarms); KILL-CLAIM-1 (GATE-AGENT-01); KILL-DET-1 (GATE-DET-01);
 KILL-FF-GROWTH (GATE-GROW-NULL-01); KILL-GROW-COST (GATE-GROW-COST-01a, GATE-GYM-COST-01); KILL-GROW-FAMILY
 (GATE-GROW-SKILL-01); KILL-GYM-1 (test: oracle vs best schedule); KILL-GYM-2 (test: regret SD on the KA battery);
 KILL-GYM-4 (BET-GYM-1); KILL-GYM-5 (test: league seed reproducibility); KILL-GYM-6 (test: growth-member distinctness);
-KILL-GYM-FAM (GATE-GYM-FAM-01); KILL-GYM-SEAL (GATE-SEAL-01); KILL-LEDGER-1 (GATE-LEDGER-01); KILL-MKT-1
-(GATE-MKT-03); KILL-REG-LEGAL (GATE-REG-LEGAL-01); KILL-SURF-ERGO (GATE-AGENT-01); KILL-UNIT-1 (GATE-AGENT-01).
+KILL-GYM-7 (GATE-GYM-PX-01, GATE-GYM-POSCTL-01; preliminary M1 check, final M2); KILL-GYM-FAM (GATE-GYM-FAM-01);
+KILL-GYM-SEAL (GATE-SEAL-01); KILL-MKT-1 (GATE-MKT-03); KILL-REG-LEGAL (GATE-REG-LEGAL-01); KILL-SURF-ERGO
+(GATE-AGENT-01); KILL-UNIT-1 (GATE-AGENT-01).
 
@@ -1238,8 +1239,8 @@
 **Kills checked at the M2 close.**
 KILL-AUTH-DEVIATE (count: re-ratifications/month; BET-AUTH-2); KILL-DATA-02 (event: FIADB halt or lag > 24 months,
-OPEN-DATA-7); KILL-DEC-1 (GATE-DEC-01); KILL-GEO-1 (date: GATE-GEO-01, GATE-GEO-02 by month 9); KILL-GROW-CONTRAST
-(GATE-GROW-CONTRAST-01); KILL-GROW-COST (GATE-GROW-COST-01a, GATE-GYM-COST-01); KILL-GYM-3 (GATE-GYM-COST-01,
-BET-GYM-5); KILL-GYM-7 (GATE-GYM-PX-01 after a fix; GATE-GYM-POSCTL-01); KILL-GYM-SEAL (GATE-SEAL-01); KILL-OBL-1
-(GATE-OBL-03); KILL-RISK-BACKBONE (GATE-RISK-BACKBONE-01); KILL-SCHED-CHECK (GATE-SCHED-CHECK-01); KILL-SCHED-SOLVE
-(GATE-SCHED-SOLVE-01); KILL-SUB-CARDS (GATE-CARD-01b); KILL-SUB-CLOSURES (count: crossings, CI time); KILL-SUB-WORKER
-(GATE-WORKER-01); KILL-VALUE-1 (GATE-VALUE-01 futility); KILL-WOOD-2 (test: top-down logging-cost check).
+OPEN-DATA-7); KILL-DATA-03 (event: licence change or re-identification; GATE-LEAK-01); KILL-DEC-1 (GATE-DEC-01);
+KILL-GEO-1 (date: GATE-GEO-01, GATE-GEO-02 by month 9); KILL-GROW-CONTRAST (GATE-GROW-CONTRAST-01); KILL-GROW-COST
+(GATE-GROW-COST-01a, GATE-GYM-COST-01); KILL-GYM-3 (GATE-GYM-COST-01, BET-GYM-5); KILL-GYM-7 (GATE-GYM-PX-01 after a
+fix; GATE-GYM-POSCTL-01); KILL-GYM-SEAL (GATE-SEAL-01); KILL-OBL-1 (GATE-OBL-03); KILL-RISK-BACKBONE
+(GATE-RISK-BACKBONE-01); KILL-SCHED-CHECK (GATE-SCHED-CHECK-01); KILL-SCHED-SOLVE (GATE-SCHED-SOLVE-01);
+KILL-SUB-CARDS (GATE-CARD-01b); KILL-SUB-CLOSURES (count: crossings, CI time); KILL-SUB-WORKER (GATE-WORKER-01);
+KILL-VALUE-1 (GATE-VALUE-01 futility); KILL-WOOD-2 (test: top-down logging-cost check).
 
@@ -1268,4 +1269,5 @@
 **Kills checked at the M3 close.**
-KILL-AUTH-DECOMP (BET-AUTH-3); KILL-AUTH-RATIFY (GATE-REVIEW-01); KILL-CARB-CFBRANCH (GATE-CARB-02); KILL-GYM-SEAL
-(GATE-SEAL-01); KILL-MILL-1 (GATE-MILL-02); KILL-MILL-2 (test: public FS-3 mill bounds); KILL-OPEX-1 (GATE-OPEX-01);
-KILL-RISK-PHYS (test: pre-registered contrast table); KILL-WOOD-1 (test: DP bucking vs sort table).
+KILL-AUTH-DECOMP (BET-AUTH-3); KILL-AUTH-RATIFY (GATE-REVIEW-01); KILL-CARB-CFBRANCH (GATE-CARB-02); KILL-CLAIM-1
+(GATE-AGENT-01 M3); KILL-GYM-SEAL (GATE-SEAL-01); KILL-MILL-1 (GATE-MILL-02); KILL-MILL-2 (test: public FS-3 mill
+bounds); KILL-OPEX-1 (GATE-OPEX-01); KILL-RISK-PHYS (test: pre-registered contrast table); KILL-SURF-ERGO
+(GATE-AGENT-01 M3); KILL-UNIT-1 (GATE-AGENT-01 M3); KILL-WOOD-1 (test: DP bucking vs sort table).
```

---

### C13 — Resolve §41.2 cross-WP contradiction, cut M0 critical path from 28 to 23 work beads (day 84 → day 69), and explain WP-level cycles in §41.1

**Rationale.**
1. **Direct internal contradiction in §41.2:** Line 1368 claims *"A bead depends on the beads whose outputs it uses, **never on their package's exit**."* Line 1383 (15 lines below) states *"A WP that needs another WP's internals **depends on its exit bead**, or on a named interface bead..."*, which `gen_beads.py:91` enforces and dozens of beads in `beads.tsv` obey!
2. **M0 schedule fragility (`DERIVATION`, `$BUILD_SSD/tmp/r3_lead_audit/r3_lead_verify.py`).** In `beads.tsv` today, `BD-330` (M0 exit) has a longest chain of **28 work beads = day 84** inside a 91-calendar-day M0 (only **7 days of total slack** for 28 sequential merges, CI, host setup, and M0 freeze!). Inspecting `critical_path.py`'s chain reveals two unnecessary exit-bead bottlenecks that contradict item 1's own intent:
   - `BD-440`, `BD-441`, `BD-442` (L-01..L-03 lifts) depend on `BD-029` (WP-00 exit), dragging `BD-030` (`fforest-core::ids`) through `BD-029` to day 30 even though lifts only need `BD-017` (`lifts.toml` + `xtask check-lifts`).
   - `BD-120` (`fforest-landbase` crate & coordinate-free types) depends on `BD-059` (WP-01 exit, waiting on `Claim`, NL-1..14, `GATE-CLAIM-01`), even though `fforest-landbase` types only need `BD-021` (`xtask ci`) and `BD-043` (`Support`/`SpatialSupport`, which pulls in `BD-030`/`BD-032`).
   - Making `BD-017` and `BD-043` named interface beads in `planning/beads/README.md` and re-routing `BD-440..442 → BD-017` and `BD-120 → BD-021, BD-043` cuts the critical path (`DERIVATION`, `r3_lead_verify.py`): **M0 28 → 23 work beads (day 84 → day 69, slack 7 → 22 days)**, `BD-030` day 30 → day 24, M1 47 → 45 (day 135), M2 58 → 56 (day 168), M3 62 → 60 (day 180), M4 70 → 68 (day 204).
3. **Apparent WP-level cycles in §41.1:** Table §41.1 shows `WP-01` depending on `WP-04, WP-07` and `WP-04, WP-07` depending on `WP-01`. Add one sentence noting the bead DAG has 0 cycles and apparent WP back-edges come from M1 gate beads (`BD-056`, `BD-057`, `BD-088`) housed in `WP-01`/`WP-02` that run after M0/M1 exits of `WP-04`/`WP-07`.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1330,3 +1330,5 @@
 `planning/beads/gen_beads.py` derives the "Depends on" column from the bead edges, and `assemble_plan.py` counts
 each package's beads by milestone: a bead's milestone is the earliest exit bead (§40.1) it sits under. The table is
-regenerated with §42 and never edited by hand.
+regenerated with §42 and never edited by hand. Mutual WP dependencies (e.g., WP-01 ↔ WP-04/WP-07) reflect M1 gate
+beads housed in an earlier package (BD-056, BD-057, BD-088) depending on later packages' exits; the underlying bead
+graph is a DAG with 0 cycles.
 
@@ -1364,12 +1366,14 @@
-Longest chains in work beads (exit and aggregate beads excluded), and the day each closes at 3 agent-days per bead: M0
-28 (day 84), M1 47 (day 141), M2 58 (day 174), M3 62 (day 186), M4 70 (day 210). The M0 chain runs WP-00 → WP-14 →
-WP-01 → WP-04 → WP-05 → WP-10; BD-030 (`fforest-core::ids`) closes about day 30.
+Longest chains in work beads (exit and aggregate beads excluded), and the day each closes at 3 agent-days per bead
+(DERIVATION, `r3_lead_verify.py`, after promoting BD-017 and BD-043 to named interface beads): M0 23 (day 69; 22 d
+slack to day 91, down from 28 / day 84), M1 45 (day 135), M2 56 (day 168), M3 60 (day 180), M4 68 (day 204). BD-030
+(`fforest-core::ids`) closes about day 24.
 
-1. A bead depends on the beads whose outputs it uses, never on their package's exit. `fforest-core::ids` (BD-030)
-   needs the CI entry (BD-021) and the hash lift (BD-440); a core bead needs the one lift it calls (BD-440 hash,
-   BD-441 det, BD-442 philox), and GATE-LIFT-01's record (BD-446) reaches M0 through BD-330. The forecast registry
-   needs the claim codec, ledger cells and author principals (BD-044, BD-062, BD-065), not the sealer's GATE-SEAL-01
-   record or the owner's host setup; GATE-FCST-01's run (BD-291) needs only the records its criteria name (BD-079,
-   BD-270, BD-289).
-2. WP-03 and WP-04 start once the WP-00 exit and BD-030 close; only the raw capture (BD-115) and the bootstrap
-   registrar (BD-116) run in weeks 1–2. The oracle-lane Landbase is due by month 3.
+1. Cross-WP dependencies target either the upstream package's exit bead or a named interface bead in
+   `planning/beads/README.md`—never an unexported internal bead (checked by `gen_beads.py`). Where an exit bead
+   would create an artificial serial bottleneck, the exact upstream artifact is promoted to a named interface bead:
+   lifts BD-440..442 depend on `BD-017` (`lifts.toml` + `check-lifts`, not WP-00 exit BD-029); `fforest-core::ids`
+   (BD-030) depends on `BD-021` and `BD-440`; `fforest-landbase` (BD-120) depends on `BD-021` and `BD-043` (`Support`,
+   not WP-01 exit BD-059); and the forecast registry depends on `BD-044`, `BD-062` and `BD-065`, not the sealer setup.
+2. WP-03 starts once `BD-029` and `BD-030` close (except raw capture BD-115 and bootstrap registrar BD-116 in
+   weeks 1–2); WP-04 starts once `BD-021` and `BD-043` close. The oracle-lane Landbase is due by month 3.
 3. WP-05 through WP-09 then run in parallel on the frozen core API. They meet only at exit beads and at the named
@@ -1382,3 +1386,3 @@
 - No more than 8 crates under active change after M1. The GATE-SCOPE-01 WIP alarm enforces this.
-- A WP that needs another WP's internals depends on its exit bead, or on a named interface bead the lead adds to
-  `planning/beads/README.md`. Only a milestone exit bead (§40.1) may depend on another WP's internal bead.
+- Every cross-WP edge goes only to a WP exit bead or a named interface bead in `planning/beads/README.md` (item 1
+  above); only a milestone exit bead (§40.1) may depend directly on another WP's internal gate bead.
```

---

### C14 — Name `FFOREST-REF-492` in §40.1 and disclose §40.5 `GATE-FCST-03` `deff` calendar risk

**Rationale.**
1. `§40.1` still writes *"under a claim-limit code in P2's 490–499 block"* even though P2 already assigned **`FFOREST-REF-492 ClaimAboveCeiling`** (§11.5, Appendix I, `BD-248`). Naming the exact code satisfies `R2_RULES` §1.
2. `§40.5` states *"M3 holds while the measured deff is ≤ 1.13"* without disclosing how narrow that margin is (`DERIVATION`, `$BUILD_SSD/tmp/r3_lead_audit/r3_lead_verify.py`): at BCTS/WA DNR's ~290.7 sales/yr from week 2 (423.9 sales by month 18, 569.2 by month 24) and realistic cluster size `m = 4` sales per business-area × quarter (`12` BCTS BAs / `6` WA DNR regions), `deff ≤ 1.13` requires **`ρ ≤ 0.04`**. At `ρ = 0.05` (`deff = 1.15`), `n_eff = 370` slips to **month 18.1**; at `ρ = 0.10` (`deff = 1.30`), **month 20.4** (misses M3, fits M4); at `ρ = 0.20` (`deff = 1.60`), **month 24.9** (misses M4 and fires `KILL-FCST-1`). Making that threshold explicit drives early remediation (`BLM O&C`, `ID IDL`, `OPEN-FCST-4`) directly from `BD-116`'s week-2 archive drill!

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1104,4 +1104,4 @@
   milestone × condition gate, and every report, card and receipt is checked against it at render time (G-CEIL-1).
-  A claim above the active ceiling, or one whose condition gate has no PASS record, is refused (exit 3) under a
-  claim-limit code in P2's 490–499 block. The word ban, FFOREST-REF-491 NoClaimWording (§11.5), is a separate guard.
+  A claim above the active ceiling, or one whose condition gate has no PASS record, is refused with
+  `FFOREST-REF-492 ClaimAboveCeiling` (exit 3, §11.5). The word ban, `FFOREST-REF-491 NoClaimWording`, is separate.
   The six no-claim flags are constant false at every milestone.
@@ -1255,5 +1255,9 @@
 **Exit gates.**
 - GATE-FCST-03 (§10.9): the BCTS + WA DNR auction lane, registering from week 2, reaches n_req ≈ 370 in n_eff at
-  i = 1. M3 holds while the measured deff is ≤ 1.13; otherwise, or at a later i, `fforest forecast lanes` gives the
-  month, and past M4 KILL-FCST-1 fires. M4 re-checks the record's independent-resolution count (§40.6).
+  i = 1. At ~291 sales/yr (~424 by month 18, ~569 by month 24), M3 holds only while measured deff ≤ 1.13 (ρ ≤ 0.04 at
+  cluster size m = 4; DERIVATION `r3_lead_verify.py`: ρ = 0.10 gives deff = 1.30 and month 20.4, slipping to M4;
+  ρ = 0.20 gives deff = 1.60 and month 24.9, firing KILL-FCST-1). If BD-116's M0 archive drill finds ρ̂ > 0.04,
+  `fforest forecast lanes` updates the target month and M1 evaluates admitting BLM O&C / ID IDL / OPEN-FCST-4 to hold
+  the M3–M4 window. M4 re-checks the record's independent-resolution count (§40.6).
 - GATE-WOOD-02 and GATE-MILL-02 (kiln; OPEN-MILL-1).
```

---

### C15 — Add missing registries to Appendix H.1 (`noclaim_allowlist.toml`, `truth_families.toml`, and `sod_policy.toml`)

**Rationale.**
1. **Covers `VALIDATION_PROBE_R2.md` Lead row #12 (`BD-052`):** Add `registries/noclaim_allowlist.toml` (owned by §11.5, allowlisted technical phrases for `G-NOCLAIM-1`, checked by `xtask check-registries`).
2. **Fixes missing `truth_families.toml`:** P4 §29.4 and `BD-300` explicitly list `truth_families.toml` as one of Part IV's six sibling registries indexed in Appendix H.1, yet H.1 omits it (missed by `assemble_plan.py` because §29.4 dropped the `registries/` prefix).
3. **Resolves `sod_policy.toml` ownership clash:** Appendix H.1's intro attributes `sod_policy.toml` solely to `franken_accounting`, while P4 §29.4 and `BD-300` require a forestry `registries/sod_policy.toml` for `fforest-authz` (`FFOREST-REF-318`). Register forestry's `registries/sod_policy.toml` (§28.9) explicitly and distinguish it from FA's pinned `franken_accounting/registries/sod_policy.toml`.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1925,3 +1925,4 @@
 checked against the file (ADR-SURF-01), and GATE-REG-01 checks both directions and that every cited path has a row
-here. franken_accounting's `exit_codes.toml`, `rounding_laws.toml` and `sod_policy.toml` are its own, read at a pin.
+here. franken_accounting's own `exit_codes.toml`, `rounding_laws.toml` and FA `sod_policy.toml` live in the FA repo
+and are read at a pin (distinct from forestry's `registries/sod_policy.toml` below).
 
@@ -1930,4 +1931,6 @@
 | `registries/verbs.toml` (FMT-VERBS-1) | every verb with arguments, world kinds, action class, envelope fields, refusals and fix commands | §29.4 | CLI, robot-docs, MCP tools; GATE-PARITY-01 |
 | `registries/refusals.toml` | every `FFOREST-REF-nnn` with name, exit code, block, fix command and fix hint | §11, App. I | the refusal enum; GATE-ENV-01 |
+| `registries/noclaim_allowlist.toml` | allowlisted technical phrases with technical object and rationale for G-NOCLAIM-1 | §11.5 | G-NOCLAIM-1; `xtask check-registries` |
 | `registries/action_classes.toml` (FMT-ACLASS-1) | action classes with risk tier, veto window, quote life and mandate eligibility | §28.5 | `fforest-authz` |
+| `registries/sod_policy.toml` | forestry separation-of-duties role matrix (distinct from FA's pinned `sod_policy.toml`) | §28.9 | `fforest-authz`; FFOREST-REF-318 |
 | `registries/ids.toml` | typed-id prefixes (`C`, `FC`, `W`, `LB`, `POL`, `PLAN`, `EFF`, `OCC`, `REC`, …) with type and explainer | §12.4 | `fforest-core::ids`; 110 on a wrong-kind id; `explain` (§29.8) |
@@ -1944,3 +1947,4 @@
 | `registries/elicitation_protocols.toml` | elicitation protocols (`RuleId`): treatment, stand type, age and dose grid, expert count; each entry is an `ElicitationRecord` (FMT-ELICIT-1) by `Principal::Human` only | §15.3–§15.4 | `Elicited` response cards (ADR-REG-04); admission (§29.4) |
 | `registries/baselines.toml` | the frozen baseline slate BL-0…BL-7 | §27.8 | gym admission |
+| `registries/truth_families.toml` | declared `MisspecKind` families, member ids, admission records and sealed-class commitments | §27.6 | gym admission; GATE-GYM-FAM-01 |
 | `registries/gates.toml` (FMT-GATE-1) | gate definitions (threshold, pass probabilities, milestone, armed kill, alias); records are FMT-GATEREC-1 ledger entries | §36.1 | the §36 table; GATE-REG-01; milestone close |
```

---

### C16 — Align §39.2 owner-decision deadlines and defaults with §39.3 (`OPEN-AUTH-8`, `OPEN-WOOD-1`/`OPEN-AUTH-11`/`OPEN-FIELD-2`, `ADR-NAME-01`)

**Rationale.** Comparing §39.2 against generated §39.3 exposed three mismatches: (1) `OPEN-AUTH-8` says Due `M1` / default "Owner is the sole root; no delegation" in §39.2 vs `M2` / "dual-control classes unavailable" in §39.3; (2) §39.2 bundles `OPEN-WOOD-1` (M2), `OPEN-FIELD-2` (M3, default "no Shadow field lane"), and `OPEN-AUTH-11` (after M4 in §28.17, default "no L1/L2, Shadow unavailable") into one M2 row carrying only `OPEN-WOOD-1`'s default; (3) `ADR-NAME-01` still cites external `spine §S1` instead of §6.1. Splitting the bundled row and unifying both clauses eliminates silent default drift.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -922,6 +922,6 @@
 | OPEN-SUB-RIDER (D-14) | How the licence rider applies to an agent-operated gym and to distribution | M0 (end of month 3), not an exit gate | Rider unmodified; releases only to allowlisted targets (`registries/distribution_targets.toml`, empty by default; FFOREST-REF-269) | Any external distribution; nothing internal |
-| ADR-NAME-01 | Confirm `fforest-*`, `fforest`, `FFOREST-REF-nnn` (crates.io: `fforest`, `fforest-core` free on 2026-11-28) | M0, week 1 | Names as in spine §S1 | Crate publication only |
+| ADR-NAME-01 | Confirm `fforest-*`, `fforest`, `FFOREST-REF-nnn` (crates.io: `fforest`, `fforest-core` free on 2026-11-28) | M0, week 1 | Names as in §6.1 | Crate publication only |
 | ADR-WEDGE-01 | Confirm the wedge: `Analog-SabinePine-01`, a 10–25k ac East TX / W. LA basket | M0, week 2 | As stated in §5.2 | WP-10 world spec |
 | Host setup | Run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users | M0, month 2 | No receipts; GATE-SEAL-01 cannot run | GATE-SEAL-01's M0 run (BD-087) and every receipt |
-| OPEN-AUTH-8 | Name the root humans for a one-owner deployment | M1 | Owner is the sole root; no delegation | Shadow world at M2 |
+| OPEN-AUTH-8 | Name the root humans for a one-owner deployment | M1 (locks by M2) | Owner is the sole root; no delegation; dual-control classes unavailable (§28.17) | Shadow world and dual-control R3 at M2 |
 | OPEN-FCST-1 / OPEN-AUTH-10 | External witness for anchoring | M0 (interim), M2 (final) | Git-anchor witness, operator-held signed remote | Shadow and Real anchoring |
@@ -930,3 +930,5 @@
 | OPEN-THESIS-2 | Management cost per acre from REIT/TIMO 10-K G&A and the functions it covers: GATE-OPEX-01's benchmark (§1.4; C040) | M1 | Overhead is not ranked first; no operating-cost claim | GATE-OPEX-01 (M3) |
-| OPEN-WOOD-1 (D-12) / OPEN-AUTH-11 / OPEN-FIELD-2 | Which Shadow tenant supplies MVC-2 quotes, slots and crews; the pilot and tenant data agreements | M2 | No executable offer or dispatch machinery; fixed-price checks only | GATE-WOOD-05, Shadow dispatch |
+| OPEN-WOOD-1 (D-12) | Which Shadow tenant supplies MVC-2 quotes, slots and crews | M2 | No executable offer or dispatch machinery; fixed-price checks and outlet shocks only (§17.14) | GATE-WOOD-05, Shadow dispatch |
+| OPEN-FIELD-2 | Tenant field-data agreement for harvester/telematics dialects | M3 | No Shadow field lane (§24.7) | M3 field-lane Shadow ingest; KILL-FIELD-1 at M4 |
+| OPEN-AUTH-11 | Pilot authorization and tenant agreement for L1/L2 promotion | M2 (Shadow) / post-M4 (Real L1/L2) | No L1/L2 pilot; Real mandates closed (§28.17) | GATE-PROMOTE-<class> pilots |
 | OPEN-OBL-3 | Which acts statute requires a human to sign, per jurisdiction | M2 | Every R3 act is a signature act | Mandates in R3 classes |
```

---

### C17 — Fix three claim-ceiling inaccuracies in §40.7 (`registries/claim_ceiling.toml`)

**Rationale.** Because §40.7 generates `registries/claim_ceiling.toml` enforced at render time by `G-CEIL-1` (`FFOREST-REF-492`), every cell must match the milestone's actual exit gates:
1. Row 2 allows *"mill KAs"* at **M1** (`yes`), yet `GATE-MILL-01` and `GATE-MILL-03` do not run until **M2** (`§40.4`).
2. Row 6 grants `fs1-value-nipf` (`FS-1`) unconditionally at M2–M4 without naming its condition gate (`if fs1-value-nipf receipt (BD-248) and GATE-GYM-POSCTL-01`).
3. Row 10 marks Southern aggregate stumpage `no` at M2 and M3 and `descriptive (PM-6)` only at **M4**, contradicting `BD-345` (M1 TTPT forecasts) and `BD-436` (M2 `GATE-LIVE-01` descriptive TTPT report). Allow `descriptive (PM-6)` from M2 onward (`GATE-LIVE-01`), retaining `skill only if n_eff ≥ n_req` at M4.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -1300,3 +1300,3 @@
 | Refusals fire on planted inputs; mirrors complete and hash-verified; the FVS lift reproduces FVS | yes | yes | yes | yes | yes |
-| Known answers exact (KA-1a, KA-2…KA-12; regime, value, woodflow, mill KAs) | partial | yes | yes | yes | yes |
+| Known answers exact (KA-1a, KA-2…KA-12; regime, value, woodflow, mill KAs) | partial | yes (excl. mill KAs) | yes | yes | yes |
 | Policy beats slate across family F at α_i (analog world, receipt) | no | wedge | FS-1 | FS-1, FS-2 | all |
@@ -1304,3 +1304,3 @@
 | Robust-class headroom over the strong slate (modelled levers, §2; never against "never thin", C042) | no | no | if GATE-VALUE-01 | if GATE-VALUE-01 | if GATE-VALUE-01 |
-| Value against a weak family-owner baseline (`fs1-value-nipf`; labelled, never robust headroom) | no | no | FS-1 | FS-1 | FS-1 |
+| Value against a weak family-owner baseline (`fs1-value-nipf`; labelled, never robust headroom) | no | no | if BD-248 + GATE-GYM-POSCTL-01 | if BD-248 + GATE-GYM-POSCTL-01 | if BD-248 + GATE-GYM-POSCTL-01 |
 | Operating cost per acre below the OPEN-THESIS-2 benchmark (FS-1 Shadow, BET-8) | no | no | no | if GATE-OPEX-01 | if GATE-OPEX-01 |
@@ -1308,3 +1308,3 @@
 | Real-world forecast skill | no | no | no | auction lane if GATE-FCST-03 | streams with n_eff ≥ n_req |
-| Southern aggregate stumpage | no | no | no | no | descriptive (PM-6); skill only if n_eff ≥ n_req |
+| Southern aggregate stumpage | no | no | descriptive (PM-6, if GATE-LIVE-01) | descriptive (PM-6) | descriptive (PM-6); skill only if n_eff ≥ n_req |
 | Carbon typed World, Contract or Counterfactual; a Counterfactual is `NotCalibratable` in Real, never verified | no | no | no | yes | yes |
```

---

### C18 — Add typed `FMT-GATE-1` / `FMT-GATEREC-1` schemas to §36.1 and codify WP-08 → WP-13 sole scorer handoff in §41.3

**Rationale.**
1. **Unblocks `BD-007` and `BD-270` (`R2_RULES` §1):** §36.1 describes `FMT-GATE-1` (`registries/gates.toml`) and `FMT-GATEREC-1` (`GateMeasurementRecord`) in prose without defining field names, Rust types, `ClaimType` (§35.1), `GateVerdict`, `synthetic: bool`, or the rejection refusal code when a `synthetic: true` record claims `Reconciliation` (`FFOREST-REF-259`, exit 8) or when `xtask gate record` sees an unexecuted command (exit 8). Defining both structs once in §36.1 prevents schema drift between WP-00 (`BD-007`) and WP-08 (`BD-270`).
2. **Covers `VALIDATION_PROBE_R2.md` Lead row #7 (`BD-432`):** Explicitly record in §41.3's WP-08 → WP-13 interface row that WP-08 (`fforest-verify::scores`, `::monitors`, `::forecast`) is the **sole** scoring and Ville-monitor engine, and WP-13 (`BD-432`) runs as a main-closure batch orchestrator calling WP-08 over promoted snapshots—never a duplicate scorer inside `fforest-ingest`.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -776,6 +776,20 @@
 - **Definitions and records live apart.** `registries/gates.toml` (FMT-GATE-1) holds each definition (id, claim type
   §35.1, threshold, both pass probabilities, milestone, armed kill, alias) and generates the table above. A run
   writes a `GateMeasurementRecord` (FMT-GATEREC-1) to the ledger (§12): gate id, definition digest, run index
   (§36.2), command, input digests, build (Cargo.lock SHA-256), host, measured value, verdict, bead. Records are
   content-addressed and exported to `docs/delivery/`; no verdict is typed into a TOML file. GATE-REG-01 checks that
   each gate of a closed milestone has a PASS or kill record whose definition digest matches the registry.
+
+```rust
+// DESIGN (fforest-verify::gates; xtask gate record writes and validates the exact same schema)
+pub enum GateClaimType { Parity, KnownAnswer, RobustPolicyValue, Reconciliation, Performance } // §35.1
+pub enum GateVerdict { Pass, Fail, Pending, NotRun, Killed }
+pub struct GateDef { pub id: GateId, pub claim_type: GateClaimType, pub milestones: Vec<Milestone>,
+    pub threshold: String, pub p_pass_truth: f64, pub p_pass_alt: f64, pub arms_kills: Vec<KillId>,
+    pub alias_of: Option<GateId>, pub owner_sec: String }                                      // FMT-GATE-1
+pub struct GateMeasurementRecord { pub gate_id: GateId, pub def_digest: Digest32, pub run_index: u32,
+    pub claim_type: GateClaimType, pub command: Vec<String>, pub exit_code: i32, pub output_digest: Digest32,
+    pub input_digests: Vec<Digest32>, pub git_commit: String, pub cargo_lock_sha256: [u8; 32], pub host: String,
+    pub measured: String, pub n: Option<u64>, pub n_eff: Option<f64>, pub synthetic: bool,
+    pub verdict: GateVerdict, pub bead_id: BeadId, pub fix_bead: Option<BeadId> }              // FMT-GATEREC-1
+// Refusals: synthetic && claim_type == Reconciliation -> FFOREST-REF-259 (exit 8); unexecuted command, missing
+// arithmetic or definition-digest mismatch -> exit 8.
+```
 
@@ -1399,3 +1413,3 @@
 | WP-07 | WP-09, WP-10 | `ConfirmationRequest` → receipt, baselines, the KA and PX fixtures |
-| WP-08 | WP-10, WP-13 | Forecast registry, scores, monitors, gate records |
+| WP-08 | WP-10, WP-13 | Forecast registry, sole proper-score/monitor engine (`fforest-verify`, called by WP-13 BD-432 in main—no second scorer in `ingest`), gate records |
 | WP-09 | WP-10, WP-12 | Generated verbs, envelope, robot-docs |
```

---

### C19 — Close remaining lead-chunk self-containment gaps for `BD-006`, `BD-009`, and `BD-271` (§0.4, §35.2, App. H.2 & App. I)

**Rationale.** Three WP-00/WP-08 beads verified in our full-coverage sweep (§3.2) cannot be built from the assembled plan alone because schemas, exit codes, or block allocations live only in prose or external `planning/PLAN_SPINE.md` §S10:
1. **`BD-009` (§0.4 `xtask check-close-reasons`):** §0.4 names the binary without specifying the beads JSONL fields (`{id, status, close_reason}`), the digest/gate-record predicate, or the failure exit code (`exit 8`).
2. **`BD-271` (§35.2 `fforest-verify::testpit`):** §35.2 lists 9 untyped capture-record keys without a struct name, `FMT-*` id, failure exit code (`exit 8`) on self-oracle or digest mismatch, or the e2e script path (`e2e/testpit.sh`).
3. **`BD-006` (Appendix I `registries/refusals.toml` & `xtask check-refusals`):** `BD-006` checks that every code lies inside its owner's spine §S10 block and never uses exit 1, yet the assembled plan omits both the `FMT-REFUSAL-1` row schema and the §S10 block-allocation table (e.g., `515–549` does not appear anywhere in `plan_after_R2.md`). Inlining both into Appendix H.2 / Appendix I removes the external `PLAN_SPINE.md` dependency.

```diff
--- a/planning/reviews/R3_inputs/R3_lead.md
+++ b/planning/reviews/R3_inputs/R3_lead.md
@@ -57,3 +57,6 @@
 documents must say which. A bead may close only with its own evidence (a command, an output digest, a gate
-record); a shared close reason is rejected by `xtask check-close-reasons` (§6, rule L5).
+record); a shared close reason is rejected by `xtask check-close-reasons` (§6, rule L5). Specifically,
+`xtask check-close-reasons` reads the beads JSONL export (`{id, status, close_reason}`) and exits **8** if any
+`status == "closed"` bead lacks either a command plus a hex digest (`[0-9a-f]{16,64}`) or a `FMT-GATEREC-1` id in
+`close_reason`, or shares an identical normalized `close_reason` with another closed bead (BD-009).
 
@@ -609,4 +612,9 @@
   graph of production crates (GATE-ORACLE-01).
-- **Fixture capture record.** `{oracle, version, platform, inputs_digest, outputs_digest, command, captured_by,
-  date, licence}` next to each fixture.
+- **Fixture capture record (`FMT-ORACLE-1`, `fforest-verify::testpit::OracleCaptureRecord`).** Stored next to each
+  content-addressed fixture: `{oracle: String, version: String, platform: String, inputs_digest: Digest32,
+  outputs_digest: Digest32, command: Vec<String>, captured_by: Principal, date: NaiveDate, licence: LicenceId}`.
+  `fforest-verify::testpit` rejects (exit **8**) any fixture whose `oracle` names `fforest*` / `FrankenForestry`
+  (self-oracle violation), or whose recomputed digest mismatches `outputs_digest`; known-answer replicates execute
+  from a recorded seed list, and `e2e/testpit.sh` lists, verifies and replays one fixture with structured JSONL logs
+  (BD-271).
 
@@ -2020,2 +2028,4 @@
 | FMT-GATE-1 | registries/gates.toml gate definitions (threshold, pass probabilities, milestone, armed kill) | 36.1 |
 | FMT-GATEREC-1 | GateMeasurementRecord ledger entry: definition digest, run index, command, build, verdict | 36.1 |
+| FMT-ORACLE-1 | OracleCaptureRecord fixture provenance next to each lab-lane oracle fixture | 35.2 |
+| FMT-REFUSAL-1 | registries/refusals.toml row schema (`code`, `name`, `exit`, `block`, `fix_cmd`, `fix_hint`, `owner_sec`, `status`) | App. I |
 
@@ -2028,10 +2038,24 @@
 **Exit codes** are spine §S10's, stated in §11.4: 0 OK, 2 usage, 3 domain-law refusal, 4 degraded, 5 foundation
 I/O, 6 conflict or stale, 7 safety or authorization, 8 verification failure, 9 outcome unknown (reconcile, never
 retry; §28). Exit 1 is never emitted; franken_accounting's table is translated at the bridge (§25.4).
 
-**Code blocks.**
-- Each part allocates codes inside its own spine block, and Appendix I consolidates them.
-- A retired code keeps its line and points to its replacement; a code is never reused.
-- When two parts describe the same condition, the part that owns the subject keeps the code and the other cites it
-  (R1 rulings).
+**Row schema (`FMT-REFUSAL-1`) & code blocks (inlined from spine §S10; BD-006).** Each row in
+`registries/refusals.toml` carries `{code: u16, name: String, exit: u8, block: String, fix_cmd: Option<String>,
+fix_hint: String, owner_sec: String, status: Active | Retired { replaced_by: u16 }}`. A retired code keeps its line
+and is never reused; when two parts describe the same condition, the owner keeps the code and the other cites it.
+`xtask check-refusals` exits **8** on any duplicate code, `exit == 1`, exit outside `{0,2..9}`, or code outside its
+owner's block:
+
+| Block | Meaning | Owner part / sub-blocks |
+|---|---|---|
+| 100–199 | Domain law & semantic (units, bases, measurand, tails, rights, editions) | II, III |
+| 200–299 | Evidence, data, licence, confidentiality, provenance, staleness | II (`201–249`), V (`250–299` P5B §33) |
+| 300–399 | Authority, mandate, walls, SoD, release (`301–312` B7) | IV |
+| 400–489 | Claim limits (risk, carbon, obligations) | III |
+| 490–499 | Part II claim-limit guards (`490–492`) | II |
+| 500–599 | Integration | III (`501–514` FA), V (`515–549`, `560–599` P5A; `553` P5B live, `550–552`/`554–559` retired) |
+| 600–699 | Gym (invalid/ineligible, power, unreleased outcome, sealed truth) | IV |
+| 700–799 | Forest state, growth and inventory | III (§14) |
```

---

## 3. Full-Coverage Sweep Tables (`R3_RULES.md` §3)

**Coverage statement:** **ADRs checked 2/2; beads checked 55/55** (all 55 beads citing lead-chunk sections/IDs, all WP-10 beads, and all 5 milestone closers `BD-330`, `BD-349`, `BD-348`, `BD-499`, `BD-529`, plus graph/kill/gate audits over all 493 beads in `planning/beads/beads.tsv`).

### 3.1 ADR Sweep (Lead-Owned ADRs: 2/2 checked, 2 fail)

| ADR | Owning § | Failure mode (`R3_RULES` §3 / `R2_RULES` §1–§2) | Proposed fix |
|---|---|---|---|
| `ADR-WEDGE-01` | §5.2 | **Missing rejected alternatives** (zero `*Rejected:*` lines) and omits `C025` US-emphasis vs BC-data trade-off | Implemented in **C06**: add all 4 Brenner-tested rejected alternatives (`H-B5-A`…`H-B5-D`) with 1-line reasons each and cite `C025` |
| `ADR-NAME-01` | §6 (`§0.6` cites `6 / spine S1`) | **Missing in-plan ADR body** (points outside the assembled plan to `planning/PLAN_SPINE.md` §S1; lacks Decision, 2–4 sentence *Why*, and reasoned *Rejected*) | Implemented in **C06**: inline full `ADR-NAME-01` in new `§6.1` with Decision, 3-sentence *Why* (2026-11-28 crates.io check), and 3 reasoned rejections (`ffor-*`, `ffs-*`, `franken-forestry-*`); update `§0.6` and `§39.2` |

### 3.2 Bead Sweep (55/55 checked; 25 fail, 30 pass)

The 30 passing beads in the 55-bead set are: `BD-001`, `BD-029`, `BD-030`, `BD-053`, `BD-087`, `BD-114`, `BD-142`, `BD-190`, `BD-221`, `BD-247`, `BD-248`, `BD-272`, `BD-288`, `BD-299`, `BD-332`, `BD-333`, `BD-334`, `BD-337`, `BD-338`, `BD-339`, `BD-340`, `BD-341`, `BD-343`, `BD-344`, `BD-345`, `BD-347`, `BD-383`, `BD-495`, `BD-503`, `BD-526` (30 pass + 25 fail = **55/55**).

| Bead | WP | Gap kind | Concrete plan/bead failure | Fix (plan section + bead refresh) |
|---|---|---|---|---|
| `BD-002` | WP-00 | External cite | Cites external `Spine §S1` for `ADR-NAME-01`, which has no body in the assembled plan | **C06** inlines `ADR-NAME-01` in §6.1; update `BD-002` to cite `§6.1` (keep `spine §S1` as lineage only) |
| `BD-006` | WP-00 | External cite / schema | Cites external `Spine §S10`; `registries/refusals.toml` has no typed row schema or in-plan block table; trailing `"unit tests pass"` non-outcome | **C19** inlines `FMT-REFUSAL-1` + the full §S10 block table + exit 8 rule in Appendix H.2/Appendix I; update `BD-006` to cite Appendix I and name planted bad-block/exit-1/duplicate fixtures |
| `BD-007` | WP-00 | Undefined type / refusal | `FMT-GATE-1` and `FMT-GATEREC-1` are prose-only in §36.1; unexecuted-command rejection has no exit/refusal code; `"unit tests pass"` | **C18** defines `GateDef` and `GateMeasurementRecord` in §36.1 with exit 8 on unexecuted command; name planted unexecuted-command fixture |
| `BD-008` | WP-00 | Bead lags plan | `xtask check-registries` checks only 6 of 31 registries in Appendix H.1 (`refusals, gates, verbs, lifts, allowlist, upstream_asks`), omitting 25 registries; no exit code on failure | Update `BD-008` to check all registries indexed in Appendix H.1 (incl. `noclaim_allowlist.toml`, `truth_families.toml`, `sod_policy.toml`) and assert exit 8 on planted one-directional rows |
| `BD-009` | WP-00 | Missing spec / refusal | `§0.4` does not define the beads JSONL fields (`close_reason`, `status`), digest regex, or exit code (`exit 8`) for `xtask check-close-reasons` | **C19** specifies the exact JSONL predicate (hex digest `[0-9a-f]{16,64}` or `FMT-GATEREC-1` id, uniqueness across closed beads, exit 8) in §0.4; update `BD-009` to match |
| `BD-026` | WP-00 | Bead lags plan | `GATE-REG-01` run checks only the same 6 stale registries as `BD-008` | Align `BD-026` with all Appendix H.1 registries |
| `BD-092` | WP-03 | Bead lags plan | Registers `251..264` and `551..554` ("All 18 codes"), missing live `265–271` (incl. `269` G-RIDER, `271` MillUniverse) and registering retired `551/552/554` as live! | Update `BD-092` to match Appendix I / §33.6: register `251–271` (`263` retired → `226`) and `553` (`551/552/554` retired tombstones → `267/218/268`) |
| `BD-263` | WP-07 | Math bug / lags plan | Hardcodes stale `82` pairs/condition (independence form, union-bound power `0.788 < 0.80`) and self-defeating `θ = 0` default (`C044`) | Update `BD-263` to **C01**: `J = 8` union-bound `n = 99` pairs/condition (`n = 84` if `J = 4`), primary `θ = 0.5 [A]`, sensitivity `θ = 0, 1.0`, both `θ = 0` KAs |
| `BD-270` | WP-08 | Undefined type / refusal | `GateMeasurementRecord`, `GateClaimType`, `GateVerdict` undefined in §36.1; `synthetic: true` + `Reconciliation` rejection names no refusal code | **C18** defines structs in §36.1 and wires `FFOREST-REF-259` (exit 8) for synthetic reconciliation |
| `BD-271` | WP-08 | Undefined type / refusal | `§35.2` capture record has no Rust struct/`FMT-*` id; self-oracle rejection names no exit/refusal code; e2e script unnamed | **C19** defines `OracleCaptureRecord` (`FMT-ORACLE-1`) in §35.2/App. H.2, requires exit 8 on self-oracle/digest-mismatch fixtures, and names `e2e/testpit.sh` |
| `BD-300` | WP-09 | Plan gap (App. H.1) | Requires schemas for `truth_families.toml` and forestry `sod_policy.toml` in Appendix H.1, but H.1 omits `truth_families.toml` and assigns `sod_policy.toml` to FA | **C15** adds `registries/truth_families.toml` (§27.6) and forestry `registries/sod_policy.toml` (§28.9) to Appendix H.1 (route field schemas to P4) |
| `BD-330` | WP-10 | Closure / critical path | Omits `GATE-SUB-02` (M0 exit gate), omits `KILL-LEDGER-1` (armed by M0 `BD-078`) and `KILL-SUB-RUNTIME` (no bead checks it); M0 chain = 28 work beads (day 84/91, 7 d slack) | **C11–C13**: add `GATE-SUB-02` to §40.2/`gate_beads.tsv`, check `KILL-LEDGER-1` + `KILL-SUB-RUNTIME` at M0, re-route `BD-440..442 → BD-017` and `BD-120 → BD-021,BD-043` (cuts M0 to 23 work beads / day 69) |
| `BD-331` | WP-10 | Bead lags plan | Drops `≥ 200 remeasured pairs` threshold required by §2 BET-5 & §36 `GATE-WEDGE-01`, counts TX+LA instead of TX, and omits `KILL-DATA-01`'s pooled Gulf South FIA fallback | Align `BD-331` verbatim with §2/§36/§33.10: `≥ 20` TX planted-pine county clusters **and** `≥ 200` valid remeasured pairs on one EVALID, TTPT ≤ 50% suppressed, both `KILL-DATA-01` fallback branches |
| `BD-335` | WP-10 | Non-outcome `done_when` | `"wedge woodflow and value known-answer tests pass"` names no concrete fixture values or refusal codes | Add explicit KA values (e.g., KA-1a exact LEV, haul netback) and planted refusals (`FFOREST-REF-266` real mill name, `181` LDAF calibration attempt) |
| `BD-336` | WP-10 | Non-outcome `done_when` | `"ledger identity and value known-answer tests bench_pnw_bc_* pass"` names no concrete fixture outcomes or expected refusal codes | State concrete WA DNR / BC appraisal fixture values and expected refusal codes (e.g., `253` missing OGL-BC NOTICE, `106` unlabelled BF) |
| `BD-342` | WP-10 | Contradicts §27.10 / `610` | Requires `fforest gym qualify` receipt to show per-condition effects/intervals and attribution while claiming outcomes stay sealed until close—contradicting `§27.10` & `FFOREST-REF-610` | Align `BD-342` with **C04**: pre-close receipt returns disposition only (detail query refuses `610`, exit 6); post-`campaign close` receipt unlocks effects, intervals, attribution, and bitwise replay |
| `BD-346` | WP-10 | Incomplete kill check | Runs M1 `GATE-AGENT-01` and records `KILL-SURF-ERGO`, omitting `KILL-CLAIM-1` and `KILL-UNIT-1` (both armed by `GATE-AGENT-01`, zero beads check them!) | Add `KILL-CLAIM-1` (claim-reading failures ≥ 3) and `KILL-UNIT-1` (unit-refusal task failures) decision entries to `BD-346` (and M3 `BD-496`) |
| `BD-348` | WP-10 | Closure / missing kills | Omits M2 `GATE-LIVE-01` (`BD-436`) and M2 `GATE-LIFT-01` L-07 (`BD-188`) from exit list/`gate_beads.tsv`; omits M2 `KILL-DATA-03` (`BD-413`) and `KILL-SUB-CLOSURES` (zero beads check it) | **C11–C12**: add `GATE-LIVE-01` & `GATE-LIFT-01` (L-07) to §40.4/`BD-348`/`gate_beads.tsv`; record `KILL-DATA-03` and `KILL-SUB-CLOSURES` at M2 close |
| `BD-349` | WP-10 | Incomplete gates / kills | `done_when` lists only 7 of 35 M1 gates (re-listing M0 `GATE-WEDGE-01`), and M1 kills `KILL-CLAIM-1`, `KILL-UNIT-1`, `KILL-DET-1`, `KILL-GYM-4` have zero beads checking them | Update `BD-349` to cite all §40.3 M1 exit-gate ledger records and verify recorded dispositions for all M1 kills (including `KILL-DET-1` in `BD-088` and `KILL-GYM-4` in `BD-269`) |
| `BD-418` | WP-12 | Math bug / lags plan | Hardcodes biased log-ratio 90% t-test (`t = 1.363`, actual false-PASS `21.7%` at true arithmetic ratio `0.50`, crashes on zero-cost week) | Update `BD-418` to **C02**: 95% arithmetic-ratio t-test (`t = 1.796`, SD 0.15: planted mean `0.35 → UB = 0.428` PASS, `1.30 → LB = 1.222` KILL, zero-cost week handled, prorated cycles, Newey-West if `ρ̂ > 0.25`) |
| `BD-436` | WP-13 | Closure / missing refusal | `GATE-LIVE-01` omitted from §40.4/`gate_beads.tsv`; `done_when` omits planted `FFOREST-REF-226` claims-beyond-power check | **C11** registers `GATE-LIVE-01` at M2; add `FMT-GATEREC-1` ledger requirement and planted `FFOREST-REF-226` test to `BD-436` (see also **C18** WP-08→WP-13 boundary for `BD-432`) |
| `BD-439` | WP-13 | Stale record wording | Writes `"record PASS in docs/delivery/"` instead of content-addressed `FMT-GATEREC-1` ledger record (§36.1) | Update `BD-439` to write `FMT-GATEREC-1` ledger record exported to `docs/delivery/` |
| `BD-499` | WP-15 | Missing M3 kill re-checks | Omits M3 re-checks of `KILL-CLAIM-1`, `KILL-UNIT-1`, and `KILL-SURF-ERGO` armed by M3 `GATE-AGENT-01` (`BD-496`) | **C12** adds all three kills to §40.5 M3 close; add verification to `BD-499` and `BD-496` |
| `BD-527` | WP-16 | Missing kill check | Field-lane Shadow soak bead omits **`KILL-FIELD-1`** (checked at M4 close per §40.6; zero beads in `beads.tsv` check it!) | Add `KILL-FIELD-1` decision-entry check to `BD-527` |
| `BD-529` | WP-16 | Missing kill & M4 gate | M4 exit bead omits **`KILL-FIELD-1`** and omits M4 **`GATE-LIVE-01`** re-check (§36, §40.6) | **C11** adds `GATE-LIVE-01` to §40.6/`gate_beads.tsv`; add `KILL-FIELD-1` and `GATE-LIVE-01` verification to `BD-529` |

---

## 4. Items for Other Parts (and Repo Scripts)

| Target part / file | Item | Why / Action needed |
|---|---|---|
| **P2 (§11.4, §11.5, §12.6)** | `registries/noclaim_allowlist.toml`, `FMT-REFUSAL-1`, `BD-088` `KILL-DET-1` | Confirm `registries/noclaim_allowlist.toml` schema (pairs with **C15**); align §11.4 with **C19**'s `FMT-REFUSAL-1` row schema (`BD-006`); add `KILL-DET-1` decision-entry check to `BD-088` (`GATE-DET-01` M1). |
| **P4 (§27.6, §27.15, §27.20, §28.9, §28.17, §29.4)** | `truth_families.toml` & `sod_policy.toml` schemas; `KILL-GYM-5` milestone; `GATE-SEAL-01` rate note; `OPEN-AUTH-11` & `KILL-GYM-4` | Define row schemas for `registries/truth_families.toml` (§27.6) and forestry `registries/sod_policy.toml` (§28.9) matching **C15**/`BD-300` (and prefix `registries/` in §29.4 so `assemble_plan.py` validates them); reconcile `KILL-GYM-5` (`§27.20` says `M2` while `ARMS` and `BD-236` say `M1`); remove the contradictory `(0/20 bounds a rate only below 13.9%)` parenthetical on deterministic `GATE-SEAL-01` in §27.20 (violating App. D.6 and `BD-087`); harmonize `OPEN-AUTH-11` deadline (M2 Shadow vs post-M4 Real L1/L2) with **C16**; add `KILL-GYM-4` check to `BD-269` and M3 `KILL-CLAIM-1`/`UNIT-1`/`SURF-ERGO` checks to `BD-496`. |
| **P5A (§30.11, `BD-077`, `BD-440..442`, `BD-446`)** | `KILL-SUB-RUNTIME`, `KILL-SUB-CLOSURES`, critical-path edges | Add `KILL-SUB-RUNTIME` evaluation to `BD-077` (`GATE-SUB-01`) and `KILL-SUB-CLOSURES` check to an M2 bead under `BD-348`; re-route `BD-440..442` from `BD-029` to `BD-017` (**C13**). |
| **P5B (§33.6, §33.9, `BD-092`, `BD-432`)** | `BD-092` retired `551/552/554` & missing `265–271`; `BD-432` orchestration; LA LDAF slug | Refresh `BD-092` to match Appendix I (`251–271`, `553` only); align `BD-432` with **C18** (main-closure orchestrator over WP-08); confirm canonical `source_id` slug for LA LDAF quarterly in `registries/sources.toml` (Journey D **C04**). |
| **P3A (`BD-120`)** | M0 critical-path edge | Re-route `BD-120` (`fforest-landbase` types) from WP-01 exit `BD-059` to named interface beads `BD-021` + `BD-043` (**C13**, cutting M0 critical path 28 → 23 work beads). |
| **Repo scripts (`planning/tools/assemble_plan.py`, `planning/repro/appendix_d.py`, `r2_lead_checks.py`, `planning/beads/gate_beads.tsv`, `README.md`)** | Sync with C01, C02, C11, C12, C13, C15 | Update `assemble_plan.py` `ARMS` (**C12**) and `FA_REGISTRIES` (remove forestry `sod_policy` from FA-only exemption, **C15**); replace stale `0.8**0.25` (`n = 82` / `n = 391`) and log-ratio `GATE-OPEX-01` in `appendix_d.py` and `r2_lead_checks.py` with `r3_lead_verify.py` (**C01**, **C02**); add `GATE-SUB-02` (M0), `GATE-LIVE-01` (M2, M4), and `GATE-LIFT-01` (M2 `BD-188`) to `gate_beads.tsv` (**C11**); add `BD-017` and `BD-043` to `planning/beads/README.md` named interface beads (**C13**). |
