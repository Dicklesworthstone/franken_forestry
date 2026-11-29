# R3 review: chunk P2 (Part II, §7–§12), reviewer cc

Extract: `planning/reviews/R3_inputs/R3_P2.md` (from `plan_after_R2.md`, sha256 `0a62a4162c994679…`, 1,156 lines),
read in full. Also read: R3_BRIEF, PLAN_SPINE, R2_RULES §1–§3, R3_RULES, the P2 routing row of
VALIDATION_PROBE_R2 (#3, #5, #7, #8, #9/#11, #12 and ADR-CLAIM-06), the R3 carry-forward in INTEGRATION_NOTES, the
cross-referenced parts of `plan_after_R2.md` (§13.4, §14, §29.6, §30.8, §31.5, §32.8/§32.10, §33.4, App D, H.1, I),
`planning/beads/beads.tsv`, the lifted sources (`fs-eproc` `lib.rs` and `hardening.rs`, `fs-rand` `lib.rs`,
`fs-evidence` `uncertainty.rs:847`) and mining's `fmine-evidence/src/color.rs`.

**Coverage: ADRs checked 36/36; beads checked 90/90.** Of the 90 beads whose title or done_when cites §7–§12, 2
(BD-314, BD-509) cite another document's §12 or §25 and are out of scope. 22 fail, 18 pass only partly, and 48
pass. Of the 36 ADRs, 2 pass, 1 passes partly and 33 fail on *Why* or on unreasoned rejections.

**Scripts** (all `python3 -I`, standard library only; scratch copies under `$BUILD_SSD/tmp/r3p2/scripts/`,
meant to be copied into `planning/repro/` under the same names):

| Script | What it settles | Output sha256 |
|---|---|---|
| `fcst03_block_power.py` (4,000 reps, 53 s) | GATE-FCST-03: power, validity under a lane-wide shock, design rule, schedule | `e9dccadc…3fa80dbe` |
| `p2_r3_checks.py` | GATE-CAL-01/02 exact checks, foil leg and R, GATE-FCST-03 replay bounds, KATs for §7, §10 and §12 | `c467dc27…aeac480c` |

The repo scripts were re-run unchanged. `p02_power.py` reproduces `67a5fec6…0f6a2669`. `fcst03_alpha_spending.py`
gives n80 368–375 at i = 1. `cal_gates.py` gives 0.984 per challenge, 0.953 jointly and 0.017 at μ = 0.70.

**Confirmed and left unchanged:**
- GATE-CAL-02: 83/2,000 gives a Clopper–Pearson bound of 0.0496, and 84 gives 0.0501.
- The GATE-FCST-03 replay bar: 38/2,000 gives 0.0248 < α_1, and P(pass | 1.5%) = 0.937.
- α_i = α/[i(i + 1)] sums to α.
- Lane counts: 425 by month 18 and 570 by month 24 from week 2, so the deff bounds are 1.13 and 1.52.
- Coverage-alarm power is ≥ 0.83 for all n ≥ 34, while n = 33 still gives 0.796.
- `MondrianConformal` returns an infinite band when k > n.
- The `BettingEProcess` formula in §10.6 matches `fs-eproc` (`lib.rs:60`), with a fixed cap of 0.5 and no setter.

## 1. Ranked summary

Net bytes are prose bytes added minus removed, counted from the diffs in §2 by `r3_verify_diffs.py` (§6; UTF-8,
one newline per line). C19 is estimated from the §3.1 table.

| # | Change | Where | Probe / carry-forward | Net B |
|---|---|---|---|---|
| C1 | GATE-FCST-03: n_req, validity and feasibility re-derived for the *registered* capped block bet; design rule; M3 holds only on a narrow archive result | §10.9 | Epistemics | +1,560 |
| C2 | ADR-FCST-04: same-quarter blocks enter as one update unless independence is shown; merge rule; missing slot ∓s; equal weights; reasons | §10.3 | #8 (missing-slot d) | +881 |
| C3 | Shared core types, defined once with fields (Digest32, ClaimRef, Ratio, Interval, Days, DayOffset, SeasonMask, MeasUnit, BasisTag, QtyValue, ValidityBox, DistSpec, EvidenceClass, MeasurandMapping) | §8.4, §8.5 | #9/#11, carry-forward | +2,770 |
| C4 | Claim-level types: FlipMargin, FlipBound, NotStated, Color with its NL-1 composition rule, QtySpec; the external `FlippingUnknown` pointer removed | §7.4 | carry-forward | +1,352 |
| C5 | InvestigationCase spec: types, transitions, h₀ debit and floor (490), agent close (304), epoch on the monitor key; `RecordKind::Investigation`/`Settlement` | §10.6, §12.4 | #3 (BD-276) | +1,369 |
| C6 | Monitor specs: BlockPair `down` at 1 − m, the bet formula, LossSpan, Race alarm, Aoa DI and threshold, Staleness max_age, Conformal min_calibration and 237; range-normalized CRPS | §10.6 | #8 (BD-274) | +1,827 |
| C7 | SegmentKey struct (with `correction`), `Calibrated` rule (n_eff ≥ 34), `valid.lo`, ResolverSourceSpec rename | §10.6, §10.8 | #3, #8 | +517 |
| C8 | Settlement: one batch verb, `SettlementReceipt`, KAT; P5B's runner holds no scorer | §10.6, §10.7, §10.9 | #7 (BD-432) | +712 |
| C9 | Envelope: UuKind, CalibKind, FamilyKind, CeilingId, NonDecisionReason; non-empty `data`; NotCalibratable rule; P5B §33.4 cite; allowlist and template registries | §11.4, §11.5 | #12 (BD-052) | +890 |
| C10 | ADR-FCST-06 prospective exclusion test (one-sided bet on sign mismatches, Indeterminate = factor 1, e ≥ K/0.05); honesty-loop weight rule | §10.3, §10.7 | #5 (BD-200) | +1,064 |
| C11 | GATE-CAL-01: the foil leg drops the stated 0.953 to 0.886; R = 500 restores ≥ 0.95 (+4.7 core-h) | §10.9 | Epistemics | +324 |
| C12 | Conflict law (sum of 95% half-widths; RSS only if registered independent; Exact on any difference); feeds 215 and §17's hop bound | §7.4 | Thresholds | +716 |
| C13 | Writer epoch fencing stated in-plan, with 238 WriterFenced; ADR-LEDGER-01 Why | §12.3, §12.5 | Self-containment | +664 |
| C14 | Codes 237–239 allocated and mapped; 239 PointForecast | §10.6, §10.8, §11.3, §11.4 | #8 | +86 |
| C15 | ADR-CLAIM-06: a real Why and inline rejection reasons | §7.3 | ADR-CLAIM-06 | +546 |
| C16 | A2 likelihood 1 − q·g(t) and `DecayLaw` with its default and KAT | §7.4 | BD-047 | +466 |
| C17 | PhiloxKey with fields, mapped one-to-one onto the lifted `fs-rand` StreamKey; Principal's core home | §12.4 | carry-forward | +642 |
| C18 | FMT-CLAIM-1 fan-in bound = 64 direct inputs | §7.4 | Thresholds | +79 |
| C19 | ADR Why sweep: 30 ADRs get two to four sentences of reason and a reason per rejection (text in §3.1) | §7–§12 | ADRs | +9,196 |
| C20 | Undefined gate terms: GATE-FCST-02's selection-sensitivity check, KILL-FCST-2's "too thin", KILL-CAL-1's "control replay" | §10.9 | Beads | +373 |

Total net: +26,034 B, so P2 alone takes prose from 915,678 B to about 941,700 B, under the 1,000,000 B cap. No
Why, algorithm, type or outcome is cut. Considered and not proposed (§5): trimming the §11.4 exit table, putting the epoch in
SegmentKey, and banning `NotCalibratable` from decision-grade.

## 2. Detailed changes

Diffs are against the extract. Every `-` and context line was checked verbatim against it by script (§6).

### C1. GATE-FCST-03 is re-derived for the process it actually registers

**Problem (correctness).**
- **n_req is stated for the wrong process.** The gate requires n_eff ≥ n_req ≈ 370. That figure comes from
  `fcst03_alpha_spending.py`, a normal-mixture e-process on rows with known variance and no loss span. The gate
  instead registers ADR-FCST-04's process: the lifted `BettingEProcess`, whose bet is capped at 0.5/max(m, 1 − m).
  At m = ½ one factor is at most 1.5, and the bet updates once per block on x = (d̄/s + 1)/2.
- **Its power is not a function of n alone.** The cap binds harder as the block grows, because the optimal bet
  grows with m_b, and as s/SD grows. Here s is the registered span, which must cover every |d| or the gate stalls
  on 231.
- **Its validity is not settled by "one update per cluster".** ADR-FCST-04 explains why per-row factors sharing a
  quarter shock do not multiply. The default (stream, area, quarter) blocks still share the *lane-wide* quarter
  shock across areas. The gate's own null-replay bar (≤ 38/2,000) then fails for small blocks at small ρ.

**Evidence** (DERIVATION; `fcst03_block_power.py`, 4,000 reps).

n80 in resolutions at δ = 0.2 and threshold 40:

| s/SD | m_b = 1 | m_b = 2 | m_b = 4 | m_b = 4, cap 0.9 |
|---|---|---|---|---|
| 3 | 335–341 | 390–400 | 624–628 | 424 |
| 5 | 359–360 | 538–540 | 940 | 592–596 |
| 8 | 462–466 | 774 | 1,400–1,412 | 852–856 |

Null false-alarm rate when a quarter's updates multiply, at s/SD = 3. The pass bar is 38/2,000 (P(pass) 0.94 at a
1.5% true rate):

| ρ | m_b = 1 | m_b = 2 | m_b = 4 | m_b = 4, cap 0.9 |
|---|---|---|---|---|
| 0 | 1.07% | 0.27% | 0 | 0.27% |
| 0.002 | 1.65% | 0.67% | 0 | 0.45% |
| 0.005 | 2.45% | 1.32% | 0 | 0.92% |
| 0.01 | 5.10% | 2.70% | 0.05% | 1.82% |
| 0.02 | 10.6% | 5.05% | 0.37% | 3.55% |
| 0.05 | 23.2% | 15.6% | 2.57% | 12.1% |

- **Averaging is valid but too slow.** One averaged update per quarter is valid at any ρ. It reaches at most
  1.5⁸ = 25.6 < 40 in 8 quarters.
- **The archive cannot rule ρ out.** Even a true ρ = 0 is bounded only at 0.0052 (one-sided 95%) by a 40-quarter
  archive of 72 sales a quarter, and at 0.0075 by a 20-quarter archive. That follows from the large-sample ICC
  standard error √(2/(m(m − 1)(K − 1))).
- **The schedule.** From the week-2 registrar the lane holds 425 by month 18 and 570 by month 24. From GATE-FCST-01's
  week-6 deadline it holds 403 and 548.

**Consequence.**
- Single-sale updates are never admitted. They need a ρ̂ bound below about 0.0015, and the archive gives at best
  0.005.
- Two-sale updates are admitted only on a 40-quarter archive with ρ̂ ≈ 0. At s/SD ≤ 3 they reach n_req ≈ 400 in
  month 17.0, or 17.9 from week 6.
- Anything else misses M3. At s/SD = 5 the month is 22.8. Four-sale blocks need about 626 (month 26.4, past M4),
  and quarterly averaging can never cross 40.

So the stated "M3 holds while deff ≤ 1.13" is not the binding condition; s/SD and the archive's ρ̂ bound are.
BET-FCST-1 stays a bet, but it now carries an honest, narrow condition.

**Fix.**
- State n_req for the registered process and the shock level the null replays must use.
- Add a design rule that picks m_b from the archive.
- Restate feasibility against both start dates.

Optional, for the lead: lifting the 0.5 cap (an upstream `fs-eproc` constructor argument) helps four-sale blocks
(424 at s/SD = 3). It also makes them fail the replay bar
near ρ = 0.01 instead of 0.05 (1.8% against 0.05% at ρ = 0.01), so it is not a free win.

````diff
--- a/planning/reviews/R3_inputs/R3_P2.md
+++ b/planning/reviews/R3_inputs/R3_P2.md
@@ §10.9 GATE-FCST-03 @@
 - **GATE-FCST-03 (M3; i = 1).** The first test charged to the auction lane's α budget, at α_1 = α/2 = 0.025. Pass:
