# B3 apply pass, lane WP-14

Lane WP-14 (FrankenSim and matdb program; 36 beads: BD-440 to BD-469, BD-820, BD-821 to BD-824 and BD-906) folded
every lead decision routed to it and every decided `OPEN-B3` id its beads cited. The procedure is
`planning/beads/br_lanes/MO_B3_APPLY.md`, and `MO_B3_LANE.md` for the four new beads. The register is
`planning/beads/B3_DECISIONS.md` (1,179 entries at the end of the pass), and the lane draft is
`planning/beads/br_lanes/drafts/DRAFT_WP-14.md`. Every bead now cites `plan_now.md` sha256
`27555783c5ba14c7c41e894c2e0e67c708288b947e9bbbf886ab2d6f2e3737ad`.

## Summary

- **Route rows.** 124 of 124 applied. "Applied" means the routed id has a `LEAD DECISION <id>:` line in that bead.
  - The first router run gave 117 rows. The lead accepted new entries during the pass, so the router was re-run: 118
    rows after B3D-LEAD-15c-9, then 124 after B3D-LEAD-21a and B3D-LEAD-21b. A last re-run at 19:30 UTC gave the
    same 124 (bead, id) pairs.
  - `--done` was not run; `ROUTED.tsv` is untouched.
- **Cited requests.** Every `OPEN-B3` id a WP-14 bead cited that has a register entry is folded. A scripted check of
  routed and cited ids against each bead's LEAD DECISION lines found none missing.
- **New beads.** BD-821, BD-822, BD-823 and BD-824 were built out from their skeletons into nine-heading beads:
  - BD-821 (M0): `substrate card show`, `card explain`, `card verify` and `ask list`;
  - BD-822 (M2): `substrate surface show` and `surface query`;
  - BD-823 (M3): the WS-CHAR study, or its Assumed fallback;
  - BD-824 (M3): the WS-STEM study.

  Each has:
  - acceptance = br's done_when verbatim plus "Added by B3:" items;
  - LEAD DECISION lines for B3D-WP-14-06 (BD-821, BD-822) and B3D-WP-14-31 (BD-823, BD-824);
  - unit tests, and an e2e script that logs one JSON line per step.

  BD-452's M0 read-verb content moved into BD-821 and its M2 surface-verb content into BD-822. BD-452 is narrowed to
  the M1 `substrate card contribute --prepare` row (B3D-WP-14-06).
- **OPEN-B3 left.** Ten ids, all new request rows with no register entry: B3D-WP-14-46 to 14-51 and 14-60 to 14-63.
  `open-b3` is kept on 22 beads and removed from 14; `b3` is on all 36.
- **New request rows.** Ten rows were appended to `planning/beads/br_lanes/B3_DECISIONS_WP-14.tsv` (listed below).
  14-52 to 14-59 are unused: the id range was split between the two workers (46–59 and 60–79).
- **Owner inputs.** 26 beads carry "**Owner input required before** …" items, all fail-closed (listed below).
- **Refusal codes.** A final scan looked for refusal codes named in a bead's Scope, Interfaces or Acceptance with no
  test naming them. It found five gaps, each fixed and re-applied before the final checks: 531 (BD-451), 527
  (BD-452), and 218 (BD-821, BD-823, BD-824). The last scan found none.
- **Sizes.** From 14,406 B (BD-458) to 34,178 B (BD-449), all within 1,500–40,000.
- **Acceptance prefix.** For all 36 beads, br's acceptance text before "Added by B3:" equals the
  `planning/beads/beads.tsv` done_when exactly and appears verbatim in the description. This was re-checked from fresh
  br dumps at the end, together with:
  - the nine headings in order;
  - the `b3` label;
  - `open-b3` present exactly when an `OPEN-B3` line is left;
  - no stale plan sha.
