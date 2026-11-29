# DRAFT WP-08: B3 decisions for WP-08

This draft decides `B3_DECISIONS_WP-08.tsv`: B3D-WP-08-01 to -86 and -94, covering BD-270 to BD-296, BD-299, BD-560, BD-650, BD-735, BD-770 and BD-880. It follows MO_B3_DECIDER.md. Plan citations are `plan_now:N`, the plan re-assembled at 11:05 from the live parts. No plan part, bead or register was edited.

Files in this directory:
- `DRAFT_WP-08.tsv`: the 87 decisions.
- `EDITS_WP-08.tsv` (req_id, part, old, new): every plan edit, primary and companion.
- `PATCHES_WP-08.tsv` (id, field, old, new, reason): the exact bead text patches and `depends+` edges.
- `ROUTE_WP-08.tsv` (bead, req_id, change): every bead change.

The formats match the WP-01 and WP-02 files. In the decision column, companion edits use «old» → «new».

## Counts by scope

| Lane | answered | bead-only | plan+beads | total |
|---|---|---|---|---|
| WP-08 | 0 | 72 | 15 | 87 |

The apply files hold 21 plan edits (12 primary and 9 companion), 19 bead patches (5 title, 13 done_when and 1 `depends+`) and 268 route rows.

- New refusal codes: none. Row 13 uses exit 8 with no code, as §35.2 says; rows 61 and 79 use 110; rows 33 and 83 use 218; row 21 uses 239. Codes 244, 245, 246 and 629 are untouched.
- New FMT ids: FMT-CALPLAN-1, FMT-INVCASE-1, FMT-RESOLVE-1, FMT-STUDY-1. Each one gets:
  - a P2 register line, so H.2 lists it;
  - a fenced rust schema line that names it;
  - an owner bead whose title names it, through a title patch (BD-277, BD-281, BD-276 and BD-292).
- No row is wholly an owner decision. The owner sub-items inside rows are listed under Owner action and are kept out of the TSV as decisions.

## Lead rulings applied

- **B3D-LEAD-09 (4).** With a claim type now on every WP-08 register line (row 02), BD-007 seeds those six gate rows. GateDef has no argv field, so argv appears only in records. GATE-LIVE-01's rows come from its run beads.
- **B3D-LEAD-09 (3).** The lane-proposed scope strings stand, except one. GATE-ORACLE-01 uses `repo`, the B3D-WP-00-13 convention for whole-tree scans.
- **B3D-WP-00-22 and -23.** BD-283 and BD-287 each register their own `xtask ci` step (row 03). Their FMT-CIRECEIPT-1 step lines are BD-299's evidence. BD-021 needs no text change.
- **B3D-WP-02a-02.** Every new derive-key context is `<FMT>/<part>`. Examples: FMT-ORACLE-1/inputs, FMT-ADVCASE-1/blob, FMT-RANKAUDIT-1/monitor, FMT-FCST-2/segment, FMT-CALCERT-1/scope and FMT-STUDY-1/vintage-split. The lane's type-name contexts (`SegmentKey`, `CalibrationMetric`, `VintageSplitId`, `GymWeights`) are replaced.
- **B3D-WP-01a-49.** Minting stays with BD-274 (monitors), BD-283 (certificates and receipts) and BD-286 (colour). Row 50 adds BD-284 for Hindcast evidence. The HumanAct verifier stays unrouted (rows 10, 59 and 75 fail closed).
- **B3D-WP-02a-29 precedent.** S1 is linked only from fforest-verify integration targets with dev-dependencies (row 94), the same Cargo form as BD-074.
- **Ownership checker.** No new fence comment starts with a layer tag or a `fforest-*` path, so every existing type keeps its layer reading. New K4 types sit after the existing `// fforest-verify::forecast (K)` and `// K4 verify::forecast` home comments, and new S0 rows carry a trailing `// S0 data_contract` tag.
- **Verification.** Every EDITS old occurs exactly once in its live part when applied in TSV order, and the result is the same in reverse order. Every PATCHES old occurs exactly once in its live beads.tsv field. The patched graph, with the lane's br edges, has no cycle. The single new edge, BD-278 → BD-880, stays inside WP-08.

