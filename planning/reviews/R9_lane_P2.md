# R9 lane P2: report (2026-11-29)

**Part file.** `plan_parts/P2.md` went from 170,531 to 173,516 B, net **+2,985 B** (cap +3 KB).
- The baseline is backed up at `$BUILD_SSD/tmp/r9_P2/pre/P2.md`.
- Every edit was an exact Python replacement that asserted its old text occurs once
  (`$BUILD_SSD/tmp/r9_P2/scripts/apply2.py`, plus four follow-up exact replacements).
- Each line is ≤ 118 characters, and no added line splits a backtick span.

**Bead files.**
- `beads/patches_R9_P2.tsv` has 17 rows.
- `beads/beads_R9_P2.tsv` adds three beads: BD-880 (WP-08), BD-881 (WP-07) and BD-882 (WP-07). BD-883 and BD-884 are
  unused.

**Repro.** I added no derived numbers, so there is no repro script. The one new quantitative statement, that
adding ln 2 to a cloglog intercept doubles the cumulative hazard, is an identity:
−log(1−p) = exp(η + ln 2) = 2·exp(η).

## 1. Items

| Row | Item | Defect | Fix | Locations (P2.md, new lines) | Beads | Net B |
|---|---|---|---|---|---|---|
| 3 (D3) | FMT-FCST-1/2 bytes | The boot-chain `record` "uses the FMT-FCST-2 keys and encodings", but no text gave them. | New §10.6 bullet **FMT-FCST-1/2 and P-8 forms** (details below the table). It also absorbs FMT-FORECASTER-1's two v1/v2 sentences. | 1032–1041 | BD-277, BD-116, BD-289 | +919 |
| 3 (D3) | One `Ratio` form | Ratio was written as a "ratio string" in TOML and §7.4, and as P4's "reduced ratio pairs". | One form everywhere, P-8 and §30.6 TOML alike: the lowest-terms string `"num/den"`; any other spelling refuses 218. Pointers: the §8.4 `Ratio` comment ("form §10.6") and §7.4 FMT-REFCLASS-1 eps ("a §10.6 `Ratio` string"). P4's FMT-SEALED-CLASS-1 is a handoff. | 158, 397 | BD-032 | +15 |
| 3 (D3) | FMT-BOOTCHAIN-1 cites §10.6 | Payload pointed at text that did not exist, and the codec bead BD-277 sits downstream of BD-116. | Three changes (below the table): BD-116's goldens now fix the bytes, BD-289 checks and maps them on import, and FMT-SETTLE-2 adopts the §10.6 forms. | 1105–1116, 1122, 1182, 1046–1047 | BD-116, BD-277, BD-289 | +28 |
| 2 (D2) | Snapshot record kind and witness | The §12.4 snapshot event had no `RecordKind`. Ingest (no ledger) was said to stage the witness. | `RecordKind::SnapshotImport /* CELL-FCST */`. `Snapshot.witness: Option<WitnessDigest /* FMT-WITNESS-1 */>`. New bullet **FMT-SNAP-1 import (BD-880)** (flow below the table). | 1525, 1547, 1626–1630 | BD-880 (new), BD-037, BD-060, BD-281 | +538 |
| 5 (D1) | Sealed replay | §12.6 said "the sealer returns only the result for sealed worlds", which implied a forwarding call that §27.7's four-call socket lacks. | New bullet **Sealed replay runs in service**: the sealer replays at finalization and adds no socket call or BD-865 frame. A signed §27.7 `status` head means every replay matched; otherwise `status` refuses 219 with no kernel, class or sealed byte. A sealed certificate's `ledger replay` returns that result; after close, §27.16's retired seeds allow ordinary replay. The split `fforest ledger replay` span is mended. | 1758–1764 | BD-082, BD-067 | +374 |
| 13 (D7) | Challenges, foil, scored quantity, freeze order | The challenges were names only, the foil and the quantity scored at J had no spec or owner, and the freeze bead BD-292 descended from BD-260. | GATE-CAL-01 now ranges over typed challenges and targets frozen by BD-292 (details below the table). BD-882 owns the challenges and targets; BD-881 owns the foil. | 1243–1264 | BD-292, BD-299, BD-260, BD-881 (new), BD-882 (new) | +1,224 |
| savings | Duplicated restatements and broken lines | — | Three cuts (below the table); no requirement, number or fixture was cut. | 1679, 1696, 1730, 10 sites | — | −113 |

