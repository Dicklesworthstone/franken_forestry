# X5 · Cross-examination of B7, agency and assurance

| Field | Record |
|---|---|
| Assignment | cod_1 · Phase 5 wave 2 · RS-20261127-how-should-frankenforestry-be |
| Target | `analyses/B7_agency_assurance_surface.md` (697 lines). B7 denotes this file below. |
| Evidence | Question of Record, MOR_CASE E###, B1/B3/B4/B5/B6 and X1, sibling source and official references |
| Execution | `python3 -I deliverables/scripts/b7_gate_arithmetic.py` exited 0. SHA-256 `3045af0b2558f430a13c9f737fc3b41f8ab03f21e04c6ad043a86f564315ec21`. Independent read-only counts and arithmetic below. |
| Verdict | Keep the authority separation, controlled pilot and plan-ratification concepts. Amend the release state machine, pilot denominator, score semantics and information boundary before any operational claim. |

## 1. Locator audit

**VERIFIED** scopes to the inspected source or reproduced arithmetic. **UNVERIFIABLE [U]** means the claim lacks evidence at the stated scope.

| ID | Target and opened locator | Finding |
|---|---|---|
| L01 | Mining registry counts and code generation, B7 T1. `franken_mining/registries/{verbs,refusals}.toml`, `crates/fmine-cli/src/verb_catalog.rs:1–5`, plan :6776–6786. | **VERIFIED.** Parsed 99 verb rows, identical four fields, 26 mutating authority, 33 refusal rows. The plan promises materially richer verb metadata. |
| L02 | Existing envelope vs plan, T1, E014 E041 E072. Mining `crates/fmine-cli/src/lib.rs:320–355,469–470`. | **VERIFIED.** Constants and typed next actions/refusals exist. The emitted schema has local field names, with target renaming expressly open. |
| L03 | Unrun agent gate and absent scaffolding, T1. Mining plan :6866,:8025, `.beads/issues.jsonl`, E057 E059. | **VERIFIED** 20/18 thresholds and `bd-125` open in inspected export. Search of CLI source returned zero dry-run/idempotency strings. No cited completion receipt. **UNVERIFIABLE [U]** blanket absence of equivalent semantics elsewhere from string checks. |
| L04 | Human token mechanics, T2. Mining `fmine-authz/src/{human_token.rs:1–16,105–126,macaroon.rs:3,78–83,149–216,225–229}`. | **VERIFIED** symmetric mint/verify, human tag, exact binding and local nonce set. **[U]** durable single-use or client key access. |
| L05 | Threat model T7/T9. Mining `docs/security/THREAT-MODEL-M0.md:60,62`. | **VERIFIED** same-workspace role and host-controlled time limits. That is a threat-model statement for M0, not a live test of a separated forestry daemon. |
| L06 | Mining lattice change, T10. Mining `docs/delivery/DECISION-bd-lf4q-confidentiality-product-lattice.md`, `crates/fmine-claim/src/label.rs`. | **VERIFIED** componentwise internal/ventures/walls, with implementation reference fc0e0566. It says nothing about executable licence terms, purpose or expiry. |
| L07 | FA richer registry and front door, T7. FA `registries/verbs.toml`, `crates/fa-mcp/src/dispatch.rs:4,65`. | **VERIFIED.** 89 verbs, 138 tools, 34 clusters, 33 dangerous rows, 22,192 Rust lines incl. tests. Registry caps seven tools/cluster and hides caller authority flags. Dispatch calls `fa_with_authority` with configured authority. |
| L08 | fastmcp/FA/TUI pin, T7, E078 E119. `fastmcp_rust/Cargo.toml:18,43–44` and toolchain; FA `Cargo.toml:64,85,140–141`; `frankentui/crates/ftui-runtime/Cargo.toml:82`. | **VERIFIED** current fastmcp 0.14.0 pins 0.6.2, nightly 2026-08-25; TUI optional 0.7.0. **WRONG** comparison to FA's comment: FA pins fastmcp 0.12.0 and lock 0.5.0. |
| L09 | FA plan confirmation, agent profile and SoD, T8. FA plan :501,:734,:757,:913 and `registries/sod_policy.toml:29–30,103,114`. | **VERIFIED** draft scope, revalidation and 0/1/2 human rules. Book-write design does not prove field receipt. |
| L10 | Exit tables agree, B7 §6.4, E026. Mining plan :6751–6772; FA plan :990,:2862. | **WRONG** as equivalence: FA lists 0 and 2–8. Mining adds 9 for unknown effect outcome. Map by source namespace and typed state. |
| L11 | Attenuation, restraint and untrusted imports, T4 T8 T9. Robotics plan :22200–22207,:22441,:22491,:24954–24978. | **VERIFIED** design text. Derived budget debits parent, no-defect/inconclusive tasks test restraint, imported text has a marked provenance boundary. Neither delimiter nor role token is a proof of deployment safety. |
| L12 | Assertions and AgentUpload, T9, E020 E072. Mining plan :620–636 vs :6825. | **VERIFIED** vocabulary mismatch. Keep origin separate from class and from adoption/attestation. |
| L13 | BD-357 and catch-rate evidence, T11. Mining plan :7938,:9442; B7 probe :17–41,:61–69. | **VERIFIED** proposed battery and example upper bound .522. **WRONG** as a completed gate. |
| L14 | Logged loads and review effort, T3/T5. B7 probe :71–98 and E207/E208. | **VERIFIED** 464,286 t, 17,857 loads, 588 effects and scaled 3.9 h/day, conditional on the probe's assumptions. |
| L15 | Eligibility sample/power, T6 and §6.10. Probe :100–128. | **VERIFIED** 283 at two-sided α=.05 and SD $3/t. **WRONG** as the same-power requirement at α_i, or as a measured set of paired outcomes. 4,464 is quartered annual throughput, unadjusted for lag, rights, missing tickets or dependence. |
| L16 | Gate and factorial arithmetic, T12 and §6.10. Probe :146–163. | **VERIFIED** .032/.091 interaction shares and .804/.213/.047 independent-arm arithmetic. **WRONG** as explained variance or a breach estimate. |
| L17 | Contract rights and price index, T5 and §7. Owner report :144–153, E213; E234 E289. | **VERIFIED** contract-dependent roles and East Texas volume-weighted stumpage. **[U]** default pay-as-cut dispatch rights. [TTPT publisher](https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/). |
| L18 | Persisted B7 bead updates, §5. Workspace `br show` for all six before X5. | **WRONG** as persisted state at inspection. Descriptions had literal newline escapes and `state: active`. X5 appends only its disposition and preserves those fields. |

