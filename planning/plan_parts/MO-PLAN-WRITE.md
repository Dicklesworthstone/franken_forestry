# Marching order: write one part of COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md

Root: `~/projects/franken_forestry`. You write ONE part file in `planning/plan_parts/`. The lead integrates
all parts into the final plan, so write final plan prose, not notes about the plan.

## What the plan is

FrankenForestry: a complete bottom-up simulation system and "gym" for doing and studying every aspect of timberland
management, built so AI agents can run entire timberland companies end to end (land, inventory, growth,
silviculture, harvest scheduling, procurement and sale, logging and haul, mills, markets, valuation and capital,
disturbance risk, carbon, regulation and certification, field operations, accounting), with sealed-truth worlds
that score agents honestly. Built in Rust on asupersync and the franken suite, leveraging and expanding FrankenSim
and its materials database (matdb). franken_mining's plan is the worked example of the same pattern for an
extractive industry: `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (9,496
lines; Part III §11 at line 1098 shows the subsystem style: "Decisions served, base rates", "Verdicts on method",
types, invariants, refusals, gates).

## Read first (mandatory, in this order)

1. `planning/PLAN_SPINE.md` — binding names, labels, ID families, outline (§S8), crate atlas (§S9), refusal
   blocks and exit codes (§S10), program invariants (§S11). Never contradict it; if you must, write
   `SPINE-CONFLICT:` at the top of your file with the reason and continue with the spine's choice.
2. `planning/brenner/analyses/ADJ_lead_X1-X7.md` — adjudicated rulings. **Rulings override the B-pass text.**
3. Your part's sources (table below): the Brenner passes `planning/brenner/analyses/B*.md` and their cross-exams
   `X*.md`; MOR raw passes `.mor/run-20261127T233000Z/raw/P0*.md`; `MOR_CASE.md` (header, your parts of A/B/C,
   footer with owner facts AS-01…08 and pivotal unknowns PU-1…8); `planning/idea_wizard/IDEA_WIZARD_30_5_15.md`
   (fold in the ideas mapped to your part); research digests `planning/research/R1…R6` (secondary; MOR_CASE
   records their known errors — "R5 wrong on the mining lock", "LF 2025 supersedes R6"); the owner's own documents
   `deep_research_prompt.md` and `deep-research-result-chatgpt.md` in the root (owner intent and domain survey;
   the ChatGPT result is unverified secondary material).

## Content rules

- Section template per subsystem (spine §S6): **What it owns and decisions served** (with base rates/FACTs) →
  **Verdicts on method** (table: candidate | verdict | role, citing H-B… and X… anchors) → **Decisions** (ADR-<AREA>-nn,
  each with a one-paragraph why) → **Types and interfaces** (Rust sketches, marked DESIGN; persisted types named) →
  **Invariants** (INV-<AREA>-n) and guards → **Refusals** (codes from your spine §S10 block, with exit code) →
  **Verbs** (`fforest <noun> <verb>` with key flags) → **Gates and kills** (arithmetic shown or cited; fallbacks
  pre-named) → **OPEN** (owner, deadline milestone, fail-closed default) → **What it does not claim**.
- Labels FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / [U] as in the spine. Every load-bearing FACT carries an
  anchor: `E###`, `path:line`, a command, or a URL. Never invent a citation, number, statute or URL. If you
  cannot verify something cheaply, mark it [U] or OPEN. You may run cheap read-only checks (grep, sed, git show,
  `python3 -I` on probe scripts). Sibling repos are read-only. No cargo builds. Never delete any file.
- Numbers carry units, support, basis and label. Show arithmetic for gates (or cite the probe script that
  computes it).
- Agent ergonomics is a first-class requirement: for each subsystem, say what an agent sees (verbs, envelope
  fields, refusals with fixes, `next_actions`), and what it may and may not do.
- Rename every `ffor-`/`FFOR-REF-` to `fforest-`/`FFOREST-REF-`. Use the spine's crate homes (module vs crate).
- Decisions, not essays: short paragraphs, tables for registers, bullets for lists. Wrap lines at ≤ 118 columns.
  No process history ("pass B4 said…", "the cross-exam found…") in body prose beyond the anchor tags; state the
  decision and cite the anchor.
- Use `###` for your numbered subsections (e.g. `### 17.3 Bucking and merchandising`) and `##` for section
  titles (e.g. `## 17. Woodflow: …`), exactly as numbered in spine §S8. Do not write Part headings (`#`).
- End your file with a fenced block `PART-REGISTERS` listing every new ID you defined (ADR, INV, G-, refusal codes,
  GATE, KILL, BET, OPEN, FMT, UA-) one per line as `ID | one-line meaning | section`. The lead builds the
  appendices and registers from these blocks.

## Parts

| Part id | Writer | Sections (spine §S8) | Target lines | Primary sources |
|---|---|---|---|---|
| P2 | subagent | Part II §7–§12 epistemic core | 800–1,000 | R1, mining plan Part II (lines 515–1098), B6 §measurand/absence, B7 envelope/ledger, B3 forecast lane, P02, MOR_CASE A |
| P3A | cc_2 | §13–§16 Landbase compilation, forest state/growth/inventory, silviculture and regimes, harvest scheduling + PlanCertificate | 900–1,150 | B1 §Landbase + X2, B2 (+X7 when it exists), B4 regime/schedule + X3, R2, R6 |
| P3B | cc_1 | §17–§20 woodflow, mills and conversion, wood-basket markets, valuation and capital; plus §26 DecisionCards, PlanOfRecord and the company tier | 950–1,150 | B4 + X3, B3 market conditions, B7 plan-of-record, P01, R2, R3 (mill/kiln), R4 |
| P3C | subagent | §21–§25 disturbance and risk, carbon and ecosystem markets, obligations (regulation, certification, consultation, sovereignty), field operations and the twin of record, accounting/tax and the FA bridge | 950–1,150 | B6 + X6, B7 field/effects + X5, R4 (FA forestry pack), R6, P03 |
| P4 | cc_3 | Part IV §27 gym, §28 agency and assurance, §29 agent surface | 1,050–1,250 | B3 + X1, B7 + X5, B5 gates + X4, P03, P00 (INV-P1 sealing), idea wizard #1–#6, #11 |
| P5A | subagent | Part V §30 postures/closures/pins, §31 crate atlas and scope control, §32 FrankenSim and matdb expansion (UA-FSIM-*), §34 FA bridge and upstream asks | 750–950 | B1 + X2, R3, R5, R4, P00, MOR_CASE B |
| P5B | agy_1 | Part V §33 public-data lane + Appendix E public-data catalog + Appendix F licensing and confidentiality register | 650–850 | R6, B5 + X4, MOR_CASE C (E240–E294), P02 |

When done, print exactly: `PART <id> DONE planning/plan_parts/<id>.md <line count>`.
