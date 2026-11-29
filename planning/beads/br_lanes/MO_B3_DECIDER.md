# B3 decision drafter: marching order (lead, 2026-11-29)

You draft decisions for the lead on B3 decision requests. A request is a gap that an elaboration lane found while
making a bead self-contained:
- something the frozen plan does not pin;
- two sections that disagree;
- a missing owner or producer;
- a wrong layer or milestone.

Lanes are forbidden to invent answers, so they asked. The lead owns every decision and reviews your drafts. Your
job is to make each draft so well-grounded that the lead can accept it after reading one line.

## Inputs

- Your request file(s), named in your prompt: `planning/beads/br_lanes/B3_DECISIONS_<LANE>.tsv`, with columns
  req_id, wp, beads, kind, plan_lines, question, options, recommended and why.
- The frozen plan, `planning/snapshots/plan_final.md`. Cite it as `plan:N`.
- The context packs, `$BUILD_SSD/tmp/brconv/packs2/WP-nn.md`.
- `planning/beads/beads.tsv`, `planning/beads/README.md` (the WP ranges and interface beads) and
  `planning/PLAN_SPINE.md`.
- `planning/beads/B3_DECISIONS.md`, the decisions already made. Stay consistent with them, and cite them when you
  reuse one.
- The elaborated beads, when you need them: `br show <br-id> --json --no-auto-import`, run from the project root.
  The id map is `planning/beads/br_idmap.tsv`. Read only; never write to br.

## For each request

1. Read the cited plan lines and the bead rows. Check the request is real:
   - Is it already answered somewhere in the plan? Search for it. If so, the decision is "plan already says X at
     plan:N" (scope `answered`).
   - Is it a duplicate of another request? Then the decision is "same as <req_id>".
2. Choose. Prefer, in order:
   1. what the plan already implies elsewhere;
   2. the lane's recommended option, if it is sound;
   3. the smallest option that keeps every requirement, number and fixture.

   Never weaken a requirement. Never pick an option that adds a cross-WP edge to a non-interface bead. That rule is
   in `planning/beads/README.md` and plan §41.2.
   A cross-WP need for a non-interface bead's type or API is usually met by an edge to that WP's exit bead (README
   table; S0 types come from the WP-01 exit BD-059). Classify that as `answered` unless the exit's milestone is later
   or the edge would create a cycle.
   Other drafters' proposals are in `planning/beads/br_lanes/drafts/DRAFT_*.tsv`. Where the same gap recurs, reuse
   their decision ("same as <req_id>"), or flag the disagreement in your .md.
3. Classify the scope:
   - `answered`: the plan already says it. The lane fixes its bead, with no decision content.
   - `bead-only`: the detail is read only by beads in the requesting lane or WP, even if it mentions a format the
     lane's own bead owns. The decision goes into those beads as `LEAD DECISION <req_id>`. There is no plan edit.
   - `plan+beads`: the decision resolves a contradiction between sections. It changes an owner, layer, milestone,
     interface, registry row, refusal code, gate or format field that another WP reads, or it fixes a plan error,
     such as a wrong number or a wrong cross-reference. Give the exact plan edit: the part file, an `old` text that
     occurs exactly once, and its `new` text.
     - Part ownership: P01_lead §0–6, P2 §7–12, P3A §13–16, P3B §17–20 and §26, P3C §21–25, P4 §27–29, P5A §30–32
       and §34, P5B §33 and App. E–F, P6_lead §35–39, P7_lead §40–42, PH_appendixH_lead App. H.
     - Keep each plan edit minimal.
4. List every bead the decision changes, in any WP. A changed dependency is written as `BD-x depends+ BD-y`.

## Output

Write `planning/beads/br_lanes/drafts/DRAFT_<LANE>.tsv` with columns:

```
req_id scope decision reason plan_part plan_old plan_new beads_changed
```

- **decision:** the concrete answer: the exact value, rule, owner or text. Never write "(a)"; write what (a) says.
- **reason:** one or two sentences, with `plan:N` citations.
- **plan_part, plan_old, plan_new:** empty unless the scope is `plan+beads`.
- **beads_changed:** for example `BD-030: add …; BD-040: …`.

Write it with Python's csv module, tab-delimited. Do not print it from the shell, because backticks and tabs break
shell quoting.

