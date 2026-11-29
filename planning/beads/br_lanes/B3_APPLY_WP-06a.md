# B3 apply pass, lane WP-06a

Lane WP-06a folded every lead decision that touches its 23 beads, BD-190 to BD-212. The register is
`planning/beads/B3_DECISIONS.md`; the lane draft is `planning/beads/br_lanes/drafts/DRAFT_WP-06.md`. Lane WP-06b
(BD-213 to BD-229, BD-583, BD-701, BD-703, BD-886, BD-887, BD-907) is reported in `B3_APPLY_WP-06b.md`.

## Summary

- **Route rows.** All 105 WP-06a rows that `python3 -I planning/tools/b3_route.py --lane WP-06a` prints at the
  end of the pass are applied. They are WP-06 decisions plus routed rows from WP-00, WP-03, WP-04, WP-05, WP-08,
  WP-09, WP-14, LEAD-16 and LEAD-17 entries. The B3D-WP-00F-a gate rule is applied on top of these to the run
  beads.
  - The first route snapshot had 104 WP-06a rows.
  - One row arrived mid-pass: BD-207 B3D-WP-05a-104 (batch LEAD-16). It is applied (see BD-207 below).
- **Cited requests.** Every `OPEN-B3` id the beads cited has a register entry and is folded as a `LEAD DECISION`
  line.
- **OPEN-B3 and labels.** No `OPEN-B3` line is left on any of the 23 beads. `open-b3` is off all 23, and `b3` is on
  all 23.
- **BD-207 exception to the brief.** The brief said to keep `OPEN-B3 B3D-WP-05a-104` on BD-207, because LEAD-16 was
  still drafting it.
  - By apply time the register held B3D-WP-05a-104 as accepted (batch LEAD-16), and the router had added a BD-207
    row for it.
  - An OPEN-B3 line for it would have been a stale row under `check_open_b3.py`. So it was folded, and the label
    was removed.
  - B3D-WP-05a-10 was folded at the same time, and its stale OPEN-B3 line was dropped, as the LEAD-17 route row
    asked.
- **Gate-row rule (B3D-WP-00F-a, B3D-LEAD-09).** It is applied to the three run beads, BD-204, BD-205 and BD-206.
  Each gets:
  - the `LEAD DECISION B3D-WP-00F-a` line (BD-007 seeds the row at commit 1 with runs []);
  - a Scope step that adds its M1 run slot with `xtask gate record <GATE> --register <row.toml>`, committed before
    the recorded run;
  - an e2e `register_run_slot` step and an Added-by-B3 item for it;
  - the 240/exit 8 refusal for a malformed or duplicate row, or one changed after the first run, and the "GateDef
    has no argv" rule.

  The slots, from B3D-WP-06a-06, are:

  | Bead | Gate | Claim and arms | Slot |
  |---|---|---|---|
  | BD-204 | GATE-WOOD-01 | KnownAnswer, arms [] | M1 `fforest-market::woodflow+contracts` |
  | BD-205 | GATE-VAL-01 | KnownAnswer, arms [] | M1 `fforest-market::value` |
  | BD-206 | GATE-MKT-03 | KnownAnswer, arms ["KILL-MKT-1"] | M1 `fforest-market::market` |

  None of the three has an alpha, and each has an empty operating_curve. The stale "frozen row" wording was
  rewritten in all three beads.
- **New refusal code 248 InvalidEFactor (B3D-WP-06a-39).** BD-206's skip-bug fixture now expects 248 (exit 3),
  raised by BD-286's constructor. The code's registry fields belong to BD-286 and BD-006, so BD-206 writes no
  refusal row.
- **Owner items** are written under Considerations as "Owner input required before …". Each has the recommendation
  and the fail-closed state:
  - BD-191: B3D-WP-06a-22, the suspension terms in Real contracts;
  - BD-195: B3D-WP-06b-02, the KILL-WOOD-2 bridge inputs;
  - BD-196: B3D-WP-06a-08, the partner channel data, and B3D-WP-06b-12, the product launch rows.
