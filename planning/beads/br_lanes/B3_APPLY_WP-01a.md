# B3 apply pass — lane WP-01a (BD-030…BD-047)

Run on 2026-11-29 under `planning/beads/br_lanes/MO_B3_APPLY.md` with <LANE> = WP-01a. Decisions come from
`planning/beads/B3_DECISIONS.md`; route rows come from `python3 -I planning/tools/b3_route.py --lane WP-01a`, rerun
after the WP-02 batch and again after batches LEAD-04/LEAD-06 (107 rows: the original 101, then BD-030 ← B3D-WP-02a-06,
BD-040 ← B3D-WP-02a-03 and B3D-WP-02b-13, BD-041 ← B3D-WP-02a-19, then BD-041 ← B3D-WP-02a-29 and
BD-036 ← B3D-WP-01b-32). Each bead was rewritten from its br state, validated with
`apply2.py --dry-run` (headings, size, pointers, acceptance = current beads.tsv done_when verbatim + "Added by B3",
no OPEN-B3 on a decided id, a `LEAD DECISION` line for every decided id the bead cited) and applied with
`br update … --no-auto-import --no-auto-flush`. Label `b3` is set on all 18; `open-b3` is kept only where an
OPEN-B3 line remains. No dependency edge was added by this lane (the one routed edge, BD-036 → BD-050, was already
in br from the lead).

Plan line cites `plan_now:N` in every bead refer to the assembled plan sha256
c96ad42c84f47d6862b8b95c5a1c999ddd82476341d081d31b551fa0a69002bc (assemble_plan.py after the WP-02, LEAD-04 and
LEAD-06 batches; copy at $BUILD_SSD/tmp/brconv/b3/WP-01a/plan_c96ad42c.md). Cites first written against
assembly e0cc7331…f004 were remapped line by line to 1a617661…d5b5; c96ad42c… has the same line numbering (in-place
edits only at lines 8155, 8300–8301, 12504, 12653, 12666–12667, none cited by these beads). The frozen snapshot sha256 line is kept in every Provenance.

## Per bead

"Requests folded" lists the `LEAD DECISION <id>` lines in the bead (01a-nn = B3D-WP-01a-nn). "OPEN-B3 left" are
requests still awaiting the lead; all are this lane's apply-pass requests (none from another lane is cited).

| Bead (br) | Requests folded | Route rows applied | OPEN-B3 left | Labels | Description bytes |
|---|---|---|---|---|---|
| BD-030 (ff-bd-030-imw) | 01a-01, 01a-02, 01a-03, 01a-04, 01a-05, 01a-06, 01a-10, 01a-18, 01a-40, 01a-51, LEAD-01, WP-01b-24, WP-02a-06 | 13/13 | 01a-62, 01a-63 | b3,interface,m0,open-b3,wp-01 | 37146 |
| BD-031 (ff-bd-031-q14) | 01a-02, 01a-07, 01a-08, 01a-09 | 3/3 | none | b3,m0,wp-01 | 24376 |
| BD-032 (ff-bd-032-m8q) | 01a-02, 01a-03, 01a-20, 01a-21, 01a-22, 01a-24, 01a-25, 01a-40, LEAD-01 | 8/8 | 01a-65 | b3,m0,open-b3,wp-01 | 36807 |
| BD-033 (ff-bd-033-v0u) | 01a-22, 01a-24, 01a-26, 01a-27, 01a-29 | 4/4 | 01a-65, 01a-66 | b3,m0,open-b3,wp-01 | 24569 |
| BD-034 (ff-bd-034-wy2) | 01a-22, 01a-23 | 2/2 | none | b3,m0,wp-01 | 14638 |
| BD-035 (ff-bd-035-mkl) | 01a-22, 01a-24, 01a-28, 01a-33 | 4/4 | none | b3,m0,wp-01 | 21125 |
| BD-036 (ff-bd-036-742) | 01a-06, 01a-28, 01a-29, 01a-33, 01a-34, WP-01b-32 | 6/6 | none | b3,m0,wp-01 | 24936 |
| BD-037 (ff-bd-037-94j) | 01a-02, 01a-04, 01a-06, 01a-10, 01a-11, 01a-14, 01a-19 | 7/7 | none | b3,m0,wp-01 | 23309 |
| BD-038 (ff-bd-038-euc) | 01a-02, 01a-12, 01a-14, 01a-60, 01a-OBS1 | 4/4 | none | b3,m0,wp-01 | 27248 |
| BD-039 (ff-bd-039-dio) | 01a-06, 01a-08, 01a-22, 01a-24, 01a-27, 01a-30, 01a-31, 01a-32, 01a-35, 01a-36, LEAD-01 | 10/10 | 01a-66, 01a-67, 01a-68, 01a-69 | b3,m0,open-b3,wp-01 | 37769 |
| BD-040 (ff-bd-040-xmp) | 01a-01, 01a-02, 01a-13, 01a-14, 01a-61, WP-01b-07, WP-02a-03, WP-02b-13 | 7/7 | 01a-64 | b3,m0,open-b3,wp-01 | 35742 |
| BD-041 (ff-bd-041-x1w) | 01a-15, 01a-16, 01a-17, WP-02a-09, WP-02a-19, WP-02a-29 | 5/5 | none | b3,m0,wp-01 | 29619 |
| BD-042 (ff-bd-042-8id) | 01a-02, 01a-03, 01a-05, 01a-23, 01a-40, 01a-41, 01a-42 | 7/7 | none | b3,m0,wp-01 | 32896 |
| BD-043 (ff-bd-043-hgk) | 01a-02, 01a-43, 01a-44, 01a-45, 01a-52 | 5/5 | 01a-73 | b3,m0,open-b3,wp-01 | 32345 |
| BD-044 (ff-bd-044-vnj) | 01a-18, 01a-40, 01a-46, 01a-47, 01a-55, 01a-56 | 6/6 | 01a-70 | b3,interface,m0,open-b3,wp-01 | 39437 |
| BD-045 (ff-bd-045-rhb) | 01a-02, 01a-40, 01a-47, 01a-48, 01a-49, 01a-50, 01a-56, 01a-57 | 8/8 | 01a-70, 01a-71 | b3,m0,open-b3,wp-01 | 31079 |
| BD-046 (ff-bd-046-k6v) | 01a-23, 01a-47, 01a-51, 01a-52 | 4/4 | 01a-72 | b3,m0,open-b3,wp-01 | 26667 |
| BD-047 (ff-bd-047-lru) | 01a-40, 01a-47, 01a-53, 01a-54 | 4/4 | 01a-74 | b3,m0,open-b3,wp-01 | 24964 |

