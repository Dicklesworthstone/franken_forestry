# DRAFT LEAD-21: follow-up to LEAD-16

Drafted 2026-11-29 against the live tree. These are the lead's nine rulings on DRAFT_LEAD-16.md's Undecided items.

I re-assembled the plan after WP-11a/11b/12, LEAD-15 and LEAD-20 landed:
`$BUILD_SSD/tmp/brconv/decider/LEAD-21/plan_now.md`, 15,783 lines, cited as plan_now:N. I checked each
ruling against it and against `planning/beads/B3_DECISIONS.md`, where LEAD-16 is present.

Nothing was written to br, the parts, the register or a lane file.

Files:
- `DRAFT_LEAD-21.tsv`: 9 rows, B3D-LEAD-21a to 21i.
- `EDITS_LEAD-21.tsv`: 15 edits, in P2, P3A, P5A and P6_lead.
- `PATCHES_LEAD-21.tsv`: 3 patches.
- `ROUTE_LEAD-21.tsv`: 34 rows.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| plan+beads | 5 | B3D-LEAD-21a, 21b, 21d, 21e, 21g |
| bead-only | 3 | B3D-LEAD-21c, 21f, 21h |
| answered | 1 | B3D-LEAD-21i |

## plan+beads items, ranked by beads unblocked

No bead carries an `OPEN-B3` line for a LEAD-21 id; I scanned `.beads/issues.jsonl`. So "beads unblocked" is 0 for
every item, and the table ranks by beads routed instead.

| Rank | Request | Beads routed | Plan edits |
|---|---|---|---|
| 1 | 21b CAS framing to S0 | 7 (BD-061 patched) | P2 §12.1 homes, FMT-CAS-1 paragraph; P5A §30.5 module list |
| 2 | 21e species past planting | 7 | P3A §14.4 TreatmentHistory and StockClass; §15.4 StockClass removed |
| 3 | 21a P-4 fourth kind; CARDPIN-1 and CROSS-1 to S0 | 5 | P5A P-4, crossings.toml caption, §32.10 CardPin caption |
| 4 | 21d B3D-WP-08-08 in plan text | 4 | P6_lead §35.2, §35.5, §36.1, FMT-GATE-1; P5A §30.5 module list |
| 5 | 21g taper and defect bodies in the plan | 3 | P3A §14.4 cards block |

The bead-only items route BD-019 and BD-300 (21c), three beads for 21f, and three for 21h (BD-152 patched,
BD-154 gains an edge).

**Route order.** Many LEAD-16 routes to the same beads are still pending in ROUTED.tsv, for example BD-152, BD-154,
BD-155 and BD-016. LEAD-21's routes assume those land first.

## Overrides

I override no ruling. Where a ruling needed more than its text to hold against the plan, I applied the smallest
fix and mark it **Fix** below with the evidence.

## The rulings

**21a: P-4's fourth kind; FMT-CARDPIN-1 and FMT-CROSS-1 move to S0** (P5A)
- P-4 now reads "Four kinds". The new fourth bullet names the nine formats you listed, and says 520 still checks
  sibling types.
- FMT-CAS-1 appears there as "FMT-CAS-1's store", since its framing moves to S0 (21b).
- The FMT-CARDPIN-1 and FMT-CROSS-1 types go to S0 `fforest-core::assurance`, and neither is listed in P-4. This
  follows the B3D-WP-08-08 pattern:
  - xtask links no forestry crate (B3D-WP-00-10), so `xtask cards sync` and `xtask check-crossings` keep their
    std-only copies.
  - A golden at each S0 builder proves that the S0 decoder reads xtask's bytes unchanged.
- **Builders**, each the first non-T reader:
  - BD-449, the main CardPin reader. The worker (BD-906) reads CardPin through S0.
  - BD-117. Its promote verb lives in U `fforest-cli::data::exchange` and "uses only S0 codecs".
- **Fix:** the crossings rows spell their closures as ClosureId, which is xtask's T enum (plan_now:11041). So the
  S0 row type carries the same spelling, routed to BD-117. I add no plan struct for it.

**21b: FMT-CAS-1's framing moves to S0 `fforest-core::cas`** (P2, P5A)
- B3D-WP-01a-47 already created that module, with BD-044's pure `root()`. BD-061 now adds the rest of the framing
  beside it: leaf chunking, the node body, the leaf and node digest framing, and verification.
