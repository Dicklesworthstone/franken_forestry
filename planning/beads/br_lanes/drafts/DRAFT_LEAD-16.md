# DRAFT LEAD-16: lead-ruling batch

Drafted 2026-11-29 for the lead to apply. I checked each lead direction against the assembled plan
(`$BUILD_SSD/tmp/brconv/decider/LEAD-16/plan_now2.md`, 15,592 lines, assembled after the parts last
changed; cited as plan_now:N) and against the register `planning/beads/B3_DECISIONS.md`. Nothing was written to br,
the parts or the register. The one other file this batch writes is the lead-asked request row for B3D-LEAD-16f,
appended to `planning/beads/br_lanes/B3_DECISIONS_WP-05a.tsv`.

Files:
- `DRAFT_LEAD-16.tsv`: 6 rows.
- `EDITS_LEAD-16.tsv`: P3A.md (§14.4, §15.4) and P5A.md (§30.6, §30.9).
- `PATCHES_LEAD-16.tsv`: BD-180 and BD-013 done_when.
- `ROUTE_LEAD-16.tsv`.

Dry run: `python3 -I planning/tools/apply_b3_batch.py --batch LEAD-16 --drafts … --edits … --patches …`
(no `--apply`); the result is at the end of this file.

## Counts by scope

| Scope | Count | Requests |
|---|---|---|
| plan+beads | 4 | B3D-WP-05b-24, B3D-WP-00-46, B3D-WP-00-47, B3D-LEAD-16f |
| bead-only | 2 | B3D-WP-05a-120, B3D-WP-05a-104 |
| answered | 0 | none |

## plan+beads items, ranked by beads unblocked

"Unblocked" means a bead that carries an `OPEN-B3` line for the request today. I checked them with a scan of
`.beads/issues.jsonl`, the same pattern that `check_open_b3.py` uses.

| Rank | Request | Beads unblocked | Beads routed | Plan edits |
|---|---|---|---|---|
| 1 | B3D-WP-05b-24 | 2: BD-155, BD-180 | 13 | P3A §15.4 Action::Plant |
| 2 | B3D-WP-00-46 | 0 | 4 | P5A §30.6 row table, §30.9 516 row |
| 3 | B3D-WP-00-47 | 0 | 5 | P5A §30.6 P-4 |
| 4 | B3D-LEAD-16f | 0 | 0 | P3A §14.4 ModelCandidateId comment |

The two bead-only items unblock 3 beads each:
- B3D-WP-05a-120: BD-152, BD-154 and BD-155.
- B3D-WP-05a-104: BD-152, BD-155 and BD-671.

## Overrides

None. I override no lead direction. Where a direction failed a check, I kept it and applied the smallest fix
needed to make it true of the plan. Each fix is marked **Fix** in its item below, with the evidence:
- 05a-104: `DefectCode.code` is a u16, not a PackedDefect, because of the K0 import rule (524).
- 00-46: the Ed25519 crate name is an owner value as well as its version, and the recovery drill has no path.
- 00-47: three fixes.
  - The "tooling closure" is not a closure: xtask is in main.
  - The gates example contradicts B3D-WP-08-08.
  - App. H.2 has no home column.

## 1. B3D-WP-05b-24: Plant names its species (plan+beads, P3A §15.4)

**Direction checked: it holds.**
- SpeciesCode is the S0 FIA DTO (plan_now:3538), built by BD-700 under the WP-01 exit BD-059, which BD-180
  already depends on. No edge is added.
- FMT-REGIME-1 is not frozen yet (BD-180 fills the regime module at M1), so the new field is a v1 field, not a
  version change.

**Plan edit (P3A.md).** One line becomes two, each 118 characters or fewer, with the variant order unchanged:

```
    SitePrep { kind: SitePrepKind }, Plant { species: SpeciesCode, tpa: u16, stock: StockClass },
    Herbicide { kind: HerbicideKind }, // Plant: one per species; tpa is that species' trees/ac (B3D-WP-05b-24)
```

**Precise mapping onto PlantingSpec (B3D-WP-05a-111).**
- The Plant actions that fire for one stand at one ForestTime form one PlantingSpec. Each action is one entry,
  in ascending (SpeciesCode, step_idx) order.
