# B3 lane WP-11a (BD-350…BD-373)

Lane WP-11a elaborated the 24 WP-11 beads BD-350…BD-373 (schedule BD-350…BD-366, absence BD-367, obligations BD-368, the WP-11a sub-exit BD-369, and the mill beads BD-370…BD-373) per planning/beads/br_lanes/MO_B3_LANE.md. Every bead got the nine-heading description, its plan done_when kept verbatim as the acceptance prefix with `Added by B3:` bullets, label `b3` (and `open-b3` where an `OPEN-B3` line exists). No splits. Decision requests: 69 rows in planning/beads/br_lanes/B3_DECISIONS_WP-11a.tsv.

## Beads

| br id | plan id | description bytes | tests named (e2e) | edges added | splits | OPEN-B3 | verified |
|---|---|---|---|---|---|---|---|
| ff-bd-350-3wvw | BD-350 | 32586 | 34 (e2e/schedule_types.sh) | - | - | B3D-WP-04-31, B3D-WP-04-34, B3D-WP-05b-12, B3D-WP-06a-26, B3D-WP-06a-45, B3D-WP-11a-01, B3D-WP-11a-02, B3D-WP-11a-03, B3D-WP-11a-04, B3D-WP-11a-05, B3D-WP-11a-06, B3D-WP-11a-07, B3D-WP-11a-10, B3D-WP-11a-16, B3D-WP-11a-17, B3D-WP-11a-24 | ? |
| ff-bd-351-jlwd | BD-351 | 23870 | 31 (e2e/schedule_check.sh, e2e/schedule_verbs.sh) | - | - | B3D-WP-04-13, B3D-WP-04-39, B3D-WP-04-84, B3D-WP-07a-33, B3D-WP-11a-01, B3D-WP-11a-02, B3D-WP-11a-10, B3D-WP-11a-11, B3D-WP-11a-12, B3D-WP-11a-13, B3D-WP-11a-15, B3D-WP-11a-76 | ? |
| ff-bd-352-vgso | BD-352 | 18656 | 18 (e2e/schedule_model_i.sh) | - | - | B3D-WP-04-39, B3D-WP-05b-12, B3D-WP-11a-02, B3D-WP-11a-10, B3D-WP-11a-11, B3D-WP-11a-12, B3D-WP-11a-14 | ? |
| ff-bd-353-l3j1 | BD-353 | 16458 | 17 (e2e/schedule_enumerate.sh) | - | - | B3D-WP-04-84, B3D-WP-11a-07, B3D-WP-11a-14, B3D-WP-11a-15, B3D-WP-11a-18, B3D-WP-11a-19, B3D-WP-11a-20, B3D-WP-11a-75, B3D-WP-11a-76 | ? |
| ff-bd-354-7q4o | BD-354 | 20544 | 18 (e2e/schedule_separable.sh) | - | - | B3D-WP-06a-10, B3D-WP-11a-07, B3D-WP-11a-09, B3D-WP-11a-15, B3D-WP-11a-21, B3D-WP-11a-22 | ? |
| ff-bd-355-ezto | BD-355 | 17936 | 17 (e2e/schedule_bound.sh) | - | - | B3D-WP-11a-14, B3D-WP-11a-17, B3D-WP-11a-18, B3D-WP-11a-23, B3D-WP-11a-73 | ? |
| ff-bd-356-bxg9 | BD-356 | 22236 | 27 (e2e/schedule_milp_caps.sh) | - | - | B3D-WP-11a-14, B3D-WP-11a-17, B3D-WP-11a-70, B3D-WP-11a-71, B3D-WP-11a-72, B3D-WP-11a-73, B3D-WP-11a-80 | ? |
| ff-bd-357-qahf | BD-357 | 16492 | 21 (e2e/schedule_tiles.sh) | BD-357->BD-356 | - | B3D-WP-11a-14, B3D-WP-11a-18, B3D-WP-11a-19, B3D-WP-11a-20, B3D-WP-11a-23, B3D-WP-11a-70, B3D-WP-11a-74, B3D-WP-11a-75 | ? |
| ff-bd-358-ncx6 | BD-358 | 17156 | 18 (e2e/schedule_certificate.sh, e2e/schedule_verbs.sh) | - | - | B3D-WP-04-31, B3D-WP-06b-05, B3D-WP-07a-33, B3D-WP-11a-01, B3D-WP-11a-08, B3D-WP-11a-15, B3D-WP-11a-16, B3D-WP-11a-22, B3D-WP-11a-23, B3D-WP-11a-24 | ? |
| ff-bd-359-al6z | BD-359 | 17263 | 17 (e2e/schedule_strategic.sh) | - | - | B3D-WP-11a-07, B3D-WP-11a-13, B3D-WP-11a-25, B3D-WP-11a-26 | ? |
| ff-bd-360-f7dx | BD-360 | 18504 | 17 (e2e/gate_sched_check_01.sh) | BD-360->BD-358 | - | B3D-WP-04-84, B3D-WP-06a-36, B3D-WP-11a-03, B3D-WP-11a-09, B3D-WP-11a-16, B3D-WP-11a-20, B3D-WP-11a-73, B3D-WP-11a-75, B3D-WP-11a-76, B3D-WP-11a-86 | ? |
| ff-bd-361-gc51 | BD-361 | 10121 | 7 (e2e/bet_sched_1.sh) | BD-361->BD-364 | - | B3D-WP-04-10, B3D-WP-06b-01, B3D-WP-11a-77 | ? |
| ff-bd-362-k062 | BD-362 | 13208 | 13 (e2e/d11_probe.sh) | - | - | B3D-WP-11a-14, B3D-WP-11a-70, B3D-WP-11a-71, B3D-WP-11a-72, B3D-WP-11a-78, B3D-WP-11a-80, B3D-WP-11a-86 | ? |
| ff-bd-363-4q6b | BD-363 | 14095 | 16 (e2e/gate_sched_solve_01.sh) | - | - | B3D-WP-06b-01, B3D-WP-11a-14, B3D-WP-11a-70, B3D-WP-11a-71, B3D-WP-11a-72, B3D-WP-11a-78, B3D-WP-11a-79, B3D-WP-11a-80, B3D-WP-11a-86 | ? |
| ff-bd-364-1mx3 | BD-364 | 16801 | 22 (e2e/schedule_verbs.sh) | BD-364->BD-356 | - | B3D-WP-11a-01, B3D-WP-11a-02, B3D-WP-11a-04, B3D-WP-11a-81, B3D-WP-11a-85 | ? |
| ff-bd-365-93zb | BD-365 | 13262 | 13 (e2e/schedule_crate_move.sh) | BD-365->BD-362 | - | B3D-WP-00-03, B3D-WP-06a-26, B3D-WP-11a-01, B3D-WP-11a-05, B3D-WP-11a-82, B3D-WP-11a-83 | ? |
| ff-bd-366-apsj | BD-366 | 13035 | 11 (e2e/schedule_fs1.sh) | BD-366->BD-363, BD-366->BD-364 | - | B3D-WP-04-10, B3D-WP-04-60, B3D-WP-11a-04, B3D-WP-11a-23, B3D-WP-11a-71, B3D-WP-11a-74, B3D-WP-11a-84 | ? |
| ff-bd-367-batz | BD-367 | 24971 | 39 (e2e/risk_absence_m2.sh) | - | - | B3D-WP-11a-53, B3D-WP-11a-54, B3D-WP-11a-55, B3D-WP-11a-56 | NO |
| ff-bd-368-e7im | BD-368 | 25048 | 53 (e2e/obligations_automaton_m2.sh) | - | - | B3D-WP-11a-57, B3D-WP-11a-58, B3D-WP-11a-59, B3D-WP-11a-61, B3D-WP-11a-65 | ? |
| ff-bd-369-2zjn | BD-369 | 12157 | 8 (e2e/wp11a_subexit.sh) | - | - | B3D-WP-06b-01, B3D-WP-11a-79, B3D-WP-11a-80, B3D-WP-11a-85, B3D-WP-11a-86 | ? |
| ff-bd-370-hou9 | BD-370 | 31438 | 32 (e2e/mill_types_m2.sh) | - | - | B3D-WP-00-07, B3D-WP-00-08, B3D-WP-06a-09, B3D-WP-06a-29, B3D-WP-11a-40, B3D-WP-11a-41, B3D-WP-11a-43, B3D-WP-11a-60, B3D-WP-11a-62, B3D-WP-11a-63, B3D-WP-11a-82 | ? |
| ff-bd-371-aopl | BD-371 | 22032 | 28 (e2e/mill_card_m2.sh) | - | - | B3D-WP-11a-42, B3D-WP-11a-43, B3D-WP-11a-44, B3D-WP-11a-45, B3D-WP-11a-60, B3D-WP-11a-62, B3D-WP-11a-63, B3D-WP-11a-64 | ? |
| ff-bd-372-f9i1 | BD-372 | 21175 | 32 (e2e/mill_curve_option_m2.sh) | - | - | B3D-WP-11a-45, B3D-WP-11a-46, B3D-WP-11a-47, B3D-WP-11a-48, B3D-WP-11a-62, B3D-WP-11a-64 | ? |
| ff-bd-373-3s1t | BD-373 | 20004 | 31 (e2e/mill_balance_m2.sh) | - | - | B3D-WP-11a-45, B3D-WP-11a-49, B3D-WP-11a-50, B3D-WP-11a-51, B3D-WP-11a-52, B3D-WP-11a-62, B3D-WP-11a-64 | ? |

