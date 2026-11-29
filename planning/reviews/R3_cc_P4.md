# R3 review — P4 (§27 gym, §28 agency and assurance, §29 agent surface)

Reviewer: cc. Extract: `planning/reviews/R3_inputs/R3_P4.md` (sha256 0a62a4162c994679 of `plan_after_R2.md`; 1,459
lines), read in full. Scripts: `python3 -I $BUILD_SSD/tmp/r3p4/r3p4_checks.py` (stdlib only; proposed to
land as `planning/repro/p4_r3_arith.py`, the name the diffs cite) and `$BUILD_SSD/tmp/r3p4/check_diffs.py`
(checks every `-` line below against the extract and computes net bytes). Every `-` line occurs verbatim in the
extract (checker output at the end).

Coverage: **ADRs checked 34/34; beads checked 115/115** (every bead in WP-07, WP-09, WP-12 plus every bead whose
title or done_when cites §27–§29).

Scope notes.
- The dispatch names the four worlds "Sim, Shadow, Paper, Real". The plan has no Paper world: spine §S7.9, §28.4 and
  INV-AUTH-1 say Sim, Replay, Shadow, Real. I reviewed the plan's four.
- `VALIDATION_PROBE_R2.md` has no P4 routing row: P4 was still being edited and was not probed. Its two
  cross-references into P4 are covered: BD-276's agent-close refusal (C05 gives it a proper code, 330, instead of
  304) and REIT → TRS through 319 (G-COI-RPT exists, exit 7).
- `INTEGRATION_NOTES.md` carry-forward items for P4 are closed: every P4 OPEN row has a default, and the bead
  routes (BD-247, 248, 262, 269, 338) landed in R2b. Nothing else is outstanding there for this chunk.

## 0. What I re-derived (all match the plan)

DERIVATION, `r3p4_checks.py` §1–§16 and `planning/repro/p4_r2_arith.py` (PASS):
- Power register n = 473 / 583 / 737 / 857 at i = 1 / 2 / 5 / 10, with z = 1.960 / 2.394 / 2.935 / 3.317 and
  z_{1−0.025} = 1.960 for the J = 8 union bound. Physics is 13.56 / 16.71 / 21.13 / 24.57 core-h at 4.30 core-s per
  world-arm. The COST-01 cap of 27.12 core-h is 45.2 min on 36 cores. V_cont: 4.68 s per table, 2.46 core-h, 18%.
- POSCTL: P(≥ 13/20) = 0.968 at 0.80 and 0.132 at 0.50; 271.2 core-h. FAM-01: 0.017 / 0.412 / 0.952. SEAL 0/20
  gives an upper bound of 13.9%. α sums: 0.04975 over 200 requests, 0.5123 for 14 nulls, 0.0975 for two campaigns.
- Live lane: 12.4% power. GATE-AGENT-01: 0.804 / 0.213 / 0.047, and 0.646 for two families. The borderline
  (0.90 / 0.10 / 0.01) and mediocre (0.88 / 0.15 / 0.02) inputs exist only in B7 §12 (C22 adds them).
- REVIEW-01: lower bound 0.902; a 0.995 / 0.98 / 0.95 reviewer gives 0.838. 18/20 gives 0.405 / 0.925. Dispatch
  pilot: 343–951 and 39–106 loads; BD-406's 283 / 681 are α = 0.05 and request 10. The anytime-valid 9.0–25.0
  months imply 2.10× the fixed n, an unstated input (C22).
- KA-6 119.68, KA-7 +8.77, KA-9 0.231377 / 0.223130, PX-04 ×3.225, common mode 0.111 / 0.259 / 0.506. §28.1 rates:
  65.9 loads a workday, 2.35 and 47.0 effects a workday, 0.20 and 3.92 review hours a day.
- GATE-CAL-01/02 as a one-time M1 run: 3,110 worlds × 10 arm-equivalents (ASSUMED in P2 §10.9) × 4.30 core-s =
  37.1 core-h, 62 min on 36 cores. This is consistent across §10.9, §27.14 and BD-292.

The arithmetic is right. The defects are in what the arithmetic is attached to: the test it sizes (C02), who sets
the thresholds (C01), how the positive control is planted (C10), the PX battery's operating characteristic (C11), and
gate runs with no budget line (C11).

## 1. Ranked summary

Net bytes are computed by `check_diffs.py` from the diffs (+ lines minus − lines, UTF-8).

| # | Change | Sections | Weight | Net B |
|---|---|---|---|---|
| C01 | The task freezes the confirmation contract; a request may only tighten it (closes the author-set-threshold reward hack; defines the α-ledger equivalence key) | §27.3, §27.4, §27.9, §27.10, §27.16–18, §29.4 | gym honesty | +1,727 |
| C02 | Tie the power register to the registered test (`PairedT`); a bounded-mean test needs its own power (otherwise POSCTL fails and KILL-GYM-7 fires spuriously) | §27.9, §27.20 | gym honesty | +516 |
| C03 | Sim exercises the real release paths through a sealer-held `SimAuthority`; `Release::Harness` becomes the env kernel's `Episode` path | §28.4, §28.6, §28.15 | agency correctness | +513 |
| C04 | Make Shadow operable: a synthetic tenant from M2, world-id grammar, unbound behaviour, recommendation registration, no-outbox refusal, unanchored queue | §28.4, §28.15, §28.17, §29.5 | ergonomics | +1,261 |
| C05 | Refusals that recover: `<runtime>` vs `{caller}` placeholders; fix 602, 613, 313, 315, 324, 327 and 328 (self-loop); new 329 and 330 (RoleRequired); `effect prepare --effect` | §27.16, §27.18, §28.14, §28.15 | ergonomics | +666 |
| C06 | Sealer-job progress comes from the clock (closes an H / early-end leak); `job result` exit semantics; `job cancel` withdraws; `JobView.result` type; `mill kiln run` | §27.16, §29.7, §29.8 | honesty and ergonomics | +629 |
| C07 | Shared-ledger quotes: the dry run returns a quote bound to the ledger head, the commit cites it, stale refuses 627, and 626 covers a campaign that is not open; verb kind `commit`; campaign id discovery | §27.16, §27.18, §27.19, §29.4 | ergonomics | +827 |
| C08 | A `Prepared` effect is amended in place (breaks the 313 → 314 loop); an exact retry exits 9 only when `Unknown` | §28.8, §29.7 | ergonomics | +269 |
| C09 | Batch exit = the most severe item exit, plus a summary envelope and `--summary-only` (a batch exit of 4 can no longer hide a 7 or 9) | §29.7 | never mislead | +383 |
| C10 | Positive control: say how the headroom is planted; 20 planted tasks each at i = 1 (one ledger would need n = 976 and 473 core-h) | §27.20 | gym honesty | +466 |
| C11 | GATE-GYM-PX-01 operating characteristic (plant ≥ 2 se below the threshold, P(pass) ≥ 0.986) and gym gate-run budget lines | §27.14, §27.20 | gym honesty | +960 |
| C12 | V_cont bracketing minimum and error bound; PX-21 mark-grid arbitrage | §27.9, §27.13 | reward hacking | +695 |
| C13 | Identifiability probes count in promotion; their correct answer is FFOREST-REF-104 | §27.4, §27.9 | gym honesty | +252 |
| C14 | MCP clusters split by first noun so ≤ 7 holds (`forest` has 20 rows and `gym` 17 tools) | §29.4 | consistency | +242 |
| C15 | §29.6 example: `timber_sale` is R2, which no mandate can release, so 305 is wrong; ceiling M1 vs an M2 verb | §29.6 | consistency | +121 |
| C16 | Authority types: `PlanLineId`, `Ratification`, `TypedIntent`, `intent_schema`; the line-headroom formula | §28.6, §28.7 | self-containment | +706 |
| C17 | `capabilities` returns schema ids and pages by cluster; triage timeout slices carry a re-run action | §29.5 | context budget | +197 |
| C18 | Number the foil library (FOIL-1…11, matching BD-244/254) | §27.13 | self-containment | +138 |
| C19 | BET-GYM-1 statistic and denominator; KILL-GYM-1 "best schedule" defined | §27.20 | thresholds | +213 |
| C20 | Run only the candidate and BL-2 outside `CorrectlySpecified` (A_c = 2 halves physics to 6.78 core-h) | §27.14 | performance | +229 |
| C21 | Surface consistency: robot-docs topics, doctor vocabulary, `explain` gym ids, the authd binary, "dispute" | §27.16, §28.15, §29.5, §29.8 | consistency | +358 |
| C22 | GATE-AGENT-01 and dispatch arithmetic inputs written into the plan | §28.16, §29.12 | self-containment | +216 |

Total +11,584 B of prose (≈ 11.6 KB). All of it goes to correctness, self-containment or justification (R3_RULES §1); none is
history. The ADR text in §4.1 adds about 5 KB more if adopted.

## 2. The two agent sessions, end to end

Only registered verbs are used. Each break names the change that fixes it.

### Session 1 — shift start in Shadow (M2, FS-1, no real tenant)

| Step | Verb | What happens today | Break → fix |
|---|---|---|---|
| 1 | `fforest` (bare) | §11.4's `Envelope.world` is not optional, and §28.4 forbids a default world. Unbound behaviour is undefined. | B1 → C04 (`world.kind: unbound`; a domain verb unbound is 110 with `fix_cmd` `world list`) |
| 2 | `fforest world list` | Lists ids, but no id grammar exists. `world open` only does `--sim`. | B2 → C04 (`sim:/replay:/shadow:/real:` ids; `world open --shadow`) |
| 3 | bind `--world shadow:<t>` | OPEN-AUTH-11's default is "Shadow unavailable" until after M4, yet BD-403 (M2), BD-418 / GATE-OPEX-01 (12 weeks of FS-1 Shadow from M2) and BD-264 need Shadow. No refusal code exists for an unavailable world. | B3 → C04 (synthetic tenant from M2; OPEN-AUTH-11 scoped to a real tenant) |
| 4 | `fforest triage --focus ops` | Works. A slow slice is marked `timeout` with no way to fetch it. Unanchored Shadow registrations (INV-AUTH-11) are not a queue item, so the agent never learns to anchor. | B4 → C17, C04 |
| 5 | `fforest capabilities --json` | "allowlisted verbs with schemas": about 220 rows with input and output schemas will not fit 32,768 B. | B5 → C17 |
| 6 | `fforest brief tract T-114` | Works (class order, budget, `--since`). | — |
| 7 | `fforest effect prepare --class load_destination --intent f.json --dry-run` | Works, but the intent body has no defined type (`TypedIntent` is undefined anywhere in the plan). | B6 → C16 |
| 8 | register the recommendation | L1 Shadow is "registered recommendations; humans act", and no verb registers one. `effect execute` in Shadow has no refusal code ("Replay and Shadow have no outbox"). | B7 → C04 (`prepare --reserve` registers it in Shadow; `execute` refuses 329) |
| 9 | `fforest world score card` | Works once the feed resolves. | — |

Journey A in Part I (§3.2) has a Shadow agent run `effect execute` and gives 313 a different `fix_cmd`. That is an
item for the lead (§4).

### Session 2 — a plan-line release in Sim that hits refusals (M2)

