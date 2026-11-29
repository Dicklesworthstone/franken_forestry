# B3 lane WP-15a report

Lane WP-15a (WP-15, M3) covers the 18 beads BD-470…BD-487.

- I wrote BD-470–475 and BD-485–487 myself.
- The lane's single fork sub-agent wrote BD-476–484 (carbon), and I checked them.

All 18 beads meet the B3 format:

- the nine headings, in order;
- the plan done_when as the verbatim acceptance prefix, followed by an "Added by B3" list;
- the plan_final sha256;
- labels `b3` and `open-b3`, and the four gate beads keep `gate`.

Scratch files are in `$BUILD_SSD/tmp/brconv/b3/WP-15a/`.

The decisions TSV is `planning/beads/br_lanes/B3_DECISIONS_WP-15a.tsv`. It has 43 rows: B3D-WP-15a-01…21 from me and -50…71 from the fork.

There are no splits. One edge was added. `br dep cycles` reports 0.

## Beads

| br id | plan id | description bytes | tests named | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-470-6zgz | BD-470 | 39,822 | `mvc0_landbase_loads`, `fs2_crs_registered`, `fs2_topology_known_empty_vs_unknown`, `fs2_inferred_opening_indeterminate_blocks`, `fs2_adjacency_gap_band_inclusive`, `fs2_terrain_class_inclusive_bounds`, `fs2_terrain_indeterminate_straddle`, `fs2_terrain_non_sim_unapproved_unknown`, `fs2_cable_subgrid_present_or_138`, `fs2_kill_geo_posture_inherited`, `fs2_separate_landbase_ids`, `fs1_v1_goldens_replay_bit_exact`, `fs2_v1_and_additive_v2_round_trip`, `fs2_posture_explicit`, `fs2_unqualified_taxon_refused_716`, `cutblocks_polygon_is_one_record`, `nbac_polygon_is_one_record`, `fs2_one_event_one_amendment_never_batched`, `fs2_rate_formula_exact_10k_ac`, `fs2_window_shortfall_pending`, `fs2_stale_base_refused_135`, `fs2_record_rule_unchanged`, `terrain_class_monotone_in_p90`, `fs2_replay_deterministic`, `append_only_events_never_change_rate`; e2e `bash e2e/fs2_landbase.sh` | none | none | WP-15a-02, WP-15a-03, WP-15a-04, WP-15a-05, WP-15a-06 |
| ff-bd-471-g9eb | BD-471 | 15,328 | `bc_equation_outside_region_refused`, `cable_rate_by_slope_class`, `uncalibrated_card_carries_uu`, `unit_beyond_cable_bound_refused`, `ground_system_on_cable_candidate_refused_210`, `fs2_steep_operability_refused_210`, `fs2_card_outside_region_refused`, `machine_rate_ka_unchanged`, `card_digest_in_woodflow_receipt`, `cost_monotone_in_inputs`, `slope_box_partition`; e2e `bash e2e/fs2_cable_cards.sh` | none | none | WP-06a-25 (cited), WP-11a-10 (cited), WP-15a-07, WP-15a-08 |
| ff-bd-472-wbb3 | BD-472 | 22,093 | `fs2_steep_operability_refused_210`, `fs2_ground_steep_ground_system_inside_domain`, `fs2_harvest_column_without_system_rejected`, `fs2_opening_rows_checked`, `fs2_greenup_window_boundary`, `fs2_certificate_needs_row_receipt_155`, `fs2_certificate_binds_editions_and_cards`, `cover_cut_sound`, `edition_swap_changes_only_rule_outputs`; e2e `bash e2e/schedule_fs2.sh` | none | none | WP-11a-02 (cited), WP-11a-10 (cited), WP-11a-11 (cited), WP-11a-12 (cited), WP-15a-04, WP-15a-08, WP-15a-09, WP-15a-21 |
| ff-bd-473-w4z0 | BD-473 | 14,579 | `wood02_certified_12_of_12`, `wood02_flagged_12_of_12`, `wood02_zero_false_feasibility`, `wood02_tight_40_60_feasible`, `wood02_breach_70_70_refused_148`, `wood02_regret_needs_pointwise_dominance`, `wood02_cvar_needs_fixed_benchmark`, `wood02_fs2_cable_rows_bind_system_and_operability`, `wood02_measure_document_canonical`, `exact_enumeration_matches_checker`; e2e `bash e2e/gate_wood_02.sh` | none | none | WP-15a-01, WP-15a-10 |
| ff-bd-474-ntx5 | BD-474 | 17,836 | `raupach_ka`, `height_ratio_baseline_ka`, `no_cap_on_z0_or_d`, `refuse_only_d_ge_h_or_z0_le_0`, `baseline_invariant_under_thin_from_below`, `fs08_lower_density_more_failed_ba`, `fs08_new_edge_more_failed_ba`, `fs08_edge_outside_45_deg_no_factor`, `fs08_acclimation_returns_f_edge_to_1`, `fs08_wet_anchorage_more_failed_ba`, `fs08_defect_more_failed_ba`, `van_wagner_i0_formula`, `flame_length_formula`, `rothermel_reference_case`, `contrast_only_absolute_refused_402`, `modifier_paired_same_draw`, `modifier_evidence_at_most_estimated`, `contrast_refused_until_card_admitted`, `kill_phys_survives_34_of_41_no_inversion`, `kill_phys_fires_on_one_inversion`, `kill_phys_fires_on_33_of_41`, `kill_phys_fallback_on_40_cases`, `kill_phys_operating_curve`, `failed_ba_monotone`, `raupach_d_below_h`, `arm_swap_reciprocal`; e2e `bash e2e/risk_contrast.sh` | none | none | WP-11a-53 (cited), WP-11a-55 (cited), WP-11b-03 (cited), WP-11b-11 (cited), WP-11b-12 (cited), WP-15a-11, WP-15a-12, WP-15a-13 |
| ff-bd-475-hjhp | BD-475 | 18,387 | `destroyed_volume_routes_to_damage`, `degraded_volume_starts_clock`, `pine_warm_curve`, `pine_cool_curve`, `season_boundary`, `unmatched_rule_indeterminate`, `expired_lot_stays_in_custody`, `insurance_exclusions_first`, `insurance_formula_example`, `insurance_deductible_floor`, `insurance_unmodelled_order_indeterminate`, `loss_triple_never_netted`, `capacity_path_assumed_flip`, `calibrated_premium_refused_213`, `kernel_assumed_with_flip_margin`, `calibrated_kernel_refused_213`, `kernel_lag_effect_interval_ordered`, `five_channels_present`, `time_interval_is_s0`, `recovery_bounds`, `degrade_factor_monotone`, `exclusion_scope_irrelevance`; e2e `bash e2e/risk_salvage_insurance.sh` | none | none | WP-06a-30 (cited), WP-11b-03 (cited), WP-15a-14, WP-15a-15 |
| ff-bd-476-iuvx | BD-476 | 27,742 | `stock_and_flux_are_world`, `credits_buffer_leakage_fees_are_contract`, `additionality_is_sealed_counterfactual`, `real_counterfactual_refused_401`, `real_counterfactual_disclosure_refused_234`, `contract_class_is_weakest_input`, `contract_calibration_meet`, `real_shows_assumed_contract_amount`, `tc_tco2e_never_mix_109`, `carbon_templates_pass_noclaim_lint`, `planted_verified_wording_refused_491`, `quoted_untrusted_registry_text_exempt`, `carbon_verification_claim_always_false`, `fforest_carbon_on_m3_row`, `no_edge_into_carbon_from_below`, `carbon_contract_nine_headings`; e2e `bash e2e/carbon_typing.sh` | BD-476 → BD-348 (ff-bd-348-eslr, WP-10 M2 exit) | none | WP-11b-02 (cited), WP-15a-50, WP-15a-51, WP-15a-52, WP-15a-57 |
| ff-bd-477-f5s8 | BD-477 | 19,138 | `v5_1_pin_exact`, `v5_0_fixture_exact`, `row_digest_golden`, `date_literal_refused_527`, `inline_table_refused_527`, `multiline_string_refused_527`, `gate_unregistered_125`, `acr_ifm_v2`, `gate_pinned_unadmitted_125`, `gate_mixed_125`, `gate_admitted_single_edition_passes`, `valid_identity_is_not_admission`, `show_returns_pin`, `clock_rules_separate`; e2e `bash e2e/carbon_protocols.sh` | none | none | WP-15a-50, WP-15a-53, WP-15a-54, WP-15a-56, WP-15a-66 |
| ff-bd-478-s30u | BD-478 | 17,390 | `v5_1_unadmitted_refuses_125`, `unregistered_refuses_125`, `mix_rule_125`, `mix_stock_125`, `mix_buffer_125`, `mix_wood_product_125`, `mix_attestation_125`, `same_edition_control_passes_gate`, `output_family_is_contract_keyed_by_edition`, `class_is_weakest_input`, `calibration_meet_drift_wins`, `tco2e_only_via_constant`, `no_local_s0_types`; e2e `bash e2e/carbon_render.sh` | none | none | WP-15a-54, WP-15a-55, WP-15a-56, WP-15a-66 |
| ff-bd-479-d3en | BD-479 | 18,240 | `n_freeze_values`, `factor_is_unrounded`, `n_monotone_and_floor`, `nonpositive_c_pending`, `over_budget_pending`, `report_fields`, `pair_shares_scenario_draw`, `branch_ref_matches_bd046_golden`, `drawkey_absent_from_claims`, `pilot_production_disjoint`, `counterfactual_support_sealed`, `no_sealed_bytes_in_refusal`, `agent_branch_open_601`, `real_counterfactual_not_calibratable`, `gap_not_rewardable`; e2e `bash e2e/carbon_branch.sh` | none | none | WP-15a-57, WP-15a-58, WP-15a-67 |
| ff-bd-480-5xzb | BD-480 | 20,927 | `credit_triple_families`, `additional_sealed_only`, `reversal_triple_families`, `collapse_credit_triple_128`, `collapse_reversal_triple_128`, `integrity_gap_not_collapse`, `triples_without_render`, `card_leaves_no_counterfactual`, `pool_identity_exact`, `planted_residual_101`, `unbooked_harvest_711_not_101`, `plot_disagreement_215`, `mixed_allometry_113`, `hwp_weight_is_contract`, `sealed_class_from_true_cause`, `real_without_act_pending`, `real_with_act_registry`, `agent_cannot_set_real_class`, `avoidable_exposure_operator_liable`, `unavoidable_buffer_retired`, `one_liable_vintage`, `issuance_0_and_20_to_120`, `crediting_separate_from_permanence`, `retention_after_final_issuance`, `calendar_anniversary`, `transfer_retains_liability`, `last_issuance_correction_propagates`, `carbon_verification_claim_false_on_triple_and_reversal`, `reversal_templates_pass_noclaim`; e2e `bash e2e/carbon_triples.sh` | none | none | WP-15a-53, WP-15a-56, WP-15a-59, WP-15a-60, WP-15a-65, WP-15a-68 |
| ff-bd-481-2fif | BD-481 | 22,378 | `seed_rows_exact`, `row_digest_golden`, `date_or_inline_table_527`, `landbase_mismatch_119`, `disjoint_atoms_coexist`, `disjoint_interval_coexist`, `exclude_overlap_124_both_modes`, `constrain_passes_requirement`, `coexist_overlap`, `unlisted_non_timber_advisory_unknown`, `unlisted_non_timber_enforce_124`, `unresolved_digest_unknown`, `same_atom_carbon_carbon_124`, `conflicting_instruments_unknown_then_124`, `instrument_overrides_default`, `check_bundle_is_pure`, `dated_loi_optional`, `unsigned_terms_assertion_zero_cash`, `finite_reported_separately`, `water_credit_needs_contract`, `prepare_binds_tract_edition_instrument`, `mandate_release_refused`, `agent_prepares_cannot_release`; e2e `bash e2e/carbon_rights.sh` | none | none | WP-15a-56, WP-15a-61, WP-15a-62, WP-15a-63, WP-15a-69 |
| ff-bd-482-ciko | BD-482 | 16,655 | `oracle_positive_net_issuance`, `oracle_zero_stock_change`, `oracle_negative_net_reversal`, `oracle_buffer_hwp_boundary`, `control_mix_rule`, `control_mix_stock`, `control_mix_buffer`, `control_mix_wood_product`, `control_mix_attestation`, `control_unadmitted_v5_1`, `control_unregistered`, `writes_measure_doc`, `missing_measure_doc_240`, `dirty_tree_240`, `wrong_host_240`, `self_oracle_rejected`, `captured_by`; e2e `bash e2e/gate_carb_01.sh` | none | none | WP-15a-54, WP-15a-55, WP-15a-64 |
| ff-bd-483-i4g4 | BD-483 | 15,716 | `pool_frozen_before_pilot`, `n_frozen_per_case`, `pilot_disjoint`, `se_rule_per_case`, `over_budget_pending`, `nonpositive_c_pending`, `writes_measure_doc`, `ka_zero_gap_floor`, `ka_large_gap_relative`, `ka_heavy_tail_flagged`, `control_agent_open_601`, `control_real_cf_401`; e2e `bash e2e/gate_carb_02.sh` | none | none | WP-15a-57, WP-15a-58, WP-15a-64, WP-15a-67, WP-15a-70 |
| ff-bd-484-s5x7 | BD-484 | 15,072 | `fixed_p1_timber_hbu_124`, `fixed_p6_carbon_carbon_124`, `fixed_c1_timber_recreation_pass`, `fixed_c6_unlisted_advisory_unknown`, `fixed_l1_cross_landbase_119`, `iid_conflicts_all_124`, `iid_controls_all_pass`, `cp_bounds_computed`, `resolved_from_landbase_view`, `writes_measure_doc`, `always_124_fails_controls`, `never_124_fails_positives`, `ignores_interval_fails_c5`, `generator_replays_bitwise`; e2e `bash e2e/gate_carb_03.sh` | none | none | WP-15a-61, WP-15a-62, WP-15a-64, WP-15a-71 |
| ff-bd-485-3q15 | BD-485 | 16,218 | `consult_in_scope_token_writes_reference_only`, `consult_record_has_no_adequacy_field`, `consult_missing_token_refused_410`, `consult_wrong_nation_token_refused_410`, `consult_out_of_scope_token_refused_410`, `consult_expired_token_refused_410`, `consult_revoked_token_refused_410`, `consult_real_nation_name_refused_266`, `ocap_label_survives_join`, `reference_only_never_archived`, `refusal_410_row_unchanged`, `verb_row_parity`, `no_join_without_token`, `token_irrelevant_for_non_sovereign`; e2e `bash e2e/obligations_consult.sh` | none | none | WP-11b-02 (cited), WP-11b-03 (cited), WP-15a-16, WP-15a-17 |
| ff-bd-486-13o6 | BD-486 | 11,899 | `sov01_absent_token_all_ops_410`, `sov01_wrong_nation_all_ops_410`, `sov01_expired_all_ops_410`, `sov01_revoked_all_ops_410`, `sov01_positive_hash_locator_only`, `sov01_derivative_chain_keeps_ocap`, `sov01_cache_and_export_paths`, `sov01_counts_reported`, `sov01_bound_arithmetic`, `dag_generator_deterministic`, `dag_generator_strata_allocation`, `relabel_non_sovereign_nodes`; e2e `bash e2e/gate_sov_01.sh` | none | none | WP-15a-01, WP-15a-16, WP-15a-18 |
| ff-bd-487-xobx | BD-487 | 18,317 | `field_import_conservation`, `field_import_unique_partition`, `unknown_field_unregistered`, `bad_gross_tare_109`, `bad_measurement_109`, `missing_dialect_260`, `proposed_dialect_still_260`, `unlisted_version_quarantined`, `over_cap_261`, `bad_dialect_row_218`, `untrusted_never_in_controls`, `correction_supersedes_by_row_id`, `proposal_is_assertion`, `random_csv_conservation`, `column_order_invariance`; e2e `bash e2e/field_import.sh` | none | none | WP-12-03 (cited), WP-15a-19, WP-15a-20 |

