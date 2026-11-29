# R8 lane P2: report (2026-11-28)

File edited: `plan_parts/P2.md`, 166,679 → 170,531 B, net **+3,852 B** (under the +4 KB cap). The baseline is
backed up at `$BUILD_SSD/tmp/r8_P2/pre/P2.md`. Every edit was an exact Python replacement that asserted
its old text occurs once (`$BUILD_SSD/tmp/r8_P2/scripts/apply.py`, `e1.py`). The edit run checks each
line ≤ 118 and finds no new split backtick span. Bead files: `beads/patches_R8_P2.tsv` (19 rows) and
`beads/beads_R8_P2.tsv` (1 new bead, BD-840; 841–844 unused). Repro: new `planning/repro/r8_P2_checks.py`
(seeded, stdlib, prints `drift=0`).

## Items

| # | Item | Defect | Fix | Locations (P2.md) | Beads | Net B |
|---|---|---|---|---|---|---|
| 1 | Contract calibration vs NL-4 | BD-046 "calibration equal weakest input" contradicted NL-4 "never inherited"; `CalibrationFlag` had no order | Contract is now the stated NL-4 exception. Its class is the NL-2 meet of its inputs, and its calibration is their **calibration meet**: over the inputs' flag sets (empty = `Uncalibrated`), any `DriftAlarm` gives all `DriftAlarm` flags; else any `NotCalibratable` gives those; else each kind every input carries, with every record, or `Uncalibrated`. The families table says "Calibration meet". NL-4 row: "only Contract inherits (§7.4)". | 192, 197–206, 253 | BD-046, BD-045 (property test: commutative, associative, absorbing order, kind survives only on every input), BD-050 (applies the exception) | +1,452 (row 1 total) |
| 1 | `CausalEvidence` typing | `assignment`/`interference`/`identification` were bare digests, so the 104 tests could not be typed | New enums `AssignUnit`, `Assignment` (Randomized{unit, blocks, protocol} / Observational{unit}), `Interference` (Absent{why} / WithinCluster / Exposure{mapping} / Unmodelled), `Identification` (Randomization / Adjustment{covariates, overlap} / Partial{bounds} / Unidentified). FMT-CAUSAL-1 encodes enum tags. 104 fires on `Unidentified`; on `Randomization` under `Observational`; on a population differing from `population` without `transport`, or outside an `Adjustment`'s `overlap`; and on `Unmodelled` interference, or `WithinCluster` without `Cluster` units. `Partial` yields only a `PartialIdentification` interval. The (9,7),(12,8)→3 fixture is kept. | 108–117, 208–219 | BD-046 | (in row 1 total) |
| 1 | NL-9 "registered transform" | No such registry existed | It is replaced by an enumerated set of §7.4 **family transforms**: a pinned renderer (Contract, keyed by `rule`), a `ConversionCard` (§8.4), a FMT-CAUSAL-1 record (PopulationEffect `evidence`) or a `BranchRef` (Counterfactual/ModelContrast); else 113. The NL-9 row cites it. | 197–199, 258 | BD-046 (`depends+ BD-058`, the P-8 codec its round-trip uses; same WP) | (in row 1 total) |
| 3 | FMT-BOOTCHAIN-1 | The M0 bootstrap hash-chained file had no line schema, hash or link rule, info-set digest, receipt format, FMT id or H.2 row | §10.7 now defines FMT-BOOTCHAIN-1: one UTF-8 NDJSON file outside Cargo graphs, each line the P-8 JSON v1 of a `BootLine`. Line digest is BLAKE3 `derive_key("FMT-BOOTCHAIN-1/line")`. `seq` runs 0,1,…; `prev` is the previous line's digest (zeros at 0). A `Forecast` line carries FMT-FCST-2 `ForecastRecord` keys minus `world`, with baselines in-batch (INV-FCST-4). `info_set` is `derive_key("FMT-BOOTCHAIN-1/info")` over the sorted FMT-SNAP-1 `sha256` array, kept as `info/<hex>.json`. A daily `Receipt` binds head and `info_sets` to a `GitReceive` token with server receive interval `at`. A gap, broken link or digest mismatch is 218. BD-289 keeps the bytes in CAS and takes witness bounds from the first covering receipt; `at.hi` not before `available.lo` → 225, never imported. A rust block holds `BootLine`/`BootBody`/`BootRecord`/`BootReceipt`, with an S1 home comment. A register row was added, so H.2 regenerates. Step 1 points at it. | 1091–1092, 1105–1124, 2000 | BD-116 (title names FMT-BOOTCHAIN-1; done_when: chain, golden chain, gap/link/edit tamper 218), BD-289 (imports the FMT-BOOTCHAIN-1 chain, checks every link and receipt) | +1,872 |
| 3 (local) | GATE-FCST-03 ρ limit | `F_0.05` was not said to be the lower quantile, and the ρ̂ that BD-116 and the gate output print had no formula | "F_0.05 being the lower 5% quantile"; "the estimate ρ̂ is the same form with F_0.05 = 1" (= ANOVA (MSB−MSW)/(MSB+(m−1)MSW)). Re-derived by `r8_P2_checks.py`: coverage 0.9497/0.9533/0.9453 at ρ = 0.01/0.05/0.2, Q = 8, m = 72, and an exact identity with ANOVA. | 1216–1217 | BD-116 | +90 |
| 20 | ADR-FCST-06 | Rejections were bare | "pruning on hindcasts (public history is not register-before-resolve evidence; X1 A6); fixed mismatch counts (the error rate depends on when one stops looking); skipping `Indeterminate` slots outside the null (the 1.36 example above)" | 850–852 | — | +108 |
| 20 | ADR-TIME-01 | Rejections were bare | f64 (order and sums drift); `chrono`/`time` (their types would enter persisted bytes, against ADR-LEDGER-03; E030). The u32 numbers are unchanged, folded into the rejection. | 364–369 | — | +59 |
| 20 | ADR-LEDGER-05 | The Why had 14 words and the rejections were bare | Why adds "so neither identifies what was evaluated; keying scores by procedure makes pooling an explicit registered join (INV-FCST-5, 229)". Rejected: "pooling by display name (two procedures under one name share a score); session identity as the policy version (it splits one procedure and merges two)". | 1486–1492 | — | +200 |
| 20 (sweep) | ADR-CLAIM-03, ADR-UNIT-02, ADR-UNIT-03, ADR-LEDGER-01 | The same bare-rejection pattern, found by my own R5-vs-now screen | CLAIM-03: "(merges A0 with A2)", "(it erases what the visit observed)". UNIT-02: "(a regional factor silently becomes universal; E234)". UNIT-03: "(none exists; E234)", "(Doyle plus Scribner would type-check)". LEDGER-01: "(a takeover can land between check and append)", "(no replay to an anchor)". ADR-CLAIM-08/09/10 and ADR-MONEY-03 were left alone, because their Why already carries the reason. | 33–34, 354–355, 361–362, 1461–1462 | — | +244 |
| verb.order | `ledger replay` (BD-067) and `ledger bundle verify` (BD-068) were run by beads that BD-070, the registering bead, depended on | The edges were inverted under D5 | BD-070 `depends- BD-067`; its deps are now only its family's type beads (BD-063 G-LEDGER refusals, BD-064 anchors, BD-066 FMT-CERT-1, BD-068 FMT-WITNESS-1). Its done_when: all eight rows with refusals, exits, id_discovery and output schemas; e2e/ledger.sh runs head/verify/anchor/cas/cert. BD-067 `depends+ BD-070` and backs the replay row. The bundle-verify kernel is split out of BD-068 into **new BD-840** (WP-02; deps BD-066, BD-068, BD-070): digests, FMT-CERT-1, FMT-WITNESS-1 tokens, 218/8, 225/3, bad token, e2e/bundle.sh. BD-068 keeps only the witness types and goldens (title "§12.4 FMT-WITNESS-1 witness receipts"). BD-089 (WP-02 exit) `depends+ BD-067,BD-840`. All new edges stay inside WP-02. | — | BD-070, BD-067, BD-068, BD-840 (new), BD-089 | 0 |
| savings | Duplicated restatements | — | ADR-LEDGER-01 dropped "Check the full expected head under that same lock, including on takeover and genesis" (canonical: §12.4 Segment commit, P2:1613–1617). ADR-FCST-07 dropped its receipt sentence for "(P4 INV-AUTH-11; signed receipt: INV-FCST-6)" (INV-FCST-6, P2:1139, holds the binding; "signed" is kept). §12.5 refusal prose dropped seven "(exit N)" restatements for "(exits: §11.4)" (canonical: P2:1391–1392 and the register rows). No requirement, number or fixture was cut. | 1458, 853–857, 1730–1733 | — | −173 |

