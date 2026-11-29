# B3 apply pass: WP-03 (data lane and ingest)

Date: 2026-11-29. Procedure: `planning/beads/br_lanes/MO_B3_APPLY.md` with LANE = WP-03. Planning only: no code was
written, cargo and git were never run, no file was deleted and `b3_route.py --done` was not run. Scratch work is in
`$BUILD_SSD/tmp/brconv/b3/WP-03/apply/`.

Inputs:
- Route rows: `python3 -I planning/tools/b3_route.py --lane WP-03`. It gave 182 rows at the start of the pass and
  195 at the end, because the lead routed 13 more rows (WP-04 and WP-08 decisions) during the pass. All
  195 were applied; the 182-row list is kept as `route_182.txt` in the scratch directory.
- Register: `planning/beads/B3_DECISIONS.md` (12:12 version), indexed by req_id.
- Current plan text is cited as `plan_now:N`. It is the assembled plan, sha256
  794c52c01a7d1a658e7569dc5f902e213f7ac29a05f5e029799b7b417c1b3802. The frozen snapshot
  `planning/snapshots/plan_final.md` (sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523)
  stays in every Provenance.
- Beads: BD-090 to BD-119 and BD-905 (31 beads). BD-090 to BD-105 were done in the main pass and BD-106 to BD-119
  plus BD-905 by one fork sub-agent. Every description was rewritten through `br update --description-file
  --acceptance-criteria --add-label b3` with the acceptance passed as an argument, then read back and compared.

Result: all 31 beads carry their decisions. 195 of 195 route rows have a `LEAD DECISION <req_id>:` line in
Pinned specifics, or an OPEN-B3 line where the decision could not be applied as written. Every description is
between 1.5 and 40 KB; the largest are BD-090 (39,980 B), BD-108 (39,916 B) and BD-115 (39,708 B). open-b3 was
removed from 16 beads and kept on 15, each of which still holds a request with no register entry.

## Per bead

"Requests folded" lists the `LEAD DECISION` ids in Pinned specifics (03-01 = B3D-WP-03-01). "Owner input" lists the
decisions whose owner actions are written as "Owner input required before …" items in Considerations; for each,
an acceptance item stays unmet until the input exists.