- **Final checks** (after the last edit):
  - Every bead was re-read from br. The description is byte-equal to the work file, the acceptance prefix equals
    the beads.tsv done_when, there is no OPEN-B3 line, and the size is 16,104 to 35,586 bytes.
  - `br sync --flush-only --json` exported 645 issues with no errors.
  - `check_open_b3.py --out $BUILD_SSD/tmp/brconv/b3/WP-06/open_b3.tsv` has no row for any WP-06a or
    WP-06b bead. The workspace totals (stale=1675, label_only=2) are all in other lanes.
  - `br dep cycles` found 0 cycles.
  - `br_check --phase B3` wrote `$BUILD_SSD/tmp/brconv/b3/WP-06/check_apply.md`, with 65 structure
    problems in the workspace. None of them names a WP-06 bead or its br id.

## Per bead

Decision ids drop the `B3D-WP-` prefix, so 06a-05 means B3D-WP-06a-05. "Cited" means the request had an
`OPEN-B3` line or was named in the bead text. "Route" means a route row. Every id in either column has a
`LEAD DECISION` line in the bead. No bead has an OPEN-B3 line left, every bead had the `open-b3` label before the
pass, and it is removed from all of them.

| Bead | br id | Cited requests folded | Route rows applied | Bytes |
|---|---|---|---|---|
| BD-190 | ff-bd-190-v2b4 | 00-07 00-08 00-25 01a-13 01a-14 01a-61 06a-03 06a-04 06a-09 06a-26 06a-29 | 00-07 00-28 06a-03 06a-04 06a-09 06a-26 06a-29 09-12 | 35,586 |
| BD-191 | ff-bd-191-n6sz | 06a-01 06a-02 06a-05 06a-09 06a-20 06a-21 06a-22 06a-45 | 06a-01 06a-02 06a-05 06a-09 06a-20 06a-21 06a-22 | 34,251 |
| BD-192 | ff-bd-192-d63x | 06a-05 06a-23 06a-40 06a-41 | 06a-05 06a-23 06a-36 06a-40 06a-41 | 23,670 |
| BD-193 | ff-bd-193-ta4y | 06a-01 06a-05 06a-10 06a-24 06a-25 | 04-04 04-13 04-37 04-38 06a-01 06a-05 06a-10 06a-24 06a-25 | 29,574 |
| BD-194 | ff-bd-194-7ugy | 06a-01 06a-02 06a-30 | 06a-01 06a-02 06a-30 06a-36 | 21,892 |
| BD-195 | ff-bd-195-2fww | 01a-06 06a-25 06a-27 06a-28 | 06a-25 06a-27 06a-28 06b-02 | 23,667 |
| BD-196 | ff-bd-196-1cqd | 00-07 06a-01 06a-05 06a-07 06a-08 | 03-41 06a-01 06a-05 06a-07 06a-08 06a-29 06b-12 | 34,925 |
| BD-197 | ff-bd-197-7s6x | 06a-01 06a-05 06a-09 06a-10 06a-30 06a-40 | 06a-01 06a-05 06a-09 06a-10 06a-24 06a-30 06a-40 | 23,175 |
| BD-198 | ff-bd-198-b6qo | 01a-16 02a-19 06a-11 06a-12 | 06a-11 06a-12 | 21,311 |
| BD-199 | ff-bd-199-qgmh | 03-45 06a-05 06a-13 | 03-41 06a-05 06a-13 | 20,596 |
| BD-200 | ff-bd-200-63ow | 06a-01 06a-14 | 06a-01 06a-14 | 16,884 |
| BD-201 | ff-bd-201-jwj3 | 06a-05 06a-15 | 06a-05 06a-15 06a-29 | 17,138 |
| BD-202 | ff-bd-202-d0bd | 00-07 06a-05 06a-16 06a-26 | 06a-05 06a-16 | 17,349 |
| BD-203 | ff-bd-203-ep3v | 06a-05 06a-17 06a-18 06b-18 | 06a-05 06a-17 06a-18 06b-18 | 25,362 |
| BD-204 | ff-bd-204-73c4 | 06a-01 06a-06 06a-20 06a-23 06a-36 06a-37 | same, plus 00F-a (run bead) | 17,793 |
| BD-205 | ff-bd-205-wvvi | 06a-06 06a-33 06a-35 | same, plus 00F-a (run bead) | 16,104 |
| BD-206 | ff-bd-206-xl6b | 06a-06 06a-38 06a-39 | 06a-06 06a-38 06a-39 08-55, plus 00F-a (run bead) | 21,135 |
| BD-207 | ff-bd-207-4lxi | 05a-10 06a-23 06a-40 06a-41 06a-42 | 05a-10 05a-104 (mid-pass row) 06a-23 06a-40 06a-41 06a-42 | 21,141 |
| BD-208 | ff-bd-208-gq5i | 06a-14 06a-43 | 06a-14 06a-43 | 16,364 |
| BD-209 | ff-bd-209-muq0 | 06a-31 06a-32 06a-33 06a-34 | 06a-31 06a-32 06a-33 06a-34 | 21,286 |
| BD-210 | ff-bd-210-dhl4 | 06a-01 06a-02 06a-09 06a-26 06a-43 06a-44 | same, plus 14-07, plus 11a-82 (see below) | 21,202 |
| BD-211 | ff-bd-211-mqnn | 06a-21 06a-45 06a-46 06a-47 | 06a-21 06a-45 06a-46 06a-47 | 19,620 |
| BD-212 | ff-bd-212-z46b | 06a-05 06a-48 | 06a-05 06a-48 | 21,033 |

