# B3 apply pass, lane WP-06b

Lane WP-06b folded every lead decision that touches its 23 beads:
- BD-213 to BD-229;
- BD-583, BD-701, BD-703, BD-886, BD-887 and BD-907.

The register is `planning/beads/B3_DECISIONS.md`, and the lane draft is
`planning/beads/br_lanes/drafts/DRAFT_WP-06.md`. One sub-agent applied this lane. The lead agent then folded one
route row that arrived after the sub-agent finished (BD-222, B3D-WP-11a-50). Lane WP-06a is reported in
`B3_APPLY_WP-06a.md`.

## Summary

- **Route rows.** All 48 WP-06b rows that `python3 -I planning/tools/b3_route.py --lane WP-06b` prints at the end
  of the pass are applied. 47 were in the first snapshot. The 48th, BD-222 B3D-WP-11a-50, was added mid-pass.
- **Cited requests.** Every cited `OPEN-B3` id has a register entry and is folded as a `LEAD DECISION` line.
- **OPEN-B3 and labels.** No `OPEN-B3` line is left on any of the 23 beads. `open-b3` was removed from the 21 beads
  that had it. BD-215 and BD-228 had no open-b3 label before the pass or after it.
- **Edges.** No `br dep add` was needed, because BD-220 → BD-330 was already in br.
- **Updates.** Every `br update` returned rc 0, and every re-read matched byte for byte (`apply_log.jsonl`).
- **Final checks.** They are shared with WP-06a and were run after the last edit:
  - `br sync --flush-only --json` reported no errors;
  - `check_open_b3.py` has no row for any WP-06b bead;
  - `br dep cycles` found 0 cycles;
  - `br_check --phase B3` (`$BUILD_SSD/tmp/brconv/b3/WP-06/check_apply.md`) has no row naming a WP-06b
    bead or its br id;
  - every description is 11,530 to 24,617 bytes.

## Per bead

Decision ids drop the `B3D-WP-` prefix. "+00F-a" means the gate-row rule (B3D-WP-00F-a, B3D-LEAD-09) was also
applied. No bead has an OPEN-B3 line left.

| Bead | br id | Cited OPEN-B3 folded | Route rows applied | Label | Bytes |
|---|---|---|---|---|---|
| BD-213 | ff-bd-213-fljz | 06b-03 06b-18 | 06b-03 06b-18 | open-b3 removed | 23,844 |
| BD-214 | ff-bd-214-lvc8 | 06b-01 06b-02 | 06a-25 06b-01 06b-02 | removed | 21,016 |
| BD-215 | ff-bd-215-ysm9 | — | — (acceptance re-sync only) | none before or after | 15,467 |
| BD-216 | ff-bd-216-dp4e | 06b-01 06b-09 06b-10 | same, +00F-a | removed | 17,546 |
| BD-217 | ff-bd-217-vh1q | 06b-09 06b-10 06b-13 | 06a-44 06b-09 06b-13 | removed | 19,732 |
| BD-218 | ff-bd-218-eb1h | 06b-08 06b-10 | 06b-08, +00F-a | removed | 14,090 |
| BD-219 | ff-bd-219-wzs7 | 06b-09 06b-10 | same, +00F-a | removed | 16,480 |
| BD-220 | ff-bd-220-j407 | 06b-19 | 07a-49 07a-78 07a-83 07a-84 06b-19 | removed | 23,886 |
| BD-221 | ff-bd-221-mc6v | 06b-04 06b-19 | 05b-22 07a-49 07a-83 06b-04 06b-19 | removed | 19,781 |
| BD-222 | ff-bd-222-202i | 06b-16 | 07a-49 06b-16; 11a-50 (late row, lead agent) | removed | 24,617 |
| BD-223 | ff-bd-223-ryc5 | 06b-04 | 06b-04, +00F-a | removed | 12,812 |
| BD-224 | ff-bd-224-ocs3 | 06b-05 | 06b-05, +00F-a | removed | 12,780 |
| BD-225 | ff-bd-225-nrv8 | 06b-01 06b-06 | same, +00F-a | removed | 18,224 |
| BD-226 | ff-bd-226-eapz | 06b-01 | 06b-01, plus cited 00-15 | removed | 11,530 |
| BD-227 | ff-bd-227-xwqn | 06b-01 06b-07 | same | removed | 14,549 |
| BD-228 | ff-bd-228-kpfe | — | 00F-a only; acceptance re-synced | none before or after | 13,447 |
| BD-229 | ff-bd-229-bc0v | 06b-11 06b-12 06b-18 | 07a-49 06b-11 06b-18, plus cited 06b-01 and 00-15 | removed | 16,393 |
| BD-583 | ff-bd-583-iq93 | 06b-11 | 06b-11 | removed | 14,792 |
| BD-701 | ff-bd-701-0b5t | 06b-13 | 06b-13 | removed | 14,701 |
| BD-703 | ff-bd-703-69nn | 06b-12 | 06b-12 | removed | 15,270 |
| BD-886 | ff-bd-886-1b0y | 06b-01 06b-14 | 05a-35 06a-23 06b-01 06b-14, plus cited 05a-36 and 00-12 | removed | 19,397 |
| BD-887 | ff-bd-887-o361 | 06b-17 | 05b-22 06b-17 | removed | 17,791 |
| BD-907 | ff-bd-907-tsp9 | 06b-15 | 03-46 06b-15, plus cited 03-30 | removed | 21,420 |

