# B3 lane WP-06a report

- **Lane:** WP-06a, the first half of WP-06. It covers woodflow, the wood-basket market and value, from the M1 skeleton through the M2 unlock and the M2 verbs.
- **Beads:** 23, BD-190 through BD-212. WP-06b owns the rest of WP-06.
- **Plan:** `planning/snapshots/plan_final.md`, sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523.
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-06a/`. It holds:
  - the descriptions (`BD-nnn.md`) and acceptance files (`BD-nnn.acceptance.txt`);
  - `build.py`, `validate.py`, `anc.py`, `apply.py` and `apply_log.json`;
  - `assemble_tsv.py` and `check.md`.
- **Decision requests:** `planning/beads/br_lanes/B3_DECISIONS_WP-06a.tsv`, 47 rows: B3D-WP-06a-01 to -48, with -19 withdrawn (see below). `planning/tools/b3_decisions.py` reports bad_rows=0.

What was applied to every bead:
- The nine-heading description, through `--description-file`.
- The acceptance: the live br acceptance verbatim (equal to the beads.tsv done_when), then an "Added by B3:" block. It was passed as a Python argument list with no shell interpolation.
- The label `b3`. All 23 beads cite at least one request, so all 23 also got `open-b3`.

Before writing, `apply.py` checked each bead live: its current acceptance had to be the exact prefix of the new acceptance, and its description had to still be the import skeleton. After writing, it re-read every bead and confirmed four things: the stored description and acceptance match the scratch files, the labels are right, and every prior dependency is kept.

No bead was split, deleted, closed or tombstoned. No edge was removed.

Fork F1 wrote BD-190 to BD-195 from this lane's context. Its placeholder requests F1-01 to F1-11 were renumbered B3D-WP-06a-20 to -30 in both the beads and the TSV. This lane wrote BD-196 to BD-212.

## Beads

The "Tests named" column counts the named unit, property and metamorphic tests, followed by the e2e script. Under "OPEN-B3 ids", a bare number means B3D-WP-06a-nn.

| br id | plan id | description bytes | tests named | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-190-v2b4 | BD-190 | 24665 | 16; e2e/market_skeleton.sh | — | — | 03, 04, 09, 26, 29, B3D-WP-00-07, B3D-WP-00-08, B3D-WP-00-25, B3D-WP-01a-13, B3D-WP-01a-14, B3D-WP-01a-61 |
| ff-bd-191-n6sz | BD-191 | 25767 | 19; e2e/woodflow_contracts.sh | BD-191 → BD-196 | — | 01, 02, 05, 09, 20, 21, 22, 45 |
| ff-bd-192-d63x | BD-192 | 18262 | 17; e2e/woodflow_buck.sh | BD-192 → BD-196 | — | 05, 23, 40, 41 |
| ff-bd-193-ta4y | BD-193 | 16359 | 13; e2e/haul_m1.sh | — | — | 01, 05, 10, 24, 25 |
| ff-bd-194-7ugy | BD-194 | 17622 | 13; e2e/woodflow_custody.sh | BD-194 → BD-196 | — | 01, 02, 30 |
| ff-bd-195-2fww | BD-195 | 15785 | 11; e2e/woodflow_logging.sh | — | — | 25, 27, 28, B3D-WP-01a-06 |
| ff-bd-196-1cqd | BD-196 | 24839 | 16; e2e/market_trade.sh | — (gains dependents 191, 192, 194) | — | 01, 05, 07, 08, B3D-WP-00-07 |
| ff-bd-197-7s6x | BD-197 | 16231 | 14; e2e/woodflow_check_m1.sh | — | — | 01, 05, 09, 10, 30, 40 |
| ff-bd-198-b6qo | BD-198 | 15341 | 14; e2e/market_process.sh | — | — | 11, 12, B3D-WP-01a-16, B3D-WP-02a-19 |
| ff-bd-199-qgmh | BD-199 | 14741 | 15; e2e/market_basket.sh | — | — | 05, 13, B3D-WP-03-45 |
| ff-bd-200-63ow | BD-200 | 12881 | 15; e2e/market_stress_l2.sh | — | — | 01, 14 |
| ff-bd-201-jwj3 | BD-201 | 12647 | 9; e2e/market_observe.sh | — | — | 05, 15 |
| ff-bd-202-d0bd | BD-202 | 13259 | 13; e2e/value_lev.sh | BD-202 → BD-189 | — | 05, 16, 26, B3D-WP-00-07 |
| ff-bd-203-ep3v | BD-203 | 16517 | 14; e2e/value_dcf.sh | — | — | 05, 17, 18, B3D-WP-06b-18 |
| ff-bd-204-73c4 | BD-204 | 11765 | 9; e2e/gate_wood_01.sh | — | — | 01, 06, 20, 23, 36, 37 |
| ff-bd-205-wvvi | BD-205 | 12020 | 8; e2e/gate_val_01.sh | — | — | 06, 33, 35 |
| ff-bd-206-xl6b | BD-206 | 14426 | 11; e2e/gate_mkt_03.sh | — | — | 06, 38, 39 |
| ff-bd-207-4lxi | BD-207 | 12123 | 10; e2e/woodflow_buck.sh (extends BD-192's) | — | — | 23, 40, 41, 42, B3D-WP-05a-10 |
| ff-bd-208-gq5i | BD-208 | 12042 | 10; e2e/market_network_clear.sh | — | — | 14, 43 |
| ff-bd-209-muq0 | BD-209 | 16859 | 14; e2e/value_timing.sh | — | — | 31, 32, 33, 34 |
| ff-bd-210-dhl4 | BD-210 | 13304 | 10; e2e/m2_unlock_wp06.sh | — | — | 01, 02, 09, 26, 43, 44 |
| ff-bd-211-mqnn | BD-211 | 15104 | 13; e2e/woodflow_contracts.sh (extends BD-191's) | — | — | 21, 45, 46, 47 |
| ff-bd-212-z46b | BD-212 | 17055 | 15; e2e/woodflow_m2_verbs.sh | — | — | 05, 48 |

Three e2e scripts are named by the plan: `e2e/woodflow_contracts.sh` (BD-191, extended by BD-211), `e2e/haul_m1.sh` (BD-193) and `e2e/woodflow_check_m1.sh` (BD-197). Every other script name was added by B3. Each script writes NDJSON with `ts`, `bead`, `step`, `input_sha256`, `expected`, `observed`, `verdict` and `exit_code`, and exits 0 or 8.

## Edges added

All four edges were checked with `anc.py` against the plan graph, and none would create a cycle. After applying, `br dep cycles` reports 0 cycles. Each reason is also written in the child's `## Considerations`.

