# B3 decision draft: WP-03F (data lane follow-ups: mirror, ingest, corpus, sealer-held data, mill universe)

Date: 2026-11-29. Inputs:
- `B3_APPLY_WP-03.md`: its 17 "applied on a reading" points and its new requests;
- `B3_DECISIONS_WP-03.tsv`: B3D-WP-03-75 to -83 and -85 to -89;
- the register, as of the WP-00F, WP-05F, WP-06, WP-09 and LEAD-14 batches;
- the beads, from `br show`;
- the current plan, assembled to `$BUILD_SSD/tmp/brconv/decider/WP-03F/plan_now.md`.

Citations are `plan_now:N` in that assembly, which was taken before this batch.

Files, all in `planning/beads/br_lanes/drafts/`:
- `DRAFT_WP-03F.tsv`: 30 rows;
- `EDITS_WP-03F.tsv`: 9 plan edits in P5A, P5B and PH;
- `PATCHES_WP-03F.tsv`: 4 bead patches;
- `ROUTE_WP-03F.tsv`: 42 route rows.

The scratch work and verification copies are in `$BUILD_SSD/tmp/brconv/decider/WP-03F/`.

Confirm points that have no request are numbered B3D-WP-03F-n, where n is the point's number in B3_APPLY_WP-03.md
(1–17).

## Counts by scope

| Scope | Rows | Ids |
|---|---|---|
| plan+beads | 5 | 03-78, 03-83, 03-87, 03-88, 03F-14 |
| bead-only | 14 | 03-75, -77, -79, -80, -81, -82, -85, -86, -89; 03F-1, -5, -10, -12, -15 |
| answered | 11 | 03F-2, -3, -4, -6, -7, -8, -9, -11, -13, -16, -17 |

B3D-WP-03-76 has no row here. The lead already accepted it in batch WP-00F, together with B3D-WP-00F-2: BD-007
seeds GATE-DATA-01 with arms ["KILL-DATA-03"], and the run beads add their slots. My earlier draft of it, in which
the run beads register their own rows, would have contradicted that ruling, so I dropped it.

## Plan+beads items, ranked by beads unblocked

1. **B3D-WP-03-88: new format and registry** (BD-104, BD-115, BD-290, BD-016, BD-117).
   - FMT-PRESALE-1 is the pre-sale classification manifest: one P-8 JSON object per package, holding source_id,
     package, sale_date, snapshot, text_sha256, patterns_sha256, breakdowns, qualifying, review and reason.
   - `registries/presale_headers.toml` is the header-pattern list: [[header]] rows with source_id, breakdown
     (species|grade), kind (qualifies|ambiguous) and header.
   - Both are owned by BD-104. Its title now names both, and it gains `depends+ BD-115`. That edge already exists
     in br; beads.tsv lacked it.
   - The edits are the §33.8 text with its toml and json fences, the P5B register line (which generates App. H.2),
     a §30.5 ingest → main crossing row and an App. H.1 row.
   - BD-016 adds the crossings.toml row, and BD-117 lists the format.
2. **B3D-WP-03-78: the `withdraw` source form** (BD-117, BD-112, BD-118, BD-119).
   - The §30.10 row gains `--source <source-id>` and `--cause <cause> --evidence <file>`.
   - The source form appends a Source line, then withdraws each promoted entry whose closure holds the source, in
     (format_id, digest) order.
3. **B3D-WP-03-83: the ingest `scan` leaf** (BD-095, BD-108, BD-117).
   - The edit is a §33.7 sentence: promote runs `fforest-ingest scan <format-id> <digest>` as fforest-mirror.
   - A clean result is staged, an uncertain one holds the install, and a hit refuses 265 or 266.
4. **B3D-WP-03-87: FIADB pin sources** (BD-100, BD-090).
   - The 258 hint is reworded: modified_date comes from the admitted vintage_tag, and volume_edition from the
     dialect row's `method`.
5. **B3D-WP-03F-14: a `scan` slot in PromoteReceipt.checks** (BD-117).
   - The checks become regular_file, digest, listed_format, ancestry, terms, authority, scan, parse. This amends
     B3D-WP-03-73.
   - The edits are the P5B comment and the §30.5 G-XCHG sentence.

No new refusal code is needed.

## Edges and the critical path

- The only new edge is `BD-104 depends+ BD-115`.
- critical_path.py on the scratch copy, with and without this batch, gives the same chains:
  - M0 46 beads (41 work);
  - M1 73 (64);
  - M2 90 (78);
  - M4 108 (94).
