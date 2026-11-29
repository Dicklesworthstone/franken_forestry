# B3 lane WP-05a report

Lane WP-05a elaborated 22 beads, BD-150…BD-171 (WP-05). Plan snapshot `planning/snapshots/plan_final.md`, sha256
80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523. Every bead has the nine headings in order, its
acceptance text starts with its br done_when verbatim, and it carries the labels `b3` and `open-b3`. Sources are in
`$BUILD_SSD/tmp/brconv/b3/WP-05a/BD-nnn.md` (with `.acc.txt`). There are 96 decision requests,
B3D-WP-05a-01…99, in `planning/beads/br_lanes/B3_DECISIONS_WP-05a.tsv`. Ids 08 and 59 are unused, and 08 is covered
by the shared B3D-WP-00-13. In the table, "05a-nn" means B3D-WP-05a-nn. "Tests named" counts test identifiers in the
bead's Tests section plus its e2e script.

| br id | plan id | desc bytes | tests named | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-150-3uyg | BD-150 | 30558 | 37 + e2e wp05_state.sh | none | none | 05a-01, 05a-02, 05a-03, 05a-05, 05a-06, 05a-07, 05a-31, 05a-53, 05a-66, 05a-83, 05a-84, B3D-WP-00-28 |
| ff-bd-151-mfnr | BD-151 | 26351 | 25 + e2e wp05_families.sh | none | none | 05a-01, 05a-02, 05a-03, 05a-11, 05a-12, 05a-66, 05a-73, 05a-84 |
| ff-bd-152-41rq | BD-152 | 17769 | 19 + e2e wp05_card_reader.sh | none | none | 05a-02, 05a-10, 05a-13 |
| ff-bd-153-9pip | BD-153 | 26019 | 29 + e2e wp05_fvs_oracle.sh | none | none | 05a-20, 05a-21, 05a-22, 05a-23, 05a-24, 05a-25, 05a-33, B3D-WP-00-31, B3D-WP-03-44 |
| ff-bd-154-bp1x | BD-154 | 27006 | 55 + e2e wp05_mfvssn.sh | none | none | 05a-06, 05a-11, 05a-13, 05a-24, 05a-25, 05a-26, 05a-27, 05a-28, 05a-31, 05a-37 |
| ff-bd-155-crew | BD-155 | 24339 | 33 + e2e wp05_regen.sh | none | none | 05a-06, 05a-07, 05a-10, 05a-21, 05a-27, 05a-28, 05a-29, 05a-30, 05a-31, 05a-32 |
| ff-bd-156-22l2 | BD-156 | 20890 | 15 + e2e wp05_oracle01.sh | none | none | 05a-21, 05a-22, 05a-23, 05a-24, 05a-27, 05a-29, 05a-33, 05a-34, B3D-WP-00-13 |
| ff-bd-157-ggmb | BD-157 | 21341 | 19 + e2e wp05_cost01a.sh | none | none | 05a-07, 05a-13, 05a-35, 05a-36, B3D-WP-00-13 |
| ff-bd-158-w4p8 | BD-158 | 19895 | 19 + e2e wp05_fiaest.sh | none | none | 05a-41, 05a-42, 05a-44, 05a-45, 05a-54, B3D-WP-00-13 |
| ff-bd-159-79nn | BD-159 | 19341 | 27 + e2e wp05_belief.sh | BD-159→BD-062 (WP-02 interface, ledger append); BD-159→BD-446 (WP-14 interface, L-06 MAX_SOBOL_DIM) | none | 05a-02, 05a-03, 05a-04, 05a-12, 05a-14, 05a-15, 05a-18 |
| ff-bd-160-zgd2 | BD-160 | 14733 | 18 + e2e wp05_draws.sh | none | none | 05a-03, 05a-09, 05a-16, 05a-17, 05a-18 |
| ff-bd-161-khwj | BD-161 | 34298 | 20 + e2e wp05_assim.sh | none | none | 05a-03, 05a-04, 05a-60, 05a-61, 05a-62, 05a-63, 05a-64, 05a-65, 05a-66, 05a-67, 05a-68, 05a-69, B3D-WP-04-03, B3D-WP-04-13 |
| ff-bd-162-javn | BD-162 | 16696 | 14 + e2e wp05_sbc.sh | none | none | 05a-61, 05a-62, 05a-63, 05a-64, 05a-68, 05a-70, 05a-71, 05a-72, B3D-WP-00-13 |
| ff-bd-163-rz4d | BD-163 | 32066 | 49 + e2e wp05_contrast.sh | none | none | 05a-32, 05a-80, 05a-83, 05a-86, 05a-87, 05a-88, 05a-89, 05a-90, 05a-91, 05a-92, 05a-93, 05a-94, 05a-95 |
| ff-bd-164-vhxv | BD-164 | 22669 | 24 + e2e wp05_rollforward.sh | none | none | 05a-04, 05a-11, 05a-12, 05a-80, 05a-81, 05a-82, 05a-83, 05a-84, 05a-85, 05a-96, 05a-97, 05a-98, B3D-WP-01a-27 |
| ff-bd-165-bpbk | BD-165 | 16769 | 19 + e2e wp05_gate_roll.sh | none | none | 05a-80, 05a-81, 05a-82, 05a-85, 05a-98, 05a-99, B3D-WP-00-13 |
| ff-bd-166-9kce | BD-166 | 32994 | 35 + e2e wp05_fiapair.sh | none | none | 05a-01, 05a-03, 05a-40, 05a-41, 05a-42, 05a-43, 05a-44, 05a-53, 05a-54, B3D-WP-03-14, B3D-WP-03-35, B3D-WP-03-47, B3D-WP-03-55 |
| ff-bd-167-zk5p | BD-167 | 27543 | 27 + e2e wp05_fit.sh | none | none | 05a-01, 05a-05, 05a-10, 05a-41, 05a-43, 05a-44, 05a-46, 05a-47, 05a-48, 05a-49, 05a-56 |
| ff-bd-168-w70t | BD-168 | 17863 | 7 + e2e wp05_recover01.sh | none | none | 05a-46, 05a-47, 05a-49, B3D-WP-00-13 |
| ff-bd-169-tg1f | BD-169 | 23298 | 23 + e2e wp05_mfia.sh | BD-169→BD-159 (ModelCandidateId) | none | 05a-02, 05a-10, 05a-40, 05a-41, 05a-46, 05a-48, 05a-50, 05a-51, 05a-52, 05a-53, 05a-54, 05a-55, 05a-56, 05a-57, 05a-58 |
| ff-bd-170-vwe6 | BD-170 | 16556 | 17 + e2e wp05_climate.sh | none | none | 05a-28, 05a-37, 05a-38, 05a-39 |
| ff-bd-171-obpi | BD-171 | 29878 | 25 + e2e wp05_cards.sh | BD-171→BD-119 (WP-03 exit; RDA trials, Treesearch source) | none | 05a-02, 05a-03, 05a-10, 05a-11, 05a-13, 05a-68, 05a-73, 05a-74, 05a-75, 05a-76, 05a-77, 05a-78, 05a-79, B3D-WP-04-17 |

