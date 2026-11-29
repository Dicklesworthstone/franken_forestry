# DRAFT WP-06H: decisions for the WP-06 apply-pass flags

Lane WP-06H, drafted 2026-11-29. 27 draft rows, 9 plan edits in 3 parts, 2 done_when patches, 47 route rows.

- Requests filed: B3D-WP-06a-100 to -117 (18 rows) appended to `B3_DECISIONS_WP-06a.tsv`, and B3D-WP-06b-100 to -108 (9 rows) appended to `B3_DECISIONS_WP-06b.tsv`. No existing row was rewritten.
- `b3_decisions.py` has no check mode. It reports bad_rows=12, all in `B3_DECISIONS_WP-03.tsv` (B3D-WP-03-76 to -89, kinds outside the vocabulary); the 27 new rows parse and are open.
- Citations are `plan_now:N` from the plan assembled at drafting time (`$BUILD_SSD/tmp/brconv/decider/WP-06H/plan_now.md`).
- Dry run: `apply_b3_batch: batch=WP-06H edits=9 parts=3 patches=2 register+=27 mode=dry`, exit 0.

## Counts by scope

| Scope | Rows |
|---|---|
| answered | 0 |
| bead-only | 23 |
| plan+beads | 4 |

Flags already answered by the register get no request; they are listed in the flag table.

## plan+beads items, ranked by beads unblocked

| Rank | Request | Part | Beads unblocked |
|---|---|---|---|
| 1 | B3D-WP-06b-102 ClaimTypes for six WP-06 gates | P3B (6 register lines) | 7: BD-007, BD-216, BD-218, BD-219, BD-223, BD-224, BD-225 |
| 2 | B3D-WP-06a-114 check-caps enforces FF-NX-00's confined_to | P5A (§30.9 516 cell) | 3: BD-210, BD-013, BD-208 |
| 3 | B3D-WP-06b-104 one commitment context per field | P4 (§28.16) | 3: BD-222, BD-216, BD-219 |
| 4 | B3D-WP-06a-102 RouteEntry on ExactQty | P3B (§17.9) | 2: BD-193, BD-197 |

## Flag -> decision