## Plan+beads items ranked by beads unblocked

"Beads" counts the distinct bead ids in beads_changed.

| Rank | req_id | Part (primary) | Companions | Beads | Bead ids |
|---|---|---|---|---|---|
| 1 | B3D-WP-08-01 | P2.md | 0 | 15 | BD-273, BD-274, BD-276, BD-277, BD-278, BD-281, BD-283, BD-284, BD-285, BD-286, BD-289, BD-292, BD-560, BD-650, BD-880 |
| 2 | B3D-WP-08-02 | P2.md | 5 (P01_lead.md, P2.md, P6_lead.md) | 10 | BD-007, BD-272, BD-288, BD-291, BD-293, BD-294, BD-296, BD-299, BD-436, BD-437 |
| 3 | B3D-WP-08-82 | P2.md | 1 (P2.md) | 7 | BD-260, BD-261, BD-292, BD-293, BD-294, BD-881, BD-882 |
| 4 | B3D-WP-08-51 | P2.md | 1 (P2.md) | 6 | BD-274, BD-277, BD-284, BD-285, BD-289, BD-296 |
| 5 | B3D-WP-08-83 | (no edit of its own) | 0 | 6 | BD-260, BD-261, BD-292, BD-293, BD-294, BD-295 |
| 6 | B3D-WP-08-94 | P5A.md | 0 | 6 | BD-005, BD-270, BD-271, BD-272, BD-287, BD-288 |
| 7 | B3D-WP-08-06 | P2.md | 0 | 4 | BD-274, BD-275, BD-443, BD-650 |
| 8 | B3D-WP-08-20 | P2.md | 0 | 4 | BD-116, BD-273, BD-277, BD-289 |
| 9 | B3D-WP-08-46 | (no edit of its own) | 0 | 4 | BD-277, BD-283, BD-288, BD-770 |
| 10 | B3D-WP-08-66 | (no edit of its own) | 0 | 4 | BD-277, BD-283, BD-289, BD-770 |
| 11 | B3D-WP-08-07 | P5A.md | 0 | 3 | BD-274, BD-443, BD-650 |
| 12 | B3D-WP-08-44 | P2.md | 1 (P2.md) | 3 | BD-108, BD-281, BD-285 |
| 13 | B3D-WP-08-78 | P2.md | 0 | 3 | BD-296, BD-560, BD-880 |
| 14 | B3D-WP-08-53 | P5B.md | 0 | 2 | BD-285, BD-432 |
| 15 | B3D-WP-08-60 | P2.md | 1 (P2.md) | 2 | BD-276, BD-770 |

## Overrides of the lane recommendation