## New requests filed during the apply pass (still open)

These 13 rows were appended to `planning/beads/br_lanes/B3_DECISIONS_WP-01a.tsv` (9 columns, recommendation
given). Each is cited as `OPEN-B3` in the beads listed, which keep `open-b3`. None of them was filled in: where a
bead must say something, the text is labelled "recommended (OPEN-B3 …)" and an Added-by-B3 acceptance bullet says
it "follows the lead's ruling".

| Request | Beads | Gap | Recommended |
|---|---|---|---|
| B3D-WP-01a-62 | BD-030, BD-058 | (1) The patched done_when (B3D-WP-01b-24) wants "P-8 round-trip goldens" for FootprintRef/FootprintGranularity, but BD-058 (P-8) depends on BD-030, so that would cycle. (2) The IdGrammar of the prefixed string rows other than TenantId, and IdGrammar's TOML spelling, are not stated. | (a) BD-030 freezes hand-written P-8 golden bytes and BD-058 runs the round trip. Key grammar for the string rows, Slug for TenantId; spellings "hex", "key", "slug", "uint". |
| B3D-WP-01a-63 | BD-030 | The decided 10⁴ `shasum` capture (B3D-WP-01a-06) has no FF-ORA row: P5A admits curl, bsdtar, pdftotext, zic and zdump, but not shasum. | (a) A companion edit adds `shasum` to the FF-ORA row, as B3D-WP-01a-12 did for zic and zdump. |
| B3D-WP-01a-64 | BD-040 | For a `{x}` placeholder (B3D-WP-01a-61), `InputNeed::Arg { name, kind: IdPrefix }` has no kind when the value is not an id (`{dist}`, `{rule}`, `{baseline}`; QuestionId has no prefix). Also unstated: whether name is the flag or the placeholder, and whether argv keeps `{x}`. | (a) `kind: Option<IdPrefix>`; name is the preceding flag; argv keeps `{x}` verbatim. |
| B3D-WP-01a-65 | BD-032, BD-033 | B3D-WP-01a-24 lists tC and tCO2e as M0 rows but names no SI-coherent Carbon unit, so their `si` is undecided. Until the ruling, both rows (and any kg C row) stay out of the committed registry. | (b) kg C is coherent; tC `si` = 1000/1; tCO2e has no `si` and is reached only through `tc-to-tco2e`. |
| B3D-WP-01a-66 | BD-033, BD-039 | It is not stated what `RoundingRecord.input_bits` (B3D-WP-01a-27) holds when the rounded value is already exact (`round_to`, money roundings). | (b) `input: RoundingInput { F64Bits, Exact, Fraction }`. This changes a field that 27 fixed. |
| B3D-WP-01a-67 | BD-039 | B3D-WP-01a-35 names no refusal for `settlement_at != fx.date`. | (a) 116 |
| B3D-WP-01a-68 | BD-039 | B3D-WP-01a-30 names no refusal for a FaUnitRef with no row in the pinned units.toml. | (a) 107, naming the code and version |
| B3D-WP-01a-69 | BD-039 | B3D-WP-01a-32 names no outcome for a duplicate LegId. | (a) a typed `PostingError::DuplicateLegId { leg }` with no refusal code |
| B3D-WP-01a-70 | BD-044, BD-045 | Decisions 55 and 50 need an `enclosure_certified` mark on TransformCap, but the plan struct is `{ transform, ceiling }`. | (a) a private bool on TransformCap, copied by `Claim::new` into the claim body; `assess` reads it from the claim |
| B3D-WP-01a-71 | BD-045 | It is not stated which CalibEvidenceKind gives which CalibrationFlag (decision 49), or how the state facts of decision 48 reach `assess`. | (a) a one-to-one mapping, plus a caller-supplied `StateFacts` |
| B3D-WP-01a-72 | BD-046 | Decision 52 (3) does not define the shape of the "verified mapping result". | (a) `TransportResult { transport, population }`; absence refuses 104 |
| B3D-WP-01a-73 | BD-043 | It is not stated what `support::check` returns when an atom answers Unknown, or when an AmendmentProof returns false (decision 44). | (a) Unknown refuses 102; false gives `CheckOk::ReEstimate` |
| B3D-WP-01a-74 | BD-047 | A4 is "Manski bounds" and decision 54 (1) refers to a "registered joint-likelihood row", but no bound form or registry exists. | (a) A4 is PartialIdentification [0, 1]; a caller-supplied `JointLawRow { group, law }` |

