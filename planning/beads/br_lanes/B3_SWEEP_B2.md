# B3 final sweep, worker B2

Lanes WP-16, WP-17, WP-18-19, WP-20. 259 route rows over 76 beads, all folded as LEAD DECISION lines in Pinned
specifics, with Scope, Interfaces, Tests and the Added-by-B3 acceptance items updated, and a named test for every
decided refusal code. Register B3_DECISIONS.md sha256 4994d7ed6f0f26dd6d7ec99c65b0ccc7560aab78e3be0ff295de11b205a7b04f.
Each bead was re-shown immediately before its single br update. No deps added (br already had every decided edge).
No bead deleted, closed or tombstoned.

Final state: 0 OPEN-B3 lines and 0 open-b3 labels on the 76 beads; descriptions 12,465 to 39,987 bytes;
acceptance prefix equals done_when on all 76.

Checks: br sync --flush-only ok (645 issues, errors []). br_check B3: 1 problem, ff-bd-283-bob2 (40,069 bytes, not
in these lanes), none on these beads. check_open_b3: no rows for WP-17, WP-18-19 or WP-20; one WP-16 row, BD-528 (flag 1).

## WP-17 (6 beads, 7 route rows)

- BD-670 (ff-bd-670-z4pv): folded FINAL-07; no label change; 39,930 bytes; near the 40 KB ceiling.
- BD-673 (ff-bd-673-lovc): folded FINAL-08; no label change; 27,969 bytes.
- BD-680 (ff-bd-680-pnt8): folded FINAL-08; no label change; 20,239 bytes.
- BD-682 (ff-bd-682-j7bm): folded FINAL-08, FINAL-09; no label change; 33,626 bytes.
- BD-683 (ff-bd-683-fyoe): folded FINAL-07; no label change; 17,694 bytes.
- BD-689 (ff-bd-689-d2hc): folded FINAL-08; no label change; 18,984 bytes.

## WP-18-19 (19 beads, 50 route rows)

- BD-600 (ff-bd-600-h23t): folded WP-18-02, WP-18-03, WP-18-04; open-b3 removed; 16,900 bytes.
- BD-601 (ff-bd-601-cdy0): folded WP-18-02, WP-18-10; open-b3 removed; 16,043 bytes.
- BD-603 (ff-bd-603-a7qi): folded WP-18-08, WP-18-09; open-b3 removed; 22,841 bytes.
- BD-604 (ff-bd-604-izbi): folded WP-18-06, WP-18-10; open-b3 removed; 14,121 bytes.
- BD-605 (ff-bd-605-lyq8): folded WP-18-01, WP-18-05, WP-18-06, WP-18-08, WP-18-09; open-b3 removed; 20,915 bytes.
- BD-606 (ff-bd-606-8bq0): folded WP-18-10, WP-18-12; open-b3 removed; 14,120 bytes.
- BD-607 (ff-bd-607-0oip): folded WP-18-05, WP-18-07, WP-18-12; open-b3 removed; 15,508 bytes.
- BD-608 (ff-bd-608-cnxo): folded WP-19-03, WP-19-04; no label change; 17,063 bytes; label open-b3 never present.
- BD-609 (ff-bd-609-0onh): folded WP-18-01, WP-18-05, WP-18-07; open-b3 removed; 16,273 bytes.
- BD-610 (ff-bd-610-c16p): folded WP-18-01, WP-18-05, WP-18-11; open-b3 removed; 15,332 bytes.
- BD-611 (ff-bd-611-onf1): folded WP-18-01, WP-18-05, WP-18-11; open-b3 removed; 15,041 bytes.
- BD-619 (ff-bd-619-seu5): folded WP-18-01, WP-18-05; open-b3 removed; 15,401 bytes.
- BD-620 (ff-bd-620-89gd): folded WP-19-06, WP-20-10; open-b3 removed; 19,458 bytes.
- BD-621 (ff-bd-621-po8q): folded WP-19-03, WP-19-04, WP-19-05, WP-19-08; open-b3 removed; 24,082 bytes.
- BD-622 (ff-bd-622-irzq): folded WP-19-01, WP-19-02; open-b3 removed; 17,907 bytes.
- BD-623 (ff-bd-623-b7ci): folded WP-19-06; open-b3 removed; 13,741 bytes.
- BD-624 (ff-bd-624-bpg0): folded WP-19-07, WP-19-08; open-b3 removed; 18,954 bytes.
- BD-625 (ff-bd-625-4yyy): folded WP-19-03, WP-19-04, WP-19-05, WP-19-08; open-b3 removed; 16,610 bytes.
- BD-634 (ff-bd-634-oj5f): folded WP-19-01, WP-19-07, WP-19-08; open-b3 removed; 14,400 bytes.

