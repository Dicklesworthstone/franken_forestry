# B3 draft decisions: WP-15b

Lane WP-15b: 29 requests (B3D-WP-15b-01…20, -50…58). This is a planning draft only; nothing is applied.

Files (all in `planning/beads/br_lanes/drafts/`):
- `DRAFT_WP-15b.tsv`: 29 rows.
- `EDITS_WP-15b.tsv`: 12 plan edits in P2.md, P3A.md and P3C.md.
- `PATCHES_WP-15b.tsv`: 49 bead patches (done_when, title, depends+ and depends-).
- `ROUTE_WP-15b.tsv`: 55 description changes across 28 beads.

Dry run: `apply_b3_batch: batch=WP-15b edits=12 parts=3 patches=49 register+=29 mode=dry`, exit 0.

## Counts by scope

| Scope | n | Requests |
|---|---|---|
| answered | 3 | 05, 18, 19 |
| bead-only | 19 | 01, 02, 04, 06, 07, 08, 09, 11, 12, 13, 16, 17, 50, 51, 53, 54, 56, 57, 58 |
| plan+beads | 7 | 03, 10, 14, 15, 20, 52, 55 |

## Plan+beads items, ranked by beads unblocked

1. **B3D-WP-15b-20 (9 beads).** Kernels land first, and the row bead writes the adapters. This extends B3D-WP-15a-56
   from carbon to risk and field.
   - BD-474 and BD-475 drop their edge to BD-804, and BD-804 now depends on both.
   - BD-487, BD-488 and BD-489 drop their edge to BD-805, and BD-805 now depends on all three.
   - BD-496 now depends on BD-582 and BD-805; BD-497 now depends on BD-582, BD-804 and BD-805.
   - Plan edits change "before" to "after" in P3C §21.8 and §24.6.
2. **B3D-WP-15b-03 (3 beads: BD-474, BD-804, BD-499).** KILL-RISK-PHYS uses the B3D-WP-04-87 / -11b-41
   withdrawal mechanism.
   - The contrast row stays registered.
   - While the fallback is active, contrast refuses a new code, ContrastWithdrawn, and risk envelopes list the
     fallback in fallbacks_active.
   - Plan edit in P3C §21.9. Needs a NEWCODE (below).
3. **B3D-WP-15b-14 (3 beads: BD-543, BD-130, BD-470).** FMT-LBSRC-1 gains an optional `seed_domain` key, allowed only
   when synthetic = true. Masks are FMT-COVMASK-1 sources, and scoped holds are decision entries. Plan edit in P3A.
4. **B3D-WP-15b-15 (3 beads: BD-544, BD-470, BD-348).** The bench gains a third argument, `&Fs2BenchInputs`, holding
   caller-resolved P-8 bytes, which keeps K4 free of I/O. Items 1-3 and 5-7 are decided. Plan edits in P3A §14.4.
5. **B3D-WP-15b-55 (3 beads: BD-490, BD-491, BD-492).**
   - ClaimTypes: GATE-FIELD-01 is Security, and GATE-FIELD-02 and GATE-FIELD-03 are KnownAnswer.
   - Each row also fixes its alpha, operating curve and scope.
   - Three P3C register lines gain the prefix form.
6. **B3D-WP-15b-10 (2 beads: BD-495, BD-526).**
   - GATE-FCST-03 is Reconciliation, with scopes `study:<hex>:m3` and `study:<hex>:m4`.
   - The rule says when it is NotApplicable, and the null generator is frozen at registration.
   - The P2 register line gains the prefix.
7. **B3D-WP-15b-52 (1 bead: BD-488).** DepletionEpoch persists as a new format, FMT-DEPLETION-1 (Registration, then
   Supersede). The reconcile verb returns a new ReconcileReport.
   - Plan edits add the §24.4 fence lines and the P3C register row.
   - BD-488's title gains FMT-DEPLETION-1.
   - BD-488's done_when drops from 825 to 778 characters.

## Overrides of the lane's recommendation

The lane recommended (a) for all 29 requests. These decisions depart from it:

- **01 (BD-582 carbon rows).**
  - No `carbon project list` lister is added. Following B3D-WP-11b-15, an argument with no lister at or below the
    milestone declares no id_kind.
  - default_timeout_s is 30, not 10 (B3D-WP-09-02).
  - Read rows are idempotency 'none (read)'.
  - Rows omit any code whose fix_cmd is the row itself (125 on protocol show; 401 and 128 on triple; 124 on rights
    bundle check), per GATE-ENV-01 (c) (plan:9854).