Edges added: four in total. All are cross-WP edges to an exit or a named interface bead, or an in-WP edge. `br dep
cycles` reports 0 cycles. No plan edge was removed. These edges were held back for lead decisions:
- BD-166 → BD-150 waits on 05a-01.
- BD-154 → BD-153 and BD-154 → BD-166 wait on 05a-25 and 05a-24.
- BD-161 → BD-171 waits on 05a-68 (M0 → M1 milestone).

## Handoffs

### Lead

- **05a-01** (producer): no bead builds the S0 FIA DTO block (`SpeciesCode`, `StateCode`, `DbhProtocol`,
  `FiaPairCorpus`, …). BD-150, BD-151, BD-166 and BD-167 wait on it. Under (a) the lead adds BD-166 → BD-150. 05a-41
  and 05a-42 (a) add fields to that block.
- **05a-02** (producer): homes for the §14.4 cards-block types. The beads are written to option (a): BD-150
  `TreatmentKind`, BD-151 DTOs, BD-152 reader and non-response cards, BD-171 response semantics.
- **05a-04** (layer): K1 inventory cannot append to the S1 ledger. BD-159 already has the edge to the BD-062 interface
  bead, so the T-layer test option works. BD-161 and BD-164 also cite it.
- **05a-68** (milestone): BD-171 is labelled M1, but BET-REG-1 and OPEN-GROW-1 are M0, and BD-161 and BD-162 (M0) need
  its card rules. Recommended: relabel BD-171 M0, then add BD-161 → BD-171.
- **05a-73** (layer): `RuleId` and `ElicitationRecord` are declared in the K2 regime block, but K1 families (BD-151)
  and the cards module (BD-171) need them. Recommended: `RuleId` in S0 ids.
- **05a-15**: enforcing `r_stand`/`w_world` legality needs a new §14.6 refusal code.
- **05a-38** (contradiction): BD-170's done_when says "clamp", but §14.4 says the temperature response is "zero outside
  the temperature range".
- **05a-23**: ORACLE-01's "over 10 cycles on every fixture" includes snt01 runs 0–2. If snt01 projects fewer cycles,
  the gate fails by construction.
- **B3D-WP-00-13** (shared): the gate beads BD-156, BD-157, BD-158, BD-162, BD-165 and BD-168 cite it for FMT-GATE-1
  row authorship and run scope. Nothing was refiled.

### Other WPs

