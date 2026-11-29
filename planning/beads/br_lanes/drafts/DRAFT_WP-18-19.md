# B3 decider draft: WP-18-19 (owner decision slice, workbench, partner data, protocol cards, trial design)

This draft decides all 20 requests in `B3_DECISIONS_WP-18-19.tsv`: B3D-WP-18-01…12 and B3D-WP-19-01…08. It is
planning only. Nothing has been applied to the live plan, the beads, br, the register, README.md or `gate_beads.tsv`.

Plan citations are `plan:N` in the frozen snapshot, or `plan_now:N` where the frozen plan lacks the text. Every claim
and every `old` string was checked against the parts as they stand now. The current plan was assembled to
`$BUILD_SSD/tmp/brconv/decider/WP-18-19/plan_now.md`, and the batch was re-checked against a fresh copy of
the parts before this report. Each decision names the accepted register entries it reuses.

## Files

| File | Rows | What it holds |
|---|---|---|
| `DRAFT_WP-18-19.tsv` | 20 | one decision per request |
| `EDITS_WP-18-19.tsv` | 12 | plan-part edits in apply order: P7_lead ×4, P5A ×2, P3A ×2, PH_appendixH_lead ×1, P4 ×1, P3C ×2 |
| `PATCHES_WP-18-19.tsv` | 10 | 6 depends+, 2 done_when (BD-606, BD-607), 2 title (BD-622, BD-624) |
| `ROUTE_WP-18-19.tsv` | 56 | one row per bead per decision; 26 beads, 7 of them outside WP-18/19 (BD-004, BD-007, BD-270, BD-395, BD-638, BD-692, BD-734) |

Where a request has several edits (19-01 has three; 19-07 has two), the DRAFT row's `plan_old`/`plan_new` hold the
first edit and EDITS holds all of them.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| plan+beads | 9 | 18-01, 18-02, 18-03, 18-10, 19-01, 19-03, 19-04, 19-06, 19-07 |
| bead-only | 11 | 18-04, 18-05, 18-06, 18-07, 18-08, 18-09, 18-11, 18-12, 19-02, 19-05, 19-08 |
| answered | 0 | none |
| Owner action (.md only) | 8 items | see "Owner action"; each request keeps a DRAFT row for its technical part |
| Undecided for the lead | 0 | judgment calls are flagged below |

## plan+beads items, ranked by beads unblocked

| Rank | Request | Beads | Part | Edit |
|---|---|---|---|---|
| 1 | 18-01 | 6: BD-007, BD-605, BD-609, BD-610, BD-611, BD-619 | P7_lead | register line `GATE-SLICE-01 \| KnownAnswer: owner decision slice: …`. BD-007 then seeds the row, and each run bead adds only its slot |
| 2 | 19-03 | 4: BD-734, BD-621, BD-625, BD-608 | P4 §28.4 | 319 also covers a use world outside the permitted worlds (zero bytes read). A RealSourceData decision's world is explicit Real { tenant }, the TenantId is the partners.toml id, and uses run in Replay or that tenant's Shadow |
| 3 | 18-10 | 4: BD-004, BD-601, BD-604, BD-606 | P5A §31.8 | bins gain `M1 fforest-slice (experimental; research binary, ADR-TRACK-01)`. The edit reflows the existing 155-char bins line |
| 4 | 18-03 | 3: BD-600, BD-270, BD-395 | P7_lead §40.1 | the Label sentence names 240 (gate intake) and 316 (a §28 release) |
| 5 | 19-04 | 3: BD-621, BD-625, BD-608 | P5A §31.5 | the WP-19 intake projection is "an S1 read guard over CELL-EFFECT that calls K0 verification" |
| 6 | 19-01 | 3: BD-622, BD-634, BD-638 | P3A §14.4, P3A register, App. H.1 | new registry `registries/measurement_protocols.toml` (FMT-MEASCARD-1): prose bullet, fenced TOML schema, H.2 register row and H.1 row. BD-622's title names both |
| 7 | 19-07 | 3: BD-624, BD-634, BD-692 | P3C §24.4, P3C register | new `TrialDesignRecord` (FMT-TRIALDESIGN-1) fenced struct and H.2 register row. BD-624's title names the id |
| 8 | 19-06 | 2: BD-620, BD-623 | P7_lead §40.8 | real_* ⊆ granted on ratified rows only; an unratified row has `granted = []`; `ratified = true` needs the owner's §36.1 entry |
| 9 | 18-02 | 2: BD-600, BD-601 | P7_lead §40.2 | the M0 bullet reads "The `Track` label and the research-output rules (WP-18, BD-600; ADR-TRACK-01)" |