| Report | Flag | Decision |
|---|---|---|
| 06a | BD-191: prepaid retained-interest fixture in LumpSumStanding x Executed vs §17.3's pay-as-cut dating | B3D-WP-06a-100 |
| 06a | BD-191: no builder named for QtyBand after its move to market | B3D-WP-06a-101 |
| 06a | BD-193: RouteEntry.distance and radius still bare Qty | B3D-WP-06a-102 |
| 06a | BD-194: DegradeRuleRef digest taken with its own id omitted | B3D-WP-06a-103 |
| 06a | BD-196: 214 guard tested only at ProductSpec level | B3D-WP-06a-104 |
| 06a | BD-196: unknown product or origin exit 3 has no code | B3D-WP-06a-105 |
| 06a | BD-197: 165 not on the woodflow check row | B3D-WP-06a-106 |
| 06a | BD-197: unknown-node exit 3 has no code | B3D-WP-06a-105 |
| 06a | BD-201/BD-198: 178 requires_input routed to BD-201, raised by BD-198 | B3D-WP-06a-107 |
| 06a | BD-203: CashflowLine has no line id | B3D-WP-06a-108 |
| 06a | BD-203: year1_cash_yield read as first-year cash / V0 | B3D-WP-06a-109 |
| 06a | BD-207: bytes under StemInput.id | B3D-WP-06a-110 |
| 06a | BD-207: f32 tpa to Ratio | B3D-WP-06a-111 |
| 06a | BD-207: PackedDamage needs a damage card | B3D-WP-06a-112 |
| 06a | BD-207: 218 on the buck row | answered by B3D-WP-05a-10 and B3D-WP-05a-104 |
| 06a | BD-209: may widening change the 38-cell count | B3D-WP-06a-113 |
| 06a | BD-210: which unlock check reads FF-NX-00's 'Confined to' | B3D-WP-06a-114 |
| 06a | BD-210: 06a-26's 'woodflow and value rows' include BD-190's edge rows | B3D-WP-06a-115 |
| 06a | BD-212: road appraise names no candidate record | B3D-WP-06a-116 |
| 06a | BD-212: who persists a DisputeLedger from read-only reconcile | B3D-WP-06a-117 |
| 06a | BD-212: 165 moved from exit 3 to exit 8 | answered by plan App. I (165 is exit 8, plan_now:15584) |
| 06a | Applied beyond the batches: 05a-104 on BD-207, 11a-82 on BD-210, late 11a-50 on BD-222 | answered by B3D-WP-05a-104, B3D-WP-11a-82 and B3D-WP-11a-50 (confirmations; no change) |
| 06a/06b | DRAFT_WP-06 carry: 04-17's SHA-256 wording vs 00-15's output= token | answered by B3D-WP-06b-01 for WP-06 beads (output= on the copy; path and SHA-256 may follow as text) |
| 06a | Register context rows (15a-59, 13-44, 11a-03, 11a-45) | no action (context only, as the report says) |
| 06b | 1. BD-217 no-pass close reason (gate= would refuse 240) | B3D-WP-06b-100 |
| 06b | 2. BD-215 conflicts with 06a-01 and 06a-02 | B3D-WP-06b-101 (and B3D-WP-06a-103) |
| 06b | 3. ClaimTypes GATE-WOOD-03, -04, GATE-DEC-01, -03 | B3D-WP-06b-102 (also GATE-WOOD-05 and GATE-DEC-02) |
| 06b | 4. 105 reused in BD-213 | answered by B3D-WP-06b-03 (it picks 105 BasisMismatch for lane mixing) |
| 06b | 4. 218 used for trigger keys in BD-222 | B3D-WP-06b-103 |
| 06b | 5. BD-222 commitment context | B3D-WP-06b-104 (also BD-216's holdout commitment) |
| 06b | 6. BD-222 OutletLost.max_haul_mi | B3D-WP-06b-105 |
| 06b | 7. BD-227 material_band | B3D-WP-06b-106 |
| 06b | 8. BD-886 outcome mapping | B3D-WP-06b-107 |
| 06b | 9. BD-221 engine API | B3D-WP-06b-108 |
| 06b | 10. BD-220 m2 label and br_idmap M2 | answered by B3D-WP-07a-49 (BD-220 is M1; br_idmap now says M1; lead relabels br m2 -> m1) |
| 06b | 11. BD-220 e2e drives the library | answered by B3D-WP-07a-83 (verb rows moved to BD-221) |
| 06b | 12. DRAFT_WP-06 flag (04-17 vs 00-15) | answered by B3D-WP-06b-01 (see above) |

## Overrides and amendments

- **B3D-WP-06b-102:** GATE-DEC-01 is KnownAnswer, not the lane's RobustValue. It scores held-out Sim cases against exact answers and has no baseline slate, misspecification family or alpha, which RobustValue needs (the B3D-WP-12-50 OPEX-01 reasoning). Putting the claims on the register lines also moves BD-216, BD-218, BD-219, BD-223, BD-224 and BD-225 from inserting full rows to appending run slots, because BD-007 now seeds the rows (B3D-LEAD-09 (4)).
- **B3D-WP-06a-110:** StemInput.id is the content digest of the record (id absent), not the lane's stem key (stand, rec_id, r, j). A stem key cannot be computed for `--stems` fixtures.
- **B3D-WP-06a-114:** the confinement check is check-caps (516), not the lane's check-allowlist.
- **B3D-WP-06b-103:** amends B3D-WP-06b-16 (3). An unregistered trigger source is 142, not 218; a duplicate id stays 218.
- **B3D-WP-06b-100:** amends B3D-WP-06b-10 for BD-217 only (output= on a decision entry, not gate=).
- **B3D-WP-06a-100:** amends B3D-WP-06a-20's cell for the prepaid retained-interest case.
- **B3D-WP-06a-106:** extends B3D-WP-06a-05: the check row gains 165 beside 162.
- **B3D-WP-06a-107:** re-routes B3D-WP-06a-29's 178 item from BD-201 to BD-198.
- **B3D-WP-06a-108:** amends B3D-WP-06a-17's sort key only.
- **B3D-WP-06b-107:** the lane's mapping, except that a host mismatch re-times instead of recording BlockedByData.
- Other drafts: every overlapping row in `drafts/DRAFT_*.tsv` (LEAD-21i, WP-11aL/bL, WP-12-52, WP-15b-08, WP-16, WP-17-13, LEAD-16) is already in the register, and none conflicts with these rows.

## Undecided

None. Two follow-ups are left for later requests, by design: decoding PackedDamage into defect stations at M2 (B3D-WP-06a-112), and the first bead that persists a ReconciliationRecord (B3D-WP-06a-117).

## Owner action

No new owner-scope item. None of these rows sets money, legal terms, partner data or owner values. The owner and lead items the WP-06b report lists (06b-02, 06b-03, 06b-05, 06b-06, 06b-11, 06b-12, 06b-13, 06b-14, 06b-15, 06b-16 (4), 05a-35, 05b-22, 03-30) already have register entries and stay as filed.

## Lead actions (no request)

- BD-220: relabel the br label m2 -> m1 (B3D-WP-07a-49). br_idmap.tsv already says M1.
- README interface rows: none proposed. No row adds a cross-WP edge.
- Recommend adding the 64-bin margin check to `planning/repro/r4_p3b_checks.py`: assert 38 unresolved cells and a certified margin above the outward-rounding widening. The scratch version is `$BUILD_SSD/tmp/brconv/decider/WP-06H/calc/margin.py` (minimum certified margin $0.1075/ac; 38 cells at a $0.01/ac widening and a +/-$0.005 bare shift).
- B3D-WP-04-17's 'path and its SHA-256 in its close reason' still binds the WP-04 beads (BD-131, BD-139, BD-146, BD-149) and BD-171. 06b-01 fixed it only for its own beads. The WP-04 follow-up lane should apply 06b-01's close form to them; it is outside WP-06.

## Requests

### B3D-WP-06a-100 (bead-only)

Flag: B3D-WP-06a-20 puts the prepaid retained-interest case in the LumpSumStanding x Executed fixture, but §17.3 dates a retained-interest disposal on a pay-as-cut RetainedInterestCut 'at cut or elected prepayment' and a lump-sum OutrightSale at closing. Which cell carries the case?

The prepaid retained-interest case moves to the PayAsCut x Executed fixture. There an elected prepayment under pay-as-cut's 'bond or advance schedule' emits one TaxDisposalEvent (a RetainedInterestCut whose DisposalDate::RetainedInterest has paid and elect_paid set) at the prepayment, and the later Cutting emits none for the prepaid quantity, so proceeds count once. LumpSumStanding x Executed becomes the ordinary closing/instalment-and-bond fixture, with its OutrightSale TaxDisposalEvent dated at closing. This amends B3D-WP-06a-20's cell for that one case. The fixtures stay 12, so BD-204's 12 contract instances are unchanged. BD-191 drops its dual reading; cash::prepaid_retained_interest_not_double_counted becomes the PayAsCut x Executed check.

Reason: §17.3 dates a pay-as-cut RetainedInterestCut 'at cut or elected prepayment' and a lump-sum OutrightSale at closing (plan_now:5082), DisposalDate::RetainedInterest carries the elected payment (plan_now:7851), and pay-as-cut's Executed cell is the 'bond or advance schedule' (plan_now:5048). A lump-sum standing sale is not a retained-interest disposal, so 06a-20's cell cannot hold the case.

Beads: BD-191: prepaid retained-interest fixture is PayAsCut x Executed; LumpSumStanding x Executed is the closing/instalment fixture; dual reading and flag dropped (ROUTE); BD-204: none (12 instances unchanged)

### B3D-WP-06a-101 (bead-only)

Flag: B3D-WP-06a-09 moved QtyBand to fforest-market::market but names no builder. Which bead builds it?

BD-191 builds QtyBand { lo, hi, per } (lo <= hi) in fforest-market::market, where B3D-WP-06a-09 moved it. contracts imports it and never re-declares it. BD-197 (FixedOutletPrice.feed_band, FeedDemand.band) and market::MillOutlet use BD-191's type. No edge changes, because BD-197 already depends on BD-191.

Reason: 06a-09 moved the type without naming a builder (plan_now:5348). BD-191 built it before the move and is upstream of BD-197, its only other M1 consumer; BD-196, the other market builder, does not use it.

Beads: BD-191: builds market::QtyBand (confirms the lane; flag dropped) (ROUTE); BD-197: none

### B3D-WP-06a-102 (plan+beads)

Flag: RouteClaim.distance is ExactQty (m, scale 3), but RouteEntry, which copies it, still types distance and radius as bare Qty. What are the RouteEntry types and the radius rounding?

RouteEntry.distance becomes ExactQty in m at scale 3 (integer mm), copied unchanged from RouteClaim.distance. RouteEntry.radius becomes Option<ExactQty> in the same unit. BD-193 computes §17.6's radius in miles as an exact Ratio, multiplies it by exactly 1,609.344 m/mi, and rounds HalfEven once to scale 3; the bookable test compares distance and radius in exact mm. None still means negative netback. Edit below (P3B §17.9).

Plan edit: P3B.md (EDITS_WP-06H.tsv).

Reason: §13 made RouteClaim.distance ExactQty in m at scale 3 (plan_now:2779; B3D-WP-04-04, which already says BD-193 reads ExactQty route fields), but RouteEntry, which copies it, still types both fields as bare Qty (plan_now:5392-5393), which B3D-WP-05a-03 reads as an inexact QtyValue.

Beads: BD-193: RouteEntry distance and radius as ExactQty m at scale 3; radius mi to m exact, one HalfEven; flag dropped (ROUTE); BD-197: reads the ExactQty fields when filling Bookable routes (ROUTE)

### B3D-WP-06a-103 (bead-only)

Flag: B3D-WP-06a-01 makes a record's digest its own Digest32 field (DegradeRuleRef, OfferId, QuoteBook.digest, SaleContract.digest) but does not say how the field is treated inside the hashed bytes. BD-194 omits it. Is that the rule?

Where B3D-WP-06a-01 makes a record's digest its own Digest32 field (DegradeRule.id as DegradeRuleRef, OutletOffer.id as OfferId, QuoteBook.digest, SaleContract.digest, StemInput.id), the digest is derive_key("<FMT id>/<TypeName>") over the record's P-8 bytes with that field's key absent. Decoding recomputes it, and a stored value that differs refuses 218 DigestMismatch (exit 8) naming the record. Each golden pins both the bytes and the digest.

Reason: A field cannot hash its own value. B3D-WP-07a-11 computes PolicyDigest with id omitted and B3D-WP-11a-40 computes MillProcessCard.digest with the digest field omitted; 06a-01 names these fields but not the omission (plan_now:5277-5278, 5337-5345, 5409).

Beads: BD-194: DegradeRuleRef over DegradeRule with id absent (confirms the lane; flag dropped) (ROUTE); BD-191: SaleContract.digest the same way (ROUTE); BD-215: OfferId and QuoteBook.digest the same way (ROUTE, B3D-WP-06b-101); BD-207: StemInput.id the same way (ROUTE, B3D-WP-06a-110)

### B3D-WP-06a-104 (bead-only)

Flag: B3D-WP-06b-12's 214 stale-edition rule names FixedOutletPrice, SaleContract, OutletOffer and price matrices, which beads downstream of BD-196 build. BD-196 tests its guard only at the ProductSpec level. Who tests each record's use path?

BD-196 owns spec_current and tests it at the ProductSpec level, as the lane does. Each builder of a record that B3D-WP-06b-12 makes stale calls the guard when the record is used, and tests one record citing a superseded edition, refused 214 StaleBasis (exit 6): BD-191 for SaleContract (stale_sale_contract_refused_214), BD-192 for PriceMatrix (stale_price_matrix_refused_214), BD-197 for FixedOutletPrice (its existing stale_fixed_price_refused_214) and BD-215 for OutletOffer (stale_offer_edition_refused_214, separate from its expiry case).

Reason: 06b-12 stales four record kinds whose builders sit downstream of BD-196: BD-191, BD-192 and BD-197 depend on it in br, and BD-215 reaches it through BD-210 and BD-229. A guard tested only on ProductSpec leaves each use path untested (plan_now:5337, 5343).

Beads: BD-196: none (confirms the lane; flag dropped) (ROUTE); BD-191, BD-192, BD-215: add the stale-edition use test (ROUTE); BD-197: none

### B3D-WP-06a-105 (bead-only)

Flag: `market trade show` (unknown product or origin) and `mill outlet show` (unknown node) exit 3 with no named code. Which code?

Both are 210 NoClaimInDomain (exit 3), naming the edge. `market trade show` with a --product outside the pinned HTS scope refuses 210 at domain.product, and an --origin with no pinned TradeMeasure row refuses 210 at domain.origin. `mill outlet show` with a --node the world does not hold refuses 210 at domain.node. A token that does not parse as its id kind stays 110 (exit 2). CONTRACT.md and each verb row list 210. No new code.

Reason: §7.5's 210 names the validity-box edge and already replaced 168 (domain.region) and 170 (domain.furnish) (plan_now:865, 15587, 15589); B3D-WP-06a-42 refuses BD-207's out-of-box input with 210 at domain.growth. Both lanes chose exit 3, which 210 has (plan_now:15619).

Beads: BD-196: unknown product or origin refuses 210 (domain.product, domain.origin); verb row lists 210; flag dropped (ROUTE); BD-197: unknown node refuses 210 (domain.node); verb row lists 210; flag dropped (ROUTE)

### B3D-WP-06a-106 (bead-only)

Flag: B3D-WP-06a-05 adds only 162 to the `woodflow check` row, while the check builds stranded custody Lots whose quantities must sum to unmatched_volume. Does the row list 165?

The `woodflow check` FMT-VERBS-1 row lists 165 (exit 8) beside B3D-WP-06a-05's 162, and its exits gain 8. BD-197 runs BD-194's conservation check on the stranded_lots[] it builds: their quantities must sum exactly to unmatched_volume per (ProductSpec, period), else 165. Test stranded_lots_conserve_165: a planted stranded-lot set whose sum differs refuses 165 (exit 8).

Reason: §17.7 makes stranded lots custody Lots whose quantities sum to unmatched_volume (plan_now:5178-5179), and 165 is the lot-conservation code (plan_now:15584). A verb row lists every code its guards raise, so the check row must list it.

Beads: BD-197: check row lists 165 and exit 8; stranded lots run BD-194's conservation check; test stranded_lots_conserve_165; flag dropped (ROUTE)

### B3D-WP-06a-107 (bead-only)

Flag: B3D-WP-06a-29 routes 178's requires_input Role to BD-201, but BD-198 raises 178 and BD-201 is not upstream of BD-198. Who sets the runtime field?

BD-198 raises 178 (require_martingale_control, the INV-MKT-5 guard), so BD-198 sets its runtime fields: fix_hint is the row's role text and, when the confirmation task names its verb, requires_input = [InputNeed::Role { role: "qual:admin", verb }], else an empty list. B3D-WP-06a-29's 'BD-201: 178 requires_input' moves to BD-198, the owning kernel that 06a-29 says fills these fields. BD-201 drops role_input_need_178 and its streams construction for 178. BD-198 adds the test timing_refusal_requires_role_178.

Reason: BD-201 is not upstream of BD-198 (both depend only on BD-196 here), so BD-201's helper cannot reach the 178 that BD-198 raises (plan_now:6111, 6116).

Beads: BD-198: sets 178's fix_hint and requires_input Role qual:admin; test timing_refusal_requires_role_178 (ROUTE); BD-201: drops role_input_need_178 and its flag (ROUTE)

### B3D-WP-06a-108 (bead-only)

Flag: B3D-WP-06a-17 sorts the CashflowLine list by '(date, line id)', but CashflowLine has no id. BD-203 sorts by each line's P-8 digest. What is the key?

CashflowLine has no id, and none is added. B3D-WP-06a-17's '(date, line id)' order becomes (at, then the line's canonical P-8 bytes compared bytewise), with byte-equal duplicates kept, so equal lines are all summed. No per-line digest or context is needed. This amends only 06a-17's sort key; the object and its FMT-CAPPROG-1/plan-cash context stay.

