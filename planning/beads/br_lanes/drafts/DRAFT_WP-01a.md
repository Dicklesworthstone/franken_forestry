# DRAFT WP-01a: B3 decisions

Lane WP-01a (BD-030 to BD-047). Inputs were `B3_DECISIONS_WP-01a.tsv` (56 requests), `B3_WP-01a.md`, the WP-01 context pack,
`plan_final.md` and `plan_parts/`. `DRAFT_WP-01a.tsv` has 57 rows: the 56 requests, plus B3D-WP-01a-OBS1, a row added
for the lane's Bimonthly plan observation. WP-01b is drafted alongside in `DRAFT_WP-01b.tsv`/`.md`, so WP-01 is decided
as one set.

## Applying the rows

- Each plan+beads row has one contiguous edit. Its `plan_old` occurs exactly once in `plan_parts/<plan_part>`
  (`verify_rows.py`).
- No two edits overlap in any part, counting both WP-01 drafts and every companion edit (42 edits,
  `verify_apply.py`). Each `old` occurs exactly once when it is applied in `EDITS_WP-01.tsv` order.
- Five rows also carry companion edits, given as an exact old → new in the decision text; each companion `old` text
  occurs exactly once:
  - **05**: the P2 IdRow comment, the P2 String table row (adds `CardId`) and P4 §29.8 (the decoded-id fallback).
  - **12**: P5A FF-ORA row gains `zic` and `zdump`.
  - **41**: P2 PART-REGISTERS gains the line `FMT-CONVCARD-1`, after FMT-UNITS-1.
  - **57**: P2 PART-REGISTERS gains the line `FMT-ASSESS-1`, after FMT-CLAIM-2.
  - **61**: the P4 §29.6 `where` example, and the 308 name in both P4's §28.14 table and its register (App. I is
    generated from the register).
- `EDITS_WP-01.tsv` lists every primary and companion edit from both drafts in application order (42 edits).
  `PATCHES_WP-01.tsv` holds the done_when, title and depends changes, and `ROUTE_WP-01.tsv` the per-bead changes.
- Row 31's edit adds `FMT-MONEYBASIS-1` after FMT-DISCOUNT-1, at a different anchor from rows 41 and 57.
- done_when changes for BD-037, BD-040, BD-274 and BD-751 go through `lead_patches.tsv`, because §42's table is
  generated from `beads.tsv`.
- Builder/consumer order: every builder bead a decision names is already upstream of every consumer it names
  (`order_check.py`, 0 failures). No WP-01 reorder is needed.

## Plan observations checked (all three confirmed)

1. **§8.5 day-count bound (row 07).** Wrong.
   - The worst numerator is (2⁶⁴ − 1) × 4,453 = 82,143,351,360,228,633,341,595 ≈ 8.2143×10²², which exceeds the plan's
     "< 8.2×10²²". 4,453 is Act/360's multiplier, L/(360 × 86.4×10⁹).
   - The parenthetical "(u64::MAX / 133)" is also not an equality. u64::MAX / 133 = 138,697,323,862,477,831, not L.
     The true relation is ⌊u64::MAX / L⌋ = 133.
   - GATE-TIME-01 tests this bound (plan:1191), so BD-053 (WP-01b) is affected.
2. **Retired 227 exit 6 (row 13).** App. I is right and §11.4 is wrong.
   - App. I gives 227 exit 6 (plan:14380), and every retired row carries its replacement's exit (227→258, exit 6).
   - §11.4's exit-6 list (plan:1955) omits 227, so a row built from §11.4's default would read exit 3. The fix edits
     §11.4's list.
3. **Bimonthly cadence 61 (OBS1).** Wrong.
   - Civil-year bimonthly periods are 59/60, 61, 61, 62, 61 and 61 days.
   - The map's other entries are each cadence's longest period (Monthly 31, Quarterly 92, Annual 366), so Bimonthly is
     62.
   - TTPT's latest period is Jul–Aug (62 d), and its KAT becomes 62 + 72 = 134 d. BD-274 (WP-08) carries "133/242 d".

Every number is recomputed in `$BUILD_SSD/tmp/brconv/decider/WP-01a/check_numbers.py`, `check_numbers_A.py`
and `check_numbers_B.py`, with outputs in the matching `.out` files. Reachability and cycle checks are in
`order_check.py`, `reach_A.py` and `cycle_check_B.py` in the same folder.