- **Final checks** (after the last apply):
  - `br sync --flush-only --json`: `errors: []` (645 issues, 2,829 dependencies, 2,396 labels).
  - `python3 -I planning/tools/check_open_b3.py --out $BUILD_SSD/tmp/brconv/b3/WP-14/open_b3.tsv`: 0 WP-14
    rows. There were 219 stale WP-14 rows before the pass, and there is no label-only WP-14 row. The remaining rows
    belong to other lanes.
  - `br dep cycles`: 0 cycles.
  - `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out
    $BUILD_SSD/tmp/brconv/b3/WP-14/check_apply.md`: 6 problems, all structure. None names a WP-14 bead, by
    plan id or br id.

## Method (every bead)

1. Dump the bead from br to scratch (description, acceptance, labels, edges).
2. Write the new description: either a full nine-heading text (BD-452 and BD-821 to BD-824) or exact replacements
   over the dumped text. Each old string must occur exactly once.
3. Check it:
   - the nine headings, in order;
   - 1,500–40,000 bytes;
   - no "see/per/as in/cf. §N" pointer outside Provenance;
   - no `OPEN-B3` line for a decided id;
   - a LEAD DECISION line for every routed and cited decided id.
4. Apply it with `br update … --no-auto-import --no-auto-flush --json`:
   - set the description, and the acceptance (done_when + "\n\nAdded by B3:\n" + items);
   - add `b3`, and add or remove `open-b3` depending on whether an `OPEN-B3` line is left.

   Then re-read the bead from br and verify it. One JSON line per apply goes to `apply/apply_log.jsonl`.
5. Delete nothing. Every earlier dump and patch is kept under `apply/cur_v1/` and `apply/cur_v2/`.

Scratch is `$BUILD_SSD/tmp/brconv/b3/WP-14/`:
- router runs `route_apply_v1.txt` to `route_apply_v5.txt`;
- tools and patches under `apply/`;
- final dumps under `apply/final/`;
- B3 reading excerpts in `readings.tsv`.

## Per bead

For BD-821 to BD-824, which had no route rows or citations before the pass, the second column lists every LEAD
DECISION line. Some fork-folded beads carry more LEAD DECISION lines than the ids listed (for example BD-446 also
folds B3D-WP-00F-a, B3D-WP-00F-b, B3D-WP-14-02 and B3D-WP-14-03).