Reason: CashflowLine is { amount, payer, payee, entity, contract, at, basis, tag } with no id (plan_now:6349); bytewise P-8 order with duplicates kept is the plan's rule for id-less rows (FMT-FSQL02-1, plan_now:11205).

Beads: BD-203: plan-cash list sorted by (at, P-8 bytes bytewise), duplicates kept; per-line digest dropped; flag dropped (ROUTE)

### B3D-WP-06a-109 (bead-only)

Flag: §20.6 names year1_cash_yield but does not define it; BD-203 reads it as first-year cash / V0. What is the definition?

year1_cash_yield is the net owner cash of the opinion's CashflowLines dated in (t0, t0 + 1 year], divided by V0, as an exact Ratio. t0 is the date of the opening mark V0 that `source` names (the V0 of B3D-WP-06b-03), and the purchase at t0 is V0, not year-1 cash. The signs and lines are those the DCF sums. §20.6's KA gives 30/100 = 30.00%.

Reason: §20.6 reports year1_cash_yield as a standalone KPI with the KA CF [-100, 30, 5, 78] giving 30.00% (plan_now:6305-6309), and ReturnDecomposition types it as a Ratio (plan_now:6396-6397), but no rule defines it.

Beads: BD-203: year1_cash_yield as defined, tested on the §20.6 KA; flag dropped (ROUTE)