| Bead | br id | Desc bytes | Requests folded | Route rows applied | OPEN-B3 left | Label state | Owner input |
|---|---|---|---|---|---|---|---|
| BD-090 | ff-bd-090-lp1 | 39980 | 01a-04, 03-01, 03-02, 03-03, 03-17, 03-19, 03-20, 03-21, 03-24, 03-33, 03-40, 03-61, 03-69, 03-73, 04-02 | 13/13 | none | open-b3 removed; labels b3, m0, wp-03 | none |
| BD-091 | ff-bd-091-yf3 | 26118 | LEAD-02, 00-28, 02a-21, 03-25, 03-26, 03-40 | 6/6 | 03-85 | open-b3 kept; labels b3, m0, open-b3, wp-03 | none |
| BD-092 | ff-bd-092-5nv | 29331 | 00-07, 00-08, 01a-13, 03-04, 03-05, 03-22, 03-23, 03-27, 03-28, 03-57, 03-61 | 10/10 | none | open-b3 removed; labels b3, m0, wp-03 | none |
| BD-093 | ff-bd-093-0no | 31019 | 01a-04, 03-01, 03-03, 03-17, 03-29, 03-60, 03-61, 03-65 | 7/7 | none | open-b3 removed; labels b3, m0, wp-03 | none |
| BD-094 | ff-bd-094-ncl | 18315 | 03-12, 03-18, 03-24, 03-62 | 3/3 | none | open-b3 removed; labels b3, m0, wp-03 | none |
| BD-095 | ff-bd-095-ou2 | 24886 | 03-06, 03-23, 03-35, 03-63 | 4/4 | none | open-b3 removed; labels b3, m0, wp-03 | 03-06 |
| BD-096 | ff-bd-096-493 | 22331 | 03-02, 03-19, 03-69 | 2/2 | 03-86 | open-b3 kept; labels b3, m0, open-b3, wp-03 | none |
| BD-097 | ff-bd-097-x41 | 30084 | 01a-24, 01a-28, 03-16, 03-21, 03-27, 03-55, 03-64 | 6/6 | none | open-b3 removed; labels b3, m0, wp-03 | none |
| BD-098 | ff-bd-098-y0w | 32605 | 03-24, 03-30, 03-31, 03-33, 03-34, 03-48 | 5/5 | none | open-b3 removed; labels b3, m0, wp-03 | 03-30, 03-34 |
| BD-099 | ff-bd-099-dj4 | 21127 | 03-01, 03-14, 03-31, 03-35, 03-36 | 5/5 | none | open-b3 removed; labels b3, m0, wp-03 | 03-36 |
| BD-100 | ff-bd-100-eis | 24334 | 03-01, 03-25, 03-40, 03-55 | 2/2 | 03-87 | open-b3 kept; labels b3, m0, open-b3, wp-03 | none |
| BD-101 | ff-bd-101-a9a | 25391 | 03-01, 03-13, 03-19, 03-31, 03-32, 03-55, 04-41 | 7/7 | 03-86 | open-b3 kept; labels b3, m0, open-b3, wp-03 | 03-13, 03-32 |
| BD-102 | ff-bd-102-ppb | 21452 | 03-01, 03-13, 03-19, 03-31, 03-35, 03-36 | 6/6 | 03-86 | open-b3 kept; labels b3, m0, open-b3, wp-03 | 03-13, 03-36 |
| BD-103 | ff-bd-103-71v | 23146 | 03-01, 03-31, 03-37 | 3/3 | none | open-b3 removed; labels b3, m0, wp-03 | 03-37 |
| BD-104 | ff-bd-104-yd6 | 28678 | 03-01, 03-13, 03-31, 03-37, 03-42, 08-67 | 6/6 | 03-88 | open-b3 kept; labels b3, m0, open-b3, wp-03 | 03-13, 03-37 |
| BD-105 | ff-bd-105-cqi | 38198 | 03-06, 03-07, 03-27, 03-40, 03-41, 03-42, 03-45, 03-63, 03-70, 03-72 | 11/11 | 03-43, 03-71, 03-89 | open-b3 kept; labels b3, m0, open-b3, wp-03 | 03-06, 03-72 (with 03-48) |
| BD-106 | ff-bd-106-ws4 | 23556 | 03-20, 03-40, 03-44 | 2/2 | none | open-b3 removed; labels b3, m0, wp-03 | none |
| BD-107 | ff-bd-107-4kj | 33518 | 03-01, 03-06, 03-07, 03-19, 03-40, 03-47, 03-62, 04-45 | 7/7 | 03-75 | open-b3 kept; labels b3, m0, open-b3, wp-03 | none |
| BD-108 | ff-bd-108-a49 | 39916 | 03-01, 03-02, 03-06, 03-11, 03-12, 03-16, 03-20, 03-22, 03-30, 03-31, 03-40, 03-46, 03-48, 03-53, 03-62, 04-45, 04-92, 08-41, 08-44 | 19/19 | none | open-b3 removed; labels b3, m0, wp-03 | 03-11 |
| BD-109 | ff-bd-109-kn0 | 32734 | 03-06, 03-17, 03-23, 03-29, 03-51, 03-60, 03-62, 03-63 | 7/7 | 03-76, 03-77 | open-b3 kept; labels b3, gate, m0, open-b3, wp-03 | 03-06 |
| BD-110 | ff-bd-110-41t | 28359 | 03-33, 03-34, 03-51, 03-53, 03-54, 03-56 | 6/6 | none | open-b3 removed; labels b3, gate, m0, wp-03 | none |
| BD-111 | ff-bd-111-8kd | 25882 | 03-19, 03-47, 03-50, 03-51, 04-44 | 4/4 | none | open-b3 removed; labels b3, gate, m1, wp-03 | none |
| BD-112 | ff-bd-112-pv7 | 33225 | 03-14, 03-57, 03-58, 03-65, 03-74 | 4/4 | 03-78, 03-79 | open-b3 kept; labels b3, m0, open-b3, wp-03 | 03-57 item 5, 03-58 |
| BD-113 | ff-bd-113-vk4 | 33074 | 03-15, 03-25, 03-26, 03-32, 03-51, 03-55, 03-59, 03-67, 08-14 | 9/9 | none | open-b3 removed; labels b3, gate, m0, wp-03 | 03-59/03-32 |
| BD-114 | ff-bd-114-spu | 20914 | 03-10, 03-31 | 2/2 | 03-80 | open-b3 kept; labels b3, gate, interface, m0, open-b3, wp-03 | none |
| BD-115 | ff-bd-115-btm | 39708 | 03-01, 03-08, 03-13, 03-30, 03-31, 03-33, 03-34, 03-36, 03-37, 03-48, 08-67 | 10/10 | 03-81, 03-82 | open-b3 kept; labels b3, m0, open-b3, wp-03 | 03-13, 03-30, 03-34, 03-36, 03-37, 03-48 |
| BD-116 | ff-bd-116-xpy | 35726 | 03-08, 03-09, 03-10, 03-11, 03-52, 08-20 | 6/6 | none | open-b3 removed; labels b3, m0, wp-03 | 03-52 |
| BD-117 | ff-bd-117-4cu | 33300 | 00-18, 00-35, 03-06, 03-12, 03-48, 03-49, 03-57, 03-60, 03-65, 03-66, 03-68, 03-73, 03-74, 04-46 | 14/14 | 03-78, 03-83 | open-b3 kept; labels b3, m0, open-b3, wp-03 | none |
| BD-118 | ff-bd-118-x6y | 21076 | 03-57 | 1/1 | 03-78 | open-b3 kept; labels b3, m2, open-b3, wp-03 | none |
| BD-119 | ff-bd-119-niq | 27436 | 03-26, 03-31, 03-50, 03-54, 03-56, 03-57, 03-58 | 5/5 | 03-75 | open-b3 kept; labels b3, m0, open-b3, wp-03, wp-exit | 03-58 |
| BD-905 | ff-bd-905-md2f | 25389 | 03-15, 03-55, 03-59 | 3/3 | none | open-b3 removed; labels b3, m0, wp-03 | none |

