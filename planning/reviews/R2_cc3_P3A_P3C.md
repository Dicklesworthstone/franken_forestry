# R2 review — P3A §13–§16 and P3C §21–§25 (cc_3)

Scope: `planning/reviews/R2_inputs/R2_P3A_P3C.md`, read whole, against `planning/PLAN_SPINE.md` and
`planning/reviews/R2_RULES.md`. I authored neither part. The extract carries assembled text (canonicalized MOR IDs),
so every hunk below quotes the raw part files instead: `planning/plan_parts/P3A.md` and `planning/plan_parts/P3C.md`,
with their line numbers as of this review. No plan file was edited.

Weighting: domain correctness first (biometrics, FVS-SN, FIA estimation, Faustmann/LEV, CAR, §631/§194/Reg. 1.611-3,
CWA §404(f)), then the Part IV interfaces (gym, authority), then R2 compliance (one home, self-containment, ADR
"why/rejected"), then size. Every number I dispute is re-derived in the change that disputes it. Byte counts are
hand tallies from the diff text (UTF-8, multibyte symbols counted), good to about ±3%; the shell could not start
because the scratch volume is full (Verification log).

## Ranked summary

| Rank | ID | Change | Section(s) | Kind | Net bytes |
|---|---|---|---|---|---|
| 1 | RV-01 | Define the one VOI engine, `VoiEstimate`, with draws, SE and stopping rule; add REF-714 | P3A §14.6, §14.7 | R2 ruling; new feature | ≈ +2,560 |
| 2 | RV-02 | RECOVER-01's "every coefficient within 2 SE" fails a correct estimator; use the joint Wald region | P3A §14.8 | Gate arithmetic | ≈ +215 |
| 3 | RV-03 | Agents cannot propose `Elicited` cards (P4 §29.4); define the elicitation protocol §15 owes P4 | P3A §14.7, §15.3, §15.6, §15.7 | Authority interface | ≈ +735 |
| 4 | RV-04 | GATE-CARB-02's SE target and KILL-CARB-CFBRANCH cannot fire at gap ≈ 0; add a credit floor and TOST | P3C §22 | Gate/kill arithmetic | ≈ +500 |
| 5 | RV-05 | KA-1a's T* = 28 has no stumpage table behind it; pin one, then cite it instead of restating values | P3A §15.1, §15.3, §15.8 | Known answer; dedupe | ≈ +315 |
| 6 | RV-06 | GATE-ACCT-01 names no fixture; state §194, §611 and §631(a) known answers to the cent | P3C §25.7; P3A §14.9 | done_when outcome; tax | ≈ +1,635 |
| 7 | RV-07 | FIA derived columns are model output (NSVB, 2023); resolve on measured attributes, pin the edition | P3A §14.3, §14.8; P3C §22 | FIA estimation | ≈ +1,060 |
| 8 | RV-08 | KILL-GROW-COST's M1 trigger (1 µs) is 3.3× past certain M2 failure; set 300 ns; cut P4's restated table | P3A §14.4, §14.8 | Kill arithmetic; dedupe | ≈ −110 |
| 9 | RV-09 | State §404(f)'s exemption conditions and recapture predicate in ADR-OBL-06 | P3C §23.3 | Regulatory; self-containment | ≈ +500 |
| 10 | RV-10 | Canopy d and z0 scale with stand height; the fixed [U] ranges fit 25–55 m canopies, not FS-1 | P3C §21.3 | Wind physics | ≈ +360 |
| 11 | RV-11 | Fail-closed SDImax default if FIADB's `SDIMAX_RMRS` is empty in the Gulf South [U] | P3A §14.4 | FIA data risk | ≈ +165 |
| 12 | RV-12 | FS-1 Fermi uses a 30 t/ac thin; §15.1's fixture thins 20 t/ac; cite OPEN-ACCT-3 | P3C §24.1, §25.3 | Consistency; xref | ≈ +110 |
| 13 | RV-13 | OPEN-LB-6: FIA's plot eco unit is `PLOT.ECOSUBCD`, not an unknown | P3A §13.9 | FIA data | ≈ +50 |
| 14 | RV-14 | Fold §21.2's verdict table into ADR "Rejected" lines (pattern for every verdict table) | P3C §21.2–§21.3 | R2 §2 | ≈ +30 |
| 15 | RV-15 | State the Hargreaves formula and Daymet's 365-day calendar for the HOLDOUT-01 index | P3A §14.8 | Self-containment | ≈ +245 |
| 16 | RV-16 | ADR-RISK-03: show why ~42 years give q95 no upper bound | P3C §21.3 | Self-containment | ≈ +180 |
| 17 | RV-17 | "contributes 0.15%" is a relative SD; the variance share is 0.095% | P3A §14.1 | Number fix | ≈ +50 |
| 18 | RV-18 | P3C extends P4's `ScenarioIndex` in prose; cite P4 §27.4 and ask it to own the fields | P3C §21.6 | R2 §1 one home | ≈ +20 |
| 19 | RV-19 | ADR-ACCT-07 restates ADR-GROW-08's identity; cite it and add the rejected alternative | P3C §25.3 | R2 §2/§3 | ≈ +70 |
| 20 | RV-20 | ADR-GROW-07's survival sentence reads "exactly 1 − (1 − p_5)"; state what it means | P3A §14.3 | Editorial | ≈ +115 |

Net, all twenty: ≈ +8,800 bytes. RV-01 and RV-06 are most of that, and both are content R2 requires: the VOI
ruling, and a done_when that names its fixture. RV-14's verdict-table pattern is the offset. Applied by the owners
to §14.2, §15.2, §16.2 and §22.2–§25.2, I estimate it at −3 to −4 KB from line lengths [estimate, not measured].

## Detailed changes

### RV-01: One VOI engine, `VoiEstimate`, in §14.7

**Analysis.** R2_RULES §3 rules that VOI is one engine, `VoiEstimate`, defined in §14.7. It works over
`registries/measurements.toml`, runs on the lifted `fs-voi` and lives in `fforest-growth::inventory`, and §14.7 holds
its draw counts, target SE and stopping rule. Today §14.7 has only a verb row whose result reads "value of
information … OPEN without an observation model". No type, loop, draw count, SE or stopping rule exists, and P3B's
`fforest decision voi` (§26.11; P3B.md:1010, :1154) has nothing to call. VALIDATION_PROBE_R1 finding 6 raised the same
gap. The R2 checks would also fail: "OPEN without …" is a tested refusal with no code (R2 §1).

The change does four things:
- It defines the struct, with every field typed.
- It states the preposterior loop. The loop reuses the realization set by importance reweighting: it costs n
  operator simulations and n decision evaluations, not n × W nested fits.
- It fixes the draws: n = 256 doubling to 4,096, a five-look Bonferroni stop at |net| ≥ 2.576·SE (5 × 0.01 = 0.05
  family-wise), a cost-relative SE floor of 0.05·c, and an ESS degeneracy rule.
- It turns the OPEN into FFOREST-REF-714, the next free code in §14's 700 block.

**Part IV interface.** VOI is computed on the actor's own belief and never on sealed members (INV-P1). The same
`ObservationOperator` (ADR-GROW-05) simulates a bought measurement in Sim, so §27 can score the realised value of a
measurement action against the planner's estimate, with no second sensor model that could be gamed.

