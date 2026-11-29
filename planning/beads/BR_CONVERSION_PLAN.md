# Converting the final plan into br beads (phases B0–B6)

Owner request (2026-11-28): once the revised plan is final, turn it into comprehensive beads with `/beads-br`,
`/beads-bv` and `/beads-workflow`, then run several polishing rounds. This file is the lead's procedure. Every lane
brief points here.

## B0. Entry gate (the plan is final)

All of these must hold, recorded in `planning/STATE.md`:

1. The R7 probe-row lanes are done and `verify_all` is clean, with `REQUIRED_OWNERSHIP = True`.
2. Validation probes R7 and R8 are written. R8 graded `Not converging`: 7/20 fresh beads passed (35%), with 3 No.
   The plan text was steady: word churn 0.015, and no section at or above 0.15. Each fresh draw finds new
   section-level seams at about the same rate (R7 and R8 differ with Fisher p = 0.75), so fix-the-sample rounds do
   not lower the population rate.
   **Owner decision (2026-11-29): sweep during beads.**
   - Round 9 (`planning/reviews/R9_RULES.md`) closes the 23 routed cross-part seams first.
   - `verify_all` must then be clean.
   - The remaining long tail is found and fixed by B3, which reads every bead. B3 uses the decision-request rule
     below, never invention.
   - There is no probe R9. B4's checks and the B5 polish rounds are the exhaustive check.
3. The root `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` is regenerated from the parts. The old root is kept in
   `planning/snapshots/`, and `planning/snapshots/plan_final.md` is frozen with its sha256 in STATE.md.
4. The owner has the agreement report (wholehearted, somewhat, disagree). The Brenner closeout files are written.

From B2 on, `planning/beads/beads.tsv` is frozen as provenance and br is the source of truth. A plan edit after B2
goes into br directly; the TSV is never regenerated over br.

## B1. Workspace

- Run `br init --prefix ff` in `~/projects/franken_forestry`. This creates `.beads/`.
- The project is not a git repo, so there is no git history to diff against. After B2 and after every round, the
  lead copies `.beads/issues.jsonl` to `planning/beads/br_rounds/<phase>.jsonl` with its sha256. Whether to
  `git init` is the owner's decision, offered at B2.
- Tools: `br` 0.7.6 and `bv`, in robot mode only. Never run bare `bv`; never delete, close or tombstone an issue
  during conversion.

## B2. Mechanical import (lead, scripted, br-only)

Run `python3 -I planning/tools/br_import.py --workspace . --idmap planning/beads/br_idmap.tsv
--scratch $BUILD_SSD/tmp/brconv/main`.

- One epic per work package (21), one task per plan bead (602), one `parent-child` edge per task to its epic, and
  one `blocks` edge per plan dependency (1,899).
- Ids read `ff-bd-nnn-<hash>`. `--external-ref` holds the plan id.
- Labels:
  - the WP;
  - the milestone (`m0`–`m4`, from the earliest milestone exit bead whose ancestors include the bead, or
    `unscheduled`);
  - `milestone-exit`, `wp-exit`, `interface` and `gate` where they apply.
- Priority comes from the milestone: M0 0, M1 1, M2 2, M3 and M4 3, unscheduled 4.
- The plan's done_when becomes the acceptance criteria verbatim. The description is a skeleton (plan title, done_when,
  cited sections, dependency titles).
- The importer checks itself. Exit 0 means every bead is present once and the blocks edges equal the TSV edges
  exactly. It is resumable after a failure.
- It was trialled on a scratch workspace on 2026-11-28 (`$BUILD_SSD/tmp/brconv/trial3`): 623 issues and
  2,502 edges in 41 minutes, with 0 missing beads and 0 lost or extra edges. On the trial, `br_check --phase B2`
  found 0 problems, the export reran `check_ancestry` and `check_edges` with 0 candidates, and
  `bv --robot-insights` showed no cycles (density 0.0049).

Then run `br dep cycles` (must be empty), `bv --robot-insights` (cycles empty) and `br lint`, and snapshot
`br_rounds/B2.jsonl`.

## B3. Elaboration: make every bead self-contained (subagent lanes, one per WP)

Goal: the owner's words, from the beads-workflow conversion prompt. Each bead is detailed enough that "we never need
to consult back to the original markdown plan document": tasks, subtasks and dependency structure, with background,
reasoning and justification, considerations, and everything our future self needs about goals and intent.

**Inputs per lane.** `python3 -I planning/tools/bead_context_pack.py --wp WP-nn` writes
`$BUILD_SSD/tmp/brconv/packs/WP-nn.md`. The pack holds:

