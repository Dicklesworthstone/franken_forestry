# DRAFT LEAD-15c: follow-up to LEAD-15

This batch carries out the lead's rulings on DRAFT_LEAD-15.md: F1–F4, N1–N2, the WP-03 `fforest data` steps, a
required `--cell` on `ledger act commit`, and package-level mutual dependence. It is drafted against the live tree at
patch x036 (LEAD-16), with plan_now re-assembled first (problems=0).

## Files

| File | Rows | Content |
|---|---|---|
| `DRAFT_LEAD-15c.tsv` | 10 | B3D-LEAD-15c-1 to -10 |
| `EDITS_LEAD-15c.tsv` | 11 | P5A §31.9 ×2, P2 INV-ENV-4, P4 §29.8, P4 §29.5, P4 §28.4, P2 §12.4 ×4, P2 §12.6 |
| `PATCHES_LEAD-15c.tsv` | 6 | BD-301 and BD-302 done_when; BD-070 done_when ×2; BD-106 and BD-821 depends+ |
| `ROUTE_LEAD-15c.tsv` | 24 | the bead-text changes that are not patches |

## Rows

| req_id | Ruling | What changes |
|---|---|---|
| -1 | F1 | BD-301 writes FMT-VERBPLACE-1 from M0; BD-302 builds the M1 locked-name table from its locked-name rows |
| -2 | F2 | The bead that registers a row writes its adapter; BD-301 writes those for BD-018, BD-049 and BD-051 |
| -3 | F3 | Under the M0 ceiling, stdout is the P-8 payload or the P-8 S0 Refusal; FMT-ENV-1 from M1 (BD-303) |
| -4 | F4 | Read-budget and async flags are generated only from the M1 ceiling; M0 keeps the globals, `--view` and `--dry-run` |
| -5 | N1, N2 | The M0 help footer drops its two M1 lines; the M0 unbound-world 110 has a null fix_cmd |
| -6 | WP-03 CLI steps | BD-097, BD-100, BD-105 and BD-107 move their CLI steps to BD-108's tests; BD-106 depends+ BD-108 |
| -7 | `--cell` | `ledger act commit --cell C`, required; 110 unless C is a registered cell other than CELL-GYM |
| -8 | F2 (detail) | BD-067 and BD-840 write the replay and bundle verify adapters, as F2 named them |
| -9 | (new) | BD-821 depends+ BD-301 and writes its own four adapters |
| -10 | Mutual dependence | Recorded as answered |

## Verification

The sims are fresh copies of the live tree: `sim_base` (unchanged) and `sim_15c2` (with this batch).

| Check | sim_base | sim_15c2 |
|---|---|---|
| gen_beads | 624 beads, 2095 edges, 0 cycles, 0 warnings | 624 beads, 2097 edges, 0 cycles, 0 warnings |
| check_types, check_ancestry, check_edges, check_ownership | 0 | 0 |
| Milestone changes | — | none |

- **The only difference is two edges:** BD-106 → BD-108 and BD-821 → BD-301.
- **Two checks are not clean, in both sims.** check_xrefs reports 33 ids, and only the line numbers move. r5_A
  cannot find `../asupersync` from a scratch copy.
- **Patched done_when lengths:** BD-070 790 → 793, BD-301 629 → 773 and BD-302 710 → 662.
- **Plan lines:** no edited line is over 118 characters.
- **Dry run:** `apply_b3_batch: batch=LEAD-15c edits=11 parts=3 patches=6 register+=10 mode=dry`.

## Points for the lead

1. **-2, BD-018.** The ruling named BD-049 and BD-051 as BD-301's ancestors. On the live tree BD-018 (WP-00) is a
   third registering ancestor, with the seven substrate rows, so the same rule gives its adapters to BD-301.
2. **-2, BD-329.** It now writes no adapters. Every registering bead outside WP-09 that is a BD-329 ancestor is
   either a BD-301 ancestor (BD-018, BD-049, BD-051) or below BD-301 (BD-070, BD-108, BD-117, BD-285, BD-289,
   BD-770). F2's "BD-329 keeps the rest" is therefore empty.
3. **-8.** Read literally, "the registering bead" makes BD-070 write the replay and bundle verify adapters. It
   cannot: their library functions are built by BD-067 and BD-840, which descend from BD-070. F2 already named
   BD-067 and BD-840 for these adapters, and -8 records that.
4. **-9 is not in the rulings.** BD-821 (batch WP-14) registers four M0 substrate rows "callable with --json". On
   the live tree it is neither above nor below BD-301, and not a BD-329 ancestor, so nothing could write its
   adapters or run its CLI steps. BD-821 → BD-301 is the B3D-LEAD-15a rule. It is acyclic, goes to a README
   interface row, and moves no milestone. Drop -9 if you prefer another home.
5. **-5, N1.** DRAFT_LEAD-15.md proposed a "(from M1)" suffix. The ruling says "M0 names only M0 verbs", so the M0
   footer drops the `capabilities --json` and `robot-docs` lines instead.
6. **-4.** The ruling covered the read-budget and async flags. The draft also puts `--progress` and `--summary-only`
   from M1. The plan uses `--progress` only for §29.7's job heartbeats, whose line schema BD-810 owns, and
   `--summary-only` works within `--budget-bytes`. That extension is my reading.
7. **-3, BD-108.** Its done_when is 1,584 characters and still says "wrap its IngestLeafResult in FMT-ENV-1".
   The 800 rule bars a patch, so the change is a ROUTE row only. You may want to trim BD-108's done_when.
8. **-7.** These choices are mine:
   - `--cell` has no id_kind, because a LedgerCell is a fixed §12.3 cell and not a discovered id. -09-05 therefore
     needs no id_discovery key.
   - 110 is already in the row's refusals, so the exits are unchanged.
   - CELL-GYM is excluded, because ADR-LEDGER-01 says only `fforest-sealer` writes it.
   - To keep BD-070 under 800 characters, its ten-row verb list is respelled with `|`. The rows are the same.
9. **-1.** §31.9 makes a row at the ceiling that has no adapter `["locked-name"]` (322). Under F1 that is 110 at M0
   and 322 from BD-302. -1's register text says so, and the plan line is left unchanged.

## README

No README change is needed. BD-301 is already a named interface row (line 87), and the new edges stay inside WP-03
or go to that row.

## Scratch

Everything is under `$BUILD_SSD/tmp/brconv/decider/LEAD-15c/`:

- `scripts/texts_c.py`: the edits and patches;
- `scripts/write_batch_c.py`: the DRAFT and ROUTE text, and the writer;
- `scripts/sim_apply_c.py`: the simulated apply;
- `sim_base` and `sim_15c2`: the two sims;
- `va_base.txt` and `va_15c2.txt`: their verify_all output.
