# B3 apply sweep 2: lanes WP-00, WP-01a, WP-01b, WP-02a, WP-02b, WP-03, WP-05a, WP-05b

Round-2 B3 apply over the finished lanes, following `planning/beads/br_lanes/MO_B3_APPLY.md`. The register is `planning/beads/B3_DECISIONS.md`. This was planning only: no git and no cargo. All br calls used `--no-auto-import --no-auto-flush --json`.

- **Route rows.** `python3 -I planning/tools/b3_route.py --lane <LANE>` gives 278 rows over 113 beads (WP-00 51, WP-01a 39, WP-01b 28, WP-02a 21, WP-02b 36, WP-03 65, WP-05a 24, WP-05b 14). Every row is folded: each bead's description carries a `LEAD DECISION <req_id>` line for every one of its route ids (re-checked against br for this report).
- **Re-route.** Lanes were re-routed before the finish, after the WP-06H, WP-18-19, WP-04H and LEAD-22 batches. That added rows for BD-004, BD-007, BD-013, BD-030, BD-063, BD-088, BD-090, BD-173, BD-181 and BD-734. Those rows were folded on the assembled plan `plan_now5.md`, sha256 `b25abc976769f2f8382f88301565df2a5ded21900c2c640e08beb95a27e1fb02`. BD-063, BD-088 and BD-090 already carried them. The last re-run, just before this report, matched `route_all_v6.tsv` row for row on all eight lanes.
- **Who applied what.** The lead agent (group A) applied WP-00, WP-01a, WP-01b, WP-05a and WP-05b: 62 beads. One fork sub-agent (group B) applied WP-02a, WP-02b and WP-03: 51 beads. No dependency edge was added: no route row asked for one that `br show` lacked.
- **Stale OPEN-B3.** `check_open_b3.py` (run after `br sync --flush-only --json`) lists 535 rows, and none is on these lanes' beads. They are 534 stale lines and 1 label-only row, on WP-07a, WP-07b, WP-08, WP-15b, WP-16 and WP-18-19. The OPEN-B3 lines with no register entry stay, with `open-b3` kept: B3D-WP-03-43 and -71 on BD-105, and B3D-WP-03-71 on BD-080.
- **Checks at the finish.**
  - `br sync --flush-only --json`: 645 issues exported, no errors.
  - `br dep cycles`: 0 cycles.
  - `br_check.py --phase B3` (`$BUILD_SSD/tmp/brconv/b3/sweep2/check_apply.md`): 3 structure rows. All are outside these lanes: BD-283 at 40,069 B, and BD-297 missing its headings at 1,310 B (both WP-08).
  - `check_open_b3.py` (`$BUILD_SSD/tmp/brconv/b3/sweep2/open_b3.tsv`): no row on these lanes' beads.
- **Scratch.** `$BUILD_SSD/tmp/brconv/b3/sweep2/`:
  - `A/` and `B/` hold the per-bead patch scripts, `work/` copies and `apply_log.jsonl`;
  - `before*/` holds the br snapshots each apply was checked against;
  - `tools/` holds `apply.py`, `lost.py`, `patchlib.py` and the route and seed-set scripts;
  - `route_all_v6.tsv` is the final route table.

## Method (every bead)

- Each answered OPEN-B3 line became a `LEAD DECISION <req_id>: …` line in Pinned specifics, with the decided content. Each route row also got one. Scope, Interfaces, Tests and the "Added by B3" items were updated to match.
- `apply.py` checked each bead before applying it:
  - the nine headings, in order;
  - size from 1,500 to 40,000 B;
  - the acceptance prefix equals br's done_when, and the description quotes it;
  - the Added block is identical in the description and the acceptance;
  - a LEAD line exists for every route id;
  - no OPEN-B3 line remains for a decided id;
  - test names dropped from ## Tests are reported.
- `lost.py` compared each work copy with its base. Lost backticked spans, ids and three-digit codes were restored, or kept out on purpose where noted below.
- Repeated text was cut to stay under 40 KB, but no value, test or requirement was dropped. On BD-007, wrapped continuation lines were also joined: whitespace only.
- After each apply, the description and acceptance were re-read from br and found byte-equal to the work copy. Before this report every work copy was compared again; that caught BD-733, which had an edit saved but not applied.

## Per bead

"Requests folded" lists the route ids. Each has a LEAD DECISION line in the bead. "OPEN-B3 cleared" lists the lines removed relative to the sweep's first snapshot. "Label state" is the bead's `open-b3` label now.