| Bead | Routed and cited ids folded (LEAD DECISION line present) | Route rows applied | OPEN-B3 left | Label | Desc bytes |
|---|---|---|---|---|---|
| BD-440 | WP-14-01, WP-14-02, WP-14-04 | 3/3 | WP-14-60 | open-b3 kept | 28637 |
| BD-441 | WP-14-01, WP-14-02, WP-14-03, WP-14-04 | 4/4 | WP-14-60 | open-b3 kept | 27172 |
| BD-442 | WP-14-01, WP-14-02, WP-14-04 | 3/3 | WP-14-60 | open-b3 kept | 22615 |
| BD-443 | WP-14-01, WP-14-02, WP-14-04 | 3/3 | WP-14-60 | open-b3 kept | 27072 |
| BD-444 | WP-00F-c, WP-14-01, WP-14-02, WP-14-04 | 4/4 | WP-14-60 | open-b3 kept | 33790 |
| BD-445 | WP-14-01, WP-14-02, WP-14-04, WP-14-05 | 4/4 | WP-14-60 | open-b3 kept | 25759 |
| BD-446 | WP-00F-c, WP-14-01, WP-14-04, WP-14-05 | 3/3 | WP-14-60 | open-b3 kept | 31064 |
| BD-447 | WP-14-07 | 1/1 | - | open-b3 removed | 15464 |
| BD-448 | LEAD-21a, WP-14-08, WP-14-12 | 3/3 | - | open-b3 removed | 19137 |
| BD-449 | LEAD-21a, WP-14-08, WP-14-12, WP-14-13, WP-14-18, WP-14-43 | 6/6 | WP-14-49, WP-14-61 | open-b3 kept | 34178 |
| BD-450 | WP-14-09, WP-14-12, WP-14-13, WP-14-15, WP-14-16 | 5/5 | - | open-b3 removed | 23630 |
| BD-451 | WP-14-12, WP-14-13, WP-14-14, WP-14-15, WP-14-16, WP-14-17 | 6/6 | WP-14-49, WP-14-61, WP-14-62 | open-b3 kept | 22193 |
| BD-452 | WP-14-06, WP-14-10, WP-14-14, WP-14-15, WP-14-16, WP-14-34 | 4/4 | WP-14-49 | open-b3 kept | 23069 |
| BD-453 | WP-00F-a, WP-14-06, WP-14-08, WP-14-11, WP-14-15 | 4/4 | - | open-b3 removed | 23004 |
| BD-454 | WP-14-06, WP-14-33, WP-14-34, WP-14-40 | 4/4 | WP-14-46, WP-14-62 | open-b3 kept | 24123 |
| BD-455 | WP-14-06, WP-14-13, WP-14-14, WP-14-17, WP-14-34 | 3/3 | WP-14-49 | open-b3 kept | 19325 |
| BD-456 | WP-14-06, WP-14-14, WP-14-17, WP-14-34, WP-14-41, WP-14-44 | 4/4 | WP-14-49 | open-b3 kept | 19998 |
| BD-457 | WP-14-14, WP-14-33, WP-14-34, WP-14-41, WP-14-43, WP-14-44 | 4/4 | WP-14-49 | open-b3 kept | 18821 |
| BD-458 | WP-14-34, WP-14-43, WP-14-44 | 3/3 | - | open-b3 removed | 14406 |
| BD-459 | WP-14-14, WP-14-34, WP-14-43, WP-14-44 | 3/3 | - | open-b3 removed | 16491 |
| BD-460 | WP-14-12, WP-14-18 | 2/2 | - | open-b3 removed | 17643 |
| BD-461 | WP-14-14, WP-14-34, WP-14-41, WP-14-43 | 3/3 | WP-14-49 | open-b3 kept | 15989 |
| BD-462 | WP-14-12, WP-14-14, WP-14-34, WP-14-42, WP-14-44, WP-14-45 | 5/5 | - | open-b3 removed | 18799 |
| BD-463 | LEAD-21b, WP-14-09, WP-14-12, WP-14-35 | 4/4 | - | open-b3 removed | 22343 |
| BD-464 | LEAD-21b, WP-14-08, WP-14-12, WP-14-35, WP-14-38 | 5/5 | - | open-b3 removed | 22529 |
| BD-465 | WP-14-12, WP-14-35, WP-14-36, WP-14-38, WP-14-39 | 3/3 | - | open-b3 removed | 19238 |
| BD-466 | WP-00F-a, WP-14-11, WP-14-35, WP-14-36, WP-14-38 | 4/4 | - | open-b3 removed | 22191 |
| BD-467 | WP-00F-a, WP-14-08, WP-14-09, WP-14-11, WP-14-32, WP-14-36 | 6/6 | WP-14-63 | open-b3 kept | 21476 |
| BD-468 | WP-14-14, WP-14-31, WP-14-34, WP-14-42, WP-14-44, WP-14-45 | 5/5 | WP-14-50 | open-b3 kept | 17600 |
| BD-469 | WP-14-34, WP-14-35, WP-14-36 | 1/1 | - | open-b3 removed | 15552 |
| BD-820 | WP-00F-a, WP-14-11, WP-14-35, WP-14-37 | 4/4 | - | open-b3 removed | 21676 |
| BD-821 | LEAD-15a, LEAD-15c-2, LEAD-15c-3, LEAD-15c-9, WP-14-06, WP-14-08, WP-14-10, WP-14-11, WP-14-14, WP-14-15, WP-14-16, WP-14-40 | 1/1 | WP-14-47, WP-14-49 | open-b3 kept | 30553 |
| BD-822 | WP-14-06, WP-14-08, WP-14-10, WP-14-35, WP-14-38 | 0/0 | WP-14-48 | open-b3 kept | 17609 |
| BD-823 | WP-00F-a, WP-00F-b, WP-14-11, WP-14-31, WP-14-35, WP-14-36, WP-14-38 | 0/0 | WP-14-50, WP-14-51 | open-b3 kept | 23257 |
| BD-824 | WP-00F-a, WP-00F-b, WP-14-11, WP-14-31, WP-14-35, WP-14-36, WP-14-38 | 0/0 | WP-14-51 | open-b3 kept | 23182 |
| BD-906 | LEAD-21a, LEAD-21b, WP-14-08, WP-14-09, WP-14-15, WP-14-32, WP-14-35 | 7/7 | WP-14-63 | open-b3 kept | 21581 |

