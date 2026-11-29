# R2 integration: P3A (§13 Landbase, §14 growth and inventory, §15 regimes, §16 scheduling)

Inputs:
- binding: `PLAN_SPINE.md`, `R2_RULES.md`, `R2_rulings.md`;
- review: `R2_cc3_P3A_P3C.md` (every P3A hunk);
- notes: INTEGRATION_NOTES items 32 and 34; VALIDATION_PROBE_R1 (P3A finding 6); DEDUP_AUDIT_R1 (D-01, D-11, D-12,
  D-14, D-15, D-18, D-27, D-33, D-38); ERGO-06 and ERGO-11; XREF_REPORT_R1b (P3A had 0 findings);
- coordinator items: P2 §9.4's coverage atoms (from `R2_P2_integration.md`), and P3C's two notes plus RV-19 (from
  `R2_P3C_integration.md`).

Files touched:
- `planning/plan_parts/P3A.md`;
- `planning/repro/p3a_r2_integration.py` (new);
- this report.

Nothing else was edited.

I located every hunk by its text, because the review's line numbers predate this round. I re-derived every number
in the new repro script and measured bytes with `wc -c`.

## 1. Result

| Measure | Value |
|---|---|
| P3A bytes | 151,521 → **151,471 (−50 B)**, net-neutral as required |
| `gen_registers.py --out /dev/null` | problems=0 (19 parts, 1,195 ids) |
| `assemble_plan.py --check` | problems=0 |
| `check_xrefs.py` on the assembled plan | P3A: 0 findings, unchanged from 0. The other parts' counts were moving under concurrent edits. |
| Prose lines over 118 columns | 0. The old line 694 (140 columns) is gone. |
| `python3 -I planning/repro/p3a_r2_integration.py` | "all P3A round-2 values reproduce" (60 checks plus asserts) |

Where the bytes went (approximate):

| Change | Bytes |
|---|---|
| Four verdict tables (5,717 B) replaced by pointer lines | ≈ −5.2 KB |
| Dedup clusters | ≈ −4 KB |
| Preface and R1 anchors | ≈ −1.4 KB |
| Compression of restatements inside P3A | ≈ −3 KB |
| New *Rejected* lines on 31 ADRs | ≈ +3 KB |
| VOI engine, REF-714/715 and GATE-GROW-VOI-01 | ≈ +3 KB |
| New types | ≈ +1.3 KB |
| Coverage atoms | ≈ +0.7 KB |
| RV-07 | ≈ +0.6 KB |
| Stumpage table | ≈ +0.6 KB |
| Hargreaves and Ra formula | ≈ +0.45 KB |
| Safe dual bound | ≈ +0.35 KB |

## 2. Dispositions: review changes (cc_3)