- The two edges that the lane proposed (BD-109 → BD-117 for -77, and BD-091 → BD-090 for -85) each add one work bead
  to the M0 chain, from 41 to 42, and together they add two. M0 is already past its pace (day 123 against day 91),
  so both requests take the no-edge option. See the overrides below.

## Overrides and choices where the lane said "lead picks"

- **-77 (lead picks): option (c).**
  - BD-109's 264 control calls BD-093's S0 verbatim_scan, which is the check that promote applies.
  - BD-117's verbatim_over_cap_264 already proves that promote applies it.
  - BD-119 re-runs the planted member through `data exchange promote`, which is the end-to-end form.
- **-85: overridden from (a) to (b).**
  - BD-091 declares the bin and a dispatcher. BD-108, which already wires the leaves under B3D-WP-03-40 and reaches
    BD-090, encodes the IngestLeafResult line.
  - The reason is the chain cost above.
- **-86: split.**
  - Membership uses the lane's (a): a std-only even-odd ring test in fforest-ingest::compile.
  - Mask production uses option (b): the mirror role converts the captured extent layers with the pinned FF-ORA
    GDAL row.
  - A WKT writer needs readers for shapefile ZIPs, GeoTIFFs and GeoPackages. Building those in ingest at M0 is the
    GIS plumbing that ADR-DATA-07 and ADR-LB-03 keep off the M0 gate, and the oracle lane is the plan's M0 geometry
    path.
  - The lane also suggested a later cross-check against BD-135. It is not routed, to keep WP-04 unchanged; the lead
    may add it.
- **-89 (1): overridden from (1)(a).**
  - The key is derived over seed_root and a scope digest of its own inputs, derive_key("FMT-MILLKEY-1/scope") over
    the P-8 [wedge, as_of]. The lane wanted the manifest with analog_mill_universe = None.
  - This removes the circularity entirely, and a rebuild of the same wedge and date gets the same key. This amends
    B3D-WP-03-70, and the request clause of B3D-WP-03-72.
- **-89 (2): the lane's (a).** BD-081 builds the tag-4 handler and the mirror-side requester that writes
  `custody/millkey/<scope digest hex>.json`. No edge is added.
- **-78, -79, -80, -81: options chosen.**
  - -78: option (b).
  - -79: option (b), counting months by month number and ignoring the day: 2024-01-31→2026-01-30 is 24.
  - -80: option (b), plus the coverage check at BD-119.
  - -81: option (a), resolved with -88.

## Amendments to accepted entries (each row says "amends")

| Entry | Amended by | Change |
|---|---|---|
| B3D-WP-03-07 | -75 | its held-out clause is a custody rule on BD-107's output, and no M0 bead selects |
| B3D-WP-03-10 | -80 | BD-114 snapshots by stream source, and coverage moves to BD-119 |
| B3D-WP-03-17 | 03F-1 | BanReason's writer is BD-030, not BD-090 |
| B3D-WP-03-19 | -86 | M0 geometry comes from the GDAL oracle plus a std-only membership test, not fforest-geo |
| B3D-WP-03-36 | -82 | the verification date and the POP_EVAL note go on the selection-file rationale line |
| B3D-WP-03-52 | 03F-15 | BD-116's path is tools/bootchain/ |
| B3D-WP-03-57 (3) | -78 | withdraw gains a source form and cause/evidence arguments |
| B3D-WP-03-63 | 03F-10 | the TPO rule measures a value's TPO content |
| B3D-WP-03-70, -72 | -89 | the key is over the scope digest; tag 4 carries the scope; the file is named by the scope digest |
| B3D-WP-03-73 | 03F-14 | a `scan` slot is added |
| B3D-WP-03-15 | 03F-12 | the kill is recorded only on fsqlite-side evidence |
| B3D-WP-08-67 | -81 | BD-115 captures raw only, and BD-104 classifies both agencies |

## The two settled points

- **08-20 has landed.** P2's ForecastRecord carries `status_p` at P2.md:970, one line below the brief's 969
  (B3D-WP-03F-16).
- **03-43 and -71 stay with the owner.** They have no row; see Owner action.

## TPO rule (B3D-WP-03F-10)

