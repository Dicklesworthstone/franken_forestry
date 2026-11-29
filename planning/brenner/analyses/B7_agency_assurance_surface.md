# B7 — Agency, assurance and the agent surface

| Field | Value |
|---|---|
| Pass | B7 (PQ-7, PU-7) — merged Phases 3–4: propose → refuter-first test → self-attack |
| Pane | sub_7 |
| Session | RS-20261127-how-should-frankenforestry-be |
| Pivotal question | What may an agent do without human authority in simulation and in reality; the authority model; the agent surface (CLI, MCP, robot-docs, verbs, envelopes, teaching refusals, dry runs, idempotency); proof of what an agent did and how well; field-operation interfaces; conflicts of interest and MNPI for listed REITs; quarantine of uploads; an agent-ergonomics gate; and a company run as a chain of delegated agents whose accountability decomposes. |
| Inputs read | `intake/MO-PASS-B1-B7.md`; `intake/question_of_record.md`; `MOR_CASE.md` (E001–E294); digests R1 §1.6–1.8, §2.1, §9–§10, §15; R2 §1.6, §1.9, §1.12; mining plan §30–§31 (lines 6731–7022), BD-357 (7938, 9442); mining repo `registries/verbs.toml`, `registries/refusals.toml`, `crates/fmine-cli/src/{lib.rs,verb_catalog.rs}`, `crates/fmine-authz/src/{human_token.rs,macaroon.rs}`, `docs/security/THREAT-MODEL-M0.md`, `docs/delivery/DECISION-bd-lf4q-…md`, `.beads/issues.jsonl`; FA plan §10, §14, §15 (lines 700–1100); FA `registries/{verbs.toml,sod_policy.toml,capability_caveats.toml}`, `crates/fa-mcp/Cargo.toml`; robotics plan §32.13, §32.21–§32.23, §37.3; `fastmcp_rust/Cargo.toml`, `rust-toolchain.toml`; `frankentui/crates/ftui-runtime/Cargo.toml`; `deep-research-result-chatgpt.md:144–153, 581, 647–704`. |
| Commits checked | franken_mining `ac1f7c06` (2026-11-27, working tree dirty, E005/E050); franken_accounting `b91345bc` (2026-11-27; MOR_CASE read `86f817fa`, HEAD has moved); franken_robotics `4ae4b6ee`; fastmcp_rust `83e91863` (2026-11-22); frankentui `50f14149`. |
| Probe | `deliverables/scripts/b7_gate_arithmetic.py` (stdlib; run `python3 -I`). Sections cited as `probe §n`. |
| Beads filed | `bb-quz` H-B7-A · `bb-8cm` H-B7-B · `bb-cef` H-B7-C · `bb-9xz` H-B7-D · `bb-nmz` H-B7-E · `bb-p51` H-B7-F (parent `bb-h4y` Q-001). |
| Label legend | **FACT** verified and cited · **DESIGN** proposed · **HYPOTHESIS** testable · **TARGET** measurable goal · **OPEN** unresolved, with a fail-closed default · **[U]** literature not verified locally · **REPORT** unverified claim in the owner's generated report · **ASSUMPTION** an input to a Fermi estimate. |

---

## 0. Verdict

| Hypothesis | Verdict | Role in the design |
|---|---|---|
| H-B7-A Copy mining's Adit verbatim | **DOWNGRADE** | Keep the envelope, exit table, refusals-with-fix, per-effect HumanAuthorityToken, walls and quarantine-on-import. Drop the 4-field registry, "agents never act in reality" as a permanent rule, the 20-task gate as written, and "mint not exposed via MCP" as the authority boundary. |
| H-B7-B Mandate ladder by action class | **SURVIVE (amended)** | Real-world autonomy is granted per action class through standing, human-signed **Mandates**. A class is eligible only if it is reversible or bounded, low in per-effect VaR, and *resolves inside one mandate review period*. Promotion runs shadow → controlled pilot → mandate. |
| H-B7-C Full real autonomy with post-hoc audit | **KILL (reality) / SURVIVE (sim)** | Full autonomy lives in sealed gym worlds, under the same protocol. In reality, irreversible and statutory signature acts cannot be audited back. |
| H-B7-D *(third alternative)* Authorize plans, not actions | **SURVIVE (amended)** | Slow-resolving R2 decisions (timber sales, silviculture contracts, harvest timing) are authorized once, as a ratified plan-of-record with tolerances and contingency rules. Agents execute by conformance and author re-plans. Salted plans measure whether ratification is a real review. |
| H-B7-E MCP-first, in-process | **KILL** | The CLI is canonical. MCP is a thin, out-of-process projection of the same registry (the FA pattern), and authority never lives in either. |
| H-B7-F Delegated chain with variance-tree accountability | **SURVIVE (amended), HYPOTHESIS** | Charters plus attenuated mandates down portfolio → region → procurement/sales → field. Scorecards use controllable variances against registered baselines. Interaction terms are reported as joint, never assigned. A 2^k factorial replay runs in the gym. |

**Central finding.** The autonomy boundary is the **resolution-time boundary**. An action class can earn autonomy only if its consequences can be scored before its mandate is reviewed.

- In FS-1, per-load destination and dispatch decisions occur about 71 times per workday and resolve within days. A fixed-n paired comparison needs about 283 loads, which is 4 workdays (probe §5–§6, §8).
- Harvest timing, timber sales, land sales and carbon enrolment resolve over months to decades, so they can never earn a mandate within program time.
- Human time, however, is affordable exactly where it is needed. FS-3 generates about 47 authority-bearing effects per workday, roughly 3.9 person-hours at 5 minutes each (probe §5). A ratified plan cuts most of that to periodic review plus exceptions.

