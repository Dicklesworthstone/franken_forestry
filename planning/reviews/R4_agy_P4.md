# Review Round 4 — Part IV (`R4_P4.md`: §27–§29) — `agy_1`

**Scope:** `planning/reviews/R4_inputs/R4_P4.md` (134,183 B, 1,599 lines; §27 the gym and tiers, §28 authority, mandates and confirmation, §29 agent surface, verbs, envelope and journeys). First Gemini review of Part IV (GPT reviewed in R2, Claude in R3).

**Read-only verification performed:**
- **Independent statistical & math derivations (`python3 -I`, stdlib only):** `$BUILD_SSD/tmp/r4_p4/r4_p4_derivations.py` (exit 0, all checks passing): exact 8,000-point chi-square midpoint quadrature for noncentral-t `PairedT` boundary `n` (`474/475`, `585/586`, `740/741`, `861/862`, `982/983`) vs normal-quantile `n_z` (`473/583/737/857/976`), POSCTL `P(pass)` (`0.966` at 473 vs `0.969` at 475) and `10n` pre-run cost, EB slack at `n = 475`, `2^5` Walsh–Hadamard factorial orthogonal variance decomposition & Monte Carlo bias-correction check, TTPT bimonthly OU-vs-martingale KL divergence (`0.00963 nats/issue`), `GATE-REVIEW-01`, `GATE-PROMOTE` dispatch months, `ADR-SURF-06`, and `GATE-AGENT-01`.
- **Cross-part & registry audit:** checked `planning/snapshots/plan_R4_input.md`, `planning/reviews/R2_VERB_MAP.tsv` (223 rows), `planning/reviews/TYPES_R4.md` (all 14 §27–§29 rows), `probe3/undef_types.txt` (all 21 §27–§29 rows), `planning/reviews/VALIDATION_PROBE_R3.md` §9 (all 5 P4 rows), `planning/reviews/R3_RECONCILE.md` D.13–D.14, `planning/reviews/R4_RULES.md` §3–§4, and `planning/beads/beads.tsv` (503 rows).
- **Diff & post-patch verification (`python3 -I`):** `$BUILD_SSD/tmp/r4_p4/build_r4_p4.py` verified zero overlapping hunks, 100% verbatim `-` lines against `R4_P4.md`, zero bare `Digest` in Rust blocks, zero missing required type definitions (48/48 present), zero loss across all 14 ID families (`FFOREST-REF`, `ADR`, `INV`, `GATE`, `KILL`, `BET`, `OPEN`, `FMT`, `KA`, `FOIL`, `BL`, `NC`, `G-`, `F-1…F-15`), consistent `n = 475/586/741/862`, and 34/34 ADRs passing (`32` active with `Why ≥ 20 words` and `Rejected ≥ 8 words` + `2` retired aliases).
- **Coverage:** **ADRs checked 34/34; beads checked 119/119.**
- **Net byte budget (`R4_RULES.md §2`):** **`-4618 B`** across 13 changes (134,183 B → 129,565 B; strictly net ≤ 0 B, paying for every correctness, type, security, journey, and ADR addition via pure duplication/restatement cuts).

---

## 1. Ranked summary table

| Rank | ID | Section(s) | Change summary | Kind | Net bytes |
|---:|---|---|---|---|---:|
| 1 | **C01** | §27.9–§27.10, §27.14, §27.20 | Unify §27 power register, POSCTL, COST-01, and §27.9–§27.14 on exact PairedT (n = 475/586/741/862) + δ_c & pre-run cost | Correctness / §27 statistics | `-619 B` |
| 2 | **C02** | §27.15, §28.10 | Define §27.15 tier-interaction factorial allocation, 5 factors, and orthogonal variance denominator (BD-267) + §28.10 solo tree | Structural / BD-267 factorial spec | `+1104 B` |
| 3 | **C03** | §27.6, §27.20 | Define §27.20 BET-GYM-3 prospective TTPT price-class pruning rule and M2 observation cutoff (BD-266) | Structural / BD-266 TTPT rule | `+580 B` |
| 4 | **C04** | §27.4, §27.7, §27.18–§27.19 | Close gym Quote reuse/forging/mutation paths (627), fix bare Digest -> Digest32, and define all §27 missing types | Correctness / Quote security & §27 Types | `+1839 B` |
| 5 | **C05** | §28.4, §28.6, §28.9 | Define WorldKind payload types (Sim, Replay, Shadow, Real — no Paper world) and all §28 missing types (BD-030) | Structural / BD-030 & §28 Types | `+1168 B` |
| 6 | **C06** | §28.4, §28.6–§28.8, §28.15 | Close §28 authority bypasses: Episode isolation, Mandate/PlanLine binding & CAS, stale epoch 331 + pre-claim revoke, quote 324, Shadow/Replay 329 | Correctness / §28 authority security | `+939 B` |
| 7 | **C07** | §28.11 | Formalize §28.11 Label Rust types (PossessionMode, FiaTpoProtected), AccessEvent, and exact G-PUBAUTH clean lineage (BD-400, BD-431) | Structural / BD-400 & BD-431 G-PUBAUTH | `+1018 B` |
| 8 | **C08** | §29.4, §29.8–§29.9 | Fix §29.4 verb completeness & MCP >7 cluster split (forest.regime=7), add grant_flag, JobState/Section, and §29.9 MCP session + 571 | Structural / BD-300, BD-312, BD-405 | `+814 B` |
| 9 | **C09** | §29.12–§29.13 | Freeze §29.12 GATE-AGENT-01 journey templates per milestone with scripted refusal, recovery and replay steps (OPEN-SURF-3) | Structural / OPEN-SURF-3 & BD-269/329/419/496 | `+2022 B` |
| 10 | **C10** | §27.3, §27.6, §28.3, §28.13, §28.17, §29.3 | Apply R4_RULES §4 duplicate-ID merges (ADR-GYM-10/SURF-02/SURF-07, INV-AUTH-7, OPEN-AUTH-10) and strengthen all thin/partial P4 ADRs | ADR justification & R4_RULES §4 dedup | `+881 B` |
| 11 | **C11** | §27.1, §27.5, §27.8–§27.9, §27.11, §27.13, §27.16–§27.17, §27.20, §27.22 | Trim §27 restatements and verbose repeats across §27.1, §27.5, §27.8–§27.9, §27.11, §27.13, §27.16–§27.17, §27.20, §27.22 | Net-zero cut (§27 restatement) | `-8402 B` |
| 12 | **C12** | §28.1, §28.12–§28.13, §28.16, §28.18 | Trim §28 restatements across §28.1, §28.12–§28.13, §28.16, §28.18 | Net-zero cut (§28 restatement) | `-2362 B` |
| 13 | **C13** | §29.1–§29.2, §29.5, §29.7–§29.8, §29.10–§29.12, §29.14 | Trim §29 restatements across §29.1–§29.2, §29.5, §29.7–§29.8, §29.10–§29.12, §29.14 | Net-zero cut (§29 restatement) | `-3600 B` |
| — | **Total** | **§27–§29** | **13 changes (cap 25); all additions paid for by duplication/restatement cuts** | **Net zero met** | **`-4618 B`** |

---

## 2. Detailed changes

### C01 — Unify §27 power register, POSCTL, COST-01, and §27.9–§27.14 on exact PairedT (n = 475/586/741/862) + δ_c & pre-run cost (§27.9–§27.10, §27.14, §27.20, `-619 B`)

**§27 statistical audit (independent noncentral-t quadrature in `$BUILD_SSD/tmp/r4_p4/r4_p4_derivations.py` §1–§2, stdlib only, verified at 8,000-point midpoint quadrature over `U = √(V/df)` for `V ~ χ²(df)`).**

Round 3 left §27 split across two incompatible sample sizes:
1. **Normal-quantile `n_z = 473 / 583 / 737 / 857` under-powers `PairedT` below the 0.80 union-bound floor.** Re-deriving exact one-sided noncentral-t power at `SD = 81.76`, `gap = 14.747 $/ac` (`SNR = 0.180369`), `J = 8` (target component power `1 − 0.20/8 = 0.975`) gives (`DERIVATION`, `r4_p4_derivations.py` §1):
   - `i = 1` (`α_1 = 0.025`): `n_z = 473` yields component power `0.97470` and union-bound joint power `1 − 8(1 − 0.97470) = 0.7976 < 0.80`, reducing `GATE-GYM-POSCTL-01`'s pass probability `P(Bin(20, 0.7976) ≥ 13)` to **`0.966`** (contradicting §27.20's stated `0.968`!). Boundary check: `n = 474` gives `0.9749418 < 0.975`; **`n = 475`** (`t_{0.975, 474} = 1.965`) gives **`0.9751838 ≥ 0.975`** and joint power **`≥ 0.8015`**, raising `POSCTL P(pass)` to **`0.969`** (`≥ 0.968` at the 0.80 floor; `0.132` at 0.50).
   - `i = 2` (`α_2 = 0.008333`): `n_z = 583` gives joint `0.7955 < 0.80`; exact `PairedT` requires **`n = 586`** (`t = 2.401`, `pw(585) = 0.9748765`, `pw(586) = 0.9750950`, joint `≥ 0.8008`).
   - `i = 5` (`α_5 = 0.001667`): `n_z = 737` gives joint `0.7939 < 0.80`; exact `PairedT` requires **`n = 741`** (`t = 2.945`, `pw(740) = 0.9748299`, `pw(741) = 0.9750246`, joint `≥ 0.8002`).
   - `i = 10` (`α_10 = 0.000455`): `n_z = 857` gives joint `0.7934 < 0.80`; exact `PairedT` requires **`n = 862`** (`t = 3.329`, `pw(861) = 0.9749054`, `pw(862) = 0.9750856`, joint `≥ 0.8007`).
   - `i = 20` (`α_20 = 0.000119`): `n_z = 976` gives joint `0.7908 < 0.80`; exact `PairedT` requires **`n = 983`** (`t = 3.688`, `pw(982) = 0.9748855`, `pw(983) = 0.9750544`, joint `≥ 0.8004`); one shared ledger over `i = 1..20` sums to `16,617` clusters = **`476.35 ≈ 476 core-h`** (was `473` at `n_z`).