| Bead | br id | Lane | By | Requests folded | OPEN-B3 cleared | OPEN-B3 left | Label state | Bytes | Notes |
|---|---|---|---|---|---|---|---|---|---|
| BD-001 | ff-bd-001-q5k | WP-00 | A | B3D-WP-00F-g | none | none | b3, no open-b3 | 18,048 |  |
| BD-004 | ff-bd-004-iz4 | WP-00 | A | B3D-WP-11b-30, B3D-WP-18-10 | none | none | b3, no open-b3 | 34,462 | B3D-WP-18-10: bin ("fforest-slice", "fforest-slice") in rows M1-M4; new test `slice_bin_rows_m1_to_m4` |
| BD-006 | ff-bd-006-3px | WP-00 | A | B3D-WP-06a-39, B3D-WP-09-12, B3D-WP-11b-41 | none | none | b3, no open-b3 | 34,789 |  |
| BD-007 | ff-bd-007-zw2 | WP-00 | A | B3D-LEAD-21d, B3D-WP-00F-1, B3D-WP-00F-2, B3D-WP-00F-a, B3D-WP-00F-b, B3D-WP-00F-c, B3D-WP-00F-d, B3D-WP-06a-06, B3D-WP-06b-102, B3D-WP-09-23, B3D-WP-11b-01, B3D-WP-12-50, B3D-WP-13-07, B3D-WP-14-11, B3D-WP-16-01, B3D-WP-18-01 | none | none | b3, no open-b3 | 39,955 | B3D-WP-06b-102 (six WOOD/DEC rows with the WOOD-03 and DEC-01 curves) and B3D-WP-18-01 (GATE-SLICE-01); seed set re-derived on the re-route assembly: 105 of 123 rows plus the GATE-DEC-04 alias, 17 not seeded; new tests `seed_wp06b_six`, `seed_slice01`; brought under 40,000 B by joining wrapped lines and cutting restatements only |
| BD-008 | ff-bd-008-5up | WP-00 | A | B3D-WP-00F-d, B3D-WP-09-08 | none | none | b3, no open-b3 | 21,569 |  |
| BD-010 | ff-bd-010-ji0 | WP-00 | A | B3D-WP-00-46 | none | none | b3, no open-b3 | 27,688 |  |
| BD-011 | ff-bd-011-e0t | WP-00 | A | B3D-WP-16-02 | none | none | b3, no open-b3 | 12,690 |  |
| BD-012 | ff-bd-012-tgk | WP-00 | A | B3D-WP-00-46, B3D-WP-00F-f, B3D-WP-12-07, B3D-WP-12-09 | none | none | b3, no open-b3 | 22,374 |  |
| BD-013 | ff-bd-013-zzz | WP-00 | A | B3D-WP-00-46, B3D-WP-00F-3, B3D-WP-00F-e, B3D-WP-06a-114 | none | none | b3, no open-b3 | 26,599 | B3D-WP-06a-114: every confined row is read generically; new tests `fnx_in_woodflow_passes`, `fnx_in_market_clearing_passes`, `fnx_algorithms_in_market_contracts_refused`, `fsci_outside_named_modules_refused`, `confined_to_read_from_every_row` |
| BD-016 | ff-bd-016-3hs | WP-00 | A | B3D-LEAD-21a, B3D-WP-00-47, B3D-WP-00F-4, B3D-WP-00F-5, B3D-WP-03-88 | none | none | b3, no open-b3 | 26,094 |  |
| BD-017 | ff-bd-017-bfs | WP-00 | A | B3D-WP-14-01, B3D-WP-14-07 | none | none | b3, no open-b3 | 26,046 |  |
| BD-018 | ff-bd-018-aob | WP-00 | A | B3D-WP-09-05, B3D-WP-09-06, B3D-WP-09-25, B3D-WP-09-26 | none | none | b3, no open-b3 | 27,380 |  |
| BD-019 | ff-bd-019-rnv | WP-00 | A | B3D-LEAD-21c, B3D-WP-14-08 | none | none | b3, no open-b3 | 19,500 |  |
| BD-024 | ff-bd-024-mhi | WP-00 | A | B3D-WP-00F-6 | none | none | b3, no open-b3 | 14,562 |  |
| BD-027 | ff-bd-027-72b | WP-00 | A | B3D-WP-00F-7 | none | none | b3, no open-b3 | 16,211 |  |
| BD-030 | ff-bd-030-imw | WP-01a | A | B3D-WP-01a-62, B3D-WP-01a-63, B3D-WP-03-66, B3D-WP-03F-1, B3D-WP-04-02, B3D-WP-04-102, B3D-WP-05a-73, B3D-WP-09-33 | B3D-WP-01a-62, B3D-WP-01a-63 | none | b3, no open-b3 | 39,912 | B3D-WP-04-102: `TerrainThresholds` in `data_contract`; test `data_contract::tests::terrain_thresholds_construct`; trimmed to fit; all six BanReason variants (B3D-WP-03F-1), so the fork's five-variant note is resolved |
| BD-032 | ff-bd-032-m8q | WP-01a | A | B3D-WP-01a-65, B3D-WP-14-38 | B3D-WP-01a-65 | none | b3, no open-b3 | 38,363 |  |
| BD-033 | ff-bd-033-v0u | WP-01a | A | B3D-WP-01a-65, B3D-WP-01a-66 | B3D-WP-01a-65, B3D-WP-01a-66 | none | b3, no open-b3 | 25,880 |  |
| BD-038 | ff-bd-038-euc | WP-01a | A | B3D-WP-08-14 | none | none | b3, no open-b3 | 28,026 |  |
| BD-039 | ff-bd-039-dio | WP-01a | A | B3D-WP-01a-66, B3D-WP-01a-67, B3D-WP-01a-68, B3D-WP-01a-69 | B3D-WP-01a-66, B3D-WP-01a-67, B3D-WP-01a-68, B3D-WP-01a-69 | none | b3, no open-b3 | 39,606 |  |
| BD-040 | ff-bd-040-xmp | WP-01a | A | B3D-LEAD-14, B3D-WP-00-07, B3D-WP-00-08, B3D-WP-01a-64, B3D-WP-02b-26, B3D-WP-07a-52, B3D-WP-09-12, B3D-WP-09-61 | B3D-WP-01a-64 | none | b3, no open-b3 | 39,854 |  |
| BD-041 | ff-bd-041-x1w | WP-01a | A | B3D-LEAD-08, B3D-WP-03-07, B3D-WP-05a-49, B3D-WP-14-04 | none | none | b3, no open-b3 | 35,971 |  |
| BD-043 | ff-bd-043-hgk | WP-01a | A | B3D-WP-01a-73 | B3D-WP-01a-73 | none | b3, no open-b3 | 33,987 |  |
| BD-044 | ff-bd-044-vnj | WP-01a | A | B3D-LEAD-21b, B3D-WP-01a-70 | B3D-WP-01a-70 | none | b3, no open-b3 | 39,966 |  |
| BD-045 | ff-bd-045-rhb | WP-01a | A | B3D-WP-01a-70, B3D-WP-01a-71, B3D-WP-08-48, B3D-WP-08-62 | B3D-WP-01a-70, B3D-WP-01a-71 | none | b3, no open-b3 | 35,289 |  |
| BD-046 | ff-bd-046-k6v | WP-01a | A | B3D-WP-01a-72 | B3D-WP-01a-72 | none | b3, no open-b3 | 28,090 |  |
| BD-047 | ff-bd-047-lru | WP-01a | A | B3D-LEAD-08, B3D-WP-01a-74 | B3D-WP-01a-74 | none | b3, no open-b3 | 27,118 |  |
| BD-049 | ff-bd-049-kpu | WP-01b | A | B3D-LEAD-08, B3D-LEAD-15a | none | none | b3, no open-b3 | 28,351 |  |
| BD-050 | ff-bd-050-wfp | WP-01b | A | B3D-WP-01a-70, B3D-WP-02b-26, B3D-WP-08-56, B3D-WP-08-62 | none | none | b3, no open-b3 | 39,918 |  |
| BD-051 | ff-bd-051-zn3 | WP-01b | A | B3D-LEAD-15a | none | none | b3, no open-b3 | 29,634 |  |
| BD-052 | ff-bd-052-244 | WP-01b | A | B3D-WP-08-48, B3D-WP-09-72 | none | none | b3, no open-b3 | 28,868 |  |
| BD-053 | ff-bd-053-fkp | WP-01b | A | B3D-WP-08-14 | none | none | b3, no open-b3 | 23,733 |  |
| BD-055 | ff-bd-055-37a | WP-01b | A | B3D-WP-01a-71 | none | none | b3, no open-b3 | 17,495 |  |
| BD-056 | ff-bd-056-qy6 | WP-01b | A | B3D-WP-01a-73 | none | none | b3, no open-b3 | 19,071 |  |
| BD-058 | ff-bd-058-d70 | WP-01b | A | B3D-WP-00F-4, B3D-WP-01a-62, B3D-WP-03-45 | B3D-WP-03-21, B3D-WP-03-45 | none | b3, no open-b3 | 23,258 |  |
| BD-061 | ff-bd-061-1ld | WP-02a | B | B3D-LEAD-21b | none | none | b3, no open-b3 | 19,171 | framing in S0 fforest-core::cas, store in S1 (B3D-LEAD-21b); new test cas::framing_is_pure |
| BD-063 | ff-bd-063-vew | WP-02a | B | B3D-WP-02b-26, B3D-WP-02b-27 | none | none | b3, no open-b3 | 19,481 | open-b3 label removed (B3D-WP-02b-27 decided) |
| BD-064 | ff-bd-064-r6a | WP-02a | B | B3D-WP-00-47 | none | none | b3, no open-b3 | 14,360 |  |
| BD-065 | ff-bd-065-8nj | WP-02a | B | B3D-WP-08-39, B3D-WP-08-59 | none | none | b3, no open-b3 | 24,264 |  |
| BD-066 | ff-bd-066-wu9 | WP-02a | B | B3D-WP-07a-75 | none | none | b3, no open-b3 | 26,348 |  |
| BD-067 | ff-bd-067-p2d | WP-02a | B | B3D-LEAD-15a, B3D-LEAD-15c-8 | none | none | b3, no open-b3 | 18,959 | new test handlers::replay_adapter (B3D-LEAD-15c-8) |
| BD-070 | ff-bd-070-gzi | WP-02a | B | B3D-LEAD-15a, B3D-LEAD-15c-2, B3D-LEAD-15c-7, B3D-WP-02b-27, B3D-WP-09-26 | none | none | b3, no open-b3 | 32,473 | two §12.4 TOML rows embedded verbatim with --cell; MCP ledger.read.1/2; e2e steps 9–16; B3-proposed adapter fn names following B3D-LEAD-15c-8 |
| BD-071 | ff-bd-071-64f | WP-02a | B | B3D-WP-00-44 | none | none | b3, no open-b3 | 16,220 |  |
| BD-077 | ff-bd-077-uuv | WP-02a | B | B3D-WP-00-01, B3D-WP-00-18, B3D-WP-00-32, B3D-WP-00-35, B3D-WP-00F-c | none | none | b3, no open-b3 | 30,399 |  |
| BD-078 | ff-bd-078-7p2 | WP-02b | B | B3D-LEAD-09, B3D-WP-00F-a, B3D-WP-10-07 | none | none | b3, no open-b3 | 20,896 | B3-proposed M1 scope `fforest-ledger M1 re-check single-node; targets x86_64-linux ext4, aarch64-darwin APFS`; register_run_slot covers both slots |
| BD-079 | ff-bd-079-bk7 | WP-02b | B | B3D-LEAD-09, B3D-WP-00F-a | none | none | b3, no open-b3 | 16,975 |  |
| BD-080 | ff-bd-080-1vf | WP-02b | B | B3D-LEAD-09, B3D-WP-00-28, B3D-WP-03-07, B3D-WP-03-70, B3D-WP-03-72, B3D-WP-03-89 | none | B3D-WP-03-71 | open-b3 | 24,687 | OPEN-B3 B3D-WP-03-71 kept (undecided); BD-080/081 custody-writer reading flagged |
| BD-081 | ff-bd-081-q8w | WP-02b | B | B3D-LEAD-09, B3D-WP-03-72, B3D-WP-03-89 | none | none | b3, no open-b3 | 32,265 | apply.py warn 'sealer::peer' is a module ref renamed to fforest-gym::peer under B3D-LEAD-09, not a test |
| BD-082 | ff-bd-082-qql | WP-02b | B | B3D-LEAD-09, B3D-LEAD-15a | none | none | b3, no open-b3 | 16,785 |  |
| BD-083 | ff-bd-083-ktf | WP-02b | B | B3D-LEAD-09 | none | none | b3, no open-b3 | 14,071 |  |
| BD-086 | ff-bd-086-fpx | WP-02b | B | B3D-LEAD-09 | none | none | b3, no open-b3 | 15,316 |  |
| BD-087 | ff-bd-087-b4q | WP-02b | B | B3D-WP-00F-a | none | none | b3, no open-b3 | 15,338 | test rename seal_row::frozen_before_run -> register_run_slot |
| BD-088 | ff-bd-088-j7w | WP-02b | B | B3D-LEAD-09, B3D-LEAD-22g, B3D-WP-00F-a, B3D-WP-07a-03, B3D-WP-07a-75, B3D-WP-10-07 | none | none | b3, no open-b3 | 24,461 | B3D-LEAD-22g: lead's 794-char done_when quoted, prior wording kept in ## Acceptance; GATE-LEDGER-01 M1 re-check Scope D, test gate_ledger_01::m1_recheck_records_kill_ledger_1 |
| BD-090 | ff-bd-090-lp1 | WP-03 | B | B3D-WP-00-47, B3D-WP-03-87, B3D-WP-03F-1, B3D-WP-04-102 | none | none | b3, no open-b3 | 39,996 | B3D-WP-04-102: TerrainThresholds now consumed from BD-030 (validate stays here); its B3D-WP-00-47 line says 'three own-crate kinds' but B3D-LEAD-21a (not routed here) makes P-4 four kinds; prose trimmed to 39996 B |
| BD-091 | ff-bd-091-yf3 | WP-03 | B | B3D-WP-03-85 | B3D-WP-03-85 | none | b3, no open-b3 | 26,650 | test one_result_line moved to BD-108 (B3D-WP-03-85) |
| BD-092 | ff-bd-092-5nv | WP-03 | B | B3D-WP-09-12 | none | none | b3, no open-b3 | 32,273 | at the finish, 'as fixed text per §11.4' became 'as fixed text (§11.4)' in the description and acceptance (br_check reads 'per §N' as a pointer) |
| BD-095 | ff-bd-095-ou2 | WP-03 | B | B3D-WP-03-83, B3D-WP-03F-10 | none | none | b3, no open-b3 | 29,555 | B3-proposed scan leaf signature |
| BD-096 | ff-bd-096-493 | WP-03 | B | B3D-WP-03-86 | B3D-WP-03-86 | none | b3, no open-b3 | 23,480 |  |
| BD-097 | ff-bd-097-x41 | WP-03 | B | B3D-LEAD-15c-6 | none | none | b3, no open-b3 | 31,384 | quarantine CLI e2e step moved to BD-108 (B3D-LEAD-15c-6) |
| BD-098 | ff-bd-098-y0w | WP-03 | B | B3D-LEAD-21b | none | none | b3, no open-b3 | 34,369 | new test fforest_ingest::mirror::cas::tests::frames_through_s0 (B3D-LEAD-21b) |
| BD-099 | ff-bd-099-dj4 | WP-03 | B | B3D-WP-03-82 | none | none | b3, no open-b3 | 22,435 |  |
| BD-100 | ff-bd-100-eis | WP-03 | B | B3D-LEAD-15c-6, B3D-WP-03-87 | B3D-WP-03-87 | none | b3, no open-b3 | 26,903 | corpus audit / resolver list CLI steps moved to BD-108; step 8 now library audit_evalid (B3D-LEAD-15c-6) |
| BD-101 | ff-bd-101-a9a | WP-03 | B | B3D-WP-03-86 | B3D-WP-03-86 | none | b3, no open-b3 | 27,188 |  |
| BD-102 | ff-bd-102-ppb | WP-03 | B | B3D-WP-03-86 | B3D-WP-03-86 | none | b3, no open-b3 | 22,938 |  |
| BD-104 | ff-bd-104-yd6 | WP-03 | B | B3D-WP-03-88 | B3D-WP-03-88 | none | b3, no open-b3 | 33,010 |  |
| BD-105 | ff-bd-105-cqi | WP-03 | B | B3D-LEAD-15c-6, B3D-WP-03-89, B3D-WP-03F-10 | B3D-WP-03-89 | B3D-WP-03-43, B3D-WP-03-71 | open-b3 | 39,930 | OPEN-B3 B3D-WP-03-43 and -71 kept (undecided); data mirror CLI step moved to BD-108; e2e step 8 promote_and_read_main still needs BD-117's verb (not covered by B3D-LEAD-15c-6) |
| BD-106 | ff-bd-106-ws4 | WP-03 | B | B3D-LEAD-15c-6 | none | none | b3, no open-b3 | 24,659 | step 4 runs via generated bin against BD-108's leaf; apply.py warn `fail` is a word, not a test |
| BD-107 | ff-bd-107-4kj | WP-03 | B | B3D-LEAD-15c-6, B3D-WP-03-75 | B3D-WP-03-75 | none | b3, no open-b3 | 36,920 | CLI steps 1,2,4 library-level, CLI forms in BD-108; e2e steps 6 (license-check) and 8 (agent promote) not covered by B3D-LEAD-15c-6, flagged in bead |
| BD-108 | ff-bd-108-a49 | WP-03 | B | B3D-LEAD-15a, B3D-LEAD-15c-2, B3D-LEAD-15c-3, B3D-LEAD-15c-6, B3D-WP-03-83, B3D-WP-03-85, B3D-WP-09-26, B3D-WP-09-78, B3D-WP-13-03 | none | none | b3, no open-b3 | 39,974 | adds e2e steps 15–21 (moved CLI steps) and tests adapters_all_ten, m0_stdout_is_p8; Added-acceptance test list now cites ## Tests by module (no test dropped); flag: where DataLaneProvenance goes in M0 P-8 output (B3D-LEAD-15c-3); route row names e2e/resolver_verbs.sh but its e2e is e2e/data_resolver_m0.sh; prose trimmed to 39974 B |
| BD-109 | ff-bd-109-kn0 | WP-03 | B | B3D-WP-00F-2, B3D-WP-03-76, B3D-WP-03-77, B3D-WP-03F-10 | B3D-WP-03-76, B3D-WP-03-77 | none | b3, no open-b3 | 38,320 | test rename scope_and_argv_frozen_first -> register_run_slot, e2e frozen_scope -> register_run_slot; B3-proposed scope `GATE-DATA-01 M0 data firewall` |
| BD-110 | ff-bd-110-41t | WP-03 | B | B3D-LEAD-15a, B3D-WP-00F-2 | none | none | b3, no open-b3 | 32,464 | test rename scope_and_argv_frozen_first -> register_run_slot; B3-proposed scope `GATE-DATA-02 M0 week2 manifest` |
| BD-111 | ff-bd-111-8kd | WP-03 | B | B3D-WP-00F-2, B3D-WP-10-07 | none | none | b3, no open-b3 | 31,578 | test rename scope_and_argv_frozen_first -> register_run_slot; B3-proposed scope `GATE-DATA-03 M1 mvc0 admission` |
| BD-112 | ff-bd-112-pv7 | WP-03 | B | B3D-WP-03-78, B3D-WP-03-79, B3D-WP-10-42 | B3D-WP-03-78, B3D-WP-03-79 | none | b3, no open-b3 | 37,197 |  |
| BD-113 | ff-bd-113-vk4 | WP-03 | B | B3D-WP-00F-2, B3D-WP-03F-12 | none | none | b3, no open-b3 | 37,783 | test rename scope_and_argv_frozen_first -> register_run_slot, e2e frozen_scope -> register_run_slot; B3-proposed scope `GATE-INT-FSQL-02 M0 TX LA GPKG` |
| BD-114 | ff-bd-114-spu | WP-03 | B | B3D-WP-03-80 | B3D-WP-03-80 | none | b3, no open-b3 | 21,811 | test info_set_coverage moved to BD-119 (B3D-WP-03-80) |
| BD-115 | ff-bd-115-btm | WP-03 | B | B3D-WP-03-81, B3D-WP-03-82 | B3D-WP-03-81, B3D-WP-03-82 | none | b3, no open-b3 | 39,837 |  |
| BD-116 | ff-bd-116-xpy | WP-03 | B | B3D-WP-03F-15 | none | none | b3, no open-b3 | 36,280 |  |
| BD-117 | ff-bd-117-4cu | WP-03 | B | B3D-LEAD-15c-2, B3D-LEAD-21a, B3D-LEAD-21b, B3D-WP-03-78, B3D-WP-03-83, B3D-WP-03-88, B3D-WP-03F-14, B3D-WP-09-26 | B3D-WP-03-78, B3D-WP-03-83 | none | b3, no open-b3 | 39,979 | S0 FMT-CROSS-1 row type/decoder in fforest_core::assurance + golden; new tests adapters_promote_withdraw, cas_checks_via_s0, fforest_core::assurance::tests::crossings_s0_decoder_golden; Added-acceptance unit list cites ## Tests by module (no test dropped); prose trimmed to 39979 B |
| BD-118 | ff-bd-118-x6y | WP-03 | B | B3D-WP-03-78 | B3D-WP-03-78 | none | b3, no open-b3 | 22,554 |  |
| BD-119 | ff-bd-119-niq | WP-03 | B | B3D-WP-03-75, B3D-WP-03-77, B3D-WP-03-78, B3D-WP-03-79, B3D-WP-03-80 | B3D-WP-03-75 | none | b3, no open-b3 | 34,170 | new tests kd02_boundary_dates, kd03_source_form_bound, over_cap_promote_264, val_isolation_custody_only; info_set_coverage moved in from BD-114 |
| BD-150 | ff-bd-150-3uyg | WP-05a | A | B3D-LEAD-21e | none | none | b3, no open-b3 | 39,951 | B3D-LEAD-21e: TreatmentHistory 4-tuple; `StockClass` enum in state; test `treatment_history_planting_golden` |
| BD-152 | ff-bd-152-41rq | WP-05a | A | B3D-LEAD-21e, B3D-LEAD-21f, B3D-LEAD-21g, B3D-LEAD-21h, B3D-WP-05a-104, B3D-WP-05a-120 | B3D-WP-05a-104, B3D-WP-05a-120 | none | b3, no open-b3 | 39,956 | test `reader_loads_all_eight_kinds` renamed `reader_loads_every_kind` (the card kinds grew past eight) |
| BD-154 | ff-bd-154-bp1x | WP-05a | A | B3D-LEAD-21h, B3D-WP-05a-120 | B3D-WP-05a-120 | none | b3, no open-b3 | 39,898 | open-b3 label removed; lost-token check: `*_matches_vectors`, `OPEN-B3` and the validity_from_support signature accepted as restated elsewhere in the bead |
| BD-155 | ff-bd-155-crew | WP-05a | A | B3D-LEAD-21e, B3D-LEAD-21f, B3D-LEAD-21g, B3D-WP-05a-104, B3D-WP-05a-120, B3D-WP-05b-24 | B3D-WP-05a-104, B3D-WP-05a-120, B3D-WP-05b-24 | none | b3, no open-b3 | 39,897 | survival stays keyed by (species group, `site_prep`): whether stock also keys it is open in DRAFT_LEAD-21.md with no register entry |
| BD-156 | ff-bd-156-22l2 | WP-05a | A | B3D-LEAD-21h | none | none | b3, no open-b3 | 31,937 | B3D-LEAD-21h: kind-Ceiling card's CeilingRows; new test `oracle01_ceiling_fixture_vs_ceiling_rows` |
| BD-158 | ff-bd-158-w4p8 | WP-05a | A | B3D-LEAD-13b | none | none | b3, no open-b3 | 28,349 | the route row names B3D-LEAD-13b; the construction is B3D-LEAD-13's (the LEAD line says so) |
| BD-160 | ff-bd-160-zgd2 | WP-05a | A | B3D-WP-14-05 | none | none | b3, no open-b3 | 24,416 |  |
| BD-161 | ff-bd-161-khwj | WP-05a | A | B3D-LEAD-21e | none | none | b3, no open-b3 | 39,934 | B3D-LEAD-21e: appends (at, kind, dose, None); test `treatment_record_appends_none`; the old '(at, kind, dose)' span is intentionally gone |
| BD-165 | ff-bd-165-bpbk | WP-05a | A | B3D-LEAD-18d | none | none | b3, no open-b3 | 22,576 |  |
| BD-168 | ff-bd-168-w70t | WP-05a | A | B3D-LEAD-18d | none | none | b3, no open-b3 | 23,758 |  |
| BD-169 | ff-bd-169-tg1f | WP-05a | A | B3D-WP-17-18 | none | none | b3, no open-b3 | 38,781 |  |
| BD-171 | ff-bd-171-obpi | WP-05a | A | B3D-LEAD-21e | none | none | b3, no open-b3 | 39,780 | B3D-LEAD-21e planting-density dose; tests `planting_dose_group_sum`, `planting_dose_ungrouped_total`, `planting_dose_none_never_grouped`; B3 note: the caller passes the date's entries in `StandFacts` |
| BD-173 | ff-bd-173-cm9l | WP-05b | A | B3D-LEAD-22b | none | none | b3, no open-b3 | 22,162 | B3D-LEAD-22b: three FMT-CLAIM-2 Claims (M-FIA, family posterior, M-FVS-SN); test `holdout_claims_one_per_model`; done_when not patched; first applied with a B3D-WP-00F-a run slot, then re-applied without it (not routed here) and flagged in Considerations |
| BD-175 | ff-bd-175-e1mu | WP-05b | A | B3D-WP-10-47 | none | none | b3, no open-b3 | 12,850 | no route row adds BD-175 → BD-847 (flagged in the bead) |
| BD-180 | ff-bd-180-npps | WP-05b | A | B3D-LEAD-21e, B3D-WP-05b-24 | B3D-WP-05b-24 | none | b3, no open-b3 | 29,286 |  |
| BD-181 | ff-bd-181-cofc | WP-05b | A | B3D-LEAD-21e, B3D-WP-04-106, B3D-WP-05b-24 | none | none | b3, no open-b3 | 25,675 | B3D-WP-04-106: a whole-stand OpeningEvent's footprint is `LandbaseView::stand_footprint(stand)` (BD-132 via BD-149, no edge); test `whole_stand_opening_footprint_from_landbase` |
| BD-182 | ff-bd-182-hhlo | WP-05b | A | B3D-WP-05b-24 | none | none | b3, no open-b3 | 11,582 | keeps `xtask gate record GATE-REG-LEGAL-01 -- cargo test …` with no `--register` step (B3D-WP-00F-a not routed) |
| BD-183 | ff-bd-183-4phi | WP-05b | A | B3D-WP-05b-24 | none | none | b3, no open-b3 | 13,650 |  |
| BD-185 | ff-bd-185-0ui6 | WP-05b | A | B3D-WP-05b-24 | none | none | b3, no open-b3 | 14,267 |  |
| BD-187 | ff-bd-187-m9a7 | WP-05b | A | B3D-WP-05b-24 | none | none | b3, no open-b3 | 15,562 |  |
| BD-189 | ff-bd-189-mlne | WP-05b | A | B3D-LEAD-19c | none | none | b3, no open-b3 | 8,452 |  |
| BD-540 | ff-bd-540-3im5 | WP-02b | B | B3D-WP-00-12, B3D-WP-00-15, B3D-WP-00-30, B3D-WP-00F-b, B3D-WP-08-10 | none | none | b3, no open-b3 | 22,011 |  |
| BD-652 | ff-bd-652-7ehv | WP-02b | B | B3D-LEAD-09, B3D-WP-00-46 | none | none | b3, no open-b3 | 21,365 | B3-proposed module fforest-ledger::recovery; test recovery::ed25519_confined_to_recovery_module |
| BD-700 | ff-bd-700-f0xj | WP-01b | A | B3D-LEAD-10, B3D-LEAD-13, B3D-WP-04-02, B3D-WP-05a-01, B3D-WP-05a-03, B3D-WP-05a-41, B3D-WP-05a-42, B3D-WP-05a-65, B3D-WP-05b-02, B3D-WP-07a-84, B3D-WP-11a-65 | none | none | b3, no open-b3 | 39,945 |  |
| BD-733 | ff-bd-733-ckxs | WP-01b | A | B3D-WP-08-12 | none | none | b3, no open-b3 | 17,150 | second edit (keeps the ±b default-band forms beside the band forms) was saved but not applied; applied at the finish |
| BD-734 | ff-bd-734-gtyr | WP-01b | A | B3D-WP-19-03 | none | none | b3, no open-b3 | 20,164 | B3D-WP-19-03: RealSourceData step-1 rows split by kind; tests `source_data_replay_use_admitted`, `source_data_other_tenant_shadow_319` |
| BD-750 | ff-bd-750-hghx | WP-02b | B | B3D-WP-00-35 | none | none | b3, no open-b3 | 16,248 |  |
| BD-780 | ff-bd-780-7s2u | WP-05b | A | B3D-WP-14-07 | none | none | b3, no open-b3 | 11,796 |  |
| BD-840 | ff-bd-840-u40t | WP-02b | B | B3D-LEAD-15a, B3D-LEAD-15c-8 | none | none | b3, no open-b3 | 17,834 | new test handlers::bundle_verify_adapter (B3D-LEAD-15c-8) |
| BD-846 | ff-bd-846-zrug | WP-05b | A | B3D-LEAD-13b | none | none | b3, no open-b3 | 23,233 | the route row names B3D-LEAD-13b; the construction is B3D-LEAD-13's (the LEAD line says so) |
| BD-847 | ff-bd-847-2fku | WP-05a | A | B3D-LEAD-19c | none | none | b3, no open-b3 | 13,586 | B3 readings: cell key and the coverage level (flagged in the bead); BD-175 cites this family only once it exists |
| BD-865 | ff-bd-865-9jxn | WP-02b | B | B3D-WP-00-47 | none | none | b3, no open-b3 | 25,856 |  |
| BD-905 | ff-bd-905-md2f | WP-03 | B | B3D-WP-03F-12, B3D-WP-03F-13 | none | none | b3, no open-b3 | 27,280 |  |