## Tests added for decided items

- **BD-190:**
  - `scope::planted_market_to_contracts_524`;
  - `layers::market_rows_written`;
  - `registry::role_rows_fix_cmd_null`, `registry::single_writer` and `registry::canonical_bytes`.
- **BD-191:** `types::fmt_lot_cash_events_round_trip`, `types::contracts_imports_market_qty_band` and
  `machine::weather_force_majeure_semantics`.
- **BD-192:** `stem_input_p8_round_trip`, `weight_scales_quantities` and `trim_and_kerf_consumed`.
- **BD-193:**
  - `route_gap_reason_unbookable` and `route_fields_exact_mm`;
  - `netback_legs_by_per_basis` and `logging_from_cost_prior_ref`;
  - `plan_cut_list_digest` and `check_row_fields`.
- **BD-194:** `degrade_rule_ref_digest` and `woodflow_half_links_no_cash_events`.
- **BD-195:** `unknown_commitment_fails_closed`, `prior_claims_cite_snapshots` and
  `open_wood_2_bridge_terms_present`.
- **BD-196:**
  - `bridge_refusal_fix_hint` and `stale_use_spec_refused_214`;
  - `channel_card_round_trip` and `residue_outlet_wrap_on_millu_digest`;
  - `trade_show_row_fields`.
- **BD-197:**
  - `plan_cut_rows_drive_headroom_fill` and `mill_filled_from_fixed_price`;
  - `weighted_pattern_lot_qty` and `stale_fixed_price_refused_214`;
  - `verb_rows_fields`.
- **BD-198:** `normal_draw_golden`, `regime_switch_uses_out1` and `draw_key_composition`.
- **BD-199:** `receipts_not_capacity_projection`, `hhi_share_basis_label` and `verb_rows_fields`.
- **BD-200:** `stress_closure_removes_demand_entry`, `stress_residue_loss_residue_only` and
  `response_family_golden`.
- **BD-201:** `ttpt_support_is_release`, `auction_lanes_monitor`, `role_input_need_178` and `observe_row_fields`.
- **BD-202:** `value_layer_k4` and `value_lev_row_fields`. `confirmation_needs_registered_continuation` now expects
  190 and 609.
