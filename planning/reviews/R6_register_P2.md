# R6 integration register — P2, cod_1

Review date 2026-11-28. Rows are in integration order. Sizes are plan bytes at the item checkpoint before the final
compression and reconciliation pass.

| Item | Disposition | Plan and fixtures | Bead patches / new beads | Net bytes | Agreement and reason |
|---|---|---|---|---:|---|
| M01 | Applied differently | §10.6 ADR-FCST-08, FMT-RANKAUDIT-1 and M01 repro | BD-274, BD-285 / BD-650 | +1,980 | Wholeheartedly. Uniform discrete insertion ranks give the required conditional mean; live receipts retain independent entropy and seeded fixtures use Philox. |
| M02 | Applied | §10.6 FMT-NULL-1, App. D.5 and M02 repro | BD-274, BD-275 | +2,642 | Wholeheartedly. A marginal PIT or a fixed-reference rank cannot justify predictable bets in the live filtration. |
| M10 | Applied | §12.3 ADR-LEDGER-01, §12.4 commit, §12.5/§12.6 and M10 model | BD-060, BD-062, BD-078 / BD-651 | +2,155 | Wholeheartedly. Stable lock identity makes the fence atomic; directory sync makes the acknowledged publication durable. |
| A11 | Applied | §12.3 ADR-LEDGER-06, §12.4 FMT-RECOVERY-1, §12.5/§12.6, App. H/I generated rows, A11 repro | BD-040, BD-078 / BD-652 | +3,366 | Wholeheartedly. Byte integrity is compatible with rollback of effect identity, revocations and spent alpha. |
| M17 | Applied | §7.4 ADR-CLAIM-08, FMT-CLAIM-2, App. D.6 and M17 repro | BD-044 | +1,979 | Wholeheartedly. A confidence region for a mean and a prediction interval for a future draw require different targets. |
| M18 | Applied | §7.3/§7.4 ADR-CLAIM-09, §8.4, M18 and moisture repro | BD-049, BD-055 | +1,603 | Wholeheartedly. Dependence and distribution shape determine difference uncertainty, and a nonlinear transform must receive the input region. |
| M03 | Applied | §7.4/§7.5, §10.7/§10.8 FMT-CALCERT-1, §11.4 and M03 repro | BD-045, BD-052, BD-283, BD-286 | +1,547 | Wholeheartedly. Power to find one large miscalibration cannot certify adequacy for the decision. |
| M05 | Applied | §10.6/§10.7/§10.9, App. D.5 and M05 repro | BD-285, BD-286, BD-495 | +826 | Wholeheartedly. Span normalization changes the weights applied to raw score differences. |
| M11 | Applied | §8.3–§8.6 ADR-MONEY-03 and FMT-DISCOUNT-1, App. D.1 and M11 repro | BD-039, BD-040, BD-233 / BD-653 | +3,007 | Wholeheartedly. The ledger mantissa can remain i128 when the discount engine proves its final rounding. |
| M07 | Applied | §7.3–§7.6 FMT-CAUSAL-1, §11.4 family tags and M07 repro | BD-046, BD-057 | +2,371 | Wholeheartedly. A randomized contrast can identify a scoped population effect while each missing individual outcome remains unobserved. |
| FS-07 | Applied | §7.3–§7.6 FMT-SURVEYLIK-1 and FS-07 repro | BD-047 | +429 | Wholeheartedly. Low sensitivity carries information, and clearance expiry does not change past occupancy evidence. |
| M12 | Applied | §8.3–§8.7, §24 scale ticket and M12 repro | BD-032, BD-035, BD-036, BD-039, BD-042, BD-049 | +432 | Wholeheartedly. Actual lumber board feet are physical volume while log scale and nominal tally use rule-specific bases. |
| M13 | Applied | §10.6/§10.8 and §12.3, FMT-FCST-2, FMT-FORECASTER-1, FMT-SETTLE-2, M13 repro | BD-065, BD-277, BD-280, BD-285 | +1,213 | Wholeheartedly. Procedure identity accumulates evidence without obscuring exact execution attribution. |
| M14 | Applied | §12.3/§12.4/§12.6, OPEN-LEDGER-2, 243, M14 repro | BD-040, BD-067, BD-652 | +1,661 | Wholeheartedly. Long-horizon decoding and payload retention are independent of same-host crash recovery. |
| M16 | Applied | §8.4 `Dirac`, §10.6/§10.8, App. I 239 and M16 repro | BD-273, BD-277, BD-279, BD-287 | +400 | Wholeheartedly. Proper scores handle an explicit degenerate law and penalize a wrong point mass. |
| M19 | Applied | §8.3/§8.4, §27.12 KA-12 and M19 repro | BD-031, BD-033, BD-243, BD-732 | +15 | Wholeheartedly. The old toy code already normalized the price multiplier, and the corrected text now describes that calculation and the unit conventions. |
| A14 | Applied | §7.4 ADR-CLAIM-10 and FMT-ROBUST-1, §8.4 joint FlipBound and A14 repro | BD-048, BD-055 / BD-654 | +1,684 | Wholeheartedly. A verified shared dependency can cancel exactly, while joint movement can defeat one-variable bounds. |

