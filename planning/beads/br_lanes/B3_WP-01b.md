# B3 lane WP-01b report

Lane WP-01b of WP-01, 18 beads. Plan snapshot `planning/snapshots/plan_final.md`, sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523.

- Descriptions are in `$BUILD_SSD/tmp/brconv/b3/WP-01b/<plan-id>.md`. They were applied with `br update --description-file … --acceptance-criteria … --add-label b3 [--add-label open-b3] --no-auto-import --no-auto-flush`.
- Every acceptance begins with the `planning/beads/beads.tsv` done_when, verbatim, followed by an "Added by B3" list.
- Decision requests B3D-WP-01b-01 to -27 are in `planning/beads/br_lanes/B3_DECISIONS_WP-01b.tsv`.

## Beads

| br id | plan id | description bytes | tests named | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-048-h96 | BD-048 | 24062 | `e2e/claim_uu.sh`; 29 unit/property tests, e.g. `flip_margin_roundtrip_unbounded`, `flip_margin_roundtrip_bounded`, `flip_margin_roundtrip_joint` | none | none | B3D-WP-01a-40, B3D-WP-01a-47, B3D-WP-01b-01, B3D-WP-01b-02, B3D-WP-01b-03 |
| ff-bd-049-kpu | BD-049 | 21021 | `e2e/units_map.sh`; 20 unit/property tests, e.g. `typed_in_factor_109`, `out_of_box_210_domain_axis`, `outward_image_moisture` | none | none | B3D-WP-01a-41, B3D-WP-01b-04, B3D-WP-01b-05 |
| ff-bd-050-wfp | BD-050 | 20496 | `e2e/claim_derive.sh`; 29 unit/property tests, e.g. `nl1_weakest_colour`, `nl1_verified_needs_certified_enclosure`, `nl1_validated_regime_intersection` | none | none | B3D-WP-01a-42, B3D-WP-01a-48, B3D-WP-01a-50, B3D-WP-01a-55, B3D-WP-01b-06, B3D-WP-01b-07 |
| ff-bd-051-zn3 | BD-051 | 21835 | `e2e/claim_read.sh`; 46 unit/property tests, e.g. `g_exec_renders_state`, `refusal_211_only_when_number_demanded`, `g_aoa_outside_212` | none | none | B3D-WP-01a-48, B3D-WP-01a-56, B3D-WP-01a-57, B3D-WP-01b-05, B3D-WP-01b-08, B3D-WP-01b-09, B3D-WP-01b-10 |
| ff-bd-052-244 | BD-052 | 22455 | `e2e/envelope_summary.sh`; 31 unit/property tests, e.g. `fold_weakest_class_meet`, `fold_weakest_color_composition`, `fold_states_never_upgrade` | none | none | B3D-WP-01b-11, B3D-WP-01b-12, B3D-WP-01b-13, B3D-WP-02a-02 |
| ff-bd-053-fkp | BD-053 | 15835 | `e2e/gate_time_01.sh`; 13 unit/property tests, e.g. `gate_time_01::oracle_1900_2200`, `gate_time_01::kat_bounds`, `gate_time_01::kat_worst_denominator` | none | none | B3D-WP-01a-12, B3D-WP-01a-60, B3D-WP-01b-14, B3D-WP-01b-15, B3D-WP-01b-16 |
| ff-bd-054-xs3 | BD-054 | 14502 | `e2e/gate_unit_01.sh`; 8 unit/property tests, e.g. `gate_unit_01::a_constants_roundtrip`, `gate_unit_01::a_44_12_requires_edition`, `gate_unit_01::b_planted_refusals` | none | none | B3D-WP-01b-16 |
| ff-bd-055-37a | BD-055 | 14723 | `e2e/gate_claim_01.sh`; 17 unit/property tests, e.g. `gate_claim_01::a_nl_props_1e5`, `gate_claim_01::b_compile_fail`, `gate_claim_01::c_resolution_preserves` | none | none | B3D-WP-01b-09, B3D-WP-01b-16 |
| ff-bd-056-qy6 | BD-056 | 14433 | `e2e/gate_sup_01.sh`; 11 unit/property tests, e.g. `gate_sup_01::a_planted_cross_support`, `gate_sup_01::a_owner_codes_not_120_102`, `gate_sup_01::b_overlap` | none | none | B3D-WP-01a-44, B3D-WP-01b-16, B3D-WP-01b-17 |
| ff-bd-057-8xz | BD-057 | 12491 | `e2e/gate_claim_02.sh`; 9 unit/property tests, e.g. `gate_claim_02::a_uu_coverage_100pct`, `gate_claim_02::b_eps_cite_refclass`, `gate_claim_02::b_seed_mode_recorded` | none | none | B3D-WP-01b-16 |
| ff-bd-058-d70 | BD-058 | 16639 | `e2e/canonical_p8.sh`; 24 unit/property tests, e.g. `golden_137_bytes`, `key_order_raw_bytes`, `no_normalization` | BD-058 → BD-040 (218 `Refusal`) | none | B3D-WP-01a-06, B3D-WP-01a-09, B3D-WP-01a-18, B3D-WP-03-21, B3D-WP-03-45 |
| ff-bd-059-v4a | BD-059 | 13433 | `e2e/wp01_exit.sh`, 7 steps (clean tree; 3 gate exports re-derived; 4 xtask checks; API listing against CONTRACT.md; listing digest; staged close reason; `check-close-reasons` over every WP-01 close); 6 negative controls; listing-determinism property | none | none | B3D-WP-01b-18 |
| ff-bd-653-ajxd | BD-653 | 16391 | `e2e/discount.sh`; 28 unit/property tests, e.g. `add_sub_mul_divmod_vectors`, `gcd_reduces`, `no_negative_zero` | BD-653 → BD-058 (FMT-DISCOUNT-1 P-8 golden) | none | B3D-WP-01a-22, B3D-WP-01b-19, B3D-WP-02a-02 |
| ff-bd-654-q2qv | BD-654 | 13573 | `e2e/robust.sh`; 16 unit/property tests, e.g. `same_latent_cancels_exact_2`, `coincident_distinct_values_do_not_cancel`, `zero_coefficient_requires_identity_checks` | none | none | B3D-WP-01b-20 |
| ff-bd-700-f0xj | BD-700 | 18120 | `e2e/data_contract.sh`; 20 unit/property tests, e.g. `value_bridge_identity_holds`, `value_bridge_identity_violation_refused`, `value_bridge_mixed_currency_116` | BD-700 → BD-039 (`Money`); BD-700 → BD-042 (`EvidenceClass`) | none | B3D-WP-01a-03, B3D-WP-01b-21, B3D-WP-01b-22, B3D-WP-01b-23, B3D-WP-01b-24 |
| ff-bd-733-ckxs | BD-733 | 13350 | `e2e/evidence_outcome.sh`; 15 unit/property tests, e.g. `evidence_outcome_roundtrip_six`, `evidence_outcome_reject_unknown_spelling`, `kill_assessment_golden` | BD-733 → BD-039 (`Money` in `KillAssessment`) | none | B3D-WP-01b-25 |
| ff-bd-734-gtyr | BD-734 | 13583 | `e2e/real_eligibility.sh`; 23 unit/property tests, e.g. `golden_real_source_data`, `golden_real_outcome_claim`, `golden_real_action` | none | none | B3D-WP-01b-26, B3D-WP-02a-02 |
| ff-bd-813-tz96 | BD-813 | 12613 | `e2e/ratify.sh`; 13 unit/property tests, e.g. `ratification_golden`, `digest_changes_with_plan`, `digest_changes_with_version` | BD-813 → BD-058 (FMT-RATIFY-1 is P-8) | none | B3D-WP-01b-27, B3D-WP-02a-02, B3D-WP-02b-03 |