Refusal codes 275 and 276 each have tests:
- 275 SourceRevoked: BD-112 `withdrawn_digest_open_275`, BD-117 `withdrawn_open_275`, BD-118 `m2_blocked_read_275`.
  BD-092 checks the registry row and exit 7.
- 276 ConflictingSourceObligation: BD-090 `licence_join_conflict_code_276`, and BD-093's join tests refuse 276
  naming the source id. BD-092 checks the registry row and exit 7.

Each decided hook has a signature and an implementer, for example:
- BD-093 `verbatim_scan` (S0, called by BD-117);
- BD-095 `load_dictionary` and `scan` (called by BD-097 and BD-117);
- BD-105 `read_mill_key`.

Dependencies: none were added with `br dep add`. Every routed edge was already present, for example BD-105 → BD-104,
BD-105 → BD-080, BD-905 → BD-100, BD-905 → BD-113, BD-112 → BD-117, BD-113 → BD-089 and BD-118 → BD-419.

## Decisions not applied as written

Each item below is a new request, appended to `planning/beads/br_lanes/B3_DECISIONS_WP-03.tsv` (9 columns) and
carried as an OPEN-B3 line in the named beads. B3D-WP-03-84 is unused.

| Request | From decision | Beads | Why it could not be applied as written | Recommended |
|---|---|---|---|---|
| B3D-WP-03-75 | 03-07 | BD-107, BD-119 | No bead implements or tests the sealed VAL split that 03-07 places in fforest-sealer after import. | lead picks |
| B3D-WP-03-76 | 03-51 | BD-109 | 03-51 seeds data-gate arms [], but the §36 register row says GATE-DATA-01 arms KILL-DATA-03. | (a) seed ["KILL-DATA-03"] |
| B3D-WP-03-77 | 03-60 | BD-109 | The over-cap 264 control needs BD-117's promote scan, and BD-117 is not an ancestor of BD-109. | lead picks |
| B3D-WP-03-78 | 03-57, 03-74 | BD-112, BD-117, BD-118 | No verb writes a `{"Source":…}` FMT-DATATOMB-1 line; `withdraw` takes a format id and digest. | lead picks |
| B3D-WP-03-79 | 03-58 (3) | BD-112 | The calendar-month difference does not say how the day of the month counts. | lead picks |
| B3D-WP-03-80 | 03-10 | BD-114 | The info-set coverage check needs BD-116's info sets, and BD-116 is not an ancestor of BD-114. | lead picks |
| B3D-WP-03-81 | 08-67 | BD-115 (BD-104) | FMT-SNAP-1 and pdftotext conflict with BD-115's hashlib-only, no-parsing tool (03-08) and with Week-1 staging under BD-114 (03-10). BD-115 captures the raw packages only. | lead picks |
| B3D-WP-03-82 | 03-36 | BD-115 | The verification date goes "in the manifest row", but FMT-MIRROR-WEEK1-1 has exactly four keys. | (a) record it in the selection file |
| B3D-WP-03-83 | 03-06, 03-60 | BD-117 | Promote runs in main, which must not link ingest, but must run BD-095's dictionary scanner (ingest code). BD-093's verbatim scanner is already S0 in BD-093, so only the dictionary scan is affected. | (a) an fforest-ingest scan leaf |
| B3D-WP-03-85 | 03-40 | BD-091 (BD-090, BD-108) | The bin's `IngestLeafResult` writer needs BD-090's codec, and BD-091 has no edge to BD-090. | (a) BD-091 depends+ BD-090 |
| B3D-WP-03-86 | 03-19 | BD-096, BD-101, BD-102 | 03-19 gives WKT geometry to fforest-geo, but its beads (BD-134…136) follow BD-119 and ADR-DATA-07 keeps it off M0, so M0 mask evaluation and mask production have no geometry code. | (a) std-only point-in-polygon in fforest-ingest::compile |
| B3D-WP-03-87 | 03-01 (with the 258 hint) | BD-100 (BD-090) | SourceRow has no pin fields, yet FiadbPin needs `modified_date` and `volume_edition`. | (a) vintage_tag and the dialect row's MethodEditionId |
| B3D-WP-03-88 | 08-67 | BD-104 (BD-115, BD-290) | No layout or owner is named for the per-package classification manifest (two writers, one reader), and no registry for the header-pattern list. | (a) BD-104 owns both and classifies both agencies |
| B3D-WP-03-89 | 03-70, 03-72 | BD-105 (BD-080, BD-081, BD-107) | (1) rank_key is keyed on the corpus manifest digest, but that manifest binds the universe digest step 5 produces (circular). (2) No bead is named for the mirror-side tag-4 request and the `custody/millkey/` write. | (1)(a) the build's manifest with `analog_mill_universe = None`; (2)(a) BD-081 |

