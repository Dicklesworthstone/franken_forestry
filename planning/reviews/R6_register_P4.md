# Round 6 integration register — P4 (cod_2)

Source: external review and owner summary dated 2026-11-28. Register in review priority order.
Backups and the P3B relocation hunk are in `$BUILD_SSD/tmp/r6_P4/pre/`.

| Item | Disposition | Plan locations | Bead patches / new beads | Net prose B | Agreement and reason |
|---|---|---|---|---:|---|
| M04 | Applied differently | §§2, 27.4, 27.9–27.10, 27.13–27.14, 27.18, 27.20, App. D.2–D.3, H | BD-230/240/247/253/256/257/262/263/344; BD-730 | +2458 | wholeheartedly — the exact rare-loss null defeats the default t contract, so a bounded proof qualifies and the conditional benchmark remains available. |
| A11 | Applied | §§27.10, 28.3, 28.6, 28.8, 28.13, 28.16; consumes §12.4 FMT-RECOVERY-1 | BD-240/395/397/419; BD-731 | +2710 | wholeheartedly — a valid older head can omit settled actions, revoked epochs and spend, so reconciled recovery is a write prerequisite. |
| M08 | Applied | §27.20, KA-BASE-SKEW | BD-258/338 | +1110 | wholeheartedly — paired mean value and win frequency can rank the same policies in opposite orders. |
| M07 | Applied | §§28.3, 28.16; §7 consumer | BD-406 | +1398 | wholeheartedly — randomized assignment can identify a population contrast while one individual’s unrealized outcome remains unavailable. |
| M09 | Applied | §2, App. D; KA-OPEX-COX/PIVOT | BD-418 | +573 | wholeheartedly — Cox’s published approximation fails at the boundary, while the split pivots certify each side over the admitted model. |
| M14 | Applied | §§28.11, 28.16–28.17 and §12.4 FMT-RECOVERY-1 | BD-400/413/731 | +2749 | wholeheartedly — historical decoding and retention need their own clean-host acceptance beyond ordinary crash recovery. |
| M15 | Applied | §§27.12, 35.2 | BD-231/233/238/239/243/730; BD-732 | +569 | wholeheartedly — freezing upstream makes the required history feasible while retaining downstream execution. |
| M20 | Applied | §§27.4, 27.6; FMT-WORLDSPEC-1 and KA-OBS-LAW | BD-235/236/337 | +1588 | wholeheartedly — correctness fixtures need matching laws and robustness fixtures need a concealed independently specified truth law. |
| A06 | Applied | §§2, 29.12, 36.1, 37; KA-SURF-EVIDENCE | BD-270/346/349/496; BD-733 | +3357 | wholeheartedly — a gate can withhold adoption while preserving research, and equivalence requires positive evidence. |
| LD6-2 | Applied | §36.1 S0 enum, typed kill and milestone decisions | BD-270/346/349/496; BD-733 | 0 shared | wholeheartedly — one wire vocabulary preserves identical consequences across consumers. |
| A08 | Applied | §§28.3–28.6, 28.13, 28.17–28.18; §31.5, partner §40 | BD-395/403/621/624; BD-734 | +2210 | wholeheartedly — separate eligibility lets design partners see useful comparisons while action still needs capability-specific approval. |
| LD6-6 | Applied | §28.4 S0 DTOs and FMT-REALELIG-1 | BD-395/403/621/624; BD-734 | 0 shared | wholeheartedly — signed decisions bind a single use and cannot be substituted across the three predicates. |
| A15 | Applied | §§27.9, 35.5, 36.1; FMT-ADVCASE-1 | BD-270/299; BD-735 | +2545 | wholeheartedly — the independent search targets the advertised domain and keeps minimal counterexamples as reusable tests. |
| LD6-1 RiskPreference | Applied | §§27.3–27.4, 27.9, 27.21, 39.2 | BD-230/240/255 | +1646 combined | wholeheartedly — the owner can fund exploration while production retains condition-level safety and value tests. |
| LD6-5 value-gate consumer | Applied | §§27.9, 27.20; §20 contract | BD-263 | 0 shared | wholeheartedly — created surplus and captured owner value need separate measured stages. |
| R5 probe 2, P4 seam | Applied | §§12.4, 27.4, 28.12 | BD-030/235 | −58 | wholeheartedly — the P4 callers now consume S0 member and rate-path ids and the shared wrapper. |
| R5 probe 6 | Applied | §§27.7, 31.5 | BD-005/080 | +518 | wholeheartedly — setup and layer checks can now agree on the service binary and socket custody. |
| R5 probe 13 | Applied | §§27.6, 29.4 | BD-235/300 | +419 | wholeheartedly — visible payloads have independent bytes and sealed payloads keep the existing commitment boundary. |
| R5 probe 15 | Applied | §§28.5–28.8, 31.5, App. H | BD-246/368/392/395/412 | +1772 at landing | wholeheartedly — a checked S0 projection closes the layer seam and the WP-11 producer no longer waits for its consumer. |
| R5 probe 19 | Applied | §§29.5, 31.9 | BD-389 | 0 | wholeheartedly — scope, contract closure and health each use their documented entry points. |
| R5 probe 7, P4 seam | Applied | §36.1 FMT-GATEADD-1 | BD-270 | +884 | wholeheartedly — later evidence now links to the original run without spending again or replacing the original record. |
| EC-02 / EC-21 consumer seam | Applied | §§27.6, 28.6 and §20.8 | BD-236/394/700 | in per-file totals | wholeheartedly — the gym uses the typed price level and the authority service compares like objective units. |

