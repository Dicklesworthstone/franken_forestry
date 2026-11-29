# B3 apply pass, lane WP-08

Lane WP-08 (forecasting, calibration and the forecast verbs) folded every lead decision that touches its 33 beads (BD-270, BD-271, BD-272, BD-273, BD-274, BD-275, BD-276, BD-277, BD-278, BD-279, BD-280, BD-281, BD-282, BD-283, BD-284, BD-285, BD-286, BD-287, BD-288, BD-289, BD-290, BD-291, BD-292, BD-293, BD-294, BD-295, BD-296, BD-299, BD-560, BD-650, BD-735, BD-770, BD-880). The register is `planning/beads/B3_DECISIONS.md` (batches WP-08, LEAD-13, WP-06, WP-07, WP-09 and WP-00F, plus the cross-lane rows the routing names).

- **Route rows:** `python3 -I planning/tools/b3_route.py --lane WP-08` gave 219 rows over 33 beads at the last run, and all 219 are applied. They cite 98 distinct request ids, each with a register entry.
  The routing was re-run twice during the pass, as the coordinator asked after the lead applied other lanes:
  - after the WP-06 and WP-09 apply, 5 rows were new: BD-270 06b-01; BD-286 06a-39; BD-290 06b-01; BD-295 06b-01; BD-770 09-26;
  - after the WP-00F batch, 2 rows were new: BD-270 00F-b; BD-296 00F-a.
  Each bead touched by a new row was re-read with `br show`, rebased on br's current text and re-applied.