- **02 (BD-804 risk rows).** The profile is finance, as on BD-580's rows. §29.9 has no 'risk' profile.
- **03 (KILL-RISK-PHYS).** The lane's (a) kept the row and reused 402. Instead the withdrawal gets its own code,
   as both precedents did: B3D-WP-04-87 created 159 and B3D-WP-11b-41 created 423.
   - 402 means an absolute physics request (G-RISK-5, plan:6217), so nulling its fix_cmd would drop its guidance
     while the lane lives.
- **04 (BD-805 field rows).**
  - Contractor register and verify are runs_as ['human'] (B3D-WP-09-26), not a field:verifier role.
  - workorder prepare reuses BD-392's existing silviculture_contract class (B3D-WP-12-02) instead of a new class.
  - No new listers are added.
  - 418 is off reconcile's refusal list, because its fix_cmd is reconcile. Reconcile's report carries 418 per held
    epoch, so the requirement is unchanged.
- **06 (BD-498).** The lane's C06 (pilot/production draw disjointness) is dropped. B3D-WP-15a-57's keyed DrawKey
  already makes those draws disjoint, and BD-479's tests check that.
- **15 (1) and (5).**
  - The inputs are P-8 byte fields, not the lane's typed views, because the S1/E caller resolves them.
  - Variant stays P3A's `Variant(pub String)` newtype, with values PN and WC, plus OC and OP once OPEN-GROW-13 clears
    T3. The lane proposed a new enum.
- **51 (FS-12).** Invalid UnitJoin weights fail decode, not 110 (a usage error): import quarantines the row
  (INV-FIELD-2), and any other decode refuses 218.
- **53 (contractor records).** Records are Registration and Supersede with a P-8 `kind` tag, not new Custom record
  numbers. §24.4 already names append-only Supersede (plan:6896).
- **54 (FieldPrescription producer).** The library writer `fforest_field::rx::put` is added, but the lane's new verb
  `fforest field rx put` is not. The plan names no such verb, and it would let an agent author required_certs.
- **57 (tick-and-flick fixtures).** Each planted set is made dependent with probability 0.02, IID (Philox), instead
  of a frozen 2% of sets carrying a planted fail. Clean sets are n = 129 at a 0.97 pass rate, so each arm is the
  plan's binomial at spec. The alarm is an InspectionAlarm Assertion, with no effect and no §23 transition.

## Not decided (left to the lead)

- **B3D-WP-15b-15 item (4):** what "Replay frozen fixtures in registered classes" means.
  - The plan names no class registry for the bench.
  - The lane's answer, "the §14.4 FS-0x fixture classes named in BD-670–BD-683", matches no class in those beads.
  - Candidates are FMT-REFCLASS-1 reference classes (BD-048) or BD-683's biological-replay cases (BET-GROW-6).
  - Picking one would be a guess. The other six items in 15b-15 do not depend on it.

## NEWCODE

- **NEWCODE-B3D-WP-15b-03**: name ContrastWithdrawn, guard KILL-RISK-PHYS, exit 3. Citing bead: BD-804, which raises
  it from its S1 risk adapter; BD-474 writes the assessment that activates it.
  - §21.7 table text (P3C):
    `| FFOREST-REF-nnn | KILL-RISK-PHYS | ContrastWithdrawn | 3 | null / KILL-RISK-PHYS fired: use elicited or
    literature ResponseModifiers (§21.9) |`
  - P3C register line: `FFOREST-REF-nnn | ContrastWithdrawn: KILL-RISK-PHYS fired; risk contrast withdrawn (exit 3) |
    §21.7`.
  - The EDITS row names the code only by name; the lead assigns the number, adds the table row and register line,
    and updates the ADR-GUARD-02 range.
  - The contrast row (B3D-WP-15b-02) lists it.

## New identifiers in this batch

- **FMT-DEPLETION-1** (B3D-WP-15b-52):
  - P3C register line added: `FMT-DEPLETION-1 | Persisted DepletionEpoch (CELL-EVID; Registration, then Supersede)
    P-8 JSON | §24.4`. It feeds GEN:FMT / App. H.2.
  - BD-488's title patch names it.
- **FMT-LBSRC-1 key `seed_domain`** (B3D-WP-15b-14): a new optional key, not a new id. BD-130's reader is routed.
- **`Fs2BenchInputs`, `SourceReading`, `ReconcileReport`**: new structs in P3A and P3C fences. Every field type in them
  is already defined (checked).