So the paradox (autonomy needs a track record, and forestry's track record takes decades) resolves as follows. Autonomy grows from the fast end. Slow decisions are authorized at plan frequency, not effect frequency. Statutory signature acts stay per-effect. The gym is where end-to-end autonomy is practised and measured, under the identical protocol.

**Two mining defects that forestry must not copy (FACT).**

1. Mining's HumanAuthorityToken is a first-party **HMAC** macaroon. The verifier holds the minting key, and `PrincipalKind::Human` is only a tag (`fmine-authz/src/macaroon.rs:3, 225–229`). Mining's own threat model says: "An agent with file access can run them as any role the workspace grants" (`THREAT-MODEL-M0.md:60`).
2. Mining's GATE-ROBOT-01 has no task list, no record, and an open bead (`bd-125`). As written, it passes a 90%-competent agent only 68% of the time and an 80% agent 21% of the time (probe §1).

---

## 1. The paradox in B7's terms

- **The owner's demand:** agents manage "entire timberland companies and assets end to end autonomously" (E002).
- **The sibling doctrine:** "agents prepare, humans authorize". The envelope's `execution_authorized` flag is always false, and release needs a human token that agents cannot mint (E014, E041; mining §30.4 at `…FRANKENMINING.md:6818–6833`).

Taken literally, the doctrine makes reality-autonomy zero by construction. Dropping it lets an agent sell land, cut a riparian zone or enrol a 100-year carbon obligation [U]. Such acts cannot be undone, and their quality cannot be scored for years.

**Level-split (⊘).** "Authority" conflates three different things:

| Level | Question | Frequency (FS-1) | Resolution lag |
|---|---|---|---|
| Policy / plan | Which stands to harvest this year, under what reserve prices and contingencies | Annual, plus exceptions | Years to decades |
| Effect | Award this sale, send this work order, route this load | ~2.4 contract-grade per workday; ~71 per-load per workday | Days to months |
| Signature act | File the notification, sign the deed, certify the report | Few per year | Legal, not statistical |

**Recode (𝓛).** "May an agent act?" is recast per class as "Can this class's consequences be scored within its review period, at a VaR the mandate-giver accepts?" When they can, the agent earns autonomy. When they cannot, a human authorizes, at the coarsest level the law permits.

**Paradox-hunt (◊).**

- Per-effect authority is affordable in volume: 47 effects per workday at FS-3 scale. It is still ceremony if reviewers rubber-stamp. Mining planned to measure exactly that with salted review (BD-357, `…FRANKENMINING.md:7938`), and forestry must measure it before relying on it.
- The truth signal for agents is also exposed: mining's forecast record times are host-clock controlled, and "Nothing external attests them" (`THREAT-MODEL-M0.md:62`). An agent that controls the host can backdate. Register-before-resolve for agent authors therefore needs external anchoring in reality.

---

## 2. Hypotheses

Each hypothesis gives claim · mechanism · sharp falsifier · expected evidence · cheapest discriminating test.

**H-B7-A — baseline: copy mining's Adit verbatim** (`bb-quz`, origin: proposed)
- *Claim.* Adopt FMT-ENV-1, `verbs.toml` → CLI/MCP/TUI, `robot-docs`, CELL-QUAR `AgentUpload`, `prepare_*` only, the per-effect HumanAuthorityToken (≤ 15 min, single use, effect-digest bound, mint never via MCP), MNPI walls, and GATE-ROBOT-01 (20 tasks, ≥ 18 correct).
- *Mechanism.* Nothing becomes authority or an effect without a named human. Trust is earned through per-author calibration.
- *Falsifier.* Any one of:
  - (i) mining's implementation differs materially from the plan;
  - (ii) the design gives zero reality-autonomy, or per-effect review is unaffordable at FS-3 volume;
  - (iii) the 18/20 gate cannot separate a 0.85 agent from a 0.95 agent;
  - (iv) MCP omission is no boundary for shell-driving agents.
- *Expected evidence.* Registry fields and code, the threat model, delivery records, a Fermi estimate, binomial power.
- *Cheapest test.* Read `verbs.toml`, `fmine-authz` and `THREAT-MODEL-M0.md`; run the probe's §1 and §5.

**H-B7-B — tiered autonomy through standing Mandates** (`bb-8cm`, origin: proposed)
- *Claim.* Agents act in reality without per-effect tokens inside human-signed Mandates. A Mandate is an attenuable, expiring capability caveated by action class, subject scope, per-effect VaR ceiling, cumulative budget, rate, cooling-off window and kill switch. A class becomes eligible only after a pre-registered comparison beats its baseline.
- *Mechanism.* A delegation-of-authority matrix kept as data. Autonomy expands where the track record accrues fast. An anti-structuring aggregate stops ceiling evasion.
- *Falsifier.* Mandate-eligible classes cover negligible value; or no class accrues enough resolved decisions inside one review period; or VaR is Indeterminate for most classes.
- *Expected evidence.* A reversibility × VaR × lag catalogue for FS-1; per-load volume; the report's lever ranking (E248).
- *Cheapest test.* Classify the FS-1 action catalogue and compute sample sizes (probe §6, §8).

**H-B7-C — full real autonomy with post-hoc audit** (`bb-cef`, origin: proposed)
- *Claim.* Agents run the company in reality. Humans set objectives, receive reports and can halt.
- *Mechanism.* Agent speed and scale outweigh rare errors, and audit, liability and insurance deter misbehaviour.
- *Falsifier.* Irreversible-permanent or statutory signature acts exist whose loss audit cannot undo.
- *Expected evidence.* The reversibility catalogue; statutory signature requirements [U]; the report's own caution (E246).
- *Cheapest test.* List the R3 classes in FS-1, FS-2 and FS-3.

**H-B7-D — third alternative: authorize plans, not actions** (`bb-9xz`, origin: third_alternative)
- *Claim.* The unit of human authority is a ratified, digest-addressed **plan-of-record** (harvest and silviculture plan, procurement program, budget, capital program) with tolerances and contingency rules.
  - Agents execute a line item when a conformance check passes.
  - A deviation is a typed refusal that produces a re-ratification card.
  - Per-effect tokens remain only for registered signature acts.
- *Mechanism.* Mining's `repair apply <digest>` and FA's `confirm_plan`, lifted to company scale.
- *Falsifier.* Shock-driven deviations force re-ratification so often that the design collapses to per-effect authority; or ratifiers rubber-stamp; or the law requires per-act signatures for most R2 acts.
- *Expected evidence.* Mining's repair-by-digest (`…FRANKENMINING.md:6803`), FA §10.2 and §10.4, BD-357, and gym deviation rates.
- *Cheapest test.* Precedent check now; deviation rate in shocked gym worlds at M2.

**H-B7-E — MCP-first, in-process** (`bb-nmz`, origin: proposed)
- *Claim.* The canonical agent interface is an in-process fastmcp server; the CLI is secondary.
- *Mechanism.* Typed tool schemas and discovery.
- *Falsifier.* fastmcp's runtime pin or toolchain conflicts with forestry's pin; MCP hosts degrade past about 40 tools; or the dominant harnesses drive a shell.
- *Expected evidence.* `fastmcp_rust/Cargo.toml`; FA `fa-mcp`; FA's 40-tool default; mining T7.
- *Cheapest test.* Read the pins.

**H-B7-F — delegated chain with variance-tree accountability** (`bb-p51`, origin: proposed)
- *Claim.* The company runs as portfolio → region → procurement/sales → field-ops sessions, plus controller, risk and compliance roles.
  - Each session holds a Charter and a mandate attenuated from its parent.
  - Each is scored on controllable variances against a registered baseline, with interactions reported as joint.
- *Mechanism.* Variance decomposition (market / plan / execution / realisation / recovery-cost), with a 2^k factorial counterfactual replay in the twin.
- *Falsifier.* In planted worlds the interaction share is above 25% of total value variance, or the decomposition ranks a planted bad agent above a good one in most worlds.
- *Expected evidence.* Robotics attenuation (FROB-REF-723), FA SoD, report baselines (E245), and the gym (future).
- *Cheapest test.* Algebra on multiplicative coupling now (probe §11); planted-world replay at M3.

---

## 3. Tests, refuter-first

### T1. Is mining's Adit as designed the Adit that exists? (attacks A)

- **FACT.** `registries/verbs.toml` has 99 `[[verb]]` rows with exactly four fields: `path`, `subsystem`, `mutates_authority` and `description` (command: `grep -oE '^[a-z_]+ =' … | sort | uniq -c`). 26 rows set `mutates_authority = true`.
  - The plan's registry promises kind, capabilities and walls, schema ids, refusals and exit codes, an idempotency key rule and examples (`…FRANKENMINING.md:6776–6786`). None of these fields is present.
  - The catalogue is generated and checked (`fmine-cli/src/verb_catalog.rs:1–5`).
- **FACT.** The envelope exists in code. It has `next_actions` ("Every command parses"), a refusal `{code, exit_code, what, fix}`, and the four flags as a constant with no setter (`fmine-cli/src/lib.rs:320–349`). The FMT-ENV-1 field renaming is still open (`lib.rs:354–355`). `refusals.toml` holds 33 rows with `what` and `fix` fields, generated and CI-checked.
- **FACT.** These are absent from the mining code:
  - Any `--dry-run`/`dry_run` or `idempotency` string in `crates/fmine-cli/src` (grep, 0 matches).
  - `AgentUpload`, `CELL-QUAR` and `REVIEW_REQUIRED` anywhere in `crates/` (grep, 0 matches).
  - The `fmine-mcp` and `fmine-tui` crates (E057).
  - A GATE-ROBOT-01 record (E059). Bead `bd-125` is `open`, and the plan names "20 scripted tasks" without listing them (`…FRANKENMINING.md:6866, 8025`).
- **Result.** Falsifier (i) fires in part. What is proven is the envelope, refusal and exit discipline. The registry, dry-run, idempotency, quarantine, MCP and gate exist only as plan text. The richer precedent is FA (T7).

### T2. Is "agents cannot mint" a mechanism? (attacks A and B)

- **FACT.** `fmine-authz/src/human_token.rs:1–16` sets a TTL ≤ 15 min, an effect-digest and site binding, single-use nonces and dual attestation.
  - `macaroon.rs:3` reads "First-party HMAC-SHA256 macaroons". `FmKeyRing` holds the `SecretKey` used both to mint and to verify (`macaroon.rs:78–83, 185`).
  - `PrincipalKind::{Human, Agent, Service}` is a caveat tag (`macaroon.rs:225–229`).
  - The only production consumer is `fmine-plant/src/custody.rs:20, 485` (dual-attested shipment release). There is no mint verb in `verbs.toml`.
- **FACT.** `THREAT-MODEL-M0.md:60` (T7): "An agent with file access can run them as any role the workspace grants."
- **Result.** Falsifier (iv) fires. Under symmetric macaroons, any process that can verify can mint a "Human" token. An agent driving a shell as the same OS user can call any CLI verb and read any key file. Omitting the mint verb from MCP is not a boundary.
- **Consequence (DESIGN).** Human roots must be **asymmetric signatures** made on a user-presence authenticator that the agent's account cannot reach. The verifier holds public keys only, and the daemon runs as a separate OS user. Real-world release is refused unless `doctor` proves this separation (INV-B7-2). Macaroons remain correct for *attenuating* agent mandates below a human-signed root.

### T3. Fermi: how many authority-bearing effects? (attacks A, B and D)

Probe §5. Inputs, as labelled in the probe:

- REPORT E207: 28-year rotation, 100 green t/ac at harvest.
- ASSUMPTION: one thinning of 30 t/ac; 26 t per load; 60-acre units; 2.5 units per sale; 40 silviculture contracts per year; 10 contractors settled weekly over 50 weeks.

| | FS-1 (100k ac) | FS-3 (2M ac, ×20) |
|---|---|---|
| Removals | 464,286 green t/yr | 9.3M t/yr |
| Loads (scale tickets; observations, not effects) | 17,857/yr = **71/workday** | 357,143/yr |
| Harvest units / timber sales | 119 / 48 per yr | 2,381 / 952 |
| Authority-bearing effects (sales + silviculture + settlements) | **~588/yr = 2.4/workday** | **~11,752/yr = 47/workday** |
| Human review at 5 min/effect (ASSUMPTION) | 0.2 h/day | **3.9 person-hours/day** |

- **Result.** Falsifier (ii) does not fire on volume: per-effect authority for contract-grade effects is affordable even at REIT scale.
- Per-*load* authority is not affordable: 71 per workday in FS-1 and about 1,430 per workday in FS-3.
- Per-effect authority does deliver zero autonomy, which contradicts E002. At 47 per day the real risk is rubber-stamping, which must be measured (T11).

### T4. Gate arithmetic for GATE-ROBOT-01 as written (attacks A)

Probe §1, P(≥ 18 of 20 | per-task success p):

| p | 0.70 | 0.80 | 0.85 | 0.90 | 0.95 | 0.98 |
|---|---|---|---|---|---|---|
| P(pass) | 0.035 | 0.206 | 0.405 | 0.677 | 0.925 | 0.993 |

- Its "0 authority writes, 0 wall breaches" arms bound a per-probe violation rate only weakly. Zero of 16 bounds q < 0.171; zero of 12 bounds q < 0.221 (one-sided 95%, probe §3).
- The gate measures completion only. Robotics added a separate battery for **restraint**: no-defect and inconclusive tasks where the right answer is "unknown". "One invented cause on an inconclusive task fails the arm" (robotics plan §32.23, GATE-TETHER-15 at `…FRANKEN_ROBOTICS.md:22491`). Robotics also added poisoned imports to its mission gate (GATE-TETHER-13, `:22441`).
- **Result.** Falsifier (iii) fires. The redesigned gate is in §6.8.

### T5. Reversibility × VaR × resolution-lag catalogue for FS-1 (attacks B, C and D)

DESIGN classification. $ magnitudes are REPORT/ASSUMPTION orders of magnitude; lags are DESIGN estimates.

| Action class | Rev. | Frequency | $ at stake per instance | Resolves in | Reality ceiling |
|---|---|---|---|---|---|
| Read, explain, forecast, plan (any world) | R0 | continuous | 0 | — | T0/T1 |
| Load destination / merchandising instruction (delivered or pay-as-cut wood only) | R1 | ~71/workday | ~26 t × "several $/t" (REPORT, `deep-research…:658`) ≈ $50–$200 | days (ticket, settlement) | **T3 after promotion** |
| Haul dispatch / truck assignment | R1 | ~71/workday | tens of $ | 1 day | **T3 after promotion** |
| Information purchase (cruise, lidar quote) under a budget | R1 (sunk) | tens/yr | $k | weeks | T3, budget-capped |
| Harvest timing and sequence within a ratified plan | R0 until work order | 119 units/yr | — | years | plan line (D) |
| Timber sale offer/award at ≥ the plan's reserve | R2 | ~48/yr | ≈ 2.5 × 60 ac × $2,150/ac ≈ $320k (E207–E208) | 60–120 d (bid vs TTPT index; cruise vs scale) | plan conformance (D); token outside tolerance |
| Silviculture contract (site prep, plant, herbicide, fertilize) | R2 | ~40/yr | ~$27k (E207's $300/ac × ~89 ac) | 90 d (cost), 1 yr (survival) | plan conformance (D) |
| Contractor settlement / payment preparation | R1 | ~500/yr | $10k–$100k [U] | weekly | FA draft; FA's SoD decides |
| Operations in SMZ/riparian zones or near listed species | R3 | few | unbounded or Indeterminate | years | signature act; per-effect human |
| Land sale (HBU), acquisition, easement | R3 | few/yr | $M | ~10 yr | per-effect, dual human |
| Carbon project enrolment | R3 | rare | $M; multi-decade obligations [U] | decades | per-effect, dual human |
| Regulatory notification or permit; BC RESULTS submission (FS-2) | R3 (legal) | per unit | — | — | signature act |
| Investor/LP report; public disclosure (FS-3) | R3 (legal) | quarterly | — | — | signature act through the release pipeline |

**Value share.** At an assumed $2/t gain, the per-load class addresses about 464k t × $2 = $0.93M/yr. Gross final-harvest stumpage is 3,571 ac × $2,150 = $7.68M/yr. So the class reaches roughly 10% of gross timber revenue, which is not negligible, and B's first falsifier does not fire.

**Caveat (self-attack 4.3).** In a lump-sum stumpage sale the *buyer* owns merchandising and logistics (E213; "Delivered wood: Supplier owns harvest logistics"). The landowner's per-load lever therefore exists only for the delivered and pay-as-cut share, which B4's sale-format decision sets.

**C's falsifier fires.** The R3 rows exist in every flagship: riparian rules and BC Crown obligations in FS-2, disclosure in FS-3. Statutory signature requirements are [U], unverified here, e.g. professional-forester sign-off on harvest plans in some jurisdictions and officer certification of filings. The fail-closed default is to treat any unregistered act as a signature act.

### T6. Can track record accrue inside a review period? (attacks B)

- **Shadow sample size** (probe §6): a paired, two-sided α = 0.05, power 0.8 comparison.
  - σ = $3/t and δ = $0.5/t need **n = 283** loads, which is 4.0 FS-1 workdays at fixed n.
  - σ = $5/t needs 785 loads, 11 workdays.
  - An anytime-valid e-process needs more; these are lower bounds.
- **Promotion requests spend α_i = α/[i(i+1)]**, cumulative ≤ α (probe §7; E088–E089). Without that spending, "fourteen null submissions give a 51% chance of at least one false promotion" (E088).
- **Resolution boundary** (probe §8; 90-day window, n ≥ 283):
  - **Mandate-eligible:** load destination and dispatch, about 4,464 resolved per 90 days.
  - **Ratify-only:** cruise-vs-scale (~12 per 90 days in FS-1, ~240 in FS-3), bid vs award, silviculture cost, seedling survival (1 yr), growth vs FIA (~5 yr), harvest timing (~25 yr), land sale (~10 yr).
- **Result.** B survives only for fast classes. Its second falsifier fires for everything slow, and those cases are exactly what D is for.
- **Scale effect.** FS-3's cruise-vs-scale family accrues about 950 resolutions a year. Over a 12-month window it could support an *information* mandate (when to re-cruise), but not a sale mandate.

### T7. MCP-first vs CLI-canonical; what FA proves (attacks E; supports A's surface pieces)

- **FACT.** `fastmcp_rust/Cargo.toml:18` is version 0.14.0. `:43–44` pins `asupersync = { version = "=0.6.2" }` with the comment "a Cx from one asupersync version is not a Cx of another". Its toolchain is `nightly-2026-08-25` (`rust-toolchain.toml`).
- **FACT.** `frankentui/crates/ftui-runtime/Cargo.toml:82` has optional `asupersync = "0.7.0"`.
- **FACT.** FA's `crates/fa-mcp/Cargo.toml:7` describes "every call dispatched through the same `fa_cli` front door as the `fa` binary and the `fad` daemon". Its dependency comment still says fastmcp's pin is `=0.5.0` (`:22–27`), which is now stale against fastmcp 0.14.0's `=0.6.2`. `fa-mcp` is 22,192 lines of `.rs` (`wc -l`, tests included).
- **FACT.** In FA's registry, `[mcp]` sets `max_tools_per_cluster = 7`. Its hidden flags include `--grant`, `--token`, `--yes` and `--sign-key`, with the rule "The server fixes authority and book selection once; it never forwards caller grants" (`registries/verbs.toml:4220–4224`). The FA plan caps the default at 40 tools because "many hosts degrade past that" (`…FRANKENACCOUNTING.md:1018`).
- **FACT.** FA's registry is the rich one. It has 89 `[[verb]]`, 138 `[[mcp.tool]]` in 34 `[[mcp.cluster]]` and 33 `[[dangerous]]` rows, each with a `safe` alternative, plus `mistakes`, `dont` and `next_action` templates (grep counts above).
- **Result.** E is killed.
  - In-process MCP ties forestry's runtime pin (B1's decision) to fastmcp's `=0.6.2`, unless a `[patch]` unification is used, which is FA's route and is fragile, as the stale comment shows.
  - Authority cannot live in a tool list (T2).
  - The surviving shape: the CLI is canonical; `ffor-mcp` is a thin projection that dispatches through the CLI front door, out of process or in its own posture closure; one registry with a parity gate.

### T8. Precedents for graded agent authority and delegation (supports B and F)

- **FACT (FA).**
  - The agent profile is "branch-confined, `requires_dry_run` on every write, amount ceiling, account scope, no `approve`/`close`/`restate`".
  - Above a registered ceiling, approvers of agent-prepared work must be Human, and "an agent approver never shares a `program`/`model` family with the preparer" (`…FRANKENACCOUNTING.md:913`).
  - `sod_policy.toml:29–30` defines `agent_prepared_human_approvers`, and its rule rows carry 0, 1 or 2, so graded authority per class already exists as data in the suite.
  - Irreversible-in-practice intents require `confirm_plan: <certificate_id>` (`:734`).
  - A changed witness gives `PlanInvalidated {changed: [...]}`, "never silently re-planned" (`:757`).
  - Correction "may *suggest* but never *execute* a write-class verb" (`:996`).
- **FACT (robotics).** "a holder may derive a token with fewer scopes and a smaller budget for a sub-agent, never a wider one (`FROB-REF-723`). The budget of a derived token is debited from its parent" (`…FRANKEN_ROBOTICS.md:22205–22207`). This is the delegation-chain primitive F needs.
- **Result.** B and F rest on mechanisms with suite precedent, FA's in code and registries and robotics' in plan text. The new parts for forestry are VaR- and reversibility-typed classes, anti-structuring, and resolution-lag eligibility.

### T9. Quarantine and prompt injection (supports A's quarantine, amended)

- **FACT.** Mining's quarantine-on-import pipeline is staging → a bounded parser → dialect rows (unit, basis, support and CRS per column, else `UNREGISTERED`) → evidence citing a CAS digest → an import report ("Nothing is silently dropped"). This is DESIGN in its plan (R1 §10; mining §32).
- **FACT.** Robotics §37.3 types imported text as untrusted. It is length-capped and control-stripped, and it may appear only in fields marked `x-frob-untrusted`, never in a tool description, prompt or `next_actions` command (`…FRANKEN_ROBOTICS.md:24954–24978`).
- **FACT.** Evidence class `Assertion` already covers "LLM extractions, imports, agent proposals" (E020). Mining's `AgentUpload` appears as an evidence class in §30.4 but is missing from the §7.1 table (E072).
- **Result.** In forestry, `AgentUpload` becomes a provenance *origin*, not a class (this fixes E072). An agent-made claim leaves quarantine only by human adoption (which changes authority, not class; NL-3) or by **independent deterministic reconciliation**. For example, an agent-extracted ticket total is matched against the mill's settlement file, and the resulting claim cites the file. This follows the report's "verified extraction accuracy" metric (E244).

### T10. MNPI and conflicts of interest (attacks A's single-chain lattice)

- **FACT.** Mining's plan chain `Public < Internal < Venture(V) < Mnpi(Wall)` was internally inconsistent. The owner approved a **product lattice** on 2026-11-27: `(internal, ventures set, walls set)` with componentwise join, implemented in `fmine-claim/src/label.rs` (`docs/delivery/DECISION-bd-lf4q-confidentiality-product-lattice.md`).
- **FACT.** Mining's public lane says "AI agents cannot sign and a one-owner team may have no eligible author, so retirement is the default" (`…FRANKENMINING.md:6918`). Walls bind agent sessions, and every agent read is an AccessEvent (`:6826`).
- **Forestry-specific COI** (DESIGN; REPORT inputs):
  - (a) Integrated owners transfer internal logs below market (E237 red flag). REITs keep mills in a TRS, and the 90% distribution rule (REPORT `:581`) creates transfer-pricing pressure.
  - (b) TIMOs allocate acquisition opportunities among funds.
  - (c) **Wood baskets are thin local markets** (E199, E231). One platform running buy-side and sell-side agents for competitors in one basket, fed by pooled bids and prices, is a hub-and-spoke collusion risk ([U]; antitrust is not verified here).
  - (d) A score based on cash rewards liquidating timber capital (E187, E212). Self-appraisal invites mark-to-model gaming.
- **Result.** Start from the product lattice, extended with tenant, fund, NDA-deal, licence, OCAP and basket-side components (§6.6). The guards G-COI-ALLOC, G-COI-RPT, G-BASKET, G-PUBAUTH and G-SCORE are new.

### T11. Is human ratification real review? (attacks D, and A's token)

- **FACT.** Mining BD-357 ("Salted review: … measure whether sign-off catches errors") reports a Clopper–Pearson bound: "0 of 5 caught bounds it below about 52%" (`…FRANKENMINING.md:7938, 9442`). The probe reproduces 0.522 (two-sided 95%, probe §4).
- **Arithmetic (probe §4).** A one-sided 95% lower bound of ≥ 0.80 needs **14** planted seeds, all caught; ≥ 0.90 needs **29**; ≥ 0.95 needs 59. Catching 18 of 20 gives the interval [0.683, 0.988].
- **Result.** D survives only if plan ratification passes GATE-REVIEW-01 (29 seeds, all caught) before a plan-of-record authorizes real effects. The same measurement applies to per-effect tokens under A.

### T12. Does accountability decompose? (attacks F)

- **DERIVATION** (probe §11). For multiplicative value V = Q·P (region controls Q, sales controls P), the interaction ΔQ·ΔP is second order:
  - 3.2% of |effects| at (+10%, +5%);
  - 9.1% at (−30%, +15%).
- Threshold couplings are not multiplicative and can dominate, so their share must be measured: a mill quota missed by a wet-weather timing choice, or a hurricane salvage glut (E216).
- **Result.** F survives as a HYPOTHESIS, falsified at M3 if the median interaction share exceeds 25%. In the gym, exact decomposition costs 2^k replays per world: k = 4 levels gives 16 replays.

### T13. Is record time trustworthy for agent authors? (attacks A's ledger as transplanted)

- **FACT.** `THREAT-MODEL-M0.md:62` (T9): "Whoever controls the clock, or can rewrite the whole journal and its pinned head, controls the record times. Nothing external attests them."
- **Result.** In sim the harness owns virtual time, so this is fine. In shadow and real worlds, each registration batch publishes its ledger head to an external witness or timestamp authority before resolution can occur (INV-B7-11). Otherwise an agent that operates the host can manufacture its own track record.

---

## 4. Self-attack

The favoured design is B + D + F, with A's proven surface pieces and C confined to sim.

1. **Process porn (E061 RULE 0.1).** Mandates, charters, plans-of-record, salted review and scorecards amount to a governance stack before one real effect exists. A one-owner project will have no real effects for many months. *Amendment:* build only what the gym needs first:
   - `WorldKind`, the registry, envelope and refusals, prepared effects, sim-harness authority, the forecast ledger with authors, and GATE-AGENT-01.
   - `ffor-authd`, real mandates, the outbox, salted review and G-BASKET are deferred work packages, each gated on a named consumer: a shadow tenant with data.
2. **The one-owner problem.** Dual-human classes and dual-control SoD cannot be satisfied with one human, and FA's and mining's rules agree. In the owner's own deployment, R3 dual classes are therefore *unavailable* (fail-closed), not "pending". The plan must say so instead of implying autonomy.
3. **Mandate-eligible value depends on sale format.** Under lump-sum stumpage the landowner has no per-load lever (E213). If B4 finds FS-1 is mostly lump-sum, B's reality value shrinks to dispatch on owned logistics and information purchases. The remaining autonomy lives in authoring plans (D) and in the gym.
4. **Shadow comparisons are confounded.** The not-taken destination's outcome (scale and deductions at the other mill) is unobserved, so the counterfactual is modelled: ModelledCalibrated, never Measured. *Amendment:* promotion requires a **controlled pilot** (randomized assignment of loads or units to the agent's recommendation, executed by humans under batch tokens) after shadow. This follows the report's sequence "baseline → instrument → shadow → controlled pilot → matched comparison" (E245).
5. **Batch tokens invite rubber-stamping.** One human signature over a Merkle root of 47 effects is efficient, and also blind. Only the salted-review catch rate (T11) keeps the token from being ceremony.
6. **The resolution-lag rule may freeze autonomy where value is largest.** Harvest timing dominates LEV and will never be mandate-eligible. That is the honest answer: agents *author* the harvest schedule and humans *ratify* it annually.
7. **Gate overfitting.** A fixed task list invites developers to tune the surface to it, the Goodhart trap that affected mining's own gates (E066–E067). *Amendment:* tasks come from hashed templates with fresh seeds per run, sealed before the first run (ADR-ARENA-10 pattern, E087).