## Decisions from other lanes and later batches that changed these beads

These came from the WP-02, LEAD-04 and LEAD-06 batches, in B3_DECISIONS.md and the rerun route.

- **B3D-WP-02a-06 → BD-030.** `LedgerCell` gets a private field, a checked `new`, and consts CELL_EVID…CELL_OBL. An unlisted cell refuses 218 when decoded and 110 when it is a CLI argument. The test was added.
- **B3D-WP-02a-03 and B3D-WP-02b-13 → BD-040.** The Part II range is now 210–246. Row 245 LedgerUnwritable has exit 5 and is not retryable; row 246 DeterminismScanViolation has exit 8. The exit list, the totals (63 rows: 62 live, tombstone 227; 47 at exit 3) and the tests were updated.
- **B3D-WP-02a-09 and B3D-WP-02a-19 → BD-041.** `DeterminismClass` is BD-041's S0 type, and BD-865 and BD-066 carry it. The two-layer Philox composition (FFOREST-PHILOX-1/replicate and /draw) belongs to BD-073; BD-041's identity key and golden are unchanged.
- **B3D-WP-02a-29 (LEAD-04) → BD-041.** BD-041 now builds S0 `fforest-core::kernelctl::draw_key(replicate, identity) -> PhiloxKey`: seed and tile come from the first 12 bytes of derive_key("FFOREST-PHILOX-1/draw") over the replicate key's 12 bytes then the identity key's 12 bytes, and kernel from the identity key. Added: the golden `kernelctl::tests::draw_key_golden`, the property `kernelctl::props::draw_key_differs_across_replicates`, and the e2e step `draw_key_golden`. Kernels call this S0 function; BD-073 keeps only K_n. The earlier text saying BD-073 owned the composition was replaced.
- **B3D-WP-01b-32 (LEAD-06) → BD-036.** `map(claim, card) -> Result<Claim, Refusal>` is BD-050's, and every recovery-mapping cite and test now names BD-050's `map`. BD-049 stays a parent for the card registry and the units verb rows. The BD-036 → BD-050 edge was already in br from the lead, so this lane added none.

## Flags for the lead

These were applied, but they follow from a decision rather than being stated by it.