- BD-155 allows at most one staged batch per list per year, so the actions must share one PlantingSpec. That is
  why the compiler gathers them.
- No uniqueness refusal is added. Two Plant actions may name one species with different StockClass, for example
  bare-root plus containerized loblolly. Each stays its own entry, so the mapping is still one-to-one.

**Routed beads** (ROUTE_LEAD-16.tsv; 13 beads):
- WP-05: BD-180 (types, golden, and a done_when patch), BD-155, BD-181.
- WP-05 regime fixtures: BD-182, BD-183, BD-185, BD-187.
- WP-07: BD-231, BD-233, BD-234, BD-238, BD-239, BD-244.
- BD-234 matters most in WP-07. §27.4 encodes Emit args as the TierAction fields in declaration order
  (plan_now:8610-8612), so a Plant emit gains one argument: species, a code encoded as Scalar::Id with its
  decimal SPCD.
- WP-06 builds no Plant action. I checked BD-190–BD-229: BD-202 and BD-203 carry the $300/ac replant as a cash
  line only. So no WP-06 bead is routed.

**Left open (not in this request):**
- TreatmentHistory entries carry no species, so a mixed planting writes one PlantingDensity entry per action.
  Whether a PlantingDensity ResponseCard reads the per-species dose or the summed dose is unstated.
- PlantingSpec has no stock field, so StockClass does not reach growth.
- Neither blocks M0, which plants loblolly only. I flag them and do not decide them.

## 2. B3D-WP-05a-120: species groups declared in the card (bead-only)

**Direction checked: it holds.** GrowthCard and its bodies are bead types (B3D-WP-05a-10, -103), not plan
structs, and every reader is in WP-05 (BD-152, BD-154, BD-155). So the decision is bead-only.

**The field.** The smallest field is one top-level `GrowthCard.species_groups: Vec<(String, Vec<SpeciesCode>)>`.
- It is smaller than a field per body. The M-FVS-SN ceiling card is "a B3D-WP-05a-10 growth card" whose
  GrowthCardKind and body are named nowhere (BD-154 item 6). Only a top-level field reaches it.
- A card that declares no groups writes the field empty. Then each SpeciesCode is its own group, keyed by its
  decimal SPCD, and SurvivalRow.species_group keeps its String type.

**Fail-closed paths:**
- A species with no group key or no survival row refuses 143 at planting. 143 is NoResponseCard, "treatment
  lacks a card for the stand type or box".
- A species with no group or no ceiling is out of box (700), which B3D-WP-05a-110 already states.

## 3. B3D-WP-05a-104: taper and defect bodies, site-index curve (bead-only)

**Shapes adjusted to the existing types:**
- **DefectCode.code is u16, not PackedDefect.** `fforest-growth::cards` is K0 and may import only fforest-core,
  fforest-claim and itself (524), while PackedDefect is in the K1 state module (plan_now:3355). The u16 is the
  same value.
- **Boundaries belong to the code, not to the stem.** WorldTreeSlab.defect is "2 B code; meaning in the defect
  card" (plan_now:3369), so a record carries nothing per stem.
  - A code's boundaries are stated as fractions of the record's total height, so they land on every stem that
    carries the code. An absolute height could fall above a short tree's top.
  - CutStation's `defect_boundary: bool` (plan_now:5219) is what BD-207 sets at each such station.
- **No typed-in factor.** BD-207 converts fraction × ht_ft to mm through the registered conversion, then Floor.
  It never multiplies by 304.8, because G-UNIT-3 refuses a typed-in factor with 109 (BD-207's
  no_typed_unit_factor test).
- **TaperBody holds the coefficients; BD-155 keeps the equations.** This moves B3D-WP-05a-29's coefficient tables
  into the card. BD-155 still implements the equations and evaluates them for BD-207, so §17 reads the same
  numbers.
- **Site index is an anamorphic Curve of (breast-height age, height ÷ SI).** It uses the age the site trees carry
  (age_at_dbh_y, B3D-WP-05a-60), with a knot (base_age_y, 1.0). SI = ht ÷ g(age), and conversion to base age b is
  SI × g(b), which is exact for an anamorphic family.

