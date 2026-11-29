# Round-3 integration report: `P3C.md` (§21–§25)

- **File edited:** `planning/plan_parts/P3C.md` only. No other part, bead file or lead file was touched, and no file
  was deleted. Scratch work is under `$BUILD_SSD/tmp/r3p3c/`.
- **New script:** `planning/repro/p3c_r3_numbers.py` (`python3 -I`, stdlib only, exact `Fraction`s for money; prints
  `ALL OK`, exit 0). Its eight sections are cited from the body as `p3c_r3_numbers.py` §1–§8. For KA-ACCT-1's cents
  it supersedes `acct01_known_answers.py`.
- **Inputs:** `planning/reviews/R3_cod_P3C.md` (15 changes, ADR and bead sweeps, items for other parts);
  `VALIDATION_PROBE_R2.md` P3C rows (BD-504, BD-512, the ADR-ACCT-04 / OBL-03 / OBL-04 Whys); R2_RULES §1–§3;
  R3_RULES; PLAN_SPINE (P3C owns 400–489 and 501–514). The review's hunks target `R3_inputs/R3_P3C.md` and were
  mapped onto `P3C.md` by text.
- **FA facts:** each was checked read-only with `git -C …/franken_accounting show b91345bc:<path>`. The FA working
  tree was never read and cargo was never run.

## 1. Net bytes against the +8 KB budget: over by about 19.8 KB

| Measure | Before | After | Delta |
|---|---:|---:|---:|
| `P3C.md`, UTF-8 bytes | 101,820 | 129,636 | **+27,816** |
| Assembled prose without §42, P3C's change only* | 928,748 | 956,447 | **+27,699** |
| Review's proposal (its own count) | | | +37,454 |

\* Both plans were assembled from one scratch copy of today's parts, once with the baseline P3C and once with the
new one. Other integrators are editing P01/P6/P7 concurrently, so a live `--check` (976,859 B now) mixes in their
work. The review's 919,525 B baseline predates those edits.

**The budget does not fit.** P3C is about 19.8 KB over +8 KB, or about 74% of the review's own proposal. Nothing
was cut from a Why, an algorithm, a type or an outcome.