### B3D-WP-06a-110 (bead-only)

Flag: B3D-WP-06a-23 names the FMT-LOT-1/StemInput context but not the bytes under StemInput.id. BD-207 reads them as the stem key (stand, rec_id, r, j). Which bytes?

StemInput.id is the record digest of B3D-WP-06a-01 and -23: derive_key("FMT-LOT-1/StemInput") over the StemInput's P-8 bytes with the id key absent (B3D-WP-06a-103), not the lane's stem key. draw = r. Fixture stems from --stems have no tree record, so only a content digest serves both input paths, and it is what BD-204 publishes and LotLineage.stem cites. To keep ids unique per draw, BD-207 merges StemInputs with equal (species, draw, stations) by exact weight sum, so BD-192's 160 rule (one stem in two patterns per draw) holds. Its output carries a P-8 map from each id to the sorted StemProfileRefs it merged, so lineage still reaches the tree record and j.

Reason: 06a-23 puts StemInput.id and the BuckPattern digest under FMT-LOT-1 contexts as LotLineage.stem and .pattern (plan_now:5357-5358, 5396), the same content-digest pattern; a key over StemProfileRef's (stand, rec, r, j) (plan_now:3482) cannot be computed for --stems input.

Beads: BD-207: StemInput.id content digest with id absent; merge equal stems per draw; id to StemProfileRefs map in the output; flag dropped (ROUTE)

