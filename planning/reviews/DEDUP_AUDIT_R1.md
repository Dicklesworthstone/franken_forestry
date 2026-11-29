# Plan Duplication Audit — Round 1 (`DEDUP_AUDIT_R1`)

- **Auditor:** `agy_1` (Gemini), read-only pass — **0 plan part files edited, 0 files deleted**
- **Assembled baseline:** `python3 -I planning/tools/assemble_plan.py --out <scratch>/plan.md` (live snapshot with `problems=0`)
- **Current assembled size:** **`1,184,891` bytes** (`10,851` lines; `1,184,933` bytes on disk) vs **`1,150,000`-byte** (`1.15 MB`) soft cap (**`+34,891` bytes over cap**)
- **Size split:** `847,620` bytes handwritten body across 17 parts + `337,271` bytes excluded generated tables, TOC, and scaffolding
- **Audited savings (Top 40 zero-overlap clusters):** **`61,403` net bytes** (`7.24%` of handwritten body; `835` touched body lines, `0` overlapping lines)
- **Projected assembled size after Top 40:** **`1,123,488` bytes** (**`26,512` bytes under** the `1.15 MB` soft cap)

---

## 1. Executive Summary

The assembled plan currently exceeds its `1,150,000`-byte soft cap by **`+34,891` bytes**. Removing only the **Top 12 clusters (`D-01`–`D-12`)** already saves **`35,712` net bytes** (clearing the soft cap by `821` bytes). Applying all **Top 40 clusters** reduces the handwritten body from `847,620` B to `786,217` B (**`-61,403` B** net) and brings the assembled plan to **`1,123,488` bytes** (**`26,512` bytes of headroom** below `1.15 MB`) without dropping a single specification requirement, invariant, gate arithmetic derivation, or refusal code.

### Savings by Duplication Kind

| Kind | Clusters | Net Saved (B) | % of Audited Savings |
|---|---:|---:|---:|
| Cross-part | 24 | 43,103 | 70.2% |
| Intra-part | 6 | 10,637 | 17.3% |
| Table-restatement prose | 10 | 7,663 | 12.5% |
| **Total (Top 40)** | **40** | **61,403** | **100.0%** |

### Concentration Headline

- **`P5B.md` alone holds `23,714` B (`38.6%` of all audited savings, `21.2%` of its body).** `P5B` duplicates `P2 §10.4–10.5` (`D-02`, `-4,092 B`), `P4 §28.11` (`D-03`, `-3,932 B`), `P5A §30.6` (`D-06`, `-1,575 B`), `App. E.2–E.6` inside `§33.8` & `App. F.2` (`D-04`, `-3,355 B`; `D-07`, `-1,884 B`), and its own guards/refusals inside `App. F.4` (`D-08`, `-1,855 B`). Trimming `P5B` alone covers `68%` of the entire cap overrun.
- **Top 3 body-heavy contributors (`P5B`, `P3A`, `P4`) supply `40,106` B (`65.3%`)** of total savings; adding `P6_lead` (`4,396` B) reaches `44,502` B (`72.5%`).
- **Duplication is already causing live semantic drift:** 7 verified places where a secondary copy retained a pre-audit or superseded figure (e.g., rejected claim `C052` in `P3A §14.1`, stale `13m m³` BCTS and `$10.6/ac/yr` headroom in `P3B`, stale `k = 10` GA FIA in `P2 §10.4`) are listed in **§7**.

---

## 2. Methodology & Counting Rules

1. **Generated blocks excluded (`337,271` B):** All `<!-- GEN:* -->` expansions (`GEN:ADR`, `GEN:GATES`, `GEN:KILLS`, `GEN:KILLS-M0..M4`, `GEN:OPEN`, `GEN:FMT`, `GEN:REFUSALS`, `GEN:WP-TABLE`, `GEN:BEADS`), `PART-REGISTERS` fences, pre-`##` part prefaces, and the assembled TOC are excluded from both handwritten-body denominators and duplicate sites. `P7_lead.md`'s milestone kill blocks (`GEN:KILLS-M0..M4`) are generated and therefore untouched.
2. **Net bytes, never gross deletions:** Every site's savings are computed programmatically as `utf8_bytes(original_lines) - utf8_bytes(concrete_one_line_citation)`. No site is counted unless `saved_bytes > 0` after inserting a complete, self-contained pointer to the owning home.
3. **Zero overlap across all clusters:** Every `(part, line_no)` tuple was checked programmatically across all 40 clusters (`835` touched lines, `0` collisions) and verified to lie inside the emitted handwritten body.
4. **Single-home authority:** Every owning home follows `planning/PLAN_SPINE.md` (§S2–§S10) and `planning/reviews/R1_rulings.md` (e.g., `R1 CC-11` P2 §10 owns calibration/power; `R1 R-07` P4 §28.11 owns the `Label` lattice; `R1 R-01` P2 §8 owns `FuzzedPoint` support vs P5B §33.6 statutory data codes; `App. A.2` / `App. B` own Brenner & Idea-Wizard method verdicts; `App. E.2–E.6` own per-source metadata/licences/gotchas).
5. **Canonical homes preserved untouched:** `PA_appendixA_lead.md`, `PB_appendixB_lead.md`, and `PG_glossary_lead.md` have `0` B removed because they are canonical reference tables or the intentional glossary.

---

## 3. Totals per Part

| Part | Handwritten Body (B) | Net Saved (B) | % of Part | Projected Body (B) | Clusters Hit | Sites Reduced | Cluster IDs |
|---|---:|---:|---:|---:|---:|---:|---|
| `P01_lead.md` | 30,027 | 377 | 1.3% | 29,650 | 2 | 2 | D-05, D-40 |
| `P2.md` | 94,672 | 3,465 | 3.7% | 91,207 | 8 | 13 | D-01, D-02, D-05, D-14, D-17, D-18, D-22, D-32 |
| `P3A.md` | 136,155 | 8,803 | 6.5% | 127,352 | 9 | 20 | D-01, D-11, D-12, D-14, D-15, D-18, D-27, D-33, D-38 |
| `P3B.md` | 97,250 | 3,305 | 3.4% | 93,945 | 6 | 16 | D-01, D-02, D-15, D-19, D-33, D-36 |
| `P3C.md` | 83,597 | 2,305 | 2.8% | 81,292 | 4 | 7 | D-01, D-02, D-17, D-35 |
| `P4.md` | 118,179 | 7,589 | 6.4% | 110,590 | 13 | 20 | D-01, D-05, D-06, D-12, D-14, D-15, D-17, D-21, D-23, D-25, D-30, D-33, D-39 |
| `P5A.md` | 71,535 | 2,805 | 3.9% | 68,730 | 3 | 4 | D-01, D-09, D-37 |
| `P5B.md` | 112,046 | 23,714 | 21.2% | 88,332 | 15 | 17 | D-01, D-02, D-03, D-04, D-06, D-07, D-08, D-13, D-20, D-21, D-28, D-29, D-30, D-34, D-40 |
| `P6_lead.md` | 21,911 | 4,396 | 20.1% | 17,515 | 4 | 5 | D-10, D-16, D-22, D-31 |
| `P7_lead.md` | 18,824 | 2,212 | 11.8% | 16,612 | 5 | 9 | D-15, D-24, D-26, D-36, D-37 |
| `PA_appendixA_lead.md` | 10,157 | 0 | 0.0% | 10,157 | 0 | 0 | — |
| `PB_appendixB_lead.md` | 6,694 | 0 | 0.0% | 6,694 | 0 | 0 | — |
| `PC_appendixC_lead.md` | 22,360 | 592 | 2.6% | 21,768 | 1 | 1 | D-24 |
| `PD_appendixD_lead.md` | 10,267 | 741 | 7.2% | 9,526 | 2 | 3 | D-02, D-25 |
| `PG_glossary_lead.md` | 7,976 | 0 | 0.0% | 7,976 | 0 | 0 | — |
| `PH_appendixH_lead.md` | 4,486 | 404 | 9.0% | 4,082 | 1 | 1 | D-28 |
| `PI_appendixI_lead.md` | 1,484 | 695 | 46.8% | 789 | 1 | 1 | D-05 |
| **TOTAL (17 parts)** | **847,620** | **61,403** | **7.2%** | **786,217** | **40 unique** | **119** | `D-01`–`D-40` |

> **Assembled-plan reconciliation:** `1,184,891` B (current) `−` `61,403` B (Top 40 net savings) `=` **`1,123,488` B** (`26,512` B under `1,150,000` B). An additional 22 smaller below-cutoff candidates (`7,245` B total, each `< 560` B) were scanned and left outside the 40-cluster cap.

---

## 4. Top 40 Duplicate Clusters — Ranked Summary

