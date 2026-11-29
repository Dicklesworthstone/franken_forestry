# R2 lead integration

This report covers what review round 2 changed in the lead-owned files:

- the parts P01, P6 and P7;
- the appendices A, B, C, D, G, H and I;
- `planning/tools/assemble_plan.py`;
- the new repro script `planning/repro/r2_lead_checks.py`.

The input is `planning/reviews/R2_cc_lead_parts.md` (C1–C20), plus ERGO-18, the lead clusters of
`DEDUP_AUDIT_R1.md`, the lead findings of `VALIDATION_PROBE_R1.md` and `XREF_REPORT_R1b.md`, and the
coordinator's items for P2 and P3A.

Every number the lead parts quote was re-derived with stdlib Python. Run `python3 -I planning/repro/r2_lead_checks.py`
to reproduce them. No bead file, `gen_registers.py`, `appendix_d.py` or any other part was edited.

## Checks (final state)

| Check | Result |
|---|---|
| `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` | 1,189 ids, problems=0 |
| `python3 -I planning/tools/assemble_plan.py --check` | problems=0 |
| Assemble to `$BUILD_SSD/tmp/r2lead/plan.md` | problems=0; warnings below |
| `check_xrefs.py` | 3 problems in total, all in the structural families (KA, PX, D); lead count 0 (baseline 0) |
| `python3 -I planning/repro/appendix_d.py` | drift=0 |
| `assemble_plan.py --bogus` / `--out` with no file / `--help` | exit 2 without writing / exit 2 / exit 0 with usage |
| App. I | FFOREST-REF-110, 111, 235, 236, 492, 714 and 715 present |

The assembler also prints three warnings:

- **Size.** 1,168,759 B against the 1,150,000 B cap. This total includes every part's concurrent edits.
- **OPEN rows.** 94 register no default (C17, below).
- **Orphan beads.** The live graph now has none, so that warning has stopped.

## Dispositions

"Agree" means agree wholeheartedly; "somewhat" means the change landed in a modified form, for the reason given.

