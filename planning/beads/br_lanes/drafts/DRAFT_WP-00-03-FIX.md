# B3 batch WP-00-03-FIX (WP-00 and WP-03 verify_all fixes)

13 rows, 14 edits, 21 patches, 20 routes. Apply files: EDITS/PATCHES/ROUTE_WP-00-03-FIX.tsv.

B3D-WP-03-43 stays open (owner queue).

## B3D-WP-00-36 (bead-only)

Add `BD-008 depends+ BD-004`. BD-008's `xtask check-registries` compares catalogues for the active allowlist and reads FMT-ALLOW-1's `registries` lists (B3D-WP-00-14), and BD-004 owns FMT-ALLOW-1. Both beads are in WP-00. BD-004 does not reach BD-008, so the edge makes no cycle, and cp.py shows no chain change (M0 40, M1 64, M2 78, M3 84, M4 94).

Reason: check_ancestry (verify_0003/anc.md): BD-008 uses FMT-ALLOW-1 without its owner BD-004 as an ancestor.

Beads: BD-008 depends+ BD-004

## B3D-WP-00-37 (plan+beads)

- Owners: BD-007 owns `registries/hosts.toml` and BD-021 owns FMT-CIRECEIPT-1; their titles now name them. hosts.toml goes to BD-007 rather than BD-021 because BD-007's recorder reads it first (B3D-WP-00-12) and BD-021 already depends on BD-007. The H.1 row's owner moves to match.
- Schemas, appended to §31.10, built only from B3D-WP-00-12 and -22: a §30.6 TOML `[[host]]` row (id, kind, os, arch) and the three FMT-CIRECEIPT-1 line types. Field types follow GateMeasurementRecord (commit, tree, `xtask_sha256`, `cargo_lock_sha256`, host, `exit_code`). The spelling of the closure start and end is unstated and filed as a request.

Reason: check_ownership: hosts.toml and FMT-CIRECEIPT-1 had no owner title and only a prose schema (verify_0003/ownership.md).

Beads: BD-007: title names registries/hosts.toml (lead_patches title); BD-021: title names FMT-CIRECEIPT-1 (lead_patches title)

Requests (unstated, not invented):

- B3D-WP-00-37: the value vocabulary of hosts.toml `os` and `arch` (for example Rust's `std::env::consts` names) is unstated; the schema types them only as strings.
- B3D-WP-00-37: the spelling of a closure's UTC start and end in FMT-CIRECEIPT-1 is unstated (FMT-DRIFT-1's `at` uses RFC 3339 UTC to the second with `Z`); the struct types them as String.

## B3D-WP-00-38 (plan+beads)

BD-016 owns FMT-CROSS-1, and its title now names it. The schema is the §30.5 prose made into a §30.6 TOML fence: one `[[crossing]]` per table row and direction, with `crossing`, `from` and `to` (ClosureId variant names, B3D-WP-00-16), `formats` and `owner`. Its example is the table's first row. BD-117 already reaches BD-016.

Reason: check_ownership: crossings.toml had a prose-only `[[crossing]]` field list and no owner title.

Beads: BD-016: title names FMT-CROSS-1 and registries/crossings.toml (lead_patches title)

## B3D-WP-00-39 (plan+beads)

- BD-627 owns `registries/schedule.toml`, and its title now names it.
- The schema is a §30.6 TOML fence holding only B3D-WP-00-27's keys: seed, runs = 10000, rework_q, default_p50 = 3, default_p90 and `[caps]` agent, owner = 1 and specialist.
- The owner-set values (seed, rework_q, default_p90, the agent and specialist caps) are shown commented out. They are already in B3_OWNER_QUEUE.md, so no value is invented.
- rework_q is the probability B3D-WP-00-27 uses; its TOML encoding is unstated and filed as a request.

Reason: check_ownership: schedule.toml had prose only and no owner title.

Beads: BD-627: title names registries/schedule.toml (lead_patches title)

Requests (unstated, not invented):

