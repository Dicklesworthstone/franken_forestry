# B3 apply pass, lane WP-05b

Lane WP-05b folded every lead decision that touches its 22 beads (BD-172 to BD-189, BD-780, BD-781, BD-846, BD-885). The register is `planning/beads/B3_DECISIONS.md`, batches WP-05 and WP-00-03.

- **Route rows:** `python3 -I planning/tools/b3_route.py --lane WP-05b` gave 67 rows over 20 beads, and all 67 are applied. They cite 48 distinct request ids, every one with a register entry.
- **Cited requests:** every `OPEN-B3` id the beads cited (B3D-WP-05b-01 to -22) is decided and folded.
- **Open requests:** B3D-WP-05b-23 (the `QuantityId` vocabulary) was decided in batch WP-05F and is folded. One request is open: B3D-WP-05b-24 (`Action::Plant` names no species), filed by batch WP-05F. BD-180 cites it as `OPEN-B3` and keeps `open-b3`. The other 21 beads have no `OPEN-B3` line and no `open-b3` label.
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-05b/apply/`:
  - `cur/` holds the pre-pass br text and `new/` the edited sources;
  - `out/` holds what was applied;
  - `tools/apply2.py` builds, checks and applies, and `tools/verify_all.py` verifies;
  - `apply_log.jsonl`, `verify_all.json`, `check_apply.md` and `plan_now.md` are the logs and inputs.
- One fork sub-agent applied the regime half (BD-180 to BD-188 except BD-185, plus BD-780, BD-781 and BD-885). The lead agent applied the rest.

## Method (every bead)

- Pinned specifics gained a `LEAD DECISION <req_id>: …` line with the exact decided content for:
  - every request the bead cited in an `OPEN-B3` line;
  - every route row.
- Each cited `OPEN-B3` line was removed. Sentences in Scope and Pinned specifics that said a value was open now state the decided value.
- Scope, Interfaces, Tests and the "Added by B3" acceptance items were updated to match. Every decided refusal code has a named test, and every decided hook or trait has its signature and implementer.
- The "Plan done_when (verbatim)" paragraph was re-synced to br's current acceptance prefix (the lead's done_when), and that prefix was kept unchanged. For BD-176 this means the PATCHES_WP-05.tsv `staged_matches_joint_full_rank` text.
- Provenance cites each register id and each plan edit (EDITS_WP-05.tsv), with its line in the assembled current plan (sha256 `8cc10ece17a10b754a904a64b50dcdd5d2502e1e0367344e7723f494702c2799`). The plan_final sha line is kept.
- Each bead was applied with `br update <id> --description-file … --acceptance-criteria … --add-label b3 --remove-label open-b3 --no-auto-import --no-auto-flush --json`. A re-read confirmed that the description and acceptance are byte-equal to the files.

## Per bead

"Folded" is the cited OPEN-B3 ids (B3D-WP-…). "Route rows" counts the b3_route rows applied. Every bead ends with no OPEN-B3 left and labels `b3` without `open-b3`.

| Bead | br id | Folded (cited OPEN-B3) | Route rows applied | OPEN-B3 left | Label state | Bytes |
|---|---|---|---|---|---|---|
| BD-172 | ff-bd-172-r0ws | 05b-01, 02, 03, 04, 05 | 7: 05a-14, 05a-52, 05b-01, 02, 03, 04, 05 | 0 | open-b3 removed | 28342 |
| BD-173 | ff-bd-173-cm9l | 05b-07, 21 | 5: 05a-40, 05a-54, 05a-57, 05b-07, 05b-21 | 0 | open-b3 removed | 18269 |
| BD-174 | ff-bd-174-lu8w | 05b-01, 02, 04, 05, 06 | 5: 05a-49, 05b-01, 04, 05, 06 | 0 | open-b3 removed | 15519 |
| BD-175 | ff-bd-175-e1mu | 05b-02, 04, 05 | 3: 05b-02, 04, 05 | 0 | open-b3 removed | 11037 |
| BD-176 | ff-bd-176-nf0f | 05b-09 | 2: 05a-69, 05b-09 | 0 | open-b3 removed | 11762 |
| BD-177 | ff-bd-177-47tf | 05b-08 | 1: 05b-08 | 0 | open-b3 removed | 8879 |
| BD-178 | ff-bd-178-lgtd | 05b-10 | 2: 05a-35, 05b-10 | 0 | open-b3 removed | 9280 |
| BD-179 | ff-bd-179-bo80 | 05b-11 | 2: 03-14, 05b-11 | 0 | open-b3 removed | 12500 |
| BD-180 | ff-bd-180-npps | 05b-12, 13 | 3: 05a-03, 05a-73, 05b-13 | 1: 05b-23 (opened after LEAD-13b) | open-b3 kept | 21257 |
| BD-181 | ff-bd-181-cofc | 05b-12, 14 | 5: 05a-06, 05a-74, 05a-76, 05b-12, 05b-14 | 0 | open-b3 removed | 20334 |
| BD-182 | ff-bd-182-hhlo | 05b-13, 14 | 2: 05b-13, 05b-14 | 0 | open-b3 removed | 10240 |
| BD-183 | ff-bd-183-4phi | 05b-15 | 2: 05a-49, 05b-15 | 0 | open-b3 removed | 12328 |
| BD-184 | ff-bd-184-8poz | 05b-16, 17 | 5: 05a-86, 05a-91, 05a-92, 05b-16, 05b-17 | 0 | open-b3 removed | 19360 |
| BD-185 | ff-bd-185-0ui6 | none (cited 05b-16 and -17 as BD-184/BD-885 dependencies; both now folded) | 0 | 0 | had no open-b3; b3 kept | 12876 |
| BD-186 | ff-bd-186-7wcc | 05b-14, 15, 18 | 8: 05a-04, 05a-48, 05a-89, 05a-96, 05b-09, 05b-14, 05b-15, 05b-18 | 0 | open-b3 removed | 34094 |
| BD-187 | ff-bd-187-m9a7 | 05b-14, 19 | 2: 05b-14, 05b-19 | 0 | open-b3 removed | 14529 |
| BD-188 | ff-bd-188-nv6o | 05b-20, 22 | 3: 00-19, 05b-20, 05b-22 | 0 | open-b3 removed | 15791 |
| BD-189 | ff-bd-189-mlne | none | 0 | 0 | unchanged (no decision touches it) | 6927 |
| BD-780 | ff-bd-780-7s2u | 05b-22 | 1: 05b-22 | 0 | open-b3 removed | 9520 |
| BD-781 | ff-bd-781-aiuc | 05b-22 | 2: 05a-73, 05b-22 | 0 | open-b3 removed | 9981 |
| BD-846 | ff-bd-846-zrug | 05b-21 | 3: 05a-41, 05a-53, 05b-21 | 0 | open-b3 removed | 16147 |
| BD-885 | ff-bd-885-ty2w | 05b-17 | 4: 05a-27, 05a-37, 05a-86, 05b-17 | 0 | open-b3 removed | 15196 |

That is 67 route rows: 30 in the growth half and 37 in the regime half. Byte counts are after the LEAD-12 and LEAD-13b passes below, and all descriptions are 6.9–34.1 KB.

### Tests added for decided codes, hooks and rules (by bead)

- **BD-172:**
  - `one_skilltest_per_score`;
  - `null_cells_age_site_origin`, `null_fallback_counted`, `null_k_hits_80pct_training`;
  - `crps_normal_closed_form_kat`, `crps_mixture_closed_form_kat`, `crps_app_d7_parity_bytes`, `mae_uses_predictive_mean`, `no_k4_import` (524);
  - `pilot_sigma_relative_reduction`, `single_member_lowest_training_score`;
  - `candidate_id_reformed_with_k_m`, `candidate_holdout_lineage_refused_717` (FFOREST-REF-717, exit 3).
- **BD-173:**
  - `t_cut_is_train_as_of_year`, `max_invyr_over_four_states`, `evalid_publication_date_from_receipt`;
  - `holdout_split_on_manifest_d`, `holdout_previous_visit_filter`;
  - `icc_anova_unbalanced`, `epoch_split_json_fields`, `neff_short_is_indeterminate`;
  - `horizon_is_remper_y`, `common_support_dropped_counts`.
- **BD-174:**
  - `seed_domains_skill01`, `planted_b_c_shape_38x10`, `planted_b_biases_plus20_minus25`, `planted_c_inflation_k2`;
  - `reads_two_skilltests_per_candidate`, `record_binds_open_grow_12_digest`, `record_binds_frozen_single_member`.
- **BD-175:** `null01_frozen_candidate_lowest_training_mae`, `null01_relative_mae_reduction`, `null01_binds_open_grow_12_digest`, `null01_uses_bd172_null`.
- **BD-176:** `staged_matches_joint_full_rank` (the patched done_when), `chain_link_mill_unknown`, `mixed_lot_uses_caller_stand_list`, `no_wp06_import`.
- **BD-177:** `recon01_testpit_world_truth_via_sealer`, `recon01_seed_domains`, `recon01_no_gym_world_dependency`.
- **BD-178:** `cost01b_workload_shape`, `cost01b_seed_domain`, `cost01b_binds_reference_host`.
- **BD-179:** `fact_open_data_1_recount`, `receipt_is_oracle_capture_record`, `receipt_outputs_include_row_counts`, `receipt_stored_under_fia_facts`, `sdi_live_tpa_unadj`.
- **BD-180:** `synthetic_edition_sim_only` (146), `synthetic_edition_table_digest_checked`, `rule_id_imported_not_defined`.
- **BD-181:** `no_card_covers_class_key_refused` (143), `terminal_state_is_slice_plus_standmeta_digest`, `slate_enums_match_16_4`. `assumed_card_sim_only` (143 in Shadow) and the thinning foil (1.3, never 1.69; 1.43) are now spelled out.
- **BD-182:** `legal01_specs_cite_synthetic_editions`, `legal01_missing_card_class_key_coverage` (143), `legal01_killed_family_runs_only_manifest_specs`.
- **BD-183:** `search01_seed_root_from_domain`, `search01_runs_as_async_job`.
- **BD-184:**
  - `no_lev_algebra_in_regime`, now with a planted regime → value import that refuses 524 (exit 8);
  - `flip_margin_copies_k1_exactqty_unchanged`;
  - `compiled_regime_arm_matches_compile`: the `ContrastArm` implementer, `CompiledRegimeArm`;
  - `comparison_contrast_is_regime_contrast_ref`, `evaluated_currency_passes_evaluator_through`.
- **BD-185:** `ka01_cash_from_value_layer` (B3D-WP-05b-16; 524 on the planted import).
- **BD-186:**
  - `verbs_toml_forest_row_values`, `regime_search_row_async_job`;
  - `reconcile_chain_mill_refused_110`, `stand_type_and_class_take_class_key`;
  - `inventory_verbs_append_evidence_to_cell_evid`, `growth_fit_persists_fit_receipt_in_cas`;
  - `growth_contrast_uses_latest_holdout_record`, `growth_contrast_h_cal_zero_without_holdout_record`;
  - `inventory_drain_against_opening_stock_over_5y`, `regime_real_world_refused_308`.
- **BD-187:** `contrast01_design_frozen_before_verdicts`, `contrast01_candidates_seeded_in_box_class_keys`, `contrast01_five_named_contrasts`, `contrast01_dominant_mechanism_grouping_and_ties`, `contrast01_fill_first_unfilled_stratum`, `contrast01_pilot_anova_icc_kat`.
- **BD-188:** `lift_l07_patches_hash_to_names`, `lift_l07_corpus_seeded_reproducible`, `lift_l07_fallback_analogue_frozen`, and the golden `lift_l07_gaussian_menus_1000_equal`. The header and 519 tests are extended for the B3D-WP-00-19 patch files.
- **BD-780:** `belief_custom_record_number_preserved`.
- **BD-781:** `elicitation_record_moves_with_cards`.
- **BD-885:**
  - `flip_accretion_applied_once`;
  - `flip_restep_through_contrast_arm`: the `ContrastArm` trait signature from B3D-WP-05a-86, implemented by BD-184;
  - `flip_margin_scale14_toward_zero`, `flip_ceiling_exact_scale14`.

### Answered by the plan (cited in Provenance)

- **BD-186:**
  - An unknown `--chain` value such as `mill` refuses FFOREST-REF-110 UsageError (exit 2). Source: "every other unknown verb or flag is FFOREST-REF-110" (assembled plan line 9792; register row 14585).
  - A built verb outside its `worlds` refuses FFOREST-REF-308 (line 9793). The row's `refusals` field still lists the §14.6 and §15.6 codes plus 114, as B3D-WP-05b-18 decides.
- **BD-179:** the "§14 pair predicate" for the B3D-WP-03-14 recount is quoted from §14.1's FIA contract (assembled plan lines 2867–2869 and 2891).

## Edges

No dependency was added. Every edge that a route row needs was already in br (the lead mirrored PATCHES_WP-05.tsv):
- BD-188 → BD-221 and BD-188 → BD-780;
- BD-221 → BD-780 and BD-887 → BD-221;
- BD-455 → BD-781 and BD-906 → BD-781.

Two edges stay absent:
- BD-181 → BD-350 would close a cycle. B3D-WP-05b-12 builds the §16.4 enums in BD-181 instead.
- BD-187 → BD-269 is no longer needed, because B3D-WP-05b-19 uses synthetic class-key stand types.

`br dep cycles` reports 0. The README interface rows for BD-780, BD-781 and BD-221 (B3D-WP-05b-22) are the lead's to add, as the decision says. The beads say so in Considerations.

## LEAD-12 follow-up pass

The lead ruled on the five flagged items in B3D-LEAD-12 (batch LEAD-12). `b3_route.py --lane WP-05b` then gave 4 rows: BD-172, BD-180, BD-186 and BD-187. Each of the four has a `LEAD DECISION B3D-LEAD-12:` line in Pinned specifics. No sub-agent was used for this pass.

| Bead | LEAD-12 item | Applied | Bytes now |
|---|---|---|---|
| BD-187 | (1) the §14.8 sentence now restates the curve at ρ̂ and keeps the thresholds | Pinned specifics quotes the new plan sentence and cites its line (3839 of the assembled current plan, sha256 `00b09bdab90f788c648f7bcd14a5dca672ac9087c4c8ca8996fe08e5ba575e85`; EDITS_LEAD-12.tsv). The earlier flag is replaced by a note that the plan and the decision now agree. | 14529 |
| BD-172 | (2) an Unknown previous-visit `stdage_y` takes no fallback and is excluded from age-stratified steps, counted as `stdage_unknown`, never imputed | The rule is in Scope (null cells) and Pinned specifics. New test `stdage_unknown_excluded_not_imputed`, with a matching acceptance item. Part of the ruling was flagged, and B3D-LEAD-13b (below) resolved it. | 26046 |
| BD-180 | (3) `Trigger::Observed.at` is a ForestTime | The ruling is recorded in Pinned specifics but **not applied** to Scope or Tests. It was flagged, and B3D-LEAD-13b (below) withdrew it. | 19264 |
| BD-186 | (4) the four async_job rows take `default_timeout_s` 30; (5) `growth contrast --type <t>` stays as the plan writes it | The row table now shows 30 for growth fit, growth skill test, inventory voi and regime search. New test `async_job_rows_default_timeout_30`, with a matching acceptance item. Both earlier flags are replaced. | 29180 |

The README interface rows for BD-780, BD-781 and BD-221 are now in `planning/beads/README.md` (lines 75–77). BD-780, BD-781 and BD-188 said those rows were "the lead's to add", and their Considerations now say the rows exist. No other text changed; the beads are now 9520, 9981 and 15791 bytes.

Each of the seven beads was applied with `--description-file` and `--acceptance-criteria`, and a re-read confirmed `desc_eq` and `acc_eq` True. The labels still hold `b3` without `open-b3`. No edge was added.

## LEAD-13b and WP-08 pass

B3D-LEAD-13b (batch LEAD-13) answered the two items flagged after LEAD-12. Three WP-08 decisions also routed to this lane. `b3_route.py --lane WP-05b` gave 6 new rows; its 4 LEAD-12 rows were already done. No sub-agent was used.

| Bead | Row | Applied | Bytes now |
|---|---|---|---|
| BD-172 | B3D-LEAD-13b (1, 2) | `SkillTest` now carries `null_cells: NullCellCounts { exact, pooled_origin, age_only, stdage_unknown }`, the pair counts under the 05b-02 cell rule (assembled current plan lines 3378–3381, sha256 `2430cc5bdb1a873d447c9a8484b264730bc611223b416c4d6f081c6c94097bbf`). It replaces `NullModel.fallbacks` and the "fit receipt" home. A stdage_unknown pair leaves the panel for both `vs_null` and `vs_inflated_single`, and `clusters` counts only included pairs. New tests `null_cells_counts_per_skilltest` and `stdage_unknown_leaves_both_bounds`; `stdage_unknown_excluded_not_imputed` now asserts on `null_cells`. The flag is removed. | 28342 |
| BD-180 | B3D-LEAD-13b (3); B3D-WP-05b-23 | The ForestTime ruling is withdrawn. `Observed.at` is the comparison threshold, a §8.4 QtyValue in the unit of `quantity`, and a wrong unit refuses 218. New test `observed_at_threshold_in_quantity_unit` uses a fixture quantity row. The bead cites `OPEN-B3 B3D-WP-05b-23` with the lane's options and recommendation; it is not decided. `open-b3` was added back. | 21257 |
| BD-185 | B3D-WP-08-17 | The gate cross-checks KA-ADV-INTERIOR against BD-735's frozen FMT-ADVCASE-1 case bytes. It must observe `Indeterminate`, and it records the case digest and verdict for BD-735's matrix. New test `ka01_cross_check_ka_adv_interior`. No edge: BD-185 → BD-184 → BD-229 → BD-201 → BD-299 → BD-735 already exists (checked on the flushed graph). | 12876 |
| BD-186 | B3D-WP-08-74, B3D-WP-08-79 | `forest growth forecast register` registers the M-FIA candidate through BD-560's API, and its GATE-FCST-02 segment rule is stated. It also has the B3D-WP-08-79 question, estimand, resolver, window, lane, segment and reference fields, the counts-only receipt, 258 (exit 6) and 110 (exit 2). New tests: `forecast_register_m_fia_candidate_via_bd560`, `_record_fields`, `_receipt_counts_only`, `_pin_mismatch_258` and `_slot_outside_roster_110`. No edge: BD-186 → BD-299 → BD-560 already exists, and B3D-WP-08-74 drops the proposed BD-296 → BD-186. | 34094 |

The four beads were re-read with `desc_eq` and `acc_eq` True, and their acceptance prefixes are unchanged.

## WP-05F pass

Batch WP-05F is applied, and it decides B3D-WP-05b-23. `b3_route.py --lane WP-05b` first gave 5 pending rows. A sixth row (BD-188, B3D-WP-00F-c) reached ROUTED.tsv during the pass, at 13:09, and is applied too. No sub-agent was used.

Two older rows were also folded. ROUTED.tsv marks BD-846's B3D-WP-04-03 and B3D-WP-04-33 rows `applied`, but no earlier pass of this lane folded them: they were not in this lane's route list, and BD-846 had no decision line for either. B3D-WP-05a-100 amends both, so BD-846 now carries all three.

| Bead | Row | Applied | Bytes now |
|---|---|---|---|
| BD-180 | B3D-WP-05b-23 | The `OPEN-B3 B3D-WP-05b-23` lines in Scope, Acceptance and Considerations are replaced by the decided list. Scope now holds a table of the closed `QuantityId` list: `ba_ft2_ac` (ft²/ac), `tpa` (trees/ac), `qmd_in` (in) and `sdi_reineke` (trees/ac), with their App. D.11 formulas and `CruisePlot` as the only M0 source. The observed value is the Cruise operator's Derived stand value from the latest admissible cruise within `max_vintage_d`. Any other id or source refuses 142 at construction and at decode, and a wrong-unit `at` refuses 218. The lookup is `ObservedQuantity { id, unit: MeasUnit, sources }` through `observed_quantity(&QuantityId)`; the names are the bead's own. New test `observed_quantity_vocabulary_closed`. `observed_at_threshold_in_quantity_unit` now uses `ba_ft2_ac`, not a fixture row. The FMT-REGIME-1 golden pins the four units.toml rows. | 26671 |
| BD-180 | B3D-WP-06a-03 | Scope says §15.4 labels the module (M0–M1). BD-190 creates the empty `regime` module in its M1 skeleton, and this bead fills it at M1, its unchanged milestone. The Interfaces and Provenance milestone notes are updated to match. | (same) |
| BD-180 | B3D-WP-05b-24 (open) | Cited as `OPEN-B3 B3D-WP-05b-24` in Considerations, with the request's question, its options (a)–(c) and its recommendation (a). Scope keeps the plan's `Plant { tpa, stock }`, and `open-b3` stays. The 05b-23 line in Considerations was replaced, not appended to. | (same) |
| BD-172 | B3D-WP-05a-116 | `reform_candidate_id(form, fit_receipt, k_m, train_lineages)` now forms the id over four inputs. The fourth is the lineage-set digest: `derive_key("FMT-FIAPAIR-1/lineage-set")` over the P-8 array of the distinct training lineages, sorted by bytes. The 717 check compares the same set with the manifest. `candidate_id_reformed_with_k_m` covers four inputs, and a new test `candidate_id_covers_lineage_set` checks that one more lineage changes the id while a repeated lineage or a reordering does not. | 29983 |
| BD-846 | B3D-WP-05a-100, B3D-WP-04-03, B3D-WP-04-33 | Before stepping M-FVS-SN on a pair, BD-846 fills `SiteDraw.fvs_sn_eco_unit` from `EcoCrosswalk::fvs_sn(&pair.eco_unit)`. This is its 04-33 lookup call. M-FVS-SN reads the key with `reads_eco_unit = true` and never calls a lookup. A missing or unadmitted row is `Unknown(NoCrosswalkRow)`, which refuses 700 and is counted in `DropCounts`. New test `fia_pair_fills_fvs_sn_eco_unit`. The stale note "EcoUnitCode type name undecided in B3D-WP-04-03" now gives 04-03's names: `EcoUnitCode` is the raw symbol and `FvsSnEcoUnit` the key. | 22218 |
| BD-186 | B3D-WP-09-76 | `e2e/regime_verbs.sh` runs `fforest explain COL-…` on the compiled column. It checks that the call reaches `forest regime explain` and returns the same envelope and exit as that verb run directly. There is a matching acceptance line, and Interfaces names BD-811's dispatch through BD-329. | 35625 |
| BD-188 | B3D-WP-00F-c | BD-007 seeds the GATE-LIFT-01 row with runs []. Before its M2 slot's first run, BD-188 adds that slot with `xtask gate record GATE-LIFT-01 --register <row.toml>` (the B3D-WP-00F-a verb), and the row has no argv. The e2e now runs the register step before the gate run, and there is an acceptance line. | 17714 |

Notes:
- The BD-188 route row asks to replace the wording "seeded … with runs at M0, M1 and M2" and "freezes the run's scope string and argv". BD-188 contains neither phrase, so nothing was replaced; the decision was added.
- The decided register entries cite plan lines from their own assembly, and the beads cite lines in a new assembly, `plan_now4.md`, sha256 `d7d06e9f231749b6a6ad410823812cb16ac295dbbef2e5e92cc351ab380ea41f`. That assembly already carries the WP-05F and WP-06 edits: §15.4 is captioned `(M0–M1)` at line 4287, and `SiteDraw.fvs_sn_eco_unit` is at line 3420.
- Edges: none added. Reach on the flushed graph:
  - BD-846 reaches BD-126 and BD-150 (both through BD-172 → BD-159);
  - BD-180 reaches BD-032 (units.toml) and BD-190;
  - BD-186 reaches BD-811 (BD-186 → BD-329 → BD-811);
  - BD-188 reaches BD-007, BD-444 and BD-446.
- BD-180 has no path to BD-161, which owns the observation operators. None is needed: BD-180 checks the vocabulary, units and sources, and reads no observation.
- This pass did not change ROUTED.tsv. It did not run `b3_route.py --done WP-05b`.

For the lead:
- **B3D-WP-05b-24** (BD-180) is open, as stated above.
- **Inside B3D-WP-05b-23**, the decision marks one question for the lead: whether to add quantities whose operators arrive later. Examples are Lidar ABA height percentiles at MVC-1+, AerialSurvey damage, and HarvesterStems or ScaleTicket volumes. BD-180 lists none of them, and its Considerations says so.
- **B3D-WP-05a-116** is bead-only, so the plan's §14.4 comment on `ModelCandidateId` still says "candidate form + fit + inflation digest" (plan_now4 line 3491). BD-172 notes that the fourth input comes from the decision. The comment may need a companion edit.

## Still open

- **B3D-WP-05b-24 (BD-180):** §15.4 `Action::Plant { tpa: u16, stock: StockClass }` names no species. The request row is in `B3_DECISIONS_WP-05b.tsv` (filed by batch WP-05F) and has no register entry yet. BD-180 cites `OPEN-B3 B3D-WP-05b-24` and keeps `open-b3`.

B3D-WP-05b-23 is decided (WP-05F) and folded. No other decision is left unapplied. Both items flagged after LEAD-12 are resolved by B3D-LEAD-13b.

## Decisions not fully applicable as written in the first pass (all five were answered by B3D-LEAD-12)

1. **B3D-WP-05b-02 (BD-172).** The decision gives the empty-cell fallback, but not a rule for a pair whose previous-visit `stdage_y` is `Unknown(Unrecorded)`. Such a pair has no age class, so neither fallback applies. The bead adds no rule of its own.
2. **B3D-WP-05a-03 (BD-180).** The decision names no unit for `Trigger::Observed.at`, and it says the owning beads pin the rest. The bead states only that `at` is a `QtyValue`, and the unit is left to the lead.
3. **B3D-WP-05b-18 (BD-186).** The decision gives `default_timeout_s` (10 s or 120 s) for the 17 sync rows, but none for the four `async_job` rows: growth fit, growth skill test, inventory voi and regime search. Only their `--wait` default of 30 s is given, so the row table marks the field "not stated".
4. **B3D-WP-05b-14 (BD-186).** The decision covers `--stand-type` and `--class`, but not §14.7's `growth contrast --type <t>`. That flag is left as the plan writes it.
5. **B3D-WP-05b-19 (BD-187).** Plan §14.8 still reads "above 0.3 re-size before testing" (assembled plan line 3807). The decision is bead-only, with no plan edit: it restates the operating curve at ρ̂ and keeps PASS ≥ 0.88 and KILL < 0.75. The bead follows the decision, and the plan sentence may need a companion edit.

Names chosen where a decision required an implementer but gave no name:
- `select_single`, `pilot_sigma`, `reform_candidate_id` and `inventory::score` (BD-172);
- `ChainLink`, `LotStands` and `staged_update` (BD-176);
- `common_support` and `DropCounts` (BD-846);
- `CompiledRegimeArm` (BD-184) and `contrast_flips` (BD-885);
- `regime/editions_sim.json`, `SyntheticEdition` and `SimEditionTable` (BD-180);
- the `docs/delivery/fia_facts/` file names (BD-179).

They are labelled as the bead's own names.

## Checks

- `tools/verify_all.py` found 0 problems over all 22 beads:
  - a `LEAD DECISION` line exists for each cited and routed id;
  - no decided id is left as `OPEN-B3`;
  - the labels match;
  - br's acceptance prefix appears in the description;
  - every size is within 1.5–40 KB.
- `br sync --flush-only --json`: 639 issues exported, `errors: []`.
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-05b/apply/check_apply.md` reported `problems=381 (structure 381)`. No row names any of the 22 beads; all 381 belong to other lanes' beads still in skeleton form (for example BD-390 to BD-399).
- After the LEAD-12 pass:
  - `tools/verify_all.py` reports 0 problems over all 22 beads, against the 67 earlier rows plus the 4 LEAD-12 rows.
  - `br sync --flush-only --json` exported 639 issues.
  - `br_check.py --phase B3` (`check_apply2.md`) reports `problems=319 (structure 319)`, and no row names a WP-05b bead.
  - `br dep cycles` reports 0.