## Edges added

- BD-357 -> BD-356: BD-357's "cap 250, after kill ≤50" tiles are "enumerated or fsci tiles" solved through BD-356's `MilpCapPolicy`-capped adapter (ADR-SCHED-03, §16.8 tile rule). If the lead declines the edge, this bead ships only enumerated and `RationalDualCheck` tiles, and fsci tiles wait for BD-362.
- BD-360 -> BD-358: The done_when requires exposing `(RowId, BoundSide, Money)` duals, which §16.4 carries in `PlanCertificate.shadow`, built by BD-358.
- BD-361 -> BD-364: The done_when runs `fforest schedule check`, whose handler and envelope BD-364 implements. BD-845 registers only the row.
- BD-364 -> BD-356: `schedule propose --time-cap 120s --mem-cap 2GiB` runs under the S1 job caps and `MilpCapPolicy` that BD-356 builds (ADR-SCHED-03).
- BD-365 -> BD-362: §40.4 opens M2 wave 1 with "schedule (after the D-11 fsci probe)", and BD-365 is the schedule unlock.
- BD-366 -> BD-363: FS-1's tile cap (250, or 50 after KILL-SCHED-SOLVE) and `MilpCapPolicy` bind the latest same-pin SOLVE-01 disposition (ADR-SCHED-03), which BD-363 records.
- BD-366 -> BD-364: `e2e/schedule_fs1.sh` runs `schedule propose`, `check`, `certify` and `explain`, whose handlers BD-364 implements. BD-845: "Every kernel or e2e bead that runs a schedule verb descends from this bead".

