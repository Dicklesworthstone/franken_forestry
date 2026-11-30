# B3 FINAL2: final cleanup, FINAL_PASS_QUEUE.md lines 14-20

Batch FINAL2 (2026-11-29). Register: B3D-FINAL2-01 to -11. Plan edit: P4.md §29.9 (EDITS_FINAL2.tsv). Patches:
patches_R9_zB3D_x049_FINAL2.tsv (BD-543, BD-141). Routes: ROUTE_FINAL2.tsv, 36 rows, all folded; 12 lanes marked done.

## Items

Line 14, B2 sweep leftovers:
- BD-528 stale OPEN-B3 B3D-WP-15b-06: folded (BD-498 registers C01-C05); line dropped; open-b3 lifted.
- BD-522 max_leverage before the owner decides: B3D-FINAL2-02 (unset term refuses 199 naming MaxLeverage).
- "Added by B3" items only in acceptance_criteria: B3D-FINAL2-03, B5 polish, no B3 change.
- BD-529 and BD-670 near the cap: B3D-FINAL2-03 (any later fold trims first).
- Scratch plan_now line cites in provenance: B3D-FINAL2-03, B5 polish.

Line 15, B1 sweep leftovers:
- BD-543 done_when "and FMT-LB-1": patched per B3D-WP-15a-02 and routed.
- BD-499 Pending GATE-CARB-02 vs M3 close: B3D-FINAL2-04.
- BD-544 "registered classes": B3D-FINAL2-05 (KernelRow class BitwisePortable, byte-identical on both platforms).
- BD-489 prescription producer: B3D-FINAL2-06 (none; rx::put stays the only writer; a non-goal).
- BD-494 M4 KILL-DATA-02/03 gap: already decided by B3D-WP-16-29; routed.
- Readings for BD-495, BD-544 receipts, BD-804, BD-470 and BD-449/452: confirmed in B3D-FINAL2-07. BD-452's lead flag is
  dropped.
- BD-470 and BD-499 near the cap: B3D-FINAL2-03. Both folds stayed under 40,000 B: BD-470 is 39,928 and BD-499 is 39,846.

Line 16, Sweep A leftovers:
- BD-277 fill_from_study lead argument: B3D-FINAL2-08 (`lead: Option<Days>`, 221 when ambiguous). BD-289 gets
  `--lead`.
- BD-270 BD-297's publication addendum: routed under B3D-LEAD-19c.
- BD-292 B3D-WP-10-37-fam: B3D-FINAL2-09. Line closed and open-b3 lifted; output= is the fixture-family plan digest.
- Readings for BD-289 and BD-296: confirmed in B3D-FINAL2-07.
- Trimmed details held by their owners (BD-007's 240 cases, BD-273's pairs): checked and confirmed in B3D-FINAL2-07.

Lines 17-20, LEAD RULINGS:
- (a) Sixth profile: B3D-FINAL2-01. The six profiles are core, ops, land, gym, finance and steward. §29.9 now has the
  table, and the rule is to amend the table, never to exclude a row. BD-312 fails any row whose profile differs from
  its cluster's table profile. 23 bead routes plus BD-821.
- (b) BD-380 cover class: B3D-FINAL2-10. It comes from the forest type through the FMT-EVENTSET-1 cover table. When
  the forest type is absent, cover is Unknown(NoEvidence), no event is placed, and damage is never zero.
- (c) WP-06H 38-cell margin check: B3D-FINAL2-11. Added to r4_p3b_checks.py (checks=48 drift=0).

## Owner scope

No new owner items. B3D-WP-03-43, 03-71, 07b-13, 07b-16, 15a-07 and 20-59 stay undecided. All six are already in
B3_OWNER_QUEUE.md.

## Flags for the lead

- Profile capacity: plan-text leaves come to about 207, against 228 non-meta slots (6 x 38). Counting bead rows gives
  about 225, so core, ops or gym may exceed 40. If one does, xtask check-mcp-clusters fails and the §29.9 table is
  amended. No row is excluded.
- planning/repro/r4_p5_checks.py, outside FINAL2 scope: an outside edit at 17:15 left ROOT as a literal "~/projects",
  which `git -C` does not expand. It is now wrapped in os.path.expanduser and back to drift=0. The backup is at
  $BUILD_SSD/tmp/brconv/final2/bk/.
- verify_all (verify_FINAL2) is clean apart from the known external r6_P5_checks.py drift=1, which was left alone.

## Final counts

- Issues: 645 (624 plan beads).
- Edges: 2,847 br dependency rows; the plan graph has 2,124 depends edges, with 0 cycles and no new edges.
- open-b3 beads: 11.
- Undecided requests: 9 request ids across 22 OPEN-B3 lines. B3D-WP-07b-13 and 20-59 are in the owner queue only.
- Checks: br_check problems=0; check_open_b3 stale=0 label_only=0; milestone and priority drift 0 of 624.
- Routes: 0 pending.