- **B3D-WP-08-01**: LossSpan is homed in `monitors::eproc`, the L-04 lift, not in `scores`. UpdateDesign is in `forecast`, built by BD-277, because BD-274 is downstream of the study record.
- **B3D-WP-08-02**: GATE-ORACLE-01's scope is `repo` (B3D-WP-00-13), not `main+ingest`.
- **B3D-WP-08-03**: Step argv adds `--locked`. The exploit suite is the integration target `--test planted_exploit`, not a name filter (row 94).
- **B3D-WP-08-04**: No gates.toml key-list digest: FMT-GATE-1 has no such field, and B3D-LEAD-09 leaves the row to BD-436. The key list is a BD-288 golden.
- **B3D-WP-08-07**: No BD-012 allowlist. check-features covers P-5 `#![feature]` (517), not Cargo features.
- **B3D-WP-08-09**: The domain and witness go in `results` rows, which the recorder's verdict rule already reads, not in `controls`.
- **B3D-WP-08-11**: 'Fired' is EvidenceOutcome::ConfirmedHarmful, the §36.1 outcome. 'Supported' is not an EvidenceOutcome.
- **B3D-WP-08-13**: No new refusal code. §35.2 gives these rejections exit 8 only (B3D-WP-00-15).
- **B3D-WP-08-14**: The inputs and outputs digests use `/inputs` and `/outputs` sub-contexts, matching accepted B3D-WP-05a-21.
- **B3D-WP-08-18**: Blob, domain and generator digests use FMT-ADVCASE-1 sub-contexts.
- **B3D-WP-08-21**: Unsupported laws refuse 239 instead of a new UnsupportedForm. Quantiles is scored only by the interval score at listed levels.
- **B3D-WP-08-23**: The domain is in the FMT-STUDY-1 record, which NullContract.order_and_scope addresses, not in a separate NULL document.
- **B3D-WP-08-28**: Fixture streams use `FFOREST-PHILOX-1/fixture`, not the identity-tuple context.
- **B3D-WP-08-29**: The monitor digest has its own `FMT-RANKAUDIT-1/monitor` context.
- **B3D-WP-08-33**: A window mismatch refuses 218 (semantic decode failure, B3D-WP-03-20) instead of a new code.
- **B3D-WP-08-44**: Lane (b): a new FMT-RESOLVE-1 id, because H.2 requires a versioned format for a ledger body.
- **B3D-WP-08-46**: No separate LaneDesign record. LanePower is part of the FMT-STUDY-1 record, and the 226 date uses the registered rate.
- **B3D-WP-08-48**: The segment digest is `FMT-FCST-2/segment`, not the type-name context.
- **B3D-WP-08-49**: No calmetrics.toml registry. A typed MetricStatistic enum is frozen in the study.
- **B3D-WP-08-54**: No fforest-cli module in WP-08. `forecast score` is an S1 library function, and WP-09 dispatches it.
- **B3D-WP-08-55**: No GymWeights format, because weights are recomputed from receipts. The §19.13 types do not move (that would be a K2 → K4 back edge); BD-286 takes generic inputs.
- **B3D-WP-08-60**: Lane (b): a snapshot per transition, so the schema is the existing InvestigationCase struct and needs no new delta type.
- **B3D-WP-08-65**: The import entry is a fforest-ledger example, not xtask, because xtask imports no forestry crate (L-08).
- **B3D-WP-08-69**: Lane (b): the help goldens move to BD-329, the WP-09 exit, which already reaches BD-770. BD-301 cannot reach BD-770, and the lane's (a) is a cross-WP non-exit edge.
- **B3D-WP-08-73**: The pooled-state measurement is dropped. Pooling needs its own registered study.
- **B3D-WP-08-74**: No BD-296 → BD-186 edge. The gate names the candidate segment, and BD-349 already orders BD-186.
- **B3D-WP-08-76**: The lane's split is recommended to the lead, but no bead is created. BD-296 is narrowed and carries a follow-on note.
- **B3D-WP-08-77**: L-01 has no keyed mode (fs-blake3 marks keyed hashing no-claim). The slot hash is the secret-keyed derive-key construction.
- **B3D-WP-08-78**: The rotation pin is a FMT-SNAP-1 snapshot, not a CELL-EVID record, and all three blobs have typed S0 rows.
- **B3D-WP-08-79**: A slot outside the roster refuses 110 instead of a new RosterSlotUnknown code.
- **B3D-WP-08-80**: The harness is an integration target, not T library code reading S1 (row 94).
- **B3D-WP-08-82**: Affordability is an owner spending call, not the lead's.

## Undecided or open items (for the lead or the owner; not guessed)

- **B3D-WP-08-51**: The roster is frozen when the study is committed (§10.6 'frozen roster'), so lots announced later belong to the next study. For auction lanes the §10 owner and the lead should confirm this, or register a roster-extension rule, before GATE-FCST-03's study is designed.
- **B3D-WP-08-59**: The HumanAct verifier still has no owner (B3D-WP-01a-49). Until the lead routes it, rows 10, 59 and 75 fail closed: case closes refuse 330, and addenda are not imported.
- **B3D-WP-08-76**: The lead should create the BD-296 follow-on split for the live first-publication addendum. Until then that addendum has no owning bead.
- **B3D-WP-08-54**: BD-285's br acceptance text ('Added by B3') names `cargo test -p fforest-cli`. Under this decision BD-285 has no fforest-cli code, so the lead should drop that item at the next br sync.
- **B3D-WP-08-69**: BD-329, the WP-09 exit, takes on the forecast help goldens. The WP-09 drafter should confirm it.
- **B3D-WP-08-55**: The refusal code for a multinomial factor with E_p0[f] > 1 waits on cross-lane B3D-WP-06a-39.
- **B3D-WP-08-67**: KILL-FCST-2's decision-entry container and record path wait on cross-lane B3D-WP-06b-01. So does row 86's.
- **B3D-WP-08-77**: The same ingest-secret derivation should be confirmed for B3D-WP-05a-41's FiaPairRow ids (BD-166), because that row assumed keyed BLAKE3.