- The store stays in S1 `fforest-ledger::cas`: the `cas/` paths and the publish order.
- Edits: §12.1's homes list, the FMT-CAS-1 paragraph, and the §30.5 fforest-core module list (`cas`).
- BD-061's done_when names the split (506 → 608 characters).
- The ingest mirror (BD-098), the worker stagers (BD-464, BD-906; BD-463 states the rule) and promote (BD-117) use
  the S0 framing. Each keeps its own file writes.

**21c: substrate verbs run xtask as a subprocess** (bead-only, BD-019 and BD-300 as directed)
- **FMT-ALLOW-1's readers are settled by the plan, and all are T xtask:**
  - `xtask check-names` and `check-allowlist` (plan_now:11399);
  - the generator `xtask gen verbs` (BD-301, plan_now:14044), which BD-302 extends (plan_now:14045).
- FMT-KA-1's loader is not settled by the plan; see Undecided.
- I added no plan sentence. If you want P-4's first kind to rest on plan text rather than bead text, the smallest
  addition is one line under the §30.10 verbs table: "Substrate verbs run their xtask command as a subprocess and
  relay its output."

**21d: B3D-WP-08-08 in the plan text** (P6_lead, P5A)
- Caption comments now name `fforest-core::assurance` in the FMT-ORACLE-1, FMT-ADVCASE-1 and §36.1 blocks, and the
  FMT-GATE-1 paragraph names its S0 row decoder.
- Each caption keeps 08-08's ownership split: OracleId, Milestone and GateRecordId stay BD-030's; EvidenceOutcome and
  KillAssessment stay BD-733's; testpit and gates keep the checks.
- **Fix:** §30.5's fforest-core module list gains `assurance`. Otherwise the blocks would name a module the crate
  table lacks.
- BD-007 gets a route, because it does not carry 08-08.

**21e: species past planting** (P3A)
- TreatmentHistory entries gain `Option<(SpeciesCode, StockClass)>`. A Plant action appends
  `(at, PlantingDensity, Some(tpa), Some((species, stock)))`.
- **Fix 1: StockClass moves to K1.** TreatmentHistory (`fforest-growth::state`) and PlantingSpec (`regen`) are K1,
  and StockClass sat in the K2 regime block (plan_now:4375). It moves to the §14.4 state block, where BD-150 builds
  it and BD-180 imports it. The spelling is unchanged.
- **Fix 2: observed records carry None.** An observed `Treatment { kind, dose, at }` record (plan_now:3560) carries no
  species or stock, so it appends None. Some on a kind other than PlantingDensity refuses 218.
- **Fix 3: stock goes on each PlantingSpec entry**, as `species: Vec<(SpeciesCode, QtyValue, StockClass)>`. I did not
  add the single field your ruling names, for two reasons:
  - BD-155 allows at most one batch per list per year.
  - B3D-WP-05b-24 maps every Plant action on one date to one PlantingSpec and allows mixed stock.
  - So one top-level `stock` would make a bare-root plus containerized planting impossible.
- **Fix 4: Response cards get their own reading of "no groups".**
  - A card that declares no species groups reads the date's total tpa, including None entries, as you ruled.
  - That contradicts B3D-WP-05a-120's default that an undeclared card has one group per species.
  - So the exception covers Response cards only. Survival and Ceiling cards keep that default, routed to BD-152.
  - A grouped card reads each group's summed tpa. A None entry never matches a group.

**21f: `GrowthCard.form` for body kinds** (bead-only). A Taper, Defect, Survival or ProductClass card must have
`CardForm::Table` with no rows; anything else refuses 218. Writers of fixture cards are routed.

**21g: taper and defect bodies in the plan** (P3A)
- TaperBody, DefectBody and DefectCode go immediately after StemProfileRef in §14.4, under the
  `fforest-growth::cards` caption. That caption already opens the cards types in the same fenced block.
- I placed them there rather than in a new fence, so they sit under their module's caption. The shapes are
  B3D-WP-05a-104's.
- `check_types` now counts 3 more defined names (3,443 → 3,446), with 0 undefined.

