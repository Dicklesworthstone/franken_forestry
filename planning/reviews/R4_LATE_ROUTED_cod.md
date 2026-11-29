# Round 4 late-routed integration for cod_2

Reviewed all seven route files and checked the incoming dispositions in the P3A, P3B and P4 integration
reports against the current plan text. Also checked the lead report (§7) and the Part V report (§3).
Backups are at `$BUILD_SSD/tmp/late_cod/pre/`.

## Routed items

Item numbers follow the source's target heading. For bulleted sources they follow bullet order. Bytes are UTF-8
changes for this pass. See the notes below for the scope of partial applications and the Part V confirmations.

| Source file | Target/item | Disposition | Reason or location | Bytes |
|---|---|---|---|---:|
| R4_CROSS_PART_from_lead.md | P3A 1 | Already applied | §13.8 and register cover all four geo gates at M2 | 0 |
| R4_CROSS_PART_from_lead.md | P3A 2 | Already applied | §14.8 and register cover M0 lift/cost dispositions | 0 |
| R4_CROSS_PART_from_lead.md | P3A 3 | Already applied | §15.4 S0 RuleId and owner registry path | 0 |
| R4_CROSS_PART_from_lead.md | P3B 1 | Already applied | §19.11 named LDAF consumer refusal test | 0 |
| R4_CROSS_PART_from_lead.md | P3B 2 | Already applied | §19.13 MKT-01 cadence and MKT-03 exclusion | 0 |
| R4_CROSS_PART_from_lead.md | P3B 3 | Already applied | §20.1/§20.3 FS-1 cash, carry and basis match | 0 |
| R4_CROSS_PART_from_lead.md | P3B 4 | Already applied | §26.12 GATE-DEC-01 and register | 0 |
| R4_CROSS_PART_from_lead.md | P4 1 | Already applied | §27.20 exact PairedT, futility and value n = 101 | 0 |
| R4_CROSS_PART_from_lead.md | P4 2 | Already applied | §27.19 receipt details and §27.7 quote bookkeeping | 0 |
| R4_CROSS_PART_from_lead.md | P4 3 | Already applied | §28.15 isolated ratifier, approval and verification | 0 |
| R4_CROSS_PART_from_lead.md | P4 4 | Already applied | §29.12 journeys, §27.15 share, §28.16 Sim gate | 0 |
| R4_CROSS_PART_from_lead.md | P4 5 | Already applied | Both KILL register lines in §27.20 and §28.16 | 0 |
| R4_CROSS_PART_from_lead.md | P4 6 | Already applied | Literal registry paths in §27.4 and §28.6 | 0 |
| R4_CROSS_PART_from_P2.md | P3A 1 | Already applied | §13.5/§14.5 use INV-SUP-3 and keep local tests | 0 |
| R4_CROSS_PART_from_P2.md | P3A 2 | Already applied | §14.3 uses UA-FSIM-13 and retires old row | 0 |
| R4_CROSS_PART_from_P2.md | P3B 1 | Already applied | §19.13 raw n_req, same study, fixed λ | 0 |
| R4_CROSS_PART_from_P2.md | P4 1 | Applied | §27.20 settlement and §29.4 Human close | +205 / +77 TSV |
| R4_CROSS_PART_from_P2.md | P4 2 | Applied | §28.7 cites G-COI-ALLOC at release | +179 |
| R4_CROSS_PART_from_P3A.md | P3B 1 | Applied | §26.11 uses late-aware choose and shared selectors | +20 |
| R4_CROSS_PART_from_P3A.md | P3B 2 | Applied | §17.6/§17.9 road replay and §17.10 G-SEP-1 | +459 |
| R4_CROSS_PART_from_P3A.md | P3B 3 | Applied in part | §20.7 cites §15.1. §20.3 timing already fixed | −96 |
| R4_CROSS_PART_from_P3A.md | P4 1 | Applied | §27.14 cites grid home; retains workload costs | −365 |
| R4_CROSS_PART_from_P3A.md | P4 2 | Applied | §27.9 enclosure check, §27.12 KA fixture cite | +69 |
| R4_CROSS_PART_from_P3B.md | P3A 1 | Applied | §16.4 typed quota and §17.3 projection | +492 / +22 P3B |
| R4_CROSS_PART_from_P3B.md | P3A 2 | Applied | §16.4 caller inputs and quote horizon | +178 |
| R4_CROSS_PART_from_P3B.md | P4 1 | Applied | §29.4 M2 VOI and non-grant buck flag schema | +456 |
| R4_CROSS_PART_from_P3B.md | P4 2 | Applied | §28.14 world-first refusal; §27.4 YearFraction | +53 |
| R4_CROSS_PART_from_P3C.md | P3B 1 | Already applied | §17.5 upkeep uses card basis and §23 schedule | 0 |
| R4_CROSS_PART_from_P3C.md | P3B 2 | Already applied | §26.8 M4 CashBridge digest and 512 | 0 |
| R4_CROSS_PART_from_P3C.md | P4 1 | Already applied | §27.3 tombstone, §27.6 ADR/§21.6 payload | 0 |
| R4_CROSS_PART_from_P3C.md | P4 2 | Already applied | §28.13 equipment boundary and 420 | 0 |
| R4_CROSS_PART_from_P3C.md | P4 3 | Already applied | §28.11 Label and §28.12 Untrusted | 0 |
| R4_CROSS_PART_from_P3C.md | P4 4 | Already applied | §28.8 fenced absence and new release | 0 |
| R4_CROSS_PART_from_P4.md | P3A 1 | Already applied | §14.4/§14.8 exact workload and M2 trigger | 0 |
| R4_CROSS_PART_from_PartV.md | P3A 1 | Bead handoff | §14.3 already cites L-06. BD-160 is below | 0 |
| R4_CROSS_PART_from_PartV.md | P3B 1 | Already applied | §19.3 projection and §19.14 OPEN owner | 0 |
| R4_CROSS_PART_from_PartV.md | P4 1 | Applied jointly | Same COI edit as the P2 route above | 0 |
| R4_CROSS_PART_from_PartV.md | P4 2 | Already applied | Part V §3 records all four confirmations | 0 |