B3D-WP-03-43 (step-5 reachability; marked unpinned in the lane TSV, with no register entry) and B3D-WP-03-71 (sealed
haul-cell generation and assignment; no register entry) stay OPEN-B3 in BD-105, as the brief requires.

## Applied on a reading the lead should confirm

1. 03-17: BD-090 adds `RestrictedProvincialLicence` to BD-030's `BanReason` enum, which gives one enum two writers
   after the WP-01 freeze.
2. 03-73 is routed to BD-090, but `PromoteReceipt` is BD-117's (03-66). BD-090 records the decision but neither
   builds the type nor writes its golden.
3. 03-57 item 5 is event-driven: it gates KILL-DATA-03, not bead closure.
4. 03-20's 218 rule: the lane applied it to BD-093's E.1 row violations and BD-095's marker-vocabulary violations.
5. BD-099 renders the POP_EVAL CSV-vs-member digest comparison as RFC 4180, header order, LF line ends and rows
   sorted by CN. This is a lane choice.
6. 03-21 finds the BD-097 → BD-059 edge redundant. The edge is kept.
7. BD-091 has no `fforest-ingest::gpkg` module, per 03-25.
8. 04-02: BD-090 no longer defines `EcoUnitCode` and lists it as a consumed BD-030 type. BD-030 must gain
   `EcoUnitCode` and `FvsSnEcoUnit` in the WP-01 lane.
