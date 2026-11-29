# R9 lane P4 report (§27–29; rows 5, 6, 13, 16, 23)

Files edited: `planning/plan_parts/P4.md`, plus two new files, `planning/beads/patches_R9_P4.tsv` and
`planning/beads/beads_R9_P4.tsv` (BD-900). The "L" line numbers below refer to P4.md after the edits.

**Bytes.**

| File | Before | After | Net |
|---|---|---|---|
| P4.md | 182,574 B | 185,534 B | **+2,960 B** |
| patches_R9_P4.tsv | new | 4,687 B | +4,687 B |
| beads_R9_P4.tsv | new | 975 B | +975 B |

The bead files are not plan prose.

## 1. Items

| # | Defect | Fix | Locations (P4.md) | Beads | Net bytes |
|---|---|---|---|---|---|
| 5 (D1, §27.7 side) | §12.6 sealed replay went "through the sealer", but the §27.7 socket has four calls and BD-865 froze them. | §27.7 still has four calls and BD-865's frames are unchanged. A refused call replies with its §11.4 refusal in the same framing. Sealed replay runs in-service: the sealer replays each sealed-world certificate as it finalizes the admission, and `status` returns the signed head only if every finalized replay matched. Otherwise `status` refuses 219 (exit 8) and carries no kernel, class or sealed byte. The wording matches P2's new §12.6. | §27.7 socket paragraph (L332–335) | BD-237 done_when; BD-081 (refusal framing). P2 patched BD-082 and BD-067. | +342 |
| 6 (BD-081) | The "request key" was undefined, yet it decides 625 vs 627 and the wrong-caller outcome. | The principal is the socket-authenticated u32 peer uid, never a frame field. The **request key** is (principal, `quote`). The sealer derives it and never sends it, so FMT-CREQ-1 and BD-865 are unchanged. Lookup order under the `TaskEquivKey` lock: (1) identical bytes return the admitted index and job or receipt, even after expiry or close; (2) other bytes under the key, including a used quote at a new index, give 625; (3) on a miss, 626 if the campaign is not open, then 627 unless the quote is unused, unexpired, has a recomputed id and matches contract, head, next index and request digest. Another principal's quote gives 627. Another uid's receipt digest gives 110. In both cases there is no receipt and the head is unchanged (T12). The consumed key, the bytes digest and `Admitted` go in one durable write. verbs.toml: `idempotency = "principal+quote"`. | §27.7 Transcript bullet (L346–361); §27.18 625 row (L739); §29.4 verbs.toml (L1715); register row FFOREST-REF-625 (L2145) | BD-081 done_when and depends+ BD-062; BD-086; BD-245 | +428 |
| 13 (D7, §27.20 side) | Two problems on P4's side: §27.20 restated "+25% haul shock", and no `MisspecKind` could express a haul-cost or typed mortality shock. Separately, the BD-292 freeze ran after the campaign. | The `MisspecKind` additions and the §27.6 bullet are new on P4's side; they make the typed challenges expressible as §27.6 conditions.<br>• §27.4 `MisspecKind` gains `MortalityHazard { scale, from }` and `HaulCost { factor, from }`.<br>• A new §27.6 "Calibration challenges" bullet maps §10.9's `CalChallenge` onto these, with `scale` = `hazard`, `factor` = `cost` and `from` = the start of period 13. It maps `MillClosure` to `MarketStructure(Stress(..))` with one §19.9 `MillClosure { node, clock }` at §10.9's node.<br>• The §27.20 alias bullet now defers to BD-292's freeze of R, challenges, targets (the quantity scored at J), nulls and both arms, the single-global-posterior foil included, before BD-260 draws a world. The "+25%" restatement is removed.<br>• DAG: P2's `BD-292 depends- BD-269` and `BD-299 depends+ BD-292` make BD-292 an ancestor of BD-260 (verified).<br>• Probe "local B" items: the full sealer (BD-237, BD-252) is now an ancestor, and the hand-off to BD-293 is typed. | §27.4 enum (L132–133); §27.6 bullet (L312–314); §27.20 (L867–870) | BD-260 done_when (two patches) and depends+ BD-237,BD-252; BD-230; BD-235 (lead H2). P2 owns BD-292, BD-299, BD-881 and BD-882. | +505 |
| 16 (BD-400) | G-COI-ALLOC judged an untyped allocation and bound it into a release that had no slot for it. | **§28.11 types** in fforest-core::authz: `AllocationRuleRef`, `FundAllocation` (opportunity, rule, total, integer `shares` by `FundId`, Σ = total), `CrossFundTrade` (asset, seller, buyer, price, comparable claim), `CoiInput` and `CoiFence`.<br>**§28.6 slots:** the old enum is renamed `ReleaseAuthority`, and `struct Release { authority, coi: Option<Digest32> }` wraps it. `ReleaseFenceInput.coi: Option<CoiFence>` is added. Both are `None` outside G-COI-ALLOC.<br>**Release check:** S1 fills the fence at the head (edition in force, cited committed capitals, `last_served`). K0 `verify_release` recomputes:<br>• pro rata: fund f gets ⌊total·c_f/Σc⌋ mantissa units, with the remainder to the lowest fund id; a c_f in another unit or basis refuses 115/116;<br>• rotation: the fund after `last_served`.<br>Off-rule cases (other shares, another edition, a missing claim, an ineligible fund) and every `CrossFund` need a Token or Dual release that meets the class's sod row, else 318.<br>**Editions and binding:** FMT-ALLOCRULE-1 editions are HumanRoot-signed CELL-EFFECT records. `Release.coi` = `derive_key("FMT-ALLOCRULE-1/fence")` over the fence's CAS bytes. | §28.6 types and prose (L1159–1169, L1196–1197); §28.7 (L1238–1239); §28.11 block (L1367–1375) and paragraph (L1431–1439); FMT-ALLOCRULE-1 register row (L2242) | **BD-900** (new; WP-12; depends BD-392, BD-395, BD-400); BD-400 done_when; BD-396 done_when and depends+ BD-900 | +1,551 |
| 23 | ADR-AUTH-01, -09 and -12 gave rejected alternatives without their own reasons. | Each rejected alternative now has its own reason clause: -01 has two, -09 has two, -12 has two. | ADR-AUTH-01 (L961–962); ADR-AUTH-09 (L998–1000); ADR-AUTH-12 (L1013–1015) | none | +392 |
| Lead H1 (from P2) | FMT-SEALED-CLASS-1 said "reduced ratio pairs", but `Ratio` is now one §10.6 `"num/den"` string. | Now reads "uses §10.6 P-8 forms (named fields, external variant tags, `Ratio` strings)". | §27.6 sealed class (L286–288) | BD-235 (H2, row 13) | +12 |
| Dedup | Restatements of canonical text. Each cut removes a second copy only; no requirement, number or fixture is lost. | • §27.4: the `DecisionEpoch` duplicate comment, and "`Quote.n` follows `TaskContract.conditions` order" (the Quote comment and BD-230 keep it).<br>• §27.10: the admission-order sentence (canonical in §27.7 and INV-GYM-5).<br>• §27.16: the cancel restatement (canonical in §29.7).<br>• §27.19: the 613/627 no-spend restatements, merged into one 613/625–627 sentence. | L117, L223, L483–487, L686, L757 | none | −270 |
| **Total** | | | | | **+2,960** |