- **BD-203:** `plan_cash_list_digest`, `m1_returns_from_dcf`, `return_comp_types_roundtrip` and
  `dcf_compare_row_fields`. `tornado_common_draws` now carries the percentile rule.
- **BD-204:**
  - `gate_index_json_families`, `gate_contract_set_composition` and `gate_negatives_are_controls`;
  - the e2e step `register_run_slot`.
- **BD-205:** the e2e step `register_run_slot`. `gate_timing_record_cited` and `gate_planted_refusals` now carry
  the decided forms.
- **BD-206:** `gate_sign_mapping` and the e2e step `register_run_slot`. `gate_skip_bug_refused` expects 248, and
  `gate_notrun_pending` and `gate_kill_fires_only_all_excluded` carry the 06a-38 mapping.
- **BD-207:**
  - `stem_input_id_and_array` and `weight_is_tpa_times_acres`;
  - `stations_from_matrix_geometry` and `defect_boundary_stations`;
  - `growth_card_reader_refusals`;
  - a fourth e2e step, an out-of-box stand-year that refuses 210 with edge `domain.growth`.
- **BD-208:**
  - `stress_event_mapping_m2`;
  - `ff_nx_00_import_scope`, which replaces the B3-named `nb1_import_scope` because "NB-1" is dropped;
  - the stressed e2e expectation is now 100 t with band [19.9, 20.1], a B3 re-derivation that matches the plan's
    "both clear at (100,20)".
- **BD-209:**
  - `outward_widened_bounds`, `no_envelope_all_unresolved` and `timing_record_format`;
  - a partition check in `reservation_schedule_golden`;
  - an e2e `RegimeShift` step.
- **BD-210:**
  - `no_market_to_contracts_edge` and `layer_rows_swapped_with_aliases`;
  - `a04_target_and_citation_moved` and `unlock_checks_pass`;
  - extra e2e steps for check-caps, check-contracts, check-lifts and `fforest substrate scope status --json`.
- **BD-211:** `quota_committed_states`, `quota_adapter_one_path`, `later_forms_admitted_m2` and
  `uncalibrated_bid_rules`.
- **BD-212:** `road_arm_best_regime_column`, `road_candidate_record` and `m2_verb_row_fields`.

## Decisions applied beyond the routed batches (lead, please confirm)

1. **B3D-WP-05a-104 on BD-207** (batch LEAD-16). The brief said to keep it open. It was decided by apply time and
   then routed to BD-207 mid-pass, so it is folded:
   - TaperBody rows are evaluated through BD-155's R8 profile;
   - defect stations are placed at fraction × ht_ft, converted through the registered conversion and then Floor;
   - an unknown defect code refuses 218.
2. **B3D-WP-11a-82 on BD-210** (batch WP-11a). The WP-11a pass had already patched BD-210's done_when, both in
   beads.tsv and in br at 19:00Z, to read "B3D-WP-11a-82 unlock checks". Acceptance sync carries that text, so the
   bead now has the matching `LEAD DECISION` line and an `unlock_checks_pass` test.
   - BD-208's "`cargo xtask scope`" wording, from B3D-WP-06a-43, was aligned to the same ruling in a second pass.
   - The WP-11a pass should not add a second copy of this line.
3. **Late WP-06b row.** BD-222 B3D-WP-11a-50 is a WP-06b bead. The router added this row after the WP-06b
   sub-agent finished, so the lead agent folded it. See `B3_APPLY_WP-06b.md`.

## Flags for the lead (written in the beads; not improvised)

- **BD-191:**
  - The prepaid retained-interest fixture sits in the decided LumpSumStanding × Executed cell, while §17.3 dates
    that disposal on a pay-as-cut `RetainedInterestCut`. Both readings are tested.
  - The decision names no builder for `QtyBand` after its move to `market`. BD-191 keeps building it.
- **BD-193:** `RouteEntry.distance` and `radius` are still spelled `Qty`, although `RouteClaim.distance` is now
  `ExactQty`.