## Gate rows (B3D-WP-00F-a)

- **Full rows.** BD-216, BD-218, BD-219, BD-223, BD-224 and BD-225 each insert their full row with
  `xtask gate record <GATE> --register <row.toml>` (outcome Inserted). Each commits `registries/gates.toml` before
  the recorded run.
- **Slot only.** BD-228 appends its M2 slot to the GATE-GROW-VOI-01 row that BD-007 seeds (outcome RunsAppended).
- **What each of these seven beads gets:**
  - the `LEAD DECISION B3D-WP-00F-a` line;
  - a Scope step, an e2e `register_run_slot` step and an Added-by-B3 item;
  - checks that the first `--register` exits 0 and rewrites the file in canonical order, that repeating the same
    row refuses 240 (exit 8), and that a row with an `argv` key refuses 240. BD-228 also checks that a changed
    threshold refuses 240.
- **Unarmed kills.** BD-214, BD-227 and BD-886 have no gates.toml row and no register step, following the §36.1
  rule "Unarmed kills and decision entries" (B3D-WP-06b-01). Each writes the §36.1 KillAssessment and decision
  entry and closes with `output=`.

## Tests added for decided codes, hooks and gate rows

- **BD-213:**
  - `operating_yield_and_appreciation_exact`, `cost_view_none_through_m2` and `access_easements_adjust_nothing`;
  - the lane-mix test now expects 105, and there is an e2e `lanes_mixed` step.
- **BD-214:**
  - `stumpage_fiscal_year_mean`, `unmapped_label_dropped_and_listed` and `issuer_fiscal_year_counting`;
  - `haul_weighted_over_freightcards`, `outcome_mapping` and `kill_assessment_unarmed_form`;
  - an e2e `blocked_by_data` step.
- **BD-216:** `tenant_missing_fail_closed_record`, `tenant_corpus_fails_verdict_fail` and
  `holdout_commitment_salted`.
- **BD-217:** `first_window_retrospective_baseline`, `resolver_from_open_wood_1` and
  `calls_bd701_admit_and_escalation`.
- **BD-218:** `fixture_matches_frozen_scope`, `partial_hold_is_double_booking` and `replay_equals_crash_free_run`.
- **BD-219:** `reveal_verifies_commitment` and `outcomes_unread_before_scoring`.
- **BD-220:** `fmt_deccard_golden_voi_cases`, `voi_types_match_s14_7`, `risk_preference_is_s0` and
  `whatif_confirmation_denial_615`.
- **BD-221:** `ka6_evpi` (covers 119.66 with a gap ≤ 0.03), `fills_bd220_types` and `decision_card_inspect_rows`.
- **BD-222:**
  - `unregistered_trigger_key_218` and `duplicate_trigger_id_218`;
  - `salted_commitment_construction` and `salt_drawn_by_driver_only`;
  - `recipients_change_is_new_version` and `packet_field_order`;
  - `draft_leaves_tolerances_unset_197`;
  - `outlet_loss_maps_to_defer_thinning`, added by the lead agent for B3D-WP-11a-50.
- **BD-223:** `ka6_reads_estimand_and_closed_form`.
- **BD-224:** `deeper_descendants_checked_not_counted`, `quotebook_not_a_scored_mutation` and
  `manifest_digest_in_run_scope`.
- **BD-225:** `exact_is_enumeration`, `false_feasibility_vs_replay`, `bet_ci_paired_bootstrap` and
  `seed_unused_by_dev_runs`.
- **BD-226:** e2e `kill_wood_2` and `bet_dec_1` steps.
- **BD-227:**
  - `fires_iff_upper_below_one_dollar`, `useful_iff_lower_at_or_above_one_dollar` and
    `straddle_insufficient_evidence_dp_kept`;
  - `ton_weighted_mean_and_paired_bootstrap` and `kill_assessment_unarmed_form`.
- **BD-583:**
  - `rules_version_optional_at_load`, `formula_subtable_kinds` and `metric_ref_nonempty_unique`;
  - `excludes_ascending_in_1_9` (218) and `m1_fixture_rows`.
- **BD-701:** `predicate_rules`, `time_expanded_15min_grid`, `rcs_node_cap_indeterminate`,
  `des_fifo_order_time_resource_load` and `replay_violation_format`.
- **BD-703:** `no_double_sell_165`, `standard_revision_supersedes_cards_214`, `toml_keys_and_subtables` and
  `m1_fixture_rows_assumed`.
- **BD-886:** `t_buck_from_u_rate`, `stem_set_matches_bd157`, `same_host_as_bd157` and
  `kill_assessment_unarmed_form`.
