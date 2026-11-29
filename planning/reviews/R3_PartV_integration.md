# R3 Part V integration (P5A §30–§32, §34; P5B §33, App. E–F)

Input: `R3_cod_PartV.md` (GPT; 16 changes, +2,214 B against the extract). Each diff was mapped by exact text onto
P5A/P5B (`R3_inputs/R3_PartV.md` line ranges matched once; one line differed only by the P00-C04 citation). Lead
rulings in `R3_RULES.md` §5 applied: Part V ceiling **+9 KB**, and P5B §33.8 is the single home of the S0 mill DTOs
with the change-1 field names kept exactly (no renames, so no P3B rename items).

## Result

| Measure | Value |
|---|---|
| P5A | 82,486 → 88,538 B (+6,052) |
| P5B | 106,137 → 108,979 B (+2,842) |
| **Net** | **+8,894 B against the +9,000 B (+9 KB) ceiling**; +128 lines |
| `gen_registers.py planning/plan_parts --out /dev/null` | problems=0 (1,213 ids) |
| `assemble_plan.py --check` | problems=0; plan-wide size warning: prose 11,019 lines (cap 11,000), 995,471 B (cap 1,000,000) |
| `check_xrefs.py --plan $BUILD_SSD/tmp/r3p5i/plan.md` | xref problems=0 overall, 0 for Part V |
| `planning/repro/p5_r3_numbers.py` | 14/14 PASS (problems=0) |
| `planning/repro/p5_r3_sibling_audit.py` | 75/75 PASS (problems=0), git objects only |
| ADRs checked | **35/35** (SUB 10, SCOPE 4, LIFT 3, FSIM 6, FA-05, UA-01, DATA 10): each has a decision, a *Why* and a reason for every rejected item |
| Beads checked | **118/118** beads whose title or done_when cites §30–§34 or App. E/F: every FFOREST-REF, GATE, FMT, INV, UA and OPEN id they name resolves in the assembled plan (the review's sweep scope also counted BD-052) |

## Dispositions

| # | Change | Disposition | Reason and modification |
|---:|---|---|---|
| 1 | S0 mill wire types | Agree wholeheartedly | Breaks the S0→K→M2 cycle (probe BD-105); FMT-MILLU-1 crossing row added (§30.5). Kept the lead's exact field names. Restored the `registries/mill_events.toml` home of FMT-MILLEVT-1 and the split-band rationale (E[u] = 1; no draw within ±2%; 13.3%/mill, 51.1%/5 mills under the continuous band re-derived). |
| 2 | material-tsv-v1 grammar and typed claims | Agree somewhat | Grammar now in the plan (probe BD-449), checked against `matdb_pack.rs` at `f2cc89fb85` and an inventory of all 35 species packs + EMC (headers v1/v3, source v1, five record forms, 7/9/7/6/5 fields, 15 units, only `unstated`, `constant`/`linear`). Corrected where the review disagreed with upstream: −0 is **refused** (`negative_zero`), not normalized; a missing uncertainty is **refused** (`missing_uncertainty`), not defaulted; added the 10⁶ curve-knot limit; removed `|` inside a table cell that split the row. Restored the Sitka (`properties.tsv:49,61,64`, `manifest.tsv:10`), `wood_moisture.rs:809–815` and `registries/card_conventions.toml` anchors. |
| 3 | FMT-SURF-1 framing | Agree wholeheartedly | Probe BD-464: version, UnitRef, derive_key, framing, 218/533/534. KAT `surface_2x2` re-derived (3 at (½,½); clamp (0,½)). |
| 4 | Capture and settlement | Agree wholeheartedly | Probe BD-432 (main-closure orchestrator over WP-08). KAT `campaign_two_blocks` re-derived (0 then 1). |
| 5 | Provenance and quarantine homes | Agree wholeheartedly | Probe BD-052: `DataLaneProvenance` is a concrete S0 struct (§33.4); fold rules in §33.7. |
| 6 | FF-FA-00 admission suite | Agree somewhat | `R3_P3C_integration.md` did not exist at finalization, so aligned with P3C.md §25 as written (12:55) and R3_cod_P3C change 1; wire key re-derived (52 B < FA's 64). Fixed exit range to 501–514 (P3C now registers 513/514); restored "no FA call precedes M4" and `registries/upstream_asks.toml`; kept the specific UA-FA-6…8 row (IAS 41, document kinds) instead of the compressed one; added the UA-FA-9 register row. |
| 7 | Pinned facts and admission | Agree somewhat | All per-pin facts verified (75 audit checks). Corrected anchors the review got wrong: FA lock entry is `Cargo.lock:122–124`; FrankenSim's relative paths are `Cargo.toml:195–201` (asupersync) and `crates/fs-ledger/Cargo.toml:19` (fsqlite); toolchain `:15`. DERIVATION cites point to `planning/repro`, not review scratch. |
| 8 | US catalog | Agree somewhat | Accepted corrections (TTPT URL, NCED split from PAD-US, Census NRC/HOUST, TMS row, SEC CIKs with the cited successor filing). Restored the ban on unverified mirrors/GEE and the pending WARN-portal [U] that the rewrite dropped. |
| 9 | Canadian catalog | Agree somewhat | Took the NFI licence nuance (keeping the 1,100+ plot count) and the BC mill layer link, which resolves the BC mill [U]. Rejected the NFD/StatCan, BC and AB–NS row rewrites and the new Ontario/Quebec/soils rows: they replace specific evidence (4.62 M m³, ≈190/yr, 30% single-bidder, $8.26/m³, 3.87 M m³) with generic text, are not MVC-0/1 inputs, and would cost ~1.3 KB of a +9 KB ceiling. |
| 10 | Mirror and confidentiality guards | Agree wholeheartedly | Lane table now states TTPT observed 46–72 d versus §10.4's 27–88 d scheduling envelope. |
| 11 | ADR-SUB *Why* rewrite | Disagree | The current *Why*s carry the evidence (E078, X-B1-6, WS-KILN 330, 33–80 s spawn, OPEN-SUB-FK, UA-FMCP-1); the rewrite is generic. Applied only the correctness fix in ADR-SUB-02 (pin-specific lockfile claim, not "eight sibling lockfiles") plus reasons for the five unreasoned rejected items in SUB-07/08/09. |
| 12 | SCOPE/LIFT decisions and checks | Agree somewhat | Accepted the WIP definition, layer-check scope, FMT-LIFT-1 fields, L-04 det imports and GATE-SCOPE-01. Replaced the ADR rewrite with the probe's per-item reasons for ADR-SCOPE-02, the verified `:34` anchor for ADR-SCOPE-03, and reasons for SCOPE-01/03/04 and LIFT-01/03. |
| 13 | Materials program | Agree somewhat | Accepted the draft-pack, WS-KILN, GATE-FSIM-01 and GATE-WORKER-01 edits. Rejected the ADR-FSIM rewrite (it drops the `fforest-growth::cards → fforest-cards` M2 decision and anchors) and the §32.14 heading rename. `197a837fca` (a FrankenSim commit, 2026-11-03) and pack v8 (`pack.rs:34`) verified. |
| 14 | ADR-DATA rewrite (−5,600 B) | Disagree | It cuts decision text and evidence (E276–E283, `MODIFIED_DATE`, LDAF −28%), and the probe rated ADR-DATA-04 Pass. Applied the probe polish to ADR-DATA-04 (a failure reason for each rejected item), reasons for ADR-DATA-01/06/10, and corrected ADR-DATA-03's `n_eff ≈ 12–55` to 12–50 (P2 §10.4; MDE 0.352 at 50). |
| 15 | Platform fixtures | Agree somewhat | Accepted exchange promotion, the TOML subset, INV-CX-2…5 (33–80 s and ≤1.07 ms re-derived) and the FSQL-02 encoding. Kept the KILL-SUB-FSQL citation. KILL-SUB-CLOSURES keeps the paired-sample trigger and restores a definite fallback. Role-reserved verbs refuse 330, not 304 (here and in §33.7). |
| 16 | Data gates and kills | Agree wholeheartedly | Deterministic GATE-DATA-01…04, KILL-DATA-01…03, BET-DATA-2. |

Also applied:
- FMT-ENV-1's owner is P2 §11.4 (P4 item 3).
- `fforest-market::market` (MinCostWelfare, M2) is listed as an FF-NX-00 consumer (P3B).
- Every new or changed prose line is ≤ 118 columns.

## Items for other parts

- **P3C.** Part V depends on these §25 names: FMT-FAINTENT-1, FMT-FAKEY-1 (golden, 52 B), `SlotState` Sent/Unknown/Refused/Replan,
  the outcome table (504/505/506/507), "no publication proven" via the pin's conformance table, OPEN-ACCT-4 ("pin:
  P5A §34.2"), OPEN-ACCT-6, the §25.7 content cases in GATE-FA-01, the GATE-FA-03 lookup stub and codes 501–514. Please
  cite UA-FA-9 (now registered in P5A) in the OPEN-ACCT-4 row.
- **P3B.**
  - Projection notes for `impl From<&AnalogMillNode> for MarketNode` (names unchanged):
    - map `MillProduct` to `ProductClass`;
    - `ExactQty` per year → `CapacityTriple` `Rate`;
    - `MillEventKind::Resume` ends a `Curtailment` span (no `MarketEvent` variant);
    - `MillOpening.ramp` has no DTO field, so use an Assumed ramp card;
    - `ResidueOutletLoss` has no M0 event source.
  - P3B C1's proposed field name `outlets` is `residue_outlets` per the lead ruling.
- **P2 / core.**
  - Define `ProductClass` (P5B no longer uses it).
  - Define the measurement `UnitRef` used undefined in §8.4/ExactQty and by FMT-SURF-1/`MaterialQty`.
  - §11.4 should cite `DataLaneProvenance` at P5B §33.4, with the fold rules in §33.7.
- **P3A.**
  - Define `CellId` (`AnalogMillNode.haul_cell`).
  - Rename the land-unit `UnitRef` enum (§13) or qualify it, since it clashes with the measurement `UnitRef`.
- **P4.**
  - Confirm `Label` (`fforest-core::authz`) is S0, since `AnalogMillUniverse.label` and `DataLaneProvenance` use it.
  - 330 RoleRequired is now cited for mirror/snapshot/promote.
- **Lead / App. H / App. I.**
  - Carry the FMT-MILLU-1 crossing, the FMT-SURF-1 framing, UA-FA-9 and 513/514 into the central registers.
  - Prose is 19 lines over the plan-wide 11,000-line cap after concurrent integrations (Part V +128 lines).

## Bead items for the R3 bead refresh

Use the copy-ready rows in `R3_cod_PartV.md` §"Bead sweep", amended as follows:
- **BD-105/117/199.** S0 DTO fields `id, kind, haul_cell: CellId, practical, nameplate, capacity_class, opened_at:
  Option<ForestTime>, residue_outlets`; fixture `mill_universe_2county` (0.50/0.50/0.60; 271 cases; 266 leak).
- **BD-449/006.**
  - Inline grammar (§32.5).
  - Planted −0, a missing uncertainty row, a `|`-free kind field and >10⁶ curve knots each return 539.
  - 538 covers forbidden spatial keys.
- **BD-464/466.** FMT-SURF-1 `version: u16`, derive_key `FMT-SURF-1`; KAT `surface_2x2`; 218/533/534.
- **BD-432.** Main-closure orchestrator over WP-08; AuctionOutcome + LossSpan; KAT `campaign_two_blocks`.
- **BD-431.** Agent snapshot refuses 330, not 304.
- **BD-052.** `DataLaneProvenance` (P5B §33.4) with the §33.7 fold fixture.
- **BD-092.** Refresh to 251–271 + 553 only.
- **BD-006.** "Owner §25 supplies 501–514".
- **BD-016/117.** Wrong role → 330, not 304.
- **BD-502/508/527/529.**
  - FF-FA-00 cases table 1–13.
  - Case 12 is phase-specific (504/505 before Sent, 506 after).
  - UA-FA-9 lookup.
  - BD-508 depends on BD-504.
- **BD-077.** Evaluate KILL-SUB-RUNTIME in GATE-SUB-01.
- **BD-348.** An M2 bead under it checks KILL-SUB-CLOSURES (paired same-revision samples).
- **BD-440…442.** Re-route from BD-029 to BD-017 (lead).
- **LA LDAF.** Confirm the canonical `source_id` slug in `registries/sources.toml`.

## Verification notes

- The numbers script re-derives:
  - Sitka 10800/9813.452/8917.023 MPa and white ash 119,472.6 kPa;
  - EMC 11.9585%, loblolly 0.9385 and the 8.51% SG hazard;
  - 7.5M tasks 33/80.25 s and 1.07 ms, and WS-KILN 330 runs (55 min);
  - the mill and split-band figures, surface_2x2 and campaign_two_blocks;
  - MDE 2.486/√n, p99 rank 297/300 and the FMT-FAKEY-1 golden.
- The sibling audit uses `git show`, `rev-parse`, `rev-list` and `ls-tree` only, with no working trees and no cargo. It covers:
  - the asupersync tag, distance (197), features and changelog;
  - pin-specific lockfiles: 0.7.0 for asupersync and fsci; 0.6.2 for fsqlite, fnx, MCP and FrankenSim; git 0.5.0 for FA;
  - manifest requests;
  - FA README/limits/subledger/exit codes (0, 2–8);
  - the 73-line rider blob `32a82e0a5754…` in nine repositories;
  - mining amendment line 34;
  - lift and wood-pack facts;
  - the matdb parser anchors and refusals.
- Scratch (maps, patches, rewrap) lives under `$BUILD_SSD/tmp/r3p5i/`. Pre-edit snapshots are in `orig/`.