## Integration details

- P3A's `ContractQuota` uses P2's exact ledger quantity and an explicit measurand. P2's `Qty` is generic over
  dimension and basis. The §16.4 row stays independent of §17's DTOs, while its frozen resource binding identifies
  the signed contract, outlet and full product spec. §17.3 projects both bounds, and the checker evaluates
  accepted flow by draw on the signed basis. WP-11 reports lower and upper duals separately when available.
- P3B already used distinct road and capital candidate IDs. §17.6/§17.9 now pin the replay period, route sets
  and fixed policy. G-SEP-1 permits binding rows under additive expectation when the independent winner is
  feasible, with pointwise dominance and a fixed benchmark required under regret or CVaR. §26.11 now uses the
  two decision times already defined by §14.7. §20.3 already uses end-year carry, and §20.7 now cites §15.1
  for the KA-1a sign change.
- §19.13 already uses the conditional Gaussian refusal values of 546/570 and the same M3 study. Its 540 clipped
  example and P2's independent 548 clipped draw use a different scoring predicate from the live refusal design.
  GATE-MKT-03 already retains the fixed λ = 1.8 threshold and the non-blocking NotRun/Pending dispositions.
- P4 uses the existing P2 `FixedEpisodePeriods` mode and `CaseDisposition`. OPEN-AUTH-10 remains in §28.17.
  §29.4 records the close role and the TSV adds its existing canonical leaf. §29.4's VOI selectors and buck forms
  match the TSV and their §26.11 and §17.12 owners. The ratifier is a separate binary with the §28.15 contract.
- §27.9 checks every corner and each varying axis. Corner extrema bound multilinear interpolation, and a proof
  of the true-value error is needed to use that bound for a receipt. Uncertified or coupled states use the
  registered fallback. §27.14 keeps the table count and core-hours from §14.4's fixture.
