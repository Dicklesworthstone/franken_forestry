# B3 sweep B1 report

Lanes WP-10, WP-11a, WP-11b, WP-12, WP-13, WP-14, WP-15a and WP-15b: 136 route rows on 74 beads. 72 beads updated through `br update` and verified by re-show; 2 needed no change. No dependency edge was added: every edge the decisions name was already in br. `br sync --flush-only` ran clean.

Checks: `br_check.py --phase B3` reports 1 problem, outside these lanes (ff-bd-283-bob2, BD-283, WP-08, 40,069 B over the 40,000 B cap). `check_open_b3.py`: stale=17, label_only=0, open_undecided=22; every stale line is outside these lanes (WP-07a BD-233, BD-241, BD-243, BD-244; WP-07b BD-253, BD-254, BD-255, BD-732; WP-16 BD-528, which cites decided B3D-WP-15b-06).

## Beads

- BD-348 (ff-bd-348-eslr, WP-10): folded 1 routed id; no open-b3 label; 39,569 B; verified (desc and acceptance match).
- BD-349 (ff-bd-349-osqa, WP-10): folded 2 routed ids; no open-b3 label; 39,947 B; verified (desc and acceptance match).
- BD-350 (ff-bd-350-3wvw, WP-11a): no change: B3D-WP-04-103 was already folded (Scope and LEAD line); open-b3 kept for its apply-pass OPEN-B3 ids with no register entry (15a-21-conflict, 06a-47-type).
- BD-351 (ff-bd-351-jlwd, WP-11a): folded 1 routed id; no open-b3 label; 31,796 B; verified (desc and acceptance match).
- BD-353 (ff-bd-353-l3j1, WP-11a): folded 1 routed id; open-b3 kept (B3D-WP-11a-07-builder left, no register entry); 21,693 B; verified (desc and acceptance match).
- BD-358 (ff-bd-358-ncx6, WP-11a): folded 1 routed id; open-b3 kept (B3D-WP-11a-21-edge, B3D-WP-11a-75-code left, no register entry); 23,357 B; verified (desc and acceptance match).
- BD-364 (ff-bd-364-1mx3, WP-11a): folded 2 routed ids; no open-b3 label; 26,978 B; verified (desc and acceptance match).
- BD-365 (ff-bd-365-93zb, WP-11a): folded 1 routed id; no open-b3 label; 16,109 B; verified (desc and acceptance match).
- BD-366 (ff-bd-366-apsj, WP-11a): folded 1 routed id; no open-b3 label; 16,948 B; verified (desc and acceptance match).
- BD-384 (ff-bd-384-eld9, WP-11b): folded 1 routed id; no open-b3 label; 14,502 B; verified (desc and acceptance match).
- BD-388 (ff-bd-388-k7uc, WP-11b): folded 1 routed id; no open-b3 label; 15,922 B; verified (desc and acceptance match).
- BD-542 (ff-bd-542-vttk, WP-11b): folded 1 routed id; no open-b3 label; 17,624 B; verified (desc and acceptance match).
- BD-845 (ff-bd-845-x8aw, WP-11b): folded 1 routed id; no open-b3 label; 24,217 B; verified (desc and acceptance match).
- BD-395 (ff-bd-395-eptv, WP-12): folded 1 routed id; no open-b3 label; 22,981 B; verified (desc and acceptance match).
- BD-417 (ff-bd-417-d3hk, WP-12): folded 1 routed id; no open-b3 label; 16,052 B; verified (desc and acceptance match).
- BD-426 (ff-bd-426-wi6c, WP-13): folded 1 routed id; no open-b3 label; 34,979 B; verified (desc and acceptance match).
- BD-428 (ff-bd-428-p7vc, WP-13): folded 1 routed id; no open-b3 label; 30,339 B; verified (desc and acceptance match).
- BD-429 (ff-bd-429-yo4b, WP-13): folded 1 routed id; no open-b3 label; 33,681 B; verified (desc and acceptance match).
- BD-432 (ff-bd-432-quni, WP-13): folded 1 routed id; no open-b3 label; 28,020 B; verified (desc and acceptance match).
- BD-433 (ff-bd-433-nr21, WP-13): folded 2 routed ids; no open-b3 label; 38,338 B; verified (desc and acceptance match).
- BD-435 (ff-bd-435-oifb, WP-13): no change: the B3D-WP-13-07 text (BD-007 seeds GATE-DATA-04; BD-435 adds only its M2 run slot) was already folded, and the bead holds no lead-confirm note to drop.
- BD-436 (ff-bd-436-z033, WP-13): folded 1 routed id; no open-b3 label; 23,470 B; verified (desc and acceptance match).
- BD-440 (ff-bd-440-4dyd, WP-14): folded 1 routed id; open-b3 removed; 29,616 B; verified (desc and acceptance match).
- BD-441 (ff-bd-441-4dnn, WP-14): folded 1 routed id; open-b3 removed; 28,151 B; verified (desc and acceptance match).
- BD-442 (ff-bd-442-b0la, WP-14): folded 1 routed id; open-b3 removed; 23,594 B; verified (desc and acceptance match).
- BD-443 (ff-bd-443-lq1a, WP-14): folded 1 routed id; open-b3 removed; 28,055 B; verified (desc and acceptance match).
- BD-444 (ff-bd-444-yi2p, WP-14): folded 1 routed id; open-b3 removed; 34,642 B; verified (desc and acceptance match).
- BD-445 (ff-bd-445-fzxv, WP-14): folded 1 routed id; open-b3 removed; 26,738 B; verified (desc and acceptance match).
- BD-446 (ff-bd-446-9p3m, WP-14): folded 1 routed id; open-b3 removed; 32,188 B; verified (desc and acceptance match).
- BD-449 (ff-bd-449-khs1, WP-14): folded 2 routed ids; open-b3 removed; 36,448 B; verified (desc and acceptance match).
- BD-451 (ff-bd-451-11jd, WP-14): folded 3 routed ids; open-b3 removed; 24,342 B; verified (desc and acceptance match).
- BD-452 (ff-bd-452-1ckb, WP-14): folded 1 routed id; open-b3 removed; 24,132 B; verified (desc and acceptance match).
- BD-453 (ff-bd-453-ueke, WP-14): folded 1 routed id; no open-b3 label; 23,177 B; verified (desc and acceptance match).
- BD-454 (ff-bd-454-niuk, WP-14): folded 2 routed ids; open-b3 removed; 25,369 B; verified (desc and acceptance match).
- BD-455 (ff-bd-455-eaes, WP-14): folded 1 routed id; open-b3 removed; 20,765 B; verified (desc and acceptance match).
- BD-456 (ff-bd-456-on1k, WP-14): folded 1 routed id; open-b3 removed; 21,162 B; verified (desc and acceptance match).
- BD-457 (ff-bd-457-rdyq, WP-14): folded 1 routed id; open-b3 removed; 19,818 B; verified (desc and acceptance match).
- BD-461 (ff-bd-461-aw6v, WP-14): folded 1 routed id; open-b3 removed; 17,131 B; verified (desc and acceptance match).
- BD-466 (ff-bd-466-n5hr, WP-14): folded 1 routed id; no open-b3 label; 22,365 B; verified (desc and acceptance match).
- BD-467 (ff-bd-467-gqsi, WP-14): folded 2 routed ids; open-b3 removed; 21,915 B; verified (desc and acceptance match).
- BD-468 (ff-bd-468-cddc, WP-14): folded 1 routed id; open-b3 removed; 18,853 B; verified (desc and acceptance match).
- BD-820 (ff-bd-820-je9l, WP-14): folded 1 routed id; no open-b3 label; 21,848 B; verified (desc and acceptance match).
- BD-821 (ff-bd-821-37qx, WP-14): folded 3 routed ids; open-b3 removed; 34,236 B; verified (desc and acceptance match).
- BD-822 (ff-bd-822-k8p1, WP-14): folded 1 routed id; open-b3 removed; 19,452 B; verified (desc and acceptance match).
- BD-823 (ff-bd-823-oabc, WP-14): folded 3 routed ids; open-b3 removed; 26,265 B; verified (desc and acceptance match).
- BD-824 (ff-bd-824-lnnp, WP-14): folded 2 routed ids; open-b3 removed; 25,612 B; verified (desc and acceptance match).
- BD-906 (ff-bd-906-t651, WP-14): folded 1 routed id; open-b3 removed; 22,857 B; verified (desc and acceptance match).
- BD-470 (ff-bd-470-6zgz, WP-15a): folded 3 routed ids; no open-b3 label; 39,998 B; verified (desc and acceptance match).
- BD-472 (ff-bd-472-wbb3, WP-15a): folded 1 routed id; no open-b3 label; 29,533 B; verified (desc and acceptance match).
- BD-474 (ff-bd-474-ntx5, WP-15a): folded 1 routed id; no open-b3 label; 27,463 B; verified (desc and acceptance match).
- BD-475 (ff-bd-475-hjhp, WP-15a): folded 1 routed id; no open-b3 label; 26,512 B; verified (desc and acceptance match).
- BD-481 (ff-bd-481-2fif, WP-15a): folded 1 routed id; no open-b3 label; 31,691 B; verified (desc and acceptance match).
- BD-483 (ff-bd-483-i4g4, WP-15a): folded 1 routed id; no open-b3 label; 21,912 B; verified (desc and acceptance match).
- BD-484 (ff-bd-484-s5x7, WP-15a): folded 2 routed ids; no open-b3 label; 21,698 B; verified (desc and acceptance match).
- BD-485 (ff-bd-485-3q15, WP-15a): folded 2 routed ids; no open-b3 label; 24,174 B; verified (desc and acceptance match).
- BD-486 (ff-bd-486-13o6, WP-15a): folded 1 routed id; no open-b3 label; 17,110 B; verified (desc and acceptance match).
- BD-487 (ff-bd-487-xobx, WP-15a): folded 1 routed id; no open-b3 label; 23,462 B; verified (desc and acceptance match).
- BD-488 (ff-bd-488-fuzi, WP-15b): folded 5 routed ids plus cited 15a-19; open-b3 removed; 37,688 B; verified (desc and acceptance match).
- BD-489 (ff-bd-489-0ugk, WP-15b): folded 4 routed ids plus cited 12-02; open-b3 removed; 30,465 B; verified (desc and acceptance match).
- BD-490 (ff-bd-490-ldkq, WP-15b): folded 3 routed ids plus cited 15a-19; open-b3 removed; 21,657 B; verified (desc and acceptance match).
- BD-491 (ff-bd-491-25fs, WP-15b): folded 2 routed ids; open-b3 removed; 15,334 B; verified (desc and acceptance match).
- BD-492 (ff-bd-492-3f7q, WP-15b): folded 2 routed ids; open-b3 removed; 18,449 B; verified (desc and acceptance match).
- BD-493 (ff-bd-493-pnzl, WP-15b): folded 1 routed id plus cited 12-02, 12-03, 12-04, 12-50, 12-52; open-b3 removed; 24,999 B; verified (desc and acceptance match).
- BD-494 (ff-bd-494-iqye, WP-15b): folded 5 routed ids plus cited 15a-13; open-b3 removed; 29,976 B; verified (desc and acceptance match).
- BD-495 (ff-bd-495-vtn3, WP-15b): folded 1 routed id plus cited 13-11; open-b3 removed; 26,005 B; verified (desc and acceptance match).
- BD-496 (ff-bd-496-2ii4, WP-15b): folded 3 routed ids plus cited 15b-04; open-b3 removed; 34,640 B; verified (desc and acceptance match).
- BD-497 (ff-bd-497-biuk, WP-15b): folded 2 routed ids plus cited 12-23, 15b-08; open-b3 removed; 25,400 B; verified (desc and acceptance match).
- BD-498 (ff-bd-498-z3go, WP-15b): folded 2 routed ids; open-b3 removed; 25,237 B; verified (desc and acceptance match).
- BD-499 (ff-bd-499-hfp5, WP-15b): folded 10 routed ids plus cited 10-01, 15a-01, 15b-11, 15b-12, 15b-14, 15b-15; open-b3 removed; 39,859 B; verified (desc and acceptance match).
- BD-543 (ff-bd-543-debo, WP-15b): folded 4 routed ids; open-b3 removed; 23,043 B; verified (desc and acceptance match).
- BD-544 (ff-bd-544-gfn2, WP-15b): folded 3 routed ids plus cited 10-52, 11b-02; open-b3 removed; 22,936 B; verified (desc and acceptance match).
- BD-582 (ff-bd-582-2uw6, WP-15b): folded 3 routed ids plus cited 11b-02, 15a-63, 15b-20; open-b3 removed; 33,949 B; verified (desc and acceptance match).
- BD-804 (ff-bd-804-ks5u, WP-15b): folded 8 routed ids plus cited 15a-11; open-b3 removed; 29,936 B; verified (desc and acceptance match).
- BD-805 (ff-bd-805-8lpg, WP-15b): folded 4 routed ids plus cited 11b-02, 15a-20, 15b-54; open-b3 removed; 36,624 B; verified (desc and acceptance match).