## WP-20 (18 beads, 69 route rows)

- BD-635 (ff-bd-635-7myn): folded WP-20-01, WP-20-02, WP-20-03, WP-20-04, WP-20-05, WP-20-11; open-b3 removed; 32,722 bytes.
- BD-636 (ff-bd-636-q0lj): folded WP-20-05, WP-20-06, WP-20-07, WP-20-08, WP-20-21; open-b3 removed; 17,375 bytes.
- BD-637 (ff-bd-637-xlio): folded WP-20-08, WP-20-50, WP-20-51; open-b3 removed; 22,407 bytes.
- BD-638 (ff-bd-638-p4em): folded WP-19-01, WP-20-08; open-b3 removed; 18,792 bytes.
- BD-639 (ff-bd-639-rbpy): folded WP-20-52; open-b3 removed; 17,437 bytes.
- BD-640 (ff-bd-640-9ufx): folded WP-20-08, WP-20-53, WP-20-54; open-b3 removed; 20,613 bytes.
- BD-641 (ff-bd-641-8fc0): folded WP-20-08, WP-20-23, WP-20-55, WP-20-56, WP-20-57; open-b3 removed; 23,236 bytes.
- BD-642 (ff-bd-642-3cxz): folded WP-20-08, WP-20-58; open-b3 removed; 19,540 bytes.
- BD-643 (ff-bd-643-ta9u): folded WP-20-19; open-b3 removed; 16,284 bytes.
- BD-644 (ff-bd-644-vhwd): folded WP-20-02, WP-20-05, WP-20-06, WP-20-07, WP-20-08, WP-20-59, WP-20-60, WP-20-61; open-b3 removed; 23,341 bytes.
- BD-645 (ff-bd-645-ycw4): folded WP-20-01, WP-20-02, WP-20-09, WP-20-10, WP-20-12, WP-20-13; open-b3 removed; 23,125 bytes.
- BD-646 (ff-bd-646-bt7y): folded WP-20-01, WP-20-09, WP-20-16; open-b3 removed; 21,684 bytes.
- BD-647 (ff-bd-647-88zs): folded WP-20-01, WP-20-05, WP-20-06, WP-20-07, WP-20-09, WP-20-14, WP-20-15; open-b3 removed; 29,299 bytes.
- BD-649 (ff-bd-649-ywfs): folded WP-20-01, WP-20-04, WP-20-05, WP-20-06, WP-20-07, WP-20-11; open-b3 removed; 18,819 bytes.
- BD-690 (ff-bd-690-f0tb): folded WP-20-08, WP-20-22, WP-20-62, WP-20-63, WP-20-64; open-b3 removed; 21,962 bytes.
- BD-691 (ff-bd-691-qcx8): folded WP-20-17; open-b3 removed; 16,248 bytes.
- BD-692 (ff-bd-692-pzwm): folded WP-19-07, WP-20-08, WP-20-20; open-b3 removed; 19,313 bytes.
- BD-895 (ff-bd-895-4ew6): folded WP-20-17, WP-20-18; open-b3 removed; 16,434 bytes.