**Row 3, the §10.6 bullet.**
- A `ForecastRecord` body is P-8 JSON (§30.6). `ForecastId` is BLAKE3 derive-key `FMT-FCST-2` (v1 `FMT-FCST-1`) over
  its bytes. v1 differs only in the author-based `segment`.
- The general P-8 DTO forms are:
  - a struct is an object of every field, with `None` as `null` (`Support` and `SegmentKey` follow this);
  - a one-field tuple struct is its inner value;
  - a unit variant is its name;
  - any other variant is a one-key object (external tag) from its name to its field object, value or value array;
  - `Vec`, tuples and arrays keep their order, and sets ascend by `Ord`;
  - digests, `Sha256`, bytes and their newtypes are lowercase hex, `Fips` is its digits, and `ForestTime` is i64 µs.
- Examples:
  - `Representation`: `{"Closed":{"Normal":{"mu":10,"sd":2}}}`;
  - `ScoringRule`: `{"Interval":{"level":"4/5"}}` or `"LogDiagnostic"`;
  - `Interval<ForestTime>`: `{"hi":20,"lo":10}`.

**Row 3, the FMT-BOOTCHAIN-1 changes.**
- BD-116's goldens fix the §10.6 bytes, and BD-277's codec must reproduce them.
- On import, BD-289:
  - refuses 218 for a record that re-encodes to other bytes;
  - maps baseline line digests to ForecastIds.
- The late-witness clause now cites INV-FCST-1.
- `BootRecord` and the §10.9 `<f>` cite §10.6.
- FMT-SETTLE-2 now persists "in §10.6 P-8 forms" and keeps its slot `kind` override. This drops its restated
  "canonical JSON" and "raw digests are lowercase hex" clauses.

**Row 2, the import flow.**
1. Ingest stages the §10.6 P-8 `Snapshot` with `witness` null and emits only its SnapshotId (derive-key `FMT-SNAP-1`).
2. Main recomputes the id and runs §33.9's checks.
3. Main appends `SnapshotImport` to `CELL-FCST`, with the CAS root as its body. A repeated id dedupes.
4. Main witnesses that head as FMT-WITNESS-1, with `manifest` = SnapshotId, committed as a `Witness` record.
5. Reads join the receipt digest as `Snapshot.witness`.

**Row 13, the GATE-CAL-01 changes.**
- GATE-CAL-01 now ranges over `CalChallenge` and is scored on `CalTarget` at J. BD-292 freezes R, the challenges,
  targets, nulls and both arms as a §10.6 P-8 plan in CAS before BD-260 draws a world.
- The rust block (K4 `verify::forecast`) is DESIGN:
  - `CalChallenge { Mortality { hazard: Ratio /* 2 */ }, HaulShock { cost: Ratio /* 5/4 */ }, MillClosure }`;
  - `CalTarget { MortalityVolume, Stumpage }`;
  - each challenge holds from the start of period 13 through period 24.
- The challenges:
  - **Mortality** adds ln(hazard) to the true growth member's cloglog mortality intercept.
  - **HaulShock** multiplies every §19.9 `HaulArc.cost`.
  - **MillClosure** closes the largest-capacity sawtimber node, ties broken by raw `MarketNodeId`.
- The targets:
  - **MortalityVolume** (green t) is scored for Mortality.
  - **Stumpage** (volume-weighted pine sawtimber, $/green t, net of haul to the best open mill) is scored for the
    other two.
- Arms: each registers one-slot-ahead `ForecastRecord`s scored by `Interval` 4/5.
  - The stack is §7.4 L0–L5.
  - The foil is one untempered posterior (η = 1, h₀ = 0, no L3 or L5), with a central 80% interval.
- "R is fixed before the run" now lives in the freeze.

**Savings.**
- I merged the single-entry `RatePathId` and `MemberId` typed-id rows into their neighbours (−30).
- INV-LEDGER-1 dropped "staged and retained roots pin their CAS dependencies (§12.4)", which §12.4 Segment commit
  already states (−63).
- I joined ten mid-sentence broken lines with no word changes (−20). They are ADR-CLAIM-04, §8.4 rounding, §8.5,
  ADR-SUP-01, §9.4, ADR-FCST-02, ADR-FCST-05, ADR-LEDGER-04, ADR-DET-01 and ADR-DET-02.

