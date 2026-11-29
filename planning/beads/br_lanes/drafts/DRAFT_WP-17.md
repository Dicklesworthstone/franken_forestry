# B3 decider draft: WP-17 (FS-2 western and BC biology)

This draft decides all 19 open requests in `B3_DECISIONS_WP-17.tsv` (B3D-WP-17-01…19). It is planning only. Nothing
has been applied to the live plan, the beads, the register or `gate_beads.tsv`.

Plan citations are `plan:N` in the frozen snapshot. Every claim and every `old` string was checked against the parts
as they stand now (`plan_now2.md`, assembled after the 13:56 P3A and 14:00 P7_lead changes). Each decision names the
accepted register entries it reuses.

## Files

| File | Rows | What it holds |
|---|---|---|
| `DRAFT_WP-17.tsv` | 19 | one decision per request |
| `EDITS_WP-17.tsv` | 8 | plan-part edits in apply order: P7_lead ×1, P3A ×7 |
| `PATCHES_WP-17.tsv` | 5 | 1 title (BD-676) and 4 depends+ (BD-674, BD-675 → BD-672; BD-677 → BD-674; BD-682 → BD-675) |
| `ROUTE_WP-17.tsv` | 54 | one row per bead per decision; 18 beads, 3 of them outside WP-17 (BD-169, BD-543, BD-544) |

For a request with several edits (17-03 has three), the DRAFT row's `plan_old`/`plan_new` hold the first edit and
EDITS holds all of them.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| plan+beads | 6 | 01, 02, 03, 14, 15, 18 |
| bead-only | 13 | 04, 05, 06, 07, 08, 09, 10, 11, 12, 13, 16, 17, 19 |
| answered | 0 | none |
| Owner action (.md only) | 2 | OPEN-GROW-13 ORGANON licence (17-17), OPEN-GROW-6 BC data and licences (17-04, 17-08, 17-15) |
| Undecided for the lead | 0 | two judgment calls are flagged below |

There is no new refusal code (no NEWCODE), no new registry and no new FMT id. Five types are added to §14.4 fences:
`Fs2Admission` (17-01) and `BcPlotPairCond`, `BcEpochEntry`, `BcHoldoutManifest` and `BcStockingRecord` (17-03). All
of them sit under existing FMT-BCCORPUS-1 or K1 const tables.

## plan+beads items, ranked by beads unblocked

| Rank | Request | Part | Beads it unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | 17-01 | P3A §14.4 | 9: BD-670, 673, 674, 675, 676, 677, 678, 683, BD-544 | crosswalk table comment + `Fs2Admission` line |
| 2 | 17-15 | P3A §14.4 | 7: BD-673, 675, 681, 682, 683, 689, BD-544 | `held_gates` spelling `"<GATE>/<scope>"` on the posture line |
| 3 | 17-03 | P3A §14.4, H.2 row | 5: BD-670, 673, 677, 678, 682 | BC DTO mirrors the FIA DTO; FiaTreeStatus comment; H.2 row names the manifest |
| 4 | 17-14 | P7_lead §40.5 | 4: BD-681, 682, 689, 499 (+ 2 gate_beads rows) | §40.5 exit list gains both FS2 gates |
| 5 | 17-18 | P3A §14.1 | 3: BD-676, 677, BD-169 (WP-05) | one sentence: real-data `rounding`, `meas_sd`, D_0* range |
| 6 | 17-02 | P3A §14.4 | 2: BD-670, 673 | two comment lines: BC DTO is an additive S0 extension at M3 |

## 17-14: the gate_beads.tsv rows (lead edits by hand)

The two gates are M3 exit gates. The only plan edit is the §40.5 bullet. The §36 Milestone column is generated from
§40's exit-gate blocks, so it changes from `—` to `M3` with no separate §36 edit (checked in the scratch assembly:
both rows read `| M3 | 14.8 |`).

Add these two rows to `planning/beads/gate_beads.tsv` in the same apply. Columns are milestone, gate, bead and note;
the row is tab-separated and the note is empty:

```
M3	GATE-GROW-FS2-ORACLE-01	BD-681	
M3	GATE-GROW-FS2-HOLDOUT-01	BD-682	
```

- **Without the rows**, gen_beads names both gates (scratch copy, P7 edit applied, original gate_beads.tsv):
  `milestone closure: M3 GATE-GROW-FS2-HOLDOUT-01: §40 exit gate with no run bead in gate_beads.tsv; M3
  GATE-GROW-FS2-ORACLE-01: §40 exit gate with no run bead in gate_beads.tsv`.