- the WP's rows;
- the full text of every plan section, ADR, FMT, GATE, INV and refusal code its beads cite;
- the spine glossary entries they use;
- the definitions of every type they consume from other WPs, with the producing bead.

The lane reads its pack, plus `planning/PLAN_SPINE.md` and `AGENTS.md`.

**Description template.** These headings are required, in this order:

1. `## Goal`: one paragraph, the outcome in user terms.
2. `## Why this matters`: the background, and how it serves the program goal (agent-legible timberland companies,
   honest evidence classes, the owner's charter). Cite the ADR "Why".
3. `## Scope`: exactly what to build: crate and module paths, public types with every field and unit, function
   signatures, verbs with flags and exit codes, registry rows, file formats with their schema.
4. `## Interfaces`: Consumes and Produces lines, each naming the type, format or code, its producing or consuming
   bead (br id and plan id) and its §31.5 layer.
5. `## Pinned specifics`: every number, fixture, seed, tolerance, threshold and citation the work needs, quoted from
   the plan with its claim label (FACT, DESIGN, HYPOTHESIS, TARGET, OPEN or [U]).
6. `## Tests`:
   - unit tests named by module;
   - property or metamorphic tests where the plan states an invariant;
   - an e2e script (path, steps, fixtures) that logs JSON lines with fields `ts`, `bead`, `step`, `input_sha256`,
     `expected`, `observed`, `verdict` and `exit_code`, plus the command that runs it.
7. `## Acceptance`: the plan done_when verbatim, then any test acceptance the elaboration added.
8. `## Considerations`: pitfalls, rejected alternatives with reasons, invariants, refusal behaviour, and what not to
   do.
9. `## Provenance`: plan id, plan sections, ADR, FMT and GATE ids, and the plan snapshot sha256.

**Rules.**

- Use `br` only: `br update <id> --description-file`, `--acceptance-criteria` and `--add-label`, `br create` and
  `br dep add`.
- No "see §x" without the needed content quoted in the bead. A section reference is provenance, not a substitute.
- Do not drop, weaken or round any plan requirement. If the plan text is ambiguous, quote it and add an `OPEN-B3`
  line naming the question; never invent a value.
- A bead that is really two deliverables may be split:
  - Create the sub-beads with `--external-ref <plan id>.a` and `.b` and the label `split-b3`.
  - Move the dependencies onto them.
  - Turn the original into the parent. Never delete it.
- A new dependency needs a one-line reason in the bead's Considerations. Cross-WP edges still go only to exit beads
  or named interface beads.
- **Section-level gaps become decision requests (owner decision, 2026-11-29).** A lane may find that the plan does
  not pin what a bead needs. Examples are an unowned engine, format or data source, two sections that disagree, a
  type owned at a later milestone or higher layer, or a requirement whose producer is missing. When that happens:
  1. The lane writes a row in `planning/beads/br_lanes/B3_DECISIONS_<LANE>.tsv`, with header
     `req_id wp beads kind plan_lines question options recommended why`.
     - `kind` is one of `unowned`, `contradiction`, `layer`, `milestone`, `producer` or `unpinned`.
     - `req_id` is `B3D-<LANE>-nn`.
  2. It labels each affected bead `open-b3`, and adds `OPEN-B3 <req_id>` to that bead's Considerations.
  3. It finishes everything else in the bead.

  The lead resolves requests in batches, grouped by seam:
  - It writes each decision into the owning plan part.
  - It records the decision in `planning/beads/B3_DECISIONS.md`, with the req id, decision, reason, plan lines and
    the br ids changed.
  - It updates or hands back every affected bead, then removes the label.

  A lane never picks a value, an owner or a format that the plan does not state. Proposing one as `recommended` is
  expected.
- **Triage tiers (lead, 2026-11-29, after the first 73 requests).** Wave 1 showed most requests are unpinned
  implementation detail with a concrete recommended option.
  - **Tier 1, bead-local.** The kind is `unpinned`, and every bead named in the request is in the requesting lane.
    The recommended option does not change a type, format, verb, refusal code, registry row, gate or milestone that
    another WP uses. The lead accepts the recommendation in a batch, unless a review finds a conflict.
    - The register records the request as `accepted (tier 1)`, with the chosen option text.
    - The bead states it as `LEAD DECISION <req_id>` in Pinned specifics, so a future reader knows it is a decision,
      not plan text.
    - There is no plan edit: from B2 on, br is the source of truth, and the plan stays frozen as provenance.
  - **Tier 2, everything else.** This covers the other kinds (`contradiction`, `unowned`, `producer`, `layer`,
    `milestone`) and any request that touches a cross-WP interface.
    - The lead decides each one. A decision-drafting subagent may prepare it, with plan citations, against all open
      tier-2 requests of a wave; the lead reviews every draft and owns the decision.
    - The decision is written into the owning plan part, and into every affected bead in any WP.
    - The plan is re-assembled and re-verified after each batch.
  - **Who applies them.** After a lane finishes, the lead resumes that lane with its decided requests. The lane
    applies them to its beads and removes `open-b3`. Tier-2 changes to other WPs' beads go to those lanes, or to
    the lead if those lanes are done.
- After B3 the lead re-assembles the plan from the parts. It refreshes the root plan, keeping the previous root as a
  snapshot, freezes `planning/snapshots/plan_after_B3.md` (snapshots are never overwritten), and records that sha256
  in each changed bead's Provenance. The B5 rounds use the same decision-request rule.
- Lanes run in parallel, about six at a time. Each lane edits only its own WP's beads. Anything another WP must
  change goes in a handoff line in `planning/beads/br_lanes/B3_<WP>.md`.

## B4. Checks after every phase and round (lead)

`python3 -I planning/tools/br_check.py` runs four groups of checks.

**Structure.**
- Every task has all nine headings and a non-empty acceptance criteria.
- The description length is within bounds.
- There is no bare "see §" line.

**Graph.**
- `br dep cycles` is empty.
- `bv --robot-insights` shows no cycles, and its bottleneck and articulation lists are read.
- Every task has a parent epic.
- No task is orphaned without a recorded reason (no dependents and not an exit bead).

**Fidelity.**
- Every plan bead's done_when is still contained verbatim in its acceptance criteria.
- The blocks edges are a superset of the plan edges, and every removal is recorded with a reason.

**Coverage and ownership.**
- Export br to the TSV shape and rerun `check_ancestry`, `check_edges` and `check_ownership` against
  `plan_final.md`, so a type, verb or format a bead uses is still built by an ancestor.
- Every FMT, GATE, verb, refusal code and normative section in `plan_final.md` is cited by at least one bead.

Run `bv --robot-suggest`, `bv --robot-alerts` and `bv --robot-priority` and triage what they report. Snapshot
`br_rounds/<round>.jsonl`.

## B5. Polishing rounds (at least 6, until steady state)

Each round sends every lane the beads-workflow standard polish prompt verbatim:

> Reread AGENTS dot md so it's still fresh in your mind. Check over each bead super carefully-- are you sure it makes
> sense? Is it optimal? Could we change anything to make the system work better for users? If so, revise the beads.
> It's a lot easier and faster to operate in "plan space" before we start implementing these things!
>
> DO NOT OVERSIMPLIFY THINGS! DO NOT LOSE ANY FEATURES OR FUNCTIONALITY!
>
> Also, make sure that as part of these beads, we include comprehensive unit tests and e2e test scripts with great,
> detailed logging so we can be sure that everything is working perfectly after implementation. Remember to ONLY use
> the `br` tool to create and modify the beads and to add the dependencies to beads. Use ultrathink.

The prompt goes with the B3 rules and the lane's `bv --robot-*` diagnostics for its label.

**Round shape.**
- Rounds 1 and 2 are per WP.
- Rounds 3 and later alternate:
  - cross-cutting lanes: interfaces between WPs, test and e2e coverage, milestone flows (`bv --robot-plan` tracks),
    and refusal and evidence-class consistency;
  - per-WP lanes, only for WPs that still changed materially.

**Steady state.** Two consecutive rounds where:
- under 5% of tasks change materially (a word-level diff of the description above 0.05);
- no bead is added, split or merged;
- no dependency is added or removed;
- `br_check` stays clean.

The beads-workflow guide expects 6–9 rounds. If rounds flatline early, the next round runs in fresh contexts.

**Cross-model round.** After steady state, one round goes to a different model family: Codex or Gemini panes, if
quota allows. Otherwise fresh Claude agents get no prior round history. The owner may also open a fresh Claude Code
session for the beads-workflow re-establish-context and review prompts. The skill asks the operator to do that,
never to launch it from here.

## B6. Ready for implementation

- `bv --robot-plan` gives the parallel tracks, and `bv --robot-triage` the first picks.
- `br ready --json` lists the M0 entry beads.
- The lead writes `planning/beads/BR_READY.md`: counts, tracks, the steady-state evidence, open `OPEN-B3`
  questions for the owner, and residual risks.
