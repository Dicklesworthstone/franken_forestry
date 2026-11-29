# FrankenForestry: deep review and proposed revisions

**Review date:** November 28, 2026  
**Source:** COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md  
**Source size:** 11,812 lines; 182,283 whitespace-delimited words  
**Source SHA-256:** 12c643a2456ac608974b36df2985983e7c87b9f1a7b795fafc64d5c6142f4005

## Main judgment

Preserve the project's ambition and strengthen the mechanisms that make it useful. The plan already contains a substantial architecture for evidence, simulation, deterministic computation, source lineage, rights, economic decisions and bounded authority. The major remaining risk is that some of its strict checks enforce the wrong mathematical or physical statement, or that a promise in the narrative cannot be implemented by the associated schema or work package.

The most consequential revisions concern statistical certification, growth fitting, ledger fencing, physical conservation, shareholder value, spatial topology and missing biological delivery work. These are not cosmetic edits. Their downstream effects can include false drift alarms, unsupported promotion guarantees, biased growth predictions, impossible mill balances, double-counted wealth, incorrectly certified opening constraints, or a regional flagship without an applicable biological model.

A second group of revisions should increase practical ambition: earlier end-to-end owner decisions, earlier authorized empirical feedback, causal intervention learning, tree-to-product quality, adaptive measurement portfolios, multi-owner coordination, contract design and integrated resilience/finance. The objective is a system that discovers opportunities, creates evidence and captures value while stating precisely which conclusions its evidence supports.

## How to use this review

This is a proposed revision memo, not a rewritten 182,000-word plan. Every detailed finding identifies its original section or line span, explains the failure or limitation, proposes a change, and specifies acceptance cases where useful.

- **A01–A16:** architecture, integration, execution strategy and positive product direction.
- **M01–M20:** mathematics, inference, epistemic contracts, gym and ledger.
- **FS-01–FS-18:** forestry science, spatial semantics, carbon, field systems and ecological extensions.
- **EC-01–EC-25:** economics, mills, markets, accounting, source/data contracts and FrankenAccounting.
- **H01–H13, X1–X4 and AX-01–AX-05:** ambitious capabilities and related specialist elaborations.

Related entries cross-reference one another; these IDs should not be counted as independent defects. For example, A11 and M14 address different aspects of recovery; A13 and FS-14B address the same unlawful-Hold contradiction. Source keys such as S1 are local to the section's bibliography.

**Classification matters.** “Definite defect” means a written formula, invariant, schema or acceptance condition has a counterexample or contradiction. “Gap” means the intended behavior needs an additional contract or implementation step. “Strategic change” is a proposed decision about scope, sequencing or value, not a claim that the existing choice is irrational. “Extension” increases capability. High confidence in a counterexample is distinct from confidence that a proposed complex model will perform well empirically.

## Priority revision map

| Priority | Revision | Why it matters | Detailed entries |
|---|---|---|---|
| Foundation | Replace the drift rank/null contract | Constant unchanged residuals trigger the proposed alarm at observation 20 | M01–M02 |
| Foundation | Qualify or replace paired-t certification | A zero-mean rare-loss contrast can falsely pass with probability about 62.2% at n=475 | M04 |
| Foundation | Correct stable locking, fencing and durable head publication | The commit protocol replaces the same head file whose inode is locked | M10, A11 |
| Foundation | Repair the gate-recorder bootstrap | The recorder consumes codec/ledger implementations downstream of CI that already requires the recorder | A01 |
| Foundation | Fit growth without selecting positive noisy increments | Response-dependent truncation generates apparent growth in a zero-growth population | FS-04–FS-05 |
| Foundation | Use reaction-aware mill conservation | Dry matter and water are not individually conserved chemical species through a recovery furnace | EC-03, EC-08 |
| Foundation | Use actual shareholder cash and consistent objective units | Distributable cash plus NAV can count retained cash twice; money/share cannot be compared with Money | EC-01–EC-02 |
| Foundation | Propagate nonlinear uncertainty correctly | Applying a conversion to a half-width can understate the bound or query outside its valid domain | EC-04, M17–M18 |
| Foundation | Preserve active-footprint connectivity | Exact area and whole-stand adjacency do not certify connected harvest openings | FS-01–FS-03 |
| Foundation | Add FS-2 biological implementation/validation packages | Western/BC model families are described but their delivery dependencies are absent | FS-06 |
| Evidence | Require positive calibration adequacy evidence | Thirty-four blocks with no alarm do not prove calibration within a useful tolerance | M03 |
| Evidence | Separate causal event response from observed before/after signs | Macro shocks and endogenous events can reject the correct market mechanism | EC-06, M06 |
| Evidence | Fix tests whose target differs from the claim | Win frequency, normalized score improvement and raw economic value are different estimands | M05, M08 |
| Numeric | Implement long-horizon exact/certified arithmetic | A routine 5% rational discount denominator exceeds signed i128 by year 29 | M11 |
| Data | Preserve availability clocks and distinguish receipts from capacity | Late-known mill events can leak into replay; historical throughput can erase real spare capacity | EC-05, EC-07 |
| Domain | Correct carbon clocks and accounting edition | CAR liabilities roll with issuance; FASB Topic 818 was issued in May 2026 | FS-11, FS-14C, EC-13 |
| Semantics | Align narrative invariants with executable rows | Legal compliance costs, interior response signs, lawful Hold and FA tax ownership contradict some acceptance wording | FS-13–FS-14, EC-18, A12 |
| Learning | Distinguish individual counterfactuals from identifiable causal effects | The current ceiling can prevent the system from using its own designed trials appropriately | M07, FS-18 |
| Strategy | Make useful decisions, learning and value capture first-class outcomes | Ambition needs affirmative capabilities alongside refusal and audit machinery | A05–A10, H01–H13 |

These priorities are logical dependencies, not an instruction to serialize all work. A useful research slice, design-partner preparation and high-value experiments can progress in parallel with foundation repairs, with their evidence and authority accurately labeled.

## Concrete independently checked examples

| Check | Result | Meaning |
|---|---:|---|
| Declared bead graph | 506 nodes; 1,533 edges; no declared cycle; longest chain 88 nodes | The published graph arithmetic is correct; A01 concerns missing consumed-artifact edges |
| Constant-residual drift fixture | First alarm at 20; E=111.98989219670906 | Demonstrated false alarm under the stated formula |
| Rare-loss null, no loss in 475 draws | 0.999^475 = 0.621737277786189 | A valid null can look overwhelmingly positive to an unsupported t-test |
| 5% discount denominator | 21^29 needs 128 bits; 21^60 needs 264 | Signed i128 is insufficient for the promised exact rational intermediate |
| Wet-to-dry moisture illustration | 0.50±0.05 maps to [0.81818,1.22222] | Transforming the half-width gives 0.05263 instead of the upper excursion 0.22222 |
| Response-band sign | f(0)=f(1)=0.15; f(0.5)=−0.10 | Endpoint agreement does not establish a stable interior sign |
| Positive-only zero-growth measurement | E[Y given Y>0]=0.79788456σ for Y~N(0,σ²) | The fitting filter alone can create positive apparent growth |
| One-period shareholder bridge | Start NAV100, cash10, payout9, end NAV101 → wealth110 | Distributable cash10 + NAV101 incorrectly gives111 |
| FS-1 DCF exact-fraction replay | Totals $73,048,062.3228 and $77,335,004.7690 | The plan's displayed DCF cents are verified |

The moisture mapping is an exact law in the plan, rather than a ConversionCard; EC-04 also supplies a directly admitted curve/table counterexample. The tests above establish specific failures or agreements, not empirical forestry effect sizes.

## What should remain intact

Preserve the separation among Sim, Replay, Shadow and Real; first-availability timestamps; exact basis/type distinctions; protected spatial support; joint realization identities; independent schedule checking; law/rights as feasibility constraints; source lineage and no-lookahead rules; hidden-truth noninterference; terminal obligations; occurrence-level effect identity; Unknown-send reconciliation; and the deliberate separation of consumed libraries, lifts, workers and external oracles.

The review also confirmed important qualifications already present:

- The plan does not claim that a synthetic mill result is a measured actual-mill result.
- It already includes observation-model misspecification and strong nonanticipativity tests.
- It explicitly acknowledges overhead uncertainty, uncalibrated treatment responses and Cox's approximate coverage behavior.
- M0 already contains prospective public-data work, and real-tenant Shadow has a conditional agreement path.
- The three-days-per-work-bead schedule calculation expressly excludes calendar evidence, waits and queues.
- Existing VOI, treatment cards, stem-to-board optimization, sale formats and real-options machinery are foundations for several proposed extensions.
- Requiring demonstrated feature benefit before production adoption can be a reasonable policy. The proposed change is to preserve valuable research options and distinguish the evidentiary states explicitly.
- The apparent WOOD admission/dispatch cross-reference cycle is not a demonstrated formal cycle once its beads are read together.

## Recommended first revision batch

1. Amend the core laws and schemas: statistical contracts, stable ledger locking, exact/certified arithmetic, reactive material balances, shareholder objective, topology, observation/censoring protocols and source availability.
2. Correct all corresponding beads and known-answer fixtures in the same revision; otherwise the tests will enforce the old error.
3. Add the actual producer/consumer dependency edges and FS-2 biological packages, then regenerate graph and schedule reports.
4. Update dated source/accounting/protocol registers and resolve unavailable pins using full immutable references or archived exact bytes.
5. Add a useful end-to-end owner comparison and an earlier authorized data/learning track, preserving the existing evidence and action boundaries.
6. Start the most promising ambition expansions as explicit research programs with measurable value paths, beginning with learning, quality, sensing, contract capture and cooperative scale.

## Reading map

