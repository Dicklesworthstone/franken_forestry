# DRAFT WP-01a-F: B3 decisions on the WP-01a apply-pass follow-ups

Lane WP-01a-F covers requests B3D-WP-01a-62 to -74. The WP-01a apply pass raised them while folding the accepted WP-01 decisions into BD-030 to BD-047 (`B3_APPLY_WP-01a.md`, "New requests filed during the apply pass"). Every decision stays consistent with the accepted WP-01a, WP-01b, WP-02a, WP-02b and LEAD-01 to LEAD-06 entries in `planning/beads/B3_DECISIONS.md` and the LEAD drafts, and cites them where it reuses one.

**Plan cites.** `plan_now:N` refers to `python3 -I planning/tools/assemble_plan.py` run after LEAD-05, sha256 cf1bec7eade6a714da6e54f94de35bfb03bf88e7de325fafb89329e86d2b44a2. The copy is at `$BUILD_SSD/tmp/brconv/decider/WP-01a-F/plan_now.md`. LEAD-05 changed six lines in §27.4 and §27.7 and kept the line count, so every cite is also valid against the 1a617661… assembly that the beads cite. The requests' own line numbers predate the WP-02 remap and sit about 36 lines low (for example, FootprintRef is plan_now:2511–2520, not 2475–2484), so the rows below use the current lines.

## Applying the files

- `EDITS_WP-01a-F.tsv` has 6 edits in application order: 62 and 64 (×2) and 70 (×2) in P2.md, and 63 in P5A.md. Each `old` occurs exactly once in the live part when the edits are applied in file order. Each `old` is also unique in the original part, and no two spans overlap (`verify_F.py`).
- The draft row's `plan_old`/`plan_new` is the primary edit. The companion edits of 64 (the §11.4 template sentence) and 70 (the Claim `evidence` line) are written out in the decision text, as the WP-01 drafts did.
- `PATCHES_WP-01a-F.tsv` has 2 done_when rows (BD-030 and BD-058, both from 62). Each `old` occurs exactly once in the live `planning/beads/beads.tsv` field, checked after the LEAD-06 regeneration of 10:49. No dependency edge is added.
- `ROUTE_WP-01a-F.tsv` has 22 rows, one per (bead, request).
- Dry run: with the edits applied to plan_now.md and the patches to a copy of beads.tsv, `check_types.py` reports no new undefined names (`verify_F.py`). The plan edits introduce no new type. The new bead-level types (StateFacts, TransportResult, JointLawRow/JointLaw, RoundingInput, PostingError, CheckOk::ReEstimate) are caller-supplied DTOs or typed results, like OverlapResult and GridSpec (B3D-WP-01a-45, -52), so they stay in their beads.
- These 13 requests are the only OPEN-B3 lines left in the ten lane beads that still carry `open-b3` (BD-030, 032, 033, 039, 040, 043, 044, 045, 046 and 047; B3_APPLY_WP-01a.md). Once this batch is folded in, the apply lane can remove the label from all ten. BD-058 carries none of these requests, and it keeps its WP-03 requests (B3D-WP-03-21, -45).

## Counts by scope

| Scope | Rows |
|---|---|
| answered | 0 |
| bead-only | 9 |
| plan+beads | 4 |
| undecided | 0 |
| total | 13 |

## plan+beads items, ranked by beads unblocked

"Unblocks" counts the beads that carry the request as OPEN-B3.

| Rank | Request | Part | Unblocks | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-01a-62 | P2.md | 2 | IdGrammar gains its TOML spelling (hex, key, slug, uint) and the storage pairing (218); the footprint P-8 goldens move to BD-058 (done_when patches) |
| 2 | B3D-WP-01a-70 | P2.md | 2 | TransformCap gains a private `enclosure_certified: bool`; Claim gains the same private field after `evidence`, which only Claim::new sets |
| 3 | B3D-WP-01a-63 | P5A.md | 1 | the FF-ORA row admits `shasum -a 256` |
| 4 | B3D-WP-01a-64 | P2.md | 1 | `InputNeed::Arg { kind: Option<IdPrefix> }`; each `{x}` follows a `[[verb.arg]]` flag, stays in `argv` and gives a need named by that flag |

## Rows that needed care (as briefed)