OPEN-B3 ids are B3D-WP-… requests. "(cited)" marks an open request that another lane filed; I cited it instead of filing a duplicate.

## Lead decisions folded in

Each bead's Pinned specifics states every decision below as `LEAD DECISION <id>`, with the decided content.

`b3_route.py --lane WP-15a` listed 3 routed rows, all folded in:

- BD-470: B3D-WP-04-88. No change; it inherits BD-146's record rule.
- BD-479: B3D-WP-01a-51. It consumes the S0 BranchSpec and DrawKey, and the draw stays sealer-only.
- BD-485: B3D-WP-03-23. It reuses the 410 row unchanged and adds no refusal row.

Other decisions folded in, by bead:

- BD-470: 03-20, 04-13, 04-15, 04-17, 04-29, 04-39, 04-47, 04-54, 04-69, 04-70, 04-86, 04-87, 04-89.
- BD-471: 04-29.
- BD-472: 04-29, 04-39, 04-69, 04-70.
- BD-473, BD-483, BD-484: LEAD-09, 08-02.
- BD-475: 07a-28.
- BD-476: 00-03, 01a-51, 01a-65.
- BD-478, BD-480: 01a-65.
- BD-482: LEAD-09, 08-02, 00-12.
- BD-485: 03-06, 03-23.
- BD-486: LEAD-09, 08-02, 03-23.
- BD-487: 03-16, 03-20, 03-55, 03-64.

