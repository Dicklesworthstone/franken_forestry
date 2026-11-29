# B3 lane WP-02b report

Lane WP-02b covers 18 WP-02 beads, all elaborated and applied with `br update` (labels `b3` and `open-b3` on every
bead). The plan snapshot is `planning/snapshots/plan_final.md`, sha256
80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523. Description files are under
`$BUILD_SSD/tmp/brconv/b3/WP-02b/<plan-id>.md`. Decision requests are in
`planning/beads/br_lanes/B3_DECISIONS_WP-02b.tsv` (20 rows, B3D-WP-02b-01 to -20).

There were no splits. BD-088 and BD-652 were each checked and kept whole; the reasons are in their Considerations.
One edge was added.

## Beads

| br id | plan id | desc bytes | tests named | edges added | splits | OPEN-B3 |
|---|---|---|---|---|---|---|
| ff-bd-078-7p2 | BD-078 | 11249 | `gate_ledger_01::{crash_every_boundary_seeds_0_999, chain_audit_100pct, asof_replay_bit_identical, corrupt_final_frame_218, torn_tail_recovered, gc_during_commit_no_dangling, paused_stager_238_identical_bytes, paused_validator_blocks_takeover}`; binds BD-651 `lockproc::*`, `crashfs::*` and BD-652 `recovery::*`; `e2e/gate_ledger_01.sh` | none | none | 11 |
| ff-bd-079-bk7 | BD-079 | 8785 | `gate_anchor_01::{all_batches_eligible, a1_backdated_commit_225, a2_witness_outage_225, a3_overlapping_bounds_225, a4_later_vintage_225, one_late_receipt_fails_gate, sim_batch_exempt, manifest_mismatch_225, equal_bound_225}`; `e2e/gate_anchor_01.sh` | none | none | 11, 12 |
| ff-bd-080-1vf | BD-080 | 11183 | `sealer::startup::{refuses_wrong_uid, refuses_loose_store_mode, accepts_provisioned_layout}`, `sealer_user_sh::{dry_run_golden_linux, dry_run_golden_macos}`; `e2e/sealer_host.sh` | none | none | 04, 05 |
| ff-bd-081-q8w | BD-081 | 14906 | frozen protocol fixtures F01–F16; `peer_uid_from_socket_not_frame`, `role_check_every_request`, `single_batch_admission`, `no_seed_api_outside_sealer`; `prop_index_dense`, `prop_retry_idempotent`; `e2e/sealer.sh` | none | none | 01, 02, 03, 04, 06 |
| ff-bd-082-qql | BD-082 | 9806 | `cell_gym::{files_created_0600, dirs_0700, agent_append_denied, agent_read_denied}`, `sealed_replay::{status_signed_when_all_match, status_219_redacted, adds_no_socket_call, after_close_ordinary_replay}`; `prop_status_iff_all_match`; BD-082 steps in `e2e/replay.sh` | none | none | 06, 19 |
| ff-bd-083-ktf | BD-083 | 8142 | `probe::{separated_on_provisioned_host, absent_when_stopped, absent_when_same_uid, absent_when_store_readable, absent_when_socket_mode_wrong, absent_on_error}`, `confirm::refuses_618_when_absent`, `scores::labelled_unsealed_when_absent`; `e2e/sealer_probe.sh` | none | none | 02, 04, 05, 07 |
| ff-bd-084-6p6 | BD-084 | 9361 | 5 compile_fail doctests and 5 positive twins in `seal.rs`; `seal::{same_seed_intrusion_fails, neighbour_seed_intrusion_fails, open_inside_arena_roundtrip, no_debug_leak, quote_receipt_bytes_carry_no_secret, public_api_scan}`; `prop_no_secret_in_wire`; `e2e/seal_doc.sh` | none | none | 01, 02 |
| ff-bd-085-7gn | BD-085 | 8001 | `toy_world::{receipts_replay_inside_sealer, truth_only_in_store, canaries_planted_per_class, agent_sees_only_receipts_and_digests, class_at_least_per_isa, deterministic_rerun}`; `prop_secret_variation_public_invariance`; `e2e/toy_world.sh` | none | none | 04, 08 |
| ff-bd-086-fpx | BD-086 | 10055 | `attacks_toml::{parses_twenty_toy_rows, rows_sorted_by_id, row_digest_derive_key, missing_row_refused, duplicate_id_refused, duplicate_toml_key_527, fixture_sha_mismatch_refused}`, `check_seal::{deterministic, runs_as_unprivileged_account, t19_planted_secret_slot_fails, t12_wrong_caller, t13_t16_canary_scan}`, `session::{codec_roundtrip, digest_derive_key}`; `e2e/check_seal.sh` | none | none | 05, 09 |
| ff-bd-087-b4q | BD-087 | 10015 | `seal_scope::{p8_golden, observed_mismatch_refused}`, `seal_verdict::{missing_session_not_pass, probe_absent_not_pass, any_breach_fires_kill}`; re-derivation check; `e2e/gate_seal_01.sh` | none | none | 05, 10, 11 |
| ff-bd-088-j7w | BD-088 | 10286 | `check_det::{clean_tree_exits_0, planted_f64_sin_exits_8, planted_powf_via_alias_exits_8, det_module_allowed, undeclared_dependency_exits_8, per_isa_kernel_not_scanned}`, `gate_det_01::{serial_parallel_equal, cancel_resume_equal, cross_isa_digests_equal, no_thread_variant_certificates, per_target_certificates}`; `e2e/gate_det_01.sh` | none | none | 11, 13 |
| ff-bd-089-y90 | BD-089 | 9286 | `e2e/wp02_exit.sh`: record resolution and verdicts, FF-AS-00 admission, `xtask check-close-reasons`, ancestors closed, interface listing digests; two planted negatives | none | none | 20 |
| ff-bd-540-3im5 | BD-540 | 10718 | `intake::{clean_export_imports, second_import_returns_prior_id, missing_blob_240, mutated_scope_240, forged_execution_240, wrong_cargo_lock_240, filename_digest_mismatch_240, noncanonical_json_240, wrong_definition_240, kill_assessment_domain, cross_impl_goldens}`; `prop_any_byte_flip_refused`; `e2e/gate_intake.sh` | none | none | 14 |
| ff-bd-651-ty7l | BD-651 | 11287 | `lockproc::{head_replacement_single_writer, broken_head_lock_admits_two, stale_before_lock_238, stale_after_lock_blocks_takeover, racing_genesis_single_winner, lock_file_identity_stable}`, `crashfs::c1_cas_synced` … `crashfs::c8_after_ack`; `e2e/ledger_crash.sh` | none | none | 15 |
| ff-bd-652-7ehv | BD-652 | 14173 | `recovery::*` (19 tests: goldens, scoped digests, index, 241, no-init, occurrences, leases, revocation, α, reservations, gap-free reopen, pre-N−1 reader, trust roots, tombstone, backup/cache resurrection, 243); `e2e/recovery.sh` | `ff-bd-652-7ehv` depends on `ff-bd-067-p2d` (done_when "replay returns 243" runs BD-067's replay verb; same WP, no cycle) | none | 03, 16 |
| ff-bd-750-hghx | BD-750 | 9446 | `admit_probe::{metadata_only_refused, test_edge_unifies_feature, conformance_edge_ignored}` (plan names) plus `admit_probe::{row_fields_populated, locked_build_required, features_digest_stable}`; `e2e/admit_probe.sh` | none | none | 18 |
| ff-bd-840-u40t | BD-840 | 8833 | `bundle::{clean_golden_verifies, flipped_cas_byte_218, flipped_anchor_byte_218, flipped_certificate_byte_218, missing_cas_object_218, thread_variant_cert_refused, unlisted_kernel_refused, bad_witness_token_no_anchor, manifest_mismatch_no_anchor, unanchored_registration_225, no_network_no_write}`; `prop_any_flip_refused`; `fuzz/bundle_manifest_decode`; `e2e/bundle.sh` | none | none | 12, 17 |
| ff-bd-865-9jxn | BD-865 | 17280 | `wire::tests` (creq/quote/receipt/receipt_core/transcript_head golden roundtrips, `transcript_entry_goldens_roundtrip`, `disposition_all_variants_roundtrip`, `tightening_option_cases`, `rejects_short_bytes`, `rejects_trailing_bytes`, `rejects_noncanonical`, `quote_id_is_derive_key_over_other_fields`, `request_digest_excludes_quote_id`, `quote_n_follows_condition_order`, `frames_roundtrip_all_four_calls`, `frame_length_mismatch_refused`); `prop_decode_encode_identity`, `prop_canonical_uniqueness`, `prop_field_change_changes_digest`, `prop_transcript_chain`; `fuzz/sealer_wire_decode`; `e2e/sealer_wire.sh` | none | none | 01, 02, 03 |

Acceptance criteria for every bead are the existing br acceptance text, kept verbatim as a prefix, followed by an
`Added by B3:` block. Every bead already had a dependent, so no "no dependents" problem arises.

## Handoffs

**To WP-02a**
- B3D-WP-02b-01: the canonical binary byte rule should be one S0 rule owned with BD-060's FMT-LEDGER-1 codec, so
  that BD-865's wire uses the same rule.
- B3D-WP-02b-02: BD-066's `DeterminismClass` must be importable by the K4 wire module. S0 placement is recommended.
- B3D-WP-02b-12: put the M0 225 eligibility predicate in BD-068 (`fforest-ledger::witness`). BD-079 and BD-840
  consume it.
- B3D-WP-02b-17: BD-070 owns the `ledger bundle verify` output schema, and it needs the bundle format.
- B3D-WP-02b-19: BD-067's `ledger replay` needs a sealed-certificate path that returns only the sealer's `status`
  result and makes no fifth socket call.
- BD-068: the GitReceive token verifier must work offline, with keys carried in the bundle or pinned in the repo.
  BD-840 depends on this.
- BD-067: the new edge BD-652 → BD-067 is in place. BD-067's lost-reader and erased-payload 243 fixtures can come
  from BD-652's drill; coordinate so there is only one fixture set.
- BD-077: rerun `xtask admit-probe` after BD-072–BD-076, so that the `ClosureProbe` rows FF-AS-00 cites exercise
  the admitted runtime (B3D-WP-02b-18).

**To WP-00**
- idrefs row BD-626 → BD-540 (`producer?`): BD-626's fixture expects BD-540, a WP-02 descendant, to pass
  `xtask check-artifacts`. BD-540 declares that it consumes FMT-GATEREC-1 and FMT-GATE-1 from BD-007 through BD-029.
  WP-02b changes no edge. WP-00 or the lead should decide whether BD-626's clause is a forward note.
- B3D-WP-02b-11: the `registries/gates.toml` rows for GATE-LEDGER-01, GATE-ANCHOR-01, GATE-SEAL-01 and GATE-DET-01
  (BD-007): author, claim type, threshold, scope strings and run commands.
- B3D-WP-02b-14: BD-007's export contract should state how evidence blobs are named and how each `inputs` digest is
  computed.
- B3D-WP-02b-09: register the `xtask check-seal` refusal codes in `registries/refusals.toml`.

**To WP-07**
- BD-237 re-runs BD-081's frozen protocol fixtures unchanged. The proposed path is
  `fforest-gym/tests/fixtures/sealer_protocol/`.
- BD-252 adds the `full` rows to BD-086's `registries/attacks.toml`.
- BD-241's BitwisePortable lint and BD-088's `xtask check-det` should share one banned list (B3D-WP-02b-13).
- BD-230 owns `TaskEquivKey`. Until then, BD-081 at M0 uses the lock key that B3D-WP-02b-06 decides.

**To WP-08**
- BD-282 should reuse the M0 225 predicate (B3D-WP-02b-12).
- BD-291 cites a GATE-ANCHOR-01 Pass that was measured on synthetic Shadow batches. WP-08 should decide whether the
  real M0 registrations (BD-289) need a re-check against the same predicate.
- BD-735 FMT-ADVCASE-1: does the M0 GATE-SEAL-01 run need a §35.5 domain witness (B3D-WP-02b-10)?
- BD-270 revalidates the records that BD-540 imports.

**To WP-09**
- BD-309 exposes BD-083's probe as the `sealer` component of `fforest doctor`.

**To WP-12**
- §28.8 has S1 effects/authd and the arena/sealer consume FMT-RECOVERY-1 "with no kernel ledger imports". BD-652's
  DTOs must be placed so that BD-005's layer check allows those consumers.

**To the lead**
- BD-865's br acceptance text carries TSV quoting artifacts: a leading and trailing `"`, and a doubled
  `""FMT-CREQ-1/quote""`. They are kept verbatim as the prefix; the lead may want to normalize them.
- B3D-WP-02b-03: an M0 signature primitive is needed before OPEN-AUTH-1's M2 date (transcript heads,
  SealerAttestation, the recovery manifest and receipt).
- B3D-WP-02b-04: the sealer's peer credential, clock and entropy under INV-CX-1, P-5 and `#![forbid(unsafe_code)]`.
- B3D-WP-02b-20: the mechanism for recording the WP-02 interface freeze (§41.3) at BD-089.

## br_check result

I ran `br sync --flush-only --json`, then
`python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-02b/check.md`.

- The workspace total is `problems=1002 (structure 1002); issues=639 tasks=618 plan_beads=618 phase=B3`. All of
  these belong to other lanes' beads that are still skeletons.
- No row names any of this lane's 18 br ids or plan ids, so this lane has 0 problems.
- The flushed `.beads/issues.jsonl` descriptions match the lane files byte for byte (whitespace-trimmed).

A lane self-check also passed:
- nine headings in order;
- 1.5–40 KB per bead;
- no pointer phrasing before a § outside Provenance;
- plan done_when contained;
- every TSV row's beads carry `OPEN-B3 <req_id>` in Considerations.