*Rejected:*
- Nested Monte Carlo: W× the cost.
- A Gaussian preposterior approximation: decision values are kinked at action switches.
- A separate engine in §26: two answers to one question, which is what the ruling forbids.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:787 @@
-### 14.6 Refusals (FFOREST-REF-700…713; 707 and 713 retired)
+### 14.6 Refusals (FFOREST-REF-700…714; 707 and 713 retired)
@@ P3A.md:804, insert after the FFOREST-REF-713 row @@
+| FFOREST-REF-714 | VoiObservationModelMissing | VOI asked for a measurement whose `registries/measurements.toml` row has no `ObservationOperator` spec or no cost | register the error model and cost, or choose a registered measurement | 3 domain-law refusal |
@@ P3A.md:827 @@
-| `fforest inventory voi` | `--measurement cruise\|recruise\|lidar --stands <ids> --decision <card>` | value of information under the card's own decision rule, net of cost; OPEN without an observation model | M2 |
+| `fforest inventory voi` | `--measurement cruise\|recruise\|lidar --stands <ids> --decision <card>` | `VoiEstimate` (below): net value under the card's own decision rule, SE and verdict; FFOREST-REF-714 without an observation model | M2 |
+
+```rust
+// fforest-growth::inventory (→ fforest-belief at M2). The only VOI engine (R2 ruling); §26.11 calls it.
+pub struct VoiEstimate { pub measurement: MeasurementId, pub card: DecisionCardRef, pub set: RealizationSetId,
+    pub n: u32, pub looks: u8, pub evsi: Money, pub cost: Money, pub net: Money, pub se: Money,
+    pub degenerate: u32, pub verdict: VoiVerdict }   // Buy | DoNotBuy | BreakEven | Indeterminate
+```
+
+- **VOI engine (DESIGN).** `fforest inventory voi` and P3B's `fforest decision voi` (§26.11) both call
+  `VoiEstimate` on the lifted `fs-voi` [U: its API is not read; this loop is the contract it must meet].
+  - *Inputs.* The card's slate and decision rule (§26); one `registries/measurements.toml` row with its error
+    model and cost c > 0; the actor's `RealizationSetId` (W = 64). Truth draws come from the actor's belief, never
+    from sealed members (INV-P1), so one estimate serves Real, Shadow and Sim.
+  - *Loop.* Per outer draw i: take a world draw and stand realization θ_i; simulate y_i with the measurement's
+    `ObservationOperator` (ADR-GROW-05); reweight the W draws by `log_lik(y_i)`; pick a*(y_i) by the card's rule;
+    record d_i = V(a*(y_i), θ_i) − V(a*_prior, θ_i), paired on θ_i. EVSI = mean d_i, net = EVSI − c, SE = sd/√n.
+  - *Draws and stopping.* n = 256, doubled at each look up to 4,096 (five looks). Stop at the first look with
+    |net| ≥ 2.576·SE (Bonferroni over five looks keeps the family-wise error ≤ 0.05) → `Buy` or `DoNotBuy`, or
+    with SE ≤ 0.05·c → `BreakEven`; otherwise `Indeterminate` at 4,096, with its interval. A reweighting with
+    ESS < W/8 is degenerate, and more than 5% degenerate draws make the verdict `Indeterminate`.
+  - *Gym.* A measurement bought in Sim or Shadow is a plan action the same operator simulates, so §27 scores its
+    realised value against this estimate, with no second sensor.
+  - *Why:* reweighting reuses the realization set, so an estimate costs n operator calls and n decisions, not
+    n × W nested fits. *Rejected:* nested Monte Carlo (W× the cost); a second engine in §26 (two answers).
@@ P3A.md:1542 (register), insert after @@
+FFOREST-REF-714 | VoiObservationModelMissing (exit 3) | 14.6
~~~

Net: ≈ +2,560 bytes. The code block is ≈ 430, the engine bullets ≈ 1,840, the refusal row ≈ 210, the verb cell +25
and the register row ≈ 56.

### RV-02: GATE-GROW-RECOVER-01 must test recovery jointly

**Analysis.** The rule is "PASS if ≥ 90 [of 100 replicates] have every target coefficient within 2 SE", and the
arithmetic beside it, P(PASS | calibrated, p = 0.954) = 0.994, takes p = 0.954 as the per-replicate success rate.
That holds only for one coefficient. Under correct calibration each coefficient's z is N(0, 1), so
P(|z| ≤ 2) = 0.9545 per coefficient, and "every coefficient" with k independent coefficients succeeds with 0.9545^k.

Re-derived with an exact binomial (probe §2):

| k | Per-replicate p | P(PASS) |
|---|---|---|
| 2 | 0.911 | 0.725 |
| 5 | 0.792 | 0.0034 |
| 8 | 0.689 | 5 × 10⁻⁷ |

M-FVS-SN's DDS for loblolly alone carries the `DGCONS` site terms and 11 eco-unit dummies, plus BA, PBAL, size and
crown terms. So k ≫ 5, and a correct lift fails this M0 gate almost surely, which triggers KILL-GROW-LIFT's
remediation cycles for nothing.

The fix: a replicate passes if (β̂ − β)ᵀ V̂⁻¹ (β̂ − β) ≤ χ²_k(0.9545). That region has coverage 0.9545 for any k
(asymptotically), so the stated 0.994 / 0.099 / 0.006 hold unchanged (probe §14), and it accounts for correlated
coefficients (eco dummies against the intercept), which the per-coefficient rule ignores.

*Rejected:*
- A Bonferroni per-coefficient band (z = 2.81 at k = 10): conservative, and blind to correlated bias.
- Per-coefficient coverage across replicates: tests marginal calibration only.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:848 @@
-| GATE-GROW-RECOVER-01 | Known answer | M0 [month 2] | 100 replicate datasets simulated from M-FVS-SN on FIA's design; PASS if ≥ 90 have every target coefficient within 2 SE | P(PASS \| calibrated, p = 0.954) = 0.994; P(PASS \| p = 0.85) = 0.099; P(PASS \| p = 0.80) = 0.006 (X-B2-5 §4) |
+| GATE-GROW-RECOVER-01 | Known answer | M0 [month 2] | 100 replicate datasets simulated from M-FVS-SN on FIA's design. A replicate recovers if its k target coefficients lie jointly in the 2-SE-equivalent region (β̂ − β)ᵀ V̂⁻¹ (β̂ − β) ≤ χ²_k(0.9545). PASS if ≥ 90 recover | p = 0.9545 per replicate for any k when calibrated: P(PASS) = 0.994; at p = 0.85, 0.099; at p = 0.80, 0.006. Requiring every coefficient within 2 SE gives p = 0.9545^k: P(PASS) = 0.725 at k = 2, 0.0034 at k = 5 (DERIVATION) |
@@ P3A.md:1544 (register) @@
-GATE-GROW-RECOVER-01 | Parameter recovery ≥ 90/100 within 2 SE, M0 | 14.8
+GATE-GROW-RECOVER-01 | Parameter recovery ≥ 90/100 inside the joint χ²_k 2-SE region, M0 | 14.8
~~~

Net: ≈ +215 bytes.

### RV-03: `Elicited` cards come only from a named human (P4 §29.4)

**Analysis.** P4 §29.4 (P4.md:1302-1304) says: "No verb proposes an `Elicited` card: an agent's draft is a quarantined
`Assertion` (§28.12) that adoption never reclassifies, and a card is `Elicited` only when a named human enters it under
a registered elicitation protocol (§15)." P3A contradicts it in four places:
- FFOREST-REF-143's `next_actions` says "propose an Elicited card (quarantined)".
- §15.7's worked example says "propose an Elicited card through quarantine".
- §15.7 May says "propose cards".
- §14.7 May says "propose cards and fits, which enter quarantine".

An agent that follows REF-143's hint hits P4's rule. Worse, the hint invites exactly the laundering P4 forbids: an
agent-authored response band becomes the card its own policy is scored on.

P4 also points at "a registered elicitation protocol (§15)", and §15 defines none. ADR-REG-04 says only "Cards
default to Elicited bands". The change adds the minimum a protocol needs to be checkable: who (named elicitor and
experts), what (relative response at a stated age and dose), when, and how the band is formed. The band is the hull
of the experts' 5th–95th intervals: deterministic, and it keeps the expert disagreement that a pooled mean hides,
which is what ADR-GROW-04(4)'s same-sign rule needs to see.

*Rejected:*
- Letting adoption reclassify an agent draft: P4 forbids it.
- A linear opinion pool: it narrows the band whenever the experts disagree in location.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:834-835 @@
-- **May.** Build cuts; assimilate recorded or synthetic evidence; project and contrast; propose cards and fits,
-  which enter quarantine; buy measurements as plan actions in Sim and Shadow.
+- **May.** Build cuts; assimilate recorded or synthetic evidence; project and contrast; draft cards and fits as
+  quarantined Assertions (P4 §28.12), never as `Elicited` cards (ADR-REG-04); buy measurements as plan actions in
+  Sim and Shadow.
@@ P3A.md:1038-1041 @@
-- **ADR-REG-04: Treatment effects only through response cards.** A treatment with no card for the stand type is
-  refused, never simulated as zero effect. Cards default to Elicited bands. A trial-calibrated card needs a
-  source, a validity box and a held-out Intensive-Trial stratum (B5 A3). *Why:* FIA cannot identify responses
-  (X-B2-7), and a silent zero is a claim.
+- **ADR-REG-04: Treatment effects only through response cards.** A treatment with no card for the stand type is
+  refused, never simulated as zero effect. Cards default to Elicited bands. A card is `Elicited` only when a named
+  human enters it under a registered elicitation protocol (the rule P4 §29.4 enforces). The row names the
+  protocol, elicitor, experts, quantity (relative response at a stated age and dose) and date; the band is the
+  hull of the experts' stated 5th–95th percentile intervals. An agent's draft stays a quarantined Assertion
+  (P4 §28.12). A trial-calibrated card needs a source, a validity box and a held-out Intensive-Trial stratum
+  (B5 A3). *Why:* FIA cannot identify responses (X-B2-7), a silent zero is a claim, and an agent-set band would
+  let the actor choose the response its policy is scored on. *Rejected:* agent-proposed Elicited cards; a
+  pooled-mean band, which hides the expert disagreement the hull keeps.
@@ P3A.md:1124 @@
-| FFOREST-REF-143 | NoResponseCard | treatment lacks a card for the stand type or box | propose an Elicited card (quarantined), or drop the action | 3 domain-law refusal |
+| FFOREST-REF-143 | NoResponseCard | treatment lacks a card for the stand type or box | ask a named human to enter an Elicited card (ADR-REG-04), or drop the action; an agent draft is a quarantined Assertion | 3 domain-law refusal |
@@ P3A.md:1143-1145 @@
-  `fforest regime treatments --stand-type <t>` lists the cards that exist; otherwise propose an Elicited card
-  through quarantine, or remove the action". The command is a registered verb; the rest is a hint (P4 §29.7).
-- **May.** Author, check, compile, compare and explain regimes in Sim, Replay and Shadow; propose cards.
+  `fforest regime treatments --stand-type <t>` lists the cards that exist; otherwise draft one as a quarantined
+  Assertion for a named human to elicit, or remove the action". The command is a registered verb; the rest is a
+  hint (P4 §29.7).
+- **May.** Author, check, compile, compare and explain regimes in Sim, Replay and Shadow; draft cards as
+  quarantined Assertions (ADR-REG-04).
~~~