- Part V §3 records every P5A/P5B handoff in the six inbound route files, including those grouped into one row.
  There are no unrecorded P5A or P5B items.

## Byte budget

| Part | Round 4 start | Late pass start | Final | Late pass | Round 4 net |
|---|---:|---:|---:|---:|---:|
| P3A.md | 168,011 | 166,225 | 166,895 | +670 | −1,116 |
| P3B.md | 136,910 | 136,282 | 136,687 | +405 | −223 |
| P4.md | 149,924 | 149,825 | 149,692 | −133 | −232 |

The P4 route edits total +597 B before 869 B of cuts to repeated wording in §27.2, §27.7, §28.2, §28.4, §29.4
and §29.9. A concurrent bead refresh exposed five previously implicit refusal references. P4 now cites them
at the affected call sites (§27.10, §27.16 and §29.9; +139 B). The separate TSV addition is 77 B. Each plan
part remains below its Round 4 starting size.

## Verification

Ran `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/late_cod/` after the plan edits.

| Check | Result |
|---|---|
| Assembly and register generation | Both assembly modes and `gen_registers` reported `problems=0`. |
| Cross-references | `xref problems=0 (refs=0 ids=0 verbs=0 uncited=0)`. |
| Reproduction scripts | All 10 reported `drift=0`, including `appendix_d.py` and `r4_late_cod_checks.py`. |
| Type scan | 5 global undefined names, all in bead outcomes, versus 6 at late-pass intake. |
| Bead generation | 506 beads, 1,527 edges, zero cycles and zero warnings. |
| Ancestry | 7 candidates on 7 beads, zero ambiguous owners. Expected before bead refresh closes. |
| Added lines | All added plan, TSV, report and repro lines are ≤ 118 characters. |

`verify_all.py` exited 8 solely because its ancestry check requires zero candidates. The full per-check reports
are in the output directory. The late repro independently computed 975 continuation cells, 4.68 s per tuple
(3.744 s with shared stepping), and 2.47 core-hours for 1,900 tables. The old start-year carry treatment reduced
the wait value by exactly $5/3 per acre. End-year carry gives a $204.72/ac wait gain in the $18/t fixture, equal
to the gain when carry is excluded from both alternatives. The script also checks quota isolation and the
interpolation counterexample. No numerical change failed to reproduce.

## Bead items for the lead

- BD-157 and BD-262. Use §14.4's table fixture and the exact n = 475 reference workload. Keep M0 kernel evidence
  separate from the integrated request cap and M2 fallback in §14.8.
- BD-160. Change the Sobol/Owen lift from L-05 to L-06 and retain the UA-FSIM-13 home.
- BD-211 and BD-360. Exercise §16.4's contract-specific quota. Check both inclusive endpoints, reject a shortfall
  and an overflow in individual draws, and keep other contracts and incompatible product/basis rows out of the
  sum. Expose the row and bound for each available dual. BD-473 should distinguish binding-but-feasible
  independent optima from true row breaches and require the fixed benchmark in regret/CVaR cases.
- BD-212. Bind period, pre/post route-set digests and fixed-policy digest. Check that only unlocked units are
  re-solved and that the changed network applies from `ready_at`.
- BD-221. Assert both front ends select the same frozen problem and estimate per size. Include a lead-time case
  in which the chosen action changes under the same weights, and check switching EVSI and delay separately.
- BD-239 and BD-251. Check every corner and varying axis in the continuation test, capture axes and input
  digests, and exercise the feasible fallback when an interior bound cannot be certified.
- BD-276. Close with `CaseDisposition` and a Human act. An Agent close returns 330/7. For the calibration
  aliases, keep one `FixedEpisodePeriods` settlement per frozen Sim period and a shared run and gate record.
- BD-400. Check that the release record binds the TIMO allocation's rule edition and that a cross-fund trade
  without independent Human approval refuses 318.
- Prior integration reports retain their bead handoffs for the already-applied routes, including BD-201,
  BD-209, BD-524–BD-526 and the market disposition checks. Bead source files were left for the lead.