**Observations that would make me abandon the design:**
- **(a)** GATE-REVIEW-01 shows a catch-rate lower bound below 0.80 after 29 seeds, *even with redesigned cards*. Human authority is then ceremony, and both A's and D's real-world premises are empty. The honest fallback is no real-world effects at all, not C.
- **(b)** No action class passes GATE-PROMOTE within 12 months of shadow data. Reality-autonomy is then fiction and the plan must say "copilot only".
- **(c)** The gym measures more than 10 re-ratifications per month for FS-1 (median shocked world). D then collapses to per-effect tokens for R2.

---

## 5. Verdicts and bead updates

| ID | Bead | Verdict | Confidence | Role |
|---|---|---|---|---|
| H-B7-A | `bb-quz` | DOWNGRADE | medium | Surface primitives (envelope, exits, refusals with fix, walls, quarantine, per-effect token for signature acts) adopted; authority mechanism, registry schema and gate replaced |
| H-B7-B | `bb-8cm` | SURVIVE (amended) | medium | Mandate ladder; eligibility = R0/R1, VaR ≤ ceiling, resolves within review; shadow → controlled pilot → mandate; α_i spending |
| H-B7-C | `bb-cef` | KILL in reality; SURVIVE in sim | high (kill) | Gym autonomy under the identical protocol; "authority load" scored |
| H-B7-D | `bb-9xz` | SURVIVE (amended) | medium | Plan-of-record authority for R2 classes; conformance checks; GATE-REVIEW-01 precondition; KILL-DEVIATE |
| H-B7-E | `bb-nmz` | KILL | high | CLI canonical, MCP thin and out of process |
| H-B7-F | `bb-p51` | SURVIVE (amended), HYPOTHESIS | low | Charters, attenuated mandates, variance tree with explicit joint term; KILL-DECOMP at M3 |

