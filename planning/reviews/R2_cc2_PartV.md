# R2 review: Part V (§30–§34) and Appendices E–F (cc_2)

**Scope.** This reviews `planning/reviews/R2_inputs/R2_PartV.md`, the extract of §30–§34 with Appendices E and F,
against `PLAN_SPINE.md` and `R2_RULES.md`. I wrote none of it. P5A owns §30, §31, §32 and §34 (`plan_parts/P5A.md`);
P5B owns §33 and Appendices E and F (`plan_parts/P5B.md`). No plan file was edited.

**Method.**
- I read the whole extract.
- Every sibling-repo claim I doubted was checked read-only: `git show <rev>:<path>`, `git rev-list`, `git grep`. No
  cargo was run and no working tree was read for evidence.
- Cross-part questions were checked by grep over `planning/plan_parts/*.md`.
- Net bytes per change were computed by a script from the diffs below: Σ(+ lines) − Σ(− lines), newline included.
  The script also checked that every `−` line occurs verbatim in the extract: none of the 300 is missing. One
  deleted line is written `-@L1501` (extract line 1501, counted from the extract) because it quotes a personal name.
- C13's mechanical pass is measured on the P5B text after C1–C18 apply, so a backtick in a line another change
  deletes is not counted twice.
- Facts in my *Why* and *Rejected* text were checked against the extract. Where a clause had no anchor, I removed it
  or marked it [U].
- Ranking is by value to an implementing agent: blockers and rule violations first, then robustness, then size.

**Headline.**
- **Mandated content is missing.** The lead ruled that §33.8 builds the one `AnalogMillUniverse` (R2 §3). Part V
  never defines it (C1).
- **A FACT-labelled lift is wrong.** The L-02 file list omits `payne.rs`, which `det.rs` and `extended.rs` call, so
  GATE-LIFT-01 fails at M0 (C3).
- **An ask is already met at the pin.** FrankenSim has landed the Hailwood–Horrobin EMC card and law, so UA-FSIM-6
  and OPEN-FSIM-EMC are partly met (C4).
- **A safety boundary contradicts an agent verb.** `exchange/` is writable only by the mirror role, yet
  `fforest corpus build` is an agent verb whose output must cross into main (C6).
- **No ADR meets R2 §2.** None of the 35 ADRs in Part V states its rejected alternatives in its own text. They sit in
  four verdict tables, so C2 moves each row into its ADR and the tables shrink to one line.
- **Size.** Against the extract, Part V nets **+6,303 bytes** under this review: P5A +13,070, P5B −6,767. The two
  mandated additions, C1 (R2 §3) and C2 (R2 §2), come to +7,038. Against DEDUP_AUDIT_R1, whose clusters remove some
  of the same text, the increment is about **+15.4 KB** (see *Reconciliation*).

## Errata for integrators who read an earlier state of this file

P5A.md and P5B.md were being integrated while this report was finalised. A read at 23:42 found these clauses from an
earlier state already in the parts:

| Where | Landed text | Correct text | Why |
|---|---|---|---|
| `P5A.md:36–37` (ADR-SUB-02) | "eight sibling lockfiles resolve 0.7.0" | "0.7.0 is the numeric suite's line (§30.1)" | No anchor in the plan or its evidence for "eight" |
| `P5A.md:76` (ADR-SUB-10) | "a forestry runtime (loss 6)" | "a forestry async runtime (duplicates asupersync)" | "loss 6" resolves to nothing in the plan, MOR_CASE or Brenner files |
| `P5B.md:385` (C1, frame) | "EIA-63C pellet plants (`≥ 10 kt/yr`)" | "EIA-63C pellet plants [U: survey threshold]" | The threshold is not verified |
| `P5A.md:621` (C4, §32.5) | "M moisture %, T °C, h relative humidity" | "M moisture % here, a fraction in fs-material; T °C; h relative humidity" | fs-material stores 0.12 for 12% (`wood_moisture.rs:14`), so a GATE-CARD-01b parity test must convert |

Two of my own interim "corrections" were wrong, and the integrated text is right:
- **E066 (P5B.md:131).** E066 is the mining plan's self-audit finding that every M0 figure came from an in-code
  stand-in (`mor_case_parts/A_model_projects.md:61`), so ADR-DATA-10's mining attribution stands.
- **FFOREST-REF-259 (P5B.md:106).** 259 covers "a `Transferred` oracle-lane Landbase passed to … area-certification
  gate" (§33.6), so ADR-DATA-07's cite stands.

If F.4 is retired under D-08, GATE-DATA-01 must carry F.4's full negative list (C13).

## Changes, ranked

