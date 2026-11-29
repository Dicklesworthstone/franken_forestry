# DRAFT WP-03: B3 decisions

Lane WP-03 covers the data lane: mirrors, the licence and confidentiality firewall, and the ingest closure. Its beads
are BD-090 to BD-119 and BD-905. The inputs were:
- `B3_DECISIONS_WP-03.tsv` (62 requests: B3D-WP-03-01…37 and 40…64);
- `B3_WP-03.md`;
- the WP-03 context pack;
- `plan_final.md`;
- the live `plan_parts/`.

`DRAFT_WP-03.tsv` has one row per request. It was drafted together with `DRAFT_WP-00`, and the two share
`EDITS_WP-00-03.tsv`, `PATCHES_WP-00-03.tsv` and `ROUTE_WP-00-03.tsv`. DRAFT_WP-00.md, under "Applying the rows",
describes these files and how they were checked.

## Lead-flagged rows

- **03-21 (WP-01 types for BD-090).** Answered with no new edge. BD-090 → BD-061 → BD-059 (the WP-01 exit) already
  puts the whole WP-01 freeze before BD-090. The lane-added BD-097 → BD-059 edge is redundant.
- **03-24 (fforest-core::sha256).** Answered: the same as B3D-WP-01a-06, which is already applied (BD-030 builds it).
- **03-04 and 03-23 (refusal rows 251–274, 553 and 410).** These follow B3D-WP-01a-13: BD-006 seeds each row and
  BD-092 completes it. 410's values come from the P3C register.
- **03-12 (verbs.toml rows).** BD-108 writes all ten §33.7 leaves and BD-117 writes `data exchange promote`.
- **03-40 (how the `fforest data` leaves reach ingest code).**
  - A new M0 bin, `fforest-ingest`, is admitted in the ingest closure. fforest-cli spawns it through
    fforest-runtime.
  - The bin stages INV-SUB-1 artifacts and prints one S0 `IngestLeafResult` line. That line is kept in CAS and gets
    its own INV-SUB-1 row.
  - `fforest landbase compile` uses the same bin.
- **03-48 (how the CLI knows the caller is the mirror role).** The `fforest-mirror` role is the OS account
  `fforest-mirror`, checked by effective uid. The owner provisions it in M0 week 1 (Host setup row).
- **03-31 (where protected raw bytes live).** Protected raw bytes live only in `custody/`, which `fforest-mirror` owns
  and agents cannot read. `mirror/` holds T1/T2 payloads, and only receipts and locators for protected objects.
- **03-25 (who owns the GeoPackage reader).** Lane option (b). FF-SQL-00 is confined to `fforest-geo::gpkg` and
  `fforest-ingest::sources`. At M0, GATE-INT-FSQL-02 reads GeoPackage tables through `sources`.
- **03-26 (who admits FF-SQL-00).** BD-113 admits FF-SQL-00 behind `BD-113 depends+ BD-089`, the WP-02 exit; cp.py
  shows no chain change.
  - The lane's BD-077 → BD-091 edge is forbidden: it is a cross-WP edge to a bead that is neither exit nor
    interface.
  - BD-091 → BD-089 would lengthen M0 from 39 to 49 work beads.

## Lead items outside the request rows

- **BD-118 has no M2 parent.** Added `BD-118 depends+ BD-419`, the WP-12 exit (M2), which contains GATE-LEAK-01
  (BD-413). The edge is acyclic and changes no chain; it is carried on row 03-57. It replaces fork C's proposed
  BD-118 → BD-413, which points at a bead that is neither exit nor interface.
- **BD-109's extra planted negatives (254, 255, 256, 259, 260, 261 and 264).** Kept. The plan requires them:
  GATE-DATA-01 says "All planted controls return their specific §33.6 refusals" (plan:11453), and its §36 row names
  "planted negative controls" and conservation (plan:11823). BD-109's done_when already says "including", so no patch
  is needed.
