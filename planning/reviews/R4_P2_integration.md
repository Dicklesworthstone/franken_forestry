# Round-4 P2 integration (§7–§12)

P2 moves from **132,590 to 129,309 UTF-8 bytes (−3,281 B)**, within the net-zero budget.
The pre-edit copy is `$BUILD_SSD/tmp/r4p2i/pre/P2.md` (SHA-256
`3b976fbab3450532654c1b78d8be82f2d5f29547f2b23c0a41c06617200cf97c`). The only part source edited is
`planning/plan_parts/P2.md`. The checker reports and traces are in the SSD scratch directory.
`planning/repro/r4_p2_checks.py` is the new seeded standard-library repro.
Other-part proposals are in `planning/reviews/R4_CROSS_PART_from_P2.md`.

## Review dispositions

| Item | Disposition | Integrated result |
|---|---|---|
| C01 | Applied with changes | Raw n at design ρ, full-horizon null screen, refusal and shared study. |
| C02 | Applied with changes | One §10.6 UpdateUnit and receipt, frozen cut order and atomic replay. |
| C03 | Applied with changes | Byte grammar, five roots and the hand-checkable empty object. |
| C04 | Applied with changes | Publisher clocks, strict FIA roster, exact calibration and witness alias. |
| C05 | Applied with changes | CaseDisposition, probes, corrections, targeted debit and monitor fixtures. |
| C06 | Applied with changes | World joins, general UU rule and preserved NL-1 colour composition. |
| C07 | Applied with changes | S0 types, RecordTime, TileId, exact meet and named validity edge. |
| C08 | Applied with changes | Four determinism classes, verified HumanAct and P4 world/tenant ids. |
| C09 | Applied with changes | Fuzz rule home, gap accounting and overlap handling. |
| C10 | Applied with changes | Forecast and monitor types, alarm location given by a settlement digest. |
| C11 | Applied with changes | Envelope summary, CeilingId and AboveCeiling trigger; FamilyKind is S0. |
| C12 | Applied with changes | ADR reasons expanded; hash throughput claim removed. |
| C13 | Applied with changes | Trimmed lineage and examples; kept colour, decay and conflict rules. |
| C14 | Applied with changes | Trimmed basis/support restatements; kept rounding residual and roll-ups. |
| C15 | Applied with changes | Trimmed counts and repeats; kept witness, evidence and colour rules. |
| C16 | Applied with changes | Trimmed guard/ledger prose; kept verification, quarantine and remedies. |

The receipt binds study, lane, segment, ordinal, cut, snapshots, roster digest, ordered due slot states,
resolution claims, score and monitor values. The roster digest uses concatenated fixed-width raw forecast ids.
An ordinal is committed with its monitor state once; changing its roster cannot open a second settlement.
Cut/slot order freezes before outcomes so partitioning cannot select favorable pairs. First-availability
ordering remains for snapshots. The final P5A §30.6 P-8 convention supplies the canonical JSON encoding.
A later M4 scope record re-reads the same study, without a second α charge.

## Independent arithmetic and rejected replacements

| Quantity | Independent result | Disposition |
|---|---|---|
| 3 SD clip n80 (1/2/4) | 337/398/624, 6,000 paths each | Keep 329/394/624 as approximate references. |
| 3 SD clip, pairs at 0.0068 | 412 from 6,000 | Use 412 as the seeded sensitivity. Review gave 422. |
| 5 SD, pairs at ρ = 0 | 548 clipped; 546 refusal | Keep 546 for refusal. Clip model estimates vary by seed. |
| 5 SD, m_b = 2, ρ = 0.0068 | 570 with refusal | Keep as a sensitivity, with the dependence and refusal assumptions. |
| Null at 0.0017, singles | 258/16,000 = 1.61% over 8q | Keep approximate vicinity. |
| Null at 0.0064/0.0068, pairs | 1.47%/1.58% over 8q | Seeded counts were 235 and 253 of 16,000. |
| Null at 0.0068, pairs | 1.06% over 6q | Review's 1.70% (8q) and 0.84% (6q) differ. |
| F-pivot at F = 1 | 0.00720 at 40q; 0.00619 at 50q | 100,000 draws each. Keep the inversion rule. |
| Quarterly wealth | 1.5⁷ = 17.1 after 8, first possible crossing 11 | Correct 1.5⁸; the first bet is zero. |
| Calendar, from week 2 | 394 → 16.7 mo; 546 → 23.0 mo; 570 → 24.0 mo | Week 6: 17.6 and 23.9 for 394 and 546. |
| CAL-01 R = 500 | 0.957 joint at foil 0.65; union bound 0.956 | Exact binomial with independent worlds. |
| CAL-01 foil sensitivity | 0.987/0.896/0.108 at 0.62/0.66/0.70 | Joint figures assume independent legs. |
| CAL-01 size sweep | First stack/whole 352/466, stable from 368/488 | Stability checked through 500. |
| Monitor KATs | Coverage 26.5/103.4; drift at 20, e = 111.99 | 100 is threshold at update 32. |
| CAS | 0 B, 1 B, 4 MiB, 4 MiB + 1 B and 100 MiB | All five match; 100 MiB exercises two levels. |