- **Cited requests:** every `OPEN-B3` id a WP-08 bead cited has a register entry, and all are folded. No bead keeps an `OPEN-B3` line or the `open-b3` label.
- **Open requests:** B3D-WP-02b-27 (how a human produces and commits a signed HumanAct) has no register entry. No WP-08 bead cited it as `OPEN-B3`. BD-276 and BD-770 name it in Considerations as still open, and say they do not wait on it: their tests build signed HumanAct fixtures with injected `registries/human_keys.toml` rows.
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-08/apply/`:
  - `cur/` holds each bead's base text. `*.v1.*` and `*.v2.*` are earlier bases kept when a bead was rebased;
  - `patches/` (lead agent) and `fpatches/` (fork) hold the edit scripts, and `new/` holds the built sources;
  - `out/` holds what was applied, and `now/`, `now2/`, `now3/` and `now4/` are br snapshots (`now4/` is final);
  - `tools/patch.py` builds and checks, `tools/apply.py` applies and verifies, and `tools/report.py` wrote this file;
  - `apply_log.jsonl`, `check_apply.md`, `route_v1.txt`, `route.txt` and `route_v3.txt` are the logs;
  - `plan_now.md`, `plan_now2.md` and `plan_now3.md` are the plans the provenance cites.
- One fork sub-agent applied group B (BD-276 to BD-285, BD-289, BD-296, BD-560, BD-770 and BD-880). The lead agent applied the rest and re-applied the beads that the later routings touched.

## Method (every bead)

- Pinned specifics gained a `LEAD DECISION <req_id>: …` line with the exact decided content for every request the bead cited in an `OPEN-B3` line, and for every route row. Where Scope already holds the full content, the Pinned line names the decision and points to the Scope item, so the 40 KB limit is kept without dropping values.
- Each cited `OPEN-B3` line was removed, along with the "Open decision rows" and "Requests" blocks in Considerations. Sentences that said a value was open now state the decided value.
- Scope, Interfaces, Tests and the "Added by B3" acceptance were updated to match. Every decided refusal code has a named test, and every decided hook has a signature and an implementer.
- Owner items are written as "Owner input required before …" in Considerations. The gate stays Pending or fail-closed, and that acceptance item stays unmet.
- The acceptance prefix is br's current done_when, kept unchanged. For BD-299 and BD-770 the in-text prefix was re-synced to br.
- Provenance cites each register id and plan edit with its line in the assembled plan it came from:
  - `plan_now` sha256 `3fa32679552ea1d013c973b89704d7d037ac6ea2b9c394222082fbd50e00e178` (start of pass);
  - `plan_now2` sha256 `d7d06e9f231749b6a6ad410823812cb16ac295dbbef2e5e92cc351ab380ea41f` (after the WP-06 apply);
  - `plan_now3` sha256 `359f0ced0364ef0232a0df9030d87aeea1b36f737645e56c98000ea27c92ff7a` (after WP-00F).
  The plan_final sha line is kept.
- Each bead was applied with `br update <id> --description-file … --acceptance-criteria … --add-label b3 --remove-label open-b3 --no-auto-import --no-auto-flush --json`. Before each update the tool compared br with the base snapshot, and `br show` was re-run for every bead re-applied after a later routing. A re-read after each update confirmed that the description and acceptance are byte-equal to the files.
- No cargo, no git, and no file deleted. Scratch lives on `$BUILD_SSD/tmp/brconv/b3/WP-08/apply/`.

## Per bead

"Folded" lists the `OPEN-B3` ids the bead cited (B3D-WP-…). "Route rows" lists the b3_route rows applied. Bytes are the final description sizes in br.

| Bead | br id | Folded (cited OPEN-B3) | Route rows applied | OPEN-B3 left | Label state | Bytes |
|---|---|---|---|---|---|---|
| BD-270 | ff-bd-270-3ir1 | 00-12, 00-15, 02a-23, 02b-14, 08-03, 08-08, 08-09, 08-10, 08-11, 08-12, 08-18, 08-94 | 9: 08-08, 08-09, 08-10, 08-11, 08-12, 08-18, 08-94, 06b-01, 00F-b | 0 | open-b3 removed | 39969 |
| BD-271 | ff-bd-271-kcoj | 00-15, 02a-02, 03-44, 05a-20, 05a-21, 05a-22, 08-03, 08-08, 08-13, 08-14, 08-15, 08-16, 08-63 | 6: 08-08, 08-13, 08-14, 08-15, 08-63, 08-94 | 0 | open-b3 removed | 30994 |
| BD-272 | ff-bd-272-q8qi | 00-12, 00-13, 00-15, 02a-23, 02b-11, 02b-14, 05a-22, 08-02, 08-03, 08-13, 08-14, 08-16 | 5: 08-02, 08-13, 08-14, 08-16, 08-94 | 0 | open-b3 removed | 23099 |
| BD-273 | ff-bd-273-nh9v | 05b-03, 08-01, 08-20, 08-21, 08-23, 08-35 | 5: 08-01, 08-20, 08-21, 08-23, 08-35 | 0 | open-b3 removed | 32815 |
| BD-274 | ff-bd-274-c3tn | 02a-08, 08-01, 08-06, 08-07, 08-22, 08-23, 08-24, 08-25, 08-26, 08-27, 08-29, 08-61, 08-84 | 10: 08-01, 08-06, 08-07, 08-22, 08-23, 08-24, 08-25, 08-26, 08-27, 08-51 | 0 | open-b3 removed | 39992 |
| BD-275 | ff-bd-275-ipex | 08-01, 08-06, 08-21, 08-22, 08-28, 08-31, 08-84 | 5: 08-06, 08-21, 08-22, 08-28, 08-31 | 0 | open-b3 removed | 24058 |
| BD-276 | ff-bd-276-6ngb | 02a-02, 02a-07, 08-01, 08-24, 08-58, 08-59, 08-60, 08-61, 08-62 | 8: 08-01, 08-24, 08-58, 08-59, 08-60, 08-61, 08-62, 02b-26 | 0 | open-b3 removed | 39993 |
| BD-277 | ff-bd-277-m2dn | 02a-08, 02a-26, 03-11, 08-01, 08-20, 08-21, 08-23, 08-32, 08-33, 08-34, 08-35, 08-36, 08-37, 08-42, 08-47, 08-51, 08-65, 08-66 | 16: 08-01, 08-20, 08-21, 08-23, 08-32, 08-33, 08-34, 08-35, 08-36, 08-46, 08-47, 08-49, 08-50, 08-51, 08-55, 08-66 | 0 | open-b3 removed | 39833 |
| BD-278 | ff-bd-278-wpoa | 08-33, 08-38, 08-43 | 4: 08-01, 08-33, 08-38, 08-43 | 0 | open-b3 removed | 19468 |
| BD-279 | ff-bd-279-tlj8 | 08-35, 08-37 | 2: 08-35, 08-37 | 0 | open-b3 removed | 16909 |
| BD-280 | ff-bd-280-apw8 | 02a-02, 02a-08, 02a-26, 08-36, 08-39, 08-62 | 4: 02a-26, 08-36, 08-39, 08-62 | 0 | open-b3 removed | 22551 |
| BD-281 | ff-bd-281-qqe7 | 01a-55, 02a-02, 03-11, 08-01, 08-33, 08-41, 08-43, 08-44, 08-45, 08-64 | 5: 08-01, 08-33, 08-43, 08-44, 08-45 | 0 | open-b3 removed | 38248 |
| BD-282 | ff-bd-282-q5fe | 02a-13, 02b-12, 08-32, 08-40, 08-42, 08-47, 08-65 | 5: 02b-12, 08-40, 08-42, 08-47, 08-65 | 0 | open-b3 removed | 20395 |
| BD-283 | ff-bd-283-bob2 | 01a-49, 02a-08, 08-01, 08-03, 08-26, 08-27, 08-34, 08-39, 08-42, 08-46, 08-47, 08-48, 08-49, 08-50, 08-62, 08-63, 08-66, 08-80 | 12: 08-01, 08-03, 08-26, 08-27, 08-34, 08-39, 08-46, 08-47, 08-48, 08-49, 08-50, 08-66 | 0 | open-b3 removed | 39996 |
| BD-284 | ff-bd-284-vyj9 | 02a-02, 08-01, 08-50 | 3: 08-01, 08-50, 08-51 | 0 | open-b3 removed | 20057 |
| BD-285 | ff-bd-285-8g02 | 02a-26, 03-12, 08-01, 08-21, 08-22, 08-23, 08-24, 08-29, 08-34, 08-36, 08-38, 08-39, 08-44, 08-51, 08-52, 08-53, 08-54, 08-58, 08-61, 08-66, 08-68 | 16: 08-01, 08-21, 08-22, 08-23, 08-24, 08-29, 08-34, 08-36, 08-38, 08-39, 08-44, 08-51, 08-52, 08-53, 08-54, 08-58 | 0 | open-b3 removed | 39982 |
| BD-286 | ff-bd-286-7xzp | 01a-49, 06a-39, 08-01, 08-27, 08-38, 08-48, 08-55, 08-56, 08-57, 08-61 | 9: 08-01, 08-27, 08-38, 08-48, 08-55, 08-56, 08-57, 08-61, 06a-39 | 0 | open-b3 removed | 35808 |
| BD-287 | ff-bd-287-ryv9 | 02b-12, 08-03, 08-42, 08-63, 08-94 | 4: 08-03, 08-42, 08-63, 08-94 | 0 | open-b3 removed | 22813 |
| BD-288 | ff-bd-288-c1xb | 00-12, 00-13, 00-15, 02b-11, 08-02, 08-04, 08-46, 08-80, 08-81 | 6: 08-02, 08-04, 08-46, 08-80, 08-81, 08-94 | 0 | open-b3 removed | 27419 |
| BD-289 | ff-bd-289-qkfx | 02a-13, 02b-12, 03-09, 03-11, 08-01, 08-20, 08-32, 08-34, 08-36, 08-37, 08-40, 08-54, 08-58, 08-64, 08-65, 08-66, 08-68, 08-70, 08-86 | 14: 03-09, 03-10, 08-01, 08-20, 08-32, 08-34, 08-37, 08-51, 08-58, 08-64, 08-65, 08-66, 08-68, 08-70 | 0 | open-b3 removed | 39921 |
| BD-290 | ff-bd-290-60bo | 02a-16, 06b-01, 08-67 | 2: 08-67, 06b-01 | 0 | open-b3 removed | 23932 |
| BD-291 | ff-bd-291-gwig | 00-12, 00-13, 00-15, 02a-13, 02b-11, 02b-12, 02b-14, 03-11, 08-02, 08-70, 08-71, 08-72 | 4: 08-02, 08-70, 08-71, 08-72 | 0 | open-b3 removed | 35803 |
| BD-292 | ff-bd-292-2wfn | 02a-02, 07a-02, 08-01, 08-02, 08-31, 08-82, 08-83, 08-84 | 4: 08-01, 08-82, 08-83, 08-84 | 0 | open-b3 removed | 30059 |
| BD-293 | ff-bd-293-b0qh | 00-12, 00-13, 00-15, 02b-11, 08-02, 08-05, 08-31, 08-55, 08-61, 08-82, 08-83, 08-84, 08-85 | 6: 08-02, 08-55, 08-82, 08-83, 08-84, 08-85 | 0 | open-b3 removed | 31463 |
| BD-294 | ff-bd-294-zr9r | 00-12, 00-13, 00-15, 02b-11, 02b-14, 08-02, 08-05, 08-61, 08-82, 08-83, 08-84, 08-85, 08-86 | 5: 08-02, 08-82, 08-83, 08-84, 08-85 | 0 | open-b3 removed | 28240 |
| BD-295 | ff-bd-295-jyr6 | 06b-01, 08-05, 08-83, 08-84, 08-86 | 4: 08-83, 08-84, 08-86, 06b-01 | 0 | open-b3 removed | 23534 |
| BD-296 | ff-bd-296-okud | 00-12, 00-13, 00-15, 02b-11, 02b-14, 08-02, 08-10, 08-51, 08-73, 08-74, 08-75, 08-76, 08-77, 08-78, 08-79 | 11: 08-02, 08-10, 08-51, 08-73, 08-74, 08-75, 08-76, 08-77, 08-78, B3D-LEAD-13, 00F-a | 0 | open-b3 removed | 39955 |
| BD-299 | ff-bd-299-tion | 00-12, 00-13, 00-15, 08-02, 08-03, 08-04, 08-05, 08-63, 08-69 | 4: 08-02, 08-03, 08-04, 08-05 | 0 | open-b3 removed | 32151 |
| BD-560 | ff-bd-560-c0xu | 05a-41, 08-73, 08-74, 08-77, 08-78, 08-79 | 5: 08-01, 08-77, 08-78, 08-79, B3D-LEAD-13 | 0 | open-b3 removed | 33633 |
| BD-650 | ff-bd-650-g35y | 08-01, 08-06, 08-07, 08-26, 08-28, 08-29, 08-30, 08-52 | 7: 08-01, 08-06, 08-07, 08-26, 08-28, 08-29, 08-30 | 0 | open-b3 removed | 28750 |
| BD-735 | ff-bd-735-rgki | 02b-10, 08-03, 08-08, 08-09, 08-15, 08-17, 08-18, 08-19 | 6: 08-08, 08-09, 08-15, 08-17, 08-18, 08-19 | 0 | open-b3 removed | 28680 |
| BD-770 | ff-bd-770-bzll | 08-46, 08-54, 08-58, 08-59, 08-60, 08-61, 08-66, 08-68, 08-69 | 10: 08-46, 08-58, 08-59, 08-60, 08-61, 08-66, 08-68, 08-69, 02b-26, 09-26 | 0 | open-b3 removed | 30649 |
| BD-880 | ff-bd-880-dk1m | 02a-13, 03-11, 03-46, 03-48, 03-49, 08-41, 08-43 | 3: 08-01, 08-41, 08-78 | 0 | open-b3 removed | 26429 |

That is 219 route rows. All descriptions are 16,909–39,996 bytes.

### Tests added for decided codes, hooks and rules (by bead)

These are the test names in each final Tests section that were not in the bead's pre-pass text.

- **BD-270:** `addendum_approver_is_prior_author_240`, `addendum_approver_not_human_240`, `addendum_humanact_unverified_247`, `addendum_new_alpha_or_run_or_draw_240`, `addendum_no_ledger_import`, `addendum_real_act_325`, `addendum_study_from_prior_result`, `addendum_valid_exports_once`, `advcase_key_unresolved_240`, `definition_at_record_commit`, `fallback_without_bead_needs_decision_entry`, `fired_means_confirmed_harmful`, `gate_row_decoder_golden`, `imported_gate_sub_01_revalidates`, `kill_export_armed_kill_240`, `kill_export_dir_mismatch_240`, `kill_export_disposition_not_entry_240`, `kill_export_name_mismatch_240`, `kill_export_revalidates`, `kill_export_superseded_hidden`, `kill_export_support_unresolved_240`, `m0_seal_transcript_witness_ok`, `new_assurance_pass_without_domain_240`, `run_number_gap_240`, `study_gate_without_study_result_240`, `support_context_and_band`.
- **BD-271:** `capture_errors_have_no_code`, `inputs_outputs_contexts`, `manifest_entry_fields`, `replay_tolerance_from_manifest`, `repro_output_not_a_capture`, `roots_json_enumeration`, `seeds_json_shape`, `self_oracle_workspace_command_exit_8`, `tool_without_sha_malformed_exit_8`.
- **BD-272:** `coverage_from_roots_json`, `scan_detects_lab_generator`, `scan_finding_fails_without_code`, `scan_rule_matches_check_allowlist`.
- **BD-273:** `auction_status_p_exact`, `log_diagnostic_scope`, `quantiles_interval_exact_level_only`, `supported_pairs_matrix`, `width_none_unsupported`.
- **BD-274:** `aoa_computation_rules`, `conformal_min_calibration_from_contract`, `lifted_race_and_drift_unreferenced`, `monitor_key_drift_digest`, `order_and_scope_is_study_digest`, `pure_fold_refold_equal`.
- **BD-275:** `cal_gates_philox_port_bands`, `fixture_v_stream_layout`.
- **BD-276:** `case_id_golden`, `catch_all_bound_at_open`, `close_bad_signature_247`, `close_missing_key_row_247`, `close_outside_window_247`, `close_real_world_325`, `close_verified_human_succeeds`, `close_wrong_subject_or_scope_refused`, `illegal_transitions_refuse_110`, `invcase_record_golden`, `rearm_links_prev`, `scan_alarms_armed_implicit`, `scan_alarms_skips_diagnostic`, `supersede_via_derive`, `supplied_debit_mismatch_490`, `unknown_member_490`.
- **BD-277:** `fill_from_study_221`, `gate_eligible_computed`, `normalized_width_unbounded_239`, `predicate_table_239`, `public_tenant_golden`, `register_unrostered`, `status_p_rules_239`, `study_agent`, `study_agent_330`, `study_commit`, `study_cut_rules`, `study_id_golden`, `study_record_golden`, `study_resolution_by_roster`, `study_second_body_223`, `window_differs_from_target_218`.
- **BD-278:** `first_publication_earliest_covering_import`, `registration_after_imported_publication_refuses_222`, `wording_boundary_nowcast`.
- **BD-279:** `baseline_author_needs_no_baseline`, `non_pairable`, `non_pairable_baseline_refuses_224`, `persistence_dirac_basis_not_in_cas_refuses_239`, `seasonal_naive`, `seasonal_naive_dirac_one_season_earlier`, `seasonal_token_maps_to_seasonal_naive`.
- **BD-280:** `corrected_is_separate_segment`, `execution_manifest_digest_golden`, `execution_not_admitted_refuses_229`, `forecaster_registered_once_before_first_forecast`, `legacy_segment_rejected_by_type`, `manifest_mismatch`, `manifest_mismatch_refuses_229`, `pool_v1_record`, `pooling_rule_digest_golden`, `v1_record_never_pools_229`.
- **BD-281:** `award_priced_conditional_claim`, `expected_lag_never_written_to_available`, `final_revision_none_in_lag_selects_first`, `first_is_bd278_first_publication`, `outcome_claim_committed_before_resolution`, `question_maps_to_series_row`, `restated_k_tiebreak_by_snapshot_id`, `void_withdrawal_outcome_is_status_claim`.
- **BD-282:** `bootchain_import_uses_bootreceipt_at`, `eval_outcome_info_set`, `gate_eligible_reused_from_bd068`, `info_set_resolves_own_study_225`, `input_after_cut`, `input_newer_than_cut_225`, `manifest_is_anchor_digest`, `no_eligibility_writer`, `replay_batch`, `replay_batch_ineligible_225`.
- **BD-283:** `admission_reads_study_record`, `calcert_closed_ends_inclusive`, `calcert_expires_at`, `calcert_metric_digest_and_scope`, `diagnostic_alarm_does_not_suspend`, `fixed_n_cert_on_anytime_study_230`, `manifest_mismatch_ineligible_229`, `projected_unknown_at_zero_rate`, `required_n_from_archive`.
- **BD-284:** `late_registration_offered_as_prospective_228`, `regime_read_from_study_record`, `vintage_split_id_golden`.
- **BD-285:** `empty_unit_refuses_218`, `manifest_mismatch_refuses_229`, `partition_cut_rules`, `projection_supported_pairs`, `rank_audit_monitor_digest`, `rearm_epoch_starts_at_one`, `resolution_via_resolve1`, `resume_refold_mismatch_219`, `score_any_principal`, `score_returns_p8_bytes`, `score_row_values`, `scored_candidate_only`, `unbounded_domain_constant_span`, `unresolved_unit_advances_at_zero`, `v1_pool_refuses_229`, `wording_class`.
- **BD-286:** `after_settlement_scans_alarms`, `colour_evidence_from_verified_only`, `no_sign_type_import`, `refusal_248_row_fields`, `suspension_at_read_time`, `weights_recomputed_from_receipts`, `wording_classes`.
- **BD-288:** `audit_overreach_separate`, `audit_projected_date`, `audit_skill_sentence_input`, `live01_seeded_row`, `mde_uses_n_resolved`, `power_none_descriptive`, `report_keys_golden`, `rho_hat_live_upper_frozen`.
- **BD-289:** `archive_digest_not_capture_218`, `bad_token_218`, `baseline_other_question_224`, `baseline_recognition`, `bootreceipt_manifest_golden`, `due_overdue_rules`, `import_binds_study`, `import_forecast_id_public_tenant`, `import_records_layout`, `info_set_unsnapshotted_225`, `info_unsnapshotted`, `neg_bad_token`, `register_auction_live`, `register_auction_status_p_239`, `register_fills_from_study`, `register_no_study`, `register_no_study_221`, `register_public_tenant`, `register_witness_plain_head`, `study_commit`, `verbs_return_p8_bytes`.
- **BD-290:** `ambiguous_package_flagged`, `checker_takes_bytes_only`, `close_reason_output`, `decision_entry_form`, `kill_assessment_export`, `no_owner_act`, `no_owner_act_applies_fallback`, `outcome_mapping`, `switch_binds_later_registrations_only`.
- **BD-291:** `fcst01_anchor_indeterminate_pending`, `fcst01_anchor_pending_pending`, `fcst01_auction_needs_both_streams`, `fcst01_cutoff_start_plus_42d`, `fcst01_family_map`, `fcst01_gate_eligible_from_bd068`, `fcst01_later_anchor_pass_new_run`, `fcst01_no_start_instant_pending`, `fcst01_record_fields`, `fcst01_sla_results_rows`.
- **BD-292:** `cal_arm_foil_typed`, `cal_plan_digest_context`, `cal_plan_suite_digests`, `cal_plan_world_source`, `cal_result_codec_golden`.
- **BD-293:** `cal01_duplicate_or_surplus_world_218`, `cal01_foil_leg_alone_fails`, `cal01_gym_weights_from_receipts`, `cal01_missing_measure_doc_240`, `cal01_row_values`, `cal01_unrun_campaign_pending`.
- **BD-294:** `cal02_bead_is_plan_id`, `cal02_missing_measure_doc_240`, `cal02_null_roster_two_targets`, `cal02_plan_digest_bound`, `cal02_row_values`, `cal02_sharpness_mean_of_ratios`, `cal02_stated_totals_match`.
- **BD-295:** `kill_cal1_assessment_export`, `kill_cal1_close_reason_output`, `kill_cal1_decision_entry_form`, `kill_cal1_fired_lane_diagnostic_paths`, `kill_cal1_lane_choice`, `kill_cal1_lane_shape_first_24_units`, `kill_cal1_outcome_mapping`, `kill_cal1_suite_matches_cal02`, `scan_alarms`.
- **BD-296:** `fcst02_addendum_new_spend_240`, `fcst02_addendum_unapproved_not_imported`, `fcst02_addendum_verdict_and_assessment`, `fcst02_named_segment_only`, `fcst02_outcome_orientation`, `fcst02_record_bead_is_plan_id`, `fcst02_scope_per_state`, `fcst02_study_result_row`.
- **BD-299:** `gate_rows_claims`.
- **BD-560:** `fia_rotation_pin_p8_golden`, `fia_slot_outcome_p8_golden`, `outcome_snapshot_fields`, `question_fields_per_slot`, `roster_snapshot_fields`, `rotation_pin_missing_pending`, `secret_never_staged`, `slot_derive_key_kat`, `slot_key_differs_from_pair_keys`, `slot_outside_roster_110`, `state_qualifies_at_300`.
- **BD-650:** `certifying_crossings_only`, `fixture_stream_layout`, `material_blob_layout`, `monitor_digest_input`, `monitor_key_drift_digest`.
- **BD-735:** `advcase_layout_and_vocab`, `advcase_subdigest_contexts`, `reviewer_independent`.
- **BD-770:** `close_row_runs_as_human`, `investigate_close_bad_signature`, `investigate_close_bad_signature_247`, `investigate_close_missing_key_247`, `investigate_close_real_world_325`, `investigate_close_twice_110`, `investigate_close_window_247`, `investigate_close_wrong_subject_247`, `investigate_open_no_alarm`, `investigate_open_no_alarm_110`, `investigate_open_probe`, `lanes_date_unknown_at_zero_rate`, `lanes_reads_study_record`, `lanes_unknown_lane_110`, `monitor_show_selectors`, `rows_values_decided`.
- **BD-880:** `fia_gate_snapshots`, `fia_gate_snapshots_import_as_ordinary`, `human_other_role_refuses_330`, `other_role`, `unregistered_source`, `unregistered_source_refuses_258`, `witness_set_in_staged`.

## Edges

- Added: BD-281 → BD-278 (ff-bd-281-qqe7 depends on ff-bd-278-wpoa), by the fork for B3D-WP-08-43 (BD-281 reads BD-278's wording). It was checked as not already reached, and was added with `br dep add … --no-auto-import --no-auto-flush --json`.
- No other edge was added. Every other producer a folded decision names is already an ancestor (reach.py), or the bead consumes it as information without an edge, as its Considerations say.

## Owner items (kept unmet, fail-closed)

- BD-276: Owner input required before any real close (B3D-WP-02b-26).
- BD-277: Owner input required before any powered study (B3D-WP-08-46).
- BD-277: Owner input required before GATE-FCST-03's study is designed (B3D-WP-08-51).
- BD-283: Owner input required before any lane is admitted (B3D-WP-08-46).
- BD-288: Owner input required before any real lane can be admitted (B3D-WP-08-46, OPEN-FCST-2, owner queue).
- BD-289: Owner input required before BD-289's import (B3D-WP-03-11).
- BD-289: Owner input required before the week-6 check (B3D-WP-08-70).
- BD-289: Owner input required before GATE-FCST-03's study is designed (B3D-WP-08-51).
- BD-290: Owner input required before the M0-end cut (B3D-WP-08-67, owner queue).
- BD-291: Owner input required before GATE-FCST-01's M0 run (B3D-WP-08-70, owner queue).
- BD-291: Owner input required before BD-289's import (B3D-WP-03-11).
- BD-292: Owner input required before BD-260 and BD-261 start the GATE-CAL campaign (B3D-WP-08-82, owner queue).
- BD-293: Owner input required before BD-260 and BD-261 start the GATE-CAL campaign (B3D-WP-08-82, owner queue).
- BD-294: Owner input required before BD-260 and BD-261 start the GATE-CAL campaign (B3D-WP-08-82, owner queue).
- BD-296: Owner input required before any GATE-FCST-02 addendum is imported (B3D-WP-08-75).
- BD-296: Owner input required before the GATE-FCST-02 roster freeze (B3D-WP-08-77).
- BD-560: Owner input required before the GATE-FCST-02 roster freeze (B3D-WP-08-77).
- BD-770: Owner input required before `forecast lanes` reports any n_req or date (B3D-WP-08-46).
- BD-770: Owner input required before any real close (B3D-WP-02b-26).

The lead-listed owner items B3D-WP-08-82, 08-67, 08-46, 08-70, 08-75, 08-77 and 08-51 each appear at least once above. B3D-WP-02b-26 (`registries/human_keys.toml`) and B3D-WP-03-11 (the §10 owner's region and cluster inputs) are owner items beyond the lead's list. BD-295 states the B3D-WP-08-82 dependency as a consequence: with no funded campaign the drill cannot run and the bead stays open.

## Lead specifics applied

- LEAD-13 / B3D-WP-02b-26: VerifiedHumanAct is minted only by BD-063's `fforest_ledger::humanact::verify` with `registries/human_keys.toml`. A failure refuses 247 (exit 7), and a Real-world act refuses 325 until OPEN-AUTH-1. This reaches BD-270, BD-276, BD-296 and BD-770. B3D-WP-02b-27 stays open (see above).
- BD-296 stays narrowed to the M1 registration audit and a fixture-tested addendum writer (B3D-WP-08-76). Its Considerations note the live addendum as the lead's follow-on split.
- BD-285 has no `-p fforest-cli` test item.
- The WP-08 forecast help goldens are BD-329's (B3D-WP-08-69). BD-299 does not wait for them.

## Interpretations and unapplied points for the lead

Each item is either a reading that B3 made because the decision was silent, which the bead marks "B3 reading", or a point the decision does not settle. Nothing here is stated in a bead as if the plan said it.

- **BD-294:** B3D-WP-08-02 has BD-007 seed GATE-CAL-02's threshold "from the register", while B3D-WP-08-85 pins "<= 83 of 2,000 alarmed and sharpness < 1/10" for the same row. The bead checks against B3D-WP-08-85's string and asks the lead to confirm.
- **BD-292, BD-293, BD-294:** The GATE-CAL record argv is a B3 implementation note. No decision names it.
- **BD-276, BD-770:** B3D-WP-02b-26 supersedes B3D-WP-08-59's "330 until a verifier exists". Close now refuses 247 on a failed verification, and 325 for a Real-world act until OPEN-AUTH-1.
- **BD-296:** The live first-publication addendum has no owning bead until the lead creates the B3D-WP-08-76 follow-on split.
- **BD-299, BD-770:** The in-text done_when was re-synced to br. BD-299's count of closes it checks was corrected from 27 to 26 to match its list.
- **BD-270, BD-271, BD-272, BD-735, BD-275:** B3D-WP-08-03 registers no `xtask ci` step for the t-layer suites of BD-270, BD-271, BD-272 and BD-735, nor for BD-275's ignored `cal_gates_philox_port_bands`. These run under their beads' own `cargo test --locked … --features t-layer` acceptance only.
- **BD-286 (with BD-299):** B3D-WP-08-57 adds a third WP-08 ci step, `wp08-skill-wording`, which B3D-WP-08-03 and BD-299 do not read. Its argv `cargo test --locked -p fforest-verify --features t-layer --test skill_wording` is a B3 reading by analogy with B3D-WP-08-03.
- **BD-270:** The 238 WriterFenced test moved to BD-540, which owns the ledger write path.
- **BD-270, BD-296:** B3D-WP-08-10 does not define what the addendum `assessment` digest addresses beyond "supports the stated verdict and outcome", nor the approver's scope. BD-296 fixes its own `assessment` through B3D-WP-08-75.
- **BD-272:** The links-key rule is replaced by B3D-WP-05a-22.
- **BD-288:** B3D-WP-08-46's owner input is not tied to an acceptance item of its own. It stays an owner item in Considerations.
- **BD-735:** B3D-WP-08-18's storage list has no verdict file.
- **BD-274:** In the Cusum, a skipped unit's ordinal still advances (B3 reading).
- **BD-275, BD-650:** B3D-WP-08-28's seed and tile byte split (seed bytes 0–7, tile bytes 8–11) and "draw 0, one V per question" are B3 readings. The segment digest is assumed to be B3D-WP-08-27's `derive_key("FMT-FCST-2/segment")`.
- **BD-650:** B3D-WP-08-06 ("the lifted hardening::DriftMonitor stays unused") forces the old-rule comparison test to recompute inside the test. The random_material CAS root is computed by S1 BD-285, because K4 cannot call `fforest-ledger::cas`.
- **BD-286:** B3D-WP-08-27 keeps WithinToleranceCert minting with BD-283. BD-286's colour path therefore attaches BD-283's minted evidence, and B3D-WP-01a-49's "BD-286 for colour" is read as that attachment. ActionScope carries no metrics, so the exact CalCertScope match uses the certificate's own metric digests. An observable-forecast class passes `causal_identified: true`. All three are B3 readings.
- **BD-290, BD-295:** B3D-WP-06b-01 fixes the decision-entry keys, so B3 put the per-agency counts and the reproduce command in the measurement document (BD-290), and the replay argv and per-lane A_ℓ in `outcome` (BD-295).
- **BD-270:** B3D-WP-06b-01 names no refusal for a bad kill export. B3 uses 240, as for a record disposition. B3 also refuses an export for an armed kill (its assessment rides in `dispositions`), shows only the export no later entry supersedes, and has the caller resolve both FMT-CAS-1 roots (B3D-WP-08-94). The B3D-WP-00F-b test `definition_at_record_commit` was added, with no behaviour change.
- **BD-292:** B3D-WP-07a-02 pins the WP-07 micro-basket world `mb-1` and task row `mb-confirm`, not the M1 wedge Landbase that GATE-CAL draws from. The plan binds the wedge by its `FamilyDigest`. The wedge's stands, mills and horizon are still undecided for GATE-CAL.
- **BD-296:** The B3D-WP-00F-a sweep has the bead register its slots with `xtask gate record GATE-FCST-02 --register <row.toml>`. Its e2e step 3 re-registers the same row and expects 240 (duplicate).
- **BD-289:** B3D-WP-08-20's register flags carry no `status_p`, so a live auction registration refuses 239 until one is supplied. `info_set` is not filled from the study (B3D-WP-08-66).
- **BD-285:** The B3D-WP-08-38 wording is not stored in the receipt. B3D-WP-08-54 names no schema ids or MCP group, so the fork used B3D-WP-08-68's convention.
- **BD-276:** The close approval's scope is the CaseId bytes, and a wrong subject refuses 247.
- **BD-770:** B3D-WP-08-68 names no dry_run or confirm values for the `investigate open` row, so the bead uses the register row's ("available", false). Its provenance cites a P4.md line 1912 edit made after the plan_now sha it cites.
- **BD-277:** `fill_from_study` refuses 221 for a question in no open study (B3D-WP-08-66), while B3D-WP-08-34 lets a full record for an unrostered question register and bind to no study. The bead keeps both and notes the split.

## Checks

- `br sync --flush-only --json`: exported 639 issues, 2,755 dependencies and 2,313 labels, with no errors.
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-08/apply/check_apply.md`: problems=163, all structure rows for beads outside WP-08 (unconverted descriptions such as ff-bd-500-gwen). No row names a WP-08 bead.
- Every one of the 219 route rows is cited in its bead's final text, and none sits in an `OPEN-B3` line. Every WP-08 bead has `b3` and none has `open-b3` (checked on `now4/`).