## New request rows (`B3_DECISIONS_WP-14.tsv`)

| Id | Kind | OPEN-B3 on | Gap | Recommended |
|---|---|---|---|---|
| 14-46 | unpinned | BD-454 | B3D-WP-14-33's position rule does not fix three §34.4 cells: the UA-FSIM-1…7 fallback cell (three items, two labelled, seven ids), UA-FSIM-5's "M2 remainder" wording, and the UA-FA-1…5 anchor (two items, five ids). Also unpinned: the refusal code for a register cell that differs from the plan. | (a) a labelled item goes to the id it names and an unlabelled item is shared; 528 for a mismatched cell |
| 14-47 | milestone | BD-821 | BD-821 is M0, and its rows must be "callable with --json". Narrowed after B3D-LEAD-15c-9 (see below). Still open: the crate and module of each leaf function; who owns the four rows' generated-help goldens; the main-side FMT-ASK-1 and FMT-GATEREC-1 readers; card explain on an incomplete card (data with exit 0, or 532); whether 218 joins the ask list and explain refusal lists. | (a) the B3D-WP-08-58 pattern; explain returns incompleteness as data; 218 added |
| 14-48 | unpinned | BD-822 | surface show and surface query share one §32.12 row. Unpinned: how they differ; how `<study>` resolves to promoted artifacts when a study has one artifact per output (WS-KILN has four); how the verb reads the SurfaceLock. | (a) show returns every header for the study at the locked pin; query takes `--output` and `--at`; no artifact → 534; SurfaceLock = FF-SIM-00 rev, BD-463's worker_digest and the active CardPin digest |
| 14-49 | contradiction | BD-449, BD-451, BD-452, BD-455, BD-456, BD-457, BD-461, BD-821 | B3D-WP-14-14 gives one twin per planned pack, with one `twin_of` ask. But loblolly's P1, P2, P3a and P3b claims share one twin id, and shortleaf's P1 twin collides with the new P3c pack. | (a) one twin per planned pack whose manifest carries one sorted `twin_of <ask id>` row per ask it answers; each observation names its ask, and a claim's `twin_of` is its observation's ask; the bead that first creates the twin directory owns the manifest (BD-451 loblolly, BD-457 shortleaf) |
| 14-50 | unpinned | BD-468, BD-823 | The P5b HHV row (property name, basis, unit) and the char-rate fixture's pass rule. | (a) `higher_heating_value` in MJ/kg, ovendry, cited by page; the fixture asserts the slab's accounting gates and records the relative char-depth difference, with no pass limit |
| 14-51 | unpinned | BD-823, BD-824 | The WS-CHAR and WS-STEM run plans (knots, code tables, held-out count, draw and SeedRoot, fixed conditions, budget). Also: how the 256³ cap is measured and recorded, what an over-cap grid does, and bdft's QuantityKind and factor. | (a) the B3D-WP-14-39 pattern, each bead freezing its grid before its first run; held out = 10% of cell centres (at least 10) under "WS-CHAR/held-out/v1" and "WS-STEM/held-out/v1"; the cap probed at 256³ and 257³; bdft = 144 in³ = 0.002359737216 m³ (Volume) |
| 14-60 | unpinned | BD-440 to BD-446 | Where each lift's origin-generator argv and stdout digest are stored for the GATE-LIFT-01 record (B3D-WP-14-04). | (a) a committed `tests/golden/lift/<lift id>/generator.json`, listed as a record input |
| 14-61 | unpinned | BD-449, BD-451 | B3D-WP-14-13 (3) decides two cases. Open: the mechanical test for "names a measured table" in free-text observation methods, and the class of equation-computed scalars, fitted coefficients and table curves. | (a) Measured iff the method text names a table and no equation; Derived otherwise |
| 14-62 | unpinned | BD-451, BD-454 | B3D-WP-14-16's twin_of check has no host (xtask links no forestry crate, B3D-WP-00-10), no refusal code, and no BD-451 → BD-454 edge. | (a) `xtask check-registries`, beside BD-454's decoder, refusing 539 (exit 8), plus the edge |
| 14-63 | unpinned | BD-467, BD-906 | B3D-WP-14-32's "relays its exit" meets `cargo test`'s 0/101 exit. Open: where the card_parity report is written, how the relayed 0, 6 (534) or 8 is derived, and the no-report case. | (b) xtask sets `FFOREST_CARDS_PARITY_REPORT` to a fresh temp path under `target/`; the test writes its P-8 report there; xtask exits with the report's exit (0, 6 for 534, 8), and a cargo failure with no fresh report is exit 8 |