## Lead rulings applied

- **Homes of `UuTerm`, `FlipMargin`, `FlipBound` and `NotStated` (rows 40 and 47; same sentence in both, checked by
  script).**
  - `NotStated`, `FlipMargin` and `FlipBound` live in `fforest-core::units` (§8.4), built by BD-042.
  - `UuTerm` lives in `fforest-claim::uu` (§7.4) and is declared data-only, with its FMT-CLAIM-2 tags, by BD-044, the
    first bead that holds it (`Claim.uu`).
  - BD-048 keeps every check on all four, plus the FMT-REFCLASS-1 registry.
  - This follows bead order: BD-042 is upstream of BD-044, and BD-044 of BD-048.
- **Transform cap (row 55).** Decided once here, and B3D-WP-01b-06 reads "Same as B3D-WP-01a-55".
  - `Claim::new(draft, inputs, cap)` (BD-044) is the only constructor.
  - BD-050's `derive` is the one derive path. It mints a `TransformCap` per registered transform. Only
    `TransformCap::leaf` in fforest-ingest or fforest-ledger mints caps for leaves above `Assertion`, enforced by
    check-caps.
- **Cross-WP needs.** A need met by an interface bead, or by an edge to an earlier-or-same-milestone WP exit, is
  `answered`. These rows are the cycle or later-milestone cases, decided without a back edge:
  - **15**: S0 test driver in BD-041. BD-073 and BD-066 keep their S1 assertions.
  - **44**: hook. Two K0 traits in BD-043, implemented by BD-132 (an edge to BD-149 would cycle).
  - **49**: hook. Sealed input DTOs in BD-045, minted by WP-08 (BD-299 would cycle, and WP-08's exit is M1).
  - **51**: producer move. `DrawKey` and `BranchSpec` move to S0 (BD-499 would cycle, and its exit is M3).
  - **53**: producer move plus a hook DTO. `OccupancyTransition` and `ClearancePolicy` move to BD-047 (BD-389 would
    cycle, and its exit is M2).
  - **28, 35**: hooks for WP-03 dialects and the OPEN-MONEY-1 owner.
  - **30**: adds `BD-751 depends+ BD-059`. It is acyclic (`order_check.py`), and M1 is later than M0.
- **Bead changes outside the lane.** These are listed in each row's beads_changed and tabulated at the end, for
  routing. They include WP-01b beads (BD-048 to BD-058, BD-653).

## Cross-checks with other drafters

**DRAFT_WP-02.tsv:** still not present when the apply files were written. The WP-02 drafter's in-progress scratch
(`decider/WP-02/edits.py`) already shows three points to settle before both sets are applied:

1. **Refusal 244 collides.** WP-02 takes 244 for LedgerUnwritable (exit 5, B3D-WP-02a-03) and 245 for
   DeterminismScanViolation (B3D-WP-02b-13). WP-01b-07 takes 244 for EnsembleSpaceMismatch, which you accepted.
   - Both drafts edit the same two P2 texts: ADR-GUARD-02's live list "210–243," and the register line after 243.
     Whichever set is applied second will not find its `old` text.
   - Proposal: WP-02 renumbers to 245 and 246. Its live-list edit then rebases on "210–244," and ends at 246, and its
     register lines go after the 244 line.
2. **Replicate PhiloxKey.** These conflict for BD-073 (WP-02 owns that bead).
   - WP-02a-19 derives replicate keys as `derive_key("FFOREST-PHILOX-1/replicate")` over seed_root's §12 bytes plus
     u32le ReplicateId.
   - Row 16 fixes the §12.4 identity-tuple bytes, which already carry RealizationSpaceId and r. It routes BD-073 to
     derive replicate keys through BD-041's encoder.
   - One of the two must say which key a kernel draws from. If WP-02a-19 stands, drop the BD-073 row-16 route line,
     and §12.4 should state that the identity-tuple key and the replicate key are different layers.
3. **derive_key contexts agree.** WP-02a-02 uses `FMT-LEDGER-1/record`, `FMT-CERT-1`, `FMT-WITNESS-1` and
   `FMT-CERT-1/semantics|build|seed-plan`, which fit the rule below. Its SHA-256 uses (executable digest,
   `cargo_lock_sha256`) name no owner, so they do not conflict with row 06.

**derive_key contexts.** WP-01's two drafts use one rule, and each case follows a form the plan already uses:

| Digest kind | Context | Plan precedent | Rows |
|---|---|---|---|
| A §12.4 id whose definition names no format | the type name | `ScenarioIndexRef`, `ScenarioDrawId` (plan:2258–2259) | 18 (`PrincipalId`, `RegimeId`), 51 (`BranchRef`) |
| A whole format's digest, including an id that is one (ClaimId, CertRef) | the FMT id | "derive-key `FMT-SNAP-1` over", FMT-SURVEYLIK-1's "same-named domain" (plan:776) | 31, 41, 46, 57 |
| A sub-object inside a format | `<FMT id>/<role>` | FMT-CAS-1/leaf, FMT-SETTLE-1/roster | 50, 53; WP-01b 13, 19, 20, 26, 27 |
| A key derivation | the plan's own constant | FFOREST-PHILOX-1 (plan:2124) | 16 |

B3D-WP-02a-02, the shared derive_key gap, should adopt this rule or flag a difference, so that WP-01's goldens do not
freeze contexts that WP-02 names differently.

**SHA-256 owner.** Row 06 puts `fforest-core::sha256` in BD-030. xtask keeps its own standalone SHA-256 (BD-007, "No
forestry crate dependency"), and WP-01b row 18 uses that standalone SHA-256 for the API-listing digest.

These requests in other lanes are the same gaps as rows decided here. The lead should hold those drafts to these answers,
or flag a difference:

| Other request | Same gap | This draft's answer |
|---|---|---|
| B3D-WP-03-24 | Owner of `fforest-core::sha256` | Row 06: BD-030 builds it (FIPS 180-4 + 10⁴ vs shasum) |
| B3D-WP-03-03, B3D-WP-03-61 | Licence DTO home; LicenceSet join conflicts | Row 04: `data_contract`, re-exported by `authz`; equal-or-error join |
| B3D-WP-02a-25 | FMT-ANCHOR-1 codec owner | Row 10: codec BD-030; construction BD-064; 218 on malformed input |
| B3D-WP-02a-09 | DeterminismClass owner | Row 15: BD-041; BD-066 imports it |
| B3D-WP-02a-19 | Replicate PhiloxKey derivation | Row 16 fixes the identity-tuple bytes and seed/tile split |
| B3D-WP-02a-02 | derive_key contexts | Rows 18, 31, 41, 57: `PrincipalId`, `RegimeId`, `FMT-MONEYBASIS-1`, `FMT-CONVCARD-1`, `FMT-ASSESS-1` |
| B3D-WP-00-07 | BD-006/BD-040 row-field split | Row 13: BD-006 seeds code/name/exit/owner/retired; BD-040 the rest for Part II |
| B3D-WP-03-22 | fix_cmd for verbs not yet in verbs.toml | Row 14: render null with the prose hint |

## Process note

One sub-drafter ran a read-only `git rev-parse` in the local franken_accounting checkout, which breaks the no-git rule.
Nothing was changed. It found that checkout at fb8096e1, not the pinned b91345bc, so row 30 cites FA table contents only
as a cross-check. The pinned copies must be taken at b91345bc.

## Open points inside decided rows (for the lead)

- **04**: the refusal code for a surfaced `LicenceJoinError::ConflictingObligation` belongs to the §33 owner (P5B).
- **05**: now decided by the lead's ruling (explain requires prefix; a 22-prefix table, with CAMP added and SLOT
  dropped; `CardId` as a String row with no prefix). Its edits are the prefix list (primary) and three companions: the
  IdRow comment, the String table row and P4 §29.8's decoded-id fallback. Rows 41 and WP-01b-04 now key cards by
  `CardId`.
- **06**: the README interface row for BD-030 may add `fforest-core::sha256`.
- **26**: WP-05 stand-metrics code applies π/4. No bead names k_BA, so this needs routing.
- **34**: no bead runs BET-UNIT-1 (M2).
- **35**: no bead closes OPEN-MONEY-1.
- **45**: there is no mix-rule registry at M0 (103 until §9 registers one), and the WP-03 GridSpec producer is unnamed.
- **49**: no bead mints `VerifiedHumanAct` from the HumanAct signature check.
- **53**: a posterior that overflows `Ratio` refuses 122 (LEAD CHECK).
- **55**: the WP-03 §33 source adapter and the WP-08 prior registry (BD-270, BD-277) have no named beads.
- **61**: the other 3xx rows have no CamelCase names (BD-391).

## Counts by scope

| Scope | Rows |
|---|---|
| answered | 2 |
| bead-only | 28 |
| plan+beads | 27 |
| undecided | 0 |
| total | 57 |

## plan+beads items, ranked by beads unblocked

| Rank | Request | Part | Unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-01a-55 | P2.md | 6 | `Claim::new(draft, inputs, cap)` in BD-044 is the only constructor, and BD-050's `derive` is the one derive path that calls it for every derived claim |
| 2 | B3D-WP-01a-49 | P2.md | 5 | Hook. BD-045 defines two K0 input DTOs with private fields: - `CalibrationEvidence { record: CalibRecordId, kind: CalibEvidenceKind /* ProspectiveReceipt \| QuietMonitor \| Crossing \| WithinToleranceCert \| … |
| 3 | B3D-WP-01a-05 | P2.md | 4 | Lead ruling. (1) Rule: FMT-IDS-1's "prefix and explain: both or neither" becomes "explain requires prefix" |
| 4 | B3D-WP-01a-24 | P2.md | 4 | (1) M0 [[unit]] rows: the UA-FA-1 units (short ton, tonne, MBF, m³, cord, CCF, acre, ha, tCO2e); the units ADR-UNIT-02/03 name (m, ft, in, kg, lb, actual BF, tC); the SI-coherent unit of each dimension used (kg, m, … |
| 5 | B3D-WP-01a-04 | P2.md | 3 | Home: the §33.4 licence DTOs and `Untrusted<T>` live in `fforest_core::data_contract` (§33.4's persisted S0 types; §28.12's "shared data DTOs in core"), and `authz` re-exports `LicenceSet` and `Untrusted` |
| 6 | B3D-WP-01a-28 | P2.md | 3 | [[rule_edition]].sha256 becomes optional. Present, it is the digest of the mirrored rule table and marks the table pinned |
| 7 | B3D-WP-01a-41 | P2.md | 3 | ConversionCard bytes are §10.6 P-8 JSON v1 (plan:1580–1587) under the new id FMT-CONVCARD-1 |
| 8 | B3D-WP-01a-44 | P2.md | 3 | Hook. BD-043 defines two K0 traits in fforest-claim. `SupportAtoms { fn atoms(&self, landbase: LandbaseId, unit: &SpatialSupport, at: &TemporalSupport) -> Known<Vec<(CellId, u16, u32)>> }` returns (cell, atom idx, … |
| 9 | B3D-WP-01a-07 | P2.md | 2 | Restate §8.5's bound as the exact derivation: an i64 span is at most 2⁶⁴ − 1 µs, and the largest multiplier is Act/360's L/(360 × 86,400,000,000) = 4,453 |
| 10 | B3D-WP-01a-08 | P2.md | 2 | `DayCount::ActAct` = Act/Act ISDA: the span splits at each 1 January, and each civil-year piece counts actual days over 365 or 366 [U] |
| 11 | B3D-WP-01a-10 | P2.md | 2 | (1) Answered: the codec and the `Anchor` type are BD-030's (plan:2167, plan:2099), and S1 BD-064 constructs rows from committed heads (plan:2170, BD-064 done_when plan:12591) |
| 12 | B3D-WP-01a-12 | P2.md | 2 | Zone rules are TZif v2+ (RFC 8536) bytes per zone, compiled by the pinned tzdata release's own `zic` |
| 13 | B3D-WP-01a-13 | P2.md | 2 | (1) Retired 227 keeps App. I's exit 6 (every retired row carries its replacement's exit: 227→258 exit 6, like 713→258 and 126→101), is never emitted, and joins §11.4's exit-6 list |
| 14 | B3D-WP-01a-18 | P2.md | 2 | Contexts are the type names verbatim. The plan already implies `ScenarioIndexRef` and `ScenarioDrawId` ("derive-key `X` over …", plan:2258–2259, the same grammar as "derive-key `FMT-SNAP-1` over") |
| 15 | B3D-WP-01a-51 | P3C.md | 2 | Producer move. `DrawKey` and `BranchSpec { world, at, intervention, draw }` move unchanged from §22.6 (fforest-carbon, M3) to S0 `fforest-core::ids`, where BD-030 builds them as data types |
| 16 | B3D-WP-01a-53 | P3C.md | 2 | Producer move plus one hook DTO. `OccupancyTransition` and `ClearancePolicy` move unchanged from §21.6 (fforest-hazard, M2) to K0 `fforest-claim::absence`, where BD-047 builds them; §21.6 imports them |
| 17 | B3D-WP-01a-57 | P2.md | 2 | ClaimAssessment bytes are §10.6 P-8 JSON v1 (plan:1580–1587) under the new id FMT-ASSESS-1 |
| 18 | B3D-WP-01a-60 | P2.md | 2 | Phases are fixed to the civil year: Monthly; Bimonthly Jan–Feb, Mar–Apr, May–Jun, Jul–Aug, Sep–Oct, Nov–Dec; Quarterly Jan–Mar, Apr–Jun, Jul–Sep, Oct–Dec; Annual Jan–Dec |
| 19 | B3D-WP-01a-16 | P2.md | 1 | The ADR-DET-02 identity tuple is fixed binary, in this order: 32-byte `RealizationSpaceId`; r as u32le (`RealizationIdx`, the same value as runtime's `ReplicateId.0`); process family, member and entity, each as a … |
| 20 | B3D-WP-01a-17 | P5A.md | 1 | `Kernel::run` returns `Result<Self::Out, KernelStop>` with `pub enum KernelStop { Refused(Refusal), Cancelled { at_step: u64 }, BudgetExhausted { at_step: u64 } }` in `fforest-core::kernelctl` |
| 21 | B3D-WP-01a-19 | P2.md | 1 | All three modes take `anchor: &Anchor`: `as_published(source, vintage, anchor)` |
| 22 | B3D-WP-01a-20 | PH_appendixH_lead.md | 1 | `xtask check-claims` scans every pub fn and pub method (pub traits included) of the crates and modules that registries/layers.toml assigns to S0 or K0–K4, resolved by check-layers' longest-prefix rule |
| 23 | B3D-WP-01a-26 | PD_appendixD_lead.md | 1 | k_BA is not a units.toml row. units.toml holds the exact in² → ft² ratio 1/144 (from 1 ft = 12 in) |
| 24 | B3D-WP-01a-31 | P2.md | 1 | Allocate FMT-MONEYBASIS-1. The canonical MoneyBasis is its §10.6 P-8 JSON (BD-058), and MoneyBasisId = BLAKE3 derive_key("FMT-MONEYBASIS-1") over those bytes |
| 25 | B3D-WP-01a-35 | P2.md | 1 | Add `rate_type: FxRateTypeId` to FxClaim. FxRateTypeId is a String key that the OPEN-MONEY-1 owner (§20/§33) registers with its FX series; none is registered at M0, so BD-039 tests a fixture key |
| 26 | B3D-WP-01a-61 | P2.md | 1 | (1) `pub struct Arg(pub String)` is one argv token, checked against the verb's `[[verb.arg]]`, so argv renders as a string array as in §29.6 |
| 27 | B3D-WP-01a-OBS1 | P2.md | 1 | The Staleness `Cadence` map uses each cadence's longest period (Monthly 31, Quarterly 92, Annual 366) |

## Overrides of the lane recommendation

- **B3D-WP-01a-03** (lane: (a)). Lane recommended moving HazardShift to BD-700 (WP-01b). That contradicts plan:991, which names BD-030, while Ratio's builder is unstated. Option (c), moving Ratio's type into BD-030, follows the plan and touches no other lane.
- **B3D-WP-01a-14** (lane: (a)). Lane made 241 retryable. Plan:2297–2298 requires an authorized recovery operator to reconcile first, so an agent retry cannot succeed; set false. Lane's docs form `robot-docs refusals#…` replaced by the §29.6 form `robot-docs#…` (plan:9682).
- **B3D-WP-01a-20** (lane: (a)). Kept the lane's scope and allowlist, but allocated no new refusal code: exit 8 with a finding list matches the xtask precedents (plan:463, 12364) and needs no App. I edit.
- **B3D-WP-01a-24** (lane: (b)). The lane recommended adding `source` to [[constant]] and `lumber` to [[unit]]. Both duplicate what the plan already pins (plan:1011-1012, 12547), so the only plan edit is the BasisTag spelling from the lane's point (2).
- **B3D-WP-01a-25** (lane: (c)). The lane recommended a unit-agnostic Qty, with the caller supplying the unit at each boundary. The typed value would then carry no unit, so values from different units could add silently, which weakens INV-UNIT-2.
- **B3D-WP-01a-26** (lane: (a)). The lane recommended a symbolic `pi/576` factor form in FMT-UNITS-1. That changes a format every units.toml reader parses and breaks its exact-factor validation; moving π into the formula keeps the registry exact with one appendix edit.
- **B3D-WP-01a-27** (lane: (a), adding (b) before the M4 FA postings). Dropped the lane's 'add a rounding-site registry before M4': no M0 requirement needs it, and a registry for FA postings is the M4 owner's decision.
- **B3D-WP-01a-28** (lane: (c)). Took the lane's (c), with (b) as the format change, and left the merch-spec string grammar to OPEN-UNIT-1. The plan defines no ExactQty text form, so pinning one now would mean inventing it.
- **B3D-WP-01a-32** (lane: (a)). Refined the lane's rule so residual units go only to legs whose remainder shares the residual's sign; the unrestricted rule can move a leg more than one unit away from its value.
- **B3D-WP-01a-33** (lane: (a)). For (1), row 28's optional sha256 replaces the lane's new `table` field, so one field carries both facts. For (4), the entries go in docs/delivery/, the plan's location for OPEN entries, not docs/adr/.
- **B3D-WP-01a-35** (lane: (a), confirmed by the §20/§33 owner with OPEN-MONEY-1). The lane proposed a closed enum (Spot, Average, Closing) for the §20/§33 owner to confirm. A registered key freezes the same bytes at the WP-01 exit without inventing that taxonomy before OPEN-MONEY-1 closes.
- **B3D-WP-01a-40** (lane: (a), with DistSpec construction checking only finiteness, Bernoulli 0 <= p <= 1,). Lead ruling: one home each for UuTerm, FlipMargin, FlipBound and NotStated, stated word for word in rows 40 and 47 (the lane put NotStated in BD-042 here and in BD-044 in row 47). Shape parameters must be > 0, where the lane allowed ≥ 0 for every parameter, because a zero shape defines no distribution; scale parameters keep zero.
- **B3D-WP-01a-41** (lane: (b) if cards are content-addressed by CardRef (Digest32, §12.4); otherwise (a)). This is the lane's own conditional pick (content-addressed, so FMT id). The id is named FMT-CONVCARD-1, not the lane's FMT-CARD-1, because `CardId` also names DecisionCard and MillProcessCard ids (plan:5174, 7670).
- **B3D-WP-01a-45** (lane: (c) for M0 with (a) as the M1 target before GATE-SUP-01). The lane recommended failing closed on every Grid coarse support at M0. That leaves BD-043's done_when clause "a grid with side ≥ max(2,000 m, radius_m)" untestable, so the side comes from a caller-supplied GridSpec instead. INV-SUP-3 construction breaches use 120 rather than the lane's 102, because G-LB owns fuzz-floor violations (plan:1293).
- **B3D-WP-01a-46** (lane: (a)). No new Part II code for constructor violations, where the lane proposed one: 218 (bytes) and 110 (arguments, plan:1956) already cover them, so App. I needs no new row.
- **B3D-WP-01a-47** (lane: (a)). NotStated, FlipMargin and FlipBound are built by BD-042, not BD-044 as the lane proposed, so that rows 40 and 47 give one home each (lead ruling).
- **B3D-WP-01a-48** (lane: (b) if E021 is available, else (a)). E021 gives meanings but no conditions or precedence, so the lane's fallback applies. I added NotApplicable second (the lane's order omitted it) and tied Known to Verified colour or A3 rather than the lane's list of representations.
- **B3D-WP-01a-49** (lane: (a)). The lane's sealed-trait wording is made concrete. Rust cannot seal a constructor to one downstream crate, so the restriction is a check-caps path rule (BD-013).
- **B3D-WP-01a-50** (lane: (a)). The dataset context moved from the lane's `FMT-CLAIM-2/color-dataset` to `FMT-ASSESS-1/color-dataset`, because Color is persisted only in ClaimAssessment.
- **B3D-WP-01a-52** (lane: (a)). A Real Counterfactual above Elicited refuses 104, not the lane's 113, because it is an identification failure (INV-CLAIM-4; the missing potential outcome cannot be observed, plan:757), while 113 is family or edition mixing (plan:833). Renderer inputs are narrowed from the lane's "any family" to World or Contract, matching the Renderer signature (plan:6471–6473).
- **B3D-WP-01a-53** (lane: (a)). The lane proposed parallel K0 DTOs that §21.6 would wrap. Moving the two existing §21.6 structs instead avoids two definitions of one policy (lead ruling: a producer move or a hook, keeping the layering).
- **B3D-WP-01a-56** (lane: (a)). The lane named "§32 code registry rows", but the plan has no such registry, so the table is caller-supplied and the refusal codes follow row 46.
- **B3D-WP-01a-60** (lane: (a)). Lane proposed inclusive Custom pairs and refusing 02-29 boundaries. With inclusive pairs, a period ending 02-28 leaves 02-29 in no period in leap years. Half-open pairs tile both 365- and 366-day years (check_numbers.py).
- **B3D-WP-01a-61** (lane: (a)). Lane proposed the reverse placeholder meanings (`<name>` caller-supplied, `{name}` runtime-filled), an enum Arg, and `why` as a guard id. The plan's own templates and §29.6 example fix the opposite placeholder meanings, a string argv and a registry-row why.