## Owner action

Each item below is scope `owner`. It appears here with a recommendation and is not a TSV decision. The row that names it is decided without it, and its gate or claim fails closed until the owner acts.

| Item | Row | Scope | What the owner decides | Recommendation | Until then |
|---|---|---|---|---|---|
| Calibration campaign spend | B3D-WP-08-82 | owner | Whether to fund the 41.8 core-h GATE-CAL campaign (3,500 worlds; about 70 min on 36 cores) when BD-260 and BD-261 start | Approve. It is the only M1 evidence for GATE-CAL-01 and GATE-CAL-02, and it is budgeted apart from GATE-GYM-COST-01. | Both records stay Pending into M2, with R fixed (plan_now:1858-1860) |
| KILL-FCST-2 switch or close | B3D-WP-08-67 | owner | OPEN-FCST-3 owners (§33/§19): condition auction bids on appraisal, or close the auction lane (FIA becomes the sole candidate) | Condition on appraisal. The auction lane is the only sale-level lane near δ ≈ 0.2 within 24 months (ADR-FCST-05). | The KILL-FCST-2 fallback applies at the M0-end cut |
| Lane δ prior and SD[d] | B3D-WP-08-46 | owner | OPEN-FCST-2: the §10 owner registers δ prior and SD[d] per lane as LanePower in a new study | Register for the BCTS + WA DNR lane first, since that is the GATE-FCST-03 path, using archive-estimated values that spend no prospective resolutions (C066). | Every study is descriptive and every skill claim refuses 226 |
| Program start instant | B3D-WP-08-70 | owner | The UTC instant that week 1 starts, pinned in the M0 ADR; GATE-FCST-01's cutoff is that instant plus 42 days | Pin it as the first witnessed CELL-FCST head time of the program. | GATE-FCST-01 records Pending |
| Addendum approver | B3D-WP-08-75 | owner | The PersonId of the §10 owner who approves GATE-FCST-02 addenda (FMT-GATEADD-1 approved_by) | Name one approver and one alternate, both other than the gate runner. | No addendum is imported |
| Ingest secret | B3D-WP-08-77 | owner | The mirror operator generates the 32-byte ingest secret once and stores it in the ingest closure's secret store | Generate it before the GATE-FCST-02 roster freeze, and never rotate it while any FIA study is open. | No FIA roster can be frozen, so GATE-FCST-02 stays Pending |

## Application order and coupling

- Apply EDITS_WP-08.tsv in file order. The P2 edits touch separate lines, so reverse order gives the same text (checked). Within P2:
  - Row 01 adds a comment above RegistrationRule.
  - Row 06 replaces the three L-04 lines.
  - Row 20 extends ForecastRecord's last line.
  - Row 44 tags Resolution.
  - Row 51 inserts the study block after MonitorKey.
  - Row 78 inserts two S0 rows after FiaSlot.
  - Row 60 adds a caption above InvestigationCase.
  - Row 82 extends the §10.9 CalTarget fence.
  - Rows 02, 44, 51, 60 and 82 also edit register lines.
- Rows that rely on another row's edit:
  - Rows 23, 46, 49, 50 and 66 use B3D-WP-08-51's StudyRecord.
  - Row 83 uses B3D-WP-08-82's hand-off types.
  - Row 59's close context uses row 60's FMT-INVCASE-1.
  - Apply these rows with the rows they rely on.
- Each new FMT id's H.2 register line and its owner's title patch must land in the same batch. Otherwise check_ownership reports registry.owner.
- Row 07's P5A L-04 edit and row 06's BD-443 patch describe the same lift facts. Land them together.
- New edge, inside WP-08: BD-278 depends+ BD-880 (B3D-WP-08-43). No cross-WP edge is added.

