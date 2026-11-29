# MOR Case — FrankenForestry

Run `20261127T233000Z`. Evidence cutoff: 2026-11-28 00:05 UTC. Built by the lead agent (header, E001–E009,
assumptions, pivotal unknowns) and three read-only evidence builders (Parts A–C) before any design argument.
This is a neutral case file. It records what was observed and what is unknown; it does not argue for an
architecture. Every E### points to an inspectable artifact (`path:line`, paths relative to `~/projects/`), a
recorded execution, an attributable owner fact, a re-fetched external source, or a transparent derivation.
Kinds: OWNER, ARTIFACT, EXECUTION, DERIVATION, REPORT (a claim in the generated industry report, not verified),
DIGEST (supported only by an earlier agent digest in `franken_forestry/planning/research/R1–R6`), EXTERNAL
(re-fetched 2026-11-27, URL given), EXTERNAL-UNVERIFIED (published, not re-fetched; context, not proof).

Sibling commits read (read-only):

| Repo | Commit | Date |
|---|---|---|
| frankensim | `6638c9d303843351bbb9ae24683aefca6c25f3b9` | 2026-11-27 |
| asupersync | `9c64d5d890577de8d5ae414adf8250c14bc196bd` | 2026-11-27 |
| franken_mining | `5e95889e66865ecedccda1356b62157b9c236593` (working tree dirty, see E005) | 2026-11-27 |
| franken_accounting | `86f817fab0f15aa6b086f5cb4069df31dfa699c9` | 2026-11-27 |
| franken_robotics | `4ae4b6ee4b215d22cc86a41b0accc1beb2c6a75a` | 2026-11-27 |
| franken_distributor | `9895d463fcdc6c6b4067174a3240ad83c4a96002` | 2026-11-27 |
| frankenlife | `ea73ebb732972ef2acaffff9a39673d79dba71bf` | 2026-11-27 |
| franken_chemistry | not a git repo (planning artifacts only) | 2026-11-27 |

## Decision Contract

- **Primary question.** What architecture, scope boundaries, consumption posture toward asupersync, the franken
  suite and FrankenSim (including its materials database), data strategy and build order should FrankenForestry
  adopt so that it delivers (a) a bottom-up simulation of timberland — from soil, tree and stand through
  silviculture, harvest, logistics, mills, markets, risk, carbon, land use, accounting and tax — and (b) a "gym"
  in which AI agents manage timberland assets and whole timberland companies end to end, with performance that
  can be measured honestly?
- **Decision owner.** The project owner (E002). The plan proposes; the owner ratifies. Changes to sibling repos
  belong to those repos' maintainers and their AGENTS.md rules (E007, Part B).