All 18 beads carry the labels `b3` and `open-b3`; BD-058 has `open-b3` only because other lanes filed requests against it. After the six edges were added, `br dep cycles` reports no cycles. No plan edge was removed.

## Handoffs

- WP-01a (BD-030): no builder is named for `FootprintRef`/`FootprintGranularity` (B3D-WP-01b-24); BD-030 is recommended. `PlanDigest` and `Signature` are defined in BD-813 (`fforest-core::authz`, where §28.6 declares them), so BD-030 must not define them too.
- WP-01a (BD-042/BD-044): BD-048 lists `UuTerm`, `FlipMargin`, `FlipBound` and `NotStated`, but BD-044's `Claim.uu` needs them first. B3D-WP-01a-47 (BD-044 declares them) and B3D-WP-01a-40 (BD-042 builds `NotStated`) disagree; one answer must fix their home. BD-048 is written to fit either.
- WP-01a (BD-033/BD-039): BD-653 defines `Compounding`, and BD-039 reuses it. `Rounding`/`RoundingRule` come from BD-033, consistent with B3D-WP-01a-22.
- WP-01a (BD-039, BD-040, BD-042): there are new dependents: BD-700 → BD-039, BD-700 → BD-042, BD-733 → BD-039 and BD-058 → BD-040. None of these beads may later gain an edge back to its dependent.
- WP-01a (BD-044/BD-050): B3D-WP-01b-06 (the source of the transform cap) and B3D-WP-01a-55 describe the same gap; decide them together. B3D-WP-01a-42, -48 and -50 also change BD-050's NL tests.
- WP-01a (BD-052): BD-052 builds `FamilyKind` (S0). Do not duplicate it.
- WP-00 (BD-007): the FMT-GATE-1 rows for GATE-TIME-01, GATE-UNIT-01, GATE-CLAIM-01, GATE-SUP-01 and GATE-CLAIM-02 have neither stated values nor a named writer (B3D-WP-01b-16).
- WP-00 (BD-009): BD-059 runs `xtask check-close-reasons` over every WP-01 bead close.
- WP-20 (BD-635): `xtask check-programs` should parse `[[outcome]]` spellings using BD-733's exact `EvidenceOutcome` names.
- WP-02 (BD-083): the form of the sealer-status input to the BD-052 envelope fold is open (B3D-WP-01b-12). Whatever B3D-WP-02b-03 decides, M0 signing stays in `fforest-sealer` or the drill, never in `fforest-core` (BD-813).
- WP-03 (BD-090): `DataLaneProvenance` reaches `Epistemic.provenance` through BD-303; a BD-052 edge would create a cycle (B3D-WP-01b-11). B3D-WP-03-45 (the `MillJurisdiction` P-8 spelling) must be settled before BD-058's FMT-MILLU-1 drive vector freezes. B3D-WP-03-21 asks whether BD-058 becomes an interface bead.
- WP-03 (BD-100): if B3D-WP-01b-17 (b) is chosen, BD-056 plants the 257 cross-EVALID row. BD-100 is already an ancestor through BD-149, so no edge is needed.
- WP-08 (BD-274): at M0, G-AOA in BD-051 needs a caller-supplied AoA verdict and fails closed with 212 (B3D-WP-01b-08).
- WP-08 (BD-270): BD-270 validates the persisted gate, kill and closure associations over BD-733's `KillAssessment` wire.
- WP-08 (BD-271): the GATE-TIME-01 oracle capture must be verified before testpit exists (B3D-WP-01b-14).
- WP-08 (FMT-CALCERT-1): the form of the WithinTolerance certificate scope as an input to the fold is open (B3D-WP-01b-12).
- WP-09 (BD-303, BD-315): BD-303 binds provenance into the envelope. The claim-ceiling verdict from BD-315 is a fold input that fails closed (B3D-WP-01b-11, -12).
- WP-06 (BD-222): `PlanOfRecord.digest`/`supersedes` and `PlanLine.id` use the S0 `PlanDigest` and `PlanLineId` that BD-813 ratifies.
- WP-12 (BD-390): `fforest-authz`/`fforest-authd` mint `HumanRoot` and do the signing and verification. They consume the key-free BD-813 (FMT-RATIFY-1) and BD-734 (FMT-REALELIG-1) wires.
- Lead: `B3_DECISIONS_WP-01b.tsv` holds 27 requests. Where -13, -19, -26 and -27 need a derive_key context, they cite the shared gap B3D-WP-02a-02 rather than filing it again. BD-058 cites B3D-WP-01a-06 (owner of `fforest-core::sha256`), which its SHA-256 golden needs.
- Lead: BD-059's done_when in `beads.tsv` ends with "`xtask check-close-reasons` passes over every WP-01 bead close", but the `plan_final.md` table row does not have that clause. The bead uses the `beads.tsv` text, which is the superset, and covers the clause in Scope and Tests.
- Lead: BD-813's acceptance uses the true plan text, without the CSV wrapping quotes or doubled `""`.

## br_check result

- `br sync --flush-only --json` exported 639 issues with errors [].
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-01b/check.md` reports problems=901 across the workspace. All are `structure` rows on other WPs' beads that are still in progress.
- **No row names a WP-01b plan id or br id.** That covers structure, fidelity (done_when verbatim), edges and banned pointers.
- `br dep cycles` finds no dependency cycles.