9. 04-41: App. E.7 gives no endpoint for EDW roads, so BD-101 takes the URL from the manifest row and guesses none.
10. 03-63 in BD-105: every analog node carries a share of TPO state receipts allocated in step 3. Rule (a) bans an
    "analog mill carrying one mill's receipts". If BD-095's predicate counts such a share, every universe built
    from TPO input refuses 252, `mill_universe_2county` included.
11. 03-72: BD-105 requires the `fforest-mirror` uid to be recorded as the mirror principal in
    `sealer_principals.toml` (owner provisioning, 03-48 and B3D-WP-02b-23) before its live keyed step.
12. BD-905, 03-15: a file over budget but under 2× does not pass, mirroring §30.11's "Fail without the kill". At 2×
    the sqlite3 timeout gives 553. A sqlite3 RSS overrun at 2× budget then records KILL-SUB-FSQL, although that
    kill otherwise concerns fsqlite evidence.
13. BD-905, 03-55: `Real` is defined only for `qty` columns and `Bytes` only for the `bytes` role. A REAL or BLOB
    in another role has no decided cell. The gap is left open and no refusal code is invented.
14. BD-117, 03-73: the `checks` spellings have no slot for the two scans, so a passing scan is recorded under
    `authority`.
15. BD-116: 03-52 says `tools/week1/`, while 03-08 says `tools/bootchain/`. The bead follows 03-08 and flags the
    mismatch.
16. BD-116, 08-20: the `status_p` goldens follow 08-20, whose P2 plan edit exists only in
    `br_lanes/drafts/EDITS_WP-08.tsv` and is not yet in plan_now.
17. Checked, no change needed: BD-095 already treats a single-token partial match as neither hit nor uncertain,
    which matches 03-06.

## Process notes

- During the pass the lead patched the done_when and title of BD-101 (04-41) and of BD-108 (04-92).
  - Both beads were re-based on the live text before being re-applied.
  - BD-107's 04-45 bullet was added in a second apply.
  - BD-108 was kept at 39,916 B by shortening its test-module prefix to `cli::`, with the mapping stated once.
- BD-093 was first applied with a wrong br id for BD-117 because of a failed shell edit. It was corrected and
  re-applied.
  - `apply3.py` now also accepts a re-apply whose base is the last applied text.
  - The fork changed the shared `edlib.py` and `apply3.py` to read beads.tsv with standard CSV quoting.
- `tools/drift.py` finds no lane bead whose live br text differs from its applied text.
- `br sync --flush-only --json`: exported_issues 639, dependencies 2750, labels 2338, errors [].
- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out
  $BUILD_SSD/tmp/brconv/b3/WP-03/apply/check_apply.md`: problems=198 (fidelity 4, structure 194). None
  of the 198 rows names a WP-03 bead; they concern BD-220, BD-221, BD-242, BD-460, BD-467 and other lanes.
- `planning/beads/br_lanes/B3_DECISIONS_WP-03.tsv` grew from 68 to 82 rows: B3D-WP-03-75 to -83 and -85 to -89
  were appended. A copy of the earlier file is in the scratch directory.