Every patched done_when is ≤ 800 characters: BD-045 681, BD-046 779, BD-050 771, BD-067 301, BD-068 357,
BD-070 534, BD-116 616, BD-289 798, BD-840 450 (new).

Net B sums to +1,452 + 1,872 + 90 + 367 + 244 − 173 = **+3,852**.

## Handoffs

1. **Lead, App. H.2 (row 3).** The H.2 table is generated from PART-REGISTERS, and P2's register now has the row
   (P2.md:2000), so the assembled H.2 already shows it (`plan:13954` in my verify run). No PH edit is needed. If
   the lead hand-keeps an H.2 copy, the exact row is:
   `FMT-BOOTCHAIN-1 | M0 bootstrap forecast chain: linked NDJSON forecast lines, info sets, daily witness receipts | §10.7`
2. **Lead, README interface rows.** No change is needed. BD-068's existing row "FMT-WITNESS-1 witness receipts |
   the forecast receive receipt (BD-282) is a witness receipt" now matches its new title word for word. Every new
   edge is inside WP-01 or WP-02, and `gen_beads` gives 0 cross-WP warnings.
3. **Lead, D5 and BD-329.** BD-070 was not given a BD-329 edge. BD-329 (the WP-09 exit) is M1, and BD-070 is M0
   under the M0 exit BD-089, so the edge would pull WP-02's M0 exit into M1. The other M0 registration beads
   (BD-049, BD-051, BD-289) follow the same pattern. Please confirm that D5's "depends on BD-329" clause applies
   only to registration beads at M1 or later.