Each new registry and FMT id meets the Addendum rule in this one batch:

- **`registries/measurement_protocols.toml` (FMT-MEASCARD-1):**
  - an App. H.1 row;
  - a fenced TOML schema in §14.4, the owning section;
  - an FMT line in P3A's PART-REGISTERS, which generates the App. H.2 row;
  - a BD-622 title patch naming both the registry and the id.
- **FMT-TRIALDESIGN-1:**
  - a fenced struct in §24.4;
  - an FMT line in P3C's PART-REGISTERS, which generates the App. H.2 row;
  - a BD-624 title patch.

## Edges

**New depends+ (PATCHES).** Each is checked acyclic against `beads.tsv`, together with the lane's three edges below.

| Edge | Request | Kind of target | Check |
|---|---|---|---|
| BD-606 → BD-389 | 18-12 | WP-11 exit | BD-389 does not reach BD-606 |
| BD-607 → BD-608 | 18-12 | same WP | acyclic |
| BD-610 → BD-472 | 18-11 | new README interface bead (rows below) | BD-472 does not reach BD-610 or BD-611 |
| BD-611 → BD-524 | 18-11 | new README interface bead (rows below) | BD-524 reaches BD-610 (through BD-499) but not BD-611 |
| BD-621 → BD-419 | 19-04 | WP-12 exit | BD-419 does not reach BD-621 (it does reach BD-620) |
| BD-622 → BD-780 | 19-01 | existing README interface bead | BD-780 does not reach BD-622 |

**Edges the lane added in br.** BD-602 → BD-189, BD-608 → BD-221 and BD-622 → BD-189 are kept. These are not in
PATCHES, because the lane already wrote them to br.

**Edges ruled out.**

| Edge | Why it is out |
|---|---|
| BD-007 → BD-600 | a cycle: BD-600 → BD-059 → BD-030 → BD-021 → BD-007 |
| BD-270 → BD-600 | acyclic, but a qualified bead may not depend on a research bead (§41.2 rule 5, plan:12450) |
| BD-603 → BD-221 | M2 work would land under the M1 closer |

## README rows for the lead (by hand, per plan:12466)

Add two rows to "Named interface beads". The rows below are exact.

```
| BD-472 | §16 FS-2 adjacency, green-up and maximum opening on the FS-2 basket (WP-15, M3) | WP-18's slice v2 (BD-610) decides an FS-2 opening under these spatial rules; the only WP-15 exit is the M3 closer, which depends on BD-610 (B3D-WP-18-11) |
| BD-524 | §26.6 FS-3 company-tier period run with FA certificates (WP-16, M4) | WP-18's slice v3 (BD-611) shows one company-tier decision with its FA after-tax line; the only WP-16 exit is the M4 closer, which depends on BD-611 (B3D-WP-18-11) |
```

The BD-780 "why" cell can also be widened, which is optional because BD-780 is already an interface bead. Only the
cell text changes. Current text:

> WP-06's M2 VOI engine (BD-221) and portfolio write into the moved inventory module (B3D-WP-05b-22)

Replacement:

> WP-06's M2 VOI engine (BD-221) and portfolio, and WP-19's protocol-card resolver (BD-622), write into the moved
> inventory module (B3D-WP-05b-22, B3D-WP-19-01)

If the two new rows are missing, gen_beads prints two §41.2 warnings, for BD-610 → BD-472 and BD-611 → BD-524. With
the rows in place it prints none. Both states were verified below.

## Gates

- **gate_beads.tsv: no change.** GATE-SLICE-01 already has M1 BD-605, M2 BD-609, M3 BD-610 and M4 BD-611. It does
  not become a milestone exit gate under any new milestone.