**Total.** Net B sums to +962 (row 3) + 538 + 374 + 1,224 − 113 = **+2,985**.

**done_when lengths after patches** (all ≤ 800):

| Bead | Length |
|---|---|
| BD-032 | 683 |
| BD-037 | 627 |
| BD-060 | 539 |
| BD-067 | 308 |
| BD-082 | 385 |
| BD-116 | 785 |
| BD-277 | 643 |
| BD-281 | 749 |
| BD-289 | 798 |
| BD-292 | 654 |
| BD-880 (new) | 666 |
| BD-881 (new) | 655 |
| BD-882 (new) | 742 |

**DAG after the patches.**
- BD-292 drops BD-269, and BD-299 gains BD-292. BD-292 is therefore an ancestor of BD-260 through the WP-08 exit,
  with no cross-WP warning.
- BD-260 gains BD-881 and BD-882 (P4 separately adds BD-237).
- BD-281 gains BD-880, and BD-037 gains BD-058.
- BD-116 has no FMT-FCST codec ancestor and needs none. It writes with a stdlib writer from the §10.6 text, and
  BD-277, a descendant, reproduces its goldens.
- Milestones: BD-880 is M0 (under BD-281 → BD-289 → BD-330). BD-881, BD-882 and BD-292 are M1.

## 2. D0 requirements and producers

| # | Requirement added | Producer (location) |
|---|---|---|
| 1 | §10.6 P-8 DTO forms for FMT-FCST-1/2 | BD-116 writes and freezes the goldens; BD-277 codec reproduces them byte for byte (both patched) |
| 2 | The single `Ratio` string form, including TOML | BD-032 (patched: parse and print only `num/den`, else 218); P4 FMT-SEALED-CLASS-1 (Handoff H1) |
| 3 | Boot records re-encode to identical §10.6 bytes; baseline lines map to ForecastIds | BD-289 (patched) |
| 4 | FMT-SETTLE-2 uses the §10.6 forms | Its existing writer (WP-08 settlement) on BD-058's P-8 codec; the slot `kind` override is unchanged |
| 5 | `RecordKind::SnapshotImport` | BD-060 (patched: goldens round-trip every §12.4 RecordKind) |
| 6 | `Snapshot.witness: Option<WitnessDigest>`; SnapshotId excludes the witness | BD-037 (patched; depends+ BD-058); `WitnessDigest` is an existing BD-030 typed id |
| 7 | Main-side import: recompute, §33.9 checks, CELL-FCST record, FMT-WITNESS-1 receipt | BD-880 (new, WP-08; deps BD-277, BD-068) |
| 8 | Ingest stages with witness null and emits only the SnapshotId | P5 BD-108 (already in `patches_R9_P5.tsv`); P5B §33.9 wording (Handoff H4) |
| 9 | Resolutions read imported snapshots | BD-281 (patched; depends+ BD-880) |
| 10 | Sealed replay in service, reported through `status` only | P4 §27.7 (already present in P4.md at P4:332–334); P4 BD-237 (already patched by P4); M0 test BD-082 (patched); BD-067 wording (patched) |
| 11 | Typed challenges, targets and arms frozen before the campaign | BD-292 (rewritten done_when; depends- BD-269); BD-299 depends+ BD-292 |
| 12 | Challenges applied as §27.6 conditions; targets computed per slot | BD-882 (new, WP-07); P4 §27.6 `MisspecKind::{MortalityHazard, HaulCost}` (already in P4.md at P4:133 and P4:312–313); P4 BD-235 (Handoff H2) |
| 13 | Single-global-posterior foil arm | BD-881 (new, WP-07; deps BD-236, BD-299) |
| 14 | BD-260 runs the frozen plan | BD-260 depends+ BD-881, BD-882 (mine); its done_when is in P4's patch file (already present) |

## 3. Handoffs

I checked these against the files at 00:16 on 2026-11-29. Items marked "present" need no further action.

**P4.**
- **H1 (needed), §27.6 FMT-SEALED-CLASS-1** (P4.md line 286). Replace "uses named fields, external variant tags and
  reduced ratio pairs" with "uses §10.6 P-8 forms (named fields, external variant tags, `Ratio` strings)".
