## R1 integration of P3C (Part III-C, §21–§25)

Sources:
- `planning/reviews/R1_agy_P2_P3C.md` (Gemini's review).
- `planning/reviews/R1_rulings.md` (the lead's second table and CC-03).
- `planning/reviews/R1_cc_P5A_P5B.md` item CC-03.
- The MOR audit fact on Washington: `.mor/run-20261127T233000Z/audit/AUD02.jsonl:22` (AUD02-C098) and
  `repro/aud02_sources.txt` [S8].

Everything was integrated in place in `planning/plan_parts/P3C.md`, and no file was deleted. A pre-edit copy is in
the writer's scratchpad. Checks:
- `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` gives problems=0.
- Every line is ≤ 118 characters, and every heading is `##` or `###`.
- Every body ID P3C owns is registered. Every foreign ID it cites exists in its owner's part: P2's 490, 491, 122, 101,
  104 and 109; P4's 314 and 315; P5B's 252 and 260; and P5A's 563.

Beads were regenerated: `beads_WP-11h.tsv`, `beads_WP-15.tsv` and `beads_WP-16.tsv`. `p3c_beads_check.py` reports no
errors, and the full assembled graph has 0 cycles and 0 unknown dependencies.

### Wholeheartedly

| Ruling | Change in P3C | Why I agree |
|---|---|---|
| R2-04 | 404 → P2 490; 405 → P2 122; 406, 407 → P2 491; 126 → P2 101 (exit 8); 411 → P5B 252 (exit 7); 417 → P2 109; 419 → P2 104 (§21.7, §22.7, §23.5, §24.5). Retired lines kept in PART-REGISTERS; header updated | One condition, one code (R1 refusal-ownership rule). P2 now numbers 490/491 and makes 101 exit 8, so the cites are live |
| R2-05 | `VolumeBasis`, `SendState` and the local `OccurrenceId` are removed. `ScaleTicket` uses `MeasurandId` + `ExactQty` (P2 §8). `WorkOrder` holds P4 §28.6's `OccurrenceId`, and its state lives in the §28.6 ledger. ADR-FIELD-01/06 and INV-FIELD-3 are rewritten | Basis is P2's and effect state is P4's |
| R2-07 | Lags corrected (below); `PX-7` → "P4 PX-16, from B3 PX-7"; `Sovereign` cites §28.11 and App. F.3 and gains `possession: PossessionMode` (ReferenceOnly default, R-07); INV-GYM-0x → INV-GYM-x; INV-B7 → INV-AUTH; OPEN-B7 → OPEN-AUTH | Each figure and ID was checked against its owner |
| R2-09 | `damage(ctl, &mut StandView<'_>, ev) -> (DamageClaim, StepWitness)`, plus new INV-RISK-5 (salvageable + unrecoverable + consumed = killed volume within 10⁻⁶) | Without a witness, F-11 cannot close across a disturbance |
| R2-11 | Workpaper inside both FA caps (128 rows, 8,192 bytes); deterministic packing sorted by (party, product, unit, source digest); key gains `:p<part>`; a changed row set is a new generation | Same input gives the same parts and keys, so retries stay idempotent |
| R2-14 | `effects: Vec<RequirementEffect> /* ≥ 1 */`; INV-OBL-3 emits a `PlanLineStaleNotice` so §28.7 lines recheck at send | ADR-OBL-01 already said "one or more effects", and the type contradicted it |
| R2-15 | Every refusal table uses `fix_cmd` / `fix_hint` (R-06); verbs `hazard placement show` and `hazard vintage show` registered in §21.8; field effects use §28.15's `effect execute --confirm`, `effect status <digest>` and `effect reconcile`; `protocols.toml` is marked a §29.4 registry; `tax_rules.toml` is named in §25.4 | GATE-ENV-01 can parse the fixes, and every cited verb exists |
| MOR fact | §22.4 and OPEN-CARB-2 now say Washington Ecology **adopted** its U.S. Forest offset protocol (ch. 173-446 WAC) on 2026-06-16, effective 2026-07-17. It replaces Ecology's CARB 2015 protocol and draws on CAR v5.1 (WSR 26-03-095; AUD02-C098). The row stays `Unregistered` until its text is read | The audit fetched and hashed the adoption page; "draft" was wrong |
| CC-03 | §25 is the single FA-bridge definition (below) | Two definitions with different exits would ship two behaviours |

### Somewhat

- **R2-01 (gate sizing). The diagnosis is right, but the reviewer's fixes fail the ruling's own test.**
  - Confirmed: the old GATE-ACCT-02 passes a 0.95/0.05 system with 0.7358¹⁸ = 0.0040. The old GATE-FIELD-03 passes
    0.380 at 0.95/0.05. GATE-FIELD-02 needs independent biases.
  - The reviewer's n = 60 ACCT design (≥ 56, ≤ 4) passes all 18 arms at 0.98/0.02 only with 0.881, and one arm at
    0.90 passes with 0.271.
  - The reviewer's FIELD-03 n = 100 design (≥ 95, ≤ 5) passes one bad arm with 0.058; its 0.0033 assumes both arms
    are bad.
  - The reviewer missed three gates:
    - GATE-RISK-BACKBONE-01: 90% each over 6 checks passes only 0.9⁶ = 0.53.
    - KILL-RISK-PHYS: 12 cases pass 0.974 at 0.9 and 0.493 at 0.7, so they cannot discriminate.
    - GATE-OBL-01: one seed bounds misses only below 22.1%.
  - All were resized (table below).
- **R2-10 (§611/§194). The reviewer's formula is right, but two of its specifics are wrong.**
  - Checked against Cornell LII 26 CFR 1.611-3 and 26 U.S.C. 194, fetched 2026-11-27 (local copies are hashed in
    the writer's scratchpad).
  - The unit is (opening basis + cost of units acquired + capital additions) ÷ (opening units + units acquired ± the
    estimate correction), per ¶(b)(2). Growth or utilization revises the units "but not the basis for depletion"
    (¶(e)). Depletion stops at basis plus additions (¶(c)(2)). These are now in `DepletionYear` and INV-ACCT-4.
  - Reviewer wrong:
    - The trust exclusion is §194(b)(1)(B)(iii) ("in the case of a trust, zero"), not "(b)(3)".
    - P3C's old text was not wrong, only ambiguous about whether (a) also excludes trusts. It does not.
  - How immature basis "recoverable through depletion allowances" (¶(d)(3)) enters the unit is not stated in the
    regulation, so it stays [U] (`recruited` is a policy input).
  - §194 now has `tax_year`, the (b)(1)(B) caps, the (b)(2) controlled-group rule and the monthly 84-month schedule
    (6, 12 × 6, 6 months), with each month taking basis ÷ months left, per §194(a).
- **R2-19 (tail and windthrow), within the ruling.** The tail is a body-fitted law spliced at a registered threshold
  to a tail family under UU, and a GPD with shape ξ in the UuTerm is one member, not the only one. Windthrow placement
  uses §13 `Adjacency.bearing_ddeg` facing the storm track, harvest-opened edges included (P3A.md:124).
- **R2-20 (avoidable reversal).** Tracking is right: `VintageBlock { year, credits, buffer, avoidable_exposure }`.
  - Reviewer wrong: the operator's liability is a **credit surrender**, not "cash replacement" (B6:250–251, CAR v5.0).
  - The exposure is a Contract claim in tCO2e, priced only at an `Assumed` replacement price (OPEN-CARB-4).
  - X6 A-15 could not re-check it, and v5.1's terms are [U] (OPEN-CARB-1).

### Not at all

No ruled change was refused. I declined three of the reviewer's specific fixes:
- **R2-04:** it would have re-exited 411 to 7. I retired 411 into P5B 252, because a second code for one condition
  breaks the R1 rule.
- **R2-05:** it would have copied `EffectState` into `WorkOrder`. A copied state can drift, so the ledger stays the
  only state.
- **R2-09:** it named a `StandSliceMut` type. That type does not exist; P3A's type is `StandView` (P3A.md:554).

### Re-derived numbers (exact binomial, App. D.6)

| Gate | Design | At spec | At alternative |
|---|---|---|---|
| GATE-ACCT-02 | per class: unambiguous 20/20 caught, 0/20 flagged; perturbed n = 142 per arm, ≥ 134 caught, ≤ 8 false; 9 × (40 + 284) = 2,916 fixtures | unambiguous P = 1; each perturbed arm 0.9976, all 18 0.958 (0.98/0.02) | a 13.9% miss rate passes 20/20 with 0.05; an arm at 0.90/0.10 passes ≤ 0.048 |
| GATE-FIELD-03 | ≥ 98/103 caught, ≤ 5/103 false | 0.982 per arm, 0.965 jointly (0.98/0.02) | ≤ 0.048 per arm at 0.90/0.10 |
| GATE-FIELD-02 | coverage in [170, 190] of ≥ 200 independent biases (one per world × cruiser–mill pair) | 0.987 at 0.90 | 0.043 at 0.80; 0.030 at 0.975 |
| KILL-RISK-PHYS | 41 cases, ≥ 34 in band, 0 unambiguous sign inversions | 0.952 at 0.9 | 0.046 at 0.7 |
| GATE-RISK-BACKBONE-01 | k registered checks, each at level 1 − 0.05/k | ≥ 0.95 jointly under any dependence | at k = 6 a 4.3-SE error passes ≤ 0.05 (normal approx.) |
| GATE-OBL-01 | 3 seeds: 36/36 move, 0/144 false | P = 1 | miss < 8.0%, false < 2.1% |
| GATE-OBL-03 | census of FS-1 cells | not a sample | — |

The zero-failure gates were already correct: 1 − 0.05^(1/n) gives 0.058 at n = 50 and 0.0149 at n = 200.

### R2-07 lag check

- **P5B.md:389:** LANDFIRE takes about 9 months (2026-09-30 for 2025), NBAC about 5 months, and both are 17–21 months
  after registration.
- **MOR C060 (P02-C06):** LANDFIRE year Y lands on 30 September of Y+1, which is 21 months after R. A whole MTBS year
  takes about 21–33 months and was unconfirmed after FY2026.
- **P3C §21.1 now reads:** about 9 months after year end (21 after a 1 January registration), NBAC about 5 (17), and
  MTBS 21–33 months.
- **Reviewer:** right on the error. It cited "§10.4" for MTBS, but the anchor is P5B §33.9.

### CC-03: §25 is the single FA-bridge definition

All three items below follow FA `README.md` at `b91345bc`, read with `git show` only.

- **Evidence import** (ADR-ACCT-10):
  - Each triple member enters by `fa document add <file> --kind <k> --grade <g> --book <b> --json` (:59).
  - Its oid is recorded as `Imported{doc}`.
  - The grade is the true origin: the bridge's Workpaper is `AgentUpload`, and only a human-supplied file is
    `HumanUpload`, because FA checks presence and kind, not content (:80).
  - The oid then rides on `fa post --intent … --evidence <oid> --dry-run --plan-out` (:60).
- **Working-directory confinement:**
  - Every `fa` call runs in a fresh `<world>/fa-work/<key-digest>/`, which holds its inputs and outputs. FA confines
    file I/O to the caller's working directory or the daemon's file root (:1935).
  - Outputs are copied into CAS afterwards.
- **Idempotency key:**
  - FMT-FAKEY-1 is `fforest1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>:p<part>`, sent verbatim as
    the intent's `idempotency_key` (:48).
  - Dry runs consume no key (:1793), and commit does.
  - `Unknown` is cleared only by reconciling the key (lookup by key [U], OPEN-ACCT-4), never by a resend.
- **Codes and exits:**
  - Pin, binary or reply-schema drift, and an unparseable reply after a dry run, are 505 (exit 8).
  - A lost acknowledgement, and an unparseable reply after a commit, are 506 (exit 9).
  - FA unreachable is 504 (exit 5). FA's own 3, 6 or 7 is 507.
  - `FaPin` gains `binary_digest`, checked before every call.
  - Verbs: `fforest fa slot commit <key> --plan <digest>` (a §28 release in Real) and the expanded `fforest fa pin
    show`.
- **GATE-FA-02** (§25.7, M0 from commit 1, then every PR):
  - Threshold: 0 FA packages in every forestry `Cargo.lock`.
  - Method: `xtask check-runtime-ids` reads `cargo metadata` and every workspace's `Cargo.lock`, and fails on any
    package named `fa` or `fa-*` or sourced from the FA repository.
  - Planted negative: an `fa-*` dependency in `fforest-market` must fail with P5A's FFOREST-REF-563 (exit 8).
  - It is deterministic, so a clean build always passes. BD-500 now says this.
- **Coordination:** FMT-FAKEY-1 stays registered in P5A until P5A integrates CC-03. P3C carries a register comment so
  the ID is not duplicated in the meantime.

### Cross-part asks

- **P5A:**
  - Drop FMT-FAKEY-1 (P3C registers it with `:p<part>`) and retire 560–562 unissued.
  - Keep 563 FaLinkRefused (exit 8), which GATE-FA-02 cites.
  - Cite §25 for types, verbs, codes and exits.
- **P4:**
  - Adopt the event name `PlanLineStaleNotice` at §28.7.
  - P4.md:979 says "§21 `ReliefPending`", but it is §23's state.
  - §29.4 (P4.md:1297) should name `registries/requirements.toml` (FMT-REQSET-1, §23) and `registries/tax_rules.toml`
    (FMT-TAXRULE-1, §25).
- **P2:**
  - None outstanding: 490 and 491 are numbered, and 101 is exit 8.
  - P3C retires 126 into 101 rather than keeping a specialised code (P2 flag 3); see the next section.
  - P3C registers OPEN-RISK-2 as an alias of OPEN-CLAIM-1 (R2-12).

### Decision on 126 CarbonPoolNotConserved (coordinator item)

Decision: 126 is a pure conservation residual, not a carbon booking error. It is retired. The register line reads
"FFOREST-REF-126 | Retired: see P2 §9.5 FFOREST-REF-101 ConservationResidual (exit 8)", and the §22.7 row cites
P2 101 at exit 8.

Why it is a residual:
- The carbon ledger books nothing of its own. Every pool flow is derived from §14 growth, §21 damage and the volume
  ledger's harvest.
- So a non-conserving commit is a failed verification, like P3A 130 (exit 8). It is not a missing booking.
- An unbooked harvest is caught upstream by P3A's 711 RollForwardResidual (exit 3), whose fix is "book the missing
  flow".
- A plot stock that disagrees with the flows is P2's 215 ConflictedSources, not a residual (P2 §9.5).

§22.4's carbon-ledger paragraph now says all of this, so no reader looks for a specialised code.

### Beads changed (`tools/p3c_beads.py` regenerated)

- **BD-367:** 41-case table; P2's 122 and 491.
- **BD-368:** `PlanLineStaleNotice` test.
- **BD-380:** tail family under UU; edge-bearing windthrow; `damage` StepWitness test.
- **BD-381:** P2's 490; `fix_cmd`.
- **BD-382:** ≥ 1 effect; P2's 491.
- **BD-384:** Bonferroni checks.
- **BD-386:** 36/36 and 0/144.
- **BD-474:** 34/41.
- **BD-477:** AUD02 pin; WA row `Unregistered`.
- **BD-480:** P2's 101; vintage buffer and avoidable exposure.
- **BD-485:** `possession`; P5B 252.
- **BD-487, BD-488:** `MeasurandId`, `ExactQty`; P2's 109 and 104.
- **BD-491:** independent biases, band arithmetic.
- **BD-492:** 98/103 and 5/103.
- **BD-500:** `check-runtime-ids` method and 563.
- **BD-504:** `:p<part>`, `idempotency_key`, cwd, evidence grade, dry-run key.
- **BD-505:** byte cap and deterministic packing.
- **BD-507:** over-cap parts.
- **BD-511:** `DepletionYear` formula, ¶(c)(2) cap, §194 monthly schedule.
- **BD-517:** the n = 142 two-arm design.

`beads.tsv` is the lead's assembled file and was not edited, so BD-500's old text there needs re-assembly.

### Length

P3C is 1,225 lines against a 950–1,150 target; it was 1,150 before R1.
- §25 grew by 40 lines: CC-03 (ADR-ACCT-10, the GATE-FA-02 method, the pin, verbs and exit mapping) plus R2-10/11.
- The other R2 rulings and the 126 note add about 34 lines across §21–§24.

P5A §34 sheds its duplicate bridge types, verbs and codes under CC-03, so the plan as a whole does not grow. I did not
cut verified anchors to meet the cap. If the lead wants 1,150, the cheapest cuts are the §25.1 FA-facts table and the
§21.4 discovery prose.