- **The reading.** Rule (a) looks at where a value's TPO content comes from, not at the output's key. A
  FiaTpoProtected value refuses 252 when it is computed from TPO data below a published, non-Redacted cell: a
  mill-level record, a back-filled Redacted cell or a finer geography. Rule (b) refuses when TPO-derived aggregates
  difference to less than one published cell.
- **What passes.** A share of a published state × product cell allocated by non-TPO weights (EIA-63C, GHGRP AA or
  equal) passes. Every mill_universe_2county node is such a share, so the fixture passes.
- **Threshold.** The only threshold the plan states is TPO's own suppression: App. E marks suppressed cells
  Redacted (plan_now:14629), and INV-DATA-4 keeps them so (plan_now:11988). There is no numeric k; see Owner action.
- **Bead changes.** BD-095's done_when is patched (611 characters). New tests: tpo_allocated_share_passes and
  tpo_redacted_backfill_252.

## Owner action (not in the TSV)

1. **TPO legal reading (03F-10).**
   - Counsel should confirm that a share of a published TPO cell, allocated by public weights, is not a
     7 U.S.C. § 2276 disclosure.
   - Optionally, the owner sets a numeric floor, a minimum number of frame facilities per allocated cell.
   - Recommendation: no floor at M0.
   - Waiting on it: the live release of BD-105's universe. The fixtures and tests do not wait.
2. **B3D-WP-03-43 (step-5 reachability) and B3D-WP-03-71 (sealed haul-cell generation and assignment).**
   - Both stay in the owner queue, as the brief says.
   - Waiting on them: BD-105's keyed step.
3. **Mirror principal (03F-11; B3D-WP-03-48, B3D-WP-02b-23).**
   - On the sealer host, add the `fforest-mirror` [[principal]] row to `config/sealer_principals.toml`.
   - Waiting on it: BD-081's live tag-4 run and BD-105's live keyed step.
4. **Week-1 URL verification (-82; B3D-WP-03-36).**
   - The Data Lead records each verified URL's date, and the POP_EVAL same-table note, on the rationale lines in
     `docs/delivery/m0_week1_selection.md`.
   - Waiting on it: BD-115's capture. Unverified rows stay Pending/268.
5. **Pre-sale review (-88; OPEN-FCST-3 owners, B3D-WP-08-67).**
   - The owners review packages flagged `review`.
   - The audit counts a flagged package as not qualifying unless the owners' decision entry records otherwise.
   - The appraisal-or-close act, or the default at the M0-end cut, stays theirs.
6. **Revocation evidence (03F-3; B3D-WP-03-57 (5)).**
   - When a source is actually revoked, the owner or counsel writes the excluded-terms record.
   - BD-112's drill uses a fixture.
7. **Not an owner value, but a dependency (-86).** The FF-ORA GDAL row's version is still [U] in §30.6. BD-101 and
   BD-102's masks wait on its pin, as BD-130 does.

## Undecided

None. Every request and confirm point has a row or an owner item above.

## Verification

- **Copy.** I copied the live `planning/` tree, the plan parts and beads after the WP-00F, WP-05F, WP-06, WP-09 and
  LEAD-14 applies, together with `MOR_CLAIMS.jsonl`, to
  `$BUILD_SSD/tmp/brconv/decider/WP-03F/root3/`.
- **Apply.** I applied the 9 edits in file order, each `old` occurring exactly once, and added the patches as the
  next zB3D file.
- **Results.** `verify_all.py` on the copy:
  - assemble problems=0;
  - gen_registers problems=0;
  - check_xrefs problems=0;
  - check_types undefined=0;
  - gen_beads: 0 cycles, 2038 edges, one more than the baseline;
  - check_ancestry, check_edges and check_ownership: 0 candidates each;
  - every r4–r9 check and appendix_d: drift=0.
- **The one check not clean: r5_A_checks.py.** It reads sibling repositories with `git -C ../asupersync`, which do
  not exist beside a scratch copy. It fails the same way on the unmodified baseline copy, `verify_base/`, and none
  of its inputs are touched by this batch.
- **Prose and fields.**
  - Every new prose line is at most 118 characters.
  - There are no new backticked CamelCase words, and no §31.5 crate is named outside sections that already name it.
  - No patched done_when exceeds 800 characters; the only one patched is BD-095, at 611.
- **Dry run.** `apply_b3_batch.py --batch WP-03F` against the live parts, run after the WP-06 and WP-09 changes,
  printed: `apply_b3_batch: batch=WP-03F edits=9 parts=3 patches=4 register+=30 mode=dry`.