- **Placement.** BD-681 and BD-682 reach BD-499 (M3) through BD-689 and are under no earlier closer: not BD-330,
  BD-349 or BD-348. Their titles name the gate and carry "(M3)", which matches LD-01.
- **Precedent.** This is the same shape as B3D-WP-12-01 (draft, GATE-AUTH-RECOVERY-01).

The new bullet names only these two gate ids, because any other GATE id inside the "**Exit gates.**" block would
become an M3 exit gate too.

## Overrides of the lane's recommendation

- **17-05 population.** The lane said "FORTYPCD 201/301 statewide". The draft says coastal: PLOTGEOM FVS_VARIANT
  "PN" or "WC" ([U]: confirm the field in the FIADB 9.3 guide; otherwise the growth maintainer files a county list).
  BD-672 compiles "coastal" pairs (plan:13192), and statewide would pull in interior Douglas-fir.
- **17-05 fits.** The lane said "fitted jointly with species as a factor". The draft fits the M-FIA form per SPCD.
  A species factor changes the pinned term list, and per-species fitting follows B3D-WP-05a-57.
- **17-11 uneven-aged.** The lane would derive an uneven-aged box from M-FIA-West's training support. The draft
  keeps OPEN-REG-2's default (700 until a member's GrowthValidity.regimes holds an uneven-aged class). OPEN-REG-2
  is the growth maintainer's M3 item (plan:4078-4079), and no rule says what support counts as uneven-aged. BD-678
  still builds and conserves multi-cohort structure.
- **17-03, smaller.** Dropped the lane's `site: Known<CardRef>` (BC has no SSURGO card) and its stand-type field.
  The max-density "by type" key is the Derived leading species by BA. `dbh_protocol` moves into `meas_protocol`,
  as in FiaPairTree.
- **17-18, stricter.** The lane had "meas_sd Assumed until filed". The draft runs no production fit until meas_sd
  is filed, so no real-data gate rests on an assumed error law.
- **17-19, stricter.** The lane made skill "reported" only. The draft makes skill a required filed measurement: a
  slot without its skill bounds stays Pending. The verdict still rests only on the stated coverage bands, and
  nothing is weakened. The lane's "absent with reason" for BC becomes a predeclared NotApplicable component with the
  admission digest as evidence, because `SkillTest.vs_inflated_single` is not optional.
- **17-09 addition.** BD-675 → BD-672 is added as well, so the same ceiling rule can run when M-ORG is Cleared.
- **17-10.** The draft does not register MethodEditionIds in units.toml. MethodEditionId is a plain String id
  (B3D-WP-01a-23).

## Judgment calls for the lead (decided, flagged)

1. **17-19, BC single-member comparison.** §14.8 asks for skill "vs regional null and inflated single member" for
   both regions (plan:3727-3729). In CA-BC no other member can be admitted: 716 bars US members, and BcPlotPairCorpus
   is never pooled. The draft records the BC single-member comparison as NotApplicable with evidence and makes no BC
   single-member skill statement. The alternative, a B3 owner question to add a BC comparator (for example TIPSY as
   External Oracle under OPEN-GROW-6), would need data the plan does not admit.
2. **17-08 and 17-15, the bc hold reason.** The bc slot's predicate covers missing OGL-BC plots, their licence, *or* a
   missing BC volume publication. The plan names only "missing OGL-BC plots" (plan:3731). The draft reads the volume
   publication as BC data under OPEN-GROW-6 ("BC data and licences", plan:3752). If the lead disagrees, BC has no
   target measurand until the publication is named, and the slot stays Pending.

## WP-15 coupling