### B3D-WP-06a-111 (bead-only)

Flag: WP-05 tree lists carry f32 tpa while StemInput.weight is a Ratio. How does BD-207 convert, and what does it refuse?

The lane's reading, with limits. BD-207 converts f32 tpa to a Ratio by its exact dyadic value and multiplies by stand acres exactly; nothing is rounded. A tpa of 0 emits no StemInput. A NaN, infinite or negative tpa, or a value whose exact Ratio or product overflows i64/u64, refuses 218 naming the record, as a malformed record field (B3D-WP-05a-03).

Reason: StemInput.weight is a Ratio of tpa x stand acres (plan_now:5357). An f32 has an exact binary value, so no rounding rule is needed, and 05a-03 refuses a malformed field with 218.

Beads: BD-207: exact dyadic tpa; 0 emits nothing; NaN, infinite, negative or overflow refuses 218; flag dropped (ROUTE)

### B3D-WP-06a-112 (bead-only)

Flag: WorldTreeSlab.damage's meaning is 'in the damage card', but GrowthCardKind has no damage kind and BD-207 keeps 'PackedDamage decodes the same way'. Which card, and what does BD-207 do at M1?

No damage card is reachable at M1, so BD-207 fails closed. The card that gives PackedDamage its meaning is B3D-WP-11b-12's Assumed damage input card, owned by the hazard maintainer and read by BD-380 (WP-11, M2), and only fforest-hazard writes WorldTreeSlab.damage (§21). At M1 a record with any nonzero PackedDamage refuses 210 at domain.damage, naming the records and their share, with the same whole-buck rule as B3D-WP-06a-42; an empty or all-zero damage vector bucks normally. BD-207 drops its 'PackedDamage decodes the same way' sentence. Turning damage into defect stations at M2 needs a later request once the 11b-12 card's codes are fixed. No edge is added.

Reason: The slab says the meaning is 'in the damage card; fforest-hazard writes it (§21)' (plan_now:3460), and PackedDamage is a bare u32 (plan_now:1017). Reaching BD-380's M2 card from M1 BD-207 would need a cross-WP edge to a bead that is neither an exit nor an interface bead.

Beads: BD-207: nonzero PackedDamage refuses 210 at domain.damage at M1; decode sentence and flag dropped (ROUTE)

### B3D-WP-06a-113 (bead-only)

Flag: May B3D-WP-06a-31's outward widening change §20.3's 38 unresolved interior cells?

Outward widening (B3D-WP-06a-31) may not change the count, and on §20.3's 64-bin KA it does not. Re-running r4_p3b_checks.py's grid with every bound widened outward by $0.01/ac at every age, and with bare shifted by +/-$0.005, still leaves exactly 38 unresolved interior cells, with age 29's bins 29-37 (root bin 33); the smallest certified margin is $0.1075/ac. Widening can only move cells from certified to unresolved. BD-209 reports exactly 38. Any other count is a kernel defect that fails the 64-bin KA, never a plan conflict, and is never tuned away.

Reason: §20.3 states 38 unresolved interior age/bin cells and age 29's bins 29-37 (plan_now:6210-6212). The scratch re-run (WP-06H calc/margin.py over a copy of r4_p3b_checks.py) shows a $0.01/ac widening at every age leaves the count at 38.

Beads: BD-209: exactly 38 required; a different count fails the KA; 'report a change' and the flag dropped (ROUTE)

### B3D-WP-06a-114 (plan+beads)

Flag: B3D-WP-11a-82 lists four unlock checks but not which reads FF-NX-00's 'Confined to' column. BD-210 reads it as xtask check-allowlist, while §30.9's 516 cell names only the fsqlite, nix and Ed25519 rows. Which check enforces it?

xtask check-caps (BD-013) reads FF-NX-00's 'Confined to' column, not check-allowlist. Of B3D-WP-11a-82's four checks, check-caps is the one that refuses 516 for a crate path outside an FMT-STACK-1 row's confined_to (B3D-WP-00F-e, B3D-WP-00-46, B3D-WP-11b-42); check-allowlist checks crates against the milestone ceiling (523), not module paths. BD-210 admits the FF-NX-00 row with confined_to ["fforest-woodflow", "fforest-market::market::clearing"], the column's two paths. Its parentheticals are runtime gates (162 before GATE-WOOD-05) and BD-208's fixture, not paths. BD-013 reads confined_to from every row generically, so a planted fnx_algorithms import outside those paths refuses 516. §30.9's 516 cell names every confined row (edit below).

Plan edit: P5A.md (EDITS_WP-06H.tsv).

Reason: §30.6's FF-NX-00 row confines fnx to two paths (plan_now:10924), FoundationRow carries confined_to (plan_now:11100-11102), and the 516 cell names only the fsqlite, nix and Ed25519 rows (plan_now:11138).

Beads: BD-210: check-caps (not check-allowlist) enforces FF-NX-00's confined_to; flag dropped (ROUTE); BD-013: 516 for any confined row, FF-SCI-00 and FF-NX-00 included, with a planted fnx case (done_when patch); BD-208: names check-caps as the confinement check (ROUTE)

### B3D-WP-06a-115 (bead-only)

Flag: Do B3D-WP-06a-26's 'woodflow and value rows' include BD-190's two woodflow [[edge]] rows, and does value need an edge row?

The lane's reading. B3D-WP-06a-26's 'woodflow and value rows' include BD-190's two woodflow [[edge]] rows: BD-210 rewrites their from to fforest-woodflow and keeps their to as fforest-market::market and fforest-market::contracts. contracts -> market is unchanged. value needs no [[edge]] row, because fforest-value is K4 and [[edge]] rows only order same-layer imports. The [[module]] aliases keep the old paths resolving to the new rows.