- **Row 03-51 (ClaimType of the data gates) may need a lead ruling.**
  - The row follows B3D-WP-02b-11: BD-007 seeds each data gate's FMT-GATE-1 row, with these claims: GATE-DATA-01
    Security, GATE-DATA-02 Discipline, GATE-DATA-03 Discipline and GATE-INT-FSQL-02 Parity.
  - The lane proposed Reconciliation for DATA-02 and DATA-03, so that BD-270's synthetic-Reconciliation backstop (259)
    would apply to them. §35.1 defines Reconciliation as forecasts against outcomes, which these gates do not do.
  - Synthetic input still refuses 259 through G-DATA-SYNTH at the gates themselves. If the lead wants BD-270's
    backstop on the data gates as well, this is the row to overrule.
- **New refusal codes, 275 and 276.**
  - FFOREST-REF-275 SourceRevoked (row 57) and FFOREST-REF-276 ConflictingSourceObligation (row 61) are both exit 7.
    Both fit the P5B block 250–299 (ADR-GUARD-02).
  - Each gets a §33.6 table row and a register line. BD-006 seeds both and BD-092 completes them (B3D-WP-03-04), and
    BD-092's title and done_when range becomes 251–276.
  - Row 61 also corrects the stale F.4 ownership line, from "refusals 251..272, 553" to "251..276, 553".

## New ids in this draft

| Id | Row | What it is |
|---|---|---|
| FMT-COVMASK-1 | 03-19 | coverage mask, P-8 JSON in FMT-CAS-1 |
| FMT-DATATOMB-1 | 03-57 | KILL-DATA-03 tombstone journal, `mirror/tombstones.ndjson` |
| FMT-FSQL02-1 | 03-59 | GATE-INT-FSQL-02 framed cell encoding and table hash, shared by BD-113 and BD-905 |
| FFOREST-REF-275 SourceRevoked | 03-57 | input closure holds a tombstoned source or digest (exit 7) |
| FFOREST-REF-276 ConflictingSourceObligation | 03-61 | LicenceSet join of unequal obligations for one source id (exit 7) |
| `fforest-ingest` bin | 03-40 | M0 ingest bin for the §33.7 data leaves and `landbase compile` |
| `fforest data exchange withdraw` | 03-57 | mirror-role verb that tombstones and withdraws an exchange entry |
| `IngestLeafResult` | 03-40 | S0 result line of a data leaf, with its own INV-SUB-1 row |
| `FF-ORA-SQLITE3` | 03-59 | FF-ORA row id for sqlite3 |

## Counts by scope

| Scope | Rows |
|---|---|
| answered | 2 |
| bead-only | 30 |
| plan+beads | 28 |
| undecided | 2 |
| total | 62 |

Rows that reuse an accepted decision ("Same as", counted under their scope above): B3D-WP-03-03 (B3D-WP-01a-04), B3D-WP-03-04 (B3D-WP-01a-13), B3D-WP-03-24 (B3D-WP-01a-06), B3D-WP-03-51 (B3D-WP-02b-11).

This lane contributes 63 plan edits (primary and companion), 66 bead patches and 184 route rows to the shared apply files.

## plan+beads items, ranked by beads unblocked

"Beads" counts the distinct bead ids the row changes (beads_changed and routes).

