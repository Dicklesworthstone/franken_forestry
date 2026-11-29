# R6 register — lead lane (2026-11-28)

Items owned by the lead (R6_RULES §4). Agreement: W = wholeheartedly, S = somewhat, D = disagree.

| Item | Disposition | Plan locations | Beads | Agree | Reason |
|---|---|---|---|---|---|
| A01 bootstrap cycle | Already addressed (R5 lane A row 2: standalone WP-00/WP-01 gate export, BD-540 intake) + Applied (artifact graph check) | §0.5 (via BD-626), §41.2 | BD-626 (`xtask check-artifacts`, fixture `gate_recorder_consumes_downstream_codec`); BD-029 `depends+` | W | The cycle was real and invisible to declared edges; deriving the graph from produced/consumed artifacts is the general fix. GEN:CRITPATH regenerates, so the critical path is updated automatically. |
| A05 charter | Applied | §1.4 ADR-CHARTER-01, OPEN-THESIS-1, registers | — | W | The loss order made guard strength the objective; the owner's stated goal was ranked last. The charter keeps the guards as constraints and keeps `MinimaxVsStatusQuo` as the production default. |
| A07 early vertical slice | Applied differently | §40.1 (affirmative value, ADR-TRACK-01, `Track`), §40.2–§40.6, §40.7 | WP-18: BD-600–BD-611, BD-619; GATE-SLICE-01 at M1–M4 | W | The first slice decides in M1 (≤ month 6), not in M0: the growth and value kernels it must reuse rather than duplicate (BD-189, BD-229) close at M1, and the review's own acceptance forbids a second implementation. M0 carries the contract plus learning actions. |
| A08 partner learning and three eligibilities | Applied | §40.1 real-world eligibility, §40.2/§40.4 deliverables, §40.7 rows, §40.8 clock | WP-19: BD-620–BD-625, BD-634; OPEN-PARTNER-1 | S | Earlier partner and data-rights work and real-source data in read-only analysis are clearly right. Admitting narrowly scoped reversible `RealAction` trials from M3 is an owner policy change; it is gated behind §28 eligibility defaulting to Denied, and the owner can keep Real closed. |
| A09 schedule model | Applied | §41.2 schedule model and parallelism rules, §40.1 ADR-TRACK-01 | BD-627 (`xtask schedule`); BD-623 agreement clock | W/S | W on the wording fix (the WIP alarm warns, exit 0) and on reporting ranges and bottlenecks; S on per-bead duration fields, which are only worth their bookkeeping if refitted from actuals (required in BD-627). |
| A10 surplus creation vs capture | Applied (lead text; `ValueBridge` type in P3B §20) | §1.4 "Created value is not captured value", target wording | BD-603, BD-608 capture fixture pair | W | For a stumpage seller with θ = 0, haul and recovery gains accrue to others unless a contract captures them; this is the most consequential economic correction in the review. |
| A12 specification compiler | Applied as program J1; OPEN index fixed | §5.3 J, App. H.1 `registries/capabilities.toml`; `assemble_plan.py` no longer indexes tombstoned OPEN rows | BD-645 | S | Valuable for catching contradictions, but generating docs and bead skeletons from one model can couple oracles to implementations; kept the review's safeguard (never generate expected answers). OPEN-SUB-ED25519 was a retired row still listed in §39.3. |
| H01 owner workbench | Applied (WP-18, not a program) | §5.3 note, §40.4 | BD-606, BD-607 | W | Measuring comprehension and detected errors before polish is the right first experiment. |
| H02 / X2 / FS-18 causal learning network | Applied | §5.3 A | BD-636 | W | The only route to evidence that unlocks thinning, fertilisation and genetics faster than public series. |
| H03 / AX-01 tree-to-product quality | Applied | §5.3 B | BD-637 | W | Grade and outlet value exceed volume gains; the rent-versus-value split keeps it honest. |
| H04 / FS-16 climate-adaptive regeneration | Applied | §5.3 G | BD-642 (gains BD-689 dep when WP-17 exists) | S | Right direction, but the first experiment is simulation-only, so its evidence class stays low for years. |
| H05 / H13 / AX-04 resilience and financial structures | Applied | §5.3 F | BD-641 | W | A covenant-rejected acquisition resolved by structure is a sharp, falsifiable first test; static vs nested CVaR must be declared. |
| H06 strategic market laboratory | Applied (merged into E) | §5.3 E | BD-640 | S | Unidentifiable equilibrium models invite false confidence; kept only with the survive-several-response-families rule. |
| H07 / AX-05 sensing portfolio | Applied | §5.3 C | BD-638 | W | "Prefer repairing a biased mill scale over another inventory" is an excellent acceptance case. |
| H08 / X1 statistical contract compiler | Applied | §5.3 J2 | BD-646 | W | Attacks the review's recurring defect class (right formula, wrong null) at its source. |
| H09 / AX-03 contract and mechanism design | Applied | §5.3 E | BD-640 | W | Converts created surplus into captured cash; signing stays outside the optimiser. |
| H10 / X4 / A15 permanent adversary | Applied (program J3; A15 doctrine text is the P4 lane's §35) | §5.3 J3 | BD-647 | W | The review's counterexamples all passed plausible examples; a generator over the contract space is the durable fix. |
| H11 / AX-02 public-company underwriting | Applied | §5.3 I | BD-644 | W | Useful before field autonomy; real identities stay in a separate read-only plane. |
| H12 multi-owner coordination | Applied | §5.3 D | BD-639 | S | Real value for small owners, but negotiation failure and transaction costs usually dominate; the exact small case is the right first step. |
| A16 preserve list | Preserved (no change) | worlds §28/§31.5, availability time §9, noninterference and keyed CRN §27, budgets §36, labels §7, law as constraints §15/§23, terminal obligations §20, occurrence ids §12/§28; GATE-WOOD-05 §17.13 | — | W | Every R6 lane change kept these separations (the P4 register checks them explicitly). The WOOD "circle" is already split: GATE-WOOD-05 admits the feed and GATE-WOOD-04/03 close `NotApplicable` without it, so no wording change was needed. The review's "not a defect" findings (graph counts, nonanticipativity test, Cox disclosure) agree with the R5 record. |
| X3 decision robustness certificates | Routed (P2 lane §7; P3AC §15) | — | — | W | Belongs with the claim lattice (A14). |
| Owner summary §3 strategic items | Applied (A05, A06 via P4 lane, A07, A08, A10) | as above | as above | W | — |
| Owner summary §4 ambition A–J | Applied as §5.3 programs A–J | §5.3 | WP-20 | W | — |
| Owner summary §6 revision order | Applied as lane priority order (foundations first) | MO/R6_INTEGRATE_LANE.md | — | W | — |

## Bytes and checks

- Lead prose added: §1.4 charter and capture bullets, §5.3, §40/§41 changes, App. H.1 three rows, `Track` code block
  (≈ +21 KB, inside the +45 KB lead budget; measured exactly at the round's final verify).
- New ids: ADR-CHARTER-01, ADR-EXPAND-01, ADR-TRACK-01, GATE-SLICE-01, OPEN-PARTNER-1; WP-17–WP-20.
- Beads: 36 in `beads_R6_LEAD.tsv`; closer patches in `patches_R6_LEAD.tsv`; 4 GATE-SLICE-01 rows in `gate_beads.tsv`.
- The lead's beads add 0 to the longest chain (101 beads with or without them; the lanes' additions moved it from
  the R4 value of 88).
- Open after this pass: types `EvidenceOutcome`, `RiskPreference`, `RealSourceData`, `RealOutcomeClaim`,
  `RealAction`, `ValueBridge` wait on the P4 and P3B lanes; BD-610 and BD-642 gain `depends+ BD-689` when WP-17 exists.

## Items for other lanes

- P3B: §26 decision card (BD-220) gains the ADR-CHARTER-01 fields (R6_RULES §6).
- P4: §28 `RealAction` eligibility rules for registered reversible trials (R6_RULES §6).
- R7 (after this round): the R5 probe's structural defect classes (unowned crate unlocks, unregistered verbs,
  schema-less registries, layer breaks) are swept with a new deterministic checker, not by patching sampled rows.
