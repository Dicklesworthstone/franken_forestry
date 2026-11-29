# B3 apply pass: lane WP-09 (BD-300 to BD-316, BD-320, BD-321, BD-329, BD-810, BD-811)

Run on 2026-11-29, following `MO_B3_APPLY.md` with <LANE> = WP-09. The work was split two ways:
- the lane agent applied BD-300 to BD-306, BD-312, BD-320, BD-321 and BD-329;
- one forked sub-agent applied BD-307 to BD-311, BD-313 to BD-316, BD-810 and BD-811.

The lane agent then ran four more passes over beads from both groups:
- the LEAD-15 pass (BD-300, BD-301, BD-313), after the lead applied batch LEAD-15 mid-run;
- the late-route pass (BD-302, BD-303, BD-309, BD-810), for rows routed after the first pass;
- the LEAD-15c pass (BD-300, BD-301, BD-302, BD-329), after the lead applied batch LEAD-15c while this pass was
  finishing;
- the LEAD-21 pass (BD-300), for B3D-LEAD-21c, which was routed during the last checks.

Scratch work is in `$BUILD_SSD/tmp/brconv/b3/WP-09/apply/`. It holds:
- `tools/` (`common.py`, `patch.py`, `apply.py`; stage directories are set by `FF_BASE`, `FF_NEW`, `FF_OUT`,
  `FF_PATCHES` and `FF_ROUTES`, so each pass rebased onto a fresh snapshot without overwriting an earlier one);
- the br snapshots `cur/` (first pass), and `cur15/`, `cur16/`, `cur17/` and `cur18/` (later passes);
- the patch scripts `patches/`, `patches15/`, `patches16/` (built, superseded, never applied), `patches17/` and
  `patches18/`;
- `new*/`, `out*/` and `apply_log.jsonl`, which records every `br update`.

The route snapshots (`route_now.tsv`, `route_now2.tsv`, `route_now3n.tsv` and `route_now4n.tsv`) and this
report's inputs are in
`$BUILD_SSD/tmp/brconv/b3/WP-09/`.