Bead changes outside WP-08 (text only, no edges):
- BD-005 (WP-00): B3D-WP-08-16, B3D-WP-08-94
- BD-007 (WP-00): B3D-WP-08-02
- BD-021 (WP-00): B3D-WP-08-03
- BD-038 (WP-01): B3D-WP-08-14
- BD-045 (WP-01): B3D-WP-08-48, B3D-WP-08-62
- BD-050 (WP-01): B3D-WP-08-56, B3D-WP-08-62
- BD-052 (WP-01): B3D-WP-08-48
- BD-053 (WP-01): B3D-WP-08-14
- BD-065 (WP-02): B3D-WP-08-39, B3D-WP-08-59
- BD-104 (WP-03): B3D-WP-08-67
- BD-108 (WP-03): B3D-WP-08-41, B3D-WP-08-44
- BD-113 (WP-03): B3D-WP-08-14
- BD-115 (WP-03): B3D-WP-08-67
- BD-116 (WP-03): B3D-WP-08-20
- BD-143 (WP-04): B3D-WP-08-14
- BD-145 (WP-04): B3D-WP-08-14
- BD-153 (WP-05): B3D-WP-08-13, B3D-WP-08-14
- BD-166 (WP-05): B3D-WP-08-77
- BD-185 (WP-05): B3D-WP-08-17
- BD-186 (WP-05): B3D-WP-08-74, B3D-WP-08-79
- BD-206 (WP-06): B3D-WP-08-55
- BD-252 (WP-07): B3D-WP-08-09
- BD-260 (WP-07): B3D-WP-08-82, B3D-WP-08-83
- BD-261 (WP-07): B3D-WP-08-82, B3D-WP-08-83, B3D-WP-08-84, B3D-WP-08-86
- BD-300 (WP-09): B3D-WP-08-68
- BD-301 (WP-09): B3D-WP-08-58
- BD-303 (WP-09): B3D-WP-08-58
- BD-315 (WP-09): B3D-WP-08-11
- BD-329 (WP-09): B3D-WP-08-54, B3D-WP-08-69
- BD-330 (WP-10): B3D-WP-08-11, B3D-WP-08-67
- BD-349 (WP-10): B3D-WP-08-10, B3D-WP-08-11, B3D-WP-08-86
- BD-426 (WP-13): B3D-WP-08-76
- BD-432 (WP-13): B3D-WP-08-53, B3D-WP-08-54
- BD-436 (WP-13): B3D-WP-08-02, B3D-WP-08-04, B3D-WP-08-80
- BD-437 (WP-13): B3D-WP-08-02, B3D-WP-08-04, B3D-WP-08-80
- BD-443 (WP-14): B3D-WP-08-06, B3D-WP-08-07
- BD-540 (WP-02): B3D-WP-08-10
- BD-647 (WP-20): B3D-WP-08-18, B3D-WP-08-19
- BD-730 (WP-07): B3D-WP-08-17
- BD-733 (WP-01): B3D-WP-08-12
- BD-881 (WP-07): B3D-WP-08-82
- BD-882 (WP-07): B3D-WP-08-82

## Relation to other drafts

- **Accepted WP-05a-21 and -22.** The fixture MANIFEST contexts and the oracle-package rule match them (rows 14 and 16).
- **Accepted WP-05a-41.** It uses keyed ids under an ingest secret. Row 77 gives the construction L-01 can compute; the WP-05 implementers should use it.
- **Cross-lane WP-06a-11.** Row 28's uniform V matches its (a).
- **Pending WP-06a-39 and WP-06b-01.** Rows 55, 67 and 86 leave the code and the container to those rows.
- **Accepted WP-01a-49.** Row 50 adds BD-284 as the Hindcast minter. Row 59 keeps the verifier with the lead.
- **Accepted WP-01b-12 and -25.** Row 48's CalCertScope is the digest BD-052 matches, and row 12's band defaults to ±1/20.
- **Accepted WP-02a-13, -26 and -29 and WP-02b-10 and -14.** They are used by rows 40, 36, 94, 09 and 10 respectively.
- **Accepted WP-03-01, -20 and -48.** They are used by rows 13, 33 and 41.
- **WP-09 (BD-301, BD-303, BD-329) and WP-13 (BD-426, BD-432, BD-436, BD-437).** They receive text routes only.