## Decision requests by kind

- contradiction: 8 (B3D-WP-11a-02, B3D-WP-11a-16, B3D-WP-11a-17, B3D-WP-11a-24, B3D-WP-11a-56, B3D-WP-11a-63, B3D-WP-11a-79, B3D-WP-11a-81)
- layer: 2 (B3D-WP-11a-57, B3D-WP-11a-83)
- producer: 8 (B3D-WP-11a-03, B3D-WP-11a-20, B3D-WP-11a-41, B3D-WP-11a-50, B3D-WP-11a-62, B3D-WP-11a-76, B3D-WP-11a-84, B3D-WP-11a-85)
- unowned: 3 (B3D-WP-11a-10, B3D-WP-11a-44, B3D-WP-11a-65)
- unpinned: 48 (B3D-WP-11a-01, B3D-WP-11a-04, B3D-WP-11a-05, B3D-WP-11a-06, B3D-WP-11a-07, B3D-WP-11a-08, B3D-WP-11a-09, B3D-WP-11a-11, B3D-WP-11a-12, B3D-WP-11a-13, B3D-WP-11a-14, B3D-WP-11a-15, B3D-WP-11a-18, B3D-WP-11a-19, B3D-WP-11a-21, B3D-WP-11a-22, B3D-WP-11a-23, B3D-WP-11a-25, B3D-WP-11a-26, B3D-WP-11a-40, B3D-WP-11a-42, B3D-WP-11a-43, B3D-WP-11a-45, B3D-WP-11a-46, B3D-WP-11a-47, B3D-WP-11a-48, B3D-WP-11a-49, B3D-WP-11a-51, B3D-WP-11a-52, B3D-WP-11a-53, B3D-WP-11a-54, B3D-WP-11a-55, B3D-WP-11a-58, B3D-WP-11a-59, B3D-WP-11a-60, B3D-WP-11a-61, B3D-WP-11a-64, B3D-WP-11a-70, B3D-WP-11a-71, B3D-WP-11a-72, B3D-WP-11a-73, B3D-WP-11a-74, B3D-WP-11a-75, B3D-WP-11a-77, B3D-WP-11a-78, B3D-WP-11a-80, B3D-WP-11a-82, B3D-WP-11a-86)