4. **P5 / lead, INV-SUB-1 (optional).** P5's crossing audit lists FMT-BOOTCHAIN-1 as "outside every Cargo graph,
   not an ingest → main crossing". P2 agrees. If the lead nevertheless wants every imported file listed, the row is:
   `| M0 bootstrap forecast chain | bootstrap registrar (outside Cargo) → main | FMT-BOOTCHAIN-1 | P2 §10.7 |`

## Checks

`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r8_P2/verify` was run after the last
edit. It reports **VERIFY: 2 check(s) not clean**, neither owned by P2.

| Check | Result | Owner of any failure |
|---|---|---|
| assemble --out / --check | problems=0 | — |
| gen_registers | problems=0 (FMT-BOOTCHAIN-1 row generated) | — |
| check_xrefs | problems=3, all `FMT-FIAPAIR-1 — no register row` (P5A:112, P5B:228, P5B:500) | **P3A** (D3: P3A defines FMT-FIAPAIR-1 in §14.4) |
| repro r4–r8 + appendix_d | all drift=0, including `r8_P2_checks.py` (calibration meet: 46 sets, 97,336 triples, 0 violations; ρ coverage and ρ̂ identity) | — |
| check_types | undefined=0 (new `Assignment`, `Interference`, `Identification`, `AssignUnit`, `BootLine`, `BootBody`, `BootRecord`, `BootReceipt` defined) | — |
| gen_beads | 605 beads, 0 cycles, 0 warnings | — |
| check_ancestry | candidates=0. A mid-run `BD-091 ExactQty` candidate was P5's and was cleared by their allow row. | — |
| check_edges | candidates=0 | — |
| check_ownership | candidates=2, both `verb.order`: `plan status` (BD-404 ← BD-222) and `schedule check` (BD-361 ← BD-364). Both P2 candidates (`ledger replay`, `ledger bundle verify`) are gone, with no new registry or layer candidate. | **P3B** (plan status), **P3A** (schedule check) |
| P2.md lines ≤ 118 / new split spans | 0 / 0 (the six pre-existing split spans were left untouched) | — |
| P2.md net bytes | +3,852 B (cap +4,096) | — |

R8 LANE P2 DONE planning/reviews/R8_lane_P2.md
