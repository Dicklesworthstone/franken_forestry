# B3 apply pass, lane WP-17

Lane WP-17 covers FS-2 western and BC growth: 15 beads, BD-670 to BD-683 and the exit BD-689. The pass folded every
lead decision routed to the lane, and every decided `OPEN-B3` id its beads cited. The procedure is
`planning/beads/br_lanes/MO_B3_APPLY.md`, and the register is `planning/beads/B3_DECISIONS.md`.

Every bead cites:
- `plan_final.md` sha256 `80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523`;
- the assembled `plan_now.md` sha256 `d1eaa674ab6328e7bce072309e694ef72e8342dcaf113e5a5f7f49b260903272`.

BD-682 also cites the plan as re-assembled at the end of the pass, sha256
`7faa9d27aeb766787271e4dff941c17d922ea69e98a9f12f453d4403429e7b96`, for B3D-LEAD-22b's text.

## Summary

- **Route rows.** 53 of 53 applied. "Applied" means the routed id has a `LEAD DECISION <id>:` line in that bead's
  Pinned specifics, and Scope, Interfaces, Tests and Acceptance match it.
  - The router gave 52 rows at the start. B3D-LEAD-22b (BD-682) was routed during the pass, so the router was
    re-run. A last re-run gave the same 53 (bead, id) pairs.
  - `b3_route.py --done` was not run.
- **Cited requests.** Every `OPEN-B3` id cited by a WP-17 bead has an accepted register entry, and all are folded. A
  scripted check of cited and routed ids against each bead's LEAD DECISION lines found none missing.
- **OPEN-B3 left.** None. `open-b3` was removed from all 15 beads. `b3` is on all 15. The other labels are
  unchanged: `m3` and `wp-17` everywhere, `gate` on BD-681 and BD-682, and `wp-exit` on BD-689.
