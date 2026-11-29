# Round-2 Review — Agent Ergonomics, Intuitiveness & Legibility (`R2_agy_agent_ergonomics`)

- **Reviewer:** `agy_1` (Gemini), read-only review against assembled `plan.md` (`10,782` lines, `1,166,184` bytes, `problems=0`)
- **Lens:** `~/.claude/skills/agent-ergonomics-and-intuitiveness-maximization-for-cli-tools/SKILL.md` (19 Kernel Axioms, 11 Dimensions, 12 Polish-Bar Non-Negotiables, 33 Operators, Mega-Command / Error-Rewriting / MCP-Audit methodologies) + owner's goal (*AI agents run entire timberland companies end to end*) + `planning/reviews/R2_RULES.md` (§3 dedup binding, §4 replace-don't-append)
- **Scope audited:** `§3` (worked journeys), `§7–§12` (claims, units, support, forecasts, refusals/exits/flags), `§13–§25` (all domain verbs, refusals & agent views), `§26` (`DecisionCard`/`PlanOfRecord`/company tier), `§27.18–27.19` (gym verbs/refusals), `§28` (worlds, mandates, line release, effects), `§29` (agent surface, envelope, briefs, MCP, gates), `§33.6–33.7` (data verbs/refusals), and `Appendix H/I` (all 704 `fforest` references & ~160 refusal rows)
- **Proposals:** **18 ranked revisions (`ERGO-01`–`ERGO-18`)** across `47` verified non-overlapping git-diff hunks (`358` lines)
- **Aggregate net byte delta (`R2_RULES §4`):** `37,007` B replaced → `42,965` B = **`+5,958` bytes** (harvesting exact R1 dedup wins in `§11.4`, `§29.4`, `§29.6`, `§33.7`, and `Appendix I` so major architectural upgrades stay budget-disciplined)

---

## 1. Executive Assessment — Answering the Four Owner Questions

FrankenForestry already has an unusually strong epistemic foundation: typed `Claim`s (`§7`), setter-free constant `NoClaimFlags` (`§11`), single-registry generation (`ADR-SURF-01`), four-world protocol symmetry (`ADR-AUTH-01`), deterministic briefs (`§29.8`), and an out-of-process MCP sidecar (`ADR-SURF-02`). **However, auditing the assembled plan through the CLI Agent-Ergonomics Polish Bar reveals concrete structural gaps that would repeatedly stall, mislead, or blow the context window of an autonomous agent running a timberland company without a human:**

| Owner Question | Current State in Assembled Plan (Cited Evidence) | Top Fixes |
|---|---|---|
| **1. Discover what to do next?** | **Blocked at shift start & object lookup.** `triage` (`§29.5:6706`) omits timberland ops queues (`ReliefPending`, `PlanLineStaleNotice`, expiring quotes/leases, minted human tokens, quarantined imports); **ZERO `list` verbs** exist for `effect`, `plan`, `mandate`, `decision card`, `charter`, and no `plan status` or `authority pending` exists (`§26.11`, `§28.15`); **68 flat top-level CLI roots** collide across `§13–§25` (plus phantom `buy_evidence` at `§17.9:3360`); `capabilities --json` lacks `exit_codes`, `env_vars`, `limits`, `contract_version`; `world open` has no concurrency-safe shell binding. | `ERGO-01`, `ERGO-04`, `ERGO-07`, `ERGO-08`, `ERGO-09`, `ERGO-10`, `ERGO-14`, `ERGO-16`, `ERGO-18` |
| **2. Recover from every refusal?** | **Multiple recovery loops & zero intent inference.** Grep finds **0** mentions of `levenshtein`/`did you mean`/`NO_COLOR`/`SOURCE_DATE_EPOCH`/`stdout`; no exit-2 `UsageError` refusal code exists; `REF-258`/`267` (`§33.6:7864,7872`) emit `admin`-only `fix_cmd`s and `REF-414` (`§24.5:4836`) emits agent-forbidden `contractor verify`; `§28.14` has bare `effect prepare` & stale `313/327` fixes; `§13.7/§16.7` omit `<id>` on `landbase amend`; `Refusal` lacks `retryable`, `retry_after_s`, `requires_input`, `stale_refs[]`; `doctor` omits `fa_bridge`/`mcp`/`mirrors`/`recommended_action`; `GATE-ENV-01` checks syntax, never closed-loop caller recovery. | `ERGO-05`, `ERGO-06`, `ERGO-12`, `ERGO-15`, `ERGO-17` |
| **3. Budget its context?** | **Unbounded read blowups & timeouts.** Only `brief` has `--budget-bytes`, yet `INV-ENV-2` serializes full ~600 B `Claim`s per number on unbounded reads (`inventory show`, `landbase inspect`, `req list`, `field reconcile`, `forecast ledger`, `data catalog`); **0** occurrences of `--limit`, `--cursor`, `--from-stdin`; long solves (`schedule propose 120s`, `gym qualify 22.4 core-h`, `kiln run`) lack `--wait`/`--async`/`job` handles; FS-1's ~71 loads/day have no NDJSON batch mode; `GATE-AGENT-01` caps tool calls but not output bytes. | `ERGO-03`, `ERGO-11`, `ERGO-13`, `ERGO-17` |
| **4. Never be misled about what is known?** | **5-way envelope drift & missing fallback/ceiling beacons.** `§11.4:1508` and `§29.6:6721` disagree on 5 envelope fields (`§29.6` even shows `exit: 7` + `effect_state: "unknown"`!); `FMT-ENV-1` lacks computed `epistemic.decision_grade`, `active_claim_ceiling`, `world.effects_real`, `anchor.freshness`, and `fallbacks_active[]` (so degraded fallbacks like oracle-lane Landbase, `FVS-SN-Surrogate`, pre-`GATE-WOOD-05` `FixedPrice`, or M3 local tax ledger look identical to full mode on `exit: 0`); `§11.3` leaves exit `0` vs `4` ambiguous on `Indeterminate`. | `ERGO-02`, `ERGO-09`, `ERGO-12`, `ERGO-14` |

### Pre-Revision Rubric Baseline (Evidence-Anchored per Skill Axiom 16)

| Dimension | Current Score (0–1000) | Evidence Anchor in `plan_r2.md` | Target After `ERGO-01`–`ERGO-18` |
|---|---:|---|---:|
| 1. `agent_intuitiveness` | 480 | 68 flat roots, 5 duplicate verbs, phantom `buy_evidence` (`L3360`), missing `list` verbs (`L5351`, `L6541`) | 860 |
| 2. `agent_ergonomics` | 520 | `triage` omits ops queues (`L6706`), no `--from-stdin` for 71 loads/d (`L6198`), no `--async`/`job` (`L3076`, `L6048`) | 900 |
| 3. `agent_ease_of_use` | 620 | `capabilities` lacks exits/env/limits (`L6709`); `world open` binding unspecified (`L6542`); MCP caps at 40 with no profile/discovery (`L6787`) | 900 |
| 4. `output_parseability` | 560 | 5-way `§11.4`/`§29.6` envelope drift (`L1508` vs `L6721`), no `stdout`/`stderr` spec, ambiguous exit `0` vs `4` (`L1467`) | 940 |
| 5. `error_pedagogy` | 540 | Role-bouncing `fix_cmd` (`258/267/414`), prose-only fix columns (`§13–§26`), no `retryable`/`stale_refs`/`requires_input` | 920 |
| 6. `intent_inference` | 150 | 0 mentions of Levenshtein/`did you mean`/env-var hints/exit-2 `UsageError` envelope across all 10,784 lines | 850 |
| 7. `safety_with_recovery` | 760 | Strong authd/sealer/occurrence/exit-9 (`L6384`), but `effect prepare` dry-run vs reserve conflict (`L6368` vs `L6542`), no `effect revoke`, implicit `Real` risk | 950 |
| 8. `determinism_and_reproducibility` | 780 | Strong CAS/BitwisePortable/briefs (`L1685`, `L6777`), but `SOURCE_DATE_EPOCH` & `LC_ALL=C` unmentioned; no `data_hash` in `FMT-ENV-1` | 940 |
| 9. `self_documentation` | 640 | `robot-docs` exists (`L6711`) but no `<80`-line `guide`, no `--help` footer, ad-hoc schema ID `creq` (`L6026`), no MCP resources | 920 |
| 10. `composability` | 420 | 0 mentions of `NO_COLOR`/`CI`/`TERM=dumb`/non-TTY/`--limit`/`--cursor`/`--from-stdin` | 900 |
| 11. `regression_resistance` | 660 | `GATE-AGENT-01`/`ENV-01` strong base (`L6824`), but no intent corpus, closed-loop recovery, output-byte cap, or non-TTY determinism test | 930 |

---

## 2. Ranked Summary Table (`ERGO-01`–`ERGO-18`)

| Rank | Pri | Owner Question | Parts Touched | Net Bytes | Proposal |
|---|---|---|---|---:|---|
| **ERGO-01** | P0 | Discover what to do next | `P4.md` | **`+652`** | Upgrade `fforest triage` & `fforest next` into a Two-Phase Timberland-Operations Mega-Command (`FMT-TRIAGE-1`) + `--robot-*` Shortcuts |
| **ERGO-02** | P0 | Never be misled about what is known | `P2.md`, `P4.md`, `P5B.md` | **`-549`** | Unify `FMT-ENV-1` (Fixing 5-Way `§11.4`/`§29.6` Drift), Add Anti-Misleading Epistemic/Fallback Fields, and Mandate Strict `stdout`/`stderr` Split |
| **ERGO-03** | P0 | Budget its context | `P2.md`, `P4.md` | **`+403`** | Universal Context-Budgeting (`--view card|full`, `--budget-bytes`, `--limit`, `--cursor`, `--fields`, `--count`) and Expanded Cross-Domain Briefs |
| **ERGO-04** | P0 | Discover what to do next | `P3B.md`, `P4.md` | **`+592`** | Close Missing Discovery & Lifecycle Verb Gaps on Core Operating Objects (`effect`, `plan`, `mandate`, `decision`, `charter`, `authority`) |
| **ERGO-05** | P0 | Recover from every refusal | `P2.md`, `P4.md` | **`+766`** | Add Deterministic Intent Inference (Levenshtein-1 Typos, Alias Redirects, Missing-ID Discovery) and Non-TTY / Env-Var Discipline |
| **ERGO-06** | P0 | Recover from every refusal | `P2.md`, `P3A.md`, `P3C.md`, `P4.md`, `P5B.md` | **`-503`** | Eliminate Role-Bouncing, Prose-Only, and Broken `fix_cmd`s Across Refusals (`§11.4`, `§28.14`, `§24.5`, `§33.6`, `§13.7`, `§16.7`) & Add Structured `retryable`/`stale_refs` |
| **ERGO-07** | P1 | Discover what to do next | `P4.md` | **`+659`** | Complete `capabilities --json`, Bound `robot-docs guide` (< 80 Lines), Unify Schema IDs (`robot-docs schema`), and Mandate `AGENT/AUTOMATION` `--help` Footers |
| **ERGO-08** | P1 | Discover what to do next | `P3A.md`, `P3B.md`, `P3C.md`, `P4.md` | **`-17`** | Consolidate 68 Flat CLI Roots into 24 Domain Clusters Aligned 1:1 with MCP, Enrich `FMT-VERBS-1`, and Eliminate 5 Cross-Part Verb Collisions + Phantom `buy_evidence` |
| **ERGO-09** | P1 | Never be misled about what is known | `P4.md` | **`+316`** | Define Explicit Multi-Agent World & Session Binding Precedence (`--world` > `FFOREST_WORLD` > `FFOREST_SESSION`), Forbidding Implicit `Real` Targeting |
| **ERGO-10** | P1 | Discover what to do next | `P4.md` | **`+24`** | Upgrade `fforest-mcp` with Role Profiles (`≤ 40` Tools), `resource://fforest/*` Introspection, `macro_start_shift`, Full Refusal Passthrough, and `idempotency_key` |
| **ERGO-11** | P1 | Budget its context | `P3A.md`, `P4.md` | **`+770`** | Add Unified Async Job & Progress-Heartbeat Contract (`--wait`, `--async`, `fforest job list|status|result|cancel`) for Long Solves |
| **ERGO-12** | P1 | Never be misled about what is known | `P2.md`, `PI_appendixI_lead.md` | **`+113`** | Eliminate Exit-0 vs Exit-4 Ambiguity on `Indeterminate`, Empty Lists, and Degraded Partial Results (`§11.3`, `§11.4`, `Appendix I`) |
| **ERGO-13** | P1 | Budget its context | `P2.md`, `P3B.md`, `P4.md` | **`+639`** | Add `--from-stdin` NDJSON Batch Mode for High-Volume Operational Verbs (`forecast register`, `field import`, `woodflow buck`, `effect prepare|reconcile`) |
| **ERGO-14** | P1 | Discover what to do next | `P3B.md` | **`+281`** | Enrich `DecisionCard` with `blocking_obligations`, `required_release_path`, and Bounded `one_screen_summary` (`≤ 4 KB`) + Fix `§26.1`/`§26.14` Stale Values |
| **ERGO-15** | P1 | Recover from every refusal | `P4.md` | **`+241`** | Upgrade `fforest doctor --json` to Full `DIAGNOSE` Mega-Command Shape (`components`, `fa_bridge`, `mcp`, `mirrors`, `fallbacks_active`, `recommended_action`) |
| **ERGO-16** | P1 | Discover what to do next | `P2.md`, `P4.md` | **`+459`** | Standardize Typed Artifact ID Prefixes Across the Entire System and Add Polymorphic `fforest explain <typed-id>` |
| **ERGO-17** | P1 | Recover from every refusal | `P4.md` | **`+583`** | Harden `GATE-AGENT-01` & `GATE-ENV-01` with Intent-Inference Corpus, Closed-Loop Refusal Recovery, Output-Byte Budgets, Non-TTY Purity, and Schema Determinism |
| **ERGO-18** | P2 | Discover what to do next | `P01_lead.md` | **`+529`** | Rewrite Worked Journeys A & B (`§3.2–3.3`) as Exact, Registry-Valid, Refusal-Recovering Agent Workflows (Fixing Incomplete Commands & D-12 Pricing Caveat) |
| **TOTAL** | **18 changes** | **All 4 questions** | **8 parts** | **`+5,958`** | **47 non-overlapping hunks (`37,007` → `42,965` B)** |

### Net Bytes by Owning Part (`R2_RULES §4`)

| Part File | Replaced (B) | New (B) | Net Delta (B) | Changes |
|---|---:|---:|---:|---|
| `P01_lead.md` | 1,955 | 2,484 | **`+529`** | ERGO-18 |
| `P2.md` | 4,939 | 5,145 | **`+206`** | ERGO-02, ERGO-03, ERGO-05, ERGO-06, ERGO-12, ERGO-13, ERGO-16 |
| `P3A.md` | 1,284 | 1,419 | **`+135`** | ERGO-06, ERGO-08, ERGO-11 |
| `P3B.md` | 2,965 | 3,587 | **`+622`** | ERGO-04, ERGO-08, ERGO-13, ERGO-14 |
| `P3C.md` | 2,381 | 2,583 | **`+202`** | ERGO-06, ERGO-08 |
| `P4.md` | 16,772 | 22,982 | **`+6,210`** | ERGO-01, ERGO-02, ERGO-03, ERGO-04, ERGO-05, ERGO-06, ERGO-07, ERGO-08, ERGO-09, ERGO-10, ERGO-11, ERGO-13, ERGO-15, ERGO-16, ERGO-17 |
| `P5B.md` | 5,861 | 4,411 | **`-1,450`** | ERGO-02, ERGO-06 |
| `PI_appendixI_lead.md` | 850 | 354 | **`-496`** | ERGO-12 |
| **TOTAL** | **37,007** | **42,965** | **`+5,958`** | `ERGO-01`–`ERGO-18` |

> **Size-budget note (`R2_RULES §4`):** Because `DEDUP_AUDIT_R1.md` already frees `61,403` B (bringing the assembled plan well below the `1.15 MB` cap), landing ALL 18 agent-ergonomics upgrades adds only `+5,958` B net while shrinking `P5B.md` (`-1,450` B), `PI_appendixI_lead.md` (`-496` B).

---

## 3. Detailed Revisions & Verified Git Diffs (`ERGO-01`–`ERGO-18`)

### ERGO-01 [P0] — Upgrade `fforest triage` & `fforest next` into a Two-Phase Timberland-Operations Mega-Command (`FMT-TRIAGE-1`) + `--robot-*` Shortcuts