| # | Change | Rule | Where (owner) | Net bytes |
|---|---|---|---|---|
| C1 | Define `AnalogMillUniverse` in §33.8: builder, closure list, conservation, anonymisation, format | R2 §3, §1 | §33.6, §33.8, §33.11 (P5B) | +3,181 |
| C2 | Every ADR carries its why and its rejected alternatives; the four verdict tables become one line each | R2 §2, §4 | §30.2–3, §31.2–3, §32.2–3, §33.2–3, §34.2, §34.4 (P5A, P5B) | +3,857 |
| C3 | Lift L-02 omits `payne.rs`, which it calls; L-04's golden needs an origin run | R2 §1 (FACT wrong) | §31.7 (P5A) | +430 |
| C4 | Wood physics in the plan: Eq. 4-5, 4-9 and 5-3 with terms and known answers; the EMC card has landed; completeness per equation | R2 §1 | §32.1, §32.4–5, §32.10, §32.13–14, §34.4 (P5A) | +1,294 |
| C5 | Complete FMT-SURF-1: axes, layout, digest scope, interpolation, fit residual | R2 §1 | §32.8, §32.13 (P5A) | +1,152 |
| C6 | One promotion path into `exchange/`: agents stage, the mirror role promotes | R2 §1 (contradiction) | §30.5, §30.10, §33.7 (P5A, P5B) | +548 |
| C7 | Define the types used across sections: `Kernel`, `ReplicateId`, `RuntimeRefusal`, `MirrorReceipt`, `NoticeEntry`, `LicenseTierKey`, `Cadence` | R2 §1 | §30.8, §33.4 (P5A, P5B) | +1,234 |
| C8 | The substrate probe in the plan (`xtask substrate-probe`), its decision rule, a provable GATE-SUB-02, revision-anchored sibling citations | R2 §1 | §30.6, §30.8, §30.11 (P5A) | +1,319 |
| C9 | Inline GATE-FA-01's thirteen bridge cases instead of citing mining's FA-ACC pattern | R2 §1 | §34.3 (P5A) | +1,151 |
| C10 | One vintage rule; the MDE convention; housing starts and the AD/CVD lane defined | R2 §1 | §33.4, §33.9 (P5B) | +306 |
| C11 | Quarantine: a row-conservation identity, a PII residual-scan algorithm, `--perturb-check` defined, an owner-set EDGAR identity | R2 §1 | §33.4, §33.5, §33.7 (P5B) | +550 |
| C12 | One concept, one home: OPEN-SUB-ED25519 → OPEN-AUTH-1; Label, read rule, walls and sealer → P4 §28.11; `ConfidentialityAxis` → `Label`; §32.9 → GATE-FSIM-01 | R2 §3, §4 | §30.6, §30.12, §32.9, §33.1, §33.4–5, §34.4, F.3 (P5A, P5B) | −2,864 |
| C13 | Size: drop digest-correction history, a closed OPEN row, repeated facts and restated tables (F.1 suite rows, F.2 dataset lists, GATE-DATA-01's partial list → F.4); remove backticks around IDs | R2 §4 | §33.1, §33.8, §33.10, §33.11, E.1, F.1, F.2; §33/E/F (P5B) | −7,045 (−5,259 diffs, −1,786 mechanical) |
| C14 | TOML subset covers what its own registries use | R2 §1 | §30.6, §30.9 (P5A) | +421 |
| C15 | Codes for tested refusals that have none: rider crate without a row, unskipped duplicate, malformed card row, card queried out of box | R2 §1 | §30.9, §32.11 (P5A) | +332 |
| C16 | Kernels may not touch files, network or environment; format readers take bytes | robustness | §30.8, §30.9, §30.11 (P5A) | +261 |
| C17 | `fforest-verify`'s T modules sit behind a non-default feature, so production never links `testpit` | robustness | §31.5 (P5A) | +133 |
| C18 | Precision fixes: a truncated FACT row, cross-workspace path dependencies, a wrong flag, KILL-SUB-CLOSURES's baseline, needed-by cells | R2 §1 | §30.1, §30.5, §30.10, §30.11, §34.4 (P5A) | +43 |
| | **Total** | | | **+6,303** (P5A +13,070; P5B −6,767) |

**On size.** Part V does not shrink under this review. It grows by 6,303 bytes, and the whole increase comes from
the two additions the rules require:
- C1 adds 3,181 bytes for R2 §3's mill universe.
- C2 adds 3,857 bytes for R2 §2's text across 35 ADRs. By section that is §30 +2,881, §31 +1,439, §32 +1,275,
  §33 −2,022 and §34 +284.

All other changes together save 735 bytes. I looked for further cuts and dropped three because they would remove
the plan's only copy of something:
- E.7 is the only home of source URLs; E.2–E.6 carry none.
- §31.4 is the assembled plan's only copy of the crate atlas. `PLAN_SPINE.md` is not assembled (`tools/assemble_plan.py`).
- F.4 is the complete list of planted negatives.

Corpus membership, which §33.8's MVC table and E's MVC column both record, is settled by DEDUP_AUDIT_R1 D-04.
Several of my savings are the same text as audit clusters (see *Reconciliation*). Measured against the audit
rather than the extract, this review adds about +15.4 KB. The lead should budget that, not count on savings from
Part V. If the cap cannot absorb it, C2 is the lever: R2 §2 permits shorter *Why* paragraphs than mine, at an
estimated 0.3 KB saved per ADR shortened.

## Sibling-repo claims checked

| Claim (where) | Check | Result |
|---|---|---|
| asupersync HEAD `9c64d5d89` "is 197 commits on" (§30.1) | `git rev-list --count v0.7.0..HEAD` | **197 past v0.7.0**. The row is truncated (C18). |
| v0.7.0 "removed no public item" (ADR-SUB-02, `CHANGELOG.md:255–258`) | `git show v0.7.0:CHANGELOG.md` | True. At the tag the text is at **`:121–138`**; `:255–258` holds only at HEAD. The same section says nine public types lost `UnwindSafe`/`RefUnwindSafe`, which the ADR omits (C2, C8). |
| P-3 example `CHANGELOG.md:774–783` | same | HEAD lines. At v0.7.0 the text is at **`:641–650`** (C8). |
| `nightly-outcome-try` default `Cargo.toml:143`; `slim-runtime-profile` `:199`; licence `:26` | `git show v0.7.0:Cargo.toml` | Confirmed. |
| ed25519-dalek 2.2.0 in main via nkeys (OPEN-SUB-ED25519) | v0.7.0 `Cargo.lock`, `Cargo.toml:569` | Confirmed. `nkeys = "0.4.5"` is **non-optional**, so it is present under `slim-runtime-profile`. |
| Nine byte-identical rider `LICENSE` files, sha256 `32a82e0a5754…` (§30.7) | `shasum` over `git show HEAD:LICENSE` in 8 repos | Confirmed. |
| Lift line counts L-01, L-02, L-03 (§31.7) | `git show f2cc89fb85:… \| wc -l` | Confirmed: 806, 6,498, 844, 110, 269, 137 and 171. |
| **L-02 closure** "`det.rs:24 mod extended`; `extended.rs:3` uses `dd`; `dd.rs:15` uses `eft`" | `git show f2cc89fb85:crates/fs-math/src/det.rs` | **Disputed.** `det.rs:159,178,203,443` and `extended.rs:32` call `crate::payne::reduce_pio2_large{,_dd}`. `payne.rs` (342 lines, uses only `crate::dd`) is not lifted, so the lift does not compile (C3). |
| L-04 `fs-eproc` uses only `fs_math::det` | `git show …/fs-eproc/src/*.rs`, `Cargo.toml` | True for library code. The origin tests need dev-dependencies `fs-obs`, `fs-rand` and `fs-surrogate`, so the golden must come from an origin run (C3). |
| L-05, L-06 closures; `MAX_SOBOL_DIM` at `qmc.rs:31`; Owen scrambling uses `Stream` (`:212`) | same | Confirmed. UA-FSIM-13's `qmc.rs:22` is correct too: it is the "21201-dimension table" follow-up note. |
| fs-atmo z0 and d caps (ADR-LIFT-02) | `git show …/fs-atmo/src/lib.rs` | Confirmed: `:49`, `:108–112` and `:118–120`. |
| `WoodMoistureLaw::from_card` reads five claims (§32.1) | `wood_moisture.rs:151–176` | Confirmed. The same file implements **Eq. 4-5 (Hailwood–Horrobin EMC)**, read from a landed pack (next row). |
| **EMC is an upstream ask** (§32.4 P5a, UA-FSIM-6, OPEN-FSIM-EMC) | `git ls-tree f2cc89fb85 data/matdb/seed-v1`; `git log` | **Partly met.** `wood-emc-hailwood-horrobin-fpl-gtr282` has 13 coefficients, is valid for 271.95–405.35 K and RH 0.05–0.95, and landed in `d7cae69f9c` on 2026-10-23. `equilibrium_moisture_content` reads it (C4). |
| Sitka P12 = 10,800, Pg = 8,500 MPa, Mp = 27% at `properties.tsv:49,61,64`; axis `dimensional` at `manifest.tsv:10` | `git show …/spruce-sitka-fpl-gtr282/…` | Confirmed. This also settles my R1 back-solve, which I had marked [U]. |
| "33 FPL-GTR-282 packs, all with MOE" (§32.1) | pack list at the pin | 39 pack names end `-fpl-gtr282`. The 33 that carry bending MOE are the clear-wood species; the other six are OSB, plywood, treated lumber and the EMC model. Consistent. |
| Loblolly rows `:16,22,35,40`; no green MOE or Mp | `git show …/pine-loblolly-fpl-gtr282/properties.tsv` | Confirmed. |
| FrankenSim HEAD `40fe38f418` (§30.1) | `git rev-parse HEAD` | HEAD is now `819d36bd96`. This is a dated read, not an error; P-6 would record it. |
| FA asupersync 0.5.0 at git `78b64636` (`Cargo.lock:122–123`); RED at `README.md:16`; exit table `:30–34` | `git show b91345bc:…` | Confirmed. FA HEAD is `47a8b993`. |
| FA-REF-001, -010, -018 (mining's FA-ACC cases) | `git grep b91345bc` | Present in `fa-cli`. Mining's 13 cases are at `franken_mining@a99a6ecc:COMPREHENSIVE_PLAN…:4386–4398` (C9). |
| fsci `license = "MIT"` `:29`; `preserve_order` `:59`; `censored.rs`; `MAX_RBF_POINTS` `:6227`; fsci-opt, -stats, -spatial, -interpolate, -sparse and -linalg take no asupersync | `git show v0.5.1:…` | Confirmed. |
| fnx-runtime `asupersync <0.7` at `Cargo.toml:19` (FF-NX-00) | `git show v0.4.1:…` | True at the pin. HEAD (`3ba877000`, 2026-11-26) reads `<0.8`: a sibling move the drift record should report (C8). |
| fsqlite crates.io 0.5.1 on 0.6.2 (`v0.5.1:Cargo.toml:216`); HEAD `9433883bb` on 0.7.0 (`:216`); `2fd94f0f7` exists | `git show` | Confirmed. |
| fastmcp 0.14.0 pins `=0.6.2` (`Cargo.toml:18,43–44`) | `git show HEAD:Cargo.toml` | Confirmed. |
| Mining `Cargo.toml:76,85–86`; `deny.toml:20,227–243`; BUDGET-AMEND-017 `:33` | `git show 1ea859e7:…` | Correct at `1ea859e7`, the commit read. At HEAD `a99a6ecc` the pin lines are `:77,86–87`, which is why C8 anchors every sibling citation to a revision. |

## Reconciliation with DEDUP_AUDIT_R1 (binding under R2_RULES §3)

`DEDUP_AUDIT_R1.md` appeared after this review began. Seventeen of its clusters touch P5B and three touch P5A. Where
a cluster and a change here hit the same text, apply the text once and book the saving once:

| Cluster (audit's saving) | Change here | How to apply |
|---|---|---|
| D-01 verdict rows (Part V sites −2,379) | C2 | C2 subsumes it: the tables become one line and each row goes into its ADR (R2 §2). Do not apply D-01 to §30.2, §32.2 or §33.2 as well |
| D-02 §33.9 lane table → P2 §10.4–10.5 (−4,092) | C10 | Apply D-02. C10's lane facts move to P2 §10.4; P5B keeps one supply sentence (see C10) |
| D-03 F.3 → P4 §28.11 (−3,932) | C12 F.3 hunks (−1,912) | Use D-03, which also removes the four domain rows (homes §33.5, P3C §23.3). C12's P4 routes (`P4.md:1041`, `:1191`) still apply |
| D-04 MVC table → E.2–E.6 (−2,843) | none | Apply. This settles which home corpus membership has |
| D-06 F.1 suite rows (−1,887) | C13 F.1 (−2,155) | Same text; use either version |
| D-07 F.2 dataset column (−1,884) | C13 F.2 (−879) | Same text. Whichever version is used must keep Québec's *carte écoforestière* and H.J. Andrews LTER, which have no E row (script check) |
| D-08 F.4 → owning gates (−1,855) | C13 GATE-DATA-01 (+344) | Apply both. Without C13's hunk, nine of F.4's fourteen GATE-DATA-01 negatives have no home |
| D-13 E.1 corrections (−1,420) | C13 E.1 (−1,651) | Same text; use either version |
| D-20 §33.5 INV prose (−1,164) | C11, C12 | C11's residual scan attaches to D-20's INV-DATA-2. D-20's INV-DATA-1 must say `Label`, not `ConfidentialityAxis` |
| D-21 FVS → P3A §14.3 (P5B site −469) | C2 ADR-DATA-08 | C2's ADR-DATA-08 now follows D-21 and keeps its Why and Rejected lines for R2 §2 |
| D-29 Week-1 mirror list (−765) | C13 §33.8 items 1 and 5 (−134) | Use D-29; C13's two trims fall away |
| D-09, D-37 (P5A) | C4, C12, C18 on §34.4 rows | Apply C4's, C12's and C18's cell edits to the rows D-09 keeps. D-37 makes §31.4 the home, which agrees with this review |

**Booking.** About 9.1 KB of this review's savings remove the same text as D-01, D-03, D-06, D-07, D-13 and D-29.
That is 6,731 bytes in C12 and C13, plus D-01's 2,379. If the lead books those clusters' savings, this review's
increment over the audit is about **+15.4 KB** (+6,303 + 9,110), not +6,303.

---

## C1. Define `AnalogMillUniverse` in §33.8 (P5B)

**Why this is first.**
- **The ruling.** R2_RULES §3 says there is one artifact, `AnalogMillUniverse`, built in §33.8 from TPO aggregates,
  a closure list, anonymisation and conservation checks, and consumed by §18 mills and §19.3 nodes.
- **The gap.** Part V has none of it. Its only trace is the MVC-0 cell "TPO + EPA FRS/ECHO/GHGRP + EIA-63C + CBP
  (2025–26 closures applied)" and the Forisk proxy row "analog mills only".
- **The cost.** BD-105, BD-199, §18 and §19.3 all wait on this. R1 ranked it the second-worst self-containment gap.

**What a fresh agent needs, and what this provides.**
- **One type.** It uses §19.9's `MarketNode`/`MarketEvent` by reference, so P3B consumes it with no adapter.
- **A data source for closures.** Mirrored primary documents, never news.
- **The algorithm.** Frame, events, capacity allocation, conservation, selection and anonymisation, output.
- **Thresholds.** Values with an OPEN default.
- **A refusal code.** 271, the next free number in P5B's 250–299 block (grep: unused).
- **A known answer.**

**Design choices and why.**
- **Equal shares for sawmills.** The capacity proxy is facility-level only where a free facility-level source exists
  (EIA-63C pellets, GHGRP Subpart AA pulp). Sawmills and panel mills get equal shares tagged `Assumed`, because CBP
  is county-level and cannot be tied to a facility. Inventing a proxy would be laundering.
- **`nameplate` equals `practical`, tagged `Assumed`.** No free source separates them (§33.1 lists the ceiling), and
  a made-up ratio would be a naked number.
- **Conservation is checked before anonymisation.** Proportional allocation conserves by construction, so the check
  catches dropped facilities and rounding, which is exactly what BD-105's "conservation of TPO aggregate checks"
  needed defined.
- **The perturbation seed sits under `fforest-sealer` for confirmation worlds.** Otherwise an agent could invert the
  perturbation from public FRS data (INV-DATA-7).

~~~diff
@@ §33.8, after the paywall-proxy table (insert) @@
+**The analog mill universe (`AnalogMillUniverse`; the one artifact §18 mills and §19.3 basket nodes consume, neither
+builds its own).** `fforest-ingest::compile` builds one per wedge and as-of date (DESIGN):
+1. **Frame.** Open facilities in EPA FRS/ECHO under NAICS 321113, 321212, 321219 and 3221 [U: codes checked against
+   the NAICS 2022 manual at mirror time], plus EIA-63C pellet plants [U: survey threshold], inside the product's §19.3 E230
+   radius of the wedge. FRS keeps closed mills (E262), so step 2 always runs.
+2. **Events.** `registries/mill_events.toml` (FMT-MILLEVT-1): one row per dated opening, closure or curtailment,
+   each citing a mirrored primary document by `content_sha256`: a state WARN notice, an SEC 8-K or a company
+   release (`T3` facts-only; endpoints [U] until added to E.7). News is not a source. A facility closed on or
+   before the as-of date leaves the frame; later rows become §19.9 `MarketEvent`s at their dates.
+3. **Capacity.** TPO receipts R(s, p) per state s and product class p (E261) are split across the frame's class-p
+   facilities in s in proportion to EIA-63C capacity (pellets) or GHGRP Subpart AA biogenic CO₂ (pulp); sawmills
+   and panel mills take equal shares, tagged `Assumed` (no free facility-level proxy). The share is §19.9's
+   `practical` leg; `nameplate` equals it, tagged `Assumed`; `economic` follows §18's contribution rule.
+4. **Conservation.** Before step 5, Σ capacity(s, p) = R(s, p) within 0.1% for every (s, p), and the frame's count
+   per county ≤ CBP's establishment count; else FFOREST-REF-271 names (s, p) and the residual.
+5. **Selection and anonymisation.** Keep the five largest reachable facilities, at least one pulp or pellet outlet
+   if one is reachable (§19.3's residue outlets). Each becomes `Analog-Mill-<n>` at its haul-cell centroid, with
+   capacity × a factor drawn uniformly from [0.85, 1.15] (OPEN-DATA-10) on Philox stream (universe id, n), held by
+   `fforest-sealer` for confirmation worlds (INV-DATA-7). FRS ids, names, addresses and coordinates never leave
+   `ingest/`; a residual scan of the output against the frame's own name and id tokens (§33.5's PII scan)
+   refuses any hit with FFOREST-REF-266.
+6. **Output.** FMT-MILLU-1, an INV-SUB-1 crossing: `AnalogMillUniverse { id, wedge, as_of: ForestTime, nodes:
+   Vec<MarketNode>, events: Vec<MarketEvent>, conservation: Vec<(StateCode, ProductClass, Qty, Qty)>, sources:
+   LicenceSet }`, with §19.9 types by reference. Known answer: a two-county TPO fixture with three facilities and
+   one WARN closure gives the hand-computed split, drops the closed mill and passes step 4.
@@ §33.6, after the FFOREST-REF-270 row @@
+| `FFOREST-REF-271` | `MillUniverseNotConserved` | 8 | Analog capacities for a (state, product) miss TPO's receipts by > 0.1%, or a county holds more frame facilities than CBP establishments (§33.8 step 4). | Fix the frame or the event rows; never rescale silently. |
@@ §33.11, after OPEN-DATA-9 @@
+| `OPEN-DATA-10` | Perturbation band and conservation tolerance for `AnalogMillUniverse` (§33.8 steps 4–5). | Data Lead | M1 (month 6) | Re-identification test: no analog within ±2% of a facility's public capacity in its cell. | `[0.85, 1.15]` and `0.1%`. |
~~~

**Routes.**
- **P3B §19.3.** Replace "mills seeded as analogs from TPO, EPA FRS/ECHO, EIA-63C and BC lists with 2025–26 closures
  applied" with "nodes are §33.8's `AnalogMillUniverse`". §18 likewise.
- **Lead and P7.** BD-105's `done_when` names the step-6 known answer and 271. BD-199 consumes FMT-MILLU-1 rather
  than re-seeding.
- **BC lists.** §19.3 cites "BC lists" for PNW/BC nodes, which the steps above do not cover. P5B should add a BC row
  to step 1 before MVC-1 (M2), or mark BC nodes OPEN.

**Net: +3,181 bytes.**

---

## C2. Every ADR carries its why and its rejected alternatives (P5A, P5B)

**Analysis.**
- **The rule.** R2_RULES §2 asks each ADR to state the decision, a short paragraph of why and the alternatives it
  rejected, in its own text. A verdict table "never replaces this text".
- **Part V today.** It has 35 ADRs (§30: 10, §31: 7, §32: 6, §33: 10, §34: 2). All but the §33 ones carry a single
  *Why* sentence. None names a rejected alternative.
- **Where the alternatives are now.** Every one sits in the §N.2 "Verdicts on method" tables. All 31 verdict rows map
  onto an ADR, listed in each rewrite below.
- **The rewrite.** Each row moves into the ADR it shaped as a *Rejected:* clause, and the table becomes one line.
  The heading stays, so §30.3–§33.12 keep their numbers and no cross-reference breaks.
- **What it fixes on the way.**
  - ADR-SUB-02's changelog citation was HEAD-relative, and it omits the one real break in 0.7.0: nine public types
    lost `UnwindSafe`/`RefUnwindSafe`. That becomes a rule: `fforest-runtime` never puts an asupersync value inside
    `catch_unwind`.
  - ADR-UA-01 broke its own needed-by rule on three rows; it now allows `none` when the fallback is complete (C18
    fixes the cells).
- **Why paragraphs use only facts already in the plan,** cited as the plan cites them. Nothing is new except the
  `catch_unwind` rule, which comes from the changelog checked above.
- **Format.** One *Why* paragraph and one *Rejected:* line per ADR, with alternatives separated by semicolons and a
  reason in brackets. This is the most compact form that meets "one line each on why". If the lead prefers nested
  bullets, the cost is about +4 bytes per alternative.

~~~diff
@@ §30.2 @@
-| Candidate | Verdict | Role |
-|---|---|---|
-| Mining's posture: 0.6.2 + `[patch]`, fsqlite in the main graph, LOC envelope (H-B1-A) | DOWNGRADE (X2 UPHOLD) | Pattern: stack lock, lifts, `deny.toml`, FA by subprocess |
-| Become a FrankenSim domain: path deps, its nightly, new fs-* crates (H-B1-B) | KILL for M0–M3 (X2 UPHOLD) | graduation path (§32.9) |
-| One runtime id per closure, kernels free of `Cx`, extra closures with exits (H-B1-C) | SURVIVE, amended (ADJ X2) | core posture; rider OPEN, UA-FSCI-1, Ed25519 row |
-| Collapse ingest into main through an fsqlite git rev (X2 E-03) | PARTIAL (ADJ X2) | only when GATE-INT-FSQL-01 passes |
-| External pure-Rust geo crates as dependencies (H-B1-D) | KILL, narrowed (ADJ X2) | GIS tools as Oracle; `tiff` in ingest is P3A's OPEN-GEO-TIFF |
-| MCP server in process (H-B7-E) | KILL (X5 UPHOLD) | sidecar in its own closure |
-| Robotics path airlock (P00-OBS-3) | Pattern | shape of a later `fforest-simbridge` |
-| One async task per stand-year | KILL (arithmetic in INV-CX-3) | one region task per replicate or tile |
+Each verdict this part inherited (B1 H-B1-A…D, H-B7-E; X2, X5) is the *Rejected* line of the ADR it shaped (§30.3).
@@ §30.3 @@
-- **ADR-SUB-01 — Six postures, chosen per dependency and per closure (§30.4).** Why: with three asupersync versions
-  and three toolchains in the suite, the unit of consumption is a closure with one runtime id (H-B1-C).
-- **ADR-SUB-02 — Main closure: `nightly-2026-08-31`, exactly one asupersync `=0.7.0`, owned by
-  `fforest-runtime` (INV-P7).** Why: fsci needs `portable_simd`, so stable is out; 0.7.0 is the numeric suite's line
-  and removed no public item against 0.6.2 (`asupersync/CHANGELOG.md:255–258`); fsqlite HEAD has left 0.6.2.
-- **ADR-SUB-03 — The ingest closure stays separate by default.** Why: crates.io fsqlite is 0.5.1 on 0.6.2; collapse
-  needs a release or a git-rev row that passes GATE-INT-FSQL-01 (ADJ X2).
-- **ADR-SUB-04 — FrankenSim physics runs in a `worker-fsim` workspace on `nightly-2026-07-06`.** Why: every physics
-  carrier reaches `fs-exec`, asupersync and nightly `fs-qty` (X-B1-6); its outputs are reduced surfaces fitted
-  offline (D7, E134), so the boundary costs O(10²) runs per pin, never an inner-loop call.
-- **ADR-SUB-05 — The MCP sidecar has its own closure.** Why: fastmcp 0.14.0 pins `=0.6.2` on another nightly; MCP
-  only projects the CLI (§29; ADJ X5 ruling 7).
-- **ADR-SUB-06 — franken_accounting only by subprocess `fa … --json` (P3C ADR-ACCT-01; pin in §34).** Why: FA links
-  asupersync 0.5.0 and was RED at its last verified tip (E078); a process boundary removes the runtime-id coupling.
-- **ADR-SUB-07 — Pin policy P-1…P-9 (§30.6).** Why: mining's pins moved twice in one day (E053 vs P00-OBS-1); exact
-  pins, recorded transitive effects and an append-only drift record show a sibling's move before it breaks a build.
-- **ADR-SUB-08 — franken-kernel, -evidence and -decision are Pattern at M0–M1.** Why: their schemas beside
-  `fforest-claim` and `fforest-ledger` would make two ledgers (ADJ X2); `franken-decision` at M2 needs a use that
-  persists none of its types.
-- **ADR-SUB-09 — The licence rider is an owner decision due at M0 (OPEN-SUB-RIDER, D-14), with a safe default
-  (§30.7) that lets M0 exit (R-08).** Why: every sibling carries the rider and its "use" covers evaluation harnesses
-  and automated pipelines; how it applies here is the owner's to state.
-- **ADR-SUB-10 — Kernels never see a `Cx`; they take `KernelCtl` (§30.8; INV-P5).** Why: determinism comes from
-  keyed streams and fixed-order reductions; the suite has five `Cx` types (X-B1-5), and naming one pins a release.
+- **ADR-SUB-01 — Six postures, chosen per dependency and per closure (§30.4).** Why: the suite resolves three
+  asupersync versions (0.7.0, 0.6.2, 0.5.0) on three toolchains (§30.1); the checkable unit is a closure with one
+  runtime id and a named posture per dependency, which lets
+  `xtask check-runtime-ids` and the stack lock refuse a mixed graph mechanically (H-B1-C, SURVIVE as amended by ADJ
+  X2). *Rejected:* mining's single graph on 0.6.2 plus a `[patch]` (H-B1-A, DOWNGRADE: no `[patch]` unifies
+  `^0.6.2` with 0.7.0, C004; mining's stack lock, lifts and `deny.toml` survive as Pattern); becoming a FrankenSim
+  domain on its path deps and nightly (H-B1-B, KILL for M0–M3: inherits an unpinned build, C001).
+- **ADR-SUB-02 — Main closure: `nightly-2026-08-31`, exactly one asupersync `=0.7.0`, owned by `fforest-runtime`
+  (INV-P7).** Why: fsci needs `portable_simd` (`fsci-linalg/src/lib.rs:1`), so stable cannot build the numeric
+  kernels; 0.7.0 is the numeric suite's line (§30.1) and fsqlite HEAD has left 0.6.2. Against 0.6.2 it removed no
+  public item; its one break is that nine public types lost
+  `UnwindSafe`/`RefUnwindSafe` (`CHANGELOG.md:121–138`), so `fforest-runtime` never holds an asupersync value
+  inside `catch_unwind`. *Rejected:* 0.6.2 plus `[patch]` (C004); the stable toolchain (no `portable_simd`); a
+  second runtime id in main (breaks INV-P7 and every replay digest that crosses it).
+- **ADR-SUB-03 — The ingest closure stays separate by default.** Why: crates.io fsqlite tops out at 0.5.1 on
+  asupersync 0.6.2 and no `[patch]` folds it onto 0.7.0 (C004), so fsqlite in main would be a second runtime id;
+  `ingest/` keeps the FIADB SQLite and GeoPackage readers at the price of one workspace, which KILL-SUB-CLOSURES
+  meters. Collapse waits for GATE-INT-FSQL-01. *Rejected:* an fsqlite git rev in main now (X2 E-03, PARTIAL:
+  untagged HEAD with `Cx` in public APIs); external pure-Rust geo crates (H-B1-D, KILL narrowed: GIS tools run as
+  Oracles, `tiff` is P3A's OPEN-GEO-TIFF); Oracle CSV conversion of every SQLite source up front (kept as
+  KILL-SUB-FSQL's fallback: converted rows are `Transferred`).
+- **ADR-SUB-04 — FrankenSim physics runs in a `worker-fsim` workspace on `nightly-2026-07-06`.** Why: every physics
+  carrier forestry needs reaches `fs-exec`, asupersync and nightly `fs-qty` (X-B1-6), so none can enter main
+  without FrankenSim's toolchain and runtime; and the outputs are reduced surfaces fitted offline (D7, E134), so
+  the boundary costs O(10²) runs per pin (WS-KILN: 300), never an inner-loop call. *Rejected:* FrankenSim path deps
+  in main (H-B1-B, KILL for M0–M3); a FrankenSim `--json` CLI (no such surface verified [U]); linking only the
+  physics crates (they reach `fs-qty`'s nightly features).
+- **ADR-SUB-05 — The MCP sidecar has its own closure.** Why: fastmcp-rust 0.14.0 pins `=0.6.2` on
+  nightly-2026-08-25, a second id and a third toolchain; MCP only projects the CLI (§29; ADJ X5 ruling 7), so it
+  calls the `fforest` binary and checks its digest (570) and shares no memory with main. *Rejected:* an in-process
+  MCP server (H-B7-E, KILL by X5: a second id and an authority path inside the agent surface); waiting for fastmcp
+  on 0.7.x (UA-FMCP-1 stays open; nothing blocks on it).
+- **ADR-SUB-06 — franken_accounting only by subprocess `fa … --json` (P3C ADR-ACCT-01; pin in §34).** Why: FA links
+  asupersync 0.5.0 (git `78b64636`), a third version, and was RED at its last verified tip (E078); a process
+  boundary with a pinned binary and exit-table digest (§34.2) turns FA's behaviour into a recorded contract that a
+  silent upgrade cannot change. *Rejected:* linking FA crates (KILL, P3C §25.2; 563); a ledger inside forestry
+  (KILL-FA-BRIDGE forbids it); FA's daemon `fad` before M4 (OPEN-FA-1).
+- **ADR-SUB-07 — Pin policy P-1…P-9 (§30.6).** Why: mining's pins moved twice in one day (E053 vs P00-OBS-1);
+  exact pins, recorded transitive effects (P-7) and an append-only drift record (P-6) make every sibling move a row
+  before it breaks a build, and let a reviewer re-derive each pin from git alone. *Rejected:* caret ranges (a
+  `cargo update` silently moves a replay digest); git revs without tag or fallback (no recovery when a rev
+  vanishes); reading sibling working trees (unreproducible).
+- **ADR-SUB-08 — franken-kernel, -evidence and -decision are Pattern at M0–M1.** Why: their evidence and decision
+  schemas overlap `fforest-claim` and `fforest-ledger`, and persisting both makes two ledgers whose ids disagree
+  (ADJ X2); they are in main anyway as asupersync dependencies, so the rule is "named by no forestry crate"
+  (INV-CX-4, 522). `franken-decision` may enter at M2 only for a use that persists none of its types
+  (OPEN-SUB-FK). *Rejected:* consuming them as the ledger (two ledgers); lifting them (they name
+  `franken_kernel::Cx`, a second `Cx`).
+- **ADR-SUB-09 — The licence rider is an owner decision due at M0 (OPEN-SUB-RIDER, D-14), with a safe default
+  (§30.7) that lets M0 exit (R-08).** Why: nine siblings carry a byte-identical rider whose "use" includes
+  evaluation harnesses and automated pipelines (`LICENSE:34–39`), which describes the gym; how it applies is a
+  legal reading the plan must not make, so the plan encodes the most conservative default (rider unmodified, no
+  distribution target until the owner lists one), and M0 exits because nothing before a release distributes
+  anything. *Rejected:* blocking M0 on the ruling (R-08); SPDX-only checks (frankenscipy says "MIT" over a rider
+  `LICENSE`); mining's admit-by-name without reading `LICENSE` text (misses crates published without one).
+- **ADR-SUB-10 — Kernels never see a `Cx`; they take `KernelCtl` (§30.8; INV-P5).** Why: determinism comes from
+  keyed streams and fixed-order reductions, which need no runtime; the suite has five `Cx` types (X-B1-5), and
+  naming one writes a release into every kernel signature, so a runtime bump would touch every kernel. `KernelCtl`
+  carries exactly what a kernel may read and lives in S0. *Rejected:* `&Cx` in kernel signatures (mining's S3(a)
+  defect class, E032); one async task per stand-year (33–80 s of spawn overhead per FS-1 run and an unordered
+  result, INV-CX-3); a forestry async runtime (duplicates asupersync).
@@ §31.2 @@
-| Candidate | Verdict | Role |
-|---|---|---|
-| LOC ceilings as the control (mining E037; B1 SCOPE-3) | KILL as a control (X2 E-02; ADJ X2) | reported by `fforest scope status` |
-| ≤ 8 open crates as the control (B1 SCOPE-1) | AMEND to an alarm (M0 needs 11 crates open) | WIP alarm after M1 |
-| Milestone-locked crate and verb allowlists (B5 GATE-FF-WEDGE-LOCK, -SURFACE-LOCK) | SURVIVE (ADJ X2 SCOPE) | GATE-SCOPE-01 |
-| B1's 14 phase-A crates | AMEND: modules (spine §S9) | crates when earned |
-| Phase-gated creation (B1 SCOPE-2) | SURVIVE | a crate needs its milestone open and its first gate test |
+Each verdict this part inherited (B1 SCOPE-1…3, B5 lock gates, X2 E-02) is the *Rejected* line of its ADR (§31.3).
@@ §31.3 @@
-- **ADR-SCOPE-01 — Modules first, crates when earned; the atlas is spine §S9.** Why: a module written with its
-  future boundary splits mechanically at its unlock; a crate created early stays open until its neighbours close
-  (X2 E-02).
-- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; a WIP
-  alarm at > 8 active crates after M1.** Why: mining's constraint was closure, not typing speed (≈ 19.3k lines/day,
-  X-B1-10).
-- **ADR-SCOPE-03 — LOC is reported, never a control.** Why: the owner wrote "I don't care at all about LoC budgets,
-  they are dumb" (`franken_mining:docs/delivery/BUDGET-AMEND-017-fmine-cli.md:33`); mining's amendments recreated the
-  ceremony RULE 0.1 bans (E061, E064).
-- **ADR-SCOPE-04 — Every crate and boundary module has an xtask-checked contract.** Why: a fresh agent must use a
-  capability from `robot-docs` and its contract alone (§0.4 criteria 2 and 7).
-- **ADR-LIFT-01 — Lifts copy files from the FrankenSim origin, never from mining's copies.** Why: one provenance
-  chain per file; mining's adapted versions are Pattern only (B1 §6.1).
-- **ADR-LIFT-02 — The fs-atmo lift is killed; canopy wind is downstream.** Why: `fs-atmo` caps z0 at `MAX_Z0_M =
-  1.0` m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced `:108–112`) and d at 1 m (`:118–123`), so a lift
-  refuses every forest canopy (ADJ X2); `fforest-hazard` (M2, §21) writes the log law with d, z0 > 1 m.
-- **ADR-LIFT-03 — fs-evidence colour algebra is an analogue.** Why: `fs-evidence/src/color.rs:19` imports four
-  types from a 68 kB `lib.rs` whose `ValidityDomain` holds `fs_qty::QuantitySpec` (`lib.rs:472–475`), so a lift
-  would be a rewrite; `fforest-claim` owns the persisted evidence classes (ADJ X2).
+- **ADR-SCOPE-01 — Modules first, crates when earned; the atlas is spine §S9.** Why: a module written with its
+  future boundary (own CONTRACT section, no back-edges, GATE-LAYER-01 per module) splits mechanically at its
+  unlock, while a crate created early stays open until its neighbours close: mining planned 59 crates, built 42 and
+  left phase-A crates missing (E037, E057, E058). Creation is phase-gated: a crate needs its milestone open and its
+  first gate test (B1 SCOPE-2). *Rejected:* B1's 14 phase-A crates at M0 (AMEND, X2 E-02: 14 open crates for one
+  loop); a crate per concept from day one (the mining outcome).
+- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; a WIP
+  alarm at > 8 active crates after M1.** Why: mining's constraint was closure, not typing speed (≈ 19.3k
+  lines/day, X-B1-10), so the control bounds what is open, not what is written; checked on every PR (GATE-SCOPE-01),
+  an unplanned crate or verb is a CI failure, not a review argument. The alarm does not block, because M0 already
+  needs 11 crates. *Rejected:* ≤ 8 open crates as a hard control (B1 SCOPE-1, AMEND); LOC ceilings (ADR-SCOPE-03).
+- **ADR-SCOPE-03 — LOC is reported, never a control.** Why: the owner rejected LoC budgets in writing
+  (`franken_mining:docs/delivery/BUDGET-AMEND-017-fmine-cli.md:33`), and mining's 17 BUDGET-AMEND files show
+  ceilings becoming standing allowances that recreated the ceremony RULE 0.1 bans (E059, E061, E064); `fforest
+  scope status` still reports LOC as a signal. *Rejected:* LOC ceilings (B1 SCOPE-3, KILL as a control, X2 E-02);
+  per-crate LOC amendments (mining's 17 files).
+- **ADR-SCOPE-04 — Every crate and boundary module has an xtask-checked contract.** Why: §0.4 criteria 2 and 7
+  make "usable from `robot-docs` and its contract alone" part of Implemented, and an unchecked CONTRACT.md drifts
+  from its refusals and verbs, so `xtask check-contracts` requires nine headings and resolves every cited code,
+  lift and verb both ways (GATE-REG-01). *Rejected:* free-form READMEs (unchecked); crate-level contracts only
+  (boundary modules are the future crates).
+- **ADR-LIFT-01 — Lifts copy files from the FrankenSim origin, never from mining's copies.** Why: one provenance
+  chain per file (origin path, commit, blob id in `lifts.toml`) lets GATE-LIFT-01 detect drift with `git show`
+  alone; mining's adapted copies carry mining's edits, so forestry's goldens would depend on a second repository
+  (B1 §6.1). *Rejected:* lifting mining's copies (two chains); fs-* crates as dependencies (H-B1-B).
+- **ADR-LIFT-02 — The fs-atmo lift is killed; canopy wind is downstream.** Why: `fs-atmo` caps z0 at `MAX_Z0_M =
+  1.0` m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced `:108–112`) and d at 1 m (`:118–123`), while forest
+  canopies need both above 1 m, so a lift would refuse every stand it exists for (ADJ X2); `fforest-hazard` (M2,
+  §21) writes the log law with forest-range d and z0. *Rejected:* lifting and raising the caps (an edited lift
+  breaks INV-SCOPE-3 and its golden); asking upstream to raise them (its law is `FlatSiteLogLaw`; A-02 keeps
+  the pattern).
+- **ADR-LIFT-03 — fs-evidence colour algebra is an analogue.** Why: `fs-evidence/src/color.rs:19` imports four
+  types from a 68 kB `lib.rs` whose `ValidityDomain` holds `fs_qty::QuantitySpec` (`lib.rs:472–475`), so a lift
+  would drag in `fs-qty`'s nightly features or become a rewrite; `fforest-claim` owns the persisted evidence classes
+  (ADJ X2), and A-01 keeps the three-level algebra with forestry's own known answers. *Rejected:* lifting
+  fs-evidence with fs-qty; consuming it as a crate (H-B1-B).
@@ §32.2 @@
-| Candidate | Verdict | Role |
-|---|---|---|
-| Every forestry card upstream, incl. allometry, growth, kiln schedules (H-B1-G) | KILL (X2 UPHOLD) | — |
-| Physical-property data + oracle tests upstream; biological, economic, recipe cards downstream; landed packs data-consumed (H-B1-H) | SURVIVE, amended (ADJ X2) | this section |
-| Soil van Genuchten upstream (B1 P4) | KILL for now (ADJ X2) | downstream, with fuels |
-| One GATE-CARD-01 coupling M0 data checks to the M2 worker | AMEND (ADJ X2) | GATE-CARD-01a (M0), 01b (M2) |
-| A FrankenSim CLI with `--json` as subprocess (R3 §11.4) | not adopted: no such surface verified [U] | our worker binary |
-| Path airlock as in robotics (P00-OBS-3) | Pattern, graduation only | `fforest-simbridge` after GATE-FSIM-01 |
-| Mining's domain data commit `197a837fca` | Pattern for bundle shape; predates the 2026-11-09 rules (E178) | card data and tests only |
+Each verdict this part inherited (B1 H-B1-G, H-B1-H, P4; ADJ X2; R3 §11.4) is the *Rejected* line of its ADR (§32.3).
@@ §32.3 @@
-- **ADR-FSIM-01 — Upstream only physical-property card data plus oracle tests, through FrankenSim's landing
-  lane.** Why: both are on the menu (`AGENTS.md:262–265`); behaviour is computed, never put in (Rule 2).
-- **ADR-FSIM-02 — Forestry data-consumes seed-v1 bundles at a pinned commit.** Why: a contributed card is read
-  back, not hand-copied, so each physical value has one source (H-B1-H amendment).
-- **ADR-FSIM-03 — Biological, economic, recipe cards are downstream (`fforest-growth::cards` → `fforest-cards` M2).**
-  Why: pack v8 is frozen; allometry and growth are correlations (D6, E133); kiln schedules are recipes.
-- **ADR-FSIM-04 — Soil van Genuchten and wildland fuels (models, particle constants) are downstream.** Why: no
-  upstream law consumes them; they graduate when FrankenSim owns a soil-hydrology or fire-spread law.
-- **ADR-FSIM-05 — Worker studies emit reduced surfaces, each a Claim at most Estimated.** Why: reduced fidelity is
-  a lane (D7, E134); validation needs an external `fs-vvreg` corpus (L4, E135) no wood capability has.
-- **ADR-FSIM-06 — No direct FrankenSim consumption in M0–M3 (H-B1-B KILL); graduation only through
-  GATE-FSIM-01.** Why: Component v0, a path-only build on another nightly, nothing above L2.
+- **ADR-FSIM-01 — Upstream only physical-property card data plus oracle tests, through FrankenSim's landing
+  lane.** Why: both are on FrankenSim's accepted menu (`AGENTS.md:262–265`), and its Rule 2 (behaviour is computed,
+  never put in) keeps correlations and recipes out; physical values such as SG, MOE, Mp and shrinkage are
+  measurements every FrankenSim law can reuse (H-B1-H, SURVIVE as amended by ADJ X2). *Rejected:* every forestry
+  card upstream, allometry, growth and kiln schedules included (H-B1-G, KILL, X2 UPHOLD); mining's data commit
+  `197a837fca` as the template (predates the 2026-11-09 rules, E178; bundle shape only).
+- **ADR-FSIM-02 — Forestry data-consumes seed-v1 bundles at a pinned commit.** Why: a contributed card read back
+  at the pin has one source per value, FrankenSim's bundle at a blob id, so an upstream correction reaches
+  forestry by a pin bump that GATE-CARD-01a checks offline, never by a hand edit (H-B1-H amendment). The gate is
+  split so M0 never waits on the M2 worker. *Rejected:* hand-copied values (two sources); one GATE-CARD-01 coupling
+  M0 data checks to the M2 worker (AMEND, ADJ X2); linking fs-matdb (H-B1-B).
+- **ADR-FSIM-03 — Biological, economic, recipe cards are downstream (`fforest-growth::cards` → `fforest-cards`
+  M2).** Why: pack v8 is frozen at schema 8 and a bump needs a migration and a policy record (§32.1); allometry and
+  growth are fitted correlations (D6, E133) and kiln schedules are recipes, so upstream would ask FrankenSim to own
+  claims no FrankenSim law reads; format identity (§32.5) lets a card that later lands upstream retire by a pin
+  bump. *Rejected:* upstream placement (H-B1-G, KILL); a forestry-only card format (blocks graduation).
+- **ADR-FSIM-04 — Soil van Genuchten and wildland fuels (models, particle constants) are downstream.** Why: no
+  upstream law consumes them: fs-porous uses van Genuchten only as the capillary closure of a 1D multiphase solver
+  (§32.1), and there is no fire-spread law; they graduate when FrankenSim owns one. *Rejected:* soil van Genuchten
+  upstream now (B1 P4, KILL for now, ADJ X2); fuels as matdb packs (OPEN-FSIM-CARDDATA asks whether ever).
+- **ADR-FSIM-05 — Worker studies emit reduced surfaces, each a Claim at most Estimated.** Why: reduced fidelity is
+  its own lane (D7, E134), and validation above Estimated needs an external `fs-vvreg` corpus (L4, E135) that no
+  wood capability has; a surface fitted offline and read by a golden-tested reader keeps FrankenSim out of the gym
+  loop and makes each surface a pinned, hashed artifact (GATE-WORKER-01). *Rejected:* a FrankenSim `--json` CLI as
+  subprocess (R3 §11.4; no such surface verified [U]); the worker inside a gym step (INV-WORKER-1); Validated on
+  handbook agreement (no external corpus).
+- **ADR-FSIM-06 — No direct FrankenSim consumption in M0–M3 (H-B1-B KILL); graduation only through
+  GATE-FSIM-01.** Why: FrankenSim is Component v0, builds path-only on another nightly with an unpinned asupersync
+  (§30.1, C001) and has nothing above L2 (E136); direct use would import all three into main. *Rejected:* becoming
+  a FrankenSim domain (H-B1-B, KILL, X2 UPHOLD); the robotics path airlock before GATE-FSIM-01 (P00-OBS-3: Pattern,
+  graduation only; it is the shape of the later `fforest-simbridge`).
@@ §33.2 @@
-| Candidate | Verdict | Role in FrankenForestry | Anchors |
-|---|---|---|---|
-| Public REIT 10-K/10-Q filings as primary calibration corpus | **KILL** as primary; **KEEP** sliver | Macro-regional granularity (`PU` coverage 0/5); retained only as `M2+` `REIT-MACRO-CHECK` (`MVC-1`) and candidate facts-only quarterly realized-price stream `[U]`. | `H-B5-A` (`bb-czv`), `X4 §2/§4`, `E265`, `E284` |
-| Scrape paid-proxy Southern extension PDFs (MS State, UADA) or use OSM/GEE in production | **KILL** | Repackages licensed Timber Mart-South (`E281`), attaches ODbL share-alike (`E280`), or violates Google Earth Engine commercial terms (`E280`). Hard-refused (`T4`). | `E276–E283`, `R6 §4`, `X4 §2` |
-| Dual-clock pooled PNW + Southern `n_eff >= 35` claim inside 12–18 months | **KILL** as pooled claim; **DOWNGRADE** | Pooling WA DNR/BCTS with TTPT/LDAF launders PNW auction data into a Southern claim (`X4 §3.1`); Southern epochs reach `6–8` at M12 (`C100`). WA DNR/BCTS stay as ledger shakedown + PNW fast-clock lane (`≈ 290/yr`, `C062`). | `H-B5-E` (`bb-b3d`), `X4 §3.1`, `ADJ X4 #1–2`, `C059`, `C062` |
-| Louisiana LDAF as co-equal Southern stumpage anchor with TTPT | **DOWNGRADE** | Q1/Q2-2026 pine cell suppression hit `6/15 (40%)` and `8/15 (53%)` with a `-28%` prior-quarter revision (`$62.48 -> $44.96/MBF Doyle`, chip-n-saw `-31%`, verified `C100`) and Doyle/cord unit mismatch vs TTPT `$/ton`. Demoted to `VAL` stream with `Redacted` cells and `OutcomeVintageRule`. | `X4 §3.2`, `ADJ X4 #1`, `C100`, `E263` |
-| Pure-Rust `fforest-geo` + 3DEP CHM/lidar on M0 critical path | **DOWNGRADE** | M0–M1 wedge spatial content is `20–30` strata × `3–5` mills (`<= 25` haul cells); CHM requires LAS/LAZ processing (`PM-3`). First Landbase compiles via external oracle lane (`Transferred`) by Month 2 (`3DEP` 30 m/10 m DEM stays in `MVC-0`); CHM/lidar move to `MVC-1`; `fforest-geo` matures off the M0 gate in `ingest/`. | `H-B1-F`, `X4 §3.5`, `ADJ X4 #7`, `C097`, `E120–E123` |
-| Unversioned live federal URLs + FVS-SN direct in hot gym loop | **KILL** | Exposed to 2026 USFS/GHGRP/Treesearch decay (`E269`, `E275`), retroactive FIADB `MODIFIED_DATE` edits (`C055–C056`), and FVS offline-only bottleneck (`X4 §3.6`). Replaced by M0 Week-1 SHA-256 mirrors, pinned `EVALID` snapshots, and the `M-FVS-SN` Rust lift + offline subprocess Oracle. | `C009`, `C056`, `X4 §3.6`, `ADJ X4 #8`, `E286` |
-| Grounded analog worlds + 4-tier licence firewall + per-domain public-resolver tape | **SURVIVE (amended)** | Core public-data architecture: `T1–T4` firewall, statutory/OCAP/PII guards, M0 Week-1 mirror, TTPT + TX FIA primary Southern anchor, per-domain cluster-aware resolution (pooled multi-state `FIA` plot panels + `WA DNR/BCTS` auctions for powered skill; `TTPT`/`LDAF`/`LANDFIRE`/`NBAC` for monitors). | `H-B5-E`, `ADJ X4`, `C052`, `C057`, `C062`, `C100`, `IW-08`, `IW-22` |
+Each verdict this part inherited (H-B5-A, H-B5-E, H-B1-F; X4; ADJ X4) is the *Rejected* line of its ADR (§33.3).
@@ §33.3 @@
-- **ADR-DATA-01 — Four-tier licence firewall enforced at ingest and export (`DESIGN`; `E276–E283`, `R6 §4`).** Every
-  external source enters through a registered `LicenseTier` (`T1PublicDomain`, `T2OpenAttribution`,
-  `T3IsolatedOrFactsOnly`, `T4Banned`). `T4` sources are hard-refused at constructor time (`FFOREST-REF-251`); `T2`
-  datasets propagate mandatory attribution strings into a machine-generated `NOTICE` bundle on every export; `T3`
-  copyleft/copyrighted/policy-bound software and documents remain behind subprocess or facts-only boundaries and are
-  never linked into Rust binaries or redistributed verbatim. Derived artifacts carry the full `LicenceSet` union under
-  joins (`IW-22`).
-- **ADR-DATA-02 — TTPT + TX FIA as sole primary Southern anchor; LDAF as VAL-only (`DESIGN`; `ADJ X4 #1`, `C100`,
-  `E289`).** East Texas Timber Price Trends (`TTPT`, bimonthly, `$/ton`) plus Texas FIADB remeasured plots anchor the
-  `M0–M1` Southern wedge (`Analog-SabinePine-01`). Louisiana LDAF quarterly reports (`$/MBF Doyle` and `$/standard
-  cord`) are ingested strictly as a `VAL`/plausibility stream preserving suppressed cells as `KnowledgeState::Redacted`,
-  retaining native Doyle/cord bases without silent conversion (`E234`), and binding `OutcomeVintageRule` up front.
-- **ADR-DATA-03 — Per-domain calibration with release-epoch clustering (`DESIGN`; `ADJ X4 #2`, `C052`, `C057`, `C059`,
-  `C062`, `C066`).** Calibration and skill scores are reported strictly per `(region, estimand, lane, baseline, window)`
-  with release epochs as clusters; regions are never pooled to substantiate a single-region claim. Within 24 months,
-  Southern stumpage (`TTPT`, `10–11` periods, `n_eff ≈ 12–55`, `C059`) carries descriptive scores, coverage monitors,
-  and e-process paths only — never a powered skill claim (`PM-6`, `C099`). Powered real-world skill gates inside 24
-  months run exclusively on high-count lanes: pooled multi-state FIA remeasured plot panels (`C052`, `C057`) and
-  `WA DNR` / `BCTS` public auctions (`C062`), with eligibility and power thresholds owned by `P2 §10`.
-- **ADR-DATA-04 — M0 Week-1 mirroring and pinned first-publication snapshots (`DESIGN`; `E269–E275`, `C055–C056`,
-  `C100`).** At-risk federal series (FIADB state SQLites, EPA GHGRP Subpart AA RY2015–RY2025, Treesearch cost/taper
-  PDFs, TPO reports, pre-2025 IDS geodatabases + survey extents, LF 2025 CONUS Final, TreeMap 2023) are mirrored
-  locally in M0 Week 1 with `content_sha256`, `terms_sha256`, canonical URL, and retrieval `RecordTime`. Because both
-  FIADB (`GA_POP_EVAL` `MODIFIED_DATE` batches `2023-08-11`, `2023-11-03`, `2025-02-12`, `C055`) and Southern price
-  series (`TTPT` footnote 4 & re-uploads; `LDAF` `-28%` revision, `C056`, `C100`) retroactively revise published
-  values, every forecast lane resolves against a hashed first-publication snapshot and records subsequent revisions as
-  separate ledger events.
-- **ADR-DATA-05 — Statutory confidentiality and de-fuzzing ban (`DESIGN`; `E253`, `E278`, `E282`, `E293–E294`).**
-  Under `7 U.S.C. § 2276` (`FACT`, `E293`; linked via `16 U.S.C. § 1642(e)` `[U]`, `E294`), `fforest-ingest` prohibits
-  any join matching public perturbed FIA coordinates to 3DEP lidar, NAIP, or parcel geometry to recover true plot
-  locations (`FFOREST-REF-252`). `PLT_CN`-to-TreeMap joins remain strictly internal to `ingest/`; exported gym worlds
-  emit anonymized synthetic stands (`Analog-SabinePine-01`, `Analog-SouthREIT-A`) with parcel owner PII stripped prior
-  to staging (`FFOREST-REF-265`) and zero synthetic attribution to real public companies or real Indigenous Nations
-  (`FFOREST-REF-266`, `E284`).
-- **ADR-DATA-06 — Absence-is-not-zero and obs-vs-model typing (`DESIGN`; `E021`, `E255`, `E257`, `E270–E271`).**
-  Every `DataSourceRecord` declares `is_observation: bool` so modelled priors (TreeMap, BIGMAP, NIDRM, FSim, NTEMS,
-  VDYP) are never silently treated as measured observations (`FFOREST-REF-256`). Coverage holes (post-2024 IDS unflown
-  extents, GEDI north of `51.6°N`, missing SSURGO `forprod` rows, retired NHD/Suomi-NPP gaps) emit
-  `KnowledgeState::NotObservable` paired with coverage masks — never zero (`FFOREST-REF-254`).
-- **ADR-DATA-07 — Oracle-lane Landbase by Month 2; `fforest-geo` off the M0 gate (`DESIGN`; `ADJ X4 #7`, `ADJ X2`,
-  `C097`).** First `MVC-0` Landbases compile via an isolated external GIS preprocessing lane (`T3` oracle scripts,
-  marked `Transferred`, never gate-eligible for area certification) by Month 2 so the `M0` kernel loop never waits on
-  pure-Rust GeoTIFF/polygon readers (`PM-3`). `MVC-0` includes `3DEP` 30 m/10 m DEM terrain (`P3A §13` step 6);
-  `fforest-geo` matures in parallel inside `ingest/`, and `3DEP` lidar point clouds / 1 m DEM / CHM defer to `MVC-1`
-  (`M2`), with `MVC-0` modelling cruise purchases via a synthetic obs model (`ADJ X4 #7`).
-- **ADR-DATA-08 — FVS is an offline Oracle; the Rust lift is the truth member (`DESIGN`; `C009–C010`, `ADJ X7 #5/#9`).**
-  `FVS` (US public domain, `license.txt:3–7`; third-party components excepted `:14–20`, tag `2027.1.1` / pin `5315d09e`,
-  `C009`) runs strictly as a pinned Linux subprocess Oracle outside every Cargo graph for fixtures and parity
-  (`GATE-GROW-ORACLE-01`, `§14`). Inside the sealed gym truth family, the primary action-responsive member is the
-  `M-FVS-SN` Rust lift (`§14`); `FVS-SN-Surrogate@digest` enters only if `KILL-GROW-LIFT` fires, carrying its residual
-  inside the family. The data lane supplies FVS inputs and archives outputs; it owns no growth gate.
-- **ADR-DATA-09 — Quarantine-on-import and dialect registry (`DESIGN`; `B7 §6.7`, `INV-P2`).** All inbound files
-  (public PDFs/CSVs/rasters, contractor scale tickets, partner data rooms) pass through `ImportQuarantineRegion` in
-  `fforest-ingest` using bounded pure-Rust parsers, an explicit `registries/dialects.toml` row fixing unit, basis,
-  support, CRS, and time zone per column (`FMT-DIALECT-1`), length-capped/control-stripped `Untrusted<Text>` wrappers,
-  and a zero-silent-drop `QuarantineReport`. Unregistered dialects refuse (`FFOREST-REF-260`).
-- **ADR-DATA-10 — Zero silent stand-ins and strict synthetic partition (`DESIGN`; `E066`).** Missing registered files
-  return `FFOREST-REF-267` (exit 8) and hash mismatches return `P2 FFOREST-REF-218` (exit 8), naming every affected
-  path; no code path silently substitutes synthetic defaults. Every synthetic fixture carries an unremovable
-  `synthetic: true` envelope bit that disqualifies it from real-data calibration or reconciliation gates
-  (`FFOREST-REF-259`).
+- **ADR-DATA-01 — Four-tier licence firewall at ingest and export (DESIGN; E276–E283, R6 §4).** Every source has one
+  `LicenseTier`: T1 public domain, T2 open attribution, T3 isolated or facts-only, T4 banned. T4 is refused at
+  construction (251); T2 exports carry a generated FMT-NOTICE-1 bundle; T3 software and documents stay behind a
+  subprocess or facts-only boundary; derived artifacts carry the `LicenceSet` union (IW-22). Why: the free-data
+  universe mixes federal public domain, attribution licences, copyrighted state PDFs and paid series republished by
+  extension offices (E276–E283), and one tainted row (a TMS price in an MS State report, E281) makes every derived
+  world unshippable, so taint is a type checked at the boundary, not a review; a union, not a maximum, keeps every
+  notice the inputs require. *Rejected:* scraping paid-proxy extension PDFs, OSM or GEE in production (KILL: TMS
+  republished, E281; ODbL share-alike and GEE commercial terms, E280); a public/private split (cannot express
+  facts-only or subprocess-only use); inferring T1 from a `.gov` host (E279).
+- **ADR-DATA-02 — TTPT + TX FIA are the sole primary Southern anchor; LDAF is VAL-only (DESIGN; ADJ X4 #1).** TTPT
+  (bimonthly, $/ton) and Texas FIADB remeasured plots anchor the M0–M1 wedge; LDAF ($/MBF Doyle, $/cord) is a
+  plausibility stream with suppressed cells kept `Redacted`, native units unconverted (E234) and its
+  `OutcomeVintageRule` bound up front. Why: TTPT's lag is verified at 46–72 days (§33.9), while LDAF suppressed 40% and
+  53% of pine cells in Q1/Q2-2026 and revised a quarter by −28% (C100; E.4), so as an anchor it would inject
+  missingness, revision and a unit conversion into the wedge. *Rejected:* LDAF as co-equal anchor (DOWNGRADE, X4
+  §3.2); REIT 10-K/10-Q filings as the primary corpus (KILL, H-B5-A: regional granularity, PU coverage 0/5; kept as
+  the M2+ REIT-MACRO-CHECK).
+- **ADR-DATA-03 — Per-domain calibration with release-epoch clustering (DESIGN; ADJ X4 #2).** Scores are reported
+  per (region, estimand, lane, baseline, window) with release epochs as clusters; powered skill gates inside 24
+  months run only on pooled multi-state FIA plot panels and WA DNR/BCTS auctions; eligibility and power are P2
+  §10's. Why: Southern stumpage reaches 10–11 TTPT periods in 24 months, n_eff ≈ 12–55 (C059), with no powered
+  skill for δ < ≈ 0.35 (§33.9), and pooling ≈ 290 auctions a year into a Southern claim launders PNW data into it
+  (X4 §3.1); clustering by release epoch counts the units that are independent. *Rejected:* the dual-clock pooled
+  PNW + South n_eff ≥ 35 claim inside 12–18 months (KILL, H-B5-E: Southern epochs reach 6–8 at M12, C100);
+  unclustered fixed-n tests (they assume a design effect C057 says is unmeasured).
+- **ADR-DATA-04 — M0 Week-1 mirroring and pinned first-publication snapshots (DESIGN; C055–C056).** The at-risk
+  series of §33.8 are mirrored in M0 Week 1 with `content_sha256`, `terms_sha256`, canonical URL and `RecordTime`;
+  every lane resolves against a hashed first-publication snapshot and logs later revisions as separate events. Why:
+  federal sources are eroding now (§33.1), and FIADB (`MODIFIED_DATE` batches, C055) and Southern price series
+  (TTPT footnote 4, LDAF −28%, C056, C100) revise published values, so a forecast resolved against a live URL can be
+  scored on a number that did not exist at registration (INV-P4). *Rejected:* unversioned live federal URLs in the
+  gym loop (KILL, C056, E269, E275); final revisions everywhere (only per lane, via `FinalRevisionAtHorizon`, §33.4).
+- **ADR-DATA-05 — Statutory confidentiality and the de-fuzzing ban (DESIGN; E253, E293–E294).** No join may match
+  perturbed FIA coordinates to 3DEP, NAIP or parcel geometry (252); `PLT_CN`-to-TreeMap joins stay inside
+  `ingest/`; exported worlds carry synthetic stands under `Analog-*` aliases, parcel PII stripped (265) and no real
+  company or Nation named (266). Why: 7 U.S.C. § 2276 bars disclosure of FIA/TPO data except in statistical form
+  (E293; the 16 U.S.C. § 1642(e) link is [U], OPEN-DATA-5), and public coordinates are perturbed 0.5–1 mi with
+  ~20% of private plots swapped (E253; E.2 FIADB row) precisely so they cannot be joined back. *Rejected:* "plot finder" joins to
+  sharpen calibration (the breach itself); true coordinates by agreement (outside M0–M4; OPEN-DATA-8 decides
+  MVC-2).
+- **ADR-DATA-06 — Absence is not zero; observations are typed (DESIGN; E255, E257, E270–E271).** Every
+  `DataSourceRecord` declares `is_observation`, so modelled priors (TreeMap, BIGMAP, NIDRM, FSim, NTEMS, VDYP) never
+  pass as measurements (256), and coverage holes emit `NotObservable` with a mask, never 0 (254). Why: the holes are
+  large and growing (IDS covered < 25% of its normal California area in 2025 and stopped in the Eastern Region in
+  2023, E270; GEDI stops at 51.6°N), and a zero or a prior admitted as `Measured` silently biases every fit downstream. *Rejected:*
+  zero-fill of unflown areas; TreeMap pixels as plot observations (255).
+- **ADR-DATA-07 — Oracle-lane Landbase by month 2; `fforest-geo` off the M0 gate (DESIGN; ADJ X4 #7).** The first
+  MVC-0 Landbases compile through an external GIS lane (T3, `Transferred`, never gate-eligible for area
+  certification, 259), with 3DEP 30 m/10 m DEM in MVC-0 and lidar, 1 m DEM and CHM in MVC-1 (M2); `fforest-geo`
+  matures inside `ingest/`. Why: the wedge's spatial content is 20–30 strata × 3–5 mills (≤ 25 haul cells), and CHM
+  needs LAS/LAZ processing (PM-3), so pure-Rust readers as a precondition would stall the kernel loop on
+  infrastructure. *Rejected:* pure-Rust `fforest-geo` + 3DEP CHM/lidar on the M0 critical path (DOWNGRADE, H-B1-F,
+  X4 §3.5); external geo crates (H-B1-D, KILL).
+- **ADR-DATA-08 — FVS is an offline subprocess Oracle; `M-FVS-SN` is the truth member (C009; P3A ADR-GROW-11).**
+  The data lane pins FVS inputs and outputs (US public domain, `5315d09e`, App. E.6/F.1) and owns no growth gate.
+  Why: FVS is an offline-only bottleneck in the gym loop (X4 §3.6), while P3A's lift is action-responsive and
+  replayable under INV-P5. *Rejected:* FVS-SN called directly in the gym loop (KILL, X4 §3.6); the surrogate as
+  primary (only under P3A's KILL-GROW-LIFT).
+- **ADR-DATA-09 — Quarantine on import and a dialect registry (DESIGN; B7 §6.7, INV-P2).** Every inbound file
+  passes `ImportQuarantineRegion` with bounded parsers, a `registries/dialects.toml` row fixing unit, basis,
+  support, CRS and time zone per column (FMT-DIALECT-1), `Untrusted<Text>` wrappers and a zero-drop
+  `QuarantineReport` (260, 261). Why: every imported file is untrusted input (B7 §6.7, INV-P2), and a dialect row makes each parse reproducible and each unit explicit. *Rejected:* schema inference from
+  headers (guesses units); parsers that skip bad rows (silent drops).
+- **ADR-DATA-10 — Zero silent stand-ins; a strict synthetic partition (DESIGN; E066).** A missing registered file
+  returns 267 and a digest mismatch P2 218, naming every path; every synthetic fixture carries an unremovable
+  `synthetic: true` bit that real-data gates refuse (259). Why: mining's M0 figures all came from in-code
+  stand-ins (E066), indistinguishable from real ones once they reached a score. *Rejected:* fallback to synthetic
+  defaults; a removable synthetic flag.
@@ §34.2 @@
-  digest of FA's exit table (`registries/exit_codes.toml:30–34`; §25.4 translates it). Why: FA was RED at its last
-  verified tip (`README.md:16`; E078), and its exits and JSON are the contract a silent upgrade would change.
+  digest of FA's exit table (`registries/exit_codes.toml:30–34`; §25.4 translates it). Why: FA was RED at its last
+  verified tip (`README.md:16`; E078), and its exits and JSON are the contract a silent upgrade would change.
+  *Rejected:* tracking FA HEAD (moves the contract under the bridge); vendoring FA source (a fork, which
+  KILL-FA-BRIDGE forbids).
@@ §34.4 @@
-**ADR-UA-01 — Every ask carries a fail-closed local path and a needed-by milestone,** so no milestone waits on a
-sibling. Why: an ask without a fallback is a hidden dependency. The lead routes asks, with the owner's approval,
+**ADR-UA-01 — Every ask carries a fail-closed local path and a needed-by milestone (`none` when the local path is
+complete),** so no milestone waits on a sibling. Why: an ask without a fallback is a hidden dependency on a
+schedule forestry does not control. *Rejected:* milestones that wait on asks; editing siblings (INV-UA-1). The lead
+routes asks, with the owner's approval,
~~~

**Net: +3,857 bytes**, by section §30 +2,881, §31 +1,439, §32 +1,275, §33 −2,022, §34 +284. The §33 ADRs shrink:
their anchor lists move into the *Rejected* lines, and their restated facts become citations of §33.1, §33.9 and E.4.

---

## C3. Lift L-02 omits `payne.rs`; L-04's golden needs an origin run (P5A §31.7)

**Analysis.**
- **The claim.** L-02's "Closure facts" cell is labelled FACT: `det.rs:24` `mod extended;`, `extended.rs:3` uses
  `dd`, `dd.rs:15` uses `eft`.
- **What `git show` finds at `f2cc89fb85`.**
  - `det.rs:159,178,203,443` call `crate::payne::reduce_pio2_large`, the Payne–Hanek reduction for `sin`, `cos` and
    `tan` when |x| > `TRIG_DOMAIN`.
  - `det/extended.rs:32` calls `crate::payne::reduce_pio2_large_dd`.
  - `payne.rs` is 342 lines. It uses only `crate::dd::Dd`, and fs-math has no dependencies.
- **The consequence.** Lifted as listed, `lift::det` does not compile. GATE-LIFT-01 fails at M0 in WP-00.
- **Why an agent cannot simply fix it.** INV-SCOPE-3 forbids editing a lift in place. Dropping the trig functions
  would be an edit, so the agent would have to ask a human.
- **The fix.** Add the file to the row. Add a golden that exercises the large-argument path, because nothing else in
  the row's goldens reaches it.
- **L-04.** Its library code uses only `fs_math::det`, which is fine. But its origin tests need the dev-dependencies
  `fs-obs`, `fs-rand` and `fs-surrogate`, so "10³ e-process paths equal" cannot be lifted with the tests. The golden
  must come from an origin run at the pin.

~~~diff
@@ §31.7 @@
-| L-02 | `fs-math/src/{det.rs, det/extended.rs, dd.rs, eft.rs}` (844 + 110 + 269 + 137 lines) | `lift::det` | `det.rs:24` `mod extended;`; `extended.rs:3` uses `crate::dd::Dd`; `dd.rs:15` uses `eft` | fixed-order sums equal on 10⁴ vectors | M0 |
+| L-02 | `fs-math/src/{det.rs, det/extended.rs, dd.rs, eft.rs, payne.rs}` (844 + 110 + 269 + 137 + 342 lines) | `lift::det` | `det.rs:24` `mod extended;`; `det.rs:159,178,203,443` and `extended.rs:32` call `crate::payne` (Payne–Hanek reduction above `TRIG_DOMAIN`); `extended.rs:3` and `payne.rs:17` use `crate::dd::Dd`; `dd.rs:15` uses `eft`; fs-math has no dependencies | fixed-order sums equal on 10⁴ vectors; `sin`, `cos`, `tan` bit-equal to origin on 10⁴ arguments, half above `TRIG_DOMAIN` | M0 |
-| L-04 | `fs-eproc` whole crate (`lib.rs`, `bernoulli.rs`, `hardening.rs`; 1,303 non-blank lines) | `fforest-verify::monitors::eproc` | `lib.rs:32` `use fs_math::det` resolves to L-02 | 10³ e-process paths equal | M0 |
+| L-04 | `fs-eproc` whole crate (`lib.rs`, `bernoulli.rs`, `hardening.rs`; 1,303 non-blank lines) | `fforest-verify::monitors::eproc` | `lib.rs:32` `use fs_math::det` resolves to L-02; origin tests need dev-deps fs-obs, fs-rand, fs-surrogate, so tests are not lifted | 10³ e-process paths equal to an Oracle run of the origin crate at the pin (`git archive` export, its toolchain) | M0 |
~~~

**Net: +430 bytes.**

---

## C4. Wood physics stated in the plan; the EMC card has landed; completeness per equation (P5A §32)

**Analysis.**
- **R2 §1 gaps.** The plan names "Eq. 4-9 shrinkage, Eq. 5-3 moisture adjustment" but states neither formula.
  Eq. 4-9 has no known answer (R1 finding 15), and Sitka's `dimensional` axis needs a convention row that the plan
  never locates.
- **A sibling fact the plan misses.** At the pin, FrankenSim has already landed the FPL Hailwood–Horrobin EMC:
  - the pack `wood-emc-hailwood-horrobin-fpl-gtr282`, with 13 coefficients, valid 271.95–405.35 K and RH 0.05–0.95,
    landed in `d7cae69f9c` on 2026-10-23;
  - the law `equilibrium_moisture_content`, as Eq. 4-5 in `wood_moisture.rs:6–8,59–110`.

  So §32.4 P5a, UA-FSIM-6 and OPEN-FSIM-EMC ask for something half of which exists. Forestry can data-consume the EMC
  card at M0: it is landed, so INV-CARD-1 is satisfied. What is still missing is the fs-porous adapter, the board
  description and the diffusion oracle.
- **A design improvement.** `LawCompleteness` is per law. `WoodMoistureLaw::from_card` needs all five claims, so it
  refuses loblolly, the wedge species, outright. But Eq. 4-9 needs only S₀ and M_fs, and loblolly has both
  (`properties.tsv:16,22`).

  Forestry writes its own analogues (§32.5), so completeness can be per equation: loblolly shrinkage and density
  work at M0 for green-ton and volume conversions (FS-1), and Eq. 5-3 still refuses with 532. Parity with
  fs-material (GATE-CARD-01b) stays on complete species. Loblolly's Eq. 4-9 is covered by an in-plan known answer.

**Known answers.** These are DERIVATION, computed with `python3` from the card values. The formula forms were checked
against `wood_moisture.rs` at the pin.
- EMC at 21.1 °C and h = 0.65 is **11.9585%**.
- Loblolly at M = 15% gives S = **6.15%** and V/V_green = **0.9385**.
- Sitka at 12, 18 and 24% gives 10,800.000, 9,813.452 and 8,917.023 MPa. The plan already has these.

**Routes.** In P3B §18.7, the "empirical batch envelope" can take Eq. 4-5 as its final-MC target: the EMC at the
schedule's last dry-bulb temperature and RH. That closes half of R1 finding 1's gap without the worker.

~~~diff
@@ §32.1 base-fact table, after the WoodMoistureLaw row @@
+| The FPL Hailwood–Horrobin EMC (Eq. 4-5) has landed: pack `wood-emc-hailwood-horrobin-fpl-gtr282` (13 coefficients, valid 271.95–405.35 K, RH 0.05–0.95; `d7cae69f9c`, 2026-10-23), read by `equilibrium_moisture_content` | `wood_moisture.rs:6–8,59–110` |
@@ §32.4 @@
-| **P5a** | wood-board description, Hailwood–Horrobin EMC adapter, analytical-diffusion oracle on fs-porous | fs-porous | upstream (UA-FSIM-6); schedules are not matdb | M2 | kiln surfaces (§18) |
+| **P5a** | wood-board description; fs-porous sorption closure over the landed Eq. 4-5 card (§32.1); analytical-diffusion oracle | fs-porous | upstream (UA-FSIM-6); schedules are not matdb | M2 | kiln surfaces (§18) |
@@ §32.5 @@
-  unit, basis, validity box, evidence class and source (pack @ rev, line). It implements the handbook forms
-  forestry needs (Eq. 4-9 shrinkage, Eq. 5-3 moisture adjustment) as analogues of fs-material, never linking it.
+  unit, basis, validity box, evidence class and source (pack @ rev, line). It implements three FPL-GTR-282 forms
+  as analogues of fs-material, never linking it (`wood_moisture.rs:6–12`; M moisture % here, a fraction in fs-material; T °C; h relative humidity):
+  - **Eq. 4-5 (EMC):** M = (1800/W)·[Kh/(1 − Kh) + (K₁Kh + 2K₁K₂K²h²)/(1 + K₁Kh + K₁K₂K²h²)], each of W, K, K₁,
+    K₂ = c₀ + c₁T + c₂T² from the EMC card. Known answer: 21.1 °C, h = 0.65 → 11.9585%.
+  - **Eq. 4-9 (shrinkage below M_fs):** S(M) = S₀(1 − M/M_fs); V(M) = V_green(1 − S(M)). Known answer: loblolly
+    (S₀ = 12.3%, M_fs = 30%, `properties.tsv:16,22`) at 15% → S = 6.15%, V/V_green = 0.9385.
+  - **Eq. 5-3 (property below M_p):** P(M) = P₁₂(P₁₂/P_g)^((12 − M)/(M_p − 12)); known answers in GATE-CARD-01a.
-  `SgBasis::Basic`; a `dimensional` moisture axis maps to dry basis only through an explicit per-pack row. An
-  unmapped property is refused (FFOREST-REF-531), never guessed.
+  `SgBasis::Basic`; a `dimensional` moisture axis maps to dry basis only through a row in
+  `registries/card_conventions.toml` (FMT-CARDCONV-1: pack, axis, basis, citation). M0 ships one row, Sitka
+  (`spruce-sitka-fpl-gtr282/manifest.tsv:10`), which GATE-CARD-01a needs. An unmapped property is refused (531).
@@ §32.10 @@
-pub struct LawCompleteness { pub law: LawId, pub species: SpeciesId, pub present: Vec<PropertyName>,
-                             pub missing: Vec<PropertyName> }   // WoodMoistureLaw, loblolly: 3 present, 2 missing
+pub struct LawCompleteness { pub law: LawId, pub equation: EquationId /* Eq4_5 | Eq4_9 | Eq5_3 */,
+    pub species: SpeciesId, pub present: Vec<PropertyName>, pub missing: Vec<PropertyName> }
+    // loblolly: Eq4_9 complete; Eq5_3 missing green MOE and Mp
-- **INV-CARD-3.** A law analogue runs only on a card complete for that law (`LawCompleteness`).
+- **INV-CARD-3.** An analogue runs only on a card complete for its equation (`LawCompleteness`), so loblolly's
+  Eq. 4-9 runs at M0 while its Eq. 5-3 refuses (532).
@@ §32.13 @@
-| GATE-CARD-01a | offline: BLAKE3 of each cached bundle against CardPin; TSV grammar, units, validity, basis mapping of each consumed row; law-analogue known answers | 0 digest, parse or mapping errors. Eq. 5-3 on Sitka (`properties.tsv:49,61,64`: P12 = 10,800 MPa, Pg = 8,500 MPa, Mp = 27%) gives 10,800.000, 9,813.452, 8,917.023 MPa at 12, 18, 24% MC (DERIVATION, `python3`), rel. error ≤ 10⁻¹². FPL white ash: 103,000 × (103,000 / 66,000)^(4/12) = 119,472.6 kPa vs handbook 119,500, within 50 kPa (origin's test, `wood_moisture.rs:809–815`). Planted negative: loblolly reports 3 of 5 and is refused (REF-532) | M0 |
+| GATE-CARD-01a | offline: BLAKE3 of each cached bundle against CardPin; TSV grammar, units, validity, basis mapping of each consumed row; analogue known answers | 0 digest, parse or mapping errors. Eq. 5-3 on Sitka (`properties.tsv:49,61,64`: P12 = 10,800 MPa, Pg = 8,500 MPa, Mp = 27%) gives 10,800.000, 9,813.452, 8,917.023 MPa at 12, 18, 24% MC; FPL white ash: 103,000 × (103,000 / 66,000)^(4/12) = 119,472.6 kPa vs handbook 119,500, within 50 kPa (`wood_moisture.rs:809–815`); Eq. 4-5 and 4-9 as §32.5 (DERIVATION, `python3`); rel. error ≤ 10⁻¹². Planted negative: loblolly Eq. 5-3 refused (532) while its Eq. 4-9 passes | M0 |
@@ §32.14 @@
-| OPEN-FSIM-EMC | Can fs-porous take the Hailwood–Horrobin EMC through an adapter without fitting GAB (R3 §11.2 A) | FrankenSim owner + worker builder | M2 | refuse kiln cases without a declared closure |
+| OPEN-FSIM-EMC | Can fs-porous take the landed Eq. 4-5 card (§32.1) as its sorption closure through an adapter, without fitting GAB (R3 §11.2 A) | FrankenSim owner + worker builder | M2 | downstream kiln surfaces declare the Eq. 4-5 card; cases without a declared closure refuse (535) |
@@ §34.4 @@
-| UA-FSIM-6 | frankensim | P5a board description, EMC adapter, diffusion oracle | WS-KILN | handbook-fitted surfaces | M2 |
+| UA-FSIM-6 | frankensim | P5a board description, fs-porous adapter for the landed Eq. 4-5 card, diffusion oracle | WS-KILN | handbook-fitted surfaces on the landed EMC | M2 |
~~~

**Net: +1,294 bytes.**

---

## C5. Complete FMT-SURF-1 (P5A §32.8)

**Analysis.** FMT-SURF-1 is the only worker-to-main crossing, and the gym calls it in the inner loop. Five things are
missing, and two implementers would choose differently on each:
- `SurfaceAxis`, `InputRecord` and `StudyId` are undefined anywhere in the plan (grep).
- `values: Vec<f64>` has no layout.
- The BLAKE3 digest has no stated scope.
- `fforest surface query --at axis=value` gives no rule for a point between knots.
- Categorical axes (species, schedule) have no rule at all.

**What this change adds.**
- A row-major layout and finite little-endian `f64` values.
- A digest over the canonical header plus the value bytes.
- Multilinear interpolation on continuous axes and exact matching on categorical ones. That makes the cost 2^d
  corner reads, with d ≤ 4 for WS-KILN.
- Refusal outside the box, already code 533.
- **A fit residual: the robustness gain.** A reduced surface is used as a Claim, yet today it carries no statement
  of its own interpolation error. The worker also runs held-out points at cell centres, records the error found
  there, and each query's Claim carries the residual as its half-width. Cost: 30 extra WS-KILN runs, 55 min instead
  of 50 per pin.
- **The writer.** The worker stages its output, and C6's promotion moves it into `exchange/`.

~~~diff
@@ §32.8 @@
-- **Budget (DERIVATION, inputs ASSUMED, B1 T-C3).** WS-KILN: 3 species × 4 thicknesses × 5 schedules × 5 MC bins =
-  300 runs per pin; at 10 s per run, 3,000 s ≈ 50 min once per pin.
+- **Budget (DERIVATION, inputs ASSUMED, B1 T-C3).** WS-KILN: 3 species × 4 thicknesses × 5 schedules × 5 MC bins =
+  300 grid runs plus 30 held-out cell-centre runs per pin; at 10 s per run, 3,300 s ≈ 55 min once per pin.
-pub struct SurfaceHeader { pub study: StudyId, pub fsim_rev: String, pub worker_digest: Digest32,
-    pub toolchain: String, pub inputs: Vec<InputRecord>,  // downstream cards and schedules, with digests
-    pub axes: Vec<SurfaceAxis>, pub validity: ValidityBox, pub class: EvidenceClass } // ≤ Estimated
-pub struct SurfaceArtifact { pub header: SurfaceHeader, pub values: Vec<f64>, pub digest: Digest32 } // BLAKE3
+pub struct StudyId(pub String);                          // "WS-KILN" | "WS-CHAR" | "WS-STEM"
+pub struct InputRecord { pub kind: InputKind /* Card | Schedule | CardPin */, pub id: String, pub digest: Digest32 }
+pub struct SurfaceAxis { pub name: String, pub unit: UnitId, pub kind: AxisKind /* Continuous | Categorical */,
+    pub knots: Vec<f64> }                                 // strictly increasing; categorical knots are codes
+pub struct SurfaceHeader { pub study: StudyId, pub output: (String, UnitId), pub fsim_rev: String,
+    pub worker_digest: Digest32, pub toolchain: String, pub inputs: Vec<InputRecord>, pub axes: Vec<SurfaceAxis>,
+    pub validity: ValidityBox, pub class: EvidenceClass,  // ≤ Estimated
+    pub fit: SurfaceFit }
+pub struct SurfaceFit { pub held_out: u32, pub max_abs: f64, pub rms: f64 } // interpolated vs simulated
+pub struct SurfaceArtifact { pub header: SurfaceHeader, pub values: Vec<f64>, pub digest: Digest32 }
+// One artifact per (study, output). values: row-major over axes (last fastest), length Π knots, finite,
+// little-endian binary64. digest = BLAKE3(canonical JSON of header ‖ 0x00 ‖ value bytes).
+// Query: categorical axes match a knot exactly; continuous axes interpolate multilinearly between the bracketing
+// knots; any coordinate outside the box → 533 with each coordinate clamped as the nearest in-box point. The
+// returned Claim carries ± fit.max_abs as its half-width.
@@ §32.13 @@
-| GATE-WORKER-01 | two runs at the pin; FMT-SURF-1 round trip | identical surface digests; main reader golden-equal | M2 |
+| GATE-WORKER-01 | two runs at the pin; FMT-SURF-1 round trip; held-out fit | identical surface digests; main reader golden-equal; `fit` re-derives from the held-out runs; a planted off-box query returns 533 | M2 |
~~~

**Net: +1,152 bytes.**

---

## C6. One promotion path into `exchange/`: agents stage, the mirror role promotes (P5A §30.5, P5B §33.7)

**Analysis.** Three statements in Part V cannot all hold:
- **INV-SUB-1 (§30.5).** Crossings are written to `exchange/` "under a non-agent account (P5B INV-DATA-9), read-only
  to agents".
- **INV-DATA-9 (§33.5).** `exchange/` is written only by the `fforest-mirror` role.
- **§33.7.** `fforest corpus build` is a `prepare` verb that runs as the agent and "compiles … into
  `ValidationCorpusManifest` (FMT-CORPUS-1) and invokes oracle-lane or `fforest-geo` Landbase build".

Both outputs, FMT-CORPUS-1 and FMT-LB-1, are INV-SUB-1 crossings into main, and nothing says how they get there. The
worker's FMT-SURF-1 has the same gap: no one is named to run the worker or write its surface.

**Two possible readings, both bad.**
- Agents write `exchange/`: this breaks INV-DATA-9 and lets an agent plant a Landbase that main trusts.
- Agents cannot produce corpora: this breaks BD-107 and the M0 loop.

**The fix.** Separate producing from admitting.
- Any producer, agent or not, writes `staging/<format-id>/<blake3>/`.
- A non-agent `fforest exchange promote` re-derives the digest, runs the format's golden reader, checks that the
  producer's inputs are pinned, and only then copies the object into `exchange/`. It is scriptable and is not a human
  review step.
- Main still reads only `exchange/`, so the security property, that agents never write what main trusts, holds by
  construction. The codes already exist.

~~~diff
@@ §30.5 @@
-Files cross as FMT-CAS-1 objects under `exchange/<format-id>/<blake3>/`, written under a non-agent account (P5B
-INV-DATA-9), read-only to agents, digest re-derived on open (P2 FFOREST-REF-218); pipe bytes are recorded to CAS
-by the caller. Nothing else crosses (`xtask check-crossings`, GATE-SUB-01). Cost: four workspaces, three
-toolchains; when fsqlite and fastmcp release on 0.7.x, only the worker closure remains (B1 §4).
+Producers (`fforest corpus build`, the Landbase compiler, the worker) write `staging/<format-id>/<blake3>/` and may
+run as the agent. Only `fforest exchange promote <format-id> <digest>`, run by the `fforest-mirror` role (P5B
+INV-DATA-9), writes `exchange/`: it re-derives the digest (218), runs the format's golden reader (that format's
+code), checks every input is pinned (`MirrorReceipt`, CardPin or FF-SIM-00; else 518) and refuses an unlisted
+format (522). Main reads only `exchange/`, digest re-derived on open; pipe bytes are recorded to CAS by the caller.
+Nothing else crosses (`xtask check-crossings`, GATE-SUB-01). Cost: four workspaces, three toolchains; when fsqlite
+and fastmcp release on 0.7.x, only the worker closure remains (B1 §4).
@@ §30.10 verb table, after `fforest lift list` / `verify` @@
+| `fforest exchange promote` | M0, admin (`fforest-mirror`; `mcp.excluded`) | `<format-id> <digest>` | the promoted path, or the refusal that kept `exchange/` unchanged |
@@ §33.7 @@
-| `fforest corpus build` | M0 | `prepare` (agent) | `--tier mvc0|mvc1|mvc2`, `--out <manifest>` | Compiles pinned sources into `ValidationCorpusManifest` (`FMT-CORPUS-1`) and invokes oracle-lane or `fforest-geo` Landbase build. |
+| `fforest corpus build` | M0 | `prepare` (agent) | `--tier mvc0|mvc1|mvc2`, `--out <manifest>` | Compiles pinned sources into `ValidationCorpusManifest` (`FMT-CORPUS-1`) and the Landbase build, both written to `staging/`; main sees them after `fforest exchange promote` (§30.5). |
~~~

**Routes.**
- **P3A §13.** The Landbase compiler writes `staging/`. This is my own part, so I will apply it there if the lead
  accepts.
- **P4 §29.4.** Register the verb.

**Net: +548 bytes.**

---

## C7. Define the types used across sections (P5A §30.8, P5B §33.4)

**Analysis.** R2 §1 requires every type used across sections to be defined once. A plan-wide grep finds no
definition for any of these:
- **`Kernel`.** `run_replicates<K: Kernel>` uses `K::Input` and `K::Out`.
- **`ReplicateId` and `RuntimeRefusal`.**
- **`MirrorReceipt`.** It is used in §30.6 twice, §30.11 and §33.7, and named in FMT-DATASRC-1.
- **`NoticeEntry`, `LicenseTierKey` and `Cadence`.**

`MirrorReceipt` matters most. §30.6 says it holds "argv, headers, body digest", §30.6's zip row says member digests,
and GATE-INT-FSQL-02 says size. Those are three partial descriptions of one persisted record.

**What the definitions settle.**
- `RuntimeRefusal` makes INV-CX-2's "partial result with its reason (exit 4)" concrete: the completed replicates are
  listed.
- A kernel's own refusal propagates with its own code and exit, rather than being re-wrapped.

**A naming fix.** `LicenseTier` sits beside `LicenceSet`, and the plan's prose and the spine say "licence". An
implementer grepping `Licence` misses `LicenseTier`. Rename `LicenseTier` to `LicenceTier` and `LicenseTierKey` to
`LicenceTierKey`. The rename has 9 occurrences, all in P5B, and costs 0 bytes.

~~~diff
@@ §30.8 (first code block) @@
-// fforest-runtime (S1; DESIGN). The only crate that names asupersync.
+pub trait Kernel { type Input; type Out;                  // pure (INV-P5): reads only ctl and inp
+    fn run(&self, ctl: &KernelCtl<'_>, inp: &Self::Input) -> Result<Self::Out, Refusal>; } // fforest-core::refusal
+// fforest-runtime (S1; DESIGN). The only crate that names asupersync.
+pub struct ReplicateId(pub u32);                          // dense from 0; fixes the reduction order
+pub enum RuntimeRefusal { Budget { done: Vec<ReplicateId> } /* exit 4, partial */,
+    Cancelled { done: Vec<ReplicateId> } /* exit 4 */, Kernel { at: ReplicateId, refusal: Refusal } /* its own exit */ }
@@ §33.4 (after DataSourceRecord) @@
+pub struct MirrorReceipt {                 // FMT-DATASRC-1; written by `fforest data mirror` (mirror role)
+    pub source_id: String, pub tool: String /* FF-ORA row */, pub argv: Vec<String>, pub http_status: u16,
+    pub headers_sha256: [u8; 32], pub body_bytes: u64, pub content_sha256: [u8; 32], pub terms_sha256: [u8; 32],
+    pub members: Vec<(String, [u8; 32])> /* archive members */, pub retrieved: RecordTime }
+pub struct NoticeEntry { pub source_id: String, pub licence_id: String, pub text: String, pub change_note: Option<String> }
+pub enum LicenseTierKey { T1, T2, T3, T4 }    // LicenseTier without payload; Ord, so LicenceSet is a BTreeSet
+pub enum Cadence { Monthly, Bimonthly, Quarterly, Annual }
~~~

**Net: +1,234 bytes.**

---

## C8. The substrate probe in the plan, a provable GATE-SUB-02, revision-anchored citations (P5A §30.6, §30.8, §30.11)

**Analysis.** P-6 leans on `b1_substrate_probe.py`, a script outside the plan with no path given (R1 finding 13).
GATE-SUB-02 passes when "a record with a decision exists for the quarter", which an empty record satisfies. And
"quarter" and the decision rule are undefined.

**What the script actually does.** It is 87 lines. It reads asupersync versions from each sibling's `Cargo.lock`, and
for chosen FrankenSim crates it checks whether their closure reaches fs-qty, fs-exec or asupersync. It reads working
trees, which P-1's own principle forbids for anything that must be reproduced.

**This change:**
1. Ports the probe to `xtask substrate-probe`, reading at revisions with `git show` only, and extends it to the facts
   the drift record must re-derive.
2. States a decision rule.
3. Defines the quarter.
4. Makes the gate check outcomes.
5. Fixes how sibling citations resolve.

**The evidence for item 5 (sibling table above).**
- ADR-SUB-02's changelog lines and P-3's example are HEAD lines.
- Mining's `Cargo.toml` lines are right only at `1ea859e7`.
- `fnx-runtime/Cargo.toml:19` reads `<0.7` at the pin but `<0.8` at HEAD.

Writing `@rev` into every citation would cost about 15 bytes × ~80 citations. Instead, one sentence says unqualified
anchors resolve at the repository's stack-lock pin, and only the two HEAD-relative citations are fixed. The probe
then re-resolves every anchor, so drift is caught mechanically.

~~~diff
@@ §30.6 @@
-- **P-3.** `asupersync =0.7.0`, defaults off, every feature named; nightly-only `nightly-outcome-try` (a default,
-  `Cargo.toml:143`) stays off. A re-pin records the CHANGELOG breaking list (e.g. `CHANGELOG.md:774–783`).
+- **P-3.** `asupersync =0.7.0`, defaults off, every feature named; nightly-only `nightly-outcome-try` (a default,
+  `Cargo.toml:143`) stays off. A re-pin records the CHANGELOG breaking list (e.g. `CHANGELOG.md:641–650`).
-- **P-6.** A quarterly drift record (GATE-SUB-02) re-runs the substrate probe (`b1_substrate_probe.py`), lists
-  sibling moves since the last record, re-derives the CardPin blob ids (§32.5) and decides re-pin or no-op.
-  Records are append-only.
+- **P-6.** A quarterly drift record (GATE-SUB-02) runs `xtask substrate-probe` (a port of B1's probe, lineage
+  only). It reads siblings with `git show`/`git rev-parse` only, never a working tree or cargo, and per stack-lock
+  row compares the pin with the newest tag and HEAD: asupersync versions in `Cargo.lock`, `rust-toolchain.toml`,
+  `LICENSE` sha256; for FF-SIM-00 also whether each lifted crate and worker carrier reaches fs-qty, fs-exec or
+  asupersync, every `lifts.toml` origin blob id and every CardPin blob id (§32.5). Each difference is a
+  `SiblingMove`. Rule: re-pin when a tag fixes something an open ask or advisory needs, or the pin is unreachable;
+  otherwise no-op; either way with a reason. Records are append-only. An unqualified sibling anchor in this plan
+  resolves at that repository's stack-lock pin; any other revision is named (`HEAD@9433883bb:…`), and the probe
+  re-resolves every anchor.
@@ §30.8 (xtask block) @@
-pub struct DriftRecord { pub at: String, pub probe: Digest32, pub moves: Vec<SiblingMove>, pub decision: String }
+pub struct DriftRecord { pub quarter: u16, pub at: String, pub probe: Digest32 /* BLAKE3 of the probe's canonical
+    JSON */, pub moves: Vec<SiblingMove>, pub decision: DriftDecision }
+pub struct SiblingMove { pub row: String, pub from_rev: String, pub to_rev: String, pub kind: MoveKind, pub anchor: String }
+pub enum MoveKind { NewTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlobChanged, CardBlobChanged,
+    PinUnreachable }
+pub enum DriftDecision { NoOp { reason: String }, RePin { rows: Vec<String>, reason: String } }
@@ §30.11 @@
-| GATE-SUB-02 | quarterly drift record | a record with a decision exists for the quarter | quarterly from M0 |
+| GATE-SUB-02 | quarterly drift record | for quarter k = months [3(k−1), 3k) after M0 start: one record dated inside it; its `probe` digest re-derives from the same revisions; every `SiblingMove` has a decision with a reason; a `RePin` cites GATE-SUB-01, -LIFT-01 and -CARD-01a records at the new pin | quarterly from M0 |
~~~

**The ADR-SUB-02 citation.** It is fixed to `CHANGELOG.md:121–138` inside C2's rewrite. Under the new P-6 sentence
that is an asupersync v0.7.0 line.

**Route to lead and P7.** BD-027's `done_when` should name a planted move: a fixture repository with a new tag must
produce a `NewTag` `SiblingMove` and a decision.

**Net: +1,319 bytes.**

---

## C9. Inline GATE-FA-01's thirteen bridge cases (P5A §34.3)

**Analysis.** GATE-FA-01's check reads "mining's FA-ACC-01…13 pattern (R4 §9) and §25.7's content cases". The thirteen
cases exist only in mining's plan (`COMPREHENSIVE_PLAN…:4386–4398`), so a fresh agent cannot run the gate from this
plan. That is the R2 §1 case exactly: a citation standing in for content.

**The port.** I ported the cases rather than copying them:
- Mining's "metal leg" becomes forestry's unit leg (UA-FA-1).
- The `fad` case is conditional, because OPEN-FA-1's default is CLI only.
- The 1,000-LabRuntime-seed kill becomes 1,000 seeded kill points of the `fa` subprocess, the only thing forestry
  controls across a process boundary.
- Exits are after §25.4's translation.

The FA codes cited (FA-REF-001, -010 and -018) exist at the pin (`git grep b91345bc`). Mining's 128-row Workpaper cap
is not in FA's `limits.rs`, so the case reads the cap at the pin rather than inventing a number.

~~~diff
@@ §34.3 @@
-| GATE-FA-01 | one record at the FA pin: mining's FA-ACC-01…13 pattern (R4 §9) and §25.7's content cases; GATE-FA-03 runs at the same pin | digests equal FF-FA-00; every content case passes; a lost acknowledgement leaves one `Unknown` slot, reconciled with 0 duplicates (506); a unit leg is refused | M4; each re-pin |
+| GATE-FA-01 | one record at the FA pin: bridge cases (1)–(13) below and §25.7's content cases; GATE-FA-03 runs at the same pin | digests equal FF-FA-00; every case passes | M4; each re-pin |
+
+Bridge cases (ported from mining's FA-ACC-01…13, lineage only; exits after §25.4's translation): (1) every verb
+used returns FA's envelope and an exit in its table, never 1; (2) the same intent twice → `already_recorded`, same
+entry refs; (3) same slot key, different members → exit 6, nothing posted; (4) a Workpaper at FA's row cap, at cap
++ 1, and with a non-folding summary → accept, refuse, refuse (cap read at the pin); (5) generated-only evidence
+under the Agent profile on trunk → refused; (6) an Original into a Closed period → FA-REF-010, exit 7; an approved
+Adjusting entry → accepted; (7) `fa replay` of the trial balance for forestry-posted months → byte-identical; (8)
+`fa bundle produce` then `fa-verify` → exit 0, after a one-byte tamper → exit 8; (9) release build, book seeded
+to 10⁵ entries, 300 summaries → p99 ≤ 2 s per post (TARGET); (10) a unit leg → FA-REF-001 until UA-FA-1; (11)
+only if OPEN-FA-1 admits `fad`: a second `fad` on one book → FA-REF-018, exit 6, the bridge degrades to the
+outbox; (12) `fa` killed between dry-run and commit at 1,000 seeded points → no duplicate; the slot is `Unknown`
+and reconciles by key (506); (13) a batch of external-subledger summaries → accepted, or per-entry posting recorded.
~~~

**Net: +1,151 bytes.**

---

## C10. One vintage rule; the MDE convention; housing starts and the AD/CVD lane defined (P5B §33.4, §33.9)

**Analysis.**
- **A contradiction about vintage.**
  - ADR-DATA-04 says every lane resolves on a hashed first-publication snapshot.
  - `OutcomeVintageRule::FinalRevisionAtHorizon` gives "BLS PPI +4 mo" as its example.
  - §33.9 lists "+4 mo rev [U]".
  - BD-429 hard-codes "+4 mo" (R1 finding 12).

  The fix: every M0–M4 lane resolves on first publication. A revision is logged as a separate event, which is 270's
  existing meaning. `FinalRevisionAtHorizon` is legal only on a `resolvers.toml` row that cites the publisher's
  revision policy. WPU0811 has no such row today, because the policy is [U].
- **The MDE convention.** §33.9's MDEs are never stated as one- or two-sided. My recomputation:
  - Every value matches one-sided α = 0.05 at power 0.8, i.e. δ = 2.486/√n: 290 → 0.146, 23 → 0.518, 55 → 0.335.
  - The exception is LDAF's lower bound: 35 → 0.42 one-sided or 0.47 two-sided, never the stated 0.45.

  I state the convention once and fix LDAF to 0.42–0.93. The upper bound uses n_eff = 7.14, the ρ = 0.8 value that
  P2 §10.5 uses (`P2.md:636`, "7.1"), and 2.486/√7.14 = 0.93. P2's own "0.45" is correct for its n_eff = 30.
- **Duplicated facts.** The LDAF suppression facts are a fourth copy, so the row cites E.4.
- **BD-429's other gaps.**
  - Housing starts has no series id. I give FRED `HOUST`, marked [U] until mirrored.
  - Neither lane has a horizon.
  - The Federal Register AD/CVD and §232 notices are listed in §33.1 as resolvers, but no row says what they score.

  The defaults: one and three releases ahead for the monthly lanes. Each final AD/CVD or §232 action resolves one
  registered interval forecast of the rate. That is n ≤ 2 in 24 months, so it is descriptive and never a gate.

~~~diff
@@ §33.4 @@
-    FinalRevisionAtHorizon { lag_days: u32 }, // Pre-committed lag (e.g., BLS PPI +4 mo, LDAF next-quarter)
+    FinalRevisionAtHorizon { lag_days: u32 }, // only on a resolvers.toml row citing the publisher's revision policy
@@ §33.9 @@
-product). Every lane resolves against a hashed first-publication snapshot with later revisions logged as separate
-events (`C056`, `C100`).
+product). Every lane resolves against a hashed first-publication snapshot with later revisions logged as separate
+events (`C056`, `C100`). MDEs below are one-sided, α = 0.05, power 0.8: δ = 2.486/√n_eff.
-| **LA `LDAF` quarterly stumpage** (`C056`, `C058–C059`, `C100`) | Quarterly; `58–150 d` lag; verified **`6/15 (40%)` & `8/15 (53%)`** pine suppression Q1/Q2-2026 & **`-28%`** Q1 revision (`$62.48 -> $44.96/MBF`) | `6–7` quarters (`2–3` by M12) | `n_eff ≈ 7–35` (`ρ ∈ [0.8, 0]`) → MDE `δ ≈ 0.45–0.93` fixed-n | **`VAL` / plausibility monitor only** with `Redacted` cells, native Doyle/cord basis, and `FirstPublicationHashed`. |
+| **LA `LDAF` quarterly stumpage** (`C056`, `C058–C059`, `C100`) | Quarterly; `58–150 d` lag; suppression and revision as E.4 | `6–7` quarters (`2–3` by M12) | `n_eff ≈ 7–35` (`ρ ∈ [0.8, 0]`) → MDE `δ ≈ 0.42–0.93` fixed-n | **`VAL` / plausibility monitor only** with `Redacted` cells, native Doyle/cord basis, and `FirstPublicationHashed`. |
-| **BLS PPI `WPU0811` & Census starts** (`P02`, `E275`) | Monthly; `~2–3 wk` lag, `+4 mo` rev `[U]` | `23` months | `n = 23` → MDE `δ ≈ 0.52` fixed-n | Exogenous macro driver (`DRV`) and calibration monitor. |
+| **BLS PPI `WPU0811` & Census starts (FRED `HOUST` [U])** (`P02`, `E275`) | Monthly; `~2–3 wk` lag [U]; first publication; BLS's later revision [U] logged (270), never re-scored | `23` months | `n = 23` → MDE `δ ≈ 0.52` fixed-n; horizons 1 and 3 releases | Exogenous macro driver (`DRV`) and calibration monitor. |
+| **Federal Register AD/CVD & §232** (`E268`, `E290–E292`) | Per final action | `≤ 2` actions | each final action resolves one registered interval forecast of the rate | Descriptive only; never a gate. |
~~~

**With DEDUP_AUDIT_R1 D-02, which binds.** D-02 cuts §33.9's table down to a supply note and makes P2 §10.4–10.5
the home of cadence, counts, n_eff, MDE and roles. So when D-02 is applied, the §33.9 hunks above map as follows:
- **Stays in P5B.** The supply note gains one sentence: "WPU0811 and Census starts (FRED `HOUST` [U]) resolve on
  first publication; BLS's later revision [U] is logged (270), never re-scored." The §33.4 hunk applies unchanged.
- **Moves to P2 §10.4–10.5.**
  - The one-sided MDE convention.
  - LDAF 0.42–0.93. P5B.md:423 already carries this.
  - The 1- and 3-release horizons.
  - The AD/CVD and §232 row: descriptive only, never a gate.

**Routes.**
- **P2 §10.4.** WPU0811 resolves on first publication, plus the items D-02 moves there.
- **Lead and P7.** BD-429's `done_when` drops "+4 mo" and names the horizons.

**Net: +306 bytes** against the extract. After D-02, P5B's share is the §33.4 hunk plus about 150 bytes of supply
note, an estimate.

---

## C11. Quarantine: a conservation identity, a PII scan, `--perturb-check`, an owner-set EDGAR identity (P5B §33.4–§33.7)

**Analysis.**
- **The counts are unchecked.** `QuarantineReport` carries five row counts, but nothing ties them together, so a
  parser that never increments `rows_dropped` passes 261 trivially. A conservation identity makes the zero-drop rule
  checkable:
  `rows_read = rows_emitted + rows_redacted + rows_not_observable + rows_dropped`.
- **No PII detection algorithm.** `pii_tokens_detected` "> 0 after strip ⇒ 265" defines none, and a fresh agent
  would have to choose one.

  The proposed scan: build an in-memory dictionary of the raw tokens in the dialect's declared owner and address
  columns, blank those columns, then scan every emitted text field for dictionary tokens. It is exact, needs no NLP,
  and C1 reuses it for real-entity names. The dictionary is never persisted, so the scan itself leaks nothing.
- **`--perturb-check` is undefined.** It is called a "live-dependency perturbation control" and nothing more.
- **The EDGAR identity.** SEC EDGAR expects a declared User-Agent naming a contact. In this repository the contact
  must be an owner-set value, never an agent's or a default, so a public mirror job never sends a private address
  that no one chose. Mark the SEC policy [U] until it is fetched to E.7.

~~~diff
@@ §33.4 @@
-    pub rows_dropped: u64,                 // MUST equal 0 or quarantine fails (FFOREST-REF-261)
+    pub rows_dropped: u64,                 // MUST equal 0 or quarantine fails (FFOREST-REF-261); rows_read =
+                                           // emitted + redacted + not_observable + dropped, else 261
@@ §33.5 @@
-  mailing addresses are stripped in `ImportQuarantineRegion` before staging (`E253`, `E278`, `E282`, `E293`).
+  mailing addresses are stripped in `ImportQuarantineRegion` before staging (`E253`, `E278`, `E282`, `E293`).
+  Residual scan: the dialect names the owner and address columns; quarantine holds their raw tokens (≥ 3
+  characters, case-folded) in memory only, blanks the columns, then counts dictionary tokens in every emitted text
+  field as `pii_tokens_detected` (> 0 → 265).
@@ §33.7 @@
-| `fforest data mirror` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--verify-only` | Fetches pinned public endpoints (EDGAR `<= 10 req/s` + User-Agent, `E265`), writes CAS blobs, snapshots `terms_sha256`, emits `MirrorReceipt`. |
+| `fforest data mirror` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--verify-only` | Fetches pinned public endpoints (EDGAR `<= 10 req/s`, `E265`, User-Agent contact from owner-set `registries/mirror_identity.toml`, never an agent's or a default [U: SEC policy text to E.7]), writes CAS blobs, snapshots `terms_sha256`, emits `MirrorReceipt`. |
-| `fforest data verify` | M0 | `read` (agent) | `--corpus <id>`, `--perturb-check` | Verifies every `content_sha256`, `terms_sha256`, and live-dependency perturbation control (`FFOREST-REF-267` / `P2 218`). |
+| `fforest data verify` | M0 | `read` (agent) | `--corpus <id>`, `--perturb-check` | Verifies every `content_sha256` and `terms_sha256`; `--perturb-check` flips one byte of a scratch copy (expects `P2 218`) and hides one member (expects `FFOREST-REF-267`). |
~~~

**With DEDUP_AUDIT_R1 D-20.** D-20 condenses §33.5's INV-DATA prose to one line each. The residual-scan sentence
is an algorithm, not a restatement, so it attaches to D-20's one-line INV-DATA-2. D-20's INV-DATA-1 text still says
`ConfidentialityAxis`, which C12 retires; it should read `Label` (P4 §28.11).

**Net: +550 bytes.**

---

## C12. One concept, one home (P5A, P5B; routes to P4)

**Analysis.** I found these duplicates (R2 §3) myself, because `DEDUP_AUDIT_R1.md` is absent:

| Concept | Homes now | Owner keeps | Others cite |
|---|---|---|---|
| Signature crate for `HumanRoot` | P5A OPEN-SUB-ED25519 and P4 OPEN-AUTH-1: same question, same M2 deadline, same "no `Real` releases" default | P4 OPEN-AUTH-1 (§28 owns `HumanRoot`; F.1 already cites it) | §30.6 keeps the verified fact that ed25519-dalek 2.2.0 is in main via non-optional nkeys 0.4.5 |
| Confidentiality `Label` | P4 §28.11 code block, F.3 code block, and §33.4 `ConfidentialityAxis`, which claims to be "the statutory and ocap components" of Label yet adds `PublicUnrestricted` (= tier Public) and `PrivateWalled` (= tenants, walls and ndas) | P4 §28.11 (implemented in `fforest-authz`) | F.3 cites it; `DataSourceRecord.confidentiality` becomes `Label`; `ConfidentialityAxis` retires |
| Read rule, leak test, commercial walls, sealer | F.3's paragraph and its MNPI and sealed-truth rows restate P4 §28.11 (`P4.md:1049`, guard table `:1059–1063`), GATE-LEAK-01 (`:1189–1191`), GATE-SEAL-01 and codes 301–303, 319, 320, 601, 618 | P4 | F.3 keeps the four data-lane domains (FIA/TPO, parcel PII, OCAP, real-entity) and one line citing P4 |
| FrankenSim graduation conditions | §32.9 prose, the GATE-FSIM-01 row and UA-FSIM-12 | GATE-FSIM-01 | §32.9 and UA-FSIM-12 cite it |
| The data lane's six envelope fields | §33.7 and P4 §29 (P4.md:1346); P2 §11 already cites §33.7 | §33.7 | route P4 to cite §33.7 |

~~~diff
@@ §30.6 @@
-registries only (§29; E040); one signature crate for `HumanRoot` (OPEN-SUB-ED25519). **ingest:** fsqlite's closure;
+registries only (§29; E040); one signature crate for `HumanRoot` (P4 OPEN-AUTH-1; ed25519-dalek 2.2.0 is already in
+main via asupersync's non-optional nkeys 0.4.5). **ingest:** fsqlite's closure;
@@ §30.12 @@
-| OPEN-SUB-ED25519 | Which pure-Rust signature crate carries `HumanRoot` (OPEN-B7-1); ed25519-dalek 2.2.0 is already in main via nkeys | lead + §28 owner | M2 | no `Real` releases |
@@ §32.9 @@
-GATE-FSIM-01 opens direct consumption only when FrankenSim resolves main's asupersync version (`cargo metadata` on
-both), uses the suite or stable toolchain, versions its sibling dependencies, and has Component v1 (v0 today).
-Then an optional `fforest-simbridge` may join main behind feature groups in robotics' airlock shape (P00-OBS-3),
-no persisted type naming a FrankenSim type (P-4); earliest review M4.
+After GATE-FSIM-01 (§32.13) an optional `fforest-simbridge` may join main behind feature groups in robotics' airlock
+shape (P00-OBS-3), no persisted type naming a FrankenSim type (P-4); earliest review M4.
@@ §33.1 @@
-`LicenceSet`, `ConfidentialityAxis`, `OutcomeVintageRule`, `ValidationCorpusManifest`) live in the S0 module
+`LicenceSet`, `OutcomeVintageRule`, `ValidationCorpusManifest`; confidentiality is P4 §28.11's `Label`) live in the S0 module
@@ §33.4 @@
-#[derive(Clone, Debug, PartialEq, Eq)]
-pub enum ConfidentialityAxis {             // the `statutory` and `ocap` components of Appendix F.3's Label
-    PublicUnrestricted,
-    FiaTpoProtected,                       // 7 U.S.C. § 2276 / 16 U.S.C. § 1642(e) [U] (E293–E294)
-    ParcelPiiStripped,                     // Strip owner names/addresses pre-staging (E282)
-    IndigenousOcap { nation: NationId, agreement: Option<AgreementToken>, possession: PossessionMode },
-    RealEntityAnalog { analog_alias: String }, // Never brand synthetic outputs as real company/Nation (E284)
-    PrivateWalled { tenant_id: String, wall_id: String, nda_deal: Option<String> }, // MVC-2 / §28.11
-}
-
-    pub confidentiality: Vec<ConfidentialityAxis>,
+    pub confidentiality: Label,            // P4 §28.11: statutory (FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog), ocap, walls
@@ §33.5 @@
-  card, or export inherits the join of all input `LicenseTier`s and `ConfidentialityAxis` labels; `T4Banned` is
+  card, or export inherits the join of all input `LicenseTier`s and `Label`s (P4 §28.11); `T4Banned` is
@@ F.3 @@
-Information classification, use restrictions, and release authorization are **three separate axes** (`ADJ X5 #5`,
-`§28.11`). Confidentiality forms a monotone join-semilattice (`INV-DATA-1`, mining `INV-007` analogue) extending
-mining §31.1, §23, and §28.11:
-
-```text
-Label = (
-  tier         ∈ { Public < Internal < Venture < Mnpi },
-  tenants      ⊆ TenantId,
-  funds        ⊆ FundId,
-  walls        ⊆ WallId,                              // MNPI ethical walls
-  ndas         ⊆ (DealId, Purpose, RetentionDeadline),
-  licences     ⊆ LicenseTier,                         // LicenceSet union; T4 refused
-  ocap         ⊆ (NationId, AgreementToken?, PossessionMode),
-  basket_sides ⊆ (BasketId, Buy | Sell),              // Cross-tenant antitrust wall
-  statutory    ⊆ { FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog }
-)
-```
-
-Join is componentwise; a read is permitted iff `label <= session_clearance`, and every read emits an append-only
-`AccessEvent` forming an insider-list-ready log (`G-MNPI`, `§28.11`). Per `ADJ X5 #5`, **cached query results,
-index entries, and refusal metadata** are strictly subject to the same wall check and covered by `GATE-LEAK-01` (zero
-global index over embargoed data; differential leak test asserts byte-identical public outputs with and without
-embargoed rows in the store).
+Information classification, use restrictions and release authorization are three separate axes (`ADJ X5 #5`). The
+confidentiality `Label`, its componentwise join, the read rule (label ≤ clearance; every read an `AccessEvent`) and
+the leak test over caches and refusal metadata are P4's (§28.11, `GATE-LEAK-01`; `fforest-authz`). So are the
+commercial walls (`G-MNPI`, `G-PUBAUTH`, `G-BASKET`, `G-COI-*`; 301–303, 319, 320) and the sealer (`GATE-SEAL-01`;
+601, 618). `MVC-2` private metrology lives only in a walled tenant overlay, never in the public repository. The rows
+below are the data lane's own domains.
@@ F.3 table: the last two rows (P4's walls and sealer, now cited above) @@
-| **Commercial MNPI, Multi-Tenant Antitrust & NDA Data Rooms (`MVC-2`)** | Securities law, TIMO fiduciary duties, antitrust (`§28.11`, `OPEN-AUTH-6`, mining §31.1). | `G-MNPI` (session wall + `AccessEvent`), `G-PUBAUTH` (sessions holding private clearance within look-back barred from authoring public-lane forecasts), `G-BASKET` (no session holds buy & sell mandates in one wood basket across tenants; cross-tenant aggregates require `k`-threshold + lag, `OPEN-AUTH-6`), `G-COI-ALLOC` / `G-COI-RPT`. | `FFOREST-REF-301..303` walls, `319` use restriction, `320` public-lane authorship (`G-PUBAUTH`) (exit 7); NDA deal data tombstoned at retention deadline/deal termination (`§28.11`); `MVC-2` private metrology lives strictly in a walled tenant overlay, never in the public repository. |
-| **Sealed-Truth Gym Worlds & Scorer Secrets** | Anti-gaming integrity (`INV-P1`, `C015`). | Separate OS user `fforest-sealer`; zero readable truth/seed/held-out selection paths under the agent account. | Enforced by `GATE-SEAL-01`, `P4 FFOREST-REF-601` (truth access outside sealer) and `618` (separation absent) (exit 7); Sim/Shadow/Replay receipts never satisfy Real release guards (`INV-P3`). |
@@ §34.4 @@
-| UA-FSIM-12 | frankensim | reconvergence: the suite's asupersync version, suite toolchain, versioned sibling deps, Component v1 | `Cargo.toml:201`; toolchain; `fs-ports/CONTRACT.md:102` | worker closure and lifts | M4 |
+| UA-FSIM-12 | frankensim | reconvergence: GATE-FSIM-01's four conditions | `Cargo.toml:201`; toolchain; `fs-ports/CONTRACT.md:102` | worker closure and lifts | M4 |
~~~

**`RealEntityAnalog`'s alias.** The alias moves to the artifact that carries it (`AnalogMillUniverse` in C1, and the
world spec), where it belongs. Real-entity attribution is a property of an output, not of a source.

**Register.** Add the tombstone `OPEN-SUB-ED25519 | Retired: → P4 OPEN-AUTH-1 | §30.12`.

**Routes.**
- **P4 §28.11.** `P4.md:1041` drops "is Appendix F.3's lattice", which would otherwise make F.3 and §28.11 cite
  each other as home. `P4.md:1191` cites Appendix F.4 alone.
- **P4 §29.** The six envelope fields cite §33.7.
- **The MVC-2 row of §33.8.** "`PrivateWalled`" becomes "`Label` walls and tenants (§28.11)". P5B makes this one-word
  edit when applying C12; it is not diffed here.

**Net: −2,864 bytes.**

---

## C13. Size: drop history and repeated facts; remove backticks around IDs (P5B §33, E, F)

**Analysis.** R2 §4 requires round 2 to end below the 1.15 MB cap: replace text, and remove duplication, review
history and restated tables. §33 with Appendices E and F is 120 KB, 65% of Part V. It carries four kinds of removable
weight:

1. **Review history.**
   - E.1's "Mandatory corrections superseding R6" (5 items, ~1.9 KB) records how a digest was corrected. Every
     corrected fact already sits in its E row: LANDFIRE and the 2026-01-28 retirement in E.2; TTPT and LDAF in E.4;
     FVS in E.6; the lags in §33.9.
   - §33.1's "Two digest vintages are superseded" bullet is the same history again.
2. **A closed OPEN row.** OPEN-DATA-2 is "Closed as FACT". It becomes a register tombstone, the convention P2 and P4
   use: "Retired: …".
3. **Repeated facts.**
   - The FIA staffing loss (E269) appears six times. §33.1 keeps it; ADR-DATA-04 (C2) and the §33.8 list cite it.
   - The LDAF numbers appear five times. E.4 keeps them; C2 and C10 already cite E.4.
4. **Restated tables in Appendix F.**
   - **F.1's intro and five Franken-suite rows** restate §30.6's stack-lock rows (pin, closure, confinement) and
     §30.7's rider facts and default. §30.7 already has the byte-identical `LICENSE`, fsci's `"MIT"`, fsqlite's
     "NOT permissive MIT" and OPEN-SUB-RIDER's default. A one-sentence pointer replaces them; the non-suite rows stay.
     This also retires F.1's "≈ 40 transitive crates", which contradicts §30.1's 39 direct and ≈ 150 transitive.
     One deleted line, extract 1501, is written `-@L1501` rather than quoted, because it quotes a personal name
     from the copyright line. The integrator finds it as the line that begins "byte-identical across the suite;".
   - **F.2's dataset lists** restate Appendix E's Licence/Tier column. A script check found every named T1–T3
     dataset in an E.2–E.6 row with the same tier, except two T2 sources with no E row: Québec's *carte
     écoforestière* and H.J. Andrews LTER. The new T2 cell names both and flags that each needs an E row. The rule
     columns and the T4 ban list stay, because the ban list is the only record of banned sources.
   - **GATE-DATA-01** lists five planted negatives, but F.4 lists fourteen for the same gate (OSM, GEE, a GPL
     crate, a raw CAR PDF, a real-company label, a TreeMap pixel tagged `Measured`, and others). DEDUP_AUDIT_R1 D-08
     retires F.4 into its owning gates, so this hunk moves F.4's complete GATE-DATA-01 list into the gate. Without it,
     D-08 would silently drop nine negatives. The MNPI row goes to P4 GATE-LEAK-01 and the rider row to P5A
     GATE-SUB-01, as D-08 says.
5. **Backticks around identifiers.** §33, E and F hold 2,770 backtick pairs, against 624 in all of §30–§32 (which is
   half as long). Most of those that wrap plain anchors (E###, C###, ADJ X4 #n, R6 §n, FFOREST-REF-nnn, FMT-…,
   MVC-n, T1–T4, status codes) are not code, and the rest of the plan writes them plain. Removing them is
   mechanical. The saving is measured on the text after this report's diffs apply, so backticks in lines that C1–C18
   delete are not counted twice.

~~~diff
@@ §33.1 @@
-- **Two digest vintages are superseded by primary fetches.** LANDFIRE's latest full CONUS suite is **LF 2025 CONUS
-  Final Update (2026-10-27)**, superseding `R6`'s LF 2024 freeze list (`E287` vs `E258`); TTPT's newest issue at
-  evidence cutoff is **Jul–Aug 2026** describing volume-weighted East Texas stumpage only, without confirmed delivered
-  prices (`E289` vs `E263`; delivered status `[U]`).
@@ §33.8 @@
-1. **FIADB state SQLites** for `TX, LA, AL, MS, GA, OR, WA` + `POP_EVAL` CSVs (mitigating 2026 USFS station closures
-   exposing ~1/3 of FIA staff, `E269`, and retroactive `MODIFIED_DATE` edits, `C055–C056`).
+1. **FIADB state SQLites** for `TX, LA, AL, MS, GA, OR, WA` + `POP_EVAL` CSVs (§33.1; `C055–C056`).
-5. **LANDFIRE LF 2025 CONUS Final Update** (`2026-10-27`, superseding `R6` LF 2024, `E287`) and **LCMS v2025-11**
+5. **LANDFIRE LF 2025 CONUS Final Update** (`2026-10-27`, `E287`) and **LCMS v2025-11**
@@ §33.11 @@
-| `OPEN-DATA-2` | **Closed as `FACT` (`C009`):** `USDAForestService/ForestVegetationSimulator` `license.txt:3–7` is US public domain (`5315d09e`), third-party carve-out `:14–20`, tagged releases (`2027.1.1`, `FS2026.3`) verified. Linux build receipt and `volume/NVEL` + third-party audit are `P3A OPEN-GROW-13`. | — | — | `C009`, `license.txt` SHA-256 `ccc0c1df…` | — |
@@ E.1 @@
-### E.1 Catalog conventions, status codes, and digest corrections
+### E.1 Catalog conventions and status codes
-**Mandatory corrections superseding `R6` (`MOR_CASE:547–552`, `C009`, `C052–C060`, `C100`):**
-1. **LANDFIRE (`E287` vs `E258`):** Latest vintage is **LF 2025 CONUS Final Update (`2026-10-27`)**, not LF 2024;
-   historical disturbance products retired `2026-01-28`.
-2. **East TX TTPT (`E289`, `C056`, `C058` vs `E263`):** Latest issue at cutoff is **`2026 Jul–Aug`** (`datePublished
-   2026-10-20`, verified lag `46–72 d`, median `50 d`, `5` products); footnote 4 states prior periods are revised and
-   issues are re-posted (`FirstPublicationHashed` mandatory); delivered-price coverage remains `[U]`.
-3. **LA LDAF (`C100`, `X4 §3.2` vs `E263`):** Q1/Q2-2026 quarterly PDFs verified at source with `6/15 (40%)` and
-   `8/15 (53%)` pine cell suppression, `-28%` Q1 pine sawtimber revision (`$62.48 -> $44.96/MBF`, chip-n-saw `-31%`),
-   and `$/MBF Doyle` / `$/standard cord` units; demoted from co-anchor to `VAL` stream.
-4. **FVS (`C009` vs `E286`):** GitHub `license.txt` declares US public domain (`:3–7`) with a third-party carve-out
-   (`:14–20`, `5315d09e`) and tagged releases (`2027.1.1`, `FS2026.3`); `volume/NVEL` + third-party audit and Linux
-   build live in `P3A OPEN-GROW-13`.
-5. **Resolution lags (`C052–C054`, `C060`):** FIA `INVYR ≠ calendar year` so the strict 24-mo rule IS feasible in most
-   Southern states (GA `374–1,660` forested plots/yr; `5/10` other Southern states median lag `≤ 9 mo`); GA's `5 -> 10
-   yr` window reflects `53` delayed locations so effective `k ≈ 5`; `NBAC` publishes in `4–6 mo` (`2025` posted
-   `2026-05-22`); `MTBS` whole fire years require `~21–33 mo`.
@@ §33.10 @@
-| `GATE-DATA-01` | Gate (Compliance) | `0` `T4Banned` ingests; `0` unattributed `T2` exports; `0` `PLT_CN`-to-pixel joins or parcel PII tokens; `100%` pass on planted negative controls (seeded TMS row, seeded PII token, unflown IDS coerced to `0`, missing `FMT-NOTICE-1`, `1`-byte file flip triggering `P2 FFOREST-REF-218`). Deterministic (`0%` false pass). | Blocks `M0` exit until `100%` clean. | M0 (every PR) |
+| `GATE-DATA-01` | Gate (Compliance) | `0` `T4Banned` ingests; `0` unattributed `T2` exports; `0` `PLT_CN`-to-pixel joins or parcel PII tokens; `100%` pass on planted negative controls: a seeded MS State TMS row, an OSM ODbL road and a GEE export URL (251); a `CC BY 4.0` or `OGL-BC` export without `FMT-NOTICE-1` (253); a GPL crate or a raw CAR PDF in an export (264); a `PLT_CN`-to-3DEP join (252), a parcel owner-name token (265) and a real company or Nation label (266); an unflown IDS cell set to `0` (254) and a TreeMap pixel tagged `Measured` (256); a deleted mirror file (267), a `1`-byte flip (`P2 FFOREST-REF-218`) and `synthetic: true` in a real gate (259). Deterministic (`0%` false pass). | Blocks `M0` exit until `100%` clean. | M0 (every PR) |
@@ F.1: the intro paragraph (extract 1499–1504) and the five suite rows (1508–1512) @@
-Primary inspection of sibling repository `Cargo.toml` and `LICENSE` headers (`2026-11-27`, `C094`) establishes that
-consumed Franken-suite repositories carry the `MIT License (with OpenAI/Anthropic Rider)` (`asupersync/LICENSE:12–62`,
-@L1501
-`OPEN-SUB-RIDER` (`D-14`, `P5A §30.7`): **default = ship under the suite's licence with `LICENSE:12–62` unmodified;
-distribution only to targets on the owner-signed `registries/distribution_targets.toml` allowlist (empty until the
-owner decides); `fforest doctor` reports status and never blocks `M0` exit.**
+Franken-suite components take their licence facts from §30.7 (the rider in a byte-identical `LICENSE`; fsci's and
+fsqlite's metadata; the default under `OPEN-SUB-RIDER`, `D-14`) and their pin, closure and confinement from §30.6's
+stack-lock rows. The rows below are the components outside the suite.
-| `asupersync` (`FF-AS-00`), `franken-{kernel,evidence,decision}` (`FF-FK-00`) | `=0.7.0` (`slim-runtime-profile`) | `LicenseRef-MIT-OpenAI-Anthropic-Rider` (`asupersync/Cargo.toml:26`, `LICENSE:12–62`, `C094`) | `asupersync` in `fforest-runtime` only (`≈ 40` transitive crates recorded, `C091`); `franken-{kernel,evidence,decision}` are Pattern-only for design (present transitively via `asupersync`, never named by forestry crates, `P5A ADR-SUB-08`). | `D-14`, `C091`, `OPEN-SUB-RIDER` |
-| `frankensqlite` (`fsqlite`) | `=0.5.1` | `license-file = "LICENSE"` (`frankensqlite/Cargo.toml:36–41`, non-SPDX rider, `C094`) | Confined to `ingest/` closure via `fsqlite::blocking` until `GATE-INT-FSQL-01`. | `C004`, `OPEN-SUB-RIDER` |
-| `frankenscipy` (`fsci-*`) | `=0.5.1` | Root `LICENSE:12–62` carries rider (published `Cargo.toml:29` / `fsci-opt` says `"MIT"`, `C094`) | Record licence evidence from `LICENSE` text, never SPDX alone (`G-RIDER`); report metadata mismatch (`UA-FSCI-3`). | `C094`, `UA-FSCI-3` |
-| `frankensim` (worker + lifts + `matdb/seed-v1`) | `P5A FF-SIM-00` (pinned at WP-00; read `f2cc89fb85`) | `license-file = "LICENSE"` (`MIT + OpenAI/Anthropic Rider`, `frankensim/Cargo.toml:191`, `C094`) | File-level lifts with provenance header (`registries/lifts.toml`); worker in separate nightly workspace; `seed-v1` Data-consumed. | `P5A §32`, `OPEN-SUB-RIDER` |
-| `franken_networkx`, `fastmcp_rust`, `franken_accounting` | `=0.4.1` / `=0.14.0` / subprocess (`M4`) | `license-file = "LICENSE"` (`MIT + OpenAI/Anthropic Rider`, `LICENSE:12–62`) | `fnx-algorithms` in main (`ADJ X3 #8`); `fastmcp_rust` in separate `mcp` closure (`C091`); `fa` subprocess only (`§25`/`§34`); optional `frankentui` read-only console (`P4 §29.9`, not in M0–M1 lock). | `C091`, `ADJ X3 #8` |
@@ F.2: the dataset column of the T1–T3 rows (each dataset already has an Appendix E row carrying its tier) @@
-| **`T1PublicDomain`** | US federal works (`17 U.S.C. § 105`) & `CC0`: FIADB, EVALIDator, TPO, NWOS, RPA, TreeMap 2023 (`RDS-2026-0038`), ECOMAP 2007, LANDFIRE LF 2025, LCMS v2025-11, MTBS, RAVG, IDS, 3DEP, TIGER/Line, Annual NLCD 1.1, 3DHP, PAD-US (federal rows), GEDI, ICESat-2, NISAR, HLS, NAIP, Storm Events, HURDAT2, Daymet, FIRMS, EIA diesel, SSURGO, EPA FRS/ECHO/GHGRP, Census/BLS/EIA/USITC/FR, DOE BT23 (`CC0` subsets), CARB tables, `FVS` core code (`C009`). | Redistributable verbatim subject to `ConfidentialityAxis` guards (e.g., no FIA de-fuzzing, no TPO mill inversion). Citation string preserved where requested (`TreeMap 2023`, `RDA`). | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; still checked by `G-DATA-CONF`. |
-| **`T2OpenAttribution`** | `CC BY 4.0`: **NIDRM 2012**, **Wildfire Risk to Communities burn probability**, **Hansen GFC v1.13**, **Meta/WRI 1 m CHM**, **Québec** (`carte écoforestière`), H.J. Andrews LTER. `OGL-Canada 2.0`: NFI, SCANFI v2, NTEMS, CanLaD v1.1, NBAC/NFDB, CanElevation. `OGL-BC/AB/ON`: BC VRI/BEC/RESULTS/Cutblocks/FTEN/Appraisal Manuals/ground plots, AB AVI/dues, ON eFRI/lidar/charges. `StatCan Open`: `16-10-0017`. `Copernicus`: Sentinel-1/2. *(PRISM moved to `T3` pending raw-redistribution terms snapshot.)* | Redistributable **only** with machine-generated `FMT-NOTICE-1` bundle containing verbatim attribution, licence link, and change indication across the full `LicenceSet`. Excludes personal info, third-party rights, official crests/logos, and implied endorsement (`E279`). | Export refused (`FFOREST-REF-253`, exit 7) if `notice_bundle_sha256` missing or stale. Copernicus derivatives MUST emit `"contains modified Copernicus Sentinel data [year]"`. `LidarBC`/`SIBEC` stay blocked from `T2` export until `OPEN-DATA-4`. |
-| **`T3IsolatedOrFactsOnly`** | State stumpage/auction/tax PDFs (`TTPT`, `TFS Harvest Trends`, `LDAF`, `TX/LA` tax values, `WA DNR` sales/DOR, `BCTS` PDFs, `ID IDL`, `PA/OH/MI/WI/ME`); `PRISM`, `gridMET`, `SILVIS WUI`, `US Drought Monitor`, `FPA-FOD`, `Forest ownership 2017`, `NTAD` pending verified `terms_sha256`; `SEC EDGAR` / `SEDAR+`; copyrighted registry PDFs (`CAR`, `ACR`, `Verra`, `FSC`/`SFI`); statewide parcel geometry (PII stripped); `Treesearch`/FPL review facts; `FVS`, `r3PG`, `iLand`, `TIPSY` subprocess runs; `M0–M2` external GIS oracle lane. | Never redistribute raw `T3` PDFs, unverified raw grids, bulk registry exports, or linked copyleft code (`FFOREST-REF-264`). Export derived numeric `Claim`s, citations, and anonymized analog parameters only (`max_verbatim_bytes` capped). | `SubprocessOnly`, `FactsOnlyNoRawExport`, or `OracleLaneTransferred` enforced in `DataSourceRecord`; EDGAR throttled `<= 10 req/s` with declared User-Agent (`E265`). |
+| **`T1PublicDomain`** | US federal works (`17 U.S.C. § 105`) & `CC0`: the Appendix E rows tagged `T1` | Redistributable verbatim subject to `Label` guards (e.g., no FIA de-fuzzing, no TPO mill inversion). Citation string preserved where requested (`TreeMap 2023`, `RDA`). | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; still checked by `G-DATA-CONF`. |
+| **`T2OpenAttribution`** | `CC BY 4.0`, `OGL-Canada 2.0`, `OGL-BC/AB/ON`, `StatCan Open`, `Copernicus`: the Appendix E rows tagged `T2`, plus Québec's `carte écoforestière` and H.J. Andrews LTER (`CC BY 4.0`), which have no E row yet and each need one with its `terms_sha256` before ingest | Redistributable **only** with machine-generated `FMT-NOTICE-1` bundle containing verbatim attribution, licence link, and change indication across the full `LicenceSet`. Excludes personal info, third-party rights, official crests/logos, and implied endorsement (`E279`). | Export refused (`FFOREST-REF-253`, exit 7) if `notice_bundle_sha256` missing or stale. Copernicus derivatives MUST emit `"contains modified Copernicus Sentinel data [year]"`. `LidarBC`/`SIBEC` stay blocked from `T2` export until `OPEN-DATA-4`. |
+| **`T3IsolatedOrFactsOnly`** | the Appendix E rows tagged `T3` (`PRISM`, `gridMET`, `SILVIS WUI`, `US Drought Monitor`, `FPA-FOD`, `Forest ownership 2017` and `NTAD` until `terms_sha256` is verified); the subprocess runs of `FVS`, `r3PG`, `iLand` and `TIPSY`; the `M0–M2` external GIS oracle lane | Never redistribute raw `T3` PDFs, unverified raw grids, bulk registry exports, or linked copyleft code (`FFOREST-REF-264`). Export derived numeric `Claim`s, citations, and anonymized analog parameters only (`max_verbatim_bytes` capped). | `SubprocessOnly`, `FactsOnlyNoRawExport`, or `OracleLaneTransferred` enforced in `DataSourceRecord`; EDGAR throttled `<= 10 req/s` with declared User-Agent (`E265`). |
~~~

**The mechanical pass (P5B, applied last).** In §33, E and F, remove the backticks around tokens matching this regex.
It is the one in my scratch `measure.py`, abridged:

```text
`((?:E|C)\d{3}(?:[–-](?:E|C)?\d{3})?|ADJ X\d(?: #\d+…)?|X\d §[\d.]+|R6(?: §…| :…)?|FFOREST-REF-\d{3}|P2 \d{3}|MVC-\d…|
T[1-4]…|M\d…|IW-\d+|PM-\d|OPEN-…|GATE-…|KILL-…|INV-…|ADR-…|G-[A-Z0-9-]+|H-B\d-[A-Z]|bb-…|BET-DATA-\d|
FMT-[A-Z0-9-]+|D-\d+|P\d[A-C]? <ID or §>|FACT|DESIGN|DIGEST|HYPOTHESIS|\[U\]|V|P|U|B|SEED|CAL|VAL|DRV|CON|Yes|No)`  →  \1
```

Keep the backticks on paths, verbs, field names, code and URLs. **Measured on the post-diff P5B text: 893 pairs, −1,786 bytes.** The pass
does not change the `−` lines of the other diffs here, because the integrator applies it after them.

**Register.** Add the tombstone `OPEN-DATA-2 | Retired: FVS licence is FACT (C009); see ADR-DATA-08 | §33.11`.

**Net: −7,045 bytes.** That is −5,259 from the diffs above and −1,786 from the mechanical pass, measured on the
post-diff P5B text (893 pairs; the base regex alone finds 848, −1,696).

---

## C14. The TOML subset covers what its own registries use (P5A §30.6, §30.9)

**Analysis.** §30.6 gives `fforest-core::registry` a std-only TOML parser for "tables, arrays of tables, strings,
integers, booleans". Part V's own registry types need more:
- **Inline arrays.** `FoundationRow.features: Vec<String>` and `confined_to` in FMT-STACK-1.
- **Floats.** `ResolverSourceSpec.prior_rho: Option<(f64, f64)>` in `resolvers.toml`.
- **Literal strings.** Paths with backslashes in `dialects.toml`.

As specified, the parser cannot read FMT-STACK-1, the first registry WP-00 writes. A fresh agent would either extend
the subset ad hoc, which makes two incompatible subsets, or stop.

**The fix.**
- Name the subset precisely.
- Say what is outside it: dates (written as RFC 3339 strings), inline tables, and multi-line strings.
- Give out-of-subset input a code: 527, the first free number in P5A's 515–529 block (grep: unused).
- Add an external known answer. toml-test's valid and invalid cases, filtered to the subset, are a conformance corpus
  not derived from our output (E042's rule). Its release is [U] until pinned as an FF-ORA row.

~~~diff
@@ §30.6 @@
-| TOML registries | own subset parser (tables, arrays of tables, strings, integers, booleans) | `fforest-core::registry` | round trip of every registry file |
+| TOML registries | own subset parser: tables, arrays of tables, inline arrays, basic and literal strings, integers, finite floats, booleans; dates as RFC 3339 strings; anything else refused (527) | `fforest-core::registry` | round trip of every registry file; toml-test's subset cases accept or refuse as labelled (FF-ORA row [U: release]) |
@@ §30.9, after FFOREST-REF-526 @@
+| FFOREST-REF-527 | RegistryOutsideSubset | a registry file uses TOML outside the §30.6 subset (inline table, multi-line string, date literal, inf/nan) | 8 | rewrite the value in the subset; the refusal names file, line and construct |
~~~

**Net: +421 bytes.**

---

## C15. Codes for tested refusals that have none (P5A §30.9, §32.11)

**Analysis.** R2 §1 says every tested refusal has a code. GATE-SUB-01's planted negatives include "a rider crate
without a row" and "an unskipped duplicate", and neither has one. 515 covers asupersync ids only, and 269 covers
releases only.

GATE-CARD-01a requires "0 … parse … errors", but no code exists for a malformed card row. C4's analogues refuse a
moisture outside the card's validity box, and no code exists for that either.

**The fix, with no new numbers where an existing code fits.**
- 518 already means "the dependency's row is incomplete". Its trigger widens and its name follows. The name is
  cited only in P5A: the §30.9 row and the generated register.
- 533 widens from surfaces to card analogues: the same refusal, with the same fix shape.
- One new code is needed: 539, the first free number in 530–549.

~~~diff
@@ §30.9 @@
-| FFOREST-REF-518 | UnpinnedDependency | suite dependency without an exact pin, or git rev without a row | 8 | `=x.y.z`, or add the row with tag and fallback |
+| FFOREST-REF-518 | DependencyRowIncomplete | suite dependency without an exact pin; git rev without a row; rider crate without a licence row; duplicate version without a recorded `deny.toml` skip | 8 | `=x.y.z`, or add the row, licence row or skip with its reason |
@@ §32.11 @@
-| FFOREST-REF-533 | SurfaceOutsideValidity | a surface is queried outside its validity box | 3 | nearest in-box point and the study that would extend it |
+| FFOREST-REF-533 | SurfaceOutsideValidity | a surface or a card analogue is queried outside its validity box | 3 | nearest in-box point and the study or card that would extend it |
@@ §32.11, after FFOREST-REF-538 @@
+| FFOREST-REF-539 | CardRowMalformed | a consumed `material-tsv-v1` row fails grammar, unit or dimension parsing at the pin | 8 | names pack, line and field; fix upstream or use the labelled twin |
~~~

**Net: +332 bytes.**

---

## C16. Kernels may not touch files, network or environment; format readers take bytes (P5A §30.8, §30.9, §30.11)

**Analysis.** INV-P5 says kernels are pure functions of their inputs and `KernelCtl`. INV-CX-1's `check-caps` list
bans clocks, spawning, runtime randomness and `open_child_region`. It does not ban `std::fs`, `std::net` or
`std::env`, so a kernel that reads an environment variable or a file passes every check and silently breaks replay.
That is the commonest way purity fails in practice.

**The fix.**
- Ban those modules in S0 and K code.
- State the consequence for K-layer format readers (the Landbase reader, surfaces, cards): they parse `&[u8]` or
  `impl Read`, and S1 (`fforest-ledger::cas`) opens files.
- Add a planted negative.

This also makes C6's promotion meaningful: only S1 touches `exchange/`.

~~~diff
@@ §30.8 @@
-  `SystemTime::now`, `Instant::now`, `thread::spawn`, runtime randomness and `open_child_region` (the mining S3(a)
-  defect class, E032). Per closure, the exemptions are `fforest-runtime` in main and `fforest-ingest::clock` (wall
+  `SystemTime::now`, `Instant::now`, `thread::spawn`, runtime randomness and `open_child_region` (the mining S3(a)
+  defect class, E032), and in S0 and K modules also `std::fs`, `std::net` and `std::env`: K format readers parse
+  bytes, and S1 (`fforest-ledger::cas`) opens files. Per closure, the exemptions are `fforest-runtime` in main and `fforest-ingest::clock` (wall
@@ §30.9 @@
-| FFOREST-REF-516 | CxOutsideRuntime | asupersync path, wall clock, thread or process spawn, or runtime RNG outside its exempt crate or module (INV-CX-1) | 8 | take `KernelCtl`; submit a `ReplicatePlan`; spawn tools from an FF-ORA runner |
+| FFOREST-REF-516 | CxOutsideRuntime | asupersync path, wall clock, thread or process spawn, or runtime RNG outside its exempt crate or module, or file, network or environment access in S0/K (INV-CX-1) | 8 | take `KernelCtl`; submit a `ReplicatePlan`; spawn tools from an FF-ORA runner; take bytes, not paths |
@@ §30.11 @@
-  rider; an `exchange/` file of an unlisted format; an unskipped duplicate; `SystemTime::now` in
-  `fforest-ingest::sources`. P-7 probes: canonical-JSON goldens byte-equal with and without fsci in the graph;
+  rider; an `exchange/` file of an unlisted format; an unskipped duplicate; `SystemTime::now` in
+  `fforest-ingest::sources`; `std::env::var` in `fforest-growth::families`. P-7 probes: canonical-JSON goldens byte-equal with and without fsci in the graph;
~~~

**Net: +261 bytes.**

---

## C17. `fforest-verify`'s T modules sit behind a non-default feature (P5A §31.5)

**Analysis.** §31.5 says T-layer code (`fforest-verify::{testpit, gates}`) is "never a production dependency", but
`fforest-verify` also holds the K modules that production code needs (`scores`, `monitors`, `forecast`). Any
production crate that depends on `fforest-verify` for a proper score therefore links `testpit`. INV-CX-1 exempts
`testpit` to spawn processes, so production binaries would carry a process-spawning module.

`check-layers` reads `use` paths, so it catches a call but not the linkage. Putting the T modules behind a
non-default Cargo feature closes the gap at zero crate cost. That matters because the allowlist counts crates, and
splitting the crate would spend the twelfth slot (OPEN-SCOPE-1).

~~~diff
@@ §31.5 @@
-| T verification | `xtask`, `fforest-verify::{testpit,gates}` | everything; never a production dependency |
+| T verification | `xtask`, `fforest-verify::{testpit,gates}` behind the non-default feature `t-layer` | everything; production crates take `fforest-verify` with `default-features = false`, which `check-layers` reads from `cargo metadata` |
~~~

**Net: +133 bytes.**

---

## C18. Precision fixes (P5A, P5B)

**Analysis.** Each item is small, and each would make a fresh agent stop or guess.

1. **§30.1.** The asupersync row is truncated ("197 commits on"). Checked: it is 197 commits past v0.7.0.
2. **§30.5.** "The format modules of `fforest-landbase`" cannot be a Cargo path dependency, because modules are not
   crates. The crate is K-layer and therefore asupersync-free by §31.5, which is the property the sentence needs.
3. **§30.10.** It says `--prepare` writes the amendment, but the verb table's flag is `--record`.
4. **KILL-SUB-CLOSURES.** It compares with "a single-graph build", which cannot exist while the closures are split.
   The baseline needs to be something measurable.
5. **§34.4.** Three asks have no needed-by milestone ("low", "as needed", "—"), against ADR-UA-01. Under C2's
   amended ADR they read `none`.

~~~diff
@@ §30.1 @@
-| asupersync 0.7.0 is the latest tag (2026-11-21); HEAD `9c64d5d89` is 197 commits on | `Cargo.toml:24`; E101 |
+| asupersync 0.7.0 is the latest tag (2026-11-21); HEAD `9c64d5d89` is 197 commits past it | `Cargo.toml:24`; E101 |
@@ §30.5 @@
-- **Own path dependencies across workspaces** reach only asupersync-free `fforest-*` crates (`fforest-core`,
-  `fforest-claim`, the format modules of `fforest-landbase`), never `fforest-ledger` or `fforest-runtime`;
-  `xtask check-runtime-ids` runs per workspace.
+- **Own path dependencies across workspaces** reach only S0/K crates (`fforest-core`, `fforest-claim`,
+  `fforest-landbase`), asupersync-free by §31.5, never `fforest-ledger` or `fforest-runtime`;
+  `xtask check-runtime-ids` runs per workspace.
@@ §30.10 @@
-An agent may run these and prepare a stack-lock amendment (`--prepare` writes `docs/delivery/STACK-AMEND-*.md`); a
+An agent may run these and prepare a stack-lock amendment (`drift --record` writes `docs/delivery/STACK-AMEND-*.md`); a
@@ §30.11 @@
-- **KILL-SUB-CLOSURES.** By M2, a crossing the INV-SUB-1 table lacks, or CI cost > 2× a single-graph build (B1 §4).
+- **KILL-SUB-CLOSURES.** By M2, a crossing the INV-SUB-1 table lacks, or CI wall time for all four workspaces > 2×
+  main's alone, median of the last 20 PR runs (B1 §4).
@@ §34.4 @@
-| UA-FSCI-2 | frankenscipy | raise or tile `MAX_RBF_POINTS = 4096` | `fsci-interpolate/src/lib.rs:6227` (v0.5.1) | tiled local interpolation; refuse above cap | low |
+| UA-FSCI-2 | frankenscipy | raise or tile `MAX_RBF_POINTS = 4096` | `fsci-interpolate/src/lib.rs:6227` (v0.5.1) | tiled local interpolation; refuse above cap | none |
-| UA-ASUP-4 | asupersync | a tagged 0.7.x patch when HEAD fixes are needed | 197 commits past v0.7.0 | pin `=0.7.0`, no git rev | as needed |
+| UA-ASUP-4 | asupersync | a tagged 0.7.x patch when HEAD fixes are needed | 197 commits past v0.7.0 | pin `=0.7.0`, no git rev | none |
-| UA-SUITE-1 | suite owners | one toolchain (2026-07-06 and 2026-08-25 → 2026-08-31) | X-B1-7; R5 §7.5 U-7 | a closure per toolchain | — |
+| UA-SUITE-1 | suite owners | one toolchain (2026-07-06 and 2026-08-25 → 2026-08-31) | X-B1-7; R5 §7.5 U-7 | a closure per toolchain | none |
~~~

F.1's "≈ 40 transitive crates", which contradicts §30.1, leaves with the row C13 removes.

**Net: +43 bytes.**

---

## Considered and not proposed

- **Removing E.7, the 10 KB endpoint index.** R2 §1 needs every source's location in the plan, and §33.7 makes
  Appendix E the generated view of `sources.toml`. It stays until that registry exists.
- **Moving §33.9's lane table.** I had kept it because its numbers re-derive (C10 checked them). DEDUP_AUDIT_R1 D-02
  overrules that: P2 §10.4–10.5 is the home, and C10 says where its facts go.
- **Cutting §31.4's atlas.** It matches `PLAN_SPINE.md` §S9 line for line, but `tools/assemble_plan.py` does not
  assemble the spine, so §31.4 is the plan's only copy (D-37 agrees).
- **The 2026-11-28 dates** in §30.7 and E.7 are a day after this review's local date, 2026-11-27, which suggests
  UTC. C094's inspection is dated 2026-11-28 in §30.7 and 2026-11-27 in F.1. F.1's line leaves under C13, so no
  change is proposed.
- **Typing `ResolverSourceSpec`'s string fields** (`region_domain`, `cluster_unit`, `unit_basis`) with P2 §8's basis
  types. It is worth doing, but the right P2 type for "USD per green short ton" is P2's to name. Routed to P2.
- **Renumbering after the verdict tables shrink.** Not done: every heading is kept, so no §-reference anywhere in
  the plan moves.

## For the integrators (R2 §5)

- **P5A (§30–§32, §34) and P5B (§33, E, F).** Apply the changes in rank order, with C13's mechanical pass last.
- **Register tombstones.** Add OPEN-SUB-ED25519 (C12) and OPEN-DATA-2 (C13).
- **New IDs to register.**
  - Formats: FMT-MILLEVT-1, FMT-MILLU-1, FMT-CARDCONV-1.
  - Codes: 271 (P5B), 527 and 539 (P5A). 518 is renamed.
  - OPEN-DATA-10.
  - Registries: `registries/mill_events.toml`, `registries/card_conventions.toml`, `registries/mirror_identity.toml`.
  - Verb: `fforest exchange promote`. P4 §29.4 also lists the registries.
- **Checks.**
  - `gen_registers.py … --out /dev/null` reports 0 problems.
  - `assemble_plan.py --check` reports problems=0.
  - `check_xrefs.py` on a scratch assembly: P5A's and P5B's counts must not rise. C12 and C13 remove citations to
    retired IDs, and C2 adds only citations to IDs that exist.
- **Routes to other parts.**
  - P3B: §18.7 (C4), §19.3 (C1).
  - P3A §13: staging (C6). This is mine.
  - P4: §29 envelope fields (C12), §29.4 verb and registries (C6).
  - P2: §10.4 WPU0811 vintage (C10); `ResolverSourceSpec` typing.
  - Lead and P7: BD-027 (C8), BD-105 and BD-199 (C1), BD-429 (C10).