The old exact-looking simulation replacements 334/396/628, later-index estimates and the heavy-tail
`PerSlot` count were not carried into normative text. Their role is handled by the registered power
calculation and dated lane report. The Gaussian runs illustrate first crossing before refusal; the live
gate also excludes a study that breaches before its disposition. Full-horizon replay is a screen for the
registered generator and does not establish the conditional-null assumption on live data.

## Routed items received at start

| Source | Item | Disposition |
|---|---|---|
| R4_CROSS_PART_from_lead.md #1 | FMT-SETTLE-1 | Applied in §10.6 and PART-REGISTERS. |
| R4_CROSS_PART_from_lead.md #2 | FCST-01 clock/SLA | Applied, with the seven-day eligibility cut. |
| R4_CROSS_PART_from_lead.md #2 | FCST-02 FIA roster | Applied, with strict timing and dated addendum. |
| R4_CROSS_PART_from_lead.md #2 | FCST-03 power, span and study | Applied with changes as above. |
| R4_CROSS_PART_from_lead.md #2 | OPEN-FCST-1 tombstone | Applied; the alias is filtered from the live OPEN index. |
| R4_CROSS_PART_from_lead.md #3 | OracleId, Milestone, GateRecordId | Applied via §35.2 and §36.1. |
| R4_CROSS_PART_from_lead.md #4 | Refclass and id registry paths | Applied as literal paths in §7.4 and §12.4. |
| R4_CROSS_PART_from_P3C.md P2 #1 | AbsenceClass | Applied with inclusive q_min, extent, season and expiry. |
| R4_CROSS_PART_from_P3C.md P2 #2 | Shared P3C DTOs | Applied via §8.4 references to §§21.6, 23.4, 24.4 and 25.4. |
| R4_CROSS_PART_from_P3C.md P2 #3 | DeterminismClass | Three variants rejected; four preserve contracts. |
| R4_CROSS_PART_from_P3C.md P2 #3 | EvidenceRef | Applied; addresses the retained envelope. |
| R4_CROSS_PART_from_P3C.md P2 #3 | HumanAct | Applied as verified payload of the HumanAct ledger kind. |
| R4_CROSS_PART_from_P4.md P2 #1 | S0 WorldKind, W/TEN ids and Replay pointer | Applied by citation; P4 owns §28.6. |
| R4_CROSS_PART_from_P4.md P2 #2 | Witness retirement | Applied as the single §28.17 pointer. |

Lead rulings accounted for: both the §10.6 type and its uses say CaseDisposition; P4 keeps its confirmation
type. INV-SUP-3 cites neither of its two consumers. INV-CLAIM-2 owns general decision-facing UU.
TileId is present in §8.4. The outbound file names every required FCST-03 alignment site (§2 BET-4,
§36, §40.5, App. D.4 and D.5) and the sibling contract items.

## Coverage

**ADRs checked 36/36; beads checked 107/107.** Beads include 96 title or done_when citations in the live table,
five supplemental WP-01/02/08 exit/gate rows, and six additional companion cross-part rows from the review.
The live bead table includes repairs absent from the review snapshot, including BD-315's ownership and the
canonical scripts in BD-061/067/070. The coverage is plan/readiness review; no implementation was executed.

## Bead items for the lead

- **BD-276.** In the BD-276 done_when overlay in `planning/beads/lead_patches.tsv`, change “Closed by Human
  Disposition” to “Closed by a Human with CaseDisposition”; the generated `beads.tsv` carries that old text.
  Keep the BD-276 source automaton; require the typed ProbeRef, debit against the frozen catch-all revision,
  custom floor 0.10 yielding 1/8 from 3/20, 490 and 330, and `e2e/investigate.sh`. P4 confirmation beads keep
  Disposition.