## Checks

| Check | Result |
|---|---|
| `assemble_plan.py --out` and `--check` | 0 problems on both commands |
| `gen_registers.py` | 0 problems |
| `check_xrefs.py` | 0 lane problems; 3 uncited IDs in other lanes |
| `check_types.py` | 0 undefined names across 2,406 uses |
| `gen_beads.py` | 582 beads, 1,793 edges, 0 cycles and 0 lane warnings; 1 other-lane warning |
| `check_ancestry.py` | 0 candidates among 41 touched beads; 5 other-lane candidates on 2 beads |
| `check_edges.py` | 0 candidates across the graph |
| `r6_P2_checks.py` | 17/17 item checks; `drift=0` |
| Remaining checks invoked by `verify_all.py` | 16 other repro scripts with `drift=0`; global status 8 for the three other-lane findings above |
| `p4_r3_arith.py` | Existing KA-12 toy gains reproduced; the P2 repro independently checks transition normalization |

Receipt: `$BUILD_SSD/tmp/r6_P2/verify-lane.log`. The ledger repro is a protocol model. The separate
process, storage-fault and clean-host drills are implementation acceptance in BD-651/652.

## Plan bytes and coverage

| Part source | Attributable net bytes |
|---|---:|
| `P2.md` | +23,509 |
| `P3C.md` | +3 |
| `P4.md` | +145 |
| `PD_appendixD_lead.md` | +599 |
| Total | **+24,256** |

P2 grew by 23,863 B against the lane backup, including the P3B edit to ADR-FCST-06 (+354 B). The cross-part
figures count the exact lane edits. Compression consolidated restatements in interval, monitor, settlement and
recovery prose. All 17 lane items have one row. ADR form checked 42/42. Reviewed 41/41 resulting touched bead rows
(36 existing, 5 new) for patch application, size and lane check ownership over the generated graph.

## Handoff

- P3AC owns §21.3/§21.5/§21.7 and BD-367/385. Their survey update uses FMT-SURVEYLIK-1; `q_min` and expiry apply
  to clearance. §15–§16 should consume the FMT-ROBUST-1 proof for joint perturbations.
- P3B owns §17.7 and EC-04, including the uncertainty image in its custody-hop acceptance. §8.4 supplies the
  shared propagation law and verifies the moisture and squared-table witnesses.
- P4 §28 already references FMT-RECOVERY-1 and `WithinTolerance`. Historic replay reports 243, while gaps in
  current write eligibility report 241.
- Shared check findings at the recorded cut: uncited 502/503 in P3C and 166 in P3B; BD-370 → BD-703 crosses
  a WP-06 internal bead; ancestry candidates are on BD-334 and BD-679. The ancestry report also lists three
  multiple-owner names in the FS-2 work. No lane patch attempts to resolve these.
- The R5 probe was posted during this work. At this register cut, the lead's R6 addendum had assigned no separate
  P2 probe rows. The M12 correction also addresses the overlapping M0 log-scale register/renderer findings.