**21h: the M-FVS-SN ceiling card** (bead-only)
- GrowthCardKind gains `Ceiling`, and the body gains `Ceiling(CeilingBody)`:
  `CeilingBody { rows: Vec<CeilingRow> }` and
  `CeilingRow { species_group, dbh_in_max: f32, ba_ft2_ac: Interval, sdi_max: f32 }`.
- These are exactly the per-group values B3D-WP-05a-110 freezes. The envelope stays in the card's `validity`.
- BD-152's done_when gains "M-FVS-SN ceiling cards".
- **Fix 1: form.** The Ceiling card's form is Table with no rows, which extends 21f's rule to the new kind.
- **Fix 2: new edge BD-154 → BD-152.** BD-154 now writes a GrowthCard but depended only on BD-151. The edge makes no
  cycle: BD-152 depends only on BD-151.
- **Fix 3: which card this is.** BD-154 calls the card "the member's coefficient card". I read that as this signed
  ceiling card, because the FVS-SN coefficients live in the pinned lift code. If a separate coefficient card was
  meant, it needs its own kind.

**21i: the BD-652 route stands** (answered). BD-652's B3D-WP-00-46 route is still pending in ROUTED.tsv, so no
duplicate is added.

## Undecided items

1. **FMT-KA-1's fixture loader has no crate in the plan.**
   - §27.12 says only "BD-243 independently runs the fixture loader" (plan_now:9124), and App. H.1 names
     `xtask check-ka` (BD-243).
   - BD-243's bead text puts the loader in T `fforest-verify::testpit`, which would keep FMT-KA-1 in P-4's first
     kind.
   - Smallest fix: one phrase in §27.12, "the fixture loader (`fforest-verify::testpit`)".
2. **Survival rows and stock (from 21e).** SurvivalRow is still keyed by (species group, site_prep), so stock
   reaches regen but chooses no row. I'd recommend adding `stock` to the key, since survival and planting size differ
   by stock class. This needs its own ruling.
3. **Fourteen formats still have no settled home** (DRAFT_LEAD-16.md): FMT-CERT-1, FMT-RECOVERY-1, FMT-BUNDLE-1,
   FMT-FAINTENT-1, FMT-FAKEY-1, FMT-TAXRULE-1, FMT-CASHBRIDGE-1, FMT-BASELINE-1, FMT-TRUTHFAM-1, FMT-DETECTOR-1,
   FMT-PLANTED-1, FMT-DATATOMB-1, FMT-ORALIC-1 and FMT-PRESALE-1. LEAD-21 does not place them, and P-4 does not list
   them.
4. **A side effect of 21b, not routed.** With the CAS root and framing in S0, K4 code could compute a CAS root
   itself. BD-650 and BD-292 now defer that to S1 or T because "K4 cannot call S1".
5. **An older module-list mismatch.** §12.1 lists `hash`, `det` and `rand` in fforest-core, but §30.5's module list
   does not. LEAD-21 adds `cas` and `assurance` to both places where they belong and leaves that mismatch alone.

## Owner action

No new owner values. LEAD-16's open owner actions still stand:
- the species-group map (OPEN-GROW-17);
- the site-index form;
- the nix and Ed25519 pins at the M0 freeze.

The growth maintainer's signature on the M-FVS-SN card (OPEN-GROW-17) now covers the kind-Ceiling card.

## Dry run and checks

```
python3 -I planning/tools/apply_b3_batch.py --batch LEAD-21 \
  --drafts planning/beads/br_lanes/drafts/DRAFT_LEAD-21.tsv \
  --edits planning/beads/br_lanes/drafts/EDITS_LEAD-21.tsv \
  --patches planning/beads/br_lanes/drafts/PATCHES_LEAD-21.tsv
apply_b3_batch: batch=LEAD-21 edits=15 parts=4 patches=3 register+=9 mode=dry
```

- Every EDITS `old` occurs once in its part, and once in the assembled plan, at the moment it applies.
- All 34 new plan lines are 118 characters or fewer, except the one §30.5 table row, which goes from 182 to 196
  characters (table rows there already run longer).
- `check_types.py` on the assembled plan with the edits applied finds 0 undefined types: 3,446 defined, against
  3,443 before.
- Patched done_when lengths: BD-061 goes from 506 to 608, and BD-152 from 371 to 389. The BD-154 `depends+ BD-152`
  edge adds no cycle.
- Every ROUTE and PATCHES bead exists.
- No other unapplied draft edits the same text.