Reason: FMT-LAYER-1's [[edge]] row names the importing path and covers only an order the layer table leaves open (same layer); the longest module prefix applies (plan_now:11343-11356).

Beads: BD-210: edge rows rewritten as stated (confirms the lane; flag dropped) (ROUTE)

### B3D-WP-06a-116 (bead-only)

Flag: §17.12's `road appraise` flags name no candidate record, while B3D-WP-06a-48 makes completion and approvals dated inputs on it. Where does the record come from?

The lane's reading, made explicit. `road appraise` takes the candidate from --world. The world holds road candidate records (P-8 {segment, from, to, completion, approvals}, B3D-WP-06a-48), and the verb takes the one whose (segment, from:to) equals (--segment, --upgrade-class). No match refuses 210 at domain.candidate; two or more refuse 218 as a structurally invalid world (the B3D-WP-07a-11 duplicate-row rule). In Sim the generator writes the records, with approval dates drawn from RoadCostCard.permit_lead (06a-48). RoadAppraisal.candidate is that record's RoadCandidateId. No flag is added to the §17.12 row.

Reason: §17.12's row has no candidate flag (plan_now:5496), while RoadAppraisal carries candidate: RoadCandidateId (plan_now:5428) and 06a-48 makes completion and approvals dated inputs on that record (plan_now:5427).

Beads: BD-212: candidate resolved from the world; 210 none, 218 several; flag dropped (ROUTE)

### B3D-WP-06a-117 (bead-only)

Flag: B3D-WP-06a-05 makes `woodflow reconcile` a read verb, so a DisputeLedger it opens is only reported. Who persists it?

Nothing persists a DisputeLedger at M2. `reconcile` is a read verb (B3D-WP-06a-05): it returns the ReconciliationRecord, with its dispute_ledgers, as output data and writes nothing. BD-212 ships the ReconciliationRecord golden through BD-194's woodflow FMT-LOT-1 codec, so a later writer persists the same bytes. The first bead that writes a ReconciliationRecord (a Shadow or Real custody commit after M2; Real refuses 308 at M2) needs its own request. Until then the ledger is reported, not stored.

Reason: §17.9 lists ReconciliationRecord as a persisted FMT-LOT-1 member (plan_now:5269-5271) and types its dispute_ledgers (plan_now:5381-5386), but 06a-05 made reconcile a read verb, and no M2 verb writes custody records.

Beads: BD-212: DisputeLedger reported in the returned record only; golden via BD-194's codec; flag dropped (ROUTE)

### B3D-WP-06b-100 (bead-only)

Flag: B3D-WP-06b-10 says BD-217 closes NotApplicable citing BD-216's GateRecordId, but under B3D-WP-00-15 gate=<BD-216 id> on BD-217 refuses 240, because the record's bead is BD-216. How does BD-217 close without a GATE-WOOD-05 pass?

Without a GATE-WOOD-05 pass BD-217 writes no gate record, so it cannot close gate=: B3D-WP-00-15 refuses 240 when the record's bead is not the closing bead, and BD-216's record names BD-216. BD-217 instead writes one decision entry in the B3D-WP-04-17 form that B3D-WP-06b-01 generalised: docs/delivery/decisions/<date>-bd-217-not-applicable.json with bead BD-217, subject 'GATE-WOOD-05 dispatch paths', inputs [BD-216's GATE-WOOD-05 GateRecordId], outcome 'NotApplicable: no GATE-WOOD-05 pass; quote, reserve and dispatch not built', author, and supersedes null. It closes output=<hex> command=<argv> on a copy of the entry's bytes in docs/delivery/artifacts/, where command is the argv that read BD-216's record and wrote the entry. The entry path and its SHA-256 may follow as text. BD-218 and BD-219 keep their own NotApplicable gate records (applicability_evidence = BD-216's GateRecordId) and close gate=. This amends B3D-WP-06b-10's 'BD-217-BD-219 close NotApplicable citing BD-216's GateRecordId' for BD-217 only.

Reason: §0.4 allows only gate= with the record's bead equal to the closing row, or output= on an artifact (plan_now:44-47; B3D-WP-00-15). BD-217 is §17.7's forecast and quote bead, not a gate run (plan_now:5190, 5520).

Beads: BD-217: no-pass close is output= on a NotApplicable decision entry; flag dropped (ROUTE); BD-216: done_when names BD-218/BD-219 for the NotApplicable records and BD-217's entry (done_when patch; ROUTE); BD-218, BD-219: none

### B3D-WP-06b-101 (bead-only)

Flag: BD-215 says 'each format hashes under its own derive_key("FMT-...")', lists FMT-LOT-1 without the four cash events, quotes the old K2 order and claims the DispatchReservation golden, against B3D-WP-06a-01, -02 and -09. What does BD-215 follow, and how is QuoteBookId derived?

BD-215 follows B3D-WP-06a-01, -02 and -09; its conflicting sentences are replaced. (1) Contexts are per type: FMT-OFFER-1/OutletOffer, FMT-OFFER-1/QuoteBook and FMT-LOT-1/DispatchReservation, over §10.6 P-8 JSON v1 bytes. OfferId and QuoteBook.digest are those record digests with the field's key absent (B3D-WP-06a-103). (2) QuoteBookId, which every offer's OfferSource::Quote names and so cannot cover the offers, is derive_key("QuoteBookId") over P-8 [tenant, as_of, admission] (the B3D-WP-01a-18 type-name form, as for RoadCandidateId in B3D-WP-06a-48). (3) FMT-LOT-1 membership is App. H.2's: Lot, CustodyEvent, DispatchReservation and ReconciliationRecord (woodflow) plus RecognitionEvent, InvoiceEvent, TaxDisposalEvent and SettlementEvent (contracts). (4) K2 order is market < contracts < woodflow. (5) BD-215 builds DispatchReservation and ships its golden through BD-194's woodflow FMT-LOT-1 codec, as BD-194 already says, so 06a-02 holds; the OutletOffer and QuoteBook goldens go through contracts' FMT-OFFER-1 codec.