- **WP-00**:
  - B3D-WP-00-28 decides whether BD-150 or BD-001 creates the `fforest-growth` member skeleton.
  - 05a-22 (FF-ORA-FVS row id; check-allowlist recognition of an Oracle package; cites B3D-WP-00-31 and B3D-WP-03-44)
    touches BD-010.
  - 05a-05: `fit_no_io` as a `check-caps` rule touches BD-013.
- **WP-01**:
  - 05a-03 asks for a concrete type for bare `Qty` in §14.4/§15.4 DTOs.
  - 05a-49 proposes one shared SeedRoot-from-domain-string rule for gate DGPs, extending B3D-WP-01a-16.
  - BD-164 cites B3D-WP-01a-27.
- **WP-02**:
  - 05a-12 (the FMT-BELIEF-1 byte format and the preimages of `SpecHash`, `EvidenceCutId`, `RealizationSetId`,
    `GrowthFamilyId`) depends on B3D-WP-02a-01's general §12 binary rule.
  - Growth kernels register `KernelRow`s under B3D-WP-02a-11.
- **WP-03**:
  - 05a-53: `EcoUnitCode` is declared twice, in §13.4 and §33.4; it needs WP-03/WP-04 agreement.
  - 05a-65 and 05a-79: ingest compile beads for the TreeMap aggregates and the RDA trial tables.
  - 05a-45 (b) would put the EVALIDator capture in the WP-03 mirror.
  - BD-166 cites B3D-WP-03-14, -35, -47 and -55; BD-153 cites B3D-WP-03-44.
- **WP-04**:
  - 05a-66 (b) would extend `StandSite` with a site-index claim.
  - BD-161 cites B3D-WP-04-03 and -13; BD-171 cites B3D-WP-04-17.
- **WP-05b**:
  - BD-172 fills `SkillTest.score` per 05a-14 and re-forms `ModelCandidateId` per 05a-52.
  - BD-173 should cite 05a-40 (`water_mm_y`) and 05a-54 (`T_cut`, `max_invyr`, EVALID publication date).
  - BD-176 consumes `confounds_with`/`separating_measurement` and the 704 check.
  - BD-180 imports `RuleId` and `ElicitationRecord` once 05a-73 decides, rather than defining them.
  - BD-181 implements the K1 `ContrastArm` trait (05a-86 (a)).
  - BD-184 is affected by 05a-91 and 05a-92 (what a valued contrast certifies; the `RegimeContrastRef`/`by_r`
    preimage).
  - BD-186:
    - its verbs wrap BD-161 and BD-171;
    - it closes the 709 provenance check;
    - its `inventory drain` needs the "normalized age-class capacity" (05a-96).
  - BD-780 and BD-781 rewrite the BD-150 layers.toml rows (`fforest-growth::cards` K0, `fforest-growth::inventory` K1,
    edge inventory → growth).
  - BD-846 needs its FIA-pair row id in `measurements.toml` (05a-61) and the holdout-lineage tag (05a-41).
  - BD-885:
    - fills `RegimeContrast.flip_margin`, which BD-163 leaves empty and which exposes re-stepping under any
      `StepOverride`;
    - 05a-27 (the M-FVS-SN mortality split) and 05a-37 (Climate composition, a applied once) change k and a in
      `flip_hooks_owned_axes_only`.
  - BD-886 reuses the COST-01a stem set (05a-36).
  - BD-178 and BD-886 share the reference-host record (05a-35).
- **WP-06**: 05a-69, the M0 scale-ticket operator standing in for M1 bucking and custody. Woodflow refusal 166 also
  reads `confounds_with`.
- **WP-07**:
  - BD-242: 05a-93 defines the detector metrics, thresholds and blocking flags.
  - BD-235: uses `law_changed`; 05a-62 and 05a-63 define the `ObsLawSpec` digests and stress rows.
- **WP-08**: BD-271 gets the FVS fixture layout and the digest rule the testpit verifier reads (05a-21). The ORACLE-01
  and COST-01a harnesses are recommended for `fforest-verify::testpit` (05a-33, 05a-36).
- **WP-14**: 05a-09 asks whether BD-454 (the FMT-ASK-1 owner, not an interface bead) or BD-160 writes the UA-FSIM-13
  row.
- **WP-15**: BD-488 maps `DepletionEpoch` into the K1 harvest-booking input of 05a-82. No edge is needed, because BD-488
  already reaches BD-164.

## br_check

`br sync --flush-only --json` succeeded: 639 issues and 2,640 dependencies exported, errors []. Then:

`python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-05a/check.md`

It reports `problems=767 (structure 767); issues=639 tasks=618 plan_beads=618`. None of the 767 rows names a WP-05a
plan id or br id (filtered on BD-150…BD-171 and their 22 br ids: 0 rows). All the problems belong to other lanes'
unelaborated beads.