- **Seeding (18-01).** Once the register line states the claim, BD-007 seeds the row at commit 1 (B3D-LEAD-09 (4),
  B3D-WP-08-02):
  - claim "KnownAnswer";
  - owner "40.1";
  - threshold: the register text;
  - arms [] and operating_curve [];
  - alpha absent;
  - runs [].
- **Slots.** Each run bead adds its own slot with `xtask gate record GATE-SLICE-01 --register <row.toml>` before
  that slot's first run (B3D-WP-00F-a). A late or duplicate row refuses 240.
  - BD-605: {M1, "v0"};
  - BD-609: {M2, "v1"};
  - BD-610: {M3, "v2"};
  - BD-611: {M4, "v3"}.
- **advcase rows.** Every slot's first run is a new assurance run (B3D-WP-08-09 (1)), so it writes two results rows:
  - advcase_domain;
  - advcase_witness: a reviewed-proof digest of the hand-derived exact-rational KA card, with the reviewer chosen
    under B3D-WP-08-19.

## New refusal codes

None. Every refusal reuses an existing code:

- 240 GateRecordRejected (8);
- 316 (7);
- 319 (7);
- 308 (7);
- 330 RoleRequired (7);
- 108 AvailabilityLookahead (3);
- 714 VoiObservationModelMissing (3);
- 523 NotOnAllowlist (8);
- 114 (3).

## Overrides of the lane's recommendation

| Request | Lane | Draft | Why |
|---|---|---|---|
| 18-01 | BD-605 registers the row | the register line states the claim, so BD-007 seeds the row and BD-605 adds only its slot | the lead's B3D-LEAD-09 rule ("each run bead registers its own slot"); the B3D-WP-08-02 form for gates whose claim the plan states |
| 18-03 | 240 raised by BD-007's `xtask gate record` and by BD-270, through the S0 predicate | only BD-270's revalidation raises 240, and it reads the top-level P-8 field "track" itself. BD-395 calls BD-600's `admit_as_authority_input` for 316 | BD-007 → BD-600 is a cycle, and xtask is std-only. A BD-270 → BD-600 edge would make a qualified bead depend on a research bead. BD-395 already reaches BD-600 through BD-330 |
| 18-06 | WP-06 assigns n for SliceFeedback | the writer BD-604 picks n, checks it against the CELL-PLAN numbers already listed (BD-350), and lists it with author_required true in fforest-slice's CONTRACT.md. No WP-06 handoff | B3D-WP-02b-14's rule as applied in B3D-WP-11a-01 (a non-value crate lists its own CELL-PLAN numbers) and B3D-WP-02a-07 (author_required) |
| 18-09 | freeze as `thresholds` rows of the measurement document | freeze in a decision entry written before the first run; results rows report each check | the measurement document has no thresholds field; results rows are `[name, value, met]` |
| 18-12 | PlanId = PlanCertificate digest or PlanOfRecord (PlanDigest) | PlanId = the schedule's CertRef (FMT-PLANCERT-1) only, with a done_when patch | BD-389 does not reach BD-222 (PlanOfRecord), and BD-222 is no interface bead for WP-18 |
| 19-01 | resolver in fforest-growth::inventory or fforest-belief, "whichever holds them", taking `&[PartnerRow]` | the resolver lives in fforest-belief::protocols; BD-622 depends+ BD-780; resolve_card(card, meas) takes no partner rows. Partner checks are in `xtask check-measurement-protocols` through `xtask::partners::live` | "whichever holds them" is not decidable at claim time. The lane's PartnerRow lives in `xtask::partners`, and xtask is a dependency of nothing |
| 19-04 | guard in K0 fforest-authz::intake, which appends to CELL-EFFECT | fforest-authd appends the signed decision to CELL-EFFECT; fforest-authz (K0) only verifies; the read guard is S1 fforest-effects::intake. The §31.5 line says "S1 read guard" | kernels never read the ledger (plan:10372); authz is K0 verification (plan:10377) |
| 19-02 | handoff "WP-05 adds the protocol-card operators" | no WP-05 change: the lane's own option (a) maps every kind onto existing operators, and unmapped kinds refuse 714 | the handoff text contradicted the lane's recommended option |

Every other request takes the lane's recommended option, with the concrete values written out in the DRAFT
`decision` column.