- **BD-194:** the `DegradeRuleRef` digest is taken with the record's own `id` omitted.
- **BD-196:**
  - The 214 guard is tested at the `ProductSpec` level, because the decision names records that downstream beads
    build.
  - The unknown product or origin exit 3 has no named code.
- **BD-197:**
  - 165 is not added to the `woodflow check` row. The decision adds only 162.
  - The unknown-node exit 3 has no named code.
- **BD-201:** the 178 `requires_input` rule is routed here, but BD-198 raises 178. The two must agree.
- **BD-203:**
  - `CashflowLine` has no id field, so the "(date, line id)" sort uses each line's P-8 digest.
  - `year1_cash_yield` is read as first-year cash / V0.
- **BD-207:**
  - The bytes under `StemInput.id` are read as the stem key (stand, rec_id, r, j), with draw = r.
  - The f32 `tpa` converts to `Ratio` by its exact dyadic value.
  - `PackedDamage` decoding needs a damage card that `GrowthCardKind` lacks.
  - Adding 218 to the buck row follows from B3D-WP-05a-10 and -104.
- **BD-209:** the decision does not say whether outward widening (06a-31) may change the plan's 38-cell count. The
  bead says to report a change, and never to tune.
- **BD-210:**
  - B3D-WP-11a-82's four checks do not say which one reads FF-NX-00's "Confined to" column. The lane reads it as
    `xtask check-allowlist`.
  - "The woodflow and value rows" of 06a-26 is read as including BD-190's two woodflow edge rows.
- **BD-212:**
  - §17.12's `road appraise` flags name no candidate record, so it is read as resolved from `--segment` and
    `--upgrade-class`.
  - `reconcile` is now kind read, so a `DisputeLedger` is reported in the output. Who persists it is not stated.
  - The earlier Scope listed 165 under exit 3. It is corrected to exit 8, as in App. I.
- **DRAFT_WP-06 flag carried:** B3D-WP-04-17's SHA-256 wording conflicts with 00-15's `output=` token (from
  06b-01). It is recorded in the WP-06b beads that close `output=`.
- **Register context, no row:** B3D-WP-15a-59, B3D-WP-13-44, B3D-WP-11a-03 and B3D-WP-11a-45 mention WP-06a beads
  only as context. 11a-03 restates 06a-45, which BD-211 already carries. No route row exists for them, and no edit
  was needed.

## Scratch and method

- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-06/apply/`:
  - `cur/` holds the pre-pass br text. `cur/<pid>.v0.*` and `cur/<pid>.v1.*` keep the earlier bases of BD-190,
    BD-207, BD-208, BD-210 and BD-222, which were rebased onto live text for second passes.
  - `patches/<pid>.py` holds the (old, new) edit pairs, and `patches/<pid>.v1.py` the first-pass pairs.
  - `new/` holds the applied descriptions, and `apply_log.jsonl` the update log.
  - `route.txt` is the first route snapshot, and `route_now_06a.txt` and `route_now_06b.txt` are the final router
    output.
  - `dec/` holds the register extracts.
  - `fork_WP-06b_report.txt` is a copy of the WP-06b sub-agent's transcript.
- **Tools:**
  - `tools/patch.py` applies the pairs, requiring each old string once, and syncs the acceptance to beads.tsv.
  - `tools/apply.py` checks and then runs `br update`. It checks the nine headings, size, pointers, LEAD DECISION
    coverage, the run-bead gate items and stale wording. It refuses when br changed since the base, and re-reads to
    confirm byte equality.
  - `tools/rebase.py` saves the base and loads live text.
- **Concurrent edit.** The WP-11a pass updated BD-210 mid-pass. `apply.py` refused, the bead was rebased onto the
  live text (the base is kept as `cur/BD-210.v0.*`), and then it was applied.
- **Workers:**
  - One sub-agent applied lane WP-06b.
  - The lead agent applied WP-06a, plus the late WP-06b row on BD-222.
- **Not run:** `b3_route.py --done`, git and cargo. Nothing was deleted.