1. **RefusalCode home (B3D-WP-01a-01).** `IdError::code()` returns `RefusalCode(110)` in BD-030, which is upstream of BD-040. So BD-030 declares only the one-field `RefusalCode(pub u16)` in `fforest_core::refusal`. BD-040 validates it and generates constants, and never redeclares it. If the type should live elsewhere, both beads change.
2. **The 218 pattern in BD-040.** Decision 01's "same pattern carries 218 for anchor and ids.toml errors" became `From<AnchorError>` and `From<IdRegistryError>`. Both give 218, exit 8.
3. **Row values for 244, 245 and 246.** These codes were decided after B3D-WP-01a-14. Their rows follow 14's rule: retryable false, retry_after_s null, docs `robot-docs#FFOREST-REF-nnn`, fix_cmd null with a prose hint. For 245 this matches its own "not retryable".
4. **BD-038 Custom tiling.** Decision 60 says the half-open pairs "tile every year". BD-038 reads that as the starts going round the year exactly once in strictly increasing order: a single pair (s, s) is a whole year, and an empty period or a double wrap is refused. This is labelled DERIVATION. Decision 60's site mapping is carried by a B3 implementation note, `CalendarRef::ReportingAtSite`.
5. **B3D-WP-01a-OBS1.** Its "beads changed" lists only BD-274. BD-038's text also quoted the old 61/133 cadence, so it now reads 62/134. The old "note for the §10.6 owner" was removed.
6. **B3D-WP-01a-12 capture record.** BD-038's FMT-ORACLE-1 capture record is canonical JSON (`capture.oracle.json`), as the §35.2 record says. BD-030's shasum record uses the same form.
7. **Fips builder (B3D-LEAD-01).** The BD-030 route row says BD-030 builds Fips. In its first pass, fork C had written BD-043 as the builder; BD-043 now imports Fips from BD-030 and its Fips test was dropped in favour of BD-030's `ids::tests::fips_five_digits`.
8. **B3D-WP-01a-26 (BD-033).** The decision's own "derive it from in → ft" branch was used (`in-to-ft` = 1/12), because the catalogue has no in² or ft² rows.
9. **Requests cited without a route row.** BD-043 cites B3D-WP-01a-52 for part 1 context only; BD-045 cites B3D-WP-01a-40 for `DistSpec`. Both are now `LEAD DECISION` lines.
10. **Draw-key bytes (B3D-WP-02a-29).** The decision says "the replicate key's 12 bytes". BD-041 defines them as `seed.to_le_bytes() ‖ tile.to_le_bytes()` (`PhiloxKey::key12`), the inverse of §12.4's split (seed = bytes 0..8, tile = bytes 8..12), with `kernel` excluded. This is labelled DERIVATION. If a different order is meant, the golden changes.
11. **Size.** BD-044 is about 39.4 KB, close to the 40,000-byte cap, so any later ruling folded there needs trimming.
12. **Items for other beads.** Group B's beads record follow-ups that belong to beads outside this lane, through their own route rows: BD-751's done_when patch and BD-059 edge (30); BET-UNIT-1's M2 owner (34); the OPEN-MONEY-1 owner's `FxRateTypeId` values (35); BD-097's `Rule:`/`Merch:` spelling (24, 28); BD-054 (d)'s posting rule (32); BD-653's rounding imports (22, 08); the WP-05 π/4 (26). None was edited here.

## Plan drift during the pass

The plan parts changed mid-pass when the WP-02 batch was applied. The assembled-plan sha256 moved from e0cc7331…f004 to 1a617661…d5b5. Every bead was rechecked against the new assembly. The WP-02 edits that touch these beads are folded in (see above), and every `plan_now` cite was remapped line by line (tools/remap_cites.py and tools/remap_bare_c.py, spot-checked). After the LEAD-04 and LEAD-06 batches the assembly is c96ad42c…02bc. Its edits are in place, at lines 8155, 8300–8301, 12504, 12653 and 12666–12667, so line numbering is unchanged; none of those lines is cited by these beads. All 18 beads now cite c96ad42c… and were reapplied.

## Checks

- `br sync --flush-only --json` (after the final applies): success, errors [] (639 issues, 2663 dependencies exported).
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-01a/check_apply.md` exits 1 with structure problems in other lanes' beads. Its note list stops at 400, so the same check was rerun untruncated (scratch copy tools/br_check_full.py → check_apply_full.md): 546 problems, none naming BD-030…BD-047 or their br ids.
- Before the final reapply, all 18 br descriptions were compared with the local apply files and matched (tools/compare_br.py), so no concurrent edit was overwritten. The two LEAD-04/LEAD-06 rows were folded without sub-agents.
- No cargo, no git, nothing deleted, and no bead outside BD-030…BD-047 edited. `b3_route.py --done` was not run, because this pass was not told to run it.
- Working files are in `$BUILD_SSD/tmp/brconv/b3/WP-01a/`: apply/BD-0nn.md and .acc.txt (applied text), apply/requests_B.tsv and requests_C.tsv, and tools/.