- **Edges.** None added.
  - Every decided edge was already in br: BD-674 → BD-672, BD-675 → BD-672, BD-677 → BD-674 and BD-682 → BD-675.
  - Checked by blocks-only reachability:
    - BD-682 reaches BD-044 (B3D-LEAD-22b's constructor);
    - BD-472 reaches BD-682 through BD-689;
    - BD-470 reaches BD-683 through BD-689 (B3D-WP-15a-06);
    - BD-673 reaches BD-104;
    - BD-680 reaches BD-194 but not BD-475;
    - BD-683 does not reach BD-470.
- **Acceptance.** Each acceptance field is br's done_when verbatim, then "Added by B3:", then the description's
  Acceptance items after the first.
  - BD-682's prefix is the lead's B3D-LEAD-22b mirror, which ends "…; commit one Claim per model stating its pooled
    holdout coverage (B3D-LEAD-22b)."
  - Item 7 of the last section explains how that prefix was briefly reverted, and how it was restored.
- **Sizes.** From 16,759 B (BD-683) to 39,574 B (BD-670), all within 1,500–40,000.
- **Checks.**
  - `br sync --flush-only --json`: errors `[]`.
  - `br_check.py --phase B3`: 7 problems, all structural (BD-090, BD-092, BD-283, BD-297 and BD-847), and no row
    names a WP-17 bead.
  - `check_open_b3.py`: the WP-17 count is **0**, and `by_lane` has no WP-17 key.

## Method (every bead)

1. Dumped br's current description and acceptance as the base. Wrote a line-range and string patch per bead, applied
   with a Python script, into `$BUILD_SSD/tmp/brconv/b3/WP-17/apply/new/`.
2. A validator checked each result:
   - the nine headings in order;
   - no `see/per/as in/cf. §n` pointer outside Provenance;
   - a size of 1.5–40 KB;
   - both plan shas;
   - no decided `OPEN-B3` line left;
   - a `LEAD DECISION <id>:` line in Pinned specifics for every cited or routed id;
   - an acceptance prefix equal to br's;
   - a first Acceptance item that restates the done_when.
3. Applied each bead with one `br update <id> --description-file … --acceptance-criteria "$(cat …)" --add-label b3
   --remove-label open-b3 --no-auto-import --no-auto-flush --json`.
4. Verified each with `br show`: the stored description and acceptance equal the files, and the labels are as listed.

## Per bead

"Folded" lists the decisions folded in this pass. Ids are B3D-WP-… unless the id says otherwise.

| Bead | br id | Folded | Route rows applied | OPEN-B3 left | Labels | Bytes |
|---|---|---|---|---|---|---|
| BD-670 | ff-bd-670-z4pv | 15a-06, 17-01, 17-02, 17-03, 17-10; uses the 17-15 `"<GATE>/<scope>"` spelling | 4/4 (17-01, -02, -03, -10) | none | b3; open-b3 removed | 39,574 |
| BD-671 | ff-bd-671-1ws1 | 05a-104, 17-10 | 2/2 (05a-104, 17-10) | none | b3; open-b3 removed | 17,411 |
| BD-672 | ff-bd-672-ca81 | 17-05 (OR/WA half), 17-09, 17-10, 05a-54 (named by 17-05) | 2/2 (17-05, -10) | none | b3; open-b3 removed | 23,224 |
| BD-673 | ff-bd-673-lovc | 17-01, 17-02, 17-03, 17-04, 17-05 (BC half), 17-15 | 6/6 (17-01 to -05, -15) | none | b3; open-b3 removed | 26,854 |
| BD-674 | ff-bd-674-mptg | 17-01, 17-06, 17-07, 17-08, 17-09, 15b-15 item 5 | 5/5 (17-01, -06, -07, -08, -09) | none | b3; open-b3 removed | 26,838 |
| BD-675 | ff-bd-675-lo0l | 17-01, 17-06, 17-07, 17-09, 17-15, 17-17, 15b-15 item 5 | 6/6 (17-01, -06, -07, -09, -15, -17) | none | b3; open-b3 removed | 21,460 |
| BD-676 | ff-bd-676-7gjv | 17-01, 17-05, 17-11, 17-16, 17-18 | 5/5 (17-01, -05, -11, -16, -18) | none | b3; open-b3 removed | 23,038 |
| BD-677 | ff-bd-677-2u2w | 17-01, 17-03, 17-05, 17-10, 17-11, 17-18 | 5/5 (17-01, -03, -05, -11, -18) | none | b3; open-b3 removed | 19,266 |
| BD-678 | ff-bd-678-hdrq | 17-01, 17-03, 17-11 | 2/2 (17-01, -11) | none | b3; open-b3 removed | 17,348 |
| BD-679 | ff-bd-679-u75j | 17-12 | 1/1 (17-12) | none | b3; open-b3 removed | 19,117 |
| BD-680 | ff-bd-680-pnt8 | 17-13, 11b-12, 06a-30, 15a-15 | 1/1 (17-13) | none | b3; open-b3 removed | 20,021 |
| BD-681 | ff-bd-681-ehl4 | 17-06, 17-07, 17-08, 17-14, 17-15, 17-17; 15b-15 item 3 (consumer note) | 4/4 (17-06, -07, -08, -15) | none | b3, gate; open-b3 removed | 19,716 |
| BD-682 | ff-bd-682-j7bm | 17-03, 17-05, 17-08, 17-14, 17-15, 17-19, B3D-LEAD-22b; 15b-15 item 3 (consumer note) | 5/5 (B3D-LEAD-22b, 17-05, -08, -15, -19) | none | b3, gate; open-b3 removed | 32,688 |
| BD-683 | ff-bd-683-fyoe | 15a-06, 17-01, 17-15 | 3/3 (15a-06, 17-01, -15) | none | b3; open-b3 removed | 16,759 |
| BD-689 | ff-bd-689-d2hc | 15a-06, 17-14, 17-15, 17-19 | 2/2 (17-15, -19) | none | b3, wp-exit; open-b3 removed | 18,205 |

### Main content folded

- **BD-670.**
  - ISO 3166-2 region strings.
  - `Fs2Admission { member, regions }` with the 716 rule. Accepting a SpeciesCode never admits a member.
  - `FMT-BCCORPUS-1` as an S0 codec in `fforest-core::data_contract`.
  - The BC DTO vocabularies and the posture spelling `"<GATE>/<scope>"`.
  - `FS1_FROZEN` and the SchemaEvolutionContract rows.
- **BD-671.**
  - One ConversionCard per species, with method ids `BC-DBH-1.3M@BCFM-2`, `EXCEPTIONAL-HEIGHT@<h>m` and the US
    form.
  - An Assumed card makes converted-DBH comparisons Indeterminate.
- **BD-672.**
  - The OR/WA split: train_as_of = year-end of max_invyr − 5, with B3D-WP-05a-54's publication dates.
  - The coastal FVS_VARIANT filter "PN"/"WC" [U], with a county-list fallback, and no STDORGCD. No production compile
    runs until the field is confirmed or the list is filed.
  - Per-SPCD handling.
- **BD-673.**
  - `sources.toml` keys `bcgov.psp`, `bcgov.bec` and `bcgov.results`.
  - The BC → SPCD species table and the plot-exclusion rule.
  - `tpa` held as stems/ha, and public `derive_key` ids.
  - The BC split, and held_gates `"GATE-GROW-FS2-HOLDOUT-01/bc"`. The hold receipt is the `bc` slot's evidence.
- **BD-674.**
  - `FS2_ADMISSION` for PN/WC.
  - τ = Δt/B, with B read from source and recorded in the `dds.rs` header.
  - `lab/fvs-pnwc/{build.sh, generate.sh, design.toml}`, FF-ORA-FVS-PN/WC and the `fvs_pnwc` fixtures.
  - The 40-stand design and the clean-room `pnwc_volume` member.
- **BD-675.**
  - The FVS-embedded ORGANON route, the sbom row rule and the whole-token clearance predicate.
  - The morg hold receipt is the slot's evidence (`"GATE-GROW-FS2-ORACLE-01/morg"`). No lab is built while held.
- **BD-676.**
  - Per-SPCD fits.
  - The SPCD 263 Poisson ingrowth sub-model.
  - The exact IndependentCensoring assumption string.
  - DIA rounding of 0.1 in, `meas_sd` filed from a QA source, and the D_0* range.
- **BD-677.**
  - BEC-variant folds under BD-169's rule.
  - BC ingrowth at the training-median stems/ha.
  - BC DBH in cm with Field Manual rounding [U]. Mortality is fitted.
- **BD-678.**
  - Ingrowth uses the BD-676/BD-677 members.
  - The derived RESULTS stocking residual, and OPEN-REG-2's 700.
- **BD-679.**
  - Disjoint Thin dose boxes (218 on overlap), Herbicide, and FertilizeNP as Indeterminate.
  - The param_cov and cross_invariants contexts. Lifted members add no entry.
- **BD-680.**
  - 210 for degenerate input, and Drought 218.
  - The DegradeRule fixtures, with `DegradeRuleRef = derive_key("FMT-LOT-1/DegradeRule")`.
  - K1 emits only the event and the damage (B3D-WP-15a-15).
- **BD-681.**
  - Slots `pnwc` and `morg`, with the exact applicability string.
  - 716 controls: a US-OR stand holding SPCD 131, and a CA-BC stand under M-FVS-PN.
  - The design digest in `inputs`, and TIMEINT 5 × 10 cycles.
  - The M3 exit-gate status.
- **BD-682.**
  - Slots `orwa` and `bc`. BC m³/ha is never converted.
  - Skill bounds are required, else the slot is Pending. Holm at 0.05.
  - CA-BC's single-member comparison is NotApplicable, with the Fs2Admission digest as evidence. The BC small-stem
    stratum is Indeterminate while the card is Assumed.
  - **B3D-LEAD-22b:** one FMT-CLAIM-2 Claim per evaluated model, through BD-044's `Claim::new`:
    - it states the model's pooled 80% coverage at n_eff;
    - its provenance carries the epoch and stratum results;
    - it cites the gate record;
    - it is in world `Real { tenant: PUBLIC_TENANT }`.

    The record's `inputs` list the ClaimIds. BD-472 cites the Claim as `PlanCertificate.forecast_error`, as a
    citation and never a G-WORLD join (114).
- **BD-683.**
  - B3D-WP-15a-06 in full: the owner split, the additive-v2 rule, the contract constants, the falsifier, and filing
    in the B3D-WP-04-17 form.
  - The 716 matrix through the Fs2Admission lookup.
  - Posture scopes `pnwc`, `morg`, `orwa` and `bc`. The hold digests are BD-675's and BD-673's receipts.
- **BD-689.**
  - The EvidenceOutcome mapping, recorded in the WP-17 closure decision entry (B3D-WP-04-17 / 06b-01 form):

    | Verdict | EvidenceOutcome | Closes the slot? |
    |---|---|---|
    | Pass | ConfirmedUseful | yes |
    | Fail | ConfirmedHarmful | never, and no kill |
    | NotApplicable on a hold | BlockedByData | yes |
    | Indeterminate | InsufficientEvidence | no, stays open |
    | Pending | none | no |

  - Both gates are M3 exit gates, and the gate_beads.tsv rows were added by the lead.
  - BD-689 files both records, with the skill status filed separately from the coverage verdict.

## Owner scope (named inputs, values not invented)

- **OPEN-GROW-13 (Owner with counsel): the ORGANON licence decision.**
  - Until it is decided, M-ORG registers no Fs2Admission, BD-675 emits its hold receipt, and the `morg` slot is
    NotApplicable → BlockedByData.
  - Posture: `SensitivityOnly { ["GATE-GROW-FS2-ORACLE-01/morg"] }`.
  - Beads: BD-675, BD-681, BD-683, BD-689.
- **OPEN-GROW-6 (Owner): BC ground-plot terms, licences and VDYP/TIPSY scope.**
  - Until it is decided, BD-673 emits the `Held` receipt (267/716), and the `bc` slot is NotApplicable →
    BlockedByData.
  - Posture: `SensitivityOnly { ["GATE-GROW-FS2-HOLDOUT-01/bc"] }`.
  - Beads: BD-673, BD-677, BD-682, BD-683, BD-689.

## Owner actions recorded in the beads

- **Data Lead.** Capture `bcgov.psp`, `bcgov.bec` and `bcgov.results` with `fforest data mirror`. Read their
  `canonical_url` and `terms_url` (B3D-WP-17-04; BD-673).
- **Growth maintainer.**
  - `fvs_code`/`bc_code` and the BC → SPCD species table (BD-673).
  - B (FINT) per variant (BD-674, and BD-675 when Cleared).
  - `meas_sd` for FIA DIA and for the BC protocol (BD-676, BD-677).
  - The OR/WA and BC volume publications (B3D-WP-17-08; BD-674, BD-682).
  - The keyword records and validity cards (BD-674, BD-675).
  - Sourced conversion cards (BD-671), survival cards (BD-678) and response cards (BD-679).
  - The FS-2 root-disease agents (BD-680).
- **Hazard maintainer.** The OPEN-RISK-7 windthrow rows, and the fire and insect kill laws (BD-680).
- **Lead.** Sign `lab/fvs-pnwc/design.toml` before the first generation (BD-674, BD-681).

## Decisions not applied as written, and readings the lead should confirm

1. **B3D-WP-15b-15 was expected to be open, but it is decided.**
   - The lane instruction said WP-15b was still being decided, and asked to keep `OPEN-B3` for 15b dependencies such
     as 15b-15's Variant spelling.
   - The register shows B3D-WP-15b-15 "accepted by the lead 2026-11-29 (batch WP-15b)". No WP-17 bead cites any other
     WP-15b id.
   - So no OPEN-B3 was kept, and `open-b3` was removed from all 15 beads. Item 5 is folded into BD-674 and BD-675.
     Item 3 (`parity_receipt`/`holdout_receipt` = GateRecordId, Some only on Pass) is a consumer note in BD-681 and
     BD-682.
   - **Please confirm.**
2. **Contract-constant homes (B3D-WP-15a-06; BD-670, BD-683).** Each codec module exports its
   `SchemaEvolutionContract` constant, which leaves two questions:
   - **FS-1 growth codecs.** The decision does not say which bead adds the constants to the frozen FS-1 growth codecs
     (BD-150, BD-159, BD-163). B3 reading: BD-683 adds the growth-format and FS-2 record constants, additive with no
     byte change, and checks each FS-1 constant against BD-670's `FS1_FROZEN`.
   - **FMT-BCCORPUS-1.** Its codec is S0 (B3D-WP-17-02) and cannot name the K1 type (§31.5; 524). Its constant's
     home is left open, and neither bead picks one.
3. **Degrade-deadline test home (BD-680).** `DegradeClock` and `DegradeRule` are §17.9 K2 types, and BD-475 cannot be
   an ancestor. The done_when's "FS-2 degrade deadlines open" is proved by a K2-side test target beside BD-194. That
   is a B3 reading.
4. **bc evidence when only the BC volume publication is missing (BD-673, BD-682, BD-689).**
   - B3D-WP-17-15 names only BD-673's SensitivityOnly receipt as the `bc` slot's evidence. B3D-WP-17-08 also holds
     the slot when the plots are present but the publication is not mirrored.
   - BD-682 keeps the slot `Pending` in that case rather than invent a receipt, and BD-689 stays open.
   - **The lead should name that case's evidence.**
5. **BC `epoch_split_bc.json` (BD-682).** B3D-WP-05b-07's field list includes `evalids`, which BC pairs lack. The BC
   file omits that field, keeping `{train_as_of, T_cut, manifest_digest, median_D, pilot_icc, n_eff_required}`. That
   is a B3 reading.
6. **B3D-LEAD-22b citation order (BD-682).**
   - Each Claim cites the gate's FMT-GATEREC-1 record, and the record's `inputs` list the ClaimIds. As digests, each
     would have to exist before the other.
   - BD-682 picks neither an order nor an identifier form, and flags it.
   - B3 reading: a held `bc` slot evaluates no model, so it commits no M-FIA-BC Claim.
7. **BD-682 acceptance prefix: briefly reverted, now restored.**
   - **What happened.** The lead mirrored B3D-LEAD-22b's done_when into br at 19:52:08Z, after my first BD-682
     update at 19:50:55Z. My second update at 19:55:54Z, which folded the newly routed B3D-LEAD-22b, was built on the
     earlier base, so it put back the old prefix.
   - **How it was found.** br_check then flagged BD-682 fidelity.
   - **The fix.** The mirrored prefix was recovered from br's history backup
     `.beads/.br_history/issues.20261129_195600_213672000.jsonl` and re-applied, with no change to the lead's text.
   - **Now.** BD-682's acceptance starts with the patched done_when, and br_check has no BD-682 row.
   - **Scope.** No other WP-17 bead was touched after its first update. Their `updated_at` values and fields still
     equal this pass's writes.
8. **B3D-WP-05a-104 (BD-671).** The route row said to keep the 17-10 line, but B3D-WP-17-10 is decided. Both are
   folded, and neither OPEN-B3 line remains.

### Other B3 readings (marked "B3 reading" in the bead text)

- **BD-670.** A `held_gates` that is empty, unsorted, duplicated or not in `GATE-…/<scope>` form refuses 218. Closed
  BC vocabularies refuse 218 outside their sets.
- **BD-672.** FIA `DIA` is outside-bark, and SITREE `AGEDIA` is breast-height age. The compiler confirms both against
  FIADB.
- **BD-673.**
  - A disagreement between the species table and the crosswalk is a compile refusal (218).
  - RESULTS records ride in both corpus cuts.
  - The FIA at-risk and censoring rules apply to BC visits.
  - A pair whose BEC variant is Unknown is excluded and counted.
- **BD-674 and BD-675.** The `Fs2Admission` const is one array per member bead, holding its member sets.
- **BD-677.** The IndependentCensoring text is reused from B3D-WP-17-16. `OwnerPlots` lineage applies, since BC has no
  EVALIDs.
- **BD-678.** A record whose `bec_unit` or `well_spaced_sph` is Unknown has no comparison and is counted.
- **BD-679.** One coherence bundle per region in the admission set.
- **BD-682.** The CA-BC single-member NotApplicable cites the region's Fs2Admission digest.
- **BD-689.** The closure entry's `outcome` holds the per-slot (gate, scope, GateRecordId, verdict, EvidenceOutcome)
  list, sorted by (gate, scope), plus the HOLDOUT skill status. The slug `wp17-closure` is an implementation note.

## Scratch

- Patches, bases and drafts are under `$BUILD_SSD/tmp/brconv/b3/WP-17/apply/`.
- The check outputs are `$BUILD_SSD/tmp/brconv/b3/WP-17/check_apply.md` and
  `$BUILD_SSD/tmp/brconv/b3/WP-17/open_b3.tsv`.