**Scope.** The bodies are not plan structs: the plan names no GrowthCard, and StemProfileRef holds only CardRefs.
So the decision is bead-only, as the lead's direction says.
- One reader is outside WP-05: BD-207 (WP-06) reads both bodies, through its existing BD-189 edge, as
  B3D-WP-06a-41 already has it do.
- The README rule would call a format field that another WP reads plan+beads. If the lead wants that, the
  smallest form is a fenced addition after StemProfileRef in §14.4 (P3A) with the three structs above. I have not
  drafted it.

**Residual gap (not asked).** No decision says what `GrowthCard.form` holds for kinds whose relation is in the
body: Taper, Defect, Survival and ProductClass. I suggest requiring `CardForm::Table` with no rows and refusing
218 otherwise. I have not decided it.

## 4. B3D-WP-00-46: nix and Ed25519 rows in FMT-STACK-1 (plan+beads, P5A)

**Direction checked: it holds.** FoundationRow already has `crates`, `features` and `confined_to`
(plan_now:10886-10888). FF-SQL-00 is the precedent for a `confined_to` that BD-013 enforces (B3D-WP-03-25).

**Plan edits (P5A.md):**
- Two rows go into §30.6's row table, after FF-SIM-00: FF-NIX-00 and FF-ED25519-00. Each says the owner sets the
  version at the M0 freeze, citing B3D-LEAD-09 and B3D-WP-02b-03, with no placeholder value.
- §30.9's 516 cell names both rows beside FF-SQL-00, so BD-013's new 516 case matches the refusal table.
- The §30.6 allowlist prose (plan_now:10734-10736) is left as it is. It agrees with the rows, and its lines
  already run past 118 characters, so editing them would mean a rewrap that collides with other drafters.

**Patches.** BD-013's done_when names the nix and Ed25519 `confined_to` case (438 → 547 characters). BD-012
already names both crates for 518 (B3D-WP-00F-f) and is at 799 characters, so it gets a ROUTE row only, as do
BD-010 (849 characters) and BD-652.

**Two gaps in the direction:**
- **The plan never names the Ed25519 crate** (plan_now:10735). It says only "an M0 Ed25519 crate row", so the
  row's `repo` and `crates` are owner values too, not only the version. The owner queue line "the Ed25519 crate
  (B3D-WP-02b-03)" covers it, but it should say the owner names the crate as well as its version.
- **"The recovery drill" is not a module path,** and `confined_to` holds paths that BD-013 checks. Neither the
  plan nor BD-652 names one. The table keeps the plan's words "the recovery drill (BD-652)". The fix is a ROUTE
  row that has BD-652 name the drill's module or target path for the row.

## 5. B3D-WP-00-47: P-4 reworded (plan+beads, P5A §30.6)

**Direction checked.** The direction holds in substance: 520 stays sibling naming only, and no check is added. Three
of its details fail against the plan, and I applied the smallest fix to each:
- **Fix 1: "tooling closure" is not a closure.**
  - The §30.5 closures table puts `xtask` in main (plan_now:11071), and ClosureId has no tooling member
    (plan_now:10876).
  - The class now reads "read only by T `xtask`".
- **Fix 2: the gates example contradicts B3D-WP-08-08.**
  - That ruling (bead-only) put the §36.1 persisted types in S0 `fforest-core::assurance`: GateMeasurementRecord,
    GateAddendum, the FMT-GATE-1 row decoder, OracleCaptureRecord and AdversarialCase. T
    `fforest-verify::{gates,testpit}` keeps only the checks.
  - So `fforest-verify::gates` has no record format of its own.
  - The T verifier that does own one is testpit: "T `fforest-verify::testpit` owns FMT-REVIEW-1 (BD-407)"
    (plan_now:10092). The class keeps the lead's wording and names FMT-REVIEW-1.
- **Fix 3: App. H.2 has no home column.**
  - Its columns are `| Format / registry | What it persists | § |` (plan_now:15125), generated from the parts'
    PART-REGISTERS rows.
  - The smallest fix is for P-4 to name the exempt formats itself. That list is then the list of record.
  - The alternative is a real home column. That means changing `gen_registers.py` and adding a home field to
    every FMT row in every part's PART-REGISTERS block, which is much larger. I have not drafted it.