- **DRAFT_WP-15a (present).**
  - 15a-06 (BD-683 owns the growth formats and FS-2 biology records; BD-470 cites BD-683's receipt; no edge) is
    consistent with 17-15's posture receipt.
  - 15a-15 (SalvageEpoch in BD-475; an FS-2 lot with no DegradeRule match is Unknown, so Indeterminate) is consistent
    with 17-13. No BD-475 edge is added now. If WP-15 wants FS-2 salvage fixtures, `BD-475 depends+ BD-689` is
    acyclic (checked) and goes to WP-17's exit.
  - 15a-09 ("BD-689 FS-2 growth families") is consistent.
- **DRAFT_WP-15b (not present when this draft was written).** The coupling is with the lane requests:
  - *15b-15 Variant.* (a) proposes `Variant { Pn, Wc, OrganonOc, OrganonOp }`, but §14.4 pins `struct Variant(pub
    String)` (plan:3015). Recommend keeping the newtype with the strings "PN", "WC", "OC" and "OP", matching 17-07's
    FF-ORA-FVS-<v> rows.
  - *15b-15 receipts.* (a) makes parity_receipt/holdout_receipt the WP-17 GateRecordIds, Some only on Pass. Under
    17-15 each gate has a required slot and a holdable slot. Recommend that each receipt be the required slot's
    record id (pnwc, orwa) when that slot is Pass. Held slots appear only in `Fs2BiologyPosture::SensitivityOnly {
    held_gates }` as "GATE-GROW-FS2-ORACLE-01/morg" or "GATE-GROW-FS2-HOLDOUT-01/bc".
  - *15b-15 availability_ok.* "Every basket species maps through the crosswalk to an admitted member" should read
    17-01's Fs2Admission list.
  - *15b-14 scoped holds.* If WP-15b adopts its decision-entry form for holds, BD-673's and BD-675's hold receipts
    can use the same form. WP-17 needs only a digest usable as `applicability_evidence`.
  - *BD-543 sources.* 17-04's keys "bcgov.psp", "bcgov.bec" and "bcgov.results" are shared. Whichever of BD-543 and
    BD-673 lands first adds the row, and the other reuses it (a duplicate key refuses).

## Owner action

- **OPEN-GROW-13, ORGANON licence (owner with counsel; 17-17).**
  - Decide whether the FVS-embedded organon/ code at 5315d09e may be lifted.
  - Record it in the App. F.1 decision block with scope token "ORGANON", and set the ORGANON oracle-sbom row's
    disposition.
  - Recommendation: audit the licence text that covers organon/ in the mirrored source (license.txt:14-20) before
    deciding, and keep "held" until then.
  - Waiting on it: M-ORG admission, the ORACLE-01 morg slot (NotApplicable until), the lab/fvs-orgn build and M-ORG
    as an OR/WA single-member candidate.
- **OPEN-GROW-6, BC data and licences (owner; 17-04, 17-08, 17-15).**
  - Admit the OGL-BC ground plots, their licence terms and the BC volume publication.
  - Recommendation: admit the BC PSP set and RESULTS under OGL-BC T2 with FMT-NOTICE-1 attribution, as the plan's
    default fits M-FIA-BC to OGL-BC plots.
  - Waiting on it: BD-673's corpus, BD-677's fit, and the HOLDOUT-01 bc slot (NotApplicable/BlockedByData until).

## Maintainer, Data Lead and lead actions (recorded in the beads)

- **Data Lead.**
  - Capture bcgov.psp, bcgov.bec and bcgov.results with `fforest data mirror` before BD-673's first compile.
  - Read canonical_url, terms_url and the vintages at capture.
- **Growth maintainer.**
  - Crosswalk fvs_code and bc_code from source.
  - The BC-code → SPCD table.
  - FINT (B) for PN, WC, OC and OP.
  - The design.toml keyword records.
  - The western federal volume publication and the BC volume publication (17-08).
  - meas_sd per protocol and the BC DBH resolution (17-18).
  - Vet the thinning pairs and sign the ceiling card (17-09).
  - Sourced DF Survival rows (17-11).
  - Name the root-disease agents (17-13).
  - The conversion-card coefficients (17-10).
  - The FVS_VARIANT confirmation, or a coastal county list (17-05).
- **Hazard maintainer.** Score the FS-2 wind-card rows (OPEN-RISK-7).
- **Lead.**
  - Sign `lab/fvs-pnwc/design.toml` before the first generation.
  - Add the two gate_beads.tsv rows above in the same apply as EDITS_WP-17.

## Verification

- **Dry run.** `python3 -I planning/tools/apply_b3_batch.py --batch WP-17 --drafts …DRAFT_WP-17.tsv --edits
  …EDITS_WP-17.tsv --patches …PATCHES_WP-17.tsv` →
  `apply_b3_batch: batch=WP-17 edits=8 parts=2 patches=5 register+=19 mode=dry`.
- **Scratch copy** (`$BUILD_SSD/tmp/brconv/decider/WP-17/sim`, with EDITS, the gate_beads rows and
  PATCHES as `patches_R9_zB3D_x037_WP-17.tsv`), `verify_all.py`:
  - assemble --out and --check problems=0;
  - gen_registers problems=0;
  - check_xrefs problems=0;
  - check_types undefined=0 (defined +5);
  - gen_beads exit 0, 624 beads, 2099 edges (+4), 0 cycles, 0 warnings;
  - check_ancestry, check_edges and check_ownership candidates=0;
  - every repro check drift=0 except r5_A_checks.py, which fails in both the baseline and the edited copy because it
    resolves `../asupersync` from the copy's location (environmental).
- **Results in the copy.** The §36 rows read M3. The BD-676 title patch and the four edges applied.
- **Line lengths.** Every new plan line is ≤ 118 characters. No done_when is patched, so the 800-character rule is
  not touched.