- **62, the producer cycle.** This follows B3D-WP-01a-09. BD-030 keeps only the footprint types, and BD-058 gets both the golden files and the done_when clause (two PATCHES rows), so no edge or cycle is introduced. The golden shapes are pinned to the §10.6 forms.
- **63, shasum or CAVP.** shasum is chosen. It needs no network (it ships with Perl), and a generated input rule gives 10⁴ independent comparisons without committing 50 MB of inputs. The CAVP byte files give only about 230 digests and would need a NIST fetch plus a §33.4 Published-source admission.
- **64, InputNeed.** The type change is the smallest possible: `kind: IdPrefix` becomes `Option<IdPrefix>`. The companion sentence fixes `name` (the flag) and keeps `{x}` in argv.
- **70, the enclosure mark.** The mark goes in the claim body, in a private Claim field copied from the TransformCap, so assess reads it from the stored claim. ClaimAssessment is the output of assess and cannot carry an input mark.

## Overrides of the lane recommendation

- **B3D-WP-01a-62** (lane: (a)). The lane recommended (a): BD-030 writes the golden bytes by hand and BD-058 only runs the round trip. The lead asked for the B3D-WP-01a-09 pattern instead, so the golden files and the done_when clause both move to BD-058, and BD-030 keeps only the types. The grammar half follows the lane, and adds KernelId and MemberId, which the plan also names as slugs.
- **B3D-WP-01a-64** (lane: (a)). The lane's (a) is kept, with two additions. kind is None for every template need (a template cannot state a prefix), and a `{x}` that does not follow a `[[verb.arg]]` flag fails check-refusals, so name is always defined.
- **B3D-WP-01a-70** (lane: (a)). The lane's (a) is kept, but the copy goes in a private Claim field beside `evidence` rather than in `ProvenanceNode.enclosure_certified`. ProvenanceNode's fields are pub and a caller builds the draft's node, so Claim::new would have to overwrite or check a caller-set value. The `evidence` pattern already stops hand entry.
- **B3D-WP-01a-71** (lane: (a)). The lane's (a) is kept, with one change: MNPI is read from the claim's Label tier, so it is not a StateFacts field. The fields are pinned, and every one is required.

## Not decided (left for the lead)

None at row level.

Open sub-points inside decided rows:

- **B3D-WP-01a-74**. Under PerfectDependence, B3D-WP-01a-54 makes the group's likelihood "one visit's". It does not say which visit when the visits in one group differ in q or f. The M0 fixtures use equal values. The options are to refuse 122 unless every visit shares (q, f), or to use the comonotone likelihood 1 − max q and 1 − max f. This is left for the lead and was not folded into the row.

## Cross-checks with other drafts and requests

- **B3D-WP-04-28** (WP-04, BD-122/BD-123, still undecided). Its option (a) writes `InputNeed::Arg { name: 'ops', kind: IdPrefix('lbamend') }` for a file input. Under 64, a file path is not a prefixed id, so that need would be `InputNeed::Arg { name: "--ops", kind: None }`. Whoever drafts WP-04 should follow 64. Applying 64 first changes the InputNeed line that any WP-04-28 plan edit would anchor on.
- **B3D-LEAD-06** renames the NL-6 enum to `IdentificationFallback`. 70 reads `Transform.certified_enclosure` only, so the rename does not touch it.
- **B3D-WP-01b-28/-32 (LEAD-03, LEAD-06)** move the claim-level `map` to BD-050. 70's derive rule (the mark is set from Transform.certified_enclosure) is in BD-050, so it covers `map` outputs too.
- **B3D-WP-03-24** (BD-090: "fforest-core::sha256 has no owning bead") is already answered by B3D-WP-01a-06 (BD-030). 63 completes that answer with the FF-ORA admission.
- **BD-304** (WP-09) done_when spells 315's template `--evidence <ref>`, but §28.14 writes `{ref}` (plan_now:9473). Under B3D-WP-01a-61 and 64, `{ref}` is caller input, so BD-304's text may need a done_when fix when WP-09 is decided. This draft does not patch it.
- **BD-044 size.** BD-044 was 39.4 KB before 70 (B3_APPLY_WP-01a.md, flag 10). 70 replaces the ProvenanceNode recommendation with the Claim field, which is roughly the same length, but the apply lane should trim while folding.

## Beads outside lane WP-01a that decisions change (for routing)

| Bead | WP | Requests |
|---|---|---|
| BD-050 | WP-01 | B3D-WP-01a-70 |
| BD-055 | WP-01 | B3D-WP-01a-71 |
| BD-056 | WP-01 | B3D-WP-01a-73 |
| BD-058 | WP-01 | B3D-WP-01a-62 |
| BD-304 | WP-09 | B3D-WP-01a-64 |
| BD-367 | WP-11 | B3D-WP-01a-74 |

## Dependency edges added

None.

## Working files

`$BUILD_SSD/tmp/brconv/decider/WP-01a-F/`: `rows_F.py` (rows, edits, patches, routes), `gen_F.py` (this file set), `verify_F.py` (apply and check_types dry run, output in `verify_F.out`), `beads/` (br show dumps of the beads read), and `plan_now.md`.