| Rank | Net Saved (B) | Orig → Repl (B) | Kind | Parts Reduced | Single Home | Duplicate Cluster |
|---|---:|---:|---|---|---|---|
| **D-01** | **8,494** | 10,604 → 2,110 | Cross-part | `P2, P3A, P3B, P3C, P4, P5A, P5B` | Appendix A.2 | Brenner (H-B*) and Idea-Wizard (IW-*) verdict rows repeated in section `Verdicts on method` tables |
| **D-02** | **5,652** | 6,831 → 1,179 | Cross-part | `P2, P3B, P3C, P5B, PD_appendixD_lead` | P2 §10.4–10.5 | Resolution-lane cadence, first-release lags, strict 24-month counts, and lane power repeated across five parts |
| **D-03** | **3,932** | 4,606 → 674 | Cross-part | `P5B` | P4 §28.11 | Confidentiality `Label` product lattice and 6-domain guard table duplicated between `P5B App. F.3` and `P4 §28.11` / `P5B §33.5` / `P3C §23.3` |
| **D-04** | **3,355** | 5,017 → 1,662 | Intra-part | `P5B` | P5B Appendix E.2–E.6 | `P5B §33.8` MVC-0/1/2 dataset descriptions & paywall ceilings duplicated against `Appendix E.2–E.6`, `§33.8` Paywall table, and `§33.1` |
| **D-05** | **2,064** | 2,811 → 747 | Cross-part | `P01_lead, P2, P4, PI_appendixI_lead` | P4 §29.6 | Envelope JSON (`FMT-ENV-1`), 6 provenance fields, 6 no-claim flags, and exit-code table repeated across `P2 §11`, `P4 §29.6`, `P4 §28.18`, `PI App. I`, `P01 §3.4` |
| **D-06** | **1,887** | 2,373 → 486 | Cross-part | `P4, P5B` | P5A §30.6 | `P5B Appendix F.1` sibling-crate rows duplicating `P5A §30.6` stack lock & `§30.7` rider policy |
| **D-07** | **1,884** | 3,513 → 1,629 | Intra-part | `P5B` | P5B Appendix E.2–E.6 | `P5B Appendix F.2` Representative Datasets column re-enumerating ~65 sources already tagged in `Appendix E.2–E.6` |
| **D-08** | **1,855** | 2,242 → 387 | Cross-part | `P5B` | P5B §33.5–33.6 & §33.10 | `P5B Appendix F.4` Compliance Verification Matrix restating guards, refusals, gates, and negative controls from `§33.5/33.10`, `P4 §28.16`, `P5A §30.7` |
| **D-09** | **1,843** | 2,490 → 647 | Cross-part | `P5A` | P5A §32.4 & §32.6 | `P5A §34.4` Upstream-Ask rows (`UA-FSIM-1..11`, `UA-FA-1..8`) repeating pack details & FA limits from `P5A §32.4/32.6` and `P3C §25.1` |
| **D-10** | **1,618** | 3,028 → 1,410 | Intra-part | `P6_lead` | P6 §38.1 | `P6 §38.2` Risk Register rows duplicating `§38.1` Pre-Mortem (`PM-1..12`) and `§37` Kill Criteria |
| **D-11** | **1,592** | 2,409 → 817 | Intra-part | `P3A` | P3A §13.4 | `P3A §13–§14` intra-part repetition of `StandSite` aspect-vector / `DGCONS` / `ECOMAP07` and `WorldTreeSlab` 27 B / 1.44M allocs |
| **D-12** | **1,536** | 2,358 → 822 | Cross-part | `P3A, P4` | P4 §27.14 | Confirmation request workload (`W_request`) and `800`-arm / `22.4 core-h` cost arithmetic duplicated between `P4 §27.14/27.20` and `P3A §14.4/14.8` |
| **D-13** | **1,420** | 1,630 → 210 | Cross-part | `P5B` | P5B Appendix E.2–E.6 | `P5B Appendix E.1` 5-item `Mandatory corrections superseding R6` repeating facts already applied in `E.2–E.6`, `§33.1–33.9`, `P2 §10`, and `Appendix C` |
| **D-14** | **1,373** | 2,028 → 655 | Cross-part | `P2, P3A, P4` | P5A §30.8 | `KernelCtl` struct, `INV-CX-1..4`, determinism classes, and lifted `det/extended.rs` repeated across `P5A §30.8`, `P2 §12.4`, `P3A §14.5`, `P4 §27.14` |
| **D-15** | **1,305** | 2,705 → 1,400 | Cross-part | `P3A, P3B, P4, P7_lead` | Appendix D.1 & D.9 | Known-answer derivations (`KA-1a/1b` Faustmann LEV, `KA-6` EVPI, `KA-7` horizon NPV, `KA-9` discount factors) repeated across 5 parts |
| **D-16** | **1,271** | 1,620 → 349 | Cross-part | `P6_lead` | P5A §30.6 | `P6 §35.2` 11-row Oracle table duplicating `P5A §30.6 FF-ORA-*` & domain gate sections |
| **D-17** | **1,271** | 2,218 → 947 | Cross-part | `P2, P3C, P4` | P5B §33.3 ADR-DATA-09 & §33.4–33.5 | Quarantine pipeline (`ImportQuarantineRegion`), `Untrusted<Text>`, and `Agent` origin = `Assertion` (fixing `E072`) repeated across 4 parts |
| **D-18** | **1,233** | 1,809 → 576 | Cross-part | `P2, P3A` | P5B §33.5–33.6 | `FuzzedPoint` statutory split (`252` exit 7 vs `120` exit 3, `257` vs `102`, `101` vs `130/701/711`) repeated across `P2 §9.4–9.5` and `P3A §13.5–13.6 / §14.6` |
| **D-19** | **1,174** | 1,934 → 760 | Intra-part | `P3B` | P3B §17.7 | D-12 quote-tier gating (0 public sources → fixed-price checks until `GATE-WOOD-05`) repeated 7× across `P3B §17, §18, §19, §26` |
| **D-20** | **1,164** | 2,123 → 959 | Table-restatement prose | `P5B` | P5B §33.5 `G-DATA-*` table | `P5B §33.5` verbose `INV-DATA-1..6, 8` prose directly above the `G-DATA-*` guards table and `§33.6` refusals table |
| **D-21** | **1,132** | 1,789 → 657 | Cross-part | `P4, P5B` | P3A §14.3 `ADR-GROW-11` & §14.8 `KILL-GROW-LIFT` | FVS / `M-FVS-SN` lift, `DBHLOW = 998`, `FVS-SN-Surrogate` fallback, and `5315d09e` public-domain licence repeated across `P3A`, `P4`, `P5B` |
| **D-22** | **1,025** | 1,594 → 569 | Cross-part | `P2, P6_lead` | P4 §27.7 | Sealer process boundary (`fforest-sealer`) and `GATE-SEAL-01` attack summary repeated across `P4 §27.7/27.20`, `P6 §35.3`, and `P2 §12.1/12.3` |
| **D-23** | **1,014** | 1,689 → 675 | Intra-part | `P4` | P4 §27.1 | `P4 §27` intra-part repetition of `V_cont` continuation rule, pulse-rule impact numbers, and frozen-horizon toy figures |
| **D-24** | **1,006** | 1,343 → 337 | Cross-part | `P7_lead, PC_appendixC_lead` | P6 §39.2 | Owner-decisions queue triplicated across `P6 §39.2`, `P7 §40.2`, and `PC Appendix C.3` |
| **D-25** | **979** | 1,626 → 647 | Cross-part | `P4, PD_appendixD_lead` | P2 §10.9 | `GATE-CAL-01` & `GATE-CAL-02` (`GATE-GYM-RESTORE-01` / `GATE-GYM-NULL-01`) arithmetic repeated across `P2 §10.9`, `P4 §27.20`, and `Appendix D.4 / D.6` |
| **D-26** | **875** | 1,330 → 455 | Table-restatement prose | `P7_lead` | P7 §40.7 | `P7 §40.2–40.6` five `What may be claimed.` blocks duplicating the `§40.7` Claim Ceiling by Milestone table |
| **D-27** | **806** | 1,204 → 398 | Table-restatement prose | `P3A` | P3A §14.3 `ADR-GROW-09/11`, §14.4 cost, and §14.8 table | `P3A §14.8` post-table prose repeating `KILL-GROW-LIFT` / `KILL-GROW-COST` mechanics from `§14.3–14.4` and old `ESS` history |
| **D-28** | **769** | 981 → 212 | Table-restatement prose | `P5B, PH_appendixH_lead` | PH Appendix H.1 table | `PH Appendix H.1` and `P5B §33.6` pre-table prose blocks restating the tables immediately below them |
| **D-29** | **765** | 1,156 → 391 | Table-restatement prose | `P5B` | P5B §33.8 `MVC-0/1/2` table | `P5B §33.8` M0 Week-1 mirror numbered list directly above the `MVC-0/1/2` table (also duplicates `ADR-DATA-04`) |
| **D-30** | **757** | 1,152 → 395 | Cross-part | `P4, P5B` | PH Appendix H.1 | Sibling registries list (`registries/*.toml`) repeated across `PH Appendix H.1`, `P4 §29.4`, and `P5B §33.7` |
| **D-31** | **753** | 1,022 → 269 | Table-restatement prose | `P6_lead` | P6 §35.1 table | `P6 §35.1` & `§38.2` flanking prose restating the Five Claims and Risk Register tables directly above/below |
| **D-32** | **729** | 995 → 266 | Table-restatement prose | `P2` | P2 §10.5 Power Arithmetic table | `P2 §10.5` post-table prose restating `TTPT`, `80%→58%` coverage alarm, and `GA ~960 / deff=2 / 20–90` rows directly below the power table |
| **D-33** | **644** | 1,048 → 404 | Cross-part | `P3A, P3B, P4` | P3B §26.3 | `PlanCertificate → DecisionCard → PolicyArtifact → PlanOfRecord` digest chain repeated across `P3B §26.3`, `P3B §26.7`, `P3A §16.3`, and `P4 §27.4` |
| **D-34** | **644** | 996 → 352 | Table-restatement prose | `P5B` | P6 §38.1 | `P5B §33.10` post-table `PM-4` / `PM-6` hooks & `BET-DATA-1` MVC-0 dataset re-listing directly below `§33.10` gates/kills table |
| **D-35** | **634** | 869 → 235 | Cross-part | `P3C` | P5B Appendix E.2–E.5 | `P3C §21.1` 8-row hazard public-data table duplicating `P5B Appendix E.2–E.5` |
| **D-36** | **627** | 937 → 310 | Cross-part | `P3B, P7_lead` | P2 §10.9 | `GATE-FCST-03` (`i=1: n_req ≈ 370`, `290/yr`, `435` by M18, `BCTS + WA DNR`) repeated across `P2 §10.9`, `P3B §19.13`, and `P7 §40.5` |
| **D-37** | **600** | 1,073 → 473 | Cross-part | `P5A, P7_lead` | P5A §31.4 | M2 crate-unlock list & 2-wave WIP-alarm rationale duplicated between `P5A §31.4` and `P7 §40.4` |
| **D-38** | **588** | 873 → 285 | Table-restatement prose | `P3A` | P3A §13.4 structs | `P3A §13.4` post-struct `Persisted` & `Areas` bullets restating struct comments & `INV-LB-1/2` |
| **D-39** | **570** | 1,002 → 432 | Table-restatement prose | `P4` | P4 §29.6 JSON schema | `P4 §29.6` post-JSON prose restating `epistemic.provenance`, constant-false `flags`, exit codes, and `x-fforest-untrusted` directly below the JSON envelope |
| **D-40** | **563** | 923 → 360 | Cross-part | `P01_lead, P5B` | P01 §5.2 | Wedge `Analog-SabinePine-01` & M1–M4 milestone ladder repeated across `P01 §5.2`, `P5B §33.1`, and `P7 §40.2–40.6` |

---

## 5. Detailed Cluster Specifications (`D-01`–`D-40`)

Every cluster below names its **Single Home** (per `PLAN_SPINE.md` and `R1_rulings.md`), lists the exact non-home sites and line ranges to trim, gives exact UTF-8 byte deltas (`orig → repl = net saved`), and provides concrete drop-in one-line citations.

### D-01 — Brenner (H-B*) and Idea-Wizard (IW-*) verdict rows repeated in section `Verdicts on method` tables (`−8,494` B)

- **Kind:** Cross-part | **Sites:** 21 | **Bytes:** `10,604` → `2,110` B (**`−8,494` B net**)
- **Single home:** Appendix A.2 (`PA_appendixA_lead.md:24–70`) & Appendix B (`PB_appendixB_lead.md:10–41`) — spine §S8

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P2.md` §7.2 | `L31,33,36` | 334 → 95 (**−239 B**) | 3 of 7 verdict rows duplicate App. A.2 / App. B (H-B6-A, H-B6-E, H-B1-C); local non-Brenner rows kept |
| `P2.md` §9.2 | `L430` | 113 → 79 (**−34 B**) | 1 of 4 verdict rows duplicate App. A.2 / App. B (H-B1-F); local non-Brenner rows kept |
| `P2.md` §10.2 | `L554` | 102 → 80 (**−22 B**) | 1 of 8 verdict rows duplicate App. A.2 / App. B (H-B3-D); local non-Brenner rows kept |
| `P2.md` §12.2 | `L1028` | 113 → 80 (**−33 B**) | 1 of 6 verdict rows duplicate App. A.2 / App. B (H-B1-C); local non-Brenner rows kept |
| `P3A.md` §13.2 | `L48,50,51,52,55` | 852 → 111 (**−741 B**) | 5 of 8 verdict rows duplicate App. A.2 / App. B (H-B1-F, H-B1-E, H-B1-D, H-B2-B, IW-13); local non-Brenner rows kept |
| `P3A.md` §14.2 | `L388–393` | 1,423 → 120 (**−1,303 B**) | 6 of 8 verdict rows duplicate App. A.2 / App. B (H-B2-A, H-B2-B, H-B2-C, H-B2-D, H-B2-E, H-B2-F); local non-Brenner rows kept |
| `P3A.md` §15.2 | `L1010,1011,1015` | 485 → 96 (**−389 B**) | 3 of 7 verdict rows duplicate App. A.2 / App. B (H-B4-A, H-B2-A, H-B2-C); local non-Brenner rows kept |
| `P3A.md` §16.2 | `L1229–1233` | 775 → 112 (**−663 B**) | 5 of 8 verdict rows duplicate App. A.2 / App. B (H-B4-A, H-B4-B, H-B4-C, H-B4-D, H-B4-E); local non-Brenner rows kept |
| `P3B.md` §17.2 | `L31,32,35` | 329 → 96 (**−233 B**) | 3 of 9 verdict rows duplicate App. A.2 / App. B (H-B4-A, H-B4-B, H-B4-D); local non-Brenner rows kept |
| `P3B.md` §19.2 | `L559` | 92 → 80 (**−12 B**) | 1 of 8 verdict rows duplicate App. A.2 / App. B (H-B4-C); local non-Brenner rows kept |
| `P3B.md` §26.2 | `L972,973,979` | 314 → 87 (**−227 B**) | 3 of 9 verdict rows duplicate App. A.2 / App. B (H-B4-E, IW-05); local non-Brenner rows kept |
| `P3C.md` §21.2 | `L48–54` | 569 → 131 (**−438 B**) | All 5 verdict rows duplicate App. A.2 / App. B (H-B6-A, H-B6-B, H-B6-C, H-B6-D, IW-08) |
| `P3C.md` §22.2 | `L297–299` | 282 → 95 (**−187 B**) | 3 of 4 verdict rows duplicate App. A.2 / App. B (H-B6-E, H-B6-B, IW-10); local non-Brenner rows kept |
| `P3C.md` §23.2 | `L500` | 87 → 80 (**−7 B**) | 1 of 3 verdict rows duplicate App. A.2 / App. B (H-B6-F); local non-Brenner rows kept |
| `P3C.md` §25.2 | `L858` | 96 → 79 (**−17 B**) | 1 of 3 verdict rows duplicate App. A.2 / App. B (IW-15); local non-Brenner rows kept |
| `P4.md` §27.2 | `L47,48,49,50,51,52,53,55,56,58` | 986 → 138 (**−848 B**) | 10 of 12 verdict rows duplicate App. A.2 / App. B (H-B3-A, H-B3-B, H-B3-C, H-B3-D, H-B3-E, H-B3-F, H-B3-G, IW-01...); local non-Brenner rows kept |
| `P4.md` §28.2 | `L823–830` | 645 → 139 (**−506 B**) | All 6 verdict rows duplicate App. A.2 / App. B (H-B7-A, H-B7-B, H-B7-C, H-B7-D, H-B7-F, IW-05) |
| `P4.md` §29.2 | `L1260,1262,1264,1265` | 318 → 102 (**−216 B**) | 4 of 6 verdict rows duplicate App. A.2 / App. B (H-B7-A, H-B7-E, IW-11, IW-05); local non-Brenner rows kept |
| `P5A.md` §30.2 | `L28,29,30,32,33` | 712 → 112 (**−600 B**) | 5 of 8 verdict rows duplicate App. A.2 / App. B (H-B1-A, H-B1-B, H-B1-C, H-B1-D, H-B7-E); local non-Brenner rows kept |
| `P5A.md` §32.2 | `L518–519` | 286 → 88 (**−198 B**) | 2 of 7 verdict rows duplicate App. A.2 / App. B (H-B1-G, H-B1-H); local non-Brenner rows kept |
| `P5B.md` §33.2 | `L57,59,61,63` | 1,691 → 110 (**−1,581 B**) | 4 of 7 verdict rows duplicate App. A.2 / App. B (H-B5-A, H-B5-E, H-B1-F, IW-08, IW-22); local non-Brenner rows kept |

**Proposed pattern (all 21 section `§X.2` tables):** Replace every row matching `H-B*`, `IW-*`, or `bb-*` with one line `Brenner/IW verdicts governing §X.2 (<IDs>): see Appendix A.2 and Appendix B.`, leaving section-local non-Brenner rows intact (where all rows are Brenner/IW — `§21.2`, `§28.2` — collapse the entire table to that single citation line).

### D-02 — Resolution-lane cadence, first-release lags, strict 24-month counts, and lane power repeated across five parts (`−5,652` B)

- **Kind:** Cross-part | **Sites:** 6 | **Bytes:** `6,831` → `1,179` B (**`−5,652` B net**)
- **Single home:** P2 §10.4–10.5 (`P2.md:595–643`, R1 CC-11: P2 §10 owns calibration/power rules; App. D.5 owns e-process math; P5B §33.9 keeps source-supply quirks only)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` §33.9 | `L396–406` | 4,543 → 451 (**−4,092 B**) | 9-row lane cadence/lag/24-mo count/n_eff/MDE/permitted-role table duplicating P2 §10.4–10.5 (trim to compact supply-quirk note) |
| `P3B.md` §19.4 | `L577–585` | 866 → 225 (**−641 B**) | 7-row price streams table repeating TTPT, LDAF, WA DNR/BCTS, BC IAM, WPU0811, T4 paid series, FIA/TPO from P2 §10.4 & P5B App. E |
| `P3B.md` §19.1 | `L543–545` | 336 → 112 (**−224 B**) | 3 base-rate rows restating TTPT/LDAF anchor, TTPT power, and stale pre-audit BCTS `13m m³/yr → 445–1,630 sales/yr` |
| `P2.md` §8.5 | `L353–355` | 281 → 104 (**−177 B**) | Source-lag summary (TTPT 27–88 d, LDAF 58–150 d, FIA 6.8–14.4 mo, LANDFIRE ~9 mo, MTBS 21–33 mo) duplicated in §10.4 |
| `P3C.md` §21.1 | `L42–44` | 269 → 126 (**−143 B**) | LANDFIRE (~9 mo), NBAC (~5 mo), and MTBS (21–33 mo) lag sentence duplicated from P2 §10.4 |
| `PD_appendixD_lead.md` App. D.5 | `L95–100` | 536 → 161 (**−375 B**) | Restates δ = 0.2 (155 vs 270–325), auction/FIA eligibility, and Southern TTPT/LDAF 12–55/7–35 monitor role from P2 §10.4–10.5 |