## Consistency with the register

| Request | Register entries | Relation |
|---|---|---|
| 19-03 | B3D-WP-01b-26 | **narrows** step 1 for RealSourceData only: d.world is explicit Real { tenant }; u.world is Replay or Shadow { tenant } of that tenant. RealOutcomeClaim and RealAction keep step 1 as written, and BD-734's done_when is unchanged ("world not Real" reads as the decision's world) |
| 19-03 | B3D-WP-01b-31 | a Shadow use of another tenant denies 319, the scope code |
| 18-01 | B3D-LEAD-09 (3)(4), B3D-WP-00F-a, B3D-WP-08-02, B3D-WP-08-09, B3D-WP-08-19 | reused |
| 18-04 | B3D-WP-07a-51, B3D-WP-08-08 | reused |
| 18-05 | B3D-WP-06b-01, B3D-WP-10-04, B3D-WP-04-86 | reused; the closers need no change |
| 18-06 | B3D-WP-02b-14, B3D-WP-02a-07, B3D-WP-11a-01 | reused |
| 19-05, 19-06 | B3D-WP-06b-01 | reused (entry forms, docs/adr for an OPEN item) |
| 19-08 | B3D-WP-00-27 | reused (resource class owner) |

No other drafter's DRAFT covers these gaps. DRAFT_WP-17's B3D-WP-17-14 edits §40.5, at the line after
"GATE-SLICE-01 (v2, FS-2)." None of this batch's anchors touch that line, so the two batches do not collide.

## Judgment calls flagged for the lead

1. **18-06, HumanAct instead of Custom.** B3D-WP-02b-26 makes HumanAct verifiable at M1 through
   `registries/human_keys.toml`; only Real-world acts refuse until OPEN-AUTH-1. The lane's argument for Custom
   ("Ed25519 is pending until M2") is therefore out of date. The draft still uses Custom(n), because feedback carries
   no authority and the plan's record carries reasons, which HumanAct has no field for. If the lead wants
   cryptographic owner attribution of the ≥ 1 feedback record, the alternative is a HumanAct whose `subject` is the
   P-8 digest of the feedback body.
2. **18-03, the research gate is named by id.** BD-270 exempts research gates by naming GATE-SLICE-01, the only
   research gate (§40.1). A future research gate must be added to that exemption.
3. **19-08, M2 waits on owner content.** BD-634 keeps its edge to BD-624, so M2 cannot close until the owner supplies
   a trial population or site, a loss budget and approvals. The alternative is the lane's (b), a typed hold, which
   breaks the plan edge.
4. **19-04, the S1 crate.** fforest-effects::intake is chosen among the S1 crates (fforest-ledger, fforest-runtime,
   fforest-effects, fforest-authd) as the main-closure library that both Shadow (S1/E) and the U research slice can
   call. Naming the module stays in the beads. The §31.5 edit names no crate, so the section's inferred layer is
   unchanged.
5. **Cosmetic.** The §28.4 edit leaves a short line, "exact trial envelope separately binds", ahead of the unchanged
   next line. A wider `old` would allow a tidier reflow, at the cost of a longer anchor.

## Owner action

None of these is decided by this draft. Each one lists what waits on it.

