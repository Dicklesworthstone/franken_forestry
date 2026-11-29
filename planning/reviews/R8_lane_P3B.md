# R8 lane P3B: registration order, BD-197 M1 scope, `contracts` home, P3B ADR reasons

Lane P3B of round 8 (`R8_RULES.md` §4 row P3B). Lead decisions D2, D4, D5 and D6 were applied as written.
- Files edited: `planning/plan_parts/P3B.md` (backup: `$BUILD_SSD/tmp/r8_P3B/pre/P3B.md`).
- New files: `planning/beads/patches_R8_P3B.tsv` (6 rows) and `planning/repro/r8_P3B_checks.py`.
- No new beads, so ids BD-855–BD-859 are unused and there is no `beads_R8_P3B.tsv`.
- No file was deleted. Scratch is under `$BUILD_SSD/tmp/r8_P3B/`.

**D2 is feasible.** Four types would have tied `fforest-market` to `fforest-woodflow` at the M2 move. Each now has a
home that is not in woodflow:
- `LotId`, named by contracts' `RecognitionEvent`/`InvoiceEvent.lots` and by §18.9 `Ledger`/`EconomicImpactVector`,
  is now an S0 id.
- `SystemKind`, named by §16.4 `UnitColumn.system`, sits in `fforest-market::regime::rows` until `BD-365` moves it.
  It is now in `fforest-market::market`.
- `DurationDist`, named by §18.9 `Stage.residence`, is now in `fforest-market::market`.
- `FreightCard`/`HaulLeg`, named by §18.9 `MillProcessCard.freight`, are FMT-OFFER-1 types and stay in `contracts`.

A scan of every fenced rust block finds no type that stays in `fforest-market` (`market`, `contracts`, `regime`)
naming a woodflow type. So no type forces a cycle. `fforest-mill` now imports only `fforest-market` and S0.

## Items