The 3 routed rows are still `pending` in `ROUTED.tsv`. That is a shared file this lane does not edit, so the lead may want to run `b3_route.py --done WP-15a`.

## Handoffs

### Requests filed by this lane (01–21)

- Lead — B3D-WP-15a-01: primary ClaimType, scope and alpha for GATE-WOOD-02 (BD-473) and GATE-SOV-01 (BD-486). BD-007 (WP-00) seeds neither row.
- Lead and WP-15b (BD-543) — B3D-WP-15a-02 (contradiction): §33.8 makes BD-543 the FS-2 FMT-LB-1 compile/promote owner, but BD-470's done_when makes it BD-470.
- WP-15b (BD-543) — B3D-WP-15a-03: FS-2 FMT-LBSRC-1 basket contents.
- WP-04 (BD-127) — B3D-WP-15a-04: FS-2 edition fields that TopologyEdition lacks: the 10 m CableCandidate subgrid, fragmented_bound, min_positional_accuracy_mm and labels.
- Lead — B3D-WP-15a-05: BCCrown event layers for the FS-2 BET-LB-1 replay: kinds, dedupe, order and window. B3D-WP-04-88 covers LCMS and MTBS only.
- WP-17 (BD-683, BD-670) — B3D-WP-15a-06 (contradiction): BD-470 and BD-683 both own SchemaEvolutionContract. Also open: the additive-v2 mechanics and the BET-GROW-6 falsifier form.
- Lead or wood maintainer — B3D-WP-15a-07 (OWNER ACTION for values): $ and productivity sources for the cable and tethered cards, RefClass/eps and region codes.
- Lead — B3D-WP-15a-08: slope ValidityBox axis encoding, ceilings, tethered machines, and the card-digest field in the woodflow receipt (BD-471, BD-472).
- Lead — B3D-WP-15a-09: the FS-2 ScheduleProblem instance for BD-472.
- Lead — B3D-WP-15a-10: the GATE-WOOD-02 manifest of 24 instances, and what "flagged" means.
- WP-11a (BD-351, BD-352) — B3D-WP-15a-21: how a multi-stand HarvestUnit maps to a TerrainClass, and how Indeterminate is represented in `ScheduleProblem.operability`.
- Lead or hazard maintainer (OPEN-RISK-7) — B3D-WP-15a-11: the contrast input card's format, home, admission and values, plus the FS-08 fixtures and reference cases (BD-474).
- Lead — B3D-WP-15a-12: the Rothermel formulation, FBFM40 table, fire-weather inputs, canopy fuels and fire outcome measurand (BD-474).
- WP-11a (BD-367) — B3D-WP-15a-13: KILL-RISK-PHYS mechanics (scale, in-band test, sign inversion, sealing) and the KillAssessment record form. Related: B3D-WP-11a-53 (open) on where the 41-case table lives.
- WP-15b (BD-804) — B3D-WP-15a-14: the field that declares insurance application order, the type of `--retention R`, and the basis of the remaining limit.
- Lead — B3D-WP-15a-15: the hazard-side salvage epoch record and its §27 hand-off, route and crew eligibility, the DegradeRule matching keys, the K1→K2 read, and the M3 fixture values for kernels, terms and CapacityPath (OWNER ACTION).
- WP-01a (BD-030) — B3D-WP-15a-16: the Nation-issued sovereign token: type, verification, scope, expiry, revocation and synthetic issuance (BD-485, BD-486).
- WP-11b (BD-803) — B3D-WP-15a-17: the consult verb's inputs, ConsultationRecord persistence and format, the mirror-role 266 scan path, and the FMT-VERBS-1 row values.
- Lead — B3D-WP-15a-18: the GATE-SOV-01 provenance-DAG generator, its strata, and the unit n counts.
- WP-03 (BD-097) and WP-12 (BD-402) — B3D-WP-15a-19: how ImportReport maps to QuarantineReport, RowRef derivation, UNREGISTERED columns, whether 109 and drift are row-level or file-level, and how the K2 fforest-field crate reaches ingest quarantine.
- WP-15b (BD-488, BD-490) — B3D-WP-15a-20: the frozen synthetic M3 field dialect rows and fixtures, and the observation form (OWNER ACTION). Related: B3D-WP-12-03 (open).