-  one author's BCTS + WA DNR process (ADR-FCST-04) holds n_eff ≥ n_req ≈ 370 for δ = 0.2 at α_1, its race report
+  one author's BCTS + WA DNR process (ADR-FCST-04) holds n_eff ≥ n_req, the 80%-power count of that registered
+  process at δ = 0.2 and α_1 (below; n_eff = n/deff from ρ̂), its race report
   against the reference forecaster exists with each stream also reported alone (INV-FCST-5), and in 2,000 seeded
-  null replays from a registered generator with a shared-quarter shock and informative missingness ≤ 38 alarm
+  null replays from a registered generator with a shared-quarter shock at the archive's one-sided 95% bound on ρ̂
+  (OPEN-FCST-2) and informative missingness ≤ 38 alarm
   (one-sided 95% bound < α_1; P(pass) 0.94 at a 1.5% rate). A skill claim also needs the process to cross
   1/α_1 = 40. Otherwise the lane stays descriptive and KILL-FCST-1 applies.
-  - **Feasibility** (DERIVATION; `python3 -I planning/repro/fcst03_alpha_spending.py`; C062, C066). At about 290
-    resolutions a year from week 2, n_req (368–375) arrives in month 15.7–15.9 and about 425 by month 18 (BCTS
-    about 280, WA DNR about 145: neither alone suffices), so M3 holds while the measured deff ≤ 1.13, and M4 while
-    ≤ 1.52; otherwise `fforest forecast lanes` gives the month from ρ̂. A later i moves the gate: about 450 at
-    i = 2 (month 19), 490 at i = 3 (month 21), 550 at i = 5 (month 23).
+  - **Power and validity of the registered process** (DERIVATION; `python3 -I planning/repro/fcst03_block_power.py`,
+    4,000 reps). The lifted bet is capped (one factor ≤ 1.5 at m = ½), so n_req grows with the sales per update
+    m_b and with s/SD, the loss span over SD[d]. n_req at s/SD = 3: 335–341 (m_b = 1), 390–400 (2), 624–628 (4); at
+    s/SD = 5: 359–360, 538–540, 940. The normal-mixture 368–375 (`fcst03_alpha_spending.py`) assumes a known
+    variance and no span, so it is a benchmark only. Under a lane-wide quarter shock of correlation ρ, multiplying
+    a quarter's updates alarms under the null in 1.1% (m_b = 1), 0.3% (2) and 0% (4) of runs at ρ = 0; 2.5%, 1.3%
+    and 0% at 0.005; 5.1%, 2.7% and 0.05% at 0.01; four-sale blocks reach 2.6% only at 0.05. One averaged update a
+    quarter is valid at any ρ but reaches at most 1.5⁸ = 25.6 < 40 by month 24.
+  - **Design rule.** The registration takes the smallest m_b whose null-replay rate at the archive's ρ̂ bound is
+    ≤ 1.5%; `fforest forecast lanes` reports that design's n_req and month from the archive's s/SD and ρ̂.
+  - **Feasibility** (C062, C066; same script). At about 290 resolutions a year the lane holds about 425 by month 18
+    from week 2 (BCTS about 280, WA DNR about 145: neither alone suffices), 403 from GATE-FCST-01's week-6
+    deadline, and 570 (548) by month 24. Even ρ = 0 over a 40-quarter archive bounds ρ̂ only at about 0.005 (0.0075
+    over 20), which admits two-sale updates but never single sales. M3 therefore holds only if that bound is reached
+    and s/SD ≤ 3 (n_req ≈ 400: month 17.0 from week 2, 17.9 from week 6); s/SD = 5 moves it to month 22.8 (M4); a
+    larger bound forces four-sale blocks (≈ 626 at s/SD = 3, month 26.4) or quarterly averaging, and KILL-FCST-1
+    applies at M4. A later i moves the gate (two-sale, s/SD = 3): 490 at i = 2 (month 20.7), 546 at i = 3 (23.0),
+    628 at i = 5 (26.4).
````

### C2. ADR-FCST-04 makes block validity explicit

**Problem.**
- **The default block can still multiply correlated updates.** ADR-FCST-04 gives the right reason per-row factors
  fail, but its default (stream, area, quarter) blocks can still multiply updates that share a lane-wide shock
  (C1).
- **Three registration items are undefined.** These are:
  - the "registered conservative value" of a missing slot (probe #8 asks for d = −span);
  - the cluster weighting;
  - whether §10.6's `ResolutionOrder` merge rule applies to skill blocks.
- **One rejection has no reason** ("fixed-n tests on sequential data").

**Fix.**
- Blocks closing in one quarter enter as one update unless the registration declares them conditionally
  independent and the null replays pass at the archive's ρ̂ bound. Feeding the lifted bet the mean x of a quarter's
  blocks is identical to averaging their factors under one bet, so no wrapper is needed.
- A missing slot takes −s on the `up` arm and +s on the `down` arm. That is probe #8's −span, extended to the second
  arm. It is valid by dominance: with λ ≥ 0, a smaller x never raises a factor.
- Sales weigh equally unless the ScoringRule registers volume weights.
- The KAT is DERIVATION (`p2_r3_checks.py`).

````diff
@@ §10.3 ADR-FCST-04 @@
 - **ADR-FCST-04. Real-world skill uses a registered block e-process; gym confirmation uses fixed-n; never both in
   one study** (E087). Registration freezes the block design, loss span, predictable bets, composite null (the
   reference's conditional expected loss is no larger than the author's), missing-slot rule and α allocation. Each
   closed block, by default (stream, business area or region, quarter of close), gives one bounded update on its mean
-  d over a frozen roster, a missing slot taking its registered conservative value; a score outside the span refuses
-  with 231, never clipped. The count is then n_eff ≈ n/deff. Why: everyone looks continuously, so the bound must
+  d over a frozen roster, sales weighted equally unless the `ScoringRule` registers volume weights, in
+  `ResolutionOrder` (§10.6), merge rule included. Blocks closing in one quarter share its shock, so they enter as
+  one update on the mean of their x (the average of their factors under one bet) unless the registration declares
+  them conditionally independent and GATE-FCST-03's null replays pass at the archive's ρ̂ bound. A missing slot
+  takes d = −s on the `up` arm and +s on the `down` arm (KAT: s = 1, d = (0.2, 0.1, −0.1, missing) gives d̄ = −0.2
+  and x = 0.4); a score outside the span refuses
+  with 231, never clipped. The count is then n_eff ≈ n/deff. Why: everyone looks continuously, so the bound must
   hold under monitoring; Ville needs bounded bets and the null given the past at each update, and per-row factors
   that share a quarter shock do not multiply into an e-process (two null factors both equal to E ∈ {0, 2} with
-  probability ½: E[E] = 1 but E[E²] = 2). Rejected: per-row updates with an estimated ICC (it fixes a variance, not
-  validity); fixed-n tests on sequential data.
+  probability ½: E[E] = 1 but E[E²] = 2). Blocks are no different: multiplying single-sale updates under a
+  lane-wide shock of ρ = 0.01 alarms in 5.1% of null runs against α_1 = 2.5%, while one update per quarter stays
+  valid at any ρ (GATE-FCST-03). The worst-value imputation keeps validity, since with a bet λ ≥ 0 a smaller x
+  never raises a factor. Rejected: per-row updates with an estimated ICC (it fixes a variance, not
+  validity); fixed-n tests on sequential data (looking after every block voids a fixed-n α; E087–E089).
````

### C3. Shared core types, defined once (the carry-forward and probe #9/#11)

**Problem.**
- **Types without definitions.** Other parts consume the core types by name, and P3A says "the shared core types
  are P2's (§8)" (plan:1816). Yet these have no fields anywhere: `Digest32`, `ClaimRef`, `Ratio`, `Interval`,
  `SeasonMask`, `EvidenceClass`'s home, `ValidityBox` (used by §8.4 cards, §14, §32.10), `DistSpec`, `BasisSet`,
  `MeasurandMapping` and `Days`.
- **A layering break.** §7.4 puts `EvidenceClass` in `fforest-claim` (K), but §8.4's `ConversionCard` in
  `fforest-core` (S0) carries it. BD-042 already says core, so the plan lags its bead.
- **A name collision.** P2's `UnitRef` (a measurement unit) collides with §13.4's `UnitRef` (a spatial unit, used
  throughout P3A §13). P2 uses it 3 times, so P2 renames.
- **The wrong type for a day boundary.** `SiteCalendar.day_boundary: Days` holds whole days, but a day boundary is a
  time of day.

**Fix.**
- **Add one shared block to §8.4**, with homes per spine §S9. Every listed type gets fields.
- **Define the ValidityBox semantics:**
  - a query missing a declared axis refuses 210 and names the axis;
  - undeclared axes are unconstrained;
  - a card declares at least one axis.
- **Rename and retype:**
  - rename `UnitRef` → `MeasUnit`;
  - make `day_boundary` a `DayOffset`;
  - define `MeasurandMapping` as a card whose two measurands differ only in method edition.
- **Ripple to §14.** P3A must rename §14's growth `ValidityBox` (plan:2282, different fields) to `GrowthValidity`
  (§4).