- [Part I: Architecture, execution, and increased ambition](#part-i-architecture-execution-and-increased-ambition)
- [Part II: Mathematical and evidence contracts](#part-ii-mathematical-and-evidence-contracts)
- [Part III: Forestry science and spatial systems](#part-iii-forestry-science-and-spatial-systems)
- [Part IV: Economics, mills, markets, accounting, and data](#part-iv-economics-mills-markets-accounting-and-data)
- [Appendix: Audit coverage and validation limits](#appendix-audit-coverage-and-validation-limits)

## Part I: Architecture, execution, and increased ambition

### A01 — The formal work graph is correct, but its artifact dependencies contain a bootstrap cycle

**Classification:** definite specification contradiction; Critical; very high confidence. **Locations:** §§0.4, 30.6, 36.1, 41–42; BD-007, BD-021, BD-030, BD-058, BD-060.

Independent parsing reproduced 506 unique beads, 1,533 declared dependency edges, no missing references, no duplicate identifiers, no declared cycle and an 88-bead longest path. The published graph arithmetic is therefore a verified strength. The substantive issue is that some consumed artifacts are omitted from those edges.

BD-007 must execute a command and append a P-8 canonical-JSON FMT-GATEREC-1 **ledger entry**. BD-058 implements that codec and depends on BD-030. BD-060 implements the ledger and also depends on BD-030. BD-030 depends on BD-021, which requires BD-007. The consumed-artifact chain is BD-007 → BD-058/BD-060 → BD-030 → BD-021 → BD-007. An independent second review confirmed this. The output-digest close-reason alternative does not implement the gate writer's required result. The forecast-only bootstrap NDJSON exception does not waive this gate requirement.

**Revision:** Introduce a genuinely minimal bootstrap substrate upstream of the gate recorder: primitive digests/IDs, canonical bytes and a durable append-only receipt journal. Either this is the actual small core later reused, or it is an explicitly lower-authority bootstrap journal with a deterministic, validated import into the final ledger. Do not synthesize historical passes during import. Split checker construction from requiring all checkers on the earliest commit. Add produced-artifact/consumed-artifact declarations and derive the implementation dependency graph from them, retaining manual scheduling edges separately.

**Acceptance:** A clean checkout can execute the listed bootstrap order without preinstalled unpublished code, retrospective edits or fabricated receipts. The graph checker must reject a fixture where a gate recorder consumes a codec downstream of the gate. Update the critical-path calculation after this repair; the existing 88-node result remains correct for the old declared graph.

### A02 — Separate tooling names from product names and make the runner contract explicit

**Classification:** definite naming-rule inconsistency plus integration clarification; Medium; high confidence. **Locations:** BD-002, BD-021, §§29–31.

BD-002 rejects every crate lacking the fforest- prefix and every binary other than fforest, fforest-sealer, fforestd or fforest-authd. Yet xtask is the mandatory orchestration binary, and later closures have their own MCP/worker executables. A literal implementation rejects required project infrastructure unless unstated exemptions are invented.

**Revision:** Generate allowed package and binary names from an explicit closure-aware registry that distinguishes product crates, tooling and external workers. Make xtask's exception explicit, or name its package fforest-xtask while allowing its xtask binary. Check configured closures and milestones against the same registry. Add the user's dsr execution convention directly: required build, validation and release receipts are produced through the designated dsr workflow; do not create GitHub Actions workflows by default. The current plan says CI/every PR but does not commit to GitHub Actions, so this is a missing implementation choice rather than a finding that it already violates that preference.

**Acceptance:** Every required executable passes its intended milestone's name check; an unauthorized executable fails. A locally and remotely invoked dsr check yields a receipt bound to the exact candidate revision and commands. The no-GitHub-Actions preference is an explicit project instruction.

### A03 — Two essential source pins were not retrievable; resolve provenance before declaring admission

**Classification:** verification gap; High; high confidence about the observed retrieval result, not about the cause. **Locations:** §§30, 32; the FF-FA/FrankenSim stack rows.

The GitHub connector returned “No commit found” for the plan's FrankenSim f2cc89fb85 and FrankenAccounting b91345bc pins. Other references in those repositories were accessible. This could reflect unpublished local commits, moved history, an incorrect repository/ref, or an access limitation. It is not evidence that the projects or commits were fabricated.

Accessible references confirm useful parts of the plan: asupersync's d6364ac476b manifest is version 0.7.0 and has the explicit slim-runtime-profile; FrankenSim's inspected current source has the atmosphere roughness/displacement limits that motivate the plan's local canopy treatment; FrankenAccounting's inspected current source has external-subledger commands and explicitly unimplemented consolidation adjustments, consistent with using a forestry-owned adapter/fallback.

**Revision:** For each consumed pin, retain the full immutable commit hash, source tree/blob digests, license bytes, selected feature/target manifest and any required exported snapshot. An inaccessible pin remains Unverified until those exact bytes are available. Replacing it with current main is a deliberate repin with the declared gates, never an implicit substitution.

**Acceptance:** On a fresh machine, the exact admitted closure can be reconstructed from retained immutable bytes. All origin files used for lifts are present and their digests match. A fake or unavailable abbreviated ref fails admission without a false “verified at pin” statement.

**Inspected source references:**

- [source](https://github.com/Dicklesworthstone/asupersync/blob/d6364ac476b/Cargo.toml)
- [source](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/crates/fs-atmo/src/lib.rs)
- [source](https://github.com/Dicklesworthstone/frankensim/blob/986403454878a41ae315d4b88664c863264c00d8/AGENTS.md)
- FrankenAccounting source details and immutable reference are in the economics review.

### A04 — Preserve the selected-feature closure discipline and make admission an executable vertical slice

**Classification:** strengthening an existing good design; High operational value; high confidence. **Locations:** §§30–32, GATE-SUB-01.

The plan correctly anticipates feature unification, separate workspaces, runtime identity collisions and accidental sibling-type persistence. Preserve those choices. A repository's complete Cargo.lock or its conformance workspace is not its production closure. For example, the inspected frankenscipy v0.5.1 fsci-conformance manifest depends on asupersync and ftui, while fsci-runtime's manifest does not. That alone does not prove either package is admissible or inadmissible in the proposed target.

**Revision:** Admission should build the smallest real forestry workload that consumes the needed APIs, with precisely selected targets, features, Rust toolchain and closure boundaries. Produce both the resolved package/feature graph and measured compile/runtime/resource evidence. Repeat for production, test, ingest and worker configurations where they differ. Preserve the rule that default-features=false is insufficient if another edge re-enables a forbidden feature. Scope unsafe-code assertions precisely: safe local kernels and reviewed safe APIs do not imply that operating-system implementations or every dependency are free of unsafe internals.

**Acceptance:** A deliberately feature-unifying edge is caught before release. An irrelevant conformance-only dependency does not falsely reject production. A clean worker boundary cannot import host runtime handles or persisted sibling-owned types. No receipt claims a successfully compiled closure from metadata inspection alone.

**Primary documentation:** Cargo feature unification and resolver behavior: [source](https://doc.rust-lang.org/cargo/reference/features.html) and [source](https://doc.rust-lang.org/cargo/reference/resolver.html).

### A05 — Change the decision charter so the architecture serves the owner's upside

**Classification:** strategic misalignment, not a mathematical defect; Critical to product direction; high confidence. **Location:** §1.4, OPEN-THESIS-1.

The plan explicitly places “missing the real upside” last in the lead's loss order and acknowledges that the owner's stated goals correspond to that item. That ordering is consequential: it motivates minimax promotion, narrow claim ceilings and delayed real-world operation. The user's instruction for this review calls for preserving and increasing ambition. I recommend elevating the owner's actual value-creation goal in this charter. That instruction does not by itself specify risk aversion or authorize relaxing a legal, confidentiality or evidentiary constraint; those remain explicit decision inputs.

**Proposed replacement charter:**

> Maximize durable, owner-captured economic value, including the improvement in future decisions from learning, subject to explicit legal, contractual, ecological, liquidity and authority constraints. Count learning value once; an adaptive economic objective may already include it. Evidence requirements scale with the consequence and reversibility of the decision. Uncertainty must be represented, tested and reduced where valuable; it does not by itself erase an opportunity. The system must discover, compare and develop high-upside options as well as reject unsupported claims. Every major guard or architecture constraint must state the failure it prevents and the useful capability it enables.

This does not mean weakening conservation, inventing causal evidence or allowing unbounded actions. It means that controls become part of a decision system with a positive objective. Separate owner risk preferences, nonnegotiable constraints and statistical evidentiary claims instead of treating a single conservative family selector as all three.

**Acceptance:** Each milestone demonstrates at least one valuable affirmative decision or learning action, not merely valid refusals. Decision cards show gross modeled opportunity, owner-captured opportunity, implementation cost, downside, evidence class and the highest-value next experiment. The charter supports both robust default operation and budgeted exploratory policies with explicit authority.

### A06 — Insufficient evidence, equivalence and harmfulness must have different consequences

**Classification:** decision-policy ambiguity and potential loss of research option value; High; high confidence. **Locations:** §29.12 KILL-SURF-ERGO, §37, milestone closure.

KILL-SURF-ERGO strips features when the 95% lower bound versus bare is at or below zero. That includes a useful feature with a wide confidence interval. Requiring positive evidence before production adoption can be a coherent complexity/cost policy, and the plan says to strip unearned features rather than explicitly declaring them useless. The risk is that withholding production adoption also ends a promising research path without valuing further information. Other kills similarly combine mathematical failure, missing data, weak power, engineering cost and lack of incremental value; these deserve different research and deployment consequences.

**Revision:** Use at least ConfirmedUseful, ConfirmedHarmful, PracticallyEquivalent, InsufficientEvidence, BlockedByData and InvalidMechanism. State a material effect threshold and test equivalence or futility when that is the intended decision. InvalidMechanism blocks dependent assurance immediately. InsufficientEvidence selects another experiment, lowers the supported claim, or parks an expensive branch with an explicit re-entry condition. A research branch can survive without a production entitlement. Record the cost of more evidence and the option value of preserving the branch.

**Acceptance:** The same positive point estimate with tight versus wide intervals receives different conclusions; a wide interval spanning zero does not become “no benefit.” A correctly designed equivalence result can justify removing overhead. Re-entry requires new evidence or a changed mechanism, not relabeling the same failed result.

### A07 — Add an early useful vertical slice without waiting for the full assurance perimeter

**Classification:** strategic execution improvement; High; high confidence. **Locations:** §§40–42.

M0 expressly emphasizes a machine that refuses before it models a forest. That is a legitimate foundational objective, and M0 already has useful growth/oracle/data work. It would be inaccurate to say it forbids all useful early output. The risk is that infrastructure completeness and a large number of planted-negative checks become the visible definition of progress while economic interactions remain untested.

**Revision:** Add a parallel, explicitly unqualified end-to-end research slice: one authorized stand/ownership snapshot, one plausible treatment alternative, one lawful harvest/destination choice, one cash-flow comparison, one uncertainty analysis and one readable owner decision card. It consumes the emerging core but cannot acquire production authority simply by existing. Capture a real user's reasons for accepting or rejecting its recommendation. Expand this slice continuously while the shipping gates close. Preserve all required authority and evidence gates for qualified claims and external effects.

**Acceptance:** The first useful slice surfaces a nontrivial economic decision and can trace the dominant assumptions to source records. It has a positive known-answer fixture and an independent comparison, not only refusal fixtures. Its evidence status is obvious. It survives migration into the qualified path without a second incompatible implementation.

### A08 — Begin authorized data partnership and empirical learning before the late milestones

**Classification:** strategic sequencing improvement; High; high confidence. **Locations:** §§27–28, 33–34, 40.

A sealed synthetic world is essential for controlled evaluation, but passing it does not demonstrate external validity. The plan is careful about that distinction and already starts prospective public-data streams in M0, names a tenant-data agreement path at M2, and permits real-tenant Shadow after an agreement. Preserve those paths. Keeping real action authority closed through M4 and concentrating intervention pilots after that point nevertheless postpones feedback on feasible actions, decision latency, operator costs, measurement quality and value capture.

**Revision:** Start the partnership/data-rights/measurement-design work in parallel with M0. Admit authorized real-source data to read-only Shadow when its specific security and terms gates pass. Separate “real source data,” “a claim about real outcomes,” and “authority to execute a real action”; they should have different eligibility decisions. Allow narrowly scoped, reversible empirical trials when their capability-specific evidence and authority gates pass, without granting broad autonomous operation. Treat this as a proposed change in project policy, not a claim that the current closed-Real rule is logically inconsistent.

**Acceptance:** A design partner can inspect an actionable comparison before M4; source availability, data terms and no-lookahead behavior remain enforced. A field pilot has registered treatment, estimand, assignment, interference model, stopping rule, loss budget and operator approvals. A synthetic result never gets relabeled as realized value.

### A09 — Refine milestone-wide unlocks and work-only duration arithmetic

**Classification:** execution-model weakness; Medium/High; high confidence. **Locations:** §§31, 40–42.

The plan's exact dependency graph is valuable, and §41.2 explicitly labels its three-agent-days-per-work-bead arithmetic as excluding unlock waits, calendar evidence and resource queues. Extend that qualified calculation into a schedule model using uncertain task durations, integration rework, access lead times, specialists and shared resources. The existing allowlists are milestone- and owner-amendment-based, not literal minimum-elapsed-time locks. The opportunity is to admit independently ready capabilities through a more systematic amendment path. Crate caps remain workload-management policies rather than universal architectural limits.

**Revision:** Retain small shipping closures and measured integration cost, while defining a separate experimental workspace policy that cannot leak into release authority. Use capability gates to admit production features; keep dates as forecasts and decision review points. Assign uncertain durations and resource classes to beads, update them from actual completion evidence, and simulate schedule distributions including integration queues. Declare which prerequisites are epistemic, legal, technical or merely sequencing preferences. Reconcile “eight active crates” wording with the implemented ninth-crate warning that exits zero.

**Acceptance:** The schedule reports a range and critical resource bottlenecks, not only a deterministic path. Accelerating independent research does not require pretending the whole milestone passed. A late data agreement is visible as a schedule risk rather than hidden in a coding bead. The product never silently consumes an unadmitted experimental crate.

### A10 — Real-value measurement must distinguish surplus creation from surplus capture

**Classification:** essential economic design clarification; High; high confidence. **Locations:** §1.4 FS-1, §§17–20, §27 value gates.

The FS-1 owner sells stumpage and starts with theta=0. Better trucking, recovery or destination matching may create substantial value without transferring that value to the stumpage seller. The plan recognizes this in several places. The revision should make it the organizing principle of the headroom model and experiments: technology can create more total supply-chain surplus than the owner can capture under an unchanged contract.

**Revision:** Give each lever a value bridge against an explicit baseline: physical change → total surplus → contract allocation → owner receipts/costs → implementation, transaction and incremental financing/working-capital costs → risk-adjusted incremental owner value. Delivered sales and integration can add inventory exposure, counterparty risk and fixed costs while improving capture. Model credible mechanisms for capture: delivered-sale capability, competitive bidding, quality revelation, contingent prices, enforceable sharing contracts, mill partnerships or integration. Track distributional effects among landowner, logger, hauler, mill and buyer rather than treating transfer price as new total value.

**Acceptance:** A pure haul-cost reduction with quantity, payment timing, completion/default risk, residual damage, owner obligations, price and sharing all fixed has zero direct owner-cash benefit under the fixed stumpage contract. The same physical improvement can have positive captured value under an appropriately specified delivered or sharing contract. Headroom totals exclude overlapping channels and separate capture assumptions from biological or engineering evidence.

### A11 — Disaster recovery must preserve authority history as well as bytes

**Classification:** operational omission/strengthening; High; high confidence. **Locations:** §§12, 28; complements M14.

The append-only ledger, deterministic replay, retained anchors, effect occurrence IDs and Unknown-send state are strong. An offsite timestamp or witness proves a commitment existed; it is not a backup of its transitive content and keys. A restored machine can be cryptographically consistent at an old anchor and still be unsafe if newer actions, alpha spending or revocations were lost.

**Revision:** Define recovery of the full authority state: ledger/CAS roots, source exports, schemas and executors, credentials/key epochs, revocation history, outstanding reservations, outbox Unknown states and inference/error-budget ledgers. On rollback to an older backup, require reconciliation of external effects and newer witnesses before resuming writes. Preserve the occurrence identity of pending effects; do not create new IDs to get around uncertainty. Define explicit permanent-archive versus erasable-payload policies across long carbon and ownership horizons.

**Acceptance:** A clean-host restore after the loss of the primary disk cannot resend an already executed action, restore a revoked credential or reset a consumed alpha budget. Replay of a much older format is either supported by retained readers or explicitly reported unavailable. A witness with missing CAS objects never passes full restoration.

### A12 — Compile the repeated plan contracts from one authoritative model

**Classification:** architecture extension responding to demonstrated contradictions; High value; high confidence. **Locations:** §0.5, §§29–31, 35–36, 39–42, Appendices H–I.

The plan already has bidirectional registry checks. That catches missing rows and dangling identifiers, but does not guarantee consistency among a narrative invariant, DTO, bead done-when condition and acceptance test. Demonstrated examples include legal costs versus objectives, response-band endpoints, baseline competence, hold columns, after-tax lines from FA and gate bootstrap.

**Revision:** Extend the registry mechanism into a typed specification compiler. For each capability store its inputs/outputs, authority, produced/consumed artifacts, semantics, mathematical assumptions, gating predicate, failure states and evidence requirements. Generate the public command schema, basic reference documentation, bead acceptance skeleton and traceability matrix. Preserve explanatory prose and independently authored oracles; do not generate expected answers from the same algorithm being tested. Add lints for “requires absent field,” contradictory allowable states and hidden dependency edges. Resolve the indexed but undefined OPEN-SUB-ED25519 item.

**Acceptance:** Changing the owner of tax computation updates both the runtime contract and bead wording; a missing DTO field fails the spec check. A gate consuming an unavailable codec introduces a detectable cycle. Two independently implemented known-answer fixtures remain independent after documentation generation.

### A13 — A lawful action slate needs feasible alternatives or an explicit infeasibility result

**Classification:** cross-cutting decision invariant; High; high confidence. **Locations:** §23 and BD-352; also science finding.

If law, contract or damage mitigation requires action, doing nothing may be infeasible. The desire to compare against Hold should not create a column that the system simultaneously declares illegal. Conversely, if no feasible candidate is enumerated, “all refused” is not a complete operational plan.

**Revision:** Separate the counterfactual reference baseline from the set of executable feasible actions. Allow an infeasible Hold only as a clearly labeled analytical comparator. For operational decisions, build a lawful baseline/minimum-compliance action and a feasibility-restoration workflow that explains which requirements conflict, which consents or resources could resolve them, and the earliest necessary deadline. A solver should expose infeasibility certificates and minimal conflicting constraint sets where feasible.

**Acceptance:** A mandatory regeneration or remediation case offers a lawful response, rejects operational Hold and may still show the economic opportunity cost of the mandate. An infeasible problem yields available repair/escalation options or an explicit irreducible-infeasibility certificate, unmet obligations, deadlines and residual risks. Do not invent a lawful fallback when none exists.

### A14 — Use proof of decision robustness to avoid unnecessarily degrading every useful conclusion

**Classification:** ambition-increasing epistemic extension; High value; high confidence. **Locations:** §§7–10, §§15–16; complements M17–M18 and X3.

The weakest-input rule is useful provenance hygiene. Yet uncertainty in an input does not always imply uncertainty in a decision contrast. If both alternatives include the same unknown land-value term, that term may cancel exactly. If a weakly known cost can vary widely but cannot change the ordering, the decision can be robust even though the total value remains poorly known.

**Revision:** Add certified cancellation, dominance, sensitivity and irrelevance transforms. Preserve the original provenance and uncertainty of each total. A stronger conclusion about the contrast requires a checked proof that the uncertain component cancels or lies within a region unable to flip the choice. Extend FlipMargin from one-variable perturbations to joint, dependent perturbations and feasible model families. Distinguish robust action choice from calibrated probability or accurately measured dollar effect.

**Acceptance:** Two uncertain totals can produce an exact difference when symbolic dependencies cancel; independently uncertain terms cannot be canceled just because their numerical values happen to match. A correlated joint perturbation can overturn a conclusion that individual one-at-a-time sensitivities falsely certify.

### A15 — Expand independent verification beyond happy-path numerical agreement

**Classification:** assurance improvement; High; high confidence. **Locations:** §§27, 35–36.

The plan contains unusually substantial known-answer, oracle and planted-negative tests. Preserve them. The newly demonstrated errors share a pattern: each passes a plausible example while failing the claimed general contract. Continuous Gaussian residuals do not test ties; smooth small losses do not test catastrophic tails; endpoint examples do not prove an interior bound; a same-process test may not expose lock-inode replacement.

**Revision:** Maintain an independent counterexample-search program over the actual contract space. Search discrete and continuous distributions, shared calibration shocks, rare liabilities, adversarial operation ordering, resource extremes, disconnected geometries, exact rounding ties and metadata-loss paths. Minimize each discovered failure into a stable fixture. Track coverage by mathematical assumptions and operational failure mode, not only test count or random-seed count.

**Acceptance:** The precise drift, rare-loss, moisture, response-band and stale-writer examples in this review become named regression fixtures. A new assurance claim includes its admissible-domain statement and an independently reviewed test or proof. A large count of generated examples is never presented as proof of an unsupported universal assertion.

### A16 — Preserve the best design choices and avoid “fixes” that create regressions

**Classification:** verified strengths and review boundaries.

Keep the strict separation of Sim, Replay, Shadow and Real; the source-versus-available-time distinction; hidden-state noninterference tests; logically keyed common random numbers; finite task/error budgets; synthetic-versus-real labeling; law and rights as feasible-set constraints; terminal obligations; owner-specific accounting; per-effect occurrence IDs and Unknown-send reconciliation; and explicit capture-versus-consume-versus-worker-versus-oracle integration choices.

Specific concerns examined and **not** retained as defects:

- The 506-bead/1,533-edge/88-node declared graph is correct.
- The plan already tests policy nonanticipativity with hidden truth changed while observations and policy RNG are fixed.
- ObservationModel misspecification is already a named axis. The correction is to reconcile it with the shared observation-operator invariant, not to invent the feature from scratch.
- The apparent WOOD data/performance gate circle is resolved by distinguishing admission data windows from later validation/performance results; clarify wording rather than calling the declared workflow impossible.
- FrankenAccounting's current same-book consolidation and external-subledger interfaces do not establish every forestry requirement, but their presence should not be overlooked.
- The plan already discloses Cox's approximate coverage behavior, price-process assumptions, overhead uncertainty and uncalibrated thinning. The appropriate correction is to strengthen the certification choice or resolve the named uncertainty, not accuse it of hiding those caveats.

### Higher ambition: thirteen capabilities worth adding

These are proposed research/product extensions, not claims that existing code implements them or that each is already empirically validated.

#### H01 — An owner decision workbench with a spatial and temporal model

Build a human-facing geospatial workbench alongside the excellent machine interface: stand/road/cutblock maps, time sliders, treatment alternatives, cash flows, legal boundaries, uncertainty layers and a concise “why here, why now, what could change this choice” view. Link every selected feature to its ClaimId, PlanId and source. Include 3D terrain/cable/wind views where spatial form changes the decision. Permit exact private geometry in an authorized analytical and presentation environment, including route/access/adjacency calculations. Keep that environment isolated from public fuzzed data and sealed evaluation kernels; do not reconstruct protected FIA coordinates.

**Value mechanism:** Faster operator correction, easier discovery of impossible operations, clearer owner choices and stronger design-partner adoption. **First experiment:** Give owners the same schedule through the CLI/brief alone and through the workbench; measure materially correct decision comprehension and detected operational errors, not attractiveness alone.

#### H02 — A causal forest-learning network

Turn pilots, cruises and treatment trials into a persistent experimental system spanning owners and sites. Use randomized or credible quasi-experimental assignments, explicit spillovers and transportability checks; combine short-horizon mechanistic measurements with long-horizon growth outcomes. Select trials by their expected decision value, cost and ability to separate plausible mechanisms. Protect participant data while sharing appropriately scoped response knowledge.

**Value mechanism:** The system creates the evidence needed to unlock thinning, fertilization, genetics, regeneration and new markets. **First experiment:** A preregistered multi-site trial or historical design-based analysis returns an identified average effect and an honest population boundary. It cannot become a measured individual counterfactual.

#### H03 — A tree-to-product quality engine

Build on the existing §17.4 stem-to-board optimization/defect models and §18 recovery engine by adding longitudinal, measured quality-state learning. Carry diameter, taper, knots/defects, stiffness, density, moisture, grade and recovery distributions from tree/cohort to assortment, mill process and final product. Ingest scanner, scale-ticket and laboratory feedback to update recovery cards. Optimize for physical product quality and realized margin, with mass/carbon/element conservation at the appropriate process boundary.

**Value mechanism:** A small change in recoverable grade or outlet can be more valuable than the same percentage of raw volume. **First experiment:** Predict held-out recoverable product mix and margin from input attributes; demonstrate an owner-captured decision gain with the recovery uncertainty included.

#### H04 — Climate-adaptive regeneration and genetic portfolio design

Extend the existing genetics cards and Climate/3-PG-lite axis with provenance/seedlot tracking, transfer/transportability evidence, nursery availability, establishment success, species mixtures, browsing, drought, pests, fire and climate ensembles as explicit decisions and uncertainties. Couple selective physiological detail to data availability and decision sensitivity; do not require a universal tree-physiology simulation before using this capability. Adaptation choices are long-lived options, so compare robust and exploratory allocations.

**Value mechanism:** Better establishment and resilience compound over rotations. **First experiment:** Compare regeneration portfolios under jointly plausible climate and mortality families, including failure/replanting and the value of waiting for better evidence.

#### H05 — A resilience and real-options portfolio engine

Unify the existing mill run/idle/close options, capital candidates, joint-risk criteria and operational recourse into one resilience portfolio. Optimize outlet redundancy, road upgrades, contractor reservations, salvage capacity, insurance, liquidity and land options jointly. Stress correlated wildfire, mill closures, price collapses, salvage congestion and covenant pressure. Explicitly value the ability to defer, switch, expand or abandon when information arrives.

**Value mechanism:** Prevents an apparently efficient plan from becoming economically stranded under correlated shocks. **First experiment:** Show when paying for redundant capacity or retaining an option increases owner utility after its cost, rather than treating resilience as a free generic bonus.

#### H06 — A strategic timber-market laboratory

Retain an exploratory market model even where public observations cannot identify one definitive mechanism. Simulate bidding, capacity investment, procurement, contracts, strategic withholding and information disclosure under separately declared behavioral families. Use natural experiments and partner data to prune hypotheses with causally meaningful evidence. Avoid turning an unidentifiable equilibrium model into a confident point forecast.

**Value mechanism:** Finds new contract formats and surplus-sharing arrangements as well as forecasting prices. **First experiment:** Design a transaction mechanism whose gain survives several plausible buyer-response models, then test it in an authorized controlled setting.

#### H07 — A decision-aware sensing and measurement marketplace

Extend the existing inventory/DecisionCard value-of-information engine, which already includes cost and delay, into an adaptive portfolio and procurement system. Jointly choose cruise intensity, plots, remote-sensing acquisitions, soil samples, moisture tests, operational trials and market inquiries using expected decision value; account for redundant, complementary and correlated information rather than summing individual VOIs. Request the exact observation that could alter a high-value decision; route the task to a field operator or sensor with registered cost, turnaround and measurement error. Reconcile outcomes automatically with the original decision question.

**Value mechanism:** Moves from collecting more data to buying the most useful evidence. **First experiment:** Include redundant, complementary and correlated observations, a shared observation informing several stands, and a second acquisition contingent on the first result. Compare small cases with the exact budgeted policy optimum. Under a fixed measurement budget, compare oracle decision regret in declared simulations. In field evaluation, compare randomized or otherwise identified policy value, realized costs and observable outcomes with uncertainty against uniform sampling and uncertainty-only acquisition.

#### H08 — A mathematical contract compiler

Make studies executable mathematical objects: estimand, population, filtration, conditional null, stopping rule, sampling design, dependence, missingness, test method, budget and permitted claim. Generate the receipt and explanation from that object, preserving independent oracles. This extends the existing claim lattice and registry system.

**Value mechanism:** Prevents correct-looking formulas from proving the wrong conclusion. **First experiment:** The compiler rejects the normalized-score/raw-value mismatch, unsupported “any dependence” assertion and calibration-by-nonalarm rule demonstrated in this review.

#### H09 — A contract and transaction design engine

Build on the existing sale formats and contract state machines by making mechanism/contract design endogenous. Search over quality revelation, volume commitments, option clauses, revenue sharing and delivery responsibilities. Combine biological/logistical opportunities with enforceable allocation of value and risk. Keep legal authority and actual signing outside the research optimizer until separately authorized.

**Value mechanism:** Converts optimization gains into money the owner actually captures. **First experiment:** Compare two legally specified contracts on the same physical timber flow and buyer-response family, with bargaining, risk, verification and transaction costs included.

#### H10 — A permanent adversarial discovery program

Extend the existing gym and planted-negative suites with a continuing, independently maintained red-team search over the specification and implementation for minimal counterexamples and unexpected profitable policies. It should attack both correctness and missed opportunity: hidden infeasibilities, avoidable refusals, underpowered gates, missed robust dominance and unmodeled valuable experiments. Reward reproducible findings that survive independent review.

**Value mechanism:** Makes increasing autonomy and scientific breadth more defensible while actively seeking upside. **First experiment:** Recover several counterexamples in this review from broad generators, then discover a new materially useful policy or a new small failing case that the original fixed suite misses.

#### H11 — Public-company and asset underwriting with reverse valuation

Create a read-only analysis environment for disclosed timber companies, asset transactions and mill announcements. Bind each fact to issuer/entity, accession or document, period, unit and first availability; keep modeled estimates visibly separate. Reconcile merchantable inventory, operating cash, investment, land sales, debt, distributions and share counts. Solve for the joint growth, harvest, price, cost and terminal-right conditions that would justify an observed asset or equity price.

**Value mechanism:** Useful underwriting and portfolio research can start before autonomous field operation. **First experiment:** Reconcile a disclosed company's dated cash/share bridge and generate several internally consistent valuation scenarios, then identify the assumptions most responsible for the market-implied result.

#### H12 — Multi-owner coordination and cooperative optimization

Aggregate small tracts into economical harvest lots and share roads, contractor reservations, mobile processing, residue outlets and regeneration procurement. Represent each owner's rights, timing constraints, outside option, participation consent and allocated surplus. Include transaction costs, capacity contention and negotiation failure rather than assuming a costless coalition.

**Value mechanism:** Nonlinear fixed-cost savings and market access can make a coalition profitable when every isolated owner's best feasible decision is to wait. **First experiment:** Construct a small exact cooperative case with an efficient coalition, a transparent surplus-allocation rule and individual participation constraints; test held-out operational costs and alternative counterpart behavior.

#### H13 — Financial structures and treasury on the same physical scenario tape

Represent TIMO fee bases, dated waterfalls, preferred returns, catch-up, carry, clawback and co-investment explicitly. Combine REIT shareholder cohorts with financing, settlement timing, debt maturities, covenants, insurance and liquidity. Separate asset value, entity cash and investor value. State whether tail protection is an ex-ante commitment or a dynamically consistent conditional policy under reoptimization.

**Value mechanism:** Turns an excellent forest plan into a financeable and investor-appropriate ownership policy. **First experiment:** Show that an operationally attractive acquisition or harvest can be rejected for a real liquidity/covenant constraint, and that a different contract or capital structure resolves it without manufacturing total economic value.

### Proposed execution order

1. **Repair assurance foundations:** A01 bootstrap, M01–M04 inference/calibration, M10 ledger, M11 arithmetic, S/E physical-conservation and topology findings. These can invalidate every dependent result.
2. **Repair domain semantics:** reaction balances, nonlinear uncertainty, growth-selection bias, source measurement protocols, capacity/throughput, shareholder cash and compliance clocks.
3. **Resolve integration evidence:** exact source pins, executable selected closures, coherent specs and produced/consumed dependency graph.
4. **Run an early useful slice and empirical-learning track in parallel:** A05–A10, H01/H02/H07/H09. Their evidence remains explicitly scoped while foundational fixes complete.
5. **Expand capability through evidence:** western biology, spatial topology, tree-to-product quality, resilient supply chains, strategic markets and climate-adaptive regeneration.
6. **Promote based on the repaired contracts:** sufficient affirmative value, lawful feasibility, empirically appropriate uncertainty and recoverable authority state; calendar dates remain planning forecasts.

The project should end up more ambitious: a system that discovers and captures forest value, learns which interventions work, designs the evidence and contracts needed to exploit opportunities, and can explain its conclusions precisely enough to earn increasing operational responsibility.


## Part II: Mathematical and evidence contracts

The document already handles many subtle hazards unusually well: cluster replication, timestamp availability, fresh sealed draws, common-random-number identity, same-transaction baselines, exact score cohort denominators, terminal obligations, distinctions between synthetic and real evidence, per-task alpha spending, and multiple-testing intersection–union logic. These must be preserved. The important corrections below concern the remaining gaps between those intended contracts and the actual mathematics or executable mechanism.

Severity labels: **Critical** can invalidate a principal assurance claim or durable authority; **High** can reject good decisions, certify unsupported claims or block normal operation; **Medium** is a consequential ambiguity or narrower defect. Confidence is stated separately. Suggestions for additional capabilities are identified as extensions rather than omissions.

### M01 — The drift monitor provably rejects perfectly stationary tied residuals

**Classification:** definite mathematical bug; Critical; confidence very high.

**Location:** §10.6, lines 1229–1234; repeated in BD-274, line 10306. Formula: `u = (count(train < x) + 0.5)/(n_t + 1)`.

**Counterexample:** Let the 100 calibration residuals all equal zero and every future residual also equal zero. This is perfectly exchangeable, perfectly stationary data. The prescribed rank is always `0.5/101 = 0.004950495...`. The two-arm betting monitor therefore treats an unchanging residual as an extreme low-tail observation. I implemented the exact supplied betting update: with `m=.6`, the monitor crosses E=100 at observation 20, giving **E=111.98989219670906**. It is the mirror image of the plan's advertised extreme-outlier success test. Thus a normal operational case—quantized or repeatedly exact predictions—produces a deterministic false drift alarm, revokes calibration and could close the conformal lane.

**Revision:** Replace the rank with a correctly tie-randomized conformal rank, including all members of the tied rank interval, and use a sequential construction with a demonstrated null guarantee. A fixed calibration ECDF with midpoint `.5` does not supply that construction. Store the randomization key and rank interval in the settlement receipt. Retain deterministic replay by drawing the tie randomizer from a separate logically keyed Philox stream.

**Acceptance:** Add constant-zero, two-point, rounded-price, repeated-count and mixed continuous/atomic stationary distributions to the null suite. All-zero residuals must not be interpreted as drift. Confirm nominal *whole-stream* false alarms under the actual filtration, not merely a continuous Gaussian fixture.

**Primary source:** Vovk et al., *Retrain or not retrain: conformal test martingales for change-point detection*, Proposition 1 explicitly requires randomized conformal p-values and proves their iid uniformity under exchangeability: [source](https://proceedings.mlr.press/v152/vovk21b/vovk21b.pdf). The counterexample is independent arithmetic, not an assertion borrowed from the paper.

### M02 — Frozen-reference ranks do not establish the advertised conditional null

**Classification:** missing mathematical contract; High; confidence high.

**Location:** §10.6, lines 1217–1234 and 1257–1265; §10.3 ADR-FCST-04; Appendix D.5.

**Problem:** Even after fixing ties, ranks of new points against one fixed random calibration sample are generally only marginally calibrated over calibration-sample randomness. They are not conditionally uniform given that realized sample. For iid Uniform(0,1) reference values `T_j`, the current formula has conditional mean `(n+.5−sum(T_j))/(n+1)`, which is random. The heuristic null slack `max(1/sqrt(n),.02)` and cap `.9` do not constitute a uniform proof over the unknown reference distribution. Likewise, a PIT histogram that is uniform marginally does not imply the conditional mean hypotheses required by the proposed betting processes. The plan already correctly recognizes this issue for forecast races in ADR-FCST-04; the same rigor must apply to calibration and drift.

**Revision:** Every monitor should carry a `NullContract` defining its filtration, predictable bets, conditional moment requirement, missingness rule, randomization and dependence assumptions. Use a genuine exchangeability martingale, a construction that integrates/conditions correctly on reference uncertainty, or an explicitly finite-horizon test with a valid calibration guarantee. Label heuristic CUSUM and frozen-ECDF monitors diagnostic until this contract is met. The phrase `valid under any dependence` for `BlockPair` must become `valid under arbitrary dependence satisfying the declared conditional moment null`.

**Acceptance:** Include an atypical but valid calibration sample, common latent shocks, repeated PITs, adaptive model updates and dependence-preserving null generators. A null proof and generator replay serve different purposes; keep both.

**Sources:** Vovk et al. above; Waudby-Smith & Ramdas, *Estimating means of bounded random variables by betting*, [source](https://academic.oup.com/jrsssb/article/86/1/1/7043257), supplies the bounded-mean betting framework and its assumptions.

### M03 — `Calibrated` is currently awarded for absence of detected failure

**Classification:** epistemic/statistical error; High; confidence very high.

**Location:** §10.8 INV-FCST-7, lines 1308–1311; §10.7 step 5, lines 1290–1293; §11.4 decision-grade predicate, lines 1515–1521.

The rule is `n_eff >=34`, no alarm and no open case. Thirty-four blocks were derived from power to detect one particular alternative: 80% coverage falling to 58%. This is not an equivalence test proving calibration, does not establish conditional calibration, and says little about smaller but economically important coverage errors, other quantiles, tail calibration or sharpness. Failure to reject an error hypothesis cannot be turned into successful calibration evidence. The issue matters because `Calibrated` gates later authority and decision-grade output.

**Revision:** Separate `ProspectivelyEvaluated`, `NoDetectedDrift`, `WithinCalibrationTolerance`, and `SkillAgainstBaseline`. A calibration certificate should name a metric, tolerance, population/stratum, horizon, period, missingness treatment and confidence bound. To earn `WithinCalibrationTolerance`, a simultaneous or properly allocated confidence region must lie inside the registered acceptable calibration region; this is a positive adequacy/equivalence result, not a lack of alarms. Keep count 34 as a planning example for that specific gross coverage failure. The decision-grade rule should consume the certificate needed for that decision, not a universal boolean.

**Acceptance:** A narrow miscalibrated distribution, over-wide distribution, marginally calibrated but subgroup-miscalibrated distribution and stable calibrated distribution must produce different evidence states. Verify that a short record with no alarms never becomes `Calibrated` by count alone.

**Primary source:** Gneiting, Balabdaoui & Raftery, *Probabilistic forecasts, calibration and sharpness*, [source](https://sites.stat.washington.edu/raftery/Research/PDF/Gneiting2007jrssb.pdf), distinguishes calibration notions and sharpness. The nonrejection/equivalence argument is basic test logic.

### M04 — Default paired t-tests cannot support the unconditional false-promotion guarantee

**Classification:** unfulfilled certification assumption; Critical; confidence very high.

**Location:** §27.9 promotion, lines 6661–6678; §27.20 power register, lines 6968–6991; Appendix D.2–D.3; BD-256.

The intersection–union and alpha-spending algebra is correct **if each component test has its promised size**. `PairedT` has that finite-sample property for the specified normal contrast model, not arbitrary catastrophe-sensitive forest value differences. More draws and a normal positive control do not prove its far-tail size across the permitted world family. At later request indices the claimed per-request alpha is especially small.

**Counterexample:** Let iid paired contrasts equal +1 with probability .999 and −999 with probability .001 (add arbitrarily small zero-mean continuous jitter if a zero-variance sample is refused). The true mean is zero. With n=475, the probability of observing only the positive component is `.999^475 = 0.6217372778`; a t-test on that sample strongly rejects a zero mean. The all-components IUT can share the same contrast, so dependence does not rescue it. The advertised .025 bound then has no force. This is a rare unbooked liability shape, not a mathematically exotic dependence trick.

The plan does mention `BoundedMean` and says a missing assumption produces Inconclusive; that is good, but it never supplies an enforceable reason why actual simulated value contrasts are normal enough at the required tail levels. A passing finite battery cannot create a theorem for all permitted distributions.

**Revision:** Make a finite-sample-valid bounded or robust test the certification path wherever a hard guarantee is printed. Retain `PairedT` as a model-conditional result with a declared distributional contract and honest wording. Improve efficiency with variance-adaptive betting bounds, stratification, control variates, analytically integrated rare events and multilevel simulation rather than weakening the assurance. If using tail/moment conditions, store the actual constants and remainder/error bound; empirical normality checks alone do not provide them.

**Acceptance:** Include rare-loss, zero-inflated, skewed, mixture and near-degenerate nulls at all supported request-alpha ranges. A mathematical validity witness must travel with the test. No 200-case empirical null battery is evidence of a 1e−6 tail guarantee.

**Sources:** NIST's mean CI documentation explicitly states the normality assumption and severe-skew qualification: [source](https://itl.nist.gov/div898/software/dataplot/refman1/auxillar/conflimi.htm). Bounded betting source as in M02. Counterexample is exact arithmetic.

### M05 — Per-slot normalization changes the hypothesis being tested

**Classification:** estimand mismatch; High; confidence high.

**Location:** §10.6 Race input, lines 1248–1256; §10.9 GATE-FCST-03, lines 1358–1363; §10.7 fixed skill wording.

The e-process tests normalized differences `d_i/s_i`. The report also requires a positive realized raw `d_mean` for PerSlot. That extra sign check does **not** turn the normalized test into a valid test of positive expected raw improvement. Different slot spans effectively reweight cases. The stated pointwise conditional null is stronger than a nonpositive overall raw mean; rejecting it is not a certification of a positive population raw mean.

**Witness:** Equal numbers of type A and B slots. A: span 1, difference +1 deterministically. B: span 1000, difference +1 with probability .99, −1000 with probability .01. Mean raw difference across types is −4.005. Mean normalized difference is +.495495. The normalized race readily wins; a short run often has no type-B rare loss and therefore also passes the observed raw-sign check. This is not a contradiction of the e-process's stated conditional null—it shows that its null is not the raw-mean claim a reader may infer.

**Revision:** Register and print the exact weighted/normalized estimand with its e-value. If the desired claim is positive raw economic improvement, use a valid separate raw-mean process with a supported predictable bound or a fixed common scaling; spend error appropriately for whichever joint claim is made. Do not attach the normalized e-value to a raw Δ as if it established that Δ's population sign.

**Acceptance:** The two-type fixture must identify normalized skill with negative expected raw utility and refuse the latter claim. Every score report should map each displayed effect to the hypothesis its test actually addresses.

### M06 — Sign-based model pruning needs an informative-slot null and a causal estimand

**Classification:** missing null/selection contract; High; confidence high.

**Location:** ADR-FCST-06, lines 1090–1104; EC-06 separately covers §19.13 causal confounding.

The factor is 1.9 on a mismatch, .1 on agreement (lambda=1.8), and 1 for an indeterminate small move. A class that gets the overall sign right at least half the time does not necessarily retain expected factor at most one after outcome-dependent small moves are ignored. Example: sign agrees on .6 of slots but those moves are all below the materiality threshold; a material contradiction occurs on .4. Expected factor is `.6*1+.4*1.9=1.36`, even though the class is coin-or-better by raw sign accuracy. The excluded-slot rule must be built into the null.

**Revision:** Register the full distribution or an explicit conditional probability bound for material agreement/contradiction/indeterminacy. Derive an e-factor for that multinomial outcome, or define an informative-slot process whose selected-stream null is genuinely supported. Prefer proper predictive likelihood/score comparisons over crude sign votes when the class supplies distributions. A statistically valid factor still cannot establish a causal model is wrong if the observed TTPT change is confounded; preserve the separate causal design contract.

**Acceptance:** Include the small-agreement/large-contradiction fixture and its reversal. Skipping an outcome must not increase null wealth without being justified in the null calculation. A correct structural effect under confounding must not be pruned from observational before/after signs.

### M07 — Counterfactual typing conflates unobservable individual outcomes with identifiable causal effects

**Classification:** architecture error and internal contradiction; High; confidence very high.

**Location:** §§7.3–7.5, especially lines 540–548, 585 and 605–606; §28 ADR-AUTH-09, lines 7164–7167; deployment pilot at 7570 onward.

`Counterfactual` quantities in Real are at most Assumed/Elicited, always NotCalibratable; the family includes policy effects and additionality. But individual unrealized outcomes being unobserved does not prevent population average treatment effects and policy values from being identified under randomized designs, or conditionally under explicit observational assumptions. The plan itself calls the unchosen mill counterfactual `ModelledCalibrated at best` in §28 and proposes randomized matched-block pilots. That conflicts with the global type ceiling.

**Revision:** Distinguish (a) a realized outcome, (b) an individual potential outcome, (c) a population causal estimand, (d) a model-conditional simulation contrast, and (e) a rule-based determination. Add a causal evidence object naming treatment, outcome, population, horizon, assignment, interference model, estimator, identification assumptions and uncertainty. Empirically identified average effects can be Derived/empirically validated with the appropriate evidence; no individual unobserved outcome becomes Measured. Preserve the strict protection around unsupported project-specific carbon additionality.

**Acceptance:** A matched-block randomized trial can produce a correctly scoped average-effect estimate without an Elicited ceiling; the same data cannot produce observed individual treatment effects. Unmeasured confounding or transport outside overlap downgrades the causal certificate, and market spillovers force cluster/interference treatment.

**Primary sources:** Hernán & Robins, *Causal Inference: What If*, §§1.1–1.2, [source](https://www.hsph.harvard.edu/miguel-hernan/wp-content/uploads/sites/1268/2024/01/hernanrobins_WhatIf_2jan24.pdf). Dahabreh et al. original research, [source](https://pmc.ncbi.nlm.nih.gov/articles/PMC10938232/), explicitly identifies counterfactual outcome means and average effects under stated conditions.

### M08 — The baseline competence gate tests win frequency instead of the objective

**Classification:** definite decision-theory error; High; confidence very high.

**Location:** GATE-GYM-BASE-01, lines 7030–7034; compare §27.9 mean-value estimand.

The gate requires good baselines to beat controls in at least 80% of worlds and a perturbed BL-5 to beat BL-5 in at most 50%. Expected-value optimality does not imply either condition. A policy can win 90% of worlds by $1 and lose 10% by $20, giving a negative expected improvement despite a 90% win rate. Conversely, a high-mean beneficial policy may win infrequently. The gate could void a correctly tuned baseline or prefer an inferior one for the wrong reason.

**Revision:** Test the declared objective with paired mean contrasts and properly scoped uncertainty. If probability of underperformance matters, make it a separate owner risk criterion alongside expected value and tail loss. Test DP optimality against an independently enumerated solution in small worlds, and use certified bounds/ Bellman residuals where available. Report win frequencies descriptively.

**Acceptance:** Skewed two-state fixtures must distinguish expected improvement from probability of winning. A lower-mean perturbed baseline that wins 90% of worlds must not cause an optimal baseline to fail the competence gate.

### M09 — OPEX's nominal 95% bound has materially larger false-pass probability

**Classification:** known approximation unsuitable for the intended assurance; High; confidence very high.

**Location:** §2, lines 216–229; GATE-OPEX-01.

The plan transparently reports false-pass probability .061 at the .5 boundary for log-SD .3; this is not an undisclosed arithmetic error. I independently integrated over the normal sample mean and chi-square sample variance. At n=12 the true boundary false-pass probabilities for the specified Cox upper bound are:

| Log SD | False pass at true arithmetic mean .5 |
|---|---:|
| .1 | .053786556 |
| .3 | .061239227 |
| .6 | .072117983 |
| 1.0 | .085685358 |
| 1.5 | .100072384 |

**Revision:** Keep Cox as a descriptive approximation, or replace the qualifying bound with a valid lognormal-mean bound under the registered iid model. One simple conservative construction is to allocate alpha/2 to a one-sided t upper bound `mu_U` for the log mean and alpha/2 to the chi-square upper bound `sigma2_U` for log variance, then take `exp(mu_U + sigma2_U/2)`. The union bound gives at least 1−alpha coverage under the normal-log model. A tighter method can be added with a proof or controlled worst-case calibration over its admitted parameter range. Shared annual tasks and correlated weeks still require the independence/model boundary already acknowledged in the plan.

**Acceptance:** Reproduce the table, then verify the replacement's coverage over the entire admitted log-SD range. Annualized amortization should not turn twelve copies of one measured annual task into twelve independent measurements.

**Sources:** NIST mean CI/Cox documentation [source](https://itl.nist.gov/div898/software/dataplot/refman1/auxillar/conflimi.htm); NIST variance CI [source](https://itl.nist.gov/div898/handbook/eda/section3/eda358.htm). Numbers are independent quadrature, not quoted.

### M10 — The ledger locks a path that its commit protocol replaces

**Classification:** executable concurrency/durability gap; Critical; confidence very high.

**Location:** ADR-LEDGER-01, lines 1588–1598; segment commit, lines 1713–1718; GATE-LEDGER-01, lines 1771–1775.

The writer obtains an exclusive lock on the head file, but head publication uses atomic rename. On Linux, file locks attach to open file descriptions/inodes, not the pathname abstractly. After replacement, another writer can lock the new head while the first still holds the old head's lock. Separately, reading the epoch and later replacing the head are not an atomic fence. A paused writer can resume after a newer writer has committed unless the epoch check and publication are serialized in one indivisible critical section. Merely storing epoch numbers does not implement the intended fencing guarantee.

**Revision:** Use a dedicated stable lock object that is never atomically replaced. Hold the cell's lock over re-reading the current committed head, checking epoch/sequence, appending or publishing the frame batch and updating the committed head. If locks are per-commit rather than held for the writer lifetime, check the expected old head under that same lock. Define takeover/epoch allocation and the behavior of old pending batches. Stage immutable CAS objects outside the lock if needed; publication of authority remains serialized. Ban unsupported network-filesystem locking semantics until independently implemented. This can remain strict safe Rust using reviewed safe interfaces.

The CAS section explicitly fsyncs directories, but the head section says `(temp, fsync, rename), then acks` without directory fsync. Add durable directory publication to the **head** protocol too. Atomic visibility of rename is not durable persistence after power loss. Audit newly created segment directory entries as well.

**Acceptance / crash-concurrency KATs:**

1. Writer A pauses after reading/checking epoch e. Writer B takes over, publishes epoch e+1 and commits an acknowledged record. Resume A. A must return WriterFenced; neither B's head nor committed bytes may be replaced/truncated.
2. Writer A retains a lock while the head is replaced; writer B must be unable to acquire authority through the replacement path. Demonstrate this against a deliberately broken head-file-lock implementation.
3. Crash after each data fsync, frame append, temporary-head fsync, rename, directory fsync and acknowledgment; every acknowledged head and its transitive CAS reachability survive a clean remount/restart within the declared storage-failure model.
4. Two writers start concurrently on an absent/new cell: exactly one epoch/sequence allocation wins.

**Primary sources:** Linux `flock(2)` [source](https://www.man7.org/linux/man-pages/man2/flock.2.html); `open(2)` on path replacement leaving an open description unchanged [source](https://www.man7.org/linux/man-pages/man2/open.2.html); `rename(2)` [source](https://man7.org/linux/man-pages/man2/rename.2.html); `fsync(2)` explicitly distinguishes file data fsync from directory-entry durability [source](https://www.man7.org/linux/man-pages/man2/fsync.2.html).

### M11 — Exact discounted arithmetic outgrows the declared integer types during normal forestry horizons

**Classification:** missing necessary implementation; High; confidence very high.

**Location:** §8.4 lines 719–721, 779–788 and 817–824; BD-039 at line 10030; no BigInt/arbitrary-precision implementation appears in a global search.

`Intermediates stay exact`; annual integer-year discounting is rational. The numeric spine specifies i64/u64 ratios, i128 money and a special bounded-denominator day-count fraction. But at 5%, `(1.05)^−t=(20/21)^t` in lowest terms. `21^29` already exceeds signed i128; `21^30` requires 132 bits, `21^35` 154 bits and `21^60` 264 bits, before multiplying cash amounts. The 30-year and 35-year known-answer fixtures therefore cannot use the stated fixed-width rational intermediates as written. Ordinary forestry horizons must not fail as generic overflow.

**Revision:** Specify an admitted safe-Rust bounded-resource big-integer/rational implementation, including canonical encoding, operation budgets and reduction; or specify an exact/certified integer-cent rounding algorithm using multiword arithmetic and interval refinement. Preserve i128 at the monetary ledger boundary. Clearly separate an exact amount from a deterministic approximation and its rounding proof. Extend deterministic arithmetic to fractional-year annual compounding, which currently lacks an explicit algorithm while continuous compounding is named.

**Acceptance:** Reproduce 30-, 35-, 60- and 100-year values across ISAs, prove correct final-cent rounding around ties and demonstrate resource-bounded failure on adversarial denominators. A 30-year 5% cash flow must not overflow.

### M12 — Log-scale board feet and lumber volume need different types

**Classification:** definite domain/type error; High; confidence very high.

**Location:** ADR-UNIT-03 at lines 677–683; §8.4 BoardFeet at line 777; §8.7 final sentence line 916.

The warning about Doyle/Scribner conversions is correct. The blanket `Board feet are Contract quantities` and `does not claim board feet as wood volume` is not. Lumber board foot is a genuine volume unit: one foot by one foot by one inch = 144 cubic inches = exactly 0.002359737216 m³ under the international inch. A board-foot **log scale** estimates lumber yield through a particular rule and is a different measurand. Nominal-versus-actual lumber tally is yet another basis distinction.

**Revision:** Split `LogScaleBoardFeet<RuleEdition>` from `LumberBoardFeet<DimensionBasis>` and `SolidVolume`. Log scale to physical output remains an empirical recovery card. Actual-dimension lumber board feet to cubic metres is exact unit conversion. Nominal commercial tally must name nominal dimensions and sale conventions. Do not require a species-specific conversion card for a genuine actual-volume unit conversion.

**Acceptance:** The same log can have two different rule scales without a conservation failure, while an actual-dimension 1×12×12-inch lumber piece converts exactly to one board foot. Nominal 2×4 tallies must not silently equal finished physical volume.

**Primary sources:** NIST Handbook 130 (2026), board-foot definition [source](https://www.nist.gov/system/files/documents/2025/12/23/2026_HB_130_Full-Document-20251223.pdf); USFS log-scaling distinction [source](https://www.fs.usda.gov/im/directives/fsh/2409.11/2409.11-NF%20LOGSCALING%20HDBK.pdf); USFS conversion reference [source](https://www.srs.fs.usda.gov/pubs/gtr/gtr_srs251.pdf).

### M13 — Author identity and execution identity must be separated

**Classification:** operational architecture defect; High; confidence high.

**Location:** ADR-LEDGER-05, lines 1614–1621; Principal type at 1662–1665; SegmentKey §10.6; BD-280.

An Agent principal includes session, and the plan explicitly makes the exact principal, including session, the forecast author/segment. Routine new sessions therefore fragment a model/policy's evidence record. An agent with many short sessions cannot accumulate a calibration track record even when it runs exactly the same evaluated forecasting procedure, while a long session changing its internal procedure can retain an author label unless other checks intervene.

**Revision:** Preserve the exact execution principal/session on every record, but add a stable evaluated `ForecasterIdentity` or `PolicyVersion` binding model, prompt/configuration, tools, fitting/update rule and relevant data contract. Calibration pools only under a preregistered exchangeable/predictable procedure identity; per-session behavior remains queryable. Explicitly version or reset eligibility when the forecasting procedure materially changes. This is principled evidence accumulation, not silent pooling across arbitrary authors.

**Acceptance:** Ten sessions of one frozen evaluated procedure can contribute under the registered pooling rule; a procedure mutation cannot inherit the old certificate; evidence remains attributable to exact executions.

### M14 — Restore, retention and historic decoding are distinct from crash recovery

**Classification:** operational omission; High for long-lived use; confidence high.

**Location:** §12 as a whole, particularly ADR-LEDGER-03 (`readers accept N and N−1`) and retained anchors; §28.11 expiry/retention. Global searches found no backup/disaster-recovery or restore-drill specification. Existing runtime crash tests and replay are substantial and should not be called absent.

**Revision:** Add a recovery/retention contract with independent encrypted backups of committed manifests and reachable CAS, root-key/witness-key recovery, RPO/RTO, offline integrity verification and a clean-host restore drill. Historical forests and carbon obligations span many software versions; N/N−1 readers alone do not ensure replay after N+5. Preserve old canonical bytes and an archived reader/executor chain, or provide signed migration proofs mapping old identifiers to new projections without rewriting old evidence. Separate identity evidence retained indefinitely from legally/contractually erasable payloads; ciphertext-key destruction or tombstoned external references must state which replay capability is lost.

**Acceptance:** Restore a multi-cell anchor onto an empty host after losing the primary disk; verify all accessible dependencies and witness receipts; replay a format older than N−1; execute expiry/erasure without resurrecting data from caches/backups. Report explicitly when a historical replay is now impossible because an authorized retention rule removed source bytes.

### M15 — A fixture-order bead is scheduled after the implementation it must precede

**Classification:** definite work-package contradiction; Medium/High schedule impact; confidence very high.

**Location:** BD-243, line 10270.

`Fixture files and digests committed before the code they test`, but Depends on BD-231, BD-233, BD-238 and BD-239—the environment, discounting, baseline and scorer implementations. The work graph prevents literal satisfaction if beads are executed in its dependency order.

**Revision:** Split fixture design/capture/freeze into an upstream bead and fixture execution/review into a downstream bead. Add dependency edges from implementations to the frozen fixture digest. Reuse A01's consumed-artifact dependency audit; this is another instance of a semantic dependency missing from the formal DAG.

**Acceptance:** A topological build plan can produce every declared fixture before tested code without backward commits, history rewriting or fake preexisting evidence.

### M16 — Degenerate probability distributions are not unsupported point forecasts

**Classification:** definite overbroad rejection; Medium; confidence very high.

**Location:** BD-273, line 10305 (point-mass CRPS fixtures); BD-277, line 10309 (all point or zero-width distributions refused); refusal 239 catalog at 11637.

Proper scores are defined for degenerate predictive distributions. A deterministic quantity can truthfully have a Dirac forecast. Rejecting all zero-width distributions forces invented uncertainty, even though the plan's scorer explicitly tests point masses. An unsupported single-number estimate is a different issue.

**Revision:** Add a typed `Dirac` representation with evidence explaining determinism, or accept equivalent finite-support distributions. A single estimate without a stated distribution may remain ineligible for probabilistic calibration. A sharp but wrong Dirac forecast should receive its proper loss, not disappear from the cohort. Distinguish numerical zero variance, genuine determinism and prohibited unregistered point-only forecasts.

**Acceptance:** Deterministic contract forecasts and genuinely certain event probabilities zero/one score correctly; wrong overconfident forecasts are penalized; an unstated uncertainty model cannot masquerade as a calibrated distribution.

### M17 — Confidence intervals and interval coverage levels are missing from the claim schema

**Classification:** schema omission; Medium/High; confidence high.

**Location:** §7.4 lines 483, 497–502; §7.4 conflict law at 533–536; Appendix D.6/D.7.

`IntervalKind` contains Enclosure, Credible, Manski, but no sampling confidence or prediction interval. The interval variant contains lo/hi/kind without level, target or conditioning semantics. Yet the plan relies on design-based standard errors, frequentist confidence bounds, prediction coverage, paired t intervals and exact binomial intervals. A generic 80% range in ClaimCard cannot safely stand in for those distinct objects.

**Revision:** Make interval purpose and semantics explicit: estimand confidence interval, predictive interval, credible interval, deterministic enclosure, partial-identification set, and uncertainty region with its stated coverage/credibility level and method. Include simultaneous versus marginal status and population/horizon/conditioning support. Derive card views without destroying these tags. Add one-sided bounds as first-class objects.

**Acceptance:** A 95% confidence interval for mean volume cannot be used as a 95% interval for a future stand volume; a Manski identification interval cannot be labeled a 95% probability interval unless sampling uncertainty has separately been applied.

### M18 — Conflict detection needs a joint uncertainty law, not universal half-width arithmetic

**Classification:** overgeneralized mathematical rule; Medium; confidence high.

**Location:** §7.4 conflict law, lines 533–536; §17.7 nonlinear bounds are owned by the economics section.

The sum of half-widths gives an interval-overlap rule; RSS is correct for independent Gaussian errors using compatible quantiles/standard errors. Independence alone is not enough to justify RSS for arbitrary credible intervals, skewed distributions or Manski sets. The stated 0.6%/5% conflict probabilities belong to the supplied normal fixture, not the whole Representation algebra. Also, giving an Assertion half-width zero means unquantified uncertainty becomes apparent certainty for conflict testing.

**Revision:** Separate deterministic incompatibility of certified enclosures, statistical source disagreement under a registered joint model, and unresolved assertions. Compute the distribution/enclosure of a−b using dependence-aware draws or a proved propagation law; apply a registered false-conflict budget. Unknown assertion uncertainty should trigger an unvalidated-comparison state, not silently be interpreted as zero measurement error. Preserve the source reconciliation workflow.

**Acceptance:** Correlated, skewed, heteroscedastic and shared-source examples return the correct difference uncertainty. An offset/nonlinear conversion cannot transform the half-width by applying the original value function. Economics provides an especially strong wet-to-dry moisture counterexample for that latter issue.

### M19 — Two narrow numerical/convention corrections

**Classification:** definite small error plus important convention clarification; Medium/Low; confidence very high.

1. **§8.3 ADR-TIME-01, lines 685–691:** 1 ms is 1/86,400,000 day, whose reduced denominator is only .0201165676×u32::MAX. The claim that it needs 1.47×u32::MAX is false. The separate 1 microsecond argument is correct: denominator 86,400,000,000 is 20.1165676×u32::MAX. Fix the rationale; integer-microsecond time remains reasonable.
2. **§27.12 KA-12, lines 6764–6769:** the text first requires a martingale *price* and later calls the *log price* a martingale. These are not interchangeable. With `P_next=P*exp(sigma*Z)`, log price is martingale but expected price grows by exp(sigma²/2). A price martingale needs `P_next=P*exp(−sigma²/2+sigma*Z)` (for this normal-increment case). Pin which process the known-answer fixture uses and test `E[P_next|P]=P`; do not silently mix the two. The economics section also found an OU mean/median convention issue.

Additional convention correction: §8.3 calls 44/12 a definitional exact physical constant. It is an exact **accounting convention** if a carbon rule specifies it, not the exact molecular-weight ratio for naturally occurring carbon and oxygen. Keep the convention exact in its rule renderer and label it as such. NIST CO₂ molecular weight 44.0095: [source](https://webbook.nist.gov/cgi/cbook.cgi?Name=Carbon+dioxide); carbon standard atomic weights [source](https://physics.nist.gov/cgi-bin/Compositions/stand_alone.pl?ascii=ascii&ele=C).

### M20 — The single observation-operator invariant must allow genuine misspecification experiments

**Classification:** contradictory scope / extension of existing feature; High; confidence high; the forestry-science section supplies the primary treatment.

§27 already includes `ObservationModel(ObsBias)`, identifiability probes and observation-family sensitivity; do not claim observation misspecification is absent. However, §14 ADR-GROW-05, INV-GROW-7 and BD-161 demand identical simulation and inference operator parameters. That is excellent for implementation/SBC consistency tests, but if imposed across the robustness gym it forces the sensor likelihood to be correctly specified by construction.

**Revision:** Reuse one implementation with two independently declared specs: sealed truth observation law and analyst assumed observation law. Equality is a correctness fixture; deliberate inequality is a robustness fixture. Include missing-not-at-random visits, clustered observer bias, heavy tails, censoring, treatment-dependent measurement and incorrect spatial support, not only additive bias. Neither program path needs duplicated code.

**Acceptance:** Matched-law simulation-based calibration passes; a mismatched law can produce visibly miscalibrated inference and challenge the honesty loop. A correct no-effect scenario under treatment-dependent measurement does not appear as a treatment benefit.

### Ambition-increasing additions

#### X1 — A statistical contract compiler

Extend the existing typed claims and registries so a study is an executable mathematical object: estimand, population, intervention, sampling unit, filtration, stopping rule, null, test, error budget, missingness and authority consequence. Generate the scorer, acceptance predicate, human explanation and adversarial null fixtures from this contract. This attacks the recurring problems above at their common source: correct formulas linked to the wrong null, population or dependence assumptions. A certificate should explain exactly which conclusion follows from which evidence and assumptions.

#### X2 — An experiment-design and causal-learning engine

The plan already proposes pilots and EVSI. Connect them into a persistent engine that chooses measurement, randomized blocks, sensors, treatments and timing to distinguish models while respecting operational constraints. Accumulate short-horizon mechanistic evidence and long-horizon growth evidence under separate estimands. Include interference-aware trials across haul/mill markets, sequential enrollment, precommitted adaptive allocation and transportability tests. This is a route to increasing useful real-world evidence rather than waiting passively for slow public series.

#### X3 — Decision-specific robustness certificates

The weakest-input lattice is valuable for provenance, but a decision should also be allowed to prove that an uncertain input cancels or cannot flip its result. Example: two options both contain the same unknown land-value term; their difference may be exact even though each total has an Assumed input. Add certified sensitivity/cancellation/irrelevance transforms that preserve the provenance trail while proving the final contrast independent of that uncertainty. This should be formal reasoning with proof obligations, not manually dropping inconvenient inputs. Generalize FlipMargin to joint perturbation budgets and Pareto tradeoffs across model families.

#### X4 — A permanent numerical and assurance adversary

Keep the fixed regression suite, but add a separately maintained generator that searches for counterexamples to the actual invariants: ties, atomic distributions, rare extreme losses, boundary arithmetic, stale writers, cancellation races, calendar edge cases, hidden selection and invalid interval transformations. Its objective is to produce a small reproducible failing case, which becomes a new named fixture. This increases innovation velocity by making the most ambitious numerical and autonomy claims easier to defend.

### Validation notes

No source files or repositories were modified. Calculations independently checked in Python/SciPy 1.17.0: Cox error integration, tie-monitor update, rare-tail t-test counterexample probability, exact rational bit widths, time denominators.  The source links above are direct primary references; all substantive numerical counterexamples are our own derivations.

Related entries: FS-07 covers detection thresholds and dynamic occupancy; M20 covers observation-law misspecification; EC-04 covers nonlinear interval propagation; EC-06 covers causal confounding; A01 covers the gate-recorder bootstrap.


## Part III: Forestry science and spatial systems

### What should be preserved

The strongest choices are the separation of inventory evidence from regenerable projections; explicit unit, moisture, log-rule and temporal bases; joint realization IDs; debiting removals before final yield; independent schedule checking; legal constraints; independent FVS parity versus empirical skill; distinction among physical carbon, protocol credits and additionality; uncertainty-aware salvage; and deliberate treatment of unknown data. These are substantive strengths. The revisions below make these mechanisms more expressive and scientifically valid rather than replacing them with a simpler timber spreadsheet.

### Priority findings

| ID | Priority | Kind | Main change |
|---|---|---|---|
| FS-01 | P1 | Defect/gap | Preserve geometry connectivity, not only exact covered area |
| FS-02 | P1 | Defect | Correct the claim that exact polygon coverage makes finer resolution useless |
| FS-03 | P1 | Gap | Compile ground metric and vertical-reference semantics for slope, distance and bearings |
| FS-04 | P0 | Statistical defect | Stop fitting growth after discarding all nonpositive observed increments |
| FS-05 | P1 | Schema gap | Carry censoring/exposure and measurement protocols into the I/O-free fitting corpus |
| FS-06 | P0 | Delivery gap | Add the missing FS-2 biological-model implementation and validation packages |
| FS-07 | P1 | Inference defect | Separate informative negative surveys from permission to act; use dynamic occupancy |
| FS-08 | P1 | Model defect | Make wind exposure depend on canopy structure and density, not height alone |
| FS-09 | P1 | Model gap | Add compatibility and covariance contracts for mechanism-axis combinations |
| FS-10 | P1 | Model gap | Define joint treatment responses and prevent double-counting endogenous release |
| FS-11 | P1 | Domain/schema gap | Separate CAR crediting, issuance, permanence and record-retention clocks |
| FS-12 | P1 | Domain/schema defect | Separate uncertain exclusive origin from physical blended-load composition |
| FS-13 | P1 | Specification defect | Permit costs of satisfying obligations while forbidding paid violations |
| FS-14 | P0/P1 | Acceptance defects | Fix endpoint-only response checks, illegal hold columns, and protocol date drift |
| FS-15 | P2 | Model contract | Make reduced-surface fixed conditions and output semantics explicit |
| FS-16 | P1/P2 | Extension | Add operationally meaningful ecological and soil-water state |
| FS-17 | P1/P2 | Extension | Add prescribed fire and fuel treatment to the action grammar |
| FS-18 | P2 | Extension | Turn the field lane into a prospective causal learning network |

### FS-01 — An area atom is not a topological atom

**Location:** §13.4, 1888–1927 and 1932–1938; §16.3, 3237–3248; §16.5, 3388–3389; BD121/127/138/351/352.

**Anchor:** The compiler groups a cell's faces by the six sets of covering units. `CoverageAtom` stores membership slots and area. `FootprintRef` is a set of `(CellId, idx)` keys. `Adjacency` is between `UnitRef`s. The scheduler then promises connected components of active cut footprints, including partial/historic openings and excluding retention.

**Problem:** Grouping faces solely by identical layer memberships can merge disconnected pieces inside a cell. Area conservation survives, but connectivity does not. Unit-level adjacency also does not say whether two *currently cut portions* touch. Exact union area cannot recover that information. A new generated event boundary may split an existing atom, yet the current footprint type can only select whole atom IDs.

**Counterexample:** A stand has two cut portions separated by an uncut retention strip. Each portion touches a different neighboring opening. A unit-adjacency graph connects all three stands even when their active cut footprints form two disconnected openings. Conversely, a narrow connector can make a large connected opening without significantly changing area. Both cases can have identical aggregate coverage rows.

**Revision:** Preserve a compiled topological complex: distinct connected face IDs, edge/vertex incidences, and edition-specific contact/gap relationships. A footprint must reference the actual active faces and an adjacency representation sufficient for the rule being checked. New cut/event geometries must either be compiled into an immutable refinement, with an amendment map, or carry an explicitly conservative approximation and error envelope. The runtime can remain coordinate-free: compiled incidence is enough. Do not merge disconnected faces merely because their membership tuples match.

**Acceptance:** Add equal-area/different-topology fixtures: retention strip, narrow connector, hole, corner-only contact, two disjoint pieces in one cell, fixed external opening, and a future event splitting an existing atom. Require the independent checker to match exact polygon-union connected components and areas under each rule edition. A whole-stand adjacency graph must deliberately fail these fixtures.

**Confidence:** High that the published DTOs lack the sufficient connectivity contract; implementation might add it, which is why it should be in the plan before encoding FMT-LB-1.

### FS-02 — Exact polygon coverage fixes an area error, not resolution error in general

**Location:** §13.3, 1826–1833; §13.10, 2112–2116; contrast §33.8 MVC-1, 9079.

**Anchor:** “10 m everywhere buys nothing”; “Every source raster is 30 m anyway.”

**Problem:** Exact overlap removes binary rasterization error conditional on the source geometry. It does not recover sub-cell vegetation structure, canopy gaps, stream crossings, fuel connectivity, road surfaces, wind edges, or local terrain extremes. The plan itself later admits 1 m DEM/CHM and Sentinel data. USGS documents 1 m products, approximately 10 m seamless terrain, and lidar source data. [S1]

**Revision:** Retain 30 m as the economical *default analysis index*, but make resolution a per-process decision. Add native-resolution source support, adaptive refinement, and a `ResolutionCertificate` reporting positional error, source support, aggregation error and decision sensitivity. Finer resolution should be requested by a process's error budget, not restricted to slope rules. Expensive fine geometry can still be compiled offline and distilled into compact sufficient statistics.

**Acceptance:** Demonstrate convergence or a stable decision under 30/10/1 m or native-resolution variants on selected slope, retention, road-crossing and fuel-connectivity cases. Where the recommendation changes, expose the change and the extra data's value. This is an increase in scientific capability with targeted computational cost, not a requirement for a 1 m national simulation.

**Confidence:** Very high on the false generalization and the public-data fact; the best refinement policy remains a design decision.

### FS-03 — Ground slopes and distances need metric semantics, not just a CRS round trip

**Location:** §13.4, 1875–1886, 1894–1906, 1950–1953, 1980–1990; GATE-GEO-02/LB-04, 2068–2080; BD136/138/143/145.

**Problem:** The plan uses Albers equal-area CRSs, derives Horn slopes on projected grids, rotates aspects by a single tile convergence, and stores route lengths/bearings as scalars. Equal-area does not mean equal-distance or conformal. Snyder's USGS manual explains that Albers meridional and parallel scales are reciprocal. A rotation corrects grid north but not anisotropic scale. [S2]

**Reasoning:** The area-preserving map `x=2u, y=v/2` has determinant one. A physical plane `z=.1u` becomes `z=.05x`; a naive projected gradient reports half the true slope. Real projection distortions are much smaller, but the counterexample proves area preservation cannot establish slope correctness. Coordinate round-trip parity proves implementation parity, not ground-distance accuracy.

**Revision:** Compile local metric/Jacobian corrections or calculate terrain and line lengths in a suitably accurate local frame, with distortion bounds propagated to rule thresholds. Store a ground-versus-grid distance basis. Bound variation of convergence within a 30.7 km tile rather than assuming one scalar is universally adequate. Include elevation units, vertical datum and source epoch. Clarify that *reading an admitted NAVD88 DEM* is allowed while *unregistered vertical transformation* is refused; 3DEP elevation commonly uses NAVD88, so “vertical datum → 132” cannot literally reject all such inputs. [S1, S3]

**Acceptance:** Known geodetic surfaces at multiple locations and headings; long routes crossing tiles; comparisons to geodesic/local-frame oracles; threshold cases that become Indeterminate if the total error straddles a slope or buffer limit. Make vertical-reference mismatch distinct from horizontal CRS mismatch.

**Confidence:** High on mathematical insufficiency; an explicit distortion policy could satisfy this without changing the overall architecture.

### FS-04 — Positive-only observed growth creates selection bias

**Location:** §14.1, 2147–2154; §14.8 parameter recovery and holdout; BD166–169, 10180–10183.

**Anchor:** “Keep live-to-live positive DDS … for log-OLS and report excluded nonpositive DDS.”

**Problem:** Excluding observations based on a noisy measured response changes the estimand. Reporting the exclusions does not remove the bias. Diameter tape measurements can generate negative apparent increments even when underlying growth is nonnegative; a Forest Service-hosted research paper explicitly models this measurement issue using latent growth and multiple data sources. [S4]

**Counterexample:** If observed increment `Y` is pure `N(0,σ²)` measurement error, keeping only `Y>0` produces mean `σ√(2/π) ≈ .797885σ`. The method invents positive growth from a zero-growth population. Near-zero and slow-growing cohorts are affected most, exactly where mortality and thinning economics may be sensitive. Logging retained responses does not repair truncation; it changes the positive-subpopulation target further.

**Revision:** Fit the measured diameter endpoints jointly with a latent growth process and an explicit error/rounding model. Alternative legitimate choices are a correctly normalized truncated likelihood with a clearly limited estimand, a hurdle/censoring model where biologically justified, or robust errors-in-variables estimation. Record measurement-height changes, bark/season changes, damage and remeasurement corrections separately. Selection of live-to-live survivors also needs an explicit joint growth/survival estimand; do not silently equate survivor growth with unconditional cohort growth.

**Acceptance:** Simulations with known zero/low growth, symmetric endpoint error, rounding, changing measurement heights, and informative mortality. Recovery must hold on the full roster, including negative and zero observed increments. Compare the current positive-only estimator as a planted biased foil. Real holdout reports should stratify low growth and small stems, not only aggregate coverage.

**Confidence:** Very high; this is a demonstrable statistical defect in the specified estimator, not a disagreement about forestry model preference.

### FS-05 — The fitting DTO cannot express the promised censoring rule

**Location:** §14.1, 2150–2153; §14.4, 2461–2468; BD166/167. Measurement conventions: §8.4, 753–782; `WorldTreeSlab`, 2353–2356; glossary 11318.

**Anchor:** The fit must censor known removals at their recorded removal time, while `FiaPairTree` exposes only `status: Removed` and `FiaPairRow` has a common `remper_y`.

**Problem:** A pure fitting module cannot reconstruct a tree-specific censoring time omitted by its compiled corpus. More broadly, planned harvest is potentially informative censoring, not automatically independent censoring: trees and plots are harvested for reasons related to value, growth and condition.

**Revision:** Add explicit at-risk intervals, censoring/detection intervals, known removal time or known missingness, cause/status protocol, and measurement provenance to the compiled DTO. Define which mortality estimand is desired and which assumptions permit censoring removals. Add sensitivity or joint competing-risk models where harvesting is informative. Do not treat Bayesian prior invertibility as identification.

**FS-2 sub-item:** `MeasurandId.method` provides a good place to bind diameter protocol, but the raw slab `dbh_in` must have a documented normalization contract. BC breast height is 1.3 m; FIA typically uses 4.5 ft and explicitly distinguishes root-collar or exceptional measurement heights. [S5, S6] Changing inches to centimeters does not correct a different measurement position. Bind breast-height/reference-height, uphill/leaning-tree rule, bark basis, age-reference convention, and measured versus estimated status. Normalize through a declared taper/conversion model only where justified.

**Acceptance:** Two stems in the same plot, one removed at year 1 and one observed to year 5, must retain different exposures. Unknown removal timing remains explicit. A US/BC import with identical numerical diameters but different height conventions must not silently become identical raw model state.

**Confidence:** Very high on the missing time field; high on the need to declare informative-censoring assumptions; this is not a claim that all removals necessarily require a complex model.

### FS-06 — FS-2 has geometry beads but no biological-model delivery path

**Location:** §14.1, 2131–2133; §14.4, 2482–2495; OPEN-GROW-6, 2894–2896; WP05, 10158–10204; WP15, 10530–10566.

**Problem:** The plan names M-FVS-PN/WC, ORGANON OC/OP, M-FIA-West, M-FIA-BC, western height/mortality equations, and hemlock/BC regeneration. The acceptance packages implement SN and Gulf-South FIA. BD470–472 then build FS-2 Landbase, cable costs and scheduling, with no bead that implements, fits, or validates the named FS-2 growth members. A tree schema accepting a species code is not a qualified growth model for that species. Under the plan's own validity rules, the intended result can be a geometrically valid FS-2 world with no applicable biological model.

**Revision:** Add explicit FS-2 work packages for species/taxon and region crosswalks; PN/WC and ORGANON oracle builds/lifts or alternative admitted members; BC ground-plot schema and licensing; regeneration and ingrowth; uneven-aged/mixed cohorts; measurement protocol conversions; coastal treatment response; disturbance coupling; and held-out regional skill. Make BD470/472 and M3 capability claims depend on those receipts. A program may intentionally ship a sensitivity-only FS-2 lane, but that must be the explicit capability and evidence ceiling.

**Ambition:** Replace the bet “no schema change” with backward-compatible version evolution plus immutable FS-1 replay. A regional expansion should discover missing biology without being penalized for an additive schema version. `BET-GROW-6` already mentions a schema ADR; make the acceptance contract consistent with that escape path.

**Acceptance:** An out-of-region or unqualified species fixture refuses; a genuine western/BC fixture passes the appropriate biological model and domain gates; FS-1 old artifacts replay through their original schema version. Separate model availability from predictive skill and from computational parity.

**Confidence:** Very high on the work-package omission. Whole-file searches find the named western members only in the descriptive biology sections, not their implementation acceptance rows.

### FS-07 — Low detection probability is weak evidence, not no evidence

**Location:** §7.4, 550–563; §21.3 ADR-RISK-06; §21.5, 4807–4810; §21.7 INV-RISK-4; BD047/367/385.

**Anchor:** Negative surveys update belief only when `q ≥ q_min`, with default .5; A2 uses `1−q*g(t)` and later becomes A1/no likelihood.

**Problem:** A clearance requirement may reasonably demand a minimum detection probability. Bayesian inference does not have a discontinuity at .5. A calibrated test with `q=.4`, perfect specificity and prior presence .5 gives posterior presence `.3/(.3+.5)=.375` after a negative. Throwing that evidence away forces the posterior to remain .5. Repeated weaker surveys can collectively be strong evidence. [S7]

**Time problem:** An old observation remains an observation of the past. Current occupancy changes through colonization, spread, local extinction and treatment. Multiplying old detection by a decay scalar is a heuristic, not a general filtering equation. For the plan's own `p=.3,q=.8` example, survey-time posterior is `3/38`. With subsequent colonization .2 and extinction zero, next-time presence is `3/38 +(35/38)*.2 = 5/19 ≈ .263158`; it is not obtained by blindly deleting the old evidence. Dynamic occupancy models explicitly separate observation and state transitions. [S8]

**Revision:** Keep every admitted survey likelihood with survey time, footprint, effort, detection and false-positive uncertainty. Propagate to the present through a state-transition kernel; where unknown, report bounds or a sensitivity family. Apply `q_min`, expiry, or mandatory resurvey rules to *authorization/clearance claims*, not to whether the observation exists or can inform belief. A1 should distinguish “zero/unknown sensitivity” from “known low sensitivity.”

**Acceptance:** Continuous posterior changes around q=.5; multiple low-sensitivity surveys; false positives; correlated repeated effort; partial coverage; colonization/extinction fixtures; old evidence remains in the historical posterior while current eligibility expires. An action can remain blocked even when belief changes.

**Confidence:** Very high. This is an inference/authority conflation, and the revision preserves conservative action guards.

### FS-08 — A height-only wind profile cannot measure many thinning effects

**Location:** §21.3 ADR-RISK-05, 4739–4747; §21.5, 4797–4806; BD474, 10540.

**Anchor:** `d=.67h` and `z0=.10h` from top height, “so thinning and growth move the profile.”

**Problem:** Thin from below while keeping dominant-tree height fixed. Under the specified formula, displacement and roughness do not change at all. Real canopy drag also depends on frontal/leaf area, spacing and shelter. Raupach derives roughness/displacement from canopy height *and area index*. Forest Research's own ForestGALES documentation lists spacing, thinning, soils, rooting depth and edge acclimation among wind-risk inputs. [S9, S10]

**Revision:** Retain the fixed ratios as a named baseline/sensitivity member. Add a density/area-index-dependent aerodynamic member, edge distance/orientation and time-since-exposure, canopy reconfiguration/gust treatment, and root-plate/soil-moisture anchorage. Avoid using an above-canopy logarithmic profile as an unqualified within-canopy load model. Clear-wood MOR is a material input; it does not alone specify the failure resistance of a defective, tapered, living tree/root system.

**Acceptance:** Same height/different density must generate the intended change in aerodynamic exposure; thinning from above and below need separate cases; new versus acclimated edge; wet versus dry anchorage; crown/defect sensitivity. Compare contrasts against an independent wind-risk model and empirical event cases, while retaining the current uncertainty ceiling.

**Confidence:** Very high on the invariance counterexample; parameterization choice and empirical accuracy remain research questions.

### FS-09 — Mechanism modularity needs a joint-coherence contract

**Location:** §14.3 ADR-GROW-02/03, 2209–2229; §14.4 `GrowthFamily`/`WorldDraw`, 2397–2410; variance argument 2181–2182.

**Problem:** Mixing diameter, height, crown, mortality, density and treatment mechanisms is an excellent way to expose uncertainty. But independently valid marginal modules need not form a coherent joint forest. Correlated parameter estimates, shared calibration data and compensating model errors are currently represented mostly by lineage flags. A combination can produce implausible height/diameter trajectories, crown competition or density release while each axis remains within a marginal validity box.

**Revision:** Register compatible bundles and joint parameter laws, cross-axis invariants and cross-axis discrepancy terms. Allow deliberate incoherent mixtures as adversarial worlds, clearly identified, without letting them accidentally define calibrated beliefs. Add hierarchical regional/site/genetic/sensor biases. Preserve common draws across stands while allowing spatially structured residuals and stand-level variability.

**Numerical note:** The 99.9% common-mode argument assumes independent stand errors. With 2,500 stands and stand SD .077, the ownership SD is .154% under independence. Under an illustrative equicorrelation .05 it is 1.728%, and the stipulated 5% common bias contributes 89.3% rather than 99.9% of total variance. This is a sensitivity calculation, not an empirical estimate of forestry correlation. It shows that memory/particle-allocation decisions should be supported by estimated covariance or robustness analysis, not the single independence calculation.

**Acceptance:** Calibration and conservation of joint trajectories; planted impossible axis combinations; correlated-error forests; W and within-stand particle convergence at action boundaries. Show which decisions change when spatial correlation is introduced.

**Confidence:** High as a consequential missing joint contract; not a claim that modular axes are inherently invalid.

### FS-10 — Treatment cards need interactions, causal targets, and multi-output responses

**Location:** §14.4 `ResponseCard`/`ResponseForm`, 2385–2388; §15.3 ADR-REG-04; §15.4 treatment table, 3069–3076; BD171/181.

**Problem:** Individual DDS/height/site-index/survival/max-density modifiers do not specify how combined treatments interact or which endogenous effects the base model already contains. Thinning already changes BA/PBAL and therefore growth; adding a release multiplier can count the same effect twice unless the card estimates a residual relative to that reference model. Genetics, density, weed control, fertilization and water limitation interact. A treatment can also alter wood density, branchiness, taper, disease risk and product quality, not only stem volume.

**Evidence:** A publicly available Louisiana loblolly factorial experiment varies fertilizer, weed control and litter; combinations do not support a universal product-of-independent-effects rule, and some combinations affect survival adversely. [S11] This provides a concrete accessible source, not a generic demand for proprietary trials.

**Revision:** Each response must declare its causal estimand, reference model/regime, dose, time since treatment, site/species/genetic support, interaction assumptions and covariance across affected outputs. Add a treatment-effect graph with jointly calibrated combinations and explicit residual/total-effect distinction. If interactions are not identified, expose bands and choose targeted experiments rather than silently multiplying cards. FIA background predictions should be described as conditional on its observed management mixture, not automatically “untreated” just because detailed treatment intensity is unavailable.

**Acceptance:** Factorial trial holdouts, combinations held out as combinations, repeated-dose saturation, fertilizer under water stress, and a no-double-counting thinning foil. A density treatment that increases cubic volume but lowers product quality must be able to lose economically.

**Confidence:** High as a modeling gap and important extension; not proof that the plan intended naive multiplication.

### FS-11 — CAR's permanence clock is not simply project start plus 100 years

**Location:** §22.1, 4986–4991; §22.4, 5067–5076; §22.6, 5123–5125; BD477/480.

**Problem:** `CarbonProject` contains `start` and a single `commitment: Days`. This is too weak unless carefully defined. The checked v5.1 protocol distinguishes a 100-year crediting period from monitoring/verification for 100 years following each issuance; record retention runs after final issuance. The official title/adoption date is July 20, 2023, not the July 14 date embedded in the filename. [S12]

**Revision:** Add distinct calendar-aware clocks for crediting, issuance/vintage, rolling permanence monitoring, verification cadence, records, termination and transfer. A later issuance extends the relevant obligations. Preserve protocol-version interpretation and registry acts. Make the obligations graph and terminal valuation price the remaining monitoring and reversal burden, not just the remaining revenue period.

**Acceptance:** Issuances at project years 0 and 20 must not release the second issuance's obligation at year 100; later land transfer must not silently erase liability; calendar anniversaries and a last-issuance correction must update descendants. Read the admitted protocol rows before treating these as executable legal determinations.

**Confidence:** Very high on the protocol distinction; the current scalar might be intended as a dynamically recalculated value, but the necessary semantics are not specified.

### FS-12 — Uncertain origin and physically blended origin are different models

**Location:** §24.3 ADR-FIELD-04, 5478–5487; §24.4, 5516–5521; BD488.

**Anchor:** `Mixture` marginalizes per-candidate posteriors; weights are “origin uncertainty, never a volume allocation.”

**Problem:** That is correct for a load that came wholly from A or wholly from B, with uncertainty about which. It cannot describe a load physically containing material from both. A categorical-mixture likelihood `Σπ_i f(y|q_i)` differs from a compositional mass-balance likelihood based on `y≈Σq_i`. Treating a truly mixed deck as exclusive-origin uncertainty cannot yield the right depletion or chain-of-custody accounting.

**Revision:** Keep `ExclusiveOriginHypothesis`, and add `PhysicalComposition` with known/uncertain source contributions and an explicit deck/lot/transfer flow network. Enforce total mass/volume conservation on a common basis; carry moisture and grade transformations separately. Use weighbridge, loader, harvester and stockpile observations as constraints. Partially identified source allocations can remain bounds without inventing a point split.

**Acceptance:** Distinguish (A-or-B) from (A-and-B); a 40+60 t physical blend; repeated deck withdrawals; carry-over inventory; changing moisture; merged/split lots; uncertain but conserved source allocations. The output must conserve total depletion and never deplete both candidates fully.

**Confidence:** Very high on the statistical distinction and the schema's stated limitation. This extends the current honest refusal path into a useful capability.

### FS-13 — Costs of complying must enter economics

**Location:** §23.3 ADR-OBL-02, 5254–5260; §23.4 `RequirementEffect::Cost`, 5329–5334; §23.5 INV-OBL-1, 5372; §15.4 CashItem::Obligation, 3049–3050; BD382/387.

**Anchor:** “No law-bound requirement appears as a term in an objective, score, reward or penalty.”

**Problem:** Literally, that forbids accounting for mandatory replanting, culverts, monitoring or permit fees, despite explicit cost/event types elsewhere. The sound principle is that paying a penalty cannot make an unlawful action feasible. It is not that satisfying a requirement has no economic cost.

**Revision:** State: law-bound feasibility cannot be relaxed by price, penalty, enforcement probability or expected fine. Conditional on lawful feasibility, all costs and opportunity costs of satisfying requirements enter the cash-flow and capital-allocation calculation once, with the correct authority and basis.

**Acceptance:** Two lawful alternatives with different compliance costs can rank differently; an unlawful higher-NPV alternative remains excluded regardless of the fine. Test both together so a broad guard cannot accidentally zero legitimate compliance costs.

**Confidence:** Very high; this is a written contradiction, readily fixed without weakening the policy.

### FS-14 — Three acceptance rows weaken or contradict the governing design

#### A. Endpoint-only response-band checks can certify the wrong sign

**Location:** §15.4, 3055–3058; BD184, 10198.

The main section correctly says endpoint agreement does not prove stable sign. BD184 concludes with “ResponseBand checks both ends.” For `f(x)=(x−.5)²−.1` on [0,1], both endpoints are +.15 and the middle is −.1. Replace the acceptance criterion with a supported sign enclosure over the full joint uncertainty domain, or certified monotonicity plus endpoints. Otherwise return Indeterminate. Include this quadratic as a planted negative. **Priority P0 for certified recommendation correctness; confidence very high.**

#### B. Hold columns must be lawful

**Location:** §§15.3 and 16.3 explicitly allow mandatory-action-only menus; BD352, 10393, requires the hold column always present.

Replace this with “the lawful outside option when one exists, otherwise the required mandatory-action alternatives or an infeasibility receipt.” An overdue reforestation obligation must not acquire a free indefinite-hold escape. Test a menu with no lawful hold. **Priority P1; confidence very high.**

#### C. The protocol filename date is not its adoption date

**Location:** §22.1 says July 20, 2023; BD477, 10543, says `adopted 2023-07-14`.

Pin July 20 as the protocol date and retain the July 14 filename unmodified as its locator. Generate the bead value from the registry row to prevent repetition drift. [S12] **Priority P2; confidence very high.**

### FS-15 — Reduced surfaces need explicit conditioning and output types

**Location:** §32.8, 8605–8648; BD464–466. §18's empirical model already has a validity box, so this is a strengthening of that design.

**Problem:** WS-KILN varies species, schedule, thickness and initial moisture. Airflow, loading geometry, board orientation, heartwood/sapwood, initial temperature and other conditions can be fixed by a study, but they must be bound and exposed as such. A surface's empirical `max_abs` over 30 cell-center checks is an observed interpolation residual, not a uniform error theorem or an estimate of simulator-to-reality discrepancy. A `stress_flag` represented as a generic dimensionless output can also be improperly interpolated into a fractional flag.

**Revision:** Bind every omitted-but-causal condition as a fixed study input with a validity/invalidation rule; expand axes adaptively when needed. Separate numerical surrogate error, simulator discrepancy and input uncertainty. Mark `max_abs` as an empirical held-out maximum unless an enclosure proof exists. Give categorical/boolean/event outputs an explicit evaluation contract rather than numeric multilinear interpolation. For a risk flag, consider continuous physical stress margins plus a separately specified classification rule.

**Acceptance:** Changing a fixed airflow or load setting rejects or selects a new surface; discontinuity and regime-boundary tests; separate external empirical validation; surface refinement based on decision error rather than only mean interpolation error. Preserve the useful offline worker architecture.

**Confidence:** High as a contract gap; no assertion that every omitted factor must be a free axis in the first worker.

### FS-16 — Add soil-water-ecosystem state that actually affects decisions

**Location:** §§13–16 and 21–23; §32 downstream soil cards; the only explicit biodiversity market entry is §22.5, 5096. No implemented hydrology, nutrient, compaction or habitat-connectivity process was found in the assigned domain and acceptance sections.

**Kind:** Ambitious extension, not a claim that the original plan promised a full biophysical research model.

**Proposal:** Build a reduced but stateful ecology layer with soil water storage, rooting restriction/compaction, nutrient capital, litter/coarse woody debris, understory and regeneration competition, hydrologic routing/road-stream connectivity, and habitat structure/connectivity. Use the same evidence, conserved-flow and bounded-response infrastructure. Each state variable must earn its place by changing a named decision, not by making a prettier simulation.

**Why it matters:** The system already optimizes residue outlets, logging season, roads, silviculture and repeated rotations. Those choices can alter the next rotation's productive state and the landscape's water and habitat outcomes. Fixed site index plus an isolated response multiplier cannot represent all those feedbacks. USDA's Long-Term Soil Productivity work supplies directly relevant multi-treatment evidence; its results are site dependent, which argues for conditional models rather than an assumption that compaction or residue removal always harms growth. [S13] USFS/USGS studies also emphasize direct road sediment delivery and indirect hydrologic/channel effects, with substantial spatial variation. [S14]

**Deliverable:** A multi-rotation “site-capital balance” linked to timber, carbon and habitat; a culvert/road decommissioning optimizer; habitat corridors and retention mosaics; drought/regen adaptation choices; named ecological limits versus priced owner preferences. A water or biodiversity credit is a contract on measured/modelled ecological changes, not a substitute for ecological state.

**Acceptance:** Whole-tree harvest versus stem-only retention on contrasting nutrient sites; wet-season traffic versus dry-season operation; two equal-area retention layouts with different connectivity; storm after harvest; road removal with access cost and downstream benefit; repeated rotations with closing site-state constraints. Keep uncertainty visible and make the layer learn from field data.

### FS-17 — Fuel treatment is a major missing action, especially for the chosen wedge

**Location:** §15.4 action and treatment enums, 2379 and 3025–3030; §21 says fuel-treatment decisions are served; §32 contains fuel constants.

**Problem/opportunity:** The explicit action grammar lacks prescribed burn, mastication, fuel-break treatment, slash treatment or controlled understory management as first-class actions. “SitePrep” might hide some, but that does not give a repeatable midrotation fuel treatment its own state, outcomes, liabilities or weather window. The Forest Service's loblolly fuel-management work directly documents prescribed fire and alternative fuel treatments. [S15]

**Proposal:** Add typed treatment actions with treatment footprint, timing/weather window, prescription/effect uncertainty, fuel-stratum transitions, smoke/air-quality constraints, escape contingency, ecological outcomes, re-treatment clock, crew capacity and costs. Keep real execution under the existing authority system; simulation should nevertheless be able to compare burn, mechanical treatment, herbicide, removal and no treatment. Tie effects to stand structure, regeneration, carbon and habitat rather than a single hazard multiplier.

**Acceptance:** Same treatment at different stand ages/fuel moistures; slash left after thin; repeat-treatment decay; off-site smoke/exposure constraints; narrow fuel break changing connectivity; benefit versus short-term stress/mortality. This is a strong new flagship because it joins biology, physics, spatial planning, uncertainty, scheduling and authority.

### FS-18 — Use operational data to learn causal treatment effects prospectively

**Location:** §§14.7, 15, 24; scientific extension of the existing forecast/VOI/field ledger.

**Proposal:** Add an experiment planner and long-lived trial registry for operational forestry: paired stands, cluster-randomized treatment where appropriate, staggered rollout, factorial combinations, treatment adherence, pre-registered outcomes and measurement schedules. Use value of information to choose what to measure and where, and value of experimentation to select interventions that improve future decisions while respecting current constraints. Model spillovers and interference from shared pests, water, markets and fire rather than assuming independent plots.

**Practical data path:** StanForD2010 already publishes versioned XML schemas and production/reporting messages. Skogforsk lists 4.1 and makes a distinction between the standard's REST specification and actual known market implementations. That means a file-first, version-negotiated evidence adapter can be concrete now while vendor availability remains separately verified. [S16] Do not equate a published standard with permission to control equipment or a working tenant API.

**Deliverable:** A causal evidence factory: every treatment decision carries a learning opportunity; measurements update shared response cards; external validation cohorts remain protected; operator adoption and measurement quality are observable. Publish an open, synthetic-plus-public benchmark of treatment choices, action effects and economic regret under model misspecification.

**Acceptance:** Treatment intent versus execution mismatch; nonrandom adoption; common shocks and spatial interference; delayed remeasurement; model updates that improve trial holdout predictions; an experiment with no expected information benefit is rejected by its own VOI calculation. Preserve the separation between causal estimates and observed individual counterfactual truth (the methods section covers that taxonomy).

### Cross-section checks and non-findings

- Do **not** allege that the plan has no observation misspecification axis. §27 includes `ObservationModel(ObsBias)`. The methods review should strengthen the separation between truth sensor and analyst likelihood beyond identical parameters/bias families; matched-operator tests remain useful numerical calibration tests.
- Do **not** allege that nonanticipativity is wholly unchecked. The methods section found strong §27 F-8/F-9 noninterference properties with delivered observations fixed. §16 should cite and enforce that existing property, because grouping exact continuous sample histories alone can be vacuous.
- Do **not** call exact area arithmetic intrinsically wrong. The issue is the leap from area conservation to topology or physical accuracy.
- Do **not** argue that FIA plots can safely be de-fuzzed; the privacy/support restrictions are deliberate and sound.
- The economics section covers reaction-aware mass/element balances, black-liquor energy, and residue economic benefits. This report does not duplicate those findings.
- The integration review checked upstream availability. The inaccessible FrankenSim pin is a reproducibility issue, not proof that its claimed local source observations were invented.

### Suggested edit order

1. Correct deterministic specification conflicts: FS04 estimator, FS14 endpoint/hold/date rows, FS05 corpus fields, FS13 compliance costs.
2. Repair foundational contracts before freezing formats: FS01 topological faces, FS03 metric/vertical references, FS07 observation versus clearance, FS11 carbon clocks, FS12 composition.
3. Add FS2 biology acceptance packages and explicit regional measurement contracts.
4. Improve joint biology and treatments: FS08–10; split truth sensor and analyst likelihood with the methods section.
5. Add ambitious ecological/fuel/experimental programs with concrete acceptance cases, protecting the current wedge's delivery path while expanding the product's actual decision power.

### Primary-source bibliography


**S1 — USGS, 3DEP products and services.** [source](https://www.usgs.gov/3d-elevation-program/about-3dep-products-services). Supports native 1 m and approximately 10 m elevation data, lidar/source products and variable source quality. Do not infer national 1 m coverage from availability of a product class.

**S2 — Snyder, Map Projections—A Working Manual, USGS PP1395.** [source](https://pubs.usgs.gov/pp/1395/report.pdf). Albers directional scale tradeoff; official primary technical manual. PROJ's Albers documentation: [source](https://proj4.org/en/stable/operations/projections/aea.html).

**S3 — USGS DEM datum/resolution FAQ.** [source](https://www.usgs.gov/faqs/what-projection-horizontal-datum-vertical-datum-and-resolution-a-usgs-digital-elevation-model). Native geographic versus projected DEM products and vertical references. Official 1/3-arc-second catalog: [source](https://data.usgs.gov/datacatalog/data/USGS%3A3a81321b-c153-416f-98b7-cc8e5f0e17c3).

**S4 — Schliep et al. (2014), Modeling individual tree growth by fusing diameter tape and increment core data.** [source](https://research.fs.usda.gov/treesearch/48101); DOI [source](https://doi.org/10.1002/env.2324). Research article explicitly discusses negative apparent increments from diameter-tape measurement error and latent growth/data fusion.

**S5 — British Columbia Field Manual for Describing Terrestrial Ecosystems, tree measurements.** [source](https://www2.gov.bc.ca/assets/gov/environment/plants-animals-and-ecosystems/conservation-data-centre/field_manual_describing_terrestrial_ecosystems_2nd.pdf). 1.3 m diameter and age/count-height conventions. Current regulation example: [source](https://www.bclaws.gov.bc.ca/civix/document/id/complete/statreg/229_2020).

**S6 — FIADB User Guide, December 2024 v9.3.** [source](https://research.fs.usda.gov/sites/default/files/2024-12/wo-v9-3_dec2024_ug_fiadb_database_description_nfi.pdf). DIA, DIAHTCD, HTDMP distinguish the measured position and root-collar cases. A production adapter must pin its field-guide and database editions.

**S7 — MacKenzie et al. (2002), Estimating site occupancy rates when detection probabilities are less than one.** [source](https://pubs.usgs.gov/publication/5224176). Observation likelihood under imperfect detection. The numerical posterior example in this report is our own derivation.

**S8 — MacKenzie et al. (2003), Estimating site occupancy, colonization, and local extinction when a species is detected imperfectly.** [source](https://www.usgs.gov/publications/estimating-site-occupancy-colonization-and-local-extinction-when-a-species-detected); [source](https://pubs.usgs.gov/publication/5224260). The USGS publication page supplies the primary abstract. DOI [source](https://doi.org/10.1890/02-3090) .

**S9 — Raupach (1994), Simplified expressions for vegetation roughness length and zero-plane displacement as functions of canopy height and area index.** [source](https://doi.org/10.1007/BF00709229). The primary article abstract supports the canopy-height/area-index dependence; the numerical invariance example below is independent. The height-only invariance counterexample is our own reasoning.

**S10 — Forest Research, ForestGALES.** [source](https://www.forestresearch.gov.uk/tools-and-resources/fthr/forestgales/). Official model owner documentation specifying stand/site/spacing/thinning/edge inputs and its recommended support limits.

**S11 — Haywood et al. (2003), Influence of Fertilization, Weed Control, and Pine Litter on Loblolly Pine Growth and Productivity and Understory Plant Development Through 12 Growing Seasons.** [source](https://research.fs.usda.gov/treesearch/6754). Primary Louisiana factorial experiment, not a universal effect-size card. Follow-up at 15 growing seasons: [source](https://research.fs.usda.gov/treesearch/23369).

**S12 — Climate Action Reserve U.S. Forest Protocol 5.1.** [source](https://www.climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf). Relevant protocol sections: §3.4–3.5 (crediting/permanence), §8.3 (monitoring/issuance) and §8.4 (record keeping). Current official edition listing: [source](https://climateactionreserve.org/how/protocols/ncs/forest/). 

**S13 — USDA Long-Term Soil Productivity research.** [25-year overview](https://research.fs.usda.gov/treesearch/50269), with site-dependent responses; [15-year soil ecosystem services](https://research.fs.usda.gov/treesearch/47147); [root biomass and allometry under compaction](https://research.fs.usda.gov/treesearch/30642). No universal negative compaction effect is asserted here.

**S14 — Forest harvesting, hydrology and road sediment.** [source](https://research.fs.usda.gov/treesearch/62257) and [source](https://www.usgs.gov/publications/linkages-between-unpaved-forest-roads-and-streambed-sediment-why-context-matters). Primary papers on direct/indirect effects and spatial context.

**S15 — USDA, hazardous fuels management in loblolly pine.** [source](https://research.fs.usda.gov/treesearch/32484). Supports the relevance of prescribed burn/mechanical/chemical treatment decisions. Species review [source](https://research.fs.usda.gov/feis/species-reviews/pintae) is useful background; no operational burn prescription is proposed in this review.

**S16 — Skogforsk, StanForD2010.** [source](https://www.skogforsk.se/english/projects/stanford/stanford-2010/). Version 4.1 schema listing, 4.0 deprecation, regeneration reporting draft and separately specified REST API, with the owner's explicit caution that no known market implementations of that REST API are presently listed. Use files/adapters as the concrete initial integration.

### Local derivations checked

Python arithmetic checked: positive-half-normal mean0.7978845608σ; posterior.375 for p=.5,q=.4; dynamic-occupancy example3/38→5/19; response-band counterexample +.15/−.1/+.15; ownership error/correlation sensitivity above. These are mathematical counterexamples or sensitivities, not claimed empirical forestry measurements.


## Part IV: Economics, mills, markets, accounting, and data

#### Verified strengths to preserve

1. I independently reproduced the §20.3 FS-1 DCF using Python exact `Fraction` arithmetic, from the stated age distribution and cash rules. Results match: PAC operating PV $56,098,290.12500355; hybrid $60,385,232.571207814; terminal mark $73,255,938.71091437; discounted continuation $16,949,772.19782128; totals $73,048,062.32282484 / $77,335,004.7690291. The displayed cents are correct. Bare thinned land value is −$263.14770315005154/ac. The DCF itself is not an error.
2. Separation of retrospective price observations from executable offers is strong. So are exact cash bases, no vanishing cut lots, the contractual title/measurement distinction, explicit terminal-right extinguishment, common scenario indices, and withholding real execution until authority/evidence exist.
3. The plan does not claim simulated mill economics are measured actual-mill economics. Several proposed improvements below concern bias in the synthetic world, not an accusation of an already-made real-world claim.
4. The current public FA source still explicitly lacks inventory-profit elimination. The local, traceable management elimination fallback remains justified; do not delete it merely because a `fa consolidate` command exists.
5. A first reading suggested a WOOD-05↔WOOD-03 circular gate. WP-06 BD-215/216 clarifies that admission needs a data-window corpus, and BD-217–219 implement/test dispatch subsequently. Therefore this is an ambiguous cross-reference, not a demonstrated impossible dependency cycle.

### Highest-priority findings

#### EC-01 — Correct the REIT objective: distributable cash is not a distribution

**P0; definite under the currently permitted retained-cash policy; high confidence.** §26.6, lines 6095–6100, defines `ReitDistNavPerShare` as `Σ d_t·DistCash_t/Shares_t + d_T·NAV_T/Shares_T`, explicitly sourcing DistCash from §25.3 ADR-ACCT-08. That field is cash available after operating/investing/financing/reserve movements; actual payout is a separate mandate/distribution-policy choice (lines 6231–6232). NAV normally includes cash retained inside the company.

Counterexample at zero discount and one unchanged share: opening NAV 100, operating cash generation 10, distribution 9, retained cash 1. Closing NAV is 101. Actual shareholder wealth is 9+101=110. The stated objective gives 10+101=111. It rewards the retained dollar twice. With no distribution the overstatement is the full ten dollars. Arbitrary splits also change the raw per-share objective unless an initial-holder share cohort is explicitly maintained.

**Revision.** Separate `DistributableCash`, `DeclaredDistribution`, `PaidDistribution`, `RetainedCash`, and repurchase/issuance flows. Optimize discounted actual cash received plus terminal equity value for a specified initial investor cohort or split-adjusted initial share. Maintain an exact equity/cash/share roll-forward. Carry dividend payment dates, repurchase price/quantity, issuance price/quantity, capital contributions, splits and participation policy. Expose availability for distribution as a constraint/KPI, not the shareholder cashflow itself.

**Acceptance.** Retain-vs-distribute at a zero rate gives the same wealth absent taxes/frictions; a fair-NAV issue/buyback and a stock split do not manufacture value; borrow-and-distribute records matching debt; new equity is not operating gain; each cash dollar is included once. Update BD-524, which repeats the DistCash handoff.

#### EC-02 — Repair the loss-unit mismatch in the capital program

**P0; definite schema inconsistency; high confidence.** §26.6 explicitly gives REIT `U(x,s)` units of Money/share (6095–6097); §20.4 defines loss as a difference of U values. Yet `CvarLimit { alpha: Ratio, max_loss: Money }` at line 4606 is reused by all mandates and the DecisionCard. `Money` has currency/basis fields, not an objective denominator. A limit of $1m cannot be directly compared with a loss of $2/share.

**Revision.** Introduce a typed `ObjectiveUnit` / `ObjectiveValue` / `RiskBudget` carrying mandate, horizon, currency basis, numeraire and denominator/cohort. Alternatively do every hard-risk calculation in aggregate equity dollars at a fixed reference share count and derive per-share displays afterward. Keep return-ratio ceilings separately typed.

**Acceptance.** Compile/boundary refusal when Money is compared with Money/share or a ratio; doubling shares by a split leaves the aggregate economic risk decision unchanged. This is especially important because the plan otherwise makes basis mismatches unrepresentable.

#### EC-03 — Dry solids and water do not each conserve through a reactive kraft mill

**P0; definite scientific error; high confidence.** §18.4 lines 3946–3952, INV-MILL-1 (4097–4099), GATE-MILL-03 (4140–4143), and BD-373/376 (10414/10417) require separate dry-solids and water closure, with exact zero residual on simulated kraft/black-liquor fixtures. The first sentence of §18.3 (3914) requires a stage DAG.

The green/dry moisture identity is correct for drying or mechanical separation. It is not a conservation law for chemical reaction. Burning wood-derived organics transfers dry-solid carbon to flue-gas CO₂ and forms water; kraft recovery also consumes combustion air and processing chemicals, produces smelt, cycles sodium/sulfur/calcium, and has recovery loops. A perfect physical boiler would fail this stated zero-source dry-solids/water invariant, or implementers would introduce fictitious residual solids to make it pass. A DAG cannot directly represent the chemical recovery/recycle topology unless a cyclic subsystem is deliberately encapsulated or time-expanded.

**Revision.** Introduce explicit control-volume classes: mechanical/drying nodes close water and wood dry matter with zero reaction sources; reactive nodes close total mass and conserved elements with a stoichiometric source vector for chemical species; energy has its own balance. Track nonwood additives, process water, air, flue gases, ash/smelt, emissions and internal recycles. Permit a validated recycle/fixed-point component or explicit time expansion inside a process network. Integrate chemical kernels with FrankenChemistry/FrankenSim when available through a versioned port, without making whole-system readiness depend on a full chemistry solver.

**Acceptance.** Include cellulose-combustion, evaporation, resin-addition, black-liquor recovery and causticizing fixtures. Chemical species can change while element totals remain invariant. Internal recycle is neither new feedstock nor revenue. Keep the existing simple sawmill dry-matter tests.

**Primary evidence.** EPA’s kraft recovery diagram explicitly has white-liquor/lime loops, steam/electricity, fuel and CO₂; its recovery-furnace technical description lists combustion air, black liquor, auxiliary fuel, smelt and flue gases. Sources S1/S2 below.

#### EC-04 — Push uncertainty through nonlinear conversions; never apply the conversion to a half-width

**P0; definite mathematical error in the general rule; high confidence.** §17.7 line 3650 says `bound = T_i(h_i) + h_{i+1} + h_T`, with T the conversion card. §8 allows table/curve cards (793–796), and even its exact wet-to-dry moisture mapping is nonlinear.

Using the plan’s own exact moisture law `T(w)=w/(1−w)`, wet moisture 0.50±0.05 maps to dry moisture [0.8181818,1.2222222], around central value 1. The true upper excursion is 0.2222222. `T(0.05)=0.0526316`, understating that excursion by a factor 4.22. §8 explicitly calls this moisture mapping an exact law rather than a card, so use it as an illustration of the mathematical error, not a claim that the plan mislabeled that law. A directly admissible curve/table counterexample has knots `T(9)=81,T(10)=100,T(11)=121`: an input 10±1 produces excursions −19/+21, whereas querying `T(1)` either refuses as outside the [9,11] domain or, under a squared extension, returns 1. Geometry/taper transformations naturally create such behavior. Summing 95% intervals also needs an explicitly stated coverage interpretation; it is not automatically a simultaneous 95% guarantee.

**Revision.** For certified bounds use an outward-rounded image/enclosure `T([q−h,q+h], parameter_box)` and subtract intervals; for probabilistic reconciliation propagate a joint distribution including shared calibration error/correlation. Restrict the `T(h)` shortcut to homogeneous linear converters with a proven operator bound. An affine map `aq+b` propagates half-width as `|a|h`; its offset must never be applied to h. Distinguish deterministic enclosure from probabilistic coverage and a diagnostic conflict threshold.

**Acceptance.** Moisture counterexample, affine conversion, nonlinear taper/log-rule conversion, common scale-calibration bias, and anticorrelated errors. The existing 3% shrink KAT is a valid linear special case and should remain.

#### EC-05 — Do not turn mill receipts into a hard practical/nameplate capacity

**P0/P1; definite inferential mismatch; high confidence.** §33.8 steps 3–4 (9125–9138) allocate state TPO receipts and call the result a practical proxy, then set nameplate equal to practical. §19.3 copies that number without rescaling (4178–4182); §18.1 says T-Card costs/capacities are bounded by it (3902–3904). Appendix E.2 itself correctly warns `receipts ≠ capacity` (11044).

Observed receipts satisfy roughly throughput = available capacity × utilization, with utilization shaped by downtime, demand, inventory and procurement. A mill receiving 100,000 t at 50% utilization is not a 100,000-t nameplate mill. Setting both capacities to its receipts removes exactly the spare capacity needed for closure rerouting, recovery gains and brownfield expansion. Labeling the number Assumed does not repair its role as a hard upper bound. Equal allocation is a useful anonymous scenario input, not evidence of individual headroom.

**Revision.** Keep `ReceiptObservation` separate from `CapacityBelief` and `OperatingUtilization`. Treat receipts as a lower constraint on a compatible historical operating episode, with vintages and inventory movements, not the future capacity ceiling. Derive capacity scenarios from verified production disclosures, equipment configurations or explicit utilization ranges. Give T-Outlet a demand/receipt envelope; reserve hard engineering capacity for admitted evidence. Scenario-family uncertainty should cover both total regional capacity and its distribution across facilities.

**Acceptance.** Two worlds with identical observed receipts but different utilization/capacity must remain distinguishable and produce different feasible response to an outlet closure; spare capacity must not vanish on conversion from data DTO to market node. Preserve receipt conservation as a separate statistical reconciliation.

#### EC-06 — The opening/closure sign test cannot identify a causal market-response error

**P0; definite counterexample to the proposed interpretation; high confidence.** GATE-MKT-03 at 4379–4387 and BD-206 (10227) compares the last complete pre-event and first complete post-event TTPT prices, then excludes a structural response family after enough sign mismatches. §19.4 correctly acknowledges that TTPT is a volume-weighted, changing-sale-mix observation.

A genuine closure effect of −$2/t and a contemporaneous macro demand shock of +$5/t produce observed +$3/t. The family gets the closure mechanism right and nevertheless records a mismatch. Closures/openings are also endogenous to prices and capacity expectations. A mathematically valid sequential test does not turn an uncontrolled before/after contrast into the causal estimand or establish the required conditional null.

**Revision.** Distinguish (a) prediction of the complete observable price movement, which can be tested as a forecast, from (b) the causal response to a mill event, which requires an identification design. Register market/mix controls, event timing, anticipation windows, comparison baskets and uncertainty; use matched/synthetic-control/event-study diagnostics where their assumptions are supported. When causality is not identified, update an explicit ambiguity set or report consistency; do not eliminate a mechanism solely because the raw before/after sign differs. Retain no-skill/missing outcomes in the roster.

**Acceptance.** The −2/+5 example, an endogenous closure, common regional shock, anticipatory price movement, mixed product composition, and overlapping events must not falsely refute a valid structural response. A deliberately wrong complete-observation forecaster should still be rejectable. The methods section separately addresses the e-process’s outcome-dependent ≤1% skipping problem.

#### EC-07 — Preserve the announcement/availability clock in mill-event DTOs

**P0/P1; concrete lookahead pathway in the stated projection; high confidence.** `AnalogMillEvent` (9103–9105) has `at` and `notice_days`, but no document/public-availability/record time. Step 2 (9118–9124) reads `effective_date` and `document_date`, computes `notice_days=max(0,effective−document)`, sorts by effective date, and applies events through as-of.

A closure effective January 1 but first documented February 1 has notice_days=0, indistinguishable from an announcement made on January 1. A January 15 replay can therefore learn a February publication if the consumer filters only the retained effective time. This violates the plan’s otherwise excellent quad-temporal contract. Future events may legitimately be known before effect; past events can be learned late.

**Revision.** Bind the §8 temporal stamp and source snapshot to each event; retain document date and evidenced availability interval separately. `as_known_at` filters availability/record coordinates, `effective_at` determines state change after knowledge eligibility, and `notice_days` is derived display data. Same-effective-date events must retain distinct announcements/revisions, not be collapsed blindly as conflicts.

**Acceptance.** Future announced opening, late-known closure, revised announcement, canceled opening, retroactive restatement, and missing original publication. No as-of view changes when only a later publication is added.

### Material corrections and clarifications

#### EC-08 — One residue fate can create several legitimate economic effects

**P1; definite accounting/modeling restriction; high confidence.** §18.4 lines 3949–3952 and `ResidueDisposition` (4078–4080) force one of external revenue, internal fuel, avoided purchase, avoided disposal or waste liability. BD-373 mandates `black_liquor_no_fuel_credit`.

A physical lot should have a unique allocated fate. Its economic effect need not be one scalar category. Selling sawdust can both generate proceeds and avoid a baseline disposal cost. Recovering black liquor can simultaneously recover pulping chemicals and useful energy. The double-count to forbid is, for example, counting avoided purchased energy and a second identical energy credit—not the coexistence of genuinely different cash impacts.

**Revision.** Separate `PhysicalDisposition`/allocation from a counterfactual `EconomicImpactVector`: receipts, avoided external purchases, disposal changes, processing/haul costs, emissions liabilities, and conditional subsidies. Each economic line needs a unique obligation/cost/revenue identity and baseline. Internal coproduct transfers cancel on consolidation. Revise the black-liquor test to prohibit duplicate valuation of the same recovered service while permitting distinct chemistry and energy benefits. EPA S1/S2 support the dual recovery functions.

**Acceptance.** Sell residue for $20 while avoiding $5 disposal and incurring $3 haul: incremental value is $22, not $17 or $20. A $10 avoided fuel purchase cannot also be credited as a second $10 internal-energy receipt.

#### EC-09 — Physical custody, disputed quantity, receivable, and owned asset are different ledgers

**P1; definite need to qualify a blanket rule; high confidence.** §17.7 (3655–3660) and INV-WOOD-4 (3812–3814) keep excess discrepancy `Disputed`, “neither revenue nor loss,” until Resolve. Keeping unexplained material/accountability in a custody investigation is good. It does not establish that a missing physical lot still exists, is owned, is recoverable from the buyer, or retains its prior carrying value.

**Revision.** Keep immutable expected/observed quantities and evidence; use separate state for physical existence/location, title, contractual dispute/claim, receivable recoverability and accounting impairment/loss. Permit a supported physical/financial loss or allowance while a recovery claim remains under investigation. Never force the disputed-volume bucket to fabricate physical inventory. Date later recovery/reimbursement separately.

**Acceptance.** Confirmed stolen load with unresolved liability, scale error with later recalibration, title already transferred, denied damage claim, and partially recoverable receivable. The unresolved investigation survives, but credible loss cannot be indefinitely suppressed. IAS 2’s inventory loss/write-down rule is one primary example (S7), not a claim that all standing timber uses IAS 2.

#### EC-10 — Separate operational state transitions from accrual, tax disposal, and cash settlement

**P1; specification ambiguity with real valuation consequences; high confidence.** §17.3 (3542–3569) describes “Cash per state entered,” with payments at Measuring and one RecognitionEvent per entry. `PaymentTerms { net_days, holdback }` exists only on OutletOffer (3751–3757), while SaleContract and RecognitionEvent do not explicitly carry invoice/due/payment events.

**Revision.** Keep the state machine, but emit distinct cut/scale/acceptance/title/invoice/recognition/tax-disposal/settlement events, joined by source IDs. SaleContract must carry its payment/holdback/advance rules independently of later QuoteBook admission. DCF consumes actual or modeled settlement cash; accounting consumes recognition; §631 consumes its legally relevant disposal/cut date. Partial receipts, advance offsets, disputed holdbacks and default recoveries need their own schedules.

**Acceptance.** Same measured sale with net-0 versus net-60 must have equal gross accrual revenue but different cash timing, financing need and present value; a prepaid retained-interest sale cannot be counted again when cut; quantity acceptance alone is not proof cash arrived.

#### EC-11 — Generalize dispatch beyond a static min-cost flow when scheduling/queues matter

**P1; model applicability/extension; high confidence.** ADR-WOOD-08 (3693–3696) says dispatch is min-cost flow solved exactly and rejects discrete-event simulation because queues do not change routing. §17.6 explicitly prices queue/delay legs; §17.7 allocates physical crews, trucks, shifts and slots. Static flow is exact only for the encoded linear, separable network problem. Sequence-dependent machine moves, load batching, route-dependent cycle times, mill queue spillback and common truck/crew assignment are not generally represented by a static commodity network.

**Revision.** Specify an admission predicate for `LinearFlowDispatch`. Use a time-expanded network where that remains exact; add a resource-constrained scheduling layer and a small deterministic event simulation for the real chokepoints. Track which constraints are omitted from a relaxation and verify every schedule in the independent physical replay before calling it feasible. Network simplex remains a fast subproblem and useful lower bound.

**Acceptance.** Two individually feasible loads sharing one truck, a return leg consuming the next slot, one loader serving two landings, synchronized arrivals causing overflow, product degradation during queue, and a backhaul that changes the best route. The extension should improve decisions, not just add visual complexity.

#### EC-12 — A source-wide observation Boolean misclassifies derived remote-sensing products

**P1; confirmed catalog error and type weakness; high confidence.** §33.4 (8900–8902) puts `is_observation: bool` on the source. Appendix E.3 (11077) marks the combined GEDI L2A/L4A/L4B/ATL08 row Obs “Yes.” ORNL’s GEDI L4A documentation explicitly describes aboveground biomass *predictions* and prediction SE; L4B statistically infers 1-km biomass from sampled footprints (S3/S4). The raw observation, retrieved structure and model-based biomass estimate have different error mechanisms and shared training lineage.

**Revision.** Classify at field/product/method level: direct measurement, sensor retrieval, design-based estimate, model-based estimate, imputation, administrative report, simulation. Retain instrument error, retrieval/model covariance, coverage and training/calibration lineage. Split catalog rows and source IDs for L2A vs L4A/L4B; similarly audit NSVB-derived FIA fields, RAVG mortality estimates and other combined datasets. A derived observation can be valuable evidence without becoming independent measured biomass truth.

**Acceptance.** Lidar waveform admits as a sensor observation; its biomass model output cannot silently satisfy a direct biomass-measurement gate; two products using the same field calibration data do not count as independent confirmation.

#### EC-13 — Update the carbon-accounting rule register to the issued Topic 818 standard

**P1; verified factual update; high confidence.** §25.1 line 5661 still names “FASB’s environmental-credits project”; OPEN-ACCT-5 at 6027 asks whether the accounting model should be inventory or intangible. FASB issued ASU 2026-02, Topic 818, on May 19, 2026. Its official page specifies public-business annual periods beginning after December 15, 2027, other entities after December 15, 2028, and permitted early adoption (S5).

**Revision.** Add the issued standard, entity applicability, effective dates, adoption election, transition treatment, intended-use classifications, and asset/obligation presentation to a dated financial-accounting-policy registry, linked to but distinct from the tax-rule registry. Preserve historical pre-adoption policy, but do not leave the M4 carbon decision as an unconstrained inventory-versus-intangible choice. Distinguish financial credit accounting from the physical emissions/credit-eligibility ledgers.

**Acceptance.** Same credit and entity before adoption, on adoption, after adoption; compliance/noncompliance use; generated versus purchased; credits used for settlement versus voluntary activity; transition journal is distinct from operating cash or physical carbon change.

#### EC-14 — Make QoE rules distinguish correct accounting bases from manipulation

**P1; concrete false-positive problem; high confidence.** §25.3 class 6 at 5753–5754 flags inventory book value more than 20% away from units × current price. G-QOE-1 feeds these flags into recurring-score refusal (6256–6260; BD-516/518). Correct historical-cost inventory often differs substantially from replacement/current selling value. A commodity price increase is not an accounting defect; tax timber basis is not a current-value mark. IAS 2, for example, uses lower cost/NRV, not current replacement price (S7).

**Revision.** Type book basis, management/economic value, tax basis, replacement cost and NRV separately. Make class 6 a reconciliation/basis-divergence diagnostic unless the number is actually being misrepresented as another basis or unsupported recoverability exists. More generally, split `Diagnostic`, `Misclassification`, `PolicyBreach`, `ModelUnknown`, and `EvidenceFailure`; only the relevant defect should invalidate a metric. Continue to score a bad policy’s full economic outcome so the agent cannot escape evaluation by triggering a refusal.

**Acceptance.** A correctly costed $10 inventory with $15 current value is not automatically rejected as low-quality earnings; genuine overstated NRV, liquidation labeled recurring, and unsupported reclassification are caught. A lawful finite land sale can remain in total economic wealth while being excluded from recurring operating cash.

#### EC-15 — Correct the closed-period correction taxonomy

**P1; ambiguity; high confidence.** ADR-ACCT-03 (5684–5687) calls closed-period drift an “Adjusting estimate change.” Later OPEN-ACCT-6 correctly holds this path, so there is no implemented false posting to accuse. But an error, a change of estimate and a change of policy are different accounting determinations; a new row set is not enough to classify one. IAS 8 explicitly distinguishes prospective estimate changes from retrospective correction of material prior-period errors (S8).

**Revision.** Add `CorrectionClassification` with evidence-known-at facts, affected statements, accounting framework, materiality, determination, method and approval. Let the pinned FA restatement/case mechanism own the resulting journal law. The forestry bridge packages evidence and follows the chosen native path; it must not relabel errors as estimates to fit Original-only external-detail capability.

**Acceptance.** Newly learned inventory growth estimate, previously available ticket omitted in error, corrected unit conversion bug, adopted policy change, and late vendor revision must retain distinct determinations and statement effects.

#### EC-16 — Separate legal rights, commercial access, and the project’s distribution policy

**P1; restrictive product-policy choice, factual clarification and extension; high confidence.** §§19.8/33.3 and Appendix F.2 categorically put paid sources, OSM ODbL and “GEE prod” in T4 with zero ingest/fitting. A public-only distributable core is a legitimate project choice. It is not equivalent to a factual claim that all paid-source derivatives are forbidden or that Earth Engine cannot support commercial production. Google explicitly supports registered commercial Earth Engine projects (S6); the ODbL distinguishes databases, derived databases and produced works (S9); copyright does not itself protect facts, though contracts, confidentiality and database rights can still restrict use (S10).

**Revision.** Keep the default open corpus clean, but split `AccessEntitlement`, `AllowedUses`, `RedistributionObligation`, `Confidentiality` and `ProductPolicy`. Mark “excluded from public reproducible release” separately from “legally prohibited for any use.” Offer a tenant-isolated licensed evidence overlay when the actual license permits use, with private model artifacts and explicit export checks. Do not weaken the statutory FIA/TPO confidentiality guard. Commercial GEE admission must use the proper account/contract and dataset terms; no unlicensed workaround.

**Acceptance.** Same source with absent license, valid tenant license, public redistributable license and expired entitlement produces different allowed operations. Public builds remain free of restricted values; legitimately licensed private forecasts can still be useful. The legal source text and policy decision are separate versioned records.

#### EC-17 — Make the license-propagation type carry the obligations the prose already demands

**P1; schema/prose inconsistency; high confidence.** `LicenceSet` at 8869 stores only tier keys and notice entries. T3’s `IsolationBoundary` and `max_verbatim_bytes` are not in the set, and `NoticeEntry` does not retain T3 terms/digest. Later prose at 8953 explicitly says to persist source IDs/terms for every joined license including T3, and F.2 requires evaluating T3 per source. Thus the intent is right, but the central type does not implement it.

**Revision.** Store a sorted per-source rights/obligation reference set with exact terms version, allowed operations, isolation/export limits, attribution and derivation lineage. A tier can remain a summary display. The join should union obligations and intersect allowed uses where applicable; hashing a lossy tier summary must never become proof of export eligibility.

**Acceptance.** Two T3 sources with different isolation boundaries retain both policies through a join and through serialization, cache loading and detached export verification. T2 notice plus T3 no-raw-export both survive. This is a type repair, not a claim that all existing prose forgot rights propagation.

#### EC-18 — Re-establish a retrievable FA pin and qualify individual capabilities

**P1; directly observed integration risk; high confidence in observed access result.** The GitHub plugin returned 404 “No commit found for the ref b91345bc” when I fetched `README.md` at the plan’s §25/§34 pin. Default-branch access worked. This does not prove the revision never existed: it could be local, unpushed, rewritten or otherwise unavailable. It does mean the attached plan does not currently supply a retrievable immutable basis for its pin-specific assertions.

I froze the accessible public revision `f32c64a610fc1a3ab19f950d4f98057927ee29f9` (commit timestamp 2026-11-28T21:14:13Z). Its `crates/fa-cli/src/external_subledger.rs` supports detail/feed/verify-feed/reconcile-feed/manifest/verify-manifest (159–164), checks the 128-row limit (97–100), and emits Original for feed (229). `crates/fa/src/consolidation.rs` explicitly retains missing inventory-profit elimination (213–216). Same-book consolidation and certificates are present; cross-book consolidation is still unavailable. A broad claim that “consolidation is unavailable” is imprecise.

**Revision.** Require a full reachable commit SHA or independently archived source bundle, toolchain/executable digest, capability manifest and conformance receipt. Classify each upstream ask as supported/partial/absent at that pin. Do not infer that `reconcile-feed` supplies the exact same-head idempotency-key/batch absence proof needed for unknown-outcome recovery. Start isolated adapter conformance early; “no production FA calls before M4” should not forbid discovering an incompatibility in M0/M1. BD-524’s “after-tax lines returned by FA” should become forestry-pack tax results plus FA posting/report certificates—the plan assigns tax kernels to forestry, not an already-proven FA forestry tax service.

**Acceptance.** A clean environment can fetch/build the pin, reproduce wire goldens, distinguish partial/unknown publication, and establish exactly the advertised read-only recovery semantics. No repository was changed in this review.

#### EC-19 — Explicitly separate data admission and prospective dispatch validation

**P2; ambiguity resolved by bead context; high confidence.** §17.13 GATE-WOOD-05 mentions 24 dated windows “(GATE-WOOD-03)” while WOOD-03 is after WOOD-05. BD-215/216 and BD-217–219 make the intended ordering workable: first admit a tenant’s data, then implement/test dispatch.

**Revision.** Name `AdmissionWindowCorpus` and `DispatchValidationRun` separately; state whether admission is retrospective completeness/schema evaluation and ensure the performance holdout is not trained on or inspected through admission. Replace the misleading cross-reference with the named input contract. This is not a bead-graph cycle finding.

#### EC-20 — Fix return attribution, not just the displayed labels

**P2; mathematical underspecification; high confidence.** §20.6 says “Split every IRR into operating yield and appreciation” (4523), while `ReturnDecomposition` has two ratios and a mark source (4589). BD-213’s fixture juxtaposes a 3.8% multi-period IRR and a 1.33% year-one cash yield. Those are not automatically additive components of the same quantity. The plan already restricts TIMO IRR to one-sign-change cashflows (6100), so do not allege it entirely forgot multiple roots.

**Revision.** Specify exact dated wealth/NPV attribution first: operating cash, biological growth, price/land revaluation, financing, fees, tax and external capital. Define a reinvestment convention or counterfactual/Shapley rule before attributing a nonlinear IRR. Report first-year cash yield as its own horizon-specific KPI. Do not calculate “appreciation” by subtracting it from multi-period IRR.

**Acceptance.** Flat terminal prices with large early dividends, uneven harvests, capital calls, a partial asset sale and one-sign-change/nonconventional cashflows have explicitly defined outputs. Attribution sums to the chosen wealth/NPV identity; any IRR attribution names its convention.

#### EC-21 — State whether an OU `level` is a median or an arithmetic mean

**P2; parameter semantics; high confidence.** §19.7 pulls log price toward log(level), while RegimeShift and Seasonal explicitly mean-correct lognormal levels. Under the OU, stationary log variance is σ²/(2κ), so the arithmetic price mean is `level·exp(σ²/(4κ))`. With the §20.3 KAT values level=$21.50, half-life=2 years, σ=.20, stationary mean is $22.12939546, not $21.50. The stated OU transition formula itself is valid.

**Revision.** Type `LongRunLogMedian` versus `LongRunArithmeticMean`; if the latter is intended, adjust the log anchor by −σ²/(4κ). Ensure reversion-vs-martingale comparisons do not hide a level uplift inside volatility parameterization. Replace C038’s universal claim that 25–40 annual observations “cannot identify mean reversion” with finite-sample, effect-size and prior/model dependent uncertainty; strong reversion and weak near-unit-root reversion are different inference problems. Keep the random-walk stress family.

**Acceptance.** Analytic stationary moments match simulated ones across half-lives/volatilities; model-family comparison reports the implied drift and conditional mean. See also the price-process convention correction in M19.

#### EC-22 — Prevent the auction simulator from rewarding its default shading rule

**P1/P2; explicit synthetic-model artifact; high confidence.** §17.3 (3558–3563) uses reserve plus a fixed world share of surplus for sealed first-price bids, default share 0. With share zero, all qualifying bidders bid reserve, and a canonical bidder-ID tie decides the winner; oral ascending instead pays the second value. That manufactures a large format advantage and can assign the tract to a lower-value buyer. The plan correctly refuses to call this calibrated real format uplift, but a learning agent can still optimize the artifact.

**Revision.** Treat zero shading as a named negative-control world, not the central behavioral prior. Include common/private-value bidder families, endogenous participation, affiliation, capacity competition, different information sets, bid increments and default/extension risk. For simple cases, include an equilibrium-consistent first-price baseline and revenue-equivalence diagnostic under its assumptions; for general cases use family-conditional outcomes and adversarial buyer policies. Seller reserve/lotting policy should face the same participation model across formats.

**Acceptance.** Format labels alone cannot create free uplift when equivalent mechanisms/assumptions imply equal expected revenue; canonical ID must not systematically control allocation when economic bids should differ. Preserve uncalibrated labels and observational identification requirements.

#### EC-23 — Do not let the five-outlet analog truncation define the market

**P1/P2; synthetic-world bias/extension; high confidence.** §33.8 step 5 (9139–9143) selects the five largest reachable mills, swapping in a pulp/pellet outlet if necessary. §19.3 then reports HHI and routes over the generated world. This is acceptable for a small explicitly synthetic wedge, but its topology systematically drops smaller alternative outlets and may overstate concentration or stranded volume. Preserving state receipt totals before selecting five does not preserve the accessible market afterward.

**Revision.** Record retained/remainder shares by product and route cell, provide a bounded aggregate fringe node or multiple topology families, and show concentration bounds/sensitivity to market-definition and truncation. Distinguish facility-level shared resources across product-specific nodes. Escalate granularity only where the omitted fringe changes a decision; do not turn every public-data limitation into invented certainty.

**Acceptance.** Adding small feasible outlets changes capacity/concentration in the expected direction; five retained aliases do not imply the state has five mills; nonselected receipt mass is accounted for and cannot disappear from a claimed complete market.

#### EC-24 — Expand the product system before high-value specialty claims

**P2; type/scope gap and useful extension; high confidence.** §17.4 lists veneer, poles, sawtimber, chip-and-saw, pulpwood and fuel; §18 adds treating, ties, plywood/LVL, mass timber and specialty operations. `ProductClass` in §8.4 has only Sawlog, ChipNSaw, Panelwood, Pulpwood, Pelletwood and Biomass. `ProductSpec` has one optional grade and minimum size. A wedge can use this subset, but premium poles/veneer/ties/treatment performance cannot be represented faithfully merely as a sawlog label.

**Revision.** Make the stable product registry extensible and add edition-pinned qualifications: species, geometry, sweep/defect, structural grade, visual grade, moisture, treatment retention/penetration/use category, certification, allowable substitutions, unit/scale rules and customer acceptance. Separate physical material identity from sales SKU and intended-use specification. This gives the merchandising engine high-value choices instead of only volume allocation.

**Acceptance.** A log can be physically feasible for several products with distinct evidence/probabilities but cannot be double-sold; a treatment/use-category mismatch blocks qualification; changing grade standards supersedes affected price/contract cards.

#### EC-25 — Replace the universal bid haircut with an identified calibration problem

**P2; modeling qualification/extension; medium-high confidence.** §20.5 lines 4509–4513 multiplies all acquisition value by a clipped median realized/underwritten ratio from at least five matched deals. This is a transparent heuristic, but not a general winner’s-curse correction. Deal outcomes mix market surprises, underwriting error, leverage, investment policy, appraisal timing and selection into winning bids; the latent “realized asset value” may itself be a model mark. A separate blanket haircut can double-adjust an already calibrated scenario distribution.

**Revision.** Retain the simple haircut as a named reference-class decision rule. Add vintaged deal-cohort forecast calibration, uncertainty intervals, selection/market-state conditioning, and conditional-on-winning valuation where bidder information is modeled. Distinguish realized cash from endpoint appraisals. Apply corrections once at the appropriate model layer; record whether the decision is scenario-bounded, empirically calibrated or merely heuristic.

**Acceptance.** A correctly calibrated value distribution is not automatically haircut again; adverse market timing is not confused with persistent underwriting bias; a small/reference-mismatched cohort yields uncertainty, not a falsely precise universal 0.92.

### Additional ambition-increasing programs

These are proposals, not omissions falsely presented as existing bugs.

#### AX-01 — Build a counterfactual forest-to-product economic ledger

Unify tree/lot lineage, transformation yields, grade probabilities, contractual ownership, actual settlement and final product demand in a replayable value bridge. For each improvement ask which physical change, accepted customer value, displaced cost and retained right produced the gain. Compute marginal value by product/stand/machine/bottleneck and compare it with observed operating outcomes. This combines the current woodflow, mill, accounting and provenance strengths and makes “why did this dollar appear?” answerable down to a lot and evidence record.

A useful flagship is a single set of stems dispatched among poles, veneer, sawlogs, panels and pulp, with seasonal queues, moisture loss, by-product outlets and real acceptance outcomes. It should show when better bucking actually increases total owner value and when it only shifts rent from logger to owner or from forest to mill.

#### AX-02 — Add a real public-company analysis plane with observed identities

Keep synthetic Analog worlds anonymous, but create a distinct read-only analysis plane for real public issuers, asset transactions and mill announcements, using disclosed facts and explicitly modelled estimates. Bind each statement to filing accession, period, legal entity, segment, unit and first-availability time; reconcile acquisition perimeter changes, merchantable inventory, delivered versus stumpage realization, non-timber income, capital investment, debt and distributions. Do not attach invented scenario behaviors to real people/companies as facts.

This would directly support portfolio/company analysis without pretending a synthetic mill is the actual issuer. A “what must be true?” reverse valuation should solve for the joint growth, harvest, price, cost, capex and terminal-right conditions required by the observed market/deal price. It is more informative than displaying one unsupported NAV point.

#### AX-03 — Introduce a procurement and market-mechanism laboratory

Research seller lot design, bidder entry, reserve selection, volume flexibility, indexation, option contracts, shared weather contingencies and contingent delivery rights. Let multiple owners, crews and mills act under explicit information and capacity constraints in synthetic worlds. Measure welfare, allocation, owner return, contractor solvency, default and information leakage separately. Start with exact small mechanisms and include adversarial buyers rather than assuming every counterpart follows a fixed shading function.

This is a natural way to increase ambition while keeping identification honest: the simulator can discover valuable hypotheses and specify which actual observations would discriminate among them.

#### AX-04 — Make financial structures first-class policy programs

Expand TIMO `FeeSchedule` beyond management/carry/hurdle rates to a dated waterfall with committed/invested/NAV fee bases, preferred return, catch-up, European/American distribution ordering, recycling, clawback and co-investment. Add investor cohorts, debt maturities, rate resets, covenants, insurance and liquidity recourse on the same scenario tape. For family multi-generation objectives add explicit terminal/bequest and ownership-transition terms; a finite-horizon cash floor alone is not a complete multi-generation utility.

For rolling reoptimization, state whether the risk budget is a precommitted static CVaR constraint or a dynamically consistent nested/conditional measure. Annual policy updates should not quietly undo the ex-ante tail protection approved in the plan. These are distinct choices, and the UI should show the choice’s consequence.

#### AX-05 — Treat useful information as a portfolio of interventions

Extend the existing VOI machinery to jointly price scale calibration, log-scanner deployment, mill trials, contractor telemetry, customer quote collection and public-disclosure parsing, with lead time and commercial use rights. Choose data interventions by expected change in action and downstream economic loss, not only prediction RMSE. A procurement question often resolves faster than a growth question, so this creates near-term verified value while the long-duration biological evidence accumulates.

A sharp acceptance experiment: the system must sometimes prefer repairing a biased mill scale over commissioning another forest inventory, and explain the transaction, confidence and value path that causes that preference.

### Small register edits

- Appendix F.3 (11292–11295): 7 USC §2276(d)(10) is the provision bringing FIA’s research authority into the scope of the confidentiality statute; the actual use/disclosure prohibitions are §2276(a)(1)–(2). The protective engineering rule is directionally correct; fix the subsection citation. Official House source S11.
- Rename `CapacityTriple` if its first term is a rated nameplate reference rather than an absolute physical maximum; some physical systems can exceed a nominal rating under a different specified condition. The crucial invariant is consistent product/mix/time/availability basis and a verified feasible envelope. This is a clarification, not a claim that every listed capacity triple is wrong.
- Distinguish quote expiration, contract cutting/measurement periods, credit terms and regulatory validity. A two-year quote-tier default cannot turn a retrospective fixed-price scenario into a two-year commitment; the plan already makes this distinction, so preserve it visibly.
- Update tests/acceptance rows together with the corrected laws. In particular, change `black_liquor_no_fuel_credit`, the reactive zero dry-solids/water residual gates, receipt-as-capacity goldens, `report_irr_split`, and the REIT DistCash objective; otherwise tests will enforce the old error.

### Primary-source and repository evidence index


| ID | Source and exact supporting fact | Source link |
|---|---|---|
| S1 | EPA kraft pulping/recovery fact sheet: chemical loops, black liquor, recovery furnace, steam/electricity, lime and CO₂ | [source](https://www.epa.gov/system/files/documents/2024-03/cdr-2024-kraft-pulp-and-paper-may-2020.pdf) |
| S2 | EPA technical review: recovery furnace consumes black liquor/air/auxiliary fuel; produces smelt/flue gases/steam; chemical and energy recovery | [source](https://www.epa.gov/sites/default/files/2016-12/documents/154_tech_review_memo.pdf) |
| S3 | ORNL DAAC GEDI L4A v3: predictions of biomass and prediction SE; model/training metadata | [source](https://daacweb-prod.ornl.gov/GEDI/guides/GEDI_L4A_AGB_Density_V3.html) |
| S4 | ORNL DAAC GEDI L4B: statistically inferred 1-km biomass from waveform-based predictions | [source](https://daac.ornl.gov/GEDI/guides/GEDI_L4B_Gridded_Biomass.html) |
| S5 | FASB ASU2026-02 Topic818 issued May19,2026; effective dates/early adoption and environmental credit accounting | [source](https://fasb.org/page/PageContent?pageId=%2Fprojects%2Frecently-completed-projects%2Faccounting-for-environmental-credit-programs.html); announcement [source](https://fasb.org/news-and-meetings/in-the-news/fasb-issues-standard-that-improves-financial-accounting-for-and-disclosure-of-environmental-credits-and-environmental-credit-obligations-424442) |
| S6 | Google Earth Engine supports commercial projects and commercial terms; free noncommercial edition has different restrictions | [source](https://developers.google.com/earth-engine/guides/transition_to_commercial) —; [source](https://cloud.google.com/earth-engine) —; archived terms [source](https://cloud.google.com/legal/archive/terms/service-terms/index-20261012) |
| S7 | IFRS IAS2 official summary: lower cost/NRV; loss/write-down timing | [source](https://www.ifrs.org/issued-standards/list-of-standards/ias-2-inventories/) |
| S8 | IFRS IAS8 official summary: estimates versus errors and retrospective versus prospective treatment | [source](https://www.ifrs.org/issued-standards/list-of-standards/ias-8-basis-of-preparation-of-financial-statements/) |
| S9 | ODbL primary license distinguishes database/derived database/produced work and associated obligations | [source](https://opendatacommons.org/licenses/odbl/1-0/) |
| S10 | US Copyright Office: facts not themselves copyrightable; compilation expression may be protected | [source](https://www.copyright.gov/help/faq/faq-protect.html) —; [source](https://www.copyright.gov/register/tx-databases.html) |
| S11 | Official House 7USC2276 statutory text; subsection d10 identifies forest research authority, a contains restrictions | [source](https://uscode.house.gov/us/usc/119-142/t7/s2276/) |
| S12 | USFS National Resource Use Monitoring: TPO observes active mill locations, roundwood volumes/origins and residue generation/use | [source](https://research.fs.usda.gov/programs/nrum) |
| G1 | FA frozen public commit inspected | [source](https://github.com/Dicklesworthstone/franken_accounting/commit/f32c64a610fc1a3ab19f950d4f98057927ee29f9) |
| G2 | External-subledger CLI inspected; 128rows, command set, Original feed | [source](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa-cli/src/external_subledger.rs) |
| G3 | Consolidation source: same-book capability, still missing unrealized-profit elimination; no overclaim of readiness | [source](https://github.com/Dicklesworthstone/franken_accounting/blob/f32c64a610fc1a3ab19f950d4f98057927ee29f9/crates/fa/src/consolidation.rs) |
| G4 | Pin lookup returned GitHub404 'No commit found for the ref b91345bc' through authorized plugin | [source](https://api.github.com/repos/Dicklesworthstone/franken_accounting/contents/README.md?ref=b91345bc) |

### Recommended order

First fix the economic target and conservation/uncertainty laws (EC01–04), then event knowledge/capacity/causal validation (EC05–07), then the accounting/data contracts and pin conformance (EC08–18). These are amendments that increase the system’s feasible ambition: a stronger value engine, chemically coherent mills, better routing realism, commercially useful data access, and a reproducible financial bridge. The advanced programs should be scoped as additional testable pathways, not deleted because current public data cannot yet validate every downstream claim.

## Appendix: Audit coverage and validation limits

### Complete document coverage

The full source plan was reviewed across parallel technical passes, followed by cross-section reconciliation. Coverage included every section and appendix, the complete bead table, and targeted checks for claims that appeared missing or contradictory elsewhere.

| Review area | Original source spans |
|---|---|
| Thesis, scope, authority, interfaces, integration, architecture and delivery | 1–399; 7105–8451; 9556–10088; 10331–10384; 10432–10466; 10604–10854; 11303–11812 |
| Methods, types, inference, ledger, gym and assurance | 400–1790; 6327–7104; 9313–9555; 10252–10330; 10855–11019 |
| Forest science, geography, scheduling, hazards, carbon, field and scientific workers | 1791–3507; 4691–5610; 8452–8738; 10126–10204; 10385–10431; 10493–10566 |
| Economics, markets, mills, accounting, data and financial integration | 3508–4690; 5611–6326; 8739–9312; 10089–10125; 10205–10251; 10467–10492; 10567–10603; 11020–11302 |

Line spans are anchors into the original uploaded file. They are not line numbers in this memo. Some cross-checks intentionally overlap.

### Independent validation performed

- Parsed every bead and dependency reference; recomputed node/edge counts, topological ordering and longest paths; inspected semantic dependencies that the declared graph omitted.
- Reimplemented the tied-residual betting update and reproduced the first false alarm.
- Checked rare-loss null probabilities, fixed-width rational limits, nonlinear uncertainty examples, interval-sign counterexamples and small posterior examples.
- Reproduced the FS-1 DCF with exact fractions and checked the stated displayed cents.
- Numerically integrated the stated Cox-bound false-pass probability under the registered lognormal model.
- Inspected selected exact and current source references through GitHub for asupersync, FrankenSim, FrankenAccounting, frankenscipy, franken_mining and the external FVS oracle.
- Verified FVS tag 2027.1.1 at full commit 5315d09e24c56b403341e6ced7c5335d50b5e80f; its Southern sn/dgf.f source identifies DDS and the DGF/DGCONS routines as described. Source: [source](https://github.com/USDAForestService/ForestVegetationSimulator/blob/5315d09e24c56b403341e6ced7c5335d50b5e80f/sn/dgf.f) .
- Checked selected primary sources for current accounting, CAR protocol clocks, geospatial products, measurement conventions, growth measurement error, wind/occupancy modeling, mill chemistry and data-product provenance.
- Ran an independent challenge pass over the proposed strategic revisions and removed or reclassified findings where the plan already supplied a safeguard, a legitimate policy choice or a qualification.

### What the review establishes

This is a specification and source review. The mathematical counterexamples are reproducible failures of the written rules; they are not claims that a running FrankenForestry executable was tested and failed. Selected upstream source inspection establishes those inspected capabilities and limitations at the stated references, not whole-workspace build success or future API stability.

The plan references earlier analyses, evidence IDs and reproduction scripts beyond the attached file. Their complete original artifacts were not all supplied or independently rerun. “VERIFIED” labels in the plan therefore remain the plan's provenance assertions unless this memo explicitly says the calculation or source was independently checked. Neither an inaccessible GitHub ref nor a failed web retrieval proves the underlying source never existed.

Proposed complex biological, causal, market and optimization capabilities remain research programs until their own validation succeeds. They are included because they supply concrete paths to greater usefulness and captured value, with tests that can discriminate success from a plausible story.

The original plan and all inspected repositories were left unchanged.