## Flags for the lead

Decisions read where the register leaves a gap (applied, please confirm):

- BD-470: the register puts the wedge bounds on the FS-2 manifests, but the route says to check the DEM RMSE first; a per-basket DEM check was applied. Text was trimmed to fit (39,998 B).
- BD-449: unsorted or duplicate twin_of rows are treated as a 539 malformed row.
- BD-452: the prepare filter (claims whose twin_of is the prepared ask) is a B3 reading.
- BD-495: B3D-WP-15b-10 says "alpha is α₁ = 0.025". The bead keeps the FMT-GATE-1 row alpha null under B3D-WP-08-09 (3) and charges α₁ = 0.025 to the study ledger.
- BD-544: parity_receipt and holdout_receipt are taken to be the required-slot records (pnwc, orwa) of B3D-WP-17-15, as DRAFT_WP-17's coupling note recommends.
- BD-804: B3D-WP-15b-02 runs all three rows in all four worlds. So `risk_m3_world_guard_308` became `risk_m3_world_guard_114` (G-WORLD 114, the B3D-WP-11b-15 read-row pattern), and the e2e `world-308` step became `withdrawn-424`.

Still undecided:

- BD-499: a Pending GATE-CARB-02 keeps M3 open (B3D-WP-15a-70). The register hands "how M3 closes then" to WP-15b, and no WP-15b decision covers it.
- BD-544: B3D-WP-15b-15 item 4 (what "replay frozen fixtures in registered classes" means) is left to the lead.
- BD-489: B3D-WP-15b-54 asks the lead whether a production prescription producer should come from a ratified §26 plan line.
- BD-494: the M4 KILL-DATA-02/03 gap (BD-527 lists neither kill) is flagged in the register, not decided.
- BD-821: whether 532 stays in card explain's refusals list is not settled, and the card verify outcome on a GATEREC digest mismatch has no name.
- BD-823: who sets the char-depth limit (BD-691 or BD-823) is open, and B3D-WP-14-51 names no run budget.
- BD-468: `higher_heating_value` has no basis token, although B3D-WP-14-50 says the name carries the basis.
- BD-364: the source of the FS-1 golden input cannot be reached.
- BD-496: '≥ 2 families by M3' is the owner's roster choice (an Owner action).