Some rows also name, in their beads column, beads whose own work does not change under the recommended answer. Those
beads carry no `OPEN-B3` line for the row:
- row 47: BD-301, BD-303, BD-329, BD-453, BD-454;
- row 48: BD-464, BD-465, BD-823, BD-824;
- row 61: BD-450 and BD-906, which consume BD-449's class rule and assign no class.

## Late register entries (folded during the pass)

- **B3D-LEAD-15c-9 → BD-821**, with B3D-LEAD-15a, B3D-LEAD-15c-2 and B3D-LEAD-15c-3.
  - The decisions: BD-821 depends on BD-301, which is now M0, and writes its own `fforest_cli::handlers::<cluster>::…`
    adapters. Its "callable with --json" tests run through the generated M0 bin. At M0 the bin's stdout is only the
    leaf's P-8 payload or the P-8 S0 Refusal; FMT-ENV-1 starts at M1 with BD-303.
  - Added tests: `card_verbs_run_through_m0_bin`, `card_verbs_m0_refusal_is_p8` and `card_verbs_adapters_registered`,
    plus an e2e step `bin_p8_stdout`.
  - The lead added the BD-821 → BD-301 edge, and beads.tsv now lists it. This settled the dispatch part of 14-47, so
    I narrowed row 47 in place and added BD-301 to its beads column. The TSV before the edit is kept at
    `$BUILD_SSD/tmp/brconv/b3/WP-14/B3_DECISIONS_WP-14.before_r47.tsv`.
- **B3D-LEAD-21a → BD-448, BD-449, BD-906.**
  - `CardPin` and `CardPinFile` and their P-8 decoder move from S0 `fforest-core::data_contract` (B3D-WP-14-08's
    wording) to S0 `fforest-core::assurance`. BD-449 builds them.
  - BD-449 also gets the golden `cardpin_golden_decodes_xtask_bytes` (BD-448's fixture decodes unchanged and
    re-encodes byte for byte) and `core_contract_lists_cardpin_api`.
  - `xtask cards sync` stays std-only. BD-906's worker reads FMT-CARDPIN-1 through the S0 types and reaches only S0/K0
    path deps.
  - The B3D-WP-14-08 LEAD DECISION lines keep their wording and note that 21a moved the home.
- **B3D-LEAD-21b → BD-463, BD-464, BD-906.** FMT-CAS-1's framing is S0 `fforest-core::cas`, and the store stays in S1
  `fforest-ledger::cas`.
  - The worker stages through the S0 framing with its own file writes.
  - Added tests: `worker_closure_excludes_fforest_ledger` (BD-463), `stage_surface_frames_through_core_cas` (BD-464)
    and `parity_table_staged_through_core_cas` (BD-906).
  - No edge is added: BD-464 and BD-906 already depend on BD-061.