## Not decided (left for the lead)

None.

## Beads outside this lane that decisions change (for routing)

| Bead | Requests |
|---|---|
| BD-006 | B3D-WP-01a-13, B3D-WP-01a-43 |
| BD-013 | B3D-WP-01a-49, B3D-WP-01a-55 |
| BD-018 | B3D-WP-01a-61 |
| BD-048 | B3D-WP-01a-40, B3D-WP-01a-47 |
| BD-049 | B3D-WP-01a-05, B3D-WP-01a-41, B3D-WP-01a-55 |
| BD-050 | B3D-WP-01a-41, B3D-WP-01a-42, B3D-WP-01a-48, B3D-WP-01a-49, B3D-WP-01a-50, B3D-WP-01a-52, B3D-WP-01a-55, B3D-WP-01a-57 |
| BD-051 | B3D-WP-01a-48, B3D-WP-01a-56 |
| BD-053 | B3D-WP-01a-07, B3D-WP-01a-12, B3D-WP-01a-60 |
| BD-054 | B3D-WP-01a-32 |
| BD-056 | B3D-WP-01a-44, B3D-WP-01a-45 |
| BD-057 | B3D-WP-01a-52 |
| BD-058 | B3D-WP-01a-09, B3D-WP-01a-18 |
| BD-061 | B3D-WP-01a-47 |
| BD-064 | B3D-WP-01a-10 |
| BD-066 | B3D-WP-01a-15 |
| BD-073 | B3D-WP-01a-15, B3D-WP-01a-16, B3D-WP-01a-17 |
| BD-090 | B3D-WP-01a-04 |
| BD-097 | B3D-WP-01a-24, B3D-WP-01a-28 |
| BD-132 | B3D-WP-01a-44 |
| BD-270 | B3D-WP-01a-55 |
| BD-274 | B3D-WP-01a-49, B3D-WP-01a-OBS1 |
| BD-277 | B3D-WP-01a-55 |
| BD-283 | B3D-WP-01a-49 |
| BD-286 | B3D-WP-01a-49 |
| BD-300 | B3D-WP-01a-61 |
| BD-367 | B3D-WP-01a-53, B3D-WP-01a-54 |
| BD-391 | B3D-WP-01a-61 |
| BD-479 | B3D-WP-01a-51 |
| BD-653 | B3D-WP-01a-08, B3D-WP-01a-22 |
| BD-751 | B3D-WP-01a-30 |
| BD-811 | B3D-WP-01a-05 |

## Dependency edges added

- `BD-751 depends+ BD-059` (B3D-WP-01a-30)