Then write `planning/beads/br_lanes/drafts/DRAFT_<LANE>.md`. It contains:
- the counts by scope;
- the plan+beads items, ranked by how many beads they unblock;
- any request where you overrode the lane's recommendation, with the reason;
- any you could not decide, and why. Leave those for the lead, and never guess.

## Hard rules

- Never delete any file or directory. Never run git.
- Write only `planning/beads/br_lanes/drafts/` and scratch under `$BUILD_SSD/tmp/brconv/decider/`, never
  /tmp.
- Do not edit plan parts, beads or the register; the lead applies them.
- Use `python3 -I` for scripts.
- Your final message must end with exactly `B3 DRAFT <LANE> DONE planning/beads/br_lanes/drafts/DRAFT_<LANE>.md`.

## Addendum (lead, after batches WP-04 to WP-09)

These rules come from fallout in earlier batches. The checks enforce them, and a batch that breaks one is sent back.

### The current plan, not the frozen one

Many batches have changed the plan parts since `plan_final.md` froze. Cite `plan:N` from the frozen snapshot, but
check every claim and every `old` string against the parts as they stand now. Assemble the current plan with
`python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/brconv/decider/<LANE>/plan_now.md`.

### Batch files, beside the DRAFT

Write each with Python's csv module, tab-delimited, in `planning/beads/br_lanes/drafts/`:

- `EDITS_<LANE>.tsv` (req_id, part, old, new): one row per plan edit, applied in file order. Each `old` must occur
  exactly once in the part as it stands at that moment. Keep `old` short but unique, because other drafters edit
  the same parts in parallel.
- `PATCHES_<LANE>.tsv` (id, field, old, new, reason): `field` is done_when, title, depends+ or depends-. For
  done_when and title, `old` is a substring that occurs exactly once and `new` replaces it. For depends+ and
  depends-, put the parent bead in `new` (depends+) or `old` (depends-). `reason` is `B3D <req_id>`.
- `ROUTE_<LANE>.tsv` (bead, req_id, change): one row per bead that an apply pass must update, saying what changes in
  its description.

Dry-run the batch before you report, and fix every problem it lists:
`python3 -I planning/tools/apply_b3_batch.py --batch <LANE> --drafts <DRAFT> --edits <EDITS> --patches <PATCHES>`.
Never pass `--apply`.

### Rules the checks enforce

- A done_when stays at 800 characters or fewer, for every bead you patch. BD-160, 163, 166, 167, 168, 173, 242, 471,
  472 and 473 are probed by name. Move detail into the description through a ROUTE row instead.
- Plan prose lines are 118 characters or fewer.
- A new refusal code: do not pick the number, because parallel drafters would collide. Name it `NEWCODE-<req_id>`
  in the .md, with its proposed name, exit code, table text and citing bead. The lead assigns the number and adds
  the P2 table row and the ADR-GUARD-02 range update (now 210–248 and 490–492, quoted in BD-040's done_when).
- A new registry needs an App. H.1 row (PH_appendixH_lead), a fenced schema in the owning section, and the owner
  bead's title naming it, all in the same batch.
- A new FMT id needs an App. H.2 row and an owner-bead title patch in the same batch.
- check_types reads every backticked CamelCase word as a type name. Backtick only types that are defined in a fenced
  block; write anything else as plain text.
- Naming a §31.5 crate (for example fforest-authd) in a section's prose can change that section's inferred layer.
  Name a crate only where the section already belongs to it.
- A cross-WP edge goes only to an exit bead or a README interface bead.
- Milestone closers: BD-330 (M0), BD-349 (M1), BD-348 (M2), BD-499 (M3), BD-529 (M4).

### Gates (B3D-LEAD-09)

BD-007 seeds only the gates the plan states fully. Every other gate's run bead registers its own row with
`xtask gate record <GATE> --register <row.toml>`. A malformed, duplicate or late row refuses 240 (exit 8). GateDef
has no argv. An unregistered gate stays pending until its milestone exits. Never cite the older argv rule from
B3D-WP-02b-11.

### Owner scope

Money policy, legal terms, partner data, owner-set values and value contrasts belong to the owner. Do not decide
them. List each under "Owner action" in your .md with your recommendation and what waits on it. Leave its row out of
the DRAFT unless a technical part of it can be decided on its own.