## Owner inputs recorded (Considerations, "Owner input required before …")

- **B3D-WP-02a-28**, a P-10 retrievable FF-SIM-00 pin. Until then each gate record is Fail with 529.
  - Beads: BD-440 to BD-446, BD-448, BD-463, BD-465, BD-466, BD-467, BD-469, BD-820, BD-823, BD-824, BD-906.
- **B3D-WP-14-34 (4)**, the authorized handoff evidence before an ask is Sent. Until then only the lead sets Sent, by
  hand, and a Sent row without `sent` refuses 218 (BD-454). "Sent requires the authorized handoff evidence" stays
  unmet.
  - Beads: BD-452, BD-455, BD-456, BD-457, BD-458, BD-459, BD-461, BD-462, BD-468, BD-469, BD-823.
- **B3D-WP-14-35**, the six FrankenSim sibling revs for worker-fsim. Until then BD-463 records 536, and no surface or
  parity table is built.
  - Beads: BD-463, BD-465, BD-466, BD-467, BD-469, BD-820, BD-823, BD-824, BD-906.
- **B3D-WP-14-42**, the EMC adapter's home (OPEN-FSIM-EMC, FrankenSim's call). Until then BD-462 records the open
  prerequisite, and the kiln path stays fail-closed (535).
  - Bead: BD-462.

Each item also names the other decisions it rests on, for example B3D-WP-02b-13 and B3D-WP-07a-75 (BD-441, BD-446),
B3D-WP-00-31 (BD-463) and B3D-WP-14-44 (BD-457, BD-458, BD-468).

## Decisions not applied as written, and readings the lead should confirm

### 1. Decisions not applied as written

1. **The B3D-WP-00F-a sweep against B3D-WP-14-11** (BD-453, BD-466, BD-467, BD-820).
   - The conflict: the 00F-a sweep rows say the gate row "is not seeded, so this bead registers the row". B3D-WP-14-11
     (later) has BD-007 seed GATE-CARD-01a, GATE-CARD-01b, GATE-WORKER-01 and GATE-FSIM-01 at commit 1 (owner 32.13,
     alpha null, curve [], runs []).
   - What was applied: each bead appends its run slot with `xtask gate record <GATE> --register <row.toml>` (outcome
     `RunsAppended`) and never inserts the row. The 240 tests are kept, and each bead's Considerations flags the
     conflict.
   - BD-823 and BD-824 follow the same rule.
2. **B3D-WP-14-34 supersedes the earlier archive location.**
   - The conflict: earlier bead text archived patch bytes under `docs/delivery/artifacts/`.
   - Under 14-34, the outbox file `outbox/upstream/frankensim/<ask id>/<patch sha256>.patch` is the archive, the
     Drafted FMT-ASK-1 row (with `patch_sha256`) is the record, and there is no receipt file.
   - Applied in every draft bead: BD-452, BD-455 to BD-462 and BD-468. The B3D-WP-00-15 store is still used for
     study receipts and prerequisite records.
3. **B3D-WP-14-41** removed BD-461's Eq. 5-3 strength fixtures (no consumer-law fixture while the strength laws are
   [U]).
4. **B3D-WP-14-43 (4)** removed BD-459's `s4_unknown_code_refused`: there is no local code table, so S-4 cannot check
   unknown codes.
5. **B3D-WP-14-18** made BD-460's spatial-key normalisation fixtures decided gate controls, where they had been
   proposals.
6. **Applied only in part; the rest became requests** (sub-agent): 14-04 → 14-60, 14-13 → 14-61, 14-16 → 14-62, and
   14-32 → 14-63.
7. **BD-448's decoder-agreement test** (B3D-LEAD-21a).
   - Before: `cardpin_xtask_and_core_decoders_agree` checked xtask's writer against the main-side decoder.
   - Change: the S0 decoder is now built downstream by BD-449, so BD-448's test became
     `cardpin_fixture_committed_for_core_golden` (BD-448 commits the fixture), and the agreement golden is BD-449's
     `cardpin_golden_decodes_xtask_bytes`, as BD-449's B3D-LEAD-21a route row states.