| # | Item (probe R7 §9.2) | Defect | Fix | Locations (`P3B.md` lines) | Beads | Net bytes |
|---|---|---|---|---|---|---:|
| 1 | Row 10, `BD-199` after `BD-196` (D5) | `BD-196` runs `market trade show`, but the key was registered by its descendant `BD-199` (inverted; `verb.order` misses it because the text has no `fforest` prefix) | `BD-196` builds the `TradeMeasure` types and runs the verb, so it now registers `fforest market trade` itself and depends on `BD-329`. `BD-199` keeps only `basket`/`stress`; `BD-200`/`BD-208` run `stress` and descend from `BD-199`. Re-scanned every P3B family (woodflow, market, mill, value, decision, plan): no other inversion | none (beads only) | `BD-196`, `BD-199` patched (done_when 791 / 775 chars) | 0 |
| 2 | Row 13, `BD-197` (D4) | M1 G-SEP-1 needed the M2 `RowCheckReceipt` (`BD-350`/`351`). §17.7 said M0–M1 used "the shared-row checker". `unmatched_volume`/`stranded_lots` were names only | G-SEP-1: certification needs the M2 receipt, and every M1 `woodflow check` returns `separability: not_certified`. Tight-but-feasible and dominance stay in `BD-354`, which already tests them. New §17.7 "Fixed-price check (M1)" bullet defines daily shocked headroom (closure ×0, curtailment ×`shifts/Running.shifts`), the fill order, `unmatched_volume` and `stranded_lots[]`, with a KA (500 + 100 t filled, 400 t unmatched, one lot) re-derived by `r8_P3B_checks.py`. Agent view gains `separability`. ADR-WOOD-07 scoped to "checker from M2". Register rows synced | 152–168, 238–240, 409–412, 427–431, 1815, 1825 | `BD-197` patched (707 chars; restatement of `BD-354`'s predicate removed) | +1,623 |
| 3 | Row 16, §17 side (D2) | §17 said `{woodflow,contracts}` → `fforest-woodflow`; §31.4/§31.5 keep `contracts`. No K2 order was pinned, and the §17.9 types sat under one mixed home | §17 intro states that `contracts` stays in `fforest-market`, only `woodflow` moves, and the K2 order is `market < woodflow`. §17.9 is regrouped under three home comments (contracts stays, incl. `FixedOutletPrice` and FMT-OFFER-1; market stays, `SystemKind`/`DurationDist`; woodflow → `fforest-woodflow`). `LotId` is S0. Every code line is kept (a script checked the multiset). `BD-210` states the module moves, that `contracts` stays, and that `xtask check-layers` finds no `fforest-market` → `fforest-woodflow` edge | 6–8, 255–409 | `BD-210` patched (758 chars) | +673 |
| 4 | Row 20, P3B ADRs (D6) | `ADR-MILL-04` and `ADR-VAL-07` rejections were bare noun phrases | One reason per rejection. The three R5 reasons are restored (`plan_after_R5.md` 4202, 4724): board-foot yields cannot close mass (173), duplicate credits count one residue's revenue twice (172), and blended returns hide cash versus mark. The two alternatives added after R5 take their reason from their own *Why* (combustion converts species; IRR is nonlinear). Every other P3B *Rejected* clause was screened: each has a reason | 669–670, 1289–1290 | — | +218 |
| 5 | `verb.order` `plan status` (`BD-222`/`BD-404`) | `BD-404` (WP-12) checks a ratified `plan draft` via `fforest plan status`, both registered by `BD-222` (WP-06 post-exit), which is not an ancestor | `BD-404 depends+ BD-222` is the right edge (cycle-free). A cross-WP edge to an internal bead warns in gen_beads (§41.2), so it needs a README interface row (D5) and was not added here. Both rows are in Handoff H1. A scratch run with H1 applied gives gen_beads 0 warnings and 0 cycles, ownership drops to 1 candidate (P3A's), and edges and ancestry stay at 0 | — | handoff H1 | 0 |
| 6 | Sweep | (a) `BD-374` names `mill kiln run` as if it ran it, but its descendant `BD-377` registers and runs it. (b) `BD-196` tested `observation_into_offer_does_not_compile`, but `OutletOffer` is M2 `BD-215`'s, which owns that compile-fail test (probe §5 local gap). (c) `PaymentTerms` (M1, `BD-191`) sat in the DESIGN-only group. (d) Size | (a) `BD-374` reworded. (b) Test removed from `BD-196`. (c) Moved above the DESIGN marker. (d) §17.3 recognition bullet compacted, every fact kept | 74–77, 314 | `BD-374`, `BD-196` patched | −26 |
| | **Total `P3B.md`** | | | | | **+2,488** (167,040 → 169,528; cap +4 KB) |

## Handoffs

**H1, lead (closes item 5; the two rows must land together, or gen_beads warns).**

README row, for `planning/beads/README.md` under "Named interface beads":
```
| BD-222 | §26.5/§26.8 `PlanOfRecord` types and the `fforest plan *` verb rows (WP-06, M2) | §28.15 Journey C (BD-404) ratifies a checked `plan draft` and verifies it with `fforest plan status`, both registered by BD-222; the WP-06 M2 sub-exit BD-226 also waits on GATE-DEC-01/03 (R8 P3B) |
```

Bead patch row (TSV, for the lead's patch file):
```
BD-404	depends+		BD-222	R8 P3B handoff H1: Journey C runs fforest plan status on a plan draft, both registered by BD-222 (verb.order)
```

**H2, lead: `planning/beads/patches_R8_LEAD.tsv` has no header row.**
- `csv.DictReader` reads the BD-620 row as the header, so `assemble_beads.py` applies none of it and gives no error.
- Fix: prepend `id	field	old	new	reason`.
- Found while simulating H1. P3B did not touch that file.

**H3, P5 (§31.5 side of D2; P5 owns this text).** Suggested K2 "May depend on" cell:
```
K1, K0, S0 (`regime` in K2; K2 order `market < woodflow`: `-woodflow` imports `fforest-market`, never the reverse, and `-mill` imports `fforest-market`, never `-woodflow`; M2 `woodflow` never imports M4 `capital`)
```
P3B patched the first sentence of `BD-210` ("M2 moves the modules …"). A P5 patch to `BD-210` must not target that
sentence, because the P5 file applies after P3B's.

**H4, P3A (§16 side of D4; information only, no P3A edit needed).**
- `BD-197` is patched by P3B; please do not patch it.
- `BD-354` already tests tight-but-feasible and dominance. D4 relies on that text, so keep it if you patch `BD-354`.
- §16.4 `UnitColumn.system`'s `SystemKind` now lives in `fforest-market::market`. Moving `regime::{slate,rows}`
  (`BD-365`) and moving `woodflow` (`BD-210`) can therefore land in either order without a crate cycle.

**H5, P2 or lead (optional, pre-existing convention).**
- The §17.9 S0 ids (`OfferId`, `FormulaRef`, `StreamRef`, `TriggerRef`, `DegradeRuleRef`, `CostPriorRef`,
  `CashModelRef`, now `LotId`) are tagged "S0 fforest-core::ids (§12.4)" but are absent from the §12.4 table.
- `BD-030` builds "every §12.4 typed id".
- Listing them there would make `BD-030` their explicit owner.

## Checks

`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r8_P3B/verify`, final run:

| Check | Result | Owner of any failure |
|---|---|---|
| assemble `--out` / `--check` | problems=0 / problems=0 | — |
| gen_registers | problems=0 | — |
| check_xrefs | **3**: `FMT-FIAPAIR-1 — no register row` (`P5B.md:228`, `:500`; `P5A.md:112`) | D3 crossing: P3A §14.4 / P5 / lead App. H (not P3B) |
| repro scripts | all `drift=0`, incl. new `r8_P3B_checks.py` (6 checks) | — |
| check_types | `defined=3114 used=2596 undefined=0` | — |
| gen_beads | exit 0; 605 beads, 1,927 edges, 0 cycles, 0 warnings | — |
| check_ancestry | candidates=0 | — |
| check_edges | candidates=0 (cite 0, ref 0, layer 0) | — |
| check_ownership | **2** `verb.order`: `plan status#order:BD-404` and `schedule check#order:BD-361` | the first is P3B's, closed by H1 (proven in scratch); the second is P3A's |
| VERIFY | 2 checks not clean; P3B's edits introduced neither | baseline before P3B: ownership had 7 `verb.order` candidates |

§6 asks for `VERIFY: clean`. P3B's own files cannot reach it: the three remaining failures need the lead's H1 (D5 bars P3B from README),
P3A's `BD-361` order fix, and the D3 `FMT-FIAPAIR-1` register row.

Lane-level checks:
- Every changed line is ≤ 118 characters, with no split backtick span.
- Claim labels and register conventions are unchanged.
- Every patched done_when is ≤ 800 characters: `BD-196` 791, `BD-197` 707, `BD-199` 775, `BD-210` 758, `BD-374` shorter.
- No R8 patch from another lane touched a P3B bead at the time of the final run.