**Where the space went** (measured per subsection; the change numbers are the review's):

| Need | Sections | Bytes |
|---|---|---:|
| Types, keys, signing, packing, call order, phase-aware outcomes, routing and elimination, tax kernels (1–4) | §25.4 | 8,725 |
| ADR sweep, 2–4 sentence Whys (11–14; includes change 9's posterior and change 8's §404(f) split) | §21.3, §22.3, §23.3, §24.3 | 4,937 |
| BD-504 cases, KA-ACCT-1…5, §857, 513/514, OPEN-ACCT-6, INV-ACCT-3 (1–3, 10) | §25.5, §25.7 | 2,907 |
| Hazard generator, CVaR, insurance, types, bounds, OPEN-RISK-7/8 (5, 15) | §21.1, §21.4–§21.10 | 2,583 |
| ADR-ACCT Whys, plus the ACCT-07/08/09 rules and QoE denominators (1–3, 10) | §25.3 | 1,720 |
| Carbon pin, rights DTO home, sizing, OPEN-CARB-5 (6, 7) | §22.1, §22.4–§22.9 | 1,703 |
| FA facts (16 anchored rows) and the corrected tax rules (1, 3) | §25.1 | 1,630 |
| Obligation types, transitions, race, fixtures (8) | §23.1, §23.4–§23.7 | 1,496 |
| PART-REGISTERS: 7 new rows, 20 updated (not in assembled prose) | REG | 1,090 |
| Field types, invariants, alarm, OPEN-FIELD-3 (9) | §24.4–§24.7 | 1,025 |
| **Total** | | **27,816** |

The §25 work alone (changes 1–4 and 10) takes 14,982 B. Without it, the rest of P3C would sit at +12,834 B.

**Cuts that paid for part of it** (restatement only):
- the duplicate "Land is worth…" sentence in §22.1;
- the §23.4 `Sovereign` struct, which now cites §28.11's ocap label;
- ADR-ACCT-10's step list, which now lives only in §25.4's call order;
- ADR-ACCT-03 and ADR-OBL-04 cite their state types instead of listing the states;
- the old exit-translation table, replaced rather than kept beside the phase-aware one;
- the FA-facts `crates/` path prefix, factored out;
- the OPEN-RISK-7 row, now a pointer to §21.4.

## 2. Re-derivations (`p3c_r3_numbers.py`)

Each number below was re-derived; none of the review's values was reused unchecked.
- **§1 Keys.** Golden logical key `fforest1:acme:pool:sabine:harvest:2027-01:g0:p0` →
  `fforest1:1Zk-HBHWSTmMWYJuWpdR6pVN96-seFP4AmGQNZGFo1s` (52 B). A realistic logical key is 76 B, over FA's 64.
- **§2 Tail.** 449,651 cells. The Chernoff bound is exp(−n·D) = 10^−13,896.7: the old "≤ 10^−13,897" overstated it,
  and the plan now says 10^−13,896.7. Also: 0.0952; P(Bin(41, 0.95) ≥ 37) = 0.947; 0.338; 74%; n_eff = 2.27.
- **§3 Zero-failure bounds.** 5.82% at n = 50, 1.49% at 200, 0.03% at 10⁴ and 0.003% at 10⁵. These hold for IID draws
  only.
- **§4 CVaR.** CVaR₀.₉₀ = 15 with boundary-atom splitting. The k = 6 BACKBONE shift is 4.3.
- **§5 Accounting known answers.**
  - KA-ACCT-1 cents come from cumulative half-even rounding: 1,071.43; 2,142.86; 2,142.85; 2,142.86; 2,142.86;
    2,142.85; 2,142.86; 1,071.43. MFS gives 1,428.57 and a trust 1,785.71; cost-share leaves $20,000.
  - KA-ACCT-2 and KA-ACCT-3 are unchanged. Their negative case (2027-01-01 → 2028-01-01) is not more than 1 year.
  - KA-ACCT-4 gains $30,000. The 2027-12-30 prepayment fails holding; the 2028-01-02 cut qualifies.
  - KA-ACCT-5 eliminates 45,000, then 15,000 with a 30,000 income release.
  - §857 requires 94,000 of dividends and taxes 12,000.
- **§6 Carbon sizing.**
  - N = 625 at SD = C.
  - χ²₀.₀₅,₄₉ = 33.93, so the SD upper factor is 1.20 and N = 903 at the bound.
  - A gap-only target needs 10,000 pairs at gap = 0.1·SD.
  - TOST gives 0.965 and 0.980.
- **§7 Field.**
  - The posterior known answer has mean 1/2 and variance 1/2.
  - GATE-FIELD-02 passes 0.987 at 0.90, 0.0430216 at 0.80 and ≤ 0.0431 at 0.975.
  - GATE-FIELD-03 arms pass 0.982 each and 0.965 jointly.
  - The alarm needs n ≥ 129 at p_high = 0.97, α = 0.02.
- **§8 GATE-ACCT-02.** 0.9976 per arm, 0.958 for independent arms, and ≥ 0.957 by the union bound.

## 3. Dispositions

### Agreed wholeheartedly (applied, compressed; corrections are noted)
- **1. Durable, reconcilable FA commit.** Applied:
  - the 52-byte wire key plus its golden;
  - per-call private directories from a durable sequence;
  - `Imported{docs}`, `Sent{plan, attempt}` and `Unknown{plan, attempt}`;
  - `SignedOutboxIntent`;
  - the phase-aware outcome table;
  - verified `plan_committed`;
  - a read-only lookup, stubbed until OPEN-ACCT-4 closes;
  - INV-ACCT-3 and the BD-504 conformance list.
  The review's FA anchors were corrected against `b91345bc`: `cli.rs:11373`, `README.md:1775–1793`, `README.md:1935`,
  `document.rs:150/1816` for `fa document attest review <oid> --against <oid>`, and `cli.rs:9564` (an
  `external_subledger` intent must omit legs). The signature primitive is cited as P4's OPEN-AUTH-1 rather than
  asserted.
- **3. Tax scope.** Every correction was verified on Cornell LII:
  - §611 / Reg. 1.611-3 ¶(b)(1)–(3), (c), (d), (e);
  - §631(a) contract-right holders, purpose and the election scope;
  - §631(b) outright versus retained-interest dating;
  - §194's separate elections, (b)(2) and (c)(1)–(5);
  - the §857(a)(1) formula.
  Also: arithmetic is separated from character, with 509 outside Sim; FFOREST-REF-513 is added; cents use cumulative
  rounding.
- **4. Packing.** Whole balanced source groups and measured caps. FA derives the legs. CAD is a separate case (508).
- **6. Carbon edition and rights.**
  - The v5.1 pin is embedded, and identity is kept apart from executable status (`render` → 125, GATE-CARB-01
    Pending).
  - `RightsBundle` and its kin move to `fforest-core::data_contract` at M2, which removes the M3-crate edge.
  - `ReversalClass` is Sealed, Registry or Pending.
- **10. Performance measures.**
  - The ADR-ACCT-07 decomposition is exact: p₀ × flows + (p₁ − p₀)q₁.
  - The bridge formulas are in ADR-ACCT-08, with the same-basis cancel qualified.
  - QoE gains matched bases, a frozen cohort, delivered terms and `Indeterminate` on bad denominators.
  - GATE-ACCT-02 gains the union bound and stored digests.
- **11–14. ADR sweep.** All 45 ADRs carry a 2–4 sentence Why and a reasoned *Rejected:*, checked mechanically.
  ADR-ACCT-04, OBL-03 and OBL-04 follow the probe.
- **15. Reproducibility.** The tail arithmetic is in-repo, and every zero-failure cell is IID-qualified (`0/50 IID:
  misses < 5.82%`). The Chernoff value was corrected as described in §2.

### Agreed somewhat (modified)
- **2. Entity routing and elimination.** Applied in full, except the code. The review cites **319** for a missing
  comparable or authority, but P4's 319 is "Use restriction", and G-COI-RPT has no P4 code. P3C therefore allocates
  **FFOREST-REF-514** RelatedPartyTransferUnevidenced (exit 7) in its own 501–514 block.
- **5. Hazard inputs.**
  - Applied: partitioned and digested lineage, membership tested by lineage, keyed generator innovations, the
    OPEN-RISK-7 card with the declared `Assumed` fallback, CVaR splitting, insurance order and OPEN-RISK-8.
  - Corrected the review's "§7.6" (BD-367) to P2 §7.4 for q_min and §7.5 for G-ABS.
- **7. Carbon sizing.** The review left the paired-SD bound open. The plan instead uses a stated default: a one-sided
  χ² bound on a disjoint 50-pair pilot (×1.20), N frozen from the pilot, over budget → Pending. OPEN-CARB-5 keeps the
  non-normal case and the budget.
- **8. Obligations.** Applied:
  - the terminal-per-revision transition table;
  - the relief route (413 hold);
  - CAS plus epoch;
  - separate §404(f) silviculture and road conditions;
  - the fixtures and the token variants.
  Modified in three places:
  - A lone draft is `Missing{candidates}`, and `Conflicted` needs ≥ 2 claims. The review proposed a one-sided
    conflict.
  - The disturbance-first refusal is P4's **FFOREST-REF-331** (§28.8), not 310, which is P4's plan-deviation code.
  - Dispatch-first is reconciled under §28.8.
- **9. Field reconciliation.** Applied:
  - y_s = ln(q_s/q_ref) = x + b_s + e_s with P = P₀ + HᵀR⁻¹H;
  - 104 on rank deficiency even when P is invertible;
  - `Mixture` as origin uncertainty;
  - `DepletionEpoch` and contractor `capacity`;
  - `.len()` in INV-FIELD-2;
  - INV-FIELD-5 reconciled with the `AgentUpload` Workpaper;
  - GATE-FIELD-02 fixed at 200 with 0.0431.
  Modified: the alarm uses α = 0.02, the gate's own false spec, not the review's 0.05. That gives n ≥ 129 at
  p_high = 0.97.

### Not agreed
- None rejected outright. Only the review's code and section references (319, 310, §7.6) and its 0.05 alarm level
  were replaced, as listed above.

## 4. Coverage

- **ADRs 45/45** (RISK 10, CARB 9, OBL 9, FIELD 7, ACCT 10). Every one has a 2–4 sentence *Why:* and a reasoned
  *Rejected:* (`$BUILD_SSD/tmp/r3p3c/adrcheck.py`). The register first clauses were refreshed for ACCT-03,
  ACCT-09 and ACCT-10.
- **Beads 60/60.** The plan text now supports every proposed outcome in the review's bead table that falls in P3C's
  scope. Some beads also depend on another part's text, listed in §5:
  - P3B: BD-191, 370, 518, 520–522;
  - P4: BD-396, 402, 493;
  - P5A: BD-508.
  The bead files still need the edits listed in §6. BD-500 passes unchanged.

## 5. Items for other parts

The review's list is carried forward with corrections, plus items found here.
- **P4.**
  - Name a code for G-COI-RPT, or cite P3C's FFOREST-REF-514. 319 stays "Use restriction".
  - FFOREST-REF-331 already covers the stale notice inside the fenced claim; P3C's INV-OBL-3 now cites it.
  - Keep 601 (sealed truth) as §22.4's branch-open refusal.
  - Register the bridge service key's scope and rotation under OPEN-AUTH-1, separate from HumanAct signatures.
- **P2.**
  - INV-RISK-4 and ADR-RISK-06 now cite P2 §7.4 for q ≥ q_min and `DecayLaw` expiry (G-ABS, §7.5).
  - P2 should own `Digest32`, `Ratio`, `ExactQty` and `DecayLaw`.
  - `EventId` should be exported through `fforest-core::ids`.
- **P5A.**
  - FF-FA-00 needs pin cases for the compact wire key golden, the Workpaper → `Reviewed` flow, `plan_committed`
    verification, the read-only lookup, and native CAD as its own case.
  - Bridge case 12 should give phase-specific outcomes (pre-`Sent` 504/505 versus post-`Sent` 506), not a blanket
    Unknown.
  - `fforest-core::data_contract` should carry `RightsBundle`, `PlanLineStaleNotice` and the shared DTOs, and the M4
    crate atlas should list `fforest-acctpack` and `fforest-fa-bridge`.
- **P3A / P3B.** Use P3A's §14 roll-forward and the `DepletionEpoch` feed. P3B owns the recognition-event DTO, the
  disposal route, the capitalization split and §26.9's QoE lint, plus clause-level outcomes for BD-191, 370, 372,
  518 and 520–522.
- **Lead / appendices.**
  - Mark `planning/repro/acct01_known_answers.py` superseded for KA-ACCT-1's cents, since its per-year rounding
    differs from cumulative rounding.
  - The App. H FMT-FAKEY-1 / FMT-FAINTENT-1 text and App. I's 513/514 rows are generated from the updated registers;
    check that the wording reads well.
  - The §0.3 index picks up the new ADR first clauses.
  - Leave milestone reporting Pending for GATE-CARB-01, BACKBONE and the M4 Real release until OPEN-CARB-1,
    OPEN-RISK-7 and OPEN-ACCT-4 close.

## 6. Items for beads (not edited)

- **BD-504.** `e2e/fa_slots.sh` replays:
  - the §25.4 logical and wire key golden;
  - two imported oids surviving restart;
  - a changed signature byte → 505;
  - one durable `Sent` winner among concurrent committers;
  - a pre-`Sent` lost dry-run reply that keeps its phase (504);
  - a post-publication lost ack held at 506 until the matching read-only lookup attaches the original entry and
    certificate once;
  - an unsupported, missing or wrong-book lookup that stays 506 with zero redispatches;
  - per-cap overflow, 503, 502, and one part committed while another is `Unknown`.
  Stub success leaves OPEN-ACCT-4 open, and Real release needs the positive lookup on FF-FA-00.
- **BD-512.** `e2e/acct_eliminate.sh` routes the standing sale to the REIT and the delivered-log sale to the TRS, with
  separate legal books. KA-ACCT-5 eliminates $45,000, then $15,000 with a $30,000 release, and NCI 0. It also checks
  the §857 arithmetic ($94,000; $12,000). Negatives: 510 without a graph, **514** (not 319) without a comparable or
  authority, 511 without the workpaper or a lot, and 509 for classification outside Sim.
- **Dependency.** Add BD-506 → BD-504.
- **BD-367.** Cite P2 §7.4/§7.5, not §7.6. Cover q equality, expiry and staleness 403.
- **BD-396.** The disturbance-first claim refuses P4's 331, not 310. The dispatch-first case is reconciled.
- **BD-483.** N is frozen from the disjoint pilot under the χ² bound: 625 at SD = C, 903 at the bound.
- **BD-491 and BD-492.** BD-491 uses 200 with [170, 190] and ≤ 0.0431. BD-492's alarm uses α = 0.02, n ≥ 129, and
  is `Indeterminate` otherwise.
- **BD-494.** Add OPEN-RISK-8 and the frozen carbon case pool. BET-OBL-1 counts each duty once at its first relief,
  over the year-0 cohort.
- **BD-511 and BD-513.** Add 513 negatives. KA-ACCT-1's expected cents are the cumulative values in §2.
- **Others.** The rest follow the review's bead table, with the 319 → 514 and 310 → 331 substitutions.

## 7. Checks

- `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null`: **problems=0**.
- `python3 -I planning/tools/assemble_plan.py --check`: **problems=0**, with no warning lines and every OPEN register
  row carrying "Default".
- `assemble_plan.py --out $BUILD_SSD/tmp/r3p3c/plan.md`, then `check_xrefs.py --plan …`: **xref
  problems=0** overall and 0 for P3C. FFOREST-REF-513 and 514 are cited in full at first use.
- `python3 -I planning/repro/p3c_r3_numbers.py`: `ALL OK`.
- All P3C lines are ≤ 118 columns, including the earlier over-long verb lines in §22.8 and §23.6. No CLI verb was
  renamed. Retired and alias register lines are unchanged.