## WP-16 (33 beads, 133 route rows)

- BD-500 (ff-bd-500-gwen): folded WP-16-01; open-b3 removed; 17,155 bytes.
- BD-501 (ff-bd-501-yk65): folded WP-16-04; open-b3 removed; 27,161 bytes.
- BD-502 (ff-bd-502-ke10): folded WP-16-03, WP-16-04, WP-16-05, WP-16-07, WP-16-09, WP-16-10; open-b3 removed; 26,646 bytes.
- BD-503 (ff-bd-503-glgl): folded WP-16-04, WP-16-07, WP-16-10, WP-16-11, WP-16-14; open-b3 removed; 17,694 bytes.
- BD-504 (ff-bd-504-8abt): folded WP-16-04, WP-16-05, WP-16-06, WP-16-07, WP-16-10, WP-16-12, WP-16-13, WP-16-14; open-b3 removed; 33,306 bytes.
- BD-505 (ff-bd-505-7tca): folded WP-16-04, WP-16-14, WP-16-15, WP-16-16, WP-16-20; open-b3 removed; 17,467 bytes.
- BD-506 (ff-bd-506-syvx): folded WP-16-04, WP-16-07, WP-16-17; open-b3 removed; 12,557 bytes.
- BD-507 (ff-bd-507-h87h): folded WP-16-01, WP-16-13, WP-16-18; open-b3 removed; 13,517 bytes.
- BD-508 (ff-bd-508-mwmz): folded WP-16-01, WP-16-03, WP-16-09, WP-16-11, WP-16-17, WP-16-19, WP-16-20, WP-16-21, WP-16-48; open-b3 removed; 23,539 bytes.
- BD-509 (ff-bd-509-eb46): folded WP-16-04, WP-16-05, WP-16-22, WP-16-23; open-b3 removed; 19,675 bytes.
- BD-510 (ff-bd-510-gwr2): folded WP-16-12, WP-16-15, WP-16-24, WP-16-26; open-b3 removed; 14,735 bytes.
- BD-511 (ff-bd-511-8nit): folded WP-16-05, WP-16-15, WP-16-23, WP-16-26, WP-16-27, WP-16-28; open-b3 removed; 24,053 bytes.
- BD-512 (ff-bd-512-43bn): folded WP-16-04, WP-16-05, WP-16-15, WP-16-23, WP-16-26, WP-16-28; open-b3 removed; 22,336 bytes.
- BD-513 (ff-bd-513-vqnn): folded WP-16-01, WP-16-23; open-b3 removed; 12,465 bytes.
- BD-514 (ff-bd-514-a5qn): folded WP-16-04, WP-16-05, WP-16-40; open-b3 removed; 21,213 bytes.
- BD-515 (ff-bd-515-oivx): folded WP-16-04, WP-16-05, WP-16-07; open-b3 removed; 20,686 bytes.
- BD-516 (ff-bd-516-jth9): folded WP-16-04, WP-16-05, WP-16-41; open-b3 removed; 21,257 bytes.
- BD-517 (ff-bd-517-q2cw): folded WP-16-01, WP-16-05, WP-16-41, WP-16-42; open-b3 removed; 22,253 bytes.
- BD-518 (ff-bd-518-lwfd): folded WP-16-41, WP-16-43; open-b3 removed; 14,925 bytes.
- BD-519 (ff-bd-519-6jop): folded WP-16-43, WP-16-50, WP-16-51; open-b3 removed; 23,148 bytes.
- BD-520 (ff-bd-520-n5uk): folded WP-16-44, WP-16-51; open-b3 removed; 18,248 bytes.
- BD-521 (ff-bd-521-c1vi): folded WP-16-26, WP-16-49, WP-16-51; open-b3 removed; 17,242 bytes; DispositionEvent reduced to decided shape (flag 3).
- BD-522 (ff-bd-522-2hqv): folded WP-16-43, WP-16-45, WP-16-50, WP-16-51, WP-16-52; open-b3 removed; 25,250 bytes; leverage measure left to owner (flag 2).
- BD-523 (ff-bd-523-27gm): folded WP-16-01, WP-16-45, WP-16-50, WP-16-52; open-b3 removed; 17,792 bytes.
- BD-524 (ff-bd-524-1b2m): folded WP-16-05, WP-16-15, WP-16-17, WP-16-40, WP-16-46; open-b3 removed; 21,597 bytes.
- BD-525 (ff-bd-525-343w): folded WP-16-01, WP-16-47; open-b3 removed; 13,820 bytes.
- BD-526 (ff-bd-526-umyi): folded WP-13-11, LEAD-19d, WP-15b-10, WP-16-01, WP-16-47; open-b3 removed; 18,383 bytes; GATE-MKT pass rule rewritten to B3D-WP-16-47; BD-437 edge noted as existing.
- BD-527 (ff-bd-527-35se): folded WP-13-11, LEAD-19d, WP-15b-12, WP-16-29, WP-16-48; open-b3 removed; 22,267 bytes; seven kills plus FS-3 legs section; BD-437 edge noted as existing.
- BD-529 (ff-bd-529-4fzp): folded WP-10-04, WP-13-11, WP-16-01, WP-16-28, WP-16-29, WP-16-30, WP-16-31, WP-16-46; open-b3 removed; 39,987 bytes; M4 closure as decision entry; near the 40 KB ceiling.
- BD-702 (ff-bd-702-9v6j): folded WP-16-04, WP-16-24, WP-16-25, WP-16-26; open-b3 removed; 13,716 bytes.
- BD-751 (ff-bd-751-gf11): folded WP-16-03; open-b3 removed; 21,850 bytes.
- BD-806 (ff-bd-806-fo9p): folded WP-16-05, WP-16-06, WP-16-07, WP-16-08, WP-16-28; open-b3 removed; 25,315 bytes; 14 rows (entity list added); decided values and refusal/exit tables; App. I 129/501-514; Data::Acct minor bump.
- BD-860 (ff-bd-860-a9w8): folded WP-16-23, WP-16-26, WP-16-27; open-b3 removed; 13,417 bytes.

