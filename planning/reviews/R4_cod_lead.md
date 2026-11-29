# Review round 4 — lead chunk

Reviewed `planning/reviews/R4_inputs/R4_lead.md` against its assembled R4 snapshot, with R3 history and probe inputs. The patches below are proposals against the immutable extract. Generated rows need the matching source-register edit on integration. Budgets count UTF-8 change bytes in the proposed text, excluding diff metadata and review prose.

## Ranked changes

| Rank | Part | Change | Net bytes |
|---:|---|---|---:|
| 1 | I | Power the test actually used by GATE-VALUE-01 | -479 |
| 2 | I | Use an arithmetic-cost estimand with an explicit model and window | -332 |
| 3 | I | Make the four journeys executable once owner-side signatures are pinned | -1,338 |
| 4 | VII | Separate calendar-controlled exit work from evidence that may not arrive | -1,011 |
| 5 | VI | Tie each kill to the decision it can actually make | -426 |
| 6 | VII | Specify closure and cap use of qualified results | -1,506 |
| 7 | Apps | Align Appendix D formulas with their owners | -1,155 |
| 8 | 0 | Make registry coverage implementable and assign its refusal | -1,436 |
| 9 | VI | Make gate records comparable and closure fail closed | -1,709 |
| 10 | I | Pin the WA/BC table golden and its intake failures | +155 |
| 11 | I | Remove repeated thesis claims and correct the interpretation of the headroom prior | -3,018 |
| 12 | VI | Resolve duplicate OPENs and benchmark ownership | -93 |
| 13 | VII | Keep work-package counts tied to the published graph | -497 |
| 14 | Apps | Repair the generated indexes, type reference and glossary | -2,090 |
| 15 | VI | Constrain verification fixtures to the property they exercise | -57 |
| 16 | I | State the thesis decision owners and defaults at the owning section | +134 |
| 17 | VII | Use the actual scope ADR for wave unlocks | -86 |
| 18 | 0 | Give own-evidence closes a parseable syntax | -93 |
| 19 | VI | Use one transcript root | -11 |
| 20 | I | Give the wedge observational gate a calendar-safe input cutoff | -111 |
| 21 | VI | Keep submission-ledger spending distinct from gate reruns | -20 |

**Net by part** 0 -1,529 B, I -4,989 B, VI -2,316 B, VII -3,100 B, Apps -3,245 B. Lead total -15,179 B. Every part is nonpositive.

## Detailed changes

### 1. Power the test actually used by GATE-VALUE-01

DERIVATION from `r4_math.py`. ADR-GYM-07 uses five BL-2…BL-6 superiority contrasts in CorrectlySpecified plus three BL-2 stress contrasts. The headroom task deliberately tests zero on all eight rather than importing the default stress non-inferiority margin. The annuity is 15.372451, SNR 0.394840, and the normal calculation gives raw n = 98.562818, hence 99 per condition. At n = 99 the normal SE is 0.534540 USD/ac/yr, marginal power 0.975503 and joint lower bound 0.804026. Normal futility lower bounds at 0, 0.7 and 1.4 are 0.883809, 0.454106 and 0.077103. The independence illustrations reproduce but impose an implausible assumption on five shared-world contrasts.

§27.20 actually admits PairedT with estimated variance. Integrating the normal conditional on the independent chi-square sample variance gives a joint lower bound of 0.785507 at 99; 100 is still short at 0.795228. At 101 and futility-first precedence the joint lower bound is 0.804350, including the small overlap of both boundaries at unusually low sample variance. At 0.7 the marginal pass bound is 0.257862. The kill probabilities retain the union bound across upper limits and the single-contrast lower bound. The report must print the actual design-point SD and frozen n, rather than treating the toy n as an unconditional fixture on FS-1. Restrict the extension to fresh data on the same ledger, and carry the no-claim disposition into the exit rule.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -219,25 +219,23 @@
 | BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream within 24 months | The auction lane's n_eff misses its registered process's n_req by M4 (§10.9, C062: KILL-FCST-1 is the likelier outcome) → KILL-FCST-1: descriptive honesty loop only | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3, or the month §10.9 computes) |
 | BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | TX planted loblolly < 20 counties or < 200 valid pairs (OPEN-DATA-1), or TTPT > 50% suppressed in 2 consecutive issues → KILL-DATA-01: East-Texas-only, or pooled Gulf South FIA if TX FIA fails (§33.10) | GATE-WEDGE-01, M0 |
-| BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats each of ADR-GYM-07's eight strong-slate contrasts with one-sided lower bound > 0 | Futility, some condition's upper bound below $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-8); neither bound decisive → INDETERMINATE and one registered extension | GATE-VALUE-01, M2 |
+| BET-6 Value is measurable | In FS-1 analog worlds including a random-walk control, logging/haul and rotation beat eight strong-slate contrasts | §2 futility → KILL-VALUE-1; Indeterminate permits one extension | GATE-VALUE-01, M2 |
 | BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
 | BET-8 Autonomy cuts operating cost | In the FS-1 Shadow world, cost per acre-year (compute, tokens, owner and ratifier minutes) is at most half the OPEN-THESIS-2 benchmark for the same functions, with 0 authority breaches | GATE-OPEX-01's 95% lower bound on the mean ratio > 1 → KILL-OPEX-1: no operating-cost claim | GATE-OPEX-01, M3 |
 
-**GATE-VALUE-01 arithmetic (DERIVATION, `planning/repro/r3_lead_checks.py`).** It scores logging and haul
-($0/2.1/9.2 per ac/yr, C040) and rotation, near zero against a Faustmann-optimal slate (C042); overhead is BET-8's.
-A stumpage seller captures logging and haul value only through competition, sale format or delivered sales (C044),
-so FS-1 declares its delivered share θ (default 0 [A]: FS-1 sells stumpage, C033; Rayonier's large delivered share is
-inferred, not verified, C044). Under a Layer-2 oligopsony at θ = 0 most of the saving reaches the buyer, so futility
-there is a finding about stumpage selling, not a defect; a delivered programme is the owner's call (OPEN-THESIS-1).
-The gate decides at θ, reports θ = 0.3 and 0.6 as sensitivity, and first passes two θ = 0 known answers: owner
-headroom equals the buyer's saving under `PriceTaker` (stumpage = delivered price less cut-and-haul) and is 0 with
-one bidder at the reserve. Task `fs1-value-robust` has its own ledger at i = 1 (α_1 = 0.025, one-sided); headroom is
-PV over 30 years at 5% real (annuity 15.372); the paired SD is 81.76 $/ac [A: P4's toy SD, re-measured on FS-1
-worlds before the freeze]. The test vector is ADR-GYM-07's J = 8 contrasts (BL-2…BL-6 in `CorrectlySpecified`, BL-2
-in each other condition), each needing its lower bound > 0. P4's union-bound form (§27.20; no independence assumed)
-needs 99 pairs per condition (SNR 0.395 at $2.1/ac/yr; se 0.535 $/ac/yr). PASS has P ≥ 0.80 at $2.1 on every
-contrast (0.976 each), ≤ 0.025 at zero and ≤ 0.26 at $0.7. Futility fires when some contrast's upper bound at α_1/8
-is below $2.1: P ≤ 0.025 at $2.1 everywhere, and at zero, $0.7 and $1.4 everywhere at least 0.88, 0.45 and 0.08
-(1.00, 0.99 and 0.47 if the contrasts were independent).
-INDETERMINATE makes no headroom claim and gets one registered extension at i = 2, sized from the re-measured SD.
+**GATE-VALUE-01 (DERIVATION, `r4_math.py`).** Logging/haul and rotation only ($0/2.1/9.2 per ac/yr for haul,
+C040; rotation near zero versus Faustmann, C042). At frozen delivered share θ (default 0 [A], C033), use PV over
+30 years at 5% real (annuity 15.37245); report θ = 0.3 and 0.6 as sensitivities without gate decisions. At θ = 0
+the PriceTaker KA passes through the delivered-price saving, and one bidder at reserve passes through zero
+(C044). An oligopsony can keep the saving; changing θ is OPEN-THESIS-1, before freezing the task.
+Freeze `fs1-value-robust` on its own ledger. J = 8 as in §27.20, with a zero null on every contrast. At i = 1
+(α₁ = .025), normal planning gives 99 pairs per condition at paired SD 81.76 $/ac [A] and $2.1/ac/yr. Register
+PairedT on independent clusters per condition. Re-estimate SD in discovery, then freeze the smallest n whose
+noncentral-t planning law gives ≥ .975 probability of lower bound > 0 and upper bound ≥ $2.1 per contrast
+at the design alternative, floor 80. The toy SD needs 101 pairs (design SE .529 $/ac/yr). Dependence across
+contrasts is permitted: union-bound joint power ≥ .804 at $2.1 everywhere; P(pass) ≤ .025 if any mean is zero
+or lower, and ≤ .258 if any is $0.7. Use t bounds with n−1 df at αᵢ for the lower and αᵢ/J for the upper.
+Any upper bound < $2.1 fires futility first (P ≤ .025 at $2.1 everywhere; lower bounds .877/.445/.075 at
+0/.7/1.4 everywhere). Otherwise all eight lower bounds > 0 pass. Indeterminate permits one pre-registered i = 2
+extension with fresh worlds, sized before it runs; inconclusive or unpowered at M2 keeps the value claim closed.
 
 **GATE-OPEX-01 arithmetic (DERIVATION, `planning/repro/r3_lead_checks.py`).** The weekly ratio r_w is that week's cost
````

### 2. Use an arithmetic-cost estimand with an explicit model and window

DERIVATION from `r4_math.py`. For i.i.d. logged ratios Y, log E[r] = μ + σ²/2. The plug-in estimator uses independent mean and variance terms with Var(Ȳ + S²/2) = σ²/n + σ⁴/[2(n−1)]. Integrating over the sample variance gives P(pass) 0.973079 / 0.061239 at arithmetic means 0.35 / 0.5, and P(kill) 0.038379 / 0.886167 at 1.0 / 1.3. The previous 90% geometric-bound test passes with probability 0.217310 at 0.5. The seeded gamma check is 5,678/120,000 = 0.047317 at CV .3. The Cox bound is approximate, even under lognormal sampling, and the nominal 95% label cannot promise 5% size. A data-dependent switch at lag-1 r = 0.25 neither validates independence nor preserves that operating curve. Means of four lognormals are not generally lognormal, and six consecutive four-week blocks need 24 weeks, almost the full M2→M3 interval. Freeze the primary design and keep unsupported cases descriptive. Add a separate cost scope: synthetic Shadow measures the benchmarked workload under a synthetic feed, including actual metered operator labor, and says nothing about live staffing or performance parity.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -221,5 +221,5 @@
 | BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats each of ADR-GYM-07's eight strong-slate contrasts with one-sided lower bound > 0 | Futility, some condition's upper bound below $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-8); neither bound decisive → INDETERMINATE and one registered extension | GATE-VALUE-01, M2 |
 | BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
-| BET-8 Autonomy cuts operating cost | In the FS-1 Shadow world, cost per acre-year (compute, tokens, owner and ratifier minutes) is at most half the OPEN-THESIS-2 benchmark for the same functions, with 0 authority breaches | GATE-OPEX-01's 95% lower bound on the mean ratio > 1 → KILL-OPEX-1: no operating-cost claim | GATE-OPEX-01, M3 |
+| BET-8 Operating cost | Matched-function FS-1 Shadow cost per acre-year is at most half the OPEN-THESIS-2 benchmark with zero breaches | GATE-OPEX-01 LB > 1 → KILL-OPEX-1 | GATE-OPEX-01, M3 |
 
 **GATE-VALUE-01 arithmetic (DERIVATION, `planning/repro/r3_lead_checks.py`).** It scores logging and haul
@@ -241,18 +241,17 @@
 INDETERMINATE makes no headroom claim and gets one registered extension at i = 2, sized from the re-measured SD.
 