## Checks

Full-run output is in `$BUILD_SSD/tmp/r6_P4/verify.log`. The final assembled snapshot and
latest targeted diagnostics are in `$BUILD_SSD/tmp/r6_P4/final/`. Whole-plan results changed
during concurrent integration. No failing diagnostic in the final snapshot is owned by P4.

| Check | Result |
|---|---|
| Assemble and registers | 0 problems. Final prose 1,121,403 B, below the 1,200,000 B round limit. |
| Cross-references | 0 on P4. Whole plan has 2 uncited P3C refs, FFOREST-REF-502 and FFOREST-REF-503. |
| P4 repro | `drift=0`. Rare-loss, objective skew, authority history, causal scope, OPEX, fixture order, observation law and evidence outcomes replayed. |
| Previous numerical repros | R4, R5 and Appendix D scripts all reported `drift=0` in the full run. |
| Types | 0 undefined on the final assembled snapshot, including all bead and code mentions. |
| Bead graph | 567 beads, 1,741 edges, 0 cycles, 0 unknown dependencies, 128 matched exit-gate runs. |
| Bead graph warnings | 0 local. BD-370 → BD-703 is the remaining cross-package warning. |
| Ancestry and edge candidates | 0 on P4's patched and new beads. Final whole plan has 0 ancestry and 13 layer candidates. |
| Editing constraints | 6 new beads (BD-730–735), 51 distinct patched ids. No touched done_when exceeds 800 characters. |

R6 retains the A16 separation of worlds, first availability, sealed truth and keyed draws, legal feasibility,
terminal liabilities, and the original occurrence identity through Unknown-send reconciliation. This is a
plan integration and arithmetic check. Product implementations, deployment approvals and real evidence
require their own future receipts.

## Net source bytes

Item rows record their landing deltas. The table includes follow-up corrections and excludes identified
concurrent hunks, including the 145-byte KA-12 counterpart change.

| File | Lane delta B |
|---|---:|
| P4.md | +21,378 |
| P6_lead.md | +5,574 |
| P01_lead.md | −1,081 |
| P2.md | +66 |
| P3B.md | −23 |
| P5A.md | +241 |
| PD_appendixD_lead.md | +790 |
| PH_appendixH_lead.md | −66 |
| Total | **+26,879 / +30,000** |

The P3B id move was recorded as the exact pre-edit line, rather than a full pre-edit file copy. A full copy
was made before the later objective-wire edit. No file was deleted.

## Other lanes and lead

- P2 and WP-19 own producer evidence consumed by §28. The P2 recovery default register warning remains
  with OPEN-LEDGER-2. The final layer candidates infer K0 for the BD-042 EvidenceClass owner and concern
  BD-098/099/101/102/103/104/105/107/114/115/464/465/543. Reconcile the shared layer declaration.
- P3C owns the uncited FFOREST-REF-502 and FFOREST-REF-503 rows. P3B owns the BD-370 → BD-703 interface warning.
- The lead owns final graph refresh, the R6 validation probe and the round-level report.