**New P-4 (P5A.md; every line 118 characters or fewer):**

```
- **P-4.** Persisted formats hold zero sibling types (E031; else 520 SiblingTypeInFormat, B3D-WP-00-18). Persisted
  forestry formats live in S0/K, a rule with no refusal code (B3D-WP-00F-5). Three kinds live in their own crate
  instead, and this list is their record:
  - read only by T `xtask`, or by xtask and a T verifier: FMT-STACK-1, FMT-DRIFT-1, FMT-CIRECEIPT-1, FMT-LIFT-1,
    FMT-ALLOW-1, FMT-LAYER-1, FMT-LAYERGRAPH-1, FMT-DISTTGT-1, FMT-ASK-1, FMT-ATTACK-1 and FMT-KA-1;
  - read only inside the ingest closure: FMT-FSQL02-1 (`fforest-ingest::sources`), FMT-CRS-1, FMT-LBSRC-1,
    FMT-DIALECT-1, FMT-MILLEVT-1, FMT-MIRROR-ID-1 and FMT-MIRROR-WEEK1-1;
  - a T verifier's own record format: FMT-REVIEW-1 (`fforest-verify::testpit`).
```

**Routes.** BD-016 quotes the new P-4. BD-064, BD-090, BD-281 and BD-865 quote the old text verbatim, so their
quotes are refreshed. No reasoning in them changes.

### App. H.2 sweep: every format whose home is outside S0/K

The sweep covered all 124 rows in the first assembly and one row added since, FMT-PRESALE-1 (125 now). It used each
row's code-block caption, home prose or App. H.1 owner, mapped to the §31.5 layers.
- 33 formats have a home outside S0/K.
- 14 have a home the plan does not settle: 13 found by the sweep, plus FMT-PRESALE-1.
- 13 are split: the type is in S0/K, and a writer outside S0/K stores it. They already meet P-4 and need no change.
- The other 65 are in S0/K.

Key to the "Exempt class" column: 1 = read only by T xtask; 2 = read only inside the ingest closure; 3 = a T
verifier's own record format.

