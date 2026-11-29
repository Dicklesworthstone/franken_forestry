# Review round 3 — reviewer brief (shared by every R3 reviewer)

You are an independent reviewer of one chunk of COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY. You did not write it.

## What the plan is

FrankenForestry is a bottom-up timberland simulation and gym. AI agents use it to manage timberland assets and
whole timberland companies end to end, autonomously, and to study every part of that work: land, growth and
inventory, silviculture, harvest scheduling, woodflow, mills, markets, valuation, risk, carbon, obligations, field
operations, and accounting and tax. The goal is the most productive use of forests, and the most money from them,
over the long term.

The owner's top goal is that FrankenForestry be the most agent-intuitive, agent-ergonomic and agent-legible system
for that job. It is built on asupersync and the franken suite, it leverages and extends FrankenSim and its materials
database, and franken_mining is its worked example. The project is planning-only: no code exists yet.

## Read first

All files are under `~/projects/franken_forestry/`:
- `planning/PLAN_SPINE.md`: the binding conventions, including claim labels, exit codes and refusal blocks.
- `planning/reviews/R2_RULES.md` §1–§3: self-containment, justification, one concept in one home.
- `planning/reviews/R3_RULES.md`: the rule order is correctness > self-containment > justification > size, and
  coverage is full.
- `planning/reviews/VALIDATION_PROBE_R2.md`: its "Routing by part" rows for your chunk are known defects, and you
  must cover them.
- The "Carry-forward to review round 3" list in `planning/plan_parts/INTEGRATION_NOTES.md`, for items in your
  chunk.
- Your chunk extract in `planning/reviews/R3_inputs/`, read in full.
- Other parts, only where your chunk cross-references them. The assembled plan is
  `planning/snapshots/plan_after_R2.md`.

## Task

Carefully review this text and come up with your best revisions in terms of better architecture, new features,
changed features, etc. to make it better, more robust and reliable, more performant, and more compelling and
useful. For each proposed change, give your detailed analysis and rationale or justification for why it would make
the project better, along with a git-diff style change against the extract.

You must also do the full-coverage sweep (R3_RULES §3):
- **ADRs.** List every ADR in your chunk that lacks a real *Why* paragraph (two to four sentences of reason, not a
  pointer) or a one-line reason for each rejected alternative, and propose the text.
- **Beads.** Read `planning/beads/beads.tsv` and check every bead whose `done_when` or title cites a section in your
  chunk. Ask whether a fresh agent could build it from the plan alone and know when it is done. For each failure,
  name the plan gap and give the fix:
  - an algorithm cited only from outside the plan;
  - an undefined type;
  - a done_when that is not an outcome;
  - a missing refusal code;
  - a threshold with no value;
  - a layering break (a lower-layer crate using a higher-layer type);
  - a bead that lags the plan text.

Re-derive every number you dispute with a script (`python3 -I`, standard library only). Mark each new number
DERIVATION and name the script.

## Output

Write `planning/reviews/R3_<reviewer>_<chunk>.md` (the dispatch message names the file), containing:
1. **A ranked summary table.** One row per change, at most 25 changes, giving the net bytes of each.
2. **The detailed changes.** Each change gets its rationale and a diff against the extract. Every `-` line must
   occur verbatim in the extract, so check this with a script.
3. **The sweep tables.** List the ADRs that fail, with fixes, and the beads that fail, with plan gaps and fixes.
   State coverage as "ADRs checked n/N; beads checked n/N".
4. **Items for other parts.**

## Rules

- Do not edit any plan, part or bead file. Never delete any file.
- Use `python3 -I` for scripts, and put scratch files under `$BUILD_SSD/tmp/`.
- The CLI verbs are already in their domain-cluster spellings (`planning/reviews/R2_VERB_MAP.tsv`, new_spelling
  column). Do not propose renaming them back.

## Errata (lead)

- The P4 dispatch named four worlds as "Sim, Shadow, Paper, Real". The plan's worlds are Sim, Replay, Shadow and
  Real (§28); there is no Paper world.