## 2. D0 requirements and producers

| Requirement added | Producer |
|---|---|
| A refused socket call replies in the same u32le framing (no new frame) | BD-081 e2e/sealer.sh on BD-865's unchanged wire |
| In-service sealed replay at finalization; `status` reports only match or 219/8 | BD-237 (full sealer); BD-082 for the `ledger replay` result (P2, patched by P2) |
| The principal is the peer uid; the request key (principal, quote) is derived and stored with the consumed quote | BD-081 fixtures; BD-062 edge (durable ledger cell); BD-237 re-runs with crash paths |
| Wrong-uid outcomes: quote 627, receipt digest 110, head unchanged | BD-081; BD-086 (T12 from the test account) |
| verbs.toml `idempotency = "principal+quote"` for `gym qualify` | BD-245 (registers the gym verbs) |
| `MisspecKind::MortalityHazard` and `HaulCost` (§27.4) | BD-230 (§27.4 types and goldens); BD-235 (FMT-TRUTHFAM-1 and FMT-SEALED-CLASS-1 round-trip, lead H2); BD-882 applies them (P2; BD-230 and BD-235 are its ancestors) |
| MillClosure as a §27.6 condition | No new type: it uses the existing §19.9 `MarketEvent::MillClosure { node, clock }` and `MarketCondition::Stress`; BD-882 applies it |
| Freeze before campaign | P2's BD-299 depends+ BD-292 and BD-292 depends- BD-269; BD-292 is an ancestor of BD-260 (verified) |
| Campaign on the full sealer | BD-260 depends+ BD-237,BD-252 |
| Typed BD-260 → BD-293 hand-off | BD-260 done_when (per challenge: S, S′, each slot's paired coverage, alarm latency; fields from §10.9) |
| COI types and the `Release.coi` / `ReleaseFenceInput.coi` slots | BD-900 (an ancestor of BD-396) |
| FMT-ALLOCRULE-1 editions as HumanRoot-signed CELL-EFFECT records | BD-400 |
| sod_policy rows for the TIMO allocation and cross-fund classes | BD-900 (registers the fixture classes with human sod rows) |
| S1 fence fill (edition, committed-capital claims, `last_served`) and the K0 recomputation | BD-900 (with KATs 334/333/333 and the rotation wrap) |
| Digest domain `FMT-ALLOCRULE-1/fence` | BD-900; P4 register row updated |
| `ReleaseAuthority` rename and the `Release` wrapper | BD-390 builds the §28.6 authority types and is an ancestor of BD-900; BD-900 adds the wrapper and the `coi` slots. check_types reports 0 undefined, and no part or bead names `Release::…` |

## 3. Handoffs

- **P2.** Nothing outstanding. P2 has already patched BD-082 and BD-067 (D1), BD-292 (done_when, and depends- BD-269), BD-299 depends+ BD-292 and BD-260 depends+ BD-881,BD-882, and added BD-881 and BD-882. P2 confirmed that §27.7, the `MisspecKind` variants, the §27.6 bullet and the §27.20 freeze sentence agree with its text.
- **Lead.** H1 and H2 are applied, as described above. No App. H or README row is needed: the FMT-CREQ-1 and FMT-ALLOCRULE-1 register rows are in P4's own register, and App. H has no row for either.
- **Interim failures from other lanes, seen during this lane's runs and not touched:**
  - P3A's partial edit, now cleared: `r6_P3AC_checks.py` drift on "FS-16/FS-17 cards name the decision they change", because `P3A.md` briefly had one "§32.5 downstream" instead of two.
  - P3A's new beads BD-885 and BD-887, which caused ancestry and layer candidates on BD-161, BD-172, BD-176, BD-186 and BD-221, plus a §41.2 warning on BD-638 → BD-887.

## 4. Checks

| Check | Result |
|---|---|
| `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r9_P4/verify` | `VERIFY: clean` (final run, below) |
| Lines in P4.md longer than 118 characters | 0 (awk); no backtick span is split |
| done_when ≤ 800 characters | BD-081 800, BD-900 799, BD-396 782, BD-400 779, BD-237 711, BD-235 634, BD-245 583, BD-230 532, BD-260 512, BD-086 426 |
| Scratch repro `$BUILD_SSD/tmp/r9_P4/scripts/r9_P4_checks.py` | `r9_P4_checks: 3 checks; drift=0`. It checks that 1,000 units pro rata over 1:1:1 give 334/333/333, with the remainder to the lowest id, and that rotation wraps after the last fund. |
| Ancestry (scratch `anc.py` over beads.tsv) | Each pair is an ancestor of the second bead and not the reverse: BD-292 of BD-260; BD-237 and BD-252 of BD-260; BD-230 of BD-882 and of BD-235; BD-900 of BD-396 |
| Wire | No FMT-CREQ-1 field and no BD-865 frame was added; §27.7 still lists exactly four calls |
| Bytes | P4.md +2,960 B net (≤ +3 KB) |
| Deletions | None. Scratch is only under $BUILD_SSD/tmp/r9_P4/, and each bead-script run uses a fresh base directory |

R9 LANE P4 DONE planning/reviews/R9_lane_P4.md