````diff
@@ §7.4 ClaimCard @@
-pub struct ClaimCard { id: ClaimId, range: Option<(ExactQty, ExactQty)>, unit: UnitRef, class: EvidenceClass,
+pub struct ClaimCard { id: ClaimId, range: Option<(ExactQty, ExactQty)>, unit: MeasUnit, class: EvidenceClass,
@@ §8.4 heading and shared block @@
-### 8.4 Types: quantities, cards and money (DESIGN; `fforest-core::units`, `::money`)
+### 8.4 Types: shared core types, quantities, cards and money (DESIGN; `fforest-core`)
 
 ```rust
+// Shared core types, defined once here (`fforest-core::ids`, `::num`, `::units`); other parts cite these.
+pub struct Digest32(pub [u8; 32]);      // BLAKE3 output in its format's derive_key domain; lower-case hex
+pub struct Sha256(pub [u8; 32]);        // external bytes only (ADR-LEDGER-02); never converted to a Digest32
+pub struct ClaimId(pub Digest32);       // BLAKE3 of the canonical FMT-CLAIM-1 body
+pub struct ClaimRef { pub id: ClaimId, pub assessment: Option<Digest32> }  // Some once a use freezes it
+pub struct Ratio { num: i64, den: NonZeroU64 }   // exact, signed, lowest terms: ε, h₀, m, levels, weights
+pub struct Interval<T = f64> { pub lo: T, pub hi: T }   // closed; lo ≤ hi checked at construction
+pub struct Days(pub u32);               // whole days: lags, max ages, decay
+pub struct DayOffset(u32);              // seconds after local midnight, < 86,400
+pub struct SeasonMask(pub u16);         // bit k = month k + 1 of the site calendar; 0x0FFF = all year
+pub struct MeasUnit(UnitId);            // a `registries/units.toml` row: dimension, exact SI factor, bases
+pub enum BasisTag { Green, OvenDry, AtMoisture, WetBasis, DryBasis, SgBasic, SgAtMoisture, SgOvenDryVolume,
+    InsideBark, OutsideBark, Solid, Stacked, Merch(MerchSpecId), Rule(RuleEditionId) }   // the `Basis` markers
+pub type BasisSet = BTreeSet<BasisTag>;
+pub struct QtyValue { pub v: f64, pub unit: MeasUnit, pub bases: BasisSet }   // untyped carrier: cards, imports
+pub struct ValidityBox { axes: Vec<(AxisKey, AxisBound)> }   // sorted by key, one bound per axis
+pub enum AxisKey { Measurand(MeasurandId), Code(CodeClassId) }
+pub enum AxisBound { Range { lo: ExactQty, hi: ExactQty }, Codes(BTreeSet<CodeId>) }
+pub enum DistSpec { Normal { mu: f64, sd: f64 }, LogNormal { mu: f64, sigma: f64 }, Gamma { k: f64, theta: f64 },
+    Beta { a: f64, b: f64 }, StudentT { mu: f64, s: f64, nu: f64 }, Uniform { lo: f64, hi: f64 } }  // claim's unit
+pub enum EvidenceClass { Measured, Derived, ModelledCalibrated, ModelledUncalibrated, Transferred { aoa: AoaId },
+    Elicited, Assumed, Assertion }      // order and meet: §7.4; the rules that set it live in `fforest-claim`
 pub struct Qty<D: Dim, B: Basis, R: Repr = f64> { v: R, _p: PhantomData<(D, B)> }
@@ §8.4 ExactQty @@
-pub struct ExactQty { mantissa: i128, scale: u8, unit: UnitRef }     // ledger, money, Contract outputs
+pub struct ExactQty { mantissa: i128, scale: u8, unit: MeasUnit }    // ledger, money, Contract outputs
@@ §8.4 laws and cards @@
-  quantities combine only through area weights (§9.4). A rate unit such as USD per green short ton is a `UnitRef`
+  quantities combine only through area weights (§9.4). A rate unit such as USD per green short ton is a `MeasUnit`
   over a `BasisSet`; P5B's `unit_basis` names one.
+- **Shared types.** A point lies in a `ValidityBox` when every declared axis holds its value; a query that cannot
+  supply a declared axis refuses with 210 naming it, and undeclared axes are unconstrained. A card declares at
+  least one axis; an empty box is legal only on a Measured or Derived claim and a definitional constant.
+  `MeasUnit` keeps §13's spatial `UnitRef` its name; `QtyValue` is what a card or import row carries before
+  typing. A `MeasurandMapping` is a `ConversionCard` whose `from` and `to` differ only in `method` edition; an
+  edition mix without one is G-MEAS (113).
 - **Cards.** `map(claim, card)` refuses outside the card's validity box (210) and yields class ≤ min(input, card)
@@ §8.5 SiteCalendar @@
-pub struct SiteCalendar { zone: ZoneRulesRef /* IANA rules as data */, day_boundary: Days }
+pub struct SiteCalendar { zone: ZoneRulesRef /* IANA rules as data */, day_boundary: DayOffset }
````

### C4. Claim-level types: FlipMargin, Color and QtySpec (the carry-forward: "§7.4 still points outside the plan")

**Problem.**
- **FlipMargin points outside the plan.** §7.4 defines `FlipMargin` only by pointing to `fs-evidence/src/
  uncertainty.rs:847`. The carry-forward names that pointer.
- **Four types are undefined.** `Color` (used by ClaimAssessment, the envelope and §10.7 step 6), `QtySpec`,
  `Validity` and `Origin` have no definition.
- **NL-1 has no rule.** It says colour composition "is never above the weakest" but gives no rule, so BD-045 and
  BD-050 cannot be built.
- **A layering break.** `Principal` sits in §12.4 with no home. `fforest-claim` (K) names it as `origin`, so it
  must not live in the ledger (S1).

**Fix.**
- Inline the upstream shape. `fs-evidence`'s `FlippingUnknown` has `required_magnitude` and a `FlipBound` of
  `Unbounded` or `Bounded`. Hold the decision as a digest so claim does not depend on §26.
- Define `Color` from mining's three-level lattice: Verified, then Validated, then Estimated. Composition never
  outranks the weaker operand, validated regimes intersect, and an empty intersection becomes Estimated, unbounded.
- Make `origin` a `Principal` (in `fforest-core::ids`, C17) and `validity` a `ValidityBox` (C3).

````diff
@@ §7.4 Claim @@
-    pub absence: Option<AbsenceClass>, pub uu: Option<UuTerm>, pub validity: Validity,
+    pub absence: Option<AbsenceClass>, pub uu: Option<UuTerm>, pub validity: ValidityBox,   // §8.4
     pub provenance: ProvenanceNode,     // bounded, typed edges; never ancestors
-    pub confidentiality: Confidentiality, pub origin: Origin,
+    pub confidentiality: Confidentiality, pub origin: Principal,   // §12.4, `fforest-core::ids`
@@ §7.4 UuTerm @@
 pub enum UuTerm { RefClass { class: RefClassId, eps: Ratio }, CatchAll { h0: Ratio /* ≥ 0.05 */ },
-    FlipMargin { margin: ExactQty, p: NotStated }, NotDecisionRelevant { why: JustificationId } }
+    FlipMargin(FlipMargin), NotDecisionRelevant { why: JustificationId } }
+pub struct FlipMargin { decision: Digest32 /* consuming DecisionCard body; no §26 type below it */,
+    margin: ExactQty /* signed, the claim's unit */, bound: FlipBound, p: NotStated }
+pub enum FlipBound { Unbounded, Bounded { ceiling: ExactQty, source: DocRef } }  // largest move a source supports
+pub struct NotStated;                   // zero-sized: no probability can be attached
@@ §7.4 after CalibrationFlag @@
     NotCalibratable { reason: NotCalibReason } }   // HorizonBeyondRecord | NeverObserved | UniqueEvent
+pub enum Color { Verified { lo: ExactQty, hi: ExactQty },   // a certified enclosure (Exact renderers, coverage)
+    Validated { regime: ValidityBox, dataset: Digest32 },    // §10.7 step 6 only
+    Estimated { estimator: EstimatorId, dispersion: Option<DistSpec> } }   // None = unbounded
+pub struct QtySpec { unit: MeasUnit, bases: BasisSet, scale: Option<u8> }  // scale: ExactQty outputs only
@@ §7.4 UU terms @@
-a family may raise. `FlipMargin` is the distance to the consuming decision's flip point in the claim's unit
-(`FlippingUnknown`, `fs-evidence/src/uncertainty.rs:847`). Reference-class registry rows: `id`, `measurand`,
+a family may raise. `FlipMargin.margin` is the signed distance from the claim's value to the consuming decision's
+flip point, in the claim's unit; `Bounded` names the largest move a registered source supports, so |margin| >
+ceiling shows the decision robust to this claim, and `Unbounded` says no source limits it. Reference-class
+registry rows: `id`, `measurand`,
@@ §7.4 after Evidence classes @@
 extraction from a data-room PDF or a seller's cruise summary.
+
+**Colour** (NL-1): Verified > Validated > Estimated. Composition never ranks above the weaker operand: Verified
+with Verified stays Verified over the transform's certified enclosure; any Validated operand gives Validated on
+the intersection of the regimes (an empty intersection gives Estimated, unbounded); any Estimated operand gives
+Estimated. `Validated` comes only from §10.7 step 6.
````

### C5. InvestigationCase: types, transitions, h₀ debit, agent close and epochs (probe #3, BD-276)

**Problem.**
- **The automaton exists only as a citation.** It rests on "mining §10.5" and has no types.
- **Three rules are missing.** There is no h₀ debit rule or floor behaviour, no code for an agent's close attempt,
  and no say on what "Rearmed" resets.
- **There is no record kind for a case.**

**Fix.**
- Give the case and its state as types in `fforest-verify::forecast` (K, which ledger may use).
- Default the h₀ debit to half the excess over the 0.05 floor, so the floor is never reached by default. A declared
  debit that would breach the floor refuses 490 instead of renormalizing silently.
- An agent close refuses with P4's 304 (missing human authority, exit 7).
- `Rearmed` increments an epoch on the *monitor* key and restarts wealth at 1 on later blocks. The old path stays
  immutable.

I put the epoch on the monitor key, not in `SegmentKey` as the probe suggested. In the segment it would split the
author's score record at every investigation, so a closed case could reset a bad record. The monitor restarts; the
record does not.

KAT (DERIVATION; `p2_r3_checks.py`): h₀ = 3/20 → debit 1/20 → h₀ = 1/10. A declared 6/100 at 1/10 would leave
1/25 < 1/20, so it refuses 490.

````diff
@@ §10.6 InvestigationCase @@
-- **InvestigationCase** (mining §10.5): `Armed → alarm → InvestigationOpen → {HypothesisAdded (debit h₀) |
-  Recalibrated (visible Correction) | DataDefect (supersede inputs) | FalseAlarmLogged} → Rearmed`. No silent
-  retrain; raw and corrected forecasts are separate segments. Agents open cases and propose probes; humans close.
+- **InvestigationCase** (`fforest-verify::forecast`): the UU → KU automaton, one per alarmed `MonitorKey`, each
+  transition a `RecordKind::Investigation` record in `CELL-FCST`:
+  ```rust
+  pub struct MonitorKey { segment: SegmentKey, monitor: MonitorKind /* `Monitor` variant */, epoch: u32 }
+  pub struct InvestigationCase { id: CaseId, key: MonitorKey, state: InvestigationState, opened_by: Principal,
+      probes: Vec<ProbeRef>, disposition: Option<Disposition>, closed_by: Option<HumanActId> }
+  pub enum InvestigationState { Armed, Alarmed { e: f64, block: SnapshotId }, Open, Closed, Rearmed }
+  pub enum Disposition { HypothesisAdded { member: MemberId, debit: Ratio }, Recalibrated { correction: ClaimId },
+      DataDefect { superseded: Vec<ClaimId> }, FalseAlarmLogged { note: DocRef } }
+  ```
+  Armed → Alarmed when the monitor crosses its level below; → Open by `forecast investigate open` (any principal,
+  idempotent per key; agents add probes); → Closed only by a Human act carrying a `Disposition`, an Agent close
+  refusing with P4's FFOREST-REF-304 (exit 7); → Rearmed, which increments `epoch` and restarts the monitor at
+  wealth 1 on blocks closing after the close, the old path kept immutable. `HypothesisAdded` moves prior weight
+  from the catch-all, by default half its excess, debit = (h₀ − 0.05)/2; a declared debit leaving h₀ < 0.05
+  refuses with 490, never renormalized (KAT: h₀ 3/20 → 1/10). No silent retrain: `Recalibrated` adds a visible
+  `Correction` claim, scored under `SegmentKey.correction = Corrected` apart from the raw segment (§10.8).
+  `epoch` counts rearms; `CaseId`, `ProbeRef` and `MemberId` are typed ids (§12.4).
@@ §12.4 RecordKind @@
-    pub kind: RecordKind,   // ClaimCommit | Supersede | Registration | Resolution | HumanAct | Witness | Amend,
-                            // or a kind the cell's owner registers (the sealer's, P4 §27)
+    pub kind: RecordKind,   // ClaimCommit | Supersede | Registration | Resolution | HumanAct | Witness | Amend
+                            // | Investigation | Settlement (§10.6), or a kind the cell's owner registers (P4 §27)
````

### C6. Monitor specifications (probe #8, BD-274)

**Problem.**
- **BlockPair's `down` arm.** It is unparameterized. Built at m instead of 1 − m it never bets, so it silently
  disables the two-sided alarm (KAT below).
- **The bet's formula.** The plug-in and the variance floor are cited by line number only.
- **Missing defaults and specs.** None is given for:
  - LossSpan;
  - the Race alarm;
  - the Aoa DI and its threshold;
  - Staleness max_age;
  - the Conformal minimum and its refusal ("applies only where strata are exchangeable" has no code);
  - range normalization.

**Fix.**
- Add a two-line spec per monitor, with values:
  - Aoa uses Meyer and Pebesma's dissimilarity index, with the training CV's upper whisker as threshold.
  - Staleness max_age = cadence + the upper lag from P5B's `ResolverSourceSpec`.
  - Conformal min_calibration = 19, the least n with a finite 95% split-conformal band, since k = ⌈(n + 1)(1 − α)⌉
    ≤ n needs n ≥ 19.
  - 237 NonExchangeableStrata is new.
- KATs (DERIVATION; `p2_r3_checks.py`):
  - coverage of 0.5 every block at nominal 0.8 reaches e = 100 at block 32 (26.5 at 24);
  - TTPT max_age = 61 + 88 = 149 d, and LDAF = 92 + 150 = 242 d.

````diff
@@ §10.6 types @@
-pub struct BlockPair { m: Ratio, up: BettingEProcess, down: BettingEProcess }  // e = (up(x) + down(1 − x)) / 2
+pub struct BlockPair { m: Ratio, up: BettingEProcess /* H₀ mean ≤ m on x */,
+    down: BettingEProcess /* H₀ mean ≤ 1 − m on 1 − x */ }   // e = (up + down)/2, valid under any dependence
+pub struct LossSpan(f64);   // s > 0, frozen at registration: |d| ≤ s, race x = (d̄/s + 1)/2; outside refuses 231
 pub struct ResolutionOrder { lane: LaneId, blocks: Vec<SnapshotId> }
-pub enum Monitor { Coverage { level: Ratio, e: BlockPair }, Race(PairwiseRace), Cusum { k: f64, h: f64 },
-    SequentialPit { order: ResolutionOrder, loc: BlockPair, disp: BlockPair },
-    Aoa { di: f64, threshold: f64 }, Staleness { max_age: Days }, Conformal(MondrianConformal) }
+pub enum Monitor { Coverage { level: Ratio, e: BlockPair }, Race(PairwiseRace), Cusum { k: f64, h: f64 },
+    SequentialPit { order: ResolutionOrder, loc: BlockPair, disp: BlockPair },
+    Aoa { di: f64, threshold: f64, train: Digest32 }, Staleness { max_age: Days }, Conformal(MondrianConformal) }
@@ §10.6 scores @@
-- **Scores.** CRPS (range-normalized for races) for bids, stumpage and growth, with PIT histograms and 50/80/95%
+- **Scores.** CRPS (for races ÷ the registered outcome-support width, so each score lies in [0, 1] and s = 1 covers
+  every d; a tighter registered span gains power at the risk of 231) for bids, stumpage and growth, with PIT
+  histograms and 50/80/95%
   coverage; interval score for quantile bands; Brier for events, the exact log score as a diagnostic only (a floor
@@ §10.6 monitors @@
-- **Monitors** come from the lifted `fs-eproc` crate (X2 A-15): `BettingEProcess` (`src/lib.rs:60`; H₀ mean ≤ m on
-  x ∈ [0, 1], predictable bet λ = clip((μ̂ − m)/σ̂², 0, 0.5/max(m, 1 − m)), wealth × (1 + λ(x − m))),
-  `PairwiseRace` (`:171`) and `MondrianConformal` (`src/hardening.rs:30`), each updated once per block
-  (ADR-FCST-04); `Conformal` applies only where strata are exchangeable.
+- **Monitors** come from the lifted `fs-eproc` crate (X2 A-15), each updated once per block (ADR-FCST-04):
+  - `BettingEProcess` (`src/lib.rs:60`): H₀ mean ≤ m on x ∈ [0, 1]; after n updates μ̂ = (Σx + m)/(n + 1) and
+    σ̂² = max((Σx² + m²)/(n + 1) − μ̂², 10⁻⁴); bet λ = clip((μ̂ − m)/σ̂², 0, 0.5/max(m, 1 − m)); wealth × (1 +
+    λ(x − m)). The first bet is 0, and one factor is at most 1.5 at m = ½.
+  - `BlockPair`: `up` at m on x and `down` at 1 − m on 1 − x; their average is an e-process under any dependence.
+    KAT: at nominal 0.8 and coverage 0.5 every block, e reaches 100 at block 32; a `down` built at m never bets.
+  - `PairwiseRace` (`:171`): one block's mean losses, x = (d̄/s + 1)/2 with d̄ = mean S(B) − S(F) and s the
+    `LossSpan`, a one-sided bet at m = ½; |d̄| > s refuses 231. It alarms at 1/α (100) as a monitor, 1/α_i in a gate.
+  - `Aoa`: di = the minimum importance-weighted standardized distance from the predictors to the training set ÷
+    the training set's mean pairwise distance; threshold = Q75 + 1.5 IQR of its cross-validated di (Meyer and
+    Pebesma 2021 [U]). di > threshold, or a transfer with no registered `train`, fires G-AOA (212).
+  - `Staleness`: max_age = the source's cadence + the upper `expected_lag_days` of P5B's `ResolverSourceSpec`; no
+    new first-publication snapshot within it makes the stream and its dependants `stale` (TTPT 149 d, LDAF 242 d).
+  - `MondrianConformal` (`src/hardening.rs:30`): per stratum the half-width is the k-th smallest of n residuals,
+    k = ⌈(n + 1)(1 − α)⌉, infinite when k > n; min_calibration = 19, the least n with a finite 95% band, and a
+    stratum below it maps to 213. Strata not registered exchangeable, or whose lifted `DriftMonitor` rejects
+    exchangeability at α = 0.01, refuse with 237 NonExchangeableStrata (exit 3).
````

### C7. SegmentKey, the Calibrated rule, `valid.lo` and the resolver rename

**Problem.**
- **SegmentKey is a tuple in prose only.** The probe asks for a struct with `correction`. BD-065 says six fields.
- **`CalibrationFlag::Calibrated { n_eff }` has no threshold.** BD-345 invents 35.
- **INV-FCST-1 names a field that does not exist.** It reads `valid.start`, but the stamp's `Interval` has `lo` and
  `hi`.
- **P5B renamed the spec.** It is now `ResolverSourceSpec` (plan:7888).

**Fix.** The Calibrated threshold is 34 settled blocks, the n from which §10.5's exact-binomial coverage alarm has
power ≥ 0.83 for every larger n. A segment with fewer blocks cannot have shown an 80% → 58% slip absent (DERIVATION;
`p2_r3_checks.py`: n = 33 gives 0.796 and n = 34 gives 0.833).

````diff
@@ §10.6 ForecastRecord @@
-    pub vintage: OutcomeVintageRule,            // copied from P5B ForecastStreamSpec at registration
+    pub vintage: OutcomeVintageRule,            // copied from P5B ResolverSourceSpec at registration
@@ §10.8 invariants @@
 - **INV-FCST-1.** A score counts toward a gate only if its receipt's `at.hi` is below the outcome's `available.lo`,
-  and in the strict rule below `valid.start`; the scored vintage moves neither cutoff (INV-P4).
+  and in the strict rule below `valid.lo`; the scored vintage moves neither cutoff (INV-P4).
@@ INV-FCST-5 @@
-- **INV-FCST-5.** Scores are never pooled across authors; a segment is (family, estimand, lane, region, horizon,
-  author).
+- **INV-FCST-5.** Scores are never pooled across authors; a segment is a `SegmentKey` (`fforest-verify::forecast`)
+  `{ family: FamilyKind, estimand: MeasurandId, lane: LaneId, region: RegionId, horizon: Days, author: Principal,
+  correction: CorrectionTag }`, with `CorrectionTag = Raw | Corrected { correction: ClaimId }`.
@@ INV-FCST-7 @@
 - **INV-FCST-7.** Gate eligibility and `CalibrationFlag` are computed from the receipt, study and lane power (NL-8).
+  `Calibrated { n_eff }` needs n_eff ≥ 34 settled blocks in the current monitor epoch with no monitor alarmed and
+  no case open (below 34 even a fixed-n test finds an 80% → 58% slip with power < 0.83, §10.5); a live alarm or
+  open case gives `Miscalibrated` until a Human close rearms; otherwise `Uncalibrated`.
````

### C8. Settlement: one batch verb and a receipt (probe #7, BD-432)

**Problem.**
- **No batch entry point.** INTEGRATION 42 rules that P5B's campaign settlement (BD-432) runs through WP-08's scorer,
  with no second scorer. The plan names no batch entry point and no settlement record, so BD-432's "byte-identical
  digest" has nothing to digest.

**Fix.**
- `fforest forecast score --lane <l>` is the batch. It is the existing `forecast score` verb with a flag, not a new
  or renamed verb.
- It commits one `SettlementReceipt` per closed block.
- KAT: the first block's bet is 0 (μ̂ = m), so `log_e` = 0. The missing-slot KAT gives x = 0.4.

````diff
@@ §10.6 types @@
 pub struct Resolution { question: QuestionId, snapshot: SnapshotId /* FMT-SNAP-1 */, outcome: ClaimId,
     conditional: Option<ClaimId> /* price, AwardPriced only */, kind: ResolutionKind }  // First | Restated(n) | Void
+pub struct SettlementReceipt { lane: LaneId, block: SnapshotId, segment: SegmentKey, roster: Digest32, slots: u32,
+    missing: u32, d_mean: f64, x: f64, lambda: f64, log_e: f64, monitors: Vec<(MonitorKey, f64)> }  // one per block
@@ §10.7 step 3 @@
 3. **Score** per author and segment, one update per block over the frozen roster (ADR-FCST-04), run monitors, and
-   publish e-process paths and block counts rather than p-values.
+   publish e-process paths and block counts rather than p-values. Settlement is one batch, `fforest forecast score
+   --lane <l>`: per closed block it resolves from mirrored snapshots, scores through `fforest-verify::scores`,
+   advances each monitor once and commits a `SettlementReceipt` (`RecordKind::Settlement`); P5B's campaign runner
+   (§33.9) calls it and holds no scorer. KAT: a first block has λ = 0, so `log_e` = 0; a re-run on the same
+   snapshots gives a byte-identical receipt digest.
@@ §10.9 verb table @@
-| `fforest forecast due\|resolve\|score\|ledger\|lanes` | Due list; resolution; author scores; blocks, n_req, date |
+| `fforest forecast due\|resolve\|score [--lane <l>]\|ledger\|lanes` | Due list; resolution; author scores or one lane's settlement batch; blocks, n_req, date |
````

### C9. Envelope epistemic types, decision-grade rule and no-claim registries (probe #12, BD-052)

**Problem.**
- **Undefined types.** The `Epistemic` struct uses `UuKind`, `CalibKind`, `FamilyKind`, `CeilingId` and `Reason`
  without defining them. §29.6's example shows "M1", "world_not_real", "FlipMargin", "Uncalibrated" and "World".
- **An empty `data` is decision-grade.** The rule is vacuously true over no claims.
- **NotCalibratable's status is unclear.** It is admitted silently.
- **The provenance struct has the wrong cite.** It is defined in P5B §33.4, not §33.7.
- **Two registries have no file.** The allowlist and the templates are "registered" with no file name, so App H.1
  cannot list them (INTEGRATION 42).

**Fix.**
- Make the enums payload-free mirrors of the claim types.
- Require non-empty `data`.
- Admit NotCalibratable only with a FlipMargin term. A RefClass ε or a catch-all presumes an error record that could
  calibrate the claim, so pairing either with NotCalibratable is incoherent. Counterfactuals carry FlipMargin by
  default (§7.4).
- Name both registries.

````diff
@@ §11.4 Epistemic @@
-pub struct Epistemic { decision_grade: bool, active_claim_ceiling: CeilingId, non_decision_reasons: Vec<Reason>,
+pub struct Epistemic { decision_grade: bool, active_claim_ceiling: CeilingId,
+    non_decision_reasons: Vec<NonDecisionReason>,
     weakest_class: EvidenceClass, weakest_color: Color, states: Vec<KnowledgeState>, uu: Vec<UuKind>,
     calibration: Vec<CalibKind>, families: Vec<FamilyKind>, absence: Vec<AbsenceClass>,
-    provenance: DataLaneProvenance }          // P5B §33.7
+    provenance: DataLaneProvenance }          // struct: P5B §33.4; its six fields: §33.7
 pub struct NextAction { cmd: CommandRef, why: String, requires: Requires, destructive: bool,
     requires_input: Vec<InputNeed> }          // requires: None | Human | Mandate
+pub enum UuKind { RefClass, CatchAll, FlipMargin, NotDecisionRelevant }         // `UuTerm` without payload
+pub enum CalibKind { Calibrated, Uncalibrated, Miscalibrated, HindcastOnly, NotCalibratable }
+pub enum FamilyKind { World, Contract, Counterfactual }                        // `MeasurandFamily` without payload
+pub struct CeilingId(String);                // a `registries/claim_ceiling.toml` row id, such as "M1"
+pub enum NonDecisionReason { WorldNotReal, EmptyData, StateNotUsable, UuMissing, ClassTooWeak,
+    CalibrationInadmissible, AboveCeiling }  // serialized snake_case ("world_not_real"), one per failure
@@ §11.4 computed fields @@
-is true only when the world is Real and every claim in `data` is `known` or `estimated`, has an admissible UU term,
-a class above `Assumed`, a calibration flag other than `Uncalibrated`, `Miscalibrated` or `HindcastOnly`, and lies
+is true only when the world is Real, `data` holds at least one claim, and every claim in it is `known` or
+`estimated`, has an admissible UU term, a class above `Assumed`, a calibration flag other than `Uncalibrated`,
+`Miscalibrated` or `HindcastOnly` (`NotCalibratable` only with a `FlipMargin` term), and lies
@@ §11.5 G-NOCLAIM-1 scope @@
-    system-authored narrative and summary text only. System prose comes from registered templates, linted at
-    build time and again as rendered text. "Implies" is
+    system-authored narrative and summary text only. System prose comes from templates registered in
+    `registries/prose_templates.toml` (verb, template id, text digest), linted at build time and again as
+    rendered text. "Implies" is
@@ §11.5 G-NOCLAIM-1 exempt @@
-    technical phrases from a registered allowlist, each naming its technical object ("digest verified", "replay
-    matched"). An allowlisted phrase never has a stand, credit, plan or person as its subject.
+    technical phrases from `registries/noclaim_allowlist.toml` (rows: `phrase`, `technical_object`, `rationale`),
+    each naming its technical object ("digest verified", "replay matched"). An allowlisted phrase never has a
+    stand, credit, plan or person as its subject.
````

### C10. ADR-FCST-06's prospective exclusion test, and the weight rule (probe #5, BD-200 §10.3 side)

**Problem.**
- **The exclusion test is undefined.** P3B's market families (BD-200, BD-206) exclude a member only by "§10.3's
  registered prospective exclusion", but ADR-FCST-06 gives neither the test nor the e-value.
- **Indeterminate slots have no rule.**
- **The Why is fused with the rejection.**
- **§10.7 step 4's weight update is undefined.** BD-286 cannot be built.

**Fix.**
- Use one one-sided bet per class at m = ½ on the sign-mismatch indicator: H₀ says the class predicts signs at
  least as well as a coin.
- An Indeterminate slot contributes factor 1.
- Exclude at e ≥ K/0.05 over the K classes tested together (a union bound over K e-processes, so P(any wrong
  exclusion) ≤ 0.05). K = 5 gives 100, which needs at least 13 consecutive informative mismatches, since the first
  bet is 0 and each factor is ≤ 1.5 (DERIVATION; `p2_r3_checks.py`).
- Weights use exponential weighting on settled range-normalized scores with η = 1 (DESIGN). KAT: two members at ½,
  with A worse by 0.05 a block over 40 blocks, gives w_A = 1/(1 + e²) = 0.119.

````diff
@@ §10.3 ADR-FCST-06 @@
 - **ADR-FCST-06. The honesty loop prunes only on prospective evidence.** A gym class leaves the family only when
-  registered prospective forecasts refute its observable prediction at a pre-registered e-value; a vintage-pinned
-  hindcast may lower its discovery weight but never removes it; indistinguishable classes stay (B3:416). Why and
-  rejected: a hindcast on public history is not register-before-resolve evidence (X1 A6).
+  registered prospective forecasts refute its observable prediction at a pre-registered e-value: per class, a
+  one-sided `BettingEProcess` at m = ½ on x_j = 1 when registered slot j's observed sign contradicts the class's
+  predicted sign and 0 when it agrees; an `Indeterminate` slot (move below the registered materiality, or sign
+  unknown) contributes factor 1. A class is excluded when e ≥ K/0.05 for the K classes tested together (K = 5:
+  100, at least 13 consecutive informative mismatches). A vintage-pinned hindcast may lower its discovery weight
+  but never removes it; indistinguishable classes stay (B3:416). Why: a class is a hypothesis about the world the
+  gym may be in, and removing it on weak or retrospective evidence shrinks the family toward what history happened
+  to show, so "robust across family F" would overstate robustness. A pre-registered e-value bounds the chance of
+  any wrong exclusion at 0.05 over the K tested, whatever the stopping time; weights are reversible, removal is
+  not. Rejected: pruning on hindcasts (public history is not register-before-resolve evidence; X1 A6); a fixed
+  mismatch count (a single mismatch has probability ½ under a coin-flip class).
@@ §10.7 step 4 @@
-4. **Feed the gym.** A family member that loses on a powered lane loses weight; a class is removed only under
+4. **Feed the gym.** A family member that loses on a powered lane loses weight, w_j ∝ w_j⁰ · exp(−Σ_b S_j,b) over
+   its settled range-normalized scores (η = 1, DESIGN; KAT: 0.05 worse a block for 40 blocks takes ½ to 0.119),
+   never to zero; a class is removed only under
    ADR-FCST-06. Until then claims read "robust across family F at digest d" (B3:68).
````

### C11. GATE-CAL-01: the foil leg is part of the pass

**Problem.**
- **The stated pass probability omits the foil.** The gate passes only when all three challenges have S in band
  *and* S′ ≤ 258. The stated "0.953 jointly" covers the stack alone.
- **With the foil at its stated 0.65,** the whole gate passes with only (0.984 × 0.976)³ = 0.886. It is 0.950 at a
  foil of 0.62 and 0.798 at 0.66 (DERIVATION; `p2_r3_checks.py`).
- **The ≥ 0.95 design target is unmet.**

**Fix.**
- Raise R to 500. The band becomes [375, 425] and the foil cut S′ ≤ 349.
- The whole gate then passes with 0.957 at a foil of 0.65 and 0.987 at 0.62. The stack's null pass is 0.0077 at
  μ = 0.70. Every R from 488 to 600 gives ≥ 0.95.
- The cost rises from 3,110 to 3,500 worlds: 41.8 core-h against 37.1, or 70 min on 36 cores.

The alternative is to keep R = 370 and state 0.886. That keeps a design target the gate cannot meet.

````diff
@@ §10.9 GATE-CAL-01 @@
-  closure) the sealer runs R = 370 independent 24-period worlds, alarm onset fixed at period 13. Per world it draws
+  closure) the sealer runs R = 500 independent 24-period worlds, alarm onset fixed at period 13. Per world it draws
   one hidden slot J uniformly from slots 13–24: I = 1 if the layered stack's 80% interval covers at J, and I′ the
-  same for the single-global-posterior foil. A challenge passes when S = ΣI ∈ [278, 314] (0.75R–0.85R) and
-  S′ ≤ 258 (< 0.70R); the gate passes when all three do. Every slot's coverage, the paired gap S − S′ and the
+  same for the single-global-posterior foil. A challenge passes when S = ΣI ∈ [375, 425] (0.75R–0.85R) and
+  S′ ≤ 349 (< 0.70R); the gate passes when all three do. Every slot's coverage, the paired gap S − S′ and the
@@ Why one slot @@
-    valid bound. Joint P(pass) ≥ 0.95 at μ = 0.80 (0.983 per challenge) with P(pass | 0.70) ≤ 0.05 needs R ≥ 368,
-    against 612 (KL-Chernoff) and 955 (Hoeffding on world means). At R = 370: 0.984 per challenge, 0.953 jointly,
-    0.017 at μ = 0.70; a foil at coverage 0.65 shows S′ < 0.70R with probability 0.976 (DERIVATION; `python3 -I
-    planning/repro/cal_gates.py`).
+    valid bound. For the stack alone, joint P(pass) ≥ 0.95 at μ = 0.80 (0.983 per challenge) with P(pass | 0.70)
+    ≤ 0.05 needs R ≥ 368, against 612 (KL-Chernoff) and 955 (Hoeffding on world means), and R = 370 gives 0.984,
+    0.953 jointly and 0.017 at μ = 0.70 (`python3 -I planning/repro/cal_gates.py`). The foil leg is part of the
+    pass: at R = 370 a foil at coverage 0.65 meets S′ < 0.70R with probability 0.976, so the whole gate passes
+    with only 0.886 (0.950 at a foil of 0.62, 0.798 at 0.66). R = 500 gives 0.957 with the foil at 0.65, 0.987 at
+    0.62 and 0.0077 at μ = 0.70; every R from 488 to 600 gives ≥ 0.95 (DERIVATION; `python3 -I
+    planning/repro/p2_r3_checks.py`).
@@ Cost @@
-  - **Cost.** 3 × 370 + 2,000 (GATE-CAL-02) = 3,110 worlds × 10 arm-equivalents (ASSUMED; truth, foil and an
-    8-member stack over 24 of P4 §27.14's 43 periods is 5.6) × 4.30 core-s ≈ 37 core-h, 62 min on 36 cores.
+  - **Cost.** 3 × 500 + 2,000 (GATE-CAL-02) = 3,500 worlds × 10 arm-equivalents (ASSUMED; truth, foil and an
+    8-member stack over 24 of P4 §27.14's 43 periods is 5.6) × 4.30 core-s ≈ 42 core-h, 70 min on 36 cores.
````

### C12. The conflict law (the reconciliation hop bound)

**Problem.**
- **No tolerance is defined.** `conflicted` means sources "disagree beyond tolerance", 215 opens a reconciliation,
  and P3B's §17 hop bound cites P2. None of them says what the tolerance is.

**Fix.**
- Conflict when |a − b| > h_a + h_b. That holds under any dependence.
- Use RSS only when the error models are registered independent.
- Exact and Contract quantities conflict on any difference after rounding.
- An Assertion counts h = 0, which is ADR-CLAIM-05's existing rule.

KAT (DERIVATION; `p2_r3_checks.py`): a 1,000 t lot at ±3% and ±4% conflicts beyond 70 t (RSS 50 t). An honest
independent pair falsely conflicts 0.61% of the time under the sum and 5.0% under RSS.

````diff
@@ §7.4 knowledge states @@
-(C055/C056); `conflicted` means cruise, harvester head and scale disagree beyond tolerance; `indeterminate` means a
+(C055/C056); `conflicted` means two claims on one measurand, support and time break the conflict law below (cruise,
+harvester head and scale, say); `indeterminate` means a
 decision's sign depends on an unresolved band (B2:408). Where the state is not `known` or `estimated`, renderers
 show the state instead of a number (G-EXEC).
+
+**Conflict law.** Claims a and b conflict when |a − b| > h_a + h_b, h being each 95% half-width; the sum holds
+under any dependence, and √(h_a² + h_b²) replaces it only when their error models are registered independent. An
+`Assertion` counts h = 0 (ADR-CLAIM-05). Exact and Contract quantities conflict on any difference after declared
+rounding. A conflict opens 215, and §17's hop bound is this law per hop. KAT: a 1,000 t lot at ±3% and ±4%
+conflicts beyond 70 t (50 t if independent); an honest independent pair falsely conflicts in 0.6% of cases under
+the sum and 5% under the root sum of squares (DERIVATION; `planning/repro/p2_r3_checks.py`).
````

### C13. Writer epoch fencing, stated in the plan, with 238

**Problem.**
- **The fencing algorithm is outside the plan.** ADR-LEDGER-01 and INV-LEDGER-2 fence writers "as in mining §26.3
  (PO-BED-1, mining:6082)", so BD-062 cannot be built from the plan.
- **No refusal code exists** for a fenced batch.
- **ADR-LEDGER-01's Why is a pointer** ("E031").

**Fix.**
- State the algorithm in three sentences: lease by epoch bump under an exclusive lock, batches carry the epoch, and
  a lower epoch refuses.
- Add 238 WriterFenced (exit 6): stale state, so the writer reopens rather than retrying blind.
- Give the Why.

````diff
@@ §12.3 ADR-LEDGER-01 @@
 - **ADR-LEDGER-01. One authority mechanism; databases are projections.** Cells at M0–M2: `CELL-EVID`, `CELL-CLAIM`,
   `CELL-FCST`, `CELL-PLAN` (§26), `CELL-EFFECT` (§28), `CELL-QUAR` and `CELL-GYM`, which only `fforest-sealer`
-  writes. One writer per cell per epoch, fenced as in mining §26.3 (PO-BED-1, mining:6082). Why: E031, and a single
-  node needs no sync before Shadow or Real deployments. Rejected: fsqlite or another database as authority (E031).
+  writes. One writer per cell per epoch: a writer opens a cell by committing a `CommittedHead` with epoch e + 1
+  under an exclusive lock on the head file, every batch carries its epoch, and a batch below the head's epoch
+  refuses with 238 WriterFenced (exit 6), so a paused old writer can never append after a new one opens. Why: a
+  database as authority lets a projection bug rewrite history, while an append-only ledger with a CAS makes every
+  answer reproducible from an anchor and every projection rebuildable (E031). A single node needs no consensus
+  before Shadow or Real deployments, so single-writer cells suffice. Rejected: fsqlite or another database as
+  authority (its state cannot be replayed to an anchor or checked by hash chain; E031).
@@ §12.5 @@
-- **INV-LEDGER-2.** Each cell has one writer per epoch; lower-epoch batches are refused (mining PO-BED-1).
+- **INV-LEDGER-2.** Each cell has one writer per epoch; lower-epoch batches are refused with 238 (ADR-LEDGER-01).
@@ §12.5 guards @@
-| G-LEDGER | A commit cites an id unresolvable at its anchor, lacks a principal, or fails a digest | 217; 235; 218 |
+| G-LEDGER | A commit cites an id unresolvable at its anchor, lacks a principal, fails a digest or is fenced | 217; 235; 218; 238 |
@@ §12.5 refusal text @@
 217 DanglingReference (exit 6) and 218 DigestMismatch (exit 8) are never repaired in place; 235 (exit 3) names the
-record kind; 220 asks for a re-run in the required class or stored outputs. Also: 214 StaleBasis (exit 6; recompute
+record kind; 238 WriterFenced (exit 6) names the current epoch, and the fenced writer reopens the cell, never
+retrying the batch; 220 asks for a re-run in the required class or stored outputs. Also: 214 StaleBasis (exit 6; recompute
````

### C14. Codes 237–239 allocated and mapped

**Problem.**
- **Three conditions have no code:**
  - non-exchangeable Conformal strata (probe #8);
  - a fenced writer (C13);
  - a point forecast. BD-277 refuses it "in a unit test", with no code.

**Fix.**
- Allocate 237–239 from P2's free block.
- Update the in-use list and the exit mapping (238 → exit 6). The other two follow the exit-3 default.
- App I and BD-040 follow (§3.2, §4).

````diff
@@ §10.6 ForecastRecord @@
-    pub support: Support, pub dist: Representation,           // cluster id inside support; never a point
+    pub support: Support, pub dist: Representation,           // cluster id inside support; a point refuses 239
@@ §10.8 also @@
-`--author`); 231 ScoreOutsideLossSpan (declare a covering span before resolution); 232 HandEnteredCalibration. 221
+`--author`); 231 ScoreOutsideLossSpan (declare a covering span before resolution); 232 HandEnteredCalibration;
+239 PointForecast (a point or zero-width `dist`; register a distribution). 221
@@ §11.3 ADR-GUARD-02 @@
-- **ADR-GUARD-02. Part II's codes are 101–122, 157–159, 201–249 and 490–499.** In use: 101–111, 113–122, 210–236
-  and 490–492; free: 112, 157–159, 201–209, 237–249 and 493–499. Other parts hold 123–129 (P3C), 130–156 (P3A),
+- **ADR-GUARD-02. Part II's codes are 101–122, 157–159, 201–249 and 490–499.** In use: 101–111, 113–122, 210–239
+  and 490–492; free: 112, 157–159, 201–209, 240–249 and 493–499. Other parts hold 123–129 (P3C), 130–156 (P3A),
@@ §11.4 exit mapping @@
-except 110 (2), 214, 217, 223 (6) and 101, 218, 219, 233 (8); missing files are exit 5 (§33). A condition another
+except 110 (2), 214, 217, 223, 238 (6) and 101, 218, 219, 233 (8); missing files are exit 5 (§33). A condition another
````

### C15. ADR-CLAIM-06 gets a real Why (probe)

**Problem.**
- **The Why is two clauses and two pointers.** The "one posterior" rejection points to mining:791 with no reason.

**Fix.** Four sentences: what fails, how each layer fails visibly, why §27 needs member identity, and an inline reason
per rejection.

````diff
@@ §7.3 ADR-CLAIM-06 @@
-- **ADR-CLAIM-06. A layered epistemic stack, not one posterior** (mining §9.2). Why: under misspecification one
-  posterior concentrates on the nearest wrong model (mining:795; Grünwald and van Ommen 2017), and §27 needs model
-  identity explicit. Rejected: one posterior (mining:791); credal sets as storage (no decision rule; kept as ε).
+- **ADR-CLAIM-06. A layered epistemic stack, not one posterior** (§7.4 layered stack). Why: under misspecification
+  one Bayesian posterior concentrates on the KL-nearest wrong model and reports shrinking uncertainty while its
+  predictions stay biased (Grünwald and van Ommen 2017), the failure GATE-CAL-01's foil is built to show.
+  Separate layers fail visibly instead: tempered member posteriors (L1) widen when a member fits poorly, stacking
+  with a floored catch-all (L2) keeps weight on "none of these", corrections (L3) score apart and the monitors
+  (L5) alarm on the realized record. §27 also needs model identity explicit, so a sealed world can be scored and
+  pruned per member. Rejected: one posterior (it hides misspecification and leaves no per-member record to prune);
+  credal sets as storage (they bound but give no decision rule; kept as the ε form of the UU term).
````

### C16. The A2 likelihood and `DecayLaw` (BD-047)

**Problem.**
- **The A2 likelihood is undefined.** It enters as "penalty scaled by q, decaying".
- **`DecayLaw` has no definition.** NL-11 and OPEN-CLAIM-1 rely on it.

**Fix.**
- The likelihood of finding nothing is 1 − q·g(t) if present and 1 if absent.
- `g` comes from `DecayLaw`, with OPEN-CLAIM-1's default step.
- KAT (DERIVATION; `p2_r3_checks.py`): q = 0.8 and a prior of 0.3 give a posterior of 0.06/0.76 = 3/38.

````diff
@@ §7.4 absence table @@
-| A2 Sensitive, nothing found | Penalty scaled by q, decaying | `estimated` | Last season's ground beetle survey |
+| A2 Sensitive, nothing found | 1 − q·g(t) if present, 1 if absent | `estimated` | Last season's ground beetle survey |
@@ §7.4 A2 rule @@
 An A2 negative needs the survey's registered detection probability q for the agent to reach q_min = 0.5 (DESIGN
-default; a survey card may raise it); below it the negative is A1.
+default; a survey card may raise it); below it the negative is A1. It enters as the likelihood of finding nothing,
+1 − q·g(t) if the agent is present and 1 if absent, g being the survey's `DecayLaw` weight: 1 at `observed`, falling
+to 0, when the negative becomes A1 (NL-11). `DecayLaw = StepAfterSeasons(u8) | LinearToZero(Days)`, by default
+`StepAfterSeasons(1)` on the site's `GrowthCalendar` (OPEN-CLAIM-1). KAT: q = 0.8 and prior 0.3 give a posterior
+of 3/38 ≈ 0.079 (DERIVATION; `planning/repro/p2_r3_checks.py`).
````

### C17. PhiloxKey with fields, and Principal's home (the carry-forward)

**Problem.**
- **PhiloxKey has no fields.** P5A §30.8's `KernelCtl` carries `seed: PhiloxKey`, and BD-041 builds it.
- **Its derivation is open.** ADR-DET-02 names the identity tuple but not how it becomes a key.
- **Principal has no home.** C4 needs it in core.

**Fix.**
- Make `PhiloxKey` field-for-field the lifted `fs-rand` `StreamKey`: `seed: u64`, `kernel: u32`, `tile: u32`. Its
  draw i is Philox4x32-10 at counter (i_lo, i_hi, tile, kernel) under key (seed_lo, seed_hi), so the lift needs no
  wrapper.
- Fill it from BLAKE3 over the identity tuple. That gives 96 bits of identity per kernel, so collisions are
  negligible below 2³² streams.

````diff
@@ §12.4 types @@
     Baseline { id: BaselineId } }
+pub struct PhiloxKey { pub seed: u64, pub kernel: u32, pub tile: u32 }   // = lifted `fs-rand` StreamKey
@@ §12.4 KernelCtl @@
 `KernelCtl` (seed, `now`, budget, admitted class, cancel probe) is P5A §30.8's.
+`PhiloxKey` (`fforest-core::rand`) takes `seed` and `tile` from the first 12 bytes, little-endian, of BLAKE3
+`derive_key("FFOREST-PHILOX-1")` over the canonical ADR-DET-02 identity tuple, and `kernel` from the kernel's
+`registries/kernels.toml` id; draw i is Philox4x32-10 at counter (i mod 2³², ⌊i/2³²⌋, tile, kernel) under key
+(seed mod 2³², ⌊seed/2³²⌋), the lifted `Stream::at`. BD-041 pins one golden draw. `Principal` lives in
+`fforest-core::ids`, so `fforest-claim` names an origin without depending on the ledger.
````

### C18. The FMT-CLAIM-1 fan-in bound has a value

**Problem.** "Past FMT-CLAIM-1's fan-in bound" has no number, so BD-044 cannot test it.

**Fix.** Set the bound at 64 direct inputs (DESIGN), which is 2,112 B of inline edges at 33 B each (DERIVATION;
`p2_r3_checks.py`). A plot-based stand total with hundreds of plots then cites a CAS set. Typical derivations stay
inline.

````diff
@@ §7.4 provenance @@
 transform reference (code rev, parameter digest, seed plan); human-act ids and `DocRef`s. Past FMT-CLAIM-1's fan-in
-bound, inputs move to a CAS-stored sorted id set cited by digest, so a claim's size is independent of its depth.
+bound of 64 direct inputs (2,112 B of inline edges at 33 B each; DESIGN), inputs move to a CAS-stored sorted id set
+cited by digest, so a claim's size is independent of its depth and breadth.
````

### C19. The ADR Why sweep

Text is in §3.1. It replaces each failing ADR's text from "Why:" to the end of the item. Net bytes are summed there.

### C20. Three undefined gate terms

**Problem.**
- **BD-296: "a selection-sensitivity check".** It has no definition.
- **BD-290: "too thin to forecast bids".** It has no threshold.
- **BD-295: "control replay".** It is undefined, and "> 1 false alarm per lane per quarter" is unattainable by valid
  monitors, so it is not a usable trigger.

**Fix.**
- **Selection sensitivity:** best and worst cohort bounds, reusing §10.6's existing bounds.
- **"Too thin":** a DESIGN default count over archived pre-sale packages.
- **Control replay:** GATE-CAL-02's 2,000 null worlds on a real lane's calendar, with GATE-CAL-02's own bar of 83.
  This adds no new number.

````diff
@@ §10.9 GATE-FCST-02 @@
   registered under the availability rule before publication; at publication the resolution rate and a
-  selection-sensitivity check are reported (C057, C12).
+  selection-sensitivity check are reported: the cohort's mean score with every unresolved due plot at its best and
+  at its worst bound (§10.6), and whether d̄ keeps its sign between them (C057, C12).
@@ §10.9 KILL-FCST-2 @@
-- **KILL-FCST-2 (end of M0).** If WA DNR and BCTS pre-sale information is too thin to forecast bids
-  (IDEA_WIZARD_30_5_15.md:403), the auction lane forecasts bids conditional on the published appraisal, or closes;
+- **KILL-FCST-2 (end of M0).** If WA DNR and BCTS pre-sale information is too thin to forecast bids (DESIGN
+  default: under half of either agency's last 100 archived pre-sale packages give cruise volume by species or
+  grade; IDEA_WIZARD_30_5_15.md:403), the auction lane forecasts bids conditional on the published appraisal, or closes;
@@ §10.9 KILL-CAL-1 @@
-- **KILL-CAL-1.** Monitors raising > 1 false alarm per lane per quarter in control replay → re-specify the resolution
-  support; CUSUM alone covers fast shifts (mining KILL-PLUMB-6 pattern).
+- **KILL-CAL-1.** Control replay runs GATE-CAL-02's 2,000 null worlds through one real lane's block calendar, roster
+  sizes and missingness; if more than 83 alarm (GATE-CAL-02's bar) → re-specify that lane's resolution support;
+  CUSUM alone covers fast shifts (mining KILL-PLUMB-6 pattern).
````

## 3. Sweep tables

### 3.1 ADRs (36 checked; 33 fail, 1 partial, 2 pass)

| ADR | Defect | Proposed text (replaces from "Why:" to the end of the item) |
|---|---|---|
| ADR-CLAIM-01 | Why is a list of additions, not reasons | Why: mining's Claim already carries support, provenance, class and authority with tested guards (E018), so a new type would re-derive solved work. Forestry fails in five further ways, each closed by one field: a Sim or Shadow number satisfying a Real guard (`world`, absorbing; INV-P3), two methods under one name (`measurand`; "Method = measurand", R2:170), a rule output read as a fact (`family`), a negative survey read as absence (`absence`), and a replayed number claimed above its certificate's class (`determinism`; E039). Rejected: a new type (re-derives E018); `EvidenceLedger` as the store (it logs decisions, not quantities). |
| ADR-CLAIM-02 | One-sentence Why | Why: a family fixes what can ever calibrate a number: World quantities against outcomes, Contract quantities against a rule edition's determination, Counterfactuals never (§7.4). Reading a rule output or a model counterfactual as a fact recurs in log rules, tax, book values, credits and valuation, and exactly one family per quantity lets G-MEAS refuse the mix mechanically (113). Rejected: an untyped tag (no guard can check it); several families per quantity (a join could pick whichever suits). |
| ADR-CLAIM-03 | One-sentence Why | Why: a negative survey is the commonest silent error in forest health: "no IDS polygon" is read as "no beetles" where the flight never looked (A0) or the method cannot see the agent (A1). Typing the five cases fixes what each may do to a likelihood (§7.4), and A2 must decay because pests spread between flights and survey coverage is shrinking (E270; C021). Rejected: a boolean "absent" (it merges A0 with A2); static classes (a stale negative never weakens; mining:1151–1159). |
| ADR-CLAIM-04 | One-sentence Why | Why: a model's probability is conditional on the model, so a decision that consumes it with no term for the model being wrong treats the model as the world. One mandatory typed term makes the gap checkable (G-UU, 490), and the four forms cover forestry's cases: an error record exists (RefClass), every family member may be wrong (CatchAll), no defensible probability exists (FlipMargin), or the error cannot move the decision (NotDecisionRelevant; E023). Rejected: a free-text caveat (uncheckable); several optional terms (a consumer would pick the most flattering). |
| ADR-CLAIM-05 | One-sentence Why; three rejections without reasons | Why: an agent's extraction is only as good as the agent, so a human adoption adds accountability, not measurement quality (NL-3). A recomputation may raise the class only if it is evidence the agent did not produce: a source sharing A's Value or Selection ancestors agrees with A by construction, so independence is checked on ancestor roots, not names. Rejected: class-raising adoption (a signature would launder an LLM extraction into `Measured`); any second source (a copy of A's own source proves only consistency); `AgentUpload` as an evidence class (it is an origin, not a measurement quality; E072). |
| ADR-CLAIM-06 | Thin Why; pointer-only rejection | See C15. |
| ADR-CLAIM-07 | One-sentence Why | Why: surveys expire, cohorts resolve and humans adopt after a claim is written, so in the body these fields would move the `ClaimId` or go stale. A dated assessment keeps the body content-addressed for replay and lets a frozen decision store the digest of exactly what it relied on (INV-CLAIM-3). Rejected: mutable fields (break content addressing); recomputing on read with nothing stored (a frozen decision could not prove what it saw). |
| ADR-UNIT-01 | Why is a back-pointer (§8.1); rejection reason is a toolchain note | Why: a green and an ovendry ton differ by half the mass at 50% moisture, and a cord holds bark and air; each wrong-basis number is believable, a few percent to twofold off (§8.1), so review does not catch it. Basis in the type turns the mix into a compile or boundary error, and refusing at the boundary keeps every conversion an explicit, carded, logged step (E029). Rejected: lifting `fs-qty` (it needs nightly `generic_const_exprs`); silent conversion (the factor depends on species, size and moisture, so any default is wrong somewhere; E191). |
| ADR-UNIT-02 | One-clause Why | Why: definitional constants are exact by law or definition and never vary with the wood. Every other factor (tons per cord, overrun, carbon fraction) varies with species, size, product, region and season (E191) and carries uncertainty, so as a card it records its support, source and class, carries that uncertainty into each conversion and refuses outside its validity box. Rejected: code constants (no support or uncertainty, so a regional factor silently becomes universal; E234). |
| ADR-UNIT-03 | One-clause Why | Why: a log rule estimates potential sawn output from log dimensions, edition- and rule-specific (Doyle under-scales small logs), and is not a measure of wood (E217). Rendering it as a Contract function of measured World dimensions keeps the measurement primary and makes every board-foot figure reproducible from its rule edition. Rejected: board feet as volume (the Doyle-to-cubic ratio varies with diameter, so sums across sizes are wrong); one MBF → m³ factor (none exists, E234). |
| ADR-TIME-01 | One-sentence Why; two rejections without reasons | Why: exact integer ordering and duration sums keep replay digests free of float drift. One µs resolves every instant the plan records (tickets, auction closes, witness tokens) and i64 spans ±292,277 years, so one type serves the ledger and century horizons, and bounded-denominator rationals keep day-count accrual exact (§8.5). Rejected: f64 seconds (ordering and sums drift across platforms); `chrono`/`time` (their types would enter persisted bytes, against ADR-LEDGER-03; E030); rational days over u32 (B3:630), which cannot hold 1 µs (1/(8.64 × 10¹⁰) day, 20.1 × u32::MAX) or 1 ms (1.47 × u32::MAX). |
| ADR-TIME-02 | One-sentence Why; pointer-only rejection | Why: valid, collected, available and recorded time answer four questions (when the state held, when it was measured, when anyone could see it, when we stored it), and a backtest that conditions on availability after the decision leaks the future (G-TIME-2). FIA evaluations are also re-modified after first publication (C055/C056), so "as known then" needs the release vintage too. Rejected: bitemporal stamps (two times cannot separate collection from availability, so lookahead is uncheckable; E030). |
| ADR-MONEY-01 | Three clauses in one sentence | Why: FA stores money as an integer mantissa at an immutable per-unit scale (E077), so the same representation makes the bridge lossless and every posting replayable. Nominal rates go with nominal flows and real with real (B4:222), and pre- and after-tax amounts differ by the tax; a basis carried in the value lets arithmetic refuse a mix that would otherwise give a believable wrong value. Rejected: f64 money (rounding drift breaks ledger equality and FA postings); basis as side metadata (a join drops it and the mix becomes silent). |
| ADR-MONEY-02 | One-sentence Why; rejection without reason | Why: rate and price dominate value (FS-1 NPV −$126.95m at $2,000/ac against a +$4.29m option increment; X3:137), so the rate's source must be visible. As a claim the rate has a basis that must match its flows (117), a class, a UU term and a provenance, and its sensitivity can be shown on every DecisionCard. Rejected: a configured constant rate (it hides the largest single driver of value in a config file and cannot be checked for basis). |
| ADR-SUP-01 | One-sentence Why; rejection is a pointer | Why: support decides which aggregations are lawful and which observations can check a claim, so it belongs in the claim's type, not its storage location. Naming the `LandbaseId` ties a spatial support to one sealed compilation, so an amendment makes dependent claims `stale`, not silently wrong. Rejected: coordinates in claims (they bypass the sealed Landbase, can leak fuzzed FIA locations and make every claim CRS-dependent; §9.2). |
| ADR-SUP-02 | One-sentence Why; rejections without reasons | Why: intensive attributes and quantiles do not add, and a stand-to-cell copy invents within-stand variation nobody observed. Power is set by independent clusters, not rows (§10.5), so every scored quantity must say what its unit of independence is; an explicit rule lets G-SUPPORT refuse unlawful roll-ups. Rejected: free disaggregation (invents spatial detail; P3A INV-GROW-6); rows as the unit of resolution (correlated rows overstate n by the design effect). |
| ADR-SUP-03 | Why is a back-pointer; pointer-only rejection | Why: public FIA coordinates are perturbed, private plots swapped within counties and expansion factors computed for one evaluation (§9.1). A join at the nominal point attributes a plot to the wrong stand or pixel, and a cross-evaluation sum double counts plots, so coarse support and one-evaluation estimates make both unrepresentable rather than merely refused. Rejected: joins at the nominal point (wrong for perturbed and swapped plots, and the true coordinate is protected; E278). |
| ADR-FCST-01 | One-sentence Why | Why: skill means beating a stated baseline on the same information, so the baseline must be fixed in the forecast's own transaction, and the paired difference d_i = S(B,i) − S(F,i) is the evidence (C066). One registry for models, agents, humans and reference institutions puts every author under identical rules, and authors are never pooled (P4 INV-AUTH-10). Rejected: baselines picked after resolution (they select the easiest comparator); a registry per author type (cross-author comparisons would mix rules). |
| ADR-FCST-02 | PASS | (one long compound sentence with two reasons; no change) |
| ADR-FCST-03 | PASS | (no change) |
| ADR-FCST-04 | Partial: one rejection without reason | See C2. |
| ADR-FCST-05 | One-clause Why; rejections without reasons | Why: a lane that cannot reach its threshold in program time can produce only noise or a lucky crossing, so power decides where a skill claim may be attempted; but a powered lane with no crossing has shown nothing, so the claim itself needs the crossing. Within 24 months only the sale-level auction lane and FIA panels pooled across states have enough independent resolutions (C066; GATE-FCST-03 for the registered process). Rejected: claims on power alone (power describes the test, not the forecaster); row counts as n (correlated rows overstate power; §10.5). |
| ADR-FCST-06 | "Why and rejected" fused into one pointer | See C10. |
| ADR-FCST-07 | One-sentence Why | Why: register-before-resolve is the whole basis of real-world calibration, and on a host the agent operates every local timestamp is forgeable, so an agent could otherwise manufacture its own track record. A signed external receipt binding the committed head and `info_set` is the only evidence that the forecast and its inputs existed before the outcome; Sim needs none because harness time is outside the agent's control. Rejected: the host clock ("Nothing external attests them", `franken_mining/docs/security/THREAT-MODEL-M0.md:62`); git commit dates (client-set). |
| ADR-GUARD-01 | One-sentence Why (a FACT, not a reason) | Why: agents branch on codes and run `fix_cmd`, so a code must mean one thing everywhere it appears. Mining's plan, registry and catalogue agreed in 4 of 25 cases until a CI check existed (E072); generating robot-docs, Appendix I and CLI tables from one registry and comparing both ways makes drift a build failure. Rejected: errors as strings (no machine remedy; E025). |
| ADR-GUARD-02 | One-clause Why | Why: one owner per code, so no condition carries two (spine §S10). Fixed blocks per part let writers allocate without coordinating and tell a reader from the number which part owns the condition. Rejected: one global sequence (concurrent edits collide). |
| ADR-GUARD-03 | Seven-word Why | Why: agents branch on the exit code alone. If an honest unknown were a refusal an agent would retry or escalate an answer that is already complete, and if a partial result were exit 0 it would act on missing data; three disjoint meanings make the code sufficient. Rejected: refusals for unknown states (an honest unknown is an answer). |
| ADR-GUARD-04 | Four-word Why; rejections are pointers | Why: consumers match keys exactly, so a renamed or added flag silently breaks every consumer of the old key. A flag that could ever be true would make the system a party to a claim only a regulator, certifier, verifier or professional may make, so all six are constants. Rejected: `certification_claim` and `disclosure_claim` (superseded spellings; X6:42); an `appraisal_opinion` flag (pending OPEN-ENV-1, while G-NOCLAIM-1 bans appraisal wording). |
| ADR-GUARD-05 | One-sentence Why | Why: an agent must find an `Assertion` or a Sim input without parsing every claim. The summary is the fold of the same NL rules over `data` (INV-ENV-2), so it can never read better than its contents, and an agent that reads only the envelope still sees the weakest class, colour, state and calibration. Rejected: per-claim inspection only (agents skip it). |
| ADR-LEDGER-01 | Why is "E031"; algorithm cited from mining | See C13. |
| ADR-LEDGER-02 | One-sentence Why | Why: each format hashes in its own `derive_key` domain, so two formats' digests are apart by construction, and BLAKE3 is fast enough to address every claim and CAS chunk. Publishers and witnesses give SHA-256, so fetched bytes keep the digest others can check independently. Rejected: SHA-256 inside (slower, no keyed domains). |
| ADR-LEDGER-03 | One-sentence Why | Why: persisted bytes are what digests, certificates and witness receipts commit to, so a dependency upgrade must never change them. Hand-written little-endian codecs with N and N−1 readers, golden fixtures and a fuzz target per decoder keep the bytes under this project's control. Rejected: serde-derived storage (the format follows a dependency's version and derive output). |
| ADR-LEDGER-04 | One-sentence Why; rejection without reason | Why: the gym is worth something only while the agent never sees truth, and a type-level seal cannot stop an agent that reads seeds and code (C015). An OS user boundary is enforced by the kernel, not by the agent's cooperation with the type system. Rejected: mining's `SealedTruth<T>` alone (a process under the same OS user can read the bytes). |
| ADR-LEDGER-05 | One-sentence Why | Why: skill and authority are earned per author (INV-FCST-5), and a query-time filter can be forgotten. With the author in the storage key, pooling needs a registered join, so a mistake fails closed instead of silently mixing a human's record with an agent's. Rejected: the author as an optional tag (pooled by default). |
| ADR-DET-01 | One-clause Why; rejection without reason | Why: replay, known answers and exploration need different guarantees: exact replay needs integers or rationals, cross-platform known answers need bitwise-portable floating point, schedules need only per-ISA reproducibility, and exploration needs none. Recording the class on every certificate lets a consumer refuse a result that promises less than it needs (220). Rejected: one class for all (either the strictest cost everywhere or the weakest guarantee everywhere). |
| ADR-DET-02 | One-clause Why | Why: common random numbers are fair only if a stand sees the same hazard draw in both branches whatever else happened. Keying Philox by logical identity makes each draw a pure function of what it is about, so harvesting one stand never shifts another's draw and thread count never changes a result. Rejected: a runtime RNG stream (draw order follows execution order; E173; ADJ X1 ruling 8). |

### 3.2 Beads (90 checked; 22 fail, 18 partly, 48 pass, 2 out of scope)

Gap types: **A** algorithm cited from outside the plan, **T** undefined type, **O** done_when not an outcome, **R**
missing refusal code, **V** threshold with no value, **L** layering break, **G** bead lags the plan (or the plan lags
it). Each fix keeps done_when ≤ 800 characters.

| Bead | Status | Gap | Fix |
|---|---|---|---|
| BD-030 | Partly | T | Cite §8.4's shared block for `Digest32`/`ClaimId`/`ClaimRef`; add a KAT: identical bytes under two FMT `derive_key` domains give different digests. |
| BD-034 | Fail | T | `MeasurandMapping` and `BasisSet` are now defined (C3); add "a `MeasurandMapping` is a card whose measurands differ only in method edition". |
| BD-038 | Partly | T | `day_boundary` is a `DayOffset` (C3); add a KAT that a 04:00 day boundary assigns a 03:59 ticket to the previous day. |
| BD-040 | Fail | G, R | Rows must cover 101–111 (110 exit 2), 113–122, 210–239 and 490–492: add 110, 111, 235, 236, 237, 238 (exit 6), 239 and 492, which are missing. |
| BD-041 | Partly | T | `PhiloxKey` fields and derivation from §12.4 (C17); pin a golden first draw for a fixture identity tuple. |
| BD-042 | Fail (plan) | L, G | The plan lagged the bead (core home); C3 fixes the plan; the bead then passes unchanged. |
| BD-044 | Fail | V, T | Fan-in bound 64 (C18): a 65-input claim cites a CAS id set; `QtySpec`, `ValidityBox`, `Principal`, `DistSpec` from C3/C4. |
| BD-045 | Partly | T | `Color` is now defined (C4); add a property test that composition never ranks above the weaker operand and an empty regime intersection gives Estimated. |
| BD-047 | Fail | T, A | A2 likelihood and `DecayLaw` (C16); add the 3/38 KAT. |
| BD-050 | Partly | T | NL-1 now has a rule (C4); test it on the 10⁵ DAGs. |
| BD-052 | Fail | T | Use the C9 enums; add: an empty `data` gives `decision_grade: false` with `empty_data`; allowlist rows load from `registries/noclaim_allowlist.toml`. |
| BD-054 | Fail | G | Add price-base operations to (b), and the half-cent KAT (1¢) and the 111 overflow to (d), as GATE-UNIT-01 states. |
| BD-055 | Fail | G | Add GATE-CLAIM-01's remaining legs: `ClaimId` and earlier assessments unchanged by resolution, adoption and survey expiry; 114 on cross-instance joins; 236 and 215 on reconciliations. |
| BD-056 | Fail | G | Add GATE-SUP-01's overlap, gap, partial-coverage and amendment roll-ups, the 2 ha stand refusing with 102, and order invariance. |
| BD-062 | Fail | A, R | Epoch fencing now in-plan (C13): test lease by epoch bump and a lower-epoch batch refusing 238 (exit 6). |
| BD-065 | Fail | G | `SegmentKey` has seven fields with `correction` (C7); add a raw-versus-corrected fixture that never shares a record. |
| BD-070 | Fail | G | Verb spellings lag §12.6: replace `replay` and `verify` with `ledger replay` and `ledger bundle verify`. |
| BD-116 | Partly | V | The archive drill also outputs s/SD (max \|d\| over SD[d]) and the one-sided 95% bound on ρ̂ (C1). |
| BD-200 | Partly | A | The §10.3 rule now exists (C10); cite "e ≥ K/0.05 with Indeterminate = factor 1". |
| BD-206 | Partly | A | As BD-200; at K = 5 an exclusion needs e ≥ 100 (≥ 13 consecutive informative mismatches). |
| BD-273 | Partly | T | Range-normalized CRPS = CRPS ÷ registered support width (C6); add a KAT that a race's span is then 1. |
| BD-274 | Fail | T, R, V | Add C6's KATs (BlockPair alarm at block 32; a `down` built at m never bets), Aoa DI/threshold and 212, Staleness 149 d/242 d, Conformal min 19 → 213, and 237. |
| BD-276 | Fail | T, R | Use C5's types; Agent close refuses 304 (exit 7); the h₀ debit KAT and 490 on the floor; Rearmed increments the monitor epoch; records are `RecordKind::Investigation`. |
| BD-277 | Fail | R | A point `dist` refuses with 239 PointForecast (C14). |
| BD-278 | Partly | G | `valid.start` → `valid.lo` (C7). |
| BD-280 | Partly | G | Segment key gains `correction` (C7). |
| BD-281 | Partly | G | Probe item: `vintage` is copied from P5B's `ResolverSourceSpec` (renamed, C7). |
| BD-283 | Fail | A | Replace `.mor/run-20261127T233000Z/repro/p02_power_final.out` with `planning/repro/p02_power.py`, output sha256 `67a5fec6…0f6a2669` (§10.5). |
| BD-285 | Partly | V | Add the missing-slot KAT (d̄ = −0.2, x = 0.4 on `up`; +s on `down`) and equal sale weights (C2). |
| BD-286 | Fail | A | Weight rule now in §10.7 step 4 (C10); add the 0.119 KAT. |
| BD-287 | Fail | G, R | Codes are 221–232, P5B 256 (agent-supplied outcome) and 258 (unpinned snapshot), plus 239: fix "FFOREST-REF-221…232". |
| BD-290 | Fail | V | "Too thin" = under half of either agency's last 100 archived pre-sale packages give cruise volume by species or grade (C20). |
| BD-293 | Partly | V | R = 500, band [375, 425], foil ≤ 349; record the whole-gate figure with the foil (C11). |
| BD-295 | Fail | O, V | Control replay = GATE-CAL-02's null worlds on the lane's calendar; trigger > 83 of 2,000 (C20). |
| BD-296 | Fail | O | Report the cohort mean at best and worst bounds and whether d̄'s sign holds (C20). |
| BD-303 | Partly | T | `DataLaneProvenance` is P5B §33.4's struct (C9); add `empty_data`. |
| BD-345 | Partly | V | `Uncalibrated` while n_eff < 34, not 35 (C7). |
| BD-432 | Partly | O | Add `fforest forecast score --lane`, `SettlementReceipt` per block and the first-block KAT (λ = 0, `log_e` = 0) (C8). |
| BD-495 | Fail | V, G | Record the registered design's m_b, s/SD, ρ̂ bound and n_req from `fcst03_block_power.py`, not n_req ≈ 370; month-18 count 425 (403 from week 6) (C1). |
| BD-526 | Partly | V | Same n_req as BD-495 (C1). |
| BD-314, BD-509 | Out of scope | — | They cite another document's §12 or §25. |

If C11 lands, BD-260 and BD-292 (passing now) move to R = 500: 1,500 challenge worlds, 3,500 in all, about 42
core-h.

All other beads pass: BD-031–033, 035–037, 039, 043, 046, 048, 049, 051, 053, 057, 060, 061, 063, 064, 066–069, 082,
088, 191, 201, 202, 260, 261, 270, 275, 279, 282, 284, 288, 289, 291, 292, 294, 304, 321, 401, 420, 429, 431, 487,
525 and 527.

## 4. Items for other parts

- **Lead, App D.5, §36 (GATE-FCST-03 row), P1 BET-4 and P7 §40.5.**
  - Replace "n_req ≈ 370" and "deff ≤ 1.13" with C1's registered-process n_req and its archive conditions (s/SD,
    the ρ̂ bound, m_b).
  - BET-4's M3 date is now conditional on a 40-quarter archive with ρ̂ ≈ 0.
  - Upstream ask to FrankenSim: make the `BettingEProcess` cap a constructor argument. Any use must clear the same
    null replays.
- **P4 §27.20, App D and BD-293.** GATE-CAL-01 moves to R = 500 and 3,500 worlds (≈ 42 core-h). The alias
    GATE-GYM-RESTORE-01 follows.
- **P3A.**
  - Rename §14's growth `ValidityBox` (plan:2282) to `GrowthValidity`. The core `ValidityBox` is C3's.
  - §13's `UnitRef` keeps its name, because P2 renames its own unit type to `MeasUnit`.
- **P5A.**
  - §32.10 `CardClaim` uses C3's `QtyValue`, `BasisTag` and core `ValidityBox`.
  - §32.8 changes `UnitId` → `MeasUnit`, not to `UnitRef` as the probe said, since that name is §13's.
  - §32.8's `SurfaceHeader` "`class ≤ Estimated`" mixes a Color into an EvidenceClass. It should read "colour
    ≤ Estimated".
- **P5B.**
  - Define `pub struct DataLaneProvenance` in §33.4, which C9 cites.
  - BD-090 and BD-420 rename `ForecastStreamSpec` → `ResolverSourceSpec`.
  - BD-432 follows C8.
  - If the TTPT lag settles at 46–72 d (the open carry-forward), C6's Staleness KAT for TTPT becomes 61 + 72 =
    133 d.
- **P3B.**
  - §17's hop bound cites C12's conflict law.
  - BD-200 and BD-206 cite C10's exclusion rule.
- **App H.1.**
  - Add `registries/noclaim_allowlist.toml` and `registries/prose_templates.toml`. Both are owned by §11.
  - `units.toml` gains `MeasUnit` rows.
- **App I.**
  - Add 237 NonExchangeableStrata (3), 238 WriterFenced (6) and 239 PointForecast (3).
  - Spell 226 as §10.8 does, "LanePowerLow". App I says "LanePowerInsufficient", and the registry is the source.
- **Repro.**
  - Copy `fcst03_block_power.py` and `p2_r3_checks.py` into `planning/repro/`.
  - `cal_gates.py`'s `cost()` still uses a 22.4 core-h cap, while the current GATE-GYM-COST-01 figure is 27.12.

## 5. Considered and not proposed

- **Trimming §11.4's exit table.** It saves about 700 B, but App I and the spine both point to §11.4 as the plan's
  only full statement of exits, so cutting it breaks self-containment.
- **Putting `epoch` in `SegmentKey`, as the probe suggests.** It would split an author's record at every rearm, and
  a closed case would then reset a bad record. The epoch sits on `MonitorKey` (C5).
- **Banning `NotCalibratable` from decision-grade.** It would make every Real valuation permanently non-decision-
  grade. The FlipMargin condition (C9) keeps the honesty without that cost.
- **A wrapper to lift the 0.5 bet cap locally.** It is not proposed, because it re-implements a lifted crate
  (BD-274 says "without edits"). It is routed upstream (§4).

## 6. Verification

`$BUILD_SSD/tmp/r3p2/scripts/r3_verify_diffs.py` (`python3 -I`) extracts every diff block above and
checks that each `-` and context line occurs verbatim as a line of the extract. It also computes net bytes per
change and fills §1. Result: 0 mismatched lines over all diff blocks; no `-` line occurs more than once in the extract, so each hunk applies at one place; C19 estimated from 30 ADR rows.