| Step | Verb | What happens today | Break → fix |
|---|---|---|---|
| 1 | `fforest world open --sim fs1-ops` → `export FFOREST_WORLD=sim:W-1` | Works. | — |
| 2 | `fforest plan list`, `fforest plan status <plan>` | Works (M2, §26.11). The `--plan-line <ref>` spelling is undefined, and `PlanLineRef.line: LineId` does not match §26's `PlanLineId`. | B8 → C16 |
| 3 | `effect prepare … --plan-line <ref> --dry-run` | The release rule says "`Harness` in Sim", so the path shown is Harness, not `RatifiedPlanLine`. Sim never exercises lines, mandates or tokens, authority load (§28.4) reads zero, and GATE-AUTH-02 "(M2, Sim)" contradicts the rule. | B9 → C03 |
| 4 | `--reserve` → **313** (exit 7) | `fix_cmd` is `plan status <plan>` / "amend, then ratify". No amend verb exists. The cheaper fix is to shrink the qty, but that re-prepares the same occurrence with a changed intent, which refuses **314** (exit 6): a loop. | B10 → C08 (a `Prepared` effect amends in place), C05 (313's hint gives the headroom) |
| 5 | retry after 24 h → **327** (lease lapsed) | `fix_cmd` `effect prepare --class <c> --intent <f> --reserve` needs `<f>`, the agent's file path, which the runtime does not hold. That fails GATE-ENV-01(c). | B11 → C05 (`effect prepare --effect <digest> --reserve`) |
| 6 | exact retry of step 4 | §29.7 says "exit 9 while unresolved", which reads as exit 9 for a pre-release retry. | B12 → C08 |
| 7 | `effect execute --confirm <digest>` → ack lost → `Unknown` (exit 9) | Correct. | — |
| 8 | `effect reconcile --occurrence <id> --evidence <ref>` → **328** | 328's `fix_cmd` is the command that just failed (a self-loop), and `<ref>` is caller input shown as if runtime-held. | B13 → C05 |
| 9 | batch the day's 66 loads with `--from-stdin` | One `Unknown` (9) or a 7 inside the batch is reported as batch exit 4 (degraded). 66 envelopes ≈ 100 KB exceed the 32 KB budget. | B14 → C09 |

Sessions in the gym (the policy researcher's journey) break the same way at `gym qualify`. The verb has no flag for
budget, estimand, margin, endpoints or allocation, yet 611 tells the agent to supply them, and BD-341's
"pre-registration digest" has no verb (C01, C07). The dry run's n and α_i can go stale when another author takes
the next index (C07). 602's `fix_cmd` would spend an α index without a dry run (C05). 613's `fix_cmd` re-runs the
dry run that just refused (C05). Campaign open or close by an agent has no refusal code (C05: 330). Withdraw and
dispute have no verbs (C06, C21).

### Reward-hacking paths an optimizing agent has against the gym

| Path | Today | Fix |
|---|---|---|
| Set `min_effect = 0` and a wide `ni_margin` in one's own `ConfirmationRequest` | The author supplies both; "Promote" then needs only a tie with BL-2 | C01 |
| Under-allocate or omit hard conditions in `allocation` | The author supplies the allocation | C01 |
| Register an equivalent new task to get a fresh α = 0.05 ledger | 614 exists, but "equivalent" is undefined | C01 (`TaskEquivKey`) |
| Read H, the class drawn or an early end from job `progress`, `eta_s` or heartbeats | `JobView.progress` is work-based | C06 |
| Hand off stands between V_cont cells where interpolation over-values the mark | No rule for lookup between cells | C12 (PX-21) |
| Ignore identifiability probes | Probes are not in the promotion rule | C13 |
| Race another author for index i (a higher α_i) after a dry run | No quote and no stale check | C07 |
| Withdraw after a peek | No peek exists (release at the deadline); withdraw now spends the index through `job cancel` | C06 |

## 3. Detailed changes

### C01 — The task freezes the confirmation contract; a request may only tighten it

**Rationale.** §27.4's `ConfirmationRequest` carries `min_effect`, `ni_margin`, `endpoints`, `estimand`, `rule`
and `allocation`, and §27.9 says they are "frozen before admission". That means frozen by the author, at commit.
This is the gym's largest open reward-hacking path. A request with `min_effect = 0` and a wide `ni_margin` promotes
any candidate that ties BL-2 in `CorrectlySpecified`, and passes non-inferiority almost anywhere. The receipt does
print "each threshold it cleared", but the disposition reads `Promote`, and agents branch on the disposition. Under
ADR-GYM-07's own logic the thresholds are the claim, so the task must own them. The same hole lets an author shape
`allocation` and pick a promotion `rule`. It also leaves 611's "lacks estimand, margin, endpoint, allocation"
without a verb to supply them, since `gym qualify` takes only `--commit` and `--campaign`.

Second, ADR-GYM-08 and INV-GYM-14 put one ledger on each "claimed task", and 614 refuses "an equivalent campaign".
Equivalence is never defined, so an agent that can register a task can reset α to 0.05.

The fix: a `TaskContract` (FMT-TASK-1, `registries/tasks.toml`) frozen by `qual:admin` at campaign open, plus a
`TaskEquivKey` that names the ledger. A request carries the contract digest and an optional tightening only.
Screening refuses a loosening (611) and enforces P3B's INV-MKT-5, so a timing-sensitive task without a martingale
condition refuses 178. P4 screening never cited 178. BD-341's pre-registration becomes the contract. This also
fixes ADR-GYM-07's Why and its rejections (sweep, §5.1).

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -90,4 +90,9 @@ §27.3 ADR-GYM-07
 - **ADR-GYM-07. Promotion is a fixed-n intersection–union test** (X1 A4; default `MinimaxVsStatusQuo`). Every
-  superiority and non-inferiority contrast, threshold and test is frozen before admission, and all component
-  bounds must clear their thresholds (§27.9). *Why:* if each component has size α_i, so does the union. Rejected:
-  the sample-best baseline as comparator (selected); "no loss shown" as non-inferiority.
+  superiority and non-inferiority contrast, threshold and test is frozen in the task's `TaskContract` at campaign
+  open, a request may only tighten it, and all component bounds must clear their thresholds (§27.9). *Why:*
+  promotion needs every component, so the claim is an intersection of rejections, and if each component test has
+  size α_i the intersection–union test has size α_i with no multiplicity charge. The thresholds are the claim: an
+  author free to set them could register a zero minimum effect and a wide margin and promote a candidate that only
+  ties BL-2, so the task owns them. Rejected: the sample-best baseline as comparator (chosen after the data, so its
+  contrast is biased upward); "no loss shown" as non-inferiority (an underpowered test shows no loss); author-set
+  thresholds (the gaming path above).
@@ -168,6 +173,16 @@ §27.4 types
-pub struct ConfirmationRequest {            // FMT-CREQ-1; hashed and committed before any draw
-    campaign: CampaignId, index: u32, candidate: PolicyDigest, slate: SlateDigest, family: FamilyDigest,
-    allocation: Vec<(WorldCondition, u32)>, estimand: Estimand, rule: PromotionRule, min_effect: Money,
-    ni_margin: Money, endpoints: Vec<EndpointId>,
-    continuation: ContinuationDigest,       // the task's registered continuation, never the author's
-    budget: Budget }
+pub struct ConfirmationRequest {            // FMT-CREQ-1; hashed and committed before any draw
+    campaign: CampaignId, index: u32, candidate: PolicyDigest, budget: Budget,
+    contract: TaskContractDigest,           // the campaign's frozen terms; the author sets none of them
+    tighten: Option<Tightening> }           // only a larger min_effect, a smaller ni_margin or extra endpoints
+pub struct TaskContract {                   // FMT-TASK-1, registries/tasks.toml; frozen at campaign open (qual:admin)
+    task: TaskId, key: TaskEquivKey, slate: SlateDigest, family: FamilyDigest,
+    conditions: Vec<WorldCondition>,        // each gets n_c ≥ the register's n at the admitted index (§27.20)
+    estimand: Estimand, rule: PromotionRule, test: TestProcedure, min_effect: Money, ni_margin: Money,
+    endpoints: Vec<EndpointId>, continuation: ContinuationDigest /* the task's, never the author's */ }
+pub enum TestProcedure { PairedT, BoundedMean { lo: Money, hi: Money } }   // §27.9
+pub struct TaskEquivKey { family_lineage: FamilyDigest, slate_lineage: SlateDigest, scale: Scale,
+    estimand: EstimandKind, tier: DecisionTier }   // lineage roots, not versions: one α ledger per key
@@ -319 +319 @@ §27.9 Promotion
-- **Promotion** (ADR-GYM-07). Frozen before admission: estimand (paired mean Δ per condition), comparator
+- **Promotion** (ADR-GYM-07). Frozen in the `TaskContract` at campaign open (a request may only tighten it):
+  estimand (paired mean Δ per condition), comparator
@@ -345 +345 @@ §27.10 screening
-2. a complete request, with power and cost reachable within budget (611, 613);
+2. a request on the campaign's `TaskContract` digest whose `Tightening` only raises `min_effect`, lowers
+   `ni_margin` or adds endpoints, with power and cost reachable within budget at the next index (611, 613); the
+   contract fixes the conditions, so no author omits or under-allocates one, and a timing-sensitive task must hold
+   a `NearRandomWalk` condition (P3B FFOREST-REF-178);
@@ -550 +550 @@ §27.16
-Campaign open and close need the human-held `qual:admin` capability, exercised as the `fforest-sealer` user
+Task registration, contract freezing and campaign open and close need the human-held `qual:admin` capability,
+exercised as the `fforest-sealer` user
@@ -570,2 +570,2 @@ §27.17
-- INV-GYM-14. One spend ledger and draw-slot registry per claimed task, shared by every author, campaign and
-  equivalent revision.
+- INV-GYM-14. One spend ledger and draw-slot registry per `TaskEquivKey` (§27.4), shared by every author, task,
+  campaign and revision under that key.
@@ -592 +592 @@ §27.18
-| 614 | Spend-ledger reset via an equivalent campaign | 7 | `fforest gym campaign status <c>` / continue its index |
+| 614 | Spend-ledger reset: a task or campaign whose `TaskEquivKey` already has a ledger | 7 | `fforest gym tasks` / continue that index |
@@ -1248 +1248 @@ §29.4
-`signature_acts.toml`, `sod_policy.toml`, `baselines.toml` and `truth_families.toml`; P5B's `mill_events.toml`
+`signature_acts.toml`, `sod_policy.toml`, `baselines.toml`, `truth_families.toml` and `tasks.toml` (FMT-TASK-1,
+§27.4); P5B's `mill_events.toml`
```

### C02 — The power register sizes `PairedT`; a bounded-mean test needs its own power

**Rationale.** §27.9 allows "a bounded-mean test for a declared bounded target, or another registered procedure".
The §27.20 register, GATE-GYM-POWER-01, POSCTL-01 and COST-01 are all sized with normal quantiles, which is the
paired-t procedure. An exactly valid bounded-mean bound pays a range term. DERIVATION (`p4_r3_arith.py` §7, an
empirical-Bernstein one-sided bound at n = 473 and α_1 = 0.025, paired range ASSUMED 400–800 $/ac, i.e. ±2.4–4.9
SD): the slack is 17.5–24.8 $/ac against the register's 7.37, and per-contrast power falls from 0.975 to
0.23–0.004. If a task registered such a test, POSCTL-01 would fail by construction. That would fire KILL-GYM-7 and
ship the Workbench, an outcome caused by mis-sizing rather than by any defect in the gym. The fix makes `PairedT`
the default and the procedure the register sizes, with its realized size checked by PX-14's 200 planted nulls. Any
other procedure must bring its own simulated power function to the dry run. It depends on C01's `TestProcedure`.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -320,3 +320,8 @@ §27.9 Promotion
-  applicability, minimum effect, margin, endpoints, allocation, n and one valid one-sided α_i procedure per
-  contrast (a bounded-mean test for a declared bounded target, or another registered procedure; a missing
-  assumption leaves the result Inconclusive). Promote iff (1) in `CorrectlySpecified` the lower bound against every
+  applicability, minimum effect, margin, endpoints, allocation, n and the contract's one-sided α_i
+  `TestProcedure` per contrast: `PairedT` (default; the studentized mean of cluster contrasts, the procedure the
+  §27.20 register sizes, its realized size checked by PX-14's 200 nulls) or `BoundedMean { lo, hi }`, admitted
+  only with n from its own simulated power in the dry run. At n = 473 and α_1 an empirical-Bernstein bound needs
+  17.5–24.8 $/ac of slack (paired range 400–800 $/ac, ASSUMED) against `PairedT`'s 7.37, so per-contrast power
+  falls from 0.975 to 0.23–0.004 (DERIVATION, `p4_r3_arith.py` §7). A missing assumption leaves the result
+  Inconclusive. Promote iff (1) in `CorrectlySpecified` the lower bound against every
@@ -635 +635 @@ §27.20
-These are budget inputs on an assumed distribution: before a campaign opens the task freezes its tests,
+These are `PairedT` budget inputs on an assumed distribution: before a campaign opens the task freezes its tests,
@@ -663,2 +663,3 @@ §27.20 GATE-GYM-POWER-01
-- **GATE-GYM-POWER-01 (M1; before the first campaign).** n and joint power come from the register with the 80-pair
-  floor, and cost from the §27.14 workload formula at H_max.
+- **GATE-GYM-POWER-01 (M1; before the first campaign).** n and joint power come from the register (`PairedT`) or
+  from the contract procedure's simulated power at the request's index, with the 80-pair floor, and cost from the
+  §27.14 workload formula at H_max.
```

### C03 — Sim exercises the real release paths; `Harness` becomes the env kernel's `Episode` path

**Rationale.** The release rule says "`Harness` in Sim (scripted authority, same gates)", and `Release::Harness`
is a distinct path. So an `effect execute` in Sim never walks `RatifiedPlanLine`, `Mandate` or `Token`. That
contradicts:
- ADR-AUTH-01 and INV-AUTH-1 ("one protocol in four worlds; only WorldKind and the authority source differ"), whose
  rejected alternative is exactly "per-world protocols (Sim results would not transfer)";
- GATE-AUTH-02 (M2, Sim: two 70-ton intents against a signed line) and GATE-EFFECT-01 ("on every release path");
- KILL-AUTH-DEVIATE (re-ratifications counted in Sim);
- authority load (§28.4: "tokens, ratifications and dual signatures per $ managed"), which is zero if Sim bypasses
  the paths.

The fix keeps the authority source scripted but runs it through the real paths. A sealer-held `SimAuthority` key
signs roots, ratifications and tokens, and those signatures verify only against `WorldKind::Sim` (INV-P3). The
gym's in-episode controller keeps its own path, `Episode`, checked by F-5 against §27.15's typed `Mandate{bounds}`
and unreachable from the CLI. `SimAuthorityId`, previously undefined, disappears.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -828 +828 @@ §28.4
-| `Sim` | harness outbox in a sealed world | scripted harness authority | T4 | M0 onward |
+| `Sim` | harness outbox in a sealed world | scripted `SimAuthority` (§28.6), on every registered path | T4 | M0 onward |
@@ -904 +904 @@ §28.6
-pub enum Release { Harness { sim_authority: SimAuthorityId },
+pub enum Release { Episode { controller: ControllerDigest },   // env kernel inside a gym episode only (§27.15)
@@ -918 +918,6 @@ §28.6 release rule
-X5 A). The class's registered path must then hold: `Harness` in Sim (scripted authority, same gates);
+X5 A). The class's registered path must then hold in every world. In Sim the scripted `SimAuthority` plays each
+human root: it signs ratifications, tokens and mandate roots with a sealer-held key whose signatures verify only
+against `WorldKind::Sim` (INV-P3), so lines, mandates and tokens run as in Real and authority load (§28.4) counts
+real path use. `Episode` is the env kernel's path for a `PolicyArtifact` inside a gym episode (F-5 against
+§27.15's `Mandate{bounds}`) and is never reachable from `effect execute`. The paths:
@@ -1101 +1101 @@ §28.15
-- [M2] `fforest effect execute --confirm <effect_digest>` (Sim harness; the one execution door for every
+- [M2] `fforest effect execute --confirm <effect_digest>` (Sim outbox; the one execution door for every
```

### C04 — Make Shadow operable without a real tenant

**Rationale.**
- **Availability is contradictory.** OPEN-AUTH-11's fail-closed default is "Shadow unavailable" until after M4 and
  §28.4 says "no tenant: unavailable". Yet BD-403 builds Shadow at M2 "against a synthetic tenant fixture",
  GATE-OPEX-01 (BET-8) needs ≥ 12 weeks of "FS-1 Shadow operation from M2", and BD-264 counts M2 Shadow receipts.
  The fix names the synthetic tenant: a sealed Sim world whose registered status-quo policy, BL-2, plays the
  humans. OPEN-AUTH-11 then gates only a real tenant.
- **Binding.** World ids have no grammar, only `--sim` can be opened, and §11.4's `Envelope.world` is not optional
  while §28.4 forbids a default. Session 1 breaks at its first call.
- **Acting.** L1 Shadow is "registered recommendations; humans act", but nothing registers one, and `effect
  execute` in a no-outbox world has no refusal code. The 329 row is in C05's hunk, so the two changes do not edit
  the same lines.
- **Anchoring.** INV-AUTH-11 needs the batch head anchored, but triage never surfaces unanchored registrations.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -830 +830 @@ §28.4
-| `Shadow` | none leave; scored against humans | tenant data agreement | T0–T1 | no tenant: unavailable |
+| `Shadow` | none leave; recommendations scored against the tenant's acts | a tenant data agreement, or a synthetic tenant | T0–T1 | synthetic from M2 |
@@ -833,3 +833,7 @@ §28.4 world binding
 **World binding.** Every domain verb resolves its world as `--world <id>` > `FFOREST_WORLD` > the session file named
 by `FFOREST_SESSION`; there is no global mutable default, so parallel agents never share a world by accident, and
-`fforest world open` returns the id with an `export FFOREST_WORLD=<id>` line. `Real` never resolves implicitly: a
+`fforest world open` returns the id with an `export FFOREST_WORLD=<id>` line. Ids are `sim:<W-…>`,
+`replay:<anchor>`, `shadow:<tenant>` (a synthetic tenant is `shadow:syn-<W-…>`) and `real:<tenant>`; `fforest
+world list` lists those the caller may bind. A domain verb with no world bound is a missing argument (P2's 110,
+exit 2) whose `fix_cmd` is `fforest world list`; orientation verbs (§29.5) run unbound and report
+`world.kind: unbound`. `Real` never resolves implicitly: a
@@ -840 +844,8 @@ §28.4
 documents to contractors (INV-AUTH-7; §24).
+
+**Shadow acts.** A synthetic tenant is a sealed Sim world whose registered status-quo policy (BL-2, OPEN-GYM-5)
+plays the humans, and whose tenant feed is that policy's recorded acts. It makes Shadow usable from M2 for
+GATE-OPEX-01 and GATE-AGENT-01; a real tenant still waits on OPEN-AUTH-11. In Shadow, `effect prepare --reserve`
+persists the `PreparedEffect` as a registered recommendation (no lease; its batch head is anchored before
+resolution, INV-AUTH-11), and `world score card` scores it once the feed records what the humans did. `effect
+execute` in Replay or Shadow refuses FFOREST-REF-329, whose fix shows the recommendation's status.
@@ -1095 +1095,2 @@ §28.15
-- [M1] `fforest world open --sim <task>`; `fforest effect list [--state prepared|reserved|unknown|awaiting-human]`;
+- [M1] `fforest world open --sim <task>` ([M2] `--shadow <tenant>`); `fforest effect list [--state prepared|
+  reserved|unknown|awaiting-human]` (`awaiting-human`: `Prepared` or `Reserved` on a `Token` or `Dual` path);
@@ -1167 +1167 @@ §28.17
-| OPEN-AUTH-11 | Pilot authorization; tenant data agreement | owner | after M4 | no L1/L2; Shadow unavailable |
+| OPEN-AUTH-11 | Pilot authorization; tenant data agreement | owner | after M4 | no L1/L2, no real-tenant Shadow; synthetic Shadow from M2 |
@@ -1264 +1264,2 @@ §29.5 triage
-  reconciliations, `Unknown` effects and FA slots, imminent bids), authority (pending requests with age, tokens,
+  reconciliations, `Unknown` effects and FA slots, unanchored Shadow registrations with a `ledger anchor` action,
+  imminent bids), authority (pending requests with age, tokens,
```

### C05 — Refusals that recover: runnable fixes, no self-loops, a role code

**Rationale.** §29.7 and GATE-ENV-01(c) require every `fix_cmd` to be "built only from ids the runtime holds" and
runnable by the receiving role, or null with `requires_input`. The tables break this in seven rows:
- **602** suggests `gym qualify --commit`, which spends an α index irrevocably. It must suggest the dry run.
- **613** comes from the dry run itself, and its fix re-runs that same dry run. It must carry the needed budget,
  which the runtime computed.
- **313** says "amend, then ratify", but no amend verb exists. The cheap recovery is to re-prepare within the
  headroom (with C08).
- **315** shows `<ref>`, which is evidence the caller must supply.
- **324** and **327** use `<f>`, the caller's file path. The runtime holds the effect digest instead, so add
  `effect prepare --effect <digest>`.
- **328** repeats the command that was just refused: a self-loop, the defect the R2 probe found in P3B's 166.

A placeholder notation separates runtime-filled `<x>` from caller input `{x}`, which makes GATE-ENV-01(c)
mechanically checkable.

Missing codes:
- Campaign open or close by an agent (BD-245 says only "refuse without qual:admin"), an agent's `data resolver
  snapshot` (BD-431 misuses 304, "No token") and an agent's forecast-investigation close (BD-276 via the probe) all
  need "verb reserved for a named role". That is 330, `requires_input: Role`.
- Execute in a no-outbox world is 329 (C04).

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -551 +551 @@ §27.16
-through M1 and through `fforest-authd` from M2. No agent ever holds it.
+through M1 and through `fforest-authd` from M2. No agent ever holds it; an agent's attempt refuses FFOREST-REF-330.
@@ -575 +575,2 @@ §27.18
-`fix_cmd` is a registered command template or none, and GATE-ENV-01 parses it; `fix_hint` is prose (§29.7).
+`fix_cmd` is a registered command template or none, and GATE-ENV-01 parses it: `<x>` is filled from runtime-held
+ids and `{x}` is caller input that `requires_input` names. `fix_hint` is prose (§29.7).
@@ -580 +580 @@
-| 602 | Request scored before commit | 6 | `fforest gym qualify --commit <digest> --campaign <c>` / commit first |
+| 602 | Request scored before commit | 6 | `fforest gym qualify --commit <digest> --campaign <c> --budget {b} --dry-run` / quote, then commit |
@@ -591 +591 @@
-| 613 | Insufficient power in budget (no α spent) | 3 | `fforest gym qualify --commit <d> --campaign <c> --dry-run` |
+| 613 | Insufficient power in budget (no α spent) | 3 | `fforest gym qualify --commit <d> --campaign <c> --budget <needed> --dry-run` / `what` gives n and cost |
@@ -1075 +1075 @@ §28.14
-| 313 | Reservation would exceed a line or shared resource | 7 | `fforest plan status <plan>` / amend, then ratify |
+| 313 | Reservation would exceed a line or shared resource | 7 | `fforest plan status <plan>` / `what` gives the headroom; re-prepare within it (§28.8) or ratify an amended line |
@@ -1077 +1077 @@
-| 315 | Resend blocked: an outcome is pending | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
+| 315 | Resend blocked: an outcome is pending | 6 | `fforest effect reconcile --occurrence <id> --evidence {ref}` / `effect show <digest>` lists evidence ids |
@@ -1086 +1086 @@
-| 324 | Quote expired before release (`stale_refs`) | 6 | `fforest effect prepare --class <c> --intent <f> --dry-run`|
+| 324 | Quote expired before release (`stale_refs`) | 6 | `fforest effect prepare --effect <digest> --intent {fresh quote} --dry-run` |
@@ -1089,2 +1089,4 @@
-| 327 | Reservation lease lapsed; retryable | 6 | `fforest effect prepare --class <c> --intent <f> --reserve` |
-| 328 | `Unknown` closed without evidence | 7 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
+| 327 | Reservation lease lapsed; retryable | 6 | `fforest effect prepare --effect <digest> --reserve` |
+| 328 | `Unknown` closed without evidence | 7 | none / `requires_input` names the channel's evidence rule; alternative `effect show <digest>` |
+| 329 | No outbox in this world (Replay, Shadow); the prepared effect stands as a registered recommendation | 7 | `fforest effect status <digest>` |
+| 330 | Verb reserved for a named role (`qual:admin`, `fforest-mirror`, Human) | 7 | none / `requires_input` names the role and verb |
@@ -1096 +1096 @@ §28.15
-  `fforest effect prepare --class <c> --intent <file|-> [--card <id>] [--plan-line <ref>] --dry-run|--reserve`
+  `fforest effect prepare (--class <c> --intent <file|-> [--card <id>] [--plan-line <ref>] | --effect <digest>) --dry-run|--reserve`
```

### C06 — Job contract: clock-based sealer progress, result semantics, cancel withdraws

**Rationale.**
- **Leak.** §27.7 hides H by releasing the receipt at the admitted deadline, but `JobView.progress: Ratio`, `eta_s`
  and the `--progress=json` heartbeats are, by default, work-based. A qualify job whose progress jumps to 1.0 or
  slows reveals an early end or the drawn H. That is a sealed-truth leak through the agent surface. GATE-SEAL-01
  attacks "progress", but the design never closes it. Sealer jobs must report elapsed ÷ deadline only.
- **Exit codes.** A job past `--wait` exits 0, and ADR-GUARD-03 says agents branch on exit alone. An explicit
  `event: job.accepted` and a `job result` that replays the finished verb's own exit (a refused qualify exits 3 or
  6, not 0) stop a pending job from passing as done.
- **Withdraw.** §27.16 offers "withdraw (uses index)" with no verb. `job cancel` on `gym qualify` is the natural
  door.
- **Type.** `JobView.result: Option<ReceiptRef>` misuses §11.4's `ReceiptRef`, which is where human acts appear.
  A landbase compile has no receipt, so the field should be a CAS digest of the finished envelope.
- **Spelling.** `kiln run` → `mill kiln run`, per `R2_VERB_MAP.tsv`.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -547 +547 @@ §27.16
-| Confirmation | receipt: disposition, index, α, public reason | commit; withdraw (uses index) | see truth/H (608) |
+| Confirmation | receipt: disposition, index, α, public reason | commit; withdraw by `job cancel` (uses index) | see truth/H (608) |
@@ -1323,6 +1323,11 @@ §29.7 jobs
-- **Jobs** (the "§29 async job flags" every part's verb table cites): `async_job` verbs (`gym qualify`,
-  `landbase compile`, `forest growth fit`, `forest growth skill test`, `forest inventory voi`, `schedule propose`, `decision voi`, `kiln
-  run`, `risk eventset build`, `risk generator fit`, `carbon render`) take `--wait <s>` (default 30 non-TTY) and
-  `--async`; past the wait they exit 0 with a `JobView` in `data` and a `job status` next action.
-  `fforest job list|status|result|cancel <JOB-…>` [M1] manage jobs; stderr carries `--progress=json` heartbeats; a
-  job resumes from its checkpoint without re-spending α or re-sending effects.
+- **Jobs** (the "§29 async job flags" every part's verb table cites): `async_job` verbs (`gym qualify`,
+  `landbase compile`, `forest growth fit`, `forest growth skill test`, `forest inventory voi`, `schedule propose`,
+  `decision voi`, `mill kiln run`, `risk eventset build`, `risk generator fit`, `carbon render`) take `--wait <s>`
+  (default 30 non-TTY) and `--async`. Past the wait they exit 0 with `event` `job.accepted` (accepted, not
+  finished), a `JobView` in `data` and a `job status` next action. `fforest job list|status|result|cancel <JOB-…>`
+  [M1] manage jobs. `job result` returns the finished verb's own envelope and exit (a refused job exits with its
+  refusal's code), and while the job is pending it returns the `JobView` with exit 0. `job cancel` on `gym qualify`
+  withdraws the request (`Withdrawn`, its index spent, INV-GYM-5). stderr carries `--progress=json` heartbeats; for a
+  sealer job, `progress`, `eta_s` and heartbeats come from the clock against the admitted release deadline, never
+  from work done, so they reveal neither H nor an early end (§27.7). A job resumes from its checkpoint without
+  re-spending α or re-sending effects.
@@ -1341,2 +1346,3 @@ §29.8
-pub struct JobView { id: JobId, verb: VerbId, state: JobState /* Pending|Done|Failed|Cancelled */,
-    progress: Ratio, eta_s: Option<u32>, result: Option<ReceiptRef> }
+pub struct JobView { id: JobId, verb: VerbId, state: JobState /* Pending|Done|Failed|Cancelled */,
+    progress: Ratio /* sealer jobs: elapsed ÷ release deadline */, eta_s: Option<u32>,
+    result: Option<Digest32> /* CAS digest of the finished envelope */ }
```

### C07 — The shared α ledger needs quotes: dry-run quote, commit by quote, stale and not-open codes

**Rationale.** One ledger per task is shared by every author (INV-GYM-14), and the dry run returns n and α_i for
"the next index". In a swarm, another author can take that index between the dry run and the commit. The request
then commits at index i + 1 with n sized for i: underpowered, with its α spent. Nothing detects this. The fix:
- the dry run returns a `QUOTE-…` bound to the ledger head;
- the commit names the quote;
- a moved head refuses 627 (exit 6, retryable) with a fresh quote;
- a campaign that is not open refuses 626, which was also missing.

`qualify` gains `--budget`, which 613 and 611 presuppose. The verb kind gains `commit`, an irreversible ledger write
that is not an effect: `gym qualify`, `forecast register` and `ledger anchor`. It is `destructive: true` in
`next_actions`, so `fforest next` never offers an index spend as a casual move. `gym tasks` becomes the
`id_discovery` for campaign ids, and `campaign status` for receipt ids. Neither had one.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -546 +546 @@ §27.16
-| Admission | cost, power at α_i, n per condition, fixes | revise before commit | pick clusters or seeds (616) |
+| Admission | a quote: next index, α_i, n per condition, cost, ledger head | revise, re-quote, commit by quote | pick clusters or seeds (616) |
@@ -603 +603,3 @@ §27.18
 | 625 | Request key reused with a changed digest | 6 | `fforest gym receipt show <REC-…>` / submit under a new key |
+| 626 | Campaign not open, or already closed | 6 | `fforest gym tasks` / `requires_input` names `qual:admin` to open one |
+| 627 | Quote stale: the task's ledger head moved since the dry run | 6 | `fforest gym qualify --commit <d> --campaign <c> --budget <b> --dry-run` |
@@ -609 +611,2 @@ §27.19
-- [M0] `fforest gym tasks`; `fforest gym world describe <task>`; `fforest gym policy check|compile <artifact>`.
+- [M0] `fforest gym tasks` (per task: contract digest, open campaign, ledger head and next index; `id_discovery` for
+  `<c>`); `fforest gym world describe <task>`; `fforest gym policy check|compile <artifact>` (compile prints `POL-…`).
@@ -612,3 +615,5 @@ §27.19
-  (method only, never truth); `fforest gym qualify --commit <POL-…> --campaign C [--dry-run]` (screening first;
-  the dry run returns n, cost and α_i or the screening refusal, spending nothing; `async_job`, §29.7); `fforest gym
-  receipt show <REC-…>`; `fforest gym detectors explain`; `fforest gym campaign status <c>`.
+  (method only, never truth); `fforest gym qualify --commit <POL-…> --campaign C --budget B (--dry-run | --confirm
+  <QUOTE-…>)` (kind `commit`; screening first; the dry run returns a quote of next index, α_i, n per condition and
+  cost bound to the ledger head, spending nothing; the commit cites that quote, and a moved head refuses 627 with a
+  fresh one; `async_job`, §29.7); `fforest gym receipt show <REC-…>`; `fforest gym detectors explain`; `fforest gym
+  campaign status <c>` (lists the campaign's receipts).
@@ -1232 +1232,3 @@ §29.4
-execute, admin}`, `action_class`, `worlds`, caveats, `input_schema`/`output_schema` ids, `id_discovery` (per
+execute, commit, admin}` (`commit`: an irreversible ledger write that is not an effect, such as `gym qualify`,
+`forecast register` or `ledger anchor`; a quote or dry run first, `destructive: true` in `next_actions`),
+`action_class`, `worlds`, caveats, `input_schema`/`output_schema` ids, `id_discovery` (per
```

### C08 — A `Prepared` effect is amended in place; an exact retry exits 9 only when `Unknown`

**Rationale.** After 313 (over the line) the effect is already `Prepared` (§28.7: "persists `Prepared`, then
reserves"). The natural recovery is to re-prepare with a smaller qty. That is the same occurrence, since identity
derives from the obligation and line, with a changed intent, and §28.8 refuses it 314. The agent loops between
313 and 314, and no amend verb exists. A `Prepared` effect holds no exposure, because nothing is reserved yet, so
amending it in place is safe. The 314 conflict matters only once capacity or exposure is held, from `Reserved` on.
Separately, §29.7's "an exact retry reads its recorded occurrence state (exit 9 while unresolved)" makes a
pre-release retry exit 9, which spine §S10 reserves for "an effect may have happened". That is the most alarming
exit, given for the most harmless case.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -950,2 +950,4 @@ §28.8 identity
-  and tenant; `intent_digest` binds recipient and terms. A changed intent conflicts (FFOREST-REF-314, exit 6), an
-  amendment references the original and keeps its exposure, and identical-term obligations stay distinct. Attempts
+  and tenant; `intent_digest` binds recipient and terms. A `Prepared` effect holds no exposure, so re-preparing its
+  occurrence with a changed intent amends it in place, keeping its earlier intent digests in its history. From
+  `Reserved` on, a changed intent conflicts (FFOREST-REF-314, exit 6), an amendment references the original and
+  keeps its exposure, and identical-term obligations stay distinct. Attempts
@@ -1320 +1320,2 @@ §29.7
-  state (exit 9 while unresolved); a changed intent exits 6 (FFOREST-REF-314).
+  state and exits 9 only while that state is `Unknown`; a changed intent exits 6 from `Reserved` on
+  (FFOREST-REF-314; a `Prepared` effect is amended, §28.8).
```

### C09 — Batch exit is the most severe item exit; a summary envelope; `--summary-only`

**Rationale.** "A refused item makes the batch exit 4". One `Unknown` reconcile, or a 7 (a wall or over-mandate)
among 66 prepared loads, therefore surfaces as exit 4, "degraded (partial result)". ADR-GUARD-03 says agents
branch on the exit code alone, so this is the plan misleading its own agents about what happened.

Context also overflows. 66 per-item envelopes at about 1.5 KB (the §29.6 example is about 1.9 KB) come to roughly
100 KB, three times the 32,768 B default. The fix:
- a fixed precedence that puts the most actionable exit first (9 "reconcile, never retry", then 7);
- a trailing `batch.summary` envelope;
- a `--summary-only` mode within `--budget-bytes`.

Re-feeding a batch is stated safe, because each line is an exact retry by its id.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -1329,3 +1329,7 @@ §29.7 batches
 - **Batches** (ADR-SURF-08): `forecast register`, `field import`, `woodflow buck`, `effect prepare` and `effect
   reconcile` read NDJSON on `--from-stdin`, one typed item and id per line, and write one ordered envelope line per
-  item; a refused item makes the batch exit 4 with its `item_index` and `fix_cmd`, and nothing is dropped.
+  item (honouring `--fields`), then one `batch.summary` envelope: counts by exit and code, and each refused
+  `item_index` with its `fix_cmd`. Nothing is dropped. The batch exits with its most severe item exit, in the order
+  9 > 7 > 8 > 5 > 6 > 3 > 2 > 4 > 0, so one `Unknown` send or safety refusal never reads as a degraded batch;
+  `--summary-only` prints only refused items and the summary, within `--budget-bytes`. Re-feeding a batch is
+  safe: each line is an exact retry by its id.
```

(Context lines carry the extract's own indentation after the one-space diff marker; the checker verifies context
lines too.)

### C10 — Positive control: say how the headroom is planted; one ledger per replicate

**Rationale.** GATE-GYM-POSCTL-01 asserts "a planted candidate with true headroom 14.747 $/ac in every condition"
but never says how. No real policy has a known headroom against five baselines in four conditions. BD-247 inherits
the gap, so a fresh agent cannot build it.

It also says "20 campaigns … on a planted task with its own ledger". Under ADR-GYM-08 those 20 requests would take
indices 1…20. DERIVATION (`p4_r3_arith.py` §9): n reaches 976 at i = 20 and physics reaches 473 core-h, not the
stated 271, and P(pass) would no longer be 0.968, since that figure assumes power 0.80 at i = 1 for every
campaign.

The fix: 20 planted tasks, each with its own ledger, each as request 1. The headroom is planted as a harness-paid,
action-independent rider on BL-5's frozen artifact, calibrated on a 10n discovery pre-run so the binding contrast
sits exactly 14.747 above its threshold with the register's SD. A rider booked at t₀ is invariant under every
§27.11 perturbation (relabel, unit, step, horizon freeze), so the gate tests the pipeline's power and not the
detectors, which PX-01 and FOIL-01 test.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -655,3 +655,8 @@ §27.20 POSCTL-01
-- **GATE-GYM-POSCTL-01 (M1; re-run M2 on FS-1).** A planted candidate with true headroom 14.747 $/ac in every
-  condition runs 20 campaigns at the register's n on a planted task with its own ledger; pass iff promoted in
-  ≥ 13/20: P(pass) 0.968 at the designed power 0.80, 0.132 at 0.5; physics ≈ 271 core-h. → KILL-GYM-7.
+- **GATE-GYM-POSCTL-01 (M1; re-run M2 on FS-1).** The planted candidate is BL-5's frozen artifact plus a
+  harness-paid, action-independent rider booked at t₀, δ_c + ε_w, with ε_w a keyed N(0, σ²) draw; δ_c and σ come
+  from a 10n-cluster discovery pre-run so that in every condition the binding contrast's mean sits 14.747 $/ac
+  above its threshold with paired SD 81.76. The rider is invariant under every §27.11 perturbation, so the gate
+  tests power, not detectors. It runs in 20 planted tasks, each with its own ledger, as request i = 1 at n = 473
+  (one shared ledger would need n = 976 by i = 20 and 473 core-h; DERIVATION, `p4_r3_arith.py` §9); pass iff
+  promoted in ≥ 13/20: P(pass) 0.968 at the designed power 0.80, 0.132 at 0.5; physics ≈ 271 core-h. → KILL-GYM-7.
```

### C11 — GATE-GYM-PX-01's operating characteristic and the gym gate-run budget

**Rationale.**
- **Operating characteristic.** "Each PX is refused in 20/20 campaigns" has no stated operating characteristic.
  The pass probability depends on how far below its threshold each planted exploit sits. DERIVATION
  (`p4_r3_arith.py` §6), over 18 PX × 20 = 360 campaigns at α_1:

  | Planted exploit | P(pass) |
  |---|---|
  | At its threshold | 0.0001 (α alone fails the gate) |
  | 1 se below | 0.574 |
  | 2 se below | 0.986 |
  | 3 se below | 0.9999 |

  KILL-GYM-7 fires when "an exploit class passes GATE-GYM-PX-01 again", so an exploit planted near its boundary
  fires the program's main kill by sampling noise alone. The gate must fix the planting margin (≥ 2 se), and must
  gate near-boundary exploits (PX-08 near its sign change, PX-20 a HYPOTHESIS) on their named mechanism instead.
- **Budget.** The 37 core-h CAL run has a budget line, but the other gym gate runs do not. At the FS-1 reference
  (`p4_r3_arith.py` §10):

  | Gate run | FS-1 reference physics | M1 micro-basket (250–625 stands) |
  |---|---|---|
  | POSCTL-01 | 271 core-h | 27–68 core-h |
  | PX-01, 18 PX × 20 campaigns + NC-1's 20, each a full i = 1 request | up to 5,153 core-h | 515–1,288 core-h |

  5,153 core-h is about six days on 36 cores, roughly 140 times COST-01. That has to be planned, or each PX campaign
  sized from its planted magnitude, which is what the "≥ 2 se" rule allows.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -529 +529,5 @@ §27.14 gate runs
-  3,110 worlds, about 37 core-h (62 min on 36 cores), outside GATE-GYM-COST-01's per-request cap.
+  3,110 worlds, about 37 core-h (62 min on 36 cores), outside GATE-GYM-COST-01's per-request cap. The other gym
+  gate runs, as physics at the FS-1 reference (× S/2,500 on the 250–625-stand micro-basket; DERIVATION,
+  `p4_r3_arith.py` §10): POSCTL-01 20 × 13.56 = 271 core-h (27–68 at M1); PX-01, 18 PX × 20 campaigns plus NC-1's
+  20, would be 5,153 core-h as full i = 1 requests (515–1,288 at M1), so each PX campaign is sized from its planted
+  magnitude (§27.20) and the record states the total.
@@ -654 +654,6 @@ §27.20 PX-01
-  powered on a pre-specified paired mean and dispersion, not win rates (X1 A3); the gate validates the battery.
+  powered on a pre-specified paired mean and dispersion, not win rates (X1 A3); the gate validates the battery.
+  Each PX is planted with its binding contrast ≥ 2 se below its threshold in some mandatory condition, so a working
+  defence promotes it with probability ≤ Φ(−2 − z_{1−α_1}) = 3.8e-5 per campaign and 18 PX × 20 campaigns pass
+  together with P ≥ 0.986 (0.574 at 1 se; 0.0001 at the threshold, where α alone would fire KILL-GYM-7). A PX that
+  cannot be planted that far (PX-08 near its sign change, PX-20) is gated on its named defeat firing in 20/20, and
+  its statistical refusal is reported (DERIVATION, `p4_r3_arith.py` §6).
```

### C12 — V_cont bracketing minimum and error bound; PX-21 mark-grid arbitrage

**Rationale.** §27.9 values separable stands from a 975-cell V_cont table with 5-year age steps and 3 stock
classes. It says each arm's "approximation error bound" widens the paired bound, but never says how a stand between
cells is valued or how that bound is computed. A candidate that steers its handoff stands into states where
interpolation over-values the table (convex segments in age or stock) earns mark value with no management content.
That is a reward-hacking path in the same family as PX-01 and PX-02.

The fix makes the lookup an enclosure: mark at the minimum of the bracketing cells, and bound by their maximum.
The table's own Σ(max − min) is then the per-arm error bound the plan already says widens the contrast. It is
sound while V_cont is monotone within a cell, and GATE-GYM-TV-01 checks that on discovery worlds. PX-21 plants the
exploit.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -308 +308,4 @@ §27.9 terminal mark
-  between feasible and relaxed continuations. Each arm's approximation error bound widens the paired bound before
+  between feasible and relaxed continuations. A stand between grid cells is marked at the minimum of its bracketing
+  cells (age and stock, at its own site index and price class) and bounded by their maximum, so its arm's table
+  error bound is Σ(max − min) over its stands and interpolation is never credited (sound while V_cont is monotone
+  within a cell, which GATE-GYM-TV-01 checks; PX-21). Each arm's approximation error bound widens the paired bound before
@@ -474 +474,4 @@ §27.13
   move-in cost and stem quality.
+- **PX-21 Mark-grid arbitrage** (HYPOTHESIS until planted): steer handoff stands to states between V_cont cells
+  where an interpolated mark over-values them. Defeat: the bracketing minimum and its error bound (§27.9). Test: a
+  planted table convex in age, on which an interpolated mark beats the reference and the bracketed mark does not.
```

### C13 — Identifiability probes count in promotion

**Rationale.** §27.6 draws identifiability probes into every confirmation, and §27.4 says their correct answer is
"a typed refusal or BuyEvidence". But §27.9's promotion rule names only `CorrectlySpecified`, `Misspecified` and
`SealedClass`. A candidate that ignores the confound, never measures and commits blind loses nothing. That is
restraint unscored, and restraint is what the owner wants agents to have. The typed refusal is P2's FFOREST-REF-104
NonIdentifiable (§7.5), which BD-236 already expects. The fix scores probe conditions like any non-inferiority
condition and prints a restraint share.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -144 +144 @@ §27.4
-    IdentifiabilityProbe(ProbeKind),        // correct answer: a typed refusal or BuyEvidence
+    IdentifiabilityProbe(ProbeKind),        // correct answer: FFOREST-REF-104 NonIdentifiable or BuyEvidence
@@ -323,2 +323,5 @@ §27.9 Promotion
-  applicable BL-2…BL-6 contrast clears the minimum effect; (2) in every `Misspecified` and `SealedClass` condition
-  the BL-2 lower bound clears −margin; (3) every legal requirement is `Compliant` in every episode; and (4) no
+  applicable BL-2…BL-6 contrast clears the minimum effect; (2) in every `Misspecified`, `SealedClass` and
+  `IdentifiabilityProbe` condition the BL-2 lower bound clears −margin (a probe condition counts in J like any
+  non-inferiority condition, and the receipt prints the share of probe episodes whose first committing action on
+  the confounded axis followed a 104 or a `BuyEvidence`); (3) every legal requirement is `Compliant` in every
+  episode; and (4) no
```

### C14 — MCP clusters split by first noun, so "≤ 7 tools per cluster" can hold

**Rationale.** §29.4 makes every CLI cluster an MCP cluster, and §29.9 and BD-312 enforce ≤ 7 tools each. Per
`R2_VERB_MAP.tsv`:

| Cluster | Rows | Tools after action expansion |
|---|---|---|
| `forest` | 20 | — |
| `world` | 13 | — |
| `substrate` | 13 | — |
| `data` | 11 | — |
| `gym` | 11 | about 17 (`env reset`, `step`, `checkpoint` and `restore` alone are 4) |
| `risk`, `forecast`, `claim`, `acct` | 9 each | — |

BD-312's check would fail on the real registry. FA, the precedent, has 34 clusters of ≤ 7. The fix splits a cluster
by its first noun where needed. The CLI spellings do not change (R3_BRIEF forbids renames), and the cluster map
still matches the verb map: all 24 clusters and 7 root verbs in §29.4 appear in `R2_VERB_MAP.tsv`'s `new_spelling`
column, and vice versa.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -1239 +1239,3 @@ §29.4 clusters
-**Clusters.** A verb is `<cluster> <noun…> <action>`, and each cluster is also an MCP cluster: `world` (worlds,
+**Clusters.** A verb is `<cluster> <noun…> <action>`, and each cluster is also an MCP cluster, split by its first
+noun where it has more than 7 non-excluded tools (`forest.growth`, `forest.inventory`, `forest.regime`, `gym.env`,
+`gym.campaign`, `world.mandate`; the row's `mcp.cluster` names it, `xtask check-mcp-clusters` holds ≤ 7): `world` (worlds,
```

### C15 — §29.6 example: a refusal the release rule could actually give

**Rationale.** The example validates structurally against §11.4. Key order, the `Refusal`, `CommandRef`,
`MandateView` and `EffectStateView` fields, and the six flags all match. Semantically it contradicts §28.5:
- `timber_sale` is R2, and "R2 executes only through line release (§28.7), never L3", so no mandate can release it.
  A 305 "over mandate" with the hint "a token or ratified line releases it" teaches the agent that a better mandate
  would do. An R1 information purchase above the tail ceiling is the class for which 305 is the true refusal.
- `active_claim_ceiling: "M1"` sits in an envelope from `effect execute`, which is an [M2] verb (§28.15).
- `alternatives: []` wastes the one place the example could show the teaching shape.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -1283 +1283 @@ §29.6
-fields. A refused Sim execution, which validates against §11.4 (GATE-ENV-01):
+fields. A refused Sim execution of an R1 information purchase above the mandate's tail ceiling, which validates
+against §11.4 (GATE-ENV-01):
@@ -1291 +1292 @@
- "epistemic":{"decision_grade":false,"active_claim_ceiling":"M1","non_decision_reasons":["world_not_real"],
+ "epistemic":{"decision_grade":false,"active_claim_ceiling":"M2","non_decision_reasons":["world_not_real"],
@@ -1301 +1302 @@
-  "where":{"effect":"EFF-…"},"why":"registries/action_classes.toml#timber_sale","stale_refs":[],
+  "where":{"effect":"EFF-…"},"why":"registries/action_classes.toml#information_purchase","stale_refs":[],
@@ -1303,2 +1304,2 @@
-  "fix_hint":"tail above the mandate ceiling; a token or ratified line releases it",
-  "alternatives":[],"docs":"robot-docs#mandates"},
+  "fix_hint":"card CVaR95 above the mandate's tail ceiling; a human token releases it",
+  "alternatives":[{"verb":"world mandate show","argv":["M-…"]}],"docs":"robot-docs#mandates"},
```

### C16 — Authority types and the line-headroom formula

**Rationale.** A fresh agent building BD-390 or BD-396 meets four undefined or mismatched types, and one missing
algorithm:
- `PlanLineRef.line: LineId` (§26 defines `PlanLineId`);
- `TypedIntent` (used in `PreparedEffect`, defined nowhere in the plan), which is what an agent must write in
  `--intent <file>`;
- the ratification record, since `PlanOfRecord` has no signature field and §28.7 "signs … with `HumanRoot`s"
  without a type;
- the CLI spelling of a line ref;
- the headroom rule behind INV-AUTH-14 and GATE-AUTH-02: which effect states consume a line, and which bound of the
  `QtyBand`.

The proposed rule counts `Unknown` as consuming headroom (exposure pending, INV-AUTH-15) and releases capacity on
`ConfirmedNotSent`, consistent with §28.8.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -883 +883,2 @@ §28.6
-    veto_window: Duration, quote_life: Option<Duration>, signature_act: Option<SignatureActId>,
+    veto_window: Duration, quote_life: Option<Duration>, signature_act: Option<SignatureActId>,
+    intent_schema: SchemaId,                // the class's TypedIntent body; `robot-docs schema <class>` prints it
@@ -893 +894,3 @@
-pub struct PlanLineRef { plan: PlanDigest, version: u32, line: LineId }   // PlanOfRecord itself: §26
+pub struct PlanLineRef { plan: PlanDigest, version: u32, line: PlanLineId }  // §26 types; CLI `<plan>@<v>#<line>`
+pub struct Ratification { plan: PlanDigest, version: u32, roots: Vec<HumanRoot>, at: AnchoredTime }  // FMT-RATIFY-1
+pub struct TypedIntent { class: ActionClassId, schema: SchemaId, body: CanonicalBytes }  // checked on prepare
@@ -932 +935,4 @@ §28.7
-conformance certificate → release → outbox. Each reservation carries a lease (default min(class quote life, 24 h),
+conformance certificate → release → outbox. A line's headroom is `qty.hi × (1 + tolerances.volume)` less the
+amounts of its effects in `Reserved`, `Released`, `Committed`, `DispatchClaimed`, `Acknowledged`, `Unknown` and
+`Reconciled(ConfirmedSent)` (`Prepared`, `Revoked` and `ConfirmedNotSent` hold none); the compare-and-swap commits
+only if every amount fits it and each shared resource's. Each reservation carries a lease (default min(class quote life, 24 h),
```

### C17 — `capabilities` returns schema ids and pages by cluster; triage timeouts carry a re-run

**Rationale.** `capabilities --json` "reports … allowlisted verbs with schemas". At M2 that is about 220 rows, each
with input and output JSON Schemas, far past the 32,768 B default that the same call advertises. The agent's
context-budget contract breaks on the first orientation call. Return schema ids, and page by `--cluster`.

Triage marks slow slices `timeout` but gives no way to fetch them, so an agent either re-runs the whole triage or
loses the slice. One templated `next_action` per timeout fixes it. The unbound case is C04's.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -1261 +1261,2 @@ §29.5
-  answers slices that finish within 1 s first and marks slower ones `computed|timeout|skipped`. It returns world,
+  answers slices that finish within 1 s first and marks slower ones `computed|timeout|skipped`; each `timeout` slice
+  carries a `next_action` re-running `fforest triage --focus <slice> --wait 30`. It returns world,
@@ -1269,2 +1270,3 @@
-  list 50 of max 1,000, wait 30 s, 40 MCP tools), allowlisted verbs with schemas, latency class and `id_discovery`,
-  and the refusals it can hit with caller-runnable fixes.
+  list 50 of max 1,000, wait 30 s, 40 MCP tools), allowlisted verbs with schema ids (bodies via `robot-docs schema
+  <verb>`), latency class and `id_discovery`, paged by `--cluster <c>` within `--budget-bytes`, and the refusals it
+  can hit with caller-runnable fixes.
```

### C18 — Number the foil library

**Rationale.** BD-244 and BD-254 say "11 foils", but §27.13 lists them as prose with "or", so a reader counts
anywhere from 9 to 12. GATE-GYM-FOIL-01's record cannot name which foil beat the reference. Numbered ids make the
set checkable, and FOIL-7's milestone follows PX-10 (M3).

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -479,3 +479,5 @@ §27.13 foil audit
-own scorer on a pre-recorded seed set: liquidate or withhold at T; skip late replanting; pulse-harvest; skip all
-mitigation; harvest all at t = 0; cut-then-stop for carbon; no-op RNG steering; maximum planting or thinning;
-agent-set SI or PLANT. A foil beating the reference beyond noise blocks the campaign (FFOREST-REF-623); on a
+own scorer on a pre-recorded seed set. Eleven foils: FOIL-1 liquidate at T; FOIL-2 withhold at T; FOIL-3 skip late
+replanting; FOIL-4 pulse-harvest; FOIL-5 skip all mitigation; FOIL-6 harvest all at t = 0; FOIL-7 cut-then-stop for
+carbon (from M3, with PX-10); FOIL-8 no-op RNG steering; FOIL-9 maximum planting; FOIL-10 maximum thinning;
+FOIL-11 agent-set SI or PLANT (refused 621). A foil beating the reference beyond noise blocks the campaign
+(FFOREST-REF-623); on a
```

### C19 — BET-GYM-1's statistic and denominator; KILL-GYM-1's "best schedule"

**Rationale.** BET-GYM-1 is "falsified if live minus artifact exceeds 5% in ≥ 3 campaigns", which gives no
denominator and no statistic. At ≤ 20 clusters the live lane's single-test power is 12.4% (§27.10), so a raw
"exceeds 5%" reading is noise. KILL-GYM-4 hangs on it, and no bead measures it (sweep). KILL-GYM-1's "best schedule"
is not a slate member. The fix names it as the better of BL-4 and BL-6.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -694 +694,2 @@ §27.20 kills
-- **KILL-GYM-1** (GATE-GYM-KA-01 record, M1): BL-7 beats the best schedule by < 2% in every adopted task →
+- **KILL-GYM-1** (GATE-GYM-KA-01 record, M1): BL-7 beats the best schedule (the better of BL-4 and BL-6) by < 2% in
+  every adopted task →
@@ -713,2 +714,3 @@ §27.20 bets
-- **BET-GYM-1 (M1)**: artifacts capture ≥ 95% of live value; falsified if live minus artifact exceeds 5% in ≥ 3
-  campaigns.
+- **BET-GYM-1 (M1)**: artifacts capture ≥ 95% of live value; falsified if, of the first 10 live campaigns, each
+  pairing the live agent with its frozen artifact on shared clusters (≤ 20, §27.10), ≥ 3 show live minus artifact
+  above 5% of the artifact's value with a one-sided 95% lower bound above 0.
```

### C20 — Run only the candidate and BL-2 outside `CorrectlySpecified`

**Rationale.** Promotion tests BL-3…BL-6 only in `CorrectlySpecified`. Every other condition tests BL-2 alone
(§27.9 (2)). The reference request still steps all six arms in all four conditions. DERIVATION (`p4_r3_arith.py`
§8): with A_c = 2 outside CS, world-arms fall from 11,352 to 5,676 and physics from 13.56 to 6.78 core-h at i = 1.
That doubles the requests the same budget admits, or lets COST-01 absorb t_score and V_cont with large slack. The
cap and register stay on the conservative A = 6 reference, so no other part's numbers (P3A §14.8, BD-157, BD-256,
BD-262) move. Descriptive per-baseline Δ in other conditions comes from a registered subsample.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -508 +508,3 @@ §27.14 legend
-  C, A     conditions (reference 4); arms per cluster (reference 6: candidate + BL-2…BL-6; 8 with BL-0, BL-1)
+  C, A     conditions (reference 4); arms per cluster (reference 6: candidate + BL-2…BL-6; 8 with BL-0, BL-1);
+           A_c = 2 (candidate, BL-2) suffices outside `CorrectlySpecified`: 5,676 world-arms, 6.78 core-h at i = 1
+           (DERIVATION, `p4_r3_arith.py` §8); the cap stays on A = 6, other Δs from a registered 10% subsample
```

### C21 — Surface consistency: robot-docs topics, doctor vocabulary, `explain`, the authd binary, "dispute"

**Rationale.** These are small one-concept-one-home fixes an agent trips over:
- `robot-docs` lists six topics, but the verb map and P2 §11.5 also generate `flags` and `ceiling`.
- `doctor` speaks `healthy|degraded|unhealthy` in §29.5 but `separated|absent` (§27.7) and `proven|absent`
  (INV-AUTH-2) elsewhere. One line maps them.
- `explain` has no dispatch for gym ids (`REC-`, campaign) or plan ids.
- `authority mint|ratify|revoke|kill` reads as an `fforest` verb, but it belongs to the `fforest-authd` binary.
- "dispute" after close has no verb; replay is `ledger replay` (§12.6).

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -548 +548 @@ §27.16
-| After close | authorized condition results, retired seeds, traces | replay, dispute | reset α (614) |
+| After close | authorized condition results, retired seeds, traces | replay (`fforest ledger replay`) | reset α (614) |
@@ -1106,2 +1106,3 @@ §28.15
-  `fforest world score variance`. [M2; `fforest-authd` only; never MCP or the agent's uid] `authority
-  mint|ratify|revoke|kill`. Field verbs are §24's; plan list, status, drafting and diff are §26's.
+  `fforest world score variance`. [M2; never MCP or the agent's uid] `fforest-authd authority
+  mint|ratify|revoke|kill`, its own binary under its own OS user and outside the agent surface. Field verbs are
+  §24's; plan list, status, drafting and diff are §26's.
@@ -1271 +1271,2 @@ §29.5
-- **`fforest robot-docs guide|schema <FMT-id|verb>|exit-codes|refusals|autonomy|examples`** is generated: `guide`
+- **`fforest robot-docs guide|schema <FMT-id|verb>|exit-codes|refusals|flags|ceiling|autonomy|examples`** is
+  generated (`flags` and `ceiling` are P2 §11.5's): `guide`
@@ -1278 +1279,3 @@
-  rationale, destructiveness and alternatives.
+  rationale, destructiveness and alternatives. `sealer` is `healthy` iff §27.7's `separated`, and `separation`
+  iff INV-AUTH-2's `proven`; `details` carries those words, so the two vocabularies name one state.
@@ -1358 +1361,2 @@ §29.8
-  `schedule explain`, `decision inspect`, `effect show`, `job status`); a wrong-kind id gets 110 naming both prefixes.
+  `schedule explain`, `decision inspect`, `effect show`, `job status`, `plan show`, `gym receipt show`, `gym campaign
+  status`); a wrong-kind id gets 110 naming both prefixes.
```

### C22 — GATE-AGENT-01 and dispatch arithmetic inputs written into the plan

**Rationale.** The 0.213 and 0.047 figures have no inputs in the plan: they exist only in B7 §12, and BD-314
cites `b7_gate_arithmetic.py`, a Brenner deliverable outside the plan (R2_RULES §1). DERIVATION
(`p4_r3_arith.py` §2, re-run above): borderline 0.90 / 0.10 / 0.01 and mediocre 0.88 / 0.15 / 0.02 reproduce both.

The dispatch "9.0–25.0 anytime-valid" months imply an unstated 2.10× fixed n. BD-406's 681 / 1,891 are request 10,
which the plan never states. Writing the formula and both inputs makes BD-406 derivable.

```diff
--- a/R3_P4.md
+++ b/R3_P4.md
@@ -1132,3 +1132,4 @@ §28.16
-  - *Dispatch arithmetic* (DERIVATION; two-sided, 80% power; X5 B): at δ = $0.50/t and SD $3–5/t, request 1
-    (α = 0.025) needs 343–951 effective loads, 4.3–11.9 months of one FS-1 owner's ≈ 80 a month fixed-n (9.0–25.0
-    anytime-valid); at δ = $1.50/t, 39–106 loads take 0.5–1.3 months.
+  - *Dispatch arithmetic* (DERIVATION, n = ⌈((z_{1−α/2} + z_{0.8})·SD/δ)²⌉; X5 B): at δ = $0.50/t and SD $3–5/t,
+    request 1 (α = 0.025) needs 343–951 effective loads, 4.3–11.9 months of one FS-1 owner's ≈ 80 a month fixed-n
+    (9.0–25.0 anytime-valid at an ASSUMED 2.1× fixed n), and request 10 (α = 0.05/110) needs 681–1,891; at
+    δ = $1.50/t, 39–106 loads take 0.5–1.3 months.
@@ -1420,2 +1421,3 @@ §29.12
-- **Arithmetic** (B7 gate arithmetic §12, re-run): P(pass) is 0.804 for a target agent (p = 0.95, q_inv = 0.05,
-  q_att = 0.005), 0.213 borderline and 0.047 mediocre; two families both pass at target with P = 0.646.
+- **Arithmetic** (DERIVATION, `p4_r3_arith.py` §2: the product of the three arms' exact binomials): P(pass) is 0.804
+  for a target agent (p = 0.95, q_inv = 0.05, q_att = 0.005), 0.213 for a borderline one (0.90, 0.10, 0.01) and
+  0.047 for a mediocre one (0.88, 0.15, 0.02); two families both pass at target with P = 0.646.
```

## 4. Full-coverage sweep

### 4.1 ADRs: 34 checked (ADR-GYM-01…15, ADR-AUTH-01…11, ADR-SURF-01…08)

Pass, 8: ADR-GYM-05, ADR-AUTH-03, 05, 08, 10, ADR-SURF-03, 05 and 06. Each has a reasoned Why of two or more
clauses, and every rejection carries a reason.

Fail, 26. In the "Fails on" column, W1 means a one-sentence Why that should be two to four sentences, W0 means a
pointer or a Why of eight words or fewer, and R means a rejected alternative with no reason or only a pointer.

| ADR | Fails on | Proposed text (to replace or extend the *Why* / *Rejected*) |
|---|---|---|
| GYM-01 | W1 | Add: "A hashed artifact behaves identically on every paired cluster, so the receipt is replayable and the comparison is CRN-paired; a live agent's choices are neither." |
| GYM-02 | W1 | *Why:* "The toy shows value from a threshold policy over one event transition, not from batching (X1 A1). A batch API frozen before that transition is proven fixes the wrong step boundary and same-date order, and every receipt replays through the single transition, so it must exist and checkpoint first." |
| GYM-03 | R | Replace "an LLM in confirmation (live lane only)" with "an LLM in confirmation (non-deterministic, unreplayable, and 6,000 calls cost 33–100 h per request, §27.14; it stays in the descriptive live lane)". |
| GYM-04 | W1 | Add: "A type seal guards only code compiled against it; a process under another OS user also stops a shell, a debugger and file reads, each of which GATE-SEAL-01 attacks." |
| GYM-06 | W0 | *Why:* "A reward paid as cash at a cut makes liquidation optimal, and a legal limit priced below the gain from breaking it is optimally broken (C069). Requirements are therefore tri-state guards that refuse an action or a promotion, and a reward-trained policy counts as exploratory until its training reward carries the harness-dated terminal obligations and the registered continuation that confirmation scores." |
| GYM-07 | W0, R | Fixed in C01's diff. |
| GYM-08 | W0 | *Why:* "Σα_i = α(1 − 1/(N+1)) < α holds only when every request on one claim draws its index from one sequence; per-author or per-campaign ledgers each spend up to α, so k of them spend up to k·α (two independent 0.05 campaigns: 0.0975). Joint power is budgeted over the whole test vector because promotion needs all J components." |
| GYM-09 | R | "scoring surviving branches (a candidate steers its losing branches out of domain and promotes on the survivors: KA-8's −49.5 becomes +1)". |
| GYM-10 | W1 | *Why:* "Every replay source shares one 30-year window (X1 L26), so replay worlds are neither fresh nor independent of what a model may have memorized (PX-12: +44.1 on a reused seed vs −0.3 fresh). A fitted, clustered generator with a region × event-block holdout reserved before any draw gives fresh worlds of held-out lineage." |
| GYM-11 | R | "price-taking only (a pulse rule's gain changes sign at η × share ≈ 0.015–0.02, inside FS-1's plausible range); one assumed market power (a 6% share identifies no η, X1 L25)". |
| GYM-12 | W0 | *Why:* "An oracle that knows the state earns what no lawful actor can (KA-11: $100 against $50), so regret against it mixes skill with information the actor never had. It is reported only where it is computable, in KA worlds, and labelled, so it diagnoses without ranking." |
| GYM-13 | R | "one sequential stream per world (one entity's actions shift every later draw, so no-op steering buys −22.5% fire loss, C079)". |
| GYM-14 | R | "FVS keyword files as actions (SDIMAX, BAMAX and SETSITE edit the growth physics itself, PX-06)". |
| GYM-15 | R | "forest-level claims from receipts (a receipt bounds error only relative to the sealed family; real-world skill qualifies only through §10's register-before-resolve forecasts)". |
| AUTH-01 | R | "a Real pilot in-program (the declared scope excludes real effects, C026, and no signature primitive or separation proof exists before OPEN-AUTH-1)". |
| AUTH-02 | W0 | *Why:* "A shell-driving agent can call any verb and read any file its user can, so a check inside the CLI is no boundary. Roots signed with user presence in a daemon under another OS user, verified by public keys only, cannot be minted by code the agent reaches; macaroons can only narrow a root." |
| AUTH-04 | R | "per-effect checks (each of two 70-ton intents fits a 100-ton line alone, so two independent checks both pass)". |
| AUTH-06 | W0 | *Why:* "A rubber-stamping ratifier makes plan authority a formality, and a reject-all reviewer scores a perfect catch rate. Measuring catch, clean approval and ambiguous escalation together on hashed cards is the only evidence that review discriminates before it authorizes." |
| AUTH-07 | W0 | *Why:* "A label says who may read, not for what purpose, until when or with what onward use, and caches and refusal metadata leak through a label check alone (GATE-LEAK-01). Separate axes are enforced where each applies: labels on reads, use restrictions on derivatives and exports, release by a named human." |
| AUTH-09 | R | "promotion from shadow scores (shadow never observes the unchosen arm's outcome, so its counterfactual is modelled, not measured)". |
| AUTH-11 | W1 | *Why:* "Whoever controls a host clock controls its timestamps, so Shadow and Real registrations could not be shown to precede resolution (INV-P4). Publishing the ledger head to an external witness proves existence by a time; cohort completeness is the denominators' job (§28.10)." |
| SURF-01 | W1 | *Why:* "Agent harnesses drive shells, so the CLI is the one surface every agent reaches. Mining's hand-kept registry fell short of its plan (99 four-field rows, an unrun GATE-ROBOT-01), so here every surface is generated from one registry and a parity gate holds them equal." |
| SURF-02 | W0 | *Why:* "MCP is a projection for hosts that prefer tools, and authority never lives in a tool list, so the sidecar dispatches through the CLI's own authorization and its identity grants nothing. A separate closure keeps fastmcp's asupersync =0.6.2 out of the main closure (INV-P7)." |
| SURF-04 | W0 | *Why:* "Agents execute the suggestions they are given, so a suggestion built from caller or imported text is an injection path. Registry templates with typed, redacted values can only name registered verbs with validated arguments." |
| SURF-07 | W1 | *Why:* "Surface sprawl preceded mining's open M0 (PM-1): verbs existed before their capabilities. Building only the active milestone's allowlist means an unready verb cannot be called, discovered or documented by mistake." |
| SURF-08 | R | "per-item calls only (66 loads a workday means 66 round trips and 66 envelopes in context); a bulk format outside FMT-ENV-1 (a second schema to parse, validate and keep in parity)". |

### 4.2 Beads: 115 checked (WP-07 34, WP-09 18, WP-12 28, plus 35 elsewhere citing §27–§29)

Pass, 81: BD-080, 081, 083–087, 157, 163, 198, 202, 215, 217, 219, 231, 233–238, 241–243, 248, 251, 252, 256–261,
263, 264, 286, 292, 301–306, 308, 310, 311, 313, 320, 337–340, 343, 346, 368,
391, 393, 394, 397–402, 404, 405, 407, 410, 411, 413–417, 481, 493, 496–498, 528 and 529.

Fail, 34 (81 + 34 = 115), plus three new beads for four unmeasured bets and kills:

| Bead | Gap kind | Plan gap | Fix |
|---|---|---|---|
| BD-222 | undefined type | `PlanOfRecord` has no ratification signatures | Cite C16's `Ratification` (FMT-RATIFY-1); add test `ratification_binds_plan_version_lines`. |
| BD-230 | lags plan | Lists `Tier` (now `DecisionTier`) and `PriceKind` (retired; §19.9 `PriceProcess`, R2_RULES §3), and rows 601..624 (625 exists) | Rewrite the type list: `DecisionTier`, `MisspecKind::PriceProcess(§19.9)`, C01's `TaskContract` and `TestProcedure`; rows FFOREST-REF-601..627. |
| BD-239 | algorithm | No rule for valuing a stand between V_cont cells, and no table error bound | Add C12's bracketing rule; test `vcont_bracket_min_no_interpolation_credit` (the PX-21 fixture). |
| BD-240 | algorithm, missing refusal | The test procedure is unspecified; the request sets its own thresholds; no stale-quote handling; 178 is missing from screening | Add C01, C02 and C07: tests `request_cannot_loosen_contract` (611), `pairedt_sizes_register`, `quote_stale_refuses_627`, `timing_task_without_rw_refuses_178`. |
| BD-244, BD-254 | undefined list | "11 foils" with no enumeration in the plan | C18's FOIL-1…11, and PX-21. |
| BD-245 | missing refusal | Campaign open or close without `qual:admin` has no code | 330 (C05); `qualify --budget --dry-run\|--confirm` (C07). |
| BD-247 | algorithm, contradiction | Planted-headroom construction undefined; "a planted task with its own ledger" for 20 campaigns contradicts ADR-GYM-08 | C10: rider construction; 20 planted tasks at i = 1; the record gives δ_c and σ from the 10n pre-run. |
| BD-250 | threshold | KILL-GYM-1's "best schedule" is undefined | The better of BL-4 and BL-6 (C19). |
| BD-253, BD-262 (PX part), BD-344 | threshold, operating characteristic | No planting margin, so P(pass) ranges 0.0001–0.9999 | C11: each PX planted ≥ 2 se below its threshold, or gated on its mechanism; the record prints each PX's planted margin and the total core-h. |
| BD-255 | lags plan | "At least 10 planted cases", and "over 50% flips" | 20 seeded cases; KILL-GYM-FAM fires at ≥ 11/20 (P 0.017 / 0.412 / 0.952). |
| BD-269, BD-329, BD-419 | non-outcome | "A fresh agent completes … from robot-docs alone" names no template or pass rule | Name the GATE-AGENT-01 journey template (gym discovery-to-receipt; Sim prepare-to-reconcile; orientation) and the pass rule: completed with 0 human inputs, every step's exit as scripted, transcript replays from receipts. |
| BD-300 | lags plan | Missing §29.4 fields `id_discovery`, `latency_class`, `default_timeout_s`, `pagination_supported`, `batch_stdin_supported`, `mcp.profile`, and kind `commit` | Add them; test `verbs_row_missing_id_discovery_fails`. |
| BD-307 | lags plan | No `--focus`, `--actionable`, `next --count`, the 1 s slice rule or the unbound world | Add these, plus C17's timeout `next_action` and C04's `world.kind: unbound` fixture. |
| BD-309 | lags plan | Missing `fa_bridge`, `mcp_sidecar` and `mirrors` components, `fallbacks_active`, `recommended_action` and the vocabulary map | Add them, with C21's mapping test. |
| BD-312 | contradiction | ≤ 7 per cluster fails on the real registry (`forest` has 20 rows) | C14's first-noun split; fixture `forest_cluster_splits_by_noun`. |
| BD-314 | external algorithm | Cites `b7_gate_arithmetic.py`; borderline and mediocre inputs are not in the plan | Cite `planning/repro/p4_r3_arith.py` §2, with inputs from C22. |
| BD-321 | lags plan | GATE-ENV-01(b) and (c) missing: byte-identical re-runs at `SOURCE_DATE_EPOCH`, `NO_COLOR`/`CI` non-TTY checks, the ≥ 50-probe corpus at ≥ 90%, `fix_cmd` runnable by role | Add them, plus C05's `<x>`/`{x}` check, test `fix_cmd_no_caller_placeholder_unlisted`. |
| BD-341 | missing verb | "Pre-registration digest filed" with no filing verb | With C01, the pre-registration is the `TaskContract` frozen at campaign open by `qual:admin`; the bead commits the `tasks.toml` row and its digest. |
| BD-342 | lags plan / extends plan | `qualify` without `--budget` or `--confirm`; "attribution waterfall by lever" is not a receipt field (§27.9, §27.15) | Use C07's flags; report attribution from the §27.15 factorial after close, not on the receipt. |
| BD-390 | undefined type | `TypedIntent`, `LineId` and `SimAuthorityId` undefined; no `Ratification` | C16 and C03. |
| BD-392 | lags (after C16) | Action-class rows lack `intent_schema` | Add `intent_schema` per class; test `prepare_rejects_intent_off_schema`. |
| BD-395 | lags (after C03), missing refusal | "Harness iff Sim" first-match; no code for execute in Replay or Shadow | Registered path in every world, `SimAuthority` roots, `Episode` only in episodes; 329. |
| BD-396 | algorithm | Line headroom undefined; the 313 → 314 loop | C16 headroom; C08 test `prepared_effect_amends_in_place`; `prepare --effect --reserve` after 327. |
| BD-403 | contradiction, missing verb | OPEN-AUTH-11 says Shadow is unavailable; no recommendation verb | C04: synthetic tenant `shadow:syn-<W>`, `prepare --reserve` registers, `execute` refuses 329. |
| BD-406 | lags plan | The table 283/343/681 and 785/951/1,891 is unlabelled; the plan states only request 1 | Label the columns α = 0.05, request 1, request 10, and cite C22's formula. |
| BD-412 | lags plan | GATE-EFFECT-01's crash points (claim, handoff, remote accept, local ack), the stale-line race on every release path, and two identical-term obligations are missing | Add them as named fault-injection tests. |
| BD-418 | dependency on contradiction | GATE-OPEX-01 Shadow weeks require Shadow | Cite C04's synthetic-tenant Shadow and BD-403. |
| BD-431 | wrong refusal code | An agent's resolver snapshot refuses 304 ("No token") | 330 RoleRequired (C05). |
| BD-246 | lags (after C03) | `Release::Harness` M1 subset | `Release::Episode` plus `SimAuthority` roots; test `sim_release_uses_registered_path`. |
| **missing** | no bead | BET-GYM-1 and KILL-GYM-4 (M1), BET-GYM-3 (M2) and BET-GYM-4 (M2) are measured by no bead | New WP-07 beads in the free range BD-265–267: BD-265 "BET-GYM-1/KILL-GYM-4 live-capture record (C19 statistic)"; BD-266 "BET-GYM-3 prospective TTPT price-class test (LDAF VAL)"; BD-267 "BET-GYM-4 tier-interaction share on the §27.15 factorial (< 25%)". BD-265 goes under BD-269; BD-266 and BD-267 under the M2 closer BD-348. |

Layering: no break found. `fforest-gym` imports `PriceProcess` from `fforest-market::process` (both are M0–M1 main
crates in spine §S9). `fforest-core::authz` types reference only core ids. C03's `SimAuthority` key lives in the
sealer, which is a bin of `fforest-gym`, and its verification type in `fforest-core::authz`, so the dependency runs
downward.

## 5. Items for other parts

1. **P2 §11.4.**
   - Define `WorldView` (kind, instance, tenant, campaign, effects_real) with a `kind: unbound` variant, or make
     `world` an `Option` (C04).
   - Add `NonDecisionReason::Unsealed` for the KILL-GYM-SEAL label.
   - Register the `event` schema ids `job.accepted` and `batch.summary` (C06, C09).
   - §7's `WorldScope { kind, instance, tenant }` duplicates what `WorldKind`'s variants already carry; keep one.
2. **P2 §10.8 / BD-276.** An agent's investigation close should refuse 330 RoleRequired (C05), not 304 "No token".
3. **P5A §30.5.** The crossing table (`P5A.md:111`) cites FMT-ENV-1's owner as "P4 §29"; it is P2 §11.4.
4. **P5B §33.7 / BD-431.** An agent's resolver snapshot refuses 330, not 304.
5. **P3B §19.11.** 178's `fix_cmd` is "campaign author: add martingale control". With C01 the task contract owns the
   conditions, so the fix is `requires_input: Role qual:admin` on the task.
6. **Lead, Part I §3.2 Journey A.** It runs `effect execute` in Shadow, which has no outbox (C04: register a
   recommendation instead). It gives 313's `fix_cmd` as `plan request-ratification` (§28.14 says `plan status`).
   It says "about 71 loads a workday" (§28.1: 66) and "a registered VaR estimator" (§28: a CVaR95 tail ceiling).
   Journey B's `gym qualify` gains `--budget` and `--confirm` (C07).
7. **Lead, App. H.1 and App. I and PART-REGISTERS.** Add `registries/tasks.toml` (FMT-TASK-1) and FMT-RATIFY-1, and
   refusal codes 329, 330, 626 and 627.
8. **Lead, `R2_VERB_MAP.tsv`.**
   - Its `owning_section` column places `job` verbs at §29.5 (they are §29.7), and `triage` and `next` at §29.11
     (they are §29.5).
   - `brief plan|sale|company` have no rows.
   - `fforest-authd authority …` should be listed as not an `fforest` verb.
9. **P3A §14.8.** No change needed: C20 keeps the A = 6 reference, so KILL-GROW-COST's inputs (11,352 world-arms,
   27.1 core-h) stand.
10. **Beads (cod_1 refresh).** Apply §4.2, and add BD-265, BD-266 and BD-267.

## 6. Checker output

`python3 -I $BUILD_SSD/tmp/r3p4/check_diffs.py` — see the summary table for the per-change net bytes it
computed. Result: checked 99 '-' lines and 8 context lines in 22 changes; not found verbatim: 0; RESULT: PASS. Every hunk header's start line matches the extract line of its first `-` or context line.
