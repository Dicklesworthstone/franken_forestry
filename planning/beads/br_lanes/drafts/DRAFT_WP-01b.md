# DRAFT WP-01b: B3 decisions

Lane WP-01b covers BD-048 to BD-059, BD-653, BD-654, BD-700, BD-733, BD-734 and BD-813. It is drafted with WP-01a at the
lead's request, so all of WP-01 is decided as one set. Inputs: `B3_DECISIONS_WP-01b.tsv` (27 requests), `B3_WP-01b.md`,
the WP-01 context pack, `plan_final.md` and `plan_parts/`. `DRAFT_WP-01b.tsv` has 27 rows. `DRAFT_WP-01a.md` holds the
shared material: the plan-observation checks, the derive_key rule, the SHA-256 owner and the cross-lane table.

## Applying the rows

- Each plan+beads row (01, 07, 12, 21) has one contiguous edit whose `plan_old` occurs exactly once (`verify_rows.py`).
- Row 07 also carries two companion edits in P2.md, given as exact old → new in its decision text:
  - ADR-GUARD-02's live list, 210–243 → 210–244;
  - the refusal-register line for 244, added after 243.
- No edit overlaps another, counting both WP-01 drafts and every companion edit (42 edits in `EDITS_WP-01.tsv`,
  checked by `verify_apply.py`).
- Row 06 reads "Same as B3D-WP-01a-55". It keeps that row's scope (plan+beads) and carries no plan fields, so apply the
  edit once, from DRAFT_WP-01a.
- done_when changes go through `lead_patches.tsv`, because §42's table is generated from `beads.tsv`.

## Lead rulings applied

- **Transform cap (row 06).** "Same as B3D-WP-01a-55", decided there once. BD-050's `derive` mints a `TransformCap`
  per registered transform. `Claim::new` (BD-044) is the only constructor.
- **Homes of UuTerm, FlipMargin, FlipBound and NotStated.**
  - BD-048 consumes them from their homes: BD-042 builds `fforest-core::units` NotStated, FlipMargin and FlipBound.
    BD-044 declares `fforest-claim::uu` UuTerm data-only. This is the same sentence as WP-01a rows 40 and 47.
  - Row 01 keys the UU floor by the `MeasurandFamily` tag, which BD-044 declares and BD-048 reaches.
- **Cycle cases.** Each of these is decided without an edge back across BD-059. Each claimed path was checked against
  `beads.tsv`:
  - **08** (hook): BD-051 defines `AoaSource` and `AoaVerdict`, and fails closed with 212 when no source is given.
    BD-274 (WP-08) implements it; BD-274 already reaches BD-051.
  - **11** (producer move of the composed struct): BD-052 builds `EpistemicFold`, which is every §11.4 Epistemic field
    except `provenance`. BD-303 (WP-09) composes `Epistemic` = fold + `DataLaneProvenance`; BD-303 already reaches
    BD-052 through BD-059, and BD-090 through BD-119.
    - Moving DataLaneProvenance into WP-01 is rejected: it would pull P4 and P5B types into S0.
  - **12** (hook): BD-052's fold takes four typed WP-01 inputs: ceiling, ceiling verdict, calibration-certificate scope
    and sealer state. Each `None` folds to its most restrictive value. BD-315, BD-083 and the WP-08 FMT-CALCERT-1
    producer map their results onto these inputs.
  - **14** (hook): the GATE-TIME-01 oracles are pinned capture data with FMT-ORACLE-1 records.
    - The civil-calendar arm uses `sqlite3`, which is already an FF-ORA tool.
    - The day-boundary arm uses `zdump` from the pinned tzcode, admitted by WP-01a row 12's FF-ORA edit.
    - BD-053 verifies the digests through `xtask gate record` (BD-007), so no BD-271 testpit edge is needed.
  - **04** (hook, same pattern): BD-049's `CardBook` trait stands in for the M2 card corpus.

## Consistency with WP-01a

- **Row 04's codes follow WP-01a row 21's rule.** The code names what is missing: 105 when a basis claim (SG or
  moisture) is needed, 109 when a registered conversion is needed, and 106 when only the log-rule edition differs.
- **Row 04's ascending, finite knots** are WP-01a row 41's card rules.
- **Row 04's `CardBook`** keys cards by `CardId`, the §12.4 String registry key with no prefix, under the lead's
  ruling on WP-01a row 05.
- **Row 14** agrees with WP-01a row 12 (TZif data and the `zic`/`zdump` FF-ORA admission).
- **Row 18 hashes the API listing with xtask's standalone SHA-256 (BD-007).** It does not use `fforest-core::sha256`,
  because xtask takes no forestry crate dependency. The two implementations agree on the FIPS 180-4 vectors.
- **Row 19 uses `Rounding` and `RoundingRule` from BD-033**, as WP-01a row 22 decides.
- **Row 24's FootprintRef and FootprintGranularity** go to BD-030. They have no CLI prefix, so they do not depend on
  WP-01a row 05.