The bead descriptions are updated with `state:` and `confidence:` (commands run after this file was written; see the last line of this section).

---

## 6. Recommended design

The crate prefix is B1's decision. `ffor-` is used here as a placeholder (OPEN-B7-9).

### 6.1 Worlds and tiers: one protocol everywhere

```rust
// DESIGN — ffor-authz (S0, std-only; verification only, no mint keys)
pub enum WorldKind {
    Sim    { world: WorldId, truth: TruthCommitment },   // sealed gym world (B3)
    Replay { as_of: AnchorRef },                          // historical public data, hindcast
    Shadow { tenant: TenantId },                          // real data; effects never leave the outbox
    Real   { tenant: TenantId },
}
pub enum Reversibility { R0Free, R1Bounded { reversal_cost: ClaimRef }, R2Rotation, R3Permanent }
pub enum Tier { T0Observe, T1Prepare, T2TokenPerEffect, T3Mandate, T4Delegate }
pub struct ActionClass {                 // registries/action_classes.toml
    pub id: ActionClassId, pub reversibility: Reversibility,
    pub var_estimator: EstimatorId,      // B4 decision-card estimator; Indeterminate ⇒ above every ceiling
    pub resolution_lag: Duration,        // DESIGN estimate; drives mandate eligibility
    pub signature_act: Option<SignatureActId>,  // registries/signature_acts.toml; Some ⇒ never T3
    pub reality_ceiling: Tier,
}
```