8. **Gate-run scope strings "WS-CHAR" and "WS-STEM"** (BD-823, BD-824) are lane proposals under B3D-LEAD-09 (3),
   following B3D-WP-14-11's "WS-KILN".

### 2. Conflicts the sub-agent found (BD-440 to BD-451, BD-463, BD-464, BD-906)

- B3D-WP-14-05's inline philox call in BD-445 changes code beyond B3D-WP-14-02's prefix-only rule.
- BD-444 also conflicts with prefix-only. The reading: `expansion` is declared in `vector/mod.rs` with
  `#[path = "predicates/expansion.rs"]`.
- BD-041 (not WP-14) names `tests/golden/lift/philox/`, while B3D-WP-14-04 puts it at
  `fforest-core/tests/golden/lift/L-03/`. This is flagged in BD-442.
- B3D-WP-14-16's twin_of check conflicts with B3D-WP-00-10, and it has no BD-451 → BD-454 edge (14-62).
- B3D-WP-14-32's "relays its exit" conflicts with `cargo test`'s 0/101 exit (14-63).

### 3. B3 readings (marked "B3 reading" in the bead text)

The excerpts are in `$BUILD_SSD/tmp/brconv/b3/WP-14/readings.tsv` (55 mentions).

**BD-452 to BD-462**
- **BD-452:** the verb returns `patch_sha256`, and the draft bead commits it into its FMT-ASK-1 row. This combines
  B3D-WP-14-34 (the row is the Drafted record) with B3D-WP-14-10 (the verb writes only under the outbox).
- **BD-459:**
  - `card contribute --prepare` takes a pack, and BD-459's three drafts are a guide and two proposals, so BD-459
    writes its own patches at the decided outbox path under the same rules;
  - "no local registry" means S-4 does not check whether an integer code is in a table.
- **BD-460:** the App. I rows it completes (538 and 539) are retryable false with no `retry_after_s`.
- **BD-461:** each Table 5-3a column is matched to its seed-v1 property name (GTR-190 spellings count as the same
  property), and the map is recorded in the artifact.
- **BD-462:**
  - it chooses the three Fourier numbers and the series truncation, and freezes them before the first comparison;
  - B3D-WP-14-45's units split as P5a's `m²/s` and `mm` (BD-462), and J/kg, MJ/kg, J/mol, s-1, m/s, W/m², kW/m² and
    m (BD-468).

**BD-465 to BD-469, BD-820**
- **BD-465:** the App. I row for 535 is retryable false with no `retry_after_s`.
- **BD-466:**
  - KILL-SUB-WORKER's per-pin result is named `KILL-SUB-WORKER/<fsim_rev>`, with value
    `<verdict>;<receipt digest|->`;
  - a record made before two pins exist is InsufficientEvidence.
- **BD-467:** `weeks_open` = floor((record time − sent) / 7 days), and `-` when the ask is not Sent.
- **BD-469:** the exit record's key names are `gates`, `bet_b1_3`, `kills` and `close_reasons`.
- **BD-820:** the 522 closure scan runs over the default-feature resolve, so simbridge's default-off `fsim` dependency
  does not trip it.

**BD-821 to BD-824**
- **BD-821:**
  - card verify re-runs the read-side checks through BD-449's `read_pinned` and `basis_of`, and writes nothing;
  - `examples` come from the §32.12 invocations;
  - card explain takes the read rows' idempotency "none (read)" and dry_run "n/a".
- **BD-823:**
  - BD-468's downstream twin is not a carrier substitute; P5b must be landed at the pin;
  - the M3 GATE-WORKER-01 record runs BD-466's check program with the study row as a parameter.
- **BD-824:**
  - while the 256³ cap is unverified, no grid that needs more than 256³ cells runs (fail-closed);
  - the M3 GATE-WORKER-01 record runs BD-466's check program with the study row as a parameter.