## Handoffs

- WP-06 (BD-211, quota_adapter): B3D-WP-11a-03 recommends BD-350 build one form-agnostic K3 quota_adapter at fforest-market::regime::rows::quota_adapter (moved by BD-365); BD-211 should exercise it for Negotiated/LongTermSupply (and per B3D-WP-06a-45 (a) every committed form) rather than build a second adapter. 'Committed' ContractStates are also asked there.
- WP-06 (BD-197, woodflow check): the M2 separability label comes from BD-354's SeparabilityCertificate (G-SEP-1 moved from M1); what plan object `woodflow check --plan` reads stays B3D-WP-06a-10.
- WP-06 (BD-220, BD-222, BD-224): PlanCertificate supersession (151) is emitted by BD-358 with `supersedes`; §26 propagates 192. For GATE-DEC-03's PlanCertificate fields, BD-358 names the five §16.4 Persisted inputs (Landbase, evidence cut, rule edition, quote snapshot, reservation snapshot) as the natural set (B3D-WP-06b-05).
- WP-05 (BD-180, BD-181): BD-350 builds ExecutableBaseline and AnalyticalComparator exactly as §16.4 writes them; if B3D-WP-05b-12 (a) is accepted, BD-181 defines them unchanged in regime::slate at M1 and BD-350 adopts them (BD-350 reaches BD-181 through BD-189).
- WP-07 (BD-238 BL-6, BD-230 FMT-POLICY-1): B3D-WP-07a-33 (BL-6's M1 certificate superseded by PlanCertificate at M2) is cited by BD-351/BD-358. B3D-WP-11a-15 asks how a schedule's per-unit selection is tied to a FMT-POLICY-1 PolicyDigest without a K3->K4 import, and B3D-WP-11a-13 asks for per-draw delivered observations with F-8/F-9 access classes; both need WP-07's owner.
- WP-04 (LandbaseView, editions, operability, fixtures): BD-351/BD-352 read adjacency, face_incidence, openings, external_openings, unit_terrain and an atoms-by-footprint resolver through LandbaseView (B3D-WP-04-13 (a) method set covers them); the edition shape (gap band, corner contact, counted kinds) is B3D-WP-04-39, and B3D-WP-11a-11 adds the green-up window boundary to the same edition record; operability formation is B3D-WP-04-34; the 20 GATE-LB-04 opening fixtures (B3D-WP-04-84) are reused by BD-351, BD-353 and CHECK-01 (BD-360); INV-LB-9 LandbaseId in PlanCertificate is B3D-WP-04-31 (BD-358 carries `landbase`).
- WP-01 (BD-050, BD-654): B3D-WP-11a-26 asks whether INV-SCHED-6's one-index join reuses FFOREST-REF-244 EnsembleSpaceMismatch (LEAD DECISION B3D-WP-01b-07). BD-359 attaches FMT-ROBUST-1 DecisionRobustness digests built by BD-654 (LEAD DECISION B3D-WP-01b-20).
- WP-00 (BD-006 refusal rows): B3D-WP-11a-06 recommends a new schedule code in 158-159 for malformed ScheduleProblems; it interacts with B3D-WP-00-09 (ownership of 157-159).
- Lead: B3D-WP-11a-16 (shadow draw/time), -17 (RationalDualCheck 'tests only' comment), -22 (BoundMethod for separable plans), -23 (proof digests and gap), -24 (PlanCertificate tier) and -02 (bare Qty/Interval) each recommend or allow a §16.4 plan edit; BD-350's FMT-PLANCERT-1 goldens follow whatever is decided, so decide them together before BD-350 starts.
- BD-580 owner (WP-11b, §21.8 risk verb rows): the `risk absence show` and `risk vintage show` rows list refusals 122, 402, 403 and 491, which only BD-367's survey, guard and render functions raise, but BD-580 does not reach BD-367. Recommended edge BD-580 -> BD-367 (checked: no cycle, both M2, not already reachable), with that reason in BD-580's Considerations. WP-11a did not add it because BD-580 is not a WP-11a bead.
- Internal (WP-11a): BD-370 cites B3D-WP-11a-82 for the undefined `cargo xtask scope` rather than filing a duplicate; BD-370 is in -82's beads column.
- WP-06b (BD-222): build TriggerPredicate::OutletLost / TriggerAction::DeferThinning as a mapping from BD-373's OutletLossEffect and OutletStability (B3D-WP-11a-50). An edge BD-373 -> BD-222 would cycle.
- BD-385 (GATE-RISK-ABS-01 run): the correlated lawful controls refuse 122 in production unless the generator supplies each group's JointLawRow in its frozen scope (B3D-WP-11a-56).
- BD-803 (obligations verb rows): `obligations transition --to --act` wires the real VerifiedHumanAct minting path and the determination scope and role table of B3D-WP-11a-58. BD-368 only checks a supplied VerifiedHumanAct.
- WP-12 (BD-396, BD-397): BD-368 freezes the epoch projection as a sorted, unique Vec<(UnitId, u64)> with golden before/after digests (B3D-WP-11a-59) and provides moved_units() for the disturbance-first 331 check. BD-396/397 should read it through the S0 notice and CELL-OBL records, with no edge to BD-368 (BD-801 independence).
- Lead: no bead or crate is named as the S1 CELL-OBL appender (B3D-WP-11a-57). The VerifiedHumanAct minting owner is still unrouted (B3D-WP-01a-49, B3D-WP-08-59), and BD-368's human transitions depend on it.
- WP-01 (BD-700 owner): if B3D-WP-11a-65 (a) is accepted, BD-700 adds the S0 PlanLineStaleNotice DTO and P-8 codec to fforest-core::data_contract.
- BD-375 and BD-376 owners (GATE-MILL-01, GATE-MILL-03): the fixture values (B3D-WP-11a-42), reactive mass sheet (-52) and option-card encoding (-48) must be ratified before the gates freeze fixture digests. BD-372 produces all four leverage rows (B3-added treating, OSB and pulp tests), and BD-373 produces the 106/172/173 paths the plants exercise.
- BD-374 owner (WP-11b, kiln): BD-371's sawmill fixture carries the kiln stage at 205 MMBF practical. If B3D-WP-11a-63 (a) is accepted, StageOp gains variants, but Kiln is unchanged.
- BD-583 / WP-06b (kpis.toml): B3D-WP-11a-44 proposes that BD-371 registers the five mill KPI rows under BD-583's FMT-KPI-1 schema. Relates to B3D-WP-06b-11.
- WP-09 (verb rows): B3D-WP-11a-45 proposes a `fforest mill card list` row for id_discovery of --card/--chain/--mill. Relates to B3D-WP-09-02 and B3D-WP-09-05.
- WP-09/WP-11b (BD-845, BD-810): B3D-WP-11a-81 - `schedule yield` takes '§29 async job flags' in §16.7 but is missing from §29.7's async_job list; recommended (a): register it async_job.
- WP-04 (BD-145): BD-360 (and BD-353 if B3D-WP-11a-20 (a) is accepted) reuse GATE-LB-04's 20 FS-01 opening fixtures; B3D-WP-11a-76 recommends naming BD-145 an interface bead with edges from BD-360/BD-353. Fixture home per B3D-WP-04-84 (a): ingest/fforest-geo/tests/fixtures/gate_lb_04/.
- WP-04 (BD-139): BD-366 needs BD-139's FS-1 basket Landbase; B3D-WP-11a-84 recommends naming BD-139 an interface bead and adding BD-366 -> BD-139. Basket definition stays B3D-WP-04-60; TX/LA edition stays B3D-WP-04-10.
- WP-06 (BD-210): B3D-WP-11a-83 recommends BD-365 add the one `[[module]] fforest-schedule -> K3` row (BD-780 precedent) while reusing BD-210's edge rows unchanged; B3D-WP-11a-82 asks one ruling on 'xtask scope' for BD-210, BD-365 and BD-370.
- WP-06 (BD-204): BD-360's record cites GATE-WOOD-01's fixture index for B4-CHECK families 3-5 as inputs only (no re-run), per the WP-06a handoff and B3D-WP-06a-36.
- WP-00 (BD-007): B3D-WP-11a-79 - GATE-SCHED-SOLVE-01 needs one primary ClaimType for the FMT-GATE-1 row BD-007 seeds (recommended Performance).
- WP-02 (BD-089 fforest-runtime): B3D-WP-11a-71 - S1 solve-job wrapper measuring wall and peak and failing closed at 2 GiB (recommended: child process with rusage, as decided in B3D-WP-02b-18).
- WP-08 (BD-271/BD-299 testpit): BD-356 adds the HiGHS 1.12.0 MPS harness under FMT-ORACLE-1; B3D-WP-11a-72 asks for the executable discovery, options.txt and agreement predicate.
- Internal (WP-11a): BD-356, BD-357, BD-360, BD-362, BD-363, BD-364, BD-365 and BD-366 cite the shared requests rather than re-filing: -01 (BD-364, BD-365), -02 (BD-364), -03 (BD-360, BD-365), -04 (BD-364, BD-366), -05 (BD-356, BD-365), -09 (BD-360), -14 (BD-356, BD-357, BD-362, BD-363), -16 (BD-360), -17 (BD-356), -18 (BD-357), -19 (BD-357), -20 (BD-357, BD-360), -23 (BD-357, BD-366). B3D-WP-11a-73 lists BD-355 and B3D-WP-11a-76 lists BD-351 and BD-353. B3D-WP-11a-73 (settlement tick) also affects BD-355's rounding. B3D-WP-11a-83 (3) interacts with B3D-WP-11a-01's checker-digest recommendation.
- Internal (WP-11a): B3D-WP-11a-82 also covers BD-370's 'cargo xtask scope' phrase; recommended (a): check-allowlist, check-layers, check-caps and check-contracts plus `fforest substrate scope status --json`.
- Internal (WP-11a): BD-369 lists the BD-350..BD-359 e2e scripts by name (schedule_types, schedule_check, schedule_model_i, schedule_enumerate, schedule_separable, schedule_bound, schedule_certificate, schedule_strategic). Any later rename of those scripts must be mirrored in BD-369.
- Lead: B3D-WP-11a-86 (KillAssessment content for KILL-SCHED-CHECK/SOLVE) and B3D-WP-11a-80 (D-11 probe as a SOLVE-01 run slot and the HEAD lab build) set record forms BD-360, BD-362, BD-363 and BD-369 must all follow.
- Lead: a WP-11a sub-agent wrote one helper script outside the lane scratch dir by mistake: $BUILD_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-forestry/ae920e0c-a1bd-4244-810f-cfc1cef45ed7/scratchpad/patch1.py. It was not deleted (RULE 1); it edited only WP-11a drafts. Delete it or keep it, as the owner chooses.

## br_check

`br_check: problems=424 (structure 424); issues=639 tasks=618 plan_beads=618 phase=B3 — 0 on WP-11a beads (all 424 are other lanes' unelaborated skeletons); br dep cycles: 0`

Full output: $BUILD_SSD/tmp/brconv/b3/WP-11a/check.md (only WP-11a beads are this lane's to fix).