| FMT | Home | Layer | Exempt class | plan_now: |
|---|---|---|---|---|
| FMT-STACK-1 | `xtask` (TOML form of FoundationRow) | T | 1, with a condition: U `fforest substrate status` also lists the stack-lock rows | 10874, 10895, 10942 |
| FMT-DRIFT-1 | `xtask::drift` (BD-019) | T | 1, with a condition: U `fforest substrate drift` and `drift record` return it | 10904-10907, 10943-10944 |
| FMT-CIRECEIPT-1 | `xtask ci` (BD-021) | T | 1: `xtask ci verify-receipt` in the pre-receive hook reads it | 11044-11048, 11321 |
| FMT-LIFT-1 | `xtask check-lifts` | T | 1, with a condition: U `fforest substrate lift list` and `verify` return it | 11176-11183, 10945 |
| FMT-ALLOW-1 | `registries/allowlist.toml`, read by `xtask check-names` and `check-allowlist` | T | 1, with a condition: BD-302's generator reads `verb_milestone_ceiling`, and the plan does not name its crate | 11232-11237 |
| FMT-LAYER-1 | `xtask check-layers` | T | 1 | 11129, 11134 |
| FMT-LAYERGRAPH-1 | `xtask check-layers --graph` | T | 1 (GATE-LAYER-01 stores it as a blob) | 11130-11131, 11144 |
| FMT-DISTTGT-1 | `xtask check-licences` | T | 1 (check-allowlist also reads it, also xtask) | 10809, 10820, 11248 |
| FMT-ASK-1 | `xtask check-registries` | T | 1 | 12472, 12475 |
| FMT-ATTACK-1 | `xtask check-seal` | T | 1 (GATE-SEAL-01) | 9311-9316, 9333 |
| FMT-KA-1 | `registries/known_answers.toml`, `xtask check-ka` | T | 1 (xtask and testpit), with a condition: the plan does not name the fixture loader's crate | 8992-8999 |
| FMT-FSQL02-1 | `fforest-ingest::sources` (BD-113) | V | 2 (BD-905 reuses it inside ingest) | 10974-10977, 10989 |
| FMT-CRS-1 | `fforest-geo` | V | 2 ("read only by the ingest closure") | 2822-2823 |
| FMT-LBSRC-1 | `fforest-ingest::compile`, `fforest-geo` | V | 2 (`fforest landbase compile` runs the ingest leaf as a subprocess) | 2544-2545, 2924-2926 |
| FMT-DIALECT-1 | `fforest-ingest::{dialects,quarantine}` | V | 2 (§24 field import goes through quarantine) | 11771-11774, 11906-11908 |
| FMT-MILLEVT-1 | ingest AnalogMillUniverse builder | V | 2 (main reads FMT-MILLU-1, never this) | 12252-12269, 12289-12292 |
| FMT-MIRROR-ID-1 | `fforest-ingest::mirror` | V | 2 | 10742, 12115, 12120 |
| FMT-MIRROR-WEEK1-1 | ingest `data mirror --manifest` | V | 2 (BD-115's raw capture writes it outside every Cargo graph) | 12147-12154 |
| FMT-REVIEW-1 | `fforest-verify::testpit` (BD-407) | T | 3 | 10092-10102 |
| FMT-GATE-1 | `xtask gate record` in the plan text | T | none needed: B3D-WP-08-08 puts its row decoder in S0 `fforest-core::assurance` (BD-270) | 12772-12782 |
| FMT-ORACLE-1 | `fforest-verify::testpit` in the plan text | T | none needed: B3D-WP-08-08 puts OracleCaptureRecord in S0 (BD-271) | 12538-12554 |
| FMT-ADVCASE-1 | `fforest-verify::testpit` in the plan text | T | none needed: B3D-WP-08-08 puts AdversarialCase in S0 (BD-735) | 12581-12596 |
| FMT-CARDPIN-1 | `xtask cards sync` | T | **no**: the worker (BD-906) and `substrate card verify` read it | 11418, 11563, 11612 |
| FMT-CROSS-1 | `xtask check-crossings` | T | **no**: the ingest-side `data exchange promote` checks it too (522) | 10676-10677, 10708-10711 |
| FMT-LEDGER-1 | `fforest-ledger::ledger` | S1 | **no** | 2126, 2198, 2254 |
| FMT-CAS-1 | `fforest-ledger::cas` | S1 | **no**. Ingest and the worker also write it, but those closures may not depend on fforest-ledger | 2205, 2307-2328, 10673-10674 |
| FMT-WITNESS-1 | `fforest-ledger::witness` | S1 | **no** | 2211-2212, 2338 |
| FMT-BOOTCHAIN-1 | `fforest-ledger::forecast_registry` (reader) | S1 | **no** | 1728-1737, 1745-1746 |
| FMT-SCORECARD-1 | `fforest-score` | E | **no** | 9842-9843 |
| FMT-ENV-1 | `fforest-cli::envelope` | U | **no** | 1990-1991, 2027 |
| FMT-VERBS-1 | `registries/verbs.toml`, which drives fforest-cli and fforest-mcp | U | **no** | 10175, 10185-10186, 10218 |
| FMT-BRIEF-1 | `fforest-cli::envelope` | U | **no** | 10312, 10395 |
| FMT-VERBPLACE-1 | `fforest-cli/src/verbs/placement.toml` | U | **no** | 11275, 11283 |

**Totals:**
- 19 fit a class and are named in the new P-4: 11 in class 1, 7 in class 2 and 1 in class 3.
- 3 need no exemption because of B3D-WP-08-08: FMT-GATE-1, FMT-ORACLE-1 and FMT-ADVCASE-1.
- **11 fit no class.** They are listed under Undecided below.

**Homes the plan does not settle (14).** None of these is named in P-4.
- **Lean S1:**
  - FMT-CERT-1: the §12.4 block has no caption, and §12.1 lists both ledger and core modules (plan_now:2189-2242,
    2126-2127).
  - FMT-RECOVERY-1 (plan_now:2224-2228, 9796-9799).
  - FMT-BUNDLE-1 (plan_now:2229-2230, 2490-2494).
- **One caption over two layers:** FMT-FAINTENT-1, FMT-FAKEY-1, FMT-TAXRULE-1 and FMT-CASHBRIDGE-1. One caption covers
  "fforest-acctpack + fforest-fa-bridge", which spans K4 and E (plan_now:7655-7659).
- **Read by gym admission or by a gate whose crate the plan does not name:**
  - FMT-BASELINE-1 (plan_now:8821-8823, 15087);
  - FMT-TRUTHFAM-1 (plan_now:8700-8702, 15090);
  - FMT-DETECTOR-1 (plan_now:8948-8950, 15091);
  - FMT-PLANTED-1 (plan_now:9054-9061, 15106).
- **No type block, and no reader crate named:**
  - FMT-DATATOMB-1 (plan_now:12359-12370);
  - FMT-ORALIC-1 (plan_now:14920-14947).
- **FMT-PRESALE-1, added since the sweep.** It is an ingest → main crossing (plan_now:10694) with a JSON shape and no
  Rust type (plan_now:12180). Main reads it (BD-290), so it cannot be ingest-only. Under P-4 its reader type belongs
  in S0/K.

## 6. B3D-LEAD-16f: ModelCandidateId comment (plan+beads, P3A §14.4)

The comment at plan_now:3497 still reads "candidate form + fit + inflation digest". It becomes "candidate form +
fit + inflation + lineage-set digest (B3D-WP-05a-116)", which is 116 characters.
- No bead changes, because BD-169 and BD-172 already carry B3D-WP-05a-116.
- The request row is appended to `planning/beads/br_lanes/B3_DECISIONS_WP-05a.tsv` with csv, so the register and
  the lane file stay consistent.

## Undecided items

These items are not decided in this batch. For each I give the evidence and the smallest fix I would propose. None
of them blocks applying LEAD-16.

**From B3D-WP-00-47:**
1. **Eleven H.2 formats outside S0/K fit no class.**
   - S1: FMT-LEDGER-1, FMT-CAS-1, FMT-WITNESS-1, FMT-BOOTCHAIN-1.
   - E: FMT-SCORECARD-1.
   - U: FMT-ENV-1, FMT-VERBS-1, FMT-BRIEF-1, FMT-VERBPLACE-1.
   - T, read outside T: FMT-CARDPIN-1, FMT-CROSS-1.

   The new P-4 says "forestry formats". Whether ledger, envelope and verb-registry formats count as forestry is the
   lead's call. The smallest fix is one new request with two options:
   - (a) a fourth class: "a format whose type lives in the S1, E or U crate that owns its store or surface". §31.5
     already stops S0/K from importing those crates, and 520 still checks sibling types in every format.
   - (b) move each type to S0, as B3D-WP-08-08 did for the gate records.
2. **FMT-CAS-1 has a real conflict, whatever P-4 says.**
   - Its home is `fforest-ledger::cas` (S1, plan_now:2126, 2205).
   - But the ingest mirror and the worker write CAS objects, and those closures reach only `fforest-core`,
     `-claim` and `-landbase` (plan_now:10673-10674).
   - Recommended: put the CAS framing in S0 and keep the store in S1. This needs its own request.
3. **The `fforest substrate` verbs read three of the class-1 formats.**
   - FMT-STACK-1, FMT-DRIFT-1 and FMT-LIFT-1 are returned by U verbs (plan_now:10942-10945).
   - §31.5 does not let U import T (plan_now:11109).
   - So "read only by T xtask" holds only if those handlers run the xtask command as a subprocess and relay its
     output. That is the pattern `fforest landbase compile` already uses for the ingest leaf
     (plan_now:2924-2926).
   - Recommended: say so in BD-019 and BD-300's handler notes, and file it as its own request. FMT-ALLOW-1 (BD-302's
     generator) and FMT-KA-1 (the fixture loader) have readers whose crate the plan does not name.