**BD-440 to BD-451, BD-463, BD-464, BD-906 (sub-agent)**
- **BD-440, BD-441, BD-442, BD-445:** the lift bead that lands first creates `lift/mod.rs` and the `pub mod lift;` line.
- **BD-441:**
  - `dd` becomes `pub mod dd;` if `sin_cos_dd` needs it (14-02's "unless a consumer needs them");
  - it uses the `crate::lift::X` form throughout.
- **BD-444:**
  - the `#[path]` declaration above;
  - `inputs.json` holds the origin fixtures plus the added drawn points.
- **BD-447:** an A-05 citation is a failing step, not a new code.
- **BD-448:**
  - sync and BD-449's reader share one row rule and one fixture corpus;
  - `cardpin.json` is the manifest, not an unlisted cache file;
  - 530 is retryable false.
- **BD-449:**
  - the selector axes at the pin are the four flag axes;
  - 531's `fix_cmd` is null, with the prose as `fix_hint`.
- **App. I rows (BD-450, BD-451, BD-463, BD-464):** 532, 533, 534, 536 and 537 have `fix_cmd` null with the prose as
  `fix_hint`, retryable false, `retry_after_s` null, and docs `robot-docs#FFOREST-REF-nnn`.
- **BD-451:**
  - P2 property spellings are set when the twin lands;
  - a twin's declared class comes from BD-449's class rule;
  - "no longer read" means `upstream_card` returns the pinned pack, and nothing is deleted or relabelled.
- **BD-464:**
  - unit rows h "3600/1" (Time), mm "1/1000" (Length), kJ/m3 "1000/1" (EnergyDensity), K "1/1";
  - a study row whose unit is absent refuses 218;
  - a wrong estimator or a Some dispersion refuses 218;
  - decode checks only that `toolchain` is a non-empty string.
- **BD-906:**
  - the consumed pairs are the distinct (pack, property) of the cardpin `rows`;
  - the "extra failing row" is keyed (pack, "4-9" or "5-3", completeness);
  - the 536 / no-surface rule also covers the parity table.

### 4. Edges

- This pass added and removed no edges. The plan edges of BD-821 to BD-824 were already in br.
- The only edge change on a WP-14 bead during the pass is BD-821 → BD-301, added by the lead under B3D-LEAD-15c-9.
- BD-451 → BD-454 is still missing; its direction and host wait on 14-62.
- `br dep cycles` reports 0.

### 5. Labels

- BD-452 and BD-454 carried `m2` at the start of the pass, although B3D-WP-14-06 makes them M1 and M0.
  - During the pass (between 18:49 and 19:13 UTC), their labels became `m1` and `m0`, and
    `planning/beads/br_idmap.tsv` (modified 19:04 UTC) now says M1 and M0.
  - This pass changed no milestone label: the apply tool touches only `b3` and `open-b3`.
  - BD-452's Considerations note was updated to match.
- BD-821 (m0), BD-822 (m2), BD-823 (m3) and BD-824 (m3) match the id map.

### 6. Other notes

- **Sub-agent.** One sub-agent (the limit) folded BD-440 to BD-451, BD-463, BD-464 and BD-906 with the same tools.
  - I re-checked its 15 beads with the same refusal-test scan, acceptance-prefix check and label check, and added
    BD-451's 531 test.
  - Its rows name two of my beads, so I added the `OPEN-B3` lines for 14-62 (BD-454) and 14-63 (BD-467).
  - After it finished, I folded B3D-LEAD-21a and B3D-LEAD-21b into its beads BD-448, BD-449, BD-463, BD-464 and BD-906.
- **Stale plan sha.** BD-453 and BD-454 cited an older `plan_now.md` sha (`8cc10ece…`). Both were re-applied, and no
  WP-14 bead cites it now.
- **WP-14 epic.** The epic row `ff-wp-14-pn6` is not a template bead and was not edited.