**Proposed one-line citations:**
- `P5B.md` §33.9 (`L396–406`): Lane cadences, 6/12/24-mo strict counts, `n_eff`/MDE power, and permitted roles are owned by P2 §10.4–10.5 (`C052–C066`, `C099–C100`). Supply-only facts owned here: TTPT verified lag 46–72 d (median 50 d, 5 products, 4–83 sales/avg, revises prior periods); LDAF Q1/Q2-2026 40%/53% pine suppression & −28% Q1 revision; BCTS FY2024–25 4.62 M m³ (not 13 M); GA 53 delayed locations (`k ≈ 5`, 5% shift → 1.0%); NBAC verified 4–6 mo.
- `P3B.md` §19.4 (`L577–585`): Price-stream roles, cadences, licences, and T4 bans are owned by P2 §10.4 and P5B Appendix E.4 / F.2 (`TTPT` primary anchor; `LDAF` VAL; `WA DNR`/`BCTS` powered auction lane; `WPU0811` driver; `TMS/RL/F2M/RISI` `T4Banned`).
- `P3B.md` §19.1 (`L543–545`): | Lanes | Southern anchor/power (`TTPT`, `LDAF`) and auction counts (`≈ 290/yr`, `C062`) | P2 §10.4–10.5 |
- `P2.md` §8.5 (`L353–355`): - **Source lags schedule work and never fill `available`** (X1 A6); per-lane lag bounds live in §10.4.
- `P3C.md` §21.1 (`L42–44`): 0.3 give n_eff = 5/(1 + 4 × 0.3) = 2.27 (P§8). Disturbance-product release lags (LANDFIRE, NBAC, MTBS) live in P2 §10.4.
- `PD_appendixD_lead.md` App. D.5 (`L95–100`): - **Price & lane consequence.** Anytime-valid testing costs ≈ 2.1–2.3× fixed-n; per-lane counts and MDEs live in P2 §10.4–10.5 (`GATE-FCST-03`, `PM-6`).

### D-03 — Confidentiality `Label` product lattice and 6-domain guard table duplicated between `P5B App. F.3` and `P4 §28.11` / `P5B §33.5` / `P3C §23.3` (`−3,932` B)

- **Kind:** Cross-part | **Sites:** 1 | **Bytes:** `4,606` → `674` B (**`−3,932` B net**)
- **Single home:** P4 §28.11 (`P4.md:1038–1067`, R1 R-07: canonical `Label` lattice & commercial walls), P5B §33.5 (statutory/PII/analog), P3C §23.3 (OCAP), P4 §27.7 (sealer)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` App. F.3 | `L746–778` | 4,606 → 674 (**−3,932 B**) | Verbatim copy of P4 §28.11's 9-axis Label lattice (L750–762) + 6-domain table (L770–777) restating §33.5, §23.3, §28.11, §27.7 |

**Proposed one-line citation:**
> The canonical 9-axis `Label` product lattice, join law, `AccessEvent` audit log, and commercial/antitrust walls (`G-MNPI`, `G-PUBAUTH`, `G-BASKET`, `G-COI-*`, `GATE-LEAK-01`, `FFOREST-REF-301..303, 319, 320`) live in **P4 §28.11**. Domain-specific confidentiality controls live in their owning sections: FIA/TPO/NWOS (`7 U.S.C. § 2276`, statutory penalty up to `$10,000` or `1 yr`, `E293`; `FFOREST-REF-252`), parcel PII (`265`), and real-entity non-attribution (`266`) in **§33.5–33.6**; Indigenous OCAP (`G-SOV-1/2`, `PossessionMode::ReferenceOnly`, `P3C 410`) in **P3C §23.3**; and sealed gym custody (`fforest-sealer`, `GATE-SEAL-01`, `601/618`) in **P4 §27.7**.

### D-04 — `P5B §33.8` MVC-0/1/2 dataset descriptions & paywall ceilings duplicated against `Appendix E.2–E.6`, `§33.8` Paywall table, and `§33.1` (`−3,355` B)

- **Kind:** Intra-part | **Sites:** 2 | **Bytes:** `5,017` → `1,662` B (**`−3,355` B net**)
- **Single home:** P5B Appendix E.2–E.6 (`P5B.md:504–704`, per-source metadata/licences/gotchas) & P5B §33.8 Paywall Proxy table (`P5B.md:376–384`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` §33.8 | `L370–372` | 4,350 → 1,507 (**−2,843 B**) | 3-row MVC-0/1/2 table re-describing 50+ datasets already in App. E.2–E.6 and re-listing all 7 paywall proxies immediately tabulated 4 lines below |
| `P5B.md` §33.1 | `L46–51` | 667 → 155 (**−512 B**) | 6-item prose enumeration of paid-data calibration ceilings duplicated in §33.8 Paywall Proxy table |

**Proposed one-line citations:**
- `P5B.md` §33.8 (`L370–372`): | **`MVC-0`** *(M0–M1, Wedge 1)* | `FIADB` (`TX,LA,MS,AL`), `USFS RDA` (≥2 trials), `TreeMap 2023`, `3DEP` 30 m/10 m DEM (no lidar/CHM), `ECOMAP 2007`, `SSURGO`, `LF 2025`, `LCMS v2025-11`, `TIGER/Line` + `EDW` roads, `TTPT`, `LDAF`, `TPO`, `FRS/ECHO/GHGRP`, `EIA-63C`, `CBP`, `BT23`, `Treesearch`, `QCEW/OEWS`, `EIA` PADD 3 diesel, `WA DNR`, `BCTS`, `BC 2026 IAM`, `Daymet V4 R1`, `PRISM`, `WPU0811`, `Census starts`, `FPA-FOD`, `Forest ownership 2017`, `TFS Harvest Trends`, `TX/LA` tax tables (metadata/gotchas: App. E.2–E.6). | `T1`, `T2`, `T3` (0 `T4`) | Wedge `C ≥ 30` + Gulf holdout; M0 prospective lanes (§33.9, P2 §10.4). | See Paywall Proxy table below (`L3` max). | / | **`MVC-1`** *(M2 FS-1; M3 FS-2)* | Adds `3DEP` lidar/1 m DEM/CHM, `FIADB` (`GA,OR,WA`), `MTBS`, `WRC FSim`, `HURDAT2`, `Storm Events`, `USDM`, `NTAD`, `HLS`, `Sentinel-1/2`, `GEDI`, `BC` (`VRI/BEC/SIBEC/RESULTS/Cutblocks/LidarBC/Coast IAM`), `CanLaD`, `SCANFI`, `NBAC`, `BBER`, `EDGAR/SEDAR+`, `FR` AD/CVD & Sec 232 (App. E.2–E.6). | `T1`, `T2`, `T3` (0 `T4`) | Full FS-1/FS-2 spatial & catastrophe backbone; M2+ REIT macro check. | See Paywall Proxy table below (`L3` max). | / | **`MVC-2`** *(M4, Contingent Private)* | Optional partner cruises, harvester/scale pairs, mill recovery logs, or separately licensed TMS/F2M behind tenant MNPI wall (§28.11). | `PrivateWalled` | Required only for `L3 → L4 Validated`; M0–M4 succeeds at `L3` if `OPEN-DATA-8` declines. | Closes `L3` ceiling only on covered strata. |
- `P5B.md` §33.1 (`L46–51`): - **Free public data leaves six calibration ceilings (`Falsifier (b)`, `E256–E283`):** see the Paywall Proxy table in §33.8 (`L3` max without `MVC-2`).

### D-05 — Envelope JSON (`FMT-ENV-1`), 6 provenance fields, 6 no-claim flags, and exit-code table repeated across `P2 §11`, `P4 §29.6`, `P4 §28.18`, `PI App. I`, `P01 §3.4` (`−2,064` B)

- **Kind:** Cross-part | **Sites:** 5 | **Bytes:** `2,811` → `747` B (**`−2,064` B net**)
- **Single home:** P4 §29.6 (`FMT-ENV-1` JSON layout, R1 R-01); P2 §11.4 (exit codes, 6 flag spellings & disclaimer, `epistemic`, spine §S8); P5B §33.7 (6 provenance field semantics)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P2.md` §11.4 | `L950–962` | 1,022 → 153 (**−869 B**) | Second complete 13-line JSON envelope duplicating P4 §29.6:1319–1339 |
| `PI_appendixI_lead.md` App. I | `L6–20` | 825 → 130 (**−695 B**) | Full 10-row exit-code table duplicating P2 §11.4:929–931 (and spine §S10) |
| `P2.md` §11.3 | `L914–916` | 333 → 152 (**−181 B**) | Re-enumerates all 6 provenance field names already listed in P5B §33.7:311–312 |
| `P4.md` §28.18 | `L1227–1230` | 401 → 199 (**−202 B**) | Restates all six no-claim flag meanings and OPEN-ENV-1 appraisal ban owned by P2 §11.4–11.5 |
| `P01_lead.md` §3.4 | `L258–259` | 230 → 113 (**−117 B**) | Re-enumerates all six no-claim flags in Journey C prose |

**Proposed one-line citations:**
- `P2.md` §11.4 (`L950–962`): Full `FMT-ENV-1` JSON layout (including `epistemic`, `epistemic.provenance`, and constant-false `flags`) is specified once in **P4 §29.6** (`R1 R-01`).
- `PI_appendixI_lead.md` App. I (`L6–20`): **Exit codes.** Spine §S10 and **P2 §11.4** define exit codes `0, 2–9` (never `1`; FA exits translate at the bridge, §25.4).
- `P2.md` §11.3 (`L914–916`): Its `provenance` object carries P5B §33.7's six data-lane fields (R1 R-01, R2-03); P4 §29.6 owns layout and this section owns presence and folding.
- `P4.md` §28.18 (`L1227–1230`): (D-13). Ratification is not real review until GATE-REVIEW-01 passes. The six constant-false no-claim flags and `G-NOCLAIM-1` appraisal ban apply (§11.4–11.5; INV-P6). A timestamp proves neither
- `P01_lead.md` §3.4 (`L258–259`): card, the deviations from the last plan, and the six constant-false no-claim flags (§11.4; INV-P6). Signature

### D-06 — `P5B Appendix F.1` sibling-crate rows duplicating `P5A §30.6` stack lock & `§30.7` rider policy (`−1,887` B)

- **Kind:** Cross-part | **Sites:** 2 | **Bytes:** `2,373` → `486` B (**`−1,887` B net**)
- **Single home:** P5A §30.6 (`P5A.md:116–132`, `franken-stack.lock` & third-party allowlist) & P5A §30.7 (`P5A.md:174–197`, rider & `G-RIDER`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` App. F.1 | `L719–724` | 2,170 → 382 (**−1,788 B**) | 6 table rows repeating exact versions, closure rules, rider text, and third-party allowlist already owned by P5A §30.6–30.7 (keeping rows L725–729 for external forestry models/standards) |
| `P4.md` §29.5 | `L1316–1317` | 203 → 104 (**−99 B**) | Restates OPEN-SUB-RIDER non-blocking rule owned by P5A §30.7 |

**Proposed one-line citations:**
- `P5B.md` App. F.1 (`L719–724`): | Consumed Franken-suite crates & Rust allowlist (`FF-AS/SQL/SCI/SIM/NX/MCP/FA-00`, `tiff`, Ed25519) | Pinned in P5A §30.6 | `MIT + OpenAI/Anthropic Rider` (`LICENSE:12–62`, `C094`; OSI for allowlist) | Closure pins, `G-RIDER` text check, and allowlist rules live in **P5A §30.6–30.7** (incl. `UA-FSCI-3` mismatch & `OPEN-GEO-TIFF`). | `OPEN-SUB-RIDER`, `P5A §30.6–30.7` |
- `P4.md` §29.5 (`L1316–1317`): clock anchoring and `rider` (reports `OPEN-SUB-RIDER` until D-14 resolves; never blocks, P5A §30.7).

### D-07 — `P5B Appendix F.2` Representative Datasets column re-enumerating ~65 sources already tagged in `Appendix E.2–E.6` (`−1,884` B)

