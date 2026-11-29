# X4 — Cross-examination of B5 (wedge, data, build order, kill criteria, pre-mortem)

| Field | Value |
|---|---|
| Attacker | pane `cc_3` (Claude family) |
| Target | `analyses/B5_wedge_data_premortem.md` (Gemini family; header says pane `agy_1`) |
| Session | `RS-20261127-how-should-frankenforestry-be`, Phase 5 wave 1 |
| Operators | † Theory-Kill, ✂ Exclusion-Test, ⊘ Level-Split, ⊞ Scale-Check |
| Read | B5 end to end; `intake/question_of_record.md`; `MOR_CASE.md` rows cited by B5; R6 §1.8–1.9 (`R6_free_public_forest_data_us_canada.md:150–165`); B1, B3, B4 (seams, by grep and section reads); B6 and B7 (seams only) |
| Re-run | `python3 -I deliverables/scripts/b5_gate_arithmetic.py`; `python3 -I deliverables/scripts/b5_wedge_econ_and_corpus_probe.py`; one inline `python3 -I` recomputation (§3.0, reproduced in Appendix A) |
| External checks (2026-11-27) | LDAF Quarterly Report of Forest Products, Q1-2026 and Q2-2026 PDFs (links from `https://www.ldaf.la.gov/land/forestry/forestry-reports`), extracted with `pdftotext -layout`; TTPT page and Jul–Aug 2026 item (`tfsweb.tamu.edu`, HTML + `wp-json/wp/v2/elibrary-item/28360`); BCTS TSL page. WA DNR timber-sales URL returned 404. |
| Live drift since B5 | `franken_mining` HEAD `1ea859e7` (+9 commits after B5's `ac1f7c06`); `frankensim` HEAD `f2cc89fb85` (B5: `3da30373`) |

---

## 0. Verdict (one screen)

The **wedge choice survives**: East TX / W. LA loblolly, 10–25k ac, with no carbon, HBU, FA or cable logging before M6. The kills of FS-3 and of the issuer mirror also survive. Most of B5's printed gate arithmetic reproduces exactly.

The **mechanism B5 adds on top of the wedge does not survive as written.** Four load-bearing failures:

1. **The dual clock launders PNW evidence into a Southern claim (⊘).** By M12, 85% of the rows that reach "n_eff ≥ 35" are WA DNR/BCTS auction rows, from a region the wedge does not simulate. The Southern clock has **7 release epochs at M12** and reaches 35 epochs only around **M46**. No B5 script computes n_eff. With B4's release-as-cluster rule (`B4:454`), all streams give **19 epochs at M12** (22 only by counting REIT rows B5 defers to M12+).
2. **LDAF is much weaker than presented, and KILL-FF-DATA is one bad issue away from firing before M0.** In the 2026 LDAF reports, 6 of 15 pine cells (Q1) and 8 of 15 (Q2) are suppressed. The state pine-sawtimber average went $62.48 → $207.28/MBF in one quarter, and Q2 revised Q1 to $44.96 (−28%). Units are $/MBF Doyle and $/standard cord; TTPT uses $/ton. The pre-named fallback, Western Washington "FS-2 Lite", brings back the cable logging, 10-year FIA cycle and owl/murrelet constraints that B5 used to kill FS-2.
3. **GATE-FF-EXPLOIT's K = 5 family has no price-process class.** Three of its five members vary only biology, yet B5's own probe argues that markets and haul dominate. Its P(exploit) = 0.012 assumes passes are independent across families. If half of exploits are common-mode, P(exploit) is 0.51. B3 shows the price-process class alone moves the value of feedback from 0.7% to 27% of LEV (`B3:99,102`).
4. **The anti-creep locks collide with the joint plan.** The 11-crate allowlist, `ffor-`/`FFOR-REF-` names, `ffor-geo` on the M0 path and `ffor-schedule`/`ffor-risk` locked to M2 conflict with B1's `fforest-` prefix and Landbase, B3's six gym crates, B4's M3/M6 scheduling gates, and the hazard draws B5's own Shock-SalvageGlut family needs at M6. Enforced literally, GATE-FF-WEDGE-LOCK fails the joint crate map at commit 1.

Smaller defects: the Faustmann "discovery" is a carry-cost artefact; GROWTH-CAL's power is for a different test; CAL-RESTORE treats autocorrelated steps as iid; an "FVS-SN" truth family contradicts "FVS offline only"; "3DEP CHM" in MVC-0 needs LAS processing; three "web verified" labels are overclaims (16 U.S.C. 1642(e), the FVS licence, TTPT "backs gatewood to stumpage").

**Net disposition of `bb-b3d`: DOWNGRADE (high → medium).** Keep the wedge geography, scope, firewall and M0 mirror. Replace the dual-clock claim, the exploit gate, the lock definition and the LDAF co-anchor role.

---

## 1. Locator audit (24 FACT claims sampled; load-bearing first)

| # | B5 claim (line) | Source opened / command | Result |
|---|---|---|---|
| L1 | TTPT + LDAF "yield only 7 releases (~21 rows) by M12"; WA DNR + BCTS "~117 rows across 12 releases"; "~195 by M18, ~273 by M24" (:132–133) | probe §3 re-run | **VERIFIED** (4+3 releases, 12+9 rows; 72+45 rows; 120+75; 168+105). |
| L2 | "reaching n_eff ≥ 35 clustered prospective price epochs inside Month 12–15" (:133, :252, :308) | both scripts read in full | **UNVERIFIABLE / contradicted.** Neither script computes n_eff. The probe prints 22 release epochs at M12, and that total includes 3 REIT macro releases. Clustering by epoch gives 19 at M12 excluding REIT (§3.1). |
| L3 | CI/power at n_eff = 6 and 35: `[0.359, 0.996]`, 25.5%; `[0.631, 0.916]`, 92.7% (:124, :325) | gate script §3 | **VERIFIED** (arithmetic only; the n_eff it is applied to is L2). |
| L4 | GROWTH-CAL power 86.3% / 99.3% at C = 30; 47.5% at C = 10 (:320) | gate script §7 | **VERIFIED** as printed. The SNRs are assumptions (the comment at `b5_gate_arithmetic.py:201` breaks off: "→ wait, what if…"). Threshold mismatch in §3.7. |
| L5 | CAL-RESTORE 0.51969 / 0.99814 / 0.00382; CAL-NULL k_max = 83, 0.9983 / 0.9467 / 0.0423 (:321–322) | gate script §1–2 | **VERIFIED** (under an iid assumption; §3.8). |
| L6 | GYM-CONFIRM R = 72 (i = 5, 90%), R = 70 (i = 10, 80%); 51.23% / 64.15% unadjusted (:323) | gate script §4; MOR E089 | **VERIFIED**. |
| L7 | EXPLOIT P(honest) = 0.9774, P(exploit) = 0.01198 vs 0.2775 (:324) | gate script §5 | **VERIFIED** (independence assumed; §3.3). |
| L8 | Monitor λ ≤ 0.355; h = 5.58 / 4.18 / 4.68; ROBOT-01 0.9245 / 0.0355 (:326, :336) | gate script §6; hand check | **VERIFIED** (Siegmund at k = 0.5, h = 5 gives two-sided ARL₀ ≈ 469, against the ≈465 table value; binomial tails checked by hand). |
| L9 | Haul −14.0/−27.9/−40.9%; misbuck −7.4%; pulp loss −7.4%; LEV −30.25 … −433.40; IRR 3.36/3.58% (:119–123) | probe §1 | **VERIFIED** as arithmetic on E207 (MOR:375). $0.15/t-mi is [U] as B5 says. Interpretation is attacked in §3.9. |
| L10 | "TTPT backs gatewood sales down to stumpage" (E289 + web verify) (:36, :102) | MOR E289 (:457); R6:156; `B4:101–103`; TTPT page + WP API | **WRONG as cited.** E289: the page "does not mention the delivered prices R6 lists". No source says TTPT converts gatewood to stumpage. R6:156 says "stumpage and delivered prices"; B4 says no delivered series was established. Delivered status **[U]**: the issue PDF is not linked from the page HTML or WP JSON. |
| L11 | LDAF "quarterly open-market stumpage across 5 parish areas" (:130) | LDAF Q1/Q2-2026 PDFs | **VERIFIED** (5 areas, stumpage only, "bid and negotiated sales"). Quality in §3.2. R6's "smoothed" (R6:157) fits severance values, not the erratic quarterly prices. |
| L12 | 7 U.S.C. § 2276 + 16 U.S.C. § 1642(e) "web verified" (:221; `bb-b3d` "verified 16 USC 1642(e)") | MOR E293, E294 (:461–462) | **PARTLY WRONG.** E293 verified § 2276 but "the text does not name FIA or plot locations". E294 is `EXTERNAL-UNVERIFIED` ("not re-fetched"). The firewall rule is still prudent; the label is not. |
| L13 | FVS-SN "public domain Fortran/CMake, web verify 2026-11-27" (:135) | MOR E286 (:454), E283 (:451) | **WRONG.** E286: "The page gives no licence … the FVS licence remain[s] unconfirmed". B5's own OPEN-B5-2 (:362) contradicts §3.5. |
| L14 | `franken_mining/docs/delivery/README.md:55`: 25,348 cells, 11 workbooks | `sed -n 55p` | **VERIFIED**. |
| L15 | Owner waived LOC ceilings, `BUDGET-AMEND-017:30-31` | file read | **VERIFIED in substance at :32–33** ("I don't care at all about LoC budgets, they are dumb"). :31 keeps a registered 1,192,000-line aggregate. |
| L16 | Mining: 42 crates, 624 beads, asupersync absent from committed `Cargo.lock`; M0 open (:8, :33) | probe §2; `git show HEAD:Cargo.lock`; README:452 | **STALE.** True at `ac1f7c06`. At `1ea859e7`: 43 crates, 626 beads, committed lock holds `asupersync 0.6.2`. "M0 … remains open" still **VERIFIED** (README:452). |
| L17 | FrankenSim 27 caps: 17 L2, 10 L1, 0 L3+ | `jq` on `capability-maturity.json` | **VERIFIED** (HEAD now `f2cc89fb85`). |
| L18 | acquisition log 5/8 rejected; all 3 admitted capped at Estimated (`acquisition-log-v1.tsv:1-9`) | file read | **VERIFIED** (2 say "authority remains Estimated"; the third says calibration and raw histories are unavailable). |
| L19 | FA: 13 units; `ids.rs:444` 8 kinds; `consolidation.rs:206` fa-76hy; `limits.rs:105` 16 tasks | file reads | **VERIFIED** (all four). |
| L20 | asupersync `0.7.0` at `9c64d5d8` | `Cargo.toml`, `git rev-parse` | **VERIFIED**. |
| L21 | Mining plan :7424 F10 "Purity cost the year"; :7698–7703 Lumwana recovery gap | `sed`/`grep` | **VERIFIED.** F10's own trigger is "infrastructure > 40% of LOC", the source of B5's 40% threshold. |
| L22 | E113/E114 spawn + join 4.4–10.7 µs; 10⁶ tasks = 4.4–10.7 s | MOR :238–239 | **VERIFIED**. |
| L23 | Weyerhaeuser 2025 10-K: West 9,004 kt, South 24,832 kt, North 981 kt (:34, :89) | none; no path or URL given | **UNVERIFIABLE [U].** The H-B5-A kill does not depend on these exact figures. |
| L24 | TTPT latest issue Jul–Aug 2026 (:130) | TTPT page | **VERIFIED**. "NE/SE Texas" split **[U]**. The probe's LDAF label says "5 areas x 3 pine" but uses `obs_per_rel = 3` (`b5_wedge_econ_and_corpus_probe.py:163`). |

Tally: 18 VERIFIED (L24 with a script inconsistency), 3 WRONG or partly wrong (L10, L12, L13), 1 STALE (L16), 2 UNVERIFIABLE or contradicted (L2, L23), plus TTPT delivered status [U]. **No citation was invented**, but three were overstated.

---

## 2. Failed attacks (stated plainly)

- **H-B5-A KILL.** I could not revive it as a wedge. FY 10-K granularity is macro-regional (L23 [U] on exact numbers), and it exercises none of PU-2/3/4/6.
- **H-B5-B DOWNGRADE.** The blocker table (:97–104) agrees with E120–E123, E136, E262–E263, E276 and E283. No counter-example found.
- **H-B5-C, FS-3 KILL.** All four FA gaps re-verified (L19).
- **Compute scale-check (:299–302).** 25 × 30 × 5 × 80 = 300,000 stand-years; world-episode granularity fits E113/E114 and B3's INV-GYM-08 (`B3:414`).
- **CAL-NULL, GYM-CONFIRM telescoping, ROBOT-01, KILL-FF-MONITOR.** Arithmetic correct (L5–L8).
- **4-tier firewall, M0 Week-1 mirror, typed missing-file refusals.** Sound and consistent with R6/E276–E284. `ForecastCohort.external_time_proof` (:278) answers B7's T9 threat ("Nothing external attests them", `B7:63, 277`).
- **FS-2 deferral to M12–M18.** Sound as scheduling. (The reasoning has a consistency problem with the fallback; see §4.)

---

## 3. Attacks that land

### 3.0 Recomputation

Inline `python3 -I -` (stdlib `math`; nothing written to the workspace). Cadences and rows per release come from `b5_wedge_econ_and_corpus_probe.py:161-167`, with registration from M3. n_eff uses Kish deff = 1 + (m−1)ρ within a release. LDAF cells come from `pdftotext -layout` on the Q1/Q2-2026 PDFs (kept in the session scratchpad).

| Quantity | M12 | M18 | M24 | 35 reached |
|---|---|---|---|---|
| Southern release epochs (TTPT + LDAF), registration from M3 as in the probe | 7 | 12 | 17 | **≈ M46** |
| All-stream epochs excluding REIT | 19 | 32 | 45 | ≈ M20 |
| M12 Kish n_eff over all rows, within-release ICC ρ = 0 / 0.3 / 0.5 | 138 / 45 / 32 | — | — | — |
| M12 Southern n_eff, ρ = 0 / 0.3 / 0.5 | 21 / 13 / 10.5 | — | — | — |
| PNW share of M12 n_eff, ρ = 0 / 0.3 / 0.5 | 85% / 71% / 67% | — | — | — |

### 3.1 Dual-Clock and GATE-FF-LIVE-SCORE / BET-B5-3: ⊘ Level-Split failure → DOWNGRADE

- **Falsifier fired.** B5 says the dual clock "closes inside 12–18 months" (:131), "n_eff ≥ 35 … inside Month 12–15" (:133), but never computes n_eff (L2). With releases as clusters (`B4:454`), 35 epochs arrive at ≈ M20 even with PNW pooled. With rows, the answer depends on an unstated ICC; at ρ = 0.5, M12 n_eff = 32.
- **The larger defect is the Level-Split.** The PNW/BC bench is "strictly tabular, non-spatial" (A1, :144). It has no growth, no stands and no Southern market model, so a calibrated WA DNR bid forecaster says nothing about the price, growth or haul model in `Analog-SabinePine-01`.
- H-000's second leg needs forecasts "against real public data … for any decision-relevant quantity" (`question_of_record.md:85–89`). The decision-relevant quantities for the wedge are Southern. B3's real-world lane, which also prunes the misspecification family, is TTPT, FIA and LANDFIRE/MTBS, with no WA DNR (`B3:447, 634`). PNW rows cannot prune a Southern price-process class.
- B5 also double-counts. Its M12 report counts 3 REIT releases (probe §3) although REIT-MACRO-CHECK is "M12+" (:91, :242), and it registers the first cohort at "M0" (:306) while the probe starts registration at M3 (`probe:159-160`).
- **What survives.** WA DNR/BCTS are a cheap fast clock for shaking down the forecast ledger (hash-before-release, external timestamps, revisions, proper scoring). That is engineering, not calibration evidence.
- **Plan action:**
  - Report calibration **per domain**, releases as clusters; never pool regions for a one-region claim.
  - State that powered Southern stumpage calibration is out of reach within 24 months; M12/M24 Southern claims stay descriptive (B4-MARKET: 36 TTPT slots, ≥ 10 releases).
  - Add Southern fast streams that are decision-relevant: monthly FRED WPU0811 and Census starts as exogenous drivers already in MVC-0. RYN quarterly Southern realized prices are facts-only T3 [U] (check whether they are published per quarter).
  - Register FIA panel forecasts for plots scheduled for remeasurement. With INV-008 (record before valid time), the first resolutions come at about M15–M24.

### 3.2 LDAF as co-anchor; KILL-FF-DATA trigger and fallback: ✂ Exclusion-Test → AMEND

FACT, from the LDAF Quarterly Report of Forest Products, Vol 73 Reports 1 and 2:

| | Q1-2026 | Q2-2026 |
|---|---|---|
| Pine sawtimber ($/MBF Doyle), areas reported | 4/5 (A5 `*`) | 3/5 (A2, A5 `*`) |
| Pine pulpwood ($/standard cord), areas reported | 3/5 | 2/5 |
| Chip-n-saw (in the $/standard-cord block), areas reported | 2/5 | 2/5 |
| **Pine cells suppressed / 15** | **6 (40%)** | **8 (53%)** |
| State pine sawtimber, current quarter | $62.48 | $207.28 |
| Same quarter as "previous quarter" in the next report | **$44.96 (revised −28%)** | — |
| Chip-n-saw state average, current (next report's "previous") | $15.16 ($10.46, −31%) | $33.89 |
| Within-quarter spread, CNS | $51.33 (A1) vs $2.85 (A3) | $50.87 vs $40.24 |

- The same reports print Louisiana production for severance: sawtimber 1,163.8M BF Doyle (2022) → 426.4M (2025); cordwood 6.51M → 1.81M cords. Whether this is a reporting lag or a real collapse is **[U]**. Either way, the W. LA half of the basket is in a regime the wedge would treat as "Shock" rather than background.
- **Consequences:**
  - (a) KILL-FF-DATA's trigger (">50% cells for 2 consecutive releases", :333) is already met once, in Q2. If Q3-2026 is also above 50%, it fires before M0.
  - (b) The trigger takes down the whole Southern wedge over the weaker of the two series.
  - (c) The fallback, "Western Washington FS-2 Lite", carries 10-year West FIA cycles (E252), steep ground and cable logging, and owl/murrelet rules. Those are three of the five complexities B5 used to kill FS-2 (:111).
  - (d) An outcome series revised by about 30% after first release needs a **truth-vintage rule** (score against first release, or against the final vintage, fixed at registration). `ForecastCohort` (:275–284) has no field for it.
  - (e) LDAF uses $/MBF Doyle and $/cord and TTPT uses $/ton, so pooling them needs Doyle-to-ton and cord-to-ton conversions, which B5 bans when silent (:306).
- **Plan action:**
  - Demote LDAF to a VAL/plausibility stream with typed `Redacted` cells and its own unit basis.
  - Make TTPT plus TX FIA the primary Southern anchor.
  - Re-key KILL-FF-DATA on TTPT only. Its fallback becomes **East-Texas-only** (drop W. LA). Keep W. WA as a second-order fallback only if TX planted-loblolly FIA fails OPEN-B5-1.
  - Add `outcome_vintage_rule` to `ForecastCohort`.

### 3.3 GATE-FF-EXPLOIT and the K = 5 family (PM-2 countermeasure): † Theory-Kill → KILL as specified, replace

- **Hidden assumption.** "Exploiter passes each of K−1 other families with prob 0.15", independently (`b5_gate_arithmetic.py:162-164`). B5's families are `FVS-SN`, `FIA-Empirical-Plantation`, `3PG-Climate`, `Shock-MillClosure` and `Shock-SalvageGlut`. The first three differ only in growth, so they share one price process, one haul/netback model and one mill-demand model.
- An exploit aimed at a shared component (for example, timing harvests to a mean-reverting stumpage process, or routing to an analog mill whose demand is inelastic) passes all five families. If a fraction s of exploits are common-mode, P(exploit passes ≥ 4/5) is about s + (1−s)·0.012: **0.11 at s = 0.1, 0.26 at s = 0.25, 0.51 at s = 0.5** (§3.0).
- **Internal contradiction.**
  - B5's probe argues that markets and haul, not biology, are the dominant gradient (:118–122), yet 3 of its 5 families vary biology and none varies the price process.
  - PM-2 names "flat stumpage drift" as an exploit vector (:352), but no family varies it.
  - B3's toy shows the price-process class decides whether adaptive timing is worth 27% of LEV or 0.7% (`B3:99, 102`), and makes the random-walk class mandatory until real data refute it (`B3:222`).
- **Two further unstated parameters.** B5 never says how many worlds each family gets or which test is applied per family, so "per-family honest pass 0.95" is assumed, not derived. With R = 80 spread over five families (16 each), a per-family significance test at α₅ has about 17% power at SNR 0.5. Only a point-estimate test fits the 0.95 assumption.
- **Plan action:**
  - Adopt B3's `MisspecKind` set (`B3:629`: GrowthFamily, TreatmentResponse, PriceProcess, MarketStructure, Adoption, DisturbanceRegime, ObservationModel, …) and B3's promotion rule (minimax against the status quo across conditions, `B3:224, 437–438`).
  - Require that PriceProcess and MarketStructure classes are present at M6.
  - Compute P(honest)/P(exploit) from a stated per-condition sample size and test, with a common-mode term, using B3's planted cases (GATE-GYM-FAM-01, ≥ 10 cases, `B3:559`) as the empirical s.

### 3.4 GATE-FF-WEDGE-LOCK, the allowlist, prefix and refusal codes vs B1/B3/B4: integration → AMEND

- **Prefix.**
  - B1: `ffor` is taken on crates.io (`B1:37`; `ffor-core`/`ffor-cli` are free, `B1:202`), so `fforest-`, binary `fforest`, `FFOREST-REF-nnn`. B5 uses binary `ffor` (:402) and `FFOR-REF-201…505`. B3 writes `ffor-*` "prefix per B1" (`B3:628`), which is inconsistent.
  - Refusal codes and verb names are persisted formats that become costly after M0–M3 (`MOR_CASE.md:54–55`). Resolve now: `fforest-`/`FFOREST-REF-`.
- **Count.** B5's "11 crates max" for M0–M1 (:181) has no derivation.
  - B1 lists 11 main-closure plus 2 ingest crates early on (`B1:448–461`). B3's Phase A adds `ffor-gym-core`, `ffor-baselines`, `ffor-gen` and an arena-lite (`B3:331`). Growth (B2) and market (B4) crates come on top.
  - A CI check that "fails if any workspace member outside the allowlist exists" fails the joint plan at its first commit.
- **Locked crates needed before M6:**
  - B4-CHECK at **M3** needs adjacency/green-up and shared haul/mill schedules, and B4-SOLVE at **M6** needs 1,000-block, 30-year instances (`B4:451–452`). B5 locks `ffor-schedule` until M2 (months 6–12, :182).
  - B5's KILL-FF-GYM baseline "deterministic optimization" (:335) and B3's baseline B6, "B4 certified schedule" (`B3:426`), need it too.
  - B5's own `Shock-SalvageGlut` family at M1 needs disturbance draws, but `ffor-risk` is locked until M2 (:182). B6's generator is the historical event-set backbone (`B6:20, 110–112`).
- **Plan action:**
  - Keep the lock mechanism; it is good. Derive the allowlist from **one joint milestone-tagged crate registry** (B1 §6.5 + B3 + B4 + B6 owners), not from a count.
  - Admit the stand-scale cores of `fforest-schedule` (small LP/MIP via `fsci-opt =0.5.1`, B1:393) and a minimal `fforest-risk` (event-set draw only) into M0–M6.

### 3.5 `ffor-geo` on the M0 critical path vs B1's Landbase, and the wedge's actual spatial content: ⊞ Scale-Check → AMEND

- Wedge 1 has "20–30 operational stands/strata grouped into 3–5 haul zones" and "3–5 analog mills" (:175–176). At that scale the M6 spatial content is a haul-zone × mill distance and cost matrix of at most 25 cells, plus per-stratum soil and site attributes.
  - That is exactly what B1's sealed, coordinate-free Landbase supplies.
  - B1 lets the first Landbases come from an external-oracle lane (GDAL/PDAL [U], labelled `Transferred`, not gate-eligible for area certification), so "the kernel loop does not wait for `fforest-geo`" (`B1:359, 529`).
- B5 instead makes pure-Rust `ffor-geo` (CRS, polygons, COG, DEM tiles) a component of GATE-FF-M0 (:332) and treats the oracle lane only as the Month-4 fallback. That puts PM-3, its own most concrete sinkhole risk, on the M0 critical path for an M6 need of about 25 numbers.
- **MVC-0 inconsistency.** "3DEP 1m DEM/CHM" (:252) and the "lidar purchase option" (:177) need point-cloud (LAS/LAZ) processing. 3DEP distributes DEMs and point clouds; a CHM has to be derived. Point-cloud work is what PM-3 tells B5 to avoid in M0–M6. East TX/W. LA is also flat enough that slope has low value at M6 [U].
- **Plan action:**
  - Adopt B1's Landbase. `fforest-geo` lives in the ingest closure, in parallel and off the M0 gate.
  - Replace "ffor-geo > 40% of effort" (an effort metric agents cannot measure honestly) with "M0 loop runs on an oracle-lane Landbase by Month 2".
  - Drop CHM and lidar purchase from MVC-0; model cruise purchase with a synthetic observation model instead.

### 3.6 "FVS-SN" as a sealed truth family vs "FVS-SN offline only": internal contradiction → AMEND

- §6.4 says FVS-SN runs "offline during M0–M1 fixture generation … never inside the hot M1 RL/agent gym episode loop" (:302).
- A truth family must answer arbitrary agent actions: thinning timing, residual BA, final harvest age. Without per-branch FVS runs, the "FVS-SN" family is in fact a **surrogate fitted to FVS-SN**, with its own fitting error and its own exploitable artefacts.
- **Plan action:** name it `FVS-SN-Surrogate@digest`. Add a known-answer gate that checks surrogate against subprocess on a held-out action grid. Treat the surrogate's error as part of the family, not hidden from it.

### 3.7 GATE-FF-GROWTH-CAL: the power quoted is for a different test → AMEND

- The gate passes on an observed MAE reduction **≥ 15%** (:320), but the power quoted (86.3%/99.3%) is for rejecting "gain = 0" at chosen SNRs (`b5_gate_arithmetic.py:202–206`).
- For the gate as written at C = 30: with a true gain of 15%, P(pass) = 0.50 at any σ. At a true gain of 20%, P(pass) = 0.92 (σ = 20%) or 0.75 (σ = 40%), from P(mean ≥ 15%) with SE = σ/√30.
- KILL-FF-GROWTH triggers below 10% (:334), and BET-B5-2 says ≥ 15% (:341). With a true gain of 10%, P(kill) = 0.50 and P(pass) = 0.09–0.25, leaving a wide limbo band with no named disposition.
- **Plan action:** test H₀: gain ≤ g₀ with a declared g₀ and a σ from a pilot on pre-2015 panels; report P(pass | g) for g ∈ {10, 15, 20, 25}%; name the limbo outcome ("Estimated, retry once").

### 3.8 GATE-FF-CAL-RESTORE pools autocorrelated steps as iid → AMEND

- n = 600 is 50 worlds × 12 post-alarm steps. Coverage indicators within one world's recovery are autocorrelated by construction, because the recalibrator converges across those steps.
- With within-world ICC ρ (deff = 1 + 11ρ, normal approximation), P(pass | 0.80) / P(pass | 0.70) is 0.965 / 0.033 at ρ = 0.1, 0.913 / 0.068 at 0.2, and 0.770 / 0.146 at 0.5. B5's 0.998 / 0.004 holds only at ρ = 0. The mining precedent (E070) has the same defect.
- **Plan action:** compute the band probability with worlds as clusters (beta-binomial or world-level bootstrap), and size R from a pilot estimate of ρ.

### 3.9 H-B5-D refuters: magnitude overstated; the Faustmann refuter is invalid → AMEND (downgrade stands for other reasons)

- **Magnitudes.** Of B5's four "market dominates biology" figures, two (merchandising −7.4% and pulp-buyer loss −7.4%) are *smaller* than the ±15% biology error. +20 mi haul (−14.0%) is about the same size. Only +40–60 mi haul, at a rate B5 marks [U], is larger. The −100% sawmill EBITDA belongs to a mill owner, and FS-1's ownership deals with mills as counterparties (`B4:505`).
- **Faustmann.** The negative LEV is entirely the capitalized $35/ac/yr carry (35/0.05 = $700 at 5%). B3 runs the same E207 card without carry and gets +$333.5/ac (`B3:90–98`); 333.5 − 700 = −366.5, B5's figure. Faustmann is itself a single-stand model, and B3 shows single-stand worlds are where exact Q*, regret (`B3:180`) and the 27% feedback value live.
- **What still supports the downgrade:** no wood-basket routing, mill-closure coupling or contract choice, and a thin FIA-only clock (:124).
- **Plan action:** keep Stage 1a; promote the single-stand **exact-DP known-answer tier** (B3 KA-1, reservation-price DP baseline B5) to a mandatory M1 gate component; declare carry on the shared E207 card.

### 3.10 PNW/BC bench details (A1/A2) → AMEND (minor)

- The bench encodes the **Interior** Appraisal Manual (`iam_2026_master_b.pdf`, :241); coastal FS-2 costs sit in the Coast manual [U], so it does not de-risk FS-2 as claimed (:373).
- A2's check against WY/RYN 10-K Southern realizations (:146) needs REIT data that B5 defers to M12+.
- "BCTS quarterly releases" (:240) is [U]: the TSL page links a per-licence "Timber Sale Status", with no quarterly release. WA DNR "~8 sales/mo" is [U] (URL 404).
- **Plan action:** label the bench a ledger shakedown (§3.1), pick IAM or CAM by stated purpose, and make A2's 10-K cross-check M12+.

---

## 4. KILL verdicts: resurrection check

- **H-B5-C, FS-2 half.** The kill is right, but naming W. WA "FS-2 Lite" as KILL-FF-DATA's fallback contradicts it (§3.2). Keep the kill and change the fallback.
- **H-B5-A.** No resurrection as a wedge. One sliver returns: if RYN/WY publish *quarterly* Southern realized stumpage by product [U], that is a facts-only T3 Southern stream from M0 (anonymized, E284), which partly fills §3.1's gap.
- **H-B5-D.** Not resurrected but re-grounded (§3.9): the exact-DP single-stand tier becomes a gate component.

---

## 5. Integration seams

| Seam | Finding | Required resolution |
|---|---|---|
| Crate prefix (B1 `fforest-`; B3 `ffor-env`; B5 `ffor-`, `FFOR-REF-`) | Three passes, two spellings. B1's crates.io check is the only evidence. | `fforest-*`, binary `fforest`, `FFOREST-REF-nnn`, fixed before any fixture. |
| B1 Landbase vs B5 `ffor-geo` | B5 puts geometry on the M0 gate in the main workspace. B1 uses a sealed, coordinate-free artifact from an ingest closure or oracle lane. | Adopt B1. B5's KILL-FF-M0 fallback becomes the default lane (§3.5). |
| B5 wedge vs B3 gym at M6 | B3 Phase A: stand-scale gen, baselines with exact DP, arena-lite; Southern-only real-world lane; family needs PriceProcess/MarketStructure; GATE-GYM-COST-01 sized at FS-1 (250 clusters × 4 × 6) at M6, vs B5's 20–30 strata. | B3's family and slate (§3.3); state each M6 gate's scale. B5's strata cannot serve B3's ownership-scale BET-G1 (`B3:541`). |
| B5 wedge vs B4 at M3/M6 | B4-CHECK (M3), B4-SOLVE/-RECOURSE (M6) need scheduling; B5 locks `ffor-schedule` to M2. B4-MARKET: TTPT-only, release as cluster, M12/24. | Stand-scale schedule core in M0–M6; B4-MARKET clustering for GATE-FF-LIVE-SCORE (§3.1, §3.4). |
| B5 truth family vs B6 event-set backbone | `Shock-SalvageGlut` at M1 needs hazard draws, but `ffor-risk` is locked until M2. B6's generator is an event-set resample. | A minimal event-set draw enters M0–M6 under B6's owner. |
| B5 vs B4 fsci LP/MILP pins (B1 fsci `=0.5.1`) | B5 never states the solver dependency of `ffor-schedule`. | Pin `fsci-opt =0.5.1` per B1:393. |
| B5 `ForecastCohort` vs B7 T9 | Consistent and good: `external_time_proof` addresses host-clock backdating. | Keep it, and add `outcome_vintage_rule` (§3.2). |
| B5 GATE-FF-ROBOT-01 vs B7 GATE-AGENT-01 | The same gate under two names (`B7:570`). | One gate ID, owned by B7. |
| E207 card: B3 KA-1 vs B5 LEV | LEV +333.5 vs −366.5 on the same card, depending on whether carry is included. | One shared card with carry declared (§3.9). |

---

## 6. Disposition table

| ID / element | B5 verdict | X4 disposition | Decisive evidence | What the plan should do |
|---|---|---|---|---|
| H-B5-A issuer mirror (`bb-czv`) | KILL | **UPHOLD** | PU coverage 0/5; L23 [U] does not matter | Keep the kill. Test the quarterly REIT Southern realized-price sliver [U]. |
| H-B5-B full FS-1 first (`bb-sao`) | DOWNGRADE | **UPHOLD** | Blocker table reconciles with MOR rows | Keep. |
| H-B5-C, FS-3 half (`bb-bqi`) | KILL | **UPHOLD** | L19, four FA gaps verified | Keep. |
| H-B5-C, FS-2 half (`bb-bqi`) | KILL | **UPHOLD; AMEND fallback** | The kill reasons recur in the KILL-FF-DATA fallback (§3.2) | Fallback = East-TX-only. W. WA only second-order. |
| H-B5-D single stand (`bb-ph4`) | DOWNGRADE | **AMEND** | Faustmann refuter invalid (carry artefact; B3 +333.5); 2 of 4 market effects < ±15% | Stage 1a stays. Promote the exact-DP known-answer tier to an M1 gate. |
| H-B5-E overall (`bb-b3d`) | SURVIVE (amended), high | **DOWNGRADE → medium** | §3.1–3.5 | Keep geography, scope, firewall and mirror. Replace dual clock, exploit gate, lock and LDAF role. |
| Wedge geography and M0–M6 exclusions | DESIGN | **UPHOLD** | No counter-example; consistent with B3/B4 Southern lanes | Keep, re-anchored on TTPT + TX FIA. |
| LDAF as co-equal stumpage anchor | DESIGN | **DOWNGRADE** | Q1/Q2-2026: 40%/53% suppressed; −28% revision; 4.6× swing; mixed units | VAL stream with `Redacted` cells and its own basis. |
| Dual clock / GATE-FF-LIVE-SCORE / BET-B5-3 | TARGET | **DOWNGRADE** | n_eff never computed; Southern 7 epochs at M12, 35 at ≈ M46; 85% PNW rows | Per-domain calibration, release as cluster. No powered Southern claim inside 24 months. |
| PNW/BC bench (A1/A2) | DESIGN | **AMEND** | Level-Split; IAM vs CAM; A2 needs M12+ data | Label it a ledger shakedown. Fix manual choice and A2 timing. |
| GATE-FF-GROWTH-CAL / KILL-FF-GROWTH | TARGET | **AMEND** | Power for a different test; 10–15% limbo | H₀: gain ≤ g₀, pilot σ, named limbo outcome. |
| GATE-FF-CAL-RESTORE | TARGET | **AMEND** | iid pooling; at ρ = 0.5, 0.77 vs 0.15 | World-clustered computation, size R from ρ. |
| GATE-FF-CAL-NULL | TARGET | **UPHOLD** | L5 | Keep (null runs are independent worlds). |
| GATE-FF-GYM-CONFIRM | TARGET | **AMEND** | Worlds per condition unstated; B3 uses 250 clusters per condition | One confirmation protocol with B3; R per condition. |
| GATE-FF-EXPLOIT / K = 5 family | TARGET | **KILL as specified** | No PriceProcess class; independence assumption; common-mode P up to 0.51 | B3 `MisspecKind` + minimax rule. Empirical s from planted cases. |
| KILL-FF-GYM (baselines Null-Stand + Faustmann) | DESIGN | **AMEND** | Weak slate; "deterministic optimization" needs a locked crate | B3 slate B0–B7 (reservation-price DP, B4 certified schedule). |
| GATE-FF-WEDGE-LOCK / SURFACE-LOCK / 11-crate allowlist | DESIGN | **AMEND** | Collides with B1/B3/B4/B6 crate maps; prefix conflict | Joint milestone-tagged registry. `fforest-`. Admit stand-scale schedule and risk cores early. |
| `ffor-geo` in GATE-FF-M0; KILL-FF-M0 40% effort metric | DESIGN | **AMEND** | M6 spatial need ≈ 25-cell matrix; B1 oracle lane | Landbase via oracle lane by Month 2; geo off the M0 gate. |
| KILL-FF-DATA | DESIGN | **AMEND** | Trigger already half-met in Q2-2026; fallback self-contradicting | Key on TTPT. East-TX-only fallback. |
| KILL-FF-MONITOR, KILL-FF-FA, GATE-FF-ROBOT-01 | DESIGN | **UPHOLD** (ROBOT-01 merges with B7 GATE-AGENT-01) | L8 | Keep. |
| 4-tier firewall, `DataSourceRecord`, refusals, M0 Week-1 mirror | DESIGN | **UPHOLD** (relabel L12/L13 claims; codes become `FFOREST-REF-`) | E276–E284, E293 | Keep. Downgrade "web verified" to E294's status. |
| MVC-0 content (3DEP CHM, lidar option) | DESIGN | **AMEND** | Needs LAS processing, contra PM-3 | Drop to MVC-1; synthetic cruise observation model. |
| "FVS-SN" truth family | DESIGN | **AMEND** | Offline-only FVS vs action-responsive truth | `FVS-SN-Surrogate@digest` plus surrogate-vs-subprocess gate. |
| `ForecastCohort` | DESIGN | **AMEND** | LDAF revisions | Add `outcome_vintage_rule`. Keep `external_time_proof`. |
| Pre-mortem PM-1…PM-5 | HYPOTHESIS | **AMEND** | PM-1 base rate stale (L16). PM-2's countermeasure is the killed gate. Missing PM-6. | Date sibling facts. Point PM-2 at B3's family. Add **PM-6, "Southern clock never powers"**: earliest signal is M12 Southern epochs < 10, and the countermeasure is per-domain reporting plus FIA panel registration. |
| Falsifier (b) table (§7.2) | DIGEST | **UPHOLD with one edit** | LDAF quality | Southern stumpage stays `ModelledCalibrated` on TTPT only; LDAF is VAL. |

---

## 7. Decisive premises the adjudicator must check (cheap checks)

1. **LDAF suppression.** Extract Q4-2025 (`…/5zaZaYtE03C9NheE7m0jn6/…/4TH_QTR_2025.pdf`, listed on the LDAF reports page), and Q3-2026 once posted. Count `*` among the 15 pine cells. Above 7 in Q3-2026 means KILL-FF-DATA as written fires before M0.
2. **n_eff.** `grep -n n_eff deliverables/scripts/b5_*.py`. It appears only as a fixed grid in gate-script §3 (`:116`); nothing derives n_eff from the stream calendar. Then re-run probe §3: Southern epochs at M12 = 4 + 3 = 7.
3. **Exploit family.** Compare B5:324 (five families, no price process) with `B3:629` (`MisspecKind` includes `PriceProcess`) and `B3:99,102` (27% vs 0.7%).
4. **TTPT "backs gatewood to stumpage".** Read MOR:457 (E289), R6:156 and `B4:101–103`. None contains it. Optionally, find one TTPT issue PDF and check for a delivered-price table.
5. **Verification labels.** MOR:454 (E286, licence unconfirmed) and MOR:462 (E294, not re-fetched) vs B5:135 ("public domain … web verify") and `br show bb-b3d` ("verified 16 USC 1642(e)").
6. **Crate collision.** Count M0–M6 crates in `B1:448–461` + `B3:331` vs B5:181's "11 max". Check B5:182 (`ffor-schedule` M2) against `B4:451–452` (B4-CHECK M3, B4-SOLVE M6).
7. **LEV sign.** MOR:375 (E207, $35/ac/yr carry) vs `B3:90–98` (LEV 333.5 without carry): 333.5 − 35/0.05 = −366.5 = B5's figure.
8. **Mining drift.** `git -C franken_mining show HEAD:Cargo.lock | grep -A1 'name = "asupersync"'` now returns `0.6.2` at `1ea859e7`. B5's "absent" holds only at `ac1f7c06`.

---