- B3D-WP-00-39: the TOML encoding of `rework_q` (a float, or a reduced ratio string like FMT-GATE-1's `alpha`) is unstated.

## B3D-WP-00-40 (plan+beads)

BD-005 owns FMT-LAYERGRAPH-1, because B3D-WP-00-30 gave `--graph` to `xtask check-layers`. Its title and done_when now name it, and BD-024, which stores the graph, already reaches BD-005. The schema is a captioned JSON fence after the layers.toml fence, with exactly B3D-WP-00-30's keys, kinds, `via` values, verdicts, sort order and digest domain.

Reason: check_ownership: FMT-LAYERGRAPH-1 had prose only and no owner title.

Beads: BD-005: title and done_when name FMT-LAYERGRAPH-1 (lead_patches title, done_when)

## B3D-WP-00-41 (bead-only)

BD-019 owns FMT-DRIFT-1 (B3D-WP-00-21), and its title now names it. The DriftRecord struct in §30.6 is already its schema.

Reason: check_ownership: FMT-DRIFT-1 had no owner title.

Beads: BD-019: title names FMT-DRIFT-1 (lead_patches title)

## B3D-WP-00-42 (plan+beads)

BD-004 owns FMT-VERBPLACE-1 (B3D-WP-00-05), and its title now names it. The schema is a §30.6 TOML fence after the §31.9 prose, built from it: one `[[verb]]` per verbs.toml row, sorted by name, with `name`, `milestone` and `built`. BD-302 already reaches BD-004.

Reason: check_ownership: FMT-VERBPLACE-1 had prose only and no owner title.

Beads: BD-004: title names FMT-VERBPLACE-1 (lead_patches title)

## B3D-WP-03-07 (plan+beads)

Held-out selections keep lane option (a), as drafted in WP-00-03: BD-107's sealed VAL split is chosen after import by `fforest-sealer` in main, the private partition stays in sealer custody, and ingest emits public corpora only (already routed to BD-107 in ROUTE_WP-00-03.tsv). For BD-105's rank keys the lead ruled option (b):
- A new INV-SUB-1 crossing, "mill rank key and sealed haul cells", from the sealer (`fforest-gym`, main) to ingest, in the new format FMT-MILLKEY-1. Its S0 schema is `MillRankKey { rank_key: PhiloxKey, haul_cells: Vec<CellId> }`, which holds only what §33.8 step 5 names: Philox rank keys and sealed synthetic haul cells (INV-DATA-7). The schema sits in §27.7, beside the sealer that writes it.
- The file is owned by `fforest-mirror` with mode 0400, so no other account can read it. Step 5's keyed selection runs only as `fforest-mirror`, checked by effective uid (B3D-WP-03-48); any other account refuses 330. Main never receives the key or the private crosswalk.
- BD-041 owns FMT-MILLKEY-1 and builds the S0 type with construction tests. It already builds PhiloxKey and reaches CellId's builder BD-030, and the type is fforest-core public API needed at M0, which WP-01 freezes. BD-041 does not reach the P-8 codec (BD-058), so the P-8 golden goes to the writer, on the B3D-WP-01a-62 pattern.
- BD-080, the sealer interface bead, writes the file and freezes the golden. It reaches BD-041 and BD-058 only through the WP-01 exit, so `BD-080 depends+ BD-059`.
- BD-105 decodes the file against BD-080's golden, so `BD-105 depends+ BD-080`. Neither edge makes a cycle. cp.py with both edges shows no chain change (M0 40, M4 94, BD-114 34, BD-119 34). An edge to the WP-02 exit BD-089 instead would lengthen M4, BD-114 and BD-119 by 3 beads.
- An owner in BD-080 was tried first. check_edges then reported BD-105 (S0) using a format owned in a higher layer. Putting the struct in §33.8 made BD-115, which cites §33.8, need BD-041, and BD-115 has no dependencies. Both choices are avoided here.
- Edits: the §30.5 crossing row, the §33.8 step-5 sentence, the §27.7 bullet with its MillRankKey fence and the P4 register line.

Reason: The lead decided option (b) (WP-00-03-FIX item 5). INV-DATA-7 and §27.7 put seed material under fforest-sealer alone, and §33.8 step 5 needs the key inside the ingest build. INV-SUB-1 had no crossing for it. BD-080 is a named interface bead and BD-059 an exit bead, so both cross-WP edges are allowed.

Beads: BD-107: VAL split selected by the sealer after import (already routed, ROUTE_WP-00-03.tsv); BD-041: owns FMT-MILLKEY-1 and builds MillRankKey (lead_patches title, done_when); BD-080 depends+ BD-059; BD-080: writes the fforest-mirror 0400 file and freezes its P-8 golden (lead_patches done_when); BD-105 depends+ BD-080; BD-105: decodes FMT-MILLKEY-1 and runs step 5 only as fforest-mirror, 330 otherwise (lead_patches done_when); BD-016: crossings.toml gains the row

Requests (unstated, not invented):

- B3D-WP-03-07: how the sealer derives `rank_key` from its seed root and generates the sealed synthetic `haul_cells` (INV-DATA-7) is unstated.
- B3D-WP-03-07: how step 5 assigns a facility to one of the sealed haul cells is unstated; it belongs with B3D-WP-03-43's reachability rule (owner queue).
- B3D-WP-03-07: the file's path (for example under `custody/`, B3D-WP-03-31) and the handoff that leaves the sealer's output owned by `fforest-mirror` at mode 0400 are unstated; the sealer runs as its own OS user.

## B3D-WP-03-65 (bead-only)

The beads that raise the two new codes now cite them by number and name, the form check_xrefs counts:
- BD-112: a tombstoned read refuses 275 SourceRevoked;
- BD-117: opening a withdrawn digest refuses 275 SourceRevoked;
- BD-093: unequal obligations refuse 276 ConflictingSourceObligation, carrying `LicenceJoinError::ConflictingObligation { source_id }` (B3D-WP-01a-04).

Reason: check_xrefs check 4: FFOREST-REF-275 and 276 were cited only by their register rows (verify_0003).

Beads: BD-112, BD-117: cite 275 SourceRevoked; BD-093: cites 276 ConflictingSourceObligation (lead_patches done_when)

## B3D-WP-03-66 (plan+beads)

Both used types are now defined in the §33.4 fforest-core::data_contract block.
- `pub enum LicenceJoinError { ConflictingObligation { source_id: String } }` goes beside LicenceSet, as B3D-WP-01a-04 states it; BD-030 builds it with the join, and callers surface it as 276.
- `pub struct PromoteReceipt { format_id: String, digest: Digest32, staged_path: String, promoted_path: String, checks: Vec<String> }` goes at the end of the block (FMT-DATASRC-1, B3D-WP-03-49). digest is the root digest the entry installs under, and checks lists the passed checks in order. BD-117 builds it.

Reason: check_types: LicenceJoinError (§33.6) and PromoteReceipt (§30.5) were used but never defined (verify_0003/types.md).

Beads: BD-030: builds LicenceJoinError with the join (B3D-WP-01a-04); BD-117: builds PromoteReceipt

Requests (unstated, not invented):

- B3D-WP-03-66: the spelling of each G-XCHG check name in PromoteReceipt.checks is unstated.

## B3D-WP-03-67 (plan+beads)

BD-113 owns FMT-FSQL02-1 (B3D-WP-03-59), and its title now names it; BD-905 reuses it and depends on BD-113. The schema is a rust fence at the end of §30.11. It holds the storage-class tag enum and the framing rules the bullet already states, and adds nothing else.

Reason: check_ownership: FMT-FSQL02-1 had prose only and no owner title.

Beads: BD-113: title names FMT-FSQL02-1 (lead_patches title)

## B3D-WP-03-68 (plan+beads)

BD-117 owns FMT-DATATOMB-1, because its `data exchange withdraw` appends the lines (B3D-WP-03-57). Its title now names the journal, and BD-112 depends on BD-117. The schema is a field table after the §33.10 table, listing exactly B3D-WP-03-57's six fields. Fields whose type is unstated are left untyped and filed as requests.

Reason: check_ownership: FMT-DATATOMB-1 had prose only and no owner title.

Beads: BD-117: title names FMT-DATATOMB-1 (lead_patches title)

Requests (unstated, not invented):

- B3D-WP-03-68: FMT-DATATOMB-1 leaves open whether `seq` starts at 0 or 1, the types of `cause` and `at`, and the P-8 spelling of `target`'s two forms (source id; format id plus digest).

## B3D-WP-03-69 (bead-only)

BD-090 owns FMT-COVMASK-1 (B3D-WP-03-19), and its title now names it. CoverageMask in §33.4 is already its schema.

Reason: check_ownership: FMT-COVMASK-1 had no owner title.

Beads: BD-090: title names FMT-COVMASK-1 (lead_patches title)