| child | parent | reason |
|---|---|---|
| BD-191 (ff-bd-191-n6sz) | BD-196 (ff-bd-196-1cqd) | `Quota.product` is a §19.9 `ProductSpec`, built by BD-196 over BD-703's FMT-PRODUCT-1. Same WP and milestone. |
| BD-192 (ff-bd-192-d63x) | BD-196 | Bucking arcs, destinations and quotas are typed by `ProductSpec`. |
| BD-194 (ff-bd-194-7ugy) | BD-196 | `Lot.product`, `DegradeRule.product` and `DecayCurve.salvage_floor` are `ProductSpec`. |
| BD-202 (ff-bd-202-d0bd) | BD-189 (ff-bd-189-mlne, WP-05 exit) | `value lev --regime <id>` resolves regime cash lines through WP-05's `fforest-market::regime`. The edge goes to the WP exit, same milestone (M1), with no cycle. |

These edges were considered and not added:
- **BD-203 → BD-349, BD-269, BD-389 and BD-185.** Each would create a cycle. This is filed as request 17, and `--plan` stays inside WP-06.
- **BD-205 → BD-185 and BD-343.** Both would create cycles. Those beads already reach BD-205 through BD-229, so the digest citation needs no edge.
- **BD-211 → BD-348.** It would create a cycle. BD-389 is already a plan dependency and reaches BD-350, BD-351 and BD-365.
- **BD-212 → BD-389.** It would be new-ok, but it is unnecessary: the fixed §16 schedules enter only as an S0 `PolicyDigest`.

## Decision requests

There are 47 open rows, by kind:
- unpinned: 35;
- contradiction: 4 (13, 42, 44, 45);
- layer: 3 (02, 09, 26);
- milestone: 1 (03);
- producer: 2 (06, 24);
- unowned: 2 (08, 27).