| ID | Disposition | What landed, and why |
|---|---|---|
| RV-01 VOI engine | **Agreed somewhat** | **Landed in §14.7:** `VoiEstimate` and `VoiVerdict`, the reweighting loop, n = 256 → 4,096 over five looks, the Bonferroni stop at 2.576·SE and REF-714, all as proposed. **Added:** <br>• The W × A value matrix is computed once.<br>• Cost is acquisition plus delay (the card's PV loss over the lead time).<br>• Philox key (card digest, measurement, i).<br>• The ESS rule is waived for an exact error model.<br>• A measurement that can never flip a* gives EVSI = 0 and `DoNotBuy`.<br>• REF-715 for INV-GROW-15, which had no code.<br>• GATE-GROW-VOI-01 (M2), so the engine has a done_when.<br>**Not taken:** "runs on the lifted fs-voi". P5A L-07 lifts only the Gaussian-menu knowledge gradient (`inventory::kg`), so the loop is the engine and KG is its large-W limit, not its implementation. The gate's known answer is the exact EVSI of the same W-point prior, because a 64-point prior's discretisation error does not shrink with n. **Flags** are now `--card <id> --measurement <id> --stands <ids>` plus §29 async job flags. That is a flag change, not a verb rename. |
| RV-02 joint χ²_k region | Agreed wholeheartedly | Re-derived: 0.994 / 0.099 / 0.006. The per-coefficient rule gives 0.725 at k = 2, 0.0034 at k = 5 and 5.3e-7 at k = 8. The register row was updated. |
| RV-03 elicitation | Agreed wholeheartedly, extended | **Landed:** ADR-REG-04, REF-143's fix, both "May" bullets and the §15.7 example. **Added:** a typed `ElicitationRecord` (FMT-ELICIT-1, §15.4) with `Principal::Human` (P2 §12.4), since P4 §29.4 points at "a registered elicitation protocol (§15)". **Not done:** no new `registries/*.toml` path is cited; see the lead item in §5. |
| RV-05 stumpage table | Agreed wholeheartedly | **Exact values:**<br>• KA-1a: 333.533625 / −366.466375.<br>• KA-1b: 436.852297 / −263.147703.<br>• T* = 28 in both variants, with margins 1.6613 and 2.8596.<br>• Thinned T = 26: 423.745; T = 30: 425.066.<br>• The b = 120, c = 3 table moves the thinned T* to 27 by 0.0671.<br>**Citations:** ADR-REG-06 and GATE-REG-KA-01 now cite §15.1 (D-15). |
| RV-06 (P3A side) | Agreed wholeheartedly | The OPEN-GROW-10 tax-depletion split now cites "KA-ACCT-2, §25.7", per P3C's note. |
| RV-07 (§14 side) | Agreed wholeheartedly | ADR-GROW-10 carries RV-07's text: measured attributes only, NSVB `[verify the FIADB release]`, edition pin, and 258 for cross-edition joins. The NULL-01 null is recomputed with NVEL R8. P3C now cites only the §22 side. |
| RV-08 KILL-GROW-COST | Agreed wholeheartedly | **Re-derived:** the M1 trigger is 300 ns (299.7 ns at the 22.4 core-h cap); 1 µs gives 61.6 core-h. **Value added:** t_table = 4.68 s (3.74 s with 195 physics cells). **Removed:** P4 §27.14's table and the slice paragraph (D-12). The slice arithmetic stays only in COST-01a's row. |
| RV-11 SDImax fallback | Agreed wholeheartedly | Added to the maximum-density row, using Reineke's Σ tpa·(d/10)^1.605. |
| RV-13 `PLOT.ECOSUBCD` | Agreed wholeheartedly | OPEN-LB-6, marked [U: verify in the FIADB User Guide]. |
| RV-14 verdict tables | Agreed wholeheartedly | §13.2, §14.2, §15.2 and §16.2 are now one-line pointers to Appendix A.2. I checked that A.2 holds H-B1-D…F, H-B2-A…F and H-B4-A…E. A.2 does not hold IW-13, so IW-13 is named in ADR-LB-02. All 31 ADRs now carry both *Why* and *Rejected*, which I checked with a script. |
| RV-15 Hargreaves | Agreed wholeheartedly, extended | The FAO-56 eq. 21 Ra formula is stated as well, because R2 §1 forbids leaving an algorithm as an outside citation. **Sanity checks:** 4.996 mm/d at Ra = 15; Ra ≈ 16.6 mm/d at 31°N in mid-July. Daymet's 365-day years are marked [verify]. |
| RV-17 variance share | Agreed wholeheartedly | Relative SD 0.00154; variance share 0.00095. |
| RV-20 survival sentence | Agreed wholeheartedly | It now states (1 − p_1)⁵ = 1 − p_5 at constant covariates and links the difference to ORACLE-01's annual-law check. |
| RV-19 (P3C) | Agreed wholeheartedly | ADR-GROW-08 stays the identity's single statement, and its *Why* now says so. |
| RV-04, 09, 10, 12, 16, 18 | Not P3A's | No P3A text changed. RV-12's 20 t versus 30 t thin is P3C's to cite against §15.1. |

## 3. Dispositions: other inputs

| Input | Disposition | What landed, and why |
|---|---|---|
| Item 32/34: GATE-SCHED-CHECK-01 → M2 | Agreed wholeheartedly | Gate and register row moved. The 60 planted violations now return 148. BET-SCHED-1 also moved to M2, because BD-361 depends on BD-360 at M2. |
| Item 32/34: geometry grace | Agreed wholeheartedly | GATE-GEO-01…03 and GATE-LB-04 read "M1, grace to month 9" in the table and the register. A grace line cites §40.3. |
| Item 32/34: KA-1a 333.53, KILL-GROW-COST, chain | Agreed wholeheartedly | ADR-SCHED-05 reads PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord and cites P3B §26.3 / ADR-DEC-01 (D-33). |
| Coordinator: coverage atoms | Agreed wholeheartedly | **Type:** `CoverageAtom { cell, idx, units, area_cm2 }` in §13.4.<br>**Definition:** the §13.4 "Coverage atoms" bullet. An atom is a maximal region with one set of units, at most one per layer, and an empty set means no-data.<br>**Rounding:** exact shoelace area in rationals, floored to cm², with the remainder handed out by largest fractional part, ties to the lower `idx`. The cell sums to exactly 9,000,000 cm².<br>**Invariant:** INV-LB-1 is restated over the atoms. Pipeline step 5 and GATE-GEO-01's tolerance (per atom) follow.<br>**Repro:** a three-way tie on a worked cell. |
| Coordinator: P3C's two notes | Agreed wholeheartedly | See RV-06 and RV-07 above. |
| Dedup clusters | Agreed wholeheartedly | P3A owns D-11, D-15, D-27 and D-38 and keeps that content once:<br>• D-11: the §14.1 memory DERIVATION and a compact FVS FACT. ADR-GROW-11's site-inputs bullet and the §14.1 module row now cite.<br>• D-27: KILL-GROW-LIFT and KILL-GROW-COST are trimmed, and the SKILL-01 history has moved into ADR-GROW-09.<br>• D-38: the §13.4 bullets are merged.<br>P3A is secondary in D-12, D-14, D-18 and D-33, and each now cites the owner:<br>• D-12: P4 §27.14.<br>• D-14: P2 §12.4. The per-ISA condition is kept.<br>• D-18: INV-LB-4 and the §13.6 and §14.6 post-table prose.<br>• D-33: P3B §26.3.<br>D-01 is the verdict tables (RV-14). D-21 is P3A-homed, so nothing changed. |
| ERGO-06 | Agreed wholeheartedly | **Examples:** `landbase amend <id>` in §13.6 (135, 136, 138), §13.7 and §16.7.<br>**requires_input hints** where the receiving agent cannot act:<br>• 131 → §33 source admission;<br>• 136 → owner cut records;<br>• 146 → §23 owner;<br>• 143, 700, 701, 710 and 714 → growth maintainer. |
| ERGO-11 | Agreed wholeheartedly | "plus §29 async job flags" (P3B's form) is added to `landbase compile`, `growth skill test`, `inventory voi` and `schedule propose`. The contract itself is P4's. |
| ERGO-08 | Not applied | As instructed. The lead applies `R2_VERB_MAP.tsv` later. |
| R2 §1–§2 sweep | Agreed wholeheartedly | **Outside-document algorithms:** ADR-SCHED-03's `fmine-lp` citation is replaced by the bound itself, U = bᵀy + Σ u_j·max(0, c_j − a_jᵀy), valid for any sign-correct y. The repro shows a wrong dual loosening U but never invalidating it. Hargreaves and Ra are stated.<br>**Types now defined** with fields: `EvidenceCut`, `ValidityReport`, `FlipQuantity`, `FlipThreshold`, `LegalityReceipt` and `RowCheckReceipt`.<br>**Types now cited:** `TerminalSpec` → P3B's `ContinuationSpec /* §20 */`; `CarryFlag` → `CarryTerm`; `CashflowLineRef` cites §20. A §13.4 comment states that the shared types are P2's and gives the `*Id`/`*Ref` convention.<br>**Codes added:** 715; LEGAL-01's families map to 140–144; BET-GROW-4 cites 704.<br>**done_whens with outcomes:** COST-01a (3) t_table ≤ 4.68 s and (4) ≤ 32 B; SBC-01 uses 13 bins of 5 ranks, with PASS if no quantity rejects.<br>**Default set:** INV-LB-3's fragmented-unit bound is 50 (a square is 16). |
| Review history | Agreed wholeheartedly | About 37 "R1 R-xx" and ruling anchors were removed. The preface is now one line. The register comments no longer cite R1. |

**Corrections found while re-deriving:**
- ADR-GROW-03 gave "152 GiB" for FS-3 at R_s = 8. That is 32 B rounded down (152.6). It now reads 129 GiB at the 27 B design, matching §14.1 (129, and 153 at 32 B).
- HOLDOUT-01's "FIA lag 6.8–14.4 months" was Georgia's range alone. It now cites P2 §10.4's per-state lags.
- The unsupported "R + 19–26 months" sentence (C052) is replaced by the same citation.

## 4. Items for other parts (not edited)

**P2**
- Define the shared types with fields: `ClaimRef`, `Interval`, `Ratio`, `Digest32`, `EvidenceClass`, `SeasonMask`, `PhiloxKey` and `FlipMargin`. `FlipMargin` is used in P2, P3A, P3C and P4, and P2 §7.4 points outside the plan. P3A §13.4 now names P2 §8 as their home.
- §9.4's citation target is P3A §13.4 ("Coverage atoms" bullet; the `CoverageAtom` struct) together with INV-LB-1.

**P3B**
- §26.4 and §26.11 call `VoiEstimate`. The stop is |net| ≥ 2.576·SE over five looks, not 2·SE.
- Use `--measurement <id>`, the same as `inventory voi`. P3B now says `<key>`.
- KA-6 should run on the realization set's prior.
- §20's KA restatements should cite §15.1.
- P3A now cites `ContinuationSpec` and `CarryTerm`, so keep those names stable.

**P4**
- §27.14 is the only home of the request table P3A removed. Confirm any 300 ns restatement.
- KA-1a (P4:392) should cite §15.1's stumpage table for T* = 28.
- §29.4 should list the elicitation-protocol registry and FMT-ELICIT-1.
- Land the ERGO-11 job contract that "§29 async job flags" refers to.

**P5A**
- L-07's `inventory::kg` is GATE-GROW-VOI-01's large-W limit, not VOI's implementation. Add this note to the row.

**P5B**
- 258 now also covers an NSVB volume-biomass edition mismatch (ADR-GROW-10). Confirm its scope; P3C asks the same.

**Lead**
- Add an App. H.1 row for the elicitation-protocol registry file. P3A deliberately cites no path.
- `planning/repro/p3a_r2_arith.py` predates this integration and is not modified. `p3a_r2_integration.py` supersedes it, so retire or link the old script.
- Apply the verb map later.
- The P3A preface no longer records INTEGRATION item 11 (the §S9 crate-home additions accepted by the lead). INTEGRATION_NOTES still does.

## 5. Items for beads (not edited)

- **BD-361:** BET-SCHED-1 and GATE-SCHED-CHECK-01 are at M2. Planted violations assert 148.
- **BD-221:** the VOI flags `--card --measurement --stands`, `VoiEstimate`, 714, 715 and GATE-GROW-VOI-01. The done_when is P(≥ 97/100 | 0.99) = 0.982.
- **BD-185:** cite §15.1's stumpage table and the margins $1.66 and $2.86/ac. LEGAL-01 asserts codes 140–144.
- **GEO beads:** GATE-GEO-01…03 and GATE-LB-04 have the month-9 grace. GEO-01's tolerance is per coverage atom.
- **Growth beads:**
  - COST-01a: KILL at 300 ns, t_table ≤ 4.68 s, ≤ 32 B per record.
  - RECOVER-01: the joint χ²_k region.
  - Hargreaves and Ra fixture.
- **M0 week 1, growth maintainer:**
  - Check that FIADB fills `SDIMAX_RMRS` for the Gulf South states.
  - Check `PLOT.ECOSUBCD` in the FIADB User Guide.
  - Check the NSVB release note.
