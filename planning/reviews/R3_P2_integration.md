# R3 integration: P2 (§7–§12)

Input: `R3_cc_P2.md` (C1–C20), the P2 rows of `VALIDATION_PROBE_R2.md`, and the P2 items in `R3_CROSS_PART.md`
(from the P3C, P4, lead, P5B, P3A and P3B reviews and integrations). Rules: R2_RULES §1–§3 and R3_RULES, including
the §6 type-name rulings. Only `plan_parts/P2.md`, this report and two new repro scripts were written. Scratch is
in `$BUILD_SSD/tmp/r3p2i/`, and the pre-edit copy is `P2.orig.md` there.

## 1. Result

| Item | Value |
|---|---|
| P2.md | 110,283 → 133,942 B (+23,659 B; body without PART-REGISTERS +23,187 B), 1,346 → 1,573 lines |
| Budget | target +12 KB, ceiling +15 KB: **over the ceiling by about 8.7 KB** (§5 names what needs it) |
| `gen_registers.py planning/plan_parts --out /dev/null` | problems=0 (1,217 ids) |
| `assemble_plan.py --check` | problems=0. Plan-wide prose is 1,049,807 B and 11,728 lines, over both soft caps, with the concurrent integrations included |
| `check_xrefs.py` on the assembled plan | **P2: 0** (0 § refs, 0 ids, 0 verbs, 0 uncited). Plan-wide there is 1 problem, an uncited OPEN- id owned by P3A from its concurrent integration |
| Width | every P2.md line ≤ 118 columns; no continuation line starts with a list marker |
| Coverage | ADRs checked 36/36; beads checked 90/90 (the review's table, re-checked against the integrated text) |

Repro, all `python3 -I`, standard library only:
- `planning/repro/fcst03_registered_bet_check.py` is new. It is my independent check of C1, written apart from the
  review's script, and takes about 60 s at 4,000 reps. Output sha256 is `ae23fb0b…552655ed`.
- `planning/repro/p2_r3_integration_checks.py` is new. It covers GATE-CAL-01 by exact binomials and every KAT P2
  adopts. Output sha256 is `138138df…a400243b`.

## 2. C1: independent re-derivation of GATE-FCST-03

I rebuilt the bet from `fs-eproc/src/lib.rs`:
- one pseudo-observation at m;
- variance floor 10⁻⁴;
- λ = clip((μ̂ − m)/σ̂², 0, 0.5/max(m, 1 − m));
- fixed aggressiveness, so the first bet is 0 and one factor is at most 1.5 at m = ½.

The rate is 290.7 resolutions a year and δ = 0.2. The threshold is 40 for α_1, and 120, 240 and 600 for later i.

| Check | Review | Mine | Effect on the gate |
|---|---|---|---|
| n80, d clipped to the span, s/SD 3, m_b 1/2/4 | 335–341 / 390–400 / 624–628 | 329 / 394 / 624 | Agree |
| n80, s/SD 5 | 359–360 / 538–540 / 940 | 356 / 540 / 936 | Agree |
| Later i (m_b 2, s/SD 3) | 490 / 546 / 628 | 492 / 552 / 626 | Agree |
| Null alarm rate, m_b 1, ρ = 0 / 0.01 | 1.07% / 5.10% | 1.03% / 5.65% | Agree |
| Null alarm rate, m_b 2, ρ = 0.005 / 0.01 | 1.32% / 2.70% | 1.11% (20k reps) / 1.90% | The 1.5% edge for m_b 2 is at ρ ≈ 0.0068, and ≈ 0.0017 for m_b 1 |
| Upper limit on ρ from a 40-quarter archive at ρ̂ = 0 | 0.0052 (large-sample SE) | **0.0072 (exact one-way ANOVA F pivot)**; 0.0062 at 50 quarters, 0.0055 at 60 | **The review is too optimistic.** At 40 quarters the limit is above the 0.0068 edge. A true ρ = 0 meets the edge in only 50% of 40-quarter archives, 59% at 50 and 66% at 60 |
| Span policy | clips d to ±s | **The plan refuses \|d\| > s with 231**, and `PairwiseRace` refuses (`DifferenceOutOfRange`) | **Under refusal a constant span stalls.** Gaussian d breaches 3 SD with probability 0.73 in 400 sales, so n80 at s/SD 3 is never reached. At 4 SD n80 is 482 (month 20.4) and at 5 SD 546 (month 23.0) |
| Heavier-tailed d (a noisy improvement on a biased baseline, δ 0.2) | not tested | Constant span: stalls at 3 and 4 SD; 586 at 5 SD (month 24.7). Per-slot span \|μ_B − μ_F\|: 558 (month 23.5) | **M3 is unlikely** even with a valid per-slot span |
| Lane counts | 425 / 570 (403 / 548 from week 6) | Same | Agree |

**Verdict.** C1 holds, but its condition is narrower than the review states. The gate now says that M3 needs all
four of the following:
- (i) two-sale updates;
- (ii) an archive whose exact 95% upper limit on ρ is ≤ 0.0068, which takes more than 40 quarters even at ρ̂ = 0;
- (iii) s/SD ≤ 3 with no out-of-span d, which needs d bounded near 3 SD;
- (iv) a true δ ≥ 0.2.

When all four hold, n_req ≈ 394, reached in month 16.7 from week 2 or 17.6 from week 6.

The gate states plainly that **KILL-FCST-1 is the likelier outcome**. BET-FCST-1 is marked a long shot, and
KILL-FCST-1's register row says "the likelier outcome". Nothing is weakened: the threshold stays 40, the null
replays still run at the 1.5% bar, and refusal on 231 stays.

I added one valid design option, `Span::PerSlot`. Each slot gets s_i, the largest |d_i| any outcome could give,
computed from the two registered forecasts. Because s_i is predictable, E[d_i | past] ≤ 0 gives E[d_i/s_i | past]
≤ 0. The option removes 231 stalls but, in the illustrative model, does not reach M3.

## 3. Dispositions

| C | Disposition | Reason, and what changed from the review |
|---|---|---|
| C1 | Agree somewhat | The correction is right. I used the exact ρ limit and the refusal policy instead of the large-sample SE and clipping, and added the illustrative heavier tail. The four M3 conditions, the M4 fallback, the design rule (with the lead's "lane remediation": if four-sale blocks or quarterly updates are needed, the lane is descriptive through M4) and the "likelier outcome" sentence are new. |
| C2 | Agree somewhat | Adopted: the quarter merge, `ResolutionOrder`, equal weights, the missing slot at −s/+s with the KAT x = 0.4, and reasoned rejections. Added: `PerSlot` spans and the validity line for predictable spans. |
| C3 | Agree, with the lead ruling applied | One shared Rust block plus a homes table in §8.4. Under the R3_RULES §6 ruling, `CellId` is P3A's Landbase cell (S0 home `fforest-core::ids`), so P2's ledger cell becomes `LedgerCell` and §9.4 uses `Cell(CellId)`. `UnitRef` becomes `MeasUnit` everywhere in P2. Added `DayOffset`, `ProductClass` (asked for by P4 and the lead ruling; P5B's `MillProduct` maps onto it), `Known<T>` (P3A) and the typed-id newtype rule (§12.4: `SpecHash`, `PolicyDigest`, `EvidenceCutId`, `RealizationSetId`, `CaseId`, `GateId`, `KillId`, `BeadId`, `HostId`, `OracleId`, `Milestone`, `SectionRef`). |
| C4 | Agree wholeheartedly | `FlipMargin` (with its decision digest and `FlipBound`), `Color` with the NL-1 composition rule, and `QtySpec`. |
| C5 | Agree somewhat | Types and transitions adopted. An agent's close refuses with **330 RoleRequired**, not 304, per the P4 review and integrator. The `investigate` row gains `close`; no existing verb is renamed. |
| C6 | Agree wholeheartedly | Specs written compactly. `down` is at 1 − m. One correction: the TTPT Staleness KAT is **61 + 72 = 133 d**. `ResolverSourceSpec.expected_lag_days` is the verified 46–72 d window (P5B §33.4, §33.9), so 149 d would apply only to the 27–88 d scheduling envelope. |
| C7 | Agree wholeheartedly | `SegmentKey` is in §10.6, `valid.lo` and `ResolverSourceSpec` are applied, and the threshold of 34 is re-derived (power 0.796 at 33, 0.833 at 34). |
| C8 | Agree wholeheartedly | `forecast score --lane` (a flag), `SettlementReceipt`, and `RecordKind::Investigation \| Settlement`. The verb-table row keeps `due\|resolve\|score\|ledger\|lanes` parseable. |
| C9 | Agree somewhat | The enums, `Unsealed`, the non-empty `data` rule and the `FlipMargin` condition on `NotCalibratable` are adopted, and the cite is now P5B §33.4. I did **not** create `prose_templates.toml`. The templates are a `[[template]]` table in `registries/noclaim_allowlist.toml`, next to its `[[phrase]]` table. That file already has an App H.1 row, so no new registry path is needed. |
| C10 | Agree somewhat | The exclusion test uses a fixed λ in (0, 2) set at registration, default 1.8, matching P3B's GATE-MKT-03 proposal (m₀ ½, bar 20), instead of the plug-in bet. Under the plug-in, K = 5 needs 13 consecutive mismatches. Under 1.8, K = 1 needs five (24.76; four give 13.03). The text states that λ = 1.8 grows only against a class wrong on more than 78% of informative slots, and gives λ = 2(2p − 1) for a planned rate p. The weight rule is adopted (KAT 0.119). |
| C11 | Agree wholeheartedly | R = 500, band [375, 425] and S′ ≤ 349. The whole gate passes with 0.957 (union bound 0.956), 0.987 at a foil of 0.62 and **0.896 at a foil of 0.66**, which the gate now states. The smallest R reaching 0.95 is 466, not 488. Cost is 3,500 worlds and 41.8 core-h. |
| C12 | Agree wholeheartedly | Conflict law adopted, with the KATs re-derived (70 t and 50 t; false-conflict rates 0.61% and 5.0%). |
| C13 | Agree wholeheartedly | Fencing is stated in the plan, with 238 (exit 6) and the INV and guard rows. |
| C14 | Agree wholeheartedly | 237, 238 and 239 are allocated. Also **240 GateRecordRejected (exit 8)**, which the lead asked for (§36.1's generic rejection). The in-use list is now 210–240 and the exit map is updated. |
| C15 | Agree wholeheartedly | Adopted, tightened. |
| C16 | Agree wholeheartedly | A2 likelihood and `DecayLaw` (in §8.4); KAT 3/38. |
| C17 | Agree somewhat | `PhiloxKey` is defined in §8.4 (`fforest-core::rand`) and derived in §12.4. Per P5A's lift row L-03, only `philox.rs` is lifted, so the text says "`fs-rand`'s `Stream::at` layout over the lifted `philox4x32_10`", not "the lifted `Stream::at`". `Principal` lives in `fforest-core::ids`. |
| C18 | Agree wholeheartedly | 64 inputs, 2,112 B. |
| C19 | Agree somewhat | All 34 failing or partial ADRs now have a Why of two to four sentences and a reason for each rejection. To fit the budget they are tighter than the §3.1 drafts. ADR-FCST-02 and -03 already passed and are unchanged. |
| C20 | Agree wholeheartedly | All three terms are defined (KILL-CAL-1: > 83 of 2,000 on a real lane's calendar). |

**Cross-part items.**
- **P4 review and integrator.**
  - Applied:
    - `WorldView` with `Unbound` and `Option` fields;
    - `NonDecisionReason::Unsealed`;
    - the `job.accepted` and `batch.summary` event ids;
    - `WorldScope` removed, so `Claim.world` is P4's `WorldKind`;
    - 330 for an agent's close;
    - `ledger anchor` is now `admin` kind;
    - R = 500 confirmed;
    - the `Label` value homed in `fforest-core::authz`;
    - `DataLaneProvenance` cited at P5B §33.4;
    - `MeasUnit` and `ProductClass` defined.
- **Lead integrator.**
  - Applied:
    - the refusal row fields in §11.4 (`code`, `name`, `exit`, `retryable`, `retry_after_s`, `owner`, the `fix_cmd` template, `docs`);
    - the allowlist named, with its schema;
    - 240;
    - the id types;
    - lane remediation.
  - KILL-DET-1's check in BD-088 goes to the bead refresh.
- **P3C.**
  - Applied: the allowlist schema.
  - Partly: alignment with FMT-REFUSAL-1. No FMT-REFUSAL-1 exists in `plan_parts`, so §11.4 states the row fields directly.
- **P5B.** All items applied:
  - S0 homes;
  - `ResolverSourceSpec`;
  - `LossSpan`;
  - block ordering, weighting and the missing-slot rule;
  - receipts;
  - the envelope enums;
  - 226 named LanePowerInsufficient, as in P5B and App I;
  - the FMT-SNAP-1 extension (`release`, `published`, `mirror`, `witness`);
  - the empty-data predicate;
  - the allowlist and templates;
  - the TTPT lag roles in §10.4.
- **P3A.**
  - Applied:
    - `Known<T>`;
    - the core `ValidityBox`;
    - the id entries;
    - `FlipMargin`, `SeasonMask` and `PhiloxKey`.
  - Disagree with "UnitRef stays P2's measurement unit", because the task and the R3_RULES §6 ruling say `MeasUnit`.
  - `HarvestUnitId`: P2 uses P3A's current `UnitId`.
- **P3B.**
  - Applied: GATE-MKT-03's parameters, in ADR-FCST-06.
  - Disagree for P2 on the `measurements.toml` `confounds_with` rows. That registry is §14's (App H.1), so they go to P3A.

## 4. Items for other parts (not edited)

**Lead: the GATE-FCST-03 consequences.**
- Replace every "n_req ≈ 370", "deff ≤ 1.13" and "M3 holds while…" with: n_req for the registered capped block
  bet, ≈ 394 only under §10.9's four conditions, with KILL-FCST-1 the likelier outcome. Sites:
  - P01_lead.md:211 (BET-4, "≈ 370 for δ = 0.2 at α_1");
  - P7_lead.md:165–166 (§40.5);
  - PD_appendixD_lead.md:109 (D.5, "about 370 at α_1 = 0.025");
  - INTEGRATION_NOTES.md:140.
- BET-4's falsifier wording can stay as it is, but its M3 date is conditional.
- Upstream ask to FrankenSim: make `BettingEProcess`'s 0.5 aggressiveness a constructor argument. Any use must
  still clear the same null replays.

**Lead and P4: the GATE-CAL-01 compute.**
- R = 500, 3,500 worlds, 41.8 core-h, 70 min on 36 cores. P4.md:576 already says R = 500, 3,500 worlds and
  42 core-h, so P4 should confirm that its §27.14 and §27.20 lines match.
- These still say R = 370, 3,110 worlds and 37 core-h:
  - P6_lead.md:121–122 (§36);
  - PD_appendixD_lead.md:93–94 (D.4);
  - INTEGRATION_NOTES.md:197.
- The whole-gate figure with the foil is 0.957 at 0.65 and 0.896 at 0.66.

**P3A.**
- §14's `ValidityBox` should be `GrowthValidity` (P3A.md:470, 540, 544, 553).
- §13.4's `CellRef` should become `CellId` per R3_RULES §6, since P2, P3B:780 and P5B:402 use `CellId`.
- If `UnitId` becomes `HarvestUnitId`, P2 §9.4 and the §8.4 table follow.
- The `measurements.toml` `confounds_with` rows come from P3B.

**P5A.**
- `UnitRef` → `MeasUnit` at P5A.md:680, 683 and 722.
- `CardClaim` uses `QtyValue`, `BasisTag` and the core `ValidityBox`.
- `SurfaceHeader`'s "class ≤ Estimated" should read "colour ≤ Estimated".

**P3B.**
- GATE-MKT-03's bar is 20K when K families are tested together (ADR-FCST-06).
- §17's hop bound cites §7.4's conflict law.
- `haul_cell` is `CellId` (P3A §13.4).

**P5B.**
- BD-090 and BD-420 use `ResolverSourceSpec`.
- BD-432 follows §10.7 step 2.
- If `expected_lag_days` for TTPT changes from (46, 72), the Staleness KAT follows.

**P4, §29 verb registry.** Add `forecast investigate close` (Human role; an agent gets 330).

**App H.1.**
- The `registries/noclaim_allowlist.toml` row gains "and system-prose templates (`[[template]]`)".
- `units.toml` holds the `MeasUnit` rows.

**App I.**
- Add 237 NonExchangeableStrata (3), 238 WriterFenced (6), 239 PointForecast (3) and 240 GateRecordRejected (8).
- 226 stays LanePowerInsufficient.

**Lead FMT-REFUSAL-1, if defined.** Include `retryable`, `retry_after_s` and `owner`, as §11.4 states.

**Repro.** `cal_gates.py`'s `cost()` still uses a 22.4 core-h cap, against 27.12 for GATE-GYM-COST-01.

## 5. Bead items (for the R3 bead refresh)

The review's §3.2 table stands, with these adjustments:
- **BD-276:** an agent's close refuses **330**, not 304.
- **BD-200 and BD-206:** the fixed-λ rule. E = Π(1 + λ(x − ½)), default λ 1.8, Indeterminate = factor 1, the bar is
  K/0.05. At K = 1 the bar is 20, reached by five consecutive mismatches.
- **BD-495 and BD-526:** record the registered design's m_b, s/SD, the archive's rate of out-of-span d, the exact
  95% upper limit on ρ and n_req, from `fcst03_registered_bet_check.py`. M3 is credited only under the four
  conditions. 425 are held by month 18 (403 from week 6).
- **BD-116:** the archive drill also outputs max |d|/SD[d], the out-of-span rate and the F-pivot limit on ρ.
- **BD-274:** the Staleness KAT is TTPT 133 d and LDAF 242 d.
- **BD-293, BD-260 and BD-292:** R = 500, band [375, 425], S′ ≤ 349, 3,500 worlds, ≈ 42 core-h. Record the
  whole-gate figure with the foil.
- **BD-286:** the weight rule is now §10.7 step 3.
- **BD-285:** add the `PerSlot` span case.
- **BD-040:** rows cover 210–240. 238 is exit 6 and 240 is exit 8.
- **BD-270:** a rejected gate record refuses with 240.
- **BD-052:** the allowlist and template tables load from `registries/noclaim_allowlist.toml`.
- **BD-006:** the registry row fields are as §11.4 states.
- **BD-088:** the KILL-DET-1 decision-entry check.

## 6. Bytes: what the overage is spent on

| Section | Δ B | Spent on |
|---|---|---|
| §7.3, §8.3, §9.3, §10.3, §11.3, §12.3 | +8,266 | The Why sweep across 34 ADRs, plus the C2 block rule, the C10 exclusion test and the C13 fencing algorithm in their ADRs |
| §8.4 | +4,289 | The shared core types (C3, C4, the lead §6 ruling, `ProductClass`, `Known<T>`) and their homes table |
| §10.6 | +3,020 | `SegmentKey`, `MonitorKey`, the settlement receipt, `Span`, monitor specs and KATs, and the investigation automaton |
| §10.9 | +2,850 | The corrected GATE-FCST-03 (C1), GATE-CAL-01 at R = 500 with the foil leg (C11), and C20 |
| §7.4 | +1,714 | The conflict law, the colour rule, the A2 likelihood and `FlipMargin` semantics |
| §11.4, §12.4, §12.5 | +2,350 | The envelope enums and `WorldView`, refusal row fields, Philox derivation, the snapshot extension, id newtypes and 238/240 |
| Other | +1,170 | §10.7 settlement and weights, §10.8 rules, registers. §8.5, §10.4, §10.5 and §11.5 were cut: −270 B net, from restatements |

Duplication was cut where it existed. The §11.5 guard list restated other sections. §8.5's resolution bullet
restated ADR-TIME-01. §10.4's revisions bullet restated ADR-FCST-03. The normal-mixture rows in §10.5 are
superseded. Nothing else in P2 restates content without being a Why, an algorithm, a type or an outcome, which
R3_RULES §1 forbids cutting. The overage is reported for the lead's R4 cross-part de-duplication pass.