### Lead items from the fork's carbon work

- B3D-WP-11b-02 (cited): please extend it to fforest-carbon (BD-476, BD-582) and fforest-obligations (BD-485). It covers CONTRACT.md "Verbs and gates" sections that cite verbs registered later.
- Gate-run scope strings proposed under B3D-LEAD-09 (3): GATE-CARB-01 `car_fpp_v5_1`, GATE-CARB-02 `sim:carbon-branch-pool`, GATE-CARB-03 `rights_compat`. Request 01 covers GATE-WOOD-02 and GATE-SOV-01.
- Requests 50–71 are with the lead:
  - unpinned: 50, 51, 53, 54, 55, 59–62 and 64–71;
  - unowned: 52, 56, 58 and 63;
  - layer: 57.

### Other WPs

- WP-15b:
  - BD-582: the handler split (request 56).
  - BD-494: the case pool (request 58). BD-494 records the KILL-CARB-RENDER assessment, citing BD-482's Fail record.
  - BD-494: consumes BD-474's KILL-RISK-PHYS record for BET-RISK-1 and BET-RISK-2.
  - BD-498: the GATE-SEAL-01 rerun must cover the carbon branch sealer job (request 57).
- WP-07 (sealer): the carbon branch sealer job, and how pilot and production draws are derived (request 57).
- WP-12 (BD-392): the carbon-enrolment action class row and its intent schema (request 63).
- WP-11 (BD-382): requirement rows for the Constrain defaults (request 61), and the carbon-permanence obligation revision (request 60).
- WP-06 (§20/§26):
  - reading the carbon card leaves and CarbonClockSet (requests 59 and 60);
  - if request 59 (a) is accepted, either add BD-480 → BD-229 (the WP-06 exit), or move the K4 adapter test to BD-481, which already reaches BD-229.

### TSV corrections made in this lane

- Request 66: plan_lines 15023 → 12749.
- Request 70: plan_lines 12432 → 12701.
- Request 57: beads now include BD-476.

## br_check

I flushed with `br sync --flush-only --json` (639 issues exported, errors []), then ran `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-15a/check.md`.

- Workspace total: `br_check: problems=248 (fidelity 1, structure 247); issues=639 tasks=618 plan_beads=618 phase=B3`.
- Rows naming BD-470…BD-487 or their br ids: **0**.
- The other problems are on other lanes' beads that are still in progress, such as BD-420…BD-443.
- `br dep cycles`: 0.

I ran no cargo or git, and deleted no file or issue.