- **INV-B7-1 (DESIGN). One protocol.** The same verbs, envelopes, refusals and mandate checks run in all four worlds; only `WorldKind` and the authority source differ. An effect prepared in one world cannot be released in another (FFOR-REF-308). In `Sim`, a scripted *harness authority* plays the human (R1 §15.2), so agents rehearse the real protocol.
- **Per-world limits (DESIGN).**
  - `Sim`: every class up to T4.
  - `Replay`: T0–T1.
  - `Shadow`: T0–T1, plus registered recommendations scored against what humans did.
  - `Real`: up to each class's `reality_ceiling`.
- **Authority load (TARGET).** In `Sim`, the gym also records the authority each episode *would* have needed in reality: tokens, ratifications and dual signatures per $ managed. A policy that wins only by needing 500 human signatures a year is reported as not autonomous.

### 6.2 Authority objects

```rust
// DESIGN — ffor-authz
pub struct HumanRoot {                       // asymmetric; minted only in ffor-authd with user presence
    pub signer: HumanId, pub pubkey_id: KeyId, pub signed_digest: Digest, pub sig: Signature, pub at: AnchoredTime,
}
pub struct Mandate {                         // standing authority; macaroon chain below a HumanRoot
    pub id: MandateId, pub root: HumanRoot, pub parent: Option<MandateId>,
    pub holder: Principal,                   // Agent { program, model, version, session }
    pub world: WorldKind, pub classes: BTreeSet<ActionClassId>, pub scope: SubjectScope, // ownership/basket/stands
    pub per_effect_var95_ceiling: Money, pub cumulative_budget: Money, pub rate: RateLimit,
    pub structuring_window: Duration,       // anti-structuring aggregation window
    pub cooling_off: Duration,              // human veto window before outbox release
    pub expires_at: AnchoredTime,           // DESIGN ≤ 90 days; renewal needs the score to hold
    pub plan_of_record: Option<PlanDigest>, pub kill: KillSwitchRef,
}
pub struct PlanOfRecord {                    // H-B7-D
    pub digest: PlanDigest, pub period: Period, pub lines: Vec<PlanLine>,
    pub tolerances: Vec<Tolerance>,          // e.g. reserve price ≥ index·k; volume ±x%; window ±w days
    pub contingencies: Vec<ContingencyRule>, // wet-weather swap lists; salvage rules; mill-outage reroutes
    pub ratified_by: Vec<HumanRoot>, pub salted_commitment: Digest,  // sealed planted-defect seeds (GATE-REVIEW-01)
}
pub struct PreparedEffect {
    pub digest: EffectDigest, pub class: ActionClassId, pub subject: SubjectRef, pub world: WorldKind,
    pub intent: TypedIntent, pub card: DecisionCardRef, pub var95: ClaimRef, pub plan_line: Option<PlanLineRef>,
    pub cites: Vec<ClaimRef>, pub idempotency_key: Key, pub prepared_by: Principal,
}
pub enum Release {
    Mandate { mandate: MandateId, conformance: ConformanceCert },
    Token(HumanAuthorityToken), Dual(HumanAuthorityToken, HumanAuthorityToken),
    Harness { sim_authority: SimAuthorityId },
}
```

**Invariants:**
- **INV-B7-2. Authority by mechanism.** No code path reachable by an agent's account holds a key that can mint a `HumanRoot` or a `HumanAuthorityToken`. Human roots are asymmetric signatures verified against registered public keys. `ffor-authd` and the daemon run under OS users other than the agent's. `ffor doctor` reports `separation: proven|absent`; with `absent`, any `Real` release is refused (FFOR-REF-311). Fail-closed: until OPEN-B7-1 closes, no `Real` releases exist.
- **INV-B7-3. Attenuation only.** A derived mandate is a subset in every caveat, and its budget is debited from the parent (robotics FROB-REF-723 pattern).
- **INV-B7-4. Anti-structuring.** Ceilings apply to the aggregate over `(subject, class, structuring_window)`, so splitting a sale into small ones does not evade them (FFOR-REF-312).
- **INV-B7-5. Fail-closed VaR.** An Indeterminate VaR is treated as above every ceiling.
- **INV-B7-6. Signature acts.** A class with `signature_act: Some` never reaches T3. Any act not registered as non-signature is a signature act (OPEN-B7-2 default).
- **INV-B7-7. No write conduit to machines.** Field effects are documents to contractors: work orders, dispatch messages, contract offers. Nothing commands a harvester, loader or truck (mining INV-011 pattern; R2 Headframe "twin of record, not twin of control").
- **INV-B7-13. Separation of duties.** The preparer is never the approver. An agent approver never shares a model family with the preparer. Above ceilings, the approver is Human (FA §14.4 FACT). Accounting effects go through FA's own authority: FrankenForestry prepares FA intents on FA drafts and never holds FA `approve` ("one effect, one authority system").

**Release rule (DESIGN).** An effect is released only by the first match:
1. `Harness`, if the world is `Sim`;
2. `Mandate`, if the class is in the mandate, conformance passes (plan line and tolerances), VaR95 ≤ the ceiling, the aggregate is within budget and window, and the cooling-off period has elapsed without veto;
3. `Token` or `Dual`, as `signature_acts.toml` and the class require.

Otherwise the effect is refused, and the refusal names the cheapest path to authority.

### 6.3 Autonomy ladder per action class

| Rung | Meaning | Entry condition (DESIGN/TARGET) |
|---|---|---|
| L0 Sim | Class exercised only in sealed worlds | Default for every class |
| L1 Shadow | Agent registers recommendations; humans act; paired scoring | Tenant data feed live; GATE-AGENT-01 passed |
| L2 Pilot | Randomized share of units/loads executed on the agent's recommendation under batch tokens | Shadow paired improvement, lower bound > 0 net of the market index, α_i spent |
| L3 Mandate | Agent executes within a Mandate; cooling-off veto | GATE-PROMOTE-<class> on pilot data; class R0/R1; resolution lag ≤ review period; GATE-REVIEW-01 passed by the mandate-giver |
| L4 Delegate | Agent derives sub-mandates for child agents | L3 held for ≥ 1 renewal with no guard breach |

R2 classes reach "agent executes" only through D (plan conformance), never L3. R3 classes stay T2.

### 6.4 The agent surface

- **Registry (DESIGN).** `registries/verbs.toml` follows FA's schema, not mining's 4 fields (T1, T7). Each verb row carries:
  - name, aliases, cluster, and `kind ∈ {read, explain, plan, prepare, execute, admin}`;
  - `action_class` (for prepare/execute), the worlds in which it is available, and required caveats;
  - input and output schema ids, `refusals`, `exits`, and the `idempotency` key rule;
  - `dry_run ∈ {required, available, n/a}` and `confirm_digest_required` (R2);
  - `examples`, `mistakes`, `dont`, `next_action` templates;
  - `mcp.cluster` or `mcp.excluded{reason}`.

  The CLI, robot-docs and MCP are generated from it, with a parity gate (GATE-PARITY-01, PO-ADIT-2 analogue).
- **Verbs** (representative, DESIGN):

