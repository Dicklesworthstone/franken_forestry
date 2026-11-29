# B3 lane WP-07b report

- **Lane:** WP-07b, the second half of WP-07 (gym). It covers:
  - the M1 gym gate runs (PX-01, FOIL-01, FAM-01, POWER-01, PAIR-01, the BASE-01 harness, SURR-01);
  - the GATE-CAL-01 and GATE-CAL-02 campaign inputs;
  - the M2 re-runs (COST-01, VALUE-01, SEAL-01);
  - the gym bets (BET-GYM-1, -3, -4);
  - bounded promotion (BD-730), the KA freeze (BD-732), the calibration foil and challenges (BD-881, BD-882);
  - the WP-07 exit (BD-269).
- **Beads:** 20: BD-253 through BD-267, BD-269, BD-730, BD-732, BD-881 and BD-882. WP-07a owns BD-230 to BD-252. None of those beads was edited.
- **Plan:** `planning/snapshots/plan_final.md`, sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523.
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-07b/`. It holds:
  - the descriptions (`<plan-id>.md`, as applied) and the original bead JSON (`orig/<br-id>.json`);
  - the scripts `apply.py`, `mk_tsv.py`, `anc.py` and `check_mine.py`;
  - `apply_log.jsonl` and `check.md`.
- **Decision requests:** `planning/beads/br_lanes/B3_DECISIONS_WP-07b.tsv`, 18 rows (B3D-WP-07b-01 to -18).

## How the beads were applied

Every bead got a nine-heading description through `--description-file`. Its Acceptance section holds the br acceptance text (the plan done_when) verbatim, followed by "Added by B3:" items.

`--acceptance-criteria` carries the same text: the done_when, then the Added-by-B3 items. It was passed as a python argument list with no shell interpolation. Every br call used `--no-auto-import --no-auto-flush`.

Labels:
- every bead got `b3`;
- all 20 beads cite at least one OPEN-B3 request, so all 20 also got `open-b3`.

Before applying, each file was checked for:
- the nine headings, in order;
- a size of 1,500–40,000 bytes;
- no "see/per/as in/cf. §N" pointer outside Provenance (one in BD-258 was rewritten);
- the plan sha in Provenance.

After applying, `apply.py` re-read every bead and confirmed:
- the stored description and acceptance are byte-identical to the scratch file and the built acceptance;
- the `b3` label is present.

All 20 verified.

`br dep cycles` returns 0 after the edges. No bead was split, deleted or closed, and no plan edge was removed.

## Beads

"Tests named" counts the named unit, property, metamorphic and gate tests in the Tests section, followed by the e2e script. Log field names are excluded. The OPEN-B3 ids are the requests cited in Considerations:
- bare numbers are B3D-WP-07b-nn;
- others carry their lane prefix.

| br id | plan id | description bytes | tests named | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-253-lpal | BD-253 | 19131 | 10; e2e/gate_gym_px01.sh | → BD-252 | — | 01, 02, 14, 07a-01, 07a-02, 07a-45, 07a-48, 00-12 |
| ff-bd-254-q6h2 | BD-254 | 9383 | 6; e2e/gate_gym_foil01.sh | — | — | 01, 02, 07a-01, 07a-02, 07a-48 |
| ff-bd-255-udnu | BD-255 | 10958 | 7; e2e/gate_gym_fam01.sh | — | — | 01, 03, 04, 07a-02, 06b-01 |
| ff-bd-256-vdzf | BD-256 | 14930 | 11; e2e/gate_gym_power01.sh | → BD-241 | — | 01, 14, 07a-02, 07a-12, 07a-40 |
| ff-bd-257-c0p6 | BD-257 | 7615 | 6; e2e/gate_gym_pair01.sh | — | — | 01, 05, 07a-02 |
| ff-bd-258-ihr7 | BD-258 | 10531 | 9; e2e/base_harness.sh | — | — | 06, 07a-02, 07a-33, 07a-35, 07a-36 |
| ff-bd-259-lv72 | BD-259 | 10694 | 8; e2e/gate_gym_surr01.sh | → BD-244 | — | 01, 07, 06b-01 |
| ff-bd-260-pdou | BD-260 | 10847 | 8; e2e/cal01_campaign.sh | — | — | 08, 07a-64 |
| ff-bd-261-guh4 | BD-261 | 8923 | 7; e2e/cal02_campaign.sh | → BD-237 | — | 09 |
| ff-bd-262-q0p5 | BD-262 | 11857 | 9; e2e/gate_gym_cost01_m2.sh | — | — | 01, 02, 12, 14, 07a-60 |
| ff-bd-263-xcrc | BD-263 | 11585 | 11; e2e/gate_value01.sh | — | — | 01, 13 |
| ff-bd-264-afy9 | BD-264 | 9737 | 8; e2e/gate_seal_m2.sh | — | — | 15, 07a-64, 02b-11 |
| ff-bd-265-2jsb | BD-265 | 8805 | 8; e2e/bet_gym1.sh | — | — | 16, 06b-01 |
| ff-bd-266-gl3a | BD-266 | 11377 | 11; e2e/bet_gym3.sh | — | — | 04, 17, 06b-01 |
| ff-bd-267-ha9q | BD-267 | 10140 | 10; e2e/bet_gym4.sh | → BD-389 | — | 18, 06b-01 |
| ff-bd-269-jyib | BD-269 | 12755 | 11; e2e/jt_m1_gym.sh | — | — | 04, 05b-08, 05b-19, 06b-01 |
| ff-bd-730-uifw | BD-730 | 12398 | 14; e2e/promotion_bounded.sh | — | — | 14, 07a-01, 07a-03, 07a-12, 07a-17 |
| ff-bd-732-90ve | BD-732 | 11500 | 11; e2e/ka_freeze.sh | — | — | 14, 07a-03, 07a-17, 07a-47 |
| ff-bd-881-4buc | BD-881 | 9020 | 9; e2e/cal_foil.sh | — | — | 10 |
| ff-bd-882-z456 | BD-882 | 11524 | 10; e2e/cal_challenges.sh | — | — | 11, 07a-01 |

**Edges added.** There are five, each a `blocks` edge. Each was checked cycle-free first, and `br dep cycles` reports 0 afterwards. Each reason is also stated in the bead's Considerations.

| Edge | Reason |
|---|---|
| BD-253 → BD-252 (ff-bd-252-cmco) | PX-13's defeat is "fails at the sealer boundary in GATE-SEAL-01 with canaries", so the PX-01 record needs BD-252's M1 full-sealer record. |
| BD-256 → BD-241 (ff-bd-241-5xiy) | The gate recomputes "§27.14 costing at H_max", and t_score, t_fixed and d are measured by BD-241. |
| BD-259 → BD-244 (ff-bd-244-xfvn) | The done_when exercises M-FVS-SN's ceilings "by the PX-05 fixture", which BD-244 hashes. |
| BD-261 → BD-237 (ff-bd-237-19v2) | The done_when needs "sealer output", and BD-237 is the sealer process. |
| BD-267 → BD-389 (ff-bd-389-uq4p) | The factorial runs on FS-1 worlds ("3.06 FS-1 physics core-h"), which the WP-11 exit (M2, same milestone) delivers. |

Notes on these edges:
- BD-252, BD-241, BD-244 and BD-237 are WP-07a beads at the same milestone (M1).
- BD-389 is an exit bead at M2, the same milestone as BD-267, so its edge needed no decision request.

**Edges considered and not added:**
- BD-261 → BD-252: the done_when does not say "full sealer". It would not create a cycle if the decider wants it.
- BD-269 → anything new: BD-269 keeps its plan edges only.
- BD-177 → BD-269 would create the cycle BD-269 → BD-259 → BD-189 → BD-177 (B3D-WP-05b-08).
- BD-187 → BD-269 is allowed (M1 before M2, no cycle). It is WP-05b's to add (B3D-WP-05b-19).
- BD-269 has 29 dependents, so the no-dependents rule does not apply. BD-269 is also the WP-07 exit.

## Decision requests (summary)

| id | kind | beads | gap |
|---|---|---|---|
| 01 | unpinned | 253–257, 259, 262–264 | the primary §35.1 ClaimType and the FMT-GATE-1 run scope strings for the WP-07b gates |
| 02 | contradiction | 253, 254, 262 | done_whens require FOIL-1…11 at M1, but §27.13 runs FOIL-7 "from M3, with PX-10" |
| 03 | unpinned | 255 | FAM-01 case construction, MisspecKind draw, per-case design, the "loses to BL-2" rule, the s estimator and KILL-GYM-6 inputs |
| 04 | milestone | 255, 266, 269 | KILL-GYM-FAM is checked at M1, but its "cannot prune" leg is BET-GYM-3 (M2) |
| 05 | unpinned | 257 | PAIR-01 arm pair, world count, seed root, conditions and point-versus-bound comparison |
| 06 | unpinned | 258 | BASE-01 harness fixture world and finite slate |
| 07 | producer | 259 (and BD-156) | no bead builds FVS-SN-Surrogate@digest, the in-box roster or the "M-FIA primary" registration |
| 08 | unpinned | 260 (and BD-293) | the definition of CAL-01's "natural alarm latency" |
| 09 | unpinned | 261 (and BD-294) | CAL-02's arms, counted monitors (Cusum?), targets, "true predictive" width and sharpness averaging |
| 10 | unpinned | 881 | the two-member conjugate Normal KAT fixture and tolerances |
| 11 | unpinned | 882 | "largest-capacity" node and tie order, the Stumpage target definition and the two-mill fixture |
| 12 | unpinned | 262 (and BD-247) | M2 PX fixtures, FS-1 task rows and the BET-GYM-5 design |
| 13 | unpinned | 263 | the eight annualized fs1-value-robust contrasts and their supports (owner, OPEN-THESIS-1) |
| 14 | unpinned | 253, 256, 262, 730, 732 | whether the repro PX-14 laws and indices are the registered PX-14 set |
| 15 | unpinned | 264 | the GATE-SEAL-01 "M2 additions" are undefined |
| 16 | unpinned | 265 | BET-GYM-1's artifact value, LB method, campaign order, live-agent funding and KILL-GYM-4 cap mechanism |
| 17 | unpinned | 266 | BET-GYM-3's K = 4 classes, challenger rule, bins, floor, product/region and span |
| 18 | unpinned | 267 (and BD-417) | BET-GYM-4's five switch arms, the capital policies, primary condition, supports and the exactly-25% verdict |

**Existing requests reused rather than duplicated.**
- WP-07a: B3D-WP-07a-01, -02, -03, -12, -17, -33, -35, -36, -40, -45, -47, -48, -60 and -64. All 14 were confirmed present in `B3_DECISIONS_WP-07a.tsv` at finish.
- Other lanes:
  - B3D-WP-00-12;
  - B3D-WP-02b-11 (who writes gate run rows);
  - B3D-WP-05b-08 and -19;
  - B3D-WP-06b-01 (records for unarmed kills and bets).
- `planning/beads/B3_DECISIONS.md` is empty.

## Handoffs

- **WP-05b:**
  - BD-187 → BD-269 is theirs to add (B3D-WP-05b-19).
  - BD-177 must not depend on BD-269 (cycle; B3D-WP-05b-08). BD-269's description records both points.
- **WP-05 (BD-156):** -07: the contingent FVS-SN surrogate producer, if KILL-GROW-LIFT fires.
- **WP-07a:**
  - BD-262 re-runs POSCTL on FS-1 with BD-247's design. The FS-1 PX/POSCTL task rows are part of -12 (with B3D-WP-07a-60).
  - BD-253/254/255 consume the BD-244 planted corpus (B3D-WP-07a-48).
  - BD-256 and BD-730 rely on B3D-WP-07a-40 (gap g per contrast) and -12 (ValidityWitness fields).
- **WP-08:**
  - BD-293 records GATE-CAL-01 from BD-260's campaign hand-off (-08).
  - BD-294 records GATE-CAL-02 from BD-261's hand-off (-09).
  - BD-292's plan freezes the calibration foil (-10) and challenge fixtures (-11).
- **WP-10:**
  - BD-338 records GATE-GYM-BASE-01 from BD-258's harness hand-off (-06).
  - BD-344 records BET-GYM-2 on the wedge slate, matched to BD-253's record, so no producer request was needed.
- **M2 exit (BD-348):** consumes BD-264's GATE-SEAL-01 M2 record. No M2 receipt counts before it.
- **BD-417 (M3):** reuses BET-GYM-4's factorial, so the switch definitions (-18) should be frozen once.
- **WP-02b:** -01 overlaps B3D-WP-02b-11 (gate run-row ownership); the decider should settle them together.
- **Lead / owner decisions:**
  - -02 (FOIL-7 milestone contradiction);
  - -04 (KILL-GYM-FAM at M1 before BET-GYM-3);
  - -13 (GATE-VALUE-01 contrasts, OPEN-THESIS-1 owner);
  - -16 (OPEN-GYM-7 live-agent funding and a refusal code for the KILL-GYM-4 cap);
  - -01 (ClaimTypes);
  - -14 (PX-14 law set).

## br_check result

`br sync --flush-only --json` exported 639 issues and 2,657 dependencies (`errors: []`).

`python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-07b/check.md` reported `br_check: problems=605 (structure 605); issues=639 tasks=618 plan_beads=618 phase=B3`.

None of those problems is in this lane's beads:
- There are no fidelity or graph problems anywhere, so the following pass for all 20 beads:
  - done_when containment;
  - plan edges;
  - parent epic;
  - dependents;
  - cycles.
- `check.md` lists no row for any of the 20 ids.
- br_check caps its notes at 400, so its structure, fidelity and graph rules were re-run over the 20 ids alone (`check_mine.py`, importing br_check's own `HEADINGS`, `POINTER`, `norm` and `edges`). They returned 0 problems. The rules covered:
  - headings and their order;
  - non-empty acceptance;
  - pointers;
  - size;
  - done_when containment;
  - plan edges;
  - parent epic;
  - dependents.
- The remaining 605 structure problems belong to beads that other B3 lanes have not yet applied.
