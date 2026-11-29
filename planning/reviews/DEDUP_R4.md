# Cross-part de-duplication, round 4 (`DEDUP_R4`)

- **Analyst:** round-4 de-duplication pass (analysis only). No plan part, bead file or tool was edited; no file was
  deleted. Scratch, scripts and machine-readable findings are in `$BUILD_SSD/tmp/r4dedup/`
  (`findings/*.jsonl`, `scripts/`).
- **Baseline:** `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/r4dedup/plan.md` on
  2026-11-28 (final run): prose (plan without §42) **11,748 lines, 1,053,137 B**; caps 11,000 lines and 1,000,000 B;
  problems=0 (1,052,988 B at the start of this pass; the +149 B came from concurrent edits during it: new exit-gate rows in
  P7 §40.2/§40.4 and the bead refresh that regenerates §41's tables). Every quoted text was re-checked against the
  part files after those edits. `check_xrefs.py` on the baseline: xref problems=0.
- **Rule order** (R3_RULES §1): correctness, self-containment, justification, size. Only duplication, review history
  and restated tables were cut. No ADR *Why*, rejection line, algorithm, type definition, threshold, known-answer
  value or done_when outcome loses its only copy; canonical homes follow R2_RULES §3, spine §S8 and each id's
  registered § in the PART-REGISTERS blocks.

## 0. Method and what the scripts found

All scripts are `python3 -I`, standard library only, under `$BUILD_SSD/tmp/r4dedup/scripts/`.

1. **Units.** `units.py` splits every part (preface and PART-REGISTERS dropped, as the assembler does) into
   3,491 units: 1,589 table rows, 1,487 bullets, 376 paragraphs, 39 code blocks, each with part, raw-file line
   and owning § / subsection.
2. **Verbatim near-duplicates.** `neardup.py` (5-gram shingles, Jaccard ≥ 0.25 or containment ≥ 0.5),
   `sentdup.py` (shared 4- and 6-grams per unit pair) and `tfidf.py` (rare-term cosine ≥ 0.45). Rounds 1–3 already
   removed almost all verbatim copies: 9 unit pairs pass the shingle test, 6 of them the repeated App. E table header
   (needed per table). The remaining duplication is paraphrase, so every finding below was found by reading the
   part against its canonical sites, with the script pairs as leads.
3. **Types.** `types.py` / `types2.py` look for `struct`/`enum`/`trait`/`type` and inline `Name { field: … }`
   definitions in more than one section. None is defined twice. Aside, not a finding: two different enums share
   the name `Disposition` (P2 §10.6, investigation outcome; P4 §27.4, confirmation-request outcome); a rename of one
   would remove the ambiguity.
4. **Fixtures and numbers.** `numbers.py` lists distinctive numbers in two or more §s (181 tokens); the
   cross-part fixtures (KA-1a/1b LEV values, the §27.20 power register's SD/gap/n, the D.6 binomial values, the
   §10 power numbers) were checked against their owners.
5. **History.** `history.py` plus targeted greps for review residue. `R1`–`R6` followed by `:` or `§` are
   research-file citations (`planning/research/R*.md`), and E###/C###/H-B/X#/IW ids are evidence anchors (§0.2);
   neither is history. Real review residue in body prose is small after R1–R3.
6. **Verification.** `fx.py` refuses a finding whose current text is not verbatim and unique in its part file, or
   that overlaps another. `verify.py` copies the parts to scratch, applies every replacement, re-assembles with
   `assemble_plan.py`'s own code and re-runs `check_xrefs.py`. `lossguard.py` lists any distinctive token (number,
   id, backticked identifier, type name) that a cut removes from the whole simulated plan. `report.py` renders this
   file and parses it back, checking every quoted current text against its part file.

- **Verification** (scripts, final run). 231 of 231 quoted current texts in §5 occur verbatim and exactly once in
  their part files. The check parses this file back and compares each fenced block with the part file. 0 findings
  overlap. Applying all 231 findings to scratch copies and re-assembling gives problems=0 and `check_xrefs.py`
  problems=0, the same as the baseline. `lossguard.py` lists 9 findings that remove a token from the whole plan; each
  was reviewed. They are a superseded legacy gate name, a reworded flag list, a version string kept unquoted in App.
  E, a rate limit kept in App. E, derivable values (α₅ = 0.00167 from α/[i(i+1)]), and command or path forms that
  survive line-wrapped or abbreviated. None is a *Why*, algorithm, type or outcome. During verification two findings
  were dropped and six amended (marked "Lead amendment"), because their first form raised xref problems from 0 to 9 or
  dropped a lone anchor.

## 1. Summary by part

Bytes are UTF-8 bytes of prose saved if every finding in the part is applied (current minus replacement). Lines are
newlines saved. Body is the part as the assembler emits it (preface and PART-REGISTERS block dropped).

| Part | Scope | Body (B) | Findings | Duplicate | History | Restatement | Recoverable (B) | % of body | Lines |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| P01_lead | Part 0, Part I (§0–§6) | 38,512 | 6 | 4 | 0 | 2 | 327 | 0.8% | 2 |
| P2 | Part II (§7–§12) | 119,498 | 19 | 10 | 4 | 5 | 1,417 | 1.2% | 12 |
| P3A | §13–§16 | 153,270 | 27 | 4 | 7 | 16 | 2,157 | 1.4% | 21 |
| P3B | §17–§20, §26 | 123,899 | 29 | 3 | 15 | 11 | 1,461 | 1.2% | 13 |
| P3C | §21–§25 | 112,912 | 26 | 5 | 15 | 6 | 1,178 | 1.0% | 10 |
| P4 | Part IV (§27–§29) | 137,088 | 42 | 3 | 26 | 13 | 3,005 | 2.2% | 21 |
| P5A | §30–§32, §34 | 80,438 | 7 | 3 | 3 | 1 | 272 | 0.3% | 1 |
| P5B | §33, App. E–F | 100,110 | 38 | 27 | 1 | 10 | 5,454 | 5.4% | 36 |
| P6_lead | Part VI (§35–§39) | 20,671 | 8 | 5 | 0 | 3 | 2,429 | 11.8% | 10 |
| P7_lead | §40–§41 | 20,570 | 8 | 3 | 1 | 4 | 1,231 | 6.0% | 17 |
| PA_appendixA_lead | App. A | 9,160 | 0 | 0 | 0 | 0 | 0 | 0.0% | 0 |
| PB_appendixB_lead | App. B | 6,491 | 0 | 0 | 0 | 0 | 0 | 0.0% | 0 |
| PC_appendixC_lead | App. C | 21,673 | 1 | 0 | 0 | 1 | 168 | 0.8% | 1 |
| PD_appendixD_lead | App. D | 13,535 | 14 | 3 | 1 | 10 | 2,393 | 17.7% | 32 |
| PG_glossary_lead | App. G | 7,985 | 4 | 0 | 0 | 4 | 279 | 3.5% | 0 |
| PH_appendixH_lead | App. H | 6,335 | 1 | 1 | 0 | 0 | 34 | 0.5% | 0 |
| PI_appendixI_lead | App. I | 1,158 | 1 | 1 | 0 | 0 | 194 | 16.8% | 1 |
| **Total** | | 973,305 | **231** | 72 | 73 | 86 | **21,999** | 2.3% | 177 |

Bytes by kind: duplicate 7,021 B, history 1,267 B, restatement 13,711 B.

## 2. Target: prose at most 1,000,000 B

The cap needs **53,137 B** off the final baseline (1,053,137 B). Every row below was measured by applying the set to
scratch copies of the parts and re-assembling with `assemble_plan.py`'s own code (`verify.py`, `sim_tool.py`); each
assembled with problems=0 and `check_xrefs.py` problems=0.

| Set | Contents | Prose (B) | Prose lines | Against 1,000,000 B |
|---|---|---:|---:|---:|
| Baseline | — | 1,053,137 | 11,748 | +53,137 |
| **A** | all 231 findings in §5 (part files only) | 1,031,144 | 11,571 | +31,144 |
| A + T1 | plus the compact ADR index | 1,014,919 | 11,350 | +14,919 |
| A + T1 + T2 | plus the compact OPEN index | 1,001,758 | 11,216 | +1,758 |
| A + T1 + T2 + T3 | plus §37 "Checked at" in place of §40's kill lists | 999,668 | 11,196 | −332 |
| **A + T1…T4** | plus §36 without the restated threshold column | **991,908** | 11,196 | **−8,092** |

**Verdict.**
- **The cap cannot be reached from hand-written prose without cutting protected content.** Set A, every
  duplication, history and restatement finding in the part bodies, saves 21,993 B and leaves prose at
  **1,031,144 B**. §1's per-finding sum differs by a few bytes, because the assembler rewrites raw claim ids such as
  `P03-C15` to ledger ids.
  - The items deferred to the lead (§4: merging duplicate ADR/INV/OPEN pairs, about 1–2 KB net once both *Why*s
    are kept, plus a mechanical ADJ-tag sweep of about 0.2 KB) would lower this to roughly 1,029 KB.
  - That is the **floor for the part bodies**. Each part was read in full against its canonical sites. Below that
    floor the text is the R3 growth itself: ADR *Why*s, rejection lines, algorithms, types and outcome-stated
    fixtures, which R3_RULES §1 ranks above size.
- **The cap is reachable without touching protected content** if the generated register tables stop restating the
  part registers.
  - T1–T3 bring prose to 999,668 B. That is only 332 B under the cap, too thin given that this pass
    alone saw +149 B of concurrent growth.
  - **Recommended target: A + T1 + T2 + T3 + T4 = 991,908 B**, an 8,092 B margin.
  - T1–T4 are changes to `assemble_plan.py`'s `generated()`, plus the companion lead-in edits below. They are
    the lead's to make; this pass edits no tool.
- **The 11,000-line cap is not reached by any set.** The best is 11,196 lines, 196 over; T4 saves bytes
  but no lines. This pass found no further duplicated lines. The rest would need re-wrapping or the deferred items
  in §4.

### 2.1 Tool-side options (restated generated tables; not counted in §1)

These remove restated tables, which R3_RULES §1 item 4 allows, and touch no *Why*, algorithm, type or outcome. §0.6
and §39.3 stay as indexes, as spine §S8 lists them. They are measured in combination with set A (`$BUILD_SSD/tmp/r4dedup/scripts/sim_tool.py` shows
each patch to `generated()`). Assembled output samples are under `$BUILD_SSD/tmp/r4dedup/plan_tool_*.md`.

| Option | Change | What is restated today | What stays | Saves (B) | Lines |
|---|---|---|---|---:|---:|
| **T1** | GEN:ADR (§0.6) prints ADR ids under their owning §, with consecutive ids as ranges (`§13.3 ADR-LB-01…06; §14.3 ADR-GROW-01…13; …`) | The first clause of every ADR, already stated in full in its section's Decisions subsection | Every ADR id and its § (the index's purpose: find the reasoning before changing a local choice) | 16,225 | 221 |
| **T2** | GEN:OPEN (§39.3) prints OPEN ids under their owning § the same way | Each OPEN item's question, default and deadline, already in its section's OPEN subsection (§39.1 makes that the governing text) | Every OPEN id and §; §39.2's owner-decision table with Due and "What it blocks"; `assemble_plan.py`'s no-default warning (it reads the register rows, not the table) | 13,161 | 134 |
| **T3** | GEN:KILLS (§37) gains a "Checked at" column from `ARMS`; each §40 `GEN:KILLS-Mn` expands to "§37 lists them (column "Checked at")." | The `ARMS` map, printed once per milestone in §40 and again in §36's "Arms kill" column | Every kill's trigger, fallback, owning § and the milestones that check it | 2,090 | 20 |
| **T4** | GEN:GATES (§36) drops the "Threshold / statement" column; alias notes move into the Gate cell | Each gate's register statement, whose threshold and arithmetic live in the owning section that the § column names | Gate id with alias note, milestone, owning §, armed kill | 7,760 | 0 |

Companion lead-in edits for T1, T2 and T4. Each current text was checked by script: verbatim and unique in its part
file, 3 of 3.

**T1-a** (T1) · P01_lead.md · saves 34 B

Current:

```text
This index, generated from the part registers, lists every ADR with the
first clause of its statement and its owning section, so an agent finds the reasoning before changing a local choice.
```

Replacement:

```text
This index, generated from the part registers, lists every ADR id under its owning
section, so an agent finds the reasoning before changing a local choice.
```

**T2-a** (T2) · P6_lead.md · saves 49 B

Current:

```text
Generated from the part registers by `planning/tools/gen_registers.py`: each row gives the item as its owning part
registers it, with the default and deadline the register carries. `assemble_plan.py` warns on a row with no
default; the owning section's default governs it until the register carries one (§39.1).
```

Replacement:

```text
Generated from the part registers by `planning/tools/gen_registers.py`: every OPEN id under its owning section,
whose OPEN subsection gives the question, owner, deadline and fail-closed default (§39.1). `assemble_plan.py` warns
on a register row with no default.
```

**T4-a** (T4) · P6_lead.md · saves -6 B

Current:

```text
Generated from the parts' `PART-REGISTERS` blocks: each gate's threshold (an alias follows it), its milestone
(§40), the section holding its pass probabilities under truth and alternative (§36.1), and the kill it arms.
```

Replacement:

```text
Generated from the parts' `PART-REGISTERS` blocks: each gate (an alias follows it), its milestone (§40), the
section that states its threshold and pass probabilities under truth and alternative (§36.1), and the kill it arms.
```

## 3. Correctness drift found while reading (for the lead)