| # | Verdict | What landed, and why it differs where it does |
|---|---|---|
| C1 | Agree | **Lead side:** §40.2 honesty-loop row (≥ 3 lane families, the auction lane among them); §40.5 GATE-FCST-03 (registering from week 2; n_req ≈ 370 in n_eff at i = 1; M3 while deff ≤ 1.13, else `fforest forecast lanes` gives the month; past M4 KILL-FCST-1); §40.8 bootstrap registrar (BD-116, imported by BD-289); BET-4 now cites C062 in place of C099; §41.2 item 2. **Re-derived:** 24.22 resolutions a month, ≈ 424 by month 18 from week 2; deff 1.130 / 1.518 at n_req 375 (1.152 / 1.547 at 368). P2 owns §10.9 (landed). |
| C2 | Somewhat | **Landed:** BET-2 adds the planted-control statement (P 0.968 / 0.601 / 0.132 at power 0.8 / 0.65 / 0.5, exact binomial ≥ 13 of 20). Its falsifier is "an exploit class passes again after its fix, or GATE-GYM-POSCTL-01 fails". The ARMS trigger for KILL-GYM-7 is updated; §40.3 gains a positive-control line. **Modified:** there is no separate kill id. P4 registered one KILL-GYM-7 with both triggers, and "no promotion while the control passes" is stated as a BET-6 finding, not a kill. POSCTL stays out of §40.3's Exit-gates block until its run bead exists, because gen_beads would exit 4. |
| C3 | Agree | GATE-VALUE-01 has three outcomes; KILL-VALUE-1 fires on futility (an upper bound at α_1/4 below $2.1). **Re-derived:** se 0.587 $/ac/yr. P(kill) is 0.9996 / 0.912 / 0.332 / 0.025 at $0 / 0.7 / 1.4 / 2.1; P(pass) is 0.804 at $2.1, and 0.221 per condition at $0.7. The register row, BET-6, ARMS and P6 RISK-02 all match. |
| C4 | Somewhat | **Landed:** BET-8, GATE-OPEX-01 and KILL-OPEX-1 (registered in §2); the arithmetic paragraph; the §40.7 row; P6 RISK-02 and the OPEN-THESIS-2 rows; ARMS (M3). **Modified, numbers:** the review's 0.086 mixed a t-quantile with normal probabilities. With t_0.90,11 = 1.363 and se 0.0866, P(pass) is 0.996 at a true ratio of 0.35 and 0.100 at 0.5; P(kill) is 0.100 at 1.0 and 0.948 at 1.3. **Modified, placement:** the gate sits in a "Shadow operating cost" paragraph outside §40.5's Exit-gates block until BD-418 exists. Its milestone column therefore reads "—". |
| C5 | Somewhat | **Landed:** the dependency rule as §41.2 item 1. The chain numbers are no longer hand-written: `assemble_plan.py` fills `<!-- GEN:CRITPATH -->` by `critical_path.py`'s rule, so §41.2 follows the graph. **Live today:** M0 is 33 work beads (day 99; day 91 needs ≤ 2.76 a bead), and BD-030 closes about day 36. On a scratch copy with the C5 edges applied, M0 is 26 work beads (day 78) and BD-030 closes at day 24. The edges are bead items. |
| C6 | Agree | **D.5 (lead side):** composite null; `PairwiseRace` inside a registered `LossSpan` (231, never clipped); one update per closed cluster (ADR-FCST-04), so n_eff ≈ n/deff; 155 / 270–325 (α = 0.05) / ≈ 370 (α_1). The lane consequences now cite §10.4–§10.5 and §10.9 (D-02). P2 owns §10. |
| C7 | Agree | **Landed:** θ is declared (default 0 [A]) with sensitivity at 0.3 and 0.6, and two θ = 0 known answers come first: `PriceTaker` pass-through, and one bidder at the reserve gives 0. §1.4 adds that Rayonier's $33.4/t of sales against $17.57/t of net stumpage implies a large delivered share (C044). BD-263 already carries this. |
| C8 | Agree | **Landed:** §40.1 corrects the path to `planning/beads/gen_beads.py`, says a gate bead is under its exit "and of no earlier one", and says an orphan must state which gate pass it is conditional on. `assemble_plan.py` lists orphans in §41.1's graph facts and warns. The live graph already fixes BD-348/BD-499 and every orphan. The remaining gen_beads check is a bead item. |
| C9 | Agree (P4) | P4 registered GATE-GYM-BASE-01's slate-regret bound of 3.69 $/ac, which is 0.25·Δ_ref and re-derived. No lead text was needed. BD-338 is a bead item. |
| C10 | Agree | **Lead side:** the §1.4 weak-baseline sentence (`fs1-value-nipf`, its own α ledger, labelled, never robust headroom) and a §40.7 row. P4 owns the task and registered OPEN-GYM-15. BD-248 is a bead item. |
| C11 | Agree | **Lead side:** a §5.2 bullet, "The tension": the only powered lane is PNW/BC auctions, and the claim stays about another region until OPEN-FCST-4 qualifies a Southern lane. P2 owns OPEN-FCST-4 (registered). |
| C12 | Agree | **D.2:** per-comparison and joint forms, 242 and 391 (z 0.842 and 1.605), margin Δ at a true difference of 0. **D.3:** one α ledger per claimed task and per forecast lane. P4 owns the §27 side. |
| C13 | Agree | **BET-1:** ≥ 11 of 20 seeded cases. **Re-derived:** P(fire) is 0.017 / 0.412 / 0.952 at flip rate 0.3 / 0.5 / 0.7. P4's GATE-GYM-FAM-01 matches. |
| C14 | Agree | **D.6:** named fixtures are mechanism tests; only seeded draws from a registered generator carry a rate (0/20 bounds below 0.1391). **§35.3 and §36.2** state a pass per run and per fixture, never pooled. P2 owns §10. BD-087 and BD-383 are bead items. |
| C15 | Agree | BD-080 has been renamed `fforest-sealer` live. BD-002's binary allowlist still omits it (bead item). |
| C16 | Agree | The §41.1 WP table's milestone column is generated from exit ancestry (for example `M0 12 · M1 7 · M2 6`), with "none" counted. The §41.1 text says how. |
| C17 | Somewhat | **Landed:** the §39.3 text says rows carry the default and deadline the register carries; `assemble_plan.py` warns on rows with none (94 today); the lead's OPEN-THESIS-1/2 rows carry both. **Not done:** making `gen_registers.py` emit and require the fields. That file is outside this integration's scope. |
| C18 | Agree | **D.7:** an Auction-outcome row (Brier plus censored CRPS of price ÷ upset, §10.6); skill as a ratio of mean scores; the interval score proper for its two quantiles only; the log score a diagnostic. **D.8:** the Rockafellar–Uryasev form and why summing marginals overstates or understates. **D.10:** Shapley needs 2^K subset values (64 at K = 6); the interaction share is defined from the factorial terms. |
| C19 | Agree | §1.4: doubling needs +$60; both classes' highs give 29.8 + 25.6 = 55.4 ($59.9 with thinning), still short. |
| C20 | Somewhat | **Landed:** the chain listing is generated (C5); A.3 is two lines; B.3 is one paragraph; A.2's Pass and X columns are merged into one "Verdict" (outcome after cross-examination); Appendix C uses the label PARTIAL (the ledger spelling is in the legend); bead rows drop the shared close boilerplate, which §42's preamble now states once; dependency runs print as `BD-470…BD-498`; generated § columns are bare numbers. **Modified:** the ADR index keeps a statement column cut to its first clause, rather than dropping the column (the review's 14.6 KB option), so §0.6 still lets an agent find a decision by meaning. |

### Other inputs

**ERGO-18: Journeys A and B are now exact, registry-valid workflows.** Every backticked verb passes check_xrefs' inventory (0 verb problems).

- *Journey A* chains:
  - `fforest triage`, then `next`;
  - `field import --dialect`, then `field reconcile --sale`;
  - `effect prepare`, then `effect execute --confirm <effect_digest>`;
  - recovery from a 313 refusal (exit 7) through its `fix_cmd`, `plan request-ratification <plan>`;
  - an exit-9 `Unknown` closed only by `effect reconcile --occurrence --evidence`;
  - `decision card build --tier quote --pricing fixed`. The D-12 caveat is corrected: quote-book pricing waits on a GATE-WOOD-05 pass.
  - `claim absence <stand> --agent`;
  - `plan draft --from-policy`, `plan check --plan`, then `plan request-ratification`.
- *Journey B:* `gym discover run --seeds --budget`, then `gym qualify --dry-run` (no α spent; 613, exit 3, if under-powered), then the real request, then `gym receipt show`.
- *§3.1:* uses the new spellings `world mandate show` and `value capital …`.
- *Journey C:* the flag list cites §11.4 (D-05).

**Dedup clusters (lead sites).** The single homes named in DEDUP_AUDIT_R1 are kept, and the other sites now cite them.

| Cluster | Site and change |
|---|---|
| D-02 | D.5 |
| D-05 | App. I becomes a one-line citation of §11.4; Journey C flags |
| D-10, D-31 | §38.2 responses cite the §37 kills; §35.1 and §38.2 flanking prose cut |
| D-15 | §40.3 cites App. D.1 |
| D-16 | §35.2 table replaced by one bullet; pinned tools cite P5A §30.6 FF-ORA |
| D-22 | §35.3 cites §27.7 and §27.20 |
| D-24 | §40.2 and App. C.3 cite §39.2 |
| D-25 | D.4 cites §10.9 |
| D-28 | H.1 intro |
| D-36 | §40.5 |
| D-40 | §5.2 ladder cites §40 |
| D-26 | Already done in round 1 |
| D-30, D-37 | Lead site is the home; P4 and P5A cite it |

**VALIDATION_PROBE_R1 and XREF_REPORT_R1b.** The lead findings were already resolved. Probe item 9 is the H.1 `refclass.toml` row, now added.

**Coordinator items.**

- *(1) H.1 rows.* Added `registries/ids.toml` (§12.4, `fforest-core::ids`, 110), `registries/refclass.toml` (§7.4) and, for P3A, `registries/elicitation_protocols.toml`.
  - The elicitation registry's rows are `ElicitationRecord`s (FMT-ELICIT-1) by `Principal::Human` only, owned at §15.3–§15.4.
  - The path is the lead's choice, because P3A cites none.
- *(2) App. I codes.* 110, 111, 235, 236 and 492 appear in the assembled output, generated from the registers.
- *(3) Calibration gates.*
  - D.4, D.6 and §36.2 now cite §10.9: exact binomial on one hidden slot per world, R = 370 per challenge, 3,110 worlds and about 37 core-h, run once at M1 as their own gate run and budget line, outside GATE-GYM-COST-01.
  - The old rule R = max(50, ⌈20.5(1+11ρ_U)⌉) is gone, and with it D.4's "P4 uses m = 12".
  - P4 §27.14 carries the budget line.
- *(4) Assembler.* `--help` prints usage. An unknown flag, or `--out` with no file, exits 2 without writing.
- *P3A milestone notes.*
  - GATE-SCHED-CHECK-01 is already in §40.4's M2 row, and the GEO/LB-04 grace to month 9 is stated in §40.3 and §40.4.
  - GATE-GROW-VOI-01 (M2; refusals 714 and 715 are in App. I) is named in an "Also due at M2" line outside the Exit-gates block until it has a run bead.
  - BET-SCHED-1 is P3A's, and no lead table lists it.

## Byte deltas

**Per file** (handwritten bytes, against the 10:54 snapshot in `$BUILD_SSD/tmp/r2lead/before/`):

| File | Before | After | Δ |
|---|---:|---:|---:|
| P01_lead.md | 30,761 | 33,549 | +2,788 |
| P6_lead.md | 20,015 | 18,671 | −1,344 |
| P7_lead.md | 18,451 | 19,268 | +817 |
| PA_appendixA_lead.md | 10,154 | 9,161 | −993 |
| PB_appendixB_lead.md | 6,694 | 6,492 | −202 |
| PC_appendixC_lead.md | 22,385 | 21,674 | −711 |
| PD_appendixD_lead.md | 10,269 | 11,929 | +1,660 |
| PG_glossary_lead.md | 7,986 | 7,986 | 0 |
| PH_appendixH_lead.md | 4,953 | 5,378 | +425 |
| PI_appendixI_lead.md | 1,506 | 987 | −519 |
| **Lead parts total** | | | **+1,921** |
| assemble_plan.py (tool, not assembled) | 14,894 | 24,402 | +9,508 |

**Assembled bytes attributable to the lead.** Four assemblies were run in scratch replicas, all against the same
current other parts and beads (`$BUILD_SSD/tmp/r2lead/scratch/attr.py`):

- **The lead's work: −5,624 B.** This is new lead parts with the new assembler, against baseline lead parts with
  the baseline assembler.
- **Lead text alone: +1,880 B.** This includes the generated rows that the new registers add.
- **Assembler alone: −7,860 B.** This comes from shorter generated tables in the lead parts' own sections:
  - the §0.6 ADR index;
  - the §36, §37 and §39.3 tables, with the Note column gone and bare § columns;
  - the §41.1 and §42 bead tables, with boilerplate stated once and dependency ranges.

The lead parts therefore end smaller in assembled bytes. The handwritten text alone grows by 1.9 KB, mostly from:

- the five mechanisms C1, C2, C3/C7, C4 and C10;
- the exact journeys;
- about 0.9 KB of coordinator rows: the H.1 rows, the calibration sentence and the POSCTL and VOI lines.

## Items for other parts

- **P4.**
  - §29.4 should list `registries/elicitation_protocols.toml` and FMT-ELICIT-1, as P3A also asks.
  - When POSCTL's run bead exists, confirm its milestone (M1, re-run M2) so the lead can move it into §40.3's Gym row.
- **P2.**
  - OPEN-FCST-1 and OPEN-FCST-3 are among the rows with no registered default (C17).
  - §10.9 says "about 425" resolutions by month 18; the lead's repro gives 424 from week 2. No lead text depends on
    the difference.
- **P3A.**
  - GATE-GROW-VOI-01 cites 714 and INV-GROW-15 cites 715. App. I shows both.
- **Every part.** 94 OPEN register rows carry no default. §39.1 asks for one, and the assembler names them.
- **gen_registers owner (C17).** Emit, and require, each OPEN row's default and deadline.

## Items for beads

These were checked against the live `beads.tsv` at the end of this integration.

**Already landed live.**

- BD-116, the week-2 bootstrap registrar.
- BD-289 imports the BD-116 chain, through BD-119.
- Orphans are attached: BD-216 under BD-348; BD-217–BD-219 and BD-468 under BD-499.
- BD-142…BD-145 and BD-360 are under BD-348.
- BD-080 is `fforest-sealer`.
- BD-263 carries θ and the two known answers.

**Still open.**

1. **C5 edges.**
   - BD-030 should depend on BD-021 and BD-440; it now depends on BD-029 and BD-446.
   - BD-039, BD-041, BD-060, BD-061 and BD-073 should depend on the one lift each calls (BD-440, BD-441 or
     BD-442), not on BD-446.
   - BD-446 should reach M0 through BD-330.
   - BD-277, BD-280 and BD-282 should depend on BD-044, BD-062 and BD-065, not on BD-089.
   - BD-291 should depend only on BD-079, BD-270 and BD-289; it now also depends on BD-089 and BD-287.
   - The README's interface-bead list needs updating to match: BD-021, 044, 062, 065, 068, 079 and 440–442.
2. **New run beads, with gate_beads.tsv rows.**
   - BD-247: GATE-GYM-POSCTL-01, M1, under BD-269; BD-262 re-runs it on FS-1.
   - BD-248: `fs1-value-nipf`, under BD-348.
   - BD-418: GATE-OPEX-01, M3, under BD-499.
   - A run bead for GATE-GROW-VOI-01, M2.
3. **C14.**
   - BD-087 still quotes "0/20 bounds … below 13.9%"; a list of named attacks carries no rate.
   - BD-383's 0/50 bound needs its ≥ 50 requests drawn by seed from a registered generator, or no rate.
4. **C15.** BD-002's binary allowlist (`fforest`, `fforestd`, `fforest-authd`) needs `fforest-sealer`.
5. **C9.** BD-338's done-when should check GATE-GYM-BASE-01's slate regret against the truth-DP, ≤ 3.69 $/ac.
6. **C8 tags.**
   - BD-139 and BD-350…BD-354 are titled M1 but first sit under M2.
   - BD-217's "built only after" should read "conditional on", the form the orphan rule checks.
   - gen_beads should fail on a bead under no exit unless its title says "conditional on".

## Lead follow-ups (after the bead items land)

- **Exit-gate placement.** Move each gate into its Exit-gates row once its run bead exists, and drop the separate line:
  - GATE-OPEX-01 into §40.5;
  - GATE-GYM-POSCTL-01 into §40.3's Gym row;
  - GATE-GROW-VOI-01 into §40.4's Growth and schedule row.
- **C5 numbers.** Re-check §41.2's generated line once the C5 edges land (expected: M0 26 work beads, day 78).
- **ERGO-08.** Apply the verb-map pass to any remaining unmapped spans when the coordinator runs it.
- **`appendix_d.py`.** Could adopt the new numbers that `r2_lead_checks.py` prints: VALUE-01 futility, OPEX-01,
  POSCTL, FAM-01, and the D.2 joint form.