- **Horizon.** Program: a 24–36 month build; the costliest-to-reverse decisions fall in the first quarter (claim and
  ledger schemas, forest-state representation, the gym's unit of work, consumption posture, geospatial substrate).
  Domain: forest decisions play out over 1–100 years, so many outcomes resolve long after they are predicted.
- **Scope.** Architecture; forest representation and growth; decisions (silviculture, harvest scheduling,
  procurement, merchandising, logistics, mills, markets, capital allocation, carbon, land/HBU); risk; accounting and
  tax bridge; the gym; agent surface; FrankenSim and matdb extension; public-data lane; verification; build order.
- **Exclusions.** Writing implementation code now; legal, tax, appraisal or investment advice to real parties;
  trading; field robotics hardware; any action on real lands or accounts.
- **Success criterion.** A plan a fresh agent can implement without asking the owner what something means; load-
  bearing choices grounded in cited evidence; explicit no-claim boundaries; falsifiable gates and kill criteria.
- **Loss function (most costly first).**
  1. A gym or benchmark that agents can exploit, producing false claims of management improvement.
  2. Predictive authority claimed beyond evidence over long horizons (growth, prices, disturbance, carbon), or
     numbers laundered from assumed to measured.
  3. Breadth that never closes one trusted end-to-end loop (see the model project's M0 state, Part A).
  4. Substrate or dependency choices that force a rewrite (unpinned or unconverged siblings; a missing geospatial
     base).
  5. Licence or confidentiality violations in the data lane (Part C).
  6. Duplicating FrankenSim or suite capability instead of extending it.
  7. Missing the real upside (value an end-to-end agent could add across silviculture, harvest, procurement, mills
     and capital).
- **Changeability.** Crate boundaries and wedge choice are cheap to change in months 0–3; persisted formats (claim,
  ledger, CAS), public verb names and refusal codes become costly once agents and fixtures depend on them.

## Project Identity and Non-Negotiables

- `~/projects/franken_forestry` holds two owner-supplied domain documents and this planning tree; no code, Cargo
  workspace, README or git repository (E004).
- Owner-stated requirements (E002, E003): a complete bottom-up simulation system and "gym" for doing and studying
  all aspects of timberland management, to make the most productive use and money from forests over the long
  term; the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire
  timberland companies and assets end to end autonomously; built on asupersync and the franken suite; leverage and
  expand FrankenSim and its materials database; franken_mining as the worked example; think about detailed free
  data on forest lands in the US and Canada from government, regulators and other entities.
- Conventions every sibling plan inherits (Part A, Part B): memory-safe Rust; dependencies limited to the owner's
  Franken projects plus a short allowlist; determinism classes; explicit budgets; provenance-complete ledgers;
  agent-first typed interfaces with structured refusals; a CONTRACT.md per crate.

## Deployment and Use Context

- Primary users: AI agents (E002); humans who authorize, audit and own outcomes — foresters, timberland managers,
  procurement and mill managers, CFO/controllers and tax staff, investors/LPs, regulators and certifiers, appraisers
  (owner brief, Part C).
- Reference hardware: Apple Silicon and many-core x86; builds go through `rch` (E007). At evidence time the build
  host was heavily loaded (E008).
- Machine-local rules: no deletion without the owner's explicit command; no destructive git; large scratch on
  `$BUILD_SSD`; signal only processes you started; never repair Agent Mail (E007).

## Evidence Index — Header (E001–E009)

| ID | Kind | Source | What it establishes |
|---|---|---|---|
| E001 | OWNER | first user message of session `ae920e0c` (2026-11-27) | The owner asked for `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`, produced with /planning-workflow, /idea-wizard, /modes-of-reasoning-project-analysis and /brennerbot-with-ntm, "only … after you've done a thorough job of understanding the model projects". |
| E002 | OWNER | same message | Verbatim scope: "A complete bottoms up simulation system and "gym" for doing and studying all aspects of timber land management to make the most productive use and money over the long term of forests; to be the optimal agent-intuitive, agent-ergonomic, agent-legible system for AI agents to manage entire timberland companies and assets end to end autonomously and unlock massive performance improvements and efficiencies". Built "on asupersync and the franken suite"; "really leverage and expand on frankensim and frankensim's existing elaborate materials database"; "franken_mining is a very good worked example given that it's another extractive industry". |
| E003 | OWNER | second user message, same session | "look at the documents in this folder as well and read them; also think as you go about sources of detailed free data about forest lands in the US and Canada from the government and various regulators and other entities." |
| E004 | EXECUTION | `ls -la ~/projects/franken_forestry` (2026-11-27 23:30Z) | Contents: `deep_research_prompt.md` (31 KB), `deep-research-result-chatgpt.md` (76 KB), `.ee/`, `planning/` (research digests R1–R6 written this session). Not a git repository. |
| E005 | EXECUTION | `git -C franken_mining show HEAD:Cargo.lock` → 43 `[[package]]`, no `asupersync`; working-tree `Cargo.lock` (status ` M`) → 279 packages incl. `asupersync 0.6.2` (git rev `a5d23e8d`, lines 99–101) and `fsqlite 0.5.1` (lines 1131–1133) | Reconciles E052 (Part A) and E179 (Part B): at committed HEAD mining links no asupersync; an uncommitted change in progress on 2026-11-27 resolves asupersync 0.6.2 and fsqlite 0.5.1. Both earlier rows were true when read. |
| E006 | EXECUTION | `git -C <repo> log -1 --format='%H %cs'` | Commit table above. |
| E007 | ARTIFACT | `~/AGENTS.md`; `~/projects/AGENTS.md` | Workspace safety rules: no deletion without exact owner command; forbidden destructive git; signal only own processes; never restart/repair Agent Mail; never touch cass data; large scratch via `$BUILD_SSD`; cargo via `rch` shim. |
| E008 | EXECUTION | `uptime` (2026-11-27 23:29Z); `sysctl hw.ncpu hw.memsize` | Load averages 127 / 195 / 181 on 36 cores, 256 GiB RAM; about 20 other NTM sessions live. Builds are slow and contended at evidence time. |
| E009 | ARTIFACT | `franken_chemistry/planning/brenner/.brenner_workspace/phase0_scope_decision.md`; `franken_chemistry/MOR_CASE.md:1-20` | A same-day sibling (FrankenChemistry) ran the same four skills: MOR_CASE first, then a live NTM Brenner squad (cc:3, cod:1, agy:1, ntm-inbox coordination after Agent Mail timed out), merged Phases 3–4 per pass, then MOR claims/audit/report. |