- **Owner question:** Discover what to do next | **Skill lens:** `Σ Mega-Command`, `🪜 Two-Phase-Latency`, `🪄 Recommended-Action`, `① First-Try-Inevitability` (Polish Bar #5; `agent_ergonomics`, `agent_intuitiveness`)
- **Net bytes:** `761` B → `1,413` B (**`+652` B**)

**Rationale.** Today `§29.5` (`L6706–6708`) defines `triage` purely around gym/infrastructure state (*build, milestone, world, sealer, open campaigns, Unknown sends, due forecasts, three next_actions*). Compare that with Journey A (`§3.2:455–457`), where an autonomous operating agent starts its shift expecting load tickets to reconcile, contractor delays, imminent sale bid deadlines, pest reports, `ReliefPending` obligations (`§23`), `PlanLineStaleNotice`s (`§28.7`), expiring quotes/leases/mandates (`306/324/327`), newly minted human tokens or rejections (`§28`), quarantined imports (`§24`), and `Unknown` FA slots (`§25`). Without those slices inside one `< 1s` `triage` mega-call (`FMT-TRIAGE-1`), a cold-context operating agent must fire 8–10 read calls every shift just to orient itself, burning context and round-trips (`MEGA-COMMAND-DESIGN.md` Shape 1). Adding `--focus ops|authority|gym|forecasts|all`, `--actionable` (skipping `requires: "human"` blockers), `data_hash`, two-phase `< 1s` fast slices vs `status: timeout|skipped`, annotated copy-paste `next_actions[]` (`action`, `command`, `why`, `requires`, `destructive`, `requires_input`), and global `--robot-triage` / `--robot-next` / `--robot-plan` shortcuts collapses shift orientation from ~10 calls to 1.

**Hunk 1/2 — `P4.md` §29.5 (`plan_r2.md` L6706–6708; `298` → `907` B, `+609` B):**

```diff
--- a/plan_r2.md (P4.md §29.5)
+++ b/plan_r2.md (P4.md §29.5)
@@ -6705,5 +6705,3 @@
 
-- **Bare `fforest`** (exit 0) prints triage: build, milestone, world, sealer and separation status, open campaigns,
-  `Unknown` sends, due forecasts and the three best `next_actions`. `fforest triage --json` returns it as an
-  envelope; `fforest next` gives one recommended action with its reason.
+- **Bare `fforest` / `fforest triage [--json] [--focus ops|authority|gym|forecasts|all] [--actionable]`** (exit 0; global aliases `--robot-triage`, `--robot-next`, `--robot-plan`; `FMT-TRIAGE-1`) runs two-phase `< 1 s` orientation: `world`, `milestone`, `data_hash`, `health_summary` (sealer/separation/FA/mirrors), `ops_queue` (`ReliefPending` obligations, `PlanLineStaleNotice`s, expiring quotes/leases/mandates, quarantined imports, open reconciliations, `Unknown` effects/FA slots, imminent bids), `authority_queue` (newly minted tokens, human rejections, pending requests + queue age), `gym_queue` (open campaigns), `forecast_queue` (due registrations/resolutions), and top copy-paste `next_actions[]` (`{action, command, why, requires, destructive, requires_input}`). Slow slices report `status: computed|timeout|skipped`. `fforest next [--actionable] [--count N]` returns the top executable move(s).
 - **`fforest capabilities --json`** reports this session's world, mandate, budget (pending effects included),
```

**Hunk 2/2 — `P4.md` §29.11 (`plan_r2.md` L6814–6817; `463` → `506` B, `+43` B):**

```diff
--- a/plan_r2.md (P4.md §29.11)
+++ b/plan_r2.md (P4.md §29.11)
@@ -6813,6 +6813,3 @@
 
-- **M0**: bare `fforest`, `triage`, `next`, `capabilities`, `robot-docs …`, `doctor`, `world list|show`, the M0 gym
-  verbs (§27.19) and `forecast register` (§10). **M1**: `brief`, `claim why`, `whatif`, the M1 gym verbs and the
-  M1 effect and score verbs (§28.15). **M2**: mandate, charter, ratification and authd verbs; the MCP sidecar is
-  installed. **M3**: the GATE-AGENT-01 MCP arm and FS-2 templates. **M4**: FS-3 delegated-chain templates in `Sim`.
+- **M0**: bare `fforest`, `triage` (`--robot-triage`), `next` (`--robot-next`), `capabilities`, `robot-docs …`, `doctor`, `explain <id>`, `world list|show`, M0 gym verbs (§27.19), `forecast register` (§10). **M1**: `brief`, `whatif`, `job list|status|result|cancel`, M1 gym, effect and score verbs (§28.15). **M2**: mandate, charter, ratification, `authority pending`, authd verbs; MCP sidecar installed. **M3**: GATE-AGENT-01 MCP arm, FS-2 templates. **M4**: FS-3 delegated-chain templates in `Sim`.
 
```

### ERGO-02 [P0] — Unify `FMT-ENV-1` (Fixing 5-Way `§11.4`/`§29.6` Drift), Add Anti-Misleading Epistemic/Fallback Fields, and Mandate Strict `stdout`/`stderr` Split

- **Owner question:** Never be misled about what is known | **Skill lens:** `📦 Stable-Envelope`, `🪟 Provenance-Field`, `🪧 Stdout-Data-Stderr-Diag`, `🔢 Deterministic-Output` (Axioms 4, 12; Polish Bar #2; `output_parseability`, `determinism_and_reproducibility`)
- **Net bytes:** `4,993` B → `4,444` B (**`-549` B**)

**Rationale.** The plan currently prints two contradictory `FMT-ENV-1` JSON examples — `§11.4` (`L1508–1520`) vs `§29.6` (`L6721–6741`) — that disagree on **five** fields (`event` missing in §11.4; `world.tenant` vs `world.task/campaign`; `anchor` as `{CELL-CLAIM:118}` vs `{as_of,build,ledger_head}`; `mandate`/`effect_state`/`x-fforest-untrusted` absent in §11.4), AND `§29.6`'s own example pairs `exit: 7` (refused pre-send) with `effect_state.state: "unknown"` (which only occurs on exit 9 post-send!). Worse, `stdout` vs `stderr` separation is **never specified anywhere in the plan** (grep = 0 hits for `stdout`), and four critical anti-misleading fields are missing from `FMT-ENV-1`: (1) computed, non-settable `epistemic.decision_grade: bool` + `active_claim_ceiling` + `non_decision_reasons[]` (so an agent never mistakes an `exit: 0` `Sim`/`Assertion`/`Uncalibrated` reply for Real decision-grade truth); (2) `fallbacks_active[]` (Operator `🪟`, `cass --robot-meta` pattern — surfaces oracle-lane `Transferred` Landbase, `FVS-SN-Surrogate`, pre-`GATE-WOOD-05` `FixedPrice` quote tier, absent-bound heuristic incumbent, M3 local tax ledger, descriptive Southern stumpage); (3) `world.effects_real: bool` + `anchor.freshness: "current"|"stale"` + `stale_parents[]` + `data_hash` + `contract_version`; and (4) strict `stdout`-only JSON/NDJSON (even on refusal) with all progress/deprecation/human diagnostics confined to `stderr`. Removing the drifted duplicate JSON block in `§11.4`, the restated prose block in `§29.6` (`DEDUP_AUDIT_R1 D-05/D-39`), and the restated provenance paragraph in `§33.7` makes this entire architectural upgrade **strongly net-negative in bytes**!

**Hunk 1/3 — `P2.md` §11.4 (`plan_r2.md` L1508–1525; `1,438` → `636` B, `-802` B):**

```diff
--- a/plan_r2.md (P2.md §11.4)
+++ b/plan_r2.md (P2.md §11.4)
@@ -1507,20 +1507,3 @@
 
-```json
-{"v":1,"verb":"claim show","status":"ok","exit":0,"world":{"kind":"sim","tenant":"T-…"},
- "anchor":{"CELL-CLAIM":118},"certificate":{"digest":"…","class":"Exact"},"data":{"claims":[{"$claim":"…"}]},
- "epistemic":{"weakest_class":"ModelledUncalibrated","weakest_color":"Estimated","states":["estimated"],
-              "uu":["FlipMargin"],"calibration":["Uncalibrated"],"families":["World"],"absence":[],
-              "provenance":{"synthetic":true,"mvc_tier":"Mvc0Wedge","license_ceiling":"T1",
-                            "confidentiality_join":"…","notice_digest":null,"coverage_gaps":[]}},
- "flags":{"execution_authorized":false,"regulatory_compliance_claim":false,
-          "certification_conformance_claim":false,"carbon_verification_claim":false,
-          "consultation_adequacy_claim":false,"inventory_disclosure_claim":false},
- "refusal":null,"warnings":[],"receipts":[],
- "next_actions":[{"command":"fforest claim why C-…","why":"weakest input is a Transferred card","requires":"none"}]}
-```
+**Canonical envelope layout:** `FMT-ENV-1` lives in **P4 §29.6** (one schema; no duplicate example here). This section owns `flags` (constant `false`, no setter), `epistemic` (the NL-1/2/5 fold over `data`, plus computed non-settable `decision_grade: bool`, `active_claim_ceiling` from `registries/claim_ceiling.toml`, `non_decision_reasons[]`, and §33.7's six `provenance` fields), and the invariant that every number in `data` is a typed `Claim` or `ClaimCard` (a state outside `known`/`estimated` replaces the number; E019). Imported text stays in `x-fforest-untrusted` (P4 INV-AUTH-8); human signatures appear only in `receipts`.
 
-Every number in `data` is a serialized Claim or a reference to one (E019); a state other than `known` or
-`estimated` replaces the number. Imported text appears only in `x-fforest-untrusted` fields, never in
-`next_actions`, verb arguments or paths (P4 INV-AUTH-8). A human signature is recorded in `receipts`, apart from the
-flags. On a refusal, `refusal` carries `fix_cmd` and `fix_hint` as in P4 §29.6's example.
-
```

**Hunk 2/3 — `P4.md` §29.6 (`plan_r2.md` L6719–6753; `2,777` → `3,462` B, `+685` B):**

```diff
--- a/plan_r2.md (P4.md §29.6)
+++ b/plan_r2.md (P4.md §29.6)
@@ -6718,10 +6718,13 @@
 
-§11 owns the six flags' spelling, the `epistemic` summary and the exit table; this section owns the layout.
+§11 owns `flags`, `epistemic` semantics and exit codes; this section owns `FMT-ENV-1` layout and stream discipline.
 
 ```json
-{"v":1,"event":"<schema-id>","verb":"effect execute","status":"refused","exit":7,
- "world":{"kind":"sim","task":"FS1-micro","campaign":null},
- "mandate":{"id":"M-…","remaining_budget":{"claim":"…"},"pending_exposure":{"claim":"…"},"expires":"…"},
- "anchor":{"as_of":"…","build":"…","ledger_head":"…"},"data":{},"certificate":null,
- "epistemic":{"weakest_class":"ModelledUncalibrated","weakest_color":"Estimated","states":["estimated"],
+{"v":1,"contract_version":"1","event":"<schema-id>","verb":"effect execute","status":"refused","exit":7,
+ "world":{"kind":"sim","id":"W-FS1-micro","tenant":"T-…","effects_real":false,"campaign":null},
+ "mandate":{"id":"M-…","remaining_budget":{"v":"…","unit":"USD","class":"Derived","state":"known","id":"C-…"},
+            "pending_exposure":{"v":"…","unit":"USD","class":"Derived","state":"known","id":"C-…"},"expires":"…"},
+ "anchor":{"as_of":"…","build":"…","cells":{"CELL-CLAIM":118},"data_hash":"b3:…","freshness":"current","stale_parents":[]},
+ "data":{},"pagination":null,"certificate":null,"fallbacks_active":[],
+ "epistemic":{"decision_grade":false,"active_claim_ceiling":"analog_only","non_decision_reasons":["synthetic","uncalibrated"],
+              "weakest_class":"ModelledUncalibrated","weakest_color":"Estimated","states":["estimated"],
               "uu":["FlipMargin"],"calibration":["Uncalibrated"],"families":["World"],"absence":[],
@@ -6732,9 +6735,10 @@
           "consultation_adequacy_claim":false,"inventory_disclosure_claim":false},
- "effect_state":{"occurrence":"OCC-…","state":"unknown","attested_by":"fforest-effects"},
- "refusal":{"code":"FFOREST-REF-305","what":"…","where":{"effect":"EFF-…"},
-            "why":"registries/action_classes.toml#timber_sale",
-            "fix_cmd":"fforest effect request-authority EFF-… --card",
-            "fix_hint":"the sale's tail exceeds the mandate ceiling; a human token or a ratified line releases it",
+ "effect_state":{"occurrence":"OCC-…","state":"prepared","attested_by":"fforest-effects"},
+ "refusal":{"code":"FFOREST-REF-305","retryable":false,"retry_after_s":null,"what":"…","where":{"effect":"EFF-…"},
+            "why":"registries/action_classes.toml#timber_sale","stale_refs":[],
+            "fix_cmd":"fforest effect request-authority EFF-… --card","requires_input":[],
+            "fix_hint":"tail exceeds mandate ceiling; request human token or ratified line",
             "alternatives":["fforest plan request-ratification PLAN-…"],"docs":"robot-docs#mandates"},
- "warnings":[],"next_actions":[{"command":"…","why":"…","requires":"human|mandate|none"}],
+ "warnings":[],"next_actions":[{"action":"request_authority","command":"fforest effect request-authority EFF-… --card",
+                                 "why":"…","requires":"human","destructive":false,"requires_input":[]}],
  "receipts":[],"x-fforest-untrusted":{}}
@@ -6742,13 +6746,4 @@
 
-`epistemic` is §11's summary of the weakest inputs. Its `provenance` object carries §33.7's six data-lane fields:
-`synthetic`, `mvc_tier` (`Mvc0Wedge|Mvc1DualRegion|Mvc2PrivateMetrology`), `license_ceiling` (`T1|T2|T3`),
-`confidentiality_join`, `notice_digest` (required when the ceiling is T2) and `coverage_gaps` (mask digests).
-Appraisal wording is barred by §11's G-NOCLAIM-1, not by a flag (OPEN-ENV-1).
+- **Stream split (`INV-SURF-9`, Axiom 4):** in `--json`/`--ndjson` or non-TTY mode, `stdout` emits ONLY valid `FMT-ENV-1` JSON/NDJSON (including on refusal and exit-2 usage errors); progress heartbeats, alias notices and human diagnostics go strictly to `stderr`. Never mix prose or ANSI escapes into `stdout`.
+- **Anti-misleading fields:** `world.effects_real` is `true` iff `kind == "real"` with proven separation; `epistemic.decision_grade` is `false` whenever any input is synthetic, `Uncalibrated`/`HindcastOnly`, `Assertion`/`Assumed`, non-`known`/`estimated`, or lacks UU; `fallbacks_active[]` lists every degraded mode in force (e.g., oracle-lane Landbase, `FVS-SN-Surrogate`, pre-`GATE-WOOD-05` `FixedPrice`, absent-bound incumbent, M3 local tax ledger) with `{component, active, preferred, unlocked_by}`; `anchor.freshness` flags superseded parents immediately on read. Field semantics: `flags`/exits in §11.4–11.5, `provenance` in §33.7, `effect_state` in §28.8 (never `unknown` on a pre-send refusal), `x-fforest-untrusted` in §28.12 (`INV-AUTH-8`).
 
-The flags are constants with no setter (mining `lib.rs:320–323`); `effect_state` is authenticated by
-`fforest-effects`; human signatures appear only in `receipts` (ADR-SURF-03). Every number in `data` is a Claim
-(E019; INV-P2), and an Indeterminate claim value exits 0 or 4, never 9. Exit codes come only from spine §S10 and 1
-is never emitted; exit 9 is used only for an unacknowledged delivery or another indeterminate external outcome, once
-its adapter test passes (ADJ X5-7). Untrusted text appears only under `x-fforest-untrusted`, length-capped and
-control-stripped (INV-AUTH-8).
-
```

**Hunk 3/3 — `P5B.md` §33.7 (`plan_r2.md` L7880–7886; `778` → `346` B, `-432` B):**

```diff
--- a/plan_r2.md (P5B.md §33.7)
+++ b/plan_r2.md (P5B.md §33.7)
@@ -7879,9 +7879,3 @@
 
-All data-lane commands are registered in `registries/verbs.toml` and emit the canonical `FMT-ENV-1` JSON/NDJSON
-envelope (`P4 §29.6`, `P2 §11`; refusals and exits follow `PLAN_SPINE §S10`). Every data-lane envelope carries six
-mandatory fields in `epistemic.provenance` alongside the global six hard-wired `false` no-claim flags (`INV-P6`):
-`synthetic` (bool), `mvc_tier`, `license_ceiling` (`T1|T2|T3`), `confidentiality_join`, `notice_digest` (required
-whenever `license_ceiling == T2`), and `coverage_gaps` (list of `NotObservable`/`Redacted` mask digests). Actionable
-`next_actions` guide agents through recovery (e.g., after `FFOREST-REF-253`, emitting `fforest data notice --corpus
-<id>`; after `FFOREST-REF-251`, emitting `fforest data catalog --proxy-for <source>`).
+All data-lane verbs emit `FMT-ENV-1` (P4 §29.6, P2 §11.4). This section owns the six `epistemic.provenance` fields (`synthetic`, `mvc_tier`, `license_ceiling`, `confidentiality_join`, `notice_digest` required at `T2`, `coverage_gaps` mask digests); `fallbacks_active` records oracle-lane `Transferred` Landbases and `MVC-0/1` paywall ceilings.
 
```

### ERGO-03 [P0] — Universal Context-Budgeting (`--view card|full`, `--budget-bytes`, `--limit`, `--cursor`, `--fields`, `--count`) and Expanded Cross-Domain Briefs

- **Owner question:** Budget its context | **Skill lens:** `AGENT-API-DESIGN-PRINCIPLES` (Working Memory), `ERROR-REWRITING-COOKBOOK Translation 11`, `MCP-SERVER-AUDIT` (Unbounded Results) (`agent_ergonomics`, `output_parseability`, `composability`)
- **Net bytes:** `1,322` B → `1,725` B (**`+403` B**)

**Rationale.** Currently ONLY `fforest brief` (`§29.8`) supports `--budget-bytes`, and ONLY `fforest claim show` (`§7.6`) supports `--card`. Yet `INV-ENV-2` requires every number in `data` to be a typed `Claim` (~400–800 B full JSON with provenance DAG, support, `ForestTime` triple, UU term, labels). On a 100k-acre FS-1 or 2M-acre FS-3 company, `inventory show --ownership`, `landbase inspect --layer coverage`, `req list`, `field reconcile`, `forecast ledger`, `schedule explain`, or `data catalog` can dump **megabytes of JSON** in one call, blowing an agent's context window! Making `--view card|full` (default `card`: compact typed `ClaimCard` `{v, unit, class, state, uu, id}` ~90 B/number, preserving `INV-ENV-2` with zero bare numbers and one-hop expansion via `explain`/`claim show`), `--budget-bytes N` (default `32768` B in `--json`/MCP), `--limit N` (default `50`), `--cursor <opaque>`, `--fields <csv>`, and `--count` global flags across ALL read verbs — paired with structured `pagination` metadata + `omitted_slices` + next-page `next_actions` — protects context budgets everywhere. Extending `fforest brief` from `stand|tract|basket|portfolio` to include `company|plan|sale` closes the FS-3 and sale-workflow gaps and ensures clipped sections report exact byte costs and drilldown commands.

**Hunk 1/2 — `P4.md` §29.8 (`plan_r2.md` L6770–6777; `775` → `1,208` B, `+433` B):**

```diff
--- a/plan_r2.md (P4.md §29.8)
+++ b/plan_r2.md (P4.md §29.8)
@@ -6769,10 +6769,4 @@
 
-- **`fforest brief stand|tract|basket|portfolio <id> --budget-bytes N [--as-of T]`** [M1] returns a cited packet
-  in a fixed priority order: inventory Claims with knowledge state and validity box; constraints and obligations;
-  market reach and outlet concentration; prior decisions and open refusals; `next_actions`. The budget is in
-  canonical-JSON bytes; tokens need a registered tokenizer id (OPEN-SURF-2).
-- **`fforest brief … --since <brief-digest>`** [M1] returns the delta from an earlier brief of the same subject:
-  changed Claims, new and cleared refusals, and moved constraints and obligations, in the same priority order and
-  byte budget. It is deterministic in the same inputs plus the base digest; an unknown base returns the full brief
-  with a warning.
+- **Global read-budgeting flags (`INV-SURF-10`, all read verbs & MCP tools):** `--view card|full` (default `card`: compact typed `ClaimCard {v, unit, class, state, uu, id}` preserving `INV-ENV-2` at ~90 B/number; `full` expands `FMT-CLAIM-1`), `--budget-bytes N` (default `32768` in `--json`/MCP; canonical-JSON bytes, OPEN-SURF-2), `--limit N` (default `50`, max in `capabilities.limits`), `--cursor <tok>` (deterministic over sorted keys), `--fields <csv>`, and `--count`. Any clipped output sets `pagination: {total, returned, truncated, next_cursor, budget_bytes, bytes_used, omitted_slices[]}` and emits copy-paste `next_actions` to page or narrow; never silently drops rows.
+- **`fforest brief stand|tract|basket|portfolio|company|plan|sale <id> [--budget-bytes N] [--as-of T] [--since <digest>]`** [M1; `company` M4] returns a deterministic priority-ordered packet (Claims with state/validity box → obligations & `PlanLineStaleNotice`s → market reach & outlets → prior decisions, active leases & open refusals → `next_actions`) with `omitted_sections[{name, bytes, drilldown_cmd}]` whenever budgeted. `--since` returns only deltas from the base digest (unknown base → full brief + warning).
 - **`fforest claim why <claim>`** [M1] walks the provenance DAG to sources and evidence classes.
```

**Hunk 2/2 — `P2.md` §7.6 (`plan_r2.md` L754–758; `547` → `517` B, `-30` B):**

```diff
--- a/plan_r2.md (P2.md §7.6)
+++ b/plan_r2.md (P2.md §7.6)
@@ -753,7 +753,3 @@
 
-- **Verbs.** `fforest claim show <id> [--as-of T] [--card]` (the claim or its state; `--card` gives range · class ·
-  flip margin); `fforest claim why <id>` (weakest input, the rule that set class and colour, the UU term, and the
-  cheapest move that would change the claim, as `next_actions`); `fforest claim trace <id>`; `fforest claim absence
-  <subject> --agent <id>` (extent, q, decay date); `fforest refclass list|show`. `fforest claim adopt` is for
-  role-holding humans through `fforest-authd` (§28): an agent may propose, never adopt.
+- **Verbs.** `fforest claim show <id> [--as-of T] [--view card|full]` (default `card` per §29.8, giving range · class · state · flip margin; `--card` aliased); `fforest claim why <id>` (weakest input, class/colour rule, UU term, cheapest move as `next_actions`); `fforest claim trace <id>`; `fforest claim absence <subject> --agent <id>` (sole canonical absence verb; extent, `q`, decay date); `fforest refclass list|show`. `fforest claim adopt` is `fforest-authd`-only (§28): an agent may propose, never adopt.
 - **GATE-CLAIM-01 (M0).** NL-1…NL-14 hold on ≥ 10⁵ random provenance DAGs, and passing colour, state or calibration
```

### ERGO-04 [P0] — Close Missing Discovery & Lifecycle Verb Gaps on Core Operating Objects (`effect`, `plan`, `mandate`, `decision`, `charter`, `authority`)

- **Owner question:** Discover what to do next | **Skill lens:** `① First-Try-Inevitability`, `🛡 Safe-Alternative-Always`, `🔬 Single-Step-Atomicity`, `ERROR-REWRITING-COOKBOOK Translation 2` (`agent_intuitiveness`, `safety_with_recovery`)
- **Net bytes:** `2,508` B → `3,100` B (**`+592` B**)

**Rationale.** A cold-context operating agent currently has **ZERO `list` verbs** for `effect`, `plan`, `mandate`, `decision card`, or `charter` (verified across all 704 `fforest` references in `plan_r2.md`!). Worse, four operational dead-ends block end-to-end company operation: (1) **No `plan show <plan>` or `plan status <plan>`** — an agent cannot inspect remaining volume/budget per `PlanLine`, active `Reservation` leases, or `PlanLineStaleNotice`s before preparing a sale; (2) **Contradiction on `effect prepare`** (`§28.15:6542` calls it *"always a dry-run plan"* with no flags declared, while `§28.7:6368` transitions `effect prepare → reservation` holding a 24h lease!) AND **no `effect revoke <digest>`** (even though `EffectState::Revoked` exists in `§28.6:6346`, an agent cannot release an unneeded `Prepared`/`Reserved` lease without waiting 24h!); (3) **No read-only `authority pending` verb** — once an agent files `effect request-authority` or `plan request-ratification`, a fresh-context agent next shift has no verb to list pending human requests, newly minted tokens, human rejections, or queue age (which also feeds `PM-12`'s `> 2 wk` / `> 10/mo` trigger!). Adding these exact read/lifecycle verbs and separating `effect prepare --dry-run` (pure 4-step §28.6 release pre-flight, zero lease) from `effect prepare [--reserve]` + `effect revoke <digest>` closes every dead-end cleanly.

**Hunk 1/3 — `P4.md` §28.7 (`plan_r2.md` L6367–6375; `939` → `975` B, `+36` B):**

```diff
--- a/plan_r2.md (P4.md §28.7)
+++ b/plan_r2.md (P4.md §28.7)
@@ -6366,11 +6366,3 @@
 release. Ratification signs (plan digest, version, period, lines, tolerances, contingencies, recipients) with
-`HumanRoot`s; a `PlanCertificate` (§16) is evidence, never ratification. A line executes as `effect prepare` →
-reservation (a witnessed compare-and-swap in `fforest-effects`, one winner per unit of capacity) → conformance
-certificate → release → outbox. Reservations persist before release state is visible, so no replayed restart can
-commit reservations that together exceed a line. Each reservation carries a lease (`lease_expires_at`; default
-min(class quote life, 24 h), OPEN-AUTH-5). While the effect is `Reserved`, an expired lease is reclaimed by the same
-witnessed compare-and-swap: capacity and ancestor budget return, the effect falls back to `Prepared` with its
-occurrence id, and a release that races the reclaim loses (FFOREST-REF-327). From `Released` onward a lease never
-expires. A crashed preparer therefore cannot wedge a line or a parent budget, and no released, sent or `Unknown`
-effect loses its reservation.
+`HumanRoot`s; a `PlanCertificate` (§16) is evidence, never ratification. A line executes as `effect prepare --dry-run` (pure pre-flight simulating the §28.6 release rule, headroom and §23 guards; acquires no lease) → `effect prepare --reserve` (persists `Prepared` and runs the witnessed compare-and-swap reservation in `fforest-effects`, one winner per unit of capacity) → conformance certificate → `effect execute --confirm` → outbox. Reservations persist before release state is visible, so no restart exceeds a line. Each reservation carries a lease (`lease_expires_at`; default min(class quote life, 24 h), OPEN-AUTH-5). While `Prepared` or `Reserved`, the preparer may release capacity immediately via `fforest effect revoke <digest>` (or an expired lease is reclaimed by the same CAS, returning capacity/budget and falling back to `Prepared`; a racing release loses with FFOREST-REF-327). From `Released` onward a lease never expires and cannot be revoked.
 
```

**Hunk 2/3 — `P4.md` §28.15 (`plan_r2.md` L6541–6551; `1,143` → `1,392` B, `+249` B):**

```diff
--- a/plan_r2.md (P4.md §28.15)
+++ b/plan_r2.md (P4.md §28.15)
@@ -6540,13 +6540,5 @@
 
-- [M0] `fforest world list|show`; `fforest doctor` (reports `sealer`, `separation`, `real: closed`, `rider`).
-- [M1] `fforest world open --sim <task>`; `fforest effect prepare` (always a dry-run plan: legs, cites, tail,
-  conformance, release path); `fforest effect show <digest> [--pack]` (`--pack` adds the signature pack a named
-  human needs); `fforest effect status <digest>`; `fforest score card|compare --baseline <id>`.
-- [M2] `fforest effect execute --confirm <effect_digest>` (Sim harness); `fforest effect request-authority
-  <digest> --card` (sends the DecisionCard to `fforest-authd` for a token or ratification); `fforest effect
-  reconcile --occurrence <id> --evidence <ref>`; `fforest mandate show|derive <id>`; `fforest mandate request
-  [--clearance <scope> | --renew <id> | --class <class> --dry-run]` (the dry run prints the GATE-PROMOTE pilot
-  arithmetic); `fforest charter show|issue`; `fforest plan request-ratification <plan>`; `fforest score variance`.
-  [M2; `fforest-authd` only; never MCP or the agent's uid] `authority mint|ratify|revoke|kill`. Field verbs are
-  §24's; plan drafting and `plan diff` are §26's.
+- [M0] `fforest world list|show`; `fforest doctor` (§29.5).
+- [M1] `fforest world open --sim <task>`; `fforest effect list [--state prepared|reserved|unknown|awaiting-human]`; `fforest effect prepare --class <c> --intent <file|-> [--card <id>] [--plan-line <ref>] [--dry-run|--reserve]` (`--dry-run` simulates the §28.6 release path, remaining headroom, veto vs quote life and §23 guards with zero lease; `--reserve` persists and reserves); `fforest effect show <digest> [--pack]`; `fforest effect status <digest>`; `fforest effect revoke <digest>` (releases `Prepared`/`Reserved` leases); `fforest score card|compare --baseline <id>`.
+- [M2] `fforest effect execute --confirm <effect_digest>` (sole execution door for all `PreparedEffect`s, incl. workorders, carbon enrolment and FA slots); `fforest effect request-authority <digest> --card`; `fforest effect reconcile --occurrence <id> --evidence <ref>`; `fforest authority pending [--role <r>]` (read-only: pending human requests, minted tokens, rejections and `PM-12` queue age); `fforest mandate list|show|derive <id>`; `fforest mandate request [--clearance <scope>|--renew <id>|--class <c> --dry-run]`; `fforest charter list|show|issue`; `fforest plan request-ratification <plan>`; `fforest score variance`. [M2; `fforest-authd` only; never MCP or agent uid] `authority mint|ratify|revoke|kill`. Field verbs: §24; plan verbs: §26.
 
```

**Hunk 3/3 — `P3B.md` §26.11 (`plan_r2.md` L5351–5357; `426` → `733` B, `+307` B):**

```diff
--- a/plan_r2.md (P3B.md §26.11)
+++ b/plan_r2.md (P3B.md §26.11)
@@ -5352,6 +5352,7 @@
 |---|---|---|
-| `fforest decision card build` | `--tier quote\|strategic --pricing fixed` | M1 |
-| `fforest decision inspect` | `--stability --regret` | M1 |
-| `fforest decision voi` | `--card --test <obs-key> --mc-se` | M2 |
-| `fforest plan draft` / `check` / `diff` | `--from-policy <digest>` / `--plan <digest>` / `--from --to` | M2 |
+| `fforest decision card list\|build` | `--tier quote\|strategic --pricing fixed\|quote-book` (`quote-book` post-GATE-WOOD-05) | M1 |
+| `fforest decision inspect` | `<card-id> --stability --regret --one-screen` | M1 |
+| `fforest decision voi` | `--card <id> --measurement <obs-key> [--stands <ids>] --mc-se` (front end to §14.7 engine) | M2 |
+| `fforest plan list\|show\|status` | `[<plan-digest>]` (`status`: remaining line qty/budget, active leases, stale notices) | M2 |
+| `fforest plan draft\|check\|diff\|packet` | `--from-policy <POL-…>` / `--plan <PLAN-…>` / `--from --to` / `--plan <PLAN-…> --max-bytes 4096` | M2 |
 | `fforest company kpi` | `--entity --period --lint` | M4 |
```

### ERGO-05 [P0] — Add Deterministic Intent Inference (Levenshtein-1 Typos, Alias Redirects, Missing-ID Discovery) and Non-TTY / Env-Var Discipline

- **Owner question:** Recover from every refusal | **Skill lens:** `⟁ Intent-Infer-Then-Act`, `🩹 Error-Teaches`, `🌐 Honors-Env-Conventions`, `🔢 Deterministic-Output` (Axioms 7, 12, 13; Polish Bar #8, #10, #11; `REC-PATTERNS Pattern-1/3`)
- **Net bytes:** `1,482` B → `2,248` B (**`+766` B**)

**Rationale.** Grep across the entire 10,784-line plan finds **ZERO** occurrences of `levenshtein`, `did you mean`, `NO_COLOR`, `SOURCE_DATE_EPOCH`, or `TERM=dumb`, and **no typed refusal code for CLI usage/typo errors** (Appendix I has exit-2 codes only for `147 CarryUnstated`, `322` off-allowlist, and `611` bad gym request!). When an operating agent typos `--jsno`, guesses `fforest ls` or `fforest plan inspect`, omits a required `<digest>`, or exports `FFOREST_WORLDS=...`, raw `clap` stderr breaks JSON parsers (`useless_error`) and teaches nothing. Allocating free code `FFOREST-REF-110 UsageError` (exit 2, P2's free `110–112` block) with registry-derived Levenshtein-1 `did_you_mean` (`fix_cmd` NEVER auto-executes mutating verbs!), stderr deprecation/alias notices (`Translation 8`), `id_discovery` commands for missing required IDs (`Translation 2`), `FFOREST_*` env-var typo warnings (`Translation 15`), and strict `NO_COLOR` / `CI` / `TERM=dumb` / `--color=auto|never|always` / `SOURCE_DATE_EPOCH` discipline brings `intent_inference` and `composability` directly to the Polish Bar.

**Hunk 1/2 — `P4.md` §29.7 (`plan_r2.md` L6757–6766; `1,023` → `1,806` B, `+783` B):**

```diff
--- a/plan_r2.md (P4.md §29.7)
+++ b/plan_r2.md (P4.md §29.7)
@@ -6756,12 +6756,5 @@
 
-Every refusal carries `what`, `where`, `why` (a registry anchor), `fix_cmd`, `fix_hint`, `alternatives` and
-`docs`, and together they name the cheapest path. `fix_cmd` is a command template from `registries/verbs.toml`,
-using only that verb's declared flags and typed placeholders such as `<digest>`, or null; `fix_hint` is prose and
-is never executed. A `fix_cmd` whose verb is above the active milestone is emitted as null, and its hint names the
-milestone. `effect prepare` always returns the plan; R2 `execute` needs `--confirm <effect_digest>`; if a
-cited claim was superseded, the result is `PlanInvalidated{changed}` with exit 6 and a fresh plan, never a silent
-re-plan (FA `:757`). An exact retry under the same `OccurrenceId` returns the recorded receipt; a conflicting retry
-exits 6 (FFOREST-REF-314). Correction may suggest an `execute` or `admin` verb but never runs one (FA `:996`). False
-refusals are measured by GATE-AGENT-01, and a refusal whose `fix_cmd` does not parse or does not work is a registry
-bug.
+- **Refusals that teach:** every refusal carries `what`, `where`, `why` (registry anchor), `retryable`, `retry_after_s`, `stale_refs[]`, `fix_cmd`, `requires_input[]`, `fix_hint`, `alternatives[]` and `docs` (§11.4). `fix_cmd` instantiates a `registries/verbs.toml` template using ONLY typed, validated IDs already known to the runtime (never untrusted text, `INV-AUTH-8`); unresolved caller inputs go in `requires_input[]`. A `fix_cmd` MUST be runnable by the caller's principal and active milestone; otherwise `fix_cmd` emits the caller's request/inspect verb (or `null` with `required_role` / milestone in `fix_hint`). A refusal whose `fix_cmd` fails to parse or bounces on permissions is a registry bug (`GATE-ENV-01`).
+- **Intent inference & usage recovery (`FFOREST-REF-110`, exit 2):** unknown flags/verbs run registry-derived Levenshtein-1 matching (`--jsno` → `did you mean --json?`) and emit `FMT-ENV-1` with exact corrected `fix_cmd` (never auto-executing `prepare`/`execute`/`admin`). Registered `aliases` succeed with a `stderr` notice naming the canonical verb. Missing required IDs emit `fix_cmd` from the verb's `id_discovery` row (e.g., `fforest plan list --json`). Unknown `FFOREST_*` env vars warn on `stderr` with Levenshtein-1 suggestions.
+- **Dry runs, idempotency & env discipline:** `effect prepare --dry-run` is pure pre-flight; R2 `execute` needs `--confirm <effect_digest>`; superseded inputs return exit 6 (`PlanInvalidated{changed}` in `stale_refs[]`), never silent re-plan. Exact retries under one `OccurrenceId` return the recorded receipt; payload drift exits 6 (`314`). Every verb honors `NO_COLOR` (set, even empty), `CI`, `TERM=dumb`, `--color=auto|never|always`, `LC_ALL=C`, non-TTY silence (no prompts/ANSI/pagers) and `SOURCE_DATE_EPOCH` for byte-identical output.
 
```

**Hunk 2/2 — `P2.md` §11.3 (`plan_r2.md` L1462–1465; `459` → `442` B, `-17` B):**

```diff
--- a/plan_r2.md (P2.md §11.3)
+++ b/plan_r2.md (P2.md §11.3)
@@ -1461,6 +1461,3 @@
   Appendix I and CLI tables; GATE-REG-01 compares them in both directions (E072).
-- **ADR-GUARD-02. Part II's sub-blocks are 101–109, 113–122, 210–234 and 490–499.** In 490–499, 490 is
-  UnbudgetedUnknowns and 491 NoClaimWording; 492–499 are Part II's reserve. Other parts hold 123–129 (P3C), 130–156
-  (P3A), 160–199 (P3B) and 251–264 (P5B). The free codes are 110–112, 157–159, 200–209 and 235–250 (spine §S10
-  blocks are shared; INTEGRATION_NOTES item 20). 227 is retired into P5B's 258 and is never reused.
+- **ADR-GUARD-02. Part II's sub-blocks are 101–110, 113–122, 210–234 and 490–499.** `110` is `UsageError` (exit 2: typed CLI parse, typo and missing-ID refusals, §29.7); `490` is `UnbudgetedUnknowns`, `491` `NoClaimWording`, `492–499` reserve. Other parts hold 123–129 (P3C), 130–156 (P3A), 160–199 (P3B), 251–270 (P5B). Free codes: 111–112, 157–159, 200–209, 235–250. 227 is retired into P5B 258 and never reused.
 - **ADR-GUARD-03. Knowledge states are results; refusals are contract failures.** A claim that is `unknown`,
```

### ERGO-06 [P0] — Eliminate Role-Bouncing, Prose-Only, and Broken `fix_cmd`s Across Refusals (`§11.4`, `§28.14`, `§24.5`, `§33.6`, `§13.7`, `§16.7`) & Add Structured `retryable`/`stale_refs`

- **Owner question:** Recover from every refusal | **Skill lens:** `🩹 Error-Teaches`, `ERROR-REWRITING-COOKBOOK Translation 6/9/16`, `GATE-ENV-01` (`error_pedagogy`, `agent_ergonomics`)
- **Net bytes:** `8,812` B → `8,309` B (**`-503` B**)

**Rationale.** Auditing every refusal table in `plan_r2.md` exposes six concrete recovery loops where an agent obeying `fix_cmd` fails immediately: (1) `P5B §33.6` (`L7864`, `L7872`) sets `fix` to `admin`-only `fforest resolver snapshot` / `fforest data mirror` (`mcp.excluded`, `fforest-mirror` role) — an operating agent running that command immediately bounces off an authority refusal! (2) `P3C §24.5` (`L4836`) sets `FFOREST-REF-414`'s `fix_cmd` to `fforest contractor verify <principal>`, directly contradicting `L4855` (*"May not: ... verify a certification"*)! (3) `P4 §28.14` (`L6520`, `L6530`) emits bare `fforest effect prepare` (no flags!), `L6519` (`313`) sends the agent to `plan request-ratification` before drafting an amended plan, and `L6533` (`327` lease lapsed) sends it to `effect status` instead of re-preparing/re-reserving! (4) `P3A §13.7` (`L1972`) and `§16.7` (`L3084`) emit `fforest landbase amend --ops openings.toml` missing the required `<id>` argument! (5) Over 110 refusal rows in `§13–§20`, `§26`, and `§33` mix prose into a single `fix` column instead of separated `fix_cmd` + `fix_hint` (`§29.7`, `GATE-ENV-01`). (6) `Refusal` (`§11.4:1479–1483`) lacks `retryable: bool`, `retry_after_s` (essential for `309` veto window and exit-5 transient errors), `requires_input: Vec<String>`, and `stale_refs: Vec<StaleRef>` (`Translation 16` TOCTOU recovery for exit-6 refusals `135/151/192/214/314/324`). *(Also note: `P3C.md:1176–1177` `PART-REGISTERS` omitted the `| 6 |` exit column on retired `421`/`422`, causing `?` in `Appendix I:10695–10696` — noted in §6 for the P3C author.)*

**Hunk 1/6 — `P2.md` §11.4 (`plan_r2.md` L1479–1484; `553` → `888` B, `+335` B):**

```diff
--- a/plan_r2.md (P2.md §11.4)
+++ b/plan_r2.md (P2.md §11.4)
@@ -1478,6 +1478,9 @@
 ```rust
-pub struct Refusal { pub code: RefusalCode,   // FFOREST-REF-nnn; exit comes from the registry row
-    pub what: String, pub where_: Locator, pub why: RegistryRef,
-    pub fix_cmd: Option<CommandTemplate>,     // registries/verbs.toml template, or None; never prose (R1 R-06)
-    pub fix_hint: String,                     // prose for the cheapest lawful path; never executed
+pub struct StaleRef { pub kind: String, pub id: String, pub expected: Digest, pub current: Digest }
+pub struct Refusal { pub code: RefusalCode,   // FFOREST-REF-nnn; exit & retryable come from registries/refusals.toml
+    pub retryable: bool, pub retry_after_s: Option<u64>, pub what: String, pub where_: Locator,
+    pub why: RegistryRef, pub stale_refs: Vec<StaleRef>,
+    pub fix_cmd: Option<CommandTemplate>,     // caller- & milestone-eligible registries/verbs.toml template, bound IDs
+    pub requires_input: Vec<String>,          // unfilled typed placeholders in fix_cmd, if any
+    pub fix_hint: String,                     // prose cheapest lawful path (names required_role/milestone if fix_cmd=None)
     pub alternatives: Vec<CommandTemplate>, pub docs: DocAnchor }
```

**Hunk 2/6 — `P4.md` §28.14 (`plan_r2.md` L6507–6534; `2,714` → `2,806` B, `+92` B):**

```diff
--- a/plan_r2.md (P4.md §28.14)
+++ b/plan_r2.md (P4.md §28.14)
@@ -6509,26 +6509,23 @@
 | 301/302/303 | MNPI / tenant-or-fund / basket-side wall | 7 | `fforest mandate request --clearance <scope>` |
-| 304 | Missing human authority token | 7 | `fforest effect request-authority <digest> --card` |
-| 305 | Over mandate (class, tail, budget + pending, rate) | 7 | `fforest effect request-authority <digest> --card` |
+| 304/305/312 | Missing token / over mandate / structuring | 7 | `fforest effect request-authority <digest> --card` / ask for full scope |
 | 306 | Mandate expired or revoked | 7 | `fforest mandate request --renew <id>` |
-| 307 | Signature act reserved for a named or licensed human | 7 | `fforest effect show <digest> --pack` |
-| 308 | World mismatch (non-Real effect at a Real outbox) | 7 | `fforest world show` |
-| 309 | Veto (cooling-off) window open | 7 | `fforest effect status <digest>` / wait for the window |
-| 310 | Plan deviation beyond tolerance | 7 | `fforest plan diff --from <plan> --to <draft>` / then ratify |
-| 311 | Authority separation not proven | 7 | `fforest doctor --json` |
-| 312 | Structuring over the window | 7 | `fforest effect request-authority <digest> --card` / ask for the whole |
-| 313 | Reservation would exceed a line or shared resource | 7 | `fforest plan request-ratification <plan>` |
-| 314 | Occurrence conflict: same id, different payload | 6 | `fforest effect prepare` / prepare a new effect |
-| 315 | Resend blocked: a send is pending | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
-| 316 | Receipt kind carries no release authority | 7 | `fforest robot-docs autonomy` / obtain a release path |
-| 317 | Authority cannot waive an unresolved hard requirement | 7 | none / supply the 4xx evidence |
-| 318 | Separation-of-duties violation | 7 | none / route to an independent approver |
-| 319 | Use restriction (purpose, expiry, licence, retention) | 7 | none / the refusal names restriction and holder |
-| 320 | Public-lane authorship barred: lineage not clean | 7 | none / author from a clean session |
-| 321 | Attenuation violation | 7 | `fforest mandate show <id>` / narrow the caveats |
-| 322 | Verb outside the milestone allowlist or this world | 2 | `fforest capabilities --json` |
-| 323 | Untrusted text in a command position | 7 | none / pass it as data |
-| 324 | Quote expired before release | 6 | `fforest effect prepare` / re-prepare against current quotes |
-| 325 | Real world closed in this deployment | 7 | none / Sim, Replay and Shadow remain |
+| 307 | Signature act reserved for named/licensed human | 7 | `fforest effect show <digest> --pack` |
+| 308 | World mismatch (non-Real at Real outbox or implicit Real) | 7 | `fforest world show` / pass explicit `--world` |
+| 309 | Veto (cooling-off) window open (`retryable=true`, `retry_after_s`) | 7 | `fforest effect status <digest>` / wait until `veto_expires_at` |
+| 310 | Plan deviation beyond tolerance | 7 | `fforest plan diff --from <plan> --to <draft>` / then request ratification |
+| 311 | Authority separation not proven | 7 | `fforest doctor --json` / run OS-user setup |
+| 313 | Reservation exceeds line or shared resource | 7 | `fforest plan status <plan>` / inspect headroom, draft amendment, then ratify |
+| 314 | Occurrence conflict: same id, different payload (`stale_refs`) | 6 | `fforest effect show <digest>` / prepare new intent (`effect prepare --class <c> --intent <f>`) |
+| 315 | Resend blocked: a send is pending (`Unknown`) | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
+| 316 | Receipt kind carries no release authority | 7 | `fforest robot-docs autonomy` / obtain release path |
+| 317 | Authority cannot waive unresolved hard requirement | 7 | `fforest req matrix --unit <u>` / supply missing 4xx evidence |
+| 318 | Separation-of-duties violation | 7 | `fforest authority pending` / route to independent approver |
+| 319/320 | Use restriction / public-lane lineage not clean | 7 | null / refusal names restriction/holder; author from clean session |
+| 321 | Attenuation violation | 7 | `fforest mandate show <id>` / narrow caveats |
+| 322 | Verb outside milestone allowlist or world | 2 | `fforest capabilities --json` |
+| 323 | Untrusted text in a command position | 7 | null / pass under data field only |
+| 324 | Quote expired before release (`stale_refs`) | 6 | `fforest effect prepare --class <c> --intent <f> --dry-run` / re-prepare on current quotes |
+| 325 | Real world closed in this deployment | 7 | `fforest world list` / Sim, Replay and Shadow remain |
 | 326 | Class not mandatable: quote life < veto window | 7 | `fforest effect request-authority <digest> --card` |
-| 327 | Reservation lease lapsed before release | 6 | `fforest effect status <digest>` / release re-reserves |
+| 327 | Reservation lease lapsed before release (`retryable=true`) | 6 | `fforest effect prepare --class <c> --intent <f> --reserve` / re-reserve then execute |
 | 328 | `Unknown` closed without evidence | 7 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
```

**Hunk 3/6 — `P3C.md` §24.5 (`plan_r2.md` L4836; `115` → `191` B, `+76` B):**

```diff
--- a/plan_r2.md (P3C.md §24.5)
+++ b/plan_r2.md (P3C.md §24.5)
@@ -4835,3 +4835,3 @@
 |---|---|---|---|
-| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | `fforest contractor verify <principal>` / a document |
+| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | `fforest contractor show <principal>` / import cert/insurance doc (`field import`) for human verification (agents cannot verify) |
 | P2 109 (was 417) | UnregisteredConversion | 3 | `fforest units cards --from <m> --to <m>` |
```

**Hunk 4/6 — `P5B.md` §33.6 (`plan_r2.md` L7855–7876; `5,083` → `4,065` B, `-1,018` B):**

```diff
--- a/plan_r2.md (P5B.md §33.6)
+++ b/plan_r2.md (P5B.md §33.6)
@@ -7854,24 +7854,24 @@
 
-| Code | Name | Exit | Trigger | Agent `fix` hint |
+| Code | Name | Exit | Trigger | `fix_cmd` (caller-eligible) / `fix_hint` |
 |---|---|---|---|---|
-| `FFOREST-REF-251` | `BannedSourceT4` | 7 | Source matches `T4Banned` (TMS, MS State/UADA, Forest2Market, Random Lengths, Forisk, RISI, NCREIF, Regrid, CME, PTAEDA4, OSM ODbL road export, GEE prod, SK SFVI). | Replace with proxy from `fforest data catalog --proxy-for <source>`. |
-| `FFOREST-REF-252` | `StatutoryConfidentialityJoin` | 7 | Join or render that could recover FIA plot locations (perturbed `PLT_CN` to 3DEP/NAIP/parcel/pixel), TPO mill-level values, or NWOS microdata (`7 U.S.C. § 2276`). Non-recovery sub-radius joins are `P2 120`. | Aggregate to analog stand or county; drop the `PLT_CN` join. |
-| `FFOREST-REF-253` | `MissingAttributionOrTermsHash` | 7 | `T2` export lacks `FMT-NOTICE-1` attribution/change notice, or ingest record lacks `terms_sha256`. | Run `fforest data notice --corpus <id>` and snapshot source terms URL. |
-| `FFOREST-REF-254` | `AbsenceCoercedToZero` | 3 | Missing IDS survey extent, GEDI `> 51.6°N`, missing SSURGO `forprod`, or LDAF `*` coerced to numeric `0`. | Emit `NotObservable` or `Redacted` with coverage mask digest. |
-| `FFOREST-REF-255` | `SinglePixelImputationClaim` | 3 | TreeMap 30 m single pixel treated as stand-level observed inventory (`E255`). | Aggregate imputed plots over stand/stratum polygon and tag `Modelled`. |
-| `FFOREST-REF-256` | `ModelPriorAsObservation` | 3 | Source with `is_observation = false` (TreeMap, FSim, NIDRM, VDYP, NTEMS) used as `Measured` ground truth. | Re-bind target to `is_observation = true` source (FIADB, MTBS, TTPT, WA DNR). |
-| `FFOREST-REF-257` | `FiaEvalidAggregationError` | 3 | FIADB query omits `EVALID` or sums raw tree rows across multiple `EVALID`s (`E254`). | Pin one `EVALID` per evaluation and apply FIADB expansion factors. |
-| `FFOREST-REF-258` | `SnapshotUnpinned` | 6 | Resolution target lacks a pinned first-publication `snapshot_sha256` (absorbs retired `P2 227`), or `FiaPairCorpus` construction targets an unpinned `POP_EVAL` snapshot (absorbs retired `P3A 713`). | Request `fforest resolver snapshot --stream <id>` (mirror role) or pin `POP_EVAL` in `sources.toml`. |
-| `FFOREST-REF-259` | `SyntheticFixtureInRealGate` | 8 | `synthetic: true` corpus or `Transferred` oracle-lane Landbase passed to real-data reconciliation or area-certification gate. | Pass pinned `MVC-0/1/2` manifest with `synthetic: false` and certified Landbase. |
-| `FFOREST-REF-260` | `UnregisteredDialect` | 3 | Inbound CSV/PDF/GeoPackage/LAS file has no matching row in `registries/dialects.toml`. | Register column units, bases, support, CRS, and timezone in `dialects.toml`. |
-| `FFOREST-REF-261` | `QuarantineRowDrop` | 8 | Quarantine parser dropped rows (`rows_dropped > 0`). Silent unit or log-rule pooling is `P2 105`/`106`. | Fix the dialect row; re-run `fforest data quarantine`. |
-| `FFOREST-REF-262` | `CrossDomainCalibrationPool` | 3 | Calibration gate pools streams from distinct regions/domains (e.g., WA DNR auctions pooled into Southern stumpage claim, `ADJ X4 #2`). | Report per `(region_domain, estimand, lane)` with release-epoch clusters. |
-| `FFOREST-REF-264` | `T3BoundaryBreach` | 7 | Attempt to link GPL/TIPSY code in-process or redistribute raw copyrighted `T3` PDF/filing bytes in an export bundle. | Run `T3` model out-of-process or export derived `Claim` facts only. |
-| `FFOREST-REF-265` | `ParcelPiiUnstripped` | 7 | Parcel owner name or mailing-address token detected after quarantine (`E282`). | Re-run `fforest data quarantine` with the parcel dialect's strip list. |
-| `FFOREST-REF-266` | `RealEntityAttribution` | 7 | Synthetic artifact names or brands a real company or real Indigenous Nation (absorbs retired `P3C 411`, `E284`). | Use a registered `Analog-*` alias. |
-| `FFOREST-REF-267` | `MissingRegisteredArtifact` | 8 | Registered mirror file or corpus member absent from CAS/mirror root (blocks silent stand-ins, `E066`). Digest mismatch on open is `P2 218`. | Request `fforest data mirror --source <id>` (mirror role) or restore pinned CAS object. |
-| `FFOREST-REF-268` | `ResolverEndpointUnavailable` | 5 | Scheduled public resolver fetch returned HTTP 4xx/5xx or exceeded retry budget. | Record missed-release event; check `KILL-DATA-01/02` trigger window. |
-| `FFOREST-REF-269` | `RiderConditionUnmet` | 7 | Release omits or alters `asupersync/LICENSE:12–62`, or names a distribution target off `registries/distribution_targets.toml` (`P5A §30.7 G-RIDER`). | Ship `LICENSE:12–62` unmodified; add owner-signed target entry. |
-| `FFOREST-REF-270` | `VintageRevisionConflict` | 6 | Retroactive source revision (e.g., FIADB `MODIFIED_DATE`, TTPT re-upload, LDAF revision, `C056`) conflicts with the stream's bound `OutcomeVintageRule`. | Resolve against the bound `snapshot_sha256`; log revision as a separate event. |
-| `FFOREST-REF-553` | `OracleLanePreprocessorFailure` | 5 | External GIS oracle preprocessor (Month 0–2 Landbase lane) or FVS-SN subprocess exited non-zero or timed out. | Inspect stderr digest in `QuarantineReport`; verify pinned container hash. |
+| `FFOREST-REF-251` | `BannedSourceT4` | 7 | `T4Banned` paid/ODbL/GEE/SK SFVI source. | `fforest data catalog --proxy-for <source>` / use T1–T3 proxy |
+| `FFOREST-REF-252` | `StatutoryConfidentialityJoin` | 7 | FIA de-fuzz (`PLT_CN` to imagery/parcel), TPO mill inversion, NWOS microdata (`7 U.S.C. § 2276`). | null / aggregate to analog stand or county; drop `PLT_CN` join |
+| `FFOREST-REF-253` | `MissingAttributionOrTermsHash` | 7 | `T2` export lacks `FMT-NOTICE-1` or `terms_sha256`. | `fforest data notice --corpus <id>` / attach notice & terms hash |
+| `FFOREST-REF-254` | `AbsenceCoercedToZero` | 3 | Missing IDS extent, GEDI `> 51.6°N`, missing SSURGO, LDAF `*` coerced to `0`. | `fforest corpus audit --manifest <p> --check-gaps` / emit `NotObservable`/`Redacted` |
+| `FFOREST-REF-255` | `SinglePixelImputationClaim` | 3 | TreeMap 30 m single pixel treated as observed stand truth (`E255`). | null / aggregate imputed plots over stand polygon, tag `Modelled` |
+| `FFOREST-REF-256` | `ModelPriorAsObservation` | 3 | `is_observation = false` source promoted to `Measured`. | `fforest data catalog --role observation` / re-bind to observation source |
+| `FFOREST-REF-257` | `FiaEvalidAggregationError` | 3 | FIADB query omits `EVALID` or sums across `EVALID`s (`E254`). | `fforest corpus audit --manifest <p> --check-evalid` / pin one `EVALID` |
+| `FFOREST-REF-258` | `SnapshotUnpinned` | 6 | Resolution or `FiaPairCorpus` lacks pinned `snapshot_sha256` (absorbs `227`, `713`). | `fforest resolver list --domain <r>` / `fforest-mirror` role runs `resolver snapshot --stream <id>` |
+| `FFOREST-REF-259` | `SyntheticFixtureInRealGate` | 8 | `synthetic: true` corpus or `Transferred` Landbase in real gate. | `fforest data verify --corpus <id>` / pass certified non-synthetic manifest |
+| `FFOREST-REF-260` | `UnregisteredDialect` | 3 | Inbound file lacks `registries/dialects.toml` row. | `fforest field dialect list` / propose dialect row (`field dialect propose`) |
+| `FFOREST-REF-261` | `QuarantineRowDrop` | 8 | Quarantine dropped rows (`rows_dropped > 0`). | `fforest data quarantine --file <p> --dialect <id> --source <id>` / fix dialect row |
+| `FFOREST-REF-262` | `CrossDomainCalibrationPool` | 3 | Calibration pools distinct regions/domains (`ADJ X4 #2`). | `fforest forecast lanes` / report per `(region_domain, estimand, lane)` |
+| `FFOREST-REF-264` | `T3BoundaryBreach` | 7 | In-process GPL/TIPSY link or raw `T3` bytes in export. | `fforest data license-check --corpus <id>` / run out-of-process or export Claims only |
+| `FFOREST-REF-265` | `ParcelPiiUnstripped` | 7 | Owner name or address token survived quarantine (`E282`). | `fforest data quarantine --file <p> --dialect <id> --source <id>` / enable PII strip list |
+| `FFOREST-REF-266` | `RealEntityAttribution` | 7 | Synthetic artifact names real company/Nation (absorbs `411`, `E284`). | null / replace with registered `Analog-*` alias |
+| `FFOREST-REF-267` | `MissingRegisteredArtifact` | 8 | Registered mirror/corpus file absent from CAS (blocks stand-in). | `fforest data verify --corpus <id>` / `fforest-mirror` role runs `data mirror --source <id>` |
+| `FFOREST-REF-268` | `ResolverEndpointUnavailable` | 5 | Public resolver fetch failed/timed out (`retryable=true`). | `fforest resolver list --domain <r>` / log missed release; check `KILL-DATA-01/02` |
+| `FFOREST-REF-269` | `RiderConditionUnmet` | 7 | Release alters `LICENSE:12–62` or targets off `distribution_targets.toml`. | `fforest doctor --json` / ship rider unmodified; add owner-signed target |
+| `FFOREST-REF-270` | `VintageRevisionConflict` | 6 | Retroactive source revision conflicts with `OutcomeVintageRule` (`stale_refs`). | `fforest resolver list --domain <r>` / resolve on bound `snapshot_sha256` |
+| `FFOREST-REF-553` | `OracleLanePreprocessorFailure` | 5 | M0–M2 external GIS/FVS subprocess failed or timed out (`retryable=true`). | `fforest doctor --json` / inspect stderr digest & pinned container hash |
 
```

**Hunk 5/6 — `P3A.md` §13.7 (`plan_r2.md` L1972–1973; `161` → `167` B, `+6` B):**

```diff
--- a/plan_r2.md (P3A.md §13.7)
+++ b/plan_r2.md (P3A.md §13.7)
@@ -1971,4 +1971,3 @@
   `unknown{terrain, openings, topology}`, `supersedes` and `next_actions`. For example, after
-  FFOREST-REF-136: "unit U-114 blocked: opening history unknown → `fforest landbase amend --ops openings.toml`
-  with owner cut records, or accept the block".
+  FFOREST-REF-136: "unit U-114 blocked: opening history unknown → `fforest landbase amend <LB-id> --ops openings.toml` with owner cut records, or accept the block".
 - **May.** Compile, verify, inspect, diff and propose amendments in Sim, Replay and Shadow. In Real, an amendment
```

**Hunk 6/6 — `P3A.md` §16.7 (`plan_r2.md` L3083–3084; `186` → `192` B, `+6` B):**

```diff
--- a/plan_r2.md (P3A.md §16.7)
+++ b/plan_r2.md (P3A.md §16.7)
@@ -3082,4 +3082,3 @@
 - **What the agent sees.** `certificate`, `feasible`, `bound{verified|absent}`, `gap`, `binding_rows`,
-  `separability`, `blocked_units` and `next_actions`. For example: "unit U-114 blocked: opening history unknown →
-  `fforest landbase amend --ops openings.toml`, or accept the block".
+  `separability`, `blocked_units` and `next_actions`. For example: "unit U-114 blocked: opening history unknown → `fforest landbase amend <LB-id> --ops openings.toml`, or accept the block".
 - **May.** Propose, check, certify and explain in Sim, Replay and Shadow; offer certified plans as DecisionCard
```

### ERGO-07 [P1] — Complete `capabilities --json`, Bound `robot-docs guide` (< 80 Lines), Unify Schema IDs (`robot-docs schema`), and Mandate `AGENT/AUTOMATION` `--help` Footers

- **Owner question:** Discover what to do next | **Skill lens:** `📜 Self-Describing`, `📖 In-Tool-Docs`, `🧭 Discoverable-From-Help`, `🎯 Discovery-Footer` (Axiom 9; Polish Bar #3, #4; `U-1/U-2/U-8`; `Translation 14`)
- **Net bytes:** `531` B → `1,190` B (**`+659` B**)

**Rationale.** `§29.5` (`L6709–6712`) leaves `fforest capabilities --json` missing six required Polish Bar #3 / `MEGA-COMMAND Shape 4` contract fields: `tool_version`, `contract_version`, `schema_digest`, `exit_codes` (with `{meaning, retryable}`), `env_vars`, `global_flags`, and `limits` (`max_items_per_list`, default `budget_bytes`, default `--wait`, MCP `40`-tool / `7`-per-cluster caps). Meanwhile `robot-docs guide` has no `< 80`-line token budget (`Polish Bar #4`), subcommand `--help` has no `AGENT/AUTOMATION` footer (`U-8`), and schema identifiers are inconsistent (`§27.18:6026` uses `fforest robot-docs schema creq` instead of `FMT-CREQ-1` or a verb name!). Standardizing `capabilities --json`, capping `robot-docs guide` at `< 80` lines, unifying `robot-docs schema <FMT-ID|verb>` (`Translation 14` for `jq` pipelines), and auto-generating a 4-line `AGENT/AUTOMATION` footer on every `--help` makes the entire CLI self-teaching without external docs.

**Hunk 1/2 — `P4.md` §29.5 (`plan_r2.md` L6709–6712; `419` → `1,072` B, `+653` B):**

```diff
--- a/plan_r2.md (P4.md §29.5)
+++ b/plan_r2.md (P4.md §29.5)
@@ -6708,6 +6708,4 @@
   envelope; `fforest next` gives one recommended action with its reason.
-- **`fforest capabilities --json`** reports this session's world, mandate, budget (pending effects included),
-  allowlisted verbs, and the refusals it will hit, each with its `fix_cmd` or `fix_hint`.
-- **`fforest robot-docs guide|schema <id>|exit-codes|refusals|autonomy|examples`** is generated from the
-  registries; `autonomy` explains the four worlds, the ladder and the release rule with the session's own status.
+- **`fforest capabilities --json`** (Polish Bar #3) emits `tool_version`, `contract_version`, `schema_digest`, session `world`, `mandate` & remaining/pending budget, `global_flags`, `exit_codes` (`{meaning, retryable}`), `env_vars`, `limits` (`default_budget_bytes: 32768`, `default_limit: 50`, `max_limit: 1000`, `default_wait_s: 30`, `mcp_max_tools: 40`), allowlisted `commands` (with schemas, latency/pagination/batch flags, `id_discovery`), and reachable `refusals` with caller-eligible `fix_cmd`/`fix_hint`.
+- **`fforest robot-docs guide|schema <FMT-ID|verb>|exit-codes|refusals|autonomy|examples`** is generated from registries: `guide` is a paste-ready agent handbook strictly `< 80` lines; `schema` accepts both persisted format IDs (`FMT-CREQ-1`, `FMT-ENV-1`) and verb names (input + output JSON Schema); `autonomy` renders the four worlds, ladder and release rule with the caller's live status. Every subcommand `--help` is `≤ 80` lines and ends with a generated 4-line `AGENT/AUTOMATION` footer (`--json`, `capabilities --json`, `robot-docs`, exit-code map).
 - **`fforest doctor --json`** reports `sealer`, `separation`, `real`, pins (one asupersync id), registry parity,
```

**Hunk 2/2 — `P4.md` §27.18 (`plan_r2.md` L6026; `112` → `118` B, `+6` B):**

```diff
--- a/plan_r2.md (P4.md §27.18)
+++ b/plan_r2.md (P4.md §27.18)
@@ -6025,3 +6025,3 @@
 | 610 | Aggregate result before campaign close | 6 | `fforest gym campaign status <c>` / wait for close |
-| 611 | Request lacks estimand, margin, endpoint, allocation or budget | 2 | `fforest robot-docs schema creq` |
+| 611 | Request lacks estimand, margin, endpoint, allocation or budget | 2 | `fforest robot-docs schema FMT-CREQ-1` |
 | 612 | Ineligible: interpreter-invalid or candidate-caused out-of-domain | 3 | `fforest gym detectors explain` |
```

### ERGO-08 [P1] — Consolidate 68 Flat CLI Roots into 24 Domain Clusters Aligned 1:1 with MCP, Enrich `FMT-VERBS-1`, and Eliminate 5 Cross-Part Verb Collisions + Phantom `buy_evidence`

- **Owner question:** Discover what to do next | **Skill lens:** `Minimum Viable Surface`, `Naming Inevitability`, `🔗 Cross-Verb-Reference`, `MCP-SERVER-AUDIT` (`agent_intuitiveness`, `agent_ease_of_use`, `self_documentation`)
- **Net bytes:** `5,317` B → `5,300` B (**`-17` B**)

**Rationale.** Auditing all 704 `fforest` references in `plan_r2.md` reveals **68 distinct top-level command roots** (`hazard` vs `risk`, `req`/`obligation`/`exemption`/`liability`/`consult`, `units`/`money`/`time`/`calendar`, `ledger`/`cas`/`cert`/`replay`/`verify`, `field`/`contractor`/`workorder`, `acct`/`fa`/`tax`, `woodflow`/`contract`/`road`, `mill`/`kiln`, `card` colliding with `decision card` and `mill card`, etc.) plus **five conflicting/duplicate cross-part verbs** and a **phantom verb**: (1) `§17.9:3360` emits `buy_evidence --kind truck-cycle-survey` — a verb that does not exist anywhere! (2) `§14.7:2536` has `growth forecast register` while `§10.9`/`§19.12` have `forecast register`. (3) `§14.7:2540` has `inventory voi --measurement ... --decision <card>` while `§26.11:5355` has `decision voi --card ... --test <obs-key>` — two incompatible flag grammars for the ONE `VoiEstimate` engine mandated by `R2_RULES §3`! (4) `§7.6:756` has `claim absence <subject> --agent` while `§21.8:4309` has `hazard absence show --agent --unit`. (5) `§22.8` (`carbon enrol prepare`), `§24.6` (`workorder prepare`), `§25.6` (`fa slot prepare`/`commit`), and `§28.15` (`effect prepare`/`execute`) use four different prepare/execute patterns instead of ONE uniform `PreparedEffect` (`FMT-EFFECT-1`) → `effect execute --confirm <EFF-…>` contract! Consolidating into **24 domain clusters** in `FMT-VERBS-1` (aligned 1:1 with MCP clusters, `≤ 7` tools/cluster; old root names kept as `aliases` with stderr canonical hints), adding `id_discovery`, `latency_class`, `pagination_supported`, `batch_stdin_supported`, and `mcp_profile` to `FMT-VERBS-1`, and replacing `§29.4`'s duplicated sibling-registry list (`DEDUP_AUDIT_R1 D-30`) cuts clutter and boosts first-try guessability across every domain.

**Hunk 1/7 — `P4.md` §29.4 (`plan_r2.md` L6687–6702; `1,683` → `1,507` B, `-176` B):**

```diff
--- a/plan_r2.md (P4.md §29.4)
+++ b/plan_r2.md (P4.md §29.4)
@@ -6686,18 +6686,3 @@
 
-Each `[[verb]]` row carries `name`, `aliases`, `cluster`, `milestone` and `kind ∈ {read, explain, plan, prepare,
-execute, admin}`; `action_class`, `worlds` and required caveats; `input_schema` and `output_schema` ids,
-`refusals`, `exits` and the `idempotency` key rule; `dry_run ∈ {required, available, n/a}` and
-`confirm_digest_required`; `examples`, `mistakes`, `dont` and `next_action` templates; `[[dangerous]]` pairs with a
-`safe` alternative (FA pattern); and `mcp.cluster` or `mcp.excluded{reason}` (admin, campaign open/close and mint
-are always excluded). Part IV's sibling registries (schemas in Appendix H) are `refusals.toml`,
-`action_classes.toml`, `signature_acts.toml`, `sod_policy.toml`, `baselines.toml` and `truth_families.toml`. The
-other registries are specified by their owners: `kernels.toml` (§12, OPEN-DET-1); `measurements.toml` (§14);
-`protocols.toml` (§22, FMT-PROTOCOL-1); `requirements.toml` (§23, FMT-REQSET-1); `tax_rules.toml` (§25,
-FMT-TAXRULE-1); `lifts.toml` (FMT-LIFT-1) and `allowlist.toml` (FMT-ALLOW-1), both §31; `dialects.toml`
-(FMT-DIALECT-1), `resolvers.toml` (`ResolverSourceSpec` rows) and `m0_week1_mirror.toml`, all §33;
-`upstream_asks.toml` (§34, FMT-ASK-1); `distribution_targets.toml` (§30.7, FMT-DISTTGT-1); and Part VII's
-`gates.toml`. Every named file lives under `registries/`, except §30's root `franken-stack.lock` (FMT-STACK-1). CI
-regenerates every surface and fails on drift. No verb proposes an `Elicited` card: an agent's draft is a quarantined
-`Assertion` (§28.12) that adoption never reclassifies, and a card is `Elicited` only when a named human enters it
-under a registered elicitation protocol (§15).
+Each `[[verb]]` row carries `name`, `aliases`, `cluster` (one of 24 canonical domain nouns aligned 1:1 with MCP clusters: `triage`, `world`, `claim`, `units`, `forecast`, `ledger`, `landbase`, `forest`, `schedule`, `woodflow`, `mill`, `market`, `value`, `risk`, `carbon`, `obligations`, `field`, `acct`, `decision`, `plan`, `gym`, `effect`, `data`, `job`, plus `substrate` admin; legacy flat roots like `hazard`/`req`/`fa`/`kiln`/`road` stay registered as `aliases` emitting a `stderr` canonical hint), `milestone`, `kind ∈ {read, explain, plan, prepare, execute, admin}`, `action_class`, `worlds`, `caveats`, `input_schema`, `output_schema`, `id_discovery` (per required ID arg, e.g. `plan_digest -> "fforest plan list --json"`), `latency_class ∈ {fast_sync, bounded_sync, async_job}`, `default_timeout_s`, `pagination_supported`, `batch_stdin_supported`, `refusals`, `exits`, `idempotency`, `dry_run ∈ {required, available, n/a}`, `confirm_digest_required`, `examples`, `mistakes`, `dont`, `next_action`, `[[dangerous]]` (`safe` alt), `mcp.profile ∈ {core, ops, gym, finance, steward}` and `mcp.cluster | excluded{reason}` (admin, campaign open/close, mirror, mint always excluded). All sibling registries live under `registries/` (canonical index: **Appendix H.1**); CI regenerates CLI, `--help` footers, robot-docs and MCP from them and fails on drift. No verb proposes an `Elicited` card: agent drafts stay quarantined `Assertion`s (§28.12); `Elicited` requires a named human protocol (§15).
 
```

**Hunk 2/7 — `P3A.md` §14.7 (`plan_r2.md` L2536–2540; `770` → `834` B, `+64` B):**

```diff
--- a/plan_r2.md (P3A.md §14.7)
+++ b/plan_r2.md (P3A.md §14.7)
@@ -2535,7 +2535,7 @@
 | `fforest growth fit` | `--corpus <id> --member M-FIA --recover` | card with calibration record; parameter-recovery report | M1 |
-| `fforest growth forecast register` | `--panel <state,evalid> --snapshot <digest>` | registered forecasts for plots due for remeasurement | M1 |
-| `fforest inventory reconcile` | `--units <id>... --chain cruise,scale,mill` | joint bias estimates, or FFOREST-REF-704 naming the separating measurement | M1 |
-| `fforest inventory rollforward` | `--period <p> --by age,product` | roll-forward table; growth-to-drain by age and product class | M1 |
+| `fforest forecast register` (§10.9; alias `growth forecast register`) | `--lane fia-panel --panel <state,evalid> --snapshot <digest>` | registered forecasts for due plots | M1 |
+| `fforest inventory reconcile` | `--units <id>... --chain cruise,scale,mill` (alias of unified cruise→mill engine, §24.6) | joint bias estimates, or `FFOREST-REF-704` | M1 |
+| `fforest inventory rollforward` | `--period <p> --by age,product` | roll-forward table; growth-to-drain by age & product | M1 |
 | `fforest inventory drain` | `--by age,product` | drain against normalized age-class capacity (IW-03) | M1 |
-| `fforest inventory voi` | `--measurement cruise\|recruise\|lidar --stands <ids> --decision <card>` | value of information under the card's own decision rule, net of cost; OPEN without an observation model | M2 |
+| `fforest inventory voi` | `--card <id> --measurement <obs-key> --stands <ids> [--mc-se]` (canonical `VoiEstimate` engine; §26.11 `decision voi` shares exact flags) | net VOI under card's decision rule; OPEN without obs model | M2 |
 
```

**Hunk 3/7 — `P3B.md` §17.9 (`plan_r2.md` L3358–3363; `598` → `567` B, `-31` B):**

```diff
--- a/plan_r2.md (P3B.md §17.9)
+++ b/plan_r2.md (P3B.md §17.9)
@@ -3357,8 +3357,3 @@
 ```
-**Agent view.** The §29 envelope adds `pricing_mode` (`fixed_price` or `quote_book:<digest>`), `routes[]`
-(bookable, conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume`, `stranded_lots[]` and
-`next_actions` (e.g. `market stress --event mill-closure:<node>`, `buy_evidence --kind truck-cycle-survey`). At
-M0–M1 an agent may buck, check at fixed prices, compare contracts, stress outlets and reconcile. It may quote or
-reserve only against an admitted QuoteBook in Shadow, and in Real it may not reserve or issue a work order: those
-are `prepare_*` effects under §28.
+**Agent view.** The §29 envelope adds `pricing_mode` (`fixed_price` or `quote_book:<digest>`), `routes[]` (bookable, conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume`, `stranded_lots[]` and `next_actions` (e.g. `fforest market stress --event mill-closure:<node>`, `fforest decision voi --card <CARD-…> --measurement truck-cycle-survey`). At M0–M1 an agent may buck, check at fixed prices, compare contracts, stress outlets and reconcile; quoting/reserving waits for `GATE-WOOD-05`, and Real work orders use `effect prepare` (§28).
 
```

**Hunk 4/7 — `P3C.md` §21.8 (`plan_r2.md` L4306–4311; `631` → `657` B, `+26` B):**

```diff
--- a/plan_r2.md (P3C.md §21.8)
+++ b/plan_r2.md (P3C.md §21.8)
@@ -4305,8 +4305,3 @@
 
-**Verbs.** `fforest hazard eventset build --region R --window 1984-2025 --block 2|3`; `fforest hazard eventset show
-<digest>` (blocks, A0 cells, held-out lineage keys but not content). `fforest hazard generator fit --manifest
-<digest>` (fidelity versus GATE-RISK-BACKBONE-01); `fforest hazard contrast --treatment A --vs B --draw D`. `fforest
-hazard absence show --agent X --unit U`; `fforest hazard placement show <event>`; `fforest hazard vintage show --unit
-U`; `fforest risk cvar --world W --alpha 0.90 --threshold <claim>`. `fforest risk insurance scenario --terms T
---retention R`; `fforest risk transmission show <kernel>`.
+**Verbs (cluster `risk`; `hazard` aliased).** `fforest risk eventset build --region R --window 1984-2025 --block 2|3`; `fforest risk eventset show <digest>` (blocks, A0 cells, held-out keys); `fforest risk generator fit --manifest <digest>`; `fforest risk contrast --treatment A --vs B --draw D`; `fforest risk placement show <event>`; `fforest risk vintage show --unit U`; `fforest risk cvar --world W --alpha 0.90 --threshold <claim>`; `fforest risk insurance scenario --terms T --retention R`; `fforest risk transmission show <kernel>`. Absence queries route to §7.6's canonical `fforest claim absence <unit> --agent X` (`hazard absence show` aliased).
 
```

**Hunk 5/7 — `P3C.md` §22.8 (`plan_r2.md` L4520–4524; `476` → `529` B, `+53` B):**

```diff
--- a/plan_r2.md (P3C.md §22.8)
+++ b/plan_r2.md (P3C.md §22.8)
@@ -4519,7 +4519,3 @@
 
-**Verbs.** **Protocols:** `fforest protocol list|show <edition>`; `fforest carbon render --project P --protocol
-car_fpp_v5_1 --as-of T`. **Triples:** `fforest carbon triple --project P`; `fforest carbon reversal show --project P`.
-**Rights:** `fforest rights bundle check --parcel X` (§20 picks the highest NPV); `fforest rights income list --class
-recurring|optional|finite`. **Enrolment:** `fforest carbon enrol prepare --project P` prepares an R3 effect for §28
-release.
+**Verbs (cluster `carbon`; `protocol`/`rights` aliased).** `fforest carbon protocol list|show <edition>`; `fforest carbon render --project P --protocol car_fpp_v5_1 --as-of T`; `fforest carbon triple --project P`; `fforest carbon reversal show --project P`; `fforest carbon rights check --parcel X`; `fforest carbon rights income --class recurring|optional|finite`; `fforest carbon enrol prepare --project P [--dry-run]` (emits `FMT-EFFECT-1` R3 `PreparedEffect`; executes via §28 `fforest effect execute --confirm <EFF-…>`).
 
```

**Hunk 6/7 — `P3C.md` §24.6 (`plan_r2.md` L4846–4851; `652` → `657` B, `+5` B):**

```diff
--- a/plan_r2.md (P3C.md §24.6)
+++ b/plan_r2.md (P3C.md §24.6)
@@ -4845,8 +4845,3 @@
 
-**Verbs.** **Import:** `fforest field import <path> --dialect D` writes to quarantine and emits an `ImportReport`;
-`fforest field dialect list|show|propose` (a proposed row is an Assertion). **Reconcile:** `fforest field reconcile
---sale S` shows cruise → scale → mill → settlement, with biases and intervals. **Contractors:** `fforest contractor
-show|verify <principal>`. Verification needs a document. **Work orders:** `fforest workorder prepare --unit U --rx R`.
-Execution, status and reconciliation are §28.15's `fforest effect execute --confirm <digest>`, `effect status
-<digest>` and `effect reconcile --occurrence <id> --evidence <ref>`.
+**Verbs (cluster `field`; `contractor`/`workorder` aliased).** `fforest field import <path|-> --dialect D [--from-stdin]` (quarantine + `ImportReport`); `fforest field dialect list|show|propose`; `fforest field reconcile --sale S | --lot L | --units U... --chain cruise,scale,mill,settlement` (unified reconciliation front end; `woodflow reconcile` / `inventory reconcile` aliased); `fforest field contractor show|verify <principal>` (`verify` is human-only); `fforest field workorder prepare --unit U --rx R [--dry-run]` (emits `FMT-EFFECT-1` `PreparedEffect`; executes/reconciles via §28 `effect execute --confirm`, `effect status`, `effect reconcile`).
 
```

**Hunk 7/7 — `P3C.md` §25.6 (`plan_r2.md` L5090–5094; `507` → `549` B, `+42` B):**

```diff
--- a/plan_r2.md (P3C.md §25.6)
+++ b/plan_r2.md (P3C.md §25.6)
@@ -5089,7 +5089,3 @@
 
-**Verbs.** **Depletion:** `fforest acct depletion show --block B`; `fforest acct schedule 194 --qtp Q --filer F`.
-**Analysis:** `fforest acct value-change|bridge|qoe --period P`; `fforest acct eliminate --period P`. **Bridge:**
-`fforest fa slot list|show|prepare|reconcile <key>`; `fforest fa slot commit <key> --plan <digest>` (an effect: `Real`
-books need a §28 release); `fforest fa pin show` (revision, binary and exit-table digests, reach). **Tax rules:**
-`fforest tax rule list --status unverified`.
+**Verbs (cluster `acct`; `fa`/`tax` aliased).** `fforest acct depletion show --block B`; `fforest acct schedule 194 --qtp Q --filer F`; `fforest acct value-change|bridge|qoe|eliminate --period P`; `fforest acct tax-rules --status unverified`; `fforest acct fa-pin show`; `fforest acct slot list|show|prepare|reconcile <key>` (`prepare` emits a `FMT-EFFECT-1` `PreparedEffect` with `OccurrenceId = FMT-FAKEY-1`; execution goes through §28 `fforest effect execute --confirm <EFF-…>`, with `fa slot commit <key> --confirm <EFF-…>` as thin alias).
 
```

### ERGO-09 [P1] — Define Explicit Multi-Agent World & Session Binding Precedence (`--world` > `FFOREST_WORLD` > `FFOREST_SESSION`), Forbidding Implicit `Real` Targeting

- **Owner question:** Never be misled about what is known | **Skill lens:** `🛂 Identity-Friction-Collapse`, `Explicit > Implicit`, `🛡 Safe-Alternative-Always` (`safety_with_recovery`, `composability`, `agent_intuitiveness`)
- **Net bytes:** `452` B → `768` B (**`+316` B**)

**Rationale.** Currently `§28.15` introduces `fforest world open --sim <task>` and `world list|show`, while half of `§13–§28`'s verbs take `--world` and half omit it — with **zero specification** of how world state persists across shell invocations or how parallel subagents avoid colliding on a shared global config file! If `world open` writes a mutable global file, concurrent agents running `Sim` and `Shadow` silently clobber each other into `FFOREST-REF-114`/`308` failures — or worse, an agent accidentally inherits `Real` from an earlier session! Defining strict global `--world <world_id>` precedence (`--world` > `FFOREST_WORLD` > explicit session file pinned by `FFOREST_SESSION`), having `world open` emit a copy-paste `export FFOREST_WORLD=<id>` breadcrumb, and forbidding `Real` from EVER resolving implicitly (`--world real:<tenant>` mandatory on every `Real` invocation, else `FFOREST-REF-308`) makes multi-agent operation both frictionless and accident-proof.

**Diff — `P4.md` §28.4 (`plan_r2.md` L6273–6277; `452` → `768` B, `+316` B):**

```diff
--- a/plan_r2.md (P4.md §28.4)
+++ b/plan_r2.md (P4.md §28.4)
@@ -6272,7 +6272,3 @@
 
-An effect prepared in one world is never released in another (FFOREST-REF-308); Replay and Shadow never enqueue
-Real effects. In `Sim` the gym records the **authority load** each episode would need in reality (tokens,
-ratifications and dual signatures per $ managed); a policy that wins only through heavy signature load is reported
-as not autonomous (TARGET). Nothing commands a machine: field effects are documents to contractors (INV-AUTH-7;
-§24).
+**World binding (concurrency-safe, no global mutable default):** every domain verb accepts global `--world <world_id>`, resolved strictly as `--world` > `FFOREST_WORLD` > session file named by `FFOREST_SESSION` (`fforest world open` returns `world_id` + copy-paste `export FFOREST_WORLD=<id>`). **`Real` never resolves implicitly:** any `Real` call without explicit `--world real:<tenant>` refuses (`FFOREST-REF-308`). An effect prepared in one world is never released in another (`308`); Replay and Shadow never enqueue Real effects. In `Sim` the gym records **authority load** (tokens, ratifications, dual signatures per $ managed); heavy signature load reports as not autonomous (TARGET). Nothing commands a machine: field effects are documents (INV-AUTH-7; §24).
 
```

### ERGO-10 [P1] — Upgrade `fforest-mcp` with Role Profiles (`≤ 40` Tools), `resource://fforest/*` Introspection, `macro_start_shift`, Full Refusal Passthrough, and `idempotency_key`

- **Owner question:** Discover what to do next | **Skill lens:** `MCP-SERVER-AUDIT MR-1..MR-5`, `🔀 Macros-vs-Granular`, `🧷 Idempotency-Pin` (`agent_ergonomics`, `self_documentation`, `composability`)
- **Net bytes:** `1,143` B → `1,167` B (**`+24` B**)

**Rationale.** `§29.9` (`L6787–6797`) caps default MCP tools at `40` (`≤ 7`/cluster) yet leaves **five major MCP-audit gaps** (`MCP-SERVER-AUDIT.md`): (1) With ~100+ verbs across `§7–§33`, 60+ domain verbs vanish past the 40-tool default with no role-profile selector (`--profile ops|gym|finance|steward`) and no on-demand `fforest_discover_verbs` lookup! (2) Zero MCP resources (`MR-2`: `resource://fforest/capabilities`, `resource://fforest/triage`, `resource://fforest/robot-docs/{topic}`). (3) Zero macro tools (`MR-1`: `macro_start_shift` collapsing `triage` + `capabilities` + `authority pending` into 1 MCP call!). (4) `L6792` states *"3xx and 6xx codes pass through unchanged"* — omitting `1xx`, `2xx`, `4xx`, `5xx`, and `7xx` refusals! Every `FFOREST-REF-nnn` envelope must pass through verbatim! (5) Mutating MCP tools lack explicit `idempotency_key` / `OccurrenceId` in `inputSchema` (`MR-5`) and `notifications/progress` heartbeats on long-running jobs (`MCP-SERVER-AUDIT:372`).

**Diff — `P4.md` §29.9 (`plan_r2.md` L6787–6797; `1,143` → `1,167` B, `+24` B):**

```diff
--- a/plan_r2.md (P4.md §29.9)
+++ b/plan_r2.md (P4.md §29.9)
@@ -6786,13 +6786,3 @@
 
-`fforest-mcp` (M2, own closure and pins) projects registry clusters, ≤ 7 tools per cluster and ≤ 40 by default
-(FA). Calls dispatch through the CLI front door with the server's configured authority; caller grants are never
-forwarded, and `--grant`, `--token`, `--yes` and `--sign-key`-style flags are hidden (X5 L07). It never exposes
-`qual:admin`, `authority …`, mint or campaign open/close, and it is never in the main closure. Imported text
-appears only in delimited data blocks; tool descriptions are registry text. Transport refusals are §30.9's
-FFOREST-REF-570 McpCliMismatch and 571 McpEnvelopeLost; 3xx and 6xx codes pass through unchanged. An optional
-frankentui console is read-only for agents: approval happens only in `fforest-authd`'s user-presence flow, never
-by keystrokes a tmux-driving agent could send. fastmcp and the sibling crates carry the substrate rider, so hosted
-or external distribution of the sidecar follows the owner's OPEN-SUB-RIDER disposition (D-14, §30.7).
-FFOREST-REF-269 (§33.6) refuses only an omitted or altered rider or a target off `distribution_targets.toml`, and
-`doctor` reports the status.
+`fforest-mcp` (M2, own closure and pins) projects registry clusters (`≤ 7` tools/cluster, `≤ 40` loaded via `--profile core|ops|gym|finance|steward`, default `ops`), plus `fforest_discover_verbs` (searches out-of-profile clusters), macro tool `macro_start_shift` (`triage` + `capabilities` + `authority pending` in 1 call), and MCP resources `resource://fforest/{capabilities,triage,robot-docs/{topic}}`. Calls dispatch through the CLI front door with the server's configured authority; caller grants never forward (`--grant/--token/--yes/--sign-key` hidden, X5 L07), and `qual:admin`, `authority mint|ratify|revoke|kill`, `mirror` and campaign open/close are always excluded. Every mutating tool schema exposes `idempotency_key` (`OccurrenceId`), long verbs emit MCP `notifications/progress` or promote to `JOB-…` (§29.10), imported text stays in delimited data blocks, and ALL `FFOREST-REF-nnn` envelopes pass through verbatim (transport faults: §30.9 `570`/`571`). An optional frankentui console is read-only; approvals happen only in `fforest-authd`. Distribution follows OPEN-SUB-RIDER (D-14, §30.7; `FFOREST-REF-269`), and `doctor` reports the status.
 
```

### ERGO-11 [P1] — Add Unified Async Job & Progress-Heartbeat Contract (`--wait`, `--async`, `fforest job list|status|result|cancel`) for Long Solves

- **Owner question:** Budget its context | **Skill lens:** `🪜 Two-Phase-Latency`, `CRASH-RECOVERY-AND-RESUMABILITY`, `MCP-SERVER-AUDIT` (`agent_ergonomics`, `safety_with_recovery`, `determinism_and_reproducibility`)
- **Net bytes:** `814` B → `1,584` B (**`+770` B**)

**Rationale.** Several core timberland verbs run far longer than a 30–60 s agent shell/MCP timeout: `schedule propose --time-cap 120s` (`§16.7:3076`), `gym qualify` (up to `22.4 core-h` at FS-1, `§27.14`), `landbase compile` (`§13.7`), `kiln run` (`§18.12`), `decision voi` (`§26.11`), and `growth fit` (`§14.7`). Without a unified async-job contract, agents repeatedly time out mid-solve, lose partial progress across context compaction, or blindly re-submit (risking duplicate compute or `α`-spending errors). Adding global `--wait <sec>` (default `30` non-TTY) and `--async`, `stderr` NDJSON progress heartbeats (`--progress=json`), and `fforest job list|status|result|cancel <JOB-id>` — where exceeding `--wait` cleanly returns exit `0` with `status: "pending"`, `job_id`, progress/ETA, and `next_actions: ["fforest job status JOB-…"]` — makes every long solve resumable, observable, and timeout-proof.

**Hunk 1/3 — `P3A.md` §16.7 (`plan_r2.md` L3076; `167` → `226` B, `+59` B):**

```diff
--- a/plan_r2.md (P3A.md §16.7)
+++ b/plan_r2.md (P3A.md §16.7)
@@ -3075,3 +3075,3 @@
 |---|---|---|---|
-| `fforest schedule propose` | `--problem <p.toml> --method separable\|exact\|decomposed --time-cap 120s --mem-cap 2GiB` | candidate plus draft PlanCertificate | M1 |
+| `fforest schedule propose` | `--problem <p.toml> --method separable\|exact\|decomposed --time-cap 120s --mem-cap 2GiB [--wait 30s\|--async]` | candidate + draft `PlanCertificate` (or `JOB-…` if `> --wait`, §29.10) | M1 |
 | `fforest schedule check` | `--plan <policy-digest> --rows all\|greenup\|opening\|capacity` | authority-free row-check receipt; exit 0, or 3 with FFOREST-REF-148 | M1 |
```

**Hunk 2/3 — `P4.md` §27.19 (`plan_r2.md` L6048–6050; `338` → `358` B, `+20` B):**

```diff
--- a/plan_r2.md (P4.md §27.19)
+++ b/plan_r2.md (P4.md §27.19)
@@ -6047,5 +6047,3 @@
   reset|step|checkpoint|restore` (discovery only); `fforest gym baseline list|show|run`; `fforest gym mark explain`
-  (method only, never truth); `fforest gym qualify --commit <policy-digest> --campaign C [--dry-run]` (every call
-  runs pre-admission screening first; the dry run returns n, cost at H_max and α_i, or the screening refusal, with
-  no α spent); `fforest gym receipt show`; `fforest gym detectors explain`; `fforest gym campaign status`.
+  (method only, never truth); `fforest gym qualify --commit <POL-…> --campaign C [--dry-run|--async|--wait 30s]` (pre-admission screening first; `--dry-run` returns `n`, cost at `H_max`, `α_i` with no α spent; long runs return `JOB-…`, §29.10); `fforest gym receipt show <REC-…>`; `fforest gym detectors explain`; `fforest gym campaign status <c>`.
 - [M1; `qual:admin` only; never MCP] `fforest gym campaign open|close`. Also used: `fforest whatif`,
```

**Hunk 3/3 — `P4.md` §29.10 (`plan_r2.md` L6806–6808; `309` → `1,000` B, `+691` B):**

```diff
--- a/plan_r2.md (P4.md §29.10)
+++ b/plan_r2.md (P4.md §29.10)
@@ -6805,5 +6805,7 @@
 - INV-SURF-5. No transport carries authority; MCP never forwards caller grants.
-- INV-SURF-6. Every prepare verb offers a dry run; every R2 execute needs a confirm digest.
+- INV-SURF-6. Every prepare verb offers a side-effect-free `--dry-run`; every R2 execute needs `--confirm <EFF-…>`.
 - INV-SURF-7. Briefs are deterministic in (subject, budget, as-of, build), and deltas also in their base digest.
-- INV-SURF-8. A verb above the active milestone is absent from the build, not hidden (FFOREST-REF-322).
+- INV-SURF-8. A verb above the active milestone is absent from the build, not hidden (`FFOREST-REF-322`).
+- INV-SURF-9. `stdout` is pure `FMT-ENV-1` JSON/NDJSON (even on refusal); diagnostics, progress heartbeats (`--progress=json`) and alias hints go strictly to `stderr`; `NO_COLOR`/`CI`/`TERM=dumb`/`SOURCE_DATE_EPOCH` are honored everywhere.
+- INV-SURF-10. Every read verb honors global `--view card|full`, `--budget-bytes`, `--limit`, `--cursor`, `--fields`, `--count`; every `async_job` verb (`schedule propose`, `gym qualify`, `landbase compile`, `kiln run`, `decision voi`, `growth fit`) honors `--wait <sec>` (default `30s` non-TTY) and `--async`, returning `status: "pending"` + `JOB-…` handle queried via `fforest job list|status|result|cancel <JOB-…>`.
 
```

### ERGO-12 [P1] — Eliminate Exit-0 vs Exit-4 Ambiguity on `Indeterminate`, Empty Lists, and Degraded Partial Results (`§11.3`, `§11.4`, `Appendix I`)

- **Owner question:** Never be misled about what is known | **Skill lens:** `🚦 Exit-Code-Contract`, `🚫 Never-Silent-Fail`, `ERROR-REWRITING-COOKBOOK Translation 7` (Axioms 5, 14; Polish Bar #6; `output_parseability`)
- **Net bytes:** `1,976` B → `2,089` B (**`+113` B**)

**Rationale.** Currently `§11.3 ADR-GUARD-03` (`L1466–1468`) says an `unknown`/`not_observable`/`indeterminate` claim *"returns exit 0, or 4 when a partial result lists reasons"* without defining WHEN it is 0 vs 4! That breaks deterministic shell branching (`case $? in`, Axiom 5). Meanwhile `Appendix I` (`L10485–10500`) duplicates the entire exit-code table (`DEDUP_AUDIT_R1 D-05`, 695 B) and omits the empty-list rule (`Translation 7`: exit 0 with `items: [], total: 0, empty_hint`, never silent empty stdout). Pinning the exact, unambiguous 3-way split — **Exit 0 (`ok`)** = complete result including empty lists (`total: 0` + `empty_hint`) and claims whose true epistemic state is `unknown`/`not_observable`/`indeterminate` (`refusal: null`, `decision_grade: false`); **Exit 4 (`degraded`)** = partial/fallback result where a requested guarantee (`149 BoundAbsent`, `152`, `153`, `166`, or partial batch failure) could not be met (ALWAYS populates `data`, `fallbacks_active[]`, and `refusal`); **Exit 9 (`unknown`)** = exclusively unacknowledged external/outbox sends (`315`, `506`, `571` post-execute) — makes branching 100% deterministic AND trims Appendix I's duplicated exit prose.

**Hunk 1/3 — `P2.md` §11.3 (`plan_r2.md` L1466–1468; `340` → `663` B, `+323` B):**

```diff
--- a/plan_r2.md (P2.md §11.3)
+++ b/plan_r2.md (P2.md §11.3)
@@ -1465,5 +1465,3 @@
   blocks are shared; INTEGRATION_NOTES item 20). 227 is retired into P5B's 258 and is never reused.
-- **ADR-GUARD-03. Knowledge states are results; refusals are contract failures.** A claim that is `unknown`,
-  `not_observable` or `indeterminate` returns exit 0, or 4 when a partial result lists reasons; a refusal occurs
-  only when a verb's contract demands more (for example `--require decision-grade`). `Indeterminate` is never exit 9.
+- **ADR-GUARD-03. Knowledge states are results; exits 0, 4 and 9 are disjoint.** Exit `0` (`status: "ok"`, `refusal: null`) returns complete answers, including empty lists (`items: [], total: 0, empty_hint`) and claims whose true state is `unknown`, `not_observable` or `indeterminate` (`epistemic.decision_grade: false`). Exit `4` (`status: "degraded"`) fires ONLY when a verb returns a usable partial/fallback `data` alongside a non-null `exit: 4` refusal (e.g. `149 BoundAbsent`, `152`, `153`, `166`, or partial batch failure) and `fallbacks_active`. Exit `3` fires when a contract demands more (`--require decision-grade`). `Indeterminate` is never exit `9`.
 - **ADR-GUARD-04. Six flags, one spelling, frozen** (X6:75; P01:207–208; INV-P6).
```

**Hunk 2/3 — `P2.md` §11.4 (`plan_r2.md` L1487–1493; `786` → `1,072` B, `+286` B):**

```diff
--- a/plan_r2.md (P2.md §11.4)
+++ b/plan_r2.md (P2.md §11.4)
@@ -1486,9 +1486,3 @@
 
-**Exit codes** (spine §S10): 0 OK · 2 usage · 3 domain-law refusal · 4 degraded (partial result, reasons listed) ·
-5 foundation I/O · 6 conflict/stale · 7 safety/authorization · 8 verification failure · 9 indeterminate, never
-retry blindly (includes an unacknowledged outbox delivery). Exit 1 is never emitted. Part II codes map to exit 3
-except 214, 217, 223 (6) and 101, 218, 219, 233 (8). Missing files and unreadable stores are exit 5 (§33's codes).
-A condition another part owns raises that part's code and exit, for example P5B 252 (exit 7) for an FIA plot
-matched to imagery (§9.5). A `fix_cmd` parses against `registries/verbs.toml` or is null, and a verb above the
-active milestone is emitted as null with the milestone named in `fix_hint` (P4 §29.7; GATE-ENV-01).
+**Exit codes** (spine §S10; authoritative dictionary, exported in `capabilities --json`): `0` OK (incl. empty lists with `total: 0` and true `unknown`/`indeterminate` states; `retryable: false`) · `2` usage/typo/allowlist (`FFOREST-REF-110`, `322`; `false`) · `3` domain-law refusal (`false`) · `4` degraded partial/fallback result (`data` + `refusal` + `fallbacks_active`; `false`) · `5` foundation I/O / endpoint unavailable (`true`) · `6` conflict/stale (`stale_refs[]`; `true` after refresh) · `7` safety/authorization/wall (`false`, except `309` veto `retryable: true` after `retry_after_s`) · `8` verification/conservation failure (`false`) · `9` external outcome unknown — NEVER retry blindly; reconcile by `OccurrenceId`/slot key (`false`). Exit `1` is never emitted. Part II codes map to exit `3` except `110` (`2`), `214/217/223` (`6`), `101/218/219/233` (`8`). Subject-owned conditions raise the owner's code (e.g. P5B `252` exit `7` for FIA plot-to-imagery, §9.5). `fix_cmd` follows §29.7's caller- and milestone-eligibility rule (`GATE-ENV-01`).
 
```

**Hunk 3/3 — `PI_appendixI_lead.md` Appendix I (`plan_r2.md` L10485–10500; `850` → `354` B, `-496` B):**

```diff
--- a/plan_r2.md (PI_appendixI_lead.md Appendix I)
+++ b/plan_r2.md (PI_appendixI_lead.md Appendix I)
@@ -10484,18 +10484,3 @@
 
-**Exit codes.** Spine §S10 fixes the exit codes; no part defines its own. They are adopted from franken_mining E026.
-franken_accounting's own table differs and is translated at the bridge (§25.4).
+**Exit codes.** Spine §S10 and **P2 §11.4** own the canonical exit dictionary (`0` OK, `2` usage, `3` domain, `4` degraded partial, `5` I/O, `6` conflict/stale, `7` safety/auth, `8` verification, `9` outcome unknown; `1` never emitted; FA exits translated at §25.4). `fforest capabilities --json` and `robot-docs exit-codes` generate from that table.
 
-| Exit | Meaning |
-|---|---|
-| 0 | OK. This includes an `Indeterminate` claim value, which is a successful result. |
-| 2 | Usage |
-| 3 | Domain-law refusal |
-| 4 | Degraded: a partial result, with the reasons listed |
-| 5 | Foundation I/O |
-| 6 | Conflict or stale |
-| 7 | Safety or authorization: a mandate exceeded or expired, a wall, a missing token, a signature act, or absent separation |
-| 8 | Verification failure |
-| 9 | Outcome unknown: an effect may have happened. Never retry blindly; close it with `effect reconcile --occurrence <id> --evidence <ref>` (§28). An `Indeterminate` claim is exit 0 or 4, never 9. |
-
-Exit 1 is never emitted.
-
```

### ERGO-13 [P1] — Add `--from-stdin` NDJSON Batch Mode for High-Volume Operational Verbs (`forecast register`, `field import`, `woodflow buck`, `effect prepare|reconcile`)

- **Owner question:** Budget its context | **Skill lens:** `🧮 Bulk-Friendly`, `🧶 Composable-Verbs`, `AGENT-API-DESIGN-PRINCIPLES` (`Discoverable-from-stdin`) (`agent_ergonomics`, `composability`)
- **Net bytes:** `1,052` B → `1,691` B (**`+639` B**)

**Rationale.** `§28.1` (`L6198–6199`) establishes that FS-1 processes **~71 load tickets/workday** (`17,857/yr`), FS-3 processes **~47 authority-bearing effects/workday** (`11,752/yr`), and `§10.9` registers entire state FIA panels (~960 forested plots/yr in GA!). Without `--from-stdin` NDJSON batching (`batch_stdin_supported: true` in `FMT-VERBS-1`), an operating agent must issue 50–100 shell tool calls in a loop — paying 50× context overhead and latency. Adding ADR-SURF-08 (`--from-stdin` NDJSON streaming one `FMT-ENV-1` line per input item with deterministic order, per-item `OccurrenceId`, and exit `4` on partial batch refusal with zero silent drops) collapses an entire day's load/forecast batch into 1 composable pipeline call (`... | fforest effect prepare --from-stdin --ndjson`).

**Hunk 1/3 — `P4.md` §29.3 (`plan_r2.md` L6682–6683; `200` → `731` B, `+531` B):**

```diff
--- a/plan_r2.md (P4.md §29.3)
+++ b/plan_r2.md (P4.md §29.3)
@@ -6681,4 +6681,4 @@
   and a breach is a mechanism defect, not a score.
-- **ADR-SURF-07. The verb allowlist is milestone-locked** (spine §S9; GATE-SCOPE-01): a verb above the active
-  milestone is not in the build. *Why:* surface sprawl preceded mining's open M0 (PM-1).
+- **ADR-SURF-07. The verb allowlist is milestone-locked** (spine §S9; GATE-SCOPE-01): a verb above the active milestone is not in the build. *Why:* surface sprawl preceded mining's open M0 (PM-1).
+- **ADR-SURF-08. High-volume verbs support `--from-stdin` NDJSON batching** (`forecast register`, `field import`, `woodflow buck`, `effect prepare`, `effect reconcile`). Each input line carries its own typed ID/`OccurrenceId` and emits one ordered `FMT-ENV-1` NDJSON line on `stdout`; any refused item exits `4` (`degraded`) with `item_index` and `fix_cmd` (zero silent drops; `G-DATA-QUAR`). *Why:* FS-1 handles ~71 loads/day and FS-3 ~47 effects/day (§28.1); shell loops multiply agent round-trips and context burn by 50–100×.
 
```

**Hunk 2/3 — `P2.md` §10.9 (`plan_r2.md` L1307–1311; `577` → `620` B, `+43` B):**

```diff
--- a/plan_r2.md (P2.md §10.9)
+++ b/plan_r2.md (P2.md §10.9)
@@ -1306,7 +1306,3 @@
 
-- **Verbs.** `fforest forecast register --question <q> --dist <file> --rule strict|availability --baseline <…>`
-  (idempotent by question and author; returns `ForecastId`, lane, `gate_eligible`, expected window and witnessing
-  deadline in `next_actions`); `forecast due [--lane L]`; `forecast resolve --resolver <id> [--dry-run]`; `forecast
-  score|ledger --author A`; `forecast lanes` (n, ρ̂, n_eff, n_req, MDE and projected date per lane); `monitor show`;
-  `investigate open|show`. An agent may register, query and open cases; it may not resolve with its own data, set
+- **Verbs.** `fforest forecast register --question <q> --dist <file> --rule strict|availability --baseline <…> [--from-stdin]` (idempotent by question+author; batch NDJSON for FIA panels, §29.3 ADR-SURF-08; returns `ForecastId`, lane, `gate_eligible`, expected window & witness deadline in `next_actions`); `forecast due [--lane L]`; `forecast resolve --resolver <id> [--dry-run]`; `forecast score|ledger --author A`; `forecast lanes` (`n`, `ρ̂`, `n_eff`, `n_req`, MDE, projected date); `monitor show`; `investigate open|show`. An agent may register, query and open cases; it may not resolve with its own data, set
   eligibility or close a case.
```

**Hunk 3/3 — `P3B.md` §17.12 (`plan_r2.md` L3395–3397; `275` → `340` B, `+65` B):**

```diff
--- a/plan_r2.md (P3B.md §17.12)
+++ b/plan_r2.md (P3B.md §17.12)
@@ -3394,5 +3394,5 @@
 | `fforest contract compare` | `--tract --forms lump,pac,delivered[,auction] --world` | M0 |
-| `fforest woodflow buck` | `--stems --matrix <digest> [--compare greedy\|table]` | M0 |
-| `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt and certificate | M1 |
-| `fforest woodflow reconcile` | `--lot\|--tract` → gap report | M2 |
+| `fforest woodflow buck` | `--stems <f\|-> --matrix <digest> [--compare greedy\|table] [--from-stdin]` | M0 |
+| `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt & certificate | M1 |
+| `fforest woodflow reconcile` | `--lot\|--tract` (alias of unified `field reconcile`, §24.6) → gap report | M2 |
 | `fforest road appraise` | `--segment --upgrade-class` | M2 |
```

### ERGO-14 [P1] — Enrich `DecisionCard` with `blocking_obligations`, `required_release_path`, and Bounded `one_screen_summary` (`≤ 4 KB`) + Fix `§26.1`/`§26.14` Stale Values

- **Owner question:** Discover what to do next | **Skill lens:** `Σ Mega-Command`, `🛡 Safe-Alternative-Always`, `PM-12` Human-Bandwidth Protection (`agent_ergonomics`, `agent_legibility`, `safety_with_recovery`)
- **Net bytes:** `1,666` B → `1,947` B (**`+281` B**)

**Rationale.** An operating agent that runs `fforest decision card build` (`§26.8:5284–5323`) currently gets alternatives, EV/CVaR, flips, VOI, and `var95`, **but NOT**: (1) which `§23` obligations (`ReliefPending` / `unknown` SMZ / listed species) block each alternative (`blocking_obligations`), (2) which `§28.6` release path (`Harness` / `RatifiedPlanLine` / `Mandate` / `Token` / `Dual`) the winning option requires (`release_path`), or (3) a deterministic, size-capped `one_screen_summary` (`≤ 4,096` B) enforcing Journey A's *"the human sees a one-screen decision card, not the model"* (`§3.2:467`) and protecting `PM-12` / `GATE-REVIEW-01`. Embedding those three fields directly in `DecisionCard` eliminates 2–3 extra lookup round-trips per decision AND prevents agents from sending bloated multi-page ratifications to the human owner. At the same time, fix two live stale errors in `§26`: `§26.1:5165` still prints pre-audit robust headroom `$10.6/ac/yr` (`17.6%`) instead of audited `C040` (`$8.6/ac/yr`, `14.3%`), and `§26.14:5393` cites retired `OPEN-B7-1` instead of `OPEN-AUTH-1`.

**Hunk 1/4 — `P3B.md` §26.1 (`plan_r2.md` L5165; `100` → `99` B, `-1` B):**

```diff
--- a/plan_r2.md (P3B.md §26.1)
+++ b/plan_r2.md (P3B.md §26.1)
@@ -5164,3 +5164,3 @@
 | Terminal state | ≈ 53% of episode value sits in the terminal state | IW-03 |
-| Robust headroom | 3.0/10.6/34.3 $/ac/yr; the central value is 17.6% of net cash | P01:124–129 |
+| Robust headroom | 3.0/8.6/34.3 $/ac/yr; central is 14.3% of net cash (§1.4; C040) | P01 §1.4 |
 | LLM in loop | 5.4×10⁹–5.4×10¹⁰ tokens per evaluation, so PolicyArtifacts are scored instead | P01:441 |
```

**Hunk 2/4 — `P3B.md` §26.8 (`plan_r2.md` L5284–5289; `538` → `779` B, `+241` B):**

```diff
--- a/plan_r2.md (P3B.md §26.8)
+++ b/plan_r2.md (P3B.md §26.8)
@@ -5286,5 +5286,7 @@
     alternatives: Vec<Alternative>, headline: Headline, regret: RegretTable, flips: Vec<Flip>,
-    voi: Vec<VoiEstimate>, var95: VarField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>,
-    kill_gates: Vec<GateRef>, forecasts: Vec<ForecastRef>, colour: EvidenceColour /* weakest */,
-    signoffs: Vec<Signoff>, refusals: Vec<RefusalRef>, digest: Blake3 }
+    voi: Vec<VoiEstimate>, var95: VarField, release_path: RequiredReleasePath /* §28.6 pre-flight */,
+    blocking_obligations: Vec<ObligationRef> /* §23 Open/Stale/ReliefPending/unknown */,
+    one_screen_summary: BoundedText<4096> /* deterministic human ratifier packet; PM-12 */,
+    uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>, kill_gates: Vec<GateRef>, forecasts: Vec<ForecastRef>,
+    colour: EvidenceColour /* weakest */, signoffs: Vec<Signoff>, refusals: Vec<RefusalRef>, digest: Blake3 }
 pub enum CardTier { QuoteHorizon { until: ForestTime, pricing: PricingMode },
```

**Hunk 3/4 — `P3B.md` §26.8 (`plan_r2.md` L5318–5323; `604` → `646` B, `+42` B):**

```diff
--- a/plan_r2.md (P3B.md §26.8)
+++ b/plan_r2.md (P3B.md §26.8)
@@ -5317,8 +5317,3 @@
 ```
-**Agent view.** `decision card build` returns `headline`, `loo_stable`, `pricing_mode`, `var95` (or Indeterminate
-with its path), `voi[]` and `refusals[]`, with `next_actions` from the `buy_evidence` alternatives and any stale
-parents; `plan check` returns line-by-line economic conformance and names the failing tolerance. An agent may draft
-cards, plans, mandates and KPIs in any world and propose a PlanOfRecord. It may not ratify, sign or release a line,
-grant itself an autonomy level, request `--tier quote --pricing quote-book` before GATE-WOOD-05, or edit a frozen
-slate without re-digesting it.
+**Agent view.** `decision card build` returns `headline`, `loo_stable`, `pricing_mode`, `var95` (or `Indeterminate` with path), `release_path`, `blocking_obligations[]`, `one_screen_summary`, `voi[]` and `refusals[]`, with `next_actions` from `buy_evidence` (`decision voi`), blocking §23 surveys, stale parents, or `effect prepare --dry-run`; `plan check` returns line-by-line economic conformance and `plan status` shows live line headroom and leases. An agent may draft cards, plans, mandates and KPIs in any world, never ratify/sign/release, request `--pricing quote-book` before `GATE-WOOD-05`, or edit a frozen slate without re-digesting.
 
```

**Hunk 4/4 — `P3B.md` §26.14 (`plan_r2.md` L5392–5395; `424` → `423` B, `-1` B):**

```diff
--- a/plan_r2.md (P3B.md §26.14)
+++ b/plan_r2.md (P3B.md §26.14)
@@ -5391,6 +5391,3 @@
 ### 26.14 What it does not claim
-A DecisionCard is not advice and carries no authority. A PlanOfRecord is a proposal until §28 ratifies it,
-and Real stays closed until OPEN-B7-1 closes (ADJ X5 r1). There is no claim that contingent
-envelopes or quote-tier recourse beat certified plans until GATE-WOOD-05, GATE-DEC-01 and BET-DEC-1 resolve. No
-company score counts a QoE-flagged item as recurring, and no after-tax claim goes beyond §25's labelled rules.
+A DecisionCard is not advice and carries no authority. A PlanOfRecord is a proposal until §28 ratifies it, and Real stays closed until OPEN-AUTH-1 closes (ADJ X5 r1). No claim asserts that contingent envelopes or quote-tier recourse beat certified plans until GATE-WOOD-05, GATE-DEC-01 and BET-DEC-1 resolve. No company score counts a QoE-flagged item as recurring, and after-tax claims stay within §25's labelled rules.
 
```

### ERGO-15 [P1] — Upgrade `fforest doctor --json` to Full `DIAGNOSE` Mega-Command Shape (`components`, `fa_bridge`, `mcp`, `mirrors`, `fallbacks_active`, `recommended_action`)

- **Owner question:** Recover from every refusal | **Skill lens:** `🩻 Doctor-Mode`, `🪄 Recommended-Action`, `🪟 Provenance-Field`, `U-6`, `MEGA-COMMAND Shape 2` (`error_pedagogy`, `self_documentation`, `agent_ergonomics`)
- **Net bytes:** `316` B → `557` B (**`+241` B**)

**Rationale.** `§25.5` (`FFOREST-REF-504 FaUnavailable`) and `§33.6` (`FFOREST-REF-269/553`) route stuck agents straight to `fforest doctor --json`, yet `§29.5` (`L6713–6715`) doesn't even include `fa_bridge`, `mcp_sidecar`, or `mirrors` in `doctor`! Nor does `doctor` follow `MEGA-COMMAND Shape 2 DIAGNOSE` (`U-6`): it lacks per-component `{state: healthy|degraded|unhealthy, since, details}`, `fallbacks_active[]`, and `recommended_action: {command, rationale, is_destructive, alternatives[]}`. Upgrading `doctor --json` gives an agent a single copy-paste remediation command for every environment, separation, mirror, FA, MCP, pin, or rider fault.

**Diff — `P4.md` §29.5 (`plan_r2.md` L6713–6715; `316` → `557` B, `+241` B):**

```diff
--- a/plan_r2.md (P4.md §29.5)
+++ b/plan_r2.md (P4.md §29.5)
@@ -6712,5 +6712,3 @@
   registries; `autonomy` explains the four worlds, the ladder and the release rule with the session's own status.
-- **`fforest doctor --json`** reports `sealer`, `separation`, `real`, pins (one asupersync id), registry parity,
-  clock anchoring and `rider`. The rider status reads `OPEN-SUB-RIDER` until the owner's decision (D-14, §30.7) is
-  recorded, then names that decision. Doctor reports the rider and never blocks on it.
+- **`fforest doctor --json [--component <name>]`** (`DIAGNOSE` mega-command) emits per-component `{state: healthy|degraded|unhealthy, details, since}` for `sealer`, `separation`, `real`, `fa_bridge` (pin/binary/reach), `mcp_sidecar` (CLI parity), `mirrors` (CAS integrity & staleness), `pins` (single asupersync id), `registries` (parity), `clock_anchor`, and `rider` (`OPEN-SUB-RIDER` until recorded, never blocks M0); plus `fallbacks_active[]` and `recommended_action: {command, rationale, is_destructive, alternatives[]}` for the highest-severity fault.
 
```

### ERGO-16 [P1] — Standardize Typed Artifact ID Prefixes Across the Entire System and Add Polymorphic `fforest explain <typed-id>`

- **Owner question:** Discover what to do next | **Skill lens:** `🆔 Stable-Handle`, `① First-Try-Inevitability`, `🔗 Cross-Verb-Reference` (`agent_intuitiveness`, `error_pedagogy`, `determinism_and_reproducibility`)
- **Net bytes:** `790` B → `1,249` B (**`+459` B**)

**Rationale.** Currently seven different subcommands explain artifacts (`claim why`, `refusal explain`, `regime explain`, `schedule explain`, `gym mark explain`, `gym detectors explain`, `card explain`), while most content-addressed handles are raw hex digests (`<digest>`). When an agent holds an ID from a prior turn and asks "why?", it must guess which of 7 namespaces owns it — and if it accidentally passes a `PlanDigest` where a `PolicyArtifact` digest is expected, it gets an opaque lookup error! Mandating self-describing typed prefixes everywhere (`C-` Claim, `LB-` Landbase, `CUT-` EvidenceCut, `COL-` RegimeColumn, `CERT-` PlanCertificate, `CARD-` DecisionCard, `POL-` PolicyArtifact, `PLAN-` PlanOfRecord, `EFF-` PreparedEffect, `OCC-` OccurrenceId, `M-` Mandate, `REC-` Receipt, `REQ-`/`OBL-`, `SLOT-`, `JOB-`, `FFOREST-REF-`) enables instant type-mismatch hints (`expected POL-…, got PLAN-…`, exit 2 `FFOREST-REF-110`) AND a single polymorphic `fforest explain <typed-id>` that routes any handle to its owning explainer in 1 try.

**Hunk 1/2 — `P4.md` §29.8 (`plan_r2.md` L6778–6783; `551` → `942` B, `+391` B):**

```diff
--- a/plan_r2.md (P4.md §29.8)
+++ b/plan_r2.md (P4.md §29.8)
@@ -6777,8 +6777,5 @@
   with a warning.
-- **`fforest claim why <claim>`** [M1] walks the provenance DAG to sources and evidence classes.
-- **`fforest whatif <plan-diff|policy-diff>`** [M1] forks a discovery world on CRN (frankenlife pattern, E099) and
-  returns a DecisionCard whose options always include "do nothing" and "buy information first", with flip margins.
-  It never runs in confirmation and never reads truth.
-- **Falsifier**: a raw-tables arm on the same budget runs the same GATE-AGENT-01 templates; if briefs add nothing,
-  they shrink to `why` and `whatif` (KILL-SURF-ERGO).
+- **Typed IDs & polymorphic `fforest explain <id>`** [M0 for `FFOREST-REF-*`/`LB-*`, M1 all]: every persisted handle carries a typed prefix (`C-`, `LB-`, `CUT-`, `COL-`, `CERT-`, `CARD-`, `POL-`, `PLAN-`, `EFF-`, `OCC-`, `M-`, `REC-`, `REQ-`, `OBL-`, `SLOT-`, `JOB-`, `FFOREST-REF-`), so wrong-kind IDs fail fast with `FFOREST-REF-110` naming expected vs supplied prefix. `fforest explain <id>` dispatches by prefix (`claim why`, `refusal explain`, `regime explain`, `schedule explain`, `decision inspect`, `effect show`, `job status` stay as domain aliases).
+- **`fforest whatif <plan-diff|policy-diff>`** [M1] forks a discovery world on CRN (E099) and returns a `DecisionCard` with do-nothing, `buy_evidence` and flip margins; never runs in confirmation or reads truth.
+- **Falsifier (`KILL-SURF-ERGO`):** raw-tables arm at equal budget runs the same `GATE-AGENT-01` templates; if briefs add nothing, they shrink to `explain` and `whatif`.
 
```

**Hunk 2/2 — `P2.md` §11.5 (`plan_r2.md` L1552–1554; `239` → `307` B, `+68` B):**

```diff
--- a/plan_r2.md (P2.md §11.5)
+++ b/plan_r2.md (P2.md §11.5)
@@ -1551,5 +1551,3 @@
 - **INV-ENV-3.** Every refusal's exit code comes from its registry row; an unknown code is a build failure.
-- **Verbs.** `fforest robot-docs refusals|exit-codes|flags` (generated); `fforest refusal explain <code>` (example,
-  `fix_cmd`, `fix_hint` and raising guard). **Gates:** GATE-REG-01 (Part 0) and GATE-ENV-01 (§29) enforce this
-  section.
+- **Verbs.** `fforest robot-docs refusals|exit-codes|flags` (generated); `fforest refusal explain <code>` (aliased by `fforest explain FFOREST-REF-nnn`; emits example, caller-eligible `fix_cmd`, `fix_hint` and raising guard). **Gates:** `GATE-REG-01` (Part 0) and `GATE-ENV-01` (§29) enforce this section.
 - **OPEN-ENV-1** A seventh flag for appraisal opinions. Owner: project owner. Deadline: M2, before §20 valuation
```

### ERGO-17 [P1] — Harden `GATE-AGENT-01` & `GATE-ENV-01` with Intent-Inference Corpus, Closed-Loop Refusal Recovery, Output-Byte Budgets, Non-TTY Purity, and Schema Determinism

- **Owner question:** Recover from every refusal | **Skill lens:** `🧪 Pin-The-Contract-Test`, `📐 Schema-Pin`, `🧾 Drift-Guard` (Axiom 17; Polish Bar #10, #11, #12; `regression_resistance`)
- **Net bytes:** `1,117` B → `1,700` B (**`+583` B**)

**Rationale.** Right now `§29.12` (`L6843–6855`) leaves five Polish-Bar regression tests unpinned: (1) `GATE-ENV-01` only checks that `fix_cmd` *parses* — never that a caller executing `fix_cmd` actually recovers without bouncing off a permission/milestone wall (which is how `REF-258`, `267`, and `414` slipped into the plan!). (2) Zero intent-inference stress corpus (`Phase 3` of the skill: naive typos `--jsno`, `fforest ls`, missing `<digest>`, wrong ID prefix, bad `FFOREST_*` env var → `0 silent_fail`, `≥ 90% useful_hint`). (3) Zero `stdout`/`stderr` purity & `NO_COLOR`/`CI`/`TERM=dumb`/non-TTY check (`Polish Bar #11`). (4) Zero byte-determinism re-run diff under `SOURCE_DATE_EPOCH` (`Polish Bar #10`) and schema-pin test on `capabilities --json` + `FMT-ENV-1` (`U-5`). (5) `GATE-AGENT-01` caps median tool calls (`≤ 2×` reference) without capping **median output bytes** (`≤ 1.5×` reference, `0` unbounded dumps > `--budget-bytes`)! Adding all five pins ergonomics forever.

**Diff — `P4.md` §29.12 (`plan_r2.md` L6843–6854; `1,117` → `1,700` B, `+583` B):**

```diff
--- a/plan_r2.md (P4.md §29.12)
+++ b/plan_r2.md (P4.md §29.12)
@@ -6842,14 +6842,9 @@
   control shared context, and uncertainty and false refusals are reported clustered by template.
-- **Efficiency and replay**: median tool calls ≤ 2× the reference; every completion replays from its receipts.
-- **Controls**: a bare-surface arm (no `next_actions`, no fixes) and a raw-tables arm; lift is reported with its
-  interval.
-- **Schedule**: per model family; CLI arm at M1, MCP arm at M3 after installation, then every release. TARGET: ≥ 2
-  families pass by M3. Runs are internal; an MCP arm on an external host follows OPEN-SUB-RIDER (D-14).
+- **Efficiency, context budget and replay:** median tool calls `≤ 2×` reference AND median response bytes `≤ 1.5×` reference (`0` read calls exceeding `--budget-bytes` without `pagination.truncated=true`); every completion replays from its receipts.
+- **Controls:** bare-surface arm (no `next_actions`, no fixes) and raw-tables arm; lift reported with CI.
+- **Schedule:** per model family; CLI arm at M1, MCP arm at M3 after installation, then every release. TARGET: `≥ 2` families pass by M3 (internal runs; external MCP host follows OPEN-SUB-RIDER, D-14).
 
-**GATE-PARITY-01 (M1 for CLI and robot-docs; M3 with MCP).** Generated surfaces equal the registry; the MCP list
-equals the non-excluded clusters. **GATE-ENV-01 (M1).** All six false flags, spelled as in §11, appear in every
-envelope schema, and every data-lane envelope carries the six provenance fields inside `epistemic`; exit 1 never
-appears under fuzzing; an Indeterminate claim exits 0 or 4; every refusal's `fix_cmd` parses against
-`registries/verbs.toml` (verb and declared flags) or is null. **KILL-SURF-ERGO**: if the full surface does not
-beat the bare arm (95% lower bound ≤ 0), strip the unearned features (briefs, hints), not the product.
+**GATE-PARITY-01 (M1 CLI/robot-docs; M3 MCP).** Generated CLI, `--help` footers, robot-docs, `capabilities` and MCP profiles equal `registries/verbs.toml` (0 drift).
+**GATE-ENV-01 (M1).** (a) Schema-pin: all 6 false flags (§11), `epistemic.decision_grade`, `provenance`, `fallbacks_active` and `world.effects_real` appear in every envelope; `capabilities --json` pinned; `robot-docs guide` `< 80` lines. (b) Stream/env determinism: `0` non-JSON or ANSI bytes on `stdout` under `NO_COLOR=1` / `CI=true` / non-TTY; `triage`/`capabilities`/`brief` byte-identical across re-runs under fixed `SOURCE_DATE_EPOCH`; exit `1` never emitted under fuzzing; exit `0`/`4`/`9` disjoint (§11.3). (c) Closed-loop refusal & intent corpus: every active `FFOREST-REF-*` `fix_cmd` parses AND is executable by its caller role & milestone without permission bounce; `≥ 50` naive-agent typo/alias/missing-ID/bad-prefix/env-var probes yield `0` `silent_fail` and `≥ 90%` `useful_hint` (`FFOREST-REF-110`).
+**KILL-SURF-ERGO:** if the full surface fails to beat the bare arm (95% LB `≤ 0`), strip unearned ergonomics (briefs, hints), not the product.
 
```

### ERGO-18 [P2] — Rewrite Worked Journeys A & B (`§3.2–3.3`) as Exact, Registry-Valid, Refusal-Recovering Agent Workflows (Fixing Incomplete Commands & D-12 Pricing Caveat)

- **Owner question:** Discover what to do next | **Skill lens:** `🎓 Onboarding-Curve`, `① First-Try-Inevitability`, `🛡 Safe-Alternative-Always` (`self_documentation`, `agent_intuitiveness`)
- **Net bytes:** `1,955` B → `2,484` B (**`+529` B**)

**Rationale.** Worked Journeys A and B (`§3.2–3.3`, `L455–476`) are the first concrete examples humans and builder agents read — yet they currently contain multiple broken/non-runnable invocations: `fforest decision card build` without flags and claiming time-stamped offers/reserved haul on FS-1 Shadow without noting `GATE-WOOD-05` (D-12); `fforest claim show` missing `<id>` (and calling `claim show` where `claim absence` is the actual verb!); `fforest plan check` missing `--plan <digest>` and `plan request-ratification` missing `fforest` and `<plan>`; omitting the `effect prepare --dry-run` → `effect execute --confirm` / exit-9 `reconcile` loop; and in Journey B (`L471–472`), omitting `--seeds`/`--budget` on `gym discover run` and skipping `--dry-run` pre-admission screening before spending `α_i`! Making Journeys A & B 100% registry-valid turns `§3` directly into executable golden seeds for `GATE-AGENT-01`.

**Diff — `P01_lead.md` §3.2–3.3 (`plan_r2.md` L455–476; `1,955` → `2,484` B, `+529` B):**

```diff
--- a/plan_r2.md (P01_lead.md §3.2–3.3)
+++ b/plan_r2.md (P01_lead.md §3.2–3.3)
@@ -454,15 +454,7 @@
 
-1. `fforest triage` returns the day's queue: 9 load tickets to reconcile, a contractor delay on tract T-114, a
-   sawtimber bid deadline in 3 days, a pine beetle report near three stands. Each item carries `next_actions` with
-   the exact command, why, and what authority it requires.
-2. Dispatch decisions (about 71 per workday at FS-1 scale, B7) run under a standing mandate for the dispatch class
-   only once that class has a registered VaR estimator; until then each is prepared as an effect and released by
-   plan-line conformance (§28).
-3. For the bid on sale S-2027-04, `fforest decision card build` compares feasible contingent policies (sell now as
-   pay-as-cut, hold, delivered sale to mill B) against time-stamped offers and reserved haul capacity, and prints
-   value, `var95` or an explicit Indeterminate with its estimator path, and what would change the ranking.
-4. The beetle report enters quarantine as an assertion; `fforest claim show` reports absence class A2 for
-   neighbouring stands (surveyed, decaying) and A0 beyond the survey extent (unknown, not absent).
-5. The agent drafts an amendment to the plan of record (salvage plus a buffer thin), runs `fforest plan check`, and
-   files `plan request-ratification`; the human sees a one-screen decision card, not the model.
+1. `fforest triage --world shadow:FS1 --json --actionable` returns the shift in one `< 1 s` call (`FMT-TRIAGE-1`): 9 load tickets to reconcile, a contractor delay on tract T-114, a bid deadline on sale S-2027-04 in 3 days, a pine beetle report near three stands, and newly minted human tokens — each carrying copy-paste `next_actions` with authority requirements.
+2. The 9 load tickets batch-import via `fforest field import - --dialect d-scale --from-stdin --ndjson` and reconcile via `fforest field reconcile --sale S-2027-01`. Dispatch (~71 loads/day) stays prepare-only until a registered tail estimator and `GATE-PROMOTE-dispatch` pass (D-13); R2 lines check headroom via `fforest plan status PLAN-…`, preview via `fforest effect prepare --class dispatch --intent - --plan-line L-04 --dry-run`, then execute via `fforest effect execute --confirm EFF-…` (an exit-9 `Unknown` send closes only via `fforest effect reconcile --occurrence OCC-… --evidence <ref>`).
+3. For S-2027-04, `fforest decision card build --tier quote --pricing fixed` (or `--pricing quote-book` only after `GATE-WOOD-05`, D-12) returns `CARD-…` with EV/CVaR, `var95` or `Indeterminate`, `release_path`, `blocking_obligations`, flip margins, `decision_grade: false` (Shadow), and `one_screen_summary` (`≤ 4 KB`).
+4. The beetle report enters quarantine as an `Assertion`; `fforest claim absence U-114 --agent spb` reports absence class A2 inside survey extent (decaying) and A0 beyond it (`not_observable`, never zero).
+5. The agent drafts a salvage+thin amendment (`fforest plan draft --from-policy POL-…`), verifies conformance (`fforest plan check --plan PLAN-…`), and files `fforest plan request-ratification PLAN-…`; the human reviews the one-screen packet (`fforest plan packet PLAN-…`), not the model.
 
@@ -470,8 +462,3 @@
 
-`fforest gym discover run --task fs1-thin --policy thin_v3.pol` gives fast diagnostics in open worlds.
-`fforest gym qualify --commit <digest> --campaign C` then submits the frozen artifact: the harness draws sealed
-worlds across the family, pairs it with the baseline slate on common random numbers, spends α_i, and returns a
-receipt: promoted / not promoted / inconclusive / ineligible, per-condition effects with intervals, and an
-attribution waterfall by lever. Each effect is conditional on the declared treatment-response family (§1.4).
-Outcomes stay sealed until the campaign closes.
+`fforest gym discover run --task fs1-thin --policy thin_v3.pol --seeds 64 --budget 10m --json` gives open-world diagnostics (`decision_grade: false`). `fforest gym qualify --commit POL-… --campaign C --dry-run` checks screening, cost at `H_max` and `α_i` with zero α spent; removing `--dry-run` (with `--wait 30s` returning a `JOB-…` handle queried via `fforest job status JOB-…`) runs sealed paired confirmation across the declared treatment-response family (§1.4) and emits `REC-…` (`promoted|not_promoted|inconclusive|ineligible`, intervals, lever attribution). Outcomes stay sealed until campaign close.
 
```

---

## 4. Companion Fixes Outside Handwritten Body (Generated Registers & Beads)

Three ergonomic bugs discovered during this audit live in `PART-REGISTERS` or generated bead rows (`§42`) rather than handwritten prose, so they are flagged here for their owners rather than diffed against generated blocks:

1. **`P3C.md` `PART-REGISTERS` (`L1176–1177`) → `?` exit codes in `Appendix I:10695–10696`:** Retired rows `FFOREST-REF-421` and `FFOREST-REF-422` omit the `| 6 |` exit column (`FFOREST-REF-421 | Retired: see FFOREST-REF-315 (P4 §28.14) | 6 | §24.5`). Adding `| 6 |` eliminates `?` from the generated refusal catalogue (`GATE-REG-01`).
2. **`planning/beads/` (`§42` `plan_r2.md:9183, 9318, 9500`) → three phantom/stale verb names in bead descriptions:**
   - `BD-212` (`L9183`): names `buy_evidence` as a next action → align with `ERGO-08` (`fforest decision voi --card <CARD-…> --measurement <obs-key>`).
   - `L9318`: invokes `fforest gym confirm` → fix to `fforest gym qualify --commit <POL-…> --campaign <c>` (`§27.19`).
   - `L9500`: invokes `fforest resolver report --lane auction --json` → fix to `fforest forecast lanes --lane auction --json` (`§10.9`) or `fforest resolver list` (`§33.7`).
3. **`registries/refusals.toml` prose-only fix columns (`§13.6`, `§14.6`, `§15.6`, `§16.6`, `§17.11`, `§18.11`, `§19.11`, `§20.10`, `§26.10`):** When authors integrate R2, every refusal row in `registries/refusals.toml` must split `fix_cmd` (caller-eligible verb template from `registries/verbs.toml`, or `null`) from `fix_hint` (prose), matching `ERGO-06` and `GATE-ENV-01`.