| Rank | Request | Parts | Beads | Edit in one line |
|---|---|---|---|---|
| 1 | B3D-WP-03-40 | P5A.md, P5B.md | 11 | Lane option (a), with a named bin: FMT-ALLOW-1 admits a new M0 bin `fforest-ingest`, the bin target of crate fforest-ingest in the ingest closure |
| 2 | B3D-WP-03-31 | P5B.md | 10 | Lane option (a), with the access rules it implies: Protected raw bytes live only in `custody/`, owned by the `fforest-mirror` OS account, mode 0700, and unreadable by agent accounts |
| 3 | B3D-WP-03-01 | P5B.md | 8 | Lane option (a). `registries/sources.toml` holds one `[[source]]` row per catalog source, a `SourceRow` in FMT-DATASRC-1 (struct below) |
| 4 | B3D-WP-03-06 | P5B.md | 6 | - Custody: the dictionary stays in `custody/` (B3D-WP-03-31), and only the `fforest-mirror` role scans with it |
| 5 | B3D-WP-03-19 | P5B.md | 5 | Lane option (a), with a new FMT id. A coverage mask is FMT-COVMASK-1, the P-8 JSON of an S0 `CoverageMask { source_id, product_id, crs, covered }` stored in FMT-CAS-1, and coverage_mask_ref is its root |
| 6 | B3D-WP-03-25 | P5A.md | 5 | Lane option (b). FF-SQL-00's confined_to becomes `fforest-geo::gpkg`, `fforest-ingest::sources` |
| 7 | B3D-WP-03-57 | P5B.md, P5A.md | 5 | (1) A data-lane journal, FMT-DATATOMB-1. It is append-only P-8 NDJSON at `mirror/tombstones.ndjson`, written only by fforest-mirror |
| 8 | B3D-WP-03-45 | P5B.md | 4 | All three are decided from existing rules, so none needs an owner |
| 9 | B3D-WP-03-48 | P5B.md, P6_lead.md | 4 | Lane option (a), pinned: At M0 and M1 the `fforest-mirror` role is the OS account `fforest-mirror` |
| 10 | B3D-WP-03-55 | P5B.md | 4 | (1a) EmittedCell gains `Real(u64)` and `Bytes(Vec<u8>)`. `Real(u64)` holds the IEEE-754 binary64 bits of a sqlite-literal REAL in a qty column |
| 11 | B3D-WP-03-61 | P5B.md | 4 | Reuse B3D-WP-01a-04's join. Obligations for one source id merge only when terms_sha256, terms_version, tier, isolation, notice and entitlement are equal |
| 12 | B3D-WP-03-62 | P5B.md | 4 | Lane option (a). notice_bundle_sha256 and notice_digest are both the SHA-256 of the P-8 NoticeBundle JSON, which is B3D-WP-03-18's JSON map |
| 13 | B3D-WP-03-02 | PH_appendixH_lead.md, P5B.md | 3 | ADR-DATA-06 wins. registries/sources.toml carries no per-source observation flag: each `[[source]]` entry lists its products, and each product carries its own `EvidenceMethod` (ProductRecord.method) |
| 14 | B3D-WP-03-09 | P2.md | 3 | Lane option (c): the token is B3D-WP-02a-13's GitReceive token, as BD-068 pins it |
| 15 | B3D-WP-03-17 | P5B.md | 3 | Lane option (a). BanReason gains `RestrictedProvincialLicence` for provincial inventories released under terms that bar redistribution and public use, which fits SK SFVI (F.2) |
| 16 | B3D-WP-03-20 | P5B.md | 3 | - TerrainThresholds are strictly ascending (ground < steep < cable), giving three distinct classes |
| 17 | B3D-WP-03-30 | P5B.md | 3 | - Lane option (a): two optional keys on FMT-MIRROR-ID-1 rows |
| 18 | B3D-WP-03-46 | P5B.md | 3 | (1) `fforest data resolver list --domain` takes exactly one registered region_domain |
| 19 | B3D-WP-03-59 | P5A.md | 3 | (1) Same as B3D-WP-03-32. The GeoPackage is the wedge SSURGO GeoPackage that BD-101 captures if NRCS publishes one |
| 20 | B3D-WP-03-15 | P5A.md | 2 | Lane option (a). The 8 GiB bound is the peak resident set size of the reader process, sqlite3 or fsqlite |
| 21 | B3D-WP-03-16 | P5B.md | 2 | Lane option (a), with the keys required rather than optional |
| 22 | B3D-WP-03-29 | P5B.md | 2 | Lane options (a) and (c) together. An Entitlement is valid on civil day d iff from ≤ d ≤ until; both ends are inclusive, and an absent until is open-ended |
| 23 | B3D-WP-03-47 | P5B.md | 2 | (1) Lane option, as stated. BD-107's M0 manifest may have empty compiled_landbase_digests and pair_corpora |
| 24 | B3D-WP-03-49 | P5A.md, P5B.md | 2 | (1) and (2) Lane options. Promote installs `staging/<format-id>/<blake3>/` at `exchange/<format-id>/<digest>/`, using the same root digest |
| 25 | B3D-WP-03-50 | P5B.md | 2 | Lane option (a): month 3, following lead ruling E5. Lead ruling E5 (INTEGRATION_NOTES item 30) supersedes ADJ X4 #7's month 2, and §40.2, ADR-LB-03, BD-131 and BD-149 already say month 3 |
| 26 | B3D-WP-03-53 | P5B.md | 2 | Lane options (a) and (b). (a) `fforest data verify` takes exactly one of `--corpus <id>` or `--manifest <toml>` |
| 27 | B3D-WP-03-56 | P5B.md | 2 | Lane option (a). The GATE-DATA-02 record is Pass when no row is 267 or 218, the perturbation controls observe 218 and 267, and every non-Verified row is Pending/268 with its pending event and affected consumers … |
| 28 | B3D-WP-03-18 | P5B.md | 1 | Lane option (a). NOTICE.txt has one block per sorted, unique NoticeLine, in this order: `Source: <source_id>` `Licence: <licence_id> <licence_url>` `Terms-SHA256: <lowercase hex>` the attribution text `Changes: … |

## Overrides of the lane recommendation

- **B3D-WP-03-04** (lane recommended: (a): matches the per-part ownership rule ('the part that owns the subject keeps the code')…). The lane recommended (a), with BD-092 writing every data-lane row. That would make BD-006's App. I round-trip and BD-092 two writers of the same rows, so the accepted B3D-WP-01a-13 split is used instead.
- **B3D-WP-03-06** (lane recommended: (a), with the Data Lead owning the dictionary content and the format frozen by BD-095.…). The lane's (a) put an edit-distance-1 hit in 'uncertain'. That depends on tokenization details and makes the residual count unstable, so 'uncertain' here means a partial multiword match only.
- **B3D-WP-03-13** (lane recommended: (a), with (b) for the wedge county list since GATE-WEDGE-01 depends on it.…). The lane also asked the lead to pin the wedge county list now. That list is the output of OPEN-DATA-1's week-3 query, so it cannot be pinned before capture.
- **B3D-WP-03-20** (lane recommended: (a) strictly ascending (three distinct classes); 527 for TOML registry rows (resolvers.tom…). The lane recommended 527 for TOML registry rows. 527's App. I definition covers only constructs outside the subset, so semantic errors in TOML rows refuse 218, the same as P-8 bytes.
- **B3D-WP-03-21** (lane recommended: (a) for BD-090. For BD-097 the lane added BD-097 -> BD-059 (exit edge, allowed), since its…). The lane recommended (a), naming BD-058, BD-037 and BD-033 interface beads. The existing BD-090 → BD-061 → BD-059 path already orders them, so (a) would add edges for nothing.
- **B3D-WP-03-23** (lane recommended: (a).…). This is the lane's (a) under B3D-WP-01a-13's split: BD-006 seeds the row and BD-092 completes it, rather than BD-092 writing all of it.
- **B3D-WP-03-26** (lane recommended: (a): BD-077 already records 'each other configured closure <=1'; add BD-077 -> BD-091 if t…). The lane recommended (a): BD-077 flips the row, with an added BD-077 → BD-091 edge. That is a cross-WP edge to a bead that is neither exit nor interface, and BD-077 runs before fsqlite enters the ingest lock. Option (b), BD-091 → BD-089, would lengthen M0 from 39 to 49 work beads. The admission therefore moves to BD-113, behind a zero-cost exit edge.
- **B3D-WP-03-45** (lane recommended: Owner decision; any choice must be fixed before BD-058/BD-016 goldens freeze the FMT-MILLU…). The lane left all three to the owner and offered the postal-code string for (1). The P-8 rule already fixes (1), and (2) and (3) follow from the UTC and Sha256/Digest32 rules.
- **B3D-WP-03-47** (lane recommended: (1) yes, as stated; (2) and (3) owner decision.…). The lane left (2) and (3) to the owner. Both follow from existing rules (CAS identity, ADR-DATA-07 tiers, B3D-WP-03-20), so they are decided here.
- **B3D-WP-03-49** (lane recommended: (1), (2) and (4) as stated; (3) owner decision.…). The lane left (3) to the owner. 218 follows from G-XCHG's own split (bytes 218, listed format 522).
- **B3D-WP-03-51** (lane recommended: (a), with each gate bead writing and freezing its own row before its first run.…). The lane proposed Reconciliation for GATE-DATA-02 and GATE-DATA-03 so that BD-270's synthetic Reconciliation check (259) would apply to them. That would mislabel the claim under §35.1. They are Discipline, and 259 still fires through G-DATA-SYNTH.
- **B3D-WP-03-57** (lane recommended: (1) the reused §28 tombstone journal; (2) the union; (3) a new mirror-role withdraw verb;…). The lane proposed (1) reusing the §28 tombstone journal. That journal has no M0 builder, while KILL-DATA-03 is continuous from M0, so a data-lane journal (the lane's own alternative) is used instead.
- **B3D-WP-03-61** (lane recommended: (a) refuse; a new terms snapshot should be a new versioned source_id.…). The lane suggested making a new terms snapshot a new versioned source_id. Under B3D-WP-03-34 the owner re-pins terms on the same row, so the fix is a rebuild instead.
- **B3D-WP-03-64** (lane recommended: (a).…). The lane proposed 260 for (ii). B3D-WP-03-20 makes semantic row errors 218, and 260 stays for a missing dialect and the plan's shared-token case.

## Not decided (left for the lead)

- **B3D-WP-03-07**. BD-105 step 5 needs the sealer-held rank key inside an ingest process, which no allowed crossing provides. Each fix changes INV-P1 secret custody, which is the §27.7 owner's to decide, as the lane also notes. The §27.7 owner and the lead must choose one of two options. (b): a new INV-SUB-1 row and FMT id 'mill rank key, sealer → ingest', readable only by the fforest-mirror account, with BD-105's keyed step running only as fforest-mirror (330 otherwise). (c): the sealer runs the keyed selection itself over an ingest-produced pre-alias universe that crosses only to the sealer account. Either choice adds a plan row in §30.5 and an edge decision for BD-105.
- **B3D-WP-03-43**. The owner, with the §19.3 owner, must pick the rule and its parameters. (a) A straight-line radius r km from any wedge haul cell needs r. (b) Network distance on TIGER/Line + EDW roads needs a maximum and the road-network edition. (c) Reachability as a sealed basket-spec input list needs the list's owner. Because the haul cells are sealed (INV-DATA-7), the answer must be settled together with B3D-WP-03-07.

## Owner actions and open sub-points inside decided rows

- **B3D-WP-03-06**. OWNER ACTION: the Data Lead supplies the entries and field names.
- **B3D-WP-03-11**. OWNER ACTION (§10 owner, before BD-289's import): every other value, recorded with its source.
- **B3D-WP-03-13**. OWNER ACTION: the Data Lead names each `registries/m0_week1_mirror.toml` row with a one-line rationale in `docs/delivery/m0_week1_selection.md`, and the owner reviews and records the list before capture.
- **B3D-WP-03-30**. OWNER ACTION: the owner sets each publisher's redirect_hosts (and any rate other than the default).
- **B3D-WP-03-32**. OWNER ACTION: the Data Lead names a published GeoPackage in a Week-1 manifest row that BD-101 captures.
- **B3D-WP-03-34**. OWNER ACTION per source: the owner records a normalization or a stable terms document before the row is used.
- **B3D-WP-03-36**. OWNER ACTION: before capture, the Data Lead records each canonical publisher URL, with its verification date, in the manifest row.
- **B3D-WP-03-37**. OWNER ACTION: the Data Lead lists the expected issues in the manifest.
- **B3D-WP-03-52**. OWNER ACTION: the Data Lead transcribes each lane's archived outcomes from the BD-115 raw captures into `docs/delivery/archive_drill/<stream_id>.csv`.
- **B3D-WP-03-57**. OWNER ACTION: the owner or counsel records the excluded-terms decision at `docs/delivery/data/terms/<source key>/<terms_sha256>.md`, naming the excluded uses.
- **B3D-WP-03-58**. OWNER ACTION: the Data Lead sets the two LA thresholds in OPEN-DATA-1's query log (plan:11474).
- **B3D-WP-03-59**. OWNER ACTION, only if NRCS publishes none: the Data Lead names a published GeoPackage in a Week-1 manifest row, and BD-101 captures it.

## Check against WP-02

Each overlap below was decided against DRAFT_WP-02 and re-checked against the accepted, registered WP-02 decisions and the live files.

- **B3D-WP-03-09**: B3D-WP-02a-13 (GitReceive token bytes and signature); this row adds only the BootReceipt manifest
- **B3D-WP-03-26**: BD-077's registered GATE-SUB-01 command and BD-750's admit-probe are reused unchanged; no WP-02 text changes, but WP-02 should know that FF-SQL-00 is admitted in WP-03

## Beads outside this lane that decisions touch (for routing)

| Bead | Requests |
|---|---|
| BD-002 | B3D-WP-03-40 |
| BD-004 | B3D-WP-03-40 |
| BD-006 | B3D-WP-03-04, B3D-WP-03-05, B3D-WP-03-23, B3D-WP-03-61 |
| BD-007 | B3D-WP-03-51 |
| BD-010 | B3D-WP-03-25 |
| BD-013 | B3D-WP-03-25 |
| BD-016 | B3D-WP-03-40, B3D-WP-03-45, B3D-WP-03-49 |
| BD-030 | B3D-WP-03-03 |
| BD-058 | B3D-WP-03-45 |
| BD-068 | B3D-WP-03-09 |
| BD-089 | B3D-WP-03-26 |
| BD-135 | B3D-WP-03-25 |
| BD-141 | B3D-WP-03-40 |
| BD-153 | B3D-WP-03-44 |
| BD-155 | B3D-WP-03-44 |
| BD-179 | B3D-WP-03-14 |
| BD-196 | B3D-WP-03-41 |
| BD-199 | B3D-WP-03-41, B3D-WP-03-45 |
| BD-289 | B3D-WP-03-09, B3D-WP-03-10 |
| BD-331 | B3D-WP-03-14 |
| BD-419 | B3D-WP-03-57 |
| BD-420 | B3D-WP-03-46 |
| BD-485 | B3D-WP-03-23 |
| BD-675 | B3D-WP-03-44 |
| BD-907 | B3D-WP-03-46 |

## Dependency edges added

- `BD-113 depends+ BD-089` (B3D-WP-03-26)
- `BD-105 depends+ BD-104` (B3D-WP-03-42)
- `BD-905 depends+ BD-100` (B3D-WP-03-55)
- `BD-118 depends+ BD-419` (B3D-WP-03-57)
- `BD-112 depends+ BD-117` (B3D-WP-03-57)

## Process notes

Scratch, the checking scripts and the sub-agent split are described in DRAFT_WP-00.md under "Process notes". Both
drafts were checked together: every plan edit and bead patch of WP-00 and WP-03 is in one set of apply files, and
`verify_apply.py` checks them as one sequence.