**Inputs**
- `python3 -I planning/tools/b3_route.py --lane WP-09` was run four times, routing 126 rows, then 133, then 140,
  then 141.
  Every row is applied.
  - 133 added BD-300 and BD-301 B3D-LEAD-15a, BD-302 B3D-WP-11b-30, BD-303 B3D-WP-12-04, BD-309 B3D-WP-12-09 and
    12-54, and BD-810 B3D-WP-11a-81.
  - 140 added BD-301 B3D-LEAD-15c-1 to -5, BD-302 B3D-LEAD-15c-1 and BD-329 B3D-LEAD-15c-2. In this run the tool's
    output has cells that span lines; `route_now3n.tsv` joins them back into one row per line.
  - 141 added BD-300 B3D-LEAD-21c (substrate handlers relay their xtask subprocess's stdout and exit). The count
    was still 141 after the last apply.
- `planning/beads/B3_DECISIONS.md`: the entry for every routed id and every id a bead cited. `DRAFT_WP-09.md` is the
  batch text.
- LEAD-15. The task said to keep the OPEN-B3 lines that B3D-LEAD-15a and -15b answer until the lead applied them.
  The lead applied them during the first pass: both register entries are accepted, br had BD-300 and BD-301 at m0,
  and BD-301's done_when was patched.
  - After `br sync --flush-only`, `check_open_b3.py` listed BD-300 and BD-301 (B3D-LEAD-15a) and BD-313
    (B3D-LEAD-15b, three rows) as stale. They were cleared from those register entries.
  - BD-301 then carried `OPEN-B3 B3D-LEAD-15c` for DRAFT_LEAD-15.md F1-F4, N1 and N2, which had no register entry.
    The lead then accepted B3D-LEAD-15c-1 to -10 and patched br, so that line was folded too.
- Gate-row rule: B3D-WP-00F-a and B3D-LEAD-09 (see the gate section).

**Method**
- Each bead was rebuilt from br's current text by a patch script of exact replacements.
- `apply.py` refuses to write if br changed after the snapshot a bead was based on.
  - That guard caught the lead's LEAD-15 and LEAD-15c patches to BD-301 and BD-302.
  - Each time, the bead was re-snapshotted and its patch rebuilt on the new base.
- Every decided request a bead cites, and every route row, has a `LEAD DECISION <id>:` line with exact content in
  Pinned specifics. Where a later ruling amends an earlier one, both lines are kept and the amendment is stated:
  - B3D-LEAD-15c-1 amends B3D-WP-00-05, 09-11 and 11b-30;
  - B3D-LEAD-15c-2 amends B3D-WP-09-10;
  - B3D-LEAD-15c-3 to -5 amend 09-03, 09-09, 09-22, 09-25 and 08-58 at M0 only.
- Scope, Interfaces, Tests and the "Added acceptance (B3)" items were updated to match.
- The br acceptance is br's done_when prefix, lead patches included, followed by the Added block. The description's
  `> ` quote is re-synced to the same prefix.
- Pointer phrases ("per §" and similar) appear only in Provenance.
- Each Provenance section keeps the `plan_final.md` sha256 line and adds one line per pass.

**Checks at the end**
- All 22 beads were checked in br after the last apply:
  - the nine headings in order;
  - 1.5-40 KB size (largest: BD-303 at 39,988 bytes and BD-300 at 39,982 bytes; BD-300's B3D-WP-00-10 grammar
    quote was shortened to a pointer to BD-028's subset to fit B3D-LEAD-21c);
  - no OPEN-B3 line;
  - no `open-b3` label;
  - a LEAD DECISION line for every route id (141 of 141).
- `br sync --flush-only --json` succeeded: 645 issues, `errors: []`.
- `check_open_b3.py --out $BUILD_SSD/tmp/brconv/b3/WP-09/open_b3.tsv` lists no WP-09 row.
- `br dep cycles` reports 0 cycles.
- `br_check --phase B3` (`$BUILD_SSD/tmp/brconv/b3/WP-09/check_apply.md`) reports 23 problems, and no row
  names a WP-09 bead or br id. One row about ff-bd-090-lp1 quotes "BD-303" in that bead's own text.

## Per bead

Every route row is applied. No OPEN-B3 line remains, and `open-b3` is off all 22 beads. B3D-LEAD-15a gives the
generated WP-09 cell `M0 2 · M1 19 · M4 1`, which the labels match: BD-300 and BD-301 are m0, and BD-316 is m4.

| Bead | br id | Requests folded (LEAD DECISION lines) | Route rows applied | OPEN-B3 left | Labels | Bytes | By |
|---|---|---|---|---|---|---|---|
| BD-300 | ff-bd-300-mwr5 | LEAD-15a, LEAD-21c, WP-00-20, WP-01a-61, WP-07a-25, WP-08-68, WP-09-05, WP-09-06, WP-09-07, WP-09-08, WP-09-15, WP-09-25, WP-09-26 | 12 | none | b3, m0, wp-09 | 39982 | lane (LEAD-15, LEAD-15c and LEAD-21 passes: lane) |
| BD-301 | ff-bd-301-jyjo | LEAD-15a, LEAD-15c-1, LEAD-15c-2, LEAD-15c-3, LEAD-15c-4, LEAD-15c-5, WP-00-05, WP-00-28, WP-01a-61, WP-08-58, WP-09-03, WP-09-09, WP-09-10, WP-09-11, WP-09-22, WP-09-25, WP-09-26 | 15 | none | b3, m0, wp-09 | 36549 | lane (LEAD-15 and LEAD-15c passes: lane) |
| BD-302 | ff-bd-302-gr9t | LEAD-15c-1, WP-00-05, WP-00-07, WP-01a-13, WP-01a-14, WP-01a-61, WP-09-11, WP-09-12, WP-09-14, WP-09-22, WP-11b-30 | 8 | none | b3, m1, wp-09 | 27065 | lane (late-route and LEAD-15c passes: lane) |
| BD-303 | ff-bd-303-kod1 | WP-01a-61, WP-01b-11, WP-01b-12, WP-04-16, WP-04-91, WP-04-97, WP-08-58, WP-09-01, WP-09-03, WP-09-04, WP-09-18, WP-09-20, WP-09-30, WP-09-35, WP-09-60, WP-09-72, WP-12-04 | 14 | none | b3, m1, wp-09 | 39988 | lane (late-route pass: lane) |
| BD-304 | ff-bd-304-s1or | WP-01a-05, WP-01a-14, WP-01a-61, WP-01a-64, WP-09-05, WP-09-12, WP-09-21, WP-09-24, WP-09-26 | 6 | none | b3, m1, wp-09 | 21701 | lane |
| BD-305 | ff-bd-305-g101 | WP-01a-61, WP-01a-64, WP-09-13, WP-09-14, WP-09-15 | 3 | none | b3, m1, wp-09 | 18273 | lane |
| BD-306 | ff-bd-306-olmy | WP-01a-61, WP-09-01, WP-09-60, WP-09-61, WP-09-62, WP-09-63 | 4 | none | b3, m1, wp-09 | 22769 | lane |
| BD-307 | ff-bd-307-ih9v | WP-01a-14, WP-01a-61, WP-02a-15, WP-09-01, WP-09-02, WP-09-03, WP-09-04, WP-09-22, WP-09-60, WP-09-64, WP-09-65, WP-09-66, WP-09-67 | 7 | none | b3, m1, wp-09 | 33233 | fork |
| BD-308 | ff-bd-308-9agn | WP-01a-14, WP-09-01, WP-09-02, WP-09-12, WP-09-60, WP-09-67, WP-09-68 | 5 | none | b3, m1, wp-09 | 24209 | fork |
| BD-309 | ff-bd-309-05da | WP-01b-12, WP-02b-02, WP-04-87, WP-09-01, WP-09-02, WP-09-60, WP-09-69, WP-09-70, WP-12-09, WP-12-54 | 7 | none | b3, m1, wp-09 | 24350 | fork (late-route pass: lane) |
| BD-310 | ff-bd-310-ktef | WP-00-20, WP-04-06, WP-09-01, WP-09-02, WP-09-03, WP-09-30, WP-09-31, WP-09-32, WP-09-33, WP-09-34 | 7 | none | b3, m1, wp-09 | 33191 | fork (br id fix: lane) |
| BD-311 | ff-bd-311-4lj3 | WP-01a-05, WP-09-01, WP-09-02, WP-09-34, WP-09-35 | 3 | none | b3, m1, wp-09 | 21465 | fork |
| BD-312 | ff-bd-312-w5fo | WP-00-20, WP-09-06, WP-09-11, WP-09-16 | 3 | none | b3, m1, wp-09 | 18761 | lane |
| BD-313 | ff-bd-313-5v9g | LEAD-15b, WP-07a-49, WP-07a-50, WP-07a-51, WP-07a-52, WP-09-36, WP-09-37, WP-09-38 | 2 | none | b3, gate, m1, wp-09 | 32228 | fork (LEAD-15b pass: lane) |
| BD-314 | ff-bd-314-dd16 | WP-01b-25, WP-09-01, WP-09-37, WP-09-38, WP-09-39, WP-09-40 | 3 | none | b3, gate, m1, wp-09 | 30922 | fork |
| BD-315 | ff-bd-315-93n4 | WP-01a-06, WP-01a-14, WP-01a-61, WP-01b-12, WP-08-11, WP-09-01, WP-09-71, WP-09-72, WP-09-79 | 4 | none | b3, m1, wp-09 | 26538 | fork |
| BD-316 | ff-bd-316-6di6 | WP-00-20, WP-09-02, WP-09-30, WP-09-31, WP-09-32, WP-09-41, WP-09-42 | 6 | none | b3, m4, wp-09 | 21784 | fork |
| BD-320 | ff-bd-320-5gls | WP-00F-a, WP-02b-11, WP-09-09, WP-09-19, WP-09-23, WP-09-43 | 5 | none | b3, gate, m1, wp-09 | 16936 | lane |
| BD-321 | ff-bd-321-eseq | WP-00F-a, WP-01a-61, WP-02b-11, WP-09-17, WP-09-18, WP-09-19, WP-09-23, WP-09-26, WP-09-43, WP-09-64 | 8 | none | b3, gate, m1, wp-09 | 23261 | lane |
| BD-329 | ff-bd-329-m9g2 | LEAD-15c-2, WP-00-05, WP-00-20, WP-07a-51, WP-08-54, WP-08-69, WP-09-01, WP-09-02, WP-09-10, WP-09-33, WP-09-36, WP-09-37, WP-09-43 | 6 | none | b3, gate, m1, wp-09, wp-exit | 31013 | lane (LEAD-15c pass: lane) |
| BD-810 | ff-bd-810-1rgk | WP-01a-05, WP-09-01, WP-09-02, WP-09-03, WP-09-20, WP-09-60, WP-09-73, WP-09-74, WP-09-78, WP-11a-81 | 7 | none | b3, m1, wp-09 | 27320 | fork (late-route pass: lane) |
| BD-811 | ff-bd-811-g9sb | WP-01a-05, WP-01a-14, WP-01a-61, WP-09-01, WP-09-02, WP-09-12, WP-09-22, WP-09-60, WP-09-75, WP-09-76 | 6 | none | b3, m1, wp-09 | 25141 | fork |

Total route rows: 141.

Two beads fold more than their route rows:
- BD-313 folds B3D-LEAD-15b from its stale OPEN-B3 rows. LEAD-15b routes no row to WP-09, and B3D-WP-10-06 holds
  the BD-346 → BD-186 half.
- BD-329 cites B3D-LEAD-15c-8 for the BD-067 and BD-840 adapters.

## Gate run beads (B3D-WP-00F-a, B3D-LEAD-09)

BD-320 (GATE-PARITY-01) and BD-321 (GATE-ENV-01) each carry "LEAD DECISION B3D-WP-02b-11, as narrowed by
B3D-LEAD-09 (4) and B3D-WP-00F-a" with the following content:
- the run registers its slots with `xtask gate record <GATE> --register <row.toml>` (outcome RunsAppended);
- a malformed, duplicate or changed row refuses FFOREST-REF-240 (exit 8);
- GateDef has no argv, and the record's `command` holds it;
- the test is `register_run_slot` (`parity_register_run_slot` and `env_register_run_slot`).

Other gate-labelled beads:
- BD-313 and BD-314 build GATE-AGENT-01's templates and harness. They are not run beads: BD-346 runs that gate.
- BD-329 cites, or re-runs, the BD-320 and BD-321 records under B3D-WP-09-43.

## Edges

The lane added no edges. These edges were already in br:
- BD-303 → BD-149, BD-306 → BD-304, BD-311 → BD-310, BD-811 → BD-311 and BD-811 → BD-810;
- the lead's LEAD-15a edges to BD-301;
- BD-346 → BD-186 (B3D-WP-10-06) and BD-346 → BD-141 (B3D-LEAD-15b);
- BD-821 → BD-301 (B3D-LEAD-15c-9).

One reference was fixed. BD-310's Interfaces line named `ff-bd-141-*`; it now names `ff-bd-141-hin`. The before and
after text is in `fix310_before.json` and `fix310_desc.md`.

## Owner items

- BD-314 (B3D-WP-09-38): "Owner input required before BD-346 freezes its roster": which agent families run
  GATE-AGENT-01.

## Tests added or renamed

- **BD-300:** admin_not_excluded_218, bindings_role_both_ways_528, cluster_rules_218, confirm_rows_bind_confirm_arg_218 (replaces commit_without_confirm_fails: accepted commit rows keep confirm false, B3D-WP-05b-18, 08-57), derived_flag_listed_218, duplicate_name_or_alias_218, exits_rules_218, forecast_rows_validate, id_discovery_key_without_id_kind_ok, next_action_template_rules_218, owner_registry_not_parsed_by_xtask, prepare_without_dry_run_218, runs_as_rules_218, truthfam_flux_spelling, truthfam_validity_context, unknown_field_refused_218.
- **BD-301:** ancestor_adapters_present, batch_leaf_takes_stdin_flags, color_flag_values, count_returns_empty_with_total, dry_run_flag_derived_from_dry_run, env_args_outside_generated_refuses_528, fforest_bin_declared, forecast_leaf_adapter_wraps_p8, global_flags_on_every_leaf, help_footer_m0, implicit_real_refuses_308, m0_ceiling_ungenerated_flags_110, missing_adapter_refuses_528, no_world_bound_refuses_110, orphan_adapter_refuses_528, paginated_leaf_takes_limit_cursor_count, parse_error_is_110_envelope, parse_error_is_p8_refusal_at_m0, runs_as_refuses_330_before_handler, stale_generated_refuses_528, unknown_fields_name_refuses_110, world_outside_row_refuses_308, worlds_empty_runs_unbound; e2e steps 8-10 (every M0 row's examples, BD-049 and BD-051 re-homed steps).
- **BD-302:** at_ceiling_without_adapter_locked, below_ceiling_locked_523, locked_alias_refuses_322, locked_table_from_placement_rows, refusal_rows_322_323_fields, stale_placement_row_523, untrusted_token_refuses_323, untyped_value_refuses_110.
- **BD-303:** authz_m1_subset_goldens, ceiling_key_checked_unkeyed_skipped, clip_sets_pagination, count_sets_total_with_empty_data, cursor_body_missing_refuses_110, cursor_context_and_body, cursor_field_mismatch_refuses_110, data_externally_tagged, enum_spelling_rule, epistemic_api_listing, every_data_variant_round_trips, fuzz_cli_no_exit_1 (replaces envelope_fuzz_no_exit_1, B3D-WP-09-18), json_ndjson_compact_lf, landbase_row_bare_integer_rejected, mandate_null_at_m1, resume_reauthorizes_first, structural_integers_allowed, tty_disclaimer_last_line, wrap_p8_leaf_bytes.
- **BD-304:** code_built_need_kind_from_id_kind, row_text_fields_rendered, typo_tie_goes_to_alternatives.
- **BD-305:** key_is_dotted_path_data_holds_ref, requires_derivation, template_invokes_own_verb, unreadable_value_drops_action (replaces redacted_value_handling, B3D-WP-09-15), untrusted_truncated, why_is_producer_constant, wrapped_digest_recorded.
- **BD-306:** commit_without_confirm_passes, dry_run_listed_as_arg_fails, fixture_store_contract; r2_execute_* renamed execute_confirm_arg_missing_fails and execute_without_confirm_fails.
- **BD-307:** rows_values_decided, complete_triage_exits_0, triage_slice_timeout, provider_registered_slice, actionable_drops_mandate_and_role_items, rank_order, world_list_rows, world_show_bound_by, bound_world_outside_worlds_refuses_308, flags_are_cli_only, payload_shape.
- **BD-308:** rows_values_decided, schema_fences_extracted, stale_schema_fences_528, schema_fmt_without_fence_renders_h2_row, refusals_list_what_fix_hint_alternatives, flags_sections_order, unresolved_anchor_fails_218, topic_payload_is_doc.
- **BD-309:** rows_values_decided, payload_is_doctor_report, since_from_evidence, clock_anchor_unanchored_head_degraded, mirrors_unverified_receipt_unhealthy, registries_digest_mismatch_unhealthy, kill_geo_1_fallback_listed, vocabulary_rendered_in_examples, doctor_writes_nothing.
- **BD-310:** min_margin_over_decisions, budget_counts_whole_brief, clip_page_shape, portfolio_and_sale_ids_parse, unproduced_class_empty_section, rows_values_decided, payload_variants, view_digest_inputs, brief_digest_context, claim_above_ceiling_refuses_492, implicit_real_refuses_308, lineage_per_cell_ancestry, cursor_flag_refuses_110 (replaces cursor_mismatch_refuses_110).
- **BD-311:** redacted_ancestor_id_and_class_only, cheapest_move_order, trace_clips_with_cursor, rows_values_decided.
- **BD-312:** declared_cluster_must_equal_computed, exclusion_required_set, gym_qualify_lands_in_gym_act, meta_tools_count_toward_40, one_profile_per_row, root_rows_own_cluster, small_subnouns_pack_into_parent, substrate_rows_pack.
- **BD-313:** set_manifest_sorted_pairs, open_surf_3_entry, whatif_oracle_615, gym_rows_flags.
- **BD-314:** shim_records_every_call, budget_calls_and_bytes, reference_is_perfect_calls, interval_clusters_n, rates_clusters_r1, false_refusal_event, bare_arm_filter, raw_arm_filter, filters_keep_security_predicates.
- **BD-315:** cell_rules, noclaim_flags_row_yields_none, malformed_registry_refuses_218, requires_rows_by_gate, unimported_pass_ignored, earlier_milestone_pass_counts, active_is_allowlist_active, unkeyed_item_not_checked, wording_ceiling_same_key, no_t_layer_dependency.
- **BD-316:** company_row_values, company_entity_subject, company_payload_variants, company_unproduced_class_empty, company_since_lineage_fallback, jt_m4_fs3_partial_fields, jt_m4_fs3_digest_recorded.
- **BD-320:** parity_register_run_slot (the gate-row register_run_slot test).
- **BD-321:** env_register_run_slot (register_run_slot), fuzz_inputs_recorded, one_context_per_live_row, probe_kind_outcomes, triage_timeout_fixture.
- **BD-329:** ancestor_adapters_complete (now a check of the exit tree), forecast_adapter_wraps_p8 (through BD-285's adapter), forecast_help_goldens, orient_binding_fixture_handler, orient_wrong_kind_no_discovery_key.
- **BD-810:** tty_default_wait_30, job_id_derivation, reexec_with_fforest_job_env, records_append_only, status_resumes_orphan, cancelled_result_degraded_4, accepted_event_and_payload, job_list_pages, rows_values_decided, corpus_build_async_from_m1, heartbeat_schema_1s.
- **BD-811:** refusal_bare_code_same, row_values_decided, runs_unbound_target_rule, dispatch_byte_identical, id_to_first_matching_arg, abbrev_expands_unique, cert_plan_cert_322_at_m1, non_read_explain_target_fails_218.

## Decisions applied with a reading the lead should confirm

Nothing was left unapplied. The items below are applied as written, with the reading marked in the bead. None
improvises a different answer.

**Lane beads**
1. **The `substrate` profile (BD-300, BD-312).** §29.9 has five profiles, but B3D-WP-00-20 gives the substrate rows
   profile `substrate`. BD-300's validator accepts it, so BD-018's rows pass. BD-312 caps it like any other profile
   and does not merge it.
2. **next_action verb equality (BD-300).** B3D-WP-09-15 (1) has a row's template invoke that row's own verb, but
   B3D-WP-00-20 gives `substrate drift` the template `fforest substrate drift record`. The validator checks grammar,
   args and rule (vi) only, not verb equality.
3. **The M1 declarer of `PlanInvalidated` (BD-303).** No decision names it. BD-390 (M2) lists it. BD-303 adds it
   with the six authz types, because Data::Plan needs it at M1.
4. **No edge from BD-306 to BD-305.** The dry-run next_action needs BD-305's renderer, but no route row asks for
   the edge (it would be acyclic). BD-306 asserts the typed suggestion, and BD-329's exit run asserts the rendered
   action.
5. **The check-mcp-clusters code (BD-312).** No decision names the code for a failed predicate. BD-312 uses 218 (exit
   8), the registry-rule code that B3D-WP-09-07 and 09-62 use.
6. **Where the (a)-(c) checks run (BD-321).** B3D-WP-09-18 records `cargo test -p fforest-cli --test fuzz_cli` as
   the argv, and a gate files one record per milestone. So the checks run inside that test target: L-08 keeps
   main-closure code out of xtask.
7. **The score row has no 214 (BD-329).** Under B3D-WP-09-07 ii, a mismatched or superseded `--confirm` can refuse
   only with a listed exit-6 code. The test asserts exit 6 and no commit. The row is BD-285's.
8. **The ceiling for `--from-stdin` (BD-301).** B3D-LEAD-15c-4 names none. BD-301 keeps B3D-WP-09-25's rule for it
   and generates `--summary-only` and `--fields` from M1. The register records that -15c-4's extension to
   `--progress` and `--summary-only` is the draft's reading. BD-301 applies the extension as stated.
9. **`m0_ceiling_322_fix_null` (BD-302) and B3D-LEAD-15c-1.** -15c-1 says a locked name under the M0 ceiling is 110,
   and that 322 starts with BD-302. The test, which comes from B3D-WP-01a-14, runs BD-302's M1 dispatcher on an
   M0-ceiling fixture and expects 322 with fix_cmd null. It is kept, reading "starts with BD-302" as "once BD-302's
   dispatcher is built". The lead may drop it.
10. **B3D-LEAD-21c is not routed to BD-301.** -21c routes to BD-300 (and BD-019). Under B3D-LEAD-15c-2, BD-301
    writes the substrate rows' adapters, and BD-301 still says each adapter "calls the owner's library function and
    returns its bytes". -21c makes those adapters xtask subprocess relays. BD-301 was not changed, because no route
    row asks for it. The lead may want to route -21c to BD-301.
11. **Resolved during the run.** These earlier flags no longer need a ruling:
    - BD-329's 528 adapter-scan window between BD-301 and the exit is closed by B3D-LEAD-15c-2 and B3D-WP-11b-30.
    - The fork's flag that B3D-WP-10-06 already decides 09-37 (c) is folded in BD-313 with B3D-LEAD-15b.

**Fork beads**
12. **FFOREST_JOB (BD-307).** B3D-WP-09-73 lists FFOREST_JOB in capabilities' env_vars, but BD-307's text and test
    still name only FFOREST_WORLD and FFOREST_SESSION. BD-307 is not in 09-73's beads-changed list, so it was left
    as is.
13. **Replayed exits (BD-810, BD-811).** `job result` replays the stored exit, and `explain` returns its target's
    exit. Either can be 3, 6, 7 or 9, but the rows list [0, 2, 4, 8] and [0, 2]. Under BD-300's rule (B3D-WP-09-07
    ii), the lead must either exempt replayed exits or have the rows list them.
14. **The Stale notice (BD-310, B3D-WP-09-33).** The notice for a class with no producer has no stated carrier.
    `BriefItem::Stale` needs a StaleRef, and no Warning code is named.
15. **Absent claim id (BD-311, B3D-WP-09-02).** No refusal code is named for a well-formed claim id that is absent
    from CELL-CLAIM.
16. **Where the label is recorded (BD-315, B3D-WP-09-71).** §40.1's schema has no label field, so the label lives
    only in the generator's map.
17. **Acct slot classes (BD-316, B3D-WP-09-41).** Which class each acct slot fills is not stated, and none was
    mapped.

**B3 readings marked in the fork's beads (applied; listed so the lead can scan them)**
- BD-307:
  - `next --count N` means N moves, which collides with the derived `--count`;
  - triage lists exit 4;
  - `next` returns `Data::Empty` with next_actions;
  - limit names other than budget_bytes are lane choices.
- BD-308:
  - an unresolved anchor refuses 218;
  - the schema arg is `<target>`;
  - the extract's file name is a lane choice.
- BD-309:
  - hints reach agents through the examples;
  - the rider's `since` is null;
  - unhealthy components do not change the exit.
- BD-310:
  - the item digest context is `FMT-BRIEF-1/item`;
  - non-card items sort last by canonical bytes;
  - `Page.total` and `returned` count items;
  - the wrong-kind 110 has fix_cmd null until BD-141 adds the key.
- BD-311:
  - cheapest producers come from the weakest input's ledger record;
  - 114 and 216 are in the refusals;
  - the trace cursor's last key is the node id.
- BD-313: the M1 templates list each forward verb with its owning bead.
- BD-314:
  - the shim is the only `fforest` on the driver's PATH;
  - a driver at its budget limit is stopped;
  - order XOF keyed by the set digest;
  - the raw arm's "withheld" reading.
- BD-315:
  - the active milestone is fixed at build time;
  - the `derived_from` check runs in `xtask check-generated`.
- BD-316:
  - the FS3 digest block goes in `docs/delivery/OPEN-SURF-3.md`;
  - the subject arg is `<entity>`.
- BD-810:
  - the JobId request digest is BLAKE3 of the P-8 parsed argv;
  - the record path is a lane choice;
  - non-sealer heartbeats have `deadline: null`;
  - refusals are 110 and 218 only.
- BD-811:
  - digest expansion is part of parsing;
  - "why" is derived from the code's RegistryRef;
  - the load-time 218 is not in the row's refusals.

## LEAD-15 and LEAD-15c, in brief

- **B3D-LEAD-15a:**
  - BD-300 and BD-301 are M0, and their Provenance records the move from planned M1.
  - BD-301 is a named interface bead, listing the M0 consumers from the register.
  - BD-301's `e2e/verbs_generator.sh` steps 8-10 run every M0 row's examples and the steps re-homed from BD-049 and
    BD-051.
- **B3D-LEAD-15b (BD-313):** BD-346 reaches BD-186 (B3D-WP-10-06) and BD-141 (B3D-LEAD-15b). Both are README
  interface beads, and no edge on BD-313 changes.
- **B3D-LEAD-15c-1 to -5 (BD-301, BD-302, BD-329):**
  - BD-301 writes placement.toml from M0.
  - BD-302 builds the locked-name table from that file's `locked-name` rows.
  - BD-301 writes the adapters for the BD-018, BD-049 and BD-051 rows, and BD-329 writes none.
  - At M0 the output is P-8, and FMT-ENV-1 starts at M1.
  - The flags, the help footer and the unbound-world fix follow the ceiling.
  - -15c-3 changes no text in BD-303, as the register says (it wraps the output from M1). -15c-6 to -10 route no
    row to WP-09.