Done_when text that needs a lead patch (the acceptance prefix was kept equal to br's):

- BD-543: br's done_when still says "FMT-CORPUS-1 and FMT-LB-1". B3D-WP-15a-02 drops "and FMT-LB-1". The bead text reads it as BD-470's compile.
- BD-805: the description quoted an older done_when than br's acceptance field. It now quotes br's current one (codes 110, 104, 109, 260, 261, 308, 330, 414 and 420, with 418 per held epoch).

Edges and rows outside the routes:

- BD-455 → BD-457 is absent, yet BD-457 creates the shortleaf twin and BD-455 appends its shortleaf SG row to it (the UA-FSIM-5 patch).
- BD-822 and BD-452 still carry `[verb.mcp]` profile `substrate`, which FINAL-01 removes. They were not routed.
- BD-823 and BD-824 had no 14-11 conflict flag to drop. Their "Scope string" lane-proposal flags were kept.
- BD-350, BD-353 and BD-358 keep open-b3: their remaining OPEN-B3 ids have no register entry.
- The lead-confirm notes for BD-384, BD-388 and BD-435 were in the apply reports, not in the beads, so nothing was dropped.

Size:

- BD-499 (39,859 B) and BD-470 (39,998 B) are close to the 40,000 B cap. The BD-499 LEAD lines were written compactly to fit.
- B3D-WP-10-04 replaced BD-499's `xtask milestone close M3` with the §36.1 decision-entry form and the `xtask gate closure --milestone M3` close command. Its tests moved to crates/fforest-verify/tests/, as BD-348's did.