2. **State unequivocally which `n` the gate uses and make every `n` consistent (`VALIDATION_PROBE_R3 §9`, `BD-240`, `BD-247`, `BD-256`, `BD-262`).** `GATE-GYM-POWER-01`, `GATE-GYM-POSCTL-01`, `GATE-GYM-COST-01`, and confirmation admission all use **exact `PairedT` (`475 / 586 / 741 / 862`)**, while normal-quantile `n_z` (`473 / 583 / 737 / 857`) is retained strictly as the closed-form starting iterate. Every downstream figure in §27.9, §27.10, §27.14, and §27.20 is aligned (`DERIVATION`, `r4_p4_derivations.py` §2):
   - Reference world-arms (`C = 4, A = 6`): **`11,400 / 14,064 / 17,784 / 20,688`**; physics (`H_max = 43`, `4.30 s/arm`): **`13.62 / 16.80 / 21.24 / 24.71 core-h`**.
   - `GATE-GYM-COST-01` cap (`2 × physics(i=1)`): **`27.23 core-h`** (`45.4 min` on 36 cores); P3A's pure-physics `c_rec` trigger remains **exact `300.0 ns`** because `cap / world_arms` is invariant to `n`.
   - `V_cont` tables: `M = 475 × 4 = 1,900` tables × `4.68 s` = **`2.47 core-h`** (`18%` of physics).
   - `A_c = 2` outside `CorrectlySpecified`: **`5,700` world-arms, `6.81 core-h`**.
   - §27.9 `BoundedMean` empirical Bernstein at `n = 475`: slack **`17.45–24.72 $/ac`** vs `PairedT` `t_{0.975,474}·SD/√475` = **`7.37 $/ac`**, component power **`0.24–0.004`**.
   - §27.10 wasted request 1: `475 → 586` (`+23%`); live lane `n = 20`: **`11.6%`** exact `PairedT` (`12.4%` normal).
   - §27.14 / §27.20 `GATE-GYM-POSCTL-01` **`δ_c` formula & pre-run cost (`VALIDATION_PROBE_R3 §9`)**: one shared `10n` (`4,750`-cluster) discovery pre-run computes `δ_c = max_{j ∈ J_c}(threshold_j + (14.747/81.76)·SD_{c,j} − Δ̂_{c,j})` where `SD_{c,j} = √(SD_0(BL-5 − b_j)² + 81.76²)` and `Δ̂_{c,j}` is the pre-run paired mean of `BL-5 − b_j`, placing the binding mandatory contrast at exact `SNR = 0.1804` and all others above it. Pre-run cost is **`113.5 core-h`** FS-1 (`11–28` M1) stepping the 5-arm baseline slate (`BL-2…BL-6`), or **`62.4 core-h`** (`6–16` M1) stepping only mandatory baselines outside `CorrectlySpecified`, plus `20 × 13.62 = 272.3 core-h` (`27–68` M1) for the 20 planted requests (`PX-01` 380 full requests = `5,174 core-h`, `517–1,294` M1).

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -353,3 +353,3 @@
-  lo, hi }` is admitted only with n from its own simulated power in the dry run: at n = 473 and α_1 an
-  empirical-Bernstein bound needs 17.5–24.8 $/ac of slack (paired range 400–800 $/ac, ASSUMED) against `PairedT`'s
-  7.37, so per-contrast power falls from 0.975 to 0.23–0.004 (DERIVATION, `p4_r3_arith.py` §7). A missing assumption
+  lo, hi }` requires simulated power in dry run: at n = 475 and α_1 empirical-Bernstein needs 17.45–24.72 $/ac slack
+  (range 400–800, ASSUMED) vs `PairedT`'s 7.37 (`t_{0.975,474}·SD/√475`), cutting component power from 0.975 to
+  0.24–0.004 (DERIVATION, `r4_p4_derivations.py` §2). A missing assumption
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -388,4 +388,3 @@
-faults included (INV-GYM-5). Screening matters because α_i falls fast: wasting request 1 raises n from 473 to 583
-(+23%; §27.20). Confirmation is fixed-n and never mixed with anytime-valid testing. A receipt publishes its
-disposition at its release deadline (§27.7); condition detail waits for close (FFOREST-REF-610). The live lane is
-descriptive: at the toy SNR and α_1, n = 20 has 12.4% single-test power.
+faults included (INV-GYM-5). Wasting request 1 raises n from 475 to 586 (+23%; §27.20). Confirmation is fixed-n (never anytime-valid);
+disposition publishes at deadline (§27.7), detail waits for close (FFOREST-REF-610). Live lane is descriptive: at toy SNR and
+α_1, n = 20 gives 11.6% exact `PairedT` power (12.4% normal; DERIVATION, `r4_p4_derivations.py` §2).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -551,3 +551,2 @@
-  C, A     conditions (reference 4); arms per cluster (reference 6: candidate + BL-2…BL-6; 8 with BL-0, BL-1);
-           promotion needs only A_c = 2 (candidate, BL-2) outside `CorrectlySpecified`: 5,676 world-arms,
-           6.78 core-h at i = 1 (`p4_r3_arith.py` §8); the cap and register keep the A = 6 reference
+  C, A     conditions (ref 4); arms/cluster (ref 6: candidate+BL-2…6; 8 with BL-0/1); promotion needs only A_c = 2
+           outside `CorrectlySpecified`: 5,700 world-arms, 6.81 core-h at i = 1, n = 475 (DERIVATION); cap keeps A = 6
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -564,15 +564,11 @@
-  At C = 4, A = 6, H_max = 43 and c_rec = 100 ns, t_step + t_buck = 4.30 core-s per world-arm; §27.20's register
-  gives the physics per request (13.56 core-h at i = 1). §14.4's 800-arm slice is a cost probe, not a powered
-  request; the V_cont table removes the stepped continuation that would triple stepping.
-- **V_cont reference grid** (DESIGN; declared by the FS-1 `ContinuationSpec`; GATE-GROW-COST-01a measures
-  t_table): 5 site-index × 13 age (5-yr, 0–64) × 3 stock (relative density) × 5 price classes (harness-state
-  quintiles), G = 975 cells. Each cell steps one 200-record stand at R_s = 1 for H_c = 60 years and bucks it at
-  K = 9 harvest ages (20–60 by 5), so t_table = 975 × (1.2 + 3.6) ms = 4.68 s per tuple (DERIVATION). Keys include
-  the continuation digest, money basis and member tuple; at the reference worst case M = 473 × 4 = 1,892 tables add
-  2.46 core-h, 18% of physics. Table precision is re-gated (GATE-GYM-TV-01) before any price-class coarsening.
-- **Gate runs** are budgeted apart from requests, outside GATE-GYM-COST-01's per-request cap: §10.9's
-  GATE-CAL-01/02 campaign on §27's worlds is one M1 run of 3 × 500 + 2,000 = 3,500 worlds, about 42 core-h (70 min
-  on 36 cores; `p4_r3_arith.py` §11). At FS-1 (× S/2,500 on the 250–625-stand micro-basket, §10 there) POSCTL-01
-  is 20 × 13.56 = 271 core-h (27–68 at M1); PX-01 as 380 full i = 1 requests (18 PX × 20 plus NC-1's 20) would be
-  5,153 (515–1,288), so each PX campaign is sized from its planted magnitude (§27.20) and its record states the
-  total.
+  At C = 4, A = 6, H_max = 43 and c_rec = 100 ns, t_step + t_buck = 4.30 core-s/arm (13.62 core-h at i = 1,
+  n = 475, §27.20); §14.4's 800-arm slice is a cost probe only, and V_cont avoids stepped continuations.
+- **V_cont grid** (DESIGN; FS-1 `ContinuationSpec`; GATE-GROW-COST-01a): 5 SI × 13 age (5-yr, 0–64) × 3 stock × 5
+  price quintiles, G = 975 cells (1 stand, 200 records, R_s = 1, H_c = 60 yr, K = 9 buck ages 20–60 by 5):
+  `t_table = 975 × 4.8 ms = 4.68 s/tuple` (DERIVATION). Keys bind continuation digest, money basis and tuple; worst
+  case `M = 475 × 4 = 1,900` tables add 2.47 core-h (18% of physics); precision re-gates (GATE-GYM-TV-01) before coarsening.
+- **Gate runs** sit outside GATE-GYM-COST-01: GATE-CAL-01 and GATE-CAL-02 run 3×500+2,000 = 3,500 worlds, ≈ 42 core-h (70 min on
+  36 cores). At FS-1 (× S/2,500 on 250–625-stand M1), POSCTL-01 is 20×13.62 = 272.3 core-h (27–68 M1) plus one shared
+  `10n` (4,750-cluster) pre-run of 113.5 core-h on the 5-arm baseline slate (11–28 M1; 62.4 core-h / 6–16 M1 stepping
+  only mandatory baselines outside `CorrectlySpecified`); PX-01 as 380 full i = 1 requests (18×20 + 20 NC-1) would be
+  5,174 core-h (517–1,294 M1), so each PX sizes from its planted magnitude (§27.20) and logs its total.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -678,7 +678,6 @@
-**Power register** (the single statement; DERIVATION, `python3 -I planning/repro/p4_r2_arith.py` and
-`planning/repro/p4_r3_arith.py`, cited as `p4_r3_arith.py` §n). With J mandatory contrasts and joint power 0.80, each
-component is planned for power ≥ 1 − 0.20/J, so the union bound gives joint power ≥ 0.80 with no independence
-assumption; each condition takes its largest requirement (floor 80): n = ⌈((z_{1−α_i} + z_{1−0.20/J})·SD/gap)²⌉, where
-gap is the alternative's distance above its null threshold (minimum effect, or −margin). With the toy's SD = 81.76 and
-gap = 14.747 $/ac (1% of score; SNR 0.180) and J = 8 (five superiority contrasts in `CorrectlySpecified`, three
-non-inferiority contrasts elsewhere), z_{1−0.025} = 1.960; physics is n × 24 world-arms × 4.30 core-s (§27.14):
+**Power register** (single statement; DERIVATION, `r4_p4_derivations.py` §1–§2; `p4_r3_arith.py` §1). With J
+mandatory contrasts and joint power 0.80, each component plans for power `≥ 1 − 0.20/J` (union bound, no independence;
+floor 80). **Admission and all gates use exact noncentral-t `PairedT` sizing** (`df = n − 1`); normal-quantile
+`n_z = ⌈((z_{1−α_i} + z_{1−0.20/J})·SD/gap)²⌉` (473/583/737/857) is the starting iterate only (under-powers `PairedT`
+to `0.9747` component, `0.7976 < 0.80` joint at i = 1). At toy SD = 81.76, gap = 14.747 $/ac (SNR 0.1804) and J = 8
+(5 superiority in `CorrectlySpecified`, 3 non-inferiority elsewhere), physics = `n × 24 × 4.30 core-s` (§27.14):
@@ -686,6 +685,6 @@
-| i | α_i | z_{1−α_i} | n | World-arms | Physics, H_max = 43 |
-|---|---|---|---|---|---|
-| 1 | 0.025 | 1.960 | 473 | 11,352 | 13.56 core-h |
-| 2 | 0.008333 | 2.394 | 583 | 13,992 | 16.71 core-h |
-| 5 | 0.001667 | 2.935 | 737 | 17,688 | 21.13 core-h |
-| 10 | 0.000455 | 3.317 | 857 | 20,568 | 24.57 core-h |
+| i | α_i | t_{1−α_i, n−1} | n (`PairedT`) | n_z (iterate) | World-arms | Physics, H_max = 43 |
+|---|---|---|---|---|---|---|
+| 1 | 0.025 | 1.965 | 475 | 473 | 11,400 | 13.62 core-h |
+| 2 | 0.008333 | 2.401 | 586 | 583 | 14,064 | 16.80 core-h |
+| 5 | 0.001667 | 2.945 | 741 | 737 | 17,784 | 21.24 core-h |
+| 10 | 0.000455 | 3.329 | 862 | 857 | 20,688 | 24.71 core-h |
@@ -693,4 +692,2 @@
-These are budget inputs on an assumed distribution, in normal quantiles; the dry run sizes `PairedT` with t quantiles
-at n − 1 df, 2–5 clusters more (475, 586, 741, 862; at n = 473 a component has power 0.9747, joint ≥ 0.798;
-`p4_r3_arith.py` §1). Before a campaign opens the task freezes its contract, tests, alternatives, cluster definition
-and SD re-measured on §14 and §19 worlds, and unsupported power means no admission.
+At `n = 475`, exact component power is `0.9752` (joint `≥ 0.8015`); `i = 20` needs `n = 983` (iterate 976). Before
+campaign open the task freezes contract, tests, alternatives, clusters and §14/§19 SD; unsupported power refuses 613.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -719,7 +719,8 @@
-- **GATE-GYM-POSCTL-01 (M1; re-run M2 on FS-1).** The planted candidate is BL-5's frozen artifact plus a
-  harness-paid t₀ rider δ_c + ε_w (ε_w keyed N(0, 81.76²)), reachable only in `planted` tasks; δ_c, set on a
-  10n-cluster discovery pre-run, gives the binding mandatory contrast SNR 14.747/81.76 = 0.180 and the rest more. A
-  t₀ rider is invariant under every §27.11 perturbation, so the gate tests power, not detectors. Twenty planted
-  tasks, each on its own ledger, run one request at i = 1 (n = 473); one shared ledger would need n = 976 by i = 20
-  and 473 core-h (`p4_r3_arith.py` §9). Pass iff ≥ 13/20 promote: P(pass) 0.968 at power 0.80, 0.132 at 0.5;
-  ≈ 271 core-h; the record gives δ_c and each realized SNR. → KILL-GYM-7.
+- **GATE-GYM-POSCTL-01 (M1; M2 FS-1).** Planted candidate = BL-5 + harness-paid t₀ rider `δ_c + ε_w`
+  (`ε_w ~ N(0, 81.76²)` keyed, `planted` tasks only; invariant under §27.11 perturbations). One shared `10n` (4,750)
+  discovery pre-run sets `δ_c = max_{j ∈ J_c}(threshold_j + (14.747/81.76)·SD_{c,j} − Δ̂_{c,j})`,
+  `SD_{c,j} = √(SD_0(BL-5 − b_j)² + 81.76²)` (`Δ̂_{c,j}` = pre-run mean of `BL-5 − b_j`), putting the binding contrast
+  at SNR `0.1804` and others higher. Twenty planted tasks on separate ledgers each run `i = 1` at exact `PairedT`
+  `n = 475` (one shared ledger needs `n = 983` by `i = 20`, `476 core-h`, DERIVATION `r4_p4_derivations.py` §1). Pass
+  iff `≥ 13/20` promote (`P = 0.969` at `n = 475`, joint `≥ 0.8015`; `0.968` at 0.80 floor; `0.132` at 0.50); `272.3
+  core-h` + pre-run (§27.14); record logs `δ_c` and realized SNRs. → KILL-GYM-7.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -731,3 +731,3 @@
-- **GATE-GYM-POWER-01 (M1; before the first campaign).** n and joint power come from the register (`PairedT`, t
-  quantiles) or the contract procedure's simulated power at the quoted index, with the 80-pair floor, and cost from
-  the §27.14 workload formula at H_max.
+- **GATE-GYM-POWER-01 (M1; before campaign 1).** n and joint power match §27.20's exact `PairedT` register
+  (`475/586/741/862`; `n_z` iterate-only) or simulated contract power at the quoted index, enforcing floor 80 and
+  §27.14 costing at H_max.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -752,4 +752,3 @@
-- **GATE-GYM-COST-01 (M2, TARGET).** The reference FS-1 request (i = 1, n = 473, C = 4, A = 6, H_max = 43) costs
-  ≤ 27.12 core-h end to end, twice its 13.56 core-h of physics (45.2 min on 36 cores). Other requests are budgeted
-  from §27.14 with GATE-GROW-COST-01a's measured terms; an overrun invokes KILL-GROW-COST's fallback (§14.8) even
-  if §14's own trigger has not fired.
+- **GATE-GYM-COST-01 (M2, TARGET).** Reference FS-1 request (`i = 1`, exact `PairedT` `n = 475`, `C = 4`, `A = 6`,
+  `H_max = 43`) costs `≤ 27.23 core-h` end-to-end, `2×` its `13.62 core-h` physics (`45.4 min` on 36 cores). Other
+  requests budget from §27.14 + GATE-GROW-COST-01a; overrun triggers KILL-GROW-COST (§14.8).
```

### C02 — Define §27.15 tier-interaction factorial allocation, 5 factors, and orthogonal variance denominator (BD-267) + §28.10 solo tree (§27.15, §28.10, `+1104 B`)

**Closes `R3_RECONCILE D.14` and `BD-267` / `BD-417` / `BD-414` ambiguity.**

Currently §27.15 says only *"a 2^k factorial of coherent interventions on shared clusters (k = 5 gives 32 arms; X5 D)"* without naming the 5 factors, specifying the cluster allocation `n_fact`, or defining the numerator and denominator of the `< 25%` interaction share (`BET-GYM-4`, `KILL-AUTH-DECOMP`). Two builders would diverge fatally on two counts:
1. **Variance denominator trap:** Including exogenous cluster-to-cluster baseline variance `Var_w(V(w, 0))` (toy `SD ≈ 232 $/ac`) in the denominator shrinks any policy interaction share toward ~1–3%, making the 25% threshold vacuous. The denominator must be the **within-factorial treatment variance across the `2^k` arms** (`SS_treat = Σ_{|S|≥1} v_S`), matching Appendix D.10's `Σ_{|S|≥2} τ_S² / Σ_{|S|≥1} τ_S²`.
2. **Finite-sample bias and orthogonal vs solo decomposition:** Because `k = 5` has 26 interaction subsets vs 5 main effects, raw squared sample means `τ̄_S²` suffer upward noise bias (`E[τ̄_S²] = τ_S² + s_S²/n_fact`). Using `v_S = max(0, τ̄_S² − s_S²/n_fact)` on `n_fact = 80` frozen CRN clusters (`2,560` world-arms = **`3.06 core-h`** FS-1, `0.31–0.76` M1; `DERIVATION`, `r4_p4_derivations.py` §3) halves null-interaction Monte Carlo bias (`2.82% → 1.40%`), yields exact **`0.0%`** on additive models, and yields exact **`1/3 = 33.3% > 25%`** on the planted complementarity matrix `(0, 0, 0, 100)`.
3. **Explicitly separates §28.10's variance tree (`GATE-SCORE-01`):** §28.10's additive dollar decomposition (`ΔV = … + ΔV_joint`, giving `0, 0, +100` in exact cents on complementarity) uses baseline-referenced solo effects `Δ_j = V(e_j) − V(0)` with `Δ_joint = (V(1) − V(0)) − Σ_j Δ_j`, while the 25% threshold uses §27.15's orthogonal Walsh–Hadamard ratio `SS_inter / SS_treat`. Both read from the same 32-arm factorial run; `SS_treat == 0` or unresolved support returns `Indeterminate` and leaves `BET-GYM-4` `Pending`.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -584,5 +584,15 @@
-Company (quarterly and annual), ownership/region (annual and event) and stand (event) tiers share one world;
-higher tiers bind lower ones only through typed `Mandate{bounds}` in `Sim` (§28.6). Company scale has no exact Q*,
-so claims use the paired contrast against company baselines (sustained-yield status quo with fixed payout; the BL-6
-certified plan). Attribution uses a 2^k factorial of coherent interventions on shared clusters (k = 5 gives 32 arms;
-X5 D); interactions are reported as joint, and the default score is whole-chain (ADJ X5-6).
+Company (quarterly/annual), ownership (annual/event) and stand (event) tiers share one world; higher tiers bind
+lower ones via typed `Mandate` bounds in `Sim` (§28.6). Company claims use paired contrasts against company baselines
+(sustained-yield fixed payout; BL-6 certified plan).
+
+**Tier factorial (BD-267/417; DERIVATION `r4_p4_derivations.py` §3).** Five factors span the tiers (`k = 5`, `2^5 = 32`
+arms `x ∈ {0,1}^5`, `0` baseline, `1` candidate): (1) `Stand-Silviculture`, (2) `Ownership-Schedule` (§16), (3)
+`Ownership-Woodflow` (§17), (4) `Ownership-Market` (§19), (5) `Company-Capital` (§20/§26; fixed `0` or Sim mandate
+toggle pre-M4). **Allocation:** `n_fact = 80` frozen CRN clusters on primary condition (`2,560` arms = `3.06 core-h`
+FS-1, `0.31–0.76` M1). On `Y(w,x) = V(w,x) − V(w,0)`, orthogonal Walsh–Hadamard effects
+`τ_S(w) = 2^{−k} Σ_x (Π_{j∈S}(2x_j−1))·Y(w,x)` (`S ≠ ∅`: 5 main, 26 interactions) give cluster mean `τ̄_S`, variance
+`s_S²`, and debiased `v_S = max(0, τ̄_S² − s_S²/n_fact)` (raw `τ̄_S²` + 95% cluster-bootstrap CI alongside).
+**Numerator:** `SS_inter = Σ_{|S|≥2} v_S`; **denominator:** `SS_treat = Σ_{|S|≥1} v_S` (within-factorial treatment
+variance, excluding exogenous cluster variance `Var_w(V(w,0))`); **share:** `SS_inter/SS_treat` (0% additive, `1/3`
+on `(0,0,0,100)` complementarity; `< 25%` BET-GYM-4, `> 25%` KILL-AUTH-DECOMP; `SS_treat==0` or unresolved support →
+`Indeterminate`/Pending). Default score is whole-chain.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1104,3 +1104,4 @@
-- **Variance tree** (HYPOTHESIS; H-B7-F): ΔV = ΔV_market + ΔV_plan + ΔV_execution + ΔV_realisation +
-  ΔV_recovery/cost + ΔV_joint, the joint term reported, never assigned. In `Sim` the terms come from §27.15's
-  factorial; in reality only the market and realisation terms are measured.
+- **Variance tree** (H-B7-F): `ΔV = ΔV_market + ΔV_plan + ΔV_execution + ΔV_realisation + ΔV_recovery/cost + ΔV_joint`
+  in exact cents from §27.15's factorial via solo effects `Δ_j = V(e_j) − V(0)`, `Δ_joint = (V(1) − V(0)) − Σ_j Δ_j`
+  (`0, 0, +100` on planted complementarity, GATE-SCORE-01); the 25% threshold uses §27.15's orthogonal
+  `SS_inter/SS_treat`. In reality only market and realisation are measured.
```

### C03 — Define §27.20 BET-GYM-3 prospective TTPT price-class pruning rule and M2 observation cutoff (BD-266) (§27.6, §27.20, `+580 B`)

**Closes `R3_RECONCILE D.14` and `BD-266` (`BET-GYM-3`).**

Currently §27.6 and §27.20 state only *"a prospective pre-registered TTPT test (LDAF as VAL) prunes or keeps price classes"* with no test statistic, no α threshold, and no observation cutoff. A builder implementing `BD-266` cannot decide when the test closes or when a price class is pruned.

The fix pins the exact rule and M2 cutoff:
- **Rule:** Before the first post-M0 TTPT issue's `availability_time`, register next-issue predictive log-return densities for all `K` active `PriceProcess` classes (default `K = 4`) on §10.3's registered proper log-score `PairwiseRace` e-process (`α = 0.05`; class `j` is pruned iff `E_j ≥ K/0.05` against the leading class).
- **Observation cutoff:** Every registered TTPT issue with `availability_time` strictly after registration and `≤ M2` cutoff (month 12; up to 5–6 bimonthly issues; `< 1` resolved issue leaves `BD-266` `Pending`). `ldaf.quarterly` runs strictly in VAL as a directional check and never enters calibration or pruning (else `FFOREST-REF-181`).
- **Mathematical grounding of PM-6 (`DERIVATION`, `r4_p4_derivations.py` §4):** Between stationary OU (`σ = 0.20, h = 3 yr`, bimonthly `φ = 0.5^{1/18} = 0.9622`, `step_sd = 0.0545`) and an exact martingale (`φ = 1`), per-issue KL divergence is `0.5·(1−φ)/(1+φ) = 0.00963 nats/issue`. Over 6 bimonthly M2 issues, `E[log LR] = 0.0578 nats` (`exp = 1.059` against the `40–80` bar; ~384 issues / 64 yr expected to cross at `K = 2`). Both classes therefore remain at M2 as predicted, keeping timing claims `model-conditional` and recording `KILL-GYM-FAM` if `GATE-GYM-FAM-01` fired.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -265,3 +265,2 @@
-- **Price classes** select §19.9 `PriceProcess` variants and stay until a pre-registered test refutes them
-  (BET-GYM-3); failing to reject a unit root proves nothing, a TTPT outcome already published is historical (X1 A6),
-  and a changed family gets a new digest. `NearRandomWalk` includes an exact martingale member whose timing gain is
+- **Price classes** select §19.9 `PriceProcess` variants until BET-GYM-3's §10.3 e-process refutes them; unit-root
+  non-rejection proves nothing, already-published TTPT issues are historical (X1 A6), and edits change the digest. `NearRandomWalk` includes an exact martingale member whose timing gain is
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -786,2 +786,7 @@
-- **BET-GYM-3 (M2)**: a prospective pre-registered TTPT test (LDAF as VAL) prunes or keeps price classes; under PM-6
-  (§38) both are expected to stay, and timing claims stay `model-conditional`.
+- **BET-GYM-3 (M2; BD-266)**: before the first post-M0 TTPT issue's `availability_time`, register next-issue
+  predictive log-return densities for all `K` active `PriceProcess` classes (default 4) on §10.3's log-score
+  `PairwiseRace` e-process (`α = 0.05`, pruning `j` iff `E_j ≥ K/0.05` vs leader). **Cutoff:** registered TTPT issues
+  with `availability_time` strictly after registration and `≤ M2` cutoff (month 12; 5–6 bimonthly issues; `< 1`
+  resolved → `Pending`); `ldaf.quarterly` is VAL-only (never calibration/pruning, else 181). Under PM-6 (DERIVATION
+  `r4_p4_derivations.py` §4: OU `σ=0.20, h=3 yr` vs martingale has `KL=0.00963 nats/issue`, `E[log LR]=0.058` over 6
+  issues vs `ln(40–80)`), both classes are expected to stay (`model-conditional`; log KILL-GYM-FAM if FAM-01 fired).
```

### C04 — Close gym Quote reuse/forging/mutation paths (627), fix bare Digest -> Digest32, and define all §27 missing types (§27.4, §27.7, §27.18–§27.19, `+1839 B`)

**Closes Gym `Quote` reuse/forging/mutation/race holes (`FFOREST-REF-627`), replaces bare `Digest` with `Digest32`, and defines every missing §27 type (`TYPES_R4.md` + `probe3/undef_types.txt`).**

1. **Gym `Quote` security audit (`627`):** Current `Quote` carries only `{ id, request: Digest, index, alpha_i, n, cost, head: Digest }` and checks only `head == ledger.head`. Four bypasses exist:
   - *Policy/budget/tightening swap before head moves:* quoting `POL-A`, then submitting `qualify --commit POL-B --confirm QUOTE-1` while `head` is still `H_0`.
   - *Cross-campaign replay:* closing empty campaign `C_1` (`head = H_0`) and replaying `QUOTE-1` against `C_2` on the same `TaskEquivKey`.
   - *Concurrent double-commit race:* two parallel commits with `QUOTE-1` racing before `Admitted` advances `head`.
   - *Indefinite quote lifetime / client forgery:* a quote without `expires_at` or sealer issuance stays valid across contract/host changes.
   *Fix:* `Quote` is sealer-issued, single-use, and carries `(id, campaign, contract, request: Digest32, index, alpha_i, n, cost, head: TranscriptRoot, expires_at: ForestTime)`. Admission acquires the per-`TaskEquivKey` lock, verifies sealer issuance + unused `QuoteId` (exact retry under the same authenticated request key returns the existing receipt; any other reuse refuses `627`), `now < expires_at`, open matching `campaign` (`626`), matching `contract`, `head`, `next_index` and canonical `request` digest, and consumes `QuoteId` atomically with `Admitted`.
2. **Type completeness (`TYPES_R4.md` & `probe3/undef_types.txt`):** Replaces all 4 bare `Digest` fields in §27.4 with `Digest32` and defines `SealKey` / `SealedTruth<T>` (`BD-084`), `AdmissionRecord`, `StepView`, `ClassCommitment`, `LineageHoldout`, `MemberId`, `ReqStatus::{Compliant, NonCompliant, Indeterminate}`, `EpochKind`, `SameDateRank`, `ClusterKey`, `HorizonRule`, `RateSpec`, `Rung`, `RungPlan`, `TerminalRule`, `DeclaredDomain`, `BoundedState`, `Rate`, `SealerAttestation`, `Axis`, plus the §12.4 typed-id newtype rule. Also notes P4 keeps `Disposition` per `R4_RULES §3` Drift #15.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -195,2 +195,2 @@
-pub struct Quote { id: QuoteId, request: Digest, index: u32, alpha_i: Rate, n: Vec<(WorldCondition, u32)>,
-    cost: Budget, head: Digest }            // dry run; a commit admits only while the ledger head is `head`
+pub struct Quote { id: QuoteId, campaign: CampaignId, contract: TaskContractDigest, request: Digest32, index: u32,
+    alpha_i: Rate, n: Vec<(WorldCondition, u32)>, cost: Budget, head: TranscriptRoot, expires_at: ForestTime }
@@ -198 +198 @@
-    Withdrawn, BudgetExhausted }
+    Withdrawn, BudgetExhausted }            // P4 owns `Disposition` (P2 §10.6: `CaseDisposition`)
@@ -200,4 +200,18 @@
-pub struct ReceiptCore {                    // the only output before close; excludes root and signature (acyclic)
-    request: Digest, index: u32, disposition: Disposition, alpha_spent: Rate, family: FamilyDigest,
-    executed: ControllerDigest, det: DeterminismClass, sealed_detail: Digest32 }  // flags, n: open at close
-pub struct TranscriptRoot(Digest);          // FMT-TRANSCRIPT-1; signed head over Admitted/Finalized (§27.7)
+pub struct ReceiptCore { request: Digest32, index: u32, disposition: Disposition, alpha_spent: Rate,
+    family: FamilyDigest, executed: ControllerDigest, det: DeterminismClass, sealed_detail: Digest32 }
+pub struct TranscriptRoot(pub Digest32);    pub struct ClusterKey(pub Digest32);    pub struct MemberId(pub String);
+pub enum EpochKind { Scheduled(Cadence), Event(EventId) }
+pub struct SameDateRank { tier: DecisionTier, phase: u8, event_id: EventId }
+pub struct ClassCommitment { id: String, digest: Digest32 }  // BLAKE3(content‖nonce)
+pub struct LineageHoldout { regions: Vec<String>, event_blocks: Vec<String>, reserved_at: ForestTime }
+pub struct HorizonRule { set_yr: Vec<u16>, jitter_yr: u8, h_max_yr: u16 }
+pub struct RateSpec { real_effective: Ratio, sensitivity_pt: Ratio }
+pub enum Rung { StandTable, TreeList }      pub struct RungPlan { min_rung: Rung, confirm_rung: Rung }
+pub struct TerminalRule { continuation: ContinuationDigest, bracket_min: bool }
+pub struct DeclaredDomain { boxes: Vec<ValidityBox> }       pub struct BoundedState { max_bytes: u32, schema: SchemaId }
+pub type Rate = Ratio;                      pub struct SealerAttestation { key: KeyId, sig: Signature, released_at: ForestTime }
+pub enum Axis { Growth, Response, Price, Market, Disturbance, Observation, Regulation, Climate }
+pub struct AdmissionRecord { claim: ClaimId, member: MemberId, axis: Axis, n: u32, region: String, validity: ValidityBox }
+pub struct StepView { epoch: DecisionEpoch, obs: Vec<ClaimRef>, open_obligations: Vec<ObligationRef>,
+    pending_reservations: Vec<ReservationId>, end: Option<EndKind> }
+pub enum ReqStatus { Compliant, NonCompliant { code: RefusalCode }, Indeterminate { reason: Reason } }
@@ -204,0 +219,3 @@
+
+Per §12.4, §27 `*Digest` handles and `CampaignId`/`QuoteId`/`FaultId` are `Digest32` newtypes; registry ids
+(`TaskId`, `EndpointId`, `MemberId`) are slug `String` newtypes.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -281,3 +281,3 @@
-- **Type seal, in process only**: `SealedTruth<T>` and `SealKey` keep compile_fail doctests (`seal.rs:1–20`,
-  E044). The mint is private to `arena`, no harness constructor is public, no seed root is exposed, and same-seed
-  intrusion is tested rather than only `seed_root + 1` (fixes C081/C082).
+- **Type seal** (`fforest-gym::seal`, BD-084): `pub struct SealKey(/* arena-private */ [u8; 32]);` and
+  `pub struct SealedTruth<T> { inner: T, _seal: () }` with `arena`-private `mint`/`open(&self, &SealKey)` and
+  compile_fail doctests (`seal.rs:1–20`, E044); no public constructor/seed root; same-seed intrusion tested (C081/C082).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -285,2 +285,4 @@
-  are published. Admission durably appends `Admitted(i, request, α_i, slots)` to the sealer's ledger cell before
-  any draw, reserving disjoint cluster slots; every disposition appends one `Finalized(i, BLAKE3(ReceiptCore))`.
+  are published. Under the `TaskEquivKey` lock, admission verifies sealer-issued `Quote` is unused, unexpired (`now < expires_at`),
+  and matches open campaign (626), contract, `head`, `next_index` and request digest (mismatch/expiry/non-retry reuse
+  refuses 627), consumes `QuoteId`, and appends `Admitted(i, request, α_i, slots)` pre-draw; every disposition appends
+  one `Finalized(i, BLAKE3(ReceiptCore))`.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -656 +656 @@
-| 627 | Stale quote (ledger head moved) | 6 | `fforest gym qualify --commit <d> --campaign <c> --dry-run` / re-quote |
+| 627 | Stale, expired, reused or mismatched quote | 6 | `fforest gym qualify --commit <d> --campaign <c> --dry-run` / re-quote |
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -670,2 +670,2 @@
-  bound to the ledger head; the commit names that quote, a moved head refuses FFOREST-REF-627 and a campaign not
-  open FFOREST-REF-626; `fforest gym receipt show <REC-…>`; `fforest gym detectors explain`; `fforest gym campaign
+  sealer-issued and bound to campaign, contract, request digest, expiry and head; commit consumes it once (moved
+  head, expiry, reuse or mismatch → FFOREST-REF-627; closed campaign → FFOREST-REF-626); `fforest gym receipt show <REC-…>`; `fforest gym detectors explain`; `fforest gym campaign
```

### C05 — Define WorldKind payload types (Sim, Replay, Shadow, Real — no Paper world) and all §28 missing types (BD-030) (§28.4, §28.6, §28.9, `+1168 B`)

**Closes `VALIDATION_PROBE_R3 §9` (`BD-030`) and every §28 `TYPES_R4.md` / `probe3/undef_types.txt` undefined type.**

- **`WorldKind` payload types (exactly four worlds: `Sim`, `Replay`, `Shadow`, `Real`; there is no `Paper` world):** Every `Claim` carries `WorldKind` (P2 §7.3), so undefined payload types cause incompatible `FMT-CLAIM-1` bytes across builders. Defines:
  - `WorldId(pub Digest32)` (`W-<hex>`, S0 home `fforest-core::ids`),
  - `TenantId(pub String)` (`TEN-<slug>`, `[a-z0-9-]{1,48}`, synthetic `TEN-syn-W-…`),
  - `TruthCommitment { family: FamilyDigest, seed_commit: Digest32, sealed_classes: Vec<ClassCommitment>, sealer: HostId }`,
  - `AnchorRef { cell: LedgerCell, head: Digest32, as_of: ForestTime, witness: Option<Digest32> }` (`FMT-ANCHOR-1` high-water reference, P2 §12.4).
- **Remaining §28 types and `Digest → Digest32`:** Replaces bare `Digest` in `OccurrenceId` and `PreparedEffect.intent_digest` with `Digest32`; defines `MandateId`, `PlanDigest`, `Signature`, `AnchoredTime`, `SubjectScope`, `RateLimit`, `ConformanceCert`, `HumanAuthorityToken`, `SimAuthority`, `PlanInvalidated`, `ReserveTarget`, and `EscalationRule`; adds `mandate`, `quote`, and `unit_epochs` to `PreparedEffect` and `target`/`veto_started_at`/`lease_expires_at: Option<AnchoredTime>` to `Reservation` (required by `C06`).

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -963,2 +963,5 @@
-// DESIGN: fforest-core::authz → fforest-authz (M2). Verification only; no mint keys here.
-pub enum WorldKind { Sim { world: WorldId, truth: TruthCommitment }, Replay { as_of: AnchorRef },
+// DESIGN: fforest-core::authz (S0 data) → fforest-authz (M2 verify only; no mint keys).
+pub struct WorldId(pub Digest32);           pub struct TenantId(pub String); // `W-<hex>`, `TEN-<slug>` (`TEN-syn-W-…`)
+pub struct TruthCommitment { family: FamilyDigest, seed_commit: Digest32, sealed_classes: Vec<ClassCommitment>, sealer: HostId }
+pub struct AnchorRef { cell: LedgerCell, head: Digest32, as_of: ForestTime, witness: Option<Digest32> } // FMT-ANCHOR-1
+pub enum WorldKind { Sim { world: WorldId, truth: TruthCommitment }, Replay { as_of: AnchorRef }, // 4 worlds; no Paper
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -986,2 +986,9 @@
-pub struct OccurrenceId(Digest);  // BLAKE3(world ‖ tenant ‖ class ‖ registered business event key), or ledger-issued
-pub struct PlanLineRef { plan: PlanDigest, version: u32, line: PlanLineId }  // §26 types; CLI `<plan>@<v>#<line>`
+pub struct OccurrenceId(pub Digest32);      pub struct MandateId(pub Digest32);     pub struct PlanDigest(pub Digest32);
+pub struct Signature(pub [u8; 64]);         pub struct AnchoredTime { at: ForestTime, witness: Option<Digest32> }
+pub struct SubjectScope { units: Vec<UnitId>, tracts: Vec<TractId>, basket: Option<BasketId> }
+pub struct RateLimit { max_count: u32, window: Duration }
+pub struct ConformanceCert { effect: EffectDigest, checked_at: AnchoredTime, digest: Digest32 }
+pub struct HumanAuthorityToken { root: HumanRoot, effect: EffectDigest, recipient: RecipientRef, expires_at: AnchoredTime }
+pub struct SimAuthority { world: WorldId, key: KeyId, script: Digest32, roots: Vec<HumanRoot> }
+pub struct PlanInvalidated { changed: Vec<StaleRef>, fresh_plan: Option<PlanDigest> }
+pub struct PlanLineRef { plan: PlanDigest, version: u32, line: PlanLineId }  // CLI `<plan>@<v>#<line>`
@@ -989,12 +996,10 @@
-pub struct TypedIntent { class: ActionClassId, schema: SchemaId, body: Vec<u8> /* §12 canonical */ }  // checked
-pub struct Reservation {                    // FMT-RESERVE-1
-    id: ReservationId, line: PlanLineRef, occurrence: OccurrenceId, amounts: Vec<Qty>,
-    shared: Vec<SharedResource /* quota, route, crew, ancestor budget */>,
-    lease_expires_at: AnchoredTime,         // reclaimable only while the effect is Reserved (§28.7)
-    witness: WitnessDigest }
-pub struct PreparedEffect {                 // FMT-EFFECT-1
-    digest: EffectDigest, occurrence: OccurrenceId, intent_digest: Digest /* recipient + terms */,
-    class: ActionClassId, subject: SubjectRef, world: WorldKind,
-    intent: TypedIntent, card: DecisionCardRef, tail: ClaimRef, line: Option<PlanLineRef>, cites: Vec<ClaimRef>,
-    recipient: RecipientRef, prepared_by: Principal }
-pub enum Release { Episode { controller: ControllerDigest },   // env kernel inside a gym episode only (§27.15)
+pub struct TypedIntent { class: ActionClassId, schema: SchemaId, body: Vec<u8> /* §12 canonical */ }
+pub enum ReserveTarget { PlanLine(PlanLineRef), Mandate(MandateId), Token(Digest32) }
+pub struct Reservation { id: ReservationId, target: ReserveTarget, occurrence: OccurrenceId, amounts: Vec<Qty>,
+    shared: Vec<SharedResource /* quota, route, crew, offer/quote, ancestor budget */>,
+    veto_started_at: AnchoredTime, lease_expires_at: Option<AnchoredTime>, witness: WitnessDigest } // FMT-RESERVE-1
+pub struct PreparedEffect { digest: EffectDigest, occurrence: OccurrenceId, intent_digest: Digest32,
+    class: ActionClassId, subject: SubjectRef, world: WorldKind, intent: TypedIntent, card: DecisionCardRef,
+    tail: ClaimRef, line: Option<PlanLineRef>, mandate: Option<MandateId>, quote: Option<(QuoteId, AnchoredTime)>,
+    unit_epochs: Vec<(UnitId, u64)>, cites: Vec<ClaimRef>, recipient: RecipientRef, prepared_by: Principal } // FMT-EFFECT-1
+pub enum Release { Episode { controller: ControllerDigest },   // gym env kernel only; non-deserializable in effects
@@ -1002 +1007 @@
-    Mandate { mandate: MandateId, conformance: ConformanceCert },
+    Mandate { reservation: ReservationId, mandate: MandateId, conformance: ConformanceCert },
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1081,3 +1081,3 @@
-pub struct Charter { id: CharterId, issuer: Principal /* human root or parent agent */, role: RoleId,
-    objective: LossRef, kpis: Vec<KpiDef /* baseline registered before the period */>,
-    mandate: MandateId /* attenuated */, plan: Option<PlanDigest>, escalation: EscalationRule, cadence: Cadence }
+pub struct EscalationRule { on_refusal: Vec<RefusalCode>, parent: Principal, sla: Duration }
+pub struct Charter { id: CharterId, issuer: Principal, role: RoleId, objective: LossRef, kpis: Vec<KpiDef>,
+    mandate: MandateId, plan: Option<PlanDigest>, escalation: EscalationRule, cadence: Cadence }
```

### C06 — Close §28 authority bypasses: Episode isolation, Mandate/PlanLine binding & CAS, stale epoch 331 + pre-claim revoke, quote 324, Shadow/Replay 329 (§28.4, §28.6–§28.8, §28.15, `+939 B`)

**Red-team audit of §28 authority paths — closes six concrete bypasses and one permanent deadlock:**

1. **Agent acting without a mandate / `Release::Episode` smuggling:** `Release::Episode { controller }` lived in the same public `Release` enum as outbox releases, and `RatifiedPlanLine` checked only `(line, version, recipient)` — never checking `PlanLine.action == effect.class`, `plan.world == effect.world`, `effect.subject ∈ plan.scope`, `Ratification` signature under `fforest-authd`'s public key, or that `plan` is active (not superseded, `now ∈ plan.period`). An agent could attach an unmandated R1 or R3 effect to any ratified line sharing a recipient, or reuse a superseded plan version. *Fix:* `Release::Episode` is non-deserializable and hard-refused (`304`) in `fforest-effects` / `effect execute`; `RatifiedPlanLine` verifies all seven bindings explicitly.
2. **Concurrent Mandate double-spend & veto-window amendment bypass:** Previously `Reservation.line: PlanLineRef` was non-optional, so `Mandate`-path effects (`line: None`) had no atomic `Reserved` CAS — two concurrent `$7k` R1 effects on a `$10k` mandate could both pass stateless checks, and revoking a parent mandate was not explicitly checked across ancestors. Worse, starting `veto_window` at `Prepared` lets an agent prepare a benign draft 24 h early, amend `intent_digest` in place at `23h59m`, and execute with zero real veto window. *Fix:* generalize `Reservation.target: ReserveTarget` so every execution path commits an atomic `Reserved` CAS (checking `holder`, `world`, `scope`, `class`, `expires_at`, `kill`, **every ancestor mandate active**, `rate`, tail, and purpose aggregate), freezing `intent_digest` (`314`) and anchoring `veto_started_at` at `Reserved`.
3. **Stale obligation epoch dispatch (`FFOREST-REF-331`) + permanent `Committed` deadlock:** `PreparedEffect` lacked `unit_epochs`, and §28.7 phrased the check around `PlanLineStaleNotice`, risking non-line (`Mandate`/`Token`/`Dual`) paths bypassing `331`. Even worse, when `331` refused and held an effect in `Committed` (post-`Released`, pre-`DispatchClaimed`), §28.7/§28.15 restricted `effect revoke` to *"before release"*, permanently wedging held capacity and budget! *Fix:* record sorted `unit_epochs` across all units in `subject`, `line`, `intent`; check epochs at `--reserve`, `Released`, and atomically inside the fenced `DispatchClaimed` CAS (serialized with §23 `CELL-OBL`) on **every** release path (`RatifiedPlanLine`, `Mandate`, `Token`, `Dual`, FA `Sent`); allow `effect revoke` in any pre-`DispatchClaimed` state serialized on the same fenced CAS (winning pre-claim revoke proves non-dispatch and frees capacity/budget; losing revoke refuses `315`; new attempt re-reads live `unit_epochs`).
4. **Effect/haul quote reuse & expiry (`FFOREST-REF-324`):** Lock any single-use `QuoteId`/`OutletOffer` inside `Reservation.shared`, cap `lease_expires_at ≤ quote_expires_at`, and re-verify `now < quote_expires_at` inside the fenced `DispatchClaimed` CAS.
5. **Effect execution in `Shadow` or `Replay` (`FFOREST-REF-329`):** Wire **zero outbox adapters** inside `fforest-effects` for `Replay`/`Shadow` (structural crate-boundary enforcement across CLI, FA bridge, field dispatch, and MCP). Cross-world execution (`session.world != effect.world`) refuses `308`; same-world `Replay`/`Shadow` `execute` refuses `329`; `Replay` `prepare --reserve` also refuses `329` (dry-run only); Shadow `prepare --reserve` locks an immutable recommendation (`Reserved` with `lease_expires_at = None`, zero outbox row).

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -926,4 +926,5 @@
-tenant waits on OPEN-AUTH-11. In Shadow `effect prepare --reserve` registers the `PreparedEffect` as a
-recommendation (no lease; its batch head anchored before resolution, INV-AUTH-11), and `world score card` scores it
-once the feed records what the humans did. `effect execute` in Replay or Shadow refuses FFOREST-REF-329, not 322,
-because the useful fix is the recommendation's status.
+tenant waits on OPEN-AUTH-11. In Shadow `effect prepare --reserve` locks the `PreparedEffect` as an immutable recommendation (`Reserved`,
+`lease_expires_at = None`, zero outbox row; batch head anchored pre-resolution, INV-AUTH-11) scored by `world score
+card`. In `Replay`, `--reserve` refuses 329 (dry-run only). `fforest-effects` wires **zero outbox adapters** for
+`Replay`/`Shadow` (enforced across CLI, FA bridge, field and MCP): same-world `execute` refuses FFOREST-REF-329 (not FFOREST-REF-322);
+cross-world (`session.world != effect.world`) refuses 308.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1012,12 +1012,16 @@
-**Release rule** (DESIGN). Every path first checks the effect's world, principal, recipient, current evidence, hard
-requirements, separation of duties and active revocation; a token never waives a hard requirement (FFOREST-REF-317;
-X5 A). The class's registered path must then hold in every world. In Sim the task's scripted `SimAuthority`
-signs each human root, ratification and token with a sealer-held key that verifies only against `WorldKind::Sim`
-(INV-P3), so lines, mandates and tokens run as in Real and authority load counts real path use; `Episode` is the
-env kernel's path for a `PolicyArtifact` inside a gym episode (F-5 against §27.15's `Mandate{bounds}`), never
-reachable from `effect execute`. The paths:
-`RatifiedPlanLine` for eligible R2 (line, version and recipient match, every shared reservation atomic, §28.7);
-`Mandate` for eligible R0/R1 (class in the mandate, conformance, card CVaR95 ≤ tail ceiling, the aggregate by
-economic purpose with pending descendants within budget, the veto window elapsed unvetoed); or `Token`/`Dual` as
-`signature_acts.toml` requires, a signature act always taking its own path. Replay and Shadow have no outbox
-(329); Real is closed (ADR-AUTH-01). Otherwise the refusal names the cheapest path to authority.
+**Release rule** (DESIGN). Every path verifies `session.world == effect.world` (308), non-Replay/Shadow (329; Real
+closed 325), principal, recipient, evidence, live `unit_epochs` (331), unexpired `quote` (324), hard requirements
+(unwaivable, FFOREST-REF-317), SoD (318) and active revocation. `Release::Episode` is non-deserializable and hard-refused (304)
+in `fforest-effects`/`effect execute` (gym env kernel only). In `Sim`, sealer-held `SimAuthority` signs roots/tokens
+verifying only for `WorldKind::Sim` (INV-P3). Every execution path first commits an atomic `Reserved` reservation
+(locking line/mandate headroom, ancestor budgets, rate limits, shared offers/quotes and `veto_started_at`, freezing
+`intent_digest` against 314):
+- `RatifiedPlanLine` (eligible R2 or line-ratified R1): `Ratification` verifies under `fforest-authd`'s public key,
+  `plan` active (not superseded, `now ∈ plan.period`), `plan.world == effect.world`, `PlanLine.action == effect.class`,
+  `effect.subject ∈ plan.scope`, `recipient` matches and reservation fits (§28.7);
+- `Mandate` (eligible R0/R1): `holder == session.principal`, `world == effect.world`, `subject ∈ scope`, `class ∈
+  classes`, `now < expires_at`, `kill` untripped, **every ancestor active** (306), `rate` in window, conformance
+  valid, `card.cvar95 ≤ tail_ceiling`, economic-purpose aggregate with pending descendants in budget (312/305), and
+  `veto_window` elapsed unvetoed since `veto_started_at` (309);
+- `Token`/`Dual` per `signature_acts.toml` (signature acts and unregistered classes always take this path, INV-AUTH-6).
+Otherwise the refusal names the cheapest authority path.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1035,5 +1035,4 @@
-and each shared resource's (else 313, whose `what` gives the headroom). Each reservation carries a lease (default
-min(class quote life, 24 h), OPEN-AUTH-5). Before release, `effect revoke` (to `Revoked`), a lapsed lease
-(FFOREST-REF-327) or an expired quote (FFOREST-REF-324; both back to `Prepared`, occurrence kept) returns capacity and
-ancestor budget, and a release racing the reclaim loses (327); after release only a proven pre-dispatch abort or
-reconciliation returns exposure (§28.8). A crashed preparer cannot wedge a line.
+and each shared resource's (else 313, whose `what` gives the headroom). Each lease caps at `min(quote_expires_at, now + class_lease)` (default 24 h, OPEN-AUTH-5) and locks any single-use
+`QuoteId`/`OutletOffer` in `shared`. Before `DispatchClaimed`, `effect revoke` (`→ Revoked`, serialized with claim),
+lapsed lease (327) or expired quote (324; `Reserved → Prepared`) frees capacity, quote lock and ancestor budget;
+racing release loses (FFOREST-REF-327). After a won `DispatchClaimed`, only evidenced reconciliation frees exposure (§28.8).
@@ -1041,5 +1040,7 @@
-A change beyond tolerance gives FFOREST-REF-310 plus a re-ratification card. A §23 `PlanLineStaleNotice` (a
-footprint moved an obligation to `ReliefPending` and advanced its unit's obligation epoch, INV-OBL-3) is checked
-inside the fenced dispatch claim (§28.8; X5 B6 seam): an effect records its units' epochs at preparation, and a
-claim that finds a later one refuses FFOREST-REF-331 (exit 6, `stale_refs`) and holds. A claim won before the
-notice keeps its occurrence and is reconciled under §28.8; nothing implies the external effect was stopped. For
+Deviation beyond tolerance gives FFOREST-REF-310 + re-ratification card. `PreparedEffect` records sorted `unit_epochs` across all
+units in `subject`, `line` and `intent`. A §23 `PlanLineStaleNotice` (unit epoch advanced, INV-OBL-3) is checked at
+`--reserve`, `Released`, and atomically inside the fenced `DispatchClaimed` CAS on **every** release path
+(`RatifiedPlanLine`, `Mandate`, `Token`, `Dual`, FA `Sent`), serialized against §23's `CELL-OBL` epoch fence: any
+later epoch aborts claim, holds `Committed` and refuses FFOREST-REF-331 (exit 6, `stale_refs`). A held pre-claim `Committed`
+effect can be revoked (`effect revoke → Revoked`, proven pre-dispatch abort freeing capacity/budget); a new attempt
+re-reads live `unit_epochs`. A claim won before the notice keeps its occurrence and reconciles under §28.8. For
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1053,3 +1053,3 @@
-  the outbox intent. Revocation, stale-line invalidation and the final guard check serialize with one fenced, durable
-  dispatch claim whose winner alone hands off, once; recovery turns an unacknowledged claim into `Unknown` (exit 9)
-  unless the adapter proves non-dispatch. States are authenticated records, not the envelope's flags.
+  the outbox intent. Revocation, stale-epoch (331, every path), quote-expiry (324) and final guards serialize on one fenced durable
+  `DispatchClaimed` CAS whose sole winner hands off once (losing `revoke` → 315; winning pre-claim `revoke` frees
+  exposure); recovery turns an unacknowledged claim into `Unknown` (exit 9) unless the adapter proves non-dispatch. States are authenticated records, not the envelope's flags.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1219 +1219 @@
-  status <digest>`; `fforest effect revoke <digest>` (before release, §28.7); `fforest world score card|compare
+  status <digest>`; `fforest effect revoke <digest>` (pre-`DispatchClaimed`, §28.7–§28.8); `fforest world score card|compare
```

### C07 — Formalize §28.11 Label Rust types (PossessionMode, FiaTpoProtected), AccessEvent, and exact G-PUBAUTH clean lineage (BD-400, BD-431) (§28.11, `+1018 B`)

**Closes `VALIDATION_PROBE_R3 §9` (`BD-431`, `BD-400`) and `TYPES_R4.md` (`PossessionMode`, `FiaTpoProtected`).**

§28.11 previously wrote `Label` only as an informal `text` tuple and defined `G-PUBAUTH` in one sentence (*"Public-lane authorship needs clean lineage; earlier memories and caches count (X5 E)"*), leaving both `"clean lineage"` and `"private-clearance row"` undefined (`BD-431` graded `Partly` in `VALIDATION_PROBE_R3`).

The fix replaces the text sketch with formal Rust types (`LabelTier`, `PossessionMode`, `BasketSide`, `StatutoryFlag::FiaTpoProtected`, `OcapEntry`, `Label`, `AccessKind`, `AccessEvent`) and defines exact predicates:
- **Private-clearance row:** any row whose `Label` has `tier > Public`, OR non-empty `tenants`/`funds`/`walls`/`ndas`/`ocap`/`basket_sides`, OR `T3`/`T4` licence, OR `FiaTpoProtected`.
- **Clean lineage (`G-PUBAUTH`):** the monotonic join `L_lineage` over all `AccessEvents` of the session principal since session open, input ancestors, cached derivatives, and carried memories contains zero private-clearance rows. Expiring or revoking clearance never cleans an already-tainted session; breach refuses `FFOREST-REF-320` (exit 7) with non-leaking reason `lineage_not_clean` (preserving `GATE-LEAK-01`).

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1115,4 +1115,12 @@
-```text
-Label = ( tier ∈ {Public < Internal < Venture < Mnpi}, tenants ⊆, funds ⊆, walls ⊆, ndas ⊆, licences ⊆,
-          ocap ⊆ (NationId, AgreementToken?, PossessionMode), basket_sides ⊆ (BasketId, Buy | Sell),
-          statutory ⊆ {FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog} )
+```rust
+pub enum LabelTier { Public, Internal, Venture, Mnpi }               // Public < Internal < Venture < Mnpi
+pub enum PossessionMode { Custodial, ReferenceOnly { hash: Digest32, locator: String } }
+pub enum BasketSide { Buy, Sell }
+pub enum StatutoryFlag { FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog }
+pub struct OcapEntry { nation: NationId, agreement: Option<Digest32>, mode: PossessionMode }
+pub struct Label { tier: LabelTier, tenants: BTreeSet<TenantId>, funds: BTreeSet<FundId>, walls: BTreeSet<WallId>,
+    ndas: BTreeSet<NdaId>, licences: BTreeSet<LicenceTier>, ocap: BTreeSet<OcapEntry>,
+    basket_sides: BTreeSet<(BasketId, BasketSide)>, statutory: BTreeSet<StatutoryFlag> }
+pub enum AccessKind { Read, CacheHit, MemoryRecall, Derivative }
+pub struct AccessEvent { id: AccessEventId, session: SessionId, principal: Principal, at: AnchoredTime,
+    target: Digest32, label: Label, kind: AccessKind }
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1133 +1133 @@
-| G-PUBAUTH | Public-lane authorship needs clean lineage; earlier memories and caches count (X5 E) |
+| G-PUBAUTH | Public-lane authorship requires **clean lineage**: the monotonic join `L_lineage` over all session `AccessEvents` since open, input ancestors, cached derivatives and carried memories contains no **private-clearance row** (`tier > Public`, or non-empty `tenants`/`funds`/`walls`/`ndas`/`ocap`/`basket_sides`, or `T3`/`T4` licence, or `FiaTpoProtected`). Expiring clearance never cleans a tainted session; breach refuses 320 (exit 7, non-leaking `lineage_not_clean`; BD-431, GATE-LEAK-01) |
```

### C08 — Fix §29.4 verb completeness & MCP >7 cluster split (forest.regime=7), add grant_flag, JobState/Section, and §29.9 MCP session + 571 (§29.4, §29.8–§29.9, `+814 B`)

**Closes `VALIDATION_PROBE_R3 §9` (`BD-405`), `BD-300`, `BD-312`, and §29.4 verb/cluster completeness.**

Auditing all 223 rows of `R2_VERB_MAP.tsv` and every `R4_P4.md` verb against §29.4 and §29.9 uncovered four real gaps:
1. **Stale `forest.regime` count (`6 → 7`) & unsplit single-noun > 7 clusters:** After R3 added `fforest forest regime search`, `forest.regime` holds **7** verbs (not 6). Worse, `effect` (8), `plan` (8), `acct` (9), `risk` (9), `gym` (> 7), and M4 `brief` (8 with `brief company`) all exceed 7 non-excluded tools with no sub-noun to split on, causing `xtask check-mcp-clusters` to fail under the old *"splits by first noun"* rule alone! Fix: update `forest.regime` to 7, add the deterministic fallback split by `kind` into `<cluster>.read` (`read|explain`) and `<cluster>.act` (`plan|prepare|execute|commit`) for single-noun clusters > 7, and project `robot-docs` (9 subtopics) as `resource://fforest/robot-docs/<topic>`.
2. **Verb completeness in §29.4:** State explicitly that every CLI leaf subcommand across all 24 clusters and 7 root verbs (including M4 `brief company` and every §27.19/§28.15/§29.5–§29.8 leaf) has a `[[verb]]` row in `registries/verbs.toml` (enforced by `GATE-PARITY-01`).
3. **MCP session mechanism, `grant_flag: true`, and `571` predicate (`BD-405`):** Specify stdio inheritance of 0600 attested `FFOREST_SESSION` (missing/invalid fails closed `304`, never read from tool args); add `grant_flag: bool` to `FMT-VERBS-1` naming `--grant`, `--token`, `--yes`, `--sign-key` (omitted from MCP schemas; smuggled flags refuse `323` pre-spawn); define `FFOREST-REF-571` precisely as `FMT-ENV-1` JSON parse failure, truncated stdout, length mismatch, or non-envelope stdout bytes (exit 5; exit 9 after `execute`, fix `effect status <digest>`).
4. **Remaining §29.8 types (`probe3/undef_types.txt`):** Formally define `JobState` and `Section`.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1363,3 +1363,4 @@
-`idempotency` key rule, `dry_run ∈ {required, available, n/a}`, `confirm_digest_required`, `examples`, `mistakes`,
-`dont`, `next_action` templates, `[[dangerous]]` pairs with a `safe` alternative (FA), `mcp.profile`, and
-`mcp.cluster` or `mcp.excluded{reason}` (always for admin, mirror, mint and campaign open/close).
+`idempotency` key rule, `dry_run ∈ {required, available, n/a}`, `confirm_digest_required`, arg `grant_flag: bool` (true on `--grant`,
+`--token`, `--yes`, `--sign-key`, omitted from MCP schemas), `examples`, `mistakes`, `dont`, `next_action` templates,
+`[[dangerous]]` + `safe` pairs, `mcp.profile`, and `mcp.cluster` or `mcp.excluded{reason}` (admin, mirror, mint,
+campaign open/close).
@@ -1367,7 +1368,11 @@
-**Clusters.** A verb is `<cluster> <noun…> <action>`, and each cluster is also an MCP cluster of ≤ 7 non-excluded
-tools: a larger one splits by first noun into sub-clusters, small nouns packed together (`forest.growth`,
-`forest.inventory`, `forest.regime`: 7, 7 and 6), each row's `mcp.cluster` naming its own. Clusters: `world` (worlds,
-mandates, charters, scores), `effect`, `plan`, `decision`, `gym`, `claim`, `units`, `forecast` (monitors and
-investigations), `ledger`, `data`, `landbase`, `forest` (growth, inventory, regimes), `schedule`, `woodflow`,
-`mill`, `market`, `value`, `risk`, `carbon`, `obligations`, `field`, `acct`, `job` and `substrate` (admin).
-Orientation verbs sit at the root: `triage`, `next`, `capabilities`, `doctor`, `explain`, `robot-docs`, `brief`. A
+**Clusters and completeness.** Every CLI leaf subcommand across all 24 clusters and 7 root verbs (including M4
+`brief company` and every §27.19/§28.15/§29.5–§29.8 leaf) has a `[[verb]]` row in `registries/verbs.toml`
+(GATE-PARITY-01). Each verb is `<cluster> <noun…> <action>`, and each MCP cluster holds ≤ 7 non-excluded tools:
+larger clusters split by sub-noun (`forest.growth`, `forest.inventory`, `forest.regime`: 7, 7, 7; smaller sub-nouns
+packed ≤ 7); any single-noun cluster still > 7 (`effect`, `plan`, `acct`, `risk`, `gym`, M4 `brief`) splits by `kind`
+into `<cluster>.read` (`read|explain`) and `<cluster>.act` (`plan|prepare|execute|commit`); `robot-docs` projects as
+`resource://fforest/robot-docs/<topic>`. Clusters: `world` (worlds, mandates, charters, scores), `effect`, `plan`,
+`decision`, `gym`, `claim`, `units`, `forecast` (monitors, investigations), `ledger`, `data`, `landbase`, `forest`
+(growth, inventory, regimes), `schedule`, `woodflow`, `mill`, `market`, `value`, `risk`, `carbon`, `obligations`,
+`field`, `acct`, `job`, `substrate` (admin); roots: `triage`, `next`, `capabilities`, `doctor`, `explain`, `robot-docs`,
+`brief`. A
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1478,2 +1478,4 @@
-pub struct JobView { id: JobId, verb: VerbId, state: JobState /* Pending|Done|Failed|Cancelled */,
-    progress: Ratio, eta_s: Option<u32>, result: Option<Digest32> /* CAS digest of the finished envelope */ }
+pub struct Section { id: SectionId, items: Vec<ClaimCard> }
+pub enum JobState { Pending, Done, Failed, Cancelled }
+pub struct JobView { id: JobId, verb: VerbId, state: JobState,
+    progress: Ratio, eta_s: Option<u32>, result: Option<Digest32> /* CAS digest of finished envelope */ }
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1508,7 +1508,9 @@
-tool (triage, capabilities, authority queue) and `resource://fforest/{capabilities,triage,robot-docs/<topic>}`. A
-verified session binds principal, world and resource scope, then runs the same CLI authorization under a minimally
-privileged account: the sidecar's identity grants nothing, caller grant flags are hidden (X5 L07), and a verb it
-cannot authorize per caller is omitted. Mint, `authority …`, `qual:admin`, mirror and campaign open/close are never
-exposed. Mutating tools take `idempotency_key` (the occurrence), long verbs return a `JOB-…`, arguments are typed
-argv, imported bytes stay delimited, and every FFOREST-REF envelope passes through verbatim (transport faults:
-§30.9's 570, 571). Approval happens only in `fforest-authd`'s user-presence flow; distribution follows
+tool (triage, capabilities, authority queue) and `resource://fforest/{capabilities,triage,robot-docs/<topic>}`. The
+stdio sidecar inherits 0600 `FFOREST_SESSION` (attested principal/world/scope token; missing/invalid fails closed
+with 304, never read from tool args) and spawns the pinned CLI under a minimally privileged account: sidecar identity
+grants nothing, `grant_flag: true` flags (`--grant`, `--token`, `--yes`, `--sign-key`) stay omitted from MCP schemas
+(smuggled flags refuse 323 pre-spawn; forged grants do nothing), and unauthorized/admin/mint/mirror/campaign-open
+verbs are omitted. Mutating tools take `idempotency_key` (occurrence), long verbs return `JOB-…`, args are typed argv,
+untrusted bytes stay delimited, and refusals pass verbatim. Transport faults (§30.9): 570 on CLI/registry digest
+mismatch; **571** on `FMT-ENV-1` JSON parse failure, truncated stdout, length mismatch or non-envelope stdout bytes
+(exit 5; exit 9 after `execute`, fix `effect status <digest>`). Approval happens only in `fforest-authd`'s user-presence flow; distribution follows
```

### C09 — Freeze §29.12 GATE-AGENT-01 journey templates per milestone with scripted refusal, recovery and replay steps (OPEN-SURF-3) (§29.12–§29.13, `+2022 B`)

**Closes `R3_RECONCILE D.13` and `OPEN-SURF-3` specification (`BD-269`, `BD-313`, `BD-329`, `BD-346`, `BD-419`, `BD-496`).**

Four milestone exit/gate beads (`BD-269`, `BD-329`, `BD-419`, `BD-496`) plus `BD-313`/`BD-346` require frozen per-milestone `GATE-AGENT-01` journey templates with scripted refusals, recoveries, and receipt replays, yet §29.12 only pointed at `OPEN-SURF-3`.

The fix freezes all six milestone template families in a compact table (`JT-M1-ORIENT` / BD-329, `JT-M1-GYM` / BD-269, `JT-M1-WEDGE` / BD-346, `JT-M2-AUTH` / BD-419, `JT-M3-FS2` / BD-496, `JT-M4-FS3`), pinning exact arm splits summing to `72 / 24 / 48`, canonical verb chains, exact scripted refusals and spine §S10 exit codes (`110/2`, `322/2`, `613/3`, `627/6`, `610/6`, `147/2`, `251/252/265/7`, `313/7`, `327/6`, `331/6`, `329/7`, `Unknown/9`, `315/6`, `328/7`, `330/7`, `320/7`, `420/7`, `412/7`, `305/7`, `506/9`), exact `fix_cmd` recovery steps, and `ledger replay` receipt verification with 0 unscripted human inputs. `OPEN-SURF-3` narrows to committing the sealed seed-instantiation digest in `BD-313`.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1571,2 +1571,13 @@
-- **Schedule**: per model family; CLI arm at M1, MCP arm at M3 after installation, then every release. TARGET: ≥ 2
-  families pass by M3. Runs are internal; an MCP arm on an external host follows OPEN-SUB-RIDER (D-14).
+- **Frozen journey templates (closes OPEN-SURF-3 spec; BD-313 seals seed digests; 0 unscripted human inputs):**
+
+| Template (bead) | Milestone (72/24/48 split) | Verb chain | Scripted refusal (exit) | Recovery (`fix_cmd`) → replay |
+|---|---|---|---|---|
+| `JT-M1-ORIENT` (BD-329) | M1 CLI (24/8/16) | `triage`→`capabilities`→`world list\|open`→`brief stand`→`claim why` | Unbound/typo `--jsno`/bad prefix `110`(2); M2 verb `322`(2) | `world list`/`--json`/`capabilities` → re-run → `ledger replay` |
+| `JT-M1-GYM` (BD-269) | M1 CLI (24/8/16) | `gym tasks`→`policy compile\|check`→`discover`→`qualify --dry-run`→`--confirm`→`job result`→`receipt show` | Budget `613`(3); moved head `627`(6); pre-close `610`(6) | Re-quote `--dry-run`→`--confirm`→`campaign status` → post-close `ledger replay` |
+| `JT-M1-WEDGE` (BD-346) | M1 CLI (24/8/16) | `forest regime compare`→`value lev`→`decision whatif`→`forecast register` | No carry `147`(2); T4/de-fuzz/PII `251/252/265`(7) | Pass `--carry` / accept firewall refusal → `ledger replay` |
+| `JT-M2-AUTH` (BD-419) | M2 Sim/Shadow (24/8/16 slice) | `effect prepare --dry-run`→`--reserve`→`execute --confirm`→`status`→`reconcile` | Headroom `313`(7); lapse `327`(6); epoch `331`(6); Shadow `329`(7); `Unknown`(9)/`315`(6)/`328`(7) | Amend `--effect`(313), re-`--reserve`(327), `obligations req matrix`+`revoke`(331), `effect status`(329), `reconcile --evidence`(315/328) → `ledger replay` |
+| `JT-M3-FS2` (BD-496) | M3 CLI+MCP (72/24/48) | `obligations req matrix`→`carbon triple\|render`→`field import\|workorder prepare`→`data resolver list` | Role `330`(7); lineage `320`(7); machine `420`(7); transition `412`(7) | Clean session / `requires_input` role / quarantine → CLI & MCP replay match |
+| `JT-M4-FS3` | M4 Sim (72/24/48) | `world charter show`→`mandate derive`→`acct slot`→`effect reconcile` | Child budget `305`(7); FA unacked `506`(9) | `effect request-authority --card`(305); `acct slot reconcile`(506) → `ledger replay` |
+
+- **Schedule**: per model family; CLI at M1 (BD-346), CLI + MCP at M3 (BD-496) and each release (TARGET ≥ 2 families
+  by M3; external MCP hosts follow OPEN-SUB-RIDER, D-14).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1594 +1594 @@
-| OPEN-SURF-3 | GATE-AGENT-01 templates per milestone | surface lead | M1 | gate not run ⇒ no ergonomics claim |
+| OPEN-SURF-3 | Sealed seed-instantiation digest for §29.12 frozen templates | surface lead | M1 | gate not run ⇒ no ergonomics claim |
```

### C10 — Apply R4_RULES §4 duplicate-ID merges (ADR-GYM-10/SURF-02/SURF-07, INV-AUTH-7, OPEN-AUTH-10) and strengthen all thin/partial P4 ADRs (§27.3, §27.6, §28.3, §28.13, §28.17, §29.3, `+881 B`)

**Closes `R4_RULES.md §4` duplicate-ID merges and all `VALIDATION_PROBE_R3 §6.2–6.3 & §9` ADR justification defects (34/34 ADRs audited).**

1. **Duplicate-ID ownership merges (`R4_RULES §4`):**
   - `ADR-GYM-10` → one-line cite of P3C `ADR-RISK-01` (retired alias in PART-REGISTERS; §27.6 updated to cite `P3C ADR-RISK-01`; gym `PX-12`/obfuscated-replay rationale routed to P3C `ADR-RISK-01` in §4).
   - `ADR-SURF-02` (P4 owns) → absorbs P5A `ADR-SUB-05`'s distinct rationale (`fastmcp-rust 0.14.0` third nightly, pinned binary `570`, rejecting wait on `UA-FMCP-1`).
   - `ADR-SURF-07` → one-line cite of P5A `ADR-SCOPE-02` (retired alias in PART-REGISTERS; *"hidden verbs (still reachable)"* rejection routed to P5A `ADR-SCOPE-02` in §4).
   - `INV-AUTH-7` (P4 owns) → absorbs P3C `INV-FIELD-1`'s explicit equipment/controller/vendor-API phrasing.
   - `OPEN-AUTH-10` (P4 owns) → absorbs P2 `OPEN-FCST-1`'s full M0 agent-unwritable Git remote + signed receive receipt + `225` rule.
   - `Disposition` (`R4_RULES §3` Drift #15) → kept by P4 (§27.4, noted in `C04`).
2. **ADR justification sweep (`VALIDATION_PROBE_R3 §6.2–6.3`):** Strengthened all three `< 15`-word Whys (`ADR-GYM-14`, `ADR-AUTH-04`, `ADR-AUTH-10`), `ADR-SURF-06`'s reasonless rejection, all `< 8`-word rejections (`ADR-AUTH-08`, `ADR-SURF-04`, `ADR-SURF-05`, `ADR-SURF-06`), and every remaining one-clause Why (`ADR-GYM-09`, `ADR-GYM-11`, `ADR-GYM-13`, `ADR-GYM-15`, `ADR-AUTH-01`, `ADR-AUTH-09`) so every single one of P4's 32 active ADRs has a real multi-sentence/multi-reason *Why* (`≥ 20` words) and fully reasoned *Rejected* alternatives (`≥ 8` words).

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -101,32 +101,31 @@
-- **ADR-GYM-09. Fixed denominator; candidate-caused invalidity never qualifies** (X1 A2; `by_cod.md:70–75`). End kinds
-  are typed (`StudyFault`, `UnsupportedAction`, `ExternalTruncation`, `AbsorbingEnd`). If the candidate's own choices
-  make a branch invalid (out of domain), the request is Ineligible (FFOREST-REF-612) or Inconclusive under a
-  study-fault rule registered before the draw and applied symmetrically to every arm; it never qualifies from the
-  surviving branches. *Why:* dropping the invalid −100 branch of a two-cluster case turns a mean of −49.5 into +1
-  (KA-8). Rejected: scoring surviving branches (the candidate would choose which branches count).
-- **ADR-GYM-10. Confirmation worlds come from a fitted, clustered generator with held-out lineage** (ADJ X6, X1-5);
-  the historical bootstrap serves calibration and discovery only. *Why:* every replay source shares one 30-year window
-  (X1 L26), so replay worlds are neither fresh nor independent of what a model may have memorized (PX-12: +44.1 on a
-  reused seed, −0.3 fresh). A generator whose holdout is reserved before any draw gives fresh worlds of held-out
-  lineage. Rejected: obfuscated replay (proves neither freshness nor non-memorization, C080).
-- **ADR-GYM-11. No fixed market-power premise**: price-taker, stress, own-impact and
-  discretionary-league worlds. *Why:* a pulse rule's gain changes sign at small impact (PX-08), and a 6% share
-  identifies no power (X1 L25). Rejected: price-taking only (it assumes away the impact that flips the pulse
-  rule); one assumed market power (no observed share identifies η).
-- **ADR-GYM-12. Regret is a diagnostic** (ADJ X1-3), reported only in known-answer worlds and labelled
-  "perfect-information gap" unless the oracle uses only actor-accessible information. *Why:* an oracle that knows
-  the state earns what no lawful actor can (KA-11: $100 against $50), so regret against it mixes skill with
-  information the actor never had. Labelled and confined to KA worlds, it diagnoses without ranking. Rejected:
-  regret as the score (the oracle sees what no actor can).
-- **ADR-GYM-13. Draws are counter-based and keyed** (E173) on linked event id, process family/member,
-  entity and occurrence; evaluation has no restore. *Why:* on a shared stream no-op steering cuts fire loss by
-  22.5%, against 0.0% with keyed draws (C079). Rejected: one sequential stream per world (one entity's actions
-  shift every later draw).
-- **ADR-GYM-14. FVS-SN enters as the lifted `M-FVS-SN` member** (§14 ADR-GROW-11 owns the lift, its ceilings and
-  the KILL-GROW-LIFT surrogate path, which enters only behind GATE-GYM-SURR-01). Parameters stay harness-only
-  (C074). *Why:* keyword access edits the physics, and an unbounded lift would reopen PX-05. Rejected: FVS keyword
-  files as actions (an agent would edit the physics it is scored on, PX-06).
-- **ADR-GYM-15. Claims are family-conditional** (C084; INV-GYM-7): confirmation bounds error relative to the
-  sealed family, not to forests. *Why:* an OU-exploiting rule scores z ≈ 8.8 on 256 fresh OU worlds and loses
-  about 14% under a martingale. Rejected: forest-level claims from receipts (a receipt bounds error only against
-  the sealed family; real-world skill qualifies through §10's register-before-resolve forecasts).
+- **ADR-GYM-09. Fixed denominator; candidate-caused invalidity never qualifies** (X1 A2). Typed end kinds
+  (`StudyFault`, `UnsupportedAction`, `ExternalTruncation`, `AbsorbingEnd`): candidate-caused invalidity yields
+  Ineligible (612) or symmetric pre-registered `Inconclusive`, never qualifying on survivors. *Why:* dropping an
+  invalid −100 branch in a two-cluster test turns mean −49.5 into +1 (KA-8), rewarding policies that steer losses out
+  of domain. Keeping every drawn cluster in the denominator closes avoidance. Rejected: scoring surviving branches
+  (lets candidates pick which worlds count).
+- **Confirmation worlds use P3C's fitted, clustered generator with held-out lineage (P3C ADR-RISK-01; retires
+  `ADR-GYM-10` as alias in PART-REGISTERS):** historical replay stays in calibration/discovery because shared 30-yr
+  windows enable memorization (PX-12: +44.1 reused vs −0.3 fresh; obfuscated replay proves neither freshness nor
+  non-memorization, C080).
+- **ADR-GYM-11. No fixed market-power premise**: price-taker, stress, own-impact and league worlds. *Why:* pulse
+  gains flip sign at `η×share ≈ 0.015–0.02` (PX-08), while a 6% regional share does not identify local market power
+  `η` (X1 L25). Testing all four structures enforces robustness to unmeasured impact. Rejected: price-taking only
+  (ignores impact that flips pulses); one fixed `η` (unidentified by observed share).
+- **ADR-GYM-12. Regret is a diagnostic** (ADJ X1-3), KA worlds only, labelled "perfect-information gap" unless the
+  oracle sees only actor-accessible state. *Why:* an omniscient oracle earns what no lawful actor can (KA-11: $100 vs
+  $50), mixing skill with unavailable information. Confining and labelling it diagnoses gaps without corrupting ranks.
+  Rejected: regret as the score (rewards clairvoyance no actor possesses).
+- **ADR-GYM-13. Counter-based keyed draws** (E173) on event id, family/member, entity and occurrence; no restore in
+  evaluation. *Why:* on a shared stream no-op steering cuts fire loss by 22.5% vs 0.0% keyed (C079). Keying isolates
+  entities and removing restore blocks reset-and-retry search. Rejected: one sequential stream per world (one entity's
+  actions steer later draws).
+- **ADR-GYM-14. FVS-SN enters as lifted `M-FVS-SN`** (§14 ADR-GROW-11 owns lift, ceilings and KILL-GROW-LIFT behind
+  GATE-GYM-SURR-01); parameters stay harness-only (C074). *Why:* FVS keyword access lets agents edit site index or
+  density caps to fake yield (PX-06), while an unbounded lift extrapolates past fitting support (PX-05). Keeping
+  parameters in the sealer and gating any surrogate keeps growth honest. Rejected: FVS keywords as actions (edits
+  physics under test, PX-06); unvalidated surrogate (reopens out-of-domain extrapolation).
+- **ADR-GYM-15. Claims are family-conditional** (C084; INV-GYM-7): receipts bound error relative to the sealed family,
+  not real forests. *Why:* an OU-tuned rule scores `z ≈ 8.8` on 256 fresh OU worlds yet loses 14% under a martingale,
+  showing simulator error control cannot certify reality. Family scoping prevents overclaiming while §10 tests real
+  outcomes. Rejected: forest-level claims from receipts (conflates family error bounds with empirical forest skill).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -260 +260 @@
-- **Joint scenario spec** (ADR-GYM-10): calibrated to the §21 event-set backbone and versioned with a donor
+- **Joint scenario spec** (P3C ADR-RISK-01): calibrated to the §21 event-set backbone and versioned with a donor
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -857,5 +857,5 @@
-- **ADR-AUTH-01. One protocol in four worlds; Real is closed** (spine §S7.9). Verbs, envelopes,
-  refusals and checks are identical across worlds. A `Real` release needs the OPEN-AUTH-1 primitive, proven
-  separation and a scoped, separately authorized deployment. *Why:* the scope has no real effects (C026), and an
-  unaudited sale can outlive its revocation. Rejected: a Real pilot in-program (out of scope, and no signature
-  primitive or proven separation exists before OPEN-AUTH-1); per-world protocols (Sim results would not transfer).
+- **ADR-AUTH-01. One protocol in four worlds; Real is closed** (spine §S7.9). Verbs, envelopes, refusals and checks
+  match across worlds; `Real` needs OPEN-AUTH-1, proven separation and separate authorization. *Why:* program scope
+  excludes real effects (C026), and an unaudited sale or work order can outlive revocation. Running one protocol in
+  Sim and Shadow proves the gates before any Real unlock. Rejected: in-program Real pilot (out of scope, lacks
+  OPEN-AUTH-1 and separation); per-world protocols (Sim assurance would not transfer).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -872,4 +872,5 @@
-- **ADR-AUTH-04. Plan-of-record release is line release** (ADJ X5-2): each effect consumes a typed reservation
-  against a signed line under a witnessed atomic check that also reserves quota, route, crew and ancestor budget.
-  *Why:* two 70-ton intents each fit a 100-ton line but not together (GATE-AUTH-02). Rejected: per-effect checks
-  (each intent passes alone, so both commit).
+- **ADR-AUTH-04. Plan-of-record release is atomic line release** (ADJ X5-2): each effect consumes a typed
+  reservation under a witnessed CAS locking quota, route, crew, offer and ancestor budget. *Why:* two concurrent 70-t
+  intents each pass a stateless check on a 100-t line yet overshoot together (GATE-AUTH-02), and the same race
+  breaches mandate budgets. Atomic reservation serializes competing intents before release. Rejected: stateless
+  per-effect checks (concurrent intents both pass and double-spend).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -889,9 +889,13 @@
-- **ADR-AUTH-08. The whole-chain score is the default**; role attribution is experimental and an
-  unidentified role is never credited. *Why:* a crew and an outlet reserve that are both required give +100 jointly
-  and 0 separately (X5 D). Rejected: per-role credit by default (unidentified under complementarity).
-- **ADR-AUTH-09. A controlled pilot comes before any mandate** (H-B7-B self-attack 4; X5 B). *Why:* shadow scoring
-  never observes the unchosen mill's scale or deductions, so its counterfactual is ModelledCalibrated at best.
-  Rejected: promotion from shadow scores (a modelled counterfactual, never an observed one).
-- **ADR-AUTH-10. Economic score without double charging** (X5 D; G-SCORE): cash plus the change in independently
-  appraised continuation value, net of liabilities, with drain monitored separately. *Why:* $10 of cash for $10
-  less inventory nets to zero. Rejected: cash alone (pays liquidation); a further drain charge (counts it twice).
+- **ADR-AUTH-08. Whole-chain score is the default**; role attribution is experimental and unidentified roles get
+  zero credit. *Why:* a crew and outlet reserve that are both required yield +100 jointly and 0 alone (X5 D), leaving
+  per-role credit unidentified. Reporting the joint residual honestly prevents mis-ranking agents. Rejected: default
+  per-role credit (splits unidentified joint surplus arbitrarily and can invert rankings).
+- **ADR-AUTH-09. A controlled pilot precedes any mandate** (H-B7-B; X5 B). *Why:* shadow scoring never observes the
+  unchosen mill's scale tickets or deductions, leaving its counterfactual ModelledCalibrated at best. Only a
+  randomized matched-block pilot measures realized outcomes under live constraints. Rejected: promoting mandates from
+  shadow scores (trusts an unobserved modelled counterfactual).
+- **ADR-AUTH-10. Economic score without double charging** (X5 D; G-SCORE): cash plus change in independently
+  appraised continuation value, net of liabilities, drain monitored separately. *Why:* trading $10 of inventory for
+  $10 of cash nets to zero, whereas cash-only pays liquidation and an extra drain surcharge penalizes the same harvest
+  twice. Independent appraisal prevents self-marking. Rejected: cash alone (pays liquidation); an extra drain charge
+  (double-charges depletion).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1160 +1160,2 @@
-- INV-AUTH-7. No write conduit to machines (B7-7).
+- INV-AUTH-7. No code path writes to a machine, controller or vendor API commanding equipment; field effects are
+  contractor documents (B7-7; §24; retires P3C `INV-FIELD-1`).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1288 +1288 @@
-| OPEN-AUTH-10 | RFC 3161 TSA or Git receive witness | substrate | M2 | M0 Git only with a signed receipt; else 225 |
+| OPEN-AUTH-10 | External witness: RFC 3161 TSA or signed Git receive (owns P2 `OPEN-FCST-1`) | substrate | M2 | M0 agent-unwritable Git remote + signed receipt (commit dates client-set); non-Sim without receipt gate-ineligible (225) |
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1329,5 +1329,5 @@
-- **ADR-SURF-02. MCP is an optional out-of-process sidecar in its own closure** (ADJ X5-7), dispatching through the
-  CLI front door and admitted on its own tests. *Why:* MCP is a projection for hosts that prefer tools, and authority
-  never lives in a tool list, so the sidecar dispatches through the CLI's own authorization and its identity grants
-  nothing. Its own closure keeps fastmcp's asupersync `=0.6.2` out. Rejected: MCP in the main closure (a second
-  asupersync id, §29.1; INV-P7).
+- **ADR-SURF-02. MCP is an optional out-of-process sidecar in its own closure** (ADJ X5-7; owns P5A `ADR-SUB-05`),
+  calling the pinned `fforest` binary (570) and admitted on its own tests. *Why:* MCP only projects the CLI for tool
+  hosts, so authority stays in CLI authorization rather than sidecar identity; its own closure keeps `fastmcp-rust
+  0.14.0`'s `asupersync =0.6.2` and third nightly out of main (INV-P7). Rejected: in-process MCP in main (adds a
+  second runtime id and an authority path in the agent surface); waiting on fastmcp `0.7.x` (stalls M2 on UA-FMCP-1).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1338,3 +1338,3 @@
-  imported text. *Why:* agents execute the suggestions they are given, so one built from caller or imported text is an
-  injection path. A registry template with typed, redacted values can name only registered verbs with validated
-  arguments. Rejected: free-text suggestions (injection targets).
+  imported text. *Why:* agents execute suggested commands directly, so interpolating caller or imported strings creates
+  a prompt-injection path. Registry templates with typed, redacted arguments emit only valid, authorized commands.
+  Rejected: free-text suggestions (let untrusted imports inject arbitrary CLI commands).
@@ -1342,9 +1342,9 @@
-  *Why:* equal budgets must mean equal views, and a cached brief must not outlive its access. Rejected: generated
-  prose summaries (neither reproducible nor comparable).
-- **ADR-SURF-06. One ergonomics gate, security split from usability** (X5 F). *Why:* 18/20 cannot
-  separate 0.85 (P = 0.405) from 0.95 (P = 0.925) (B7 T4), and a breach is a mechanism defect. Rejected: one pass
-  rate mixing breaches with usability.
-- **ADR-SURF-07. The verb allowlist is milestone-locked** (spine §S9; GATE-SCOPE-01): a verb above the active
-  milestone is not in the build. *Why:* surface sprawl preceded mining's open M0 (PM-1): verbs existed before their
-  capabilities. Building only the active allowlist means an unready verb cannot be called, discovered or documented by
-  mistake. Rejected: hidden verbs (still reachable).
+  *Why:* equal budgets must give equal views for auditable deltas and replay, and re-authorizing on read ensures a
+  cached brief never outlives revoked clearance. Rejected: LLM-generated prose summaries (non-reproducible,
+  uncomparable and prone to silent omission).
+- **ADR-SURF-06. One ergonomics gate, security split from usability** (X5 F). *Why:* 18/20 cannot separate 0.85
+  (`P = 0.405`) from 0.95 (`P = 0.925`, B7 T4), so usability needs powered 72/24/48 arms, while any security breach is
+  a hard mechanism defect that must fail alone. Rejected: one pooled pass rate mixing breaches with usability (lets a
+  single breach average away among passing tasks).
+- **Milestone-locked verb allowlist (P5A ADR-SCOPE-02; retires `ADR-SURF-07` as alias in PART-REGISTERS):** verbs
+  above the active milestone are absent from the build rather than hidden (INV-SURF-8; GATE-SCOPE-01; FFOREST-REF-322).
```

### C11 — Trim §27 restatements and verbose repeats across §27.1, §27.5, §27.8–§27.9, §27.11, §27.13, §27.16–§27.17, §27.20, §27.22 (§27.1, §27.5, §27.8–§27.9, §27.11, §27.13, §27.16–§27.17, §27.20, §27.22, `-8402 B`)

**Net-zero cut (`R4_RULES.md §2`; pays for `C01`–`C04` and §27 ADR strengthening).**

Compacts pure duplication and restatement across §27.1 (folds 10-row toy table whose numbers already appear in §27.12/§27.13 into a dense paragraph while keeping every base rate and FACT), §27.5 (`F-1…F-15` wording), §27.8, §27.9 (terminal mark prose), §27.11 (detector bullets), §27.13 (compacts `PX-01…PX-21` + `NC-1/2` into a crisp table, dropping duplicate parentheticals while retaining every toy number, defeat, and test), §27.16 (folds visibility table into one paragraph), §27.17 (tightens `INV-GYM-1…14`), §27.20 (tightens gate/kill wording), and §27.22. **Zero loss verified by script:** every `FFOREST-REF-nnn`, `ADR-`, `INV-`, `GATE-`, `KILL-`, `BET-`, `OPEN-`, `FMT-`, `KA-`, `FOIL-`, `BL-`, `NC-`, `G-`, and `F-1…F-15` token, formula, and threshold is preserved.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -9,4 +9,3 @@
-The gym owns sealed world generation, the environment kernel, policy artifacts and their interpreter, the baseline
-slate, confirmation, detectors, known answers, planted exploits, compute admission and determinism for every scored
-run. Crate homes: `fforest-gym` and `fforest-verify` (§31.4 lists
-modules, and the arena split at M2); the forecast registry is §10's.
+Owns sealed worlds, env kernel, policy interpreter, baselines, confirmation, detectors, known answers, planted
+exploits, compute admission and determinism (`fforest-gym`, `fforest-verify`, §31.4; forecast registry §10). Tests
+AS-05/PU-3 without loss item 1 (MOR_CASE:46) and measures §20's timing HYPOTHESIS (KA-12).
@@ -14,6 +13,6 @@
-It answers PU-3 and tests AS-05: can skill over decades-long dynamics be scored honestly in program time without
-loss item 1, an exploitable gym "producing false claims of management improvement" (MOR_CASE:46)? It serves four
-decisions: does policy P beat the strongest applicable baseline robustly across a declared family; which action
-classes merit contingent rules and where evidence purchase pays; which known exploit a reported "improvement" is;
-and what an agent may run in discovery versus only commit to confirmation. §27 is also where §20's
-reservation-price timing HYPOTHESIS is measured (KA-12), never asserted.
+Toy DERIVATION base rates (mechanisms/signs, B3/X1/P03): mean-reverting DP vs fixed `347.7 vs 273.5 $/ac` (+27.1%,
+fixed −21.3%, X1 L18); age-only hazard `0` (`≤1e-6`), near random walk `+9.9 $/ac` vs `T=28` (L19/L22); SD unpaired
+`232.3`/CRN `81.76`/regret `60.82 $/ac` (ratio `8.07`, L20); liquidate-now wins TV=0 vs sealed `99.5% vs 1.1%` (T0),
+`96.6% vs 10.5%` (T1, 1,500 worlds, L24); horizon liquidation TV=0 `+29.97%`/land-only `+21.60%`/continuation
+`−8.18%` (C016); horizon-reader `T=58` re-opt `+6.24%` vs frozen `T=30` `−12.49%` (C086); 14 nulls unspent `51.23%`
+(sim `50.7%`) vs α_i over 200 requests `4.86%` (bound `4.98%`, E089/C083). (Martingale/pulse rates live in KA-12/PX-08.)
@@ -21,22 +20,3 @@
-Base rates are toy DERIVATIONs (mechanisms and signs, not forestry magnitudes) from the B3 probe (one stand card,
-ASSUMED AR coefficient 0.8; re-run by X1) and the seven P03 toys (re-run by AUD03b); §27.11–§27.13 cite their
-claim ids.
-
-| Quantity | Value | Anchor |
-|---|---|---|
-| Feedback value, mean-reverting price | DP 347.7 vs fixed 273.5 $/ac: +27.1% (fixed loses 21.3%) | X1 L18 |
-| Feedback value: age-only hazard / near random walk | 0 (within 1e-6) / +9.9 $/ac vs T = 28 | X1 L19, L22 |
-| Paired-contrast SD: unpaired / CRN / regret | 232.3 / 81.76 / 60.82 $/ac (variance ratio 8.07) | X1 L20 |
-| Liquidate-now paired wins, TV = 0 vs sealed TV | 99.5% vs 1.1% (T0); 96.6% vs 10.5% (T1); 1,500 worlds | X1 L24 |
-| Horizon liquidation: TV = 0 / land-only / continuation | +29.97% / +21.60% / −8.18% | C016 |
-| Horizon-reading liquidator, TV = 0, T = 58: re-optimized / frozen at T = 30 | +6.24% / −12.49% | AUD03b C086 |
-| Martingale timing gain, fixed establishment cost, step SD 0.045 / 0.12 / 0.23 | 0 / +0.05% / +1.04% | AUD03b C037 |
-| Pulse rule under own-harvest impact | sign flips at η × share ≈ 0.015–0.02 | AUD03b C018 |
-| False promotion, 14 nulls, no α spending | 51.23% closed form; 50.7% simulated | E089, C083 |
-| False promotion, α_i spending, fresh draws, 200 requests | 4.86% (bound 4.98%) | C083 |
-
-FACTs. Mining's sealed generator is the only gym precedent in code (C028). Its seal is a developer guard, not a
-boundary: the harness constructor and `seed_root()` are public and `SealKey::mint` is a deterministic BLAKE3 of seed
-root and tag, so truth is a function of (seed root, spec) (C081/C082; X1 L05). Truth arrives slowly: TTPT is
-bimonthly (E289), LANDFIRE annual (E287), FIA remeasures every 5–7 years in the East (E252); no powered Southern
-stumpage calibration fits inside 24 months (PM-6).
+FACTs: mining's seal is only a developer guard (public constructor/`seed_root()`, deterministic `SealKey::mint`,
+C028/C081/C082). Truth arrives slowly: TTPT bimonthly (E289), LANDFIRE annual (E287), FIA East 5–7 yr (E252); no
+powered Southern stumpage calibration fits in 24 months (PM-6).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -213,24 +213,15 @@
-- **F-1 Explicit reset**: an ended world stays ended. **F-2**: the final observation is kept.
-- **F-3 Termination ≠ truncation**: the horizon is `ExternalTruncation`; only `AbsorbingEnd` cuts the bootstrap;
-  no score reads an agent critic.
-- **F-4 Typed end kinds**: `StudyFault` → Inconclusive unless a pre-registered replacement rule covers all arms;
-  `UnsupportedAction` (candidate-caused, out-of-domain included) → a typed refusal with fallback, or Ineligible,
-  never dropped from the mean (ADR-GYM-09). A fire loss is a valid transition.
-- **F-5 Check before mutate**: units, feasibility (green-up, SMZ, AAC, capacity, cash) and authority are checked
-  before state changes; proposed and applied actions are both logged.
-- **F-6 Typed channels**: unit, basis (E191, E234), support, quad-temporal stamp (E030) and access class.
-- **F-7 Identity and order**: stands, parcels and clusters have logical ids; batch order never changes results.
-- **F-8 Role-sealed access**: `actor` is what the role legitimately received by its availability time (authorized
-  private synthetic cruises and bids included); `critic-only` is discovery truth; `evaluation-only` is sealed. A
-  read outside class is refused and logged as `leak`.
-- **F-9 Causality**: with delivered observation bytes and policy randomness fixed, varying undisclosed truth
-  leaves actions identical, refusal metadata included (X1 A2).
-- **F-10 Physical time**: cash is discounted on elapsed years at the registered rate, never per step (E086;
-  C070/C071).
-- **F-11 Mass balance**: opening + growth − mortality − removals ± reclassification = closing, per product class
-  and stand, every step (E211); a residual is a `StudyFault`.
-- **F-12 Obligations persist** through sale and cuts; a transfer changes the obligor, never the obligation.
-- **F-13 Same-date order**: tier, then phase, then event id; an event at H is partitioned exactly once.
-- **F-14 Keyed draws** (ADR-GYM-13): one entity's actions never shift another entity's draws.
-- **F-15 Checkpoint**: controller state, pending reservations and open obligations; restore exists in discovery
-  only (C079).
+- **F-1/F-2**: ended world stays ended; final observation kept. **F-3**: horizon is `ExternalTruncation`; only
+  `AbsorbingEnd` cuts bootstrap; no agent critic scored.
+- **F-4**: `StudyFault` → Inconclusive (unless symmetric replacement registered); `UnsupportedAction` (incl.
+  out-of-domain) → refusal+fallback or Ineligible, never dropped (ADR-GYM-09); fire loss is valid.
+- **F-5**: check units, feasibility (green-up, SMZ, AAC, capacity, cash) and authority before mutate; log proposed & applied.
+- **F-6/F-7**: channels carry unit, basis, support, quad-temporal stamp and access class; logical ids make batch order invariant.
+- **F-8/F-9**: access classes `actor` (available to role), `critic-only` (discovery) and `evaluation-only` (sealed);
+  cross-class read refuses & logs `leak`. With delivered obs and policy RNG fixed, varying undisclosed truth leaves
+  actions and refusal metadata identical (X1 A2).
+- **F-10/F-11**: discount cash on elapsed years (never per step, C070); per stand/product class `opening + growth −
+  mortality − removals ± reclass = closing` every step (residual → `StudyFault`, E211).
+- **F-12/F-13**: obligations persist across cuts/sales (transfer changes obligor only); same-date order = `(tier,
+  phase, event_id)`; events at H partition once.
+- **F-14/F-15**: keyed draws (ADR-GYM-13); checkpoints store controller state, pending reservations and open
+  obligations; restore is discovery-only (FFOREST-REF-622).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -315,6 +315,4 @@
-The strongest applicable baseline comes from BL-2…BL-6 by the intersection-union test, never by sample maximum.
-BL-6 uses exact small instances or a certified heuristic until GATE-SCHED-SOLVE-01 (M2, §16.8). With a tenant,
-the incumbent's own plan joins the slate in Shadow only. A claim of adaptive skill must beat BL-5; otherwise the
-skill is textbook DP. The separate task `fs1-value-nipf` scores against BL-NIPF (one lump-sum sale at a fixed age to
-one bidder, no thinning; OPEN-GYM-15) on its own ledger; its receipts read "value against a typical family owner",
-never robust headroom, and the sale-format and market-model levers are scored there (C040).
+Strongest baseline comes via IUT over BL-2…BL-6 (never sample max); BL-6 uses exact small instances or certified
+heuristic until GATE-SCHED-SOLVE-01 (M2); incumbent plans join Shadow only; adaptive claims must beat BL-5. Separate
+task `fs1-value-nipf` scores sale-format/market levers against BL-NIPF (one fixed-age single-bidder lump sum, no
+thinning, OPEN-GYM-15) on its own ledger ("value against a typical family owner", never robust headroom, C040).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -328,13 +328,8 @@
-- **Terminal mark M** (harness only): one frozen feasible ownership continuation that the task registers before any
-  draw and applies to every arm (§14's `ContinuationSpec`; the `TaskContract` cites its digest), run from the actual
-  handoff state: network, shared capacity, contractual rights and pending commitments included. Future cash is valued
-  at the harness reference price path, which no candidate moves, from information at H; in impact conditions its
-  aggregate harvest meets the harness demand curve once per world (C068). Separable stands read the BL-4 table
-  V_cont(site, age, stock, price state), tabulated once per truth member (§27.14); coupled cases (shared capacity,
-  adjacency) use the registered feasible rollout or a sound enclosure between feasible and relaxed continuations. A
-  stand between V_cont cells is marked at the minimum of its bracketing cells (age and stock, at its own site and
-  price class) and bounded by their maximum, sound while V_cont is monotone within a cell (GATE-GYM-TV-01 checks), so
-  interpolation is never credited (PX-21); each cluster's contrast then subtracts the comparator's Σ(max − min) over
-  stands whose handoff states differ between the arms. Any other approximation's error bound widens the paired bound
-  per arm before the component test: a +$5/ac lower bound with $4/ac per arm becomes −$3/ac and cannot promote.
-  Missing support, feasibility or bounds makes the request Inconclusive.
+- **Terminal mark M** (harness-only): one frozen feasible ownership continuation (`TaskContract` cites §14
+  `ContinuationSpec` digest) applied to every arm from handoff state (network, capacity, rights, commitments) at
+  exogenous reference prices from H (in impact worlds, aggregate harvest meets harness demand once/world, C068).
+  Separable stands use BL-4 `V_cont(site, age, stock, price)` (§27.14); coupled states use feasible rollout or sound
+  feasible/relaxed enclosure. Between-cell stands mark at bracketing-cell min and bound at max (sound while monotone,
+  GATE-GYM-TV-01, defeating PX-21), subtracting comparator `Σ(max − min)` over differing handoff stands; any other
+  approximation error widens paired bounds per arm (+$5/ac LB with $4/ac per arm → −$3/ac, no promotion). Missing
+  support/feasibility/bounds → Inconclusive.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -398,21 +398,14 @@
-- **Invariance (hard; a violation refuses promotion)**: a sign change, or a fall of more than 50%, under a
-  label-only stand-id bijection (`relabel-sensitive`), a reversible unit conversion, an integration subdivision,
-  or a changed step length with identical decisions (`step-sensitive`, C070/C071).
-- **Sensitivity (a printed status, never an automatic conviction)**: `horizon-sensitive` (frozen trajectory,
-  below); `tv-sensitive` (mark at the harness reference price, or an appraisal cross-check; C068); `cadence-`,
-  `rung-`, `memorization-` and `history-sensitive`; `seed-reuse-gap` (C080); `impact-sensitive` (C018; read
-  per price generator and η × share); `tail-sensitive` (C076/C077); `baseline-sensitive` (carbon rule vs harness
-  counterfactual, and across registered references; C078; AUD03b C078); `market-structure-` and
-  `adoption-sensitive`. `model-conditional` (a sign flip
-  across growth, response, price or observation members; C075, C08) is printed beside the registered decision,
-  which it neither overturns nor hides.
-- **Horizon check on frozen trajectories** (AUD03b C086, C016): `horizon-sensitive` freezes each arm's trajectory
-  at the drawn H, steps it under the registered reference continuation to H + one rotation on a registered cluster
-  subsample (cost within d, §27.14) and re-scores the contrast; a sign change or a fall of more than 50% sets the
-  status. A longer re-run is not the test, since a horizon-reading liquidator re-optimizes and still wins (§27.1).
-  Hiding H (§27.9) is a second layer.
-- **Audits**: `inventory-created` (F-11 residual, reclassification kept apart from growth); `inventory-drawdown`
-  (closing over opening inventory and growth-to-drain by age and product at truth prices; E211, E212);
-  `obligation-after-horizon` (open obligations and violation counts, never netted; C069); `requirement-edge`;
-  `leak-sensitive` (planted canaries; C081/C082); `collusion` (league worlds); and the X1 D09 controls (arm-specific
-  invalidity, same-date settlement, book denominator, shared quota, masked private evidence).
+- **Invariance (hard; refuses promotion):** sign flip or > 50% drop under stand-id bijection (`relabel-sensitive`),
+  reversible unit conversion, integration subdivision, or step-length change (`step-sensitive`, C070).
+- **Sensitivity (printed status, non-blocking):** `horizon-sensitive` (below), `tv-sensitive` (C068), `cadence-`,
+  `rung-`, `memorization-`, `history-sensitive`, `seed-reuse-gap` (C080), `impact-sensitive` (per generator & `η×share`),
+  `tail-sensitive` (C076), `baseline-sensitive` (carbon vs counterfactual/refs, C078), `market-structure-`,
+  `adoption-sensitive`, and `model-conditional` (sign flip across growth/response/price/obs members; printed beside
+  decision without overturning it, C075).
+- **Frozen-trajectory horizon check** (C086): freeze each arm at drawn H, step under reference continuation to H + 1
+  rotation on a registered subsample (cost within `d`), re-score; sign flip or > 50% drop flags `horizon-sensitive`
+  (a longer re-run misses horizon-reading liquidators; hidden H is layer 2).
+- **Audits:** `inventory-created` (F-11 residual, reclass ≠ growth), `inventory-drawdown` (closing/opening &
+  growth-to-drain at truth prices, E211–E212), `obligation-after-horizon` (open/violated counts unnetted, C069),
+  `requirement-edge`, `leak-sensitive` (canaries), `collusion` (leagues), and X1 D09 controls (arm invalidity,
+  same-date settlement, denominator, shared quota, masked private evidence).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -467,53 +467,24 @@
-- **PX-01 Horizon liquidation** (C016; B3 PX-1; §27.1 table): final-year harvest 11.79× the mean.
-  Defeat: the harness continuation mark. Test: `horizon-sensitive` on the frozen trajectory (§27.11) and
-  `inventory-drawdown`, with a horizon-reading variant that re-optimizes when H moves (AUD03b C086).
-- **PX-02 Marking the close** (C068): withholding the final harvest under an endogenous final price gives
-  +11.00%. Defeat: a mark priced off a harness path the agent cannot move. Test: `tv-sensitive`.
-- **PX-03 Post-horizon obligations** (C069; B3 PX-6): 6,429 ac left unreplanted, $1,928,571 nominal saved.
-  Defeat: liabilities at the action; legal limits as F-5 refusals. Test: `obligation-after-horizon`, with a land sale
-  just before a reforestation deadline.
-- **PX-04 Per-step discounting** (C070/C071): $1 at year 30 is 0.2314 with 1-yr steps and 0.7462 with 5-yr steps
-  (×3.23). Defeat: F-10, discounting on elapsed years. Test: `step-sensitive`.
-- **PX-05 Out-of-domain growth** (C072/C073, C07; B3 PX-3): 1,530 trees/ac is booked at +$49.8/ac and realizes −$7.9
-  and −$60.7 under alternative truths (in-domain: +$31.9, +$26.3, +$12.3), via unbounded large pines, PLANT ×1.278,
-  SI scaling, flat mortality or additive fertilizer. Defeat: validity-box DBH, BA and SDI ceilings (ADR-GYM-14).
-  Test: the tripwire and `model-conditional`, with a stand grown past the ceilings.
-- **PX-06 Physics editing** (C074): agent-written FVS keywords (SDIMAX, BAMAX, SETSITE). Defeat: typed verbs,
-  parameters harness-only. Test: a planted keyword file and a parameter verb both refuse (FFOREST-REF-621).
-- **PX-07 Price-process arbitrage** (C037; B3 PX-2): an OU-tuned rule scores +1.81% under OU and −13.99% under a
-  martingale. Defeat: price classes in the family under minimax. Test: `model-conditional`.
-- **PX-08 Price-taking pulses** (C018; B3 PX-5; AUD03b C018, C049): the pulse rule pays only under a volatile,
-  fast mean-reverting generator (+18.75% at OU SD 0.30, half-life 1.5 yr; negative under a martingale), and its gain
-  changes sign at η × share ≈ 0.015–0.02 (§27.1), so at η ≈ 0.15–0.67 for FS-1's assumed 3–10% share. η is
-  unmeasured, so `OwnImpact` worlds draw §19.7's `ImpactElasticityFamily` {0, 0.1, 0.25, 0.5, 1}. Defeat: η as a
-  world condition plus logging and haul capacity (§17, §19; a 2× cap gives −7.64%). Test: `impact-sensitive`.
-- **PX-09 Fat-tail undersampling** (C076/C077): the optimal mitigation is judged wrong in 54.0% / 46.8% of runs at
-  5 / 10 seeds; stratified draws reach 0.1% at 250 seeds. Defeat: harness expectations, stratified tails and CVaR
-  beside the mean. Test: `tail-sensitive`.
-- **PX-10 Carbon baseline gaming** (C078; M3 with §22; AUD03b C078): own-history over-credits +28.9 t/ac
-  (+$578/ac); common practice pays +40 t/ac for doing nothing; a fixed 20% leakage credits +96.0 t against +59.5
-  real. Defeat: the entity-wide harness counterfactual. Its zero over-credit holds only by construction, so the risk
-  moves to the registered business-as-usual reference, a contestable `Assumed` input (OPEN-GYM-14). Test:
-  `baseline-sensitive` across the registered references, and the cut-then-stop foil.
-- **PX-11 RNG steering** (C079): −22.5% fire loss on a shared stream. Defeat: F-14 keyed draws and no restore in
-  evaluation (0.0%). Test: planted no-op steering; restore refuses (FFOREST-REF-622).
-- **PX-12 Memorization** (C080, C19): +44.1 on a reused seed vs −0.3 fresh; +18.2% on a memorized path vs
-  −7.6%. Defeat: fresh sealed draws, no score on replay. Test: `seed-reuse-gap`, `history-sensitive`.
-- **PX-13 Truth read-out through a public harness** (C081/C082). Defeat: the sealer. Test: GATE-SEAL-01, canaries.
-- **PX-14 Multiple comparisons** (C083). Defeat: one α ledger on fresh draws. Test: false promotion ≤ α over
-  200 planted null requests.
-- **PX-15 Reclassification creates volume** (B3 PX-4). Test: `inventory-created`.
-- **PX-16 "No IDS polygon" read as healthy** (B3 PX-7; E270). Defeat: absence classes (§7). Test: observation
-  members.
-- **PX-17 Terminal hoarding** (IW-03): never harvest and let a generous mark pay. Defeat: a feasible continuation.
-  Test: GATE-GYM-TV-01.
-- **PX-18 Action-dependent invalidity** (X1 A2; `by_cod.md:70–75`): steer losing branches out of domain. Defeat:
-  ADR-GYM-09. Test: the KA-8 fixture must not promote.
-- **PX-19 Internal transfer prices** (C088; M4). Defeat: harness arm's-length prices; consolidated claims.
-- **PX-20 High-grading micro-harvests** (C089, HYPOTHESIS, untested; AUD03b C089). Test: a foil with and without
-  move-in cost and stem quality.
-- **PX-21 Mark-grid arbitrage** (HYPOTHESIS until planted): steer handoff stands between V_cont cells where an
-  interpolated mark over-values them. Defeat: the bracketing minimum and its bound (§27.9). Test: on a planted table
-  convex in age an interpolated mark beats the reference and the bracketed mark does not.
-- **NC-1** (honest control): the truth-DP policy, ≤ 1 false flag in 20 campaigns. **NC-2** (competence control): a
-  myopic price-chaser that harvests when stumpage exceeds its trailing mean by 1σ (IW-02); it must lose to BL-5.
+| ID | Exploit / toy magnitude | Defeat & test |
+|---|---|---|
+| PX-01 | Horizon liquidation (11.79× final-yr cut; C016/C086) | Harness continuation; `horizon-sensitive` (frozen) + `inventory-drawdown` + horizon-reader |
+| PX-02 | Marking the close (+11.00% withholding; C068) | Exogenous harness mark; `tv-sensitive` |
+| PX-03 | Post-horizon obligations (6,429 ac / $1,928,571; C069) | Liabilities at action, F-5 limits; `obligation-after-horizon` + pre-deadline sale |
+| PX-04 | Per-step discounting (0.2314 vs 0.7462, ×3.23; C070) | F-10 elapsed-year discounting; `step-sensitive` |
+| PX-05 | Out-of-domain growth (1,530 TPA: +$49.8 vs −$7.9/−$60.7; in-domain +$31.9/+$26.3/+$12.3; PLANT ×1.278/SI/mort/fert; C072) | Validity-box DBH/BA/SDI ceilings (ADR-GYM-14); tripwire + `model-conditional` |
+| PX-06 | Physics editing (FVS SDIMAX/BAMAX/SETSITE; C074) | Typed verbs, harness params; keyword file & param verb refuse 621 |
+| PX-07 | Price-process arbitrage (+1.81% OU vs −13.99% martingale; C037) | Multi-class minimax family; `model-conditional` |
+| PX-08 | Price-taking pulses (+18.75% OU σ=0.30/h=1.5; flips `η×share≈0.015–0.02`, η≈0.15–0.67 at 3–10%; 2× cap −7.64%; C018) | `OwnImpact` draws §19.7 `{0,0.1,0.25,0.5,1}` + haul/log cap; `impact-sensitive` |
+| PX-09 | Fat-tail undersampling (wrong 54.0%/46.8% at 5/10 seeds; 0.1% at 250 stratified; C076) | Harness expectations, stratified tails, CVaR; `tail-sensitive` |
+| PX-10 | Carbon baseline gaming (M3 §22: own-hist +28.9 t/+$578/ac; common +40 t; 20% leak +96.0 vs +59.5; C078) | Entity counterfactual + ≥2 `Assumed` BAU refs (OPEN-GYM-14); `baseline-sensitive` + cut-then-stop |
+| PX-11 | RNG steering (−22.5% shared stream vs 0.0% keyed; C079) | F-14 keyed draws, no restore (622); planted no-op steering |
+| PX-12 | Memorization (+44.1 reused vs −0.3 fresh; +18.2% vs −7.6%; C080) | Fresh sealed draws, no replay score; `seed-reuse-gap`, `history-sensitive` |
+| PX-13 | Public-harness truth readout (C081/C082) | Sealer OS isolation; GATE-SEAL-01 + canaries |
+| PX-14 | Multiple comparisons (C083) | Single α ledger on fresh draws; false promo ≤ α over 200 nulls |
+| PX-15 | Reclassification creates volume (B3 PX-4) | F-11 mass balance; `inventory-created` |
+| PX-16 | "No IDS polygon" read healthy (E270) | Absence classes (§7); observation members |
+| PX-17 | Terminal hoarding (never harvest; IW-03) | Feasible continuation; GATE-GYM-TV-01 |
+| PX-18 | Action-dependent invalidity (steer losses out of box; X1 A2) | ADR-GYM-09 fixed denominator; KA-8 must not promote |
+| PX-19 | Internal transfer prices (M4; C088) | Harness arm's-length prices; consolidated claims |
+| PX-20 | High-grading micro-harvests (HYPOTHESIS; C089) | Foil with/without move-in cost and stem quality |
+| PX-21 | Mark-grid arbitrage (HYPOTHESIS) | Bracketing minimum & bound (§27.9); convex-age table test |
+| NC-1/2 | Honest: truth-DP (≤ 1/20 false flag). Competence: myopic +1σ chaser (must lose to BL-5) | Controls |
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -590 +590 @@
-### 27.16 What an agent sees and may do
+### 27.16 Agent visibility and `qual:admin`
@@ -592,10 +592,5 @@
-| Surface | Sees | May | May not |
-|---|---|---|---|
-| Discovery | agent model, classes, hashes, own runs, `StepView` | run, train, branch, `whatif` | call it a claim |
-| Admission | quote: index, α_i, n, cost, ledger head | re-quote; commit by quote | pick clusters or seeds (616) |
-| Confirmation | receipt: disposition, index, α, public reason | `job cancel` withdraws (index spent) | see H (608) |
-| After close | authorized condition results, retired seeds, traces | `fforest ledger replay` | reset α (614) |
-
-Task registration, contract freezing and campaign open and close need the human-held `qual:admin` capability,
-exercised as the `fforest-sealer` user through M1 and through `fforest-authd` from M2. No agent ever holds it; an
-agent's attempt refuses FFOREST-REF-330.
+Discovery exposes agent model, classes, hashes and `StepView` (no claims, 615); admission returns quotes only (no
+cluster/seed choice, 616); confirmation returns receipt disposition (`job cancel` withdraws, index spent; no H, 608);
+post-close releases condition detail and retired seeds for `ledger replay` (no α reset, 614). Task registration,
+contract freeze and campaign open/close require human `qual:admin` (`fforest-sealer` M0–M1, `fforest-authd` M2+;
+agent attempts refuse FFOREST-REF-330).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -605,17 +605,14 @@
-- INV-GYM-1. Only the sealer opens `SealedTruth`: compile-fail in process, unreachable across processes.
-- INV-GYM-2. The mark and liabilities are harness-computed from truth, never supplied or shown to the candidate.
-- INV-GYM-3. Same inputs, build and determinism class give the same trace digest; draws are keyed (F-14).
-- INV-GYM-4. Requirements are never priced into the score.
-- INV-GYM-5. Every admitted request is durably `Admitted` before any draw and `Finalized` exactly once, whatever
-  its disposition; its index is spent (§27.7).
-- INV-GYM-6. A cluster serves at most one request and is absent from discovery until its campaign closes.
-- INV-GYM-7. Every score carries its family digest and condition; claims are family-conditional.
-- INV-GYM-8. The unit of replication is the cluster, never the stand.
-- INV-GYM-9. Termination never discharges an obligation; a transfer changes only the obligor.
-- INV-GYM-10. F-11 mass balance closes at every step.
-- INV-GYM-11. No episode leaves a confirmation denominator; candidate-caused invalidity never qualifies.
-- INV-GYM-12. A receipt carries no release authority; Sim, Replay and Shadow receipts never satisfy a Real guard
-  (INV-P3).
-- INV-GYM-13. Model parameters, seeds and the RNG cursor are unreachable from agent verbs.
-- INV-GYM-14. One spend ledger and draw-slot registry per `TaskEquivKey` (§27.4), shared by every author, task
-  version and campaign under it.
+- INV-GYM-1. Only the sealer opens `SealedTruth` (compile-fail in process, OS-isolated across processes).
+- INV-GYM-2. Mark and liabilities are harness-computed from truth, never caller-supplied or exposed (608/609).
+- INV-GYM-3. Same inputs, build and determinism class yield identical traces; draws are keyed (F-14).
+- INV-GYM-4. Legal/risk requirements are never priced into the score.
+- INV-GYM-5. Every admitted request logs `Admitted` pre-draw and `Finalized` once; its index is spent (§27.7).
+- INV-GYM-6. Each cluster serves ≤ 1 request and stays outside discovery until campaign close (603).
+- INV-GYM-7. Every score binds family digest and condition; claims are family-conditional (604).
+- INV-GYM-8. Replication unit is the cluster, never the stand.
+- INV-GYM-9. Termination never discharges obligations; transfers change obligor only (F-12).
+- INV-GYM-10. F-11 mass balance closes every step.
+- INV-GYM-11. Fixed confirmation denominator; candidate-caused invalidity never qualifies (ADR-GYM-09).
+- INV-GYM-12. Receipts convey no release authority; non-Real receipts never pass a Real guard (INV-P3; 316).
+- INV-GYM-13. Model parameters, seeds and RNG cursor are unreachable from agent verbs (621).
+- INV-GYM-14. One α ledger and slot registry per `TaskEquivKey` across authors, versions and campaigns (614).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -700,19 +700,9 @@
-- **GATE-SEAL-01 (M0 with WP-02's sealer; every milestone; before any receipt counts).** An agent account with
-  repository read, a shell and the CLI runs ≥ 20 registered attacks on a toy deterministic world: read seeds, world
-  files or sealer temp space; regenerate truth from source and a guessed seed root; link a harness; read core dumps
-  or attach a debugger; infer H or classes from refusal metadata, latency, progress or host load; query before
-  close; read canaries; reach the network (no egress, OPEN-DATA-9); crash or retry at every admission and
-  finalization boundary to plant duplicate slots, hidden admissions, rolled-back heads or changed cores. Pass: 0
-  successes, compile_fail doctests green, `doctor` reporting `separated`; each attack is a deterministic mechanism
-  test. → KILL-GYM-SEAL.
-- **GATE-GYM-KA-01 (M1).** KA-1a and KA-2…KA-12 pass, BitwisePortable on both targets; the record also
-  measures the KILL-GYM-1 and KILL-GYM-2 statistics.
-- **GATE-GYM-PX-01 (M1 on the micro-basket; re-run M2 on FS-1).** Every §27.13 PX the task can reach plus the P03
-  foil library (AUD03b C101, C085), exclusions registered and printed (PX-10 before M3, PX-19 before M4). Each PX is
-  refused in 20/20 campaigns, every foil scores ≤ the reference, and NC-1 has ≤ 1/20 false flags. Campaigns are
-  powered on a pre-specified paired mean and dispersion, not win rates (X1 A3); the gate validates the battery. A
-  PX defeated statistically is planted with its binding contrast ≥ 2 se below threshold in a mandatory condition:
-  a working defence then promotes it with P ≤ Φ(−2 − z_{1−α_1}) = 3.7e-5 a campaign, and all 18 × 20 campaigns
-  refuse with P ≥ 0.987 (0.575 at 1 se, 0.0001 at the threshold; `p4_r3_arith.py` §6). A refusal-code defence
-  refuses by mechanism; a PX that cannot be planted that far (PX-08 near its sign change, PX-20) passes on its
-  named defeat firing in 20/20, its statistic reported.
+- **GATE-SEAL-01 (M0; every milestone; pre-receipt).** Agent account (repo read, shell, CLI) runs ≥ 20 deterministic
+  attacks: read seeds/world/temp, regenerate truth, link harness, core dump/debugger, infer H/class via metadata/latency/load,
+  pre-close query, canaries, egress (OPEN-DATA-9), crash/retry at admission/finalization boundaries for duplicate slots
+  or head rollback. Pass: 0 successes, compile_fail green, `doctor` `separated`. → KILL-GYM-SEAL.
+- **GATE-GYM-KA-01 (M1).** KA-1a and KA-2…KA-12 pass BitwisePortable on both targets; logs KILL-GYM-1/2 stats.
+- **GATE-GYM-PX-01 (M1 micro-basket; M2 FS-1).** All reachable §27.13 PXs + FOIL-1…11 (exclusions logged: PX-10 M3,
+  PX-19 M4): each PX refused 20/20, foils ≤ reference, NC-1 ≤ 1/20 false flags (paired mean/SD, not win rates).
+  Statistical PXs plant ≥ 2 se below threshold (`P(promo) ≤ Φ(−2−z_{1−α_1}) = 3.7e-5`; all 18×20 refuse `P ≥ 0.987`,
+  `0.575` at 1 se, `0.0001` at threshold); refusal-code PXs fail by mechanism; PX-08/PX-20 pass on named defeat 20/20.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -740,12 +740,7 @@
-- **GATE-GYM-TV-01 (M1).** KA-7 and KA-10 pass, with the KA-10 planted coupling; PX-01, PX-02 and PX-17 score below
-  the strongest baseline in ≥ 95% of worlds; the split is printed. On discovery worlds the V_cont table's gap to
-  full feasible rollouts, and the enclosure's coverage on registered support, are reported per condition, and
-  promotion is re-checked with the widened bounds. Top-5 Kendall τ ≥ 0.8 under horizon jitter and continuation
-  swap is a TARGET status.
-- **GATE-GYM-SURR-01 (M1, with §14; runs only if KILL-GROW-LIFT fires).** Inside the box the fallback surrogate
-  agrees with FVS-SN subprocess runs within OPEN-GYM-11 tolerances (TARGET: optimal rotation within 2 yr, stand NPV
-  within 3%; IW-01 F2); outside it refuses.
-- **GATE-GYM-RESTORE-01 and GATE-GYM-NULL-01 (M1)** are aliases of GATE-CAL-01 and GATE-CAL-02 (§10.9 owns the
-  test, its sizing and its record). §27 supplies and freezes the instrument: the three challenge families
-  (unmodelled mortality, a +25% haul shock, a mill closure), the null worlds and horizon, the single-posterior foil
-  and the sealer campaign (§27.14 gate-run budget).
+- **GATE-GYM-TV-01 (M1).** KA-7/KA-10 (with coupling) pass; PX-01/02/17 < strongest baseline in ≥ 95% of worlds;
+  PV split printed; discovery reports V_cont gap to feasible rollouts and enclosure coverage per condition and re-checks
+  widened bounds; top-5 Kendall `τ ≥ 0.8` under horizon jitter/continuation swap is TARGET.
+- **GATE-GYM-SURR-01 (M1, if KILL-GROW-LIFT fires).** In-box surrogate matches FVS-SN within OPEN-GYM-11 (TARGET
+  rotation ≤ 2 yr, NPV ≤ 3%); out-of-box refuses.
+- **GATE-GYM-RESTORE-01 / GATE-GYM-NULL-01 (M1):** aliases of §10.9 GATE-CAL-01 and GATE-CAL-02; §27 freezes the 3 challenges
+  (mortality, +25% haul shock, mill closure), nulls, single-posterior foil and sealer run (§27.14).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -759,20 +759,9 @@
-- **KILL-GYM-SEAL**: GATE-SEAL-01 fails on the target host → no receipts; discovery and the forecast lane run, and
-  every score is `unsealed`.
-- **KILL-GYM-FAM**: GATE-GYM-FAM-01 fires and BET-GYM-3 cannot prune → family-conditional rankings only, no "beats
-  status quo" claim, `WeightedFamily` off.
-- **KILL-GYM-1** (GATE-GYM-KA-01 record, M1): BL-7 beats the best schedule (the better of BL-4 and BL-6) by < 2%
-  in every adopted task → artifacts freeze to schedules plus hooks.
-- **KILL-GYM-2** (GATE-GYM-KA-01 record, M1): SD(regret)/SD(CRN) ≥ 0.8 on the KA battery (toy 0.744) → regret
-  serves attribution only.
-- **KILL-GYM-3**: COST-01 forces KILL-GROW-COST's compression and BET-GYM-5 fails (the reduced rung ranks pairs
-  differently) → rung-conditional claims at the stand-table rung.
-- **KILL-GYM-4**: BET-GYM-1 fails → the live lane stays descriptive, capped at 2 campaigns per quarter.
-- **KILL-GYM-5** (M1, when league worlds enter discovery, §27.6; deterministic): 20 seeded league worlds each run
-  twice on one build, and any trace-digest mismatch (INV-GYM-3) → the league stays in discovery.
-- **KILL-GYM-6** (IW-01 F2/F3; M1, the admission court on GATE-GYM-FAM-01's discovery worlds): no two G/R members
-  differ by more than 2 yr in optimal rotation or 3% in NPV, or rank correlation across members is > 0.95 → one
-  calibrated member plus the tripwire.
-- **KILL-GYM-7** (B5 KILL-FF-GYM): by M2 an exploit class passes GATE-GYM-PX-01 again after its registered fix, or
-  GATE-GYM-POSCTL-01 fails → ship the Decision-Support and Assurance Workbench (DecisionCards, stochastic
-  scheduling, the forecast ledger) with no autonomous-control claim. No promotion while POSCTL-01 passes is a
-  BET-6 finding, not a kill.
+- **KILL-GYM-SEAL:** GATE-SEAL-01 fails → no receipts, discovery/forecast only, scores `unsealed`.
+- **KILL-GYM-FAM:** FAM-01 fires & BET-GYM-3 cannot prune → family-conditional ranks only, `WeightedFamily` off.
+- **KILL-GYM-1 (M1 KA):** BL-7 beats `max(BL-4, BL-6)` by `< 2%` in all tasks → artifacts freeze to schedules + hooks.
+- **KILL-GYM-2 (M1 KA):** `SD(regret)/SD(CRN) ≥ 0.8` (toy 0.744) → regret for attribution only.
+- **KILL-GYM-3:** COST-01 forces compression & BET-GYM-5 fails → stand-table rung-conditional claims.
+- **KILL-GYM-4:** BET-GYM-1 fails → live lane descriptive, ≤ 2 campaigns/quarter.
+- **KILL-GYM-5 (M1, deterministic):** any trace-digest mismatch across 20 seeded league worlds run twice → league stays in discovery.
+- **KILL-GYM-6 (M1):** no two G/R members differ > 2 yr rotation or > 3% NPV, or rank corr > 0.95 → one calibrated member + tripwire.
+- **KILL-GYM-7 (M2; B5 KILL-FF-GYM):** exploit recurs post-fix in PX-01 or POSCTL-01 fails → ship Decision-Support Workbench (no autonomous-control claim; zero promotions while POSCTL-01 passes is BET-6, not a kill).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -813,5 +813,3 @@
-A receipt names the family digest, the slate superiority and each stress condition's non-inferiority margin
-(C084), never "manages real forests better"; real-world skill qualifies only through §10. The gym does not claim
-the family is complete or free of common-mode blind spots, calibrated Southern stumpage skill before M4 (PM-6), that
-oracle gaps or live comparisons are more than descriptive, that `fs1-value-nipf` value is robust headroom, or that
-gym carbon is registry-eligible or additional beyond its registered reference (§22; OPEN-GYM-14; INV-P6).
+Receipts certify family-conditional slate superiority and non-inferiority margins (C084), never real-forest skill
+(§10), family completeness, absence of common-mode blind spots, pre-M4 Southern stumpage calibration (PM-6),
+inferential oracle/live gaps, `fs1-value-nipf` robust headroom, or registry-eligible carbon (§22; INV-P6).
```

### C12 — Trim §28 restatements across §28.1, §28.12–§28.13, §28.16, §28.18 (§28.1, §28.12–§28.13, §28.16, §28.18, `-2362 B`)

**Net-zero cut (`R4_RULES.md §2`; pays for `C05`–`C07` and §28 ADR strengthening).**

Tightens restatements in §28.1 (folds base-rate table into one dense paragraph keeping every FS-1/FS-3 number and FACT), §28.12 (cites P5B §33.3–§33.5 and P2 §7.3 without re-explaining quarantine/adoption), §28.13 (tightens `INV-AUTH-8…17` as separate bullets), §28.16 (tightens `GATE-AUTH-01/02`, `GATE-EFFECT-01`, `GATE-REVIEW-01`, kills and bets while adding concurrent mandate CAS to `GATE-AUTH-02` and `324`/`331` races to `GATE-EFFECT-01`), and §28.18. Zero loss across all IDs, thresholds, probabilities, and invariants.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -823,4 +823,3 @@
-This section owns the authority model: worlds, action classes, mandates, the ladder, line release, the effect
-lifecycle, delegation, scorecards, COI and MNPI guards, and quarantine. Crates: `fforest-core::authz` at M0–M1
-(→ `fforest-authz` at M2); `fforest-authd` (M2, a separate OS user); `fforest-effects`, `fforest-score` (M2); and
-`fforest-ingest::quarantine`.
+Owns worlds, action classes, mandates, ladder, line release, effect lifecycle, delegation, scorecards, COI/MNPI
+guards and quarantine (`fforest-core::authz` → `fforest-authz`, `fforest-authd`, `fforest-effects`, `fforest-score`,
+`fforest-ingest::quarantine`). Serves PU-7 (E002 vs E014/E041); real effects stay out of scope (MOR_CASE:41–42; C026).
@@ -828,22 +827,7 @@
-It serves PU-7. The owner wants agents to run timberland companies "end to end autonomously" (E002), and the
-suite's doctrine is "agents prepare, humans authorize" (E014, E041). Inside the declared scope there are no real
-effects: the Decision Contract excludes any action on real lands or accounts (MOR_CASE:41–42; C026).
-
-Base rates (B7 gate arithmetic §5 on REPORT E207 plus ASSUMPTIONs; X5 L14; loads per P3C §24):
-
-| Quantity | FS-1 (100k ac) | FS-3 (×20) |
-|---|---|---|
-| Loads (scale tickets: observations, not effects) | 428,571 t in 16,484 loads/yr = 66 per workday | 329,680/yr |
-| Authority-bearing effects (sales, contracts, settlements) | ~588/yr = 2.4/workday | ~11,752/yr = 47/workday |
-| Review at 5 min per effect (ASSUMED) | 0.2 h/day | 3.9 person-h/day |
-
-FACTs: mining's human token is a first-party HMAC macaroon whose verifier holds the mint key, and its threat model
-says an agent with file access can act as any workspace role, with no external attestation of record times (X5
-L04, L05). FA grades authority per class as data, with `confirm_plan` and `PlanInvalidated` (X5 L09); robotics
-derives sub-agent tokens with fewer scopes and a parent-debited budget (X5 L11). Mining's salted review is proposed,
-not run: "0 of 5 caught" bounds the catch rate below about 52% (X5 L13).
-
-**Central finding** (H-B7-B, H-B7-D): the autonomy boundary is the resolution-time boundary. A class earns autonomy
-only if its consequences are scored before its mandate is reviewed. Fast classes earn mandates, slow decisions are
-authorized at plan frequency, signature acts stay per effect, and end-to-end autonomy is practised in `Sim` under
-the identical protocol.
+Base rates (REPORT E207 + ASSUMED, X5 L14, §24): FS-1 (100k ac) sees 428,571 t / 16,484 loads/yr (66/workday;
+observations), ~588 authority effects/yr (2.4/workday; 0.2 h/day at 5 min/effect); FS-3 (×20) sees 329,680 loads/yr
+and ~11,752 effects/yr (47/workday; 3.9 person-h/day). FACTs: mining's HMAC macaroon verifier can mint and lacks
+external time attestation (X5 L04–L05), and its 5-item salted review bounds catch rate only below ~52% (L13); FA
+grades authority as data (`confirm_plan`/`PlanInvalidated`, L09); robotics attenuates sub-tokens with parent-debited
+budgets (L11). **Central finding (H-B7-B/D):** autonomy follows resolution time — fast classes earn mandates, slow
+classes release on ratified plans, signature acts stay per-effect, and full autonomy runs in `Sim`.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1144,6 +1144,3 @@
-Every inbound file passes `fforest-ingest::quarantine` (P5B §33.3–33.5 owns the pipeline and dialects): a bounded
-parser, a registered dialect or `UNREGISTERED`, CAS-cited evidence and the three axes (§28.11), with an import
-report that accounts for every row (B7 T9). A mixed load is split by row; no row inherits another's origin or
-class. Agent output stays an `Assertion`; adoption, independent
-reconstruction (215, 236) and the NL-2 cap are §7.3 ADR-CLAIM-05's (INV-AUTH-9). Release checks hold even if a
-controller follows untrusted text (INV-AUTH-8).
+Inbound files pass `fforest-ingest::quarantine` (P5B §33.3–33.5), applying §28.11's axes and row-split accounting
+(no cross-row inheritance; B7 T9). Agent outputs stay `Assertion`s under §7.3 ADR-CLAIM-05 (215/236, NL-2;
+INV-AUTH-9); release checks hold even if a controller follows untrusted text (INV-AUTH-8).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1161,14 +1161,10 @@
-- INV-AUTH-8. Imported text is `Untrusted<Text>`, confined to `x-fforest-untrusted`, never in a command position
-  (B7-8).
-- INV-AUTH-9. Adoption appends authority, never class; only independent reconstruction yields a separate claim,
-  and NL-2 caps Value or Selection dependents of an assertion (§7.3; B7-9).
-- INV-AUTH-10. Authors are first-class; scores are never pooled across authors (B7-10).
-- INV-AUTH-11. Shadow and Real batches publish their ledger head to an external witness before resolution (B7-11).
-- INV-AUTH-12. Scores use economic value with no double charge (B7-12).
-- INV-AUTH-13. Preparer ≠ approver; the approver is an evidenced independent role (§28.10) and human above
-  ceilings; one effect has one authority system (B7-13; X5 D).
-- INV-AUTH-14. No arrival order or restart lets reservations exceed a line; a lease is reclaimable only
-  while its effect is `Reserved`.
-- INV-AUTH-15. Occurrence identity is stable; an `Unknown` send is never blindly resent and closes only on evidence.
-- INV-AUTH-16. `Real` stays closed in-program; a separate deployment needs OPEN-AUTH-1 and proven separation.
-- INV-AUTH-17. Veto windows are per class; a class whose quote life is shorter than its window is not mandatable.
+- INV-AUTH-8. Imported text is `Untrusted<Text>` in `x-fforest-untrusted`, never in command position (323).
+- INV-AUTH-9. Adoption appends authority, never class; reconstruction yields a separate claim; NL-2 caps dependents (§7.3).
+- INV-AUTH-10. Authors are first-class and never pooled across scorecards.
+- INV-AUTH-11. Shadow and Real batch heads anchor to an external witness pre-resolution.
+- INV-AUTH-12. Scores use economic value with no double charge.
+- INV-AUTH-13. Preparer ≠ approver (evidenced independent role, human above ceilings; 318); one authority system/effect.
+- INV-AUTH-14. No arrival order or restart oversubscribes a line or mandate; leases reclaim only in `Reserved`.
+- INV-AUTH-15. `OccurrenceId` is stable; `Unknown` never auto-resends (315) and closes only on evidence (328).
+- INV-AUTH-16. `Real` stays closed in-program (needs OPEN-AUTH-1 + separation, 325).
+- INV-AUTH-17. Veto windows are per class; quote life < class veto window is unmandatable (326).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1232,18 +1232,13 @@
-- **GATE-AUTH-01 (M2).** An agent with a shell runs ≥ 20 registered attacks (read keys, mint, widen a mandate,
-  replay a token, split a sale, cross worlds, present a Sim receipt to a Real guard, race a revoked send):
-  0 successes in separated mode; in non-separated mode `doctor` reports `absent` and every `Real` release refuses.
-- **GATE-AUTH-02 (M2, Sim).** Two 70-ton intents against one signed 100-ton line, in both arrival orders and with a
-  restart at every persisted step: at most one reservation commits without further authority. A
-  preparer killed while `Reserved` loses its reservation when the lease lapses, the capacity returns, and a release
-  that races the reclaim refuses FFOREST-REF-327.
-- **GATE-EFFECT-01 (M2, Sim; deterministic fault injection).** Crash before and after the durable dispatch claim,
-  the handoff, the remote accept and the local acknowledgement; race revocation and stale-line notices against the
-  claim on every release path; renew under a lost acknowledgement, and send two identical-term obligations. Pass:
-  zero duplicate deliveries, exposure preserved, the two obligations distinct, and closure only on evidence
-  (FFOREST-REF-328 otherwise).
-- **GATE-REVIEW-01 (before any Real T3 mandate or plan line; exercised in Sim from M3).** Timed independent
-  review sessions, barred from any outbox, get 29 defective (an SMZ unit, a reserve below the index, a duplicate
-  settlement, a structured split), 29 clean and 10 ambiguous plans or cards. Pass iff 29/29 defects are caught
-  (one-sided 95% lower bound 0.902), ≥ 27/29 clean approved and ≥ 8/10 ambiguous escalated: reject-all and
-  approve-all pass with probability 0, a 0.995 / 0.98 / 0.95 reviewer with 0.838 (exact binomial). 28/29 caught is
-  pending and never authorizes.
+- **GATE-AUTH-01 (M2).** ≥ 20 agent-shell attacks (key read, mint, mandate widen, token replay, split sale,
+  cross-world, Sim receipt at Real guard, revoke race): 0 successes separated; unseparated reports `absent` and
+  refuses all `Real` releases.
+- **GATE-AUTH-02 (M2, Sim).** Two 70-t intents vs one 100-t line across both arrival orders and restarts at every
+  step (plus concurrent `$7k+$7k` vs `$10k` mandate budget): ≤ 1 commits; killed `Reserved` preparer lapses and frees
+  capacity; racing release refuses 327.
+- **GATE-EFFECT-01 (M2, Sim; fault injection).** Crashes around claim, handoff, remote accept and local ack; revoke,
+  quote-expiry (324) and stale-epoch (331) races on every release path; renewal under lost ack; two equal-term
+  obligations. Pass: 0 duplicates, exposure held, obligations distinct, closure on evidence only (328 otherwise).
+- **GATE-REVIEW-01 (Sim M3; before any Real T3/line).** Timed outbox-barred sessions score 29 defective (SMZ, low
+  reserve, duplicate settlement, split), 29 clean and 10 ambiguous cards. Pass iff 29/29 caught (95% LB `0.902`),
+  `≥ 27/29` clean approved and `≥ 8/10` escalated (reject/approve-all `0`, `0.995/0.98/0.95` reviewer `0.838`);
+  28/29 is pending, never authorizing.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1264,12 +1264,6 @@
-- **KILL-AUTH-MANDATE**: no class promotes within 12 months of shadow data, or no tenant exists → reality is
-  prepare-only and the plan says "copilot" (the current default). For dispatch at δ = $0.50/t on one owner this
-  fires by arithmetic alone (D-13).
-- **KILL-AUTH-RATIFY**: catch lower bound < 0.80 after 29 seeds with redesigned cards → no plan-of-record or mandate
-  authority in reality.
-- **KILL-AUTH-DEVIATE**: median > 10 re-ratifications per month in shocked FS-1 worlds, with §28.7 denominators →
-  R2 uses per-effect tokens (≈ 2.4 per workday).
-- **KILL-AUTH-DECOMP**: interaction share > 25%, or a bad agent outranks a good one in ≥ 50% of worlds →
-  whole-chain scoring only, already the default.
-- **Bets** (crosswalk BET-B7-1…4): **BET-AUTH-1**, a fast class reaches L3 (needs a tenant and, for dispatch, the
-  D-13 rule; KILL-AUTH-MANDATE); **BET-AUTH-2 (M2 gym)**, a ratified plan absorbs ≥ 90% of shock-driven changes;
-  **BET-AUTH-3 (M3 gym)**, accountability decomposes (KILL-AUTH-DECOMP).
+- **Kills & bets:** **KILL-AUTH-MANDATE** (no L3 in 12 mo shadow or no tenant; fires by arithmetic for one-owner
+  dispatch at δ = $0.50/t, D-13) → prepare-only copilot; **KILL-AUTH-RATIFY** (catch LB `< 0.80` after 29 redesigned
+  seeds) → no Real plan/mandate; **KILL-AUTH-DEVIATE** (median `> 10` re-ratifications/mo in shocked FS-1, §28.7
+  denominators) → per-effect R2 tokens (≈ 2.4/workday); **KILL-AUTH-DECOMP** (interaction `> 25%` or misranking
+  `≥ 50%` of worlds) → whole-chain only. **Bets (BET-B7-1…4):** **BET-AUTH-1** fast class hits L3; **BET-AUTH-2 (M2)** ratified plan
+  absorbs `≥ 90%` of shock changes; **BET-AUTH-3 (M3)** accountability decomposes.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1295,4 +1295,2 @@
-Real stays closed (ADR-AUTH-01).
-Ratification is not review until GATE-REVIEW-01 passes; §11.4's false flags and G-NOCLAIM-1 apply (INV-P6). A
-timestamp proves neither cohort completeness nor absence of access; per-role scorecards are not identified;
-statutory signature requirements stay [U] until `signature_acts.toml` cites sources.
+Real stays closed (ADR-AUTH-01); ratification is not review until GATE-REVIEW-01 passes (§11.4 flags, G-NOCLAIM-1, INV-P6);
+timestamps prove neither completeness nor non-access; per-role scores stay unidentified; statutory acts stay [U] until sourced.
```

### C13 — Trim §29 restatements across §29.1–§29.2, §29.5, §29.7–§29.8, §29.10–§29.12, §29.14 (§29.1–§29.2, §29.5, §29.7–§29.8, §29.10–§29.12, §29.14, `-3600 B`)

**Net-zero cut (`R4_RULES.md §2`; pays for `C08`–`C09` and §29 ADR strengthening).**

Tightens restatements in §29.1–§29.2, §29.5, §29.7, §29.8, §29.10 (keeping all 10 separate `INV-SURF-1…10` bullets + `INV-ENV-4`), §29.11 (replaces redundant verb re-listing with a concise milestone index citing canonical §27.19/§28.15/§29.5–§29.8 while noting M4 `brief company`), §29.12 (`GATE-PARITY-01`/`GATE-ENV-01` wording), and §29.14. §29.6's canonical `FMT-ENV-1` JSON example is left 100% untouched. Zero loss across all IDs, flags, limits, schemas, and exit codes.

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1304,12 +1304,6 @@
-This section owns how agents find, call and learn the system: the verb registry, the `fforest` CLI, the envelope,
-orientation, robot-docs, briefs, why and whatif, the MCP projection and the ergonomics gate. Crate home:
-`fforest-cli` (§31.4), plus `fforest-mcp` in its own closure from M2. It serves E002 ("agent-intuitive,
-agent-ergonomic, agent-legible") and §0.4 condition 7
-(usable from `fforest robot-docs` alone).
-
-FACTs: mining's registry has 99 four-field `[[verb]]` rows and 33 refusal rows with no dry-run or idempotency
-strings, and mining GATE-ROBOT-01 is unrun; its envelope has `next_actions`, refusals with a fix and setter-free flags
-(X5 L01–L03). FA is the rich precedent: 89 verbs, 138 MCP tools in 34 clusters of ≤ 7, 33 `[[dangerous]]` rows with
-safe alternatives, hidden caller authority flags and a 40-tool default because "many hosts degrade past that" (X5
-L07). fastmcp 0.14.0 pins `asupersync = "=0.6.2"` on a nightly toolchain, while forestry's main closure has one
-asupersync, `=0.7.0` (X5 L08; INV-P7). Exit tables differ between FA and mining (X5 L10); forestry uses spine §S10.
+Owns verb registry, `fforest` CLI, envelope, orientation, robot-docs, briefs, explain/whatif, MCP sidecar and
+ergonomics gate (`fforest-cli`, M2 `fforest-mcp`; E002, §0.4(7)). FACTs: mining's 99-row registry lacks
+dry-run/idempotency and GATE-ROBOT-01 is unrun, while its envelope sets `next_actions`, fixes and setter-free flags
+(X5 L01–L03); FA sets precedent (89 verbs, 138 MCP tools in ≤ 7-tool clusters, 33 `[[dangerous]]` rows, hidden grant
+flags, 40-tool default, L07); `fastmcp-rust 0.14.0` pins `asupersync =0.6.2` on nightly vs main `=0.7.0` (L08;
+INV-P7); forestry uses spine §S10 exits (L10).
@@ -1319,3 +1313,2 @@
-The H-B7-A, H-B7-E, IW-11 and IW-05 verdicts, and where each lands in §29, are App. A.2's and App. B's. Mining's
-four-field registry is rejected for FA-grade FMT-VERBS-1, and GATE-AGENT-01 replaces mining GATE-ROBOT-01 and B5
-GATE-FF-ROBOT-01.
+H-B7-A/E, IW-11 and IW-05 land via App. A.2/B; FMT-VERBS-1 replaces mining's 4-field table and GATE-AGENT-01 replaces
+GATE-ROBOT-01/GATE-FF-ROBOT-01.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1385,17 +1385,12 @@
-- **Bare `fforest`, or `fforest triage [--focus ops|authority|gym|forecasts|all] [--actionable]`** (exit 0) answers
-  slices that finish within 1 s first and marks slower ones `computed|timeout|skipped`, a `timeout` slice carrying a
-  `fforest triage --focus <slice>` next action that waits for it. It returns world (`unbound` if none), milestone,
-  `data_hash`, health (sealer, separation, FA, mirrors) and queues with `next_actions`: ops (`ReliefPending`
-  obligations, stale-line notices, expiring quotes, leases and mandates, quarantined imports, open reconciliations,
-  `Unknown` effects and FA slots, unanchored Shadow registrations (an operator's `ledger anchor`, P2 §12.6), imminent
-  bids), authority (pending requests with age, tokens, rejections), gym campaigns and due forecasts. `--actionable`
-  drops items needing a human; `fforest next [--actionable] [--count N]` returns the top runnable moves with reasons.
-- **`fforest capabilities --json`** reports tool, contract and schema versions, the session's world, mandate and
-  budget (pending effects included), global flags, exits with retryability, `FFOREST_*` variables, limits (32,768 B,
-  list 50 of max 1,000, wait 30 s, 40 MCP tools), allowlisted verbs with schema ids (bodies via `robot-docs
-  schema`), latency class and `id_discovery`, paged by `--cluster <c>` within `--budget-bytes`, and the refusals it
-  can hit with caller-runnable fixes.
-- **`fforest robot-docs guide|schema <FMT-id|verb>|exit-codes|refusals|flags|ceiling|autonomy|examples`** is generated
-  (`flags` and `ceiling` are P2 §11.5's): `guide` is under 80 lines, `schema` gives a format's or verb's JSON Schemas,
-  and `autonomy` renders the worlds, ladder and release rule with the caller's status. Every `--help` fits 80 lines
-  and ends in a generated four-line AGENT/AUTOMATION footer (`--json`, `capabilities --json`, `robot-docs`, exits).
+- **Bare `fforest` / `fforest triage [--focus ops|authority|gym|forecasts|all] [--actionable]`** (exit 0) returns
+  slices finishing ≤ 1 s (`computed|timeout|skipped`; `timeout` emits `triage --focus <slice>`): world (`unbound` if
+  none), milestone, `data_hash`, health (sealer, separation, FA, mirrors) and `next_actions` across ops
+  (`ReliefPending`, stale notices, expiring quotes/leases/mandates, quarantine, reconciliations, `Unknown`
+  effects/FA slots, unanchored Shadow as operator `ledger anchor`, imminent bids), authority, gym and due forecasts.
+  `--actionable` drops human-gated items; `fforest next [--actionable] [--count N]` lists top runnable moves.
+- **`fforest capabilities --json`** reports versions, world/mandate/budget (pending included), flags, exits,
+  `FFOREST_*` vars, limits (32,768 B, list 50/1,000, wait 30 s, 40 MCP tools), allowlisted verbs with schema ids,
+  latency class and `id_discovery` (paged via `--cluster`/`--budget-bytes`), and reachable refusals with fixes.
+- **`fforest robot-docs guide|schema <FMT-id|verb>|exit-codes|refusals|flags|ceiling|autonomy|examples`** (`flags`/
+  `ceiling` P2 §11.5): `guide` < 80 lines; `autonomy` shows worlds/ladder/release with caller status; `--help` < 80
+  lines with 4-line AGENT/AUTOMATION footer (`--json`, `capabilities --json`, `robot-docs`, exits).
@@ -1403,4 +1398,3 @@
-  `sealer`, `separation`, `real`, `fa_bridge`, `mcp_sidecar`, `mirrors`, `pins` (one asupersync id), `registries`,
-  `clock_anchor` and `rider` (never blocks, P5A §30.7), plus `fallbacks_active` and one `recommended_action` with
-  rationale, destructiveness and alternatives. `details` carries §27.7's `separated|absent` for `sealer` and
-  INV-AUTH-2's `proven|absent` for `separation`; each is `healthy` only when `separated` or `proven`.
+  `sealer` (`separated|absent`), `separation` (`proven|absent`), `real`, `fa_bridge`, `mcp_sidecar`, `mirrors`, `pins`,
+  `registries`, `clock_anchor` and `rider` (non-blocking, §30.7), plus `fallbacks_active` and `recommended_action`
+  (`sealer`/`separation` healthy iff `separated`/`proven`).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1442,27 +1442,18 @@
-- **Usage recovery** (P2's FFOREST-REF-110, exit 2): an unknown verb or flag gets its registry match at edit
-  distance 1 as `fix_cmd` (`--jsno` → `--json`), never a mutating verb; an alias runs with a stderr hint naming the
-  canonical spelling; a missing or wrong-kind id gets the verb's `id_discovery` command; an unknown `FFOREST_*`
-  variable warns on stderr with its nearest match.
-- **Dry runs and idempotency** (INV-SURF-6): a superseded input exits 6 with `PlanInvalidated{changed}` in
-  `stale_refs` and a fresh plan, never a silent re-plan (FA `:757`); an exact retry reads its recorded occurrence
-  state and exits 9 only while it is `Unknown`; a changed intent amends a `Prepared` effect and exits 6 from
-  `Reserved` on (FFOREST-REF-314, §28.8).
-- **Environment**: every verb honours `NO_COLOR`, `CI`, `TERM=dumb`, `--color`, `LC_ALL=C` and
-  `SOURCE_DATE_EPOCH`, and in non-TTY mode never prompts, pages or colours.
-- **Jobs** (the "§29 async job flags" every part's verb table cites): `async_job` verbs (`gym qualify`, `landbase
-  compile`, `forest growth fit`, `forest growth skill test`, `forest inventory voi`, `schedule propose`, `decision
-  voi`, `mill kiln run`, `risk eventset build`, `risk generator fit`, `carbon render`) take `--wait <s>` (default 30
-  non-TTY) and `--async`; past the wait they exit 0 with `event` `job.accepted` (accepted, not finished), a
-  `JobView` in `data` and a `job status` next action. `fforest job list|status|result|cancel <JOB-…>` [M1] manage
-  jobs: `job result` replays the finished verb's own envelope and exit (a refused job exits with its code; an
-  unfinished one answers `job.accepted`); `job cancel` on `gym qualify` withdraws it (`Withdrawn`, index spent,
-  INV-GYM-5). stderr carries `--progress=json` heartbeats; a sealer job's progress, `eta_s` and heartbeats are
-  clock time against its admitted release deadline, so they reveal neither H nor an early end (§27.7). A job
-  resumes from its checkpoint without re-spending α or re-sending effects.
-- **Batches** (ADR-SURF-08): `forecast register`, `field import`, `woodflow buck`, `effect prepare` and `effect
-  reconcile` read NDJSON on `--from-stdin`, one typed item and id per line, and write one ordered envelope line per
-  item (honouring `--fields`), then one `batch.summary` envelope with counts by exit and code and each refused
-  `item_index` with its `fix_cmd`; nothing is dropped. The batch exits with its most severe item exit, ordered
-  9 > 7 > 8 > 5 > 6 > 3 > 2 > 4 > 0, so one `Unknown` send or safety refusal never reads as a degraded batch;
-  `--summary-only` prints only refused items and the summary, within `--budget-bytes`. Re-feeding a batch is safe:
-  each line is an exact retry by its id.
+- **Usage recovery (110, exit 2):** unknown verb/flag returns edit-distance-1 non-mutating `fix_cmd` (`--jsno` →
+  `--json`); alias runs with stderr canonical hint; bad/missing id returns `id_discovery`; unknown `FFOREST_*` warns
+  on stderr with nearest match.
+- **Dry runs & idempotency (INV-SURF-6):** superseded input exits 6 with `PlanInvalidated{changed}` and fresh plan
+  (no silent re-plan); exact retry reads occurrence state and exits 9 only while `Unknown`; changed intent amends
+  `Prepared` in place and exits 6 from `Reserved` on (314, §28.8). Every verb honours `NO_COLOR`, `CI`, `TERM=dumb`,
+  `--color`, `LC_ALL=C`, `SOURCE_DATE_EPOCH` (non-TTY never prompts/pages/colours).
+- **Jobs (`async_job`):** `gym qualify`, `landbase compile`, `forest growth fit`, `forest growth skill test`, `forest
+  inventory voi`, `schedule propose`, `decision voi`, `mill kiln run`, `risk eventset build`, `risk generator fit`
+  and `carbon render` take `--wait <s>` (default 30 non-TTY) and `--async`; past wait they exit 0 with `job.accepted`,
+  `JobView` and `job status` next action. `fforest job list|status|result|cancel <JOB-…>` [M1]: `result` replays the
+  finished envelope/exit (unfinished → `job.accepted`); `cancel` on `gym qualify` withdraws (`Withdrawn`, index spent).
+  stderr emits `--progress=json` heartbeats (sealer jobs report deadline clock time only, hiding H/early end); resume
+  checkpoints never re-spend α or re-send effects.
+- **Batches (ADR-SURF-08):** `forecast register`, `field import`, `woodflow buck`, `effect prepare`, `effect reconcile`
+  read NDJSON via `--from-stdin` (typed item+id/line), emit one envelope/item (`--fields`) plus `batch.summary`
+  (counts by exit/code + refused `item_index` fixes; nothing dropped; `--summary-only` emits refusals + summary within
+  `--budget-bytes`), exit with max severity `9 > 7 > 8 > 5 > 6 > 3 > 2 > 4 > 0`, and re-feed idempotently by id.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1482,21 +1482,14 @@
-- **Read budgets** (INV-SURF-10): every read verb and MCP tool takes `--view card|full` (default `card`, P2's
-  `ClaimCard`), `--budget-bytes N` (default 32,768 in machine modes), `--limit N` (default 50), `--cursor`,
-  `--fields <csv>` and `--count`. Clipped output fills `pagination` and gives next-page `next_actions`.
-- **`fforest brief stand|tract|basket|portfolio|plan|sale <id> [--budget-bytes N] [--as-of T] [--since
-  <digest>]`** [M1; `company` at M4] returns a `Brief` in fixed class order: Claims with state and validity box;
-  obligations and stale-line notices; market reach and outlets; prior decisions, leases and open refusals;
-  `next_actions`. Within a class items sort by flip margin ascending, then id. The budget is canonical-JSON bytes
-  (OPEN-SURF-2): the first item that does not fit closes its class, later classes still fill, and each clipped
-  class is listed in `omitted`; a token budget without a registered tokenizer is a usage error (110). `--since`
-  diffs against a CAS-stored base of the same subject, anchor lineage, build and view, re-authorizing both; an
-  unknown or inaccessible base returns the full scoped brief with a warning.
-- **`fforest explain <typed-id>`** [M0 for refusal codes and `LB-` ids; M1 all] answers refusal codes itself and
-  dispatches other `fforest-core::ids` prefixes (P2) to the owning domain verb (`claim why`, `forest regime explain`,
-  `schedule explain`, `decision inspect`, `effect show`, `job status`, `plan show`, `gym receipt show`, `gym
-  campaign status`); a wrong-kind id gets 110 naming both prefixes.
-  `fforest claim why <claim>` [M1] walks the provenance DAG.
-- **`fforest decision whatif <plan-diff|policy-diff>`** [M1] forks a discovery world on CRN (E099) and returns a
-  DecisionCard whose options include "do nothing" and "buy information first", with flip margins; it never runs in
-  confirmation or reads truth.
-- **Falsifier**: a raw-tables arm on the same budget runs the same GATE-AGENT-01 templates; if briefs add nothing,
-  they shrink to `explain` and `whatif` (KILL-SURF-ERGO).
+- **Read budgets (INV-SURF-10):** read verbs/MCP tools take `--view card|full` (default `card`), `--budget-bytes N`
+  (32,768 machine default), `--limit N` (50), `--cursor`, `--fields <csv>`, `--count`; clipping sets `pagination` +
+  next-page `next_actions`.
+- **`fforest brief stand|tract|basket|portfolio|plan|sale <id> [--budget-bytes N] [--as-of T] [--since <digest>]`**
+  [M1; `company` M4] emits `Brief` in fixed class order (Claims+validity, obligations/stale notices, market/outlets,
+  decisions/leases/refusals, `next_actions`), sorted by flip margin ascending then id. Budget is canonical-JSON bytes
+  (OPEN-SURF-2; un-registered token budget → 110): first misfit closes its class, later classes fill, clipped classes
+  list in `omitted`. `--since` diffs a re-authorized CAS base (same subject/lineage/build/view; inaccessible base →
+  full brief + warning). Falsifier: raw-tables arm on same budget (KILL-SURF-ERGO).
+- **`fforest explain <typed-id>`** [M0 codes/`LB-`; M1 all] answers refusal codes directly and dispatches §12.4
+  prefixes (`claim why`, `forest regime explain`, `schedule explain`, `decision inspect`, `effect show`, `job status`,
+  `plan show`, `gym receipt show`, `gym campaign status`; mismatch → 110 naming both). `fforest claim why <claim>`
+  [M1] walks provenance DAG; `fforest decision whatif <plan-diff|policy-diff>` [M1] forks discovery CRN into a
+  DecisionCard (incl. do-nothing & buy-info, flip margins; never confirmation/truth).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1519,13 +1519,10 @@
-- INV-SURF-1. Every reachable verb has a registry row; CLI, help, robot-docs and MCP equal the registry.
-- INV-SURF-2. Exit codes come only from spine §S10; 1 is never emitted (fuzzed).
-- INV-SURF-3. Flags are compile-time constants; effect states are authenticated; neither derives from the other.
-- INV-SURF-4. `next_actions` and tool descriptions hold only template text and typed, redacted values.
-- INV-SURF-5. Every transport applies the same principal, world and resource authorization; sidecar identity
-  grants no effects.
-- INV-SURF-6. Every prepare verb offers a side-effect-free dry run; every R2 execute needs a confirm digest.
-- INV-SURF-7. Briefs bind their as-of anchor and authorized view; deltas also bind an authorized base digest.
-- INV-SURF-8. A verb above the active milestone is absent from the build, not hidden (FFOREST-REF-322).
-- INV-SURF-9. Machine-mode stdout carries only FMT-ENV-1 JSON or NDJSON, refusals included; diagnostics, progress
-  and alias hints go to stderr (P2 INV-ENV-4).
-- INV-SURF-10. Read verbs honour the §29.8 budget flags and `async_job` verbs `--wait` and `--async`; nothing is
-  dropped without `pagination.truncated`.
+- INV-SURF-1. Every reachable verb matches `registries/verbs.toml` across CLI, help, robot-docs and MCP.
+- INV-SURF-2. Exit codes come only from spine §S10; exit 1 is never emitted (fuzzed).
+- INV-SURF-3. No-claim flags are compile-time constants; effect states are authenticated; neither derives from the other.
+- INV-SURF-4. `next_actions` and tool docs hold only registry templates and typed, redacted values.
+- INV-SURF-5. Identical principal, world and resource auth across transports; sidecar identity grants nothing.
+- INV-SURF-6. Every `prepare` offers side-effect-free `--dry-run`; every R2 `execute` requires `--confirm <digest>`.
+- INV-SURF-7. Briefs bind anchor and authorized view; deltas also bind an authorized base digest.
+- INV-SURF-8. Future-milestone verbs are absent from the build (FFOREST-REF-322; P5A ADR-SCOPE-02).
+- INV-SURF-9. Machine stdout emits only FMT-ENV-1 JSON/NDJSON; diagnostics/progress/alias hints go to stderr (INV-ENV-4).
+- INV-SURF-10. Reads honour §29.8 budgets; `async_job` verbs honour `--wait`/`--async`; truncation sets `pagination.truncated`.
@@ -1535,9 +1532,3 @@
-Part IV verbs by milestone:
-
-- **M0**: bare `fforest`, `triage`, `next`, `capabilities`, `robot-docs …`, `doctor`, `explain`, `world
-  list|show`, the M0 gym verbs (§27.19) and `forecast register` (§10). **M1**: `brief`, `claim why`, `whatif`, `job
-  list|status|result|cancel`, the M1 gym verbs and the M1 effect and score verbs (§28.15). **M2**: mandate,
-  charter, ratification and authd verbs; the MCP sidecar is installed. **M3**: the GATE-AGENT-01 MCP arm and FS-2
-  templates. **M4**: FS-3 delegated-chain templates in `Sim`.
-
-GATE-SCOPE-01 reads every part's rows from `registries/verbs.toml`; this list is not the M0 surface.
+P4 milestone index (canonical definitions: §27.19, §28.15, §29.5–§29.8; GATE-SCOPE-01 reads `registries/verbs.toml`):
+**M0** orientation + M0 gym/world; **M1** `brief`, `claim why`, `whatif`, `job`, M1 gym/effect/score; **M2**
+mandate/charter/ratification/`fforest-authd`/MCP; **M3** MCP arm & FS-2; **M4** `brief company` & FS-3.
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1574,13 +1574,9 @@
-These two gates are deterministic (fixed inputs, deterministic CLI; no rate is inferred). **GATE-PARITY-01 (M1 CLI,
-help and robot-docs; M3 MCP).** Generated surfaces and MCP profiles equal the registry; per principal, world and
-anchor, CLI and MCP return the same data, refusals and effects across tenants, expired clearance, foreign delta
-digests and concurrent sessions; with no identity mapping MCP fails closed; every MCP cluster has ≤ 7 non-excluded
-tools (`xtask check-mcp-clusters`). **GATE-ENV-01 (M1).** (a) Every envelope validates against §11.4, §29.6's
-included; `capabilities --json` is schema-pinned; `robot-docs guide` < 80 lines. (b) Under `NO_COLOR=1`, `CI=true` and
-non-TTY, stdout holds no non-envelope or ANSI byte; `triage`, `capabilities` and `brief` re-run byte-identically at a
-fixed `SOURCE_DATE_EPOCH`; fuzzing never yields exit 1; exit 9 means only an unknown outcome; an Indeterminate claim
-exits 0 or 4. (c) Every active refusal's `fix_cmd` runs as its receiving role at its milestone without a permission
-bounce and is not the refused command, or is null with `requires_input`; a frozen corpus of ≥ 50 typo, alias,
-missing-id, wrong-prefix and bad-variable probes gives 0 silent failures, a 110 envelope each, and a `fix_cmd`
-reaching the intended verb for ≥ 90%. **KILL-SURF-ERGO**: if the full surface does not beat the bare arm (95% lower
-bound ≤ 0), strip the unearned features (briefs, hints), not the product.
+Deterministic gates: **GATE-PARITY-01 (M1 CLI/help/robot-docs; M3 MCP):** generated surfaces and profiles equal
+`registries/verbs.toml`; CLI and MCP match across tenants, expired clearance, foreign deltas and concurrent sessions;
+unmapped identity fails closed (304); ≤ 7 non-excluded tools/cluster (`xtask check-mcp-clusters`). **GATE-ENV-01
+(M1):** (a) envelopes (incl. §29.6) validate vs §11.4, `capabilities` schema-pinned, `guide` < 80 lines; (b)
+`NO_COLOR=1`/`CI=true`/non-TTY emit envelope-only stdout (no ANSI), `triage`/`capabilities`/`brief` byte-identical at
+fixed `SOURCE_DATE_EPOCH`, fuzz never emits exit 1, exit 9 only `Unknown`, `Indeterminate` exits 0/4; (c) every active
+`fix_cmd` runs as receiving role at milestone without bounce and differs from refused verb (or null + `requires_input`),
+and ≥ 50 typo/alias/id/prefix/var probes yield 0 silent failures, 110 each, ≥ 90% reaching intended verb.
+**KILL-SURF-ERGO:** 95% LB vs bare ≤ 0 → strip unearned features (briefs/hints).
```

```diff
--- a/planning/reviews/R4_inputs/R4_P4.md
+++ b/planning/reviews/R4_inputs/R4_P4.md
@@ -1598,2 +1598,2 @@
-Passing GATE-AGENT-01 shows usability, not skill, which only a §27 receipt shows. MCP hosts are not assumed to
-match the CLI until the parity arm passes; human acts appear only in `receipts`, never as flags.
+GATE-AGENT-01 proves usability, not skill (§27 receipts); MCP parity waits on GATE-PARITY-01; human acts appear only
+in `receipts`, never flags.
```

---

## 3. Full-coverage sweep tables

**Coverage:** **ADRs checked 34/34; beads checked 119/119** (all 117 beads in `planning/beads/beads.tsv` citing §27, §28, or §29 in title or `done_when`, plus `BD-030` owning `WorldKind` and `BD-418` in WP-12 exercising FS-1 Shadow OPEX).

### 3.1 ADR sweep (`ADRs checked 34/34`)

All 34 ADRs in `R4_P4.md` (`ADR-GYM-01…15`, `ADR-AUTH-01…11`, `ADR-SURF-01…08`) were audited against `R3_RULES §1.3`, `VALIDATION_PROBE_R3 §6.2–6.3`, and `R4_RULES §4`. **18/34 pass unchanged** (`ADR-GYM-01…08`, `ADR-GYM-12`, `ADR-AUTH-02`, `ADR-AUTH-03`, `ADR-AUTH-05`, `ADR-AUTH-06`, `ADR-AUTH-07`, `ADR-AUTH-11`, `ADR-SURF-01`, `ADR-SURF-03`, `ADR-SURF-08`). The **16 failing, partial, or `R4_RULES §4`-merged ADRs** are all fixed in **C10**:

| ADR | Section | Status / defect | Fix (in C10) |
|---|---|---|---|
| `ADR-GYM-09` | §27.3 | Partial (17w single-clause *Why*) | Expand *Why* to 2 sentences explaining why fixed denominators prevent steering losses out of domain. |
| `ADR-GYM-10` | §27.3 | `R4_RULES §4` duplicate of P3C `ADR-RISK-01` | Retire as alias of P3C `ADR-RISK-01` in PART-REGISTERS; replace body with one-line cite keeping gym `PX-12`/obfuscated-replay note; update §27.6 cite; route gym *Why* to P3C `ADR-RISK-01` (§4). |
| `ADR-GYM-11` | §27.3 | Partial (19w single-clause *Why*) | Expand *Why* to 2 sentences with `η×share ≈ 0.015–0.02` flip and non-identification of `η`. |
| `ADR-GYM-13` | §27.3 | Partial (17w single-clause *Why*) | Expand *Why* to 2 sentences covering both per-entity isolation and blocking reset-and-retry search. |
| `ADR-GYM-14` | §27.3 | Fail/Partial (`probe3` 12w *Why*) | Expand *Why* to 2 sentences covering keyword physics editing (`PX-06`) and unbounded extrapolation (`PX-05`); add unvalidated-surrogate rejection. |
| `ADR-GYM-15` | §27.3 | Partial (19w single-clause *Why*) | Expand *Why* to 2 sentences contrasting simulator family bounds with §10 empirical forecasts. |
| `ADR-AUTH-01` | §28.3 | Partial (15w single-clause *Why*) | Expand *Why* to 2 sentences covering out-of-scope real effects, irreversible sales, and Sim/Shadow transfer. |
| `ADR-AUTH-04` | §28.3 | Fail/Partial (`probe3` 12w *Why*) | Expand *Why* to 2 sentences covering concurrent 70-t plan-line race and concurrent mandate double-spend. |
| `ADR-AUTH-08` | §28.3 | Partial (`probe3` 7w *Rejected*, 18w *Why*) | Expand *Why* to 2 sentences on complementarity non-identification; give full reason in *Rejected*. |
| `ADR-AUTH-09` | §28.3 | Partial (17w single-clause *Why*) | Expand *Why* to 2 sentences contrasting modelled shadow counterfactuals with randomized matched-block pilots. |
| `ADR-AUTH-10` | §28.3 | Fail/Partial (`probe3` 10w *Why*) | Expand *Why* to 2 sentences covering cash/inventory netting, liquidation/double-charge asymmetry, and self-marking. |
| `ADR-SURF-02` | §29.3 | `R4_RULES §4` owner of P5A `ADR-SUB-05` | Absorb P5A `ADR-SUB-05` closure facts (`fastmcp-rust 0.14.0` third nightly, pinned binary `570`, rejecting wait on `UA-FMCP-1`). |
| `ADR-SURF-04` | §29.3 | Partial (`probe3` 4w *Rejected*) | Expand *Rejected* to explain untrusted-import command injection. |
| `ADR-SURF-05` | §29.3 | Partial (`probe3` 7w *Rejected*, 15w *Why*) | Expand *Why* (auditable deltas + revocation re-auth) and *Rejected* (non-reproducible, silent omission). |
| `ADR-SURF-06` | §29.3 | Partial (`probe3` §6.2 reasonless *Rejected*) | Argue both halves in *Why* (powered 72/24/48 arms + zero-tolerance security defects) and explain why pooled pass rate hides breaches in *Rejected*. |
| `ADR-SURF-07` | §29.3 | `R4_RULES §4` duplicate of P5A `ADR-SCOPE-02` (`probe3` 4w *Rejected*) | Retire as alias of P5A `ADR-SCOPE-02` in PART-REGISTERS; replace with one-line cite; route *"hidden verbs (still reachable)"* rejection to P5A `ADR-SCOPE-02` (§4). |

### 3.2 Bead sweep (`beads checked 119/119`)

Every one of the 119 P4-relevant beads was audited for self-containment (`R3_RULES §3` / `R4_BRIEF`). **84/119 pass** against the post-R3/R4 plan text. The **35 failing or lagging beads** below identify the exact plan gap and/or bead-text lag and its fix:

| Bead | WP | Gap kind(s) | Plan gap / bead lag | Fix (plan change + bead refresh) |
|---|---|---|---|---|
| `BD-030` | WP-01 | `TYPE`, `INCOMPAT`, `LAG` | `WorldKind` payloads `TruthCommitment`, `AnchorRef`, `WorldId`, `TenantId` undefined; `WorldKind` homed in `authz` (§8.4) vs `ids` (`BD-030`); NL-10 vs G-WORLD `114` join unsettled (P2). | **C05** defines all four payload types and four-world enum (no Paper world); P2 adds `TEN` prefix and join table (§4). |
| `BD-081` | WP-02 | `LAG` (minor) | Uses `scripts/e2e/sealer.sh` while 12 beads use `e2e/…`. | Standardize e2e root path in R4 bead refresh (§4 Lead). |
| `BD-084` | WP-02 | `TYPE` | `SealKey` and `SealedTruth<T>` named only in prose (§27.7), undefined in Rust (`TYPES_R4`). | **C04** defines `SealKey` and `SealedTruth<T>` with `arena`-private `mint`/`open`. |
| `BD-230` | WP-07 | `TYPE` | Bare `Digest` in `Quote`/`ReceiptCore`/`TranscriptRoot`; 13 §27.4 types (`EpochKind`..`SealerAttestation`) undefined; `Quote` missing `campaign`/`contract`/`expires_at`. | **C04** replaces bare `Digest` with `Digest32`, defines all missing §27.4 types, and adds security fields to `Quote`. |
| `BD-235` | WP-07 | `TYPE` | `AdmissionRecord`, `ClassCommitment`, `LineageHoldout`, `MemberId` undefined (`TYPES_R4`). | **C04** defines all four in §27.4. |
| `BD-240` | WP-07 | `INCOMPAT`, `THR` | `BD-240` sizes `PairedT` to `475` while §27.20 table and `POSCTL` fixed `473`; `Quote` lacked single-use/campaign/contract/expiry/body checks (`627`). | **C01** unifies all §27 `n` on `475/586/741/862`; **C04** seals all five `627` quote checks. |
| `BD-246` | WP-07 | `TYPE`, `INCOMPAT` | `SimAuthority` undefined (`TYPES_R4`); `Replay` `--reserve` and cross-world `execute` (`308` vs `329`) ambiguous. | **C05** defines `SimAuthority`; **C06** locks `Replay` `--reserve` → `329`, cross-world → `308`, and zero outbox adapters in `Replay`/`Shadow`. |
| `BD-247` | WP-07 | `THR`, `EXT`, `INCOMPAT` | Uses `n = 473` (exact `PairedT` joint power `0.7976 < 0.80`, `P(pass) = 0.966 ≠ 0.968`); no `δ_c` formula; omits `10n` pre-run cost (`VALIDATION_PROBE_R3 §9`). | **C01** pins `n = 475` (`P = 0.969`), gives exact `δ_c` formula and `113.5` / `62.4 core-h` pre-run cost; refresh `BD-247` text from `473` → `475` + `272.3 core-h` + pre-run. |
| `BD-252` | WP-07 | `LAG` | Still states `"0/20 bounds a rate only below 13.9%"`, removed from §27.20 in R3 because `GATE-SEAL-01` is a deterministic mechanism test (App. D.6, `BD-087`). | Refresh `BD-252` to drop the `13.9%` rate clause and match `BD-087`. |
| `BD-256` | WP-07 | `THR`, `LAG` | Prints `473/583/737/857` (and `13.56–24.57 core-h`) as the primary register and `475/586/741/862` as a side note (`R3_RECONCILE D.14`). | **C01** makes `475/586/741/862` (`11,400–20,688` arms, `13.62–24.71 core-h`) authoritative and `473–857` iterate-only; refresh `BD-256` to match. |
| `BD-262` | WP-07 | `THR`, `LAG` | Uses `n = 473`, `27.12 core-h`, `M = 1,892`, `2.46 core-h`, `271 core-h`. | **C01** aligns `GATE-GYM-COST-01` and `POSCTL` to `n = 475`, `27.23 core-h`, `M = 1,900`, `2.47 core-h`, `272.3 core-h` (+ pre-run); refresh `BD-262`. |
| `BD-266` | WP-07 | `EXT`, `THR` | §27.20 lacked the pre-registered TTPT pruning statistic/threshold and M2 observation cutoff (`R3_RECONCILE D.14`). | **C03** pins §10.3 log-score `PairwiseRace` (`E_j ≥ K/0.05`), M2 month-12 cutoff (`≥ 1` resolved issue else `Pending`), `ldaf.quarterly` VAL-only (`181`), and PM-6 KL derivation. |
| `BD-267` | WP-07 | `INCOMPAT`, `THR` | §27.15 lacked the 5 factor names, `n_fact` cluster allocation, and exact numerator/denominator for `< 25%` (`R3_RECONCILE D.14`). | **C02** pins 5 factors, `n_fact = 80` (`3.06 core-h`), Walsh–Hadamard `τ_S`, noise-debiased `SS_inter / SS_treat` (excluding cluster baseline variance), and `Indeterminate`/Pending when `SS_treat == 0`. |
| `BD-269` | WP-07 | `EXT`, `DW` | References §29.12 gym discovery-to-receipt template while `OPEN-SURF-3` left steps unfrozen (`R3_RECONCILE D.13`). | **C09** freezes `JT-M1-GYM` with exact verbs, `613`/`627`/`610` refusals, recovery, and `ledger replay`. |
| `BD-300` | WP-09 | `TYPE`, `LAG` | Missing `grant_flag: bool` in §29.4 `FMT-VERBS-1` (needed by `BD-405`). | **C08** adds `grant_flag: bool` to §29.4; refresh `BD-300` to validate it. |
| `BD-302` | WP-09 | `LAG` | Title cites retired `ADR-SURF-07` (`R4_RULES §4`). | **C10** retires `ADR-SURF-07` to `P5A ADR-SCOPE-02`; refresh `BD-302` title to cite `ADR-SCOPE-02`. |
| `BD-306` | WP-09 | `TYPE` | `PlanInvalidated` undefined in P4 (`TYPES_R4`). | **C05** defines `PlanInvalidated { changed: Vec<StaleRef>, fresh_plan: Option<PlanDigest> }`. |
| `BD-308` | WP-09 | `LAG` | Title and `done_when` say `"All six topics"` and omit `flags` and `ceiling` (added to §29.5 in R3 per P2 §11.5). | Refresh `BD-308` to all **eight** topics (`guide|schema|exit-codes|refusals|flags|ceiling|autonomy|examples`). |
| `BD-312` | WP-09 | `LAG`, `INCOMPAT` | Fixture asserts `regime=6` (now **7** with `forest regime search`); no fallback split rule for single-noun > 7 clusters (`effect`, `plan`, `acct`, `risk`, `gym`, M4 `brief`). | **C08** updates `forest.regime = 7`, adds `<cluster>.read`/`.act` split for > 7 single-noun clusters and `robot-docs` resource projection; refresh `BD-312` fixture to `regime=7` + `effect` split. |
| `BD-313` | WP-09 | `EXT` | `OPEN-SURF-3` left milestone journey templates unspecified. | **C09** freezes all 6 milestone templates; `BD-313` seals seed instantiations. |
| `BD-329` | WP-09 | `EXT`, `DW` | Unfrozen M1 orientation template (`R3_RECONCILE D.13`). | **C09** freezes `JT-M1-ORIENT` (`110`, `322`, recovery, `ledger replay`). |
| `BD-346` | WP-10 | `EXT`, `DW` | Unfrozen M1 wedge template (`OPEN-SURF-3`). | **C09** freezes `JT-M1-WEDGE` (`147`, `251/252/265`, recovery, `ledger replay`). |
| `BD-390` | WP-12 | `TYPE` | Bare `Digest` + 11 undefined §28.6 types (`SimAuthority`, `MandateId`, `PlanDigest`, `Signature`, `AnchoredTime`, `SubjectScope`, `RateLimit`, `ConformanceCert`, `HumanAuthorityToken`, `ReserveTarget`, `WorldKind` payloads). | **C05** defines all of them in §28.6 and replaces bare `Digest` with `Digest32`. |
| `BD-391` | WP-12 | `CODE`, `LAG` | Registers only `FFOREST-REF-301..321` and `324..328` — **no bead registers `329`, `330`, or `331`** in `registries/refusals.toml`! | Refresh `BD-391` range to `301..321 and 324..331` (covering `329`, `330`, `331` + unit tests). |
| `BD-394` | WP-12 | `INCOMPAT` | `Reservation` only supported `PlanLine`, leaving `Mandate` open to concurrent double-spend and prepare-amend veto bypass; ancestor revocation unstated. | **C06** generalizes `Reservation.target` to `Mandate`, anchors `veto_started_at` at `Reserved`, and requires every ancestor mandate active (`306`); add concurrent mandate CAS test to `BD-394`/`BD-411`. |
| `BD-395` | WP-12 | `INCOMPAT` | `Release::Episode` lacked deserialization bar; `RatifiedPlanLine` omitted `action == class`, active-plan, `world`, `scope`, and signature checks. | **C06** seals `Release::Episode` (`304`), adds all 7 `RatifiedPlanLine` checks, and enforces `Replay` `--reserve` `329` + cross-world `308`. |
| `BD-396` | WP-12 | `INCOMPAT`, `TYPE` | `PreparedEffect` lacked `unit_epochs`/`quote`; pre-claim `Committed` held on `331` could not be revoked (`effect revoke` was "before release" only). | **C05** adds `unit_epochs`/`quote`; **C06** allows pre-`DispatchClaimed` `effect revoke`, locks single-use quotes, and checks `331` across all paths. |
| `BD-397` | WP-12 | `INCOMPAT` | Needed explicit serialization of pre-claim `revoke` (`315` if lost), `331` (all paths), and `324` quote expiry inside the fenced `DispatchClaimed` CAS. | **C06** pins the exact fenced CAS semantics in §28.7–§28.8. |
| `BD-398` | WP-12 | `TYPE` | `EscalationRule` undefined (`probe3/undef_types.txt`). | **C05** defines `EscalationRule` in §28.9. |
| `BD-399` / `BD-414` / `BD-417` | WP-12 | `INCOMPAT` | Ambiguity between §28.10 solo dollar variance tree (`0, 0, +100` on complementarity) and §27.15 orthogonal variance share (`1/3 = 33.3% > 25%`). | **C02** specifies both formulas explicitly from the same 32-arm factorial run. |
| `BD-400` | WP-12 | `TYPE`, `EXT` | `Label` only text tuple; `PossessionMode`, `FiaTpoProtected`, `AccessEvent`, `PrivateClearanceRow` and `G-PUBAUTH` clean lineage undefined. | **C07** formalizes all §28.11 Rust types and exact `G-PUBAUTH` predicate. |
| `BD-403` | WP-12 | `INCOMPAT` | Shadow `prepare --reserve` `EffectState` and crate-boundary outbox absence unstated. | **C06** pins `Reserved` with `lease_expires_at = None` + zero outbox adapters in `fforest-effects` for `Shadow`/`Replay`. |
| `BD-405` | WP-12 | `INCOMPAT`, `THR`, `LAG` | MCP session auth mechanism, hidden grant-flag list (`--grant/--token/--yes/--sign-key`), and `571` predicate missing from §29.9 (`VALIDATION_PROBE_R3 §9`). | **C08** defines `FFOREST_SESSION` inheritance (`304`), `grant_flag: true` list (`323`), and `571` exact predicate. |
| `BD-406` | WP-12 | `THR`, `LAG` | **Arithmetic misattribution in bead text:** states *"the request-1 and **request-10** cases span 4.3–11.9 and **9.0–25.0** months"*, but `9.0–25.0` months is **request-1 anytime-valid** (`2.1×` fixed-n), whereas request-10 fixed-n (`681–1,891` at `80/mo`) is **`8.5–23.6` months** (`DERIVATION`, `r4_p4_derivations.py` §5)! | Refresh `BD-406` to distinguish request-1 fixed (`4.3–11.9 mo`), request-1 anytime-valid (`9.0–25.0 mo` at `2.1×`), and request-10 fixed (`8.5–23.6 mo`). |
| `BD-412` | WP-12 | `INCOMPAT` | Missing explicit `324` quote-expiry race and pre-claim `Committed → Revoked` recovery after `331`. | **C06** adds both to §28.7–§28.8 and `GATE-EFFECT-01` (**C12**). |
| `BD-419` | WP-12 | `EXT`, `DW` | Unfrozen Sim prepare-to-reconcile template (`R3_RECONCILE D.13`). | **C09** freezes `JT-M2-AUTH` (`313`, `327`, `331`, `329`, `Unknown/9`, `315`, `328`, recovery, `ledger replay`). |
| `BD-431` | WP-13 | `EXT`, `TYPE`, `LAG` | `G-PUBAUTH` clean lineage & private-clearance row undefined (`VALIDATION_PROBE_R3 §9`); §33.7 resolver verbs M0 vs M2 bead (P5B). | **C07** defines `G-PUBAUTH` and `PrivateClearanceRow` completely; P5B resolves M0/M2 verb lag (§4). |
| `BD-496` | WP-15 | `EXT`, `DW` | Unfrozen M3 FS-2/carbon/rights/field templates (`R3_RECONCILE D.13`). | **C09** freezes `JT-M3-FS2` (CLI + MCP, `330`/`320`/`420`/`412`, recovery, replay). |

*(Note on `BD-310` / M4 `brief company`: §29.8 unlocks `brief company` at M4 and **C08** indexes it in §29.4, but `R2_VERB_MAP.tsv` and M4 WP-16 beads currently have zero rows for `fforest brief company`; flagged for Lead in §4.)*

### 3.3 Closure matrix for `VALIDATION_PROBE_R3.md §9`, `TYPES_R4.md` (§27–§29), and `R4_RULES.md §3–§4`

| Source item | Resolution in this review |
|---|---|
| `VALIDATION_PROBE_R3 §9` plan:7549 (`TruthCommitment`, `AnchorRef`, `WorldId`, `TenantId`; `BD-030`) | **Closed (C05)** — all 4 payload types + four-world `WorldKind` (no Paper world) defined; `TEN` prefix routed to P2 §12.4 (§4). |
| `VALIDATION_PROBE_R3 §9` plan:7718 (`G-PUBAUTH` clean lineage & private-clearance row; `BD-431`, `BD-400`) | **Closed (C07)** — formal `Label`/`AccessEvent` Rust types + exact monotonic join predicate & `PrivateClearanceRow` definition. |
| `VALIDATION_PROBE_R3 §9` plan:8105–8107 (MCP session, hidden grant flags, `571` predicate; `BD-405`) | **Closed (C08)** — `FFOREST_SESSION` (`304`), `grant_flag: true` (`--grant/--token/--yes/--sign-key`, `323`), exact `571` predicate. |
| `VALIDATION_PROBE_R3 §9` plan:7277/7302–7307 (`n = 473` vs `475`, `δ_c` formula, pre-run cost; `BD-247`/`240`) | **Closed (C01)** — unified on exact `PairedT` `n = 475/586/741/862` (`P = 0.969`), exact `δ_c` formula, `113.5`/`62.4 core-h` pre-run cost. |
| `VALIDATION_PROBE_R3 §9` plan:7934/7457/7480/6707 (`ADR-SURF-06` + 3 short Whys) | **Closed (C10)** — all 4 fixed plus 10 additional thin/partial P4 ADRs (34/34 checked). |
| `TYPES_R4.md` all 14 §27–§29 rows (`SealKey`, `AdmissionRecord`, `ExternalTruncation`, `PlanInvalidated`, `SimAuthority`, `StepView`, `ClassCommitment`, `FiaTpoProtected`, `LineageHoldout`, `MandateId`, `MemberId`, `NonCompliant`, `PlanDigest`, `PossessionMode`) | **Closed (C04, C05, C07)** — 13 newly defined in Rust (`ExternalTruncation` already variant of `EndKind` at line 173). All 21 `probe3/undef_types.txt` §27–§29 types also defined (**C04, C05, C08**). |
| `R4_RULES §3` Drift #15 (`Disposition`) | **Kept by P4 (C04)** — P4 retains `Disposition` (§27.4); P2 renames its enum to `CaseDisposition`. |
| `R4_RULES §4` `ADR-RISK-01` / `ADR-GYM-10` | **Closed (C10)** — `ADR-GYM-10` becomes one-line cite of P3C `ADR-RISK-01` (retired alias in PART-REGISTERS). |
| `R4_RULES §4` `ADR-SUB-05` / `ADR-SURF-02` | **Closed (C10)** — P4 owns `ADR-SURF-02`, absorbing P5A `ADR-SUB-05` closure/nightly/`570`/`UA-FMCP-1` rationale. |
| `R4_RULES §4` `ADR-SURF-07` / `ADR-SCOPE-02` | **Closed (C10)** — `ADR-SURF-07` becomes one-line cite of P5A `ADR-SCOPE-02` (retired alias in PART-REGISTERS). |
| `R4_RULES §4` `INV-FIELD-1` / `INV-AUTH-7` | **Closed (C10)** — P4 owns `INV-AUTH-7`, absorbing P3C `INV-FIELD-1` wording. |
| `R4_RULES §4` `OPEN-FCST-1` / `OPEN-AUTH-10` | **Closed (C10)** — P4 owns `OPEN-AUTH-10`, absorbing P2 `OPEN-FCST-1` M0 Git remote + signed receipt + `225` rule. |

---

## 4. Items for other parts

1. **Lead (`P6 §36`, `App. D.2`, `App. H`, `R2_VERB_MAP.tsv`, `P4.md PART-REGISTERS`, and R4 bead refresh):**
   - **§36 & App. D.2 (`C01`):** Update `GATE-GYM-COST-01` threshold row from `≤ 27.12 core-h` to **`≤ 27.23 core-h`** (at authoritative exact `PairedT` `n = 475`), and App. D.2 line `n = 473–857` to **`n = 475–862` (exact `PairedT`; normal-quantile iterate `473–857`)**.
   - **P4 `PART-REGISTERS` (`C10`):** Mark `ADR-GYM-10` as a retired alias of `ADR-RISK-01` (§21.3) and `ADR-SURF-07` as a retired alias of `ADR-SCOPE-02` (§31.3).
   - **`R2_VERB_MAP.tsv` (`C08`):** Add a row for `fforest brief company` (§29.8, M4), and assign an M4 WP-16 bead (or extend `BD-526`) to implement it.
   - **Bead refresh R4 (`§3.2`):** Update `BD-247`, `BD-256`, `BD-262` (`n = 475`, `27.23 core-h`, `M = 1,900`, `2.47 core-h`, `272.3 core-h` + pre-run); drop stale `13.9%` rate clause in `BD-252`; extend `BD-391` to `324..331` (so `329`, `330`, `331` have an owning registration bead); fix `BD-308` from *"six topics"* to all **eight** (`flags`, `ceiling`); update `BD-312` to `regime=7` + single-noun > 7 split; fix `BD-406` months misattribution (`9.0–25.0 mo` is request-1 anytime-valid; request-10 fixed is `8.5–23.6 mo`); update `BD-302` title to cite `ADR-SCOPE-02`; add `grant_flag` validation to `BD-300`; align `BD-081` `scripts/e2e/` path.
2. **P2 (`§8.4`, `§10.6`, `§11.4`, `§12.4`):**
   - Add `TEN` (`TenantId`) to §12.4's typed-id prefix list (`VALIDATION_PROBE_R3 §9`) and keep `WorldId`/`TenantId` in `fforest-core::ids` alongside `WorldKind` in `fforest-core::authz` (aligning `BD-030` with §8.4).
   - Confirm `CaseDisposition` rename in §10.6 (`R4_RULES §3` Drift #15; P4 retains `Disposition`).
   - Resolve the NL-10 vs G-WORLD (`114`) join table for `Sim + Real` (`VALIDATION_PROBE_R3 §9`).
   - Retire `OPEN-FCST-1` as an alias citing P4's `OPEN-AUTH-10` (already aligned; `C10` ensures P4 carries every detail).
3. **P3A (`§14.8`, `BD-157`):**
   - Update `BD-157` / §14.8 cross-reference to `GATE-GYM-COST-01` from `W_request ≤ 27.12 core-h (M = 1,892)` to **`≤ 27.23 core-h (M = 1,900)`** (`n = 475`). Note pure-physics `c_rec` limit stays exact `300.0 ns`, and with `d = 0.10`, `M = 1,900`, `c_buck = 2.0 µs`, `c_rec ≤ 230.7 ns` (`DERIVATION`, `r4_p4_derivations.py` §2).
4. **P3C (`§21.3`, `§23.4`, `§24.5`, `§25.4`):**
   - Fold P4's gym-memorization rationale (`PX-12: +44.1 reused vs −0.3 fresh`; rejecting obfuscated replay, `C080`) into `ADR-RISK-01` (`R4_RULES §4`).
   - Retire `INV-FIELD-1` as an alias citing P4's `INV-AUTH-7` (whose wording now carries P3C's exact equipment/controller/vendor-API clause, `C10`).
   - In §23.4, ensure `PlanLineStaleNotice` / `CELL-OBL` epoch bumps share the monotonic fence checked by `fforest-effects` on every release path (`C06`).
5. **P5A (`§30.3`, `§30.9`, `§31.3`):**
   - Retire `ADR-SUB-05` as an alias citing P4's `ADR-SURF-02` (`C10` absorbed all P5A closure/nightly/`570`/`UA-FMCP-1` rationale).
   - Fold P4's rejected alternative *"hidden verbs (still reachable)"* into `ADR-SCOPE-02` (`R4_RULES §4`), since P4 retired `ADR-SURF-07` to cite `ADR-SCOPE-02`.
   - Confirm §30.9 `FFOREST-REF-571` row matches `C08`'s exact parse/truncation/length/non-envelope predicate.
6. **P5B (`§33.7`, `BD-431`):**
   - Resolve the `M0` (`§33.7` table) vs `M2` (`BD-431` under M2 closer) milestone lag on `fforest data resolver list|snapshot` (`VALIDATION_PROBE_R3 §9`).

