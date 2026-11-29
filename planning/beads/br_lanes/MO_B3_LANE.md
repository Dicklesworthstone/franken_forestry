# B3 elaboration lane: marching order (lead, 2026-11-29)

You are the B3 lane **<LANE>**: work package(s) <WP>, beads <BEADS> (from `planning/beads/br_lanes/B3_SCHEDULE.tsv`).
A WP split into lanes `a` and `b` shares its context pack; edit only the beads listed for your lane. The project is a
planning-only workspace at ~/projects/franken_forestry: FrankenForestry, a timberland simulation and
AI-agent gym. There is no code; never run cargo.

The plan is being converted into br beads. The mechanical import (B2) has already created one br task per plan bead.
Each task currently has a skeleton description and the plan done_when as its acceptance criteria. Your job is to
make every one of your WP's tasks fully self-contained.

## The owner's words (beads-workflow conversion prompt)

> OK so now read ALL of [YOUR_PLAN_FILE].md; please take ALL of that and elaborate on it and use it to create a
> comprehensive and granular set of beads for all this with tasks, subtasks, and dependency structure overlaid, with
> detailed comments so that the whole thing is totally self-contained and self-documenting (including relevant
> background, reasoning/justification, considerations, etc.-- anything we'd want our "future self" to know about the
> goals and intentions and thought process and how it serves the over-arching goals of the project.). The beads
> should be so detailed that we never need to consult back to the original markdown plan document. Remember to ONLY
> use the `br` tool to create and modify the beads and add the dependencies. Use ultrathink.

## Read first

1. `~/projects/AGENTS.md`: the machine rules. RULE 1 (never delete) and the scratch-disk rule bind
   you.
2. `planning/beads/BR_CONVERSION_PLAN.md` §B3 and §B4. They give the nine-heading template, the rules, and the
   section-gap decision-request rule.
3. `planning/PLAN_SPINE.md`: the glossary and the program-level goals.
4. Your context pack, `$BUILD_SSD/tmp/brconv/packs2/<WP>.md`. It holds your rows and their neighbours, the
   full cited sections, the definitions of every id, type and verb your beads use, and the unresolved items. It is
   built from the frozen `planning/snapshots/plan_final.md`.
5. Rows for your WP in `planning/beads/br_lanes/idrefs.tsv`. These are done_when texts that name a descendant bead.
   A `producer?` row is probably an inverted edge. Fix it within your WP, or file a decision request.
6. `planning/beads/br_idmap.tsv`, which maps plan ids (`BD-nnn`) to br ids (`ff-bd-nnn-xxxx`).
7. Accepted decisions change the plan parts after the freeze. Where `planning/beads/B3_DECISIONS.md` records a plan
   edit, the current text wins over plan_final.md. Assemble it with
   `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/brconv/b3/<LANE>/plan_now.md`.
8. The machine caps concurrent agents. Use at most 2 parallel sub-agents.

7. Decided changes for your beads: run `python3 -I planning/tools/b3_route.py --lane <LANE>`. It lists pending
   rows (bead, req_id, change) from decisions the lead has already accepted. Fold each change into the bead.
   - For a request id in the list, read its `### <req_id>` entry in `planning/beads/B3_DECISIONS.md` and state the
     decision in Pinned specifics as `LEAD DECISION <req_id>: …`, with the exact decided content.
   - Never file a request for a gap that is already decided.
   - br's acceptance already holds any patched done_when. Keep it as the verbatim prefix.

## Procedure, per bead

1. Run `br show <br-id> --json --no-auto-import` to read the bead.
2. Write its description to `$BUILD_SSD/tmp/brconv/b3/<LANE>/<plan-id>.md`, using the nine headings in
   order: Goal, Why this matters, Scope, Interfaces, Pinned specifics, Tests, Acceptance, Considerations, Provenance.
   - **Scope** names crate and module paths, public types with every field and unit, function signatures, verbs
     with flags and exit codes, registry rows and file formats.
   - **Pinned specifics** quotes every number, fixture, seed, tolerance and threshold, each with its claim label.
   - **Tests** gives unit tests by module, property or metamorphic tests where the plan states an invariant, and an
     e2e script. The script logs JSON lines with `ts`, `bead`, `step`, `input_sha256`, `expected`, `observed`,
     `verdict` and `exit_code`, and the bead states the command that runs it.
   - **Acceptance** starts with the plan done_when verbatim.
   - **Provenance** gives the plan id, sections, ADR, FMT and GATE ids, and the `plan_final.md` sha256.