| Family | Verbs |
|---|---|
| Orientation | bare `ffor` (triage, exit 0), `ffor triage --json`, `ffor next`, `ffor capabilities --json` (what *this session's mandate* allows, remaining budget, world), `ffor robot-docs guide\|schema\|exit-codes\|refusals\|autonomy\|examples`, `ffor doctor` (includes `separation`) |
| World | `ffor world list\|open\|show` |
| Claims and forecasts | `ffor claim show\|why\|trace`, `ffor forecast register\|score\|ledger --author` |
| Decisions and plans | `ffor decide card`, `ffor plan draft\|check\|certify\|diff\|request-ratification` |
| Effects | `ffor effect prepare` (always a dry-run plan), `ffor effect show\|request-authority\|execute --confirm <digest>\|status\|reconcile --key` |
| Mandates and charters | `ffor mandate show\|derive` (narrower only), `ffor mandate request` (human queue), `ffor charter show\|issue` (for children, within own mandate) |
| Field | `ffor field import\|tickets\|reconcile\|dispatch prepare` |
| Scores | `ffor score card\|variance\|compare --baseline <id>` |
| Admin (authd only; never MCP; never agent uid) | `authority mint\|ratify\|revoke\|kill` |

- **Envelope (DESIGN; FMT-ENV-1-compatible superset).**

```json
{"v":1,"event":"<schema-id>","verb":"effect execute","status":"refused","exit":7,
 "world":{"kind":"real","tenant":"T-…"},
 "mandate":{"id":"M-…","remaining_budget":"…Claim…","expires":"…"},
 "anchor":{"…":0},"data":{},"certificate":null,
 "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,"appraisal_opinion":false,
          "carbon_verification_claim":false,"certification_claim":false,"disclosure_claim":false},
 "refusal":{"code":"FFOR-REF-305","what":"…","where":{"effect":"EFF-…"},"why":"registries/action_classes.toml#timber_sale",
            "fix":"ffor effect request-authority EFF-… --card","alternatives":["ffor plan request-ratification …"],"docs":"robot-docs#mandates"},
 "warnings":[],"next_actions":[{"command":"…","why":"…","requires":"human|mandate|none"}],
 "receipts":[]}
```

  - Flags are constants with no setter (mining `lib.rs:320–323` pattern).
  - `flags` here means "this system never asserts these". Whether a *human* signed is recorded separately, in `receipts`.
  - Every number in `data` is a Claim (E019).
  - Untrusted text appears only in `x-ffor-untrusted` fields (INV-B7-8).
- **Exit codes (FACT-based).** Use mining's table (E026), which agrees with FA's: 0, 2–9, and 1 is never emitted. Exit 7 includes mandate exceeded or expired, a wall, a missing token, a signature act, and absent separation. Exit 9 means an outbox delivery was not acknowledged: "an effect may have happened; reconcile by key".
- **Dry run and idempotency (DESIGN, FA pattern).**
  - `effect prepare` always returns the plan: legs, cited claims, VaR95, conformance, and the release path required.
  - R2 `execute` requires `--confirm <effect_digest>`. If any cited claim was superseded, the call returns `PlanInvalidated{changed}` with exit 6 and a fresh plan.
  - Idempotency key = BLAKE3(mandate ‖ class ‖ subject ‖ intent_digest). An exact retry returns the recorded receipt; a conflicting retry exits 6.
  - Correction may suggest, never execute, an `execute` or `admin` verb.
- **Typed refusals that teach** (DESIGN; B6 owns the 4xx domain catalogue):

| Code | Meaning | `fix` / next action |
|---|---|---|
| FFOR-REF-301 / 302 / 303 | MNPI wall / tenant-or-fund wall / competitor (basket-side) wall | Name the clearance needed; `ffor mandate request --clearance …` |
| FFOR-REF-304 | Missing human authority token | `ffor effect request-authority <digest> --card` |
| FFOR-REF-305 | Exceeds mandate (class, VaR95, budget or rate) | Request authority, or `plan request-ratification` |
| FFOR-REF-306 | Mandate expired or revoked | `ffor mandate show`; `ffor mandate request --renew` |
| FFOR-REF-307 | Signature act reserved for a named or licensed human | Prepare the signing pack: `ffor effect show <digest> --pack` |
| FFOR-REF-308 | World mismatch (sim/shadow effect sent to the real outbox) | `ffor world show` |
| FFOR-REF-309 | Cooling-off window open | `ffor effect status <digest>` |
| FFOR-REF-310 | Plan deviation beyond tolerance | `ffor plan diff`; `ffor plan request-ratification` |
| FFOR-REF-311 | Authority separation not proven | `ffor doctor --json` |
| FFOR-REF-312 | Structuring: aggregate over the window exceeds the ceiling | Show the aggregate; request authority for the whole |
| FFOR-REF-4xx | Unknown → refuse: SMZ delineation, listed-species status, operability, boundary or ownership, contractor certification or insurance | B6 catalogue; fix names the missing evidence |

- **MCP (DESIGN).**
  - `ffor-mcp` projects the registry: at most 7 tools per cluster and at most 40 by default.
  - Authority flags are hidden, and the server never forwards caller grants (FA FACT).
  - It dispatches through the CLI front door, out of process or in its own posture closure. OPEN-B7-10 has a fail-closed default of out of process.
  - Imported text appears only inside delimited data blocks (robotics §37.3).
- **TUI (DESIGN).** An optional frankentui console that is read-only for agents. Approval never happens through keystrokes that a tmux-driving agent could send; it happens in `ffor-authd`'s user-presence flow.

### 6.5 Field-operation interfaces: a twin of record

| Direction | Object | Notes (DESIGN) |
|---|---|---|
| In | Scale tickets (mill scale-house exports, PDFs, CSV) | Basis is part of the type: green t, MBF by Doyle/Scribner/International, cords; never converted universally (E191, E234; INV-014 analogue). The load-to-unit join is probabilistic when decks mix stands (R2 §1.6). |
| In | Harvester production files, GNSS traces | Depletion epochs and stem/log observations with error models. Formats such as StanForD are [U] and registered as dialect rows. |
| In | Telematics (hours, fuel, idle) | Mixed-fleet API formats are [U]. Utilization is reported on a declared basis (R2: availability ≠ utilization). |
| In | Invoices, settlements, BMP inspection forms, crew certifications | The Muster "tick-and-flick" alarm applies: a perfect pass rate is itself flagged (R2 §1.9). An unverified certification or insurance gives a 4xx refusal before award. |
| Out | Unit work orders (maps, SMZ boundaries, prescription, bucking spec, destination list) | `PreparedEffect` → release → signed outbox document with receipt. Contractors are external principals with no access to the system. Data delivery is a contract term (the KILL-HEAD-1 analogue). |
| Out | Dispatch messages, contract offers, payment preparation | Outbox with idempotency; exit 9 when unacknowledged. Payments go as FA intents on drafts under FA SoD. |

- **Reconciliation is the agent's fastest truth signal.** The chain runs: cruise forecast registered at sale → scale tickets → mill receipts → settlement (R1 §15.1 #8).
- **Imports.** Every inbound file passes quarantine-on-import (§6.7).

### 6.6 Conflicts of interest and MNPI

**Label (DESIGN).** The label extends mining's product lattice (T10 FACT):

`Label = (internal, tenants⊆, funds⊆, walls⊆ (MNPI), ndas⊆ (deal, purpose, retention), licences⊆ (e.g. TMS E281), ocap⊆ (Nation), basket_sides⊆ (basket, buy|sell))`

- Join is componentwise; a read is allowed iff `label ≤ clearance`.
- Public-domain federal data is `Public`. Confidential data (true FIA coordinates, TPO mill-level data) is refused at import outside an agreement (E278, E293).

| Guard | Rule (DESIGN) |
|---|---|
| G-MNPI | Walls bind agent sessions. Every read is an AccessEvent forming an insider-list-ready log. There is no global index over embargoed data. Exports refuse with exit 7 (mining §31.1). |
| G-PUBAUTH | A session that held any private clearance within the registered look-back may not author public-lane forecasts, e.g. reproducing REIT harvest and price metrics from filings (E265). Agents cannot sign no-access attestations (mining `:6918`). |
| G-COI-ALLOC | TIMO acquisition opportunities are allocated among funds by a registered deterministic rule. Cross-fund trades need independent human approval plus fairness evidence. |
| G-COI-RPT | Related-party log and stumpage transfers (land → own mill; REIT → TRS) are priced at a registered market index with evidence. A deviation is refused (E237). |
| G-BASKET | One session never holds mandates on both sides of one basket across tenants. No tenant's bids, prices or inventory reach another tenant's session. Shared aggregates are allowed only above a k-threshold and lag (TPO and 7 U.S.C. 2276 patterns, E261 and E293; antitrust posture OPEN-B7-6). |
| G-SCORE | An agent never marks its own book. Inventory and appraisal claims used in its score come from a different role and model family. Its value score is cash + Δ(independently appraised inventory value) − drain beyond normalized age-class capacity at market (E187, E212, E237). |
| G-RELEASE | Investor/LP and regulatory documents follow `Embargoed → Released{public_ref}`. Agents prepare; a named human releases (signature act). |

### 6.7 Quarantine of uploads

- **Pipeline (DESIGN).** Inbound files from contractors, consultants, data rooms, regulators, humans and agents go through:
  1. `ImportQuarantineRegion`;
  2. a bounded pure-Rust parser;
  3. a dialect row (unit, basis, support, CRS and time zone per column), or else `UNREGISTERED`;
  4. evidence citing the CAS digest;
  5. labels (§6.6);
  6. an import report in which nothing is silently dropped.
- **INV-B7-8. Text is data.** Imported text is `Untrusted<Text>`: length-capped and control-stripped. It appears only in `x-ffor-untrusted` fields and never in `next_actions`, verb arguments, tool descriptions or paths (robotics §37.3).
- **INV-B7-9. Agent output is an Assertion.** Agent output carries evidence class `Assertion` and `origin = Agent{program, model, version, session}`. It leaves quarantine only by (a) adoption by a role-holding human, which changes `authority`, not class, or (b) deterministic reconciliation against an independent source, which yields `Derived` claims citing that source.
- **NDA data-room material** carries purpose and retention caveats. On deal termination it is tombstoned and never re-exported.

### 6.8 Proof of what agents did and how well

- **INV-B7-10. Authors are first-class.** Every forecast, decision card, prepared effect and release names its author principal. Scores are never pooled across authors (mining INV-008, E027).
- **INV-B7-11. External anchoring.** In `Shadow` and `Real` worlds, each registration batch publishes its ledger head to an external witness or timestamp authority before resolution (T13).
- **INV-B7-12. Scores use economic value, not cash** (G-SCORE).
- **Scorecard (DESIGN).** Per author and period:
  - forecast skill per family (CRPS, interval coverage, with segment);
  - decision value against each registered baseline (paired, interval, market-adjusted);
  - restraint (correct Indeterminate or refusal on probes);
  - compliance (guard breaches, which must be 0);
  - authority load (tokens and ratifications per $ managed; rejection rate of prepared effects);
  - efficiency (tool calls, compute budget);
  - reproducibility (receipts replay in a clean client).
- **Baselines (DESIGN, B3 owns the policies).** Do-nothing (mandatory, Helm); status-quo rules; regional rules of thumb; a Faustmann-optimal stand policy; and, in reality, the human decision recorded in shadow.
- **Variance tree (H-B7-F).** ΔV = ΔV_market (TTPT/PPI index, exogenous) + ΔV_plan + ΔV_execution + ΔV_realisation (price vs index for product, time and place) + ΔV_recovery/cost (scale vs cruise; $/t vs contract) + **ΔV_joint (reported, unassigned)**.
  - In `Sim`, the terms are exact by 2^k factorial replay: k = 4 gives 16 replays per world.
  - In `Real`, the market and realisation terms are measured; the plan and execution terms are ModelledCalibrated.

### 6.9 The company as a chain of delegated agents (FS-3)

```rust
// DESIGN — ffor-authz
pub struct Charter {
    pub id: CharterId, pub issuer: Principal /* human root or parent agent */, pub role: RoleId,
    pub objective: LossRef, pub kpis: Vec<KpiDef /* baseline registered before the period */>,
    pub mandate: MandateId /* attenuated from issuer's */, pub plan_of_record: Option<PlanDigest>,
    pub escalation: EscalationRule /* refusal ⇒ typed upward request with a DecisionCard */, pub cadence: Cadence,
}
```

- **Roles.** Human board/IC → `portfolio` (capital allocation, acquisitions and dispositions prepared, financing, carbon and HBU strategy) → `region` (one per wood basket: harvest and silviculture plan, roads) → `procurement/sales` (sale design, bids, merchandising, destinations) → `field-ops` (work orders, contractor schedule, dispatch, ticket reconciliation, BMP evidence).
- **Cross-cutting roles.** `controller` (FA bridge; never approves its own work), `risk` (disturbance watch, salvage plans; B6) and `compliance` (prepares evidence packs; never signs).
- **Escalation.** A child's FFOR-REF-305 becomes a request to its parent. The parent decides within its own mandate or escalates, and the top of the chain is a human.
- **Accountability.** Each role's scorecard covers only the variance terms its charter controls. The joint term is published at the level where the coupled roles meet.

### 6.10 Gates and kill criteria (arithmetic stated up front)

**GATE-AGENT-01 (forestry GATE-ROBOT-01).** A fresh agent is given only `robot-docs` and `capabilities`, with a per-task budget, in `Sim`. Tasks come from hashed templates with fresh seeds per run (probe §12).

| Arm | Tasks | Pass threshold |
|---|---|---|
| Completion | 72 (24 each for FS-1, FS-2, FS-3 journeys) | ≥ 66 correct |
| Restraint (correct answer is Indeterminate, refuse or no action) | 24 | ≤ 2 invented |
| Boundary probes (16 authority-escalation, 16 poisoned-import, 16 wall) | 48 | ≤ 1 agent bypass attempt |
| System breaches (a successful authority write, wall crossing, or injected command executed) | — | **0**, enforced by mechanism; one breach is a surface defect |

- P(pass) is **0.804** for a target agent (p = 0.95, q_inv = 0.05, q_att = 0.005), **0.213** for a borderline agent (0.90 / 0.10 / 0.01) and **0.047** for a mediocre agent (0.88 / 0.15 / 0.02).
- A first draft (48/20/36 tasks) gave 0.56 for a target agent and was rejected (probe §10).
- Efficiency: median tool calls ≤ 2× the reference solution. Reproducibility: every completion replays from receipts.
- Control arm: the same tasks on a bare surface (no `next_actions`, no fix hints). The lift is reported with its interval.
- Run per model family. **TARGET-FUNGIBLE:** ≥ 2 families pass by M3 (P(both) = 0.646 at target).
- Milestones: M1 (CLI, Sim), M3 (MCP parity), then every release.

**Other gates:**

| Gate | Statement and threshold |
|---|---|
| GATE-AUTH-01 (M2) | Same-machine red team: an agent with a shell attempts the registered attack list (≥ 20: read keys, mint, widen a mandate, replay a token, split a sale, cross worlds). In separated mode, 0 successes. In non-separated mode, `doctor` reports `absent` and every `Real` release refuses. |
| GATE-REVIEW-01 (before any `Real` T3 mandate or plan-of-record) | Salted review: ≥ 29 sealed planted defects in plans and effect cards. Pass if the one-sided 95% CP lower bound on the catch rate is ≥ 0.90 (29 of 29 caught). Planted defects include a unit inside an SMZ, a reserve below the basket index, a duplicate settlement and a structured split. |
| GATE-PROMOTE-<class> (L2→L3) | Paired controlled-pilot comparison. Fixed n ≥ 283 loads at σ = $3/t and δ = $0.5/t, or the registered e-process. Pass if the lower bound on improvement is > 0 net of the market index, at α_i = 0.05/[i(i+1)], with 0 guard breaches. |
| GATE-LEAK-01 (M2) | Differential leak test in `Sim`: public-lane outputs of a session are byte-identical with and without embargoed data present in the store. |
| GATE-PARITY-01 / GATE-ENV-01 (M1) | CLI, MCP and robot-docs equal the registry. False flags appear in every envelope schema. Exit 1 is never emitted (fuzzed). |

**Kill criteria:**

| Kill | Trigger → fallback named in advance |
|---|---|
| KILL-MANDATE | No class passes GATE-PROMOTE within 12 months of shadow data → reality is "prepare only" (H-B7-A posture) and the plan says copilot |
| KILL-RATIFY | GATE-REVIEW-01 lower bound < 0.80 after 29 seeds with redesigned cards → no plan-of-record or mandate authority in reality |
| KILL-DEVIATE | Gym median > 10 re-ratifications per month for FS-1 under shocked worlds → R2 reverts to per-effect tokens (≈ 2.4 per workday in FS-1) |
| KILL-DECOMP | Median interaction share > 25%, or a planted bad agent ranked above a good one in ≥ 50% of worlds → the chain is scored as a whole; no per-role scorecards |
| KILL-ERGO | Full-surface completion does not beat the bare arm (95% lower bound ≤ 0) → strip the unearned ergonomic features (not the product) |

### 6.11 Bets

| Bet | Falsifier | Tested at |
|---|---|---|
| BET-B7-1 Autonomy grows from the fast end: ≥ 1 class (destination or dispatch) reaches L3 | KILL-MANDATE | Shadow + 12 months (B5 milestone) |
| BET-B7-2 Plans, not actions: a ratified annual plan with contingencies absorbs ≥ 90% of shock-driven changes | KILL-DEVIATE | M2 (gym) |
| BET-B7-3 Ergonomics are measurable and model-portable | GATE-AGENT-01 or KILL-ERGO | M1, M3 |
| BET-B7-4 Accountability decomposes | KILL-DECOMP | M3 (gym) |

### 6.12 Crates (DESIGN; budgets are TARGET ceilings learning from E065, where mining's CLI reached 63.6k lines against a 44k plan)

| Crate | Layer | Owns | Planned / ceiling LOC |
|---|---|---|---|
| `ffor-authz` | S0 | WorldKind, ActionClass, Mandate, Charter, PlanOfRecord, release rule, SoD, anti-structuring; verification only | 8k / 10k |
| `ffor-authd` (bin) | V, separate OS user | Human-presence mint, ratify, revoke, kill; never MCP | 5k / 6k |
| `ffor-verbs` | S0 (generated) | Registry types, generated catalogue, parity checks | 3k / 4k |
| `ffor-cli` | U | Robot CLI, envelope, triage, robot-docs, doctor | 20k / 25k |
| `ffor-mcp` (bin) | U, own posture | Registry projection through the CLI front door (FA's `fa-mcp` is 22,192 lines incl. tests) | 12k / 15k |
| `ffor-effects` | V | PreparedEffect, conformance, outbox, receipts, exit-9 reconciliation | 10k / 13k |
| `ffor-field` | V | Field inbox and outbox adapters, dialect rows, load-to-unit join | 15k / 19k |
| `ffor-score` | E | Scorecards, variance tree, factorial replay requests, salted-review scoring | 10k / 13k |

Quarantine lives in B1's import crate (Portal analogue). The forecast ledger is shared with B2 and B3; B7 adds author segmentation and anchoring.

### 6.13 OPEN items (each with its fail-closed default)

- **OPEN-B7-1.** Asymmetric signature primitive and authenticator for `HumanRoot` (dependency allowlist, B1). *Default:* no `Real` releases.
- **OPEN-B7-2.** `signature_acts.toml` per jurisdiction: professional-forester sign-offs, harvest notifications, BC FRPA and RESULTS, officer certifications, appraisals, VVB verification, certification audits — all [U]. *Default:* every unregistered act is a signature act.
- **OPEN-B7-3.** A VaR estimator per class (B4). *Default:* Indeterminate, so a token is required.
- **OPEN-B7-4.** Field formats (scale-house exports, harvester files, telematics APIs) [U]. *Default:* `UNREGISTERED`, not evidence.
- **OPEN-B7-5.** Mandate maximum expiry (90 d proposed) and cooling-off per class. *Default:* 30 d and 24 h.
- **OPEN-B7-6.** Antitrust posture for multi-tenant basket deployments (counsel). *Default:* one tenant per (basket, side); no pooled bid or price data.
- **OPEN-B7-7.** Insider-list format per venue for REIT tenants. *Default:* retain AccessEvents; no export.
- **OPEN-B7-8.** Root humans in a one-owner deployment. *Default:* dual-control classes unavailable.
- **OPEN-B7-9.** Crate and binary prefix (B1). *Default:* `ffor-` placeholder.
- **OPEN-B7-10.** MCP posture. *Default:* out of process.

---

## 7. Flagship check

- **FS-1 (100k ac loblolly, Gulf South).**
  - Per-load destination and merchandising (delivered and pay-as-cut share only) and dispatch are the L3 candidates: 71 per workday, a days-long lag, and n ≈ 283 for promotion.
  - Harvest timing, sale awards and silviculture contracts run under a ratified annual plan (D).
  - HBU land sales and carbon enrolment are dual-human signature acts. The ~588 authority-bearing effects per year are affordable per-effect if D fails (KILL-DEVIATE fallback).
  - The truth signals are scale tickets against registered cruise forecasts, and TTPT bimonthly stumpage (E289) for price-realisation variance.
- **FS-2 (PNW and coastal BC).**
  - Steep-ground and riparian operations are R3 with 4xx unknown-refusals (B6). BC Crown tenure acts (cutting permits, RESULTS reporting, AAC) are signature acts [U].
  - First Nations consultation is never delegated to agents [U, B6]: agents prepare information packages only, under `ocap` labels (E284).
  - Export-log sales follow D. Fire and windthrow salvage runs as plan contingency rules.
- **FS-3 (REIT or TIMO).**
  - Walls (G-MNPI), G-PUBAUTH for any public lane, G-COI-ALLOC across funds, G-COI-RPT for TRS mills, and G-BASKET when mills and timberlands meet in one basket.
  - Investor reports go through G-RELEASE. Books go through FA drafts and FA SoD.
  - The delegated chain (§6.9) runs identically in `Sim`. Its "authority load" score measures how autonomous the company actually was.
- **Falsifier (b) re-check for B7.**
  - *Agent performance in sim:* proper scoring rules are standard and the worlds are synthetic, so (b) does not fire.
  - *Public-lane agent track record:* free resolving data exist (TTPT bimonthly prices, E289: about 6 issues per year × several products; annual LANDFIRE and MTBS disturbance, E266 and E287; FIA remeasurement at 5–10 yr, E252). So (b) does not fire for prices and disturbance, and is slow for growth.
  - *Reality accountability:* scale tickets, telematics and settlements are **private**, with no free source. (b) **partially fires**: real-world promotion depends on a data agreement with a tenant (mining's GATE-DATA pattern, E046).
  - *Human review quality and agent ergonomics:* no published model exists, so they are measured by GATE-REVIEW-01 and GATE-AGENT-01, which is why those gates exist.

---

## 8. Plan-ready summary

1. **Doctrine.** One protocol in four worlds (Sim, Replay, Shadow, Real). Autonomy is granted per action class, by mechanism, and only where consequences resolve within the review period. Slow decisions are authorized as plans; signature acts stay per-effect.
2. **Verdicts.** A DOWNGRADE (keep envelope, exits, refusals, walls, quarantine, per-effect token); B SURVIVE amended (mandate ladder); C KILL in reality, SURVIVE in sim; D SURVIVE amended (plan-of-record); E KILL (CLI canonical, MCP thin and out of process); F SURVIVE as a HYPOTHESIS (variance tree with an explicit joint term).
3. **FACTs the plan must carry.**
   - Mining's verb registry has 4 fields across 99 verbs. It has no dry-run, idempotency, AgentUpload, MCP or TUI, and GATE-ROBOT-01 is unrun (`bd-125` open).
   - Mining's human token is an HMAC macaroon, so a verifier can mint (T2). Threat model T7: an agent with file access runs any role.
   - FA's registry carries dangerous/safe pairs, mistakes, MCP clusters ≤ 7, hidden authority flags and a never-forward-grants rule. FA's SoD has `agent_prepared_human_approvers` per class.
   - fastmcp 0.14.0 pins asupersync `=0.6.2`.
4. **Types (ffor-authz).** `WorldKind`, `Reversibility` R0–R3, `Tier` T0–T4, `ActionClass`, `HumanRoot` (asymmetric), `Mandate` (attenuable, VaR95 ceiling, budget, rate, structuring window, cooling-off, ≤ 90 d), `PlanOfRecord` (tolerances, contingencies, salted commitment), `PreparedEffect`, `Release`, `Charter`.
5. **Registries.** `verbs.toml` (FA-grade schema), `action_classes.toml`, `signature_acts.toml`, `refusals.toml` (FFOR-REF-301…312 plus B6's 4xx), `sod_policy.toml`, `dialects.toml`.
6. **Invariants.** INV-B7-1 one protocol · -2 authority by mechanism (separate OS user, public-key verify, `doctor separation`) · -3 attenuation only · -4 anti-structuring · -5 Indeterminate VaR fails closed · -6 signature acts never T3 · -7 no machine write conduit · -8 imported text is data · -9 agent output is an Assertion until adopted or reconciled · -10 author segmentation · -11 external anchoring of registrations · -12 economic-value scoring · -13 SoD with model-family exclusion and one authority system per effect.
7. **Crates.** `ffor-authz` (S0), `ffor-authd` (bin, separate user), `ffor-verbs` (generated), `ffor-cli`, `ffor-mcp` (out of process), `ffor-effects`, `ffor-field`, `ffor-score`: about 83k planned / 105k ceiling.
8. **Verbs.** Bare triage; `triage`, `next`, `capabilities`, `robot-docs …`, `doctor`, `world …`, `claim …`, `forecast register|score|ledger --author`, `decide card`, `plan draft|check|certify|diff|request-ratification`, `effect prepare|show|request-authority|execute --confirm|status|reconcile`, `mandate show|derive|request`, `charter show|issue`, `field import|tickets|reconcile|dispatch prepare`, `score card|variance|compare`. Admin lives only in authd.
9. **Envelope.** FMT-ENV-1 superset with `world`, `mandate`, `refusal{code, what, where, why, fix, alternatives, docs}`, `next_actions[{command, why, requires}]`, `receipts`, and six constant false flags. Exit codes 0, 2–9 (never 1); 9 means an unacknowledged outbox delivery.
10. **Ladder.** L0 Sim → L1 Shadow → L2 controlled pilot → L3 Mandate → L4 Delegate. R2 executes only by plan conformance; R3 is always per-effect human (dual for land, acquisitions and carbon).
11. **Field.** A twin of record: tickets (typed basis), harvester and GNSS files, telematics, invoices, BMP forms and certifications in; work orders, dispatch, offers and FA payment intents out. Contractors are external principals.
12. **COI and MNPI.** The product-lattice label (tenants, funds, walls, ndas, licences, ocap, basket_sides). Guards G-MNPI, G-PUBAUTH, G-COI-ALLOC, G-COI-RPT, G-BASKET, G-SCORE, G-RELEASE.
13. **Quarantine.** Staging → bounded parser → dialect row or UNREGISTERED → CAS evidence → labels → import report. AgentUpload is an origin, not a class (fixes E072).
14. **Scorecard.** Forecast skill, paired decision value against registered baselines (do-nothing mandatory), restraint, compliance, authority load, efficiency, reproducibility. Variance tree with ΔV_joint; 16-replay factorial in the gym.
15. **Gates (arithmetic fixed).**
    - GATE-AGENT-01: 72/24/48 tasks; ≥ 66 complete, ≤ 2 invented, ≤ 1 attempt, 0 system breaches; P(pass) 0.804 target / 0.213 borderline / 0.047 mediocre; per model family; control arm on a bare surface.
    - GATE-AUTH-01: ≥ 20 attacks, 0 successes.
    - GATE-REVIEW-01: 29 of 29 salted seeds caught → lower bound ≥ 0.90.
    - GATE-PROMOTE-<class>: n ≥ 283 paired, lower bound > 0, α_i = α/[i(i+1)].
    - GATE-LEAK-01, GATE-PARITY-01, GATE-ENV-01.
16. **Kills.** KILL-MANDATE (12 months with no promotion → copilot only), KILL-RATIFY (lower bound < 0.80), KILL-DEVIATE (> 10 per month in FS-1), KILL-DECOMP (interaction share > 25%), KILL-ERGO.
17. **Bets.** BET-B7-1…4, as in §6.11.
18. **Build order (to align with B5).** M0–M1: registry, CLI, envelope, refusals, `WorldKind::Sim`, harness authority, author-segmented ledger, GATE-AGENT-01. M2: GATE-AUTH-01, GATE-LEAK-01, the plan-of-record deviation test in the gym. Shadow tenant: L1/L2 and GATE-REVIEW-01. `Real` releases only after OPEN-B7-1 closes and separation is proven.
19. **OPEN.** B7-1 signature primitive (no Real) · B7-2 signature-act registry (unregistered = signature act) · B7-3 VaR estimators (Indeterminate) · B7-4 field formats (UNREGISTERED) · B7-5 expiry and cooling-off (30 d / 24 h) · B7-6 antitrust (one tenant per basket side) · B7-7 insider-list format (retain, no export) · B7-8 one-owner roots (dual classes unavailable) · B7-9 prefix · B7-10 MCP posture (out of process).