| Item | Recommendation | Waits on it |
|---|---|---|
| Comprehension trial (BD-607): participants, n, session dates, practical band | The owner, plus any reviewers the owner names. Use within-subject crossover with counterbalanced order, and freeze the band in the prereg entry before any session | BD-607 → BD-609 → BD-619 (M2) |
| Feedback records and the chosen next experiment at each slice run (BD-604, BD-605, BD-609, BD-610, BD-611) | The owner reads each brief and records Accept or Reject with reasons under the owner's own Human principal. The owner authors the slice-m1…m4 outcome entries and picks the next experiment from a registries/measurements.toml row or a WP-19 card | each GATE-SLICE-01 slot (M1–M4) |
| Company-tier decision shown at M4 (BD-611), and any real deal terms, prices, counterparties or tax inputs | Use BD-524's synthetic FS-3 company, labelled, and pre-tax unless an admitted FA pin exists. No real deal or tax input is needed for the gate | BD-611 (M4) |
| Partner rows and terms: OPEN-PARTNER-1 (owner, M0), OPEN-AUTH-11 (owner, M2) | Keep the defaults (public data only; synthetic Shadow; no Real trial) until a signed terms digest exists. WP-19 closes on fixtures (19-08). A first ratified row needs docs/adr/OPEN-PARTNER-1.md (19-06) | a real admission (owner act, own decision entry); BD-608's optional partner read |
| Trial population or site, hard loss budget, named operator approvals (BD-624) | Use one of the owner's own stands, a small hard budget and the owner as approver. The RealAction decision stays Denied (OPEN-AUTH-11 default) | BD-624 → BD-634 → M2 closer BD-348 |
| Security reviewer for each partner snapshot (BD-621, 19-05) | A Human who is not the preparer (INV-AUTH-13) | any real admission |
| Protocol costs, lead times and error parameters for owner, partner or vendor protocols (BD-622) | Supply them per card. The §14.7 fixture prices ($10/$20 cruises, $6 scale check) are fixture values and must not be copied in | the live cards; BD-638's menu |
| `registries/schedule.toml` agreement constants (BD-623, BD-627) and risk preference OPEN-THESIS-1 (slice cards) | Use the schedule defaults until the owner sets them; the slice cards show risk preference as an assumption | the schedule report; the card's risk line |

## Maintainer actions

- **Lead:**
  - add the two README rows, and optionally widen BD-780's cell;
  - apply the batch with `--apply` after review.
- **Apply pass (ROUTE):**
  - update the descriptions of the 26 beads;
  - drop each OPEN-B3 flag that a ROUTE row names.
- **Done_when length limit.** These done_whens are already near or over 800 characters, so they get ROUTE rows
  only:
  - BD-004: 1205;
  - BD-007: 799;
  - BD-620: 795;
  - BD-734: 779.

  The two done_when patches stay under the limit: BD-606 goes from 637 to 664, and BD-607 from 341 to 360.
- **Labels.** The lane did not apply its artifact and schedule labels (B3D-WP-00-26, -27). This draft does not
  change them.

## Verification

- **Dry run.** `python3 -I planning/tools/apply_b3_batch.py --batch WP-18-19 --drafts …/DRAFT_WP-18-19.tsv --edits
  …/EDITS_WP-18-19.tsv --patches …/PATCHES_WP-18-19.tsv` prints
  `apply_b3_batch: batch=WP-18-19 edits=12 parts=6 patches=10 register+=20 mode=dry` with no problems. `--apply`
  was never passed.
- **Full check run in a scratch copy.** The copy is at `$BUILD_SSD/tmp/brconv/decider/WP-18-19/sim3`. It
  has the 12 edits applied, the patch file added, and the two README rows added. `verify_all.py` reports
  problems=0 or drift=0 for every check. The figures:
  - assemble and check: 0;
  - gen_registers: 0;
  - check_xrefs: 0;
  - check_types: undefined 0;
  - gen_beads: 0 cycles and 0 warnings, with 6 more edges than before;
  - check_ancestry: 0;
  - check_edges: 0;
  - check_ownership: 0. An earlier run flagged two registry.schema candidates; the fenced schemas now name
    FMT-MEASCARD-1 and FMT-TRIALDESIGN-1.
- **The one failing check.** `r5_A_checks.py` fails identically on the unmodified baseline copy. It needs a sibling
  `asupersync` checkout, which the scratch copy lacks.
- **Without the README rows.** gen_beads gives the two expected §41.2 warnings (BD-610 → BD-472, BD-611 → BD-524)
  and nothing else.
- **Line lengths.** Every new prose line is 118 characters or fewer. The edit to the over-long §31.8 bins line
  shortens it.
- **Graph.** All six new edges and the lane's three were checked against `beads.tsv` with
  `$BUILD_SSD/tmp/brconv/decider/WP-18-19/g.py`: no cycle.
- **Scratch files.** All under `$BUILD_SSD/tmp/brconv/decider/WP-18-19/`:
  - `write_batch.py`: the generator;
  - `sim_apply.py`;
  - `sim`, `sim2`, `sim3`: the scratch copies;
  - `base`, `after`, `after2`, `after3`: the reports.

  Nothing was deleted.