- **BD-887:**
  - `portfolio_out_of_problem_stand_110` and `portfolio_unaffordable_menu_do_not_buy`;
  - `portfolio_philox_keys`, `portfolio_tie_break_repro` and `portfolio_verdict_mapping`.
- **BD-907:** `match_rule_exact_decimal_string`, `combined_filing_parent_cik_only`,
  `lag_edition_replaced_after_capture` and `snapshot_passes_release_accession`.

## Not applied, or read without a ruling (please decide; nothing was improvised)

1. **BD-217's no-pass close reason.**
   - 06b-10 says BD-217 closes NotApplicable citing BD-216's id. Under 00-15, `gate=<BD-216 id>` on BD-217 refuses
     240, because the record's bead is BD-216.
   - The form is left to the lead and is written as a flag in BD-217.
   - BD-218 and BD-219 record their own predeclared NotApplicable (evidence = BD-216's id) and close with `gate=`.
2. **BD-215 was not edited beyond the acceptance re-sync.** Two parts of it conflict with decisions:
   - "each format hashes under its own `derive_key("FMT-…")`" conflicts with 06a-01's per-type contexts;
   - its claim to add the DispatchReservation golden conflicts with 06a-02.
3. **ClaimType readings.** The plan states none of these:
   - GATE-WOOD-04 = Discipline. This also depends on 12-50, since BD-411 waits on the same choice.
   - GATE-WOOD-03 = Reconciliation.
   - GATE-DEC-03 = Discipline and GATE-DEC-01 = RobustValue, both kept from the existing text.
4. **Refusal-code reuse.**
   - 105 is reused in BD-213.
   - 218 is used in BD-222 for an unregistered or duplicate trigger key, although 218 is registered as
     DigestMismatch (exit 8).
5. **BD-222's commitment context.** The digest context for P-8 [salt, body] on plans that are not review plans is
   unnamed. §28.16 gives only `FMT-REVIEW-1/plan`.
6. **BD-222's `OutletLost.max_haul_mi`.** This is the lead agent's flag for 11a-50. `OutletLossEffect` carries no
   haul limit, so the field is read as the lost outlet's `OutletStability.haul_limit_mi`.
7. **BD-227's `material_band`.** It is set to the digest of the frozen $1/t band. It may instead be null under "no
   second band".
8. **BD-886's `outcome` mapping.** It mirrors 06b-02:
   - fired → ConfirmedHarmful;
   - held → ConfirmedUseful;
   - missing record or host mismatch → BlockedByData.
9. **BD-221's engine API.** "Declares nothing new" is read as "no new VOI data type", so the `VoiProblem` trait and
   `ParticleIdx` stay as BD-221's engine API.
10. **BD-220's milestone label.** It still carries the `m2` label, and br_idmap still says M2, although 07a-49 makes
    it M1. Labels other than open-b3 were not touched.
11. **BD-220's e2e.** It now drives the library, because the CLI verb steps moved to BD-221 with the verb rows.
12. **DRAFT_WP-06 flag.** 06b-01 keeps both homes. It flags B3D-WP-04-17's SHA-256 wording against 00-15's
    `output=` token.

## Owner and lead items written

Each item has a recommendation and a fail-closed state.

- **BD-213 (06b-03):** the value lead's four KAs.
- **BD-214 (06b-02):** the KILL-WOOD-2 bridge inputs.
- **BD-216:** the §28 owner reviews salt custody.
- **BD-218:** the §28 owner confirms the crash-point mapping.
- **BD-701 (06b-13):** the six fixtures.
- **BD-221 (05b-22):** the README interface row.
- **BD-222 (06b-16, item 4):** the draft compile.
- **BD-224 (06b-05):** DecisionCard's fifth field and PolicyArtifact's five fields.
- **BD-225 (06b-06):** the instance manifest, before month 9.
- **BD-583 (06b-11):** the kpis.toml launch rows.
- **BD-703 (06b-12):** the products.toml launch rows.
- **BD-886:** two items:
  - the H-B2-C fallback bead, plus the BD-262 edge, if the kill fires (06b-14);
  - REFERENCE-HOST.md (05a-35).
- **BD-907:**
  - the data lead confirms the manifest (06b-15);
  - the owner sets the SEC `redirect_hosts` and contact (03-30).

## Scratch and method

- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-06/apply/`, shared with WP-06a:
  - `cur/` holds the bases, and `cur/BD-222.v1.*` the pre-pass base of the late-row edit;
  - `patches/` holds the edit pairs, and `patches/BD-222.v1.py` the sub-agent's first-pass pairs;
  - `new/` holds the applied descriptions, and `apply_log.jsonl` the update log;
  - `dec/WP-06b.md` and `dec/WP-06b_beads.txt` are the register packets;
  - `route_now_06b.txt` is the final router output;
  - `fork_WP-06b_report.txt` is a copy of the sub-agent's transcript.
- **Tools:** the same `tools/patch.py` and `tools/apply.py` as WP-06a.
- **Not run:** `b3_route.py --done`, `br sync` by the sub-agent (the lead agent ran it at the end), git and cargo.
  Nothing was deleted.