## Decisions not applied, and why

- **B3D-WP-03-43 and B3D-WP-03-71** (BD-105; -71 also on BD-080): neither has a register entry. The OPEN-B3 lines and the `open-b3` label stay.
- **B3D-WP-00F-a on unrouted gate run beads.** BD-173 (GATE-GROW-HOLDOUT-01), BD-174, BD-175 and BD-182 have no gate-row route row. They keep the `xtask gate record <GATE> -- cargo test …` form, with no `--register` slot step and no `register_run_slot` test. BD-007 seeds GATE-GROW-HOLDOUT-01, -SKILL-01 and -NULL-01 with runs [], so each of BD-173, BD-174 and BD-175 needs that slot step once it is routed. GATE-REG-LEGAL-01 (BD-182) is not seeded, so BD-182 would register the whole row with `--register` before the gate's first run.
  - BD-173 was first applied with the slot step. It was re-applied without it, to keep the scope to routed beads, and the gap is flagged in its Considerations.
- **B3D-LEAD-15c-6** (BD-107): ruling moves no CLI form for e2e steps 6 (data license-check) and 8 (agent promote); flagged in bead.
- **B3D-LEAD-15c-6** (BD-105): e2e step 8 promote_and_read_main needs BD-117's verb; not covered by the ruling.
- **B3D-LEAD-15c-3** (BD-108): ruling does not say where DataLaneProvenance appears in envelope-free M0 P-8 output; flagged for the lead.
- **B3D-LEAD-21a** (BD-090): not routed to BD-090; its B3D-WP-00-47 line still says P-4 has three own-crate kinds.
- **B3D-WP-03F-1 on BD-030** (raised by the fork): resolved. BD-030 lists all six BanReason variants, RestrictedProvincialLicence included, and carries the LEAD line.
- **B3D-WP-03-85** (BD-141): outside group B: BD-141's leaf must return its result line.
- **B3D-WP-15b-55** (BD-007; not routed): GATE-FIELD-01, -02 and -03 seed with alpha null and curve []. BD-490 to BD-492's `--register` rows carry alpha and curves, which item 6 refuses with 240. Flagged in BD-007.
- **BD-175 → BD-847** (B3D-WP-10-47): no route row adds the edge. If GATE-GROW-NULL-01 kills before BD-847 lands, its decision entry has no fallback digest to cite. BD-189 → BD-847 still holds the M1 checkpoint. Flagged in BD-175 and BD-847.
- **Stock and survival** (BD-155): whether stock also keys the survival row is open in DRAFT_LEAD-21.md, with no register entry. The row stays keyed by (species group, `site_prep`).