## 2. Refuter-first findings

### A. Authority, scope and effect lifecycle

**D cannot execute as typed.** B7 §6.3 bars R2 from L3 and assigns it to plan conformance. §6.2 has no ratified-plan branch. Add `RatifiedPlanLine` with version, witness, recipient and line limit. Token/Dual still needs all hard legal and physical guards. A human escalation can resolve an evidence gap but its signature cannot erase one. Replay and Shadow never enqueue Real effects. E024 E041 E213.

**Human presence is insufficient.** Verify identity and bind trusted display, canonical terms, recipient, policy and expiry to the signed intent. Enforce current revocation, service identity and adapter scope on commit and send. Separate OS identities help only if the target deployment keeps credentials and effect conduits outside the policy's available privileges. `doctor` describes this boundary. The release service enforces it. [W3C WebAuthn](https://www.w3.org/TR/webauthn/).

**Conformance must reserve shared state.** Two 70-ton requests individually fit an opening 100-ton line. Jointly they exceed it. Atomically reserve plan, quota, physical route, owner and ancestor budget. Recheck live witnesses and revocation at send, and account for in-flight exposure. B4 reservations and B6 reopened obligations are required inputs.

**Stable intent survives reauthorization.** B7's key changes with the mandate, even if the earlier transmission is unacknowledged. Bind typed semantics to one stable occurrence across retries, renewed mandates and external adapters. A change in payload conflicts under that ID. Unknown send outcome keeps the exposure pending until reconciliation. Require receiver dedupe or reliable status before retry. FA book idempotency cannot certify a contractor's receipt. E026 E076–E082.

### B. Mandates, sample size and operational time

**Lag cannot decide eligibility alone.** Prompt settlement leaves access or safety outcomes unresolved. A bounded evidence purchase may be lawful and reversible even if later decision value matures slowly. Use separate stop/recovery, release, settlement and consequence clocks. A $1m loss with 4% chance and $0 otherwise has VaR95=$0. Require contractual/physical hard bounds, joint exposure and a reviewer-approved tail criterion. A token cannot clear an Unknown hard requirement.