## Flags

1. BD-528 (ff-bd-528-hsgg, WP-16) has no route rows in these lanes, so it was not touched (touch only beads with
   pending routes). It still carries Considerations line "- OPEN-B3 B3D-WP-15b-06 (WP-15): the carbon-harness rows,
   which join only if registered." and the open-b3 label. B3D-WP-15b-06 is decided and routed to BD-498 (WP-15b).
   check_open_b3 reports it as stale. Needs a one-line fold by the WP-15b sweep or the lead.
2. BD-522: the MaxLeverage measure is an Owner action (B3D-WP-16-52 (6)). The recommended loan-to-value formula is
   recorded, but the register gives no interim behaviour for max_leverage before the owner decides.
3. BD-521: DispositionEvent is now the decided { stage, at, evidence } (B3D-WP-16-49). The draft's route,
   obligations, rights_retained and contract fields survive only as items carried in evidence.
4. BD-806: the slot commit action-class values are the owner's (B3D-WP-16-06). Until they arrive the class row holds
   intent_schema FMT-FAINTENT-1 and action_class "", so Real commit refuses 325 and Replay/Shadow refuse 329.
5. The new Added-by-B3 items were appended to the acceptance_criteria field only. The description's Acceptance
   sections were not mirrored, as in the earlier lanes.
6. BD-529 (39,987 bytes) and BD-670 (39,930 bytes) sit just under the 40,000-byte ceiling. Any later addition
   must cut text first.
7. WP-17's six beads never had the open-b3 label. B3D-FINAL-07, -08 and -09 were folded in and no label changed.