4. **B3D-WP-08-08 is not yet in the plan text.**
   - The plan still describes FMT-ORACLE-1 and FMT-ADVCASE-1 beside testpit (plan_now:12538-12554, 12581-12596).
   - It still describes FMT-GATE-1 as xtask's alone (plan_now:12772-12782).
   - B3D-WP-08-08 moved those types to S0, as a bead-only ruling.
   - Recommended: a plan+beads follow-up that names `fforest-core::assurance` in those blocks.

**From B3D-WP-05b-24:**
5. **Species is not carried past planting.**
   - TreatmentHistory has no species, so whether a PlantingDensity ResponseCard reads the per-species dose or the
     summed dose is unstated.
   - PlantingSpec has no stock field, so StockClass does not reach growth.
   - Neither matters at M0, which plants one species.

**From B3D-WP-05a-104:**
6. **`GrowthCard.form` is unstated for some kinds.** For Taper, Defect, Survival and ProductClass cards, the relation
   lives in the body. I recommend `CardForm::Table` with no rows, with 218 otherwise.
7. **The bodies stay bead-only, though BD-207 (WP-06) reads them.** The optional plan placement is a fenced block
   after StemProfileRef in §14.4.

**From B3D-WP-05a-120:**
8. **The M-FVS-SN ceiling card has no GrowthCardKind** (BD-154). The top-level `species_groups` field reaches it
   anyway, but its kind and body are unnamed.