Net: ≈ +735 bytes (ADR-REG-04 ≈ +590; the rest ≈ +145). Ask to P4 §29.4: list the elicitation-protocol registry
file among the registries it enumerates.

### RV-04: GATE-CARB-02 and KILL-CARB-CFBRANCH cannot work at a zero gap

**Analysis.** Two independent defects make the kill dead.

First, the SE target is gap-relative: "paired SE ≤ 10% of its magnitude", sized by N ≥ 2(1 − ρ)/(0.1·g)² with
g = gap/sd. As g → 0, N → ∞. The kill fires exactly when the gap is ≈ 0, and "Only runs meeting GATE-CARB-02's SE
target count", so near a zero gap no run counts and the kill cannot fire.

Second, even granted the runs, "the gap sits within paired SE of 0" holds at a true zero gap with only
P(|Z| < 1) = 0.683 per case. "≥ 90% of planted cases" then fails almost surely: the share concentrates at 68%.

The fix:
- Add an absolute floor tied to the decision quantity: SE ≤ max(0.10·|gap|, 0.04·C), with C the run's credited
  tCO2e. N is then bounded: with s the per-branch sd, N = 2(1 − ρ)(s/C)²/0.04², which is 1,250, 625 and 125 at
  ρ = 0, 0.5 and 0.9 when s = C (re-derived).
- Replace "within SE" with an equivalence test: two one-sided tests at α = 0.05 against ±0.15·C. At SE = 0.04·C a
  true zero gap passes a case if |ĝ| < 0.15 − 1.645·0.04 = 0.0842 (in units of C), so P = 2Φ(2.105) − 1 = 0.965.
  With 30 planted cases, P(≥ 27 pass) ≈ 0.98 (Poisson approximation). At a true gap of 0.15·C each case passes
  with 0.05, so the kill does not fire on a real gap.
- Size N at the pilot's one-sided 95% lower bound on ρ (Fisher z). A 50-pair pilot's ρ̂ = 0.9 has
  tanh(atanh 0.9 − 1.645/√47) = 0.843, which needs 1.57× the pairs. Sizing at ρ̂ itself under-powers the run.

±0.15·C is a DESIGN margin: the materiality at which a counterfactual branch stops being worth storing.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:353-356 @@
-**Sealed-branch sizing** (B6 P§11; X6 A-14). Keeping SE ≤ 10% of |gap| needs N ≥ 2(1 − ρ)/(0.1·g)² pairs, with g =
-gap/sd. At g = 0.2, N = 5,000 at ρ = 0, 2,500 at ρ = 0.5, 500 at ρ = 0.9 and 50 at ρ = 0.99 (the probe's 51 is a float
-artefact). Enrolment shifts basket supply, so market-coupled branches diverge and ρ falls. ρ̂ therefore comes from a
-50-pair pilot before sizing (X6 E-02).
+**Sealed-branch sizing** (B6 P§11; X6 A-14). The target is SE ≤ max(0.10·|gap|, 0.04·C), with C the run's credited
+tCO2e and s the per-branch sd: N ≥ 2(1 − ρ)s²/max(0.1·|gap|, 0.04·C)². A gap-only target needs N → ∞ as the gap →
+0 (5,000 pairs at gap/s = 0.2 and ρ = 0), the very case KILL-CARB-CFBRANCH tests. The floor caps N at 1,250, 625
+and 125 at ρ = 0, 0.5 and 0.9 when s = C. Enrolment shifts basket supply, so market-coupled branches diverge and ρ
+falls. ρ̂ therefore comes from a 50-pair pilot, and N is sized at its one-sided 95% lower bound by Fisher z
+(ρ̂ = 0.9 sizes at 0.843, 1.57× the pairs; X6 E-02).
@@ P3C.md:439 @@
-| GATE-CARB-02 | integrity gap reported with paired SE ≤ 10% of its magnitude | N from the ρ̂ pilot | M3 |
+| GATE-CARB-02 | integrity gap reported with paired SE ≤ max(10% of its magnitude, 4% of credits) | N at the ρ̂ pilot's lower bound | M3 |
@@ P3C.md:442-444 @@
-- **KILL-CARB-CFBRANCH.** Fires when the gap sits within paired SE of 0 in ≥ 90% of planted cases across ≥ 3 protocol
-  × region cells. Only runs meeting GATE-CARB-02's SE target count, so large-SE branches cannot fire it (X6 E-02).
-  *Fallback:* branches computed on demand only.
+- **KILL-CARB-CFBRANCH.** Fires when the gap is equivalent to 0 by two one-sided tests at α = 0.05 against ±0.15·C
+  (DESIGN margin) in ≥ 90% of planted cases across ≥ 3 protocol × region cells. Only runs meeting GATE-CARB-02's SE
+  target count, so large-SE branches cannot fire it (X6 E-02). At SE = 0.04·C a true zero gap passes a case with
+  2Φ(2.105) − 1 = 0.965, and "within one SE" would pass it with only 0.683. *Fallback:* branches computed on demand.
@@ P3C.md:1113, :1115 (register) @@
-GATE-CARB-02 | integrity gap reported with paired SE ≤ 10% of its magnitude | §22.9
+GATE-CARB-02 | integrity gap reported with paired SE ≤ max(10% of its magnitude, 4% of credits) | §22.9
-KILL-CARB-CFBRANCH | stored counterfactual branches dropped if the gap is ~0 in ≥ 90% of planted cases | §22.9
+KILL-CARB-CFBRANCH | stored branches dropped if the gap is TOST-equivalent to 0 (±0.15·C) in ≥ 90% of planted cases | §22.9
~~~

Net: ≈ +500 bytes.

### RV-05: Pin KA-1a's stumpage table so T* = 28 is derivable

**Analysis.** GATE-REG-KA-01 requires "Faustmann T* = 28 years on the KA-1a world", and ADR-REG-03 calls it a known
answer. But §15.1 gives one stumpage point, G(28) = $2,150/ac. LEV(T) = (G(T) − 300·1.05^T)/(1.05^T − 1) needs G(T)
at every candidate T. Without a table, T* = 28 is an assertion the gate cannot check.
`PD_appendixD_lead.md:24` already speaks of "the pinned yield table", and the plan never pins one. P4's KA-1a
(P4.md:397) inherits the gap.

T* is also fragile to the table. I scanned quadratic tables G(T) = 2,150 + b(T − 28) − c(T − 28)², exact
rationals, T ∈ [16, 40] (`r2_ka1_table.py`). For b = 120, c = 3, unthinned T* = 28, but the thinned regime peaks at
T = 27 (LEV $436.92 against $436.85, a $0.067 margin). So "T* = 28 in both regimes" is a property of the table,
not of the $2,150 point.

The proposed table is b = 125, c = 6. Re-derived by hand this turn:

| T | G(T) | LEV unthinned | LEV thinned |
|---|---|---|---|
| 27 | 2,019 | 328.874 | 433.993 |
| 28 | 2,150 | 333.534 | 436.852 |
| 29 | 2,269 | 331.872 | 433.533 |

- T* = 28 in both regimes. The margins are $1.661/ac (unthinned, over 29) and $2.860/ac (thinned, over 27).
- T = 26 and 30 are lower: thinned 423.7 and 425.1.
- Carry shifts every LEV by −35/0.05 = −$700, so T* is unchanged.

**Consistency check.** The table agrees with §15.1's flip thresholds by construction: (2,274.18 − 2,269)/(1.05²⁹ − 1)
= 5.18/3.1161 = 1.662, the unthinned margin, and (2,279.34 − 2,269)/3.1161 = 3.318, the thinned margin over 29.

The same change applies one home. ADR-REG-06 and GATE-REG-KA-01 each restate §15.1's LEVs and thresholds; they now
cite §15.1. The gate still requires every value to the cent.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:997, insert before @@
+    - **Stumpage table** (DESIGN fixture, so that T* is derivable). G(T) = 2,150 + 125(T − 28) − 6(T − 28)² $/ac
+      for T ∈ [16, 40]: G(27) = 2,019, G(29) = 2,269. LEV(T) = (G(T) − 300 × 1.05^T)/(1.05^T − 1) peaks at T* = 28
+      in both variants, by $1.66/ac over T = 29 unthinned and $2.86/ac over T = 27 thinned; carry shifts every LEV
+      by −$700 and leaves T* alone. With 120 and 3 in place of 125 and 6 the thinned T* moves to 27 by $0.07/ac, so
+      T* belongs to the pinned table, never to the $2,150 point alone.
     - These are screening thresholds, not yield predictions.