- **Rows 13, 19, 20, 26 and 27 use the `<FMT id>/<role>` derive_key form** of the WP-01 rule (DRAFT_WP-01a.md).
- **Row 07 allocates FFOREST-REF-244 EnsembleSpaceMismatch** (exit 3, §7.5). No other draft may reuse 244. The WP-02
  drafter's in-progress scratch also takes 244 (LedgerUnwritable) and 245, and edits the same two P2 texts. See
  DRAFT_WP-01a.md, "Cross-checks with other drafters".
  - BD-040's Part II range becomes 210–244. Under WP-01a row 13's split, BD-006 seeds 244 and BD-040 writes its
    fields.

## Number checks

`check_numbers_C.py` recomputes every number in these rows, with results in `check_numbers_C.out`, under
`$BUILD_SSD/tmp/brconv/decider/WP-01a/`:
- the calendar span: 1900-01-01 to 2200-12-31 is 109,938 days;
- the lag grid: 389 lags, 9,336 records and 28,008 probes, with the FIA month equal to 2,629,746 s exactly;
- the discount KATs;
- the ValueBridge KA;
- the closed-band edges;
- the outward image of a piecewise-linear card;
- the UU floor KATs.

## Counts by scope

| Scope | Rows |
|---|---|
| answered | 1 |
| bead-only | 21 |
| plan+beads | 5 |
| undecided | 0 |
| total | 27 |

Duplicates (counted under their scope above): B3D-WP-01b-06 (Same as B3D-WP-01a-55).

## plan+beads items, ranked by beads unblocked

| Rank | Request | Part | Unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-01b-12 | P2.md | 3 | A hook in WP-01. BD-052's fold takes four typed inputs defined in WP-01: - `active_ceiling: CeilingId` (required: the committed milestone); - `ceiling_allows: Option<bool>`; - `within_tolerance: Option<CalCertScope>` … |
| 2 | B3D-WP-01b-01 | P2.md | 2 | The floor lives in `registries/refclass.toml` (FMT-REFCLASS-1), not in a new file |
| 3 | B3D-WP-01b-07 | P2.md | 1 | New code FFOREST-REF-244 EnsembleSpaceMismatch (exit 3, §7.5) |
| 4 | B3D-WP-01b-21 | P3B.md | 1 | Use `costs_and_risk` everywhere. Edit §26.4's `ValueBridge.capture_costs.implementation` to `ValueBridge.costs_and_risk.implementation` |

## Overrides of the lane recommendation

- **B3D-WP-01b-01** (lane: (b) with a fail-closed default: a family with no floor row refuses CatchAll with). Lane (b), a separate registries/uu_floor.toml, is overridden: App. H names refclass.toml as the floor's store. Lane's "no row refuses 490" is also overridden: the plan states a 0.05 default.
- **B3D-WP-01b-02** (lane: (a)). Lane (a) is overridden: it would weaken the fail-closed default that plan:866 states.
- **B3D-WP-01b-04** (lane: (a), decided together with B3D-WP-01a-41 (ConversionCard canonical form and mono). Lane (a) is overridden on two points. The output family is the input's, not "card.to family", because card.to is a measurand and not a family. Registration is a CardBook hook, not registries/cards.toml, because no M0 card registry is named.
- **B3D-WP-01b-10** (lane: (a)). Lane (a)'s "every render under --require disclosure plus the §29 disclosure verbs" is overridden: neither the flag nor those verbs exists in the plan.
- **B3D-WP-01b-12** (lane: (a)). Lane (a)'s empty-data "weakest_color Red" is overridden: Red does not exist. weakest_color is None.
- **B3D-WP-01b-15** (lane: (a)). Lane (a), 10^4 uniform records with seeds 0..=9, is overridden by the exhaustive deterministic grid.
- **B3D-WP-01b-19** (lane: (b) for the numbers, with (a) as the starting proposal). Lane (a)'s 1+r ≤ 0 → 111 is overridden by 210 (111 means money beyond FA's scale), and its 128-bit start by 64-bit. Lane (a) also put work_limit in registries/units.toml; here it belongs to the method edition.
- **B3D-WP-01b-20** (lane: (b), with (a) as the starting proposal). Lane (a) is overridden on three points: a registries/robust.toml joint-domain registry, interval-certificate proof bytes, and 490 on verification failure. The domain comes from enclosures, the proof is recomputed exactly, and a failure refuses 218.
- **B3D-WP-01b-22** (lane: (a) for the identity; the code is the lead's). Lane (a)'s 115 for identity violations is overridden by 101, since 115 means a basis mismatch. Lane (a)'s owner_allocation ≤ total_surplus rule is dropped.
- **B3D-WP-01b-26** (lane: (a)). Lane (a) is overridden on two codes: a wrong kind gets 319/325 instead of 308, and a missing WithinTolerance gets 213 instead of 114.

## Not decided (left for the lead)

None.

## Beads outside this lane that decisions change (for routing)

| Bead | Requests |
|---|---|
| BD-006 | B3D-WP-01b-07 |
| BD-030 | B3D-WP-01b-24 |
| BD-040 | B3D-WP-01b-07 |
| BD-083 | B3D-WP-01b-12 |
| BD-274 | B3D-WP-01b-08 |
| BD-303 | B3D-WP-01b-11 |
| BD-315 | B3D-WP-01b-12 |

## Dependency edges added

None.
