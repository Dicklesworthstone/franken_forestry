# B3 apply pass, lane WP-05a

Lane WP-05a folded every lead decision that touches its 22 beads, BD-150 to BD-171. The register is
`planning/beads/B3_DECISIONS.md`.

## Summary

- **Route rows:** all 211 rows from `python3 -I planning/tools/b3_route.py --lane WP-05a` are applied. The
  first run gave 204 rows. The register then gained the WP-04 and WP-08 batches mid-pass (about 11:52), so the
  router was re-run and gave 211. The 7 new rows are on BD-153 (B3D-WP-08-13,
  -14), BD-154 (B3D-WP-04-03, -33), BD-159 (B3D-WP-04-31), BD-161 (B3D-WP-04-13) and BD-166 (B3D-WP-08-77).
- **Cited requests:** every `OPEN-B3` id the beads cited now has a register entry and is folded. That includes
  B3D-WP-04-03 and -13 (BD-161) and B3D-WP-04-17 (BD-171), all of which were decided during the pass.
- **OPEN-B3 and labels:** no `OPEN-B3` line is left in any bead. `open-b3` is off all 22 beads and `b3` is on all
  22.
- **Final checks:**
  - `tools/verify.py` re-reads each bead from br. For all 22 it confirms:
    - the description is byte-equal to the work file;
    - the acceptance prefix equals the pre-pass done_when and appears in the description;
    - every cited or routed decided id has a `LEAD DECISION` line;
    - the size is 1,500 to 40,000 bytes.
  - `br sync --flush-only --json` ran without errors: 639 issues exported, 9 dirty cleared.
  - `br_check --phase B3` wrote `$BUILD_SSD/tmp/brconv/b3/WP-05a/check_apply.md`. It reports
    `problems=358` for the whole workspace (fidelity 47, structure 311). None of those rows names BD-150 to BD-171
    or their br ids.
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-05a/apply/`:
  - `now/` holds the pre-pass br text and `work/` the applied descriptions;
  - `route.txt` is the first router run and `route_now.txt` the current one;
  - `packets/` holds the per-bead register packets;
  - `tools/apply.py` checks and applies, `tools/verify.py` verifies, and `tools/ed*.py` are the edit scripts;
  - `verify.json` is the verification log.
- **Workers:** one sub-agent applied BD-162 to BD-171. The lead agent applied BD-150 to BD-161, and also folded the
  later route rows for BD-166.
- `b3_route.py --done` was not run.

## Method (every bead)

- Pinned specifics gained a `LEAD DECISION <req_id>: …` line with the decided content for:
  - every request the bead cited, in an `OPEN-B3` line or in text;
  - every route row.
- Each cited `OPEN-B3` line was removed. Text that called a value open or undecided now states the decided value.
- Scope, Interfaces, Tests and the "Added by B3" acceptance items were updated to match. Every decided refusal code
  has a named test, and every decided hook or trait has its signature and implementer.
- The acceptance prefix was kept equal to br's current done_when.
- Each bead was applied with `br update <id> --description-file … --acceptance-criteria … --add-label b3
  --remove-label open-b3 --no-auto-import --no-auto-flush --json`.
- No dependency was added. Every edge the decisions name was already in br, including:
  - BD-159 → BD-149 (B3D-WP-04-31);
  - BD-161 → BD-171 (B3D-WP-05a-68);
  - BD-153 → BD-166 and BD-154 → BD-166 (B3D-WP-05a-24);
  - BD-154 → BD-153 (B3D-WP-05a-25).

## Per bead

Columns:

- **Cited OPEN-B3:** the ids the pre-pass bead named in `OPEN-B3` lines.
- **LEAD DECISION lines:** every id folded into Pinned specifics. Ids are shown without the `B3D-` prefix, and
  `05a-06, -11` means B3D-WP-05a-06 and B3D-WP-05a-11.
- **Route rows:** applied over total.

| Bead | br id | Cited OPEN-B3 | LEAD DECISION lines (folded) | Route rows | OPEN-B3 left | Labels | Bytes |
|---|---|---|---|---|---|---|---|
| BD-150 | ff-bd-150-3uyg | 05a-01, -02, -03, -05, -06, -07, -31, -53, -66, -83, -84; 00-28 | 05a-01, -02, -03, -05, -06, -07, -31, -53, -66, -83, -84; 00-28; 04-03 | 11/11 | none | b3 m0 wp-05; open-b3 off | 39,813 |
| BD-151 | ff-bd-151-mfnr | 05a-01, -02, -03, -11, -12, -66, -73, -84 | 05a-01, -02, -03, -11, -12, -13, -37, -66, -73, -84 | 9/9 | none | b3 m0 wp-05; open-b3 off | 38,770 |
| BD-152 | ff-bd-152-41rq | 05a-02, -10, -13 | 05a-02, -10, -13, -30, -31, -66 | 6/6 | none | b3 m0 wp-05; open-b3 off | 26,750 |
| BD-153 | ff-bd-153-9pip | 05a-20, -21, -22, -23, -24, -33; 00-31; 03-44 | 05a-20, -21, -22, -23, -24, -25, -33; 00-31; 03-44; 04-03; 08-13, -14 | 9/9 (incl. new 08-13, -14) | none | b3 m0 wp-05; open-b3 off | 39,499 |
| BD-154 | ff-bd-154-bp1x | 05a-06, -11, -13, -24, -25, -26, -27, -28, -31, -37 | 05a-06, -11, -13, -17, -24, -25, -26, -27, -28, -31, -33, -37; 04-03, -33 | 11/11 (incl. new 04-03, -33) | none | b3 m0 wp-05; open-b3 off | 39,950 |
| BD-155 | ff-bd-155-crew | 05a-06, -07, -10, -21, -27, -28, -29, -30, -31, -32 | 05a-06, -07, -10, -21, -27, -28, -29, -30, -31, -32; 03-44 | 11/11 | none | b3 m0 wp-05; open-b3 off | 35,232 |
| BD-156 | ff-bd-156-22l2 | 05a-21, -22, -23, -24, -27, -29, -33, -34; 00-13 | 05a-21, -22, -23, -24, -27, -29, -33, -34; 00-13 | 7/7 | none | b3 gate m0 wp-05; open-b3 off | 26,659 |
| BD-157 | ff-bd-157-ggmb | 05a-07, -13, -35, -36; 00-13 | 05a-07, -13, -35, -36; 00-13 | 3/3 | none | b3 gate m0 wp-05; open-b3 off | 26,946 |
| BD-158 | ff-bd-158-w4p8 | 05a-41, -42, -44, -45, -54; 00-13 | 05a-41, -42, -44, -45, -54; 00-13 | 4/4 | none | b3 gate m1 wp-05; open-b3 off | 26,256 |
| BD-159 | ff-bd-159-79nn | 05a-02, -03, -04, -12, -14, -15, -18 | 05a-02, -03, -04, -12, -14, -15, -18; 04-31 | 9/9 (incl. new 04-31) | none | b3 m0 wp-05; open-b3 off | 27,591 |
| BD-160 | ff-bd-160-zgd2 | 05a-03, -09, -16, -17, -18 | 05a-03, -09, -12, -15, -16, -17, -18, -66; LEAD-10 | 9/9 | none | b3 m0 wp-05; open-b3 off | 22,425 |
| BD-161 | ff-bd-161-khwj | 05a-03, -04, -60, -61, -62, -63, -64, -65, -66, -67, -68, -69; 04-03, -13 | 05a-03, -04, -60, -61, -62, -63, -64, -65, -66, -67, -68, -69; 04-03, -13 | 13/13 (incl. new 04-13) | none | b3 m0 wp-05; open-b3 off | 39,807 |
| BD-162 | ff-bd-162-javn | 05a-61, -62, -63, -68, -70, -71, -72; 00-13 | 05a-61, -62, -63, -64, -68, -70, -71, -72; 00-13 | 8/8 | none | b3 gate m0 wp-05; open-b3 off | 28,304 |
| BD-163 | ff-bd-163-rz4d | 05a-32, -80, -83, -86, -87, -88, -89, -90, -91, -92, -93, -94, -95 | 05a-17, -18, -32, -72, -80, -83, -86, -87, -88, -89, -90, -91, -92, -93, -94, -95; LEAD-10, -10b | 18/18 | none | b3 m1 wp-05; open-b3 off | 39,851 |
| BD-164 | ff-bd-164-vhxv | 05a-04, -11, -80, -81, -82, -83, -84, -85, -96, -97, -98; 01a-27 | 05a-04, -11, -12, -31, -80, -81, -82, -83, -84, -85, -96, -97, -98; 01a-27 | 13/13 | none | b3 m1 wp-05; open-b3 off | 31,237 |
| BD-165 | ff-bd-165-bpbk | 05a-80, -81, -82, -85, -98, -99; 00-13 | 05a-80, -81, -82, -85, -98, -99; 00-13 | 6/6 | none | b3 gate m1 wp-05; open-b3 off | 20,811 |
| BD-166 | ff-bd-166-9kce | 05a-01, -03, -40, -41, -42, -43, -44, -53, -54; 03-14, -35, -47, -55 | 05a-01, -03, -40, -41, -42, -43, -44, -53, -54; LEAD-10; 03-14, -35, -47, -55; 04-03; 05b-02, -11; 08-77 | 12/12 (incl. new 08-77) | none | b3 m0 wp-05; open-b3 off | 39,971 |
| BD-167 | ff-bd-167-zk5p | 05a-01, -05, -41, -43, -44, -46, -47, -48, -49, -56 | 05a-01, -03, -05, -10, -41, -42, -43, -44, -46, -47, -48, -49, -56, -58 | 13/13 | none | b3 m0 wp-05; open-b3 off | 37,272 |
| BD-168 | ff-bd-168-w70t | 05a-46, -47, -49; 00-13 | 05a-46, -47, -48, -49; 00-13 | 4/4 | none | b3 gate m0 wp-05; open-b3 off | 21,972 |
| BD-169 | ff-bd-169-tg1f | 05a-40, -41, -46, -48, -50, -51, -52, -53, -54, -55, -56, -57, -58 | 05a-01, -02, -10, -40, -41, -46, -47, -48, -50, -51, -52, -53, -54, -55, -56, -57, -58 | 17/17 | none | b3 m1 wp-05; open-b3 off | 35,883 |
| BD-170 | ff-bd-170-vwe6 | 05a-28, -37, -38, -39 | 05a-28, -37, -38, -39 | 4/4 | none | b3 m1 wp-05; open-b3 off | 23,114 |
| BD-171 | ff-bd-171-obpi | 05a-02, -03, -10, -11, -13, -68, -73, -74, -75, -76, -77, -78, -79; 04-17 | 05a-02, -03, -10, -11, -13, -68, -73, -74, -75, -76, -77, -78, -79; 04-17; 05b-14 | 14/14 | none | b3 m0 wp-05; open-b3 off | 39,723 |

Label changes beyond `b3` and `open-b3`:

- BD-171 moved from `m1` to `m0`, as route row B3D-WP-05a-68 directs ("now M0 by ancestry (BD-161 → BD-171)"). The
  reach tool confirms M0.
- The `gate` labels on BD-156, BD-157, BD-158, BD-162, BD-165 and BD-168 are unchanged.

## Size tightening (40 KB cap)

Six beads went over 40,000 bytes once their decisions were folded. Each was tightened without dropping a value, test
or requirement:

- **BD-150:** came out at 39,813 bytes.
- **BD-154:** came down from 40,343 to 39,950.
- **BD-161:** came down from 43,429 to 39,807.
- **BD-163:** the sub-agent brought it to 39,851.
- **BD-166:** came down from 41,068 to 39,971. The sub-agent had already tightened it once.
- **BD-171:** the sub-agent brought it to 39,723.

The tightening:

- merged list bullets into prose;
- shortened long plan quotes to the operative clause;
- replaced Scope restatements of a LEAD DECISION line with a reference to that line;
- collapsed the Provenance plan-section lists.

## Late register entries (WP-04 and WP-08 batches)

- **BD-161:** folded B3D-WP-04-13 and B3D-WP-04-03, and removed their `OPEN-B3` lines:
  - Landbase reads go only through the frozen §13.4 `LandbaseView` (BD-149).
  - `eco_unit` is the ECOMAP07 subsection.
  - The FVS-SN key comes from `LandbaseView::fvs_sn_eco_unit`.
  - `stand_meta_site_reads_stand_site` now checks the crosswalk Unknown case and the Sim Assumed case.
- **BD-154:** folded B3D-WP-04-03 and -33:
  - The DGCONS dummy is keyed by `FvsSnEcoUnit` from `EcoCrosswalk::fvs_sn`, never by the raw symbol.
  - An Unknown key (Unknown(NoCrosswalkRow), from a missing or unadmitted row) refuses 700.
  - The Sim default `sim_assumed_fvs_sn_eco_unit` runs only in a Sim world.
  - New test: `mfvssn_eco_key_from_crosswalk_only`.
- **BD-153:** folded B3D-WP-08-13 and -14:
  - Intake rejections are the `CaptureError` classes, exit 8 with no code.
  - A `version` or `tool_sha256` mismatch refuses 526/6.
  - `fvs_sn/` is one root with a P-8 `MANIFEST.json` of entries {id, capture, inputs, outputs, seeds, harness,
    supersedes}. The id is derive_key("FMT-ORACLE-1") over the capture record's P-8 bytes, and the root is listed in
    `roots.json`.
  - New tests: `fvs_sn_version_mismatch_526` and `fvs_sn_manifest_entries_and_root`. `fvs_sn_missing_capture_exit_8`
    now covers all five classes.
- **BD-159:** folded B3D-WP-04-31:
  - `EvidenceCut` implements `BindsLandbase`.
  - `landbase_id_in_seed_cut_certificate` runs on it.
  - The edge to BD-149 was already present.
- **BD-166:** folded B3D-WP-08-77. The FiaPairRow `id`/`lineage` keys derive from the one 32-byte ingest secret
  behind K_slot, using the derive-key construction. `id_lineage_keyed` now checks that the three keys are distinct.
- **Stale "B3D-WP-04-03 undecided" text:** corrected in BD-150, BD-153, BD-154 and BD-166. Each now carries a
  `LEAD DECISION B3D-WP-04-03` line. BD-150's types are unchanged, as the entry states.

## Decisions not applied as written (flags for the lead)

None of these was improvised. Each bead records the flag in Considerations, and any interim reading is marked "B3
reading".

- **BD-154 (B3D-WP-04-03, -33): no channel to the lookup.**
  - The entries say M-FVS-SN "calls the lookup". But `GrowthModel::step` receives no `EcoCrosswalk` or
    `LandbaseView` handle, and BD-154 does not reach BD-126 or BD-149 in br.
  - Neither entry names an edge or a handle, so none was added.
  - The lead should choose: the member holds a parsed `EcoCrosswalk` (edge BD-154 → BD-149), or its caller passes it
    the resolved key.
- **BD-154 and BD-157 (B3D-WP-05a-13): citation mismatch.**
  - Both beads cited 05a-13 for the growth kernels' `registries/kernels.toml` rows. The entry instead decides
    ResponseCard `stand_level` admission.
  - The LEAD DECISION line carries the entry's real content.
  - No entry decides the growth kernel row set, so it stays as BD-151 rule 8's B3 implementation note.
- **BD-152 (B3D-WP-05a-13): admission path not reachable.**
  - The admission step must list "with the M-FVS-SN members". But BD-152 reaches neither BD-154 nor BD-171.
  - K0 `cards` may not import K1 `families` (524).
  - B3 reading: `admit_stand_level` takes the treated ÷ untreated values from its caller.
  - The lead should name the bead that runs the production admission.
- **BD-152 (B3D-WP-05a-10): body fields and 709 marker missing.**
  - No field lists are given for the Taper, Defect, Allometry and SiteIndex bodies. A SiteIndex card needs at least
    its base age.
  - The format has no FVS-output marker for 709. B3 reading: the caller supplies `oracle_sources`.
- **BD-151 (B3D-WP-05a-37): channel for m and f.** The entry does not say how m and f reach the DiameterGrowth
  owner. B3 reading: two provided trait methods (`climate_multiplier`, `step_with_dds`) plus `DdsChain`, with the
  plan's `step` left unchanged.
- **BD-154 (B3D-WP-05a-24): ceiling packing.** The ceilings are per species group, but `validity_from_support`
  returns one `GrowthValidity`. The entry does not say how per-group ceilings are packed into it.
- **BD-155 (B3D-WP-05a-30): site-prep class and dose split.**
  - The entry does not say where a planting declares its site-prep class, or how one dose divides across several
    species.
  - B3 reading: `PlantingSpec { species: Vec<(SpeciesCode, QtyValue)>, site_prep: String }`.
- **BD-155 (B3D-WP-05a-31): taper body fields.** The section rule needs taper-card body fields that BD-152 does not
  define yet.
- **BD-156 (B3D-WP-05a-34): fired-case fields.** Only the not-fired `KillAssessment` is fixed. The fired case's
  `outcome`, `support` and `reentry` are left to the lead.
- **BD-156 (B3D-WP-00-13): run scope.** The entry's scope strings cover only the WP-00 gates. B3 implementation
  note: run scope `fvs_sn`.
- **BD-157 (B3D-WP-05a-36 with -07): slack in bytes/record.**
  - The decided bytes/record formula is capacity-based, so vacant slack counts toward the ≤ 32 B figure.
  - §14.8 publishes slack separately. The bead reports both.
- **BD-162 (B3D-WP-05a-64 against -71): which path SBC-01 measures.** 05a-64 says SBC-01 measures R_s = 1
  regeneration, but 05a-71 fixes r_stand at 8. The bead follows 05a-71.
- **BD-163: three gaps.**
  - `phantom_gain_not_certified` needs BD-162's fixture and BD-161's operators, but BD-163 reaches neither. No route
    row adds an edge; BD-163 → BD-162 would close the gap.
  - B3D-WP-05a-32 and -93 disagree on when PartialCycleSensitive fires.
  - B3D-WP-05a-17's "which of W or R_s failed" has no `RegimeContrast` field.
- **BD-166 (B3D-WP-08-77): contexts not named.** The entry fixes K_slot's context, but not the key or hash contexts
  for FiaPairRow `id` and `lineage`. The bead names none.
- **BD-169 (B3D-WP-05a-52): lineage-set digest not in the inputs.**
  - The training lineage-set digest is not among ModelCandidateId's listed inputs.
  - B3 reading: append it as a fourth input, computed as derive_key("FMT-FIAPAIR-1") over the sorted lineages.
- **BD-170 (B3D-WP-05a-39): ClimateYear resolution.**
  - The `ClimateYear` resolution has no step in BD-151's driver, and `StepRefusal` has no 218 variant.
  - B3 reading: BD-170 provides the resolver, the member holds it, and a mismatch refuses 218 as a `Refusal`.
- **BD-171 (B3D-WP-04-17): scope of the entry.**
  - The entry binds only BD-131, BD-139, BD-146 and BD-149.
  - BD-171 adopts its decision-log form as a B3 reading.
  - Whether BET-REG-1 also files an FMT-GATEREC-1 disposition waits on the lead generalising the entry.
- **BD-153 (B3D-WP-08-13): meaning of "Unlisted".** The class is not defined. The test reads it as a fixture
  directory absent from `MANIFEST.json`, marked as a B3 reading.

## Other B3 readings recorded in the beads (no conflict, gap filled minimally)

- **BD-159 (B3D-WP-05a-12):** "derive_key(type name)" is read as the id's type name.
- **BD-160 (B3D-WP-05a-66):** site index is drawn from the claim's own registered distribution.
- **BD-162, BD-165, BD-168 (B3D-WP-00-13):** the run scope is `fixture-v1`.
- **BD-162:** `n_eff = None`, because stands are independent.
- **BD-163:** MortalityCapture's metric is 0 when mean Δ_full ≤ 0.
- **BD-169:** the excluded-stem count travels in the `cv_nll_path` record.
- **BD-170:** m over a multi-year period is the mean of the yearly m.
- **BD-166:** BD-700 owns the format under B3D-LEAD-10, and this bead keeps the corpus goldens.
- **BD-158:** the lab self-check label and script are B3 implementation notes.

## Round 2 (batches WP-05F, LEAD-13 and the WP-00F sweep)

### Summary

- `python3 -I planning/tools/b3_route.py --lane WP-05a` gave 30 rows over 16 beads when round 2 started: batch
  WP-05F (B3D-WP-05a-100 to -119, except -104) plus BD-166's two B3D-LEAD-13 rows. Before the pass ended it gave 36:
  the B3D-WP-00F-a registration sweep added one row each for the six gate beads BD-156, -157, -158, -162, -165 and
  -168. All 36 rows are folded, so 19 beads changed.
- Each row answered a flag or B3-reading mark that the bead already carried. That flag or mark was replaced, not
  added to. Every round-1 lead flag that WP-05F decides has been removed from its bead.
- Open requests keep their OPEN-B3 lines. B3D-WP-05a-104 is on BD-152 and BD-155. B3D-WP-05a-120 is on BD-152,
  BD-154 and BD-155. B3D-WP-05b-24 is on BD-155. Only those three beads keep the `open-b3` label. B3D-WP-05a-104 and
  -120 are with LEAD-16.
- No dependency was added. BD-163 → BD-162 (PATCHES_WP-05F.tsv) was already in br. B3D-WP-05a-100 and -102 say no
  edge is needed.
- Final checks:
  - `tools/verify.py` passes on all 22 beads. Each bead has a LEAD DECISION line for every cited or routed decided
    id, its acceptance prefix equals br's done_when, and its size is between 1.5 and 40 KB.
  - `br sync --flush-only --json` ran without errors.
  - `br_check` (`$BUILD_SSD/tmp/brconv/b3/WP-05a/check_apply.md`) has 0 rows naming BD-150 to BD-171 or
    their br ids.
  - `check_open_b3.py` (`$BUILD_SSD/tmp/brconv/b3/WP-05a/open_b3.tsv`) has no WP-05a row. The lane's only
    OPEN-B3 lines are the open requests above.
- Edits were made by Python replace scripts in `$BUILD_SSD/tmp/brconv/b3/WP-05a/apply/tools/`: `ed*r2.py`,
  `ed00Fa.py`, and the sub-agent's `edit_r2_bd*.py`. One sub-agent did BD-162, -163, -169, -170 and -171.

### Rows folded, by bead

| Bead | Rows | What changed | Flag or mark removed | Bytes |
|---|---|---|---|---|
| BD-150 | 05a-100 | `SiteDraw.fvs_sn_eco_unit: Known<FvsSnEcoUnit>` holds the key only; test extended | — | 39,957 |
| BD-151 | 05a-101, -109 | Rule 8: one KernelRow for every kernel a certified step calls. `climate_multiplier` / `step_with_dds` / `DdsChain` are now plan text, and `Some(Err)` is propagated. New tests `step_selection_climate_refusal_propagates` and `kernel_rows_growth_well_formed` | 05a-37 channel flag and its B3-reading mark | 39,977 |
| BD-152 | 05a-102, -103, -111 | `admit_stand_level` is decided, and BD-161 runs production admission. `oracle_sources` is the fvs_sn MANIFEST.json id set (709). `SiteIndexBody { species, base_age_y }` and `AllometryBody { species }`, one card per species per kind (218). `SurvivalRow.site_prep` must be a SitePrepKind name (218). New test `one_card_per_species_per_kind`, 709 and survival tests extended | 05a-13 and 05a-10 flags; OPEN-B3 lines added for 05a-104 and -120 | 28,713 |
| BD-153 | 05a-119 | Unlisted means a file under a roots.json root that no MANIFEST.json entry names; the test plants one under `fvs_sn/` | "Unlisted" B3 reading | 39,714 |
| BD-154 | 05a-100, -101, -110 | DGCONS key comes from `SiteDraw` (700 on Unknown). KernelRow cites 05a-101. Envelope packing added. Tests `mfvssn_eco_key_from_site_draw_only` and `mfvssn_validity_envelope_and_group_check` replace the two crosswalk tests | Lookup-channel, 05a-13 and 05a-24 flags; OPEN-B3 05a-120 added | 39,999 |
| BD-155 | 05a-111, -112 | `PlantingSpec` is decided: site_prep is the latest SitePrepKind at or before planting, or "None", with one dose per species. The product split uses R8 segmented-profile volume to each class top, and the taper card goes in `StemProfileRef.taper`. New test `product_split_uses_r8_profile` | 05a-30 and 05a-31 flags; OPEN-B3 lines added for 05a-104, -120 and 05b-24 | 37,091 |
| BD-156 | 05a-100, -113, -114, 00F-a | Parity harness fills the eco key from fixture input. Fired KillAssessment fields added. Scope `fvs_sn` is decided. The run slot is registered with `--register`. New tests `kill_assessment_fired_fields`, `oracle01_eco_unit_from_fixture` and `register_run_slot` | 05a-34 fired-case flag and 00-13 scope flag | 30,418 |
| BD-157 | 05a-101, -115, 00F-a | c_rec is reported against the KernelRow's 100 ns and never rewritten. bytes/record now counts live records only, and slack is published separately. Test renamed to `bytes_per_record_live_formula` = 27.04 B with slack 999 B. New tests `cost01a_reports_against_kernel_row` and `register_run_slot` | 05a-13 citation flag and 05a-36/-07 capacity flag | 28,940 |
| BD-158 | 00F-a | Slot registration wording; `register_run_slot` | — | 27,524 |
| BD-160 | 05a-107 | `boundary_convergence_fixture` asserts `RegimeContrast.convergence`: Some([Rs]) for (64, 8), Some([W]) for (128, 1), Some([W, Rs]) for both, Some([]) when both agree | — | 23,460 |
| BD-161 | 05a-100, -102 | Fills `SiteDraw.fvs_sn_eco_unit` from `LandbaseView::fvs_sn_eco_unit`. Runs production INV-GROW-6 admission. New test `stand_level_card_admitted_before_use` | — | 39,962 |
| BD-162 | 05a-108, 00F-a | Sub-agent folded 05a-108 (64 vs 71). Slot registration wording; LEAD 05a-114 line added for `fixture-v1` (see flag 3) | 64/71 flag; the `fixture-v1` B3-reading mark | 29,932 |
| BD-163 | 05a-105, -106, -107 | Sub-agent folded `RegimeContrast.convergence` / `ConvergenceAxis` and the other two gaps; tightened Scope steps 2, 4, 7, 10 and 11 | The three round-1 gap flags | 39,841 |
| BD-165 | 00F-a | Slot registration wording; `register_run_slot` | — | 22,031 |
| BD-166 | B3D-LEAD-13 (2 rows) | K_slot, K_id and K_lineage contexts; the slot, id and lineage constructions with u32le length-prefixed CNs; `id_lineage_keyed` extended with golden vectors and the length-prefix boundary | 08-77 contexts flag | 39,991 |
| BD-168 | 00F-a | Slot registration wording; `register_run_slot` | — | 23,210 |
| BD-169 | 05a-116 | Sub-agent; new test `mfia_lineage_set_digest` | 05a-52 flag | 36,763 |
| BD-170 | 05a-109, -117 | Sub-agent. Implements `climate_multiplier` as §14.4 plan text. A ClimateResolver trait is noted as a B3 implementation note. The "mean of yearly m" reading stays | 05a-39 flag | 24,918 |
| BD-171 | 05a-118 | Sub-agent | 04-17 flag | 39,948 |

Beads with no round-2 rows keep their round-1 text. Their sizes: BD-159 27,591; BD-164 31,237; BD-167 37,272.

### B3D-WP-00F-a sweep (six gate beads)

- In each bead, two kinds of text were replaced:
  - "BD-007 seeds every §36 gate's row";
  - "this bead freezes the run's scope and argv".
- The new text says:
  - BD-007 seeds the gate row at commit 1 with runs [];
  - this bead adds its run slot with `xtask gate record <GATE> --register <row.toml>` before that slot's first run, and commits `registries/gates.toml` before the recorded run;
  - GateDef has no argv: the record's `command` holds it;
  - a malformed or duplicate row, or one changed after the first run, refuses 240 (exit 8).
- Each bead got:
  - a LEAD DECISION B3D-WP-00F-a line;
  - an e2e step `register_run_slot`, which registers once and then refuses 240/8 when the same row is repeated;
  - an acceptance bullet.
- Each B3D-WP-00-13 LEAD line now keeps only its scope rule and points to B3D-LEAD-09 (4) for seeding and registration.
- A repo-wide search finds no "seeds every", "scope and argv" or "frozen argv" left in BD-150 to BD-171.

### Tightening (40 KB cap)

Only beads that went over 40,000 bytes after folding were trimmed. No value, test or requirement was dropped.

- **BD-150:** shorter Why-section quotes and edge note; Provenance collapsed.
- **BD-151:** the new channel consideration was cut, since it repeats the 05a-109 LEAD line.
- **BD-154:** the "Mortality split" consideration was merged into Scope.
- **BD-161:** Scope no longer repeats the 05a-61, -67 and -69 LEAD lines, the EnSRF note, the refusal boilerplate or the edge list.
- **BD-166:**
  - Scope items 1 and 4 now cite LEAD 05a-54 and 05a-43 instead of restating them.
  - The S0 code comment and the "Other S0 types" block were condensed.
- **BD-163, BD-171:** trimmed by the sub-agent.

### Flags for the lead (round 2)

1. **Coordinator note on B3D-WP-05a-10.**
   - BD-152 and BD-155 have no `OPEN-B3 B3D-WP-05a-10` line. Both have carried a LEAD DECISION B3D-WP-05a-10 line since round 1.
   - The only stale 05a-10 OPEN-B3 line in br is on BD-207 (`ff-bd-207-4lxi`, lane WP-06a). It asks about the on-disk form of the taper and defect cards and how `StemProfileRef` CardRefs are formed.
   - It is outside this lane and was not edited. Its taper/defect half is the still-open B3D-WP-05a-104.
2. **B3D-WP-00F-a router text for BD-156 and BD-157.**
   - The router also names GATE-GYM-SURR-01 (BD-156) and GATE-GYM-COST-01 (BD-157) as seeded by BD-007.
   - The beads say this, and add only their own GATE-GROW slot. The GYM gates' runs belong to BD-259 and to P4's M2 gate.
3. **B3D-WP-05a-114 and `fixture-v1`.**
   - The register text says "the same reading covers BD-162's `fixture-v1`", but the router sent 05a-114 only to BD-156. BD-162 now has a LEAD 05a-114 line.
   - BD-165 and BD-168 still mark `fixture-v1` as a B3 reading, because 05a-114 names neither.
   - B3D-LEAD-09 (3) ("lane scope strings stand where the plan has no wording") probably covers them. Lead to confirm.
4. **B3D-LEAD-13 reaches beyond BD-166.**
   - BD-158 still says "keyed BLAKE3" for `FiaEpochEntry.lineage`, in its Scope and its LEAD 05a-41 line.
   - LEAD-13 amends 05a-41 (L-01 has no keyed mode), but was routed only to BD-166. BD-158 was left as is.
5. **BD-155 `product_split` signature.**
   - Following 05a-112, the `taper: &GrowthCard` parameter is dropped and `sp` is added, since the R8 equations are per species.
   - The signature is a B3 implementation note (the APIs block already is one).
6. **BD-152 placeholder structs.** `TaperBody {}` and `DefectBody {}` are written as empty structs until B3D-WP-05a-104 is decided.
7. **Scratch tool change.**
   - The id regex in the lane's apply, verify and report scripts was widened to match `B3D-WP-00F-a`.
   - `planning/tools/check_open_b3.py` already matches it.