- **Withdrawn: B3D-WP-06a-19** (`ValueOpinion.returns` at M1). It duplicated **B3D-WP-06b-18**, which BD-203 cites instead. The id is left unused rather than renumbering the rest.
- **Shared seams that touch several beads:**
  - 01: FMT-OFFER-1, FMT-LOT-1 and FMT-MKTOBS-1 bytes;
  - 05: FMT-VERBS-1 field values;
  - 06: FMT-GATE-1 rows for GATE-WOOD-01, GATE-VAL-01 and GATE-MKT-03;
  - 09: the `market` ↔ `contracts` order;
  - 26: pre-M2 layers.
- **Cross-lane ids cited rather than re-filed:**
  - B3D-WP-00-07, -08 and -25;
  - B3D-WP-01a-06, -13, -14, -16 and -61, all already accepted by the lead and consistent with the bead text;
  - B3D-WP-02a-19;
  - B3D-WP-03-45;
  - B3D-WP-05a-10;
  - B3D-WP-06b-18.

## Handoffs

- **BD-185 (WP-05, GATE-REG-KA-01) and BD-343 (WP-10, GATE-GYM-KA-01)** must cite BD-205's GATE-VAL-01 record digest. Both already depend on BD-205 through BD-229, so no edge was needed. BD-185 consumes BD-202's single LEV kernel; it does not re-derive KA-1a or KA-1b.
- **WP-11 BD-360 (GATE-SCHED-CHECK-01)** reuses BD-204's 72 fixture digests as B4-CHECK families 3–5 (request 36). It reaches BD-204 through BD-229.
- **WP-11 BD-365** moves `regime::{slate,rows}` into `fforest-schedule` under the edge rows that BD-210 pins. It must not add its own rows.
- **WP-11 and request 45.** Contract-quota rows from BD-211's `quota_adapter` arrive after the WP-11 exit (BD-389). WP-11's checker gate needs an addendum if the lead accepts option (a).
- **WP-06b:**
  - BD-216 (GATE-WOOD-05) lifts BD-210's 322 fence on `woodflow quote` and `woodflow reserve`, and only then uses FF-NX-00's dispatch allowance (BD-217);
  - BD-213 completes `ReturnDecomposition` and the comp types behind BD-203's M1 wire (B3D-WP-06b-18);
  - BD-886 re-times c_buck on BD-192 and BD-207 stems;
  - BD-703 feeds BD-196, and through BD-196 it now feeds BD-191, BD-192 and BD-194.
- **WP-07:**
  - KA-12 reads BD-209's timing gain against the kernel output, never against zero;
  - the gym (BD-236) consumes BD-200's Layer-2 families;
  - frozen-contract 178 checks for `Cut` timing are WP-07's TaskContract freeze, not BD-209's.
- **WP-08 BD-286** owns the ADR-FCST-06 e-process that BD-206 tests. Request 39 asks for a §10.8 `EFactorNullInvalid` code there.
- **BD-732** freezes BD-198's KA-12 quadrature and MC tolerance (request 12).
- **WP-11 BD-351 and BD-354** own the G-SEP-1 checker. BD-197 reports separability as `not_certified` at M1.
- **BD-370 (WP-11, `fforest-mill`)** owns codes 170–177. BD-190 does not register them.
- **WP-01 BD-040** owns the 308 row (named `WorldMismatch` by B3D-WP-01a-61). BD-211 raises 308 before 169 and does not register it.
- **BD-180 (WP-05)** fills BD-190's reserved `regime` module and must remove BD-190's `regime_reserved_empty` test when it does.
- **WP-16 BD-522** owns the M4 covenants on `LongTermSupply` contracts.
- **Shared e2e scripts and verb rows within the lane:**
  - BD-211 extends `e2e/woodflow_contracts.sh` (BD-191);
  - BD-207 extends `e2e/woodflow_buck.sh` and the `woodflow buck` row (BD-192);
  - BD-197 extends BD-193's `woodflow check` row.

## br_check result

`br sync --flush-only --json` succeeded with `errors: []`. All 23 beads are present in `.beads/issues.jsonl` with the new descriptions and the `b3` label.

`python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-06a/check.md` printed:

```
br_check: problems=642 (structure 642); issues=639 tasks=618 plan_beads=618 phase=B3
```

None of the 642 rows names a WP-06a bead (no ff-bd-190 … ff-bd-212 id and no BD-190 … BD-212). All 642 are structure rows for other lanes' beads that have not been converted yet. There are no fidelity, graph or export problems, and `br dep cycles` reports 0.
