# R9 lane P5

Scope: `planning/plan_parts/P5A.md` (§30–32, §34) and `planning/plan_parts/P5B.md` (§33, App. E and F), plus
`planning/beads/patches_R9_P5.tsv` (11 rows) and `planning/beads/beads_R9_P5.tsv` (BD-905, BD-906, BD-907). Decisions
applied: D0, D2, D4, D8, D9 and D11. Ids BD-908 and BD-909 are unused.

## 1. Items

| Row | Defect | Fix | Locations | Beads | Net bytes |
|---|---|---|---|---|---|
| 2 (D2) | Ingest staged a witness (`--anchor rfc3161\|git`, "witness in the bundle") that it cannot compute without a ledger; the §30.5 snapshot crossing did not say who witnesses | Ingest stages FMT-SNAP-1 and emits its SnapshotId (P2 §12.4) with no witness. At import, main runs the §33.9 checks, appends P2 §12.4's `SnapshotImport` record to `CELL-FCST` and witnesses the SnapshotId as FMT-WITNESS-1 (GitReceive until OPEN-AUTH-10). A late import raises only the witnessed bound, not First. The §30.5 row now reads "no witness" and cites P2 §12.4 and §33.9 | P5A §30.5 INV-SUB-1 snapshot row; P5B §33.7 snapshot verb row (`--anchor` removed); P5B §33.9 "Capture and settlement" | BD-108, BD-098, BD-422 (patched; BD-422 runs BD-880's import, BD-108 notes it as consumer, per P2 H5); BD-880 (P2) is the import producer and an ancestor of BD-422 via BD-299 | +186 |
| 3 (D4) | KILL-SUB-FSQL's fallback had no bead; FSQL-02's table scope and cell extraction were undefined (REAL inexact); no owner for the sqlite3 pin; 553 named only GIS and FVS | New M0 fallback bead BD-905: the pinned sqlite3 exports in-scope tables as RFC 4180 CSV, read through quarantine as `Transferred` rows with rows_dropped = 0. Scope is every `sqlite_schema` table except `sqlite_*` and GPKG R-tree indexes with their `_node`, `_parent` and `_rowid` shadows. Cells are `quote(x)`, and REAL is `'F' \|\| hex(ieee754_to_blob(x))`, so every value is exact. BD-113 owns the sqlite3 pin (version, binary digest, built-in `ieee754_to_blob`; else 526). sqlite3 truncation or timeout is 553, and fsqlite truncation counts as a mismatch. FMT-DIALECT-1 gains `cells = plain \| sqlite-literal`. 553 now covers the pinned sqlite3. The Fail closes only when BD-905 passes | P5A §30.11 gate row, new "FSQL-02 scope and cells" bullet, KILL-SUB-FSQL bullet; P5B §33.4 dialect TOML `cells`; P5B §33.6 553 row; P5B 553 register row | BD-905 (new, WP-03, M0, under BD-119); BD-113 done_when `*`; BD-119 depends+ BD-905 | +683 |
| 14 (D8) | §34.2 said "re-pin through GATE-SUB-02" next to the `f32c64a610…` capability reading, which read as BD-502 re-pinning | BD-751 and BD-502 assert the FaPin manifest at FF-FA-00 and re-pin nothing. The P-10 re-pin to `f32c64a610…` or later carries its own manifest through GATE-SUB-02, with a same-build GATE-FA-01 record and every old Sent/Unknown slot reconciled first. The ADR-FA-05 529 restatement now points to P-10 | P5A §34.2 ADR-FA-05 and the bullet after it | BD-751 (already records the manifest at FF-FA-00); BD-502 patched by P3BC (patches_R9_P3BC.tsv rows 10–12) | +77 |
| 15 (D9) | GATE-CARD-01b had nowhere legal to run (FrankenSim never enters main; worker deps reach only S0/K0); no INV-SUB-1 row; `fs-matdb-store` query and "equals" undefined; `BD-781` unrelated | The worker emits FMT-CARDPARITY-1 (§32.13 struct, P-8 JSON, BLAKE3 derive-key digest), promoted via INV-SUB-1 `worker-fsim → main`. The bullet defines the store query: `MaterialStore::open(":memory:")`, `ingest_bundle` and `seal_corpus`, then `properties_of`/`load_pack` (cited by line). Law points are 10³ evenly spaced M per complete species over validity ∩ domain, ends included. `xtask cards parity` (T layer, main) compares the table with the §32.5 reader and analogues at the same CardPin. Equality per field: keys byte-equal, one per side, none missing or extra; unit maps exactly to `MeasUnit`; values, knots and bounds bitwise when the source unit is unscaled, else ≤ 10⁻¹⁵·max(\|a\|,\|b\|); law points ≤ 10⁻¹²·max. 534 extends to the table's rev, worker digest and card pin. The BD-781 edge is replaced: the comparison no longer needs a K0 reader inside the worker, and BD-467 reaches the reader (BD-449) through BD-906 | P5A §30.5 new INV-SUB-1 row; §32.11 534 row; §32.13 gate row, new parity bullet and struct block; PART-REGISTERS FMT-CARDPARITY-1 row | BD-906 (new, WP-14, M2); BD-467 done_when `*` and depends+ BD-906; BD-117 done_when (membership of the new crossing, 2 rows) | +1,536 |
| 18 (D11) | REIT-MACRO-CHECK had no capture bead and no ancestor of BD-214 | New §33.8 paragraph covers each WY and RYN 10-K, and each PCH 10-K filed before 2026-01-30, whose fiscal year has a pinned TTPT issue. Each is captured as FMT-SNAP-1 on stream `us.sec.10k.south` (release = accession; a 10-K/A is Restated, 270). The Southern-segment $/t and tons per product with sale basis (P3B §17.5's inputs) enter as a csv FMT-DIALECT-1 transcription citing accession and table. Each cell becomes a facts-only T3 `Claim` only once matched in the snapshot text (264 on raw export). The MVC-1 role cell's "M2+ REIT macro check" restatement was removed, since the new paragraph is now the canonical statement | P5B §33.8 (MVC table, new paragraph) | BD-907 (new, WP-06, M2); BD-214 depends+ BD-907 | +473 |
| 23 | ADR-SUB-01 *Why* gave one reason | Second reason: per-dependency postures fix what admission reads (§30.4), so a sibling move fails one row, not every build | P5A §30.3 ADR-SUB-01 | none | +113 |
| Payment | ADR-SUB-05 restated its own title ("follow P4 §29.3 ADR-SURF-02") | Kept the title as the one statement; the body keeps only the closure facts | P5A §30.3 ADR-SUB-05 | none | −68 |

Net across the two part files: +3,000 B (≤ +3 KB). No requirement, number or fixture was cut. My own additions were tightened
in place and two restatements were removed (ADR-SUB-05 body; MVC-1 "M2+ REIT macro check").

## 2. D0 requirements and producers

| Requirement added | Producer |
|---|---|
| FSQL-02 scope: user tables only, without `sqlite_*` and GPKG R-tree indexes and shadows (§30.11) | BD-113 done_when (fixture `fsql_scope_mini`: planted sqlite_stat1 and rtree tables stay out) |
| Cell rendering `quote(x)`, with REAL as `'F' \|\| hex(ieee754_to_blob(x))`; fsqlite renders the same way | BD-113 (both gate sides; REAL 0.1 bit for bit); BD-905 (export side) |
| sqlite3 FF-ORA pin owner: version, binary SHA-256, built-in `ieee754_to_blob`, else 526; unpinned → Pending | BD-113 done_when |
| 553 for sqlite3 exit, timeout or truncation; fsqlite truncation counts as a mismatch | BD-113, BD-905; the canonical row in P5B §33.6 is round-tripped by BD-092 |
| FMT-DIALECT-1 `cells = plain \| sqlite-literal` | P5B §33.4 TOML; the reader is built by BD-905 (missing row 260), on BD-097's dialect registry (BD-905 depends on BD-097) |
| KILL-SUB-FSQL fallback: CSV export through quarantine, `Transferred`, rows_dropped = 0 (261), counts and hashes equal to the gate's sqlite3 side | BD-905 (fixture `fsql_fallback_mini`), M0 under BD-119 → BD-330 |
| A KILL-SUB-FSQL Fail closes only when BD-905 passes | BD-113 done_when; P6_lead §36.1 (PL) already states it |
| FMT-CARDPARITY-1 format (`CardParityTable`, `CardParityRow`, law tuples; P-8 JSON; derive-key digest) | P5A §32.13 struct and register row; BD-906 (codec goldens, worker emitter) |
| INV-SUB-1 `worker-fsim → main` crossing for the claim table | P5A §30.5 row; BD-117 (allowlist membership through `data exchange promote`, patched) |
| Store query and 10³ law points per complete species | BD-906 worker subcommand |
| Per-field equality rules and the failing-field list | BD-906 `xtask cards parity` (fixtures `card_parity_mini`, 1-ulp pass, wrong unit, 10⁻¹⁴ scaled miss, duplicate, missing or extra key, 10⁻¹¹ law miss); BD-467 gate record |
| 534 on the table's FrankenSim rev, worker digest or card pin | P5A §32.11 row; BD-906 fixture |
| Ingest emits the FMT-SNAP-1 digest with no witness; `--anchor` removed | BD-108 (verb), BD-098 (receipts), BD-422 (patched) |
| Main witnesses at import: SnapshotImport + FMT-WITNESS-1 over the SnapshotId | P2 §12.4 "FMT-SNAP-1 import" and BD-880 (P2; an ancestor of BD-422 via BD-299); BD-068 (receipt format) |
| REIT-MACRO-CHECK capture: resolver row, per-filing snapshots, 270 on a 10-K/A, csv transcription, Claim only once matched, 264 | BD-907 (planted 10-K/A fixture); SEC mirror contact through BD-098's owner-set FMT-MIRROR-ID-1 rows (unset → Pending/268) |
| Bridge inputs and window ($/t and tons per product with sale basis; fiscal years with a pinned TTPT issue) | P3B §17.5 10-K bridge and BD-214 (P3BC patch cites BD-907) |
| FaPin manifest asserted at FF-FA-00 with no re-pin; a later re-pin is a separate GATE-SUB-02 step | BD-751 (records the manifest at FF-FA-00); BD-502 (P3BC rows 10–12); P3C §25.1 agrees |

## 3. Handoffs

No other lane needs to make an edit for these rows. What I checked, as of this lane's last verify:

- **P2.** Nothing is open. Its hand-offs to this lane are applied:
  - H4 is in P5B §33.9: ingest emits the bundle's SnapshotId (P2 §12.4), and main appends `SnapshotImport` to
    `CELL-FCST` and witnesses the SnapshotId as FMT-WITNESS-1.
  - H5 is applied inside my own BD-422 and BD-108 patch rows, so their `old` texts still match. BD-422 now "runs
    BD-880's §12.4 import (SnapshotImport record, FMT-WITNESS-1 receipt over the SnapshotId)". BD-108 now says
    "BD-880's main import witnesses it".
  - §12.4 types `Snapshot.witness` as the FMT-WITNESS-1 receipt digest.
  - BD-880 is an ancestor of BD-422 through BD-299 and a descendant of BD-108, so check_edges reports no cite
    candidate.
- **P3BC.** Nothing is open:
  - BD-502 is patched to assert the manifest at `b91345bc…` with no re-pin, and P3C §25.1 agrees with P5A §34.2.
  - P3B §17.5's bridge inputs match BD-907 and the §33.8 paragraph. Both use per issuer, fiscal year, Southern
    segment, and $/t and tons per product with sale basis, over fiscal years with a pinned TTPT issue.
  - The P3BC patch to BD-214 cites BD-907.
- **PL.** Nothing is open. P6_lead §36.1 states that a KILL-SUB-FSQL Fail closes only when BD-905 passes.
- **Other lanes.** Earlier runs of `verify_all` failed only on other lanes' mid-edits, all since settled:
  - `r6_P3AC_checks.py` on P3A.md's `§32.5 downstream` count;
  - check_edges and check_ancestry on P2 §10.9 and on P3A's new BD-885–887;
  - a gen_beads cross-WP warning on BD-638 → BD-887.

  I touched none of their files. The final run is clean.
- **Lead.**
  - H.2 is generated from the part registers, so the new FMT-CARDPARITY-1 row needs no action.
  - On D9's "BD-781 edge": BD-781 was never in BD-467's depends. The R8 finding was that the worker's reader is K1
    until BD-781's M2 move. The comparison now runs in main (`xtask cards parity`, T layer) over the worker's
    table, so neither BD-467 nor BD-906 needs BD-781. Neither has it as an ancestor.

## 4. Checks

| Check | Result |
|---|---|
| `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r9_P5/verify` | `VERIFY: clean`. assemble and check 0, gen_registers 0, xrefs 0, every repro drift 0, check_types undefined 0, gen_beads 618 beads, 1983 edges, 0 cycles, 0 warnings; ancestry 0, edges 0, ownership 0 |
| Bytes, P5A.md | 105,212 → 107,432 (+2,220) |
| Bytes, P5B.md | 118,857 → 119,637 (+780) |
| Net plan prose | +3,000 B (cap +3 KB) |
| Bead files (new, not plan prose) | patches_R9_P5.tsv 3,612 B (11 rows); beads_R9_P5.tsv 2,889 B (3 beads) |
| done_when ≤ 800 chars | BD-113 800, BD-905 796, BD-906 795, BD-907 800, BD-467 549, BD-098 559, BD-108 597, BD-117 615, BD-422 537 |
| Milestones | BD-905 M0 (BD-119 → BD-330); BD-906 M2; BD-907 M2 (both under BD-348) |
| Ancestry | BD-905 ∈ anc(BD-119); BD-906 ∈ anc(BD-467); BD-449 ∈ anc(BD-906); BD-907 ∈ anc(BD-214); BD-880 ∈ anc(BD-422); BD-781 ∉ anc(BD-467) |
| Cross-WP edges | BD-905 → BD-113/BD-097 (WP-03), BD-906 → WP-14 and BD-061 (named interface), BD-907 → BD-119 (exit); gen_beads warnings 0 |
| Changed non-table lines ≤ 118 chars; no backtick span split | 0 over; 0 odd-backtick lines among the changed lines |
| Edits | exact-match replacement only, on my two parts; bead TSVs generated by `$BUILD_SSD/tmp/r9_P5/write_beads.py` |
| Deletions | none; all scratch is under `$BUILD_SSD/tmp/r9_P5/` (pre-edit backups in `pre/`) |

R9 LANE P5 DONE planning/reviews/R9_lane_P5.md