- After the LEAD-13b and WP-08 pass:
  - The verification script's id regex was fixed: it had captured `B3D-WP-05b` instead of `B3D-WP-05b-23`. Earlier results stand, because no `OPEN-B3 B3D-…` text was present at those runs.
  - The re-run reports 0 problems over all 22 beads. It checks a decision line for every cited and routed decided id, that no decided id is left open, and that the labels match (BD-180 keeps `open-b3` for 05b-23).
  - `br sync --flush-only --json` exported 639 issues.
  - `br_check.py --phase B3` (`check_apply3.md`) reports `problems=308 (fidelity 8, structure 300)`, and no row names a WP-05b bead.
  - `br dep cycles` reports 0.
- After the WP-05F pass:
  - `tools/verify_all.py` reports 0 problems over all 22 beads. It ran against 84 route rows, now including the 6 WP-05F-round rows and BD-846's two WP-04 rows. BD-180 keeps `open-b3` for 05b-24.
  - All five edited beads were re-read with `desc_eq` and `acc_eq` True, and their acceptance prefixes are unchanged. The largest bead is BD-186, at 35,625 bytes, under the 40,000-byte cap.
  - `br sync --flush-only --json` exported 639 issues with `errors: []`.
  - `br_check.py --phase B3` (`check_apply4.md`) reports `problems=165 (structure 165)`, and no row names a WP-05b bead.
  - `br dep cycles` reports 0.