**The dispatch default may miss the decision.** B7 §6.13 sets 30-day expiry and 24-hour cooling-off. A six-hour quote/slot cannot survive that per-effect veto. Use a class-specific effect window under a preapproved bounded rule, where authorized. Otherwise prepare or escalate before expiry.

**Independent power and throughput check.** Retaining B7's two-sided planning convention, recompute with `ceil(((NormalDist().inv_cdf(1-alpha/2)+NormalDist().inv_cdf(.8))*SD/delta)**2)`. The target effect is $0.50/t. An independent blocked comparison is assumed.

| α | n at SD $3/t | n at SD $5/t |
|---:|---:|---:|
| .05 | 283 | 785 |
| .025, request 1 | 343 | 951 |
| .05/110, request 10 | 681 | 1,891 |

At 71.43 gross loads/workday, assume 20% eligible owner dispatch rights, 250 workdays/year and seven calendar days for maturation. A 30-day window yields about 225 eligible loads, (23×250/365)×71.43×.2. Ten-load clusters with correlation .2 imply a design effect of 2.8, or about 80 effective observations under those inputs. This is an exclusion case with assumptions, not a forecast.

Shadow cannot measure the unchosen gate. Admit safe pilot arms on eligibility, exposure and evidence, not an asserted causal-positive shadow result. Randomize whole matched dispatch blocks when arms compete for truck or mill capacity. Score by assignment, including misses and overrides, with one α ledger across equivalent requests. No tenant data or execution rights verified. E046 E087–E089 E213 E215 E230 E245.

### C. Ratification, human review and gate validity

**Review catches do not establish judicious approval.** 29/29 gives one-sided lower bound .902; 28/29 falls between the .80 kill and .90 pass. Keep the middle pending. Reject-all also gives 29/29 catches. Include clean and ambiguous controls, independent review sessions and realistic time limits, all barred from actual outbox release.

**The plan bets need different denominators.** Nine escalations can be nine out of nine, eleven can be eleven out of 200. Record successful absorb, escalated, rejected, deferred and late by shock and shift. Test downstream delay for the per-effect fallback. Keep D within the current Sim/Shadow planning scope. E045 E046 E216.

### D. Delegation, attribution and score

**Account for parent exposure across descendants.** Reserve parent budget for all children, including pending effects. Same economic commitment can span classes and windows; aggregate by economic purpose and covered resources. Separate preparers and authorities by evidenced independent roles. A different model family on the same wrong inputs gives no independent approval. FA owns book approval; forestry owns dispatch release.

**F remains an experimental estimator.** A crew and outlet reserve are both required. Whole-chain substitution yields +100; separate substitutions yield 0. That is 100% interaction. B7 names five factors but specifies four at 16 arms. Five binary factors need 32 unless one is fixed or merged. B3 swaps three roles for eight arms. Freeze coherent interventions, actor information and baselines. Incompatible arms or real unobserved alternatives remain unidentified. Observed prices/tickets alone cannot make the decomposition measured.

**Economic score must avoid double charging.** $10 harvest cash and $10 lower inventory net to zero; another $10 drain deduction charges the removal twice if residual value includes it. Use B4 continuation with liabilities and consistent entity scope. Monitor age-class drain separately. Different model families do not establish appraisal independence. Keep selective non-action and unresolved cases in the denominator. E077 E080 E205 E211–E212 E237 E245.

### E. Information, embargo and release evidence