**From B3D-WP-00-46:**
9. **The recovery drill has no module path** for FF-ED25519-00's `confined_to`. This is routed to BD-652 to name one.

## Owner action

**Growth maintainer, OPEN-GROW-17 (M0): the species-group map (B3D-WP-05a-120).**
The values are the maintainer's. The batch writes none into a card. This is a recommendation for the first M-FVS-SN
and survival cards, to be checked against REF_SPECIES.SPGRPCD in the pinned FIADB mirror before it is signed:

| Group name | SpeciesCode (FIA SPCD) | Basis |
|---|---|---|
| `fia-spgrp-1` | 111 slash pine, 121 longleaf pine | FIA species group 1, longleaf and slash pines |
| `fia-spgrp-2` | 110 shortleaf pine, 131 loblolly pine | FIA species group 2, loblolly and shortleaf pines |

- Every other species stays its own group: leave it out of the map, and a card that declares groups gives it no
  key. It is then out of box (700) for ceilings and refuses 143 for planting.
- A card that declares no map uses one group per SpeciesCode, keyed by the decimal SPCD ("131"). That is the
  fail-closed default.
- Names are sorted by bytes, so `fia-spgrp-1` comes before `fia-spgrp-2`.

**Growth maintainer: the site-index form (B3D-WP-05a-104).**
- Confirm that the SiteIndex card is anamorphic: one curve of height ÷ SI against breast-height age, value 1.0 at
  base_age_y.
- Or name the polymorphic family, which then needs a two-input form and a new request.

**Owner, M0 freeze (B3D-WP-00-46):**
- Set FF-NIX-00's exact `nix` version (B3D-LEAD-09).
- Name the Ed25519 crate for FF-ED25519-00, recommended ed25519-dalek, and set its exact version (B3D-WP-02b-03).
- Until both are set, neither row is in franken-stack.lock, and a dependency on either crate refuses 518.

## Dry run

```
python3 -I planning/tools/apply_b3_batch.py --batch LEAD-16 \
  --drafts planning/beads/br_lanes/drafts/DRAFT_LEAD-16.tsv \
  --edits planning/beads/br_lanes/drafts/EDITS_LEAD-16.tsv \
  --patches planning/beads/br_lanes/drafts/PATCHES_LEAD-16.tsv
apply_b3_batch: batch=LEAD-16 edits=5 parts=2 patches=2 register+=6 mode=dry
```

Other checks I ran:
- Every EDITS `old` occurs once in its part, and once in the assembled plan.
- Every new plan prose and code line is 118 characters or fewer. The two new §30.6 table rows are longer, as
  existing rows in that table already are (up to 369 characters).
- `check_types.py`, run on the assembled plan with the edits applied, finds 0 undefined types, the same as
  before the edits.
- Both patched done_when fields stay under 800 characters: BD-180 goes from 404 to 480, and BD-013 from 438 to
  547.
- Every ROUTE and PATCHES bead exists in beads.tsv.
- All six DRAFT req_ids are filed in lane request files.
- `b3_decisions.py` (output to scratch) reads the new B3D-LEAD-16f row without error. Its 12 bad rows are older
  rows in the WP-03 lane file.