## Owner action

- **Agent families for JT-M3-FS2 (B3D-WP-15b-09).** "≥ 2 families by M3" is the owner's roster choice
  (B3D-WP-09-38). I recommend reusing the M2 JT-M2-AUTH roster. BD-496's run waits on it; its sealing does not.
- **Ratifying docs/adr/M3-close.md (B3D-WP-15b-19).** The M4 [[allow]] row for fforest-capital, fforest-acctpack and
  fforest-fa-bridge stays inactive (523) until the owner ratifies.
- **GATE-CARB-02 still Pending at M3 (B3D-WP-15a-70).** If the 15a-70 Pending outcome holds at BD-499, §40.1 needs the
  owner's date-change ADR for that scope, and BD-499 lists it in the closure entry. BD-499's closure of the
  GATE-CARB-02 scope waits on it.

## "Same as" and duplicates

- 19: same as B3D-WP-10-08 (BD-499 drafts docs/adr/M3-close.md and fills the M4 row).
- 08: B3D-WP-09-19's rule, applied at M3 (a parity re-run 'final M3 registry' when the verbs.toml digest changes).
- 20, carbon part: same as B3D-WP-15a-56 (already applied); 15b-20 extends it to risk and field.
- 11, 30-case manifest: same as B3D-WP-15a-58 (BD-483 freezes it; BD-494 freezes no case set).
- 01, enrol prepare's action_class: B3D-WP-15a-63's carbon_enrolment.
- 16 uses the B3D-WP-10-07 and B3D-WP-10-09 assessment forms (WP-10's 10-09 bears on it); the decisions are
  consistent.

## Flags for the lead

1. **402 vs GATE-ENV-01 (c).** B3D-WP-11b-15 lists 402 on the contrast row, and 402's fix_cmd is contrast itself.
   (c) requires an active fix_cmd to differ from the refused verb (plan:9854). I kept 11b-15.
   - Under 15b-03, 402 is not raised while the fallback is active. The conflict remains while the lane lives.
2. **PX-10 has no M3 run.** BD-244, BD-253, BD-254 and BD-344 record PX-10 and FOIL-7 as opening at M3, but no M3 bead
   runs GATE-GYM-PX-01 with them. PX-10 (own-history overcredit) bears on the carbon reference policy in 15b-17.
   15b-17 does not decide this.
3. **M4 KILL-DATA gap.** §37 checks KILL-DATA-02 and -03 at M4 too (plan:12007-12008), but BD-527 lists neither. 15b-16
   covers M3 only.
4. **No production FieldPrescription producer** (15b-54). At M3, prescriptions come from fixtures through
   `rx::put`. A producer from a ratified §26 plan line is unowned.
5. **Journey A (§3.2, M2) runs `fforest field import` and `field reconcile`** (plan:290-291). BD-805 registers those
   rows at M3 (plan:6983). Either Journey A's field steps move to M3, or those rows need an M2 home.
6. **Worlds pattern.** B3D-WP-12-22's pattern (all four worlds, §28 guards raising) was reused for the two effect
   prepare rows, carbon enrol prepare and field workorder prepare.
7. **Surface gates and BD-582.** After B3D-WP-15a-56, BD-496 and BD-497 no longer reached BD-582. 15b-20 adds those
   edges; the WP-15a lead may want to confirm.

## Checks run (scratch only)

- **Sequential uniqueness.**
  - Every EDITS `old` occurs exactly once at application time in its part.
  - Every PATCHES `old` occurs exactly once in its bead.
- **Plan prose.** Every new line is 118 characters or fewer.
- **done_when lengths.** Every patched bead is 800 characters or fewer. The largest are BD-489 at 798 (unchanged),
  BD-494 at 797, BD-805 at 794 and BD-499 at 793. BD-488 drops from 825 to 778.
- **Dependency graph.** After the depends+ and depends- changes:
  - `br dep cycles` equivalent: no cycles.
  - BD-499 still reaches BD-474, 475, 487, 488, 489, 490, 496, 497, 582, 804, 805 and BD-217.
  - BD-494 reaches BD-434 and BD-119.
  - BD-527 reaches BD-494.
- **Plan checks on scratch copies** of the edited parts and patched beads.tsv:
  - check_types.py: 0 undefined names, before and after.
  - check_xrefs.py: 0 problems, before and after.
- **apply_b3_batch.py dry run:** clean, exit 0. `--apply` was not passed.
