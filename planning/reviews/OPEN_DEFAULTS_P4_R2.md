# P4 OPEN defaults sync (round 2)

Updated all 28 `OPEN-*` rows in `planning/plan_parts/P4.md`'s `PART-REGISTERS` block (§27–§29) so every row carries
its fail-closed default and deadline/milestone in the generated §39.3 index. No body prose or verb names were altered;
each row's ID and section cell remain unchanged, and every edited line is at most 118 columns.

## Summary

| Disposition | Count | IDs |
|---|---:|---|
| Default taken from body | 27 | `OPEN-GYM-1`…`OPEN-GYM-15`, `OPEN-AUTH-1`…`3`, `OPEN-AUTH-5`…`8`, `OPEN-AUTH-10`…`11`, `OPEN-SURF-1`…`3` |
| Closed / retired | 1 | `OPEN-B5-2` |
| New default chosen (needs lead check) | 0 | — |

Every active `OPEN-*` item in P4 already carried an explicit `Fail-closed default` and `Due` column in its owning body
table (§27.21, §28.17, §29.13), so no new policy defaults had to be invented. `OPEN-B5-2` was already marked
`Retired` / `closed by ADJ X7-9`; its register text was aligned to the retired-with-default convention used by
`OPEN-LEDGER-1` (P2), `OPEN-SUB-ED25519` (P5A) and `OPEN-DATA-2` (P5B), citing `OPEN-GROW-13`'s Oracle-only default.

## Per-OPEN disposition

| OPEN ID | Section | Disposition | Default and deadline placed in `PART-REGISTERS` | Body source |
|---|---|---|---|---|
| `OPEN-GYM-1` | §27.21 | Default taken from body | `MinimaxVsStatusQuo, WeightedFamily off (M1)` | §27.21 table, ADR-GYM-07 |
| `OPEN-GYM-2` | §27.21 | Default taken from body | `5% real effective, ranks also at ±1 pt (M1)` | §27.21 table |
| `OPEN-GYM-3` | §27.21 | Default taken from body | `sealed H ∈ {30, 40} FS-1, {40, 60} FS-2, ±3 yr (M1)` | §27.21 table, §27.9, §27.14 |
| `OPEN-GYM-4` | §27.21 | Default taken from body | `issue visible only after recorded availability (M0)` | §27.21 table |
| `OPEN-GYM-5` | §27.21 | Default taken from body | `ASSUMED 25-yr/thin-15 card, labelled on receipts (M1)` | §27.21 table, §27.8 (`BL-2`) |
| `OPEN-GYM-6` | §27.21 | Default taken from body | `treatment claims ordinal and family-conditional (M2)` | §27.21 table |
| `OPEN-GYM-7` | §27.21 | Default taken from body | `0 in confirmation, ≤ 20 clusters descriptive (M1)` | §27.21 table, §27.10 |
| `OPEN-GYM-8` | §27.21 | Default taken from body | `allowed with existence and commitment disclosed (M1)` | §27.21 table, §27.4, §27.6 |
| `OPEN-GYM-9` | §27.21 | Default taken from body | `0 for candidate-caused value (Ineligible 612) (M1)` | §27.21 table, ADR-GYM-09, §27.11 |
| `OPEN-GYM-10` | §27.21 | Default taken from body | `assume shell + repo read, sealer required (M0)` | §27.21 table, §27.7 |
| `OPEN-GYM-11` | §27.21 | Default taken from body | `surrogate excluded (M1)` | §27.21 table, §27.20 |
| `OPEN-GYM-12` | §27.21 | Default taken from body | `every rule hard until declared priced (M1)` | §27.21 table, ADR-GYM-06 |
| `OPEN-GYM-13` | §27.21 | Default taken from body | `4,096 nodes, depth 64, 16,384 steps/epoch, 64 KiB (M1)` | §27.21 table, ADR-GYM-03 |
| `OPEN-GYM-14` | §27.21 | Default taken from body | `no claim, ≥ 2 references (M3)` | §27.21 table, §27.13 PX-10 |
| `OPEN-GYM-15` | §27.21 | Default taken from body | `ASSUMED card, labelled on receipts (M2)` | §27.21 table, §27.8 (`BL-NIPF`) |
| `OPEN-AUTH-1` | §28.17 | Default taken from body | `no Real releases (M2)` | §28.17 table, ADR-AUTH-01 |
| `OPEN-AUTH-2` | §28.17 | Default taken from body | `unregistered = signature act (M2)` | §28.17 table, INV-AUTH-6 |
| `OPEN-AUTH-3` | §28.17 | Default taken from body | `Indeterminate ⇒ token, no mandate (M2)` | §28.17 table, INV-AUTH-5 |
| `OPEN-AUTH-5` | §28.17 | Default taken from body | `30 d, 24 h veto/lease, short quotes prepare-only (M2)` | §28.17 table, §28.7 (`min(quote life, 24 h)` lease) |
| `OPEN-AUTH-6` | §28.17 | Default taken from body | `one tenant per basket side (pre-tenant)` | §28.17 table, §28.11 `G-BASKET` |
| `OPEN-AUTH-7` | §28.17 | Default taken from body | `retain AccessEvents, no export (pre-FS-3 tenant)` | §28.17 table |
| `OPEN-AUTH-8` | §28.17 | Default taken from body | `dual-control classes unavailable (M2)` | §28.17 table, §28.9 |
| `OPEN-AUTH-10` | §28.17 | Default taken from body | `M0 Git with signed receipt, else 225 (M2)` | §28.17 table (matches P2 `OPEN-FCST-1`) |
| `OPEN-AUTH-11` | §28.17 | Default taken from body | `no L1/L2, Shadow unavailable (after M4)` | §28.17 table, §28.4 |
| `OPEN-SURF-1` | §29.13 | Default taken from body | `out of process, own closure and tests (M2)` | §29.13 table, ADR-SURF-02 |
| `OPEN-SURF-2` | §29.13 | Default taken from body | `canonical-JSON bytes, tokens need a tokenizer id (M1)` | §29.13 table, §29.8 |
| `OPEN-SURF-3` | §29.13 | Default taken from body | `gate not run ⇒ no ergonomics claim (M1)` | §29.13 table, §29.12 |
| `OPEN-B5-2` | §27.3 | Closed / retired | `Retired (closed ADJ X7-9): FVS T1; default external Oracle only (audit OPEN-GROW-13, M0)` | §27.3 ADR-GYM-14, P3A `OPEN-GROW-13`, P5B `OPEN-DATA-2` |

## New decisions for lead review

None. All 27 active defaults came verbatim from P4's existing §27.21, §28.17 and §29.13 tables (plus §27.8 and §28.7
for `OPEN-GYM-5` and `OPEN-AUTH-5`), and `OPEN-B5-2` was already closed by ADJ X7-9.

## Verification

- `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null`: `problems=0`.
- `python3 -I planning/tools/assemble_plan.py --check`: `problems=0`, 0 `OPEN` rows without defaults remaining (down by
  28 from P4's 28 before this edit).
- Line-width check on every edited line in `planning/plan_parts/P4.md`: max length ≤ 118 columns.
