# Round 3: lead reconciliation list

Every item below becomes actionable once the P2 and P3A integrations land. The lead works through them, records
each one's disposition here, and only then starts bead refresh R3b. Sources: R3_CROSS_PART.md,
BEADS_REFRESH_R3a.md (items for the lead), and R3_RULES §5–§6.

## A. Waiting on P2 (owner of the gate design)

1. **GATE-FCST-03.** Align four places with the P2 §10 result:
   - §2 BET-4 and its date condition;
   - §36's gate row;
   - §40.5, where "n_req ≈ 370" and "deff ≤ 1.13" still stand;
   - App. D.4–D.5.

   Re-run `planning/repro/appendix_d.py` afterwards.
2. **GATE-CAL-01.** Once P2 confirms the R = 500 / 3,500-world / ≈ 42 core-h figures, change every mention of
   R = 370 in the lead files. P4 §27.14 already carries 42 core-h, marked pending.
3. **`fforest forecast lanes`.** P2 §10.9 and P7 §40.5 cite it, but it is not in the verb inventory. Register it
   (P2's verb table plus an R2_VERB_MAP row), or repoint both cites to `fforest data resolver list` (P5B).
4. **KILL-LEDGER-1.** P2 §12.6 says "by M1", while ARMS arms it at M0 and M1. Make the wording match ARMS: M0
   disposition from BD-078, then the M1 re-check.
5. **Uncited G- ids.** G-FCST-3 and G-DET in P2 are not cited anywhere else. Cite them where they are used, or
   fold them into their gates.

## B. Type names (R3_RULES §6)

6. **P5A §32.8.** `SurfaceAxis.unit`, `SurfaceHeader.output` and `MaterialQty.unit` change from `UnitRef` to
   `MeasUnit`.
7. **P5B §33.8.** `AnalogMillNode.kind` changes from `MillProduct` to `ProductClass`. Remove `MillProduct`.
8. **`GrowthValidity` and `CellId`.** Confirm both landed in P3A, and that `CellId` has its S0 home in
   `fforest-core::ids`.

## C. Lead-owned follow-ups

9. **`registries/kpis.toml`.** Add the App. H.1 row (owner §26, `KpiDef` with `rules_version`), and add the §26
   cite in P3B.
10. **P5A §30.10.** `data exchange promote` runs under the mirror role, as §30.5, §33.7 and Journey D already say.
    Name the agent's request path, and the 330 refusal that the agent gets if it runs the command directly.
11. **GATE-DATA-04.** P5B §33.10 lists the gate at M2 and M4, but P7 maps only M2. Decide whether M4 is a formal
    re-run. If it is, add it to §40.6 together with a run bead and its gate_beads row.
12. **LA LDAF.** Settle the canonical `source_id` slug, `la-ldaf-quarterly`, in P5B's sources table, and in
    Journey D.

## D. Deferred to the round-4 reviews (recorded, not reconciled now)

13. **P4 §29.12 / OPEN-SURF-3.** Freeze the journey templates per milestone, with scripted refusal, recovery and
    replay steps (BD-269, 329, 419, 496).
14. **P4 §27.15 / §27.20.** Define the tier-interaction allocation and its variance denominator (BD-267), and the
    TTPT rule and observation cutoff (BD-266). Reconcile BD-256's budget-register text.
15. **P01 §5.2.** Pin the numeric WA and BC table-bench golden, so that BD-336's value fixture can be reproduced
    independently.
16. **Prose size.** Prose is about 1.035 MB and 11,385 lines, against soft caps of 1,000,000 B and 11,000 lines. R4
    opens with a cross-part de-duplication pass. No content is dropped (R3_RULES §1).

## Done during R3 (lead)

- GATE-LIVE-01's M4 re-run is now in §40.6, with its gate_beads row (BD-437). gen_beads exits 0.
- Journeys A and B are aligned with P4. The §39.2 OPEN-AUTH-11 row is due at M2, with synthetic Shadow as the
  default. The R2_VERB_MAP owning sections are corrected.
- acct01_known_answers.py is marked superseded for KA-ACCT-1.

## Dispositions (lead, after P2 landed)

1. **GATE-FCST-03.** Done. BET-4 (P01 §2), §40.5 (P7) and App. D.5 now carry P2 §10.9's registered-process
   n_req: ≈ 394 for two-sale updates at s/SD = 3, in month 16.7, plus the four M3 conditions. KILL-FCST-1 is the
   likelier outcome. The §36 row is generated from P2's register and is current. `appendix_d.py` reports drift=0,
   and `fcst03_registered_bet_check.py` runs.
2. **GATE-CAL-01.** Done. P6 §36 and App. D.4 now give R = 500 and 3,500 worlds, about 42 core-h. P2 confirmed
   0.957.
3. **`fforest forecast lanes`.** Already registered in P2 §10.9's verb table (the P2 integrator). xref verbs = 0.
4. **KILL-LEDGER-1.** Done. P2 §12.6 now reads "at M0 (from BD-078) or again at the M1 re-check", matching ARMS.
5. **Uncited G- ids.** Resolved by the P2 integration (uncited = 0).
6. **MeasUnit.** Done in P5A §32.8 (three fields).
7. **ProductClass.** Done. P5B §33.8 has `kind: ProductClass`, `MillProduct` is removed, and the P2 and P3B
   comments are updated.
8. **P3A.** Waiting on the P3A integration.
9. **`registries/kpis.toml`.** Done. App. H.1 has the row and P3B §26 cites it.
10. **P5A §30.10.** Done. Promotion runs under the mirror role, the agent requests it via `next_actions`, and
    running it directly refuses 330.
11. **GATE-DATA-04.** Ruled M2 only, as a formal gate. At M4 it is re-checked inside GATE-LIVE-01's M4 report
    (BD-437), so it needs no separate run bead. The P5B register line is updated.
12. **LDAF.** Done. The source-id grammar `<publisher>.<series>[.<region>].<vintage>` is in P5B §33.4's
    `DataSourceRecord`. `--source` takes the key without the vintage, and Journey D now uses `ldaf.quarterly`.
8. **P3A.** Done by the P3A integration. `GrowthValidity` is in §14. `CellId`, `TileId` and `UnitId` have S0
   homes, per P3A §13's preamble, and `UnitRef` stays §13's spatial reference.

## Carried to round 4, from the P3A integration

- **P3B:** G-SEP-1 should state P3A's condition (INV-SCHED-7/8). §20 builds the evaluators and the objective, §26
  builds `VoiProblem`, and the §20.3 carry-timing gap of $1.67 needs closing.
- **P3C:** "§16's road plan", cited from QoE 4, needs a home.
- **P5A:** set the M2 crate layer order (regime < schedule < value).

## From bead refresh R3b (lead items)

1. **P3A gates promoted.** Done. GATE-GROW-FIAEST-01 (M1, BD-158) and GATE-REG-SEARCH-01 (M1, BD-183) are in the
   §40.3 Growth row, and GATE-SCHED-YIELD-01 (M2, BD-364) is in the §40.4 Growth and schedule row, each with its
   gate_beads row. gen_beads exits 0, with 124 exit-gate runs matched.
2. **Carried to round 4, routed to each part's R4 integrator:**
   - **P3B §19.13.** Rework the mismatch example under the fixed-λ §10.3 rule: at λ = 1.8, eight mismatches cross
     the K = 5 bar of 100, and five cross at K = 1. Reconcile its 540-sale example with P2 §10.9's figure of 546.
   - **P3A §13.4 and §14.3, P2 §8.4.**
     - Pin the NAD83↔WGS84 Helmert parameter set, or a numeric identity tolerance.
     - Rename UA-FSIM-QMC to UA-FSIM-13.
     - Add TileId to P2's S0 homes table.
     - Align §14 and §15.4 with ADR-REG-04's Assumed default.
   - **P3B §17.10 and §26.11, P3C §25.3.**
     - G-SEP-1 takes §16.5's conditions.
     - §26.11 builds the caller-side VoiProblem, with `--cards`, `--ownership` and `--sizes`.
     - QoE class 1 points at SustainedYieldClaim.
     - The class-4 road input gets a home.
   - **P3B §19.3 and P5A §30.6.** Scope NB-1's fnx check to MinCostWelfare. FF-NX-00 also admits the dispatch
     consumer, and the bypass fixture expects zero traded flow.