Reason: 06a-01 fixes per-type contexts and names OfferId and QuoteBook.digest as record digests; 06a-02 puts DispatchReservation's codec in woodflow and the four cash events in FMT-LOT-1 (plan_now:5269-5271, 15424); 06a-09 fixed K2 order (plan_now:5274). §12.4 lists QuoteBookId as a Digest32 with no rule (plan_now:2491).

Beads: BD-215: per-type contexts, self-digest ids, QuoteBookId key, App. H.2 membership, K2 order, DispatchReservation golden via BD-194's codec; flag dropped (ROUTE); BD-194: none (already states it)

### B3D-WP-06b-102 (plan+beads)

Flag: The plan states no ClaimType for GATE-WOOD-03, -04, -05 or GATE-DEC-01, -02, -03; the run beads register full rows with lane readings (Reconciliation, Discipline, Discipline, RobustValue, KnownAnswer, Discipline). Which ClaimTypes, and where are they written?

Primary ClaimTypes go on the P3B register lines in the 'GATE-X | Claim: ...' form (edits below; B3D-WP-06a-06, B3D-WP-12-50): GATE-WOOD-03 Reconciliation (lane; registered DispatchVolumeForecasts scored against resolved tenant tickets, as GATE-LIVE-01); GATE-WOOD-04 Discipline (lane; atomicity under arrival order and crash points, as GATE-AUTH-02 in 12-50); GATE-WOOD-05 Discipline (BD-216's reading; completeness and schema admission); GATE-DEC-01 KnownAnswer, not the lane's RobustValue; GATE-DEC-02 KnownAnswer (BD-223's reading); GATE-DEC-03 Discipline (lane; planted mutations refused, as GATE-LEDGER-01). With claim, owner and threshold stated, BD-007 seeds the six rows at commit 1 with runs [] (B3D-LEAD-09 (4)): owners 17.13 and 26.12; arms [] except GATE-DEC-01 ["KILL-DEC-1"]; alpha null; operating_curve [] except GATE-WOOD-03 [["nominal IID coverage 0.95","97/100"],["0.80","33/125"],["0.70","21/500"]] (§17.13) and GATE-DEC-01 [["configuration success 0.95","121/125"],["0.80","127/1000"],["0.75","17/500"]] (§26.12). The run beads stop inserting full rows. Each appends its run slot with `xtask gate record <GATE> --register <row.toml>` before its first record (outcome RunsAppended), keeping the scope and applicability it already freezes: BD-216 GATE-WOOD-05, BD-218 GATE-WOOD-04, BD-219 GATE-WOOD-03, BD-223 GATE-DEC-02, BD-224 GATE-DEC-03 and BD-225 GATE-DEC-01. A full-row file now refuses 240 as a duplicate. GateDef has no argv; each record's command holds it. Companion edits (2)-(6), for GATE-WOOD-04, -05 and GATE-DEC-01, -02, -03, are in EDITS_WP-06H.tsv.

Plan edit: P3B.md (EDITS_WP-06H.tsv).

Reason: §35.1 requires one primary ClaimType per gate (plan_now:12742-12756), and none of the six register lines states one (plan_now:12890-12892, 12901-12903). GATE-DEC-01 scores held-out Sim cases against exact answers with no baseline slate, misspecification family or alpha (plan_now:8455-8458), which RobustValue needs and KnownAnswer does not (12-50's OPEX-01 reasoning).

Beads: BD-007: seeds GATE-WOOD-03/04/05 and GATE-DEC-01/02/03 rows as stated (ROUTE); BD-216, BD-218, BD-219, BD-223, BD-224, BD-225: append the run slot instead of inserting the full row; claim-type flags dropped (ROUTE)

### B3D-WP-06b-103 (bead-only)

Flag: B3D-WP-06b-16 (3) refuses an unregistered or duplicate trigger key with 218, which is registered as DigestMismatch. Does an existing code fit?

This amends B3D-WP-06b-16 (3)'s codes. A PlanTrigger whose source stream is neither a registered resolvers.toml stream_id nor a §10 monitor refuses 142 TriggerUnobservable (exit 3), naming the trigger, because it triggers on a quantity with no observation operator. A PlanTrigger.id repeated within one plan refuses 218 (exit 8), naming the id, as a structurally invalid record (the B3D-WP-07a-11 duplicate-row and B3D-WP-11a-40 invalid-card rulings). No new code. BD-222's tests become unregistered_trigger_key_142 and duplicate_trigger_id_218.

Reason: §15.6's 142 covers a trigger on 'a quantity with no observation operator' (plan_now:4526, 15561). 218 is registered as DigestMismatch (plan_now:15627), and accepted entries extend it only to decode and structural checks, which a missing stream is not.

Beads: BD-222: unregistered trigger source refuses 142 (exit 3); duplicate id stays 218; tests renamed; flag dropped (ROUTE)

### B3D-WP-06b-104 (plan+beads)

Flag: §28.16 names FMT-REVIEW-1/plan for review fixtures only; B3D-WP-06b-16 applies the salted commitment to every plan, and BD-216's GATE-WOOD-05 holdout commitment has no context. Which contexts?

One context per commitment field. (1) PlanOfRecord.salted_commitment, for every plan and not only review fixtures, is derive_key("FMT-REVIEW-1/plan") over P-8 [salt, body digest], the context §28.16 already names, so a plan's commitment has one derivation whether or not a review uses it. The body digest is the FMT-DECCARD-1 digest of `body` (BD-220's derive_key("FMT-DECCARD-1") over its P-8 bytes). §28.16's sentence is widened (edit below). (2) GATE-WOOD-05's holdout commitment (BD-216) is derive_key("FMT-GATEREC-1/holdout") over P-8 [salt, ids digest], with ids digest = derive_key("FMT-GATEREC-1/holdout-ids") over the P-8 list of the 24 window ids sorted bytewise. It sits in the GATE-WOOD-05 record (FMT-GATEREC-1), beside its /kill-assessment and /support parts. BD-219 recomputes both from the revealed salt and ids before scoring.

Plan edit: P4.md (EDITS_WP-06H.tsv).

Reason: §28.16 names FMT-REVIEW-1/plan only for review fixtures (plan_now:10295-10296), while B3D-WP-06b-16 (1) applies the construction to every plan; two contexts for one field would make its value depend on use. BD-216's commitment has no context; B3D-WP-02a-02 fixes the <FMT>/<part> form.

Beads: BD-222: salted_commitment under FMT-REVIEW-1/plan for every plan; body digest is the FMT-DECCARD-1 digest of body; flag dropped (ROUTE); BD-216: holdout commitment under FMT-GATEREC-1/holdout and /holdout-ids (ROUTE); BD-219: verifies with those contexts (ROUTE); BD-407: none (its goldens already use FMT-REVIEW-1/plan)

### B3D-WP-06b-105 (bead-only)

Flag: B3D-WP-11a-50's OutletLossEffect carries no haul limit, while TriggerPredicate::OutletLost needs max_haul_mi. Which value does BD-222 map?

The lane's reading. BD-222 maps each OutletLossEffect { unit, product, from, defer: Thinning } to TriggerPredicate::OutletLost { product, max_haul_mi }, where max_haul_mi is the haul_limit_mi of the lost outlet's OutletStability row for that product (B3D-WP-11a-50). If outlet_loss drew the effect from more than one lost outlet, it takes the largest limit, so the trigger is never narrower than the effect. The unit-to-outlet distance stays the fixture's FreightCard haul legs, as 11a-50 rules.

Reason: OutletLossEffect carries no haul limit (11a-50), while OutletLost needs one (plan_now:8315); OutletStability.haul_limit_mi is the limit outlet_loss tested against (§18.4, plan_now:5626).

Beads: BD-222: max_haul_mi from OutletStability.haul_limit_mi, largest if several (confirms the lane; flag dropped) (ROUTE)

### B3D-WP-06b-106 (bead-only)

Flag: BD-227 sets KillAssessment.material_band to the digest of the frozen $1/t band. B3D-WP-06b-07 says 'no second band is frozen'; B3D-WP-06b-01 says null unless the kill's rule names a band. Null or a digest?

material_band is not null. KILL-WOOD-1's rule names a band, $1/t gross, so B3D-WP-06b-01's 'null unless the kill's rule names them' does not apply. The field is the FMT-CAS-1 root of the P-8 rule object BD-227 freezes before the run (statistic, the $1/t threshold and the outcome map of B3D-WP-06b-07), which the decision entry lists in its inputs. 06b-07's 'no second band is frozen' means no separate equivalence-band object, and none is written.

Reason: §36.1 types material_band as Option<Digest32> (plan_now:12986-12988), and 06b-07 makes $1/t itself KILL-WOOD-1's material band (plan_now:5530-5532).

Beads: BD-227: material_band = CAS root of the frozen rule object (confirms the lane in substance; flag dropped) (ROUTE)

### B3D-WP-06b-107 (bead-only)

Flag: The register names no EvidenceOutcome mapping for the M1 KILL-GROW-COST check. BD-886 reads fired -> ConfirmedHarmful, held -> ConfirmedUseful, missing record or host mismatch -> BlockedByData. Is that the mapping?

EvidenceOutcome for the M1 KILL-GROW-COST check: W_request above the 27.23 core-h cap (fired) is ConfirmedHarmful; at or below it (held) is ConfirmedUseful; no M0 COST-01a c_rec record is BlockedByData, which parks the check with re-entry 'c_rec record filed'. A host mismatch is not an outcome: BD-886 writes no assessment from another host and re-times BD-157's terms and its own on one host, per B3D-WP-06b-14 (2). This follows KILL-WOOD-2's mapping (B3D-WP-06b-02), except that an exact cost inequality has no InsufficientEvidence case.

Reason: §36.1's EvidenceOutcome (plan_now:12984-12985) has no mapping for this cost kill; missing usable inputs give BlockedByData (plan_now:10746), and 06b-14 (2) re-times on one host rather than recording a mixed-host result.

Beads: BD-886: outcome mapping as stated; host mismatch re-times, never assesses; flag dropped (ROUTE)

### B3D-WP-06b-108 (bead-only)

Flag: B3D-WP-06b-19 says BD-221 'declares nothing new'. BD-221 reads it as 'no new VOI data type' and keeps the VoiProblem trait and ParticleIdx as its engine API. Is that right?

The lane's reading. B3D-WP-06b-19's 'declares nothing new' bars new VOI data (wire) types, which BD-220 declares (VoiEstimate, VoiVerdict, VoiWhy). The VoiProblem trait is the §14.7 engine API (plan_now:3991-3993), and BD-221, the engine (B3D-WP-05b-22), declares it in fforest-growth::inventory (moving to fforest-belief at M2). ParticleIdx (plan_now:3473) is reused from the ancestor that declares it; BD-221 declares it verbatim only if none does. BD-188's parity check reads both from BD-221.

Reason: 05b-22 names BD-221 the VoiEstimate engine whose VoiProblem BD-188 checks; 06b-19 is about the types DecisionCard embeds (plan_now:8053-8064).

Beads: BD-221: VoiProblem and ParticleIdx as stated (confirms the lane; flag dropped) (ROUTE)