@@ P3A.md:1035 @@
-  never as a bare T*. Deterministic Faustmann T* is a baseline (§27) and a known answer (KA-1a: 28 years).
+  never as a bare T*. Deterministic Faustmann T* is a baseline (§27) and a known answer (KA-1a: 28 years on
+  §15.1's stumpage table).
@@ P3A.md:1048-1051 @@
   continuation are §20's. Every known answer states whether annual carry is included, and whether a thin is in
-  the cash lines: KA-1a (unthinned) is 333.5 without carry and −366.5 with $35/ac/yr at 5% (ADJ X4); KA-1b
-  (thinned) is −263.15 with carry (§15.1). *Why:* the earlier "Faustmann refuter" was a carry artefact, and an
+  the cash lines (values: §15.1; ADJ X4). *Why:* the earlier "Faustmann refuter" was a carry artefact, and an
   unstated thin is a $103.32/ac discrepancy between two correct numbers.
@@ P3A.md:1153-1157 @@
-  - Faustmann T* = 28 years on the KA-1a world.
-  - KA-1a unthinned LEV with and without carry (−$366.47 and +$333.53/ac), and KA-1b thinned LEV with and
-    without carry (−$263.15 and +$436.85/ac).
-  - All three fixture thresholds to the cent: $2,279.34/ac (thinned continuation), $2,274.18/ac (unthinned
-    continuation) and $2,451.70/ac (thin break-even).
+  - Faustmann T* = 28 on §15.1's stumpage table in both variants, with both margins ($1.66 and $2.86/ac).
+  - Every §15.1 value to the cent: the four LEVs (KA-1a and KA-1b, with and without carry) and the three
+    thresholds.
~~~

Net: ≈ +315 bytes (table +600, ADR-REG-03 +28, ADR-REG-06 −165, gate −148).

### RV-06: GATE-ACCT-01 known answers for §194, §611 and §631(a)

**Analysis.** GATE-ACCT-01 reads "§194, §611 and §631 known answers reproduced to the cent | reviewer oracle from
statute". No known answer is stated anywhere, so the done_when names no fixture (R2 §1). The types are good:
- `depletion_unit` per Reg. 1.611-3(b)(2);
- `DepletionYear.estimate_correction` per ¶(e);
- `ReforestationSchedule`, with 84 months from month 7 and "basis ÷ months left".

The change supplies fixtures that exercise exactly those rules. Each is re-derived in exact rationals, half-even to
the cent.

**KA-ACCT-1, §194.**
- §194(b)(1) expenses $10,000 per QTP per year ($5,000 married filing separately).
- §194(a) amortizes the rest "ratably over the 84-month period beginning on the first day of the first month of the
  second half of the taxable year". For a calendar-2027 filer that is July 2027: 6, then 12 × 6, then 6 months.
- On $15,000 the plan's own "remaining basis ÷ months left" rule gives 1,071.43; 2,142.86; 2,142.86; 2,142.86;
  2,142.85; 2,142.86; 2,142.85; 1,071.43. That sums to exactly 15,000.00. Rounding 2,142.857 alone each year gives
  15,000.02.
- So the fixture separates the conserving rule from naive rounding, which is the point of "to the cent".
- The schedule is computed per tax year. The type's monthly rows are a Workpaper view; rounding month by month
  produces exact half-cent ties (month 61: 4,285.80/24 = 178.575), which a tax-year fixture avoids.

**KA-ACCT-2, §611.**
- Unit = 600,000/(40,000 + 2,000) = 100/7 = $14.285714/t.
- Depletion on 8,000 t is $114,285.71, leaving $485,714.29 over 34,000 t.
- The ¶(e) correction is prospective: no earlier year changes.

**KA-ACCT-3, §631(a).**
- The cut is a §1231 gain of FMV on 1 January of the cut year less the depletion basis: 8,000 × 28 − 114,285.71 =
  $109,714.29.
- The FMV becomes the timber's cost, so a later $240,000 log sale is $16,000 of ordinary income before haul and
  processing.
- Without the adopted election (ADR-ACCT-06), the request is refused with the existing 508.

The trust row is marked [verify]: I recall §194(b) excluding trusts, but did not re-read the paragraph.

**Interface with OPEN-GROW-10.** Its default refuses a `Projected{P50}` book inventory as disclosure-grade. But tax
depletion runs on the taxpayer's quantity estimate, and Reg. 1.611-3 handles a new cruise as a prospective
correction (the ¶(e) the type already carries). The change states that split so §25 is not blocked by a disclosure
rule meant for G-DISC.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:1010 @@
-| GATE-ACCT-01 | §194, §611 and §631 known answers reproduced to the cent | reviewer oracle from statute (E042) | M4 |
+| GATE-ACCT-01 | KA-ACCT-1…3 (below) to the cent; §631(a) without the adopted election refused (508) | reviewer oracle from statute (E042) | M4 |
@@ P3C.md:1016, insert after @@
+- **GATE-ACCT-01 known answers** (DESIGN fixtures; exact rationals, half-even to the cent, per tax year).
+  - **KA-ACCT-1, §194.** An individual spends $25,000 on one QTP in calendar 2027: $10,000 is expensed
+    ((b)(1)) and $15,000 amortized over 84 months from July 2027. Each tax year takes remaining basis × months in
+    the year ÷ months left: 1,071.43; 2,142.86; 2,142.86; 2,142.86; 2,142.85; 2,142.86; 2,142.85; 1,071.43, which
+    sum to 15,000.00 (rounding 2,142.857 alone each year would give 15,000.02). Married filing separately: $5,000
+    expensed, year 1 = 1,428.57. A trust: none expensed [verify (b)], year 1 = 1,785.71.
+  - **KA-ACCT-2, §611.** Opening basis $600,000 over 40,000 t, a +2,000 t ¶(e) estimate correction and 8,000 t
+    cut: unit = 600,000/42,000 = $14.285714/t, depletion $114,285.71, leaving $485,714.29 over 34,000 t. The
+    correction is prospective; no earlier year's depletion changes.
+  - **KA-ACCT-3, §631(a).** With the election adopted and FMV $28/t on 1 January of the cut year, the cut is a
+    §1231 gain of 224,000 − 114,285.71 = $109,714.29, and $224,000 becomes the timber's cost: logs sold later for
+    $240,000 give $16,000 of ordinary income before haul and processing. Without the adopted election
+    (ADR-ACCT-06) the request is refused (508).
@@ P3C.md:1217 (register) @@
-GATE-ACCT-01 | §194, §611 and §631 known answers reproduced to the cent | §25.7
+GATE-ACCT-01 | KA-ACCT-1…3: §194 schedule, §611 unit after a correction, §631(a) gain, to the cent | §25.7
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:948 @@
-| OPEN-GROW-10 | Book-inventory projection policy for depletion (FS-3; §25) | Owner with §25 | M4 | `Projected{P50}` with the distribution reachable; refused as disclosure-grade without a calibration record at the reporting horizon (G-DISC) |
+| OPEN-GROW-10 | Book-inventory projection policy for depletion (FS-3; §25) | Owner with §25 | M4 | `Projected{P50}` with the distribution reachable; refused as disclosure-grade without a calibration record at the reporting horizon (G-DISC). For tax depletion the P50 is the Reg. 1.611-3 quantity estimate, and each later cruise enters as a prospective ¶(e) correction (KA-ACCT-2), never a restatement |
~~~

Net: ≈ +1,635 bytes (fixture bullets ≈ +1,430, gate row +34, register +25, OPEN-GROW-10 ≈ +150).

### RV-07: FIA's derived columns are model output; resolve on measured attributes

**Analysis.** ADR-GROW-10 resolves forecasts "against a hashed FIADB snapshot of the first publication of the target
EVALID". That pins the snapshot, but not the equations behind FIADB's derived columns. In September 2023 FIA switched
its volume and biomass estimation to the National Scale Volume and Biomass estimators (NSVB; Westfall et al. 2024,
GTR WO-104) and recomputed every published inventory with them. So `DRYBIO_AG` and the carbon columns, and per
NSVB's scope `VOLCFNET` [verify which volume columns moved], changed on unchanged trees.

This has three effects on the plan:
- A forecast fitted and registered on one edition and resolved on another would score an equation change as growth
  skill or error.
- NULL-01's "net cubic growth" null has the same exposure if it reads FIADB's GRM columns.
- §22's plot-plus-allometry stocks would difference across editions.

The fix keeps resolution on measured attributes (`DIA`, `HT`, `STATUSCD`, `PREV_TRE_CN`), recomputes volume with the
member's pinned NVEL R8, and recomputes carbon with §22's allometry. A derived column that a corpus does read carries
its edition in the snapshot pin. A cross-edition join is an existing code, P5B's FFOREST-REF-258
VintageOrRevisionConflict, so the change needs no new code. This is also what makes GATE-GROW-ORACLE-01's NVEL R8
parity carry through to real-data resolution.

*Rejected:* resolving against FIADB's derived volume and biomass. They are a moving model output, and NSVB proved it
moves retroactively.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:474-478 @@
 - **ADR-GROW-10: Register before resolve, against pinned snapshots.** Forecasts for FIA plots due for
   remeasurement are registered before the panel is published and resolved against a hashed FIADB snapshot of the
-  first publication of the target EVALID (INV-P4; MOR P02-C01, C03). Growth claims beyond H_cal carry
-  `CalibrationFlag::NotCalibratable{horizon > ledger history}` (`mining plan:718`). *Why:* FIA revises
-  retroactively, and 30-year yield cannot resolve inside the program (MOR P02).
+  first publication of the target EVALID (INV-P4; MOR P02-C01, C03). Resolution reads measured attributes only
+  (`DIA`, `HT`, `STATUSCD`, `PREV_TRE_CN`). Volume, biomass and carbon are recomputed with the member's pinned
+  equations (NVEL R8; §22's allometry for carbon), never read from FIADB's derived columns, which are model
+  output: in September 2023 FIA moved to NSVB (Westfall et al. 2024, GTR WO-104) and recomputed every published
+  inventory [verify the FIADB release]. A derived column a corpus does read carries its volume-biomass edition
+  in the snapshot pin, and a cross-edition join is P5B's FFOREST-REF-258. Growth claims beyond H_cal carry
+  `CalibrationFlag::NotCalibratable{horizon > ledger history}` (`mining plan:718`). *Why:* FIA revises
+  retroactively, an equation swap must not score as growth skill, and 30-year yield cannot resolve inside the
+  program (MOR P02). *Rejected:* resolving against FIADB's derived volume or biomass, which moved with NSVB on
+  unchanged trees.
@@ P3A.md:903 @@
-  - The null is age × site class × origin mean 5-year net cubic growth, from the same training cut (B2 §6.14).
+  - The null is age × site class × origin mean 5-year net cubic growth, recomputed with NVEL R8 from measured
+    attributes of the same training cut (ADR-GROW-10; B2 §6.14).
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:345 @@
-215 ConflictedSources. **Stocks.** Stocks from plots plus allometry are `ModelledCalibrated` at best. **Reversals.**
+215 ConflictedSources. **Stocks.** Stocks from plots plus allometry are `ModelledCalibrated` at best. The allometry
+edition (FIA's NSVB since September 2023, or the retired component-ratio method; ADR-GROW-10) is part of each stock
+claim; stocks of two editions never difference (P5B FFOREST-REF-258), and an edition the protocol prescribes wins
+[U: CAR FPP v5.x allometry not re-read]. **Reversals.**
~~~

Net: ≈ +1,060 bytes (ADR-GROW-10 +≈ 600, null +70, P3C ≈ +390).

### RV-08: KILL-GROW-COST's M1 trigger at 300 ns; cut the table P4 owns

**Analysis.** P4 §27.14's reference request is n = 391, C = 4, A = 6: 9,384 world-arms at H_max = 43, with
S × R = 500,000 record-lists.
- At the 100 ns planning value, physics is 9,384 × (2.15 s + 2.15 s) = 11.21 core-h. The M2 cap is twice that:
  22.4 core-h.
- t_buck = 2.15 s does not depend on c_rec. So physics alone reaches 22.4 core-h when t_step = 80,640/9,384 − 2.15
  = 6.44 s, that is c_rec = 6.44/(500,000 × 43) = 300 ns.
- At the M1 trigger's 1 µs, physics is 9,384 × (21.5 + 2.15) s = 61.6 core-h, 2.75× the cap.

So any COST-01a measurement between 300 ns and 1 µs makes the M2 overrun certain, yet the kill waits six months to
learn it. Setting the M1 trigger at 300 ns makes it a necessary-condition kill. The 100–300 ns band remains "COST-01a
fails; restate budgets and continue".

Also in this change:
- t_table: line 694 is 136 characters (over the 118 limit) and states no value. At planning values it is
  975 × (200 × 60 × 100 ns + 200 × 9 × 2 µs) = 4.68 s. That is an upper bound: with stepping shared across the five
  price classes, 195 physics cells give 3.74 s.
- The "At P4's reference sizes" table and slice paragraph (lines 695-704) restate P4 §27.14, and the slice
  arithmetic is restated again in COST-01a's own row. One home: they become one citation line.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:694-704 @@
-    Price classes share one physics step, so stepping per cell is an upper bound. COST-01a measures t_table on it. M × t_table is P4's term.
-  - **At P4's reference sizes** (C = 4, A = 6), physics is world_arms × (t_step + t_buck):
-
-    | Request | n | World-arms | H = 30 | H_max = 43 |
-    |---|---|---|---|---|
-    | 80-pair floor | 80 | 1,920 | 1.60 core-h | 2.29 core-h |
-    | i = 1, joint 80% (reference) | 391 | 9,384 | 7.82 core-h | 11.21 core-h |
-
-    The 800-arm kernel slice (80 worlds × 5 classes × 2 arms, H = 30) is 2,400 core-s, or 66.7 s on 36 cores.
-    Stepping a 60-year continuation inside each of its arms would make it 800 × 2,500 × 200 × 90 y of stepping
-    plus bucking, 200 s on 36 cores, above the 120 s cap. The V_cont table removes that term.
+    At planning values t_table = 975 × (1.2 ms + 3.6 ms) = 4.68 s, an upper bound: price classes share one physics
+    step, and stepping 195 physics cells gives 3.74 s. COST-01a measures t_table; M × t_table is P4's term.
+  - **Reference request** (sizes and the V_cont rationale: P4 §27.14, ADR-GYM-05). n = 391, C = 4, A = 6 is 9,384
+    world-arms: 11.21 core-h of physics at H_max = 43.
@@ P3A.md:909 @@
-  - (M1) GATE-GROW-COST-01a measures c_rec > 1 µs per record-year.
+  - (M1) GATE-GROW-COST-01a measures c_rec > 300 ns per record-year. At 300 ns the reference request's physics
+    alone is 22.4 core-h (9,384 × (6.45 s + 2.15 s) at H_max = 43), so a larger c_rec makes the M2 overrun
+    certain; 1 µs would be 61.6 core-h (DERIVATION).
@@ P3A.md:1556 (register) @@
-KILL-GROW-COST | COST-01a > 1 µs (M1) or GYM-COST-01 overrun (M2) → diameter-class compression | 14.8
+KILL-GROW-COST | COST-01a c_rec > 300 ns (M1) or GYM-COST-01 overrun (M2) → diameter-class compression | 14.8
~~~

Net: ≈ −110 bytes (t_table +90, cut −460, trigger +250, register +10). Ask to P4 §27.14: hold the cut table, or
confirm it already does, and use 300 ns wherever it restates the M1 trigger.

### RV-09: State §404(f)'s exemption conditions in ADR-OBL-06

**Analysis.** ADR-OBL-06 types an `ExemptionClaim` as conditions plus a recapture predicate, but never says what the
conditions are, and points the reader to OPEN-OBL-4. The plan therefore cannot be implemented from its own text
(R2 §1), and GATE-OBL-02's planted cases have no condition list to plant against.

The law is short enough to state:
- CWA §404(f)(1)(A) exempts discharges from normal silviculture. 33 CFR 323.4(a)(1)(ii) requires the activity to be
  part of an established (ongoing) operation.
- §404(f)(1)(E) exempts forest roads built and maintained under BMPs. The baseline BMPs are the provisions of 33 CFR
  323.4(a)(6), one condition each.
- §404(f)(2) recaptures any discharge incidental to an activity whose purpose is bringing waters into a use to which
  they were not previously subject, where flow or circulation may be impaired or reach reduced.

OPEN-OBL-4 keeps what is genuinely open: pinned texts and state-program overlays. The change also gives OPEN-OBL-2 its
first body citation (state BMP manuals), which removes one of P3C's two xref findings. I checked that the 33 CFR
323.4(a)(6) provisions exist. I did not fetch the §404(f)(2) text in this round; the wording above is the statute's
as I know it, and OPEN-OBL-4's pin will carry the quote.

*Rejected:* a single exemption flag per plan, which cannot say which condition failed or route a road to the permit
path while its harvest stays exempt.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:523-525 @@
 - **ADR-OBL-06 — Exemptions are claims with conditions.** An `ExemptionClaim` lists each condition as `Met`, `NotMet`
   or `Unknown`, plus a recapture predicate. Any `Unknown` makes the exemption `unknown` and routes the plan to the
-  permit path (OPEN-OBL-4). *Why:* presuming §404(f) where recapture is possible is the costly error.
+  permit path. For CWA §404(f) the conditions are: (1) silviculture that is part of an established, ongoing
+  operation (§404(f)(1)(A); 33 CFR 323.4(a)(1)(ii)); (2) for a forest road (§404(f)(1)(E)), each baseline BMP of
+  33 CFR 323.4(a)(6), one condition per provision, with state BMP manuals arriving in the jurisdiction packs
+  (OPEN-OBL-2); (3) recapture (§404(f)(2)) false: the activity does not bring waters into a use they were not
+  previously subject to while impairing flow or circulation or reducing reach. Pinned texts are OPEN-OBL-4.
+  *Why:* presuming §404(f) where recapture is possible is the costly error. *Rejected:* one exemption flag per
+  plan, which cannot say which condition failed or split a road from its harvest.
~~~

Net: ≈ +500 bytes.

### RV-10: Canopy displacement and roughness scale with stand height

**Analysis.** ADR-RISK-05 gives fixed values, "d ≈ 16–38 m and z0 ≈ 2.5–5 m [U]". The standard rule ties both to
canopy height h: d ≈ 2h/3, and z0 ≈ 0.1h (0.05–0.1h for forests; FAO-56 eq. 4 uses 2h/3 and 0.123h for crops)
[U: per-cover values remain X6 A-05's ask].

Inverted, the stated ranges imply h ≈ 24–57 m (from d) and 25–50 m (from z0). Those are tall western conifer
stands. FS-1's 15–25 m loblolly gives z0 ≈ 1.5–2.5 m and d ≈ 10–17 m, below the stated ranges.

Fixed constants also make thinning and growth invisible to the wind profile, which is the mechanism windthrow
contrasts (ADR-RISK-04) are supposed to see. Tying d and z0 to the stand's §14 top height fixes both. It also
sharpens the fs-atmo argument: any stand above 10 m exceeds the 1.0 m cap.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:71-73 @@
-- **ADR-RISK-05 — Canopy wind lives downstream,** as a log-law profile with displacement height d and z0 > 1 m. *Why:*
-  fs-atmo caps z0 at 1.0 m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced at `:108–112`; `93cb0d8678`), and
-  canopies exceed it (ADJ X2). The values d ≈ 16–38 m and z0 ≈ 2.5–5 m are [U] (X6 A-05).
+- **ADR-RISK-05 — Canopy wind lives downstream,** as a log-law profile u(z) = (u*/κ) ln((z − d)/z0) above the
+  canopy, κ = 0.41, with d = 0.67h and z0 = 0.10h from each stand's §14 top height h, so thinning and growth move
+  the profile [U: per-cover ratios are X6 A-05's ask]. *Why:* fs-atmo caps z0 at 1.0 m
+  (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced at `:108–112`; `93cb0d8678`), and any stand above 10 m
+  exceeds it (ADJ X2): FS-1's 15–25 m loblolly has z0 = 1.5–2.5 m. *Rejected:* fixed d ≈ 16–38 m and z0 ≈ 2.5–5 m,
+  which fit 25–55 m canopies and ignore thinning.
@@ P3C.md:1051 (register) @@
-ADR-RISK-05 | canopy wind is a downstream log-law profile (d, z0 > 1 m), not an upstream law | §21.3
+ADR-RISK-05 | canopy wind is a downstream log-law profile, d = 0.67h and z0 = 0.10h from stand height | §21.3
~~~

Net: ≈ +360 bytes.

### RV-11: A fail-closed SDImax member if `SDIMAX_RMRS` is empty in the Gulf South

**Analysis.** FS-1's maximum-density axis lists two members: "SDImax band from FVS … and FIA (`SDIMAX_RMRS`)". The
`_RMRS` suffix marks columns computed by the Rocky Mountain Research Station FIA unit. My recollection is that FIADB
populates them only for RMRS states, but this round's search did not confirm it [U].

If that holds:
- the FIA member is empty for TX, LA, MS and AL;
- the axis has one form lineage;
- every contrast that rides on maximum density fails ADR-GROW-04(2)–(3) and INV-GROW-5 and renders
  `indeterminate`.

The default costs one sentence, and it can be settled with one FIADB query at M0. If the column is empty, refit SDImax
from the same FIA plots as an upper quantile of summation-method SDI, Σ tpa·(d/10)^1.605 (Reineke's exponent), by
forest type. That keeps two lineages without a new source.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:647 @@
-| Maximum density | SDImax band from FVS (`sn/morts.f:12-15, 334`) and FIA (`SDIMAX_RMRS`) | same pattern |
+| Maximum density | SDImax band from FVS (`sn/morts.f:12-15, 334`) and FIA (`SDIMAX_RMRS` if FIADB fills it outside RMRS states [U]; else the 99th percentile of plot SDI = Σ tpa·(d/10)^1.605 by forest type, so the axis keeps two lineages) | same pattern |
~~~

Net: ≈ +165 bytes.

### RV-12: FS-1's Fermi tonnage on §15.1's thin; cite OPEN-ACCT-3

**Analysis.** §24.1's "464,286 green t/yr and 17,857 loads/yr" and ADR-ACCT-02's "17,857 loads" come from B7 T3
with a 30 t/ac thin (`b7_gate_arithmetic.py`: `thin_t_ac = 30`, `load_t = 26`). The plan's one regime fixture,
§15.1 KA-1b, thins 20 t/ac (B4: `THIN = 20`).

On 3,571.4 ac/yr (100,000 ac ÷ 28):

| Thin | Tonnage | Loads (26 t) | Per workday (250 days) |
|---|---|---|---|
| 30 t/ac | 464,286 t | 17,857 | 71.4 |
| 20 t/ac | 428,571 t | 16,484 | 65.9 |

Both are ASSUMED inputs, but the plan should not carry two FS-1 thins.

The ~588 effects a year do not depend on tonnage and stay. The same ADR-ACCT-02 hunk gives OPEN-ACCT-3 its first body
citation, which removes P3C's other xref finding.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:661 @@
-inputs). 464,286 green t/yr and 17,857 loads/yr give 71 observations per workday, but only about 588 authority-bearing
+inputs). 428,571 green t/yr (3,571 ac/yr at a 100 t final plus §15.1's 20 t/ac thin) and 16,484 loads/yr at 26 t
+give 66 observations per workday, but only about 588 authority-bearing
@@ P3C.md:867 @@
-  backed by three members. A slot missing any member is held `Prepared` (502). *Why:* FS-1's 17,857 loads a year would
+  backed by three members. A slot missing any member is held `Prepared` (502). *Why:* FS-1's 16,484 loads a year would
@@ P3C.md:871 @@
-  statement, Crown invoice); an independent human review.
+  statement, Crown invoice); an independent human review, in FA (a delegated reviewer is OPEN-ACCT-3).
~~~

Net: ≈ +110 bytes. Ask to P4 §28.1: restate its Fermi row (P4.md:800) on the 20 t/ac thin.

### RV-13: OPEN-LB-6 — the FIA plot's eco unit is `PLOT.ECOSUBCD`

**Analysis.** OPEN-LB-6 says the FIA plot's eco unit "must come from FIA's own plot-level subsection code if one
exists [U: PLOT table not read]". It exists: FIADB's PLOT table carries `ECOSUBCD`, the ecological subsection code
(e.g., 211Da). I confirmed this only through a secondary source that cites the FIADB User Guide [verify].

Because FIA assigns the code, the plot half of OPEN-LB-6 becomes a lookup rather than a fuzz problem. That keeps
M-FVS-SN's FIA plots in HOLDOUT-01 and SKILL-01 instead of dropping them as `unknown`. Whether FIA assigns it from
the true location is [U]. If ECOMAP07 `MAP_UNIT_SYMBOL` and `ECOSUBCD` share their format (both read as "231Ea"-style
symbols), the crosswalk half may reduce to normalisation [U]; the row keeps that open.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:295 @@
-| OPEN-LB-6 | ECOMAP07 `MAP_UNIT_SYMBOL` → FVS-SN eco-unit code crosswalk (FVS parses fixed character positions, `sn/dgf.f:1039-1112`; the exact string format it expects is [U]); and the eco unit of each FIA plot, which must come from FIA's own plot-level subsection code if one exists [U: PLOT table not read], never from a sub-radius join of the fuzzed point (R1 R-05) | Landbase maintainer with the growth maintainer | M0, month 2 (before GATE-GROW-ORACLE-01) | Sim wedge worlds carry one declared eco unit labelled `Assumed`. Real stands and FIA plots without a checked crosswalk row are `unknown`: M-FVS-SN refuses them (FFOREST-REF-700), and M-FIA, which does not read the eco unit, still runs. HOLDOUT-01 and SKILL-01 report the count dropped |
+| OPEN-LB-6 | ECOMAP07 `MAP_UNIT_SYMBOL` → FVS-SN eco-unit code crosswalk (FVS parses fixed character positions, `sn/dgf.f:1039-1112`; the exact string format it expects is [U]); and the eco unit of each FIA plot, read from FIADB's plot-level subsection code `PLOT.ECOSUBCD` [verify in the FIADB User Guide], never from a sub-radius join of the fuzzed point (R1 R-05) | Landbase maintainer with the growth maintainer | M0, month 2 (before GATE-GROW-ORACLE-01) | Sim wedge worlds carry one declared eco unit labelled `Assumed`. Real stands and FIA plots without a checked crosswalk row are `unknown`: M-FVS-SN refuses them (FFOREST-REF-700), and M-FIA, which does not read the eco unit, still runs. HOLDOUT-01 and SKILL-01 report the count dropped |
~~~

Net: ≈ +50 bytes.

### RV-14: Verdict tables fold into ADR "Rejected" lines (§21 shown)

**Analysis.** R2 §2 requires each ADR to carry its rejected alternatives in its own text, and a verdict table "never
replaces this text". No ADR in §13–§16 or §21–§25 that I read carries a "Rejected" line. The few exceptions are the
ones this review adds: RV-01, RV-03, RV-07, RV-09, RV-10 and RV-19.

The verdict tables hold exactly those alternatives, so the fix is a move, not an addition. Each KILL, DOWNGRADE or
REJECT row becomes a one-line *Rejected:* in the ADR it backs, and the table goes. Lineage anchors (H-B6-x) travel
with the line.

§21 is shown in full. The same rule applies to §14.2, §15.2, §16.2 and §22.2–§25.2, and I estimate it is
byte-negative there because those rows are longer and their ADRs already carry the why.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:48-54 @@
-| Candidate | Verdict | Role | Anchor |
-|---|---|---|---|
-| Rename mining's risk machinery | DOWNGRADE | substrate: triggers, PoF form, A0–A4, BD-354 | H-B6-A; X6 UPHOLD |
-| Incumbent products as per-stand rates | DOWNGRADE | CAL/VAL marginals only | H-B6-B; X6 UPHOLD |
-| Bottom-up physics as the generator | DOWNGRADE | bounded contrast lane | H-B6-C; X6 AMEND |
-| Raw historical bootstrap as generator | DOWNGRADE | calibration and discovery only | H-B6-D; ADJ X6 |
-| Independent per-stand loss draws | REJECT | refused as tails from marginals | B6 §3.2; IW-08 |
+Each rejected method is named in the ADR that rejects it (§21.3). Mining's risk machinery (H-B6-A) is kept only
+as substrate: triggers, the PoF form, A0–A4 and BD-354.
@@ P3C.md:61 @@
-  breaks freshness (INV-GYM-6; ADJ X1 #5).
+  breaks freshness (INV-GYM-6; ADJ X1 #5). *Rejected:* a raw historical bootstrap as the generator (H-B6-D), for
+  that reason; incumbent products as per-stand rates (H-B6-B), which serve as CAL/VAL marginals only.
@@ P3C.md:65 @@
-  index (X6 E-01).
+  index (X6 E-01). *Rejected:* independent per-stand loss draws (B6 §3.2; IW-08), which keep the marginals and
+  drop the dependence that makes the tail.
@@ P3C.md:70, insert after @@
+  *Rejected:* bottom-up physics as the generator (H-B6-C).
~~~

Net: ≈ +30 bytes for §21 (table −509, lines +538).

### RV-15: The HOLDOUT-01 index, stated

**Analysis.** "PET is Hargreaves temperature-based PET from Daymet `tmin`, `tmax` and extraterrestrial radiation"
names the method but not the formula, the Ra source, the units or the calendar, so two implementers can produce
different D and different epoch splits (R2 §1).

The formula is Hargreaves–Samani as FAO-56 eq. 52: ET0 = 0.0023·Ra·(T_mean + 17.8)·√(T_max − T_min), with Ra from
FAO-56 eq. 21 converted to mm/day (× 0.408). Sanity check (probe §15): Ra = 15 mm/day, 30/18 °C gives 4.99 mm/day,
plausible for a Gulf South summer.

Daymet drops 31 December in leap years to keep 365-day years [verify in the Daymet V4 documentation]. A sum that
assumes 366 days would misalign leap-year totals.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:862-864 @@
-    interval, of the county's annual climatic water balance P − PET. P is Daymet `prcp`. PET is Hargreaves
-    temperature-based PET from Daymet `tmin`, `tmax` and extraterrestrial radiation. Both are aggregated over
-    the county's Daymet cells (county-safe support, INV-GROW-8).
+    interval, of the county's annual climatic water balance P − PET, summed from daily values. P is Daymet `prcp`.
+    PET is Hargreaves (FAO-56 eq. 52): 0.0023 · Ra · (T + 17.8) · √(`tmax` − `tmin`) mm/day, with T the mean of
+    `tmax` and `tmin` and Ra the extraterrestrial radiation from latitude and day of year (FAO-56 eq. 21, × 0.408
+    to mm/day). Sums follow Daymet's 365-day years (31 December is dropped in leap years [verify]). Both are
+    aggregated over the county's Daymet cells (county-safe support, INV-GROW-8).
~~~

Net: ≈ +245 bytes.

### RV-16: ADR-RISK-03's "no upper bound", derived

**Analysis.** "*Why:* about 41 years give q95 no upper bound (P§3)" is lineage only. The fact is a one-line order
statistic.
- The record maximum X(n) covers q95 with probability 1 − 0.95^n.
- That is 0.884 at n = 42 (1984–2025) and 0.878 at n = 41 (LCMS and CanLaD from 1985). Both are below 0.95.
- The smallest n with 1 − 0.95^n ≥ 0.95 is 59 (0.952; n = 58 gives 0.949).

Stating it also fixes the year count, which ADR-RISK-02 and §21.4 give as 42.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:67 @@
-  REFCLASS row) or a `FlipMargin` (E023). *Why:* about 41 years give q95 no upper bound (P§3).
+  REFCLASS row) or a `FlipMargin` (E023). *Why:* the 42-year record (41 for LCMS and CanLaD) gives q95 no
+  distribution-free upper bound: its maximum covers q95 with only 1 − 0.95⁴² = 0.884 (0.878 at 41), and 59 years
+  is the minimum (1 − 0.95⁵⁹ = 0.952).
~~~

Net: ≈ +180 bytes.

### RV-17: The independent-error share is 0.095% of variance, a 0.15% relative SD

**Analysis.** "independent stand cruise error (SE 0.077, 2,500 stands) contributes 0.15%" sits in a sentence about
shares of variance, but 0.15% is the relative SD.
- Relative SD: 0.077/√2,500 = 0.00154.
- Variance share: 0.077²/2,500 ÷ (0.05² + 0.077²/2,500) = 0.00095.
- Common-mode share: 0.99905, the "99.9%".

ADR-GROW-03's "worth 0.15% relative SD" (line 426) is already right, and this makes §14.1 agree with it.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:372 @@
-    stand cruise error (SE 0.077, 2,500 stands) contributes 0.15%.
+    stand cruise error (SE 0.077 per stand, 2,500 stands) is a 0.077/√2,500 = 0.15% relative SD, 0.095% of it.
~~~

Net: ≈ +50 bytes.

### RV-18: `ScenarioIndex` fields belong to P4 §27.4

**Analysis.** "The shared ScenarioIndex (§27) gains `disturbance: …`, `regulatory: …` and `insurance: …`" extends
another section's type in prose. Under R2 §1 a cross-section type is defined once, with its fields, by its owner, and
cited elsewhere. P4 §27.4 owns `ScenarioIndex`. INV-SCHED-6 (§16) and ADR-GROW-03 (§14) join on it too, so a field
P4 does not list is invisible to them.

The change makes P3C's sentence a citation plus an ask. The RNG-key sentence stays: it is P3C's rule.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:181-182 @@
-The shared ScenarioIndex (§27) gains `disturbance: DisturbancePathId`, `regulatory: RegimePathId` (from §23) and
-`insurance: CapacityPathId`. RNG keys derive from event id, family, member, entity and occurrence (ADJ X1 #8).
+P4 §27.4 owns `ScenarioIndex`; its `disturbance: DisturbancePathId`, `regulatory: RegimePathId` (§23) and
+`insurance: CapacityPathId` fields are asked of it. RNG keys derive from event id, family, member, entity and
+occurrence (ADJ X1 #8).
~~~

Net: ≈ +20 bytes.

### RV-19: ADR-ACCT-07 cites ADR-GROW-08's identity and names what it rejects

**Analysis.** ADR-ACCT-07 restates "opening + growth − mortality − harvest ± remeasurement = closing … by volume each
period". That is ADR-GROW-08's roll-forward identity, which P3A says "serves the gym, real operations and the close
(§25)". It is enforced by INV-GROW-13 and refused by FFOREST-REF-711.

One home: §25 cites it, and the citation tells the reader which refusal fires. The ADR also gains its rejected
alternative from §25.2's verdict table ("Reported earnings as one number | REJECT"), per RV-14's rule.

~~~diff
--- a/planning/plan_parts/P3C.md
+++ b/planning/plan_parts/P3C.md
@@ P3C.md:891-892 @@
-  sales are carried apart as `FiniteMonetization` (§22). The identity opening + growth − mortality − harvest ±
-  remeasurement = closing is checked by volume each period. *Why:* owner scope §21 asks for exactly this separation.
+  sales are carried apart as `FiniteMonetization` (§22). By volume, each period closes on P3A's roll-forward
+  identity (ADR-GROW-08; a residual is FFOREST-REF-711). *Why:* owner scope §21 asks for exactly this separation.
+  *Rejected:* reported earnings as one number (E237), which nets liquidation against growth.
~~~

Net: ≈ +70 bytes.

### RV-20: ADR-GROW-07's survival sentence

**Analysis.** "five annual steps at constant covariates give exactly 1 − (1 − p_5)" is p_5 written twice over. The
intended fact is that five compounded annual survivals equal the 5-year survival: (1 − p_1)⁵ = 1 − p_5.

It is exact only at constant covariates. Lines 451-452 recompute BA, BAL, SDI and crown ratio every year, so in the
kernel the five-step product differs from one 5-year step. That difference is what ORACLE-01's annual-law check
("five annual lift steps must match one 5-year step within 2%") measures. Saying so links the two.

~~~diff
--- a/planning/plan_parts/P3A.md
+++ b/planning/plan_parts/P3A.md
@@ P3A.md:447 @@
-    covariates give exactly 1 − (1 − p_5) (`sn/morts.f:472, 525`).
+    covariates give survival (1 − p_1)⁵ = 1 − p_5 exactly (`sn/morts.f:472, 525`); with covariates recomputed
+    yearly the two differ, which ORACLE-01's annual-law check measures.
~~~

Net: ≈ +115 bytes.

## Checked and found sound

I re-derived each of these and found it right as written.

**Risk (§21).**
- ADR-RISK-01: 30 iid years from 41 give 41·(1 − (40/41)³⁰) = 21.46 distinct years, and
  1 − (1 − 21.5/41)¹⁰ = 99.94%.
- §21.4 blocks: 41 moving 2-year and 40 moving 3-year blocks from 42 years; 21 and 14 non-overlapping.
- KILL-RISK-PHYS: P(≥ 34/41 | 0.9) = 0.952 and P(≥ 34/41 | 0.7) = 0.046 (probe §9).
- The KL-Chernoff bound at N = 449,651, p = 0.005 and threshold 0.05 gives log10 ≤ −13,896.7 (probe §8).

**Carbon (§22).**
- Permanence: 1 − 0.997¹⁰⁰ = 0.260 and 1 − 0.99¹⁰⁰ = 0.634.
- Sealed-branch N at g = 0.2: 5,000 / 2,500 / 500 / 50. The arithmetic is right; RV-04 changes the target, not the
  algebra.
- GATE-CARB-03: 0/50 → 5.8%.

**Obligations (§23).**
- GATE-OBL-01: 1 − 0.05^(1/12) = 22.1%, 1 − 0.05^(1/36) = 8.0% and 1 − 0.05^(1/144) = 2.1%.

**Accounting (§25).**
- GATE-ACCT-02: 0.861²⁰ = 0.050. Per arm 0.9976, and 0.9976¹⁸ = 0.958.
- GATE-ACCT-02 fixture count: 18 × 142 + 9 × 40 = 2,916 fixtures.

**Field operations (§24).**
- Effects: 588/250 = 2.4 per workday. 11,752/250 = 47 per workday, which at 5 minutes each is 3.9 h a day.

**Growth (§14).**
- HOLDOUT-01: P(144 ≤ X ≤ 176 | 200, 0.80) = 0.996 and P(in band | 0.65) = 0.021.
- NULL-01 at σ = 0.2, C = 30: P(pass) = 0.391 at g = 15% and 0.863 at 20%.
- SKILL-01 (a): P(Bin(100, 0.05) ≤ 9) = 0.972.
- ESS/N = 0.5499 at a 20:1 Bayes factor.
- ADR-GROW-07: DG-linear 0.24 in against DDS-linear 0.254 in at D = 8, DG_5 = 1.2, a difference of 0.014 in.
- Density release: ×1.505 and ×2.49 reproduce. They are suprema whatever `sn/dgf.f:270`'s floor does. If it floors
  any BA below 25, rather than only BA = 0, the attained bounds are ×1.382 and ×2.28. I did not re-read the source
  [U], so I propose no change.
- 100,000/28/40 = 89 final-harvest stands a year, and RECON-01's 40 stands are 0.45 years of them.

**Regimes and scheduling (§15–§16).**
- KA-1a: exact LEV = 333.533625. Thin add-on 160 × 1.05¹³/(1.05²⁸ − 1) = 103.32. Flip thresholds 2,274.18 and
  2,279.34; break-even 301.70 and 2,451.70.
- GATE-REG-LEGAL-01 and SCHED-CHECK-01: 1 − 0.05^(1/60) = 4.9%.
- §16 solver sizes: m = 3,025 / 8,830 / 16,570 and 805 / 2,200 / 4,060.
- §16 basis memory: 0.07 / 0.58 / 2.05 GiB and 0.123 GiB.
- §16 LU cost: 0.02 / 0.46 / 3.03 TFLOP.
- SCHED-SOLVE-01: 1/12 failures → 33.9% upper bound.

## Asks to other owners

- **P4 §27.4 (RV-18).** Own `ScenarioIndex` with `disturbance: DisturbancePathId`, `regulatory: RegimePathId` and
  `insurance: CapacityPathId`.
- **P4 §27.14 (RV-08).** Hold the reference-request table P3A drops (80-pair floor, reference request, 800-arm
  slice), and state the M1 trigger as 300 ns wherever it restates KILL-GROW-COST.
- **P4 KA-1a and KA-2 (P4.md:397; RV-05).** Cite §15.1's stumpage table for T*. `PD_appendixD_lead.md:24`'s "pinned
  yield table" then exists.
- **P4 §28.1 (P4.md:800; RV-12).** Restate the FS-1 Fermi row on the 20 t/ac thin: 428,571 t and 16,484 loads.
- **P4 §29.4 (RV-03).** List the elicitation-protocol registry, with an FMT id, among the registries.
- **P3B §26.4 and §26.11 (P3B.md:1010, :1154; RV-01).** `fforest decision voi` calls `VoiEstimate`; drop any local
  draw counts, SE or stopping rule.
- **P3B §20 (RV-05).** Cite §15.1 for KA-1a and KA-1b values instead of restating them.
- **P5B §33.6 (RV-07).** Confirm FFOREST-REF-258's trigger covers a volume-biomass edition mismatch (NSVB against the
  component-ratio method).
- **Growth maintainer, M0 week 1 (RV-11, RV-13).** One FIADB query each: is `COND.SDIMAX_RMRS` populated for TX, LA,
  MS and AL plots, and what format is `PLOT.ECOSUBCD` in?

## Verification log

- **Inputs read.** The extract, read whole; raw P3A.md and P3C.md for every hunk; P4.md:397, :487, :800, :1302-1304
  and :1562-1567; P3B.md:1010 and :1154; `PD_appendixD_lead.md:24`; VALIDATION_PROBE_R1 finding 6; R2_RULES; and the
  spine.
- **Probes.**
  - `r2_p3ac_probe.py` and `r2_ka1_table.py` live in the session scratchpad and use the standard library only. They
    ran with `python3 -I` earlier in this session; the values above are their outputs.
  - Re-derived by hand this turn: the KA LEVs at T = 26–30 for b = 125, c = 6; the §194 schedule; the TOST power;
    the Fisher z bound; and the 0.95^n coverages.
- **Web.**
  - NSVB's September 2023 switch and its retroactive application, and Westfall et al. 2024 (GTR WO-104), were checked
    earlier this session. The exact FIADB release number is still [verify].
  - `PLOT.ECOSUBCD` is confirmed only by a secondary source (a 2023 blog post citing the FIADB User Guide) [verify].
  - The `SDIMAX_RMRS` population rule is unconfirmed [U].
  - The 33 CFR 323.4(a)(6) provisions are confirmed to exist. The §404(f)(2) text was not fetched.
- **Shell unavailable.** $BUILD_SSD is full (ENOSPC), so Bash cannot start: it writes its output capture
  there. Nothing was deleted to make room. As a result:
  - gen_registers, `assemble_plan.py --check` and `check_xrefs.py` were not run.
  - No plan file changed, so the R2 §5 checks apply when an owner integrates these diffs.
  - Byte counts are hand tallies (±3%).
- **Expected xref effect.** RV-09 and RV-12 give OPEN-OBL-2 and OPEN-ACCT-3 their first body citations, so P3C's
  findings should go from 2 to 0 (`XREF_REPORT` run of `plan6.md`). P3A had 0 and gains no uncited ID:
  - FFOREST-REF-714 has a register row and two citations.
  - KA-ACCT-1…3 are bold definitions cited by GATE-ACCT-01's row.
  - No new verbs are introduced.
- **Not touched.** `planning/beads/lead_patches.tsv`, sibling repos and every plan file. No files were deleted.