- **Kind:** Intra-part | **Sites:** 1 | **Bytes:** `3,513` → `1,629` B (**`−1,884` B net**)
- **Single home:** P5B Appendix E.2–E.6 (`P5B.md:504–704`, `Licence / Tier` column on every source row)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` App. F.2 | `L739–742` | 3,513 → 1,629 (**−1,884 B**) | Column 2 of F.2 re-lists ~65 dataset names and caveats already tagged with `LicenseTier` in Appendix E.2–E.6 |

**Proposed replacement:**
```markdown
| **`T1PublicDomain`** | US federal works (`17 U.S.C. § 105`) & `CC0`; see Appendix E.2–E.6 (`T1` rows). | Redistributable verbatim subject to `ConfidentialityAxis` guards (no FIA de-fuzzing, no TPO mill inversion); preserve citation where requested. | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; checked by `G-DATA-CONF`. |
| **`T2OpenAttribution`** | `CC BY 4.0`, `OGL-Canada 2.0`, `OGL-BC/AB/ON`, `StatCan Open`, `Copernicus`; see Appendix E.2–E.6 (`T2` rows). | Redistributable **only** with machine-generated `FMT-NOTICE-1` across full `LicenceSet`; excludes PII, third-party rights, crests/logos, endorsement (`E279`). | Refuse export (`253`, exit 7) if notice missing/stale; Copernicus requires `"contains modified Copernicus Sentinel data [year]"`; `LidarBC`/`SIBEC` gated on `OPEN-DATA-4`. |
| **`T3IsolatedOrFactsOnly`** | State PDFs, unverified-terms grids, `EDGAR/SEDAR+`, copyrighted protocols, PII-stripped parcels, isolated models/oracle lane; see Appendix E.2–E.6 (`T3` rows). | Never redistribute raw `T3` PDFs, unverified grids, bulk exports, or linked copyleft (`264`); export derived numeric `Claim`s and analog parameters only. | `SubprocessOnly` / `FactsOnlyNoRawExport` / `OracleLaneTransferred`; EDGAR `<= 10 req/s` + User-Agent (`E265`). |
| **`T4Banned`** | Paid/share-alike/restricted commercial series; see Appendix E.6 (`B` / `T4Banned` rows) & §33.8 Paywall table. | **Zero ingest, zero calibration/fitting, zero redistribution.** Human-read sanity bounds only outside repo/code. | Hard-refused at constructor (`251`, exit 7); planted negatives in `GATE-DATA-01`. |
```

### D-08 — `P5B Appendix F.4` Compliance Verification Matrix restating guards, refusals, gates, and negative controls from `§33.5/33.10`, `P4 §28.16`, `P5A §30.7` (`−1,855` B)

- **Kind:** Cross-part | **Sites:** 1 | **Bytes:** `2,242` → `387` B (**`−1,855` B net**)
- **Single home:** P5B §33.5–33.6 & §33.10 (`G-DATA-*`, `GATE-DATA-01..04`), P4 §28.16 (`GATE-LEAK-01`), P5A §30.7/30.11 (`G-RIDER`, `GATE-SUB-01`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` App. F.4 | `L781–791` | 2,242 → 387 (**−1,855 B**) | 9-row compliance matrix repeating every guard, refusal code, gate, and planted control already specified in §33.5/33.10, P4 §28.16, and P5A §30.7 |

**Proposed one-line citation:**
> Enforcement and planted negative controls for Appendix F live in their owning gates: `G-DATA-LIC/CONF/ABS/OBS/VINT/SYNTH` and `FFOREST-REF-251..270` in **§33.5–33.6 & §33.10 (`GATE-DATA-01..04`)**; commercial/MNPI/OCAP/cache leaks in **P4 §28.11 & §28.16 (`GATE-LEAK-01`)**; and sibling rider enforcement (`G-RIDER`, `FFOREST-REF-269`) in **P5A §30.7 & §30.11 (`GATE-SUB-01`)**.

### D-09 — `P5A §34.4` Upstream-Ask rows (`UA-FSIM-1..11`, `UA-FA-1..8`) repeating pack details & FA limits from `P5A §32.4/32.6` and `P3C §25.1` (`−1,843` B)

- **Kind:** Cross-part | **Sites:** 1 | **Bytes:** `2,490` → `647` B (**`−1,843` B net**)
- **Single home:** P5A §32.4 & §32.6 (FrankenSim pack/schema details), P3C §25.1 (FA limits), P5A §34.4 (concise `FMT-ASK-1` register)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5A.md` §34.4 | `L748,749,750,751,752,753,754,755,756,757,758,770,771,772,773,774,775,776,777` | 2,490 → 647 (**−1,843 B**) | 19 rows in §34.4 re-stating every pack species list, claim count, schema rationale, and FA limit already tabulated in §32.4, §32.6, and P3C §25.1 (individual IDs stay in `registries/upstream_asks.toml` & `PART-REGISTERS`) |

**Proposed replacement:**
```markdown
| UA-FSIM-1..7 | frankensim | Packs `P1, P2, P3a, P3b, P3c, P5a, P5b` (contents & anchors: §32.4) | §32.1, §32.4 | Downstream twins / handbook surfaces (`§32.5`, `§32.8`) | M1–M3 (§32.4) |
| UA-FSIM-8..11 | frankensim | Schema asks `S-1..S-4` (dry-mass axis, SG naming, pop. variability, categoricals: §32.6) | §32.6 | Fail-closed local conventions (§32.6 col. 5) | M1–M2 |
| UA-FA-1..8 | FA | Forestry units, custom dims, consolidation (`fa-76hy`), auth SoD, close-run > 16, depletion/IAS 41/doc kinds (§25.1, R4 §10) | P3C §25.1 | Money legs + memo, local subledger/eliminations, `fforest-authd`, two close runs (§25.3) | M4+ |
```

### D-10 — `P6 §38.2` Risk Register rows duplicating `§38.1` Pre-Mortem (`PM-1..12`) and `§37` Kill Criteria (`−1,618` B)

- **Kind:** Intra-part | **Sites:** 1 | **Bytes:** `3,028` → `1,410` B (**`−1,618` B net**)
- **Single home:** P6 §38.1 (`P6_lead.md:130–145`, `PM-1..12`) & P6 §37 (`KILL-*` register) & owning sections

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P6_lead.md` §38.2 | `L158,159,160,161,163,164,165,166,167,170` | 3,028 → 1,410 (**−1,618 B**) | 10 RISK rows duplicating PM-1..12 & KILL-* triggers/fallbacks verbatim (RISK-05/11/12/14/15/16 kept intact) |

**Proposed replacement:**
```markdown
| RISK-01 | See PM-8 (uncalibrated treatment response) | H | H | `GATE-GROW-CONTRAST-01 < 0.75` | `KILL-GROW-CONTRAST` (§14, §37) | §14, §15 |
| RISK-02 | See PM-7 (modest robust headroom; §1.4 `$8.6/ac/yr`) | H | M | `GATE-VALUE-01` LB ≤ 0 | `KILL-VALUE-1` / `BET-6` (§1.4, §2) | §1.4, §2, §20 |
| RISK-03 | See PM-6 (Southern stumpage never powers in 24 mo) | H | M | PM-6 slippage / epochs | `GATE-FCST-03` / `KILL-FCST-1` (§10, §37) | §10, §33.9 |
| RISK-04 | See PM-11 (licence rider unresolved) | M | H | `OPEN-SUB-RIDER` open at M0 | D-14 fail-closed default (§30.7) | §30, App. F |
| RISK-06 | See PM-10 (asupersync churn) | M | M | Two pin breaks/quarter | `INV-P7`, pin policy P-1..P-9 (§30) | §30 |
| RISK-07 | See PM-4 (federal data disruption) | M | H | `GATE-DATA-02` / FIADB lag > 24 mo | `KILL-DATA-02` (§33.10) | §33 |
| RISK-08 | See PM-4 (7 U.S.C. 2276 / PII breach) | L | H | `GATE-DATA-01` / `GATE-LEAK-01` fail | `KILL-DATA-03` (§33.10) | §33.6, §28.11 |
| RISK-09 | See PM-2 (gym reward hacking) | M | H | PX pass or class collapse | `KILL-GYM-7` (§27, §37) | §27 |
| RISK-10 | See PM-9 (sealed truth leak) | L | H | `GATE-SEAL-01` / `GATE-LEAK-01` fail | `KILL-GYM-SEAL` (§27.7, §37) | §27.7, §35.3 |
| RISK-13 | See PM-12 (ratification bottleneck) | M | M | Queue > 2 wk or > 10/mo | `KILL-AUTH-RATIFY` / `KILL-AUTH-DEVIATE` (§28, §37) | §26, §28 |
```

### D-11 — `P3A §13–§14` intra-part repetition of `StandSite` aspect-vector / `DGCONS` / `ECOMAP07` and `WorldTreeSlab` 27 B / 1.44M allocs (`−1,592` B)