- **BD-030, BD-049, BD-051.** Put WorldKind in core authz, test W/TEN and 114 on kind/instance/tenant mismatch.
  Assert exact NL-2 meet, `domain.<axis>` on 210, and 109 without a registered conversion.
- **BD-032/035/037/038/039/042/043/044/045/047/050, BD-277/281 and BD-449.** Use the now-defined type homes
  in §§7.4–10.6, §12.4 and P4 §28.6. BD-048 should test a raised family floor. BD-043 uses INV-SUP-3.
- **BD-052 / BD-315.** BD-315 already owns the claim-ceiling registry and guard; reference its 492 refusal
  from BD-052's existing AboveCeiling summary fixture.
- **BD-060/065/066/067/068/070/078/079/082.** Keep the registered ledger/witness interface outcomes. Use
  seven SegmentKey fields, and the `e2e/` script paths already used by generated rows. Name the tampered
  bundle refusal by condition (218 digest failure, 225 unanchored registration), CAS/frame/head/ack crash
  cuts, committed corruption 218 and GC pinning, plus all four anchor attacks using at.hi < available.lo.
  Name the sealed replay script with OS permission denial and match/219. Drop bare test-passing boilerplate.
- **BD-061.** Match all P2 CAS roots including 100 MiB; assert the empty body, one-byte framing, ordering,
  corrupt-byte 218 and `e2e/cas.sh`.
- **BD-274/275/283/285/286.** Use UpdateUnit and frozen slot order, coverage 103.4 at tick 32, DriftMonitor
  111.99 at tick 20, and distinguish worst-case inputs to one-sided Race and two-sided BlockPair. Exercise
  per-slot 231 and raw d_mean > 0 on PerSlot, then rerun the same digest. BD-283 cites the new reprised
  §10.9 script for capped-bet fixtures. BD-286 title cites steps 3–5.
- **BD-291/296.** Separate due-publication SLA from M0 acceptance; make the M1 FIA gate the strict C052 due
  registration audit, with dated sensitivity addendum. VALIDATION_PROBE_R3 §9 lists proposed ancestry
  BD-296 → BD-186 and BD-285; reconcile with the lead's ancestry pass.
- **BD-401.** Name the fixture `agent_assertion_fixture` (Assertion with Agent principal).
- **BD-432.** Key reruns on study/lane/segment/ordinal, include FMT-SETTLE-1 snapshots and slot states,
  and name d_mean 0 → 1 and x 0.5 → 1. A restatement advances no monitor.
- **BD-495/526/527.** Compare raw n to n_req, record the archive F-pivot and frozen replay horizon, report
  n_eff as a diagnostic, and share the study digest. Keep skills/crossings separate from admission. Any
  live 231 disqualifies the study. Retire the fixed ρ and clipped-count text from the live closure.
- **BD-090/105/464 and BD-432.** Confirm the §8/§12 interface ancestry documented in the probe and the
  lead's R4 bead pass before refresh. Where still missing, route dependencies to BD-059 and BD-061 as
  appropriate. OPEN-FCST-1 is an alias; FMT-SETTLE-1 is a new register id.

## Checks

| Check | Result |
|---|---|
| `gen_registers.py planning/plan_parts --out /dev/null` | problems=0 |
| `assemble_plan.py --check` | problems=0; 988,390 prose bytes in the checked snapshot |
| Scratch assembly and `check_xrefs.py --plan` | P2 0. Whole plan 3 other-part items below. |
| `check_types.py --plan` | R4 start 98; pre-edit live 70; final live 8. P2 first-use findings 35 → 0. |
| `planning/repro/r4_p2_checks.py` | drift=0 |
| `planning/repro/appendix_d.py` | drift=0 |
| Changed P2 line width, fence pairing, budget | All new lines ≤ 118 chars; fences paired; −3,281 B. |

The checked snapshot attributes the remaining items to P4's uncited G-COI-ALLOC, P5A's external RFC
subsection notation and P5B's uncited 260. Earlier runs also saw P3A's obsolete UA-FSIM-QMC and P5B's
unregistered 272. These were routed to their owners. The legacy 11,000-line warning still prints.
R4_RULES §2 retired that line cap.
