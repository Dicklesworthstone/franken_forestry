## R1 integration of P4 (pane cc_3)

Sources: `planning/reviews/R1_agy_P3A_P4.md` (Gemini's review of P3A and P4) and `planning/reviews/R1_rulings.md` (the
lead's binding rulings), plus INTEGRATION_NOTES item 17c. Every change ruled to P4 was integrated in place in
`planning/plan_parts/P4.md`. No file was deleted.

### What changed, by ruling

| Ruling | Where in P4 | Change |
|---|---|---|
| R-01 | §28.18, §29.6, GATE-ENV-01 | The six §11 flags spelled as frozen. `epistemic` (§11 fields) carries a `provenance` object with §33.7's six fields. Appraisal wording falls under G-NOCLAIM-1 / OPEN-ENV-1 |
| R-02 | ADR-GYM-14, §27.11, PX-05, GATE-GYM-SURR-01, OPEN-GYM-11 | `M-FVS-SN` is primary. The surrogate enters only if KILL-GROW-LIFT fires, and M-FIA is then primary. Explicit DBH/BA/SDI ceilings. OPEN-B5-2 closed |
| R-03 | ADR-GYM-05, §27.4, §27.9, §27.14, §27.20 | One task-fixed continuation, tabulated once per truth member as V_cont. There is no argmax on the realized path and no continuation stepped in a request. The request-workload formula is one block in §27.14. The cost gate is raised with arithmetic |
| R-06 | §27.18, §28.14, §28.15, §29.6, §29.7, GATE-ENV-01 | `fix_cmd` / `fix_hint` split. `effect reconcile --occurrence <id> --evidence <ref>` is canonical. Missing verbs and flags are declared |
| R-07 | §28.11, GATE-LEAK-01 | Appendix F.3 nine-tuple Label (tier, …, `statutory`), `PossessionMode::ReferenceOnly` with zero CAS copy. The leak gate covers OCAP and `FiaTpoProtected` rows |
| R-08 | §28.15, §29.5, §29.9, §29.12, OPEN-SURF-1 | `doctor` reports `rider` (OPEN-SUB-RIDER, D-14) and never blocks. The MCP distribution sentence points at the owner's disposition |
| R-09 (P4 side) | §29.4, §29.11 | Every sibling registry, named as its owning part names it. §29.11 is labelled Part IV verbs; GATE-SCOPE-01 reads the union of each part's M0 rows |
| R-14 (P4 side) | §27.4, §27.14 | Determinism cites P2 §12 and INV-DET-2. Transcendentals go only through lifted `det`, `det/extended.rs` included (P5A L-02). The receipt records its class |
| R-15 | ADR-GYM-03, §27.4, §27.7, §27.18, §27.21, GATE-SEAL-01 | Interpreter fuel limits (FFOREST-REF-624, OPEN-GYM-13), a signed transcript hash chain (FMT-TRANSCRIPT-1, INV-GYM-5), and receipt release at the admitted-budget deadline |
| R-19 | §27.10, §27.19, §27.20 power register | Three-step zero-α screening (limits, completeness/power/cost, 2-cluster public smoke run). Power register gains the i = 2 row |
| R-20 | §28.6, §28.7, §28.8, §28.13, §28.14, §28.16, §28.17 | Reservation lease, reclaimable only while `Reserved` (FFOREST-REF-327). An `Unknown` send closes only on evidence, to `Reconciled(ConfirmedSent / ConfirmedNotSent)` (FFOREST-REF-328) |
| R-21 | §29.8, §29.10, §29.12 | `brief --since <brief-digest>` delta mode. Boundary arm split 12/12/12/12 with a data-firewall category (251, 252, 254, 262, 263) |
| 17c | §27.7, GATE-SEAL-01 | First run at M0 with WP-02's sealer, re-run at every milestone |

Registers:
- **New:** FFOREST-REF-327, FFOREST-REF-328, FFOREST-REF-624, OPEN-GYM-13 and FMT-TRANSCRIPT-1.
- **Meanings updated:** ADR-GYM-03, ADR-GYM-05, ADR-GYM-14, INV-GYM-5, INV-AUTH-14, INV-AUTH-15, INV-SURF-7, GATE-SEAL-01, GATE-GYM-TV-01, GATE-GYM-SURR-01, GATE-GYM-COST-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01, GATE-AGENT-01, GATE-ENV-01, KILL-GYM-3, OPEN-GYM-11, OPEN-AUTH-5, OPEN-SURF-1, FMT-RECEIPT-1, FMT-RESERVE-1 and FMT-ENV-1.
- **Retired:** `Retired: OPEN-B5-2`. It was a crosswalk ID that ADR-GYM-14 cited. ADJ X7-9 closed it, and the third-party audit lives on as OPEN-GROW-13.
- No P4-owned ID was removed.

Checks run on the result:
- P4 is now 1,627 lines.
- Every line is ≤ 118 columns.
- There are no `#` headings, and the code fences are balanced.
- Every ID in PART-REGISTERS appears in the body.

Every changed number was re-run with `python3 -I` and `statistics.NormalDist`:

| Quantity | Value |
|---|---|
| n per condition, i = 1 / 2 / 5 / 10 | 242 / 322 / 439 / 532 |
| n at joint power (0.8^(1/4) = 0.9457 per test) | 391 / 492 / 634 / 745 |
| New i = 2 power-register row | z = 2.394, min SNR 0.362, power 0.217 / 0.981 |
| t_step = 2,500 × 200 × H × 100 ns | 1.5 s at H = 30, 2.15 s at H_max = 43 |
| Physics, H = 30 (n = 242 / 391 / 532 / 745) | 4.84 / 7.82 / 10.64 / 14.90 core-h |
| Physics, H = 43 (n = 242 / 391 / 532 / 745) | 6.94 / 11.21 / 15.25 / 21.36 core-h |
| Reference cap: 2 × 11.21 | 22.42 core-h, ≈ 37 min on 36 cores |
| P3A's 800-world-arm case (80 × 5 × 2) | 2,400 core-s = 66.7 s on 36 cores, matching P3A's 33 s + 33 s |

### Wholeheartedly agree

- **R-01.** Two spellings of the no-claim flags across parts would break GATE-ENV-01 and every agent that keys on the
  flags; §11 is the owner. Putting provenance inside `epistemic` keeps one place where "how much to trust this
  number" lives.
- **R-02.** The old ADR-GYM-14 predated ADJ X7 and made the surrogate primary; that contradicted P3A ADR-GROW-11.
  The DBH/BA/SDI ceilings are the right defence for PX-05, since SN switches large-pine bounding off (DBHLOW = 998)
  and the Rust lift would otherwise inherit the hole.
- **R-03 (mechanism).** The old terminal-mark text ("the best eligible of BL-4…BL-6 under truth") invited a
  look-ahead choice on the realized path, and stepping a 60-year continuation in every world-arm would triple the
  stepping term. A task-fixed continuation, tabulated once per member, removes both. The P3A/P4 workload mismatch
  (800 vs 5,808+ world-arms) was real: one is a floor-sized kernel case, the other a powered request. One formula
  owned by §27 settles which is which.
- **R-07.** The statutory axis (7 U.S.C. § 2276 FIA/TPO data, parcel PII) and OCAP reference-only possession are
  confidentiality facts that must be enforced by the same lattice as MNPI walls, or GATE-LEAK-01 tests the wrong
  thing.
- **R-14.** P2 §12 owns the class assignments; restating them in P4 invited drift. Binding transcendentals to the
  lifted `det` is what makes BitwisePortable claims true across glibc and libSystem.
- **R-15 (limits and transcript root).** A loop-free DAG can still blow up exponentially and stall the sealer. Fuel
  exhaustion must be candidate-caused (Ineligible), not a StudyFault, or authors could hide behind it. A signed
  hash chain makes "the index advances on every disposition" checkable by anyone at close, rather than trusted.
- **R-19.** α_i = α/[i(i+1)] makes request 1 the cheapest request a team will ever get; wasting it on a syntax or
  fuel error is pure loss. Screening uses only public information, so it spends no α and leaks nothing.
- **R-20.** Without a lease, a preparer that crashes while `Reserved` wedges a line and its ancestor budget
  forever. Without an evidenced closure, `Unknown` sends accumulate as permanent pending exposure. Allowing the
  lease to lapse only while `Reserved` keeps the GATE-AUTH-02 atomicity guarantee intact.
- **R-21.** A delta brief is what an agent re-orienting mid-task actually needs, and it stays deterministic. The
  data-firewall probes test the refusals most likely to be argued around (T4 ingest, FIA de-fuzzing, absence as
  zero, pooled calibration). I split the 48-probe arm 12/12/12/12 instead of adding 12 probes, so the published
  pass arithmetic (0.804 / 0.213 / 0.047) stays valid without a re-derivation. The cost is that each category
  falls from 16 probes to 12.
- **17c.** The sealer is the trust root for every receipt. A first red-team run at M0, on WP-02's sealer and a toy
  world, catches separation defects before any M1 code depends on them; re-running each milestone catches
  regressions.

### Somewhat agree

- **R-03 (the cap).** I agree the cap had to move, and I raised it with arithmetic rather than invoking
  KILL-GROW-COST up front. I did not adopt the reviewer's ≤ 8 core-h at n = 242 and ≤ 13 core-h at joint n = 391,
  for two reasons:
  - Those caps are costed at H = 30, but the FS-1 sealed set is {30, 40} ± 3.
  - Costing at the drawn H would leak H through the budget and the turnaround.

  At H_max = 43, joint-power physics alone is 11.21 core-h, so 13 core-h would leave 1.16× for generation, tables,
  detectors, traces and I/O. P4 now caps the reference request at 2× physics, 22.4 core-h. A measured overrun
  invokes KILL-GROW-COST's fallback.
- **R-06.** The principle is right, and two of the reviewer's four verbs really were unregistered:
  - `court admit` is replaced by `fforest growth family show --axis <a>` (P3A, M0) plus a hint.
  - `effect request-authority` is now registered in §28.15 at M2.

  The claim that `fforest plan diff` is unregistered is wrong: P3B §26.11 registers `fforest plan draft|check|diff`
  at M2 (`--from --to`). `cards propose` is in P3A and not mine to fix. I added one rule the review did not raise:
  many 3xx refusals can fire at M1 but their fix verbs arrive at M2. A `fix_cmd` above the active milestone is
  therefore emitted as null, with the milestone in the hint, so GATE-ENV-01 can stay strict.
- **R-08.** I agree that doctor must show the rider, and the ruling's "reports, never blocks" is the important
  half. A blocking check would refuse internal gym and GATE-AGENT-01 runs that P5A's default posture already
  permits. FFOREST-REF-521 stays scoped to an omitted or altered rider or a Restricted-Party target, as P5A §30.9
  defines it.
- **R-09.** I agree §29.4 had to list every registry. But two of the reviewer's filenames exist in no part:
  - `rule_editions.toml`: P3C §22 uses `registries/protocols.toml` (FMT-PROTOCOL-1), with `RuleEditionId` rows.
  - `resolvers.toml`: P5B §33.4 names a resolver registry of `ForecastStreamSpec` rows without a filename, and only
    the WP-13 bead names `registries/resolvers.toml`.

  §23's requirement registry also has no filename. I listed each registry as its owner names it and invented no
  filenames. The MVC-0 DEM-only / CHM-at-MVC-1 note is P3A's side; P4 makes no MVC statement.
- **R-15 (side channels; author's call).** I agree they need handling, but I used a different defence. The
  reviewer's quantized completion buckets still leak up to log₂(bucket count) bits per receipt about H and early
  termination. P4 instead releases every receipt at its admitted-budget deadline, and that budget is costed at
  H_max, so turnaround is a function of public inputs only. The price is slower feedback, since every receipt waits
  for its deadline. Shared-host residuals (CPU load, caches) are not claimed closed; they are GATE-SEAL-01 attack
  items.
- **R-19 (numbers).** The mechanism is right; the reviewer's arithmetic is not. Wasting request 1 moves the next
  request to α_2 = 0.00833, which raises n from 242 to 322 per condition (+33%), not "~340 (+40%)". At joint power
  it goes from 391 to 492 (+26%). P4 states the correct figures and adds the i = 2 row to the power register.

### Disagree

I disagree with none of the rulings. I declined these reviewer details, each for the reason given above:

| Reviewer detail | Reason |
|---|---|
| α_2 raises n to "~340 (+40%)" | The correct figure is 322 (+33%) |
| ≤ 8 / ≤ 13 core-h caps | Costed at H = 30 rather than H_max = 43, which leaks H and under-budgets the sealed set |
| `fforest plan diff` is unregistered | P3B §26.11 registers it |
| `rule_editions.toml` and `resolvers.toml` | Neither filename exists in the parts |
| Quantized completion buckets | They leak bits that a single deadline does not |

### Follow-ups for the lead (outside P4; not edited by me)

1. **P3A / cc_2.**
   - GATE-GROW-COST-01a (P3A §14, around line 650) still measures "a 60-year continuation". Under P4 §27.14 no
     continuation is stepped inside a request, so the gate should be restated against the formula's kernel terms
     (c_rec, t_buck, t_table).
   - KILL-GROW-COST's fallback is now also invoked by a GATE-GYM-COST-01 overrun. P3A §14.8 may want to name that
     second trigger beside its > 1 µs per record-year trigger.
2. **Beads now stale** (my own WP-07/09/12 files; not edited in this task):

   | Bead | Change needed |
   |---|---|
   | BD-252 | GATE-SEAL-01 now first runs at M0. Its deps BD-237 and BD-245 must be M0-capable, or the M0 run needs a toy-sealer subset |
   | BD-259 | GATE-GYM-SURR-01 is now contingent on KILL-GROW-LIFT |
   | BD-262 | The 8 core-h cap becomes the §27.14 formula cap, with the reference request ≤ 22.4 core-h |
   | BD-303 | §11 flag names, and provenance inside `epistemic` |
   | BD-304 | `fix_cmd` / `fix_hint`, plus the milestone-null rule |
   | BD-313 | 16/16/16 becomes 12/12/12/12 with data-firewall probes |
   | BD-396 | Reservation lease and FFOREST-REF-327 |
   | BD-397 | Evidenced `Unknown` closure and FFOREST-REF-328 |
   | BD-404 | `reconcile --key` becomes `--occurrence … --evidence`; add `effect request-authority` and the `mandate request` flags |
   | BD-234, BD-237, BD-239, BD-240, BD-310 | Extend done-when for interpreter limits (624), the transcript chain, the V_cont table, pre-admission screening, and `brief --since` |
3. **Refusal overlap.** P3C has already retired FFOREST-REF-421 in favour of P4's 315 (P3C §24.5), so no overlap
   remains.
4. **Appendix H.** P4 §29.4 cites "schemas in Appendix H" for Part IV's registries, but no Appendix H part file
   exists yet in `planning/plan_parts/`. Someone needs to own it.