Rule 1 outranks size. These were found because duplicated text had drifted. Items marked *fixed by* are resolved by
applying that finding (the duplicate goes and the owner's text governs); the rest need an owner decision.

| # | Drift | Sites | Status |
|---|---|---|---|
| 1 | 258/270 remedy: P2 says `fix_cmd` is null and names `fforest data resolver snapshot`; P5B's rows give `fforest data resolver list --domain <r>` | P2 §10.8, P5B §33.6 | fixed by P2-10 (P5B governs) |
| 2 | "four claims" against §35.1's five | P2 §12.6, P6 §35.1 | fixed by P2-19 |
| 3 | OPEN-LEDGER-1 cites §31 for content in §30.6 | P2 §12.6 | fixed by P2-18 |
| 4 | `reconcile` put at M0–M1; §17.12 has it at M2 | P3B §17.9, §17.12 | fixed by P3B-07 |
| 5 | Owner of `registries/refusals.toml`: §29.4 says Part IV, H.1 says §11 / App. I | P4 §29.4, App. H.1 | fixed by P4-39 |
| 6 | H.1's `refusals.toml` row lists fields that differ from §11.4's `Refusal` | App. H.1, P2 §11.4 | fixed by PH-01 |
| 7 | §39.2 defaults differ from their owners: OPEN-OBL-3 "every R3 act" against §23.7 "every unregistered act"; OPEN-DATA-8 | P6 §39.2, P3C §23.7, P5B §33.11 | fixed by P6-08 |
| 8 | §40.1's close evidence ("test name", "decision entry") differs from §0.4's accepted evidence | P7 §40.1, P01 §0.4 | fixed by P7-03 |
| 9 | Oracle-lane Landbase "by Month 2" (ADR-LB-03) against "by month 3" (§40.2) | P3A §13.3, P7 §40.2 | open |
| 10 | Response targeting "$3.2/ac/yr, 5.4%" against §1.4's uncalibrated class "$5.2, 8.7%" | P3A §15.1, P01 §1.4 | open |
| 11 | GATE-MKT-03 says K = 5 needs "≥ 13 informative mismatches" for e ≥ 100. Under ADR-FCST-06's default λ = 1.8 each mismatch multiplies E by 1.9: 1.9⁷ = 89.4 and 1.9⁸ = 169.8, so eight consecutive mismatches suffice. 13 may be the 13.03 e-value after four mismatches | P3B §19.13, P2 §10.3 | open (re-derive) |
| 12 | §20.1's table cites "Appendix D.1" for FS-1 PV 73.048/77.335, and §20.3 cites it for matched real/nominal bases; D.1 holds neither | P3B §20.1, §20.3, App. D.1 | open (broken anchors) |
| 13 | FrankenSim commit: P3C reads fs-atmo at `93cb0d8678`, P5A's read pin is `f2cc89fb85` | P3C §21.3, P5A §31.3 | open (P3C-02 keeps the commit) |
| 14 | UA-FSIM-QMC may be UA-FSIM-13 under another name | P3A, P5A §32 | open |
| 15 | Two different enums named `Disposition` (investigation outcome; confirmation-request outcome) | P2 §10.6, P4 §27.4 | open (a rename removes the ambiguity) |
| 16 | The FIA fuzz rule's home loops: INV-SUP-3 and INV-LB-4 / INV-GROW-8 cite each other | P2 §9.5, P3A §13.5, §14.5 | open (name one home) |

## 4. Deferred to the lead (not counted in §1)

Each is real duplication, but cutting it needs a register change or an ownership ruling that this pass does not make.
- **Two registered ids for one decision.** Merging needs one id retired, and the merged ADR keeps both *Why*s where
  they differ. About 1–2 KB net.
  - ADR-RISK-01 (P3C §21.3) and ADR-GYM-10 (P4 §27.3): a fitted, clustered generator with held-out lineage.
  - ADR-FIELD-01 (P3C §24.3) and ADR-DATA-09 (P5B §33.3): quarantine and dialects.
  - ADR-SUB-05 (P5A §30.3) and ADR-SURF-02 (P4 §29.3): the MCP closure.
  - ADR-SURF-07 (P4 §29.3) and ADR-SCOPE-02 (P5A §31.3): the milestone-locked verb allowlist.
  - INV-FIELD-1 (P3C §24.5) and INV-AUTH-7 (P4 §28.13): no write conduit to machines.
  - INV-RISK-3 (P3C §21.7), a special case of INV-CLAIM-2 (P2 §7.5).
  - OPEN-MKT-2 (P3B §19.14) and OPEN-DATA-3 (P5B §33.11): the Section 232 / CVD amendment.
  - OPEN-FCST-1 (P2 §10.9) and OPEN-AUTH-10 (P4 §28.17): the external witness.
- **Fixture copies with split ownership.**
  - KA-1a/KA-1b LEV values ($333.53, −$366.47, $436.85, −$263.15) appear in §15.1 (declared home), §27.12, §20 and
    §35. App. D's copy is cut (PD-02).
  - The `t_table` 4.68 s and V_cont grid appear in both §14.4 and §27.14.
  - A ruling on the single home lets the others cite it.
- **Sole-anchor ADJ tags.** About 12 in P4 and about 20 in P5A/P5B are the only anchor of their ADR. Spine §S6
  asks every load-bearing choice to cite one, so they stay unless the lead rules ADJ tags removable everywhere
  (about 0.2 KB).
- **Empty "x.2 Verdicts on method" stubs.** P3B has five of about 75 B that only point to x.8. Removing them
  renumbers subsections.
- **Kept on purpose.**
  - The §3 worked journeys (the spine's journeys).
  - §1.4's numbers against App. C (the thesis owns OPEN-THESIS-1/2).
  - App. C.1 design-rule tails (App. C is canonical for C###).
  - GATE-REG-01's clauses in §36.1 and §40.1 (each holds clauses the other lacks).

## 5. Findings by part

Each finding gives its kind, the canonical site, and the non-canonical site with its exact current text (verbatim from
the part file, between the fences; the line number is the first line in the part file as of this report). It then
gives the proposed replacement, the bytes saved and the protected-content check. An empty replacement deletes the
text. No two findings overlap, so any subset applies cleanly.

### P01_lead.md — Part 0, Part I (§0–§6) (6 findings, 327 B)

**P01-01** · restatement · line 33 · saves 47 B

- Canonical: §40.1 "Calendar (DESIGN)" bullet (P7_lead)
- Non-canonical site: §0.2 "IDs." bullet, milestone calendar clause
- Check: The month of every milestone stays in §40.1 (and §S3 of the spine); no Why/algorithm/type/outcome lost.

Current:

```text
Milestones: M0 (months 0–3), M1 (month 6), M2
  (month 12), M3 (month 18), M4 (month 24).
```

Replacement:

```text
Milestones M0–M4 and their months: §40.1.
```

**P01-02** · restatement · line 201 · saves 45 B

- Canonical: §1.4 "Thinning is uncalibrated." bullet (same subsection)
- Non-canonical site: §1.4 closing bullet "So the product claim is a floor plus measured upside", calibration clause
- Check: The data sources for calibration stay in the earlier §1.4 thinning bullet; the claim structure is unchanged.

Current:

```text
treatment response is calibrated from FIA remeasurements and published trials (§14, §15).
```

Replacement:

```text
treatment response is calibrated (§14, §15).
```

**P01-03** · duplicate · line 208 · saves 49 B

- Canonical: §27.20 GATE-GYM-FAM-01 (P4)
- Non-canonical site: §2 BET-1 row, falsifier parenthetical
- Check: The ≥ 11/20 trigger stays in the row; the P(fire) arithmetic is GATE-GYM-FAM-01's own text in §27.20.

Current:

```text
(H-000; P(fire) 0.017 / 0.41 / 0.95 at flip rate 0.3 / 0.5 / 0.7)
```

Replacement:

```text
(H-000; §27.20)
```

**P01-04** · duplicate · line 209 · saves 24 B

- Canonical: §27.20 GATE-GYM-POSCTL-01 (P4)
- Non-canonical site: §2 BET-2 row, statement parenthetical
- Check: Δ_ref and the 13-of-20 bet stay; the pass probabilities are stated in GATE-GYM-POSCTL-01 (§27.20).

Current:

```text
(P 0.968 at joint power 0.80, 0.132 at 0.50; §27.20)
```

Replacement:

```text
(GATE-GYM-POSCTL-01, §27.20)
```

**P01-05** · duplicate · line 211 · saves 98 B

- Canonical: §10.9 GATE-FCST-03 "The registered process" and "M3 is reachable only if all four hold" (P2)
- Non-canonical site: §2 BET-4 row, falsifier parenthetical
- Check: n_req ≈ 394, the four M3 conditions and the likelier-kill verdict all stay in §10.9; the bet and its kill stay here.

Current:

```text
(≈ 394 for two-sale updates at s/SD = 3, δ = 0.2, α_1; M3 needs all four §10.9 conditions, so KILL-FCST-1 is the likelier outcome; §10.9, C062)
```

Replacement:

```text
(§10.9, C062: KILL-FCST-1 is the likelier outcome)
```

**P01-06** · duplicate · line 233 · saves 64 B

- Canonical: §1.4 loss-order bullet ("OPEN-THESIS-1 puts one closed question to the owner before GATE-VALUE-01 freezes") and the §39.2 Due column (P01_lead, P6_lead)
- Non-canonical site: §2 "GATE-VALUE-01 arithmetic" paragraph, last sentence
- Check: The deadline stays in §1.4 and §39.2 (and the §0.5 freeze rule in §0.5); the gate arithmetic is untouched.

Current:

```text
 sized from the re-measured SD.
OPEN-THESIS-1 is decided before the definition freezes (§0.5).
```

Replacement:

```text
 sized from the re-measured SD.
```

### P2.md — Part II (§7–§12) (19 findings, 1,417 B)

**P2-01** · duplicate · line 268 · saves 95 B

- Canonical: §8.3 ADR-MONEY-01 Why (P2); App. C C027 (PC); §8.4 Money bullet (P2)
- Non-canonical site: §8.1 FACT bullet, last sentence
- Check: ADR-MONEY-01's Why keeps the mantissa fact with E077; C027 keeps 'no physical units'; §8.4 keeps volumes in the subledger (E077, E081). Nothing protected lost.

Current:

```text

  FA stores money as a mantissa at an immutable per-unit scale and has no volume units (E077).
```

Replacement: *(delete)*

**P2-02** · duplicate · line 441 · saves 82 B

- Canonical: §8.3 ADR-TIME-01 and §8.6 INV-TIME-1 (P2)
- Non-canonical site: §8.5 Bounds bullet, first sentence
- Check: INV-TIME-1 states exact, checked arithmetic with overflow an error; the struct comment says it too. The TimeBounds widening rule stays.

Current:

```text
Order and sums are integer operations (ADR-TIME-01), and an overflow is an error. 
```

Replacement: *(delete)*

**P2-03** · restatement · line 579 · saves 86 B

- Canonical: §13.5 INV-LB-1 (P3A)
- Non-canonical site: §9.4 "Coverage algebra as claims see it", first sentence
- Check: INV-LB-1 owns atoms and largest-remainder rounding; the roll-up rules that follow (claims' view) stay.

Current:

```text
§13 compiles per-cell coverage in integer cm² over canonical disjoint
coverage atoms, rounding areas by largest remainder (P3A INV-LB-1). 
```

Replacement:

```text
Coverage is §13's integer cm² atoms (P3A INV-LB-1). 
```

**P2-04** · history · line 584 · saves 18 B

- Canonical: §9.4 rule itself (P2); adjudication history lives in planning/
- Non-canonical site: §9.4 coverage paragraph, last sentence
- Check: Rule unchanged; only the adjudication tag goes.

Current:

```text
claim is `Transferred` (ADJ X4 ruling 7).
```

Replacement:

```text
claim is `Transferred`.
```

**P2-05** · duplicate · line 605 · saves 89 B

- Canonical: §9.4 change-of-support table rows "An FIA plot matched to imagery…" and "FIA tree rows summed…" (P2)
- Non-canonical site: §9.5 refusal prose, last sentence
- Check: Both rows of the §9.4 table carry 252 (exit 7, never also 120) and 257 (never also 102).

Current:

```text
 The FIA statutory join is P5B 252 and a cross-EVALID sum P5B 257, never also 120 or 102.
```

Replacement: *(delete)*

**P2-06** · duplicate · line 633 · saves 64 B

- Canonical: §27.1 FACT table rows "False promotion, 14 nulls…" and "α_i spending…" (P4)
- Non-canonical site: §10.1 FACT (E087–E089)
- Check: 51.23% and α_i = α/[i(i+1)] stay in P4 §27.1 (and App. D.3); E087's 'never both' quote stays here.

Current:

```text
; 14 null submissions give a 51% chance of a
  false promotion; α_i = α/[i(i+1)] sums to α
```

Replacement:

```text
 (gym α spending: P4 §27.1)
```

**P2-07** · history · line 643 · saves 8 B

- Canonical: §10.2 row itself (P2); C059, C099 remain the evidence
- Non-canonical site: §10.2 verdict row "Aggregate Southern stumpage"
- Check: Verdict and audited claims stay; only the adjudication tag goes.

Current:

```text
| KILL (ADJ X4; C059, C099) |
```

Replacement:

```text
| KILL (C059, C099) |
```

**P2-08** · duplicate · line 713 · saves 96 B

- Canonical: §10.4 TTPT table row (P2); §33.9 TTPT & LDAF row (P5B)
- Non-canonical site: §10.4 intro, TTPT sentence
- Check: The row keeps '46–72 d (V); 27–88 plan'; P5B §33.9 explains the scheduling envelope (median 50, C058).

Current:

```text

TTPT's 46–72 d is its verified lag window and 27–88 d the scheduling envelope (P5B §33.9).
```

Replacement: *(delete)*

**P2-09** · duplicate · line 753 · saves 118 B

- Canonical: §10.9 GATE-FCST-03 "The registered process" (P2)
- Non-canonical site: §10.5 power table row "The registered capped block bet"
- Check: 394 and 546 (and their derivation) stay in GATE-FCST-03; the row was already only a pointer.

Current:

```text
| The registered capped block bet at δ 0.2, threshold 40 | 394 (two-sale updates, span 3 SD) to 546 (5 SD); §10.9 |

```

Replacement: *(delete)*

**P2-10** · restatement · line 907 · saves 188 B

- Canonical: §33.6 refusal table rows FFOREST-REF-258 and -270 (P5B)
- Non-canonical site: §10.8 refusal prose, 258/270 sentence
- Check: Codes and exits stay; the remedy lives in P5B's rows. Drift: P2 said fix_cmd is null, P5B's 258 row gives `fforest data resolver list --domain <r>`; the cite resolves it toward the owner.

Current:

```text
An unpinned first-publication snapshot is P5B's FFOREST-REF-258 and one conflicting with
the `OutcomeVintageRule` P5B's 270 (both exit 6); their remedy is mirror-role only, so `fix_cmd` is null and
`requires_input` names `fforest-mirror` running `fforest data resolver snapshot --stream <id>`.
```

Replacement:

```text
An unpinned or conflicting first-publication snapshot raises P5B's 258 or 270 (exit 6; remedy in §33.6).
```

**P2-11** · restatement · line 976 · saves 70 B

- Canonical: §27.20 GATE-GYM-COST-01 (P4)
- Non-canonical site: §10.9 GATE-CAL-01 "Cost" bullet
- Check: The 42 core-h computation and the Pending rule stay; 27.12 core-h, n = 473, J = 8 are P4's and unused here.

Current:

```text
This one-time gate run has its own budget. GATE-GYM-COST-01 caps the reference confirmation request at
    27.12 core-h with n = 473 and J = 8 (P4 §27.20).
```

Replacement:

```text
This one-time gate run has its own budget, apart from GATE-GYM-COST-01's (P4 §27.20).
```

**P2-12** · restatement · line 983 · saves 125 B

- Canonical: §27.20 GATE-GYM-RESTORE-01 and GATE-GYM-NULL-01 (P4)
- Non-canonical site: §10.9 "Aliases" bullet
- Check: Alias ids, one-record rule, claim type and the wording limit stay; P4 §27.20 states the ownership split.

Current:

```text
- **Aliases.** P4 §27.20 registers GATE-GYM-RESTORE-01 as an alias of GATE-CAL-01 and GATE-GYM-NULL-01 of
  GATE-CAL-02: one run, one record each, the foil included. §10 owns the claims (known-answer, §35.1) and their
  arithmetic; §27 owns the world families, their parameters and the sealer campaign. A pass licenses no real-world
  calibration wording (§10.7).
```

Replacement:

```text
- **Aliases.** GATE-GYM-RESTORE-01 and GATE-GYM-NULL-01 (P4 §27.20, which supplies worlds and sealer campaign)
  are these gates: one run, one record, known-answer claims (§35.1). A pass licenses no real-world calibration
  wording (§10.7).
```

**P2-13** · duplicate · line 991 · saves 75 B

- Canonical: §10.9 GATE-FCST-03 "M3 is reachable only if all four hold…" (P2)
- Non-canonical site: §10.9 BET-FCST-1 tail and KILL-FCST-1 heading
- Check: GATE-FCST-03 keeps the four conditions and 'KILL-FCST-1 is the likelier outcome'; bet, falsifier and kill stay.

Current:

```text
, and is a long shot: it needs all four M3 conditions.
- **KILL-FCST-1 (M4; BET-4 falsifier; the likelier outcome).**
```

Replacement:

```text
.
- **KILL-FCST-1 (M4; BET-4 falsifier).**
```

**P2-14** · duplicate · line 1044 · saves 58 B

- Canonical: §11.3 ADR-GUARD-02 block and in-use ranges (P2); App. I (generated)
- Non-canonical site: §11.3 ADR-GUARD-02, free-code list
- Check: The free list is the complement of the in-use ranges inside the four blocks in the same sentence.

Current:

```text
; free: 112, 157–159, 201–209, 241–249 and 493–499
```

Replacement: *(delete)*

**P2-15** · duplicate · line 1045 · saves 31 B

- Canonical: §10.8 refusal prose "227 is retired into 258" (P2); §33.6 row 258 (P5B)
- Non-canonical site: §11.3 ADR-GUARD-02, 227 retirement
- Check: 227's retirement stays in §10.8 (its registered §) and P5B's 258 row; the Why that follows is untouched.

Current:

```text
 227 is retired into P5B's 258.
```

Replacement: *(delete)*

**P2-16** · duplicate · line 1137 · saves 131 B

- Canonical: §11.5 INV-ENV-2 and §7.4 knowledge states / G-EXEC (P2); §7.1 (INV-P2; E019)
- Non-canonical site: §11.4 paragraph after the disclaimer, first sentence
- Check: INV-ENV-2 (no bare number), the Envelope comment (Claims or ClaimCards) and §7.4 (state shown instead of a number) keep it; E019 stays in §7.1.

Current:

```text
Every number in `data` is a serialized Claim or `ClaimCard` (E019); a state other than `known` or `estimated`
replaces the number. 
```

Replacement: *(delete)*

**P2-17** · history · line 1244 · saves 19 B

- Canonical: §12.3 ADR-DET-02 itself (P2); E173 remains the evidence
- Non-canonical site: §12.3 ADR-DET-02 rejection line
- Check: Rejected alternative and its reason stay; only the adjudication tag goes.

Current:

```text
(draw order follows execution order; E173; ADJ X1
  ruling 8)
```

Replacement:

```text
(draw order follows execution order; E173)
```

**P2-18** · history · line 1370 · saves 38 B

- Canonical: §30.6 L-row "SHA-256 for external bytes" (P5A)
- Non-canonical site: §12.6 OPEN-LEDGER-1 (closed)
- Check: Id kept for the register; module and test stay in P5A §30.6. Fixes a mis-cite (§31 → §30.6).

Current:

```text
- **OPEN-LEDGER-1** (closed): SHA-256 for external bytes is `fforest-core::sha256`, tested against the FIPS 180-4
  vectors (§31).
```

Replacement:

```text
- **OPEN-LEDGER-1** (closed): P5A §30.6 owns `fforest-core::sha256` and its FIPS 180-4 test.
```

**P2-19** · restatement · line 1376 · saves 26 B

- Canonical: §35.1 "Five claims, never conflated" (P6_lead)
- Non-canonical site: §12.6 "Does not claim", closing parenthesis
- Check: Correctness drift: §35.1 lists five claims, not four; the cite keeps the point without the count.

Current:

```text
(§35 keeps the four claims apart)
```

Replacement:

```text
(§35.1)
```

### P3A.md — §13–§16 (27 findings, 2,157 B)

**P3A-01** · restatement · line 39 · saves 56 B

- Canonical: App. A.2 register (PA_appendixA_lead); R2_RULES §2 puts rejections in each ADR
- Non-canonical site: §13.2 Verdicts on method (boilerplate pointer)
- Check: No Why, algorithm, type or outcome lost; the verdict ids and their home stay; each ADR still carries its own *Rejected* line.

Current:

```text
Investigation verdicts (H-B1-D…F, H-B2-B) are Appendix A.2's; each ADR below names what it rejects.
```

Replacement:

```text
Verdicts H-B1-D…F and H-B2-B: Appendix A.2.
```

**P3A-02** · restatement · line 176 · saves 54 B

- Canonical: §13.5 INV-LB-10 Inferred openings stay inferred (P3A)
- Non-canonical site: §13.4 compile pipeline stage 8, LCMS clause
- Check: No Why, algorithm, type or outcome lost; INV-LB-10 states the promotion rule and its evidence requirement.

Current:

```text
so an inferred loss is never promoted to a verified harvest without owner or harvest-record evidence.
```

Replacement:

```text
so an inferred loss stays inferred (INV-LB-10).
```

**P3A-03** · restatement · line 192 · saves 77 B

- Canonical: §13.3 ADR-LB-04 *Rejected* line (P3A); GATE-LB-04 (§13.8) tests the 0°/never-180° case
- Non-canonical site: §13.4 Site inputs, scalar-mean-aspect sentence
- Check: No Why, algorithm, type or outcome lost; the vector-mean algorithm above stays, the reason stays in ADR-LB-04, the outcome in GATE-LB-04.

Current:

```text
No member reads a scalar mean
    aspect, which would put a stand split between 359° and 1° at 180°; the vector mean gives 0°.
```

Replacement:

```text
No member reads a scalar mean
    aspect (ADR-LB-04).
```

**P3A-04** · history · line 257 · saves 151 B

- Canonical: App. I refusal catalogue, generated from the P3A PART-REGISTERS rows "FFOREST-REF-133/137 | Retired: …"
- Non-canonical site: §13.6 retired-code note (133, 137)
- Check: No Why, algorithm, type or outcome lost; the live codes stay cited in INV-LB-4 (120, 252), INV-LB-8 and §13.7 (259); the retired-to-live map stays in the register rows and App. I.

Current:

```text


133 and 137 are retired: sub-radius joins are P2's 120, imagery or parcel matches P5B's 252, and oracle-lane
certification is P5B's 259 (Appendix I).
```

Replacement: *(delete)*

**P3A-05** · restatement · line 301 · saves 162 B

- Canonical: §40.3 Geometry grace (P7_lead)
- Non-canonical site: §13.8 "Geometry grace" bullet
- Check: No Why, algorithm, type or outcome lost; each gate line keeps "grace to month 9", KILL-GEO-1 keeps the month-9 trigger and fallback, §13.10 keeps the no-certification claim, §40.3 keeps the milestone rule.

Current:

```text
- **Geometry grace (§40.3).** M1 closes on the oracle-lane Landbase (Transferred); the four gates above pass by
  month 9, and no area is certified before then.

```

Replacement: *(delete)*

**P3A-06** · restatement · line 307 · saves 106 B

- Canonical: §13.3 ADR-LB-03 (P3A); M0 deliverables §40.2 (P7_lead)
- Non-canonical site: §13.8 "Milestone exit (M0)" bullet
- Check: No Why, algorithm, type or outcome lost; ADR-LB-03 keeps "the M0 loop runs on an oracle-lane Landbase by Month 2". Note: §40.2 says "by month 3"; the lead should reconcile the month (correctness, not size).

Current:

```text

- **Milestone exit (M0).** The wedge (`Analog-SabinePine-01`) runs on an oracle-lane Landbase by Month 2.
```

Replacement: *(delete)*

**P3A-07** · restatement · line 367 · saves 134 B

- Canonical: §14.1 `fit` module bullet (hashed POP_EVAL snapshots, county-safe covariates) and §14.5 INV-GROW-8 (P3A)
- Non-canonical site: §14.1 "Outside the crate", FiaPairCorpus contents
- Check: No Why, algorithm, type or outcome lost; the snapshot hash and county-safe covariates stay in the `fit` bullet, INV-GROW-8 and §14.1's FIA estimation contract.

Current:

```text
and emits a content-addressed `FiaPairCorpus` carrying the hash of the
  `POP_EVAL` snapshot it was cut from and covariates aggregated at or above county-safe support (INV-GROW-8).
  `fit` reads only that corpus.
```

Replacement:

```text
and emits the content-addressed `FiaPairCorpus` that `fit` reads (INV-GROW-8).
```

**P3A-08** · duplicate · line 408 · saves 169 B

- Canonical: App. F.1 FVS row (P5B) and App. C C009 (PC_appendixC_lead)
- Non-canonical site: §14.1 base rates, FACT (E286 closed): FVS licence
- Check: No Why, algorithm, type or outcome lost; F.1 holds the licence, pin and :3–7/:14–20 carve-out; ADR-GROW-11 and OPEN-GROW-13 keep the not-lifted-until-audited rule; "E286 closed" is history.

Current:

```text
  - **FACT (E286 closed).** FVS is U.S. public domain, with embedded third-party open-source
    components under their own licences (`license.txt:3-20` at `5315d09e`).

```

Replacement: *(delete)*

**P3A-09** · restatement · line 421 · saves 93 B

- Canonical: §14.3 ADR-GROW-10 *Why* ("FIA revises retroactively, so only a pinned snapshot resolves the same way twice") (P3A)
- Non-canonical site: §14.1 base rates, Georgia-lag FACT, retroactive-revision sentence
- Check: No Why, algorithm, type or outcome lost; the lag numbers (6.8–14.4, median 12.8, n = 12) stay; the reason stays in ADR-GROW-10.

Current:

```text
 Published
    values are revised retroactively, so every resolution needs a pinned snapshot.
```

Replacement: *(delete)*

**P3A-10** · duplicate · line 423 · saves 132 B

- Canonical: §9.3 FACT (E253) (P2), with INV-SUP-3 (§9.5)
- Non-canonical site: §14.1 base rates, DIGEST (E253) FIA fuzz/swap
- Check: No Why, algorithm, type or outcome lost; P2 §9.3 states the perturbation (0.5–1 mi) and the ~20% county swap; INV-GROW-8 and INV-LB-4 keep the local rules.

Current:

```text
  - **DIGEST (E253).** Public FIA coordinates are perturbed up to 1 mile; on private land up to about 20% of
    plots are swapped.

```

Replacement: *(delete)*

**P3A-11** · restatement · line 430 · saves 59 B

- Canonical: App. A.2 register (PA_appendixA_lead); R2_RULES §2 puts rejections in each ADR
- Non-canonical site: §14.2 Verdicts on method (boilerplate pointer)
- Check: No Why, algorithm, type or outcome lost; ids and home stay; each ADR keeps its *Rejected* line.

Current:

```text
Investigation verdicts (H-B2-A…F, with B2's confidence) are Appendix A.2's; each ADR below names what it rejects.
```

Replacement:

```text
Verdicts H-B2-A…F, with B2's confidence: Appendix A.2.
```

**P3A-12** · restatement · line 725 · saves 123 B

- Canonical: §15.4 treatment/card-lineage table (P3A) and OPEN-GROW-2 (§14.9, which carries the orgfert/ffert lines)
- Non-canonical site: §14.4 growth family per flagship, Response bullet
- Check: No Why, algorithm, type or outcome lost; §15.4 has the FS-1/FS-2 lineage per treatment; OPEN-GROW-2 has the source lines and default.

Current:

```text
- **Response (fertilize N+P, herbicide, site prep, genetics, density).** FS-1: cards from published trials or
  equations [U]; Elicited band until sourced (§15). FS-2: fertilize: no wired model (`organon/orgfert.f:6`;
  `base/ffert.f:117`) → OPEN-GROW-2.
```

Replacement:

```text
- **Response (fertilize N+P, herbicide, site prep, genetics, density).** Cards per §15.4's table (FS-2
  fertilization: OPEN-GROW-2).
```

**P3A-13** · duplicate · line 787 · saves 55 B

- Canonical: §27.20 power register row i = 1 (n = 473, 11,352 world-arms, 13.56 core-h) and GATE-GYM-COST-01 (P4)
- Non-canonical site: §14.4 cost, "Reference request" line
- Check: No Why, algorithm, type or outcome lost; the request sizes and world-arm count stay in P4 §27.20; the local result at these c_rec/c_buck values stays.

Current:

```text
  - **Reference request** (P4 §27.14, §27.20: n = 473, C = 4, A = 6, H_max = 43): 11,352 world-arms, 13.56 core-h of
    physics at these values.
```

Replacement:

```text
  - **Reference request:** 13.56 core-h of physics at these values (P4 §27.20's i = 1 row).
```

**P3A-14** · history · line 854 · saves 21 B

- Canonical: App. I / P3A PART-REGISTERS rows FFOREST-REF-707, -713 "Retired: …"
- Non-canonical site: §14.6 heading, "707 and 713 retired"
- Check: No Why, algorithm, type or outcome lost; the retirements stay in the register and App. I.

Current:

```text
### 14.6 Refusals (FFOREST-REF-700…715; 707 and 713 retired)
```

Replacement:

```text
### 14.6 Refusals (FFOREST-REF-700…715)
```

**P3A-15** · history · line 886 · saves 86 B

- Canonical: §33.6 refusals 257 and 258 with their fixes (P5B); register rows for 707/713
- Non-canonical site: §14.6 closing note, retired 707/713
- Check: No Why, algorithm, type or outcome lost; the live codes a §14 implementer raises stay; P5B §33.6 holds both fixes (pin one EVALID; pin snapshot).

Current:

```text
 707 and 713 are
retired: EVALID mixes are P5B's 257 (fix: one EVALID or §14.1's estimator), and unpinned snapshots, at resolution or
corpus build, are P5B's 258.
```

Replacement:

```text
 EVALID mixes refuse with
P5B's 257 and unpinned snapshots with 258 (§33.6).
```

**P3A-16** · restatement · line 1213 · saves 169 B

- Canonical: §14.1 FACTs X-B2-6 and X-B2-7 and §15.3 ADR-REG-04 *Why* (P3A)
- Non-canonical site: §15.1 base rates, FACT (§14.1) on treatment identification
- Check: No Why, algorithm, type or outcome lost; X-B2-6 (one plantation dummy, INW-only fertilizer) and X-B2-7 (codes only) stay in §14.1; ADR-REG-04 keeps the cards-with-bands rule and its Why.

Current:

```text
  - **FACT (§14.1).** FVS-SN cannot rank FS-1's treatments, and FIA records them only as codes (`TRTCD1-3`), so
    responses are cards with bands, not fitted effects.

```

Replacement: *(delete)*

**P3A-17** · restatement · line 1220 · saves 56 B

- Canonical: App. A.2 register (PA_appendixA_lead)
- Non-canonical site: §15.2 Verdicts on method (boilerplate pointer)
- Check: No Why, algorithm, type or outcome lost; ids and home stay; each ADR keeps its *Rejected* line.

Current:

```text
Investigation verdicts (H-B4-A, H-B2-A, H-B2-C) are Appendix A.2's; each ADR below names what it rejects.
```

Replacement:

```text
Verdicts H-B4-A, H-B2-A and H-B2-C: Appendix A.2.
```

**P3A-18** · restatement · line 1238 · saves 91 B

- Canonical: §14.3 ADR-GROW-13 (P3A: value builds cash/LEV evaluators from §19 prices; regime passes them through)
- Non-canonical site: §15.3 ADR-REG-03, evaluator clause
- Check: No Why, algorithm, type or outcome lost; ADR-REG-03 keeps its decision (paired contrasts, flip thresholds) and Why; ADR-GROW-13 owns the evaluator path.

Current:

```text
Cash
  and LEV currencies enter through a `ContrastEvaluator<Money>` that §20's `value` builds from §19 prices and `regime`
  passes to the growth contrast (ADR-GROW-13).
```

Replacement:

```text
Cash
  and LEV currencies enter through ADR-GROW-13's `ContrastEvaluator<Money>`.
```

**P3A-19** · restatement · line 1490 · saves 59 B

- Canonical: App. A.2 register (PA_appendixA_lead)
- Non-canonical site: §16.2 Verdicts on method (boilerplate pointer)
- Check: No Why, algorithm, type or outcome lost; ids and home stay; each ADR keeps its *Rejected* line.

Current:

```text
Investigation verdicts (H-B4-A…E) are Appendix A.2's; each ADR below names what it rejects.
```

Replacement:

```text
Verdicts H-B4-A…E: Appendix A.2.
```

**P3A-20** · history · line 1527 · saves 29 B

- Canonical: none needed: D-11 is an integration-notes disagreement id; KILL-SCHED-SOLVE (§16.8) states the cap
- Non-canonical site: §16.3 ADR-SCHED-03, ruling tag
- Check: No Why, algorithm, type or outcome lost.

Current:

```text
 (disagreement register D-11)
```

Replacement: *(delete)*

**P3A-21** · duplicate · line 1535 · saves 46 B

- Canonical: §34.4 upstream-ask register row UA-FSCI-1 (P5A)
- Non-canonical site: §16.3 ADR-SCHED-03, UA-FSCI-1 contents
- Check: No Why, algorithm, type or outcome lost; §34.4 lists the ask (sparse LP/MILP, warm-started B&B, dual bounds).

Current:

```text
UA-FSCI-1 is the upstream ask: sparse LP, warm-started branch-and-bound, dual bounds.
```

Replacement:

```text
UA-FSCI-1 (§34.4) is the upstream ask.
```

**P3A-22** · restatement · line 1629 · saves 32 B

- Canonical: §13.5 INV-LB-7 Unknown is not zero (P3A)
- Non-canonical site: §16.5 INV-SCHED-4 text
- Check: No Why, algorithm, type or outcome lost; the id stays; INV-LB-7 states the blocking rule.

Current:

```text
A unit whose topology, opening history or terrain is `unknown` for a row
  that reads it is blocked (INV-LB-7).
```

Replacement:

```text
INV-LB-7 holds for every row that reads
  topology, opening history or terrain.
```

**P3A-23** · restatement · line 1645 · saves 105 B

- Canonical: §16.8 Tile-Lagrangian bound rule and INV-SCHED-2 (P3A)
- Non-canonical site: §16.5 G-BOUND, Lagrangian-verification sentence
- Check: No Why, algorithm, type or outcome lost; §16.8 states the per-tile and exact-recompute conditions in full; G-BOUND keeps its render rule.

Current:

```text
A `LagrangianTiles` bound renders as Verified only if every tile bound is
  itself `ExactEnumeration` or `RationalDualCheck` and the sum recomputes in exact rationals (§16.8);
  otherwise the receipt is `Absent`.
```

Replacement:

```text
A `LagrangianTiles` bound renders as Verified only under §16.8's rule;
  otherwise the receipt is `Absent`.
```

**P3A-24** · restatement · line 1662 · saves 62 B

- Canonical: §16.5 INV-SCHED-7 Separability voids (P3A)
- Non-canonical site: §16.6 FFOREST-REF-153 trigger
- Check: No Why, algorithm, type or outcome lost; INV-SCHED-7 and `VoidCondition` (§16.4) list the void cases; the fix stays.

Current:

```text
Separability asked where void (responsive market, cross-unit state,
  max regret or CVaR without dominance)
```

Replacement:

```text
Separability asked where INV-SCHED-7 voids it
```

**P3A-25** · history · line 1717 · saves 7 B

- Canonical: none needed (integration-notes disagreement id)
- Non-canonical site: §16.8 GATE-SCHED-SOLVE-01, ruling tag
- Check: No Why, algorithm, type or outcome lost.

Current:

```text
  - First probe (D-11): fsci
```

Replacement:

```text
  - First probe: fsci
```

**P3A-26** · history · line 1723 · saves 18 B

- Canonical: none needed (integration-notes disagreement id); the kill is named in advance by §37
- Non-canonical site: §16.8 KILL-SCHED-SOLVE heading, ruling tag
- Check: No Why, algorithm, type or outcome lost; trigger and fallback unchanged.

Current:

```text
- **KILL-SCHED-SOLVE (named now; D-11).**
```

Replacement:

```text
- **KILL-SCHED-SOLVE.**
```

**P3A-27** · history · line 1751 · saves 5 B

- Canonical: §16.8 GATE-SCHED-SOLVE-01 first probe (P3A)
- Non-canonical site: §16.9 OPEN-SCHED-1, ruling tag
- Check: No Why, algorithm, type or outcome lost; default unchanged.

Current:

```text
D-11 probe decides the scale.
```

Replacement:

```text
SOLVE-01 sets the scale.
```

### P3B.md — §17–§20, §26 (29 findings, 1,461 B)

**P3B-01** · history · line 108 · saves 8 B

- Canonical: §17.6 X3 anchor kept (P3B)
- Non-canonical site: §17.6 Routes bullet
- Check: No Why, algorithm, type, threshold or outcome removed; cross-exam anchor X3 §4 and refusal 163 stay.

Current:

```text
(163; X3 §4, ADJ X2)
```

Replacement:

```text
(163; X3 §4)
```

**P3B-02** · history · line 126 · saves 7 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: §17.7 Data gate bullet lead
- Check: No Why, algorithm, type, threshold or outcome removed; the ruling is carried by ADR-WOOD-09 and GATE-WOOD-05.

Current:

```text
**Data gate (D-12).**
```

Replacement:

```text
**Data gate.**
```

**P3B-03** · restatement · line 137 · saves 34 B

- Canonical: INV-WOOD-5 §17.10 (P3B)
- Non-canonical site: §17.7 Effects and mandates bullet
- Check: No Why, algorithm, type, threshold or outcome removed; INV-WOOD-5 states the lump-sum per-load rule.

Current:

```text
Lump-sum has no
  per-load lever. FS-1
```

Replacement:

```text
FS-1
```

**P3B-04** · history · line 189 · saves 7 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: ADR-WOOD-09 Why
- Check: Why text unchanged except the ruling tag.

Current:

```text
found no public source with them (D-12).
```

Replacement:

```text
found no public source with them.
```

**P3B-05** · restatement · line 195 · saves 90 B

- Canonical: INV-WOOD-6 §17.10 (P3B); §17.7 data gate
- Non-canonical site: §17.9 Types preface
- Check: No Why, algorithm, type, threshold or outcome removed; INV-WOOD-6 and §17.7 state the admission rule; persisted-type list stays.

Current:

```text
 Offer, quote and reservation records
are written only from an admitted Shadow/MVC-2 feed.
```

Replacement: *(delete)*

**P3B-06** · history · line 224 · saves 7 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: §17.9 code comment
- Check: No Why, algorithm, type, threshold or outcome removed; comment keeps its section marker.

Current:

```text
fixed outlet prices under outlet shocks (D-12).
```

Replacement:

```text
fixed outlet prices under outlet shocks.
```

**P3B-07** · restatement · line 272 · saves 143 B

- Canonical: §17.12 verb table (P3B)
- Non-canonical site: §17.9 Agent view (milestone list of verbs)
- Check: No Why, algorithm, type, threshold or outcome removed; removes a verb list that restates §17.12 and wrongly puts reconcile at M0–M1 (§17.12: M2); 322 and the Real rule stay.

Current:

```text
At M0–M1 agents buck, check fixed prices,
compare contracts, stress outlets and reconcile; `woodflow quote` and `reserve` are absent from that build
(FFOREST-REF-322). From M2, after GATE-WOOD-05, it may quote or reserve against an admitted QuoteBook in Shadow; in
Real it may not reserve or issue a work order, which are `fforest effect prepare` effects under §28.
```

Replacement:

```text
Verb milestones are §17.12's; `woodflow quote` and `reserve` are absent before GATE-WOOD-05
(FFOREST-REF-322) and then run in Shadow only; in Real a reservation or work order is an `fforest effect prepare`
effect under §28.
```

**P3B-08** · history · line 286 · saves 7 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: INV-WOOD-6
- Check: No Why, algorithm, type, threshold or outcome removed; invariant text unchanged.

Current:

```text
no executable offer exists before admission (D-12).
```

Replacement:

```text
no executable offer exists before admission.
```

**P3B-09** · restatement · line 291 · saves 83 B

- Canonical: §29.7 refusal remedy rule (P4)
- Non-canonical site: §17.11 Refusals preface
- Check: No Why, algorithm, type, threshold or outcome removed; §29.7 holds the remedy rule (runnable by the receiving principal at the active milestone, else null).

Current:

```text
Render a remedy only with authorized arguments, world and milestone (§11.4, §29). Otherwise set it null and
return `requires_input` naming the responsible role. Apply this rule to all refusal tables in this part.
```

Replacement:

```text
Every refusal table in this part follows §29.7: a `fix_cmd` the principal cannot run is null, and
`requires_input` names the role.
```

**P3B-10** · history · line 325 · saves 7 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: GATE-WOOD-05 heading
- Check: No Why, algorithm, type, threshold or outcome removed; gate text unchanged.

Current:

```text
executable-machinery admission (D-12).
```

Replacement:

```text
executable-machinery admission.
```

**P3B-11** · history · line 350 · saves 6 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: OPEN-WOOD-1 row
- Check: No Why, algorithm, type, threshold or outcome removed; owner and deadline stay.

Current:

```text
outcomes (D-12; lead + §33; M2)
```

Replacement:

```text
outcomes (lead + §33; M2)
```

**P3B-12** · history · line 367 · saves 11 B

- Canonical: §18 B5:179 anchor kept (P3B)
- Non-canonical site: §18 intro
- Check: No Why, algorithm, type, threshold or outcome removed; Brenner anchor B5:179 stays.

Current:

```text
(ADJ X3 r8;
B5:179)
```

Replacement:

```text
(B5:179)
```

**P3B-13** · restatement · line 379 · saves 88 B

- Canonical: §33.8 AnalogMillUniverse step 3 (P5B); §19.3 Nodes (P3B)
- Non-canonical site: §18.1 Fidelity tiers (capacity proxy)
- Check: No Why, algorithm, type, threshold or outcome removed; §33.8 step 3 defines the native-basis allocation and nameplate = practical (Assumed); the no-rescale rule stays.

Current:

```text
Its capacity is §33.8's proxy, allocated annual roundwood
receipts in native basis with nameplate = practical (`Assumed`), copied unchanged by §19.3 and never rescaled to
product throughput.
```

Replacement:

```text
Its capacity is §33.8's receipt proxy (step 3; §19.3 copies it), never
rescaled to product throughput.
```

**P3B-14** · restatement · line 416 · saves 59 B

- Canonical: INV-MILL-2 §18.10 (P3B)
- Non-canonical site: §18.3 Furnish flexibility bullet
- Check: No Why, algorithm, type, threshold or outcome removed; INV-MILL-2 states the refusal and that it names the edge.

Current:

```text
Feed outside it is outside the card's domain: P2's 210 names the `domain.furnish` edge (INV-MILL-2).
```

Replacement:

```text
Feed outside it refuses 210 (INV-MILL-2).
```

**P3B-15** · history · line 481 · saves 10 B

- Canonical: §18.6 X1/X3 anchors kept (P3B)
- Non-canonical site: §18.6 New capacity bullet
- Check: No Why, algorithm, type, threshold or outcome removed; cross-exam anchors stay.

Current:

```text
(ADJ X1 r4, X3 r3)
```

Replacement:

```text
(X1, X3)
```

**P3B-16** · restatement · line 588 · saves 71 B

- Canonical: §18.7 Worker bullet (P3B); §32.11 (P5A)
- Non-canonical site: §18.11 Refusals preface
- Check: No Why, algorithm, type, threshold or outcome removed; §18.7 already says the worker propagates P5A's 535; OPEN-MILL-2 and GATE-MILL-01 cite it.

Current:

```text
### 18.11 Refusals
A missing worker closure propagates FFOREST-REF-535 (exit 3, §32.11).

```

Replacement:

```text
### 18.11 Refusals

```

**P3B-17** · history · line 672 · saves 7 B

- Canonical: §17.7 data gate (P3B)
- Non-canonical site: §19.3 Nodes bullet
- Check: No Why, algorithm, type, threshold or outcome removed; pointer to §17.7 stays.

Current:

```text
executable prices stay §17.7's (D-12).
```

Replacement:

```text
executable prices stay §17.7's.
```

**P3B-18** · duplicate · line 693 · saves 163 B

- Canonical: §10.3 ADR-FCST-03 Why (P2) for the LDAF $62.48→$44.96 revision; ADR-MKT-05 §19.8 (P3B) for T4Banned
- Non-canonical site: §19.4 Price streams (LDAF revision fixture, T4Banned rule)
- Check: No Why, algorithm, type, threshold or outcome removed; the LDAF revision numbers live in P2 ADR-FCST-03's Why; ADR-MKT-05 holds the T4Banned rule and 251.

Current:

```text
Outcomes resolve
from hashed first-publication snapshots (P2 ADR-FCST-03; P5B ADR-DATA-04). TTPT revises prior periods and re-posts,
and LDAF's Q1-2026 pine sawtimber moved from $62.48 to $44.96/MBF (−28%) on revision, so a revision is logged as its
own event (P5B's 270), never an overwrite or a re-score. Missing prices stay missing, and inactive and unknown mill
states stay distinct (B4:367–369); no stream is an offer (G-OFFER-1). Licensed series are `T4Banned` from every corpus
and fixture (FFOREST-REF-251, §33); TPO distances are OPEN-MKT-3.
```

Replacement:

```text
Outcomes resolve
from hashed first-publication snapshots; a TTPT or LDAF revision is its own restated event (P5B's 270), never an
overwrite or a re-score (P2 ADR-FCST-03; P5B ADR-DATA-04). Missing prices stay missing, and inactive and unknown
mill states stay distinct (B4:367–369); no stream is an offer (G-OFFER-1). Licensed series are excluded (ADR-MKT-05);
TPO distances are OPEN-MKT-3.
```

**P3B-19** · restatement · line 724 · saves 65 B

- Canonical: ADR-MKT-06 §19.8 (P3B); OPEN-MKT-4
- Non-canonical site: §19.6 Hedging is deferred
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-MKT-06 Why and OPEN-MKT-4 carry the basis-risk/liquidity inputs; milestone, world rule and 184 stay.

Current:

```text
**Hedging is deferred:** M0–M3 worlds offer only contract protection, inventory policy and integration;
financial hedges enter no earlier than M4, with contract spec, basis risk and liquidity as inputs (OPEN-MKT-4);
an earlier one refuses with FFOREST-REF-184.
```

Replacement:

```text
**Hedging is deferred** to M4 (ADR-MKT-06, OPEN-MKT-4): M0–M3 worlds offer only contract protection,
inventory policy and integration, and an earlier financial hedge refuses with FFOREST-REF-184.
```

**P3B-20** · history · line 887 · saves 11 B

- Canonical: §38 PM-6 (P6_lead)
- Non-canonical site: §19.15 What markets do not claim
- Check: No Why, algorithm, type, threshold or outcome removed; pre-mortem anchor stays.

Current:

```text
(ADJ X4 r2; PM-6)
```

Replacement:

```text
(PM-6)
```

**P3B-21** · restatement · line 930 · saves 129 B

- Canonical: §27.9 terminal mark M and liabilities L (P4)
- Non-canonical site: §20.3 Terminal rule bullet
- Check: No Why, algorithm, type, threshold or outcome removed; §27.9 states separable tables, coupled enclosures and once-only liabilities; TerminalValueRule (§20.8) stays.

Current:

```text
§27.9 owns the harness mark, which nets each
  liability once and values a feasible successor. Use tables for separable states and bounds for coupled states.
```

Replacement:

```text
§27.9 owns the harness mark.
```

**P3B-22** · restatement · line 1191 · saves 128 B

- Canonical: §16.4 PlanCertificate type (P3A); ADR-GYM-03 §27.3 (P4)
- Non-canonical site: §26.3 PolicyArtifact + PlanCertificate bullets
- Check: No Why, algorithm, type, threshold or outcome removed; §16.4 PlanCertificate carries feasible, bound, editions, quotes, reservations; the ADJ tag becomes the ADR it produced.

Current:

```text
- **PolicyArtifact (§27):** the root. It runs on the frozen interpreter with an open-loop arm (ADJ X1 r2).
- **PlanCertificate (§16.4):** its `policy` field holds the PolicyArtifact digest; it adds the feasible primal,
  bounds or the reason they are absent, rule editions and the pricing mode (fixed prices at M0–M1; QuoteBook and
  reservation snapshots only after GATE-WOOD-05).
```

Replacement:

```text
- **PolicyArtifact (§27):** the root. It runs on the frozen interpreter with an open-loop arm (ADR-GYM-03).
- **PlanCertificate (§16.4):** its `policy` field holds the PolicyArtifact digest; its `quotes` and `reservations`
  stay empty until GATE-WOOD-05.
```

**P3B-23** · duplicate · line 1200 · saves 96 B

- Canonical: INV-GYM-12 §27.17 (P4)
- Non-canonical site: §26.3 receipts sentence
- Check: No Why, algorithm, type, threshold or outcome removed; INV-GYM-12 states both clauses (no release authority; Sim/Replay/Shadow never satisfy a Real guard).

Current:

```text
A qualification or confirmation receipt confers no release authority (ADJ X1 r9), and Sim, Shadow and Replay
receipts never satisfy a Real guard (INV-P3).
```

Replacement:

```text
Receipts confer no release authority (INV-GYM-12; INV-P3).
```

**P3B-24** · history · line 1229 · saves 6 B

- Canonical: §28.16 dispatch eligibility (P4), cited by §17.7
- Non-canonical site: §26.4 action-class table, Dispatch row
- Check: No Why, algorithm, type, threshold or outcome removed; §17.7 already says §28.16 owns dispatch eligibility.

Current:

```text
then only per D-13 (§17.7)
```

Replacement:

```text
then only per §28.16
```

**P3B-25** · restatement · line 1234 · saves 125 B

- Canonical: §26.8 PlanOfRecord type (P3B); §28.7 ratification (P4)
- Non-canonical site: §26.5 PlanOfRecord wrapper sentence
- Check: No Why, algorithm, type, threshold or outcome removed; the field list is the §26.8 struct; HumanRoot signing is §28.7's; ADJ tag removed.

Current:

```text
The `PlanOfRecord` (B7) wraps it with digest, version,
the plan it supersedes, world, period, recipients and a salted commitment; §28 ratifies it with `HumanRoot`
signatures and owns line release, leases, earned-autonomy levels and the ratifier gate (ADJ X5 r2, r4).
```

Replacement:

```text
The `PlanOfRecord` (B7; fields §26.8) wraps it; §28 ratifies it
and owns line release, leases, earned-autonomy levels and the ratifier gate.
```

**P3B-26** · history · line 1327 · saves 6 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: §26.8 PricingMode comment
- Check: No Why, algorithm, type, threshold or outcome removed; type unchanged.

Current:

```text
/* only after GATE-WOOD-05, D-12 */
```

Replacement:

```text
/* only after GATE-WOOD-05 */
```

**P3B-27** · duplicate · line 1351 · saves 74 B

- Canonical: §26.8 block header comment (P3B); §28.7 (P4)
- Non-canonical site: §26.8 code comment after PlanOfRecord
- Check: No Why, algorithm, type, threshold or outcome removed; the block's first comment already says ratification and line release are §28's.

Current:

```text
salted_commitment: Blake3 }
// ratified by §28 HumanRoot signatures; leases and release are §28.7's

```

Replacement:

```text
salted_commitment: Blake3 }

```

**P3B-28** · history · line 1402 · saves 7 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: INV-DEC-6
- Check: No Why, algorithm, type, threshold or outcome removed; invariant unchanged.

Current:

```text
the cited QuoteBook (D-12).
```

Replacement:

```text
the cited QuoteBook.
```

**P3B-29** · history · line 1441 · saves 6 B

- Canonical: ADR-WOOD-09 §17.8 (P3B)
- Non-canonical site: GATE-DEC-01
- Check: No Why, algorithm, type, threshold or outcome removed; gate outcome unchanged.

Current:

```text
Pre-`GATE-WOOD-05` (§17.7; D-12),
```

Replacement:

```text
Pre-`GATE-WOOD-05` (§17.7),
```

### P3C.md — §21–§25 (26 findings, 1,178 B)

**P3C-01** · history · line 43 · saves 11 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.3 ADR-RISK-01 Why
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
freshness (INV-GYM-6; ADJ X1 #5).
```

Replacement:

```text
freshness (INV-GYM-6).
```

**P3C-02** · restatement · line 65 · saves 35 B

- Canonical: §31.3 ADR-LIFT-02 fs-atmo z0 cap with lib.rs:49, :108–112 (P5A)
- Non-canonical site: §21.3 ADR-RISK-05 Why, fs-atmo code anchor (and ADJ tag)
- Check: Why reasoning (1 m cap, stands > 10 m, FS-1 z0 1.5–2.5 m, clamping bias) kept; code anchor lives in P5A §31.3; the commit 93cb0d8678 differs from P5A's read pin, integrator may keep it if wanted. [Lead amendment: keeps the HEAD commit the anchor was read at, which P5A does not carry.]

Current:

```text
fs-atmo caps z0 at 1.0 m
  (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced at `:108–112`; `93cb0d8678`), and any stand above 10 m
  exceeds it (ADJ X2):
```

Replacement:

```text
fs-atmo caps z0 at 1.0 m (P5A
  ADR-LIFT-02 has the code anchor; read at `93cb0d8678`), and any stand above 10 m exceeds it:
```

**P3C-03** · history · line 77 · saves 8 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.3 ADR-RISK-07 Why
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
(ADJ X4; PM-6)
```

Replacement:

```text
(PM-6)
```

**P3C-04** · history · line 98 · saves 9 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.4 Records
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
containing the ownership (ADJ X6).
```

Replacement:

```text
containing the ownership.
```

**P3C-05** · history · line 112 · saves 12 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.4 generator
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
only scores fidelity (ADJ X1 #5).
```

Replacement:

```text
only scores fidelity.
```

**P3C-06** · history · line 150 · saves 11 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.5 transmission
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
(TTPT for Southern stumpage; ADJ X3 #3)
```

Replacement:

```text
(TTPT for Southern stumpage)
```

**P3C-07** · history · line 207 · saves 12 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.6 RNG keys
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
entity and occurrence
(ADJ X1 #8).
```

Replacement:

```text
entity and occurrence.
```

**P3C-08** · restatement · line 259 · saves 127 B

- Canonical: App. D.6 small gates: only seeded draws from a registered generator support a rate (PD); §36.2 (P6)
- Non-canonical site: §21.9 "Bounds" bullet, rate-bound rule
- Check: Per-gate pass probabilities (P = 1 correct, 0.05 at 1 − 0.05^(1/n)) stay; the generator-only rate rule is App. D.6's, cited in the bullet.

Current:

```text
 The bound holds for n IID requests from the
  registered fixture generator; a fixed planted set certifies only its own counts.
```

Replacement: *(delete)*

**P3C-09** · history · line 266 · saves 9 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.9 KILL-RISK-PHYS
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
**KILL-RISK-PHYS** (ADJ X6).
```

Replacement:

```text
**KILL-RISK-PHYS.**
```

**P3C-10** · history · line 273 · saves 9 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §21.9 KILL-RISK-BACKBONE
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
**KILL-RISK-BACKBONE** (ADJ X6).
```

Replacement:

```text
**KILL-RISK-BACKBONE.**
```

**P3C-11** · history · line 316 · saves 8 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §22.1 Facts CAR v5.1
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
(ADJ X6; AUD02-C098)
```

Replacement:

```text
(AUD02-C098)
```

**P3C-12** · restatement · line 342 · saves 82 B

- Canonical: §7.4 Contract-renderer rule and the 100-year-baseline credit example (P2)
- Non-canonical site: §22.3 ADR-CARB-02 decision, weakest-input example
- Check: Decision (determinism describes the transform only) kept; P2 §7.4 carries the same weakest-input rule and credit example (X6 E-02); Why and Rejected untouched.

Current:

```text
  EvidenceClass and CalibrationFlag come from the weakest input (NL-1, NL-2; E022), so a credit on a modelled 100-year
  baseline is `Assumed` and `NotCalibratable` (X6 E-02).
```

Replacement:

```text
  EvidenceClass and CalibrationFlag come from the weakest input (P2 §7.4; NL-1, NL-2; E022).
```

**P3C-13** · history · line 347 · saves 9 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §22.3 ADR-CARB-03
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
edition-change fixture (ADJ X6).
```

Replacement:

```text
edition-change fixture.
```

**P3C-14** · duplicate · line 432 · saves 114 B

- Canonical: §22.6 types comment "Rights types below: fforest-core::data_contract (M2), shared with §20" (P3C)
- Non-canonical site: §22.5 "Bundle check" first sentence
- Check: Crate home and §20 sharing are stated in §22.6's code comment; M2-before-M3 order follows from the unlocks; bundle algorithm kept.

Current:

```text
§22.6's rights types live in `fforest-core::data_contract` (M2), so §20 uses them before
  the M3 carbon crate. 
```

Replacement: *(delete)*

**P3C-15** · duplicate · line 476 · saves 44 B

- Canonical: §7.5 INV-CLAIM-4 (P2): SealedWorld never names a real subject; real Counterfactual never above Elicited
- Non-canonical site: §22.7 INV-CARB-1 restating INV-CLAIM-4
- Check: Registered id kept; the two INV-CLAIM-4 clauses are cited; the carbon-specific NotCalibratable and 234 clauses stay.

Current:

```text
- **INV-CARB-1.** A real-support Counterfactual is never above `Assumed`/`Elicited`, is always `NotCalibratable`, and
  never reaches disclosure grade (P2's 234). A `SealedWorld` claim never attaches to a real subject.
```

Replacement:

```text
- **INV-CARB-1.** INV-CLAIM-4 (P2 §7.5) holds for carbon, and a real-support Counterfactual is also always
  `NotCalibratable` and never reaches disclosure grade (P2's 234).
```

**P3C-16** · history · line 595 · saves 9 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §23.3 ADR-OBL-05 Why
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
never one discharged (ADJ X6).
```

Replacement:

```text
never one discharged.
```

**P3C-17** · restatement · line 612 · saves 41 B

- Canonical: §28.11 Label lattice: ocap ⊆ (NationId, AgreementToken?, PossessionMode), ReferenceOnly semantics (P4)
- Non-canonical site: §23.3 ADR-OBL-08, ocap label fields (and R1 ruling tag R-07)
- Check: Label fields are defined in P4 §28.11; R-07 is an R1 ruling id (review history); default possession mode kept; Why untouched.

Current:

```text
carries §28.11's ocap
  label (nation, agreement, `PossessionMode::ReferenceOnly` by default, R-07)
```

Replacement:

```text
carries §28.11's ocap
  label (`ReferenceOnly` by default)
```

**P3C-18** · history · line 760 · saves 9 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §24.1 twin of record
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
happens (ADJ X5).
```

Replacement:

```text
happens.
```

**P3C-19** · restatement · line 763 · saves 127 B

- Canonical: §8.3 no universal conversions, E191/E234 (P2); INV-FIELD-3 (§24.5, P3C)
- Non-canonical site: §24.1 Facts, "Bases" sentence
- Check: P2 §8.3 states the no-universal-conversion rule with E191/E234; INV-FIELD-3 lists the field bases; no rule lost.

Current:

```text
**Bases.** Bases do not convert universally: green tons (mass), MBF by log rule (Doyle, Scribner or
International), cords (stacked) and m³ (solid) are distinct §8 measurands (E191; E234). 
```

Replacement:

```text
**Bases** are distinct §8 measurands (P2 §8.3; INV-FIELD-3). 
```

**P3C-20** · restatement · line 778 · saves 100 B

- Canonical: §33.4 FMT-DIALECT-1 row fields (P5B); INV-FIELD-3 (§24.5, P3C)
- Non-canonical site: §24.3 ADR-FIELD-01, dialect-row contents
- Check: Decision (all field files via quarantine and dialect rows) stays; FMT-DIALECT-1 (P5B §33.4) holds vendor/version/measurand fields; Why and Rejected untouched.

Current:

```text
A field dialect row names its
  vendor and export edition, and its unit and basis bind a P2 §8 `MeasurandId`, so mass, solid and stacked volume and
  log-rule board feet stay apart.
```

Replacement:

```text
Its FMT-DIALECT-1 row binds each column to a
  P2 §8 `MeasurandId` (INV-FIELD-3).
```

**P3C-21** · history · line 800 · saves 9 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §24.3 ADR-FIELD-04 Rejected
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
mixed decks (ADJ X5)
```

Replacement:

```text
mixed decks
```

**P3C-22** · duplicate · line 807 · saves 109 B

- Canonical: §28.3 ADR-AUTH-05 stable occurrence identity (P4); §24.5 refusal rows 314/315 and INV-FIELD-4 (P3C)
- Non-canonical site: §24.3 ADR-FIELD-06 decision text (and ADJ tag)
- Check: Decision kept as a statement; lost-ack-pending rule is ADR-AUTH-05 (P4 §28.3); codes in §24.5 table; Why and Rejected lines untouched.

Current:

```text
- **ADR-FIELD-06 — Stable occurrence identity** (ADJ X5). Field sends use P4 §28.6's `OccurrenceId` and §28's effects
  ledger: a changed payload is 314 and a resend while pending is 315 (P4 §28.14). A lost ack keeps exposure pending,
  and a retry needs receiver dedupe or reliable status. A contractor work order is a potential real effect under
  GATE-EFFECT-01. *Why:*
```

Replacement:

```text
- **ADR-FIELD-06 — Stable occurrence identity.** Field sends follow P4 ADR-AUTH-05 on §28.6's `OccurrenceId` and
  §28's effects ledger: codes 314/315 (§24.5), resend only per INV-FIELD-4, and a work order is a potential real
  effect under GATE-EFFECT-01. *Why:*
```

**P3C-23** · history · line 1058 · saves 7 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §25.3 ADR-ACCT-10 (R1 review finding id CC-03)
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
(CC-03; FA `b91345bc`)
```

Replacement:

```text
(FA `b91345bc`)
```

**P3C-24** · history · line 1142 · saves 10 B

- Canonical: n/a (adjudication or review provenance; planning/brenner/analyses, planning/reviews)
- Non-canonical site: §25.4 signed intent
- Check: Tag only; the sentence, its other anchors and any Why stay intact.

Current:

```text
(OPEN-AUTH-1; Ed25519 by ADJ X2)
```

Replacement:

```text
(OPEN-AUTH-1; Ed25519)
```

**P3C-25** · duplicate · line 1256 · saves 122 B

- Canonical: §34.3 GATE-FA-01 definition (P5A); §25.7 bullet "§25 content cases in GATE-FA-01" (P3C)
- Non-canonical site: §25.7 gate table, GATE-FA-01 row
- Check: GATE-FA-01 is registered and defined in P5A §34.3; P3C's §25 content cases stay in the bullet below the table.

Current:

```text
| GATE-FA-01 (P5A §34.3) | one suite and one record at the FA pin, with the §25 content cases below | P5A §34.3 | M4 |

```

Replacement: *(delete)*

**P3C-26** · duplicate · line 1304 · saves 135 B

- Canonical: §34.3 KILL-FA-BRIDGE trigger and fallback (P5A; registered there)
- Non-canonical site: §25.7 KILL-FA-BRIDGE bullet
- Check: P5A §34.3 states trigger, "no FA fork, no forestry GL" and the outbox + Workpapers + "not booked" fallback.

Current:

```text
- **KILL-FA-BRIDGE** (P5A §34.3; never a fork of FA or a GL). *Fallback here:* the signed intent outbox plus
  Workpapers, with FS-3 scored from the local exact ledger labelled "not booked".

```

Replacement:

```text
- **KILL-FA-BRIDGE:** P5A §34.3 (trigger and fallback).

```

### P4.md — Part IV (§27–§29) (42 findings, 3,005 B)

**P4-01** · restatement · line 7 · saves 205 B

- Canonical: §31.4 atlas rows `fforest-gym`, `fforest-verify` (P5A)
- Non-canonical site: §27.1 crate-home sentence
- Check: No Why, algorithm, type, threshold or outcome removed; §31.4 lists gen/env/policy/baselines/arena (→ split M2) and testpit/scores/monitors/gates/forecast with the same contents.

Current:

```text
Crate homes (spine §S9): `fforest-gym` modules `gen`, `env`, `policy`, `baselines` and `arena` (the arena
becomes its own crate at M2, named in §31); known answers, planted fixtures, proper scores and gate records in
`fforest-verify` (`testpit`, `scores`, `gates`); the forecast registry in `fforest-ledger::forecast_registry` (§10).
```

Replacement:

```text
Crate homes: `fforest-gym` and `fforest-verify` (§31.4 lists
modules, and the arena split at M2); the forecast registry is §10's.
```

**P4-02** · history · line 19 · saves 80 B

- Canonical: App. C C### statuses (PC_appendixC_lead)
- Non-canonical site: §27.1 base-rate paragraph
- Check: No Why, algorithm, type, threshold or outcome removed; the toy sources and re-run anchors stay; only the audit tally (21 verified, 10 partly) goes, which App. C grades per claim.

Current:

```text
ASSUMED AR coefficient 0.8; re-run by X1) and the seven P03 toys, re-run byte-identically by AUD03b, which checked
31 gym and exploit claims (21 verified, 10 partly); §27.11–§27.13 cite its claim ids.
```

Replacement:

```text
ASSUMED AR coefficient 0.8; re-run by X1) and the seven P03 toys (re-run by AUD03b); §27.11–§27.13 cite their
claim ids.
```

**P4-03** · history · line 39 · saves 8 B

- Canonical: PM-6 (§38) stays as the anchor
- Non-canonical site: §27.1 FACTs, stumpage calibration sentence
- Check: No Why, algorithm, type, threshold or outcome removed; PM-6 remains the anchor; ADJ is the lead's ruling tag.

Current:

```text
fits inside 24 months (ADJ X4; PM-6).
```

Replacement:

```text
fits inside 24 months (PM-6).
```

**P4-04** · restatement · line 43 · saves 428 B

- Canonical: App. A.2 rows H-B3-A…G and App. B #1–#3, #6 (PA/PB)
- Non-canonical site: §27.2 Verdicts on method (whole paragraph)
- Check: No Why, algorithm, type, threshold or outcome removed; P03-C18 detectors stay cited in §27.11 and P03-C17/GATE-GYM-FOIL-01 in §27.13; GATE-FF-EXPLOIT is a superseded B5 proposal (history).

Current:

```text
The H-B3-A…G and IW-01…03, -05, -06 verdicts are App. A.2's and App. B's; their homes here are `env` (kernel and
step view), the scored artifact, the `BuyEvidence` class, `gen` (seal), §27.12 (regret), `MarketCondition`
(league), stress fixtures (replay), §27.6 and §27.9 (court, successor mark) and §27.11 (detectors). B5's
GATE-FF-EXPLOIT (K = 5 families) is killed for GATE-GYM-PX-01 (ADJ X4); P03-C18's detector signatures (invariance
split from sensitivity, §27.11) and P03-C17's foil audit (GATE-GYM-FOIL-01) are adopted.
```

Replacement:

```text
The H-B3-A…G and IW-01…03, -05, -06 verdicts, and where each lands in §27, are App. A.2's and App. B's.
```

**P4-05** · history · line 82 · saves 10 B

- Canonical: E087 stays as the anchor
- Non-canonical site: §27.3 ADR-GYM-06 heading
- Check: No Why, algorithm, type, threshold or outcome removed; E087 remains the evidence anchor.

Current:

```text
(E087; ADJ X1-6). Legal
```

Replacement:

```text
(E087). Legal
```

**P4-06** · history · line 113 · saves 17 B

- Canonical: X1 L25 and PX-08 stay in its Why
- Non-canonical site: §27.3 ADR-GYM-11 heading
- Check: No Why, algorithm, type, threshold or outcome removed; the Why keeps X1 L25 and PX-08 as anchors.

Current:

```text
**ADR-GYM-11. No fixed market-power premise** (ADJ X1-4, X3-3): price-taker
```

Replacement:

```text
**ADR-GYM-11. No fixed market-power premise**: price-taker
```

**P4-07** · history · line 122 · saves 10 B

- Canonical: E173 stays as the anchor
- Non-canonical site: §27.3 ADR-GYM-13 heading
- Check: No Why, algorithm, type, threshold or outcome removed; E173 and P03-C12 remain the anchors.

Current:

```text
(ADJ X1-8; E173) on linked
```

Replacement:

```text
(E173) on linked
```

**P4-08** · history · line 234 · saves 13 B

- Canonical: §27.3 ADR-GYM-02 (same ruling tag)
- Non-canonical site: §27.5 F-13
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-GYM-02 carries the same-date order decision and its anchor.

Current:

```text
an event at H is partitioned exactly once
  (ADJ X1-1).
```

Replacement:

```text
an event at H is partitioned exactly once.
```

**P4-09** · history · line 254 · saves 10 B

- Canonical: TTPT/LDAF roles (§19, §33.9)
- Non-canonical site: §27.6 admission court
- Check: No Why, algorithm, type, threshold or outcome removed; the TTPT/LDAF roles stay.

Current:

```text
(the sole Southern anchor;
  LDAF a VAL stream, ADJ X4-1)
```

Replacement:

```text
(the sole Southern anchor;
  LDAF a VAL stream)
```

**P4-10** · history · line 262 · saves 8 B

- Canonical: ADR-GYM-10 (§27.3) cited in place
- Non-canonical site: §27.6 joint scenario spec
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-GYM-10 carries the decision and its anchors.

Current:

```text
**Joint scenario spec** (ADJ X6; ADR-GYM-10)
```

Replacement:

```text
**Joint scenario spec** (ADR-GYM-10)
```

**P4-11** · history · line 265 · saves 11 B

- Canonical: §27.3 ADR-GYM-11 (same ruling tag)
- Non-canonical site: §27.6 markets bullet
- Check: No Why, algorithm, type, threshold or outcome removed; the market-condition decision is ADR-GYM-11.

Current:

```text
with no calibration claim (ADJ X3-3). In
```

Replacement:

```text
with no calibration claim. In
```

**P4-12** · history · line 312 · saves 11 B

- Canonical: §27.3 ADR-GYM-03 (same ruling tag, BL-4 arm)
- Non-canonical site: §27.8 baseline table, BL-4 row
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-GYM-03 decides the open-loop arm.

Current:

```text
| lawful open-loop arm (ADJ X1-2) |
```

Replacement:

```text
| lawful open-loop arm |
```

**P4-13** · history · line 318 · saves 2 B

- Canonical: §16.8 GATE-SCHED-SOLVE-01 (P3A)
- Non-canonical site: §27.8 BL-6 sentence
- Check: No Why, algorithm, type, threshold or outcome removed; the M2 re-gate is GATE-SCHED-SOLVE-01 (≤ 250 blocks, months 9–12); B4-SOLVE is the Brenner-era name.

Current:

```text
until B4-SOLVE re-gates at M2 (ADJ X3-1).
```

Replacement:

```text
until GATE-SCHED-SOLVE-01 (M2, §16.8).
```

**P4-14** · history · line 375 · saves 11 B

- Canonical: §27.3 ADR-GYM-08 (same ruling tag)
- Non-canonical site: §27.10 lanes table, Live row
- Check: No Why, algorithm, type, threshold or outcome removed; the live-lane cap and power stay in §27.10 and §27.14.

Current:

```text
| descriptive conformance (ADJ X1-7) |
```

Replacement:

```text
| descriptive conformance |
```

**P4-15** · duplicate · line 510 · saves 45 B

- Canonical: §27.20 GATE-GYM-TV-01 (P4)
- Non-canonical site: §27.13 PX-17 test clause
- Check: No Why, algorithm, type, threshold or outcome removed; GATE-GYM-TV-01 states "PX-01, PX-02 and PX-17 score below the strongest baseline in ≥ 95% of worlds".

Current:

```text
Defeat: a feasible continuation.
  Test: it scores below the strongest baseline in ≥ 95% of worlds.
```

Replacement:

```text
Defeat: a feasible continuation.
  Test: GATE-GYM-TV-01.
```

**P4-16** · history · line 620 · saves 10 B

- Canonical: INV-P3 stays as the anchor
- Non-canonical site: §27.17 INV-GYM-12
- Check: No Why, algorithm, type, threshold or outcome removed; INV-P3 remains.

Current:

```text
(INV-P3; ADJ X1-9).
```

Replacement:

```text
(INV-P3).
```

**P4-17** · history · line 680 · saves 11 B

- Canonical: §27.3 ADR-GYM-08 (same ruling tag)
- Non-canonical site: §27.20 power register lead-in
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-GYM-08 carries the ruling anchor.

Current:

```text
(the single statement, ADJ X1-10; DERIVATION,
```

Replacement:

```text
(the single statement; DERIVATION,
```

**P4-18** · duplicate · line 698 · saves 37 B

- Canonical: §27.20 power register "(floor 80)" and ADR-GYM-08 "80 pairs a floor" (P4)
- Non-canonical site: §27.20 power register, last sentence
- Check: No Why, algorithm, type, threshold or outcome removed; the 80-pair floor is stated two sentences earlier in the same paragraph and in ADR-GYM-08.

Current:

```text
 B5's R ≥ 80 is a floor (ADJ X4-4).
```

Replacement: *(delete)*

**P4-19** · history · line 710 · saves 11 B

- Canonical: §27.12 BitwisePortable KA worlds (P4)
- Non-canonical site: §27.20 GATE-GYM-KA-01
- Check: No Why, algorithm, type, threshold or outcome removed; the gate keeps its pass condition.

Current:

```text
BitwisePortable on both targets (ADJ X4-6);
```

Replacement:

```text
BitwisePortable on both targets;
```

**P4-20** · restatement · line 855 · saves 247 B

- Canonical: App. A.2 rows H-B7-A…F and App. B #5 (PA/PB)
- Non-canonical site: §28.2 Verdicts on method (whole paragraph)
- Check: No Why, algorithm, type, threshold or outcome removed; App. A.2 states each H-B7 outcome (keep envelope/token, mandates, Real killed/Sim kept, line release, whole-chain); §28.5 cites IW-05 for the ladder.

Current:

```text
The H-B7-A…F and IW-05 verdicts are App. A.2's and App. B's. Their homes here: mining's envelope, exits, refusals
and token kept; class mandates for bounded classes only; Real autonomy killed, Sim autonomy with authority load;
plan line release with reservations; whole-chain delegation scores; IW-05's A0–A3 merged into ladder L0–L4.
```

Replacement:

```text
The H-B7-A…F and IW-05 verdicts, and where each lands in §28, are App. A.2's and App. B's.
```

**P4-21** · history · line 861 · saves 10 B

- Canonical: spine §S7.9 stays as the anchor
- Non-canonical site: §28.3 ADR-AUTH-01 heading
- Check: No Why, algorithm, type, threshold or outcome removed; the spine anchor remains.

Current:

```text
(spine §S7.9; ADJ X5-1).
```

Replacement:

```text
(spine §S7.9).
```

**P4-22** · history · line 893 · saves 11 B

- Canonical: X5 D stays in its Why
- Non-canonical site: §28.3 ADR-AUTH-08 heading
- Check: No Why, algorithm, type, threshold or outcome removed; the Why keeps the X5 D anchor.

Current:

```text
**ADR-AUTH-08. The whole-chain score is the default** (ADJ X5-6); role
```

Replacement:

```text
**ADR-AUTH-08. The whole-chain score is the default**; role
```

**P4-23** · restatement · line 950 · saves 84 B

- Canonical: §28.16 GATE-PROMOTE dispatch arithmetic, *Rule* (D-13) and KILL-AUTH-MANDATE (P4)
- Non-canonical site: §28.5 paragraph after the class table
- Check: No Why, algorithm, type, threshold or outcome removed; §28.16 keeps the n per δ, the $1.50/t-or-pooling rule and the "fires by arithmetic alone" kill outcome.

Current:

```text
so it is unmandatable (ADJ X3-6); even with both, one FS-1 owner cannot promote a dispatch mandate
within 12 months unless the effect is ≥ $1.50/t or owners pool (§28.16; D-13).
```

Replacement:

```text
so it is unmandatable; even with both, §28.16's
pilot arithmetic and dispatch rule (D-13) bind.
```

**P4-24** · restatement · line 1072 · saves 60 B

- Canonical: §28.13 INV-AUTH-17 (P4)
- Non-canonical site: §28.8 per-class veto windows bullet
- Check: No Why, algorithm, type, threshold or outcome removed; INV-AUTH-17 states the not-mandatable rule; the 6-hour example and 326/324 stay.

Current:

```text
- **Per-class veto windows** (X5 B): a class whose quotes expire before its window ends is not mandatable, so a
  6-hour
```

Replacement:

```text
- **Per-class veto windows** (X5 B; INV-AUTH-17): a
  6-hour
```

**P4-25** · restatement · line 1151 · saves 226 B

- Canonical: §7.3 ADR-CLAIM-05 (P2); INV-AUTH-9 (§28.13, P4)
- Non-canonical site: §28.12 Assertion sentence
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-CLAIM-05 states disjoint Value/Selection roots, the registered source rule, the 95% tolerance, 215/236 and NL-2.

Current:

```text
Agent output stays an `Assertion` (§7.3 ADR-CLAIM-05):
adoption appends authority to its `ClaimAssessment`, never class; only independent reconstruction (disjoint Value
and Selection roots, a registered source rule, the 95% tolerance; FFOREST-REF-215, 236) yields a separate `Derived`
claim, and NL-2 caps anything with a Value or Selection edge to the assertion.
```

Replacement:

```text
Agent output stays an `Assertion`; adoption, independent
reconstruction (215, 236) and the NL-2 cap are §7.3 ADR-CLAIM-05's (INV-AUTH-9).
```

**P4-26** · history · line 1176 · saves 11 B

- Canonical: §28.3 ADR-AUTH-04 (same ruling tag)
- Non-canonical site: §28.13 INV-AUTH-14
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-AUTH-04 carries the decision.

Current:

```text
exceed a line (ADJ X5-2); a lease
```

Replacement:

```text
exceed a line; a lease
```

**P4-27** · history · line 1178 · saves 13 B

- Canonical: §28.3 ADR-AUTH-05 (same ruling tag)
- Non-canonical site: §28.13 INV-AUTH-15
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-AUTH-05 carries the decision.

Current:

```text
closes only on evidence
  (ADJ X5-3).
```

Replacement:

```text
closes only on evidence.
```

**P4-28** · history · line 1243 · saves 11 B

- Canonical: §28.3 ADR-AUTH-04 (same ruling tag)
- Non-canonical site: §28.16 GATE-AUTH-02
- Check: No Why, algorithm, type, threshold or outcome removed; ADR-AUTH-04 cites GATE-AUTH-02.

Current:

```text
without further authority (ADJ X5-2).
```

Replacement:

```text
without further authority.
```

**P4-29** · history · line 1250 · saves 11 B

- Canonical: §28.3 ADR-AUTH-05 (same ruling tag)
- Non-canonical site: §28.16 GATE-EFFECT-01
- Check: No Why, algorithm, type, threshold or outcome removed; pass conditions unchanged.

Current:

```text
(FFOREST-REF-328 otherwise) (ADJ X5-3).
```

Replacement:

```text
(FFOREST-REF-328 otherwise).
```

**P4-30** · history · line 1256 · saves 11 B

- Canonical: §28.3 ADR-AUTH-06 (same ruling tag)
- Non-canonical site: §28.16 GATE-REVIEW-01
- Check: No Why, algorithm, type, threshold or outcome removed; pass conditions and binomial arithmetic unchanged.

Current:

```text
pending and never authorizes (ADJ X5-4).
```

Replacement:

```text
pending and never authorizes.
```

**P4-31** · history · line 1268 · saves 10 B

- Canonical: §28.3 ADR-AUTH-07 (same ruling tag)
- Non-canonical site: §28.16 GATE-LEAK-01
- Check: No Why, algorithm, type, threshold or outcome removed; the Appendix F pointer remains.

Current:

```text
(ADJ X5-5; Appendix F.3–F.4).
```

Replacement:

```text
(Appendix F.3–F.4).
```

**P4-32** · history · line 1284 · saves 50 B

- Canonical: spine §S1 (names); OPEN register §39
- Non-canonical site: §28.17 heading
- Check: No Why, algorithm, type, threshold or outcome removed; a closed design question is history; the crosswalk label stays.

Current:

```text
### 28.17 OPEN (crosswalk OPEN-B7-n; the prefix question B7-9 is closed by spine §S1)
```

Replacement:

```text
### 28.17 OPEN (crosswalk OPEN-B7-n)
```

**P4-33** · history · line 1288 · saves 8 B

- Canonical: OPEN-AUTH-1 item text
- Non-canonical site: §28.17 OPEN-AUTH-1 row
- Check: No Why, algorithm, type, threshold or outcome removed; the default and owner are unchanged.

Current:

```text
(Ed25519, ADJ X2)
```

Replacement:

```text
(Ed25519)
```

**P4-34** · restatement · line 1302 · saves 75 B

- Canonical: §28.16 GATE-PROMOTE "(L2 → L3; deployment only)" and *Rule* (D-13) (P4)
- Non-canonical site: §28.18 first sentence
- Check: No Why, algorithm, type, threshold or outcome removed; §28.16 already scopes the dispatch rule to "a separately authorized deployment".

Current:

```text
Real stays closed (ADR-AUTH-01); D-13's dispatch thresholds govern only a separately authorized deployment.
```

Replacement:

```text
Real stays closed (ADR-AUTH-01).
```

**P4-35** · restatement · line 1312 · saves 67 B

- Canonical: §31.4 atlas row `fforest-cli` (P5A)
- Non-canonical site: §29.1 crate home
- Check: No Why, algorithm, type, threshold or outcome removed; §31.4 lists verbs (from registries/verbs.toml), envelope and robot_docs.

Current:

```text
Crate home:
`fforest-cli` (`verbs`, generated from `registries/verbs.toml`; `envelope`; `robot_docs`), plus `fforest-mcp` in
its own closure from M2.
```

Replacement:

```text
Crate home:
`fforest-cli` (§31.4), plus `fforest-mcp` in its own closure from M2.
```

**P4-36** · restatement · line 1314 · saves 27 B

- Canonical: §0.4 condition 7 (P01_lead)
- Non-canonical site: §29.1 "serves" sentence
- Check: No Why, algorithm, type, threshold or outcome removed; §0.4 states "(7) a fresh agent can use it from fforest robot-docs alone"; the pointer now stays inside the plan.

Current:

```text
and spine §S5 item 7:
a fresh agent can use a capability from `fforest robot-docs` alone.
```

Replacement:

```text
and §0.4 condition 7
(usable from `fforest robot-docs` alone).
```

**P4-37** · restatement · line 1326 · saves 216 B

- Canonical: App. A.2 rows H-B7-A, H-B7-E; App. B #5, #11 (PA/PB)
- Non-canonical site: §29.2 Verdicts on method (whole paragraph)
- Check: No Why, algorithm, type, threshold or outcome removed; App. A.2 gives H-B7-A (envelope, exits, refusals kept) and H-B7-E (CLI canonical, MCP sidecar); §29.8 keeps the briefs falsifier.

Current:

```text
The H-B7-A, H-B7-E, IW-11 and IW-05 verdicts are App. A.2's and App. B's: mining's envelope, exits and
refusals-with-fix adopted as FMT-ENV-1's base; MCP-first killed for an optional sidecar; briefs, why and whatif
adopted with a falsifier arm (§29.8); Operating Plan verbs merged into §26 and §27. Mining's four-field registry is
rejected for FA-grade FMT-VERBS-1, and mining GATE-ROBOT-01 and B5 GATE-FF-ROBOT-01 are replaced by GATE-AGENT-01
(ADJ X4-10).
```

Replacement:

```text
The H-B7-A, H-B7-E, IW-11 and IW-05 verdicts, and where each lands in §29, are App. A.2's and App. B's. Mining's
four-field registry is rejected for FA-grade FMT-VERBS-1, and GATE-AGENT-01 replaces mining GATE-ROBOT-01 and B5
GATE-FF-ROBOT-01.
```

**P4-38** · history · line 1353 · saves 11 B

- Canonical: X5 F stays as the anchor
- Non-canonical site: §29.3 ADR-SURF-06 heading
- Check: No Why, algorithm, type, threshold or outcome removed; X5 F and B7 T4 remain the anchors.

Current:

```text
(ADJ X4-10; X5 F).
```

Replacement:

```text
(X5 F).
```

**P4-39** · restatement · line 1386 · saves 657 B

- Canonical: App. H.1 rows (PH_appendixH_lead); §30.5 (P5A), §14.7 (P3A), §26.11 and §17 (P3B) verb rows
- Non-canonical site: §29.4 registry-index paragraph
- Check: No Why, algorithm, type, threshold or outcome removed; H.1 rows name each listed file's owner (and give refusals.toml to §11/App. I, which this text contradicted); the other verbs are defined in their owning sections and listed again in §29.7. [Lead amendment: rewrapped so no code span breaks across lines.]

Current:

```text
App. H.1 indexes every registry file with its owner: Part IV's `registries/refusals.toml`,
`registries/action_classes.toml`, `registries/signature_acts.toml`, `registries/sod_policy.toml` (§28.9),
`registries/baselines.toml`, `registries/truth_families.toml` (§27.6) and `registries/tasks.toml` (FMT-TASK-1,
§27.4); P5B's `mill_events.toml` (§33.8) and `mirror_identity.toml` (§33.7); P5A's
`card_conventions.toml` (FMT-CARDCONV-1, §32.5). The registry carries P5A §30.5's `fforest data exchange promote`
(mirror role only, staged → `exchange/`, `mcp.excluded`); P3B §26.11's `plan list|show|status`, `plan packet` and
`decision card list` as `id_discovery` targets for plan and card ids; `forest inventory voi` and `decision voi`
(`--card --measurement --stands`, `async_job`, refusals 714 and 715); and `woodflow buck`'s `--from-stdin`.
```

Replacement:

```text
App. H.1 indexes every registry file with its owner. Plan and card ids resolve through P3B §26.11's
`plan list|show|status`, `plan packet` and `decision card list` as `id_discovery` targets.
```

**P4-40** · restatement · line 1395 · saves 82 B

- Canonical: §15.3–§15.4 ElicitationRecord / FMT-ELICIT-1 (P3A)
- Non-canonical site: §29.4 Elicited-card sentence tail
- Check: No Why, algorithm, type, threshold or outcome removed; the enforcement rule stays here; FMT-ELICIT-1 and the protocol registry are §15.3–§15.4's.

Current:

```text
enters an `ElicitationRecord`
(FMT-ELICIT-1) under a row of P3A's elicitation-protocol registry (§15.3, §15.4, §15.7).
```

Replacement:

```text
enters an `ElicitationRecord`
(§15.4).
```

**P4-41** · restatement · line 1455 · saves 114 B

- Canonical: §11.4 `Refusal` struct (fix_cmd, requires_input comments) (P2)
- Non-canonical site: §29.7 opening paragraph
- Check: No Why, algorithm, type, threshold or outcome removed; §11.4 defines fix_cmd as runnable by the receiving role at the active milestone or None, and requires_input as what it lacks or the role that must act; GATE-ENV-01 (c) still tests it.

Current:

```text
imported text (INV-AUTH-8), and runnable by the receiving principal at the active milestone; otherwise it is null
and `requires_input` names the missing argument or the role that must act.
```

Replacement:

```text
imported text (INV-AUTH-8), with §11.4's null and `requires_input` cases.
```

**P4-42** · duplicate · line 1563 · saves 55 B

- Canonical: §29.2 (P4), kept there once
- Non-canonical site: §29.12 GATE-AGENT-01 lead-in
- Check: No Why, algorithm, type, threshold or outcome removed; §29.2 keeps the GATE-FF-ROBOT-01 lineage once.

Current:

```text
**GATE-AGENT-01** (B7 design merged with B5 GATE-FF-ROBOT-01; ADJ X4-10). A fresh
```

Replacement:

```text
**GATE-AGENT-01**. A fresh
```

### P5A.md — §30–§32, §34 (7 findings, 272 B)

**P5A-01** · history · line 62 · saves 13 B

- Canonical: §30.12 OPEN-SUB-RIDER row (P5A)
- Non-canonical site: §30.3 ADR-SUB-09 bold decision line
- Check: Ruling ids only; decision, Why and Rejected lines unchanged.

Current:

```text
(OPEN-SUB-RIDER, D-14), with a safe default (§30.7);
  M0 exits without it (R-08).**
```

Replacement:

```text
(OPEN-SUB-RIDER), with a safe default (§30.7);
  M0 exits without it.**
```

**P5A-02** · history · line 183 · saves 14 B

- Canonical: §30.12 OPEN-SUB-RIDER row (P5A)
- Non-canonical site: §30.7 heading
- Check: Heading tag only; no content.

Current:

```text
### 30.7 The licence rider (ruling D-14)
```

Replacement:

```text
### 30.7 The licence rider
```

**P5A-03** · restatement · line 190 · saves 58 B

- Canonical: §30.12 OPEN-SUB-RIDER row and §30.3 ADR-SUB-09 (P5A)
- Non-canonical site: §30.7 "Owner decision" bullet (lead-in)
- Check: Deadline, non-gating status and doctor reporting stay in the OPEN row and ADR-SUB-09; the default text is kept here.

Current:

```text
- **Owner decision (OPEN-SUB-RIDER), due M0, not gating M0 exit** (`fforest doctor` reports it; R-08). Default: ship
  with the rider
```

Replacement:

```text
- **Default while OPEN-SUB-RIDER is open (§30.12).** Ship
  with the rider
```

**P5A-04** · duplicate · line 259 · saves 29 B

- Canonical: Spine §S10 sub-blocks as generated in App. I (PI_appendixI_lead), incl. retired 521, 560–562 rows
- Non-canonical site: §30.9 refusals preface (5xx allocation)
- Check: P5A-owned allocation kept; other parts' blocks and the 521/560–562 retirements are App. I rows.

Current:

```text
5xx (spine §S10): 501–514 P3C §25; 515–529 §30–§31; 530–549 §32; 550–559 P5B (553); 560–569 FA link (563;
560–562 retired into P3C 505/506); 570–579 MCP transport (P4 §29.9); 580–599 reserved. Numbers are never reissued
(521 is P5B's 269).
```

Replacement:

```text
P5A's 5xx sub-blocks (the others: spine §S10, App. I): 515–529 §30–§31; 530–549 §32; 560–569 FA link (563);
570–579 MCP transport (P4 §29.9); 580–599 reserved. Numbers are never reissued; App. I maps the retired ones.
```

**P5A-05** · history · line 323 · saves 14 B

- Canonical: §30.12 OPEN-SUB-RIDER row (P5A)
- Non-canonical site: §30.12 OPEN-SUB-RIDER row
- Check: Ruling ids only; question, owner, deadline and default unchanged.

Current:

```text
in particular the agent-operated gym (D-14) | owner (`LICENSE:3` [U: same person]) | M0; not an exit gate (R-08) |
```

Replacement:

```text
in particular the agent-operated gym | owner (`LICENSE:3` [U: same person]) | M0; not an exit gate |
```

**P5A-06** · duplicate · line 508 · saves 76 B

- Canonical: §31.8 "Slot 12 needs a signed allowlist amendment" and the OPEN-SCOPE-1 row (P5A)
- Non-canonical site: §31.11 closing sentence
- Check: Slot-12 amendment rule stays in §31.8 and the default (unused) in the OPEN row; the no-claim is kept.

Current:

```text
The atlas is an unlock list. OPEN-SCOPE-1 consumes the spare slot only through a signed scope amendment.
```

Replacement:

```text
The atlas is an unlock list.
```

**P5A-07** · duplicate · line 588 · saves 68 B

- Canonical: §32.10 INV-CARD-1 (P5A)
- Non-canonical site: §32.5 "Pin." bullet, last sentence
- Check: INV-CARD-1 states landed-only reads and the labelled twin; sync and BLAKE3 steps kept.

Current:

```text
Only bundles landed at
  the pin are read; a pack in review is served by its labelled twin (INV-CARD-1).
```

Replacement:

```text
INV-CARD-1 governs
  unlanded packs.
```

### P5B.md — §33, App. E–F (38 findings, 5,454 B)

**P5B-01** · restatement · line 19 · saves 183 B

- Canonical: §33.8 MVC-0/1/2 table (P5B)
- Non-canonical site: §33.1 decisions served, item 2 (CAL/VAL)
- Check: Corpus contents stay in the §33.8 MVC table and App. E rows; every E anchor is kept; no Why/algorithm/type/outcome.

Current:

```text
2. **Model admission and retrospective validation (CAL/VAL).** Supplies frozen, hashed FIADB state SQLite snapshots
   with explicit `EVALID`s (E252–E254), USFS RDA plantation trials (R6 §1.4), TPO wood flows (E261), BC ground plots
   and 2026 Appraisal Manuals (E264), and MTBS/NBAC/CanLaD disturbance records (E266, E273) to the remeasurement court
   (IW-02) and calibration gates.
```

Replacement:

```text
2. **Model admission and retrospective validation (CAL/VAL).** Supplies the pinned MVC-0/1 corpora (§33.8;
   E252–E254, E261, E264, E266, E273) to the remeasurement court (IW-02) and calibration gates.
```

**P5B-02** · restatement · line 23 · saves 236 B

- Canonical: §33.9 lane table (P5B) and §10.4 lane table (P2)
- Non-canonical site: §33.1 decisions served, item 3 (DRV/VAL resolvers)
- Check: Lane list, lags and uses stay in §33.9 and §10.4; all anchors kept; nothing protected lost.

Current:

```text
3. **Forward-only real-world resolution (DRV/VAL, INV-P4).** Captures tamper-evident, first-publication snapshots of
   public resolvers — East Texas TTPT (E289, C058), Louisiana LDAF (E263, C100), WA DNR and BCTS public auctions
   (E264, C062), FIA annual remeasurement panels (C052, C057), FRED `WPU0811` and housing starts (`HOUST` [U], E275),
   Federal Register AD/CVD and Section 232 notices (E268, E290–E292), and LANDFIRE/NBAC disturbance releases (C060) —
   for register-before-resolve scoring (IW-08, IW-09).
```

Replacement:

```text
3. **Forward-only real-world resolution (DRV/VAL, INV-P4).** Captures tamper-evident first-publication snapshots
   of the §33.9 resolver lanes (P2 §10.4; E263, E264, E268, E275, E289, E290–E292, C052, C057, C058, C060, C062,
   C100) for register-before-resolve scoring (IW-08, IW-09).
```

**P5B-03** · restatement · line 28 · saves 195 B

- Canonical: §33.3 ADR-DATA-01, -05, -06, -10 (P5B)
- Non-canonical site: §33.1 decisions served, item 4 (boundary control)
- Check: Each blocked class, with its E anchor, is stated in its ADR (E276–E283, E293, E282, E284, E270–E271, E066); no ADR text touched.

Current:

```text
4. **Legal, licensing, and epistemic boundary control.** Blocks paid-data taint (E276–E283), statutory re-identification
   (7 U.S.C. § 2276, E293), PII leaks (E282), Indigenous non-attribution breaches (E284), absence-as-zero coercion
   (E270–E272), and silent stand-in fallbacks (E066) before any byte reaches a corpus or export.
```

Replacement:

```text
4. **Legal, licensing, and epistemic boundary control.** Enforces ADR-DATA-01, -05, -06 and -10 before any byte
   reaches a corpus or export.
```

**P5B-04** · duplicate · line 34 · saves 257 B

- Canonical: App. E.2 IDS row, E.3 NHD / Storm Events / FIRMS / EPA GHGRP rows (P5B)
- Non-canonical site: §33.1 base rates, "Federal data erosion" bullet
- Check: E269 (stated only here) kept; each other loss and date is on its App. E row; ADR-DATA-04 Why still resolves via §33.1.

Current:

```text
- **Federal data erosion is active, not hypothetical.** USDA's 2026-03-31 Forest Service restructuring exposes roughly
  one third of FIA staff across ~57 of 77 research facilities (E269); 2025 IDS aerial flights covered `< 25%` of normal
  California area and stopped in the Eastern Region in 2023 (E270); Suomi-NPP VIIRS active-fire ended 2026-11-02 with
  Terra/Aqua MODIS ending in 2027 (E271); NHD retired 2023-10-01 and NOAA retired Billion-Dollar Disasters in 2025
  (E272); EPA proposed removing GHGRP Subpart AA (pulp/paper) in September 2025 (E275).
```

Replacement:

```text
- **Federal data erosion is active, not hypothetical.** USDA's 2026-03-31 Forest Service restructuring exposes roughly
  one third of FIA staff across ~57 of 77 research facilities (E269); the IDS, VIIRS/MODIS, NHD, Billion-Dollar
  Disasters and GHGRP AA losses are on their App. E rows (E270–E275).
```

**P5B-05** · restatement · line 117 · saves 86 B

- Canonical: §14.3 ADR-GROW-11 (P3A)
- Non-canonical site: §33.3 ADR-DATA-08 decision text (truth-member clause)
- Check: Data-lane posture, Why and Rejected lines untouched; ADR-GROW-11 states M-FVS-SN primary and the surrogate as KILL-GROW-LIFT fallback.

Current:

```text
; inside the sealed gym truth family `M-FVS-SN` (§14) is primary and
  `FVS-SN-Surrogate@digest` enters only under KILL-GROW-LIFT.
```

Replacement:

```text
; the truth-member rule is P3A ADR-GROW-11's.
```

**P5B-06** · duplicate · line 123 · saves 78 B

- Canonical: §33.4 FMT-DIALECT-1 paragraph (P5B)
- Non-canonical site: §33.3 ADR-DATA-09 decision text (dialect row fields)
- Check: Decision (quarantine plus dialect registry), Why and Rejected lines untouched; the field list stays in §33.4.

Current:

```text
a `registries/dialects.toml` row
  fixing vendor, export version, and per column unit, basis, support, CRS and time zone (FMT-DIALECT-1),
```

Replacement:

```text
a `registries/dialects.toml` row
  (FMT-DIALECT-1, §33.4),
```

**P5B-07** · duplicate · line 138 · saves 182 B

- Canonical: §33.1 first paragraph (P5B)
- Non-canonical site: §33.4 opening paragraph
- Check: The type list and closure rule stay in §33.1; the no-sibling-type rule is kept; no type or algorithm lost.

Current:

```text
Persisted S0 data-contract types live in `fforest-core::data_contract` (zero `fsqlite` or `asupersync` types, INV-P7,
B1 P-4), while mirror execution, firewall enforcement, dialect parsing, and corpus compilation live in `fforest-ingest`
inside the `ingest/` workspace (PLAN_SPINE §S9).
```

Replacement:

```text
S0 data-contract types hold no `fsqlite` or `asupersync` type (INV-P7, B1 P-4); crate homes are §33.1's.
```

**P5B-08** · restatement · line 290 · saves 1,012 B

- Canonical: §33.6 refusal table, triggers and exits of 251–261, 264–266, 270 (P5B)
- Non-canonical site: §33.5 guard table (G-DATA-LIC … G-DATA-QUAR)
- Check: Every guard id, code, cross-part code and the quarantine fixture are kept; conditions and exits stay in §33.6.

Current:

```text
| Guard | Condition blocked | Action & refusal |
|---|---|---|
| G-DATA-LIC | Ingest of any `T4Banned` source, linking T3 copyleft code, raw T3 export, or exporting T2 without FMT-NOTICE-1 | Refuse (FFOREST-REF-251, 253, 264, exit 7) |
| G-DATA-CONF | FIA `PLT_CN`-to-pixel/parcel join or TPO/NWOS inversion (7 U.S.C. § 2276), unstripped parcel PII token, real-company/Nation synthetic label, or missing OCAP token | Refuse (FFOREST-REF-252, 265, 266, exit 7); missing OCAP token → P3C FFOREST-REF-410 (exit 7) |
| G-DATA-ABS | Coercing unflown IDS, GEDI `> 51.6°N`, missing `forprod`, or LDAF `*` cells to numeric 0 | Refuse (FFOREST-REF-254, exit 3) |
| G-DATA-OBS | Treating TreeMap pixel, FSim, NIDRM, or VDYP output as `Measured` observation or single-pixel truth | Refuse (FFOREST-REF-255 / 256, exit 3) |
| G-DATA-VINT | Missing or cross-group EVALID, unpinned snapshot, conflicting release rule, or mixed NSVB editions | 257 for EVALID, 258 for missing pin, 270 for conflict, P2 113 for incompatible editions |
| G-DATA-SYNTH | Submitting a `synthetic: true` corpus or oracle-lane `Transferred` Landbase to a real-data reconciliation or area-certification gate | Refuse (FFOREST-REF-259, exit 8) |
| G-DATA-QUAR | Unregistered dialect column, dropped rows or row-conservation mismatch (105/106 for basis pooling) | Refuse with 260 (exit 3) or 261 (exit 8); `quarantine_one_each` has one emitted, one Redacted and one NotObservable row; planted loss returns 261 |
```

Replacement:

```text
Each guard blocks the §33.6 triggers of its codes (exits there): G-DATA-LIC 251, 253, 264; G-DATA-CONF 252, 265,
266, and a missing OCAP token is P3C FFOREST-REF-410 (exit 7); G-DATA-ABS 254; G-DATA-OBS 255, 256; G-DATA-VINT
257, 258, 270, and mixed NSVB editions are P2 113; G-DATA-SYNTH 259; G-DATA-QUAR 260, 261, and basis pooling is
P2 105/106. Fixture `quarantine_one_each` has one emitted, one Redacted and one NotObservable row; planted loss
returns 261.
```

**P5B-09** · duplicate · line 373 · saves 72 B

- Canonical: §33.3 ADR-DATA-04 and §33.4 MirrorReceipt (P5B)
- Non-canonical site: §33.8 "Week-1 mirror" paragraph, recording sentence
- Check: ADR-DATA-04 and MirrorReceipt list the recorded fields; the pending (268) and custody rules kept.

Current:

```text
Record each original URL, release, retrieval and content/terms SHA-256. Mark
```

Replacement:

```text
Mark
```

**P5B-10** · duplicate · line 380 · saves 40 B

- Canonical: §33.3 ADR-DATA-07 (P5B)
- Non-canonical site: §33.8 MVC table, MVC-0 row (3DEP cell)
- Check: ADR-DATA-07 states MVC-0 DEM-only with a synthetic cruise model; dataset kept in the row.

Current:

```text
3DEP 30 m/10 m DEM (no lidar/CHM; synthetic cruise obs model, ADJ X4 #7)
```

Replacement:

```text
3DEP 30 m/10 m DEM (ADR-DATA-07)
```

**P5B-11** · restatement · line 456 · saves 218 B

- Canonical: §10.3 ADR-FCST-04 and §10.6 ResolutionOrder (P2)
- Non-canonical site: §33.9 WP-08 settlement paragraph
- Check: KAT values, idempotency, receipt rule and refusal codes kept; the aggregation algorithm stays in ADR-FCST-04.

Current:

```text
Run WP-08 on the frozen due roster ordered by P2 ResolutionOrder. Use its registered CRPS, Interval, Brier
or AuctionOutcome plus LossSpan. Aggregate normalized paired baseline-minus-candidate losses equally within each final
block and update once per distinct lane/block/roster digest. Carry slot states and claim/resolution refs in
the ledger receipt; a duplicate import returns the existing receipt. For missing slots use the registered
worst improvement (loss lower minus upper), never remove them. Keep Void/Redacted and revision counts
separate under P2 §10.3/§10.6. KAT `campaign_two_blocks`: Brier paired losses (1,0) plus one missing slot
yield 0 in the first block; a single (1,0) yields 1 in the next. A restatement never advances either monitor;
model prior → 256; outside LossSpan → 231. P2 owns all cadence-independent n_eff, MDE and eligibility math.
```

Replacement:

```text
Run WP-08 on the frozen due roster in P2 `ResolutionOrder`. P2 ADR-FCST-04 and §10.6 own the scoring rules (CRPS,
Interval, Brier, AuctionOutcome; LossSpan), block update, missing-slot rule, Void/Redacted and revision counts, n_eff, MDE and eligibility; update once per
distinct lane/block/roster digest. Carry slot states and claim/resolution refs in the ledger receipt; a duplicate
import returns the existing receipt. KAT `campaign_two_blocks`: Brier paired losses (1,0) plus one missing slot
yield 0 in the first block; a single (1,0) yields 1 in the next. A restatement never advances either monitor;
model prior → 256; outside LossSpan → 231.
```

**P5B-12** · duplicate · line 471 · saves 33 B

- Canonical: §33.3 ADR-DATA-02 (P5B)
- Non-canonical site: §33.9 lane table, TTPT & LDAF row (last sentence)
- Check: ADR-DATA-02 states LDAF as VAL-only with Redacted cells and native units; TTPT lag facts kept.

Current:

```text
 LDAF stays VAL in native units with Redacted cells. |
```

Replacement:

```text
 LDAF: ADR-DATA-02. |
```

**P5B-13** · duplicate · line 473 · saves 43 B

- Canonical: §10.4 Revisions bullet, "PPI and HOUST forecast 1 and 3 releases ahead" (P2)
- Non-canonical site: §33.9 lane table, BLS PPI & Census starts row
- Check: Horizon rule stays in §10.4; archive, comparison and revision (270) rules kept.

Current:

```text
| **BLS PPI & Census starts** | Register forecasts 1 and 3 releases ahead. Archive
```

Replacement:

```text
| **BLS PPI & Census starts** | Archive
```

**P5B-14** · duplicate · line 474 · saves 61 B

- Canonical: §10.4 lane table, Federal Register AD/CVD row (P2)
- Non-canonical site: §33.9 lane table, Federal Register AD/CVD & §232 row
- Check: Count (≤ 2 in 24 mo) and descriptive use stay in §10.4; anchors E268, E290–E292 kept in the row.

Current:

```text
| Per final action (`≤ 2` actions in 24 mo); each final action resolves one registered interval forecast of the duty/tariff rate; descriptive only, never a gate. |
```

Replacement:

```text
| Pin each final action at publication; count and use: P2 §10.4 (descriptive interval, never a gate). |
```

**P5B-15** · restatement · line 494 · saves 154 B

- Canonical: §38.1 PM mapping and §38.2 RISK-03, RISK-07, RISK-08 (P6_lead)
- Non-canonical site: §33.10 "Pre-mortem hooks" bullet
- Check: Causes, triggers and responses stay in §38.2; ADR-DATA-03/04 carry the local countermeasures; no outcome lost. [Lead amendment: keeps FFOREST-REF-262, whose only citation this is.]

Current:

```text
- **Pre-mortem hooks (definitions in P6 §38.1):** PM-4 (federal data erosion, paywall laundering, or 7 U.S.C. § 2276
  breach → M0 Week-1 mirror + GATE-DATA-01/02) and PM-6 (Southern clock never powers, ADJ X4 #3, C100 → per-domain
  reporting, FFOREST-REF-262, P2 226, pooled FIA panels, and WA DNR/BCTS auction lane).
```

Replacement:

```text
- **Pre-mortem hooks:** PM-4 (RISK-07, RISK-08) and PM-6 (RISK-03; per-domain reporting, FFOREST-REF-262),
  §38; the data-lane responses are ADR-DATA-03 and ADR-DATA-04.
```

**P5B-16** · duplicate · line 502 · saves 43 B

- Canonical: §33.10 KILL-DATA-01 fallback (P5B)
- Non-canonical site: §33.11 OPEN-DATA-1 fail-closed default
- Check: Fallback text stays on the KILL-DATA-01 row; the default still names its action.

Current:

```text
| Trigger KILL-DATA-01 (East-TX-only first; pooled Gulf South FIA if TX FIA fails). |
```

Replacement:

```text
| Trigger KILL-DATA-01 and its fallback. |
```

**P5B-17** · restatement · line 517 · saves 127 B

- Canonical: §33.8 Paywall Proxy Ledger (P5B)
- Non-canonical site: §33.12 "No paid market-data parity" bullet
- Check: The no-claim is kept; the proxy list and caps stay in §33.8.

Current:

```text
- **No paid market-data parity.** Free proxies (TTPT, `WPU0811`, bottom-up cut-and-haul, `AnalogMillUniverse`) do not
  replicate Timber Mart-South, Forest2Market, Random Lengths, Forisk, or NCREIF; gaps remain explicitly
  `ModelledUncalibrated`, `Estimated`, or `Indeterminate`.
```

Replacement:

```text
- **No paid market-data parity.** The free proxies of §33.8's Paywall Proxy Ledger do not replicate the T4 series;
  each gap stays at that table's cap.
```

**P5B-18** · duplicate · line 542 · saves 71 B

- Canonical: §33.5 INV-DATA-1 (P5B)
- Non-canonical site: App. E.1 binding tier rule (5)
- Check: Union-not-max rule stays in INV-DATA-1 and ADR-DATA-01 (Why); rules (1)–(4) untouched.

Current:

```text
(5) Derived artifacts carry the `LicenceSet` union of input tiers and notices, never their
maximum alone.
```

Replacement:

```text
(5) Derived artifacts: INV-DATA-1.
```

**P5B-19** · history · line 545 · saves 170 B

- Canonical: App. C (audit provenance) and §10.4–§10.5 (P2)
- Non-canonical site: App. E.1 "Audited updates" paragraph
- Check: Provenance note only; the rows already carry their C ids; the pointer to P2 is kept.

Current:

```text
**Audited updates:** All R6 corrections (C009, C052–C060, C100) are applied directly in the E.2–E.6 rows below; audit
provenance lives in **Appendix C** and lag/power tables in **P2 §10.4–10.5**.
```

Replacement:

```text
Lag and power: P2 §10.4–10.5.
```

**P5B-20** · duplicate · line 639 · saves 128 B

- Canonical: §33.3 ADR-DATA-08 (P5B) and §14.3 ADR-GROW-11 (P3A)
- Non-canonical site: App. E.6 FVS row (access and role cells)
- Check: Licence, status, gate id and the loblolly / FVS-BC/ON gotchas kept; posture stays in ADR-DATA-08 and ADR-GROW-11.

Current:

```text
third-party/`NVEL` unaudited (P3A OPEN-GROW-13); posture Oracle subprocess | **V** (C009) | Offline Linux subprocess Oracle for parity (GATE-GROW-ORACLE-01); truth member is the `M-FVS-SN` Rust lift (ADR-DATA-08), surrogate only under KILL-GROW-LIFT;
```

Replacement:

```text
third-party/`NVEL` unaudited (P3A OPEN-GROW-13) | **V** (C009) | Parity Oracle (GATE-GROW-ORACLE-01; posture ADR-DATA-08);
```

**P5B-21** · restatement · line 650 · saves 82 B

- Canonical: §33.4 DataSourceRecord and §33.3 ADR-DATA-01 (P5B)
- Non-canonical site: App. E.7 opening paragraph
- Check: Admission fields and the third-party-mirror/GEE ban stay in §33.4 and ADR-DATA-01; adds the legend that findings 19–27 rely on.

Current:

```text
Publisher landing and download endpoints follow. At admission record the exact downloadable resource, release, terms,
SHA-256 and dialect under its own source id; landing page availability is a discovery check. Never fetch production
inputs from unverified third-party mirrors or Google Earth Engine (ADR-DATA-01). Pending [U] at mirror time: state
WARN portals (`mill_events.toml`).
```

Replacement:

```text
Publisher landing and download endpoints follow; a landing page is a discovery check, and admission records the
exact resource under FMT-DATASRC-1 (ADR-DATA-01, ADR-DATA-04). Pending [U] at mirror time: state WARN portals
(`mill_events.toml`). † = not re-fetched 2026-11-28 (bot-blocked or timeout).
```

**P5B-22** · duplicate · line 680 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, TreeMap annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
`https://data.fs.usda.gov/geodata/rastergateway/treemap` *(not re-fetched 2026-11-28: bot-blocked or
  timeout)*
```

Replacement:

```text
`https://data.fs.usda.gov/geodata/rastergateway/treemap` †
```

**P5B-23** · duplicate · line 699 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, Annual NLCD annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
`https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access` *(not
  re-fetched 2026-11-28: bot-blocked or timeout)*
```

Replacement:

```text
`https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access` †
```

**P5B-24** · duplicate · line 711 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, NRCS Soils Refresh annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
annual-soils-refresh` *(not re-fetched
  2026-11-28: bot-blocked or timeout)*
```

Replacement:

```text
annual-soils-refresh` †
```

**P5B-25** · duplicate · line 722 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, CAL FIRE GIS annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
forest-practice-gis` *(not
  re-fetched 2026-11-28: bot-blocked or timeout)*
```

Replacement:

```text
forest-practice-gis` †
```

**P5B-26** · duplicate · line 730 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, USITC DataWeb annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
`https://www.usitc.gov/applications/dataweb/faqs` *(not re-fetched 2026-11-28: bot-blocked or
  timeout)*
```

Replacement:

```text
`https://www.usitc.gov/applications/dataweb/faqs` †
```

**P5B-27** · duplicate · line 734 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, FRED WPU0811 annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
`https://fred.stlouisfed.org/series/WPU0811` *(not
  re-fetched 2026-11-28: bot-blocked or timeout)*
```

Replacement:

```text
`https://fred.stlouisfed.org/series/WPU0811` †
```

**P5B-28** · duplicate · line 736 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, BLS PPI Notice annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
bls-to-discontinue-selected-ppis.htm` *(not re-fetched 2026-11-28: bot-blocked
  or timeout)*
```

Replacement:

```text
bls-to-discontinue-selected-ppis.htm` †
```

**P5B-29** · duplicate · line 749 · saves 52 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, NTEMS annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
nfis-change_eng.html` *(not re-fetched 2026-11-28: bot-blocked or
  timeout)*
```

Replacement:

```text
nfis-change_eng.html` †
```

**P5B-30** · duplicate · line 765 · saves 50 B

- Canonical: App. E.7 legend line (finding 18; P5B)
- Non-canonical site: App. E.7 endpoint index, QC BMMB annotation
- Check: URL kept; the not-re-fetched fact moves to one legend line; nothing protected involved.

Current:

```text
`https://bmmb.gouv.qc.ca` *(not re-fetched 2026-11-28: bot-blocked or timeout)*
```

Replacement:

```text
`https://bmmb.gouv.qc.ca` †
```

**P5B-31** · duplicate · line 782 · saves 397 B

- Canonical: §30.6 stack lock and allowlist, §30.7 rider, G-RIDER and OPEN-SUB-RIDER default (P5A)
- Non-canonical site: App. F.1 intro and rows "Franken-suite crates", "Third-party allowlist"
- Check: Rider text locator, C094 and every P5A home kept; drops the D-14 ruling tag (history) and two pointer rows.

Current:

```text
Consumed Franken-suite sibling crates carry `MIT License (with OpenAI/Anthropic Rider)` (`asupersync/LICENSE:12–62`,
byte-identical across the suite, C094); pins, closure rules, third-party allowlist, and the non-blocking M0 fail-closed
default for OPEN-SUB-RIDER (D-14) live in **P5A §30.6–30.7**.

| Component / Group | Version / Pin | Verified Licence (FACT unless [U]) | Posture & Boundary Rule | Open / Anchor |
|---|---|---|---|---|
| Franken-suite crates | §30.6 pins | Rider per verified repo licence blob; published package proof at admission | G-RIDER and owner-signed targets (§30.7) | OPEN-SUB-RIDER |
| Third-party allowlist | exact source/package versions | Per-package SPDX and text, separate from suite rider | `deny.toml` plus per-closure allowlist, §30.6 | OPEN-GEO-TIFF, OPEN-AUTH-1 |
```

Replacement:

```text
Suite crates carry `MIT License (with OpenAI/Anthropic Rider)` (`asupersync/LICENSE:12–62`, byte-identical across
the suite, C094). P5A §30.6–30.7 own their pins, the per-closure third-party allowlist (per-package SPDX and text),
G-RIDER and the OPEN-SUB-RIDER default.

| Component / Group | Version / Pin | Verified Licence (FACT unless [U]) | Posture & Boundary Rule | Open / Anchor |
|---|---|---|---|---|
```

**P5B-32** · duplicate · line 790 · saves 492 B

- Canonical: App. E.2 rFIA/FIESTA and App. E.6 model rows (P5B); §33.3 ADR-DATA-08 (P5B)
- Non-canonical site: App. F.1 rows FVS, GPL models, TIPSY/Artémis/HiGHS, PTAEDA4 & FSim
- Check: FVS tag, carve-out lines, GPL versions, SBOM rule, provenance headers and HiGHS (only here) kept; other cells are on App. E rows.

Current:

```text
| **FVS** (`USDAForestService/ForestVegetationSimulator`) | Tag `2027.1.1` / `5315d09e` (C009) | **US public domain (T1, `license.txt:3–7`)**; third-party carve-out (`:14–20`, C009) | Offline Linux subprocess Oracle only; never linked (ADR-DATA-08); lifted `M-FVS-SN` equations carry provenance headers (§14). | C009–C010, P3A OPEN-GROW-13 |
| **GPL models** (`r3PG`, `iLand`, `rFIA`, `FIESTA`) | Pinned CRAN/GitHub tag | GPL-2 / GPL-3 (E283, R6:53, 255, 261) | T3 subprocess/IPC isolation only; zero Rust linking; SBOM entry mandatory (FFOREST-REF-264). | E283, R6 §4 #12 |
| **BC TIPSY 4.7 / Artémis-2014 / HiGHS** | `v4.7` / `v4.3.0` / test oracle | TIPSY ministry use policy (E283); Artémis unconfirmed OSS (R6:259); **HiGHS MIT** (`LICENSE.txt` verified 2026-11-28) | TIPSY & Artémis T3 subprocess (no software redistribution); HiGHS external test-only Oracle (ADJ X3 #1, never linked). | ADJ X3 #1, E283 |
| **PTAEDA4 & FSim executable** | Commercial / USFS research | Proprietary (~$295, E283); FSim research-only (R6:262) | PTAEDA4 `T4Banned`; FSim binary never ingested (consume published WRC outputs under CC BY 4.0). | E283, R6:262 |
```

Replacement:

```text
| **Models** (FVS, `r3PG`, `iLand`, `rFIA`, `FIESTA`, TIPSY, Artémis, PTAEDA4, FSim) | FVS tag `2027.1.1` / `5315d09e` (C009); others App. E.2/E.6 | App. E rows; FVS third-party carve-out `license.txt:14–20` (C009); GPL-2/GPL-3 (E283) | Oracle or T3 subprocess/IPC only, never linked, SBOM entry mandatory (ADR-DATA-08, FFOREST-REF-264); lifted `M-FVS-SN` equations carry provenance headers (§14); PTAEDA4 `T4Banned`; FSim binary never ingested | C009–C010, E283, R6:53, 255, 259, 261, 262, R6 §4 #12, P3A OPEN-GROW-13 |
| **HiGHS** | test oracle | MIT (`LICENSE.txt` verified 2026-11-28) | External test-only Oracle, never linked (ADJ X3 #1) | ADJ X3 #1 |
```

**P5B-33** · duplicate · line 794 · saves 110 B

- Canonical: App. E.4 CARB, WA Ecology, CAR … row (P5B)
- Non-canonical site: App. F.1 CAR Protocol v5.1 & standards row
- Check: Edition, date, SHA-256 and WAC dates stay on the E.4 row; licence posture and OPEN-CARD-STD kept.

Current:

```text
| **CAR Protocol v5.1 & industry standards (NDS/AWPA/APA/TAPPI)** | CAR `v5.1` (2023-07-20, SHA-256 `a852c03d…`, C098); WA Ch. 173-446 WAC (2026-06-16) | Copyrighted protocol/standards documents (E282, C098, OPEN-CARD-STD) | Pin CAR `v5.1` by URL + SHA-256 (T3 equations/facts only, no PDF redistribution); NDS/AWPA/APA/TAPPI excluded until OPEN-CARD-STD. | C098, OPEN-CARD-STD |
```

Replacement:

```text
| **CAR Protocol v5.1 & industry standards (NDS/AWPA/APA/TAPPI)** | CAR: App. E.4 (C098) | Copyrighted protocol/standards documents (E282, C098) | CAR T3 equations/facts only, no PDF redistribution; NDS/AWPA/APA/TAPPI excluded until OPEN-CARD-STD. | C098, OPEN-CARD-STD |
```

**P5B-34** · duplicate · line 798 · saves 118 B

- Canonical: App. E.1 binding tier rules (1)–(4) and §33.5 INV-DATA-3 (P5B)
- Non-canonical site: App. F.2 opening sentences
- Check: One-tier-per-source, no-.gov inference and terms snapshots stay in E.1 and INV-DATA-3; T2/T3 notice rules after it kept.

Current:

```text
Every dataset in Appendix E maps to one `LicenceTier` per `source_id` enforced by G-DATA-LIC and GATE-DATA-01. Never
infer public domain from a `.gov` hostname. Snapshot publisher terms per vintage.
```

Replacement:

```text
App. E.1 rules (1)–(5) assign tiers; G-DATA-LIC and GATE-DATA-01 enforce them.
```

**P5B-35** · duplicate · line 806 · saves 43 B

- Canonical: App. E.3 NISAR & Sentinel-1/2 row (P5B)
- Non-canonical site: App. F.2 T2OpenAttribution row, Copernicus notice
- Check: Exact notice text stays on the E.3 row; REF-253 and the LidarBC/SIBEC gate kept.

Current:

```text
 Copernicus requires `"contains modified Copernicus Sentinel data [year]"`;
```

Replacement:

```text
 Copernicus notice per App. E.3;
```

**P5B-36** · duplicate · line 807 · saves 61 B

- Canonical: App. E.4 SEC EDGAR row (P5B) and App. H.1 `registries/mirror_identity.toml` row (PH_appendixH_lead)
- Non-canonical site: App. F.2 T3IsolatedOrFactsOnly row, EDGAR clause
- Check: Rate limit stays on the E.4 row and the owner-set identity on H.1; isolation boundaries kept.

Current:

```text
; EDGAR `<= 10 req/s` with owner-set `registries/mirror_identity.toml` User-Agent (E265).
```

Replacement:

```text
; EDGAR limits per App. E.4.
```

**P5B-37** · restatement · line 812 · saves 207 B

- Canonical: §28.3 ADR-AUTH-07 and §28.11 Label, guards and GATE-LEAK-01 (P4)
- Non-canonical site: App. F.3 opening two sentences
- Check: Pointer kept with ADR and INV ids; the guard and code list stays in §28.11; statute and OCAP sentences untouched. [Lead amendment: keeps the guard ids; this is G-COI-ALLOC's only citation.]

Current:

```text
Information classification, use restrictions, and release authorization are **three separate axes** (ADJ X5 #5). The
canonical 9-axis `Label` monotone join-semilattice (INV-DATA-1, implemented in `fforest-authz`), `AccessEvent`
insider-list log, cache/refusal non-leakage rule, and commercial/antitrust walls (G-MNPI, G-PUBAUTH, G-BASKET,
G-COI-ALLOC, G-COI-RPT, GATE-LEAK-01, FFOREST-REF-301..303, 319, 320; OPEN-AUTH-6) live in **P4 §28.11**.
```

Replacement:

```text
The three separate axes (ADR-AUTH-07), the `Label` lattice that INV-DATA-1 joins, the `AccessEvent` log, the
non-leakage rule and the commercial/antitrust walls (G-MNPI, G-PUBAUTH, G-BASKET, G-COI-ALLOC, G-COI-RPT) live in
**P4 §28.11**.
```

**P5B-38** · duplicate · line 819 · saves 89 B

- Canonical: §33.6 refusal table, 252, 265, 266 (P5B)
- Non-canonical site: App. F.3 "Keep 252 … 266" clause
- Check: Code meanings stay in §33.6 (and §28.11); the release-metadata rule kept.

Current:

```text
Keep 252 for prohibited linkage, 265 for parcel PII and 266 for real-entity attribution; a public release carries its
own data-use metadata.
```

Replacement:

```text
A public release carries its own data-use metadata.
```

### P6_lead.md — Part VI (§35–§39) (8 findings, 2,429 B)

**P6-01** · restatement · line 42 · saves 510 B

- Canonical: §30.6 FF-ORA rows (P5A) for pinned tools; each gate's own definition (§13.8, §14.8, §16.8, §17, §21.9, §22.9, §27.20, §32.13; located by the §36 table) for exact and published oracles
- Non-canonical site: §35.2 "Oracles by domain." bullet (gate-by-gate oracle list)
- Check: Each oracle is named by its gate's own definition (verified: GATE-GROW-ORACLE-01, GATE-GEO-02, GATE-SCHED-SOLVE-01, GATE-WOOD-01, GATE-CARB-01, KILL-RISK-PHYS, GATE-CARD-01a); the rule and FMT-ORACLE-1 stay.

Current:

```text
- **Oracles by domain.** Pinned tools are P5A §30.6's FF-ORA rows (FVS-SN, then PN/WC, for GATE-GROW-ORACLE-01;
  HiGHS for GATE-SCHED-SOLVE-01; PROJ and GDAL for GATE-GEO-01…03), lab lane only; `fa` conformance runs through the
  bridge (GATE-FA-01). The rest are exact or published: held-out FIADB remeasured pairs (GATE-GROW-HOLDOUT-01,
  reconciliation, not parity); closed-form Faustmann and exact rational DP fixtures, KA-1a and KA-2…KA-12
  (GATE-GYM-KA-01, GATE-REG-KA-01); exact small schedules (GATE-SCHED-CHECK-01) and bucking enumeration
  (GATE-WOOD-01); Rothermel and Van Wagner worked examples [U] (KILL-RISK-PHYS, §21.9); CAR v5.1 equations [U]
  (GATE-CARB-01); matdb oracle tests and the Wood Handbook [U] (GATE-CARD-01a/01b); exact binomial and
  Clopper–Pearson arithmetic and planted null campaigns (every pass-probability statement).
```

Replacement:

```text
- **Oracles by domain.** Pinned tools are P5A §30.6's FF-ORA rows (FVS-SN, HiGHS, PROJ, GDAL), lab lane only; `fa` conformance runs through the bridge (GATE-FA-01). Every other gate names its exact or published oracle in its own definition (§36 gives the section), and pass probabilities use App. D.6's exact binomial and Clopper–Pearson arithmetic.
```

**P6-02** · restatement · line 53 · saves 121 B

- Canonical: §27.7 "Sealing: the sealer process (INV-P1)" (P4); spine INV-P1
- Non-canonical site: §35.3 first bullet (sealer custody)
- Check: What the sealer holds and the socket-only access are §27.7's; the C031 answer stays here.

Current:

```text
- Sealed worlds, seeds, truth parameters and scorer secrets live in `fforest-sealer`, a separate process under a
  separate OS user; the agent's account requests runs and receives receipts but cannot open a seal (INV-P1, §27.7).
  That answers C031, a gym agent with host file access reading truth, by mechanism, not policy.
```

Replacement:

```text
- Sealed truth, seeds and scorer secrets live only in `fforest-sealer` under its own OS user (INV-P1, §27.7). That answers C031, a gym agent with host file access reading truth, by mechanism, not policy.
```

**P6-03** · duplicate · line 120 · saves 109 B

- Canonical: §10.9 GATE-CAL-01 "Cost." sub-bullet (P2)
- Non-canonical site: §36.2 "Statistical gates." bullet, calibration-gate cost clause
- Check: 3 × 500 + 2,000 = 3,500 worlds and 42 core-h stay in §10.9; the budget-line rule and the re-run table stay here.

Current:

```text
The calibration gates (§10.9) run once at M1 as their own gate run and budget
  line, never under GATE-GYM-COST-01: GATE-CAL-01's exact binomial on R = 500 worlds per challenge and GATE-CAL-02
  take 3,500 worlds, about 42 core-h.
```

Replacement:

```text
The calibration gates run once at M1 as their own gate run and budget line, never under GATE-GYM-COST-01 (cost in §10.9).
```

**P6-04** · duplicate · line 168 · saves 65 B

- Canonical: §30.7 OPEN-SUB-RIDER default and G-RIDER (P5A)
- Non-canonical site: §38.2 RISK-04 "Pre-committed response" cell
- Check: The default, FMT-DISTTGT-1 and refusal 269 are stated in §30.7 (G-RIDER) and Appendix H; the risk response stays.

Current:

```text
The default holds: rider unmodified, releases only to allowlisted targets (`registries/distribution_targets.toml`, empty by default; FFOREST-REF-269). `doctor` reports it
```

Replacement:

```text
The §30.7 OPEN-SUB-RIDER default holds (unmodified rider, allowlisted targets only); `doctor` reports it
```

**P6-05** · duplicate · line 175 · saves 77 B

- Canonical: §27.20 GATE-GYM-COST-01 (P4)
- Non-canonical site: §38.2 RISK-11 "Trigger" cell
- Check: The 27.12 core-h cap and the 2× physics rule are GATE-GYM-COST-01's threshold in §27.20 and the §36 table.

Current:

```text
GATE-GYM-COST-01 fails: reference request > 27.12 core-h end to end, or any request > 2× the §27.14 physics
```

Replacement:

```text
GATE-GYM-COST-01 fails (§27.20)
```

**P6-06** · duplicate · line 176 · saves 43 B

- Canonical: §1.3 item 1 (P01_lead)
- Non-canonical site: §38.2 RISK-12 "What could go wrong" cell
- Check: The token estimate stays in §1.3 item 1 with C048.

Current:

```text
(5×10⁹–5×10¹⁰ tokens per FS-1 evaluation, C048)
```

Replacement:

```text
(§1.3, C048)
```

**P6-07** · duplicate · line 178 · saves 50 B

- Canonical: §6 lesson L5 row, "How this plan applies it" (P01_lead)
- Non-canonical site: §38.2 RISK-14 "Pre-committed response" cell
- Check: close-reason check, re-derivable records (§36.1) and bead-graph exits are listed in the L5 row; §0.4 keeps the algorithm.

Current:

```text
GATE-REG-01 both directions; `xtask check-close-reasons`; records re-derivable from their command (§36.1)
```

Replacement:

```text
The §6 L5 controls, with GATE-REG-01 in both directions
```

**P6-08** · restatement · line 193 · saves 1,454 B

- Canonical: Each OPEN item's owning OPEN subsection (§1.4, §11.5, §17.14, §23.7, §24.7, §27.21, §28.17, §30.7, §33.11), listed by GEN:OPEN in §39.3 (P6_lead); ADR-NAME-01 §6.1, ADR-WEDGE-01 §5.2 (P01_lead)
- Non-canonical site: §39.2 intro and table ("Decision" and "Default until decided" columns; D-12/D-14 ruling tags)
- Check: Every question and default stays in its owning section and the §39.3 register; Due and "What it blocks" stay; removes two drifted defaults (OPEN-OBL-3 "every R3 act" vs §23.7 "every unregistered act"; OPEN-DATA-8).

Current:

```text
These are the OPEN items that only the owner can decide and whose default constrains M0 or M1. All other OPEN items
are decided by evidence at the gate they block (§39.3).

| Item | Decision | Due | Default until decided | What it blocks if left open |
|---|---|---|---|---|
| OPEN-SUB-RIDER (D-14) | How the licence rider applies to an agent-operated gym and to distribution | M0 (end of month 3), not an exit gate | Rider unmodified; releases only to allowlisted targets (`registries/distribution_targets.toml`, empty by default; FFOREST-REF-269) | Any external distribution; nothing internal |
| ADR-NAME-01 | Confirm `fforest-*`, `fforest`, `FFOREST-REF-nnn` (crates.io: `fforest`, `fforest-core` free on 2026-11-28) | M0, week 1 | Names as in §6.1 | Crate publication only |
| ADR-WEDGE-01 | Confirm the wedge: `Analog-SabinePine-01`, a 10–25k ac East TX / W. LA basket | M0, week 2 | As stated in §5.2 | WP-10 world spec |
| Host setup | Run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users | M0, month 2 | No receipts; GATE-SEAL-01 cannot run | GATE-SEAL-01's M0 run (BD-087) and every receipt |
| OPEN-AUTH-8 | Name the root humans for a one-owner deployment | M2 | Owner is the sole root; dual-control classes unavailable | Dual-control effect classes in Shadow |
| OPEN-FCST-1 / OPEN-AUTH-10 | External witness for anchoring | M0 (interim), M2 (final) | Git-anchor witness, operator-held signed remote | Shadow and Real anchoring |
| OPEN-GYM-2 | Discount rate per task (OPEN-GYM-1, the promotion rule, is the gym lead's: `MinimaxVsStatusQuo`, `WeightedFamily` off) | M1 | 5% real effective; ranks also at ±1 point | First confirmation receipt |
| OPEN-THESIS-1 | Success threshold for "massive" and ratification of the loss order (C024, C041) | M1, before GATE-VALUE-01's definition freezes | No success claim; GATE-VALUE-01 reports its lower bound against $0 only | Thesis wording at M2 |
| OPEN-THESIS-2 | Management cost per acre from REIT/TIMO 10-K G&A and the functions it covers: GATE-OPEX-01's benchmark (§1.4; C040) | M1 | Overhead is not ranked first; no operating-cost claim | GATE-OPEX-01 (M3) |
| OPEN-WOOD-1 (D-12) | Which Shadow tenant supplies MVC-2 quotes, slots and crews | M2 | Fixed prices and shocks; no executable offer machinery | GATE-WOOD-05, quote-book pricing |
| OPEN-FIELD-2 | The tenant field-data agreement | M3 | No Shadow field lane | GATE-FIELD-01…03 on tenant data |
| OPEN-AUTH-11 | Tenant data agreement (M2); pilot authorization (after M4) | M2 | Synthetic Shadow only (§28.4); no L1/L2 rungs | A real-tenant Shadow, the pilot and its standing mandates |
| OPEN-OBL-3 | Which acts statute requires a human to sign, per jurisdiction | M2 | Every R3 act is a signature act | Mandates in R3 classes |
| OPEN-DATA-8 | Fund or decline a walled MNPI lane for private metrology (MVC-2 L4) | M2 | Declined; public data only | Private-metrology calibration |
| OPEN-ENV-1 | A seventh no-claim flag for appraisal opinions | M2 | Word ban plus the §20 no-claim statement | Appraisal-grade wording |
```

Replacement:

```text
These are the OPEN items that only the owner can decide and whose default constrains M0 or M1. Each item's
question and fail-closed default are its owning section's, listed in §39.3. All other OPEN items are decided by
evidence at the gate they block.

| Item (owner §) | Due | What it blocks if left open |
|---|---|---|
| OPEN-SUB-RIDER (§30.12; default §30.7) | M0 (end of month 3), not an exit gate | Any external distribution; nothing internal |
| ADR-NAME-01: confirm the §6.1 names | M0, week 1 | Crate publication only |
| ADR-WEDGE-01: confirm the §5.2 wedge | M0, week 2 | WP-10 world spec |
| Host setup: run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users (until then no receipts; GATE-SEAL-01 cannot run) | M0, month 2 | GATE-SEAL-01's M0 run (BD-087) and every receipt |
| OPEN-AUTH-8 (§28.17) | M2 | Dual-control effect classes in Shadow |
| OPEN-FCST-1 = OPEN-AUTH-10 (§28.17) | M0 (interim), M2 (final) | Shadow and Real anchoring |
| OPEN-GYM-2 (§27.21; OPEN-GYM-1 is the gym lead's) | M1 | First confirmation receipt |
| OPEN-THESIS-1 (§1.4) | M1, before GATE-VALUE-01's definition freezes | Thesis wording at M2 |
| OPEN-THESIS-2 (§1.4) | M1 | GATE-OPEX-01 (M3) |
| OPEN-WOOD-1 (§17.14) | M2 | GATE-WOOD-05, quote-book pricing |
| OPEN-FIELD-2 (§24.7) | M3 | GATE-FIELD-01…03 on tenant data |
| OPEN-AUTH-11 (§28.17) | M2 | A real-tenant Shadow, the pilot and its standing mandates |
| OPEN-OBL-3 (§23.7) | M2 | Mandates in R3 classes |
| OPEN-DATA-8 (§33.11) | M2 | Private-metrology calibration |
| OPEN-ENV-1 (§11.5) | M2 | Appraisal-grade wording |
```

### P7_lead.md — §40–§41 (8 findings, 1,231 B)

**P7-01** · restatement · line 21 · saves 76 B

- Canonical: §36.2 "Re-running a gate" (P6_lead)
- Non-canonical site: §40.1 "A failed gate executes its kill" bullet, re-run sub-bullet
- Check: The re-run rule, its α/[(j − 1)j] thresholds and record retention stay in §36.2; the milestone consequence stays.

Current:

```text
  - Re-running a gate until it passes is forbidden. A re-run needs a registered reason (a bug fixed, with the bead
    id), runs at the tighter threshold §36.2 gives it, and keeps every earlier record.
```

Replacement:

```text
  - A gate is never re-run until it passes; a re-run follows §36.2 (registered reason, tighter threshold, every record kept).
```

**P7-02** · duplicate · line 28 · saves 64 B

- Canonical: §11.4 six constant-false flags (P2, INV-P6) and the §40.7 last row (P7_lead)
- Non-canonical site: §40.1 "Claims are capped by milestone" bullet, last sentence
- Check: The constant-false rule stays in §11.4 and per milestone in the §40.7 table.

Current:

```text
is a separate guard.
  The six no-claim flags are constant false at every milestone.
```

Replacement:

```text
is a separate guard.
```

**P7-03** · restatement · line 30 · saves 94 B

- Canonical: §0.4 (P01_lead): own-evidence close rule and the `xtask check-close-reasons` algorithm
- Non-canonical site: §40.1 "\"Implemented\" means" bullet, close-evidence sentence
- Check: §0.4 keeps the accepted evidence and the check's algorithm (and removes drift: §0.4 accepts a command with a hex digest or a gate record, not "the test name" or "the decision entry"); §42 still cites §40.1 for the check.

Current:

```text
A bead closes only with its own evidence: the test name,
  the gate record, the command and its output, or the decision entry. `xtask check-close-reasons` refuses bulk close
  reasons (lesson L5).
```

Replacement:

```text
A bead closes only with its own evidence, which `xtask check-close-reasons` checks (§0.4, lesson L5).
```

**P7-04** · restatement · line 65 · saves 119 B

- Canonical: §39.2 table, M0 rows (P6_lead)
- Non-canonical site: §40.2 "Owner decisions due by the end of month 3" paragraph
- Check: The four M0 items, their due dates and what each blocks stay in §39.2; the non-gating rule for the rider stays.

Current:

```text
**Owner decisions due by the end of month 3** (§39.2, with their defaults): OPEN-SUB-RIDER, which never gates the
M0 exit; ADR-NAME-01; ADR-WEDGE-01; and the one-time host setup of the `fforest-sealer` and `fforest-authd` users.
```

Replacement:

```text
**Owner decisions due by the end of month 3:** the M0 rows of §39.2 (OPEN-SUB-RIDER never gates the M0 exit).
```

**P7-05** · restatement · line 106 · saves 253 B

- Canonical: §27.20 GATE-GYM-KA-01 and GATE-GYM-PX-01 (P4); exact-rational comparison in App. D.1 (PD_appendixD_lead); both gates are already in the §40.3 exit-gate table
- Non-canonical site: §40.3 "Known answers that must be exact at M1" block
- Check: KA-1a/KA-2…KA-12 BitwisePortable and every reachable PX refused 20/20 are the §27.20 thresholds of two gates the table above lists; App. D.1 says gates compare exact rationals; nothing parses this block.

Current:

```text
**Known answers that must be exact at M1.**
- KA-1a, KA-2…KA-12 BitwisePortable, compared as exact rationals, never rounded cents (App. D.1, §15.1; KA-12 is
  the martingale timing control).
- Every PX fixture applicable at M1 is refused, 20 of 20.


```

Replacement: *(delete)*

**P7-06** · duplicate · line 165 · saves 284 B

- Canonical: §10.9 GATE-FCST-03, "The registered process" and "M3 is reachable only if all four hold" (P2)
- Non-canonical site: §40.5 exit gates, GATE-FCST-03 bullet
- Check: n_req ≈ 394, month 16.7, the ρ ≤ 0.0068 limit and `forecast lanes` output stay in §10.9; the gate id stays in the Exit gates block that assemble_plan.py parses.

Current:

```text
- GATE-FCST-03 (§10.9): the BCTS + WA DNR auction lane's registered process reaches its n_req in n_eff at i = 1 (≈
  394 for two-sale updates at s/SD = 3, in month 16.7 from week 2). M3 holds only if all four §10.9 conditions hold:
  two-sale updates, an archive whose 95% limit on ρ is ≤ 0.0068, a span no sale exceeds near 3 SD, and a true δ ≥
  0.2. `fforest forecast lanes` reports m_b, s/SD, the ρ limit and n_req with its month; past M4 KILL-FCST-1 fires,
  and it is the likelier outcome. M4 re-checks the record's independent-resolution count (§40.6).
```

Replacement:

```text
- GATE-FCST-03 (§10.9): the BCTS + WA DNR auction lane's registered process reaches its n_req in n_eff at i = 1. M3 holds only if all four §10.9 conditions hold; past M4 KILL-FCST-1 fires, and it is the likelier outcome. M4 re-checks the record's independent-resolution count (§40.6).
```

**P7-07** · history · line 194 · saves 18 B

- Canonical: — (review provenance; lives in planning/plan_parts/INTEGRATION_NOTES.md)
- Non-canonical site: §40.6 GATE-MKT-01 bullet, integration-note tag
- Check: Only a pointer to an integration note goes; the rule stays.

Current:

```text
is "not powered" (INTEGRATION 17a).
```

Replacement:

```text
is "not powered".
```

**P7-08** · duplicate · line 255 · saves 323 B

- Canonical: §42 bead rows (generated from planning/beads/beads.tsv; dependencies verified identical)
- Non-canonical site: §41.2 item 1 "One edge rule", worked edge list
- Check: The rule and the two consequences that shape the M0 schedule stay; the other edges (lifts, BD-446, BD-120, BD-291) are §42 rows; no Why/algorithm/type/outcome lost. [Lead amendment: keeps `xtask check-lifts`, named nowhere else in the prose.]

Current:

```text
So `fforest-core::ids` (BD-030) needs the
   CI entry (BD-021) and the hash lift (BD-440); each lift needs `lifts.toml` with `xtask check-lifts` (BD-017) and
   CI (BD-021), not the WP-00 exit; a core bead needs the one lift it calls (BD-440 hash, BD-441 det, BD-442
   philox), and GATE-LIFT-01's record (BD-446) reaches M0 through BD-330. Landbase types (BD-120) need CI and the
   claim codec (BD-021, BD-044), not the WP-01 freeze. The forecast registry needs the claim codec, ledger cells and
   author principals (BD-044, BD-062, BD-065), not the sealer's GATE-SEAL-01 record or the owner's host setup;
   GATE-FCST-01's run (BD-291) needs only the records its criteria name (BD-079, BD-270, BD-289).
```

Replacement:

```text
So `fforest-core::ids` (BD-030) needs only the
   CI entry and the hash lift (BD-021, BD-440; a lift needs `lifts.toml` with `xtask check-lifts`, BD-017), not the
   WP-00 exit, and the forecast registry needs the claim codec, ledger cells and author principals (BD-044, BD-062,
   BD-065), not the sealer's GATE-SEAL-01 record or the owner's host setup; §42 gives every other edge.
```

### PC_appendixC_lead.md — App. C (1 findings, 168 B)

**PC-01** · restatement · line 129 · saves 168 B

- Canonical: §39.2 owner decisions (P6_lead); section defaults in §27.3, §13, §30, §31
- Non-canonical site: C.3 paragraph (restates §39.2 owner decisions and section defaults)
- Check: Every C id and its § link stays; the consequences restated from §39.2 rows and C rows go.

Current:

```text
The owner's are in §39.2 with their defaults: the loss order (C024; it sets gate strictness and the M6 solver kill,
C093, C101), the wedge region (C025; its Southern price lanes stay descriptive, C099), the licence rider (C094) and
host setup. The rest have plan defaults until evidence decides them: process-and-secret sealing for any gym agent
(C031), the oracle-lane Transferred Landbase for M0 spatial inputs (C097), the FrankenSim posture per closure (C001,
C002; §30) and milestone allowlists under GATE-SCOPE-01 (C023, C104).
```

Replacement:

```text
Owner decisions are §39.2's with their defaults: the loss order (C024; with C093, C101), the wedge region (C025,
C099), the licence rider (C094) and host setup. The rest carry plan defaults in their sections until evidence
decides: sealing (C031, §27), the oracle-lane Landbase (C097, §13), FrankenSim posture (C001, C002; §30) and
allowlists (C023, C104; §31).
```

### PD_appendixD_lead.md — App. D (14 findings, 2,393 B)

**PD-01** · restatement · line 10 · saves 253 B

- Canonical: §27.12 KA-9 and §27.13 PX-04 (P4); §27.5 F-10 (P4)
- Non-canonical site: D.1 "Discount factor" and "Elapsed time, never steps" bullets
- Check: Both formulas, both KA-9 factors and the PX-04 numbers stay; only prose restating F-10/PX-04 goes.

Current:

```text
- **Discount factor.** At an effective annual rate r, money at elapsed time t years is worth `(1 + r)^(−t)` now. At a
  continuous rate ρ it is worth `e^(−ρt)`. The two are different numbers, and a mapping mismatch fails KA-9:
  `1.05^(−30) = 0.231377` and `e^(−1.5) = 0.223130`.
- **Elapsed time, never steps.** Discounting uses elapsed years from `ForestTime` (§8), never the count of model
  steps. Discounting once per 5-year step at 5% values year-30 money at `1.05^(−6) = 0.7462` instead of 0.2314, a
  ×3.23 inflation (C070). This is PX-04; the harness discounts on elapsed time.
```

Replacement:

```text
- **Discount factor.** `(1 + r)^(−t)` at effective annual rate r and `e^(−ρt)` at continuous rate ρ, with t the
  elapsed years of `ForestTime` (§8), never a count of model steps (F-10). KA-9 (`1.05^(−30) = 0.231377` against
  `e^(−1.5) = 0.223130`) and PX-04 (5-year steps give 0.7462, ×3.23; C070) pin both errors (§27.12, §27.13).
```

**PD-02** · duplicate · line 24 · saves 242 B

- Canonical: §15.1 base-rate fixture KA-1a/KA-1b (P3A); §27.12 KA-1a (P4)
- Non-canonical site: D.1 sub-bullet "Known answers KA-1a and KA-1b"
- Check: §15.1 holds the full derivation (1.05²⁸, thin term $103.32); the four LEVs stay here as test targets.

Current:

```text
  - **Known answers KA-1a and KA-1b (§27.12; P3A §15 governs).** On the pinned yield table at 5%, T* = 28 and
    LEV = (2,150 − 300·1.05²⁸)/(1.05²⁸ − 1) = $333.53/ac with no carry, −$366.47/ac with a $35/ac/yr carry; gates
    compare the exact rationals. KA-1b adds an age-15 thin of 20 t/ac pulpwood at $8/t, $160/ac, worth
    160·1.05¹³/(1.05²⁸ − 1) = +$103.32/ac of LEV: $436.85/ac, or −$263.15/ac with carry.
```

Replacement:

```text
  - **Worked numbers.** KA-1a and KA-1b are §15.1's exact-rational fixtures (T* = 28; LEV $333.53 and $436.85/ac,
    −$366.47 and −$263.15/ac with carry); §27.12 and GATE-REG-KA-01 test them.
```

**PD-03** · restatement · line 28 · saves 144 B

- Canonical: §27.12 KA-7 (P4)
- Non-canonical site: D.1 bullet "Value across a horizon (KA-7)"
- Check: Formula, +$8.77, −$100 and the PX-01/PX-03 reason stay; §27.12 cites D.1 for the formula, which remains.

Current:

```text
- **Value across a horizon (KA-7).** Pay $100 at t = 0 and receive $600 at year 35 at 5%. NPV =
  −100 + 600/1.05³⁵ = +$8.77. A 30-year evaluation window that drops the year-35 receipt reports −$100. The harness
  terminal accounting (ADR-GYM-05) must report +$8.77, which is why horizon liquidation and post-horizon obligation
  exploits fail (PX-01, PX-03).
```

Replacement:

```text
- **Value across a horizon (KA-7, §27.12).** NPV = −100 + 600/1.05³⁵ = +$8.77, not the −$100 of a 30-year window
  that drops the receipt; terminal accounting (ADR-GYM-05) reports it, which defeats PX-01 and PX-03.
```

**PD-04** · restatement · line 32 · saves 429 B

- Canonical: §27.9 terminal mark M and liabilities L (P4)
- Non-canonical site: D.1 bullet "Terminal mark"
- Check: Formula and its two defining properties stay; §27.9 carries V_cont tables, enclosures and the bound rule in full.

Current:

```text
- **Terminal mark (ADR-GYM-05; P4 §27.9 governs).** `V_H = M_w(s_H) − L_w(s_H)`. M is the value of one frozen
  feasible continuation the task registers before any draw (§14's `ContinuationSpec`), run from the handoff state
  and valued at the harness reference price path, which no candidate moves. Separable stands read the tabulated
  V_cont(site, age, stock, price state); coupled cases use the registered rollout or an enclosure whose error bound
  widens the paired bound. L holds the obligations open at H (reforestation, free-growing, permanence; KA-10). The
  agent's actions cannot move the marking price; this removes "marking the close" (PX-02).
```

Replacement:

```text
- **Terminal mark** `V_H = M_w(s_H) − L_w(s_H)` (ADR-GYM-05): §27.9 defines M (one frozen continuation valued at
  the harness reference price path, which no candidate moves) and L (obligations open at H; KA-10), defeating PX-02.
```

**PD-05** · restatement · line 50 · saves 276 B

- Canonical: §27.20 power register (P4)
- Non-canonical site: D.2 bullet "Gym form (P4 §27.20, the single power register)"
- Check: §27.20 states the formula, SD 81.76, gap 14.747, J = 8 and the four n values; the union-bound rule stays here.

Current:

```text
- **Gym form (P4 §27.20, the single power register).** With J mandatory contrasts at joint power 0.80, each
  component is planned for power ≥ 1 − 0.20/J (union bound, no independence assumption):
  `n = ⌈((z_{1−α_i} + z_{1−0.20/J})·SD/gap)²⌉` paired clusters, floor 80 (ADR-GYM-08). At SD 81.76, gap 14.747 $/ac
  and J = 8, n = 473, 583, 737 and 857 at i = 1, 2, 5 and 10 (`planning/repro/p4_r2_arith.py`). The SD is
  re-measured on the gym's worlds before a campaign opens, never assumed.
```

Replacement:

```text
- **Gym form.** §27.20 is the single power register: each of J contrasts is planned for power ≥ 1 − 0.20/J (union
  bound), floor 80 (ADR-GYM-08), giving n = 473–857 at i = 1–10 on an SD re-measured before a campaign opens.
```

**PD-06** · restatement · line 55 · saves 235 B

- Canonical: §27.3 ADR-GYM-07 and §27.9 Promotion (P4)
- Non-canonical site: D.2 bullet "Joint power (intersection-union; ADR-GYM-07 governs)"
- Check: ADR-GYM-07 keeps the Why and rejected alternatives; the intersection-union size/power rule stays in one line.

Current:

```text
- **Joint power (intersection-union; ADR-GYM-07 governs).** A candidate must beat each strongest-baseline candidate
  in `CorrectlySpecified` and be non-inferior to BL-2 in every other condition. The rejection region is the
  intersection of the per-comparison regions, so the size stays α without splitting. Power is the probability that
  all comparisons pass, lower than any single one; P4 sizes n from the joint power.
```

Replacement:

```text
- **Joint power** (ADR-GYM-07, §27.9): promotion needs every component to reject, so the size stays α_i with no
  split, and power is that of all components passing, which §27.20 sizes.
```

**PD-07** · restatement · line 62 · saves 95 B

- Canonical: §27.3 ADR-GYM-08 (P4)
- Non-canonical site: D.3 opening paragraph
- Check: The α_i formula, Σ and the ≤ α consequence stay; ADR-GYM-08 carries the one-ledger Why (k authors, k·α).

Current:

```text
Each claimed task, and each forecast lane, keeps one α ledger (ADR-GYM-08): every request on it, from any author or
campaign, takes the next index, so k authors cannot buy k·α. Request i spends
```

Replacement:

```text
Each claimed task, and each forecast lane, keeps one α ledger (ADR-GYM-08 governs). Request i spends
```

**PD-08** · restatement · line 69 · saves 184 B

- Canonical: §10.5 α-spending row (P2); §27.20 power table (P4); §27.1 measured false promotion (P4)
- Non-canonical site: D.3 multiplier table and the paragraph after it
- Check: Restated table becomes one sentence; every multiplier, the i = 20 row, the formula and the Why stay.

Current:

```text
Requests made later need more pairs. At α = 0.05 and 80% power the fixed-n multiplier is:

| i | α_i | z_{1−α_i} | n multiplier vs fixed n |
|---|---|---|---|
| 1 | 0.025 | 1.960 | 1.27 |
| 2 | 0.00833 | 2.394 | 1.69 |
| 5 | 0.00167 | 2.935 | 2.31 |
| 10 | 0.000455 | 3.317 | 2.80 |
| 20 | 0.000119 | 3.675 | 3.30 |

This cost is deliberate. It makes "submit until something passes" expensive, and it is the defeat for the
multiple-comparisons exploit (P03-C15). On fresh draws over 200 requests the false-promotion rate was measured at
4.86% against the 4.98% bound (P4 §27.1).
```

Replacement:

```text
Later requests need more pairs: at α = 0.05 and 80% power the fixed-n multiplier `((z_{1−α_i} + 0.8416)/2.486)²` is
1.27, 1.69, 2.31, 2.80 and 3.30 at i = 1, 2, 5, 10 and 20 (z_{1−α_i} as in §27.20's table; at i = 20, α_i = 0.000119
and z = 3.675). The cost is deliberate: it defeats "submit until something passes" (P03-C15; measured false
promotion 4.86% against the 4.98% bound, §27.1).
```

**PD-09** · restatement · line 93 · saves 103 B

- Canonical: §10.9 GATE-CAL-01 and its cost (P2); §36.2 (P6_lead)
- Non-canonical site: D.4 third bullet (GATE-CAL-01 exact binomial)
- Check: The rule (one draw per cluster gives an exact binomial) stays; R = 500, 3,500 worlds, 42 core-h stay in §10.9/§36.2.

Current:

```text
  uniformly drawn hidden slot per world, so R = 500 worlds per challenge give an exact binomial bound whatever the
  within-world dependence (§10.9 governs; with GATE-CAL-02, 3,500 worlds, about 42 core-h, run once at M1).
```

Replacement:

```text
  uniformly drawn hidden slot per world, so its count is exactly binomial whatever the within-world dependence (§10.9).
```

**PD-10** · duplicate · line 102 · saves 63 B

- Canonical: §10.6 monitors PairwiseRace and §10.3 ADR-FCST-04 (P2)
- Non-canonical site: D.5 bullet "The tool", PairwiseRace sentence
- Check: LossSpan, the 231 refusal and never-clip are stated in §10.6 and ADR-FCST-04; the e-process definition stays.

Current:

```text
The lifted `PairwiseRace` bets on
  loss differences in a registered `LossSpan` and refuses (231) a score outside it, never clipping.
```

Replacement:

```text
The lifted `PairwiseRace` is that process for forecast races (§10.6).
```

**PD-11** · restatement · line 105 · saves 109 B

- Canonical: §10.3 ADR-FCST-04 (P2)
- Non-canonical site: D.5 bullet "Dependence"
- Check: ADR-FCST-04 holds the block design, span and Why; every conclusion of the bullet stays.

Current:

```text
- **Dependence.** Ville needs the null to hold given the past at each update. Resolutions sharing a cluster (business
  area × quarter, one release) share shocks, so the e-process updates once per closed cluster on the bounded
  cluster-mean difference (ADR-FCST-04); the count is then n_eff ≈ n/deff (D.4), and gate months follow ρ̂.
```

Replacement:

```text
- **Dependence.** Ville needs the null given the past at each update, so resolutions sharing a cluster's shock
  give one bounded update (ADR-FCST-04 governs); the count is then n_eff ≈ n/deff (D.4), and gate months follow ρ̂.
```

**PD-12** · restatement · line 109 · saves 211 B

- Canonical: §10.9 GATE-FCST-03 registered process (P2); §10.4–§10.5 (P2)
- Non-canonical site: D.5 bullet "The price of looking at any time"
- Check: C066's 155 vs 270–325 (only here) stays; the 368–375 benchmark and 329/394/624 are §10.9's with their scripts. [Lead amendment: keeps the full script location (R2_RULES §1).]

Current:

```text
  resolutions fixed-n and 270–325 anytime-valid at α = 0.05 (C066). The normal-mixture benchmark at α_1 = 0.025 is
  368–375 (`planning/repro/fcst03_alpha_spending.py`), but the registered capped block bet needs more and depends on
  the sales per update and the span: 329, 394 and 624 for one, two and four sales per update at s/SD = 3 (§10.9;
  `planning/repro/fcst03_registered_bet_check.py`). Which lanes can get there in 24 months is §10.4–§10.5 and §10.9.
```

Replacement:

```text
  resolutions fixed-n and 270–325 anytime-valid at α = 0.05 (C066). The registered capped block bet's n_req (329–624
  by sales per update) and which lanes reach it in 24 months are §10.9's and §10.4–§10.5's (`planning/repro/fcst03_alpha_spending.py`).
```

**PD-13** · duplicate · line 122 · saves 46 B

- Canonical: §10.9 GATE-CAL-02 (P2)
- Non-canonical site: D.6 Clopper–Pearson worked-number sub-bullets (GATE-CAL-02)
- Check: Both bounds and the 83/2,000 threshold stay; only the two-bullet layout is folded.

Current:

```text
  - Worked number (GATE-CAL-02): with N = 2,000 null runs, the 95% upper bound is ≤ 0.05 for up to 83 alarms.
  - `p_U(83) = 0.0496` and `p_U(84) = 0.0501`.
```

Replacement:

```text
  - Worked number: GATE-CAL-02 passes at ≤ 83 of 2,000 null runs (§10.9: p_U(83) = 0.0496, p_U(84) = 0.0501).
```

**PD-14** · history · line 191 · saves 3 B

- Canonical: §14 GrowthValidity (P3A)
- Non-canonical site: D.11 SDI bullet ruling tag
- Check: The R1 ruling id is review history; the validity-box rule stays, with its owning §.

Current:

```text
cap SDI, BA and DBH (R1 R-02).
```

Replacement:

```text
cap SDI, BA and DBH (§14).
```

### PG_glossary_lead.md — App. G (4 findings, 279 B)

**PG-01** · restatement · line 52 · saves 47 B

- Canonical: §7.4 Claim type (P2)
- Non-canonical site: G.2 row "Claim" (field list)
- Check: Definition stays one line; the field list is the §7.4 type, which governs.

Current:

```text
| Claim | The universal typed value: quantity, unit, support, as-of, evidence class, knowledge state, measurand family, provenance (§7) |
```

Replacement:

```text
| Claim | The universal typed value: every number with its support and provenance (§7.4) |
```

**PG-02** · restatement · line 53 · saves 103 B

- Canonical: §7.4 evidence classes and NL-2 order (P2)
- Non-canonical site: G.2 row "Evidence class" (NL-2 order restated)
- Check: The ordering itself lives once in §7.4 (with its braced tie); the gloss and the agent rule stay.

Current:

```text
| Evidence class | How a number is known, in standing order: Measured > Derived > ModelledCalibrated > {ModelledUncalibrated, Transferred, Elicited} > Assumed > Assertion (agent output is always an Assertion) (§7) |
```

Replacement:

```text
| Evidence class | How a number is known, ranked by the NL-2 order; agent output is always an Assertion (§7.4) |
```

**PG-03** · restatement · line 54 · saves 87 B

- Canonical: §7.4 knowledge states (P2)
- Non-canonical site: G.2 row "Knowledge state" (nine-state list restated)
- Check: The nine-state enumeration and per-state meanings stay in §7.4; the rendering rule stays here.

Current:

```text
| Knowledge state | known, estimated, unknown, conflicted, stale, not_observable, redacted, indeterminate, not_applicable; renderers show the state instead of a number unless known or estimated (§7) |
```

Replacement:

```text
| Knowledge state | Whether a value is known or estimated, or the non-value state renderers show instead (§7.4) |
```

**PG-04** · restatement · line 76 · saves 42 B

- Canonical: §29.6 envelope FMT-ENV-1 (P4); §11.4 envelope type (P2)
- Non-canonical site: G.2 row "Envelope" (field list)
- Check: Field list is §11.4/§29.6's type; the definition and the no-claim point stay.

Current:

```text
| Envelope | The JSON response shape of every verb: result, claims, refusal, next_actions, receipts, constant no-claim flags (§29) |
```

Replacement:

```text
| Envelope | The JSON response shape of every verb, with constant no-claim flags (§29.6) |
```

### PH_appendixH_lead.md — App. H (1 findings, 34 B)

**PH-01** · duplicate · line 13 · saves 34 B

- Canonical: §11.4 refusals.toml row schema (P2)
- Non-canonical site: H.1 row registries/refusals.toml (row schema restated, and drifted)
- Check: §11.4 owns the row fields (code, name, exit, retryable, retry_after_s, owner, fix_cmd, docs); this copy had drifted.

Current:

```text
| every `FFOREST-REF-nnn` with name, exit code, block, fix command and fix hint | §11, App. I |
```

Replacement:

```text
| every `FFOREST-REF-nnn` (row schema §11.4) | §11, App. I |
```

### PI_appendixI_lead.md — App. I (1 findings, 194 B)

**PI-01** · duplicate · line 6 · saves 194 B

- Canonical: §11.4 exit codes (P2), from spine §S10
- Non-canonical site: App. I "Exit codes" paragraph (exit table restated)
- Check: The nine-code meaning table is stated once in §11.4; the never-1 rule and the FA translation pointer stay.

Current:

```text
**Exit codes** are spine §S10's, stated in §11.4: 0 OK, 2 usage, 3 domain-law refusal, 4 degraded, 5 foundation
I/O, 6 conflict or stale, 7 safety or authorization, 8 verification failure, 9 outcome unknown (reconcile, never
retry; §28). Exit 1 is never emitted; franken_accounting's table is translated at the bridge (§25.4).
```

Replacement:

```text
**Exit codes** are §11.4's (spine §S10); exit 1 is never emitted, and franken_accounting's table is translated at
the bridge (§25.4).
```