- **H2 (needed), BD-235 done_when**, appended. Exact text: "MortalityHazard and HaulCost conditions round-trip in
  FMT-TRUTHFAM-1 and FMT-SEALED-CLASS-1 with §10.6 Ratio strings; BD-882 applies them from `from`."
- **H3 (present).** Three pieces are already in place and agree with P2:
  - §27.7 sealed in-service replay (P4:332–334);
  - `MisspecKind::{MortalityHazard, HaulCost}` and the "Calibration challenges (BD-882)" bullet (P4:133, 312–313);
  - §27.20's freeze sentence (P4:867–869).

  BD-237 and BD-260 are patched in `patches_R9_P4.tsv`. Keep `MortalityHazard.scale` = §10.9 `hazard` (2) and
  `HaulCost.factor` = §10.9 `cost` (5/4), with `from` = the start of period 13.

**P5.**
- **H4 (wording), P5B §33.9 "Capture and settlement"** (P5B ~571–576). Make two replacements:
  1. Replace "it emits the bundle digest and no witness" with "it emits the bundle's SnapshotId (P2 §12.4) and no
     witness".
  2. Replace "appends the P2 §12.4 snapshot record and witnesses that digest as FMT-WITNESS-1" with "appends P2
     §12.4's `SnapshotImport` record to `CELL-FCST` and witnesses the SnapshotId as FMT-WITNESS-1".
- **H5 (beads).** Make two replacements in your patch rows:
  1. In BD-422, replace "appends the §12.4 snapshot record and computes its FMT-WITNESS-1 receipt over the FMT-SNAP-1
     digest" with "runs BD-880's §12.4 import (SnapshotImport record, FMT-WITNESS-1 receipt over the SnapshotId)".
  2. In BD-108, replace "BD-422's main import witnesses it" with "BD-880's main import witnesses it".

  BD-880 is an ancestor of BD-422 through BD-299. It is a descendant of BD-108, so the BD-108 reference is a consumer
  note.
- **H6 (present), P5A §30.5 INV-SUB-1 row.** The FMT-SNAP-1 row ("no witness (main's FMT-WITNESS-1 at import)") already
  agrees.

**Lead.**
- **H7.** No App. H or README row is needed:
  - I added no FMT id.
  - The FMT-SNAP-1 register row is unchanged, so H.2 regenerates as before.
  - BD-292 reaches BD-260 through the WP-08 exit, not as a named interface.

## 4. Checks

`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r9_P2/verify`, last run 2026-11-29 ~00:16:

| Check | Result |
|---|---|
| assemble --out / --check | problems=0 / problems=0 |
| gen_registers | problems=0 |
| check_xrefs | xref problems=0 |
| repro scripts (r4–r9, appendix_d) | drift=0 except `r6_P3AC_checks.py` drift=1 (see below) |
| check_types | undefined=0 (defined 3,145, used 2,619) |
| gen_beads | exit 0; 615 beads, 1,971 edges (other lanes' beads move this count), 0 cycles; warnings 0 |
| check_ancestry | candidates=0; ambiguous owners=0 |
| check_edges | candidates=0. A first run showed 3 layer candidates, caused by my `fforest-verify::forecast` home comment in §10.9; it now reads `// K4 verify::forecast`. |
| check_ownership | candidates=0 (crate 0, verb 0, registry 0, layer 0) |
| check_idrefs (advisory) | My beads' descendant references are consumer or forward-note only (BD-116→BD-277, BD-292→BD-260, BD-880→BD-281/BD-422, BD-882→BD-260, BD-067→BD-082) |
| P2 lines ≤ 118; no split backtick span | 0 long lines; 0 odd-backtick added lines |
| done_when ≤ 800 | all 13 touched or new rows (largest BD-289 798) |
| P2.md bytes | 170,531 → 173,516 (+2,985) |
| **VERIFY** | **1 check not clean: another lane's in-progress edit** |

**The one failure** is `r6_P3AC_checks.py` drift=1, `[DRIFT] P5 handoff: FS-16/FS-17 cards name the decision they
change (§32.5)`.
- The check requires `p3a.count("§32.5 downstream") >= 2`, and `plan_parts/P3A.md` currently has 1.
- P3A.md was last modified at 00:15 by the P3A lane.
- It touches no P2 file or bead. I did not edit it.

R9 LANE P2 DONE planning/reviews/R9_lane_P2.md