- **Kind:** Intra-part | **Sites:** 5 | **Bytes:** `2,409` → `817` B (**`−1,592` B net**)
- **Single home:** P3A §13.4 (`StandSite` & `Site inputs` `L116–121, 172–188`) and P3A §14.3 `ADR-GROW-12` (`L513–523`) + `§14.4` (`L537–546`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3A.md` §13.3 | `L79–82` | 379 → 135 (**−244 B**) | Repeats `sn/dgf.f:1125-1127, 1132-1143, 1039-1112` and circular vector-mean rationale already in §13.4:172–188 |
| `P3A.md` §14.1 | `L347–355` | 746 → 229 (**−517 B**) | 9-line memory & allocation breakdown repeated in §14.3 ADR-GROW-12 and §14.4:710–711 |
| `P3A.md` §14.1 | `L356–363` | 818 → 276 (**−542 B**) | 8-line FVS-SN code-locator summary repeated verbatim in §14.3 ADR-GROW-07 (L446–450) and ADR-GROW-11 (L479–486) |
| `P3A.md` §14.3 | `L484–486` | 292 → 92 (**−200 B**) | Repeats `StandSite` aspect vector, `sn/dgf.f:1125-1127`, and `ECOMAP07` from §13.4 |
| `P3A.md` §14.4 | `L710–711` | 174 → 85 (**−89 B**) | Repeats 0.80 GiB / 27 B / 16.1 GiB memory derivation |

**Proposed one-line citations:**
- `P3A.md` §13.3 (`L79–82`): fire spread needs slope (ADJ X2; X3 §4), and M-FVS-SN's `DGCONS` reads `StandSite` vector slope/aspect + eco unit (§13.4, §14.3).
- `P3A.md` §14.1 (`L347–355`): - **DERIVATION (X-B2-3; R1 R-12).** FS-1 is 2,500 stands [U] × 200 records (`WorldTreeSlab` 27 B/rec, 10 allocs vs 1.44M, 0.80 GiB at `R_s = 1` / 16.1 GiB at FS-3 vs 172 GiB pixel unit; `ADR-GROW-12`, measured by `COST-01a`).
- `P3A.md` §14.1 (`L356–363`): - **FACT (X-B2-6, X7 E-06; FVS `5315d09e`).** FVS-SN uses one binary plantation dummy (`sn/dgf.f:328`), `DGCONS` + `regent.f` + NVEL R8 (`ADR-GROW-11`), `FINT/5` & compounded mortality (`ADR-GROW-07`), and an INW-only rate-independent fertilizer model (`base/ffert.f:117`).
- `P3A.md` §14.3 (`L484–486`): - **Site inputs:** supplied by Landbase `StandSite` (§13.4; `ECOMAP07` via `OPEN-LB-6`).
- `P3A.md` §14.4 (`L710–711`): - **Memory:** see §14.1 & `ADR-GROW-12` (measured in `COST-01a`, `OPEN-GROW-16`).

### D-12 — Confirmation request workload (`W_request`) and `800`-arm / `22.4 core-h` cost arithmetic duplicated between `P4 §27.14/27.20` and `P3A §14.4/14.8` (`−1,536` B)

- **Kind:** Cross-part | **Sites:** 4 | **Bytes:** `2,358` → `822` B (**`−1,536` B net**)
- **Single home:** P4 §27.14 (`W_request`, reference request table, `22.4 core-h` cap, `V_cont` rule — R1 R-03) & P3A §14.4 (`c_rec`, `c_buck`, `t_table`, rollout, memory)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3A.md` §14.4 | `L695–704` | 638 → 202 (**−436 B**) | Duplicates P4 §27.14's reference-request table (80/391 → 1,920/9,384 → 7.82/11.21 core-h), 800-arm math, and 60-yr continuation explanation |
| `P3A.md` §14.4 | `L679–683` | 465 → 156 (**−309 B**) | Restates P4 §27.14's full `W_request` formula and `V_cont` no-stepped-continuation rule |
| `P4.md` §27.14 | `L558–563` | 594 → 225 (**−369 B**) | 6-line prose block right below P4 §27.14's table restating both the table above it and §14.4's 800-arm / 66.7 s / 60-yr calculation |
| `P4.md` §27.20 | `L719–724` | 661 → 239 (**−422 B**) | Repeats §27.14's exact request parameters, 11.21 / 22.4 core-h numbers, and `KILL-GROW-COST` fallback |

**Proposed one-line citations:**
- `P3A.md` §14.4 (`L695–704`): - **Request totals and `V_cont` removal of stepped continuations:** owned by P4 §27.14 (800-arm slice = 2,400 core-s = 66.7 s on 36 cores; reference request = 11.21 core-h physics, 22.4 core-h cap).
- `P3A.md` §14.4 (`L679–683`): - **Cost (DERIVATION; R1 R-03).** Request workload `W_request` is owned by P4 §27.14; this section owns per-record terms measured by `GATE-GROW-COST-01a`:
- `P4.md` §27.14 (`L558–563`): The 800-arm kernel slice is §14.4's physics term; `V_cont` removes stepped continuations (ADR-GYM-05). `GATE-GYM-COST-01` caps the reference request at 2× physics = 22.4 core-h (overrun invokes `KILL-GROW-COST`, §14.8).
- `P4.md` §27.20 (`L719–724`): - **GATE-GYM-COST-01 (M2, TARGET).** Reference FS-1 request (`i = 1`, joint power, §27.14) ≤ 22.4 core-h end to end (and ≤ 2× formula physics at measured `c_rec` from `GATE-GROW-COST-01a`). Overrun invokes `KILL-GROW-COST` (§14.8).

### D-13 — `P5B Appendix E.1` 5-item `Mandatory corrections superseding R6` repeating facts already applied in `E.2–E.6`, `§33.1–33.9`, `P2 §10`, and `Appendix C` (`−1,420` B)

- **Kind:** Cross-part | **Sites:** 1 | **Bytes:** `1,630` → `210` B (**`−1,420` B net**)
- **Single home:** P5B Appendix E.2–E.6 (current corrected rows) & Appendix C (`PC_appendixC_lead.md`, MOR audit ledger) — spine §S8 `0.5` bans revision history in plan body

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` App. E.1 | `L487–502` | 1,630 → 210 (**−1,420 B**) | 16-line list re-summarizing LANDFIRE 2025, TTPT, LDAF, FVS 5315d09e, and FIA/NBAC/MTBS lags already inline in E.2–E.6, P2 §10.4, and App. C |

**Proposed one-line citation:**
> **Audited updates:** All `R6` corrections (`C009, C052–C060, C100`) are applied directly in the `E.2–E.6` rows below; audit provenance lives in **Appendix C** and lag/power details in **P2 §10.4–10.5**.

### D-14 — `KernelCtl` struct, `INV-CX-1..4`, determinism classes, and lifted `det/extended.rs` repeated across `P5A §30.8`, `P2 §12.4`, `P3A §14.5`, `P4 §27.14` (`−1,373` B)

- **Kind:** Cross-part | **Sites:** 3 | **Bytes:** `2,028` → `655` B (**`−1,373` B net**)
- **Single home:** P5A §30.8 (`KernelCtl` struct, `INV-CX-1..5`, spawn cost) & P2 §12.4 (determinism classes & forestry assignments, R1 R-14)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P2.md` §12.4 | `L1077–1079` | 289 → 119 (**−170 B**) | Verbatim duplicate definition of `pub struct KernelCtl<'a>` owned by P5A §30.8:205–207 |
| `P3A.md` §14.5 | `L716–724` | 865 → 276 (**−589 B**) | 9 lines restating P2 §12.4's BitwisePortable, DeterministicPerIsa, `lift::det`, and per-ISA fallback rules verbatim |
| `P4.md` §27.14 | `L518–525` | 874 → 260 (**−614 B**) | 8 lines repeating P2 §12.4 determinism rules and P5A §30.8 `KernelCtl` / spawn-cost figures verbatim |

**Proposed one-line citations:**
- `P2.md` §12.4 (`L1077–1079`): // KernelCtl<'a> (incl. determinism: DeterminismClass; R1 R2-08) is defined in P5A §30.8 (`fforest-core::kernelctl`).
- `P3A.md` §14.5 (`L716–724`): - **INV-GROW-1 Projection, not authority.** Tree lists are never authority. Determinism classes, `lift::det` (`det/extended.rs`) math path, and the per-ISA confirmation fallback follow **P2 §12.4** (`INV-DET-2`, R1 R-14); storage is `f32`, accumulation `f64` in fixed order.
- `P4.md` §27.14 (`L518–525`): - **Determinism & runtime.** Determinism classes and `lift::det` rules follow **P2 §12.4** (`INV-DET-2`); `KernelCtl` / `Cx`-free kernels and per-replicate task granularity (≥ 1.07 ms; spawn overhead `4.4–10.7 µs`) follow **P5A §30.8 (`INV-CX-1..3`)**.

### D-15 — Known-answer derivations (`KA-1a/1b` Faustmann LEV, `KA-6` EVPI, `KA-7` horizon NPV, `KA-9` discount factors) repeated across 5 parts (`−1,305` B)

- **Kind:** Cross-part | **Sites:** 7 | **Bytes:** `2,705` → `1,400` B (**`−1,305` B net**)
- **Single home:** Appendix D.1 & D.9 (`PD_appendixD_lead.md:8–34, 132–140`, spine §S8: canonical formulas + worked KA numbers) & P4 §27.12 (KA test register)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3A.md` §15.1 | `L983–990` | 821 → 297 (**−524 B**) | 8-line full derivation of KA-1a/KA-1b LEV & carry duplicating Appendix D.1:16–26 (keeping unique flip/thin break-even lines L991–997) |
| `P3B.md` §20.3 | `L789–790` | 163 → 102 (**−61 B**) | Repeats KA-1a 333.5 / −366.5 carry numbers |
| `P3B.md` §20.3 | `L797–799` | 284 → 136 (**−148 B**) | Repeats exact flip-threshold and thin break-even arithmetic from P3A §15.1:991–996 |
| `P3B.md` §20.12 | `L920–922` | 341 → 221 (**−120 B**) | Repeats all 6 KA-1a/1b and flip dollar figures from App. D.1 & §15.1 |
| `P4.md` §27.12 | `L397,398,399,406,407,408,412,413` | 660 → 423 (**−237 B**) | Repeats worked arithmetic for KA-1a, KA-6, KA-7, and KA-9 already derived verbatim in Appendix D.1 & D.9 |
| `P4.md` §27.9 | `L299–300` | 225 → 171 (**−54 B**) | Repeats KA-9 0.231377 vs 0.223130 factors inline |
| `P7_lead.md` §40.3 | `L113–114` | 211 → 50 (**−161 B**) | Restates T* = 28, $333.53, −$366.47 in M1 exit criteria |

**Proposed one-line citations:**
- `P3A.md` §15.1 (`L983–990`): - **DERIVATION (fixture; R1 R-18).** Exact-rational `KA-1a` (unthinned: +$333.53 without carry, −$366.47/ac with $35/ac/yr carry at 5%) and `KA-1b` (age-15 thin +$103.32/ac → −$263.15/ac; undebited cash-line fixture, refused as a `RegimeColumn` via `145`) are derived in **Appendix D.1**.
- `P3B.md` §20.3 (`L789–790`): discounted at real rates and nominal at nominal; carry is always stated (`KA-1a/1b`, Appendix D.1).
- `P3B.md` §20.3 (`L797–799`): - **Flip thresholds** (B4:476–480; exact screening formulas in §15.1): age-29 cut `$2,279.34/ac`, no-thin break-even `$2,451.70/ac`.
- `P3B.md` §20.12 (`L920–922`): - **GATE-VAL-01 (M1), known answers.** Exact rational equality on `KA-1a/1b` (Appendix D.1), §15.1 flip thresholds, FS-1 identity replay, and break-evens ($730.48 / $773.35/ac); 12 planted errors (4 each) refused. Feeds
- `P4.md` §27.12 (`L397,398,399,406,407,408,412,413`): - **KA-1a** (unthinned; thinned KA-1b is §15's): Faustmann `T* = 28` exact rationals with/without carry (Appendix D.1); every KA states its carry basis. / - **KA-6**: acquisition EVPI for `N(2000, 300)` at ask 2000 (Appendix D.9). / - **KA-7**: horizon-crossing NPV (`+$8.77` vs `−$100` if truncated at year 30; Appendix D.1). / - **KA-9**: effective vs continuous 30-yr discount factor mapping mismatch fails (Appendix D.1).
- `P4.md` §27.9 (`L299–300`): the registered discount on elapsed years (effective vs continuous checked by `KA-9`, Appendix D.1). Records carry day count, settlement basis and denominator; FS-3 uses
- `P7_lead.md` §40.3 (`L113–114`): - `KA-1a` exact rationals (Appendix D.1; §15.1).

### D-16 — `P6 §35.2` 11-row Oracle table duplicating `P5A §30.6 FF-ORA-*` & domain gate sections (`−1,271` B)

- **Kind:** Cross-part | **Sites:** 1 | **Bytes:** `1,620` → `349` B (**`−1,271` B net**)
- **Single home:** P5A §30.6 (`FF-ORA-*` pinned oracle tools) & P6 §36 (`GEN:GATES` gate register)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P6_lead.md` §35.2 | `L32–44` | 1,620 → 349 (**−1,271 B**) | 11-row oracle summary repeating P5A §30.6 & domain gates already registered in §36 GEN:GATES |

**Proposed one-line citation:**
> Pinned external oracle tools (`FVS`, `HiGHS`, `PROJ/GDAL`, `sqlite3`, `fa`) live in **P5A §30.6 (`FF-ORA-*`)** and **Appendix E.6**; each domain's parity/KA oracle gate (`GATE-GROW-ORACLE-01`, `GATE-GYM-KA-01`, `GATE-SCHED-*`, `GATE-WOOD-01`, `GATE-GEO-01..03`, `GATE-CARD-01a/b`, `GATE-CARB-01`, `GATE-FA-01`, `KILL-RISK-PHYS`) lives in **§36**.

### D-17 — Quarantine pipeline (`ImportQuarantineRegion`), `Untrusted<Text>`, and `Agent` origin = `Assertion` (fixing `E072`) repeated across 4 parts (`−1,271` B)

- **Kind:** Cross-part | **Sites:** 3 | **Bytes:** `2,218` → `947` B (**`−1,271` B net**)
- **Single home:** P5B §33.3 ADR-DATA-09 & §33.4–33.5 (quarantine & `FMT-DIALECT-1`); P4 §28.12 (`Untrusted<Text>`, `INV-AUTH-8/9`); P2 §7.3 ADR-CLAIM-05 (`Agent` = `Assertion`, `E072`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3C.md` §24.3 | `L677–688` | 1,322 → 443 (**−879 B**) | 12 lines (ADR-FIELD-01..03) restating P5B quarantine pipeline, P4 Untrusted<Text>, and P2 Agent-origin/E072 rules verbatim |
| `P4.md` §28.12 | `L1071–1076` | 677 → 360 (**−317 B**) | Restates P5B's 6-stage quarantine pipeline and P2's ADR-CLAIM-05 / E072 rule verbatim |
| `P2.md` §11.4 | `L965–966` | 219 → 144 (**−75 B**) | Restates `x-fforest-untrusted` rule from P4 §28.12 / §29.6 |

**Proposed one-line citations:**
- `P3C.md` §24.3 (`L677–688`): - **ADR-FIELD-01..03 — Quarantine, untrusted text, and agent origin.** Field imports use P5B's `ImportQuarantineRegion` and `registries/dialects.toml` (§33.3–33.5, `FFOREST-REF-260`), adding `vendor` and `version` columns bound to P2 §8 `MeasurandId`; free text stays `Untrusted<Text>` under `x-fforest-untrusted` (P4 `INV-AUTH-8`, §28.12); agent extractions enter as `Assertion` (`origin = Agent`, P2 `ADR-CLAIM-05`, P4 `INV-AUTH-9`).
- `P4.md` §28.12 (`L1071–1076`): Inbound files pass P5B's `ImportQuarantineRegion` and dialect pipeline (§33.3–33.5, `rows_dropped == 0`), tagged with §28.11's three axes. Per P2 `ADR-CLAIM-05` (`E072`), agent output is an `Assertion` (`origin = Agent`) leaving quarantine only via human adoption (authority only) or deterministic independent reconciliation (`Derived`). Two copies of one
- `P2.md` §11.4 (`L965–966`): `estimated` replaces the number; imported text follows P4 `INV-AUTH-8` (§28.12). A human signature is recorded in `receipts`, apart from the

### D-18 — `FuzzedPoint` statutory split (`252` exit 7 vs `120` exit 3, `257` vs `102`, `101` vs `130/701/711`) repeated across `P2 §9.4–9.5` and `P3A §13.5–13.6 / §14.6` (`−1,233` B)

- **Kind:** Cross-part | **Sites:** 4 | **Bytes:** `1,809` → `576` B (**`−1,233` B net**)
- **Single home:** P5B §33.5–33.6 (`252`, `257`), P2 §9.4 (`P2.md:469–478` change-of-support table) & §9.5 (`101`, `102`, `120`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P2.md` §9.5 | `L507–516` | 910 → 245 (**−665 B**) | 10-line prose repeating the exact 252/120 and 257/102 rows already in §9.4:474–476 and P3A §13.6/14.6 |
| `P3A.md` §13.5 | `L208–211` | 386 → 124 (**−262 B**) | Restates 120 vs 252 split owned by P2 §9.5 & P5B §33.6 |
| `P3A.md` §13.6 | `L244–245` | 227 → 107 (**−120 B**) | Post-table prose restating rows 133 and 137 directly above (L237, L241) |
| `P3A.md` §14.6 | `L806–808` | 286 → 100 (**−186 B**) | Post-table prose restating P2 §9.5:513–515 conservation-code precedence |

**Proposed one-line citations:**
- `P2.md` §9.5 (`L507–516`): **One condition, one code** (R1 rule): statutory FIA de-fuzzing fires P5B `252` (exit 7, never `120`); EVALID errors fire P5B `257` (never `102`); specialised conservation codes (`P3A 130/701/711`) replace generic `101` (disagreement is `215`).
- `P3A.md` §13.5 (`L208–211`): - **INV-LB-4 Fuzz floor.** Follows P2 `INV-SUP-3` (`120` sub-radius) and P5B `INV-DATA-2` (`252`, exit 7, `7 U.S.C. 2276`).
- `P3A.md` §13.6 (`L244–245`): Retired rows `133` and `137` defer to their subject owners (`P2 §9.5`, `P5B §33.6`; stricter exit wins).
- `P3A.md` §14.6 (`L806–808`): Specialised conservation codes `130`, `701`, and `711` fire in place of P2's generic `101` (§9.5).

### D-19 — D-12 quote-tier gating (0 public sources → fixed-price checks until `GATE-WOOD-05`) repeated 7× across `P3B §17, §18, §19, §26` (`−1,174` B)

- **Kind:** Intra-part | **Sites:** 6 | **Bytes:** `1,934` → `760` B (**`−1,174` B net**)
- **Single home:** P3B §17.7 (`P3B.md:113–119`, woodflow owns quotes, mill slots, reservations, and `GATE-WOOD-05`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3B.md` §17 intro | `L6–8` | 252 → 113 (**−139 B**) | Restates D-12 fixed-price checks & Shadow/MVC-2 gate in §17 intro |
| `P3B.md` §17.8 | `L153–155` | 345 → 97 (**−248 B**) | Restates 0 public sources & fixed DESIGN types from §17.7 (34 lines above) |
| `P3B.md` §18.8 | `L413–415` | 270 → 114 (**−156 B**) | Restates D-12 mill daily slots gap |
| `P3B.md` §26.1 | `L966` | 109 → 61 (**−48 B**) | Repeats `MVC-0/1 sources with offer expiry, mill daily slots or crew capacity: 0` row from §17.1:26 |
| `P3B.md` §26.4 | `L999–1004` | 587 → 212 (**−375 B**) | 6-line restatement of D-12 fixed-price checks, shocks, and FFOREST-REF-162 from §17.7 |
| `P3B.md` §26.12 | `L1163–1166` | 371 → 163 (**−208 B**) | 4-line restatement of D-12 gating inside GATE-DEC-01 |

**Proposed one-line citations:**
- `P3B.md` §17 intro (`L6–8`): crate `fforest-woodflow` at M2 (spine §S9); quote/dispatch execution is gated by `GATE-WOOD-05` (§17.7; D-12).
- `P3B.md` §17.8 (`L153–155`): - **ADR-WOOD-09 — Offer, quote and reservation code waits for `GATE-WOOD-05` (§17.7; D-12).**
- `P3B.md` §18.8 (`L413–415`): - **ADR-MILL-01 — Mills deferred to M2; fixed-price outlets before then** (B4:503–505; B5:179; D-12, §17.7).
- `P3B.md` §26.1 (`L966`): | Quote-tier data | Gated on `GATE-WOOD-05` | §17.7; D-12 |
- `P3B.md` §26.4 (`L999–1004`): - **Quote-horizon tier** (years 1–2, `OPEN-DEC-2`): runs fixed-price checks under `MarketEvent` shocks until `GATE-WOOD-05` admits a Shadow/MVC-2 `QuoteBook` (§17.7; D-12; synthetic offers refused via `162`).
- `P3B.md` §26.12 (`L1163–1166`): Before `GATE-WOOD-05` (§17.7; D-12), passes cover only the strategic and fixed-price tiers; quote-tier recourse requires re-running on an admitted `QuoteBook`.

### D-20 — `P5B §33.5` verbose `INV-DATA-1..6, 8` prose directly above the `G-DATA-*` guards table and `§33.6` refusals table (`−1,164` B)

- **Kind:** Table-restatement prose | **Sites:** 1 | **Bytes:** `2,123` → `959` B (**`−1,164` B net**)
- **Single home:** P5B §33.5 `G-DATA-*` table (`P5B.md:266–274`) & §33.6 refusals table (`P5B.md:283–304`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` §33.5 | `L236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,260,261` | 2,123 → 959 (**−1,164 B**) | 7 multi-line INV-DATA paragraphs immediately above the G-DATA-* table (L266–274) repeating the exact dataset examples and refusal triggers in both tables |

**Proposed replacement:**
```markdown
- **INV-DATA-1.** Derived artifacts inherit the join of input `LicenseTier` and `ConfidentialityAxis`; `T4Banned` is absorbing (`G-DATA-LIC`).
- **INV-DATA-2.** No FIA de-fuzzing (`7 U.S.C. § 2276`) or unstripped parcel PII escapes quarantine (`G-DATA-CONF`).
- **INV-DATA-3.** Every `T2` export carries `FMT-NOTICE-1`; every mirror entry records `content_sha256` and `terms_sha256` (`G-DATA-LIC`).
- **INV-DATA-4.** Missing/suppressed cells stay `NotObservable`/`Redacted` (`G-DATA-ABS`); `is_observation == false` priors never satisfy `Measured` (`G-DATA-OBS`).
- **INV-DATA-5.** FIADB queries pin one `EVALID`; resolutions bind `OutcomeVintageRule` to a hashed snapshot (`G-DATA-VINT`).
- **INV-DATA-6.** Zero silent stand-ins (`267` / `P2 218`); `synthetic == true` manifests fail real-data gates (`G-DATA-SYNTH`).
- **INV-DATA-8.** `QuarantineReport.rows_dropped == 0`, dialects registered, free text in `Untrusted<Text>` (`G-DATA-QUAR`, `INV-AUTH-8`).
```

### D-21 — FVS / `M-FVS-SN` lift, `DBHLOW = 998`, `FVS-SN-Surrogate` fallback, and `5315d09e` public-domain licence repeated across `P3A`, `P4`, `P5B` (`−1,132` B)

- **Kind:** Cross-part | **Sites:** 3 | **Bytes:** `1,789` → `657` B (**`−1,132` B net**)
- **Single home:** P3A §14.3 `ADR-GROW-11` & §14.8 `KILL-GROW-LIFT` (lift, `DBHLOW = 998`, surrogate) & P5B Appendix E.6 / F.1 (FVS source & `5315d09e` licence)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P4.md` §27.3 | `L119–125` | 769 → 257 (**−512 B**) | 7-line ADR-GYM-14 restating M-FVS-SN lift, surrogate fallback, FVS `5315d09e` public-domain licence, and `DBHLOW = 998` ceilings from P3A ADR-GROW-11 |
| `P4.md` §27.11 | `L385–387` | 324 → 173 (**−151 B**) | Repeats explicit DBH/BA/SDI ceiling rule already stated in ADR-GYM-14 & P3A ADR-GROW-11 |
| `P5B.md` §33.3 | `L112–117` | 696 → 227 (**−469 B**) | 6-line ADR-DATA-08 restating FVS licence, `M-FVS-SN` lift, and `FVS-SN-Surrogate` fallback owned by P3A §14.3/14.8 |

**Proposed one-line citations:**
- `P4.md` §27.3 (`L119–125`): - **ADR-GYM-14. Growth uses `M-FVS-SN` (with `FVS-SN-Surrogate@digest` only via `KILL-GROW-LIFT`, behind `GATE-GYM-SURR-01`)** per P3A `ADR-GROW-11` (incl. `DBHLOW = 998` box ceilings and offline FVS Oracle); model parameters stay harness-only (`P03-C06`).
- `P4.md` §27.11 (`L385–387`): index, BA/SDI, DBH, age, regime, climate), with explicit fitting-support ceilings where a member's own bounding is off (ADR-GYM-14; §14), marking each stand-year in/out.
- `P5B.md` §33.3 (`L112–117`): - **ADR-DATA-08 — FVS is an offline subprocess Oracle; `M-FVS-SN` is the truth member (`C009`, P3A `ADR-GROW-11`).** The data lane pins FVS inputs/outputs (US public domain, `5315d09e`, App. E.6/F.1) and owns no growth gate.

### D-22 — Sealer process boundary (`fforest-sealer`) and `GATE-SEAL-01` attack summary repeated across `P4 §27.7/27.20`, `P6 §35.3`, and `P2 §12.1/12.3` (`−1,025` B)

- **Kind:** Cross-part | **Sites:** 3 | **Bytes:** `1,594` → `569` B (**`−1,025` B net**)
- **Single home:** P4 §27.7 (`P4.md:253–274`, sealer custody) & P4 §27.20 (`P4.md:673–680`, `GATE-SEAL-01`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P6_lead.md` §35.3 | `L48–57` | 1,043 → 289 (**−754 B**) | 10 lines restating `fforest-sealer` OS-user isolation and `GATE-SEAL-01` ≥ 20 attacks / 0 successes / 13.9% bound from P4 §27.7 & §27.20 |
| `P2.md` §12.1 | `L1018–1020` | 252 → 124 (**−128 B**) | Repeats P00-C12 type-seal insufficiency and `INV-P1` separate-OS-user rationale |
| `P2.md` §12.3 | `L1045–1047` | 299 → 156 (**−143 B**) | Restates sealer isolation mechanics owned by P4 §27.7 |

**Proposed one-line citations:**
- `P6_lead.md` §35.3 (`L48–57`): - Process-and-OS-user custody of sealed truth (`fforest-sealer`, `INV-P1`; answering `C031`) and the `≥ 20`-attack red-team battery (`GATE-SEAL-01`, 0 successes, `registries/attacks.toml`, re-run on host/sealer changes, App. D.6 `0/20 < 13.9%`) are specified in **P4 §27.7 & §27.20**.
- `P2.md` §12.1 (`L1018–1020`): (E173): `fs-rand` Philox streams are keyed by logical work identity; process-level sealing (`INV-P1`) lives in P4 §27.7.
- `P2.md` §12.3 (`L1045–1047`): - **ADR-LEDGER-04. `CELL-GYM` is owned by `fforest-sealer` (P4 §27.7; `INV-P1`);** sealed replay runs inside the sealer and returns only match/divergence.

### D-23 — `P4 §27` intra-part repetition of `V_cont` continuation rule, pulse-rule impact numbers, and frozen-horizon toy figures (`−1,014` B)

- **Kind:** Intra-part | **Sites:** 3 | **Bytes:** `1,689` → `675` B (**`−1,014` B net**)
- **Single home:** P4 §27.1 (toy base rates), P4 §27.9 (canonical `V_cont` terminal mark), P4 §27.13 (canonical `PX-01..20` specs)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P4.md` §27.3 | `L81–87` | 799 → 233 (**−566 B**) | 7-line ADR-GYM-05 repeating the full `V_cont` tabulation & no-stepped-continuation mechanics written out verbatim in §27.9:304–317 |
| `P4.md` §27.3 | `L110–113` | 430 → 238 (**−192 B**) | 4-line ADR-GYM-11 repeating toy pulse-rule numbers from §27.1:32 & §27.13 |
| `P4.md` §27.11 | `L374–377` | 460 → 204 (**−256 B**) | Repeats exact `PX-01` / `C086` toy numbers from §27.1:29–30 and §27.13 |

**Proposed one-line citations:**
- `P4.md` §27.3 (`L81–87`): - **ADR-GYM-05. Terminal accounting belongs to the harness** (IW-03; X1 A3; P03-C01–C03): unmovable-price tabulated `V_cont` continuation minus action-dated liabilities (§27.9; removes +20–30% naive-TV exploits and look-ahead).
- `P4.md` §27.3 (`L110–113`): - **ADR-GYM-11. No fixed market-power premise** (ADJ X1-4, X3-3): price-taker, stress, and discretionary-league conditions; pulse-rule sign flips at `η × share ≈ 0.015–0.02` (§27.1, `C018`; 6% share identifies no power, `X1 L25`).
- `P4.md` §27.11 (`L374–377`): the candidate to a longer horizon fails to catch horizon-reading policies (§27.1 toy: `+29.97%` at `T=30` and `+6.24%` at `T=58` vs `−12.49%` frozen; `PX-01`). Hiding `H` (§27.9) is a second layer.

### D-24 — Owner-decisions queue triplicated across `P6 §39.2`, `P7 §40.2`, and `PC Appendix C.3` (`−1,006` B)

- **Kind:** Cross-part | **Sites:** 2 | **Bytes:** `1,343` → `337` B (**`−1,006` B net**)
- **Single home:** P6 §39.2 (`P6_lead.md:189–203`, canonical 13-row owner-decisions table)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `PC_appendixC_lead.md` App. C.3 | `L127–136` | 802 → 210 (**−592 B**) | 7-bullet owner-decisions list duplicating P6 §39.2 and GEN:OPEN |
| `P7_lead.md` §40.2 (M0) | `L63–69` | 541 → 127 (**−414 B**) | Repeats M0 owner-decision descriptions and D-14 defaults from P6 §39.2:191–194 |

**Proposed one-line citations:**
- `PC_appendixC_lead.md` App. C.3 (`L127–136`): ### C.3 Owner decisions / All owner decisions opened by these findings (`OPEN-SUB-RIDER`, `ADR-WEDGE-01`, host setup, `OPEN-THESIS-1`, `OPEN-DATA-*`, `OPEN-GEO-TIFF`) are tracked in **P6 §39.2** and `GEN:OPEN`.
- `P7_lead.md` §40.2 (M0) (`L63–69`): **Owner decisions due by M0 close (P6 §39.2):** `OPEN-SUB-RIDER`, `ADR-NAME-01`, `ADR-WEDGE-01`, and sealer/authd host setup.

### D-25 — `GATE-CAL-01` & `GATE-CAL-02` (`GATE-GYM-RESTORE-01` / `GATE-GYM-NULL-01`) arithmetic repeated across `P2 §10.9`, `P4 §27.20`, and `Appendix D.4 / D.6` (`−979` B)

- **Kind:** Cross-part | **Sites:** 3 | **Bytes:** `1,626` → `647` B (**`−979` B net**)
- **Single home:** P2 §10.9 (`P2.md:778–849`, INTEGRATION 19: `§10` owns the claim and its arithmetic)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P4.md` §27.20 | `L709–718` | 1,046 → 433 (**−613 B**) | 10 lines repeating `R = max(50, ⌈20.5(1+11ρ_U)⌉)`, `246`, `0.770/0.146`, `0.998/0.004`, `k ≤ 83`, `0.9983/0.9467/0.0423` from P2 §10.9 |
| `PD_appendixD_lead.md` App. D.4 | `L81–85` | 421 → 144 (**−277 B**) | Repeats `m = 12`, `deff = 1 + 11ρ`, `600 → 92`, and `GATE-CAL-01` `R` rule from P2 §10.9 |
| `PD_appendixD_lead.md` App. D.6 | `L109–110` | 159 → 70 (**−89 B**) | Repeats `p_U(83) = 0.0496` and `p_U(84) = 0.0501` from P2 §10.9:846–847 |

**Proposed one-line citations:**
- `P4.md` §27.20 (`L709–718`): - **GATE-GYM-RESTORE-01 (M1): alias of `GATE-CAL-01` (P2 §10.9).** One run, one record; §10 owns claim and `R`-sizing arithmetic, while §27 supplies the sealed misspecified world families (unmodelled mortality, +25% haul shock, mill closure), pilot worlds, and single-posterior foil. / - **GATE-GYM-NULL-01 (M1): alias of `GATE-CAL-02` (P2 §10.9).** Sealer runs `N ≥ 2,000` independent null worlds for §10's false-alarm record.
- `PD_appendixD_lead.md` App. D.4 (`L81–85`): - Every scored quantity declares its cluster (P2 §9); `m = 12` world-clustered sizing (`R`, `ρ_U`, `246`) lives in `GATE-CAL-01` (P2 §10.9).
- `PD_appendixD_lead.md` App. D.6 (`L109–110`): - Worked example: `GATE-CAL-02` (`N = 2,000, k ≤ 83`; P2 §10.9).

### D-26 — `P7 §40.2–40.6` five `What may be claimed.` blocks duplicating the `§40.7` Claim Ceiling by Milestone table (`−875` B)

- **Kind:** Table-restatement prose | **Sites:** 5 | **Bytes:** `1,330` → `455` B (**`−875` B net**)
- **Single home:** P7 §40.7 (`P7_lead.md:229–241`, Claim ceiling by milestone matrix)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P7_lead.md` §40.2 (M0) | `L74–75` | 214 → 51 (**−163 B**) | M0 claim-ceiling paragraph tabulated verbatim in §40.7 |
| `P7_lead.md` §40.3 (M1) | `L121–125` | 327 → 85 (**−242 B**) | M1 claim-ceiling bullets tabulated verbatim in §40.7 |
| `P7_lead.md` §40.4 (M2) | `L169–174` | 382 → 99 (**−283 B**) | M2 claim-ceiling bullets tabulated verbatim in §40.7 |
| `P7_lead.md` §40.5 (M3) | `L201–204` | 243 → 111 (**−132 B**) | M3 claim-ceiling bullets tabulated verbatim in §40.7 |
| `P7_lead.md` §40.6 (M4) | `L224–227` | 164 → 109 (**−55 B**) | M4 claim-ceiling bullets tabulated verbatim in §40.7 |

**Proposed one-line citations:**
- `P7_lead.md` §40.2 (M0) (`L74–75`): **What may be claimed.** See §40.7 (`M0` column).
- `P7_lead.md` §40.3 (M1) (`L121–125`): **What may be claimed.** See §40.7 (`M1` column; receipt-cited, analog-world only).
- `P7_lead.md` §40.4 (M2) (`L169–174`): **What may be claimed.** See §40.7 (`M2` column; `GATE-VALUE-01` stated vs strong slate, `C042`).
- `P7_lead.md` §40.5 (M3) (`L201–204`): **What may be claimed.** See §40.7 (`M3` column; carbon typed per §22, `carbon_verification_claim` = false).
- `P7_lead.md` §40.6 (M4) (`L224–227`): **What may be claimed.** See §40.7 (`M4` column; after-tax via FA; Southern aggregate descriptive, `PM-6`).

### D-27 — `P3A §14.8` post-table prose repeating `KILL-GROW-LIFT` / `KILL-GROW-COST` mechanics from `§14.3–14.4` and old `ESS` history (`−806` B)

- **Kind:** Table-restatement prose | **Sites:** 2 | **Bytes:** `1,204` → `398` B (**`−806` B net**)
- **Single home:** P3A §14.3 `ADR-GROW-09/11`, §14.4 cost, and §14.8 table (`P3A.md:845–857`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3A.md` §14.8 | `L872–875` | 383 → 94 (**−289 B**) | 4-line pre-R1 history of the retired `ESS/N ≤ 0.5` gate already explained in `ADR-GROW-09` (L468–473) |
| `P3A.md` §14.8 | `L904–913` | 821 → 304 (**−517 B**) | 10 lines restating surrogate validity ceilings from ADR-GROW-11 and `22.4 core-h` / `2× physics` from table row L850 & P4 §27.14 |

**Proposed one-line citations:**
- `P3A.md` §14.8 (`L872–875`): - **GATE-GROW-SKILL-01 (ADJ X7 r1; replaces ESS/N per `ADR-GROW-09`).** Three required parts:
- `P3A.md` §14.8 (`L904–913`): - **KILL-GROW-LIFT (M0, after 2 `ORACLE-01` cycles):** fallback `FVS-SN-Surrogate@digest` (`GATE-GYM-SURR-01`), `M-FIA` primary (`ADR-GROW-11`). / - **KILL-GROW-COST (M1 `c_rec > 1 µs` or M2 `GATE-GYM-COST-01` overrun, P4 §27.14):** fallback diameter-class compression (`H-B2-C`) in confirmation worlds.

### D-28 — `PH Appendix H.1` and `P5B §33.6` pre-table prose blocks restating the tables immediately below them (`−769` B)

- **Kind:** Table-restatement prose | **Sites:** 2 | **Bytes:** `981` → `212` B (**`−769` B net**)
- **Single home:** PH Appendix H.1 table (`PH_appendixH_lead.md:11–27`) & P5B §33.6 table (`P5B.md:283–304`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `PH_appendixH_lead.md` App. H.1 | `L5–9` | 504 → 100 (**−404 B**) | 5-line intro prose directly above H.1 table restating ownership, generation, and checking shown in columns 3–4 |
| `P5B.md` §33.6 | `L278–281` | 477 → 112 (**−365 B**) | 4-line pre-table prose restating spine §S10 2xx/5xx block allocation & retired code redirects |

**Proposed one-line citations:**
- `PH_appendixH_lead.md` App. H.1 (`L5–9`): Vocabularies live in `registries/*.toml`, checked bidirectionally by `GATE-REG-01` (`ADR-SURF-01`).
- `P5B.md` §33.6 (`L278–281`): Data-lane sub-block `250–299` plus `553` (spine §S10; retired `551/552/554/263` mapped in `PART-REGISTERS`).

### D-29 — `P5B §33.8` M0 Week-1 mirror numbered list directly above the `MVC-0/1/2` table (also duplicates `ADR-DATA-04`) (`−765` B)

- **Kind:** Table-restatement prose | **Sites:** 1 | **Bytes:** `1,156` → `391` B (**`−765` B net**)
- **Single home:** P5B §33.8 `MVC-0/1/2` table (`P5B.md:368–372`) & `registries/m0_week1_mirror.toml` (App. E.2–E.6)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` §33.8 | `L351–364` | 1,156 → 391 (**−765 B**) | 14-line numbered list repeating 20 dataset vintages & erosion rationales directly above the MVC-0/1 table (and already in §33.1/ADR-DATA-04/App. E) |

**Proposed one-line citation:**
> The Week-1 set covers six at-risk groups listed in `registries/m0_week1_mirror.toml` (and tabulated in `MVC-0/1` below & App. E): (1) `FIADB` (`TX,LA,AL,MS,GA,OR,WA`) + `POP_EVAL`; (2) `EPA GHGRP Subpart AA`; (3) `Treesearch` PDFs, `USFS RDA` trials, `TreeMap 2023`; (4) `TPO` & pre-2025 `IDS` + extents; (5) `LF 2025` & `LCMS v2025-11`; (6) `TTPT`, `LDAF`, `WA DNR`, `BCTS`, `BC 2026 IAM`.

### D-30 — Sibling registries list (`registries/*.toml`) repeated across `PH Appendix H.1`, `P4 §29.4`, and `P5B §33.7` (`−757` B)

- **Kind:** Cross-part | **Sites:** 2 | **Bytes:** `1,152` → `395` B (**`−757` B net**)
- **Single home:** PH Appendix H.1 (`PH_appendixH_lead.md:11–27`, canonical 15-row registries table — spine §S8)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P4.md` §29.4 | `L1294–1301` | 856 → 196 (**−660 B**) | 8-line prose enumeration of 15+ sibling registries duplicating Appendix H.1 |
| `P5B.md` §33.7 | `L329–331` | 296 → 199 (**−97 B**) | Restates data-lane registry list already in Appendix H.1 |

**Proposed one-line citations:**
- `P4.md` §29.4 (`L1294–1301`): are always excluded). All sibling `registries/*.toml` files (plus `franken-stack.lock`, §30) and their owners are catalogued in **Appendix H.1**; CI regenerates every surface and fails on drift.
- `P5B.md` §33.7 (`L329–331`): Data-lane `registries/*.toml` contributions (`sources.toml`, `dialects.toml`, `resolvers.toml`, `m0_week1_mirror.toml`) are indexed in **Appendix H.1** (Appendix E is generated from `sources.toml`).

### D-31 — `P6 §35.1` & `§38.2` flanking prose restating the Five Claims and Risk Register tables directly above/below (`−753` B)

- **Kind:** Table-restatement prose | **Sites:** 2 | **Bytes:** `1,022` → `269` B (**`−753` B net**)
- **Single home:** P6 §35.1 table (`P6_lead.md:11–17`) & P6 §38.2 table (`P6_lead.md:156–173`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P6_lead.md` §35.1 | `L7,8,9,19,20,21` | 555 → 157 (**−398 B**) | 6 lines flanking table L11–17 repeating the claim-separation & permitted-wording rule already in the table header and column 5 |
| `P6_lead.md` §38.2 | `L149–154` | 467 → 112 (**−355 B**) | 6-line intro block immediately above Risk Register explaining each column name (`Trigger`, `Response`, `L/I`) visible in the table header |

**Proposed one-line citations:**
- `P6_lead.md` §35.1 (`L7,8,9,19,20,21`): Each gate names exactly one of the five claim types below; citing one as evidence for another, or claiming "the agent manages forests better", fails review.
- `P6_lead.md` §38.2 (`L149–154`): Standing risks tracked every milestone (`L/I` are lead DESIGN judgements; responses pre-commit §37 fallbacks):

### D-32 — `P2 §10.5` post-table prose restating `TTPT`, `80%→58%` coverage alarm, and `GA ~960 / deff=2 / 20–90` rows directly below the power table (`−729` B)

- **Kind:** Table-restatement prose | **Sites:** 1 | **Bytes:** `995` → `266` B (**`−729` B net**)
- **Single home:** P2 §10.5 Power Arithmetic table (`P2.md:630–642`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P2.md` §10.5 | `L644–652` | 995 → 266 (**−729 B**) | 9-line prose block immediately below table L630–642 repeating TTPT `n_eff`, `80% → 58%`, GA `960` plots, `deff = 2` unsupported, and `n_eff = 20–90` already in rows L635, L637, L641 |

**Proposed one-line citation:**
> Under the equicorrelated model `n_eff = periods × m/(1 + (m − 1)ρ)` (Appendix D.4); `GATE-LIVE-01` recomputes eligibility from measured `ρ̂` (so `TTPT`'s alarm needs `ρ ≤ 0.12`, `PM-6`; and FIA gates pool states rather than assume `deff = 2`, `C057/C066`).

### D-33 — `PlanCertificate → DecisionCard → PolicyArtifact → PlanOfRecord` digest chain repeated across `P3B §26.3`, `P3B §26.7`, `P3A §16.3`, and `P4 §27.4` (`−644` B)

- **Kind:** Cross-part | **Sites:** 3 | **Bytes:** `1,048` → `404` B (**`−644` B net**)
- **Single home:** P3B §26.3 (`P3B.md:981–992`, canonical digest chain)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P4.md` §27.4 | `L140–142` | 329 → 144 (**−185 B**) | Repeats the 4-object digest chain and authority disclaimer owned by P3B §26.3 |
| `P3A.md` §16.3 | `L1277–1281` | 486 → 191 (**−295 B**) | 5 lines restating the 4-object chain, authority disclaimer, and X3 §4 rationale from P3B §26.3 |
| `P3B.md` §26.7 | `L1057–1058` | 233 → 69 (**−164 B**) | Restates §26.3's chain 75 lines below |

**Proposed one-line citations:**
- `P4.md` §27.4 (`L140–142`): Digest chain: `PlanCertificate → DecisionCard → PolicyArtifact → PlanOfRecord` (P3B §26.3); receipts convey no authority (`INV-GYM-12`).
- `P3A.md` §16.3 (`L1277–1281`): - **ADR-SCHED-05: `PlanCertificate` receipts a `PolicyArtifact` digest** (feasibility, bounds, gap, omissions) inside P3B §26.3's digest chain; confers no authority (`INV-P3`, `ADJ X5 r2`).
- `P3B.md` §26.7 (`L1057–1058`): - **ADR-DEC-01 — One acyclic digest chain (§26.3; `ADJ X3 r6`).**

### D-34 — `P5B §33.10` post-table `PM-4` / `PM-6` hooks & `BET-DATA-1` MVC-0 dataset re-listing directly below `§33.10` gates/kills table (`−644` B)

- **Kind:** Table-restatement prose | **Sites:** 2 | **Bytes:** `996` → `352` B (**`−644` B net**)
- **Single home:** P6 §38.1 (`PM-4`, `PM-6`) & P5B §33.8 (`MVC-0` list)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P5B.md` §33.10 | `L421–424` | 391 → 176 (**−215 B**) | Re-lists 10 MVC-0 datasets already tabulated in §33.8 & `GATE-DATA-03` row L414 right above |
| `P5B.md` §33.10 | `L429–434` | 605 → 176 (**−429 B**) | 6-line restatement of `PM-4` and `PM-6` signals and mitigations owned by P6 §38.1:137, 139 |

**Proposed one-line citations:**
- `P5B.md` §33.10 (`L421–424`): - `BET-DATA-1` (M1): `MVC-0` (§33.8) grounds `Analog-SabinePine-01` with 0 `T4` taint and passes `GATE-DATA-01..03` (*Falsifier:* `KILL-DATA-01` or `GATE-DATA-01/03` fail).
- `P5B.md` §33.10 (`L429–434`): - **Pre-mortem hooks:** `PM-4` (erosion/paywall/2276 → `GATE-DATA-01/02`) and `PM-6` (Southern clock → `262`, `P2 226`, FIA + auction lanes); definitions in **P6 §38.1**.

### D-35 — `P3C §21.1` 8-row hazard public-data table duplicating `P5B Appendix E.2–E.5` (`−634` B)

- **Kind:** Cross-part | **Sites:** 1 | **Bytes:** `869` → `235` B (**`−634` B net**)
- **Single home:** P5B Appendix E.2–E.5 (`P5B.md:504–675`, canonical public-data source catalog)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3C.md` §21.1 | `L25–34` | 869 → 235 (**−634 B**) | 8-row source table repeating coverage, years, licences, and caveats already tabulated in P5B Appendix E.2–E.5 |

**Proposed one-line citation:**
> **Public hazard sources (vintages, licences, and caveats owned by P5B Appendix E.2–E.5):** `MTBS`, `LCMS v2025-11`, `CanLaD v1.1`, `IDS` (+ survey extent), `HURDAT2`, `Storm Events`, `WRC FSim` (`CC BY 4.0`), and `LANDFIRE LF 2025`.

### D-36 — `GATE-FCST-03` (`i=1: n_req ≈ 370`, `290/yr`, `435` by M18, `BCTS + WA DNR`) repeated across `P2 §10.9`, `P3B §19.13`, and `P7 §40.5` (`−627` B)

- **Kind:** Cross-part | **Sites:** 2 | **Bytes:** `937` → `310` B (**`−627` B net**)
- **Single home:** P2 §10.9 (`P2.md:762–777`, forecast registry owns `GATE-FCST-03` & α-spending schedule)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P7_lead.md` §40.5 (M3) | `L185–189` | 496 → 170 (**−326 B**) | 5 lines repeating `n_req ≈ 370`, `435` by M18, and `≈ 450 at i = 2` from P2 §10.9:762–770 |
| `P3B.md` §19.13 | `L723–726` | 441 → 140 (**−301 B**) | 4 lines repeating `≈ 325` anytime-valid vs `155` fixed-n threshold (note: omits α_1 inflation to ≈ 370!) from P2 §10.9 |

**Proposed one-line citations:**
- `P7_lead.md` §40.5 (M3) (`L185–189`): - `GATE-FCST-03` (P2 §10.9; `i = 1` auction lane fits M3; higher-`i` fallback per `planning/repro/fcst03_alpha_spending.py`; resolution count re-checked at M4, §40.6).
- `P3B.md` §19.13 (`L723–726`): - **GATE-MKT-02 (M3).** Market-side bid-registration check feeding `GATE-FCST-03` (P2 §10.9 owns the anytime-valid `n_req` and e-process).

### D-37 — M2 crate-unlock list & 2-wave WIP-alarm rationale duplicated between `P5A §31.4` and `P7 §40.4` (`−600` B)

- **Kind:** Cross-part | **Sites:** 2 | **Bytes:** `1,073` → `473` B (**`−600` B net**)
- **Single home:** P5A §31.4 (`P5A.md:363–387`, canonical Crate Atlas & WIP-alarm wave rule)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P7_lead.md` §40.4 (M2) | `L134–140` | 713 → 277 (**−436 B**) | 7-line M2 unlock explanation repeating crate list, parent modules, and alarm-of-8 rationale already in P5A §31.4:379, 384–386 |
| `P5A.md` §31.4 | `L384–387` | 360 → 196 (**−164 B**) | Post-table `Counts:` prose re-counting atlas rows directly above (L365–382) |

**Proposed one-line citations:**
- `P7_lead.md` §40.4 (M2) (`L134–140`): **Crate unlocks at M1 close (P5A §31.4; two waves under `GATE-SCOPE-01` alarm of 8):** Wave 1 (M1 close): `schedule, mill, hazard, obligations, authd, effects, authz`; Wave 2 (by month 9): `field, mcp` and the mechanical module splits `cards, belief, woodflow, value, score`.
- `P5A.md` §31.4 (`L384–387`): M0–M1 uses 11 of 12 main slots (`OPEN-SCOPE-1`), ingest 2; M2 unlocks split into 2 waves (`P7 §40.4`); lifts land in `fforest-core::lift`, `fforest-verify::monitors::eproc`, and `fforest-geo`.

### D-38 — `P3A §13.4` post-struct `Persisted` & `Areas` bullets restating struct comments & `INV-LB-1/2` (`−588` B)

- **Kind:** Table-restatement prose | **Sites:** 1 | **Bytes:** `873` → `285` B (**`−588` B net**)
- **Single home:** P3A §13.4 structs (`P3A.md:94–141`) & §13.5 (`INV-LB-1`, `INV-LB-2`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P3A.md` §13.4 | `L143–151` | 873 → 285 (**−588 B**) | 9-line prose directly below struct block re-listing table names, downstream consumers (already in §13.1), and `INV-LB-2` (already in §13.5) |

**Proposed one-line citation:**
> - **Persisted (`FMT-LB-1`):** all tables above under one CAS `LandbaseId` (little-endian sorted fixed-width rows, BLAKE3 root); `fforest_landbase::load(id)` checks root digest and `INV-LB-1`. `area_gis` (`Derived`) and `area_legal` (`Assertion`/`Elicited`) stay separate (`INV-LB-2`).

### D-39 — `P4 §29.6` post-JSON prose restating `epistemic.provenance`, constant-false `flags`, exit codes, and `x-fforest-untrusted` directly below the JSON envelope (`−570` B)

- **Kind:** Table-restatement prose | **Sites:** 1 | **Bytes:** `1,002` → `432` B (**`−570` B net**)
- **Single home:** P4 §29.6 JSON schema (`P4.md:1319–1339`), P2 §11.4–11.5 (flags/exits), P5B §33.7 (provenance), P4 §28.12 (`INV-AUTH-8`)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P4.md` §29.6 | `L1345–1355` | 1,002 → 432 (**−570 B**) | 11-line prose block directly beneath JSON block L1323–1343 re-listing every provenance field, flags rule, Claim-in-data rule, exit-code rule, and untrusted-text rule |

**Proposed one-line citation:**
> Field semantics live in their owning sections: `epistemic`, setter-free constant-false `flags`, `G-NOCLAIM-1` (`OPEN-ENV-1`), and spine §S10 exit codes (never `1`; `Indeterminate` is `0/4`, `9` only after adapter test) in **P2 §11.4–11.5**; `provenance` in **P5B §33.7**; `x-fforest-untrusted` in **§28.12 (`INV-AUTH-8`)**; `effect_state` authenticated by `fforest-effects` and human signatures in `receipts` (`ADR-SURF-03`).

### D-40 — Wedge `Analog-SabinePine-01` & M1–M4 milestone ladder repeated across `P01 §5.2`, `P5B §33.1`, and `P7 §40.2–40.6` (`−563` B)

- **Kind:** Cross-part | **Sites:** 2 | **Bytes:** `923` → `360` B (**`−563` B net**)
- **Single home:** P01 §5.2 (`ADR-WEDGE-01`, wedge definition) & P7 §40 (`M0–M4` milestones)

| Part & Section | Lines | Orig → Repl (Saved) | Duplicated Content & Proposed Reduction |
|---|---|---:|---|
| `P01_lead.md` §5.2 | `L318–321` | 396 → 136 (**−260 B**) | 4-line milestone ladder duplicating P7 §40.3–40.6 Purpose blocks |
| `P5B.md` §33.1 | `L16–20` | 527 → 224 (**−303 B**) | 5-line bullet re-listing TreeMap 2023, SSURGO, LF 2025, LCMS, 3DEP, BC VRI/RESULTS, and analog mills already in §5.2, §33.8, and App. E |

**Proposed one-line citations:**
- `P01_lead.md` §5.2 (`L318–321`): - **Ladder:** M1 (wedge), M2 (FS-1), M3 (FS-2 + carbon), M4 (FS-3 + FA) — full deliverables and exit criteria in **Part VII (§40)**.
- `P5B.md` §33.1 (`L16–20`): 1. **World seeding (`SEED`).** Grounds `Analog-SabinePine-01`, FS-1, and FS-2 (§5.1–5.2) from pinned `MVC-0/1` spatial/mill layers (§33.8, App. E) without exposing coordinates, PII, or real-entity identities (`H-B1-F`).

---

## 6. Table-Adjacent Prose Restatements (Dedicated Index)

The prompt specifically requested listing **prose that restates a table directly above or below it**. Ten such clusters rank inside the Top 40 (`7,663` B net saved, included in the totals above without double-counting):

| Cluster | Part & Section | Prose Lines | Adjacent Table / Schema Restated | Net Saved (B) |
|---|---|---|---|---:|
| **D-20** | `P5B.md` §33.5 | `L236–254, 260–261` | `G-DATA-*` guards table (`L263–278`) & `FFOREST-REF-251..266` table (`L282–302`) directly below | **1,164** |
| **D-26** | `P7_lead.md` §40.2–40.6 | `L74–75, 121–125, 169–174, 201–204, 224–227` | `§40.7` Claim ceiling by milestone matrix (`L229–241`) directly below | **875** |
| **D-27** | `P3A.md` §14.8 | `L872–875, 904–913` | `§14.8` Growth kill/fallback table & `GEN:KILLS` directly above/below | **806** |
| **D-28** | `PH_appendixH_lead.md` App. H.1 & `P5B.md` §33.6 | `PH L5–9`; `P5B L324–327` | H.1 sibling-registries table (`L11–26`) & §33.6 `FFOREST-REF-251..266` table directly below | **769** |
| **D-29** | `P5B.md` §33.8 | `L355–366` | `§33.8` MVC-0/1/2 table (`L368–372`) directly below | **765** |
| **D-31** | `P6_lead.md` §35.1 & §38.2 | `L7–9, 19–21`; `L149–154` | Five Claims table (`L11–17`) & Risk Register table (`L156–173`) directly between/below | **753** |
| **D-32** | `P2.md` §10.5 | `L646–653` | `§10.4` Resolution-lane power & MDE table (`L617–631`) directly above | **729** |
| **D-34** | `P5B.md` §33.10 | `L421–424, 429–434` | `§33.10` `GATE-DATA-*`/`KILL-DATA-*` table directly above & `P6 §38.1` `PM-4/6` | **644** |
| **D-38** | `P3A.md` §13.4 | `L143–151` | `Landbase` Rust struct field comments (`L106–140`) & `INV-LB-2` directly above | **588** |
| **D-39** | `P4.md` §29.6 | `L1345–1355` | `FMT-ENV-1` JSON envelope schema (`L1317–1343`) directly above | **570** |
| **Subtotal (already in Top 40)** | | | **10 clusters** | **7,663** |

**Smaller below-cutoff table-restatement prose (not included in Top 40 totals, ~`1,300` B additional):** `P5B.md` App. F.1 (`L710–715`, prose summarizing the `OPEN-SUB-RIDER` / sibling-crate licence table directly below); `P2.md` §10.9 (`L797–803`, bullets re-quoting `0.770/0.146`, `0.962/0.035`, `0.998/0.004` cells directly below the `GATE-CAL-01` table `L788–795`); and `P2.md` §7.4 (`L123–128`, bullets repeating `Contract`/`Counterfactual` rows directly below the `Measurand families` table `L117–121`).

---

## 7. Live Stale-Value Drift Exposed by Duplication

Deduplicating the clusters above also eliminates **7 verified live contradictions** where a secondary copy was not updated when the canonical home changed during R1 / MOR adjudication:

1. **`P3A.md` §14.1 (`L377`) — rejected claim `C052` still stated as fact:** Says *"Plots measured in year R resolve after R + 19–26 months"*, whereas `P2 §10.3` (`L572–574`), `P5B §33.9`, and `App. C.2` explicitly reject `C052` (FIA states re-publish annually on staggered panel clocks, `6.8–14.4 mo` post-field-year).
2. **`P3B.md` §19.1 (`L545`, `L547`) — superseded BCTS & random-walk figures (`D-02`):** `L545` still cites pre-audit `BCTS ≤ 13m m³/yr → ≈ 445–1,630 sales/yr` (audited `C062` in `P2 §10.4` & `P5B §33.9`: `4.62 M m³`, `≈ 290` resolutions/yr); `L547` still says `≤ 0 under a random walk` (audited `C037`: `+0.05%..+1.04%`).
3. **`P3B.md` §26.1 (`L964`) — pre-audit robust headroom:** Still quotes `$10.6/ac/yr` (`17.6%`) instead of audited `C040` (`$8.6/ac/yr`, `14.3%`) in `P01 §1.4` and `P6 §38.2 RISK-02`.
4. **`P3B.md` §19.13 (`L715`, `L725`, `PART-REGISTERS L1291`) — pre-α-spending `GATE-FCST-03` threshold (`D-36`):** Quotes `n_req ≈ 325` instead of `i = 1` α-spending-adjusted `n_req ≈ 370` in `P2 §10.9` (`L764`) and `P7 §40.5` (`L186`).
5. **`P2.md` §10.4 (`L621`) — pre-audit GA FIA GRM shift (`D-02`):** Still cites `0.5% at k = 10` for Georgia's 53 delayed locations, whereas audited `C054` in `P5B §33.9` establishes effective `k ≈ 5` (`5%` shift → `1.0%`).
6. **`P3B.md` §26.14 (`L1192`) — stale OPEN ID:** Still cites `OPEN-B7-1`, which was renamed to `OPEN-AUTH-1`.
7. **`P4.md` §27.4 (`L146`) vs §28.6 (`L919`) — colliding Rust enum name:** Both sections declare `pub enum Tier` with incompatible variants (`Stand | Ownership | Company` vs `T0Observe .. T4Delegate`); rename one (e.g., `ScopeTier` vs `AuthorityTier`).