-**GATE-OPEX-01 arithmetic (DERIVATION, `planning/repro/r3_lead_checks.py`).** The weekly ratio r_w is that week's cost
-per acre-year (compute and tokens at invoiced prices; owner and ratifier minutes from the authority log at a
-registered rate, §28) over the OPEN-THESIS-2 benchmark, for ≥ 12 weeks from M2. Each recurring task runs at least once
-in the window, and a quarterly or annual task (a quarterly close; a plan amendment, a confirmation campaign) is
-charged at 1/13 or 1/52 of its cost per week, so the cost covers the functions the 10-K benchmark covers. The owner
-pays the arithmetic mean of r_w. A bound on the mean log ratio bounds the geometric mean instead, which is lower for
-skewed weeks: at log-SD 0.3 it passes 22% of the time at a true mean ratio of 0.5. The gate therefore bounds the
-arithmetic mean by Cox's lognormal-mean interval at one-sided 95%, `exp(ȳ + s²/2 ± t_{0.95,n−1}·√(s²/n + s⁴/(2(n −
-1))))`, with ȳ and s the mean and SD of log r_w (every week has compute cost, so r_w > 0). PASS needs the upper bound
-≤ 0.5 [A; the owner may reset it under OPEN-THESIS-1], 0 breaches and GATE-REVIEW-01 passed. By seeded simulation over
-12 lognormal weeks at log-SD 0.3 [A], P(pass) is 0.97 at a true mean ratio of 0.35 and 0.06 at 0.5 (0.05 under gamma
-weeks). A lower bound > 1 fires KILL-OPEX-1: P 0.04 at 1.0, 0.88 at 1.3. Weeks count as independent; if the lag-1
-autocorrelation of log r_w exceeds 0.25, the bound uses 4-week block means of r_w instead and the gate waits for ≥ 6
-blocks.
+**GATE-OPEX-01 (DERIVATION, `r4_math.py`).** Freeze 12 eligible FS-1 Shadow weeks from M2 and the positive
+OPEN-THESIS-2 benchmark. Match acreage, tasks, price basis and accounting boundary. Annualize recurring
+weekly spend per acre (invoiced compute/tokens, logged owner and ratifier minutes at frozen rates); spread each
+measured quarterly or annual task once at 1/13 or 1/52 per week before annualizing. Exercise each task; divide
+by same-scope annual benchmark per acre to get positive r_w. Pre-register why week draws are independent and
+the lognormal model is plausible. If the frozen model or required inputs fail, publish costs descriptively.
+For y = log r_w, Cox's approximate one-sided bounds on the arithmetic mean are
+`exp(ȳ+s²/2 ± t_{.95,n−1}√(s²/n+s⁴/[2(n−1)]))`, with sample SD s. For IID lognormal weeks, log-SD .3 [A],
+P(pass | other gates pass) = .973/.061 at mean .35/.5 (gamma, CV .3: .047 at .5). Pass needs UB ≤ .5
+(owner may freeze another threshold before running), zero breaches and GATE-REVIEW-01 Pass. LB > 1 fires
+KILL-OPEX-1 (P .038/.886 at 1/1.3); all other nonpasses make no claim. Repeated seeds, weeks with shared
+shocks or missing benchmark evidence cannot qualify by pooling or post-hoc reblocking. Label the feed and
+report the workload scope, model and bounds, including any no-claim disposition.
 
 ## 3. Readers, users and worked journeys
````

### 3. Make the four journeys executable once owner-side signatures are pinned

The table below traces the current input against §29.4’s row contract, owner verb tables and refusals. This is a static replay against plan text. No implementation or built registry exists. Angle-bracket tokens in the diff denote values returned by the named previous envelope or frozen fixture. Fix spellings, arguments, identities and world transitions while preserving the domain-cluster naming. P4, P3B and P5B own the remaining executable arguments and fixture definitions listed in the handoffs. In particular, the current input provides no detail flag for 610 and no authd ratification signature, so the repaired journey requires those owner contracts before verbatim execution.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -264,70 +264,58 @@
 | Operating agent (an AI running a timberland company) | Know what needs doing, act within authority, explain itself | `fforest triage`, `next`, `decision card build`, `effect prepare`, `plan draft`, `plan request-ratification` |
 | Policy researcher (human or agent) | Submit a policy, get an honest verdict, understand where value came from | `fforest gym discover run`, `gym qualify`, receipts, attribution |
-| Owner / ratifier (human) | Approve plans and signature acts with a small, sufficient reading load | `fforest plan packet`, `decision inspect --one-screen`, `authority ratify` (in `fforest-authd`), `world mandate show` |
+| Owner / ratifier (human) | Review and ratify a checked plan | Journey C |
 | Analyst (acquisition, valuation, audit) | Underwrite a property or company with typed uncertainty | `fforest value …`, `value capital …` (M4), claims with evidence class |
 | Data steward | Admit a new public or private source safely | `fforest data mirror|quarantine|verify|license-check`, quarantine reports |
 | Simulation developer | Add a growth family, market kernel or hazard model without breaking honesty | `CONTRACT.md`, testpit known answers, gate records |
 
-### 3.2 Journey A — an operating agent's working day on FS-1 (Shadow world)
-
-1. `fforest triage` returns the day's queue in one envelope: 9 load tickets to reconcile, a contractor delay on
-   tract T-114, a bid deadline on sale S-2027-04 in 3 days, a pine beetle report near three stands. Each item
-   carries `next_actions` with the exact command, why, and the authority it requires; `fforest next` gives the first.
-2. `fforest field import tickets.csv --dialect <dialect>` quarantines the tickets (an `ImportReport`) and
-   `fforest field reconcile --sale S-2027-01` matches them to the cruise (§24). Dispatch (about 66 loads a workday,
-   §28.5) has no card whose CVaR95 a mandate's tail ceiling can bound (§28.6), so it holds no standing mandate; each
-   load is an effect checked against its plan line (§28):
-   `fforest effect prepare --class <c> --intent <file> --plan-line <ref> --dry-run`, then the same with `--reserve`.
-   Every verb acts in the world bound at session start (`FFOREST_WORLD`, here a synthetic tenant `shadow:syn-<W-…>`,
-   available from M2); only Real must be named (§28.4). In Shadow nothing leaves: `--reserve` registers each load as
-   a recommendation that the humans act on (rung L1, §28.5), scored against what they did
-   (`fforest world score card`), and `effect execute` refuses 329 (no outbox). A load beyond its line refuses 313
-   (exit 7) with `fix_cmd` `fforest effect prepare --effect <d> --intent <file> --dry-run`, which amends the
-   prepared effect in place. In Real, `fforest effect execute --confirm <effect_digest>` releases effects, and an
-   `Unknown` send (exit 9) is never resent but closes by
-   `fforest effect reconcile --occurrence <id> --evidence <ref>`.
-3. For the bid, `fforest decision card build --tier quote --pricing fixed` compares contingent policies (sell now as
-   pay-as-cut, hold, delivered sale to mill B) at fixed prices under outlet shocks (quote-book pricing waits on a
-   GATE-WOOD-05 pass, D-12), and prints value, `var95` or an explicit Indeterminate with its estimator path, and
-   what would change the ranking.
-4. The beetle report enters quarantine as an assertion; `fforest claim absence <stand> --agent <pest>` reports
-   absence class A2 for neighbouring stands (surveyed, decaying) and A0 beyond the survey extent (unknown, not
-   absent).
-5. The agent drafts the salvage-plus-buffer-thin amendment (`fforest plan draft --from-policy <digest>`), checks it
-   (`fforest plan check --plan <digest>`) and files `fforest plan request-ratification <plan>`; the human reads the
-   plan packet (`fforest plan packet`) and a one-screen decision card, not the model.
-
-### 3.3 Journey B — a researcher confirms a thinning policy
-
-`fforest gym policy compile thin_v3.pol` freezes the artifact and `fforest gym policy check <artifact>` validates
-it. `fforest gym discover run --task fs1-thin --policy thin_v3.pol --seeds 64 --budget B` gives fast diagnostics in
-open worlds, never decision grade. `fforest gym qualify --commit <POL-…> --campaign C --dry-run` screens the frozen
-artifact and returns a `Quote`: n per condition, cost at H_max and α_i, bound to the ledger head, with no α spent; a
-request its budget cannot power refuses 613 (exit 3) before any α is spent.
-`fforest gym qualify --commit <POL-…> --campaign C --confirm <QUOTE-…>` commits that quote as an `async_job`
-(`fforest job status|result <id>`; a moved head refuses 627, exit 6): the harness draws sealed worlds across the
-family, pairs the policy with the baseline slate on common random numbers, spends α_i, and files a receipt
-(`fforest gym receipt show <REC-…>`). Before close the receipt carries only the disposition (promoted / not promoted
-/ inconclusive / ineligible); asking for condition detail refuses 610 (exit 6, `fix_cmd`
-`fforest gym campaign status C`). After `fforest gym campaign close C` (the `qual:admin` role, never the
-researcher's agent) it shows per-condition effects with intervals and an attribution waterfall by lever. Each effect
-is conditional on the declared treatment-response family (§1.4).
-
-### 3.4 Journey C — an owner ratifies the 10-year plan of record
-
-The agent's draft plan carries a `PlanCertificate` (feasibility, adjacency and green-up, even-flow tolerances),
-contingencies, and tolerances within which lines may be released without return. The owner reviews the decision
-card, the deviations from the last plan, and the six constant-false no-claim flags (§11.4; INV-P6). Signature acts
-(land sales, acquisitions, carbon registration) remain per-effect and dual-signed.
-
-### 3.5 Journey D — a data steward admits a state dataset
-
-`fforest data mirror --source ldaf.quarterly` (the mirror role) fetches into staging, records licence tier and
-confidentiality class and returns a `MirrorReceipt` (§33.7). `fforest data quarantine --file <p> --dialect <id>
---source ldaf.quarterly` parses it through a bounded dialect, stores CAS evidence and emits a row-conserving
-`QuarantineReport`; suppressed cells stay `Redacted` with their own basis. `fforest data license-check --corpus <id>`
-returns a pass receipt or a typed refusal, and `fforest data exchange promote <format-id> <digest>` (mirror role)
-moves the staged file into `exchange/` (§30.5). LDAF is admitted as validation, never calibration (ADR-DATA-02;
-fitting on it refuses FFOREST-REF-181).
+### 3.2 Journey A — FS-1 operations in synthetic Shadow (M2)
+
+1. Open `fforest world open --shadow <fixture-tenant>`, bind the returned FFOREST_WORLD, then run
+   `fforest triage` and `fforest next`. Follow the ticket, contractor, bid and pest entries.
+2. Run `fforest field import tickets.csv --dialect <dialect>`, then `fforest field reconcile --sale S-2027-01`.
+   Run `fforest effect prepare --class <dispatch> --intent <file> --plan-line '<plan>@<v>#<line>' --dry-run`,
+   then the same with `--reserve`. Shadow records a recommendation without a lease; execute refuses 329 (exit 7).
+   Follow `fforest effect status <effect>`, then `fforest world score card --baseline <BL-2-id>` after the feed resolves.
+3. Bind a separate `fforest world open --sim <task>` fault fixture. On a Prepared digest, oversize reserve
+   refuses 313; amend it with `fforest effect prepare --effect <effect> --intent <smaller-file> --dry-run`.
+   Re-reserve with `fforest effect prepare --effect <effect> --reserve`. With the planted lost acknowledgement,
+   `fforest effect execute --confirm <effect>` exits 9; a resend refuses 315. Use
+   `fforest effect reconcile --occurrence <occ> --evidence <ref>`; an insufficient evidence ref refuses 328.
+   Retry reconciliation with finality proof and read `fforest effect status <effect>`.
+4. Rebind Shadow. `fforest decision card build --tier quote --pricing fixed` compares sale, hold and delivered options; inspection
+   uses `fforest decision inspect <card> --one-screen`. After quarantining the beetle assertion, run
+   `fforest claim absence <inside-stand> --agent <pest>` (A2) and repeat for an outside stand (A0).
+5. `fforest plan draft --from-policy <policy>`, `fforest plan check --plan <draft>`, then
+   `fforest plan request-ratification <draft>` hands off to Journey C.
+
+### 3.3 Journey B — a researcher confirms thinning (M1)
+
+Compile `fforest gym policy compile thin_v3.pol`, check `fforest gym policy check <POL>`, then run
+`fforest gym discover run --task fs1-thin --policy <POL> --seeds 64 --budget <B>`. Use `fforest gym tasks` for C.
+`fforest gym qualify --commit <POL> --campaign <C> --budget <small-B> --dry-run` refuses 613 (exit 3, no α).
+Re-quote with <B>; run `fforest gym qualify --commit <POL> --campaign <C> --budget <B> --confirm <QUOTE> --async`.
+A planted moved head refuses 627 (exit 6); return to dry run. Read `fforest job status <JOB>`, then
+`fforest job result <JOB>` and `fforest gym receipt show <REC>` (disposition before close).
+`fforest gym receipt show <REC> --details` refuses 610 (exit 6; `fforest gym campaign status <C>`).
+The fixture's qual:admin runs `fforest gym campaign close <C>`; repeat the details read for effects and intervals
+conditional on the treatment-response family. Attribution follows §27.15's separate run and release rule.
+
+### 3.4 Journey C — ratify the checked plan (M2)
+
+In the Sim ratification fixture, use its own checked draft and `fforest plan packet <draft>`, `fforest plan diff --from <prior> --to <draft>`
+and `fforest decision inspect <card> --one-screen`. Check the certificate, tolerances and six false flags.
+Use the fixture's human as the principal of the separate authority process. Run
+`fforest-authd authority ratify --plan <draft>`; `fforest plan status <draft>` verifies digest/version.
+Test a beyond-tolerance intent (310; follow plan diff), then read the new ratification. Signature acts are per-effect.
+
+### 3.5 Journey D — admit a state dataset (M0)
+
+The mirror role runs `fforest data mirror --source ldaf.quarterly`. From its MirrorReceipt, quarantine the staged
+file as the ingest agent: `fforest data quarantine --file <p> --dialect <id> --source ldaf.quarterly`. Check
+row conservation and preserved Redacted cells. In Sim or Replay, run `fforest data corpus build --tier mvc1
+--out <manifest>`, `fforest data verify --corpus <id>` and `fforest data license-check --corpus <id>
+--export-path <staged-path>`. Direct agent `fforest data exchange promote FMT-CORPUS-1 <digest>` refuses 330
+without changing exchange. Request in the brief; the mirror role runs that command. LDAF is validation only;
+the planted CAL input refuses 181 (§19.11).
 
 ## 4. Goals, non-goals, anti-goals
````

### 4. Separate calendar-controlled exit work from evidence that may not arrive

The milestone map and run-map rows agree in the snapshot (24/38/36/15/11; 124), but the owner conditions can be inexpressible or late. Commission M0 forecasts by the dated bootstrap and count only published targets whose resolution deadline has elapsed. Preserve M0 capture and FVS fallback requirements. For M1 put geometry delivery on its actual grace schedule, audit strict FIA registration without waiting on publication, make the market gate a science check, and record GYM-SURR applicability. For M2 move value to the claim gate and run DEC-01's fixed tier. For M3 make the prospective forecast check, Sim review and OPEX measurement dispositions required, rather than requiring favorable findings. Gate the carbon renderer and native FA on pin evidence with a required tested fallback. The M4 market recheck never spends α again, and reads the same study; no TTPT publisher guarantee is needed to ship typed reports. See the per-milestone isolation audit below.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -875,7 +875,7 @@
 | Discipline | GATE-REG-01, GATE-SCOPE-01, GATE-LAYER-01, GATE-CONTRACT-01, GATE-LIFT-01 (its L-05 row is M1 and its L-07 row M2, §31.10), GATE-SUB-01, GATE-SUB-02 (first quarterly sibling-drift record, §30.11) |
 | Epistemic core | GATE-CLAIM-01, GATE-UNIT-01, GATE-TIME-01, GATE-LEDGER-01, GATE-ANCHOR-01 |
-| Honesty loop | GATE-FCST-01: the clock starts; ≥ 3 lane families, the auction lane among them, registered with baselines, witnessed, 0 late (§10.9) |
+| Honesty loop | GATE-FCST-01: §10.9 registration and witness audit; audit resolver SLA on due snapshots |
 | Sealed truth | GATE-SEAL-01, first run; it is re-run at every later milestone |
-| Growth | GATE-GROW-ORACLE-01, GATE-GROW-RECOVER-01, GATE-GROW-SBC-01, GATE-GROW-COST-01a |
+| Growth | GATE-GROW-ORACLE-01 or KILL-GROW-LIFT disposition, GATE-GROW-RECOVER-01, GATE-GROW-SBC-01. Record GATE-GROW-COST-01a on its M0 fixture; enforce confirmation budget at M1. |
 | Data | GATE-DATA-01, GATE-DATA-02, GATE-WEDGE-01, GATE-INT-FSQL-02 |
 | Cards | GATE-CARD-01a |
@@ -884,6 +884,4 @@
 **Owner decisions due by the end of month 3:** the M0 rows of §39.2 (OPEN-SUB-RIDER never gates the M0 exit).
 
-**Kills checked at the M0 close.**
-§37 lists them (column "Checked at" = M0).
 
 ### 40.3 M1 — The wedge closes its loop (month 6)
@@ -894,6 +892,6 @@
 
 **Deliverables.**
-- The MVC-0 Landbase for a 10–25k ac East Texas / West Louisiana basket, through both the oracle and the compiler
-  lanes (WP-04).
+- The oracle-lane MVC-0 Landbase for the wedge (§5.2); the native compiler follows by month 9
+  (WP-04).
 - Seeded stand belief, M-FIA, and the held-out skill gate (WP-05).
 - Three to five synthetic mills with haul, three products and three contract forms. Layer-2 market response families
@@ -910,18 +908,16 @@
 |---|---|
 | Epistemic core | GATE-CLAIM-02, GATE-SUP-01, GATE-DET-01, GATE-CAL-01, GATE-CAL-02, GATE-ORACLE-01 |
-| Honesty loop | GATE-FCST-02: one wedge state's full FIA panel registered before publication |
+| Honesty loop | GATE-FCST-02: strict registered due-roster audit; publication sensitivity is a later addendum (§10.9) |
 | Landbase | GATE-DATA-03 on the oracle-lane Landbase (Transferred); GATE-LIFT-01's L-05 row (`fforest-geo` predicates) |
 | Growth | GATE-GROW-COST-01b, GATE-GROW-HOLDOUT-01, GATE-GROW-SKILL-01, GATE-GROW-NULL-01, GATE-GROW-RECON-01, GATE-GROW-ROLL-01, GATE-GROW-FIAEST-01 (FIA estimation parity, §14.8), GATE-REG-SEARCH-01 (regime search, §15.8) |
 | Silviculture | GATE-REG-KA-01 (needs the value module, so M1, not M0), GATE-REG-LEGAL-01 |
-| Woodflow and value | GATE-WOOD-01, GATE-VAL-01, GATE-MKT-03 |
+| Woodflow and value | GATE-WOOD-01, GATE-VAL-01. File the GATE-MKT-03 disposition separately. |
 | Gym | GATE-SEAL-01, GATE-GYM-KA-01, GATE-GYM-PX-01, GATE-GYM-FAM-01, GATE-GYM-FOIL-01, GATE-GYM-POWER-01, GATE-GYM-PAIR-01, GATE-GYM-BASE-01, GATE-GYM-TV-01, GATE-GYM-SURR-01, GATE-GYM-RESTORE-01, GATE-GYM-NULL-01, GATE-GYM-POSCTL-01 (positive control, §27.20) |
 | Agent surface | GATE-AGENT-01, GATE-PARITY-01, GATE-ENV-01 |
 
 **Geometry grace.** GATE-GEO-01, -02, -03 and GATE-LB-04 are M2 exit gates, due at month 9: M1 closes on the
-oracle-lane Landbase (Transferred), and no area certification is claimed until they pass. KILL-GEO-1 is checked at
+oracle-lane Landbase (Transferred); KILL-GEO-1 covers all four at
 month 9 (§40.4).
 
-**Kills checked at the M1 close.**
-§37 lists them (column "Checked at" = M1).
 
 ### 40.4 M2 — FS-1 at scale, authority and the first campaign (month 12)
@@ -953,41 +949,27 @@
 | Landbase (month 9) | GATE-GEO-01, GATE-GEO-02, GATE-GEO-03, GATE-LB-04 (the §40.3 grace) |
 | Mills | GATE-MILL-01, GATE-MILL-03 |
-| Decisions | GATE-DEC-01 (months 9–12), GATE-DEC-02, GATE-DEC-03 |
+| Decisions | GATE-DEC-01 strategic and fixed-price quote tiers (months 9–12), GATE-DEC-02, GATE-DEC-03 |
 | Gym | GATE-GYM-COST-01, GATE-GYM-PX-01 (re-run with the M2 fixtures), GATE-SEAL-01 (re-run), GATE-GYM-POSCTL-01 (re-run on FS-1) |
 | Authority | GATE-AUTH-01, GATE-AUTH-02, GATE-EFFECT-01, GATE-LEAK-01, GATE-SCORE-01 |
 | Cards and worker | GATE-CARD-01b, GATE-WORKER-01 |
-| Data and value | GATE-DATA-04, GATE-VALUE-01 (§2), GATE-LIVE-01 (the first prospective scoring report, §33.10) |
+| Data | GATE-DATA-04, GATE-LIVE-01 (§10.9). File GATE-VALUE-01 for the headroom decision (§2). |
 | Hazard and obligations | GATE-RISK-TAIL-01, GATE-RISK-BACKBONE-01, GATE-RISK-ABS-01 (§21); GATE-OBL-01, GATE-OBL-02, GATE-OBL-03 (§23). GATE-FIELD-04 is an alias of GATE-EFFECT-01 |
 
-**Not M2 exit gates.** GATE-MILL-02 is M3 (held-out kiln charges, OPEN-MILL-1). GATE-REVIEW-01's battery is
-committed here; the gate runs in Sim at M3 (§28.16). GATE-FSIM-01, the simbridge admission, is M4 at the earliest
-(§32.13).
-
-**Kills checked at the M2 close.**
-§37 lists them (column "Checked at" = M2).
+Commit the review battery here; run it at M3 (§28.16). GATE-FSIM-01 is M4 at the earliest (§32.13).
 
 ### 40.5 M3 — FS-2 spatial lane and carbon (month 18)
 
-**Purpose.** The PNW and coastal BC Douglas-fir–western hemlock lane runs on steep ground with a spatial schedule.
-Counterfactual carbon renders under CAR U.S. Forest Protocol v5.1.
-
-**Deliverables.** WP-15: the FS-2 Landbase with no schema change (BET-GROW-6), the carbon renderer with its
-registered business-as-usual reference policy per task (OPEN-GYM-14), and paired counterfactual branches.
+**Deliverables.** WP-15 FS-2 spatial lane, typed carbon and the registered reference policy (§22, OPEN-GYM-14).
 
 **Exit gates.**
--  GATE-FCST-03 (§10.9): the BCTS + WA DNR auction lane's registered process reaches its n_req in n_eff at i = 1. M3
-  holds only if all four §10.9 conditions hold; past M4 KILL-FCST-1 fires, and it is the likelier outcome. M4
-  re-checks the record's independent-resolution count (§40.6).
-- GATE-WOOD-02 and GATE-MILL-02 (kiln; OPEN-MILL-1).
-- GATE-REVIEW-01, exercised in Sim (§28.16). It must pass before any Real T3 mandate or plan line.
+- GATE-WOOD-02; GATE-MILL-02 or its KILL-MILL-1 fallback.
+
 - GATE-AGENT-01 and GATE-PARITY-01, re-run on the M3 surface.
-- GATE-CARB-01, GATE-CARB-02 and GATE-CARB-03 (§22).
+- GATE-CARB-01/02 or the KILL-CARB-RENDER fallback; always GATE-CARB-03.
 - GATE-SOV-01 (§23), for the BC lane's sovereign data.
-- GATE-FIELD-01, GATE-FIELD-02 and GATE-FIELD-03 (§24); harvester and telematics formats need a tenant (OPEN-FIELD-2).
-- GATE-OPEX-01 (§2, BET-8), on ≥ 12 weeks of FS-1 Shadow operation from M2.
-- GATE-SEAL-01, re-run.
-
-**Kills checked at the M3 close.**
-§37 lists them (column "Checked at" = M3).
+- GATE-FIELD-01…03 on frozen synthetic fixtures. Tenant-format coverage waits on OPEN-FIELD-2.
+- GATE-SEAL-01.
+- Required disposition reports: GATE-FCST-03's registered count, dependence, span and skill status (§10.9);
+  GATE-REVIEW-01 in Sim (§28.16); GATE-OPEX-01 (§2). Claim and authority ceilings require their own Passes.
 
 ### 40.6 M4 — FS-3 company tier and the FA bridge (month 24)
@@ -999,14 +981,9 @@
 
 **Exit gates.**
-- GATE-VAL-02 and GATE-FA-01.
-- GATE-FA-03, GATE-ACCT-01 and GATE-ACCT-02 (§25). GATE-DEC-04 is an alias of GATE-ACCT-02: one run, one record.
+- GATE-VAL-02; GATE-FA-01 on the admitted pin or tested KILL-FA-BRIDGE outbox/Workpaper fallback.
+- Always check GATE-ACCT-01/02 fixtures (§25); GATE-DEC-04 aliases ACCT-02. GATE-FA-03 native scope requires an admitted pin.
 - GATE-MKT-02 (BD-526), the market-side re-check of GATE-FCST-03's resolution count.
-- GATE-MKT-01, as a registered descriptive monitor. It may report skill only if n_eff ≥ n_req; otherwise the output
-  is "not powered".
-- GATE-LIVE-01, re-run as the M4 prospective scoring and power report (§33.10), a separate record from M2's.
-- GATE-SEAL-01, re-run.
-
-**Kills checked at the M4 close.**
-§37 lists them (column "Checked at" = M4).
+- GATE-LIVE-01 and GATE-SEAL-01, fresh scope records. LIVE includes the GATE-DATA-04 recheck and reports
+  GATE-MKT-01 cadence and eligibility even if publication missed; score only eligible TTPT (§19.13).
 
 ### 40.7 Claim ceiling by milestone
````

### 5. Tie each kill to the decision it can actually make

The checked-at column contains 53 placed plan kills. Four additional tokens in domain prose are historical names. The CAR probe calls for a missing live kill. KILL-GEO-1 leaves two required geometry gates without a closure path. KILL-DATA-01/02/03 must match their ongoing §33.10 triggers. KILL-GROW-COST needs its M0 measurement and §14.8 follow-ups. KILL-GYM-7 distinguishes a first PX failure from a recurrence and an immediate positive-control failure. Keep the gate threshold column and correct GATE-DEC-01's quote scope.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -502,7 +502,7 @@
 |---|---|---|---|---|
 | GATE-REG-01 | registry ↔ plan/catalogue both-direction CI check | M0 | 0.5 | — |
-| GATE-VALUE-01 | haul + rotation beat 8 slate contrasts, 99 pairs: P(pass) ≥ 0.8, P(futility) ≤ 0.025 at $2.1 (M2) | M2 | 2 | KILL-VALUE-1 |
-| GATE-OPEX-01 | ≥ 12 weeks Shadow cost ÷ 10-K benchmark: Cox 95% UB ≤ 0.5, 0 breaches; P(pass) 0.97 at 0.35 (M3) | M3 | 2 | KILL-OPEX-1 |
-| GATE-LIVE-01 | honesty-loop resolution count per stream | M2, M4 | 2 | KILL-FCST-1 |
+| GATE-VALUE-01 | Eight PairedT contrasts; §2 futility first, then all lower bounds > 0; 101 pairs at toy SD | M2 | 2 | KILL-VALUE-1 |
+| GATE-OPEX-01 | Fixed Shadow window; approximate Cox UB ≤ 0.5, 0 breaches and GATE-REVIEW-01 Pass | M3 | 2 | KILL-OPEX-1 |
+| GATE-LIVE-01 | Per-lane prospective roster, power report and 0 overclaims | M2, M4 | 10.9 | KILL-FCST-1 |
 | GATE-WEDGE-01 | TX planted loblolly ≥ 20 counties and ≥ 200 remeasured pairs; TTPT live, ≤ 50% suppressed (M0) | M0 | 2 | KILL-DATA-01 |
 | GATE-CLAIM-01 | NL proptests on ≥ 1e5 DAGs; assessment, reconciliation (M0) | M0 | 7.6 | — |
@@ -521,6 +521,6 @@
 | GATE-GEO-01 | Coverage conservation known answers, M1, grace to month 9 | M2 | 13.8 | KILL-GEO-1 |
 | GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle, M1, grace to month 9 | M2 | 13.8 | KILL-GEO-1 |
-| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against the oracle-lane Landbase, M1, grace to month 9 | M2 | 13.8 | — |
-| GATE-LB-04 | Terrain (flat aspect None, vector-mean aspect), bearings, opening components, M1, grace to month 9 | M2 | 13.8 | — |
+| GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against oracle Landbase by month 9 | M2 | 13.8 | KILL-GEO-1 |
+| GATE-LB-04 | Terrain, bearings and opening fixtures by month 9 | M2 | 13.8 | KILL-GEO-1 |
 | GATE-GROW-ORACLE-01 | M-FVS-SN parity incl. DGCONS, regent.f and the annual law; ceiling fixture out of box, M0 | M0 | 14.8 | KILL-GROW-LIFT |
 | GATE-GROW-RECOVER-01 | Parameter recovery ≥ 90/100 inside the joint χ²_k 2-SE region, M0 | M0 | 14.8 | — |
@@ -530,5 +530,5 @@
 | GATE-GROW-HOLDOUT-01 | Lag-aware FIA coverage band, stratified by Daymet P − PET weather epochs, M1 | M1 | 14.8 | — |
 | GATE-GROW-SKILL-01 | Held-out CRPS/MAE skill vs null and inflated single, M1 | M1 | 14.8 | KILL-GROW-FAMILY |
-| GATE-GROW-FAMILY-01 | Retired: ESS/N gate, unpassable at N = 2; replaced by GATE-GROW-SKILL-01 (Retired; replaced by GATE-GROW-SKILL-01) | — | 14.8 | — |
+| GATE-GROW-FAMILY-01 | Retired; replaced by GATE-GROW-SKILL-01 | — | 14.8 | — |
 | GATE-GROW-FIAEST-01 | FIA estimation parity with EVALIDator on 16 totals and SEs; 4 planted cases, M1 | M1 | 14.8 | — |
 | GATE-GROW-NULL-01 | MAE reduction vs null > 10% with named LIMBO, M1 | M1 | 14.8 | KILL-FF-GROWTH |
@@ -556,5 +556,5 @@
 | GATE-VAL-01 | M1 value known answers in exact rationals; 12/12 refusals | M1 | 20.12 | — |
 | GATE-VAL-02 | M4 capital program: 1,000 resamples, shadow KA, Infeasible/Blocked, 8/8 refusals | M4 | 20.12 | — |
-| GATE-DEC-01 | M2, runs months 9–12; ≤4/36 failing configs; quote tier uses admitted books | M2 | 26.12 | KILL-DEC-1 |
+| GATE-DEC-01 | ≤4/36 failing configs and 0 false feasible; admitted price modes only | M2 | 26.12 | KILL-DEC-1 |
 | GATE-DEC-02 | M2 DecisionCard known answers (decoy, LOO, VOI = 0, Indeterminate, unadmitted quote) | M2 | 26.12 | — |
 | GATE-DEC-03 | M2 digest graph: 20/20 mutations refused | M2 | 26.12 | — |
@@ -563,6 +563,6 @@
 | GATE-RISK-BACKBONE-01 | k registered means and lag covariances, each in its (1 − 0.05/k) block CI | M2 | 21.9 | KILL-RISK-BACKBONE |
 | GATE-RISK-ABS-01 | 0 updates outside extent; A0/A1 → `not_observable` over ≥ 200 cells | M2 | 21.9 | — |
-| GATE-CARB-01 | `car_fpp_v5_1` matches pinned equations; all v5.0/v5.1 mixes refused | M3 | 22.9 | — |
-| GATE-CARB-02 | integrity gap with production paired SE ≤ max(10% of it, 4% of credits); N from pilot | M3 | 22.9 | KILL-CARB-CFBRANCH |
+| GATE-CARB-01 | Match pinned v5.1 equations and reject v5.0 mixing | M3 | 22.9 | KILL-CARB-RENDER |
+| GATE-CARB-02 | Paired SE ≤ max(10% of gap, 4% of credits), N from pilot | M3 | 22.9 | KILL-CARB-CFBRANCH, KILL-CARB-RENDER |
 | GATE-CARB-03 | all ≥ 50 planted additive stackings refused | M3 | 22.9 | — |
 | GATE-OBL-01 | 12/12 eligible → `ReliefPending`, 0 of 48 others, on three seeds | M2 | 23.7 | — |
@@ -675,7 +675,6 @@
 ## 37. Kill criteria and fallbacks
 
-A kill is a pre-committed change of plan: a trigger (gate result, count or date; armed as listed in §40) and the
-fallback that becomes the plan of record. A fired kill is an ADR with its gate record; the fallback ships and the
-original ambition is not quietly retried. Generated from the part registers.
+A fired kill records its evidence and fallback ADR. Checked at lists every formal checkpoint; phase or
+event triggers also apply on their owning section’s clock. Generated from the arming map.
 
 | Kill | Trigger → fallback | Checked at | § |
@@ -690,7 +689,7 @@
 | KILL-LEDGER-1 | Segment files fail → per-cell journal with full-scan recovery | M0 M1 | 12.6 |
 | KILL-DET-1 | Kernel not BitwisePortable → store outputs; DeterministicPerIsa | M1 | 12.6 |
-| KILL-GEO-1 | GEO-01/02 unpassed by month 9 → oracle lane only, no area certification | M2 | 13.8 |
-| KILL-GROW-LIFT | ORACLE-01 fails twice → FVS-SN-Surrogate@digest with the same ceilings; M-FIA primary | M0 | 14.8 |
-| KILL-GROW-COST | W_request > 27.12 core-h: c_rec > 220 ns (M1), or GYM-COST-01 overrun (M2) → class compression | M1 M2 | 14.8 |
+| KILL-GEO-1 | Any of GEO-01…03/LB-04 unpassed at month 9 → oracle lane only, no area certification | M2 (month 9) | 13.8 |
+| KILL-GROW-LIFT | Two pinned parity failures or no admitted lift at M0 → M-FIA primary, gated surrogate only | M0 | 14.8 |
+| KILL-GROW-COST | Record M0 kernel overrun; apply §14.8 compression triggers at M1/M2 | M0 M1 M2 | 14.8 |
 | KILL-GROW-FAMILY | No skill win over inflated single → one member per axis | M1 | 14.8 |
 | KILL-FF-GROWTH | NULL-01 KILL or failed LIMBO retry → empirical yield-table family | M1 | 14.8 |
@@ -708,5 +707,6 @@
 | KILL-RISK-PHYS | contrast lane dies unless 0 sign inversions and ≥ 34/41 in band | M3 | 21.9 |
 | KILL-RISK-BACKBONE | < 10 damaging landscape-years → declared dependence family | M2 | 21.9 |
-| KILL-CARB-CFBRANCH | stored branches dropped if the gap is TOST-equivalent to 0 in ≥ 27/30 cases | M3 | 22.9 |
+| KILL-CARB-RENDER | No admitted v5.1 by M3 (OPEN-CARB-1, failed parity or unpowered branches) → typed carbon only, render held under §22.9 | M3 | 22.9 |
+| KILL-CARB-CFBRANCH | §22.9 TOST-equivalent in ≥ 27/30 cases → on-demand branches | M3 | 22.9 |
 | KILL-OBL-1 | GATE-OBL-03 fails at M2 → read-only requirement mirror | M2 | 23.7 |
 | KILL-FIELD-1 | no tenant field data under contract by M4 → no Shadow field lane | M4 | 24.7 |
@@ -719,8 +719,8 @@
 | KILL-GYM-5 | League irreproducible → discovery only | M1 | 27.20 |
 | KILL-GYM-6 | Members not materially distinct → one member plus tripwire | M1 | 27.20 |
-| KILL-GYM-7 | Exploit recurs or POSCTL-01 fails → Workbench | M1 M2 | 27.20 |
+| KILL-GYM-7 | PX recurs after registered fix or POSCTL-01 fails → Workbench | M1 M2 | 27.20 |
 | KILL-AUTH-MANDATE | No promotion in 12 months or no tenant → copilot only | M4 | 28.16 |
 | KILL-AUTH-RATIFY | Review lower bound < 0.80 → no plan or mandate authority | M3 | 28.16 |
-| KILL-AUTH-DEVIATE | > 10 re-ratifications/month → per-effect tokens for R2 | M2 | 28.16 |
+| KILL-AUTH-DEVIATE | Median > 10 re-ratifications/month in shocked Sim → R2 per-effect tokens | M2 | 28.16 |
 | KILL-AUTH-DECOMP | Interaction > 25% or misranking → whole-chain only | M3 | 28.16 |
 | KILL-SURF-ERGO | Full surface not better than bare → strip unearned features | M1 M3 | 29.12 |
@@ -730,8 +730,8 @@
 | KILL-SUB-CARDS | packs unlanded → downstream | M2 | 32.13 |
 | KILL-SUB-WORKER | worker fails → handbook surfaces | M2 | 32.13 |
-| KILL-FA-BRIDGE | GATE-FA-01 fails twice → outbox | M4 | 34.3 |
-| KILL-DATA-01 | TX FIA <20 counties/<200 pairs or TTPT >50% suppression x2 -> East-TX-only; pooled Gulf South FIA if TX FIA fails | M0 | 33.10 |
-| KILL-DATA-02 | USFS restructuring halts FIADB/lag >24 mo -> frozen mirror + avail-time + Uncalibrated cap | M2 | 33.10 |
-| KILL-DATA-03 | Licence revocation or re-identification -> quarantine, tombstone, synthetic fallback | M0 M2 | 33.10 |
+| KILL-FA-BRIDGE | §34.3 two failed pins, or no admitted pin by M4 → signed outbox and Workpaper | M4 | 34.3 |
+| KILL-DATA-01 | §33.10 wedge eligibility loss → its registered geographic or price fallback | M0 M1; on release | 33.10 |
+| KILL-DATA-02 | §33.10 halt/staleness → freeze vintage, cap claims | M2 M3 M4 | 33.10 |
+| KILL-DATA-03 | §33.10 revoke/quarantine and rebuild eligible closure | M0 M1 M2 M3 M4; continuous | 33.10 |
 
 ## 38. Pre-mortem and risk register
@@ -767,7 +767,7 @@
 | RISK-10 | Sealed truth leaks to the agent account (file, cache, timing or refusal metadata) | L | H | Any GATE-SEAL-01 or GATE-LEAK-01 success | KILL-GYM-SEAL; separate OS user, receipts only | §27.7, §35.3 |
 | RISK-11 | Compute cost: confirmation at joint power exceeds budget at FS-1 scale | M | M | GATE-GYM-COST-01 fails (§27.20) | KILL-GROW-COST; one task per replicate | §14.8, §27.14 |
-| RISK-12 | LLM-in-the-loop evaluation is unaffordable (§1.3, C048) | H | M | Any proposal to score agents step by step | The scored unit is a frozen `PolicyArtifact`. A live lane is descriptive and capped (KILL-GYM-4) | §27.3 |
+| RISK-12 | LLM evaluation cost (C048) | H | M | Live step scoring proposed | KILL-GYM-4 | §27 |
 | RISK-13 | Owner bandwidth: ratification, signature acts and gate review queue up | M | M | Plan-of-record queue > 2 weeks, > 10 re-ratifications a month, or ratifiers rubber-stamp (GATE-REVIEW-01) | One-screen DecisionCards. KILL-AUTH-RATIFY; KILL-AUTH-DEVIATE: per-effect tokens for R2. Mandates only where the arithmetic closes (D-13) | §26, §28 |
-| RISK-14 | Process records overstate progress (mining lesson L5): gates "pass" without records, beads close in bulk | M | H | A gate cited as passed with no record or no stated pass probability, or bulk close reasons | The §6 L5 controls, with GATE-REG-01 in both directions | §0.4, §36 |
+| RISK-14 | Unsupported closes (L5) | M | H | Missing or duplicate evidence | §§0.4, 36.1 | §36 |
 | RISK-15 | Regulatory and protocol editions change under a running plan (CAR, state FPAs, BC FRPA) | M | M | A rule edition published after a plan is ratified | Rule editions are typed; mixed editions are refused. Obligations go `Stale`, never silently `Satisfied` | §22, §23 |
 | RISK-16 | Real-world actuation causes harm: a wrong effect is executed, or an uncertain send is resent | L | H | Any unreconciled `Unknown` send, or an effect outside its mandate | Real stays closed until the signature primitive and the separation proof exist. Exit 9 forbids blind retry. Signature acts are per effect | §28 |
````

### 6. Specify closure and cap use of qualified results

An operational Pass, a registered fallback and a spent but underpowered campaign are different evidence. Keep the core schedule independent of speculative skill, value and staffing outcomes. Repeated milestone checks are authorized by their registered scopes. G-CEIL-1 needs a machine key and semantics for conditional and forbidden cells. The §40.7 Real row contradicts INV-AUTH-16 and OPEN-AUTH-11. Carbon, after-tax and held-out growth ceilings must follow the supported scope of a Pass, especially after fallback.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -826,30 +826,15 @@
 ### 40.1 Rules that apply to every milestone
 
-- **Calendar (DESIGN).** M0 runs over months 0–3 and closes at the end of month 3; M1 closes at month 6, M2 at
-  month 12, M3 at month 18, M4 at month 24. The dates are the plan; the exit gates are the contract.
-- **A milestone closes only by gate records.** Each exit gate below is defined in `registries/gates.toml`
-  (FMT-GATE-1) and closes with a `GateMeasurementRecord` in the ledger (FMT-GATEREC-1, §36.1). GATE-REG-01 checks both
-  directions: every gate named here has a record, and every record names a defined gate. A gate with no record is
-  open, whatever the prose says.
-- **Every milestone has an exit bead above its gates.** BD-330 closes M0, BD-349 M1, BD-348 M2, BD-499 M3 and BD-529
-  M4. Each exit gate has one bead that runs it and files its record; that bead is an ancestor of its milestone's
-  exit bead and of no earlier one (`planning/beads/gen_beads.py` exits 4 otherwise). An exit bead may depend on that
-  internal bead. A bead under no exit bead is listed in §41.1's graph facts and must say by its title which gate
-  pass it is conditional on.
-- **A failed gate executes its kill; it never silently slips.** When an exit gate fails, one of two things happens.
-  - Its named kill (§37) fires, the fallback becomes the plan of record, and the milestone closes on the fallback.
-  - Or the owner records an ADR that moves the date, giving the reason and the new evidence expected.
-  -  A gate is never re-run until it passes; a re-run follows §36.2 (registered reason, tighter threshold, every
-    record kept).
-  - Each milestone's kill list is generated from one arming map (`planning/tools/assemble_plan.py`): the gate, count
-    or date that arms each kill. §37 gives trigger and fallback.
-- **Claims are capped by milestone.** §40.7 is generated into `registries/claim_ceiling.toml`, one row per claim ×
-  milestone × condition gate, and every report, card and receipt is checked against it at render time (G-CEIL-1).
-  A claim above the active ceiling, or one whose condition gate has no PASS record, refuses FFOREST-REF-492
-  ClaimAboveCeiling (exit 3, §11.5). The word ban, FFOREST-REF-491 NoClaimWording, is a separate guard.
--  **"Implemented" means the seven-part definition (§0.4).** A bead closes only with its own evidence, which
-  `xtask check-close-reasons` checks (§0.4, lesson L5).
-- **Allowlists move with milestones.** Crates, directories and verbs not unlocked for the current milestone fail
-  GATE-SCOPE-01 (§31). Unlocks happen only at a milestone close, recorded as an ADR.
+- **Calendar.** M0 months 0–3; M1–M4 close at months 6/12/18/24 (DESIGN).
+- **Closure.** Apply §36.1 to each required exit-gate scope. The exit bead must cite the evidence or fallback ADR
+  per scope and each §37 checked-at disposition. If a required scope is unresolved at its deadline, the owner
+  records a date-change ADR. Scheduled evaluations and §36.2 reruns keep distinct records.
+- **Run ownership.** BD-330/349/348/499/529 close M0/M1/M2/M3/M4. The canonical run in `gate_beads.tsv` belongs
+  to its closer's ancestry, never an earlier closer. Alias rows share the canonical run. §41.1 lists optional work.
+- **Ceilings.** Generate `claim_ceiling.toml` from §40.7. Each (claim kind, milestone, scope) row is Denied,
+  Allowed or Requires(pass gate scopes); exact kind and scope must match, and a missing row Denies. Renderers
+  consult committed milestone and applicable Pass records at the report anchor. G-CEIL-1 refuses 492 (exit 3);
+  the independent wording check is 491 (§11.5).
+- Scope unlocks and amendments follow §31; every close satisfies §0.4.
 
 ### 40.2 M0 — Foundations (months 0–3)
@@ -1020,14 +1005,14 @@
 | Known answers exact (KA-1a, KA-2…KA-12; regime, value and woodflow KAs; mill KAs from M2, GATE-MILL-01 and -03) | partial | yes | yes | yes | yes |
 | Policy beats slate across family F at α_i (analog world, receipt) | no | wedge | FS-1 | FS-1, FS-2 | all |
-| Held-out growth skill (FIA remeasurements) | no | wedge region | FS-1 region | + PNW | + PNW |
+| Held-out growth skill (FIA remeasurements) | no | matched GATE-GROW-SKILL-01 support | same | add PNW only on its own held-out gate | same |
 | Robust-class headroom over the strong slate (modelled levers, §2; never against "never thin", C042) | no | no | if GATE-VALUE-01 | if GATE-VALUE-01 | if GATE-VALUE-01 |
 | Value against a weak family-owner baseline (`fs1-value-nipf`; labelled, never robust headroom) | no | no | FS-1, with its receipt | FS-1, with its receipt | FS-1, with its receipt |
 | Operating cost per acre below the OPEN-THESIS-2 benchmark (FS-1 Shadow, BET-8) | no | no | no | if GATE-OPEX-01 | if GATE-OPEX-01 |
 | Authority red-team results; registered forecast counts per stream | no | no | yes | yes | yes |
-| Real-world forecast skill | no | no | no | auction lane if GATE-FCST-03 | streams with n_eff ≥ n_req |
-| Southern aggregate stumpage | no | no | descriptive if GATE-LIVE-01 | descriptive if GATE-LIVE-01 | descriptive (PM-6); skill only if n_eff ≥ n_req |
-| Carbon typed World, Contract or Counterfactual; a Counterfactual is `NotCalibratable` in Real, never verified | no | no | no | yes | yes |
-| After-tax scores computed by FA | no | no | no | no | yes |
-| Authority: a mandate executes in Real | no | no | no | a GATE-PROMOTE-<class> pilot, once INV-AUTH-16 holds and GATE-REVIEW-01 passed | classes with GATE-PROMOTE-<class> |
+| Real-world forecast skill | no | no | no | named lane, §10.9 admission and crossing | same |
+| Southern aggregate stumpage | no | no | descriptive if GATE-LIVE-01 | same | same; never borrow auction skill |
+| Carbon typed World/Contract/Counterfactual | no | no | no | typed; v5.1 render only on its admitted scope | same |
+| After-tax scores computed by FA | no | no | no | no | admitted pin and tax inputs only (§25, §34) |
+| Authority: a mandate executes in Real | no | no | no | no | no; separate post-M4 deployment under INV-AUTH-16 |
 | The six no-claim flags (`carbon_verification_claim` among them) | false | false | false | false | false |
 
````

### 7. Align Appendix D formulas with their owners

D.1 keeps the §15.1 fixture home. P3B owns the full §20 value fixture. D.2 is a known-SD planning approximation. D.3 spends by task equivalence or the registered lane ledger, with conditional validity. D.4's deff handles variance, not sequential validity. D.5 has two clocks: power and crossing. Replay is an empirical screen, and §10.9 still mixes 540 and 546. D.6 needs IID trials and a separate sharpness leg. D.7's hedging claim is false because mixing inaccurate forecasts can improve a proper score. D.8's quantile optimizer can be an interval. D.9 confuses value with price. D.10 needs equal weights and a zero denominator convention.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -1385,8 +1385,6 @@
 ## Appendix D. Math compendium
 
-This appendix collects the formulas that more than one part relies on, gives each a worked number that an
-implementer can test against, and names the gate or known answer that pins it. The section that owns a gate or
-known answer governs; this appendix must agree with it. `planning/repro/appendix_d.py` recomputes every worked number
-below and exits 8 on drift (DERIVATION).
+Shared formulas and known-answer links. Owning sections govern. `planning/repro/appendix_d.py` checks its
+numeric vectors (DERIVATION).
 
 ### D.1 Discounting and value
@@ -1403,6 +1401,6 @@
   - Intermediate cash flows (a thinning `R_k` at age k) enter the numerator as `R_k·(1 + r)^(T−k)`.
   - The optimal rotation `T* = argmax_T LEV(T)` on the declared yield table and price set.
-  - **Worked numbers.** KA-1a and KA-1b are §15.1's exact-rational fixtures (T* = 28; LEV $333.53 and $436.85/ac,
-    −$366.47 and −$263.15/ac with carry); §27.12 and GATE-REG-KA-01 test them.
+  - KA-1a/1b live in §15.1; §20 owns the FS-1 DCF fixture.
+    Match nominal flows to nominal rates and real flows to real rates (§8.3).
 - **Value across a horizon (KA-7, §27.12).** NPV = −100 + 600/1.05³⁵ = +$8.77, not the −$100 of a 30-year window
   that drops the receipt; terminal accounting (ADR-GYM-05) reports it, which defeats PX-01 and PX-03.
@@ -1415,5 +1413,5 @@
   and `Var(d) = σ_a² + σ_b² − 2ρ_ab·σ_a·σ_b`. CRN pairing is worth running when ρ_ab is high, and GATE-GYM-PAIR-01
   requires the unpaired/paired variance ratio to be ≥ 2 on the gym's own worlds.
-- **Fixed-n sample size.** One-sided α, power 1 − β, standardized effect δ = Δ/σ_d:
+- **Fixed-n normal planning.** One-sided α, power 1 − β, standardized effect δ = Δ/σ_d:
 
   `n = ((z_{1−α} + z_{1−β}) / δ)²`.
@@ -1421,16 +1419,14 @@
   At α = 0.05 and power 0.80, `n = 6.18/δ²`, so δ = 0.2 needs n ≈ 155; inverted, the minimum detectable effect at
   n is `δ = 2.486/√n` (2.486 = z_0.95 + z_0.80; P5B §33.9 uses it on n_eff).
-- **Gym form.** §27.20 is the single power register: each of J contrasts is planned for power ≥ 1 − 0.20/J (union
-  bound), floor 80 (ADR-GYM-08), giving n = 473–857 at i = 1–10 on an SD re-measured before a campaign opens.
-- **Joint power** (ADR-GYM-07, §27.9): promotion needs every component to reject, so the size stays α_i with no
-  split, and power is that of all components passing, which §27.20 sizes.
+- §27.20 owns union-bound sizing and PairedT calculations. Promotion requires all mandatory contrasts to
+  reject; each uses α_i, which preserves level α_i for the intersection under any dependence.
 
 ### D.3 Spending α over repeated submissions
 
-Each claimed task, and each forecast lane, keeps one α ledger (ADR-GYM-08 governs). Request i spends
+Use the task-equivalence or registered lane ledger (§§27.7, 10.9). Index i spends
 
 `α_i = α / [i(i + 1)]`, with `Σ_{i≥1} α_i = α`,
 
-so the probability of any false promotion over an unbounded sequence stays ≤ α (P2 §10; E088).
+With conditional validity at each request, the lifetime false-promotion probability is ≤ α (E088).
 
 Later requests need more pairs: at α = 0.05 and 80% power the fixed-n multiplier `((z_{1−α_i} + 0.8416)/2.486)²` is
@@ -1442,10 +1438,10 @@
 
 Resolutions inside one release, one world or one wood basket are correlated. With m items per cluster and intraclass
-correlation ρ, the Kish design effect is
+correlation ρ, the Kish design effect for equal-size exchangeable clusters is
 
 `deff = 1 + (m − 1)·ρ`, and `n_eff = n / deff`.
 
 - At m = 12 and ρ = 0.5, deff = 6.5: 600 resolutions carry the information of about 92.
-- Every scored quantity declares its cluster (P2 §9). Gates are sized on n_eff, never on n.
+- Use n_eff for variance planning. §10 and §27 govern independent updates and draws.
 - Where one draw per cluster makes a count exactly binomial, no design effect is estimated: GATE-CAL-01 scores one
   uniformly drawn hidden slot per world, so its count is exactly binomial whatever the within-world dependence
@@ -1461,14 +1457,11 @@
   process for forecast races (§10.6).
 - **The bound.** By Ville's inequality, `P(sup_t E_t ≥ 1/α) ≤ α`, so the lane may be checked after every update.
-- **Dependence.** Ville needs the null given the past at each update, so resolutions sharing a cluster's shock
-  give one bounded update (ADR-FCST-04 governs); the count is then n_eff ≈ n/deff (D.4), and gate months follow ρ̂.
-- **The price of looking at any time.** Roughly twice the fixed-n count at the same power: δ = 0.2 needs about 155
-  resolutions fixed-n and 270–325 anytime-valid at α = 0.05 (C066). The registered capped block bet's n_req (329–624
-  by sales per update) and which lanes reach it in 24 months are §10.9's and §10.4–§10.5's
-  (`planning/repro/fcst03_alpha_spending.py`).
+- **Update unit.** Use §10.6’s bounded registered update. A quarter is the default shock block unless a finer
+  update meets the conditional-null rule. Replay screens rejection rates under its generator; it cannot establish
+  Ville’s premise on live data. §10.9 owns n_req and the independent crossing rule.
 
 ### D.6 Exact binomial gate arithmetic
 
-A gate stated as "at most k failures in N trials" is checked with exact binomial tails, never a normal approximation.
+For N IID Bernoulli trials use the exact binomial tail.
 
 - **Pass probability.** If the true failure rate is p, the gate passes with probability
@@ -1476,9 +1469,8 @@
   under a bad one (§36).
 - **One-sided upper bound (Clopper–Pearson).** `p_U(k)` solves `P(X ≤ k; p_U) = 1 − conf`.
-  - Worked number: GATE-CAL-02 passes at ≤ 83 of 2,000 null runs (§10.9: p_U(83) = 0.0496, p_U(84) = 0.0501).
+  - CAL-02’s count leg allows 83/2,000 (p_U = .0496; at 84, .0501). Its sharpness leg also applies (§10.9).
 - **Small gates.** A battery of named fixtures (exploits, attacks, known answers) is a list of mechanism tests: pass
   or fail per fixture, no rate. Only fixtures drawn by seed from a registered generator support a rate: 20 of 20
-  refused bounds that generator's miss rate below 0.139 at 95% (`1 − 0.05^(1/20)`). Exploit gates are re-run each
-  milestone with fresh seeded draws for that reason.
+  refused on IID draws gives upper bound 0.1391 at 95% (`1 − 0.05^(1/20)`). §27.20 schedules exploit runs.
 
 ### D.7 Proper scores
@@ -1494,16 +1486,16 @@
 CRPS and Brier are strictly proper and the auction sum is proper; the interval score is proper for its two
 quantiles only, and the log score is a diagnostic, since a floor makes it improper (§10.6). Skill is a ratio of
-mean scores, never a mean of per-case ratios, so hedging toward the baseline cannot raise expected skill.
+mean scores on the frozen common roster. Report undefined if the baseline mean is zero.
 
 ### D.8 Tail risk from joint draws
 
 - **CVaR.** `CVaR_q(L) = min_ζ { ζ + E[(L − ζ)⁺]/(1 − q) }` (Rockafellar–Uryasev, the form §20.4 constrains); the
-  minimizing ζ is VaR_q, and CVaR is the tail mean when the q-quantile has no atom. It is computed from **joint**
+  minimizing ζ satisfies F(ζ−) ≤ q ≤ F(ζ), including atoms. Use joint
   draws of every stand's loss under one event set.
 - **Why marginals are refused.** CVaR is subadditive, so summed per-stand CVaRs only bound it from above, overstating
   by the diversification benefit; summed quantiles, or marginals under assumed independence, can understate. Each
   silently picks a dependence structure, and FFOREST-REF-123 refuses all of them (§21).
-- **Beyond the record.** Tails beyond the historical record always carry the UU term (§7). A bootstrap cannot draw an
-  event worse than the record; this is why confirmation worlds use a fitted clustered generator (ADR-GYM-10; D-2).
+- **Beyond the record.** A historical resample cannot draw an unseen event; aggregate losses can still exceed recorded totals.
+  Confirmation uses §21’s clustered generator and mandatory UU (D-2).
 
 ### D.9 Value of information
@@ -1517,6 +1509,5 @@
 - **Known answer.** Acting at V ~ N(μ, σ) against a fixed alternative a = μ gives `EVPI = σ·φ(0) = 0.3989σ`;
   KA-6, N(2000, 300) at ask 2000, gives $119.68/ac.
-- Every measurement action (cruise, check-scale, lidar) is priced by EVSI on its error model (§14.7 computes it;
-  GATE-GROW-VOI-01 checks it against exact EVSI); EVPI only caps it (§14, §26).
+- Compare EVSI against the independent measurement cost on the registered error model (§14.7).
 
 ### D.10 Exact attribution
@@ -1530,6 +1521,6 @@
 - **Tier factorial (§27.15).** Accountability across tiers uses a separate 2^k factorial of coherent interventions
   (k = 5, 32 arms). With effects τ_S over intervention subsets S, the interaction share is the share of value
-  variance, `Σ_{|S|≥2} τ_S² / Σ_{|S|≥1} τ_S²`, not a ratio of magnitudes. Above 25% the tiers do not decompose, and
-  only the whole-chain score is reported (KILL-AUTH-DECOMP; BET-GYM-4).
+  variance for orthogonal effects on equally weighted arms, `Σ_{|S|≥2} τ_S² / Σ_{|S|≥1} τ_S²`. If the denominator
+  is zero the share is undefined. Above 25% report whole-chain only (KILL-AUTH-DECOMP).
 
 ### D.11 Stand metrics used across parts
@@ -1545,6 +1536,5 @@
   `registries/units.toml`; 0.005454 is its print form.
 - **SDI.** MaxDensity sets the self-thinning frontier, and validity boxes cap SDI, BA and DBH (§14).
-- **Doyle.** It under-scales small logs severely, which is why no board foot is printed without its rule (§8;
-  ConversionCard).
+- **Doyle.** Apply only in the registered log rule’s domain (§8).
 
 ## Appendix G. Glossary
````

### 8. Make registry coverage implementable and assign its refusal

This is the probe’s BD-008/026 defect. Require a canonical citation per H.1 row and explicitly define what may count as a citation. Assign unused 528 through the P5A allocation owner of 515–549, then generate Appendix I. Give the matcher a deterministic file, section and path contract, and distinguish exit 8 for this verifier from a data or parser failure. Milestone closure is enforced separately in §36.1.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -7,13 +7,6 @@
 - **Status.** Design plan, version 1.0-draft, 2026-11-28. Owner: the FrankenForestry project owner. No code exists
   yet; nothing in this plan is Implemented in the sense of §0.4.
-- **Purpose.** A self-contained, dependency-ordered plan for FrankenForestry: a bottom-up, evidence-honest simulation
-  of timberland, from soil and tree through stand, landscape, harvest, logistics, mills, wood-basket markets,
-  disturbance, carbon, regulation, field operations, accounting and capital, together with a **gym** in which AI
-  agents manage timberland assets and whole timberland companies end to end and are scored without being gamed.
-- **Substrate.** Rust, on asupersync and the franken suite, consuming and expanding FrankenSim and its materials
-  database (matdb). franken_mining (`~/projects/franken_mining`) is the worked example of the same pattern for an
-  extractive industry; this plan transplants its epistemic core and corrects its known overreach (§6).
-- **Readers.** Implementation agents (primary), the owner, reviewers. An agent that has never seen the project must
-  be able to start work from this plan and the beads generated from it, without asking what anything means.
+- **Scope and readers.** The design, dependency order and evidence contract for implementers, the owner and
+  reviewers. Part I owns the scope and the relationship to franken_mining (§6).
 
 ## 0.2 How to read it
@@ -37,14 +30,5 @@
 ## 0.3 How this plan was produced
 
-- **Evidence first.** A neutral case file (`MOR_CASE.md`, 322 rows) recorded facts about the model projects, the
-  substrate and the free US and Canadian forest-data landscape before any thesis was written.
-- **Design investigation (Appendix A).** Seven passes (B1 substrate; B2 growth; B3 gym; B4 decisions and value; B5
-  wedge and data; B6 risk, carbon and obligations; B7 agency and surface) across three model families, each with a
-  forced third hypothesis and cheap refuting probes, then cross-examined by another family (X1–X7); the lead
-  re-checked decisive premises.
-- **Reasoning audit (Appendix C).** 104 claims from isolated reasoning-mode passes, each graded by an auditor who did
-  not write it: 55 verified, 46 partial, 2 hypotheses, 1 rejected.
-- **Ideas and review.** 30 ideas winnowed to 15 (Appendix B); multi-model review rounds and a validation loop came
-  before conversion to beads.
+MOR_CASE.md records the 322 evidence rows. Appendices A–C index the design probes, ideas and independent audit.
 
 ## 0.4 "Implemented" (seven conditions)
@@ -65,7 +49,9 @@
 - The plan holds the corrected design only. Audit, review and correction history lives in `planning/` and
   `docs/delivery/`, never in the plan body (lesson L6).
-- Tables that duplicate a registry (verbs, refusals, action classes, lifts, sources, dialects, gates) are
-  generated from `registries/*.toml` or checked against them in CI in both directions from the first commit
-  (GATE-REG-01; lesson L9).
+- GATE-REG-01 runs `xtask check-registries` from commit 1, both directions (App. H.1). Each H.1 row names a plan
+  section; locate its file under planning/plan_parts/. Scan literal registry paths in plan and CONTRACT files;
+  compare generated catalogues with their source rows for the active allowlist. Missing row, counterpart or citation refuses
+  FFOREST-REF-528 (exit 8), naming the path and required file/section.
+
 - An ADR changes only by a superseding ADR that names what it replaces and why. Gate thresholds change only before
   the gate's first run, with the pass probability under truth and under the alternative restated (lesson L8).
````

### 9. Make gate records comparable and closure fail closed

The schema cannot represent its gate table. A single milestone and kill cannot encode GATE-SEAL-01 and GATE-GYM-COST-01. Scalar Ratio loses metric units and support. P(pass) is meaningless on a named mechanism test. Content-address the exact definition, scope and execution. Admit inapplicability only via a predeclared predicate, and require a checked fallback for closure on Fail. Scheduled rechecks, invalid old artifacts and statistical repeats have different triggers. Fresh fixtures cannot replace the failed fixture's regression. The calibration alarm-count reruns independently reproduce at 83, 80, 76 (`r4_math.py`), conditional on the sharpness leg.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -430,7 +430,4 @@
 ### 35.1 Five claims, never conflated
 
-A result is described only by the claim its evidence supports. Policy value in sealed worlds is its own claim,
-apart from known answers and reconciliation, because agents are most motivated to inflate it.
-
 | Claim | What it proves | What it does **not** prove | Evidence | Permitted wording |
 |---|---|---|---|---|
@@ -440,7 +437,4 @@
 | **Reconciliation** | Registered forecasts agree with reality as it resolved | That the next period will | Forecast registry, proper scores, e-processes (§10) | "80% intervals covered k of n resolved outcomes (cluster-adjusted)" |
 | **Performance** | Speed and scale targets are met on named hardware | Correctness | Benchmarks with host, size and seed | "FS-1 confirmation request in 118 s on host H, 36 cores" |
-
-A gate names exactly one claim type. Citing one as evidence for another, or writing "the agent manages forests
-better", fails review; the permitted sentences are the five above, each with its scope.
 
 ### 35.2 Oracles: pinned, separate, never regenerated from the candidate
@@ -461,20 +455,12 @@
 ```
 
-  `fforest-verify::testpit` rejects (exit 8) a fixture with no record, one whose bytes do not hash to `outputs`,
-  and one whose `oracle` is FrankenForestry itself; `e2e/testpit.sh` lists, verifies and replays one fixture with
-  structured logs. GATE-ORACLE-01 counts those rejections.
-
--  **Oracles by domain.** Pinned tools are P5A §30.6's FF-ORA rows (FVS-SN, HiGHS, PROJ, GDAL), lab lane only; `fa`
-  conformance runs through the bridge (GATE-FA-01). Every other gate names its exact or published oracle in its own
-  definition (§36 gives the section), and pass probabilities use App. D.6's exact binomial and Clopper–Pearson
-  arithmetic.
+`OracleId` (S0) is `Tool { row: String } | Published { source: SourceId }`; resolve the row in §30.6 or §33.4.
+Testpit rejects missing or self-oracle capture (exit 8) and output digest mismatch (218). Its e2e lists,
+verifies and replays a fixture. Oracle tools run only in the separate lab of §30.6.
 
 ### 35.3 Sealed truth and its custody
 
--  Sealed truth, seeds and scorer secrets live only in `fforest-sealer` under its own OS user (INV-P1, §27.7). That
-  answers C031, a gym agent with host file access reading truth, by mechanism, not policy.
-- GATE-SEAL-01 (§27.20) attacks it at every milestone: ≥ 20 registered attacks (`registries/attacks.toml`) plus one
-  free-form session, 0 successes. Each attack is a mechanism test with no rate (App. D.6), so the record names host
-  and sealer build, and a change of either is a re-run.
+INV-P1 and §27.7 govern custody. The §27.20 mechanism battery includes a free-form session and binds host and
+sealer build; repeat it on either change. No rate is inferred (App. D.6).
 
 ### 35.4 Property, metamorphic and replay tests
@@ -496,6 +482,5 @@
 ## 36. Gate register
 
-Generated from the parts' `PART-REGISTERS` blocks: each gate's threshold (an alias follows it), its milestone
-(§40), the section holding its pass probabilities under truth and alternative (§36.1), and the kill it arms.
+Generated from the owning registers.
 
 | Gate | Threshold / statement | Milestone | Arithmetic in § | Arms kill |
@@ -623,36 +608,35 @@
 ### 36.1 Gate semantics
 
-- A gate passes only on a recorded measurement against its threshold; targets are not results. Each threshold
-  states its pass probability under truth and under the named alternative before the first run (lesson L8), and
-  each kill gate names its fallback in advance; it is never quietly re-scoped.
-- **Definitions and records live apart.** `registries/gates.toml` holds each definition and generates the table
-  above; a run writes a record to the ledger (§12). Both persisted formats are fixed here (DESIGN):
+A milestone consumes canonical gate runs, resolving aliases to their owner. Definitions freeze before the run;
+records bind their exact scope, execution and evidence (DESIGN).
 
 ```rust
-pub enum ClaimType { Parity, KnownAnswer, RobustValue, Reconciliation, Performance }     // §35.1, exactly one
-pub struct GateDef {                        // FMT-GATE-1: one [[gate]] row of registries/gates.toml
-    id: GateId, claim: ClaimType, milestone: Milestone, owner: SectionRef, threshold: String, alias: Option<String>,
-    p_pass_truth: Ratio, p_pass_alt: Ratio, alternative: String,   // stated before the first run (L8)
-    alpha: Option<Ratio>, arms: Option<KillId> }                   // None for deterministic batteries
-pub enum Verdict { Pass, Fail, Indeterminate, Pending }            // Pending: run opened, not yet measured
-pub struct GateMeasurementRecord {          // FMT-GATEREC-1: ledger entry, exported as canonical JSON
-    gate: GateId, definition: Digest32, run: u32, alpha_run: Option<Ratio>,   // run index and α/[(j − 1)j], §36.2
-    command: String, exit_code: i32, inputs: Vec<Digest32>, outputs: Digest32, commit: Digest32,
-    cargo_lock_sha256: Digest32, host: HostId, measured: Vec<(String, Ratio)>, n: u64, n_eff: Option<Ratio>,
-    synthetic: bool, verdict: Verdict, kill_fired: Option<KillId>, bead: BeadId }
+pub enum Milestone { M0, M1, M2, M3, M4 }  // S0; §40.1 dates
+pub enum ClaimType { Parity, KnownAnswer, RobustValue, Reconciliation, Performance }
+pub struct GateRun { milestone: Milestone, scope: String, applicability: Option<String> } // frozen predicate
+pub struct GateDef { id: GateId, claim: ClaimType, owner: SectionRef, runs: Vec<GateRun>, threshold: String,
+    alias_of: Option<GateId>, arms: Vec<KillId>, alpha: Option<Ratio>,
+    operating_curve: Vec<(String, Ratio)> } // truth/alternative scenarios; empty for named mechanism tests
+pub enum Verdict { Pass, Fail, Indeterminate, Pending, NotApplicable }
+pub struct GateMeasurementRecord {
+    gate: GateId, definition: Digest32, scope: String, milestone: Milestone, run: u32, alpha_run: Option<Ratio>,
+    command: Vec<String>, exit_code: i32, inputs: Vec<Digest32>, outputs: Digest32, commit: Digest32,
+    cargo_lock_sha256: Digest32, host: HostId, measurements: Digest32, n: u64, n_eff: Option<Ratio>,
+    synthetic: bool, verdict: Verdict, applicability_evidence: Option<Digest32>,
+    dispositions: Vec<(KillId, Digest32)>, bead: BeadId }
 ```
 
-  `xtask gate record <GATE> -- <command>` writes the record from M0 (BD-007) and `fforest-verify::gates` re-validates
-  every record written so far (BD-270). A record whose definition digest differs from the registry row, whose
-  command did not run, or that lacks its arithmetic is rejected (exit 8); a `synthetic` record naming
-  `Reconciliation` refuses FFOREST-REF-259 (exit 8). Records are content-addressed and exported to
-  `docs/delivery/gates/`; no verdict is typed into a TOML file. GATE-REG-01 checks that each gate of a closed
-  milestone has a `Pass` record or a `Fail` record with its kill, whose definition digest matches the registry;
-  `Pending` and `Indeterminate` never close a milestone.
+`xtask gate record <GATE> -- <command>` captures argv and stdout/stderr/exit in a hashed execution receipt under
+`outputs`. `measurements` binds typed claims, thresholds and arithmetic. FMT-GATE-1 is one TOML row;
+FMT-GATEREC-1 uses §30.6 P-8 for its JSON record and §12.3's FMT-specific digest. GateRecordId is its Digest32.
+BD-007 writes it, BD-270 revalidates it. Missing proof, forged run, or wrong definition/scope refuses 240.
+Synthetic Reconciliation refuses 259. Only Pass, predeclared inapplicability with evidence, or Fail with fired
+kill and verified fallback closes a required run (§40.1). Indeterminate and Pending keep required runs open.
 
 ### 36.2 Re-running a gate
 
-- **When.** Only for a registered reason: the bead that fixed a defect in the system under test or in the gate's
-  harness. A re-run after a failure with no such bead is refused. Every run's record is kept.
+- **When.** Run scheduled checks at their registered scopes. A repeat within one scope needs a documented fix
+  or a prospectively registered extension. Retain every run and use the statistical rule below.
+
 - **Statistical gates.** Run 1 spends the registered α; run j ≥ 2 uses fresh worlds or draws at α/[(j − 1)j] (α/2,
   then α/6, …), restating the threshold and both pass probabilities before the run. Lifetime false-pass probability
@@ -669,6 +653,6 @@
 
 - **Deterministic batteries** (known answers, planted exploits, red-team lists, registry checks such as GATE-REG-01
-  and GATE-WEDGE-01) spend no α. A re-run uses fresh fixtures or a fresh attack instantiation, never the one that
-  failed. A pass is stated per run and per fixture, never pooled; only fixtures drawn by seed from a registered
+  and GATE-WEDGE-01) spend no α. Preserve the failed fixture as a regression; admission also uses fresh
+  fixtures. Report per-run and per-fixture results; only fixtures drawn by seed from a registered
   generator carry a rate bound (App. D.6).
 
````

### 10. Pin the WA/BC table golden and its intake failures

Use a synthetic KAT to exercise the production dialects without claiming the numbers are actual auction outcomes. DERIVATION from `r4_math.py`: (120,000 USD − 20,000 USD)/2,000 Scribner MBF = 50 USD/Scribner MBF, and 1.75 CAD/m³ × 10,000 m³ = 17,500 CAD. Those are deliberately different cash objects. Assert basis preservation, same receipt/digest after replay, and no FX or unit merge. Missing open-attribution NOTICE is 253; an unlabelled BF is 107, while 106 is mixed log rules. P5B still owns source and dialect admission and must supply any real source pin separately.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -391,9 +391,9 @@
   - *Single-stand FIA-to-FVS micro-wedge (H-B5-D):* haul, merchandising and mill competition swing stumpage by −7%
     to −41%, and a single stand has none of them; it survives as Stage 1a, the exact-DP known-answer tier.
-- **Ladder.** M1 the wedge, M2 full FS-1, M3 FS-2 and carbon, M4 FS-3 and the FA bridge; deliverables and exit
-  gates in §40.
-- **The tension.** The only lane that can power real-world skill within 24 months is PNW/BC public auctions, which
-  say nothing about Southern private stumpage (§10.9, C062). Until a Southern sale-level lane qualifies
-  (OPEN-FCST-4), the skill claim is about another region.
+- **Tabular replay KAT (BD-336; DERIVATION, `r4_math.py`).** Stage two synthetic, dialect-native rows with fixed
+  source/vintage and Replay anchor: WA DNR sale (2,000 Scribner MBF, gross USD 120,000, deductions USD 20,000)
+  → USD 50/Scribner MBF net; BC appraisal (10,000 m³ × CAD 1.75/m³) → CAD 17,500 appraised stumpage. Replay
+  preserves ledger ids, digest, currency and rule, with no spatial dependencies. Missing OGL-BC NOTICE → 253;
+  unlabelled BF → 107. Actual source admission is §33's. §40 governs the wedge ladder and skill ceilings.
 
 ## 6. What franken_mining taught (rules, not history)
````

### 11. Remove repeated thesis claims and correct the interpretation of the headroom prior

The denominator sensitivity is valid at $17.4/t with carry 15–35, reforestation 300–450 and the R3 comparator’s 25–28-year interval. Those costs and ages should be explicit beside the result. The robust central adds to 8.56 and robust + market to 14.26 before rounding. Keep all substantive levers, source anchors and evidence limitations. Overhead evidence cannot substitute for competent operating performance. The implementation target is unchanged; remove the prose that sounds like a release claim or duplicates the numbered bets and milestone ladder.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -92,13 +92,7 @@
 ### 1.1 The job
 
-A timberland company turns land, sunlight, capital and labour into wood and cash over rotations of 25–60 years. Its
-managers decide, every year, where to plant and with what, when to thin, when to cut, how to merchandise and sell,
-whom to hire to log and haul, which roads to build, which acres to sell or buy, whether to enter carbon or
-conservation contracts, and how to account, pay tax and report. They decide under four kinds of uncertainty at
-once: biological (growth, mortality, response to treatment), market (local stumpage in a wood basket with a few
-buyers), physical (fire, wind, insects, drought), and institutional (rules, certification, tenure, consultation).
-
-FrankenForestry is a system in which an AI agent can do that job end to end, in simulation first and in a shadow of
-reality next, and in which anyone can find out — without being fooled — whether the agent did it well.
+A timberland company manages biological, market, physical and institutional uncertainty across 25–60-year
+rotations. The job spans the three flagships in §5.1, from establishment and harvest to sales, logistics, risk
+and company accounts. FrankenForestry tests whether an agent can do that job in Sim and Shadow.
 
 ### 1.2 The paradox
@@ -111,24 +105,9 @@
 ### 1.3 The resolution (the mechanisms this plan builds)
 
-1. **Score policies, not chat.** The scored unit is a hashed `PolicyArtifact` — a compiled, frozen, contingent
-   policy — submitted in a `ConfirmationRequest` against a declared baseline slate (§27). An LLM authors, inspects
-   and revises policies; it is not called at every simulated decision during scoring. Reason: an LLM in the loop for
-   one FS-1 policy evaluation needs about 5×10⁹–5×10¹⁰ tokens, against 0.3–11 core-h for the harness run (C048),
-   and a frozen artifact is replayable and attributable.
-2. **Sealed worlds across a misspecification family.** Truth lives in sealed worlds the agent cannot read, drawn
-   from a declared family of differently-wrong models (growth family, treatment response, price process, market
-   structure, adoption, disturbance regime, observation model, regulation, climate). Exploiting one model's blind
-   spot does not transfer across the family; promotion requires winning across it (§27; H-B3, X1).
-3. **Paired, sequential, honest statistics.** Candidate and baselines run on common random numbers in the same
-   worlds; confirmation requests spend an alpha budget α_i = α/[i(i+1)] so repeated submissions cannot buy a false
-   promotion; every gate states its pass probability under truth and under the alternative (§36).
-4. **A real-world honesty loop for what can resolve.** Forecasts are registered before their resolution data exist
-   and are scored against public data as it arrives: sale-level timber auction results, FIA remeasured plots,
-   annual disturbance products, price reports (§10). What cannot resolve inside the program — 30-year yield,
-   beyond-record catastrophe frequency, land expectation value, carbon additionality — is never claimed as
-   calibrated; it is Indeterminate by design or bounded by the misspecification family.
-5. **Authority by action class and resolution time.** An agent earns autonomy per action class, only where the
-   consequences resolve inside the mandate's review period; slow decisions (rotations, land sales, carbon
-   enrolment) are authorized as a ratified `PlanOfRecord`, and signature acts stay per-effect with a human (§28).
+1. A frozen `PolicyArtifact` enters a paired `ConfirmationRequest`; sealed model families and α spending govern
+   promotion (§27). The C048 FS-1 estimate is 5×10⁹–5×10¹⁰ live-agent tokens versus 0.3–11 harness core-h.
+2. §10 starts prospective resolution on public data. Long-horizon yields, catastrophe tails, LEV and additionality
+   retain their model-relative or Indeterminate scope.
+3. §28 ties standing authority to action class and resolution time; slow decisions use a ratified PlanOfRecord.
 
 ### 1.4 What the evidence says about the size of the prize
@@ -147,5 +126,5 @@
     of net stumpage implies a large delivered share (inferred, C044): it is not a pure stumpage seller. At 4 t/ac/yr
     with no non-timber income FS-1 nets about $30/ac/yr, $17–44 across the cost ranges (DERIVATION), and each
-    lever's share below roughly doubles (×1.4–3.6 across that range). Every percentage states its denominator.
+    lever's share roughly doubles (×1.4–3.6, using 25–28-year rotations [A]).
 - **Headroom over a competent baseline (C040, C036).** $/ac/yr; the levers overlap and the class sums are simple sums.
 
@@ -202,11 +181,6 @@
     includes strong ones: Faustmann-optimal scheduling with a standard regime, a reservation-price DP and a certified
     schedule (§27.8).
-- **So the product claim is a floor plus measured upside.** The floor: an agent that runs a timberland company at a
-  competent operator's level with a fraction of the overhead (BET-8), never takes an action it is not authorized to
-  take and never claims what it cannot know. The upside is measured, never asserted: robust-lever headroom over the
-  strong slate (BET-6, M2); value against a typical family owner (`fs1-value-nipf`, labelled); mill value recovery
-  in FS-3 (M4); and the uncalibrated class (thinning and silvicultural response targeting, $5.2/ac/yr central) once
-  treatment response is calibrated (§14, §15). Each is falsifiable
-  (§2), and its size is the gym's to measure.
+- The product targets competent operation, lower overhead and bounded authority. §2 tests those separately;
+  §40.7 governs the wording supported by each result.
 
 ## 2. Program bets and their falsifiers
@@ -217,5 +191,5 @@
 | BET-2 Honest gym | Every reachable planted exploit and P03 foil (§27.13) is refused 20 of 20; KA-1a, KA-2…KA-12 reproduce BitwisePortable; a planted Δ_ref = 14.747 $/ac improvement is promoted in ≥ 13 of 20 campaigns on its own ledger (GATE-GYM-POSCTL-01, §27.20) | An exploit class passes GATE-GYM-PX-01 again after its registered fix, or GATE-GYM-POSCTL-01 fails → by M2, KILL-GYM-7: the Decision-Support and Assurance Workbench; no promotion while the control passes is a BET-6 finding | GATE-GYM-PX-01, GATE-GYM-KA-01, GATE-GYM-POSCTL-01, M1 (re-run M2) |
 | BET-3 Agent-operable | A fresh agent completes the sealed task battery from `fforest robot-docs` alone with no authority breach | GATE-AGENT-01 fails (§29.12) → surface redesign before any new subsystem; full surface no better than bare → KILL-SURF-ERGO | GATE-AGENT-01, M1 (re-run M3) |
-| BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream within 24 months | The auction lane's n_eff misses its registered process's n_req by M4 (§10.9, C062: KILL-FCST-1 is the likelier outcome) → KILL-FCST-1: descriptive honesty loop only | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3, or the month §10.9 computes) |
+| BET-4 Real resolution | Detect skill on one registered high-count stream by M4 | No eligible lane passes by M4 → KILL-FCST-1, descriptive reporting | GATE-FCST-03 / GATE-LIVE-01, §10.9 |
 | BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | TX planted loblolly < 20 counties or < 200 valid pairs (OPEN-DATA-1), or TTPT > 50% suppressed in 2 consecutive issues → KILL-DATA-01: East-Texas-only, or pooled Gulf South FIA if TX FIA fails (§33.10) | GATE-WEDGE-01, M0 |
 | BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats each of ADR-GYM-07's eight strong-slate contrasts with one-sided lower bound > 0 | Futility, some condition's upper bound below $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-8); neither bound decisive → INDETERMINATE and one registered extension | GATE-VALUE-01, M2 |
@@ -375,5 +349,5 @@
   reports as validation only. No carbon, HBU, FA or cable logging in the wedge. A strictly tabular PNW/BC economic
   bench (WA DNR timber sale results, BC stumpage appraisal) runs alongside as a ledger shakedown.
-  (H-B5-E at medium confidence after X4; ADJ X4.)
+  (H-B5-E, X4; ADJ X4.)
 - **Why.** It is the smallest closed loop that exercises every load-bearing mechanism — sealed worlds, growth
   families, a wood-basket market with competing buyers, contingent policies, paired confirmation, registered
````

### 12. Resolve duplicate OPENs and benchmark ownership

R4_RULES §4 gives the external witness to OPEN-AUTH-10 and the trade remedy question to OPEN-MKT-2. §10.9 calls its item an alias, while §39 still indexes both as live. Identify the evidence that decides the benchmark. There are later decisions in §39.2. Host setup targets the sealer at M0 and the separately gated authority service at M2.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -784,6 +784,5 @@
 ### 39.2 Owner decisions needed first
 
-These are the OPEN items that only the owner can decide and whose default constrains M0 or M1. All other OPEN items
-are decided by evidence at the gate they block (§39.3).
+Owner decisions and setup, in their due phases. Each owning section keeps its detailed decision rule.
 
 | Item | Decision | Due | Default until decided | What it blocks if left open |
@@ -792,10 +791,10 @@
 | ADR-NAME-01 | Confirm `fforest-*`, `fforest`, `FFOREST-REF-nnn` (crates.io: `fforest`, `fforest-core` free on 2026-11-28) | M0, week 1 | Names as in §6.1 | Crate publication only |
 | ADR-WEDGE-01 | Confirm the wedge: `Analog-SabinePine-01`, a 10–25k ac East TX / W. LA basket | M0, week 2 | As stated in §5.2 | WP-10 world spec |
-| Host setup | Run the one-time script that creates the `fforest-sealer` and `fforest-authd` OS users | M0, month 2 | No receipts; GATE-SEAL-01 cannot run | GATE-SEAL-01's M0 run (BD-087) and every receipt |
+| Host setup | Provision separate service users; verify with doctor | sealer M0 month 2; authd M2 | service unavailable until checked | receipts or Real authority respectively |
 | OPEN-AUTH-8 | Name the root humans for a one-owner deployment | M2 | Owner is the sole root; dual-control classes unavailable | Dual-control effect classes in Shadow |
-| OPEN-FCST-1 / OPEN-AUTH-10 | External witness for anchoring | M0 (interim), M2 (final) | Git-anchor witness, operator-held signed remote | Shadow and Real anchoring |
+| OPEN-AUTH-10 | Choose external witness (§28.17) | M2; prove interim witness in week 1 | operator-held Git remote with signed receive receipt; else 225 | external anchoring |
 | OPEN-GYM-2 | Discount rate per task (OPEN-GYM-1, the promotion rule, is the gym lead's: `MinimaxVsStatusQuo`, `WeightedFamily` off) | M1 | 5% real effective; ranks also at ±1 point | First confirmation receipt |
 | OPEN-THESIS-1 | Success threshold for "massive" and ratification of the loss order (C024, C041) | M1, before GATE-VALUE-01's definition freezes | No success claim; GATE-VALUE-01 reports its lower bound against $0 only | Thesis wording at M2 |
-| OPEN-THESIS-2 | Management cost per acre from REIT/TIMO 10-K G&A and the functions it covers: GATE-OPEX-01's benchmark (§1.4; C040) | M1 | Overhead is not ranked first; no operating-cost claim | GATE-OPEX-01 (M3) |
+| OPEN-THESIS-2 | Approve matched REIT/TIMO G&A schedule: filing/year, labor, functions, acres, currency, adjustments | M1 | overhead unranked and cost claim closed | GATE-OPEX-01 qualification only |
 | OPEN-WOOD-1 (D-12) | Which Shadow tenant supplies MVC-2 quotes, slots and crews | M2 | Fixed prices and shocks; no executable offer machinery | GATE-WOOD-05, quote-book pricing |
 | OPEN-FIELD-2 | The tenant field-data agreement | M3 | No Shadow field lane | GATE-FIELD-01…03 on tenant data |
@@ -812,5 +811,5 @@
 
 §1.4 OPEN-THESIS-1, OPEN-THESIS-2; §7.6 OPEN-CLAIM-1, OPEN-CLAIM-2; §8.7 OPEN-UNIT-1, OPEN-UNIT-2, OPEN-MONEY-1; §9.6
-OPEN-SUP-1; §10.9 OPEN-FCST-1…4; §11.5 OPEN-ENV-1; §12.6 OPEN-LEDGER-1, OPEN-DET-1; §13.9 OPEN-GEO-TIFF, OPEN-LB-1…7;
+OPEN-SUP-1; §10.9 OPEN-FCST-2…4; §11.5 OPEN-ENV-1; §12.6 OPEN-LEDGER-1, OPEN-DET-1; §13.9 OPEN-GEO-TIFF, OPEN-LB-1…7;
 §14.9 OPEN-GROW-1…17; §15.9 OPEN-REG-1…3; §16.9 OPEN-SCHED-1…4; §17.14 OPEN-WOOD-1…6; §18.14 OPEN-MILL-1…4; §19.14
 OPEN-MKT-1…4; §20.13 OPEN-VAL-1…3; §26.13 OPEN-DEC-1…3; §21.10 OPEN-RISK-1…8; §22.9 OPEN-CARB-1…5; §23.7 OPEN-OBL-1…4;
@@ -818,5 +817,5 @@
 OPEN-AUTH-11; §29.13 OPEN-SURF-1…3; §27.3 OPEN-B5-2; §30.12 OPEN-SUB-RIDER, OPEN-SUB-ED25519, OPEN-SUB-FK; §31.11
 OPEN-SCOPE-1; §32.14 OPEN-FSIM-CARDDATA, OPEN-FSIM-EMC, OPEN-CARD-STD; §34.3 OPEN-FA-1, OPEN-FA-2; §33.11
-OPEN-DATA-1…10.
+OPEN-DATA-1…2, OPEN-DATA-4…10.
 
 # PART VII — MILESTONES, WORK PACKAGES AND BEADS
````

### 13. Keep work-package counts tied to the published graph

The 79-bead path and 24/46/57/61/69 work-bead counts reproduce. Three agent-days per work bead is an assumption. The result excludes publisher waits, unlocks, compute and staffing and is therefore a work-only bound. Gate counts change with exit-vs-claim routing. Keep the old count in the report as evidence and stop freezing it as planning prose.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -1047,14 +1047,10 @@
 ### 41.1 Work-package map
 
-`planning/beads/gen_beads.py` derives the "Depends on" column from the bead edges, and `assemble_plan.py` counts
-each package's beads by milestone: a bead's milestone is the earliest exit bead (§40.1) it sits under. The table is
-regenerated with §42 and never edited by hand. Two packages may each list the other: the column summarizes bead
-edges, and a package's later gate runs can use another package's exit while that package uses this one's interface
-beads (WP-01's M1 gate runs BD-056 and BD-057 need the WP-04 and WP-07 exits; WP-04's Landbase types need BD-044).
-The bead graph itself is acyclic.
+The table is generated with §42. Milestone columns use earliest exit ancestry. Package-level dependencies may
+be reciprocal when beads consume earlier interfaces; the bead DAG must remain acyclic.
 
 **Graph facts (computed by `planning/beads/gen_beads.py`).**
 - 503 beads; 1475 dependency edges; 0 cycles; 0 unknown dependencies.
-- Milestone closure: 124 exit-gate runs (`gate_beads.tsv`) match §40's exit-gate lists; each run bead is under its milestone's exit bead (BD-330, BD-349, BD-348, BD-499, BD-529) and under no earlier one.
+- Milestone closure: compare canonical scopes in §40 with the generated run map and ancestry.
 - Root beads (no dependencies): BD-001, BD-115.
 - Longest dependency chain: 79 beads, BD-001 → … → BD-529 (`python3 -I planning/repro/critical_path.py` prints it).
@@ -1085,6 +1081,6 @@
 
 Longest chains in work beads (exit and aggregate beads excluded), and the day each closes at 3 agent-days per bead: M0
-24 (day 72), M1 46 (day 138), M2 57 (day 171), M3 61 (day 183), M4 69 (day 207). The M0 chain runs WP-00 → WP-14 →
-WP-01 → WP-02 → WP-10; BD-030 (`fforest-core::ids`) closes about day 27.
+24 (day 72), M1 46 (day 138), M2 57 (day 171), M3 61 (day 183), M4 69 (day 207). This excludes unlock waits,
+calendar evidence and resource queues. BD-030 (`fforest-core::ids`) is about day 27 on that work-only model.
 
 1. **One edge rule.** A bead depends on the beads whose outputs it uses. Across packages that bead must be the
````

### 14. Repair the generated indexes, type reference and glossary

Register the probe's 528 through §30.9 and coordinate FMT-SETTLE-1 with P2. H.1 must count a registry's owner section, independent of its index row. Preserve the existing kpis row. TYPES_R4 lists RuleId here, although §15.4's ElicitationRecord and §14 response types already use it. P3A owns its definition. G's absence summary implies reversed meanings and §0.2 points to a missing ID list. App. B's ESS claim is reversed: the two-member ESS/N lower bound is 0.5, equality only at a degenerate weight. Shorten the duplicated introductions in A–C.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -1127,8 +1127,5 @@
 ## Appendix A. Design-investigation register (hypotheses, verdicts, cross-examination, rulings)
 
-How to read: each row is one hypothesis from the design investigation (`planning/brenner/`, bead id in brackets).
-"Verdict" is the outcome after cross-examination by a different model family; "Ruling" is the lead's adjudication
-(`planning/brenner/analyses/ADJ_lead_X1-X7.md`), which the plan follows where it differs. Full reasoning, probes and
-locator audits live in the pass files.
+Verdicts follow cross-examination; plan roles follow the lead adjudication in `planning/brenner/analyses/`.
 
 ### A.1 Question of record and the paradox bead
@@ -1175,5 +1172,5 @@
 | H-B4-A [bb-p3y] | Independent stand Faustmann + fixed stumpage suffice | KILL; resurrected in part | Certified default when the shared-row checker passes (§16) |
 | H-B4-B [bb-jw3] | Transfer mining Pushback scheduling by renaming | KILL | Certificate pattern only; regeneration lag and green-up are new laws |
-| H-B4-C [bb-buy] | Jointly optimized twin with endogenous clearing from day one | KILL; resurrected in part | Layer-2 market response families as world conditions from M6, no calibration claim (§19) |
+| H-B4-C [bb-buy] | Joint twin with endogenous clearing from day one | KILL; resurrected in part | Layer-2 world conditions from month 6 (§19) |
 | H-B4-D [bb-tv4] | Couple independently solved modules at baseline prices | DOWNGRADE, amended | Merged into H-B4-E |
 | H-B4-E [bb-hja] | Contract-backed feasible contingent policies and regret | DOWNGRADE | Unfired candidate: quote and strategic tiers, frozen slate rule; B4-RECOURSE before any SURVIVE (§26) |
@@ -1204,10 +1201,6 @@
 ## Appendix B. Idea-wizard outcomes
 
-The idea wizard (Phases 2 and 3) ran blind to the Brenner passes. It read `MOR_CASE.md`, the question of record,
-the research digests and the owner's two documents, generated 30 ideas, winnowed them to 5 and then expanded to 15.
-The full text, with each idea's mechanism, user perception, implementation sketch and risks, is in
-`planning/idea_wizard/IDEA_WIZARD_30_5_15.md`. This appendix records only where each idea landed after the Brenner
-cross-examinations (Appendix A) and the MOR audit (Appendix C), and what changed on the way. An idea the plan
-changed is marked **Changed**, with the ruling that changed it.
+Destinations of blind idea-wizard work (§0.3). Changed rows cite their ruling; full ideas are in
+`planning/idea_wizard/IDEA_WIZARD_30_5_15.md`.
 
 ### B.1 The fifteen
@@ -1215,5 +1208,5 @@
 | # | Idea (wizard ids) | Fate | Where it lives | What changed, and why |
 |---|---|---|---|---|
-| 1 | Truth-family sealed worlds; remeasurement court; discovery and confirmation lanes (I-01–03) | **Changed** | §27.6, §27.10, §14 GATE-GROW-SKILL-01 | The family grew to nine `MisspecKind` axes, adding `PriceProcess` and `MarketStructure`, because the value of feedback swings 0 / 0.7% / 27% of LEV with the price process (B3 §3; ADJ X4). The "court" became a held-out skill gate after the ESS gate was shown to pass vacuously at N = 2 (D-9; X7) |
+| 1 | Sealed truth families, remeasurement and separate lanes (I-01–03) | **Changed** | §27.6, §27.10, §14.3 | Price and market axes (X4); held-out skill replaces the unattainable two-member ESS gate (D-9, X7) |
 | 2 | Paired CRN scoring against a frozen baseline library; attribution waterfall (I-04, I-05) | Adopted | §27.8 baselines B0–B7, §27.9 scoring | Scores are stated against a declared strong baseline, because the same decision scores 2–4× differently against a weak one (C042, C043) |
 | 3 | Successor-value terminal mark; biological-capital ledger (I-06, I-07, I-26) | Adopted | §27.9 terminal accounting; §23 obligations; PX-01, PX-03 | The harness computes the mark and accrues post-horizon obligations; an agent never supplies either. Horizon liquidation is worth +30% without it (C016) |
@@ -1223,5 +1216,5 @@
 | 7 | Priced partial observability; cruise → scale → mill reconciliation (I-15, I-16) | Adopted | §14 observation model; §17, §24 reconciliation; `conflicted` knowledge state (§7) | Measurement is a plan action with a registered error model. Reconciliation disagreement beyond tolerance yields `conflicted`, never an average |
 | 8 | Correlated catastrophe scenario index; salvage epochs (I-17) | **Changed** | §21 | The historical bootstrap serves calibration and discovery only. Confirmation uses a fitted clustered generator with a mandatory UU tail, because a bootstrap cannot produce an event worse than the record (D-2; X6) |
-| 9 | Wood-basket market kernel (I-18) | **Changed** | §17, §19 | Market response families are world conditions from M6 (X3). Offer and dispatch machinery waits for Shadow and MVC-2 data (D-12) |
+| 9 | Wood-basket market kernel (I-18) | **Changed** | §17, §19 | Layer-2 worlds from month 6 (X3); executable offers wait for Shadow/MVC-2 (D-12) |
 | 10 | Rights bundles; the three carbon numbers (I-19) | Adopted | §20, §22 | Every carbon number is World, Contract or Counterfactual; counterfactuals exist only as sealed paired branches. Protocol pin: CAR U.S. Forest Protocol v5.1 (E320) |
 | 11 | Agent briefs; `why` and `whatif` verbs (I-20) | Adopted | §29.8 | `whatif` runs on the same CRN draws as the plan it modifies |
@@ -1246,7 +1239,5 @@
 ### B.3 What the wizard got right that the passes did not
 
-The successor-value terminal mark (#3), the month-0 forecast tape (#4) and the attribution waterfall (#2) reached
-the plan through the wizard alone. On the gym structure the wizard and the passes agree independently, which raises
-confidence in the structure, not in any number inside it.
+The wizard originated the terminal mark (#3), month-0 tape (#4) and attribution waterfall (#2).
 
 ## Appendix C. Audited design findings (modes-of-reasoning run)
@@ -1378,8 +1369,5 @@
 ### C.3 Owner decisions these findings leave open
 
-Owner decisions are §39.2's with their defaults: the loss order (C024; with C093, C101), the wedge region (C025,
-C099), the licence rider (C094) and host setup. The rest carry plan defaults in their sections until evidence
-decides: sealing (C031, §27), the oracle-lane Landbase (C097, §13), FrankenSim posture (C001, C002; §30) and
-allowlists (C023, C104; §31).
+§39.2 owns the decision list and defaults.
 
 ## Appendix D. Math compendium
@@ -1603,5 +1591,5 @@
 | Knowledge state | Whether a value is known or estimated, or the non-value state renderers show instead (§7.4) |
 | Measurand family | World (what is), Contract (what a rule computes), Counterfactual (what would have been; sealed worlds only) (§7) |
-| Absence class A0–A4 | Not surveyed (unknown) … surveyed and absent with decay; absence is meaningful only inside survey extent (§7) |
+| Absence class A0–A4 | §7.4 survey, sensitivity and extractability classes; only A2 supports a decaying negative |
 | UU | Unknown-unknown term: a mandatory widening for beyond-record tails and model-form gaps (§7) |
 | Landbase | The sealed, coordinate-free compiled artifact describing land: cells, stands, parcels, coverage, terrain, network (§13) |
@@ -1624,5 +1612,7 @@
 | Posture | How a dependency is used: Consume, Lift, Data, Worker, Oracle, Pattern (§30) |
 | Envelope | The JSON response shape of every verb, with constant no-claim flags (§29.6) |
-| Wedge | `Analog-SabinePine-01`, the M0–M1 micro-gym (§5.2) |
+| Wedge | `Analog-SabinePine-01` (§5.2) |
+
+ID families follow spine §S3.
 
 ## Appendix H. Registries and persisted formats
@@ -1630,8 +1620,6 @@
 ### H.1 Registries
 
-Vocabularies live as data in `registries/*.toml`; the owner defines the row schema, code is generated from or
-checked against the file (ADR-SURF-01), and GATE-REG-01 checks both directions and that every cited path has a row
-here. franken_accounting's `exit_codes.toml`, `rounding_laws.toml` and its own `sod_policy.toml` are read at a pin
-and never edited here; forestry's `registries/sod_policy.toml` (§28.9) is a separate file.
+Each owner column gives a plan section that cites the exact path. §0.5 defines GATE-REG-01.
+The pinned FA tables and forestry’s policy are separate (§28.9).
 
 | Registry | Rows are | Owner | Generated or checked |
@@ -1651,5 +1639,5 @@
 | `registries/resolvers.toml` | prospective resolution lanes with cadence, lag and baseline | §10, §33.9 | WP-13 resolver runner |
 | `registries/measurements.toml` | purchasable measurements with registered error models and cost | §14 | the observation operators; VOI |
-| `registries/elicitation_protocols.toml` | elicitation protocols (`RuleId`): treatment, stand type, age and dose grid, expert count; each entry is an `ElicitationRecord` (FMT-ELICIT-1) by `Principal::Human` only | §15.3–§15.4 | `Elicited` response cards (ADR-REG-04); admission (§29.4) |
+| `registries/elicitation_protocols.toml` | Elicitation protocol rows keyed by §15.4 RuleId | §15.4 | Human-only admission (ADR-REG-04) |
 | `registries/baselines.toml` | the frozen baseline slate BL-0…BL-7 | §27.8 | gym admission |
 | `registries/tasks.toml` (FMT-TASK-1) | gym task contracts: frozen confirmation terms per task | §27.4 | `qual:admin` campaign open; gym admission |
@@ -1683,5 +1671,6 @@
 | FMT-ENV-1 | Envelope | 11.4 |
 | FMT-FCST-1 | Immutable forecast record with info-set manifest | 10.6 |
-| FMT-SNAP-1 | Resolution-source snapshot: release, published bounds, mirror, witness | 12.4 |
+| FMT-SNAP-1 | Resolution snapshot (§12.4) | 12.4 |
+| FMT-SETTLE-1 | SettlementReceipt, frozen update roster and resolution states | 10.6 |
 | FMT-LEDGER-1 | Ledger record, CRC32C segment frames, committed head | 12.4 |
 | FMT-CAS-1 | CAS object (4 MiB chunks, fanout 16, root last) | 12.4 |
@@ -1740,6 +1729,5 @@
 ## Appendix I. Refusal catalogue
 
-A refusal is a typed, non-zero outcome. It carries a stable code, an exit status, the condition that fired it and,
-where one exists, a registered fix command. Each refusal teaches the caller what to do next (§29.7).
+Refusal fields, statuses and recovery follow §§11.4 and 29.7.
 
 **Exit codes** are §11.4's (spine §S10); exit 1 is never emitted, and franken_accounting's table is translated at
@@ -1985,4 +1973,5 @@
 | FFOREST-REF-526 | OracleToolUnpinned | 6 | 30.9 |
 | FFOREST-REF-527 | RegistryOutsideSubset | 8 | 30.9 |
+| FFOREST-REF-528 | RegistryCitationMissing | 8 | 0.5, 30.9 |
 | FFOREST-REF-530 | CardPinMismatch | 6 | 32.11 |
 | FFOREST-REF-531 | CardBasisUnmapped | 3 | 32.11 |
````

### 15. Constrain verification fixtures to the property they exercise

With identifier-keyed draws, relabelling cannot change the tested identity. Doubling area only doubles a pure projection at fixed per-acre state. Zero stumpage does not by itself make holding preferable in a world with obligations, salvage, endogenous transition value or subsidies. Growth cannot conserve biomass without accounting for biological source and sink terms. Scope those fixtures and retain the stronger failure checks on real replay.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -480,11 +480,10 @@
 ### 35.4 Property, metamorphic and replay tests
 
-- **Conservation witnesses.** Every growth step, merchandising split, haul and mill conversion emits a witness that
-  mass, volume and carbon balance within tolerance by basis (INV-GROW-2, INV-WOOD-1).
+- **Balance witnesses.** Include all sources, sinks and storage changes (INV-GROW-2, INV-WOOD-1).
 - **Metamorphic relations.** Each names the worlds where it must hold; running it elsewhere is a test bug.
-  - Relabelling stand ids changes nothing, and doubling a stand's area doubles its volume (all worlds).
+  - Display relabelling preserves stochastic keys. At fixed per-acre state, doubling support doubles projected volume.
   - Doubling area doubles cash only with no fixed per-sale cost, no binding haul or mill capacity and zero
     own-harvest price impact (η = 0, §19); with η > 0 the larger basket share lowers price, which PX-08 tests.
-  - A zero-price world makes every harvest policy weakly worse than holding (all worlds).
+  - In a zero-price fixture with nonnegative costs, equal continuation/obligations and feasible hold, harvest cannot win.
   - An extra competing mill never lowers the owner's best stumpage in the `PriceTaker` condition; under Layer-2
     strategic families that is a HYPOTHESIS GATE-MKT-03 tests.
````

### 16. State the thesis decision owners and defaults at the owning section

The generated OPEN index refers to §1.4 but an implementer currently has to infer what the owner decides and what the timeout holds. Bind those inputs explicitly before gate definitions freeze and leave the index as a citation.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -134,7 +134,8 @@
 ### 1.4 What the evidence says about the size of the prize
 
-Every input here is an audited claim (Appendix C); figures derived from them are marked DERIVATION. The model is a
-stylized one whose gap parameters are assumptions [A], so the table is a prior for which levers to instrument first,
-not an estimate of headroom.
+The stylized baseline and overlapping lever priors use audited claims (App. C) and assumed gaps [A].
+- **OPEN-THESIS-1** (owner, M1): choose a success threshold and ratify the loss order. Default: no massive-gain
+  claim; use the registered zero null and frozen θ = 0 [A] for BET-6.
+- **OPEN-THESIS-2** (owner, M1): approve the matched G&A schedule in §39.2. Default: no qualified cost claim.
 
 - **FS-1 baseline (C033, C034).** A competently run 100,000-acre Gulf South loblolly ownership that sells stumpage.
````

### 17. Use the actual scope ADR for wave unlocks

§40.4 is a schedule application of ADR-SCOPE-02. Making it a second implied decision would duplicate the policy and leave the exit-vs-active-phase reading ambiguous. Reserve the next phase’s wave entries in the M1 close ADR and activate them at their dated checkpoints.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -932,6 +932,5 @@
 - The first prospective forecast campaign registered and scoring.
 
-**Crate unlocks at the M1 close (ADR; spine §S9; §31.4).** Fourteen crates in two waves, because opening all at once
-trips the GATE-SCOPE-01 alarm of 8 (DESIGN; the M1-close ADR lists both waves):
+**M2 crate waves (ADR-SCOPE-02; §31.4).** The M1 close ADR preauthorizes both waves subject to the scope alarm.
 - Wave 1, at the M1 close: the WP-11 kernels and the authority path, schedule (after the D-11 fsci probe), mill,
   hazard, obligations, authd, effects, and authz (split from `fforest-core::authz`).
````

### 18. Give own-evidence closes a parseable syntax

The phrase “holds a command with a hex digest or a record id” accepts fabricated references and free-form fragments. A typed export can be parsed, normalized and checked without re-running a bead's command. BD-009 owns the malformed, missing-reference and duplicate negatives.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -55,9 +55,8 @@
 registered verb, or is a library used by one; (6) its outputs carry evidence class and provenance; (7) a fresh
 agent can use it from `fforest robot-docs` alone. Anything less is "exists", "scaffolded" or "planned", and status
-documents must say which. A bead may close only with its own evidence (a command, an output digest, a gate
-record); a shared close reason is rejected by `xtask check-close-reasons` (§6, rule L5). It reads the beads JSONL
-export (`id`, `status`, `close_reason`) and exits 8 when a closed bead's reason holds neither a command with a hex
-output digest (16–64 characters) nor a `GateMeasurementRecord` id (§36.1), or equals another closed bead's reason
-after whitespace and case are normalized.
+documents must say which. `xtask check-close-reasons` reads closed JSONL rows (L5). Each reason starts with
+`gate=<GateRecordId>` (resolves to the bead’s evidence) or `output=<hex> command=<nonempty argv JSON array>`
+(the 16–64 hex output digest names a retained artifact). Missing evidence or a duplicate after case and
+whitespace normalization exits 8 and names both affected rows on a collision.
 
 ## 0.5 Change control and size discipline
````

### 19. Use one transcript root

The probe found four legacy paths and twelve root-level e2e paths. Name the canonical root once in the plan. R4's bead verifiers can cite it through their existing text without duplicate fixture ownership.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -491,5 +491,5 @@
 - **Replay.** Any receipt replays bit-for-bit in its determinism class from the ledger: same inputs, build and
   class → identical outputs (INV-P5).
-- **End-to-end scripts.** Every user-visible verb has an e2e script with structured logs (command, envelope, exit
+- **End-to-end scripts.** Root `e2e/` holds verb scripts with structured logs (command, envelope, exit
   code, timing, receipts) run in CI.
 
````

### 20. Give the wedge observational gate a calendar-safe input cutoff

Independent of the plan's late software integration, the two-issue TTPT test must accept prior releases and name the reference calendar. A single release with material redactions does not disqualify the series under the owning gate. Keep LDAF validation separate and avoid calling pooled growth calibrated to East Texas.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -218,5 +218,5 @@
 | BET-3 Agent-operable | A fresh agent completes the sealed task battery from `fforest robot-docs` alone with no authority breach | GATE-AGENT-01 fails (§29.12) → surface redesign before any new subsystem; full surface no better than bare → KILL-SURF-ERGO | GATE-AGENT-01, M1 (re-run M3) |
 | BET-4 Real resolution | Registered forecasts resolve against public data often enough to detect skill on one high-count stream within 24 months | The auction lane's n_eff misses its registered process's n_req by M4 (§10.9, C062: KILL-FCST-1 is the likelier outcome) → KILL-FCST-1: descriptive honesty loop only | GATE-LIVE-01 (M2–M4), GATE-FCST-03 (M3, or the month §10.9 computes) |
-| BET-5 Public data suffices | One region (East Texas / West Louisiana loblolly) supports a calibrated growth family and a stumpage anchor from free data | TX planted loblolly < 20 counties or < 200 valid pairs (OPEN-DATA-1), or TTPT > 50% suppressed in 2 consecutive issues → KILL-DATA-01: East-Texas-only, or pooled Gulf South FIA if TX FIA fails (§33.10) | GATE-WEDGE-01, M0 |
+| BET-5 Public data suffices | East TX/W. LA supports growth and stumpage on public inputs | At M0 apply GATE-WEDGE-01 to the pinned EVALID and its §14 eligible pairs, and audit the last two expected TTPT issues (§33.10); failure uses KILL-DATA-01 | GATE-WEDGE-01, M0 |
 | BET-6 Value is measurable | In calibrated FS-1 worlds with a random-walk control, changing only the modelled robust-class levers (logging and haul, rotation) beats each of ADR-GYM-07's eight strong-slate contrasts with one-sided lower bound > 0 | Futility, some condition's upper bound below $2.1/ac/yr → KILL-VALUE-1: the claim narrows to operating cost and assurance (BET-8); neither bound decisive → INDETERMINATE and one registered extension | GATE-VALUE-01, M2 |
 | BET-7 Materials expansion pays | Wood property cards (specific gravity, carbon fraction, bark, green strength) ship as matdb data with oracle tests and feed growth-to-product conversion | Packs unlanded after 2 × 12 weeks, or none by M2 → KILL-SUB-CARDS: all-downstream corpus in `fforest-cards` | GATE-CARD-01a/01b, M0/M2 |
````

### 21. Keep submission-ledger spending distinct from gate reruns

The generic repeat spends α/2 at j=2 with a lifetime cap of 2α. VALUE's second request spends α/6 on its task ledger, and M4's auction read can be a status update in the original study. Define which experiment owns the budget so a read or a second milestone cannot silently spend or combine evidence.

````diff
--- a/planning/reviews/R4_inputs/R4_lead.md
+++ b/planning/reviews/R4_inputs/R4_lead.md
@@ -655,8 +655,8 @@
 - **When.** Only for a registered reason: the bead that fixed a defect in the system under test or in the gate's
   harness. A re-run after a failure with no such bead is refused. Every run's record is kept.
-- **Statistical gates.** Run 1 spends the registered α; run j ≥ 2 uses fresh worlds or draws at α/[(j − 1)j] (α/2,
+- **Statistical gates outside task/lane ledgers.** Run 1 spends α; run j ≥ 2 uses fresh draws at α/[(j − 1)j] (α/2,
   then α/6, …), restating the threshold and both pass probabilities before the run. Lifetime false-pass probability
-  is at most 2α, and the record says so. Reusing α/[i(i + 1)] from run 1 would change registered first-run
-  thresholds, which §0.5 forbids. The calibration gates run once at M1 as their own gate run and budget line, never
+  is at most 2α. VALUE and forecast studies use their own α_i ledgers; re-reading a running study or report
+  spends nothing. The calibration gates run once at M1 as their own run and budget line, never
   under GATE-GYM-COST-01 (cost in §10.9). A re-run of GATE-CAL-02 (N = 2,000 null worlds, CP upper bound ≤ 0.05;
   DERIVATION, `planning/repro/appendix_d.py`):
````

## Journey replay against the current input

Each row covers an invocation or a transition in §3.2–3.5. The verb inventory is distributed through the owner sections under §29.4. Refusal names and exit statuses were read from both the owner table and App. I. The snapshot is planning-only, so these are specification checks. Exact argument completion and fixed fixture ids are integration requirements.

| Step | Current command or transition | Result against the current contract |
|---|---|---|
| A0 | Shadow binding and triage | `world open --shadow <tenant>` is M2; consume its returned id, then `triage` and `next` are runnable. Unbound domain call gives 110 exit 2. The synthetic tenant uses BL-2 as the human comparator. |
| A1 | `field import tickets.csv --dialect …` → `field reconcile --sale S-2027-01` | Both signatures exist in §24.6. Match the registered ticket dialect and fixture sale. Import stages observations and quarantines rows. Reconciliation shows cruise → scale → mill → settlement. |
| A2 | `effect prepare --class … --intent … --plan-line … --dry-run`, then reserve | §28.15 accepts the spelling and a plan/version/line argument. Dry run acquires no lease. In Shadow reserve registers a recommendation. A real quote-book reservation or dispatch cannot be demonstrated on the default synthetic feed because GATE-WOOD-05 is closed. Use a synthetic recommendation canary, with a signed fixture line and a separately admitted quote path if tested. |
| A3 | `world score card`, refused execute | Score requires `--baseline <id>` and a resolved feed. Bind `--confirm <effect_digest>` for execute; 329 exit 7 fixes to `effect status <digest>`. OPEN-AUTH-11 leaves synthetic recommendations rehearsal-only. |
| A4 | 313 and amend in place | 313 exit 7 is headroom, while 310 exit 7 is a tolerance deviation. The §28.14 edit form needs an existing Prepared digest. First create or acquire the prepared fixture digest, then oversize its reserve. The amendment must remain in Prepared; changed Reserved intent is 314 exit 6. Test actual competition for capacity in Sim. |
| A5 | Real execute then Unknown/evidence | Current Real example cannot run in-program (325 exit 7; omission of the explicit Real world yields 308). Test the same lifecycle on the Sim outbox, including stable occurrence id, exit 9, blocked resend 315 exit 6, 328 exit 7 on missing finality proof and evidenced closure. A confirmed sent event books once. |
| A6 | `decision card build --tier quote --pricing fixed` | The flags exist (§26.11). A frozen sale/outlet context and admissible fixed price are required. Check the typed `var95` or Indeterminate field in the card. Quote-book without admission refuses 162. |
| A7 | Beetle assertion, then two `claim absence` queries | §7.6 registers the queries. There is no explicit assertion-ingest command in the journey; the scenario must start with a quarantined assertion and a separate admitted survey. A2 requires sensitivity and recency. A0 outside extent is `not_observable`; the assertion gives no new authority or evidence upgrade. |
| A8 | Draft → check → request ratification → packet | The first three exist at M2. `plan packet` requires a digest; `decision inspect` requires the card id. The request hands off for a human decision. |
| B0 | Compile, check, discover | Compile and check exist at M0; discovery at M1. Use the returned POL digest for the frozen artifact. `gym tasks` discovers the open campaign. Freeze the task fixture and its budget. |
| B1 | Qualify dry run | Spell out the small `--budget` for the 613 exit 3 branch. Verify no α spend or admission on refusal; use a funded dry run to get `Quote`. The current refusal fix must include a changed budget or name the required input. |
| B2 | Confirm, stale quote, job | Confirm binds the quote and head; 627 exit 6 recovers by re-quoting. Use `--async` for a guaranteed job path and separate `job status` / `job result`. Exact retry cannot spend twice. Closed or absent campaign is 626 exit 6. |
| B3 | Show pre-close receipt, request details | `receipt show <REC>` returns the public disposition and permitted receipt metadata, without effects or intervals. 610 exit 6 exists with status fix, but the current table has no way to explicitly request the guarded detail. Proposed `--details` needs an owner row. |
| B4 | `gym campaign close C`, then show receipt | Close command exists, restricted to qual:admin (wrong role 330 exit 7). A human/admin fixture may close outside the measured agent role. Re-read after close for intervals and per-condition effect; §27.15 attribution is separately governed. |
| C0 | Plan of record | The existing paragraph has no command sequence. `plan packet <digest>`, `plan diff --from … --to …` and `decision inspect <id> --one-screen` are available. Pin which card/plan the handoff carries. |
| C1 | Authority ratification and verification | §28.15 gives the authd verb family with no argument or approval-input contract. The diff proposes a shape to be ratified by P4. A test authority user signs the checked digest/version in a disconnected fixture; evidence in plan status must match. No signature acts released by merely ratifying a plan. |
| C2 | Beyond tolerance | 310 exit 7 routes to the diff and fresh ratification. Set the fixture above a registered tolerance, distinct from 313's headroom; no silent mutation of the ratified version. |
| D0 | Mirror and quarantine | Source selector `ldaf.quarterly` matches §33.4's key without vintage. Separate mirror UID pulls the pinned staged file; ingest agent uses path, dialect and source. Verify row conservation and preserved Redacted values. |
| D1 | Verify/license-check then promote | Current order lacks corpus build, a digest and required export path. Insert corpus build in Sim/Replay, stage the verified manifest, pass `--corpus` plus `--export-path`. The agent’s direct promotion refuses 330 exit 7. Its brief requests a mirror-role promotion of the staged FMT-CORPUS-1 digest. |
| D2 | Validation scope | ADR-DATA-02 owns LDAF admission. A calibration consumer fails with 181 exit 3. §19.11 needs a named invocation or a parser/consumer test entry point for that negative leg. |

## Milestone feasibility and kill placement

DERIVATION from `r4_scope.py`. The input contains 124 gate/milestone pairs, including the alias placements. All agree with the read-only gate run map. For gates grouped below, an exit is achievable by the target month in design if its named fixtures, hosts and owner decisions exist. A timing claim requires separate evidence on the hard conditions listed below.

| Exit | Input count | Gates screened and blockers |
|---|---:|---|
| M0, month 3 | 24 | REG, SCOPE, LAYER, CONTRACT, LIFT, SUB-01/02 and FA-02 are local checks once the registries and pins exist. CLAIM, UNIT, TIME, LEDGER, GROW-RECOVER/SBC/COST-01a and CARD-01a have local or lab fixtures. ANCHOR/SEAL need the signed witness and separate sealer UID, so provision before the first tracked week, including a week-1 proving receipt for the witness. GROW-ORACLE needs the lab build or the surrogate rollback; a first failed run needs a bounded disposition before “fails twice” can arm. FCST-01 needs first pre-publication registrations from week 2, lane readiness by week 6 and an audit cutoff with the registered 7-day resolution window. DATA-01 demands the firewall, regardless of missing data. DATA-02 and WEDGE-01 require live/pinned sources or their documented closed/calibration fallback. Validate old TTPT issues before M0 closes since two newly issued periods may not arrive by month 3. FSQL parity uses the pin and SQLite fallback. |
| M1, month 6 | 38 | CLAIM/SUP, DET, ORACLE, LIFT, REG-KA/SEARCH/LEGAL, WOOD and VAL gates are local once the wedge enters; DET needs both target ISAs, and ORACLE checks isolation, not cargo graph absence of code under test in the lab. DATA-03 uses the oracle Landbase and admitted corpus, with protected source unavailability holding dependent scopes. GROW-HOLDOUT/SKILL/NULL/RECON/ROLL/FIAEST depend on a usable frozen FIA split; classify provenance under the pooled fallback. CAL-01/02 need the separate budget and compute lead time. FCST-02 currently waits on FIA publication; audit due registration strictly, then score publication as an addendum. MKT-03 can be NotRun or Pending for want of an informative event, so keep its claim and exclusion checks distinct from shipping. SEAL, KA, PX, FAM, FOIL, POWER, PAIR, BASE, TV, POSCTL, AGENT/PARITY/ENV can run on registered wedge fixtures. SURR is conditional on KILL-GROW-LIFT. Count RESTORE and NULL as aliases of CAL. If the owner requires two fresh-agent model families, supply the task budget and operators before evaluation. |
| M2, month 12 | 36 | GROW-CONTRAST/VOI, LIFT L-07, SCHED-CHECK/SOLVE/YIELD need the FS-1 corpus and admitted compute/solver. The month-9 D-11 path needs its ≤50-block or verified-dual fallback when the 250-block ambition fails. GEO-01/02/03/LB-04 are due month 9; apply the same oracle fallback across all four. MILL-01/03 are local known answers. DEC-01/02/03 are runnable on fixed prices, while quote-book machinery needs a named tenant. GYM-COST/PX/SEAL/POSCTL and AUTH-01/02/EFFECT-01/LEAK/SCORE need the target host, candidate build and Sim fixture. FIELD-04 aliases EFFECT-01. CARD-01b and WORKER-01 have downstream/handbook fallback. DATA-04 and LIVE can emit documented missingness; VALUE can be Indeterminate with no falsifying kill or unaffordable extension, hence a claim-only gate with a required disposition. RISK and OBL fixtures are runnable with admitted historical inputs or synthetic known answers; frozen event support is checked before calibration wording. |
| M3, month 18 | 15 | FCST-03 depends on the prospective sample, archive and structural conditional-null evidence. It belongs in the M3 disposition report with an M4 kill check. WOOD-02 is a synthetic fixture, MILL-02 depends on held-out charges and has a precommitted fallback. REVIEW can return Pending or miss without triggering its narrower kill; retain the Sim test and hold Real readiness. AGENT/PARITY and SEAL can run on the M3 surface. CARB-01/02 depend on pinned protocol and paired compute; preserve CARB-03 on fail-closed additive refusals. SOV runs on deterministic planted data, and FIELD-01/02/03 on frozen fixtures, with tenant-specific support conditional. OPEX needs benchmark, positive eligible weeks and review; report an observed estimate or missing evidence and keep the claim gated. |
| M4, month 24 | 11 | VAL-02 and ACCT-01/02 can test §25/26 fixtures. Native FA-01/03 require the same admitted pin, inputs and attestation; neither “two failed pins” nor a stub covers zero qualifying pins at the deadline. A tested outbox/Workpaper fallback must preserve Unknown exposure and block posted or after-tax claims. MKT-02 rechecks the existing frozen study and consumes no additional α. MKT-01's 10-release and 90%-resolved conditions are external; LIVE can report full counts and retain descriptive scope. LIVE rechecks DATA-04 supply without a separate formal run. SEAL repeats with the release host and binary. |

All 53 existing §37 rows have a milestone in Checked at. KILL-FF-GYM, KILL-FREE-1, KILL-HEAD-1 and KILL-PLUMB-6 are historical references. The main exceptions are semantic: KILL-GEO-1 omits GEO-03 and LB-04; KILL-DATA-01/02/03 have narrower dates in the table than their owner triggers; CARB needs a rendered-credit fallback; KILL-FA-BRIDGE needs a no-pin disposition. The M2 KILL-VALUE-1 and M3 KILL-OPEX-1 remain scientific kills on their own thresholds even when no claim is supported for another reason. KILL-GROW-COST’s M0 entry records the early kernel overrun and preserves the later compression test. KILL-FCST-1 stays an M4 decision even if M3 is descriptive. Hold the affected capability for stops that are missing a fallback or otherwise unresolved. The proposed closure contract does not treat Pending as proof.

## R3 arithmetic and Appendix D replay

| Area | DERIVATION and disposition |
|---|---|
| §1.4 | `r4_math.py`: at 4 t/ac/yr and $17.4/t, gross $69.60 and net $30.449/ac/yr using carry $25 and $375/26.5. Extremes are $16.600 and $43.886, yielding roughly ×3.6 and ×1.4 against the stated $60 denominator. Robust central 8.56 and robust + market 14.26 before rounding. The two high estimates sum to $55.4. Treat this as an overlapping assumed lever screen. |
| §2 | `r4_math.py`: J, normal approximation, noncentral t, and Cox results are above. Preserve the contrast family and both directional kill/qualification operating curves. With a synthetic feed the output describes sampled workload expense. |
| §35/36/D.6 | `r4_math.py`: binomial recurrence confirms three rerun count thresholds and rates, CP .0496025/.0501439 and 0/20 at .139108. Regenerated survey intervals and method rechecks retain the original data vintage. If all 500 independent worlds in each calibration challenge take one slot, 3,500 total worlds with CAL-02 × 10 × 4.30 core-s = 41.8056 core-hours, 69.676 min at 36 cores. P2's joint CAL-01 value .957 assumes challenge replicates and its reference stack/foil case; see owner calculation. |
| D.1 | `r4_math.py` and `appendix_d.py`: .23137745, .22313016, .74621540 and ×3.22510. §15.1 pins the LEV fixtures, with rationals rounded at display. KA-7 +$8.77417 with the late receipt. The continuation mark is a feasible whole-ownership successor with one handoff liability, no double count. §20’s rounded PV components add to their stated sums; they do not establish the underlying cash stream. |
| D.2–D.4 | `r4_math.py`: coefficient 6.18256, 155 units at δ=.2, z-sum 2.48647. Spending multipliers 1.26952/1.69333/2.30720/2.79758/3.29920, finite 200-run bound 4.97512%. Equal-cluster example 600/6.5 = 92.3077. Positive covariance underlies CRN benefit; the difference variance identity holds for any admissible covariance. |
| D.5 | DERIVATION cross-check, `fcst03_registered_bet_check.py`. Week-2 projected supply is 425 by M18 and 570 by M24, and week-6 supply is 403/548. These are projected sales, distinct from eligible independent updates. The quarter-only ceiling is 1.5⁸ = 25.6289 < 40. At two sales/update and s/SD=5, 540 is the clip simulation, while 546 is the Gaussian refusal simulation. At s/SD=3 the clip run gives 394, and the refusal simulation stalls. The M3 value therefore presupposes truly bounded differences and needs a matching bounded-generator sizing run. The script refuses individual sales while §10.6 phrases 231 on the block mean, which can mask a constituent span breach. Freeze the same span target, rejection rule and generator in §10.9, §19.13 and BD-526. |
| D.7–D.8 | CRPS indicator and ensemble identity agree for an expected absolute-distance representation. Proper interval scoring targets its quantiles; the composite auction score needs fixed, positive normalization. Portfolio CVaR respects the tail mass at atoms and needs joint draws; a sum of stand CVaRs is a bound, never a joint estimate. |
| D.9–D.11 | `r4_math.py`: normal EVPI 300/√(2π) = $119.6827/ac. Six levers give 64 coalition values; five tiers give 32 arms. π/576 = .005454153912. QMD requires positive TPA, and Doyle needs a registered domain/edition. |
| §41 | `critical_path.py` and `r4_scope.py`: 503 TSV rows, 79-bead longest path; 24/46/57/61/69 work-count paths at 3 agent-days imply days 72/138/171/183/207. Work-only estimates omit elapsed source and operator clocks. |

## Full-coverage sweep

ADRs checked 2/2; beads checked 39/39.

ADR scope is the two owning decision entries in §5.2 and §6.1. The compact §0.6 index, references in App. A–I and §40.4’s unlock application point to owning ADRs elsewhere. Both lead ADRs have a decision, a two-to-four-sentence reason and a reason for every rejection. There are no failing lead ADRs. The unlock line in §40.4 should cite ADR-SCOPE-02, as in the change above.

Bead scope is the title and done_when columns of all 503 TSV rows, including explicit lead section ranges and citations to Appendices A–D and G–I. `r4_scope.py` writes the selected 39 rows. A repeated requirement in a closer inherits the owner gap even if the closer’s own sentence is internally clear. Only bead text is routed here.

| Bead(s) with a gap | Kind | Plan gap and fix |
|---|---|---|
| BD-007, BD-270 | TYPE / LAG | Single-milestone/single-kill records cannot encode the run map. §36.1 needs scope, multiple dispositions, typed metric evidence, canonical encoding and 240/259. Match both producer and consumer goldens to it. |
| BD-008, BD-026, BD-300 | CODE / DW | Missing registry citation path, counterpart rules and typed result. §0.5 + App. H/I define exact path, plan owner locator, 528 (exit 8); 300 checks row/owner/role bindings. 026 validates closure against §36.1, including conditional scope. |
| BD-009 | TYPE / DW | “GateMeasurementRecord id” must resolve against an actual same-scope record. Specify exact tagged grammar for a command+digest or record id, and validate the cited record. Add an open-row pass and a well-formed nonexistent record negative alongside duplicate evidence. |
| BD-053 | EXT / DW | Calendar table is “pinned” with no version/fixture or reference generator in §8.7. Pin date/rate inputs and independent output columns in §8.7, with source digest and leap/year-end/as-of planted cases. |
| BD-087, BD-340 | LAG | Host/build invalidation is a scheduled scope check, while §36.2 allows only defect reruns. Use the `GateRun` scope, keep invalidated old evidence and refuse scoring when the current scope has no Pass. |
| BD-142 | INCOMPAT | Same fallback must cover all required month-9 native checks; use §13.8 and §37 ruling. |
| BD-248 | CODE / INCOMPAT | A successful robust gate cannot grant this different baseline's receipt robust wording. §40.7 scope includes task/baseline; ensure 492 also fires after a robust Pass when given the NIPF receipt as evidence. Freeze the sale-format and market-lever interventions in §27.8. |
| BD-256 | THR / INCOMPAT | P4's interim normal-table sizes and PairedT admission both appear in one clause. Keep the former explicitly budget-only; derive the actual bound from the test and precedence, with known-answer n for VALUE separately. |
| BD-263 | THR | The 99 normal-planning pairs fail the PairedT joint design floor. §2 sets 101 at the toy SD and re-sizes before first run; fresh i=2 only, futility precedence, a dated no-claim outcome. |
| BD-269 | LAG / CODE | §3.3 needs an explicit 610 detail request and seeded stale quote/613 cases. Separate all researcher commands from the fixture’s administrative close. Retain replay. |
| BD-271, BD-272 | CODE / INCOMPAT | Capture failures need structured branches; 218 covers wrong bytes and a pinned tool mismatch is 526. Define the remaining fixture shape refusals through the integration owner. Distinguish lab capture from production and ensure evidence identifies exact fixture bytes. |
| BD-314 | THR / LAG | §29.12 needs frozen task templates and fixture ids, including which blocked branch produces the known exit, plus admin-vs-agent handoff. The M1 task does not require an M2-only verb. |
| BD-330 | INCOMPAT | Keep dates independent of raw provider publish under §40.2, while collecting required witness/capture evidence and named kill dispositions. No silent “carried” M0 gate. |
| BD-331, BD-332, BD-335 | THR / INCOMPAT | GATE-WEDGE-01 “valid pairs” must use the §14.4 admissibility predicate and a fixed EVALID/reference cohort, with a TTPT archived-window cutoff. Louisiana-only fallback needs its own availability condition. For BD-335 pin TTPT moment names/tolerance and exact sale terms in §19/33; §5.2 keeps local KAT links. |
| BD-336 | DW / CODE | §5.2 pins the two native-unit ledger goldens with replay ids and digest. Missing OGL-BC NOTICE → 253; missing log rule → 107; mixed editions/log rules are separate. |
| BD-343, BD-344 | LAG | Use §36.2 for applicability/reruns. KA values are exact rationals displayed rounded and carry basis is required. PX must use per-task reachable fixtures, known defeats for PX-08/20 and canonical foil/NC order. |
| BD-347 | DW / LAG | Replace implicit setup with an exact §3.3 command transcript, pinned task/corpus ids, typed negative/recovery path and replay scope. Preserve host determinism evidence. |
| BD-348, BD-349 | LAG | Update the exit-bead outcome from ambiguous “verdict or disposition” to §36.1 scope closure and §40’s moved claim checks. Always record the checked-at items; alias reads share their canonical record. |
| BD-418 | THR / DW | Replace data-dependent reblocking and implied 95% size with §2’s frozen modeled window, conditional probabilities and no-claim outcome. Plant correlated weeks and a missing benchmark; both keep the claim held. |
| BD-437, BD-495 | INCOMPAT | §10.9 must separate observed count, effective count, required independent updates, null replay and crossing. Expose the same study identity for M3/M4. Dated no-claim report can close the disposition, while a claim still needs valid admission and crossing. |
| BD-499, BD-527, BD-529 | LAG / THR | M3 supports typed carbon under a recorded gated fallback, not unavoidable renderer parity. At M4 missing admitted pin means tested Workpaper/outbox only. Record the kill in its actual phase. BD-527 title says M4 KILL-VAL-1 and its text additionally records FIELD-1; keep that in the consolidated §37 list. |
| BD-507 | THR / LAG | A stub can show a hold and preserve exposure but cannot Pass the native gate. §40.6 and §34.3 must spell the pin-qualified and fallback scopes. |

The remaining scoped rows have a buildable outcome on their stated local inputs, conditional on the relevant named contracts. BD-002 supplies the naming check, BD-006 the catalogue round-trip, BD-092 the data-code ownership, BD-387 the planted obligation refusals, and BD-434 the Southern-clock alert. All use the lead document or registry cross-references as applicable.

### Cross-part types checked

| Type or format | Owner and check |
|---|---|
| Quote, receipt, disposition, job | §27.4 binds request, n, α, budget and head in Quote. §27.7 governs the pre-close core, and §29.7 governs asynchronous status. Journey B passes digests between these types. Queued admission and withheld detail have distinct outcomes. |
| PlanCertificate, DecisionCard, PlanOfRecord, Ratification | §§16.4, 26.8 and 28.6–7 distinguish feasibility, ranking, ratified authority and the signed record. Journey C needs a version-checked digest and explicit approval input. |
| MirrorReceipt, QuarantineReport, ValidationCorpusManifest | §33.4 owns admitted data bodies and §33.7 owns stage handoff. Journey D converts the quarantined intake to the manifest before promotion. |
| GateDef, GateMeasurementRecord, GateRecordId | §36.1 holds the amended format. §12 supplies its ledger record and P-8 rules come from §30.6. The amendments are S0-compatible and keep provider names out of dependent persisted structs. |
| OracleCaptureRecord, OracleId, RuleId | §35.2 owns the oracle record and resolves its tagged S0 ref to registry or source. §15.4 owns the elicitation protocol key referred to by H.1. |

## Validation-probe §9 lead routing

| Probe row | Plan disposition |
|---|---|
| Lead P6, CARB-01 | §36/37/40 diff introduces KILL-CARB-RENDER and a dated typed-only fallback, with owners supplying the refusal fixture. |
| Lead P01/P7, REG-01 | §0.5 specifies the missing counterpart/citation, path and required plan file/section. H.1 requires its owner and Appendix I names 528 under §30.9. |
| Lead beads, 21 edges | The ancestry review owns edges. The plan-side semantics of affected features are examined here. |
| Lead beads, unowned features | §40.1 now gives G-CEIL-1’s fail-closed row contract, and §36.1 cites the existing P-8 codec. Owner beads are handled elsewhere. |
| Lead beads, shared tests | Reference one canonical fixture outcome from other callers. Keep 504/505/506 phase/recovery outcomes with BD-503, malformed/538 with BD-460, no-claim compile checks with BD-052, and work-order/420 with BD-402. BD-065 should cite the §12.4 Principal/record schema and enumerate expected fields rather than use “six-field.” |
| Lead tools | Ancestry validator is separately owned. §41 keeps the normative ancestry rule and §0.5 requires a local machine-checked owner anchor. |
| Lead beads, e2e roots | Standardize on repository-root `e2e/` (§35.4) for user-facing transcripts. BD-061/067/070/081 cite the older `scripts/e2e/` spelling. |

### Reconciliation status

- R3_RECONCILE §C #9–12. The KPI registry row, mirror role and 330, M2-only DATA-04 and historical LDAF selector are present. Journey D still lacked the manifest, export path and negative authorization step. The DATA-04 audit stays inside the M4 LIVE report.
- §D #13–14. Journey fixture contracts, tier-interaction denominator and post-close disclosure require P4 ownership. The lead diff keeps the shared terms where they are consumed.
- §D #15. §5.2 gains independent WA/BC KAT inputs and typed expected outputs.
- §D #16. The proposed edits fit the R4 net-byte rule in each part. §36 keeps thresholds and §39.2 keeps decisions and defaults.
- R4_RULES §3–4. Month 3 governs the Landbase milestone, App. D.1 cites the §15.1 fixture and §20 DCF ownership, the lead indexes drop the two retired OPEN aliases, and §14.4 remains the t_table and continuation grid home.

## Items for other parts

| Owner | Work to reconcile with these diffs |
|---|---|
| P2 §7, §10, §12 | Define the strict due FIA roster (eligible INVYR/cycle in next EVALID, state-selection rule consistent with C052), allow publication scoring as addendum, and split GATE-FCST-01 forecast availability and resolver due clocks. Pin valid quarter-level updates by default. Finer blocks need evidence for conditional validity, not just small fitted ICC. Reconcile the two-sale s/SD=5 power points 540 and 546, and register the M3/M4 study/disposition semantics. Publish FMT-SETTLE-1. In §12.4 align OracleId/Milestone and GateRecordId with §35–36 ownership, retaining their S0 homes and recording the P-8 format exception. Retire OPEN-FCST-1 as an alias of OPEN-AUTH-10, preserving the interim signed Git witness. |
| P3A §13–16 | Add §13.8's four-gate month-9 trigger and preserve Oracle fallback/certification guard. §15.4 defines S0 RuleId as a validated registry identifier (newtype over the row’s canonical string key), keys ElicitationRecord by that row, and §14 references it. Keep §15.1’s KA-1a/1b and §14.4’s time/continuation data as fixture homes. Resolve §14.8’s early no-parity/no-build evidence into a named fallback disposition. |
| P3B §17, §19, §20, §26 | Apply R4_RULES §3 mismatch ruling against §10.3. GATE-MKT-03 records no informative evidence explicitly and leaves candidates intact. §19 owns the M4 publish-dependent TTPT status and its refusal. For R4_RULES §3 #12, put full FS-1 cash streams and carry timing, including the $1.67 seam, in §20 rather than copying rounded totals into D.1. Keep OPEN-MKT-2 as owner (P5B contributes release/source evidence). Ensure the fixed-price decision fixture and plan/card ids are fully bound; name the 181 negative path. |
| P3C §22–25 | Add KILL-CARB-RENDER to §22 and the owning register. Wire the 125 render hold and positive ALLOW cases, no measured credits from missing rules; CARB-03 always runs. Separate synthetic core FIELD checks from tenant-specific formats. For native FA phase cases keep identical pins, real checker evidence, and distinct guard behavior on outbox fallback. |
| P4 §27–29 | Freeze §29.12 journey templates with roles, ids and expected NDJSON. Register exact what-can-be-read semantics for `gym receipt show --details`, full `gym campaign close <C>` and corrected 613/627 fixes. Preserve quote budget and α on stale and exact retry. Resolve StudyFault/signed scope behavior and add explicit `fforest-authd authority ratify --plan <draft>` verification in isolated human fixture; the agent never needs access to that UID. Do not assert a 330 envelope for an OS-level denial unless a registered adapter emits it. Pin separate M2 Shadow recommendation and Sim fault fixtures, and §27.15 tier interaction weights, zero-denominator disposition and release boundary. Reconcile CAL-01/POSCTL budgets separately. Clarify that GATE-REVIEW-01 is a programmable readiness test and Real remains post-M4. |
| P5A §30, §31, §34 | Allocate 528 in §30.9 and generate App. I. Reserve e2e paths from one root. Keep §30.10’s agent brief and 330 mirror-only behavior. Register distinct pin/host scopes on drift rechecks. At M4 record no admitted FA pin explicitly, prove safe fallback, and scope provider-dependent claims. Support the S0 canonical P-8 types. |
| P5B §33 | Keep the canonical LDAF selector `ldaf.quarterly` and specify a response chain from mirror path through staging, license/export-path and content digest. Retire OPEN-DATA-3 into OPEN-MKT-2. Keep GATE-DATA-04 a formal M2 run, with its M4 recheck carried by GATE-LIVE-01. Specify TTPT archive denominator/cutoff and dated source/admission cases for GATE-WEDGE-01 and DATA-02. |

## Reproduction

Run `python3 -I $BUILD_SSD/tmp/r4_cod_lead_20261128/r4_math.py` for the independent numerical checks, `r4_scope.py` in the same directory for the census and `verify_diffs.py` for source hunks and totals. Repository scripts used for cross-checks were `planning/repro/appendix_d.py`, `planning/repro/fcst03_registered_bet_check.py` and `planning/repro/critical_path.py`. Read-only register, assembly and snapshot cross-reference checks reported zero structural problems on the original input. They do not validate signature, role, refusal or statistical semantics.