3. Apply it:
   ```
   br update <br-id> --description-file <file> --acceptance-criteria "<done_when verbatim + added acceptance>" \
     --add-label b3 --no-auto-import --no-auto-flush --json
   ```
   Pass the acceptance text through a file or an argument list from a script, never through shell interpolation.
   Backticks inside double quotes run as commands.
4. Edges:
   - A dependency the plan implies but the DAG lacks:
     `br dep add <child> <parent> --no-auto-import --no-auto-flush --json`. Give a one-line reason in
     Considerations.
   - Cross-WP edges only to exit beads or to the named interface beads in `planning/beads/README.md`. Anything else
     cross-WP is a handoff.
   - If your bead needs a type, codec or API from another WP's non-interface bead, the default is an edge to that WP's
     exit bead. For example, S0 types come from the WP-01 exit BD-059. That edge is allowed and needs no request.
     File a request only when:
     - the exit's milestone is later than your bead's;
     - the edge would create a cycle (check with `br dep cycles`);
     - your bead must ship before that WP freezes.
   - Never remove a plan edge. If one looks wrong, file a decision request.
5. Splits: only when a bead is really two deliverables. Create sub-beads with `--external-ref <plan-id>.a` and `.b`
   and the label `split-b3`, move the dependencies onto them, and keep the original as their parent. Never delete,
   close or tombstone anything.

## Section-level gaps: never invent

Some gaps you cannot close from your pack:
- the plan does not pin a value, owner, format, engine or data source the bead needs;
- two sections disagree;
- a type is owned at a later milestone or a higher layer;
- a requirement has no producer.

For each one:
1. Append a row to `planning/beads/br_lanes/B3_DECISIONS_<LANE>.tsv`. Create the file with this header row first:
   `req_id wp beads kind plan_lines question options recommended why`.
   - `kind` is one of `unowned`, `contradiction`, `layer`, `milestone`, `producer` or `unpinned`.
   - `req_id` is `B3D-<LANE>-nn`.
2. Add `OPEN-B3 <req_id>` to the bead's Considerations and the label `open-b3`.
3. Finish the rest of the bead.

Recommending an answer is expected. Writing it into the bead as if the plan said it is the one thing you must not do.

## Hard rules

- Use only `br` to change beads. Run every call with `--no-auto-import --no-auto-flush`; the lead runs
  `br sync --flush-only`.
- If a call fails on a lock, wait and retry. Other lanes are writing at the same time.
- Never delete any file, directory or issue. Never run git.
- Edit only your WP's beads, your scratch directory, your decisions TSV and your report.
- Scratch goes only under `$BUILD_SSD/tmp/brconv/b3/<LANE>/`, never /tmp. Use `python3 -I` for scripts.
- Do not drop, weaken or round any plan requirement.
- No "see §x" without the content quoted. A section reference is provenance only.

## Before you finish

Run `br sync --flush-only --json`. br_check reads `.beads/issues.jsonl`, which your `--no-auto-flush` calls leave
stale until a flush. Then run:

```
python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/<LANE>/check.md
```

It checks the whole workspace. Read only the rows that name your WP's plan or br ids, and fix every structure and
fidelity problem on your beads. Problems on other WPs' beads still in progress are expected.

Write `planning/beads/br_lanes/B3_<LANE>.md`. It contains:
- one row per bead: br id, plan id, description bytes, tests named, edges added, splits and OPEN-B3 ids;
- a Handoffs section, one line per request to another WP or to the lead;
- the br_check result.

Your final message must end with exactly:
`B3 LANE <LANE> DONE planning/beads/br_lanes/B3_<LANE>.md`