**Access labels and use policies differ.** Join dependency labels but separately enforce purpose, expiry, licence, retention and onward use on reads, derivatives, proofs and exports. Session look-back misses earlier memories and contaminated caches. Require clean lineage or withhold public authorship. Government publication and aggregation thresholds do not grant blanket reuse or competitor data sharing. Retain no-pooling default and test leakage across related views. E261 E265 E278–E284 E293. [SEC Regulation FD release](https://www.sec.gov/rules-regulations/2000/08/selective-disclosure-insider-trading).

**Quarantine remains a provenance boundary.** Imports are typed and bounded. Capabilities and release checks still hold if a controller follows untrusted text. Human adoption changes authority, and agreement between two copies of one source proves consistency only. Keep mixed loads uncertain. Differential wall tests include existence, refusals, metadata and session history, with one exact stated test scope. E019 E020 E191 E234 E244.

**Timestamped existence is a limited claim.** Bind author, outcome, eligibility and scoring rule at the observed availability cut. Anchor inclusion and sequence before resolution, and retain complete forecast/no-forecast/withdrawal/outcome denominators. Scope private proofs to authorized verifiers. A timestamp cannot establish cohort completeness or that the forecaster lacked access. E027 E030. [RFC 3161](https://www.rfc-editor.org/info/rfc3161/).

### F. CLI, MCP, agent ergonomics and staging

Keep canonical typed service semantics and independent CLI/MCP projections. Both enforce the same release and data policy. Generate eligible next actions with redacted evidence, not executable caller text. Distinguish constant claim flags from authenticated `prepared / committed / sent / acknowledged / unknown` states. Translate FA errors by namespace, with forestry exit 9 reserved for unknown external outcome. E019 E026 E072 E119.

Gate probabilities assume independent tasks, arms and families and no actual breach. Shared context and fixture families violate that assumption unless controlled. Freeze templates, reset or randomize paired arm order, report clustered uncertainty and false refusals. Even zero of 20 independent breaches gives an upper 95% bound of 13.9%. Split security invariants from agent usability. Gate CLI first and MCP after installation, resolving B7's M1/M3 parity conflict. The 83k/105k LOC envelope does not authorize opening all crates.

## 3. Integration decisions

| Seam | Decision |
|---|---|
| B1 · prefix, closures, compiled landbase | Use `fforest-`, `fforest`, and `FFOREST-REF` per B1 §6.2 and summary. Pin main asupersync 0.7.0; isolate MCP 0.6.2 and any later authenticator verification provider until verified. Keep authority checks against a dated compiled Landbase and its candidate units/route graph. Render contractor maps from a signed matching representation, without real protected parcel/FIA joins. |
| B2 · known measurements vs estimated joins | No B2 analysis present at X5 scan [U]. Depend on declared stand/lot support and vintage, B1 coverage and B4 receiving ticket IDs. Commingled decks and missing land rights need claims/refusal rather than a new exact spatial attribution. |
| B3 · policy, mandates, factorial and CRN | Keep separate `PolicyDigest`, `PlanDigest` and scoped `MandateId`. A Sim receipt can link these without conveying live authority. Count B7 factorial arms as B3 explicates its estimand and budget. Freeze interventions and expense rules, preserve coupled hazards and adverse outcomes across blocked comparisons. X1 §§2–3. |
| B4 · solver baseline, physical rights and score | B1 pin fsci 0.5.1 matches B4's source plan, with performance/packaging still to qualify. B4 `PlanCertificate` is proposal/check evidence, not ratification. Per-load actions depend on signed terms, gate and crew reservation. Reuse `ContinuationSpec` and audit basis/settlement. B4's 20 t/ac thinning versus B7's 30 is an assumption difference; recompute counts on a shared case before any milestone. |
| B5 · deployment boundary | Months 0–6 micro-basket is 10–25k ac East TX/W. LA plus tabular PNW/BC. Exercise named synthetic dispatch effects without live contractors, payments or regulatory acts. B5 §7 and the Question of Record constrain current scope. Name a later independently authorized pilot phase and tenant evidence receipts before describing live gates as achievable. |
| B6 · obligations and opaque rights | B6's spatial event sets and `ReliefPending` can stale a ratified plan's line after disturbance and before delivery. Coupled salvage routes and capacity require recheck. Preserve statutory/tenure and consultation obligations under transition, distinguish a consultation pack from a consent claim, and leave actor or jurisdiction permissions [U] until verified. |

## 4. Dispositions

| ID | B7 verdict or design | X5 | Decisive evidence | Plan decision |
|---|---|---|---|---|
| H-B7-A `bb-quz` | DOWNGRADE copy Adit | **UPHOLD** | L01–L05, A | Keep typed refusals, dry runs and per-effect authorization for scoped classes. Separate public-key signing and service enforcement. |
| H-B7-B `bb-8cm` | SURVIVE standing mandates | **AMEND** | B, L14–L15 | Candidate regime for bounded classes. No eligible deployment inferred. Add controlled clustered pilot, hard caps and workable veto period. |
| H-B7-C `bb-cef` | KILL Real, SURVIVE Sim | **UPHOLD** | A, E024 E041, B6 | A sale or physical action may outlive revocation. Keep simulation authority typed and isolated, with failures reflected in its score. No resurrection for unaudited Real actuation. |
| H-B7-D `bb-9xz` | SURVIVE ratified plans | **AMEND** | A C, L09 L13 | Create explicit line release, witnessed atomic conformance, review and clean-control tests. Preserve per-effect signature cases. |
| H-B7-E `bb-nmz` | KILL MCP-first in-process | **UPHOLD** | L07–L10; F | Reject current coupled dependency posture. Retain an optional sidecar projecting the canonical contract. Revisit only after runtime gate. |
| H-B7-F `bb-p51` | SURVIVE delegated scorecard hypothesis | **AMEND** | D L11 L16 | Attenuation survives; role attribution stays experimental until intervention and near-threshold tests. Default whole-chain score. |
| D01 | §6.1 WorldKind and T0–T4 | **AMEND** | A | Common semantics, distinct execution scopes hard-checked. Separate Sim-derived authority load from permission. |
| D02 | §6.2 objects, INV-2/3/4/5/6/7/13 | **AMEND** | A B D | Explicit release branches, guarded recipients, transactional reservations, ancestor budgets, trust roots and independent SoD. Contractor work order counts as a potential real effect. |
| D03 | §6.3 L0–L4 | **AMEND** | B C | Capability progression on open, resolved, scoped evidence. Reconfirm at renewal and freeze class-specific retirement triggers. |
| D04 | §6.4 registry, envelope, CLI/TUI/MCP | **AMEND** | F, L01 L07 L10 | One semantic contract, transport-specific projections, earned parity and stable refusal/status distinction. |
| D05 | §§6.4–6.5 effects, dry runs, field lineage | **AMEND** | A E, B4 | Stable occurrence identity, egress guard, uncertain-send ledger, term-bound routes, scale and lot evidence tied to receipts. |
| D06 | §6.6 MNPI, COI and guard labels | **AMEND** | E, L06 | Separate information labels, use restrictions and release. Related-party pricing and allocations need authority and comparable evidence; an index alone cannot dictate a fair price. |
| D07 | §6.7 quarantine and assertion handling | **UPHOLD** | L11–L12, E | Keep schema-bounded imports and independent source checks. Enforce lineage and effect gates even when a person adopts imported text. |
| D08 | §6.8 forecast receipts and scoring | **AMEND** | D E L05 | Independent witness, complete cohort denominator, compatible B4 value and terminal policy, evidence class retained. |
| D09 | §6.9 charters and claims of role accountability | **AMEND** | D | Charters describe work, mandates grant effects, scorecard keeps joint or unidentified variance. |
| D10 | §§6.10–6.11 gates, kills and bets | **AMEND** | B C F, L13 L15 L16 | Distinguish planted mechanism regression, operator behavior, outcome pilot and causal estimand. Record all nonpasses and preserve capped fallback scope. |
| D11 | §§6.12–6.13 modules and OPEN defaults | **AMEND** | A E F, integration | Stage the registry and simulator first, keep Real closed; defer keys, adapters and legal/licence fixtures to an authorized deployment. Unknown signature class stays unresolved, rather than green with a generic token. |
| D12 | §7 flagship and falsifier (b) | **AMEND** | L14–L17; integration | Public forecasts qualify limited observable targets. Private matched rights/tickets and permission control promotion. FS-2 and FS-3 require jurisdiction/tenure/disclosure boundaries and different score denominators. |

## 5. Cheap checks for adjudication

1. Replay two 70-ton intents against one 100-ton signed plan line, with both arrival orders and restart. At most one can commit a reservation without further authorization.
2. Plant a lost acknowledgement and mandate renewal for the same intent. Its occurrence identity and pending exposure must survive, with no blind duplicate send.
3. Attempt to execute a Sim/Shadow receipt against a Real adapter and revoke a signed staged effect before send. Both must fail at the trusted boundary.
4. Run the controlled-pilot sample formula at α=.025 and α=.05/110, then substitute the actual block/rights/lag denominator from a contract window.
5. Give ratifiers sealed clean, ambiguous and defective plans. A reject-all reviewer cannot pass, and 28/29 catches alone cannot authorize release.
6. Compare public views with and without an NDA-restricted dependency, including cached results, refusal metadata and expired clearance.
7. Recompute the two-role +100-only-joint matrix and count B3 role vs B7 economic factor arms. An unidentified role cannot receive an individually credited gain.
8. Compare FA's actual fastmcp and exit dictionaries with B1 pins and X5 mapping. Do not admit a transport adapter or code 9 solely on precedent.

## 6. Bead receipt

One X5 line was appended to each of the six B7 hypothesis descriptions. Prior text and issue statuses were preserved.