## Readings and flags for the lead

- **BD-181 (B3D-WP-04-106).** The decision does not say what an `OpeningEvent` carries when `LandbaseView::stand_footprint` returns `Unknown(NoEvidence)`. The bead says compile never guesses a footprint and leaves the case open.
- **BD-173 (B3D-LEAD-22b).** Each claim cites the gate record, and the record's `inputs` list the three ClaimIds, so one must be fixed first. The decision does not say which.
- **BD-734 (B3D-WP-19-03).** The bead reads a Sim or Real use world of a RealSourceData decision as 308, under "step 1 is the world step". The register names only the 319 cases.
- **BD-171 (B3D-LEAD-21e).** B3 note: `cards` cannot import `state`, so the caller passes the date's planting entries in `StandFacts` as (Option<SpeciesCode>, tpa) pairs.
- **BD-847.** The B3 readings of the cell key and the coverage level are flagged in the bead.
- **BD-158 and BD-846.** Their route rows cite B3D-LEAD-13b, whose register entry is the SkillTest ruling. The lineage construction they fold is B3D-LEAD-13's, and the LEAD lines say so.
- **BD-108** (fork). The route row names `e2e/resolver_verbs.sh`, but the bead's e2e script is `e2e/data_resolver`.
- **Test renames:**
  - BD-152: `reader_loads_all_eight_kinds` → `reader_loads_every_kind`;
  - BD-087, BD-109, BD-110, BD-111, BD-113 (fork): the old frozen-scope tests → `register_run_slot`.
- **Lost-token acceptances:**
  - BD-154: `*_matches_vectors`, `OPEN-B3` and the validity_from_support signature, all restated elsewhere in the bead;
  - BD-161: the old `(at, kind, dose)` span, replaced by the 4-tuple on purpose.
- **Scratch incident (no bead effect).** A Write call replaced `A/p_BD-013.py`, an earlier patch script. It was restored byte-for-byte from the session transcript. The re-route edit went into a new file, `A/p_BD-013r.py`. Nothing was deleted.
