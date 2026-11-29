# B3 apply pass: marching order for a lane whose decisions have landed (lead, 2026-11-29)

You elaborated your lane's beads earlier, and the lead has now decided requests that touch them. Fold the decisions
into the beads so each bead is self-contained again, then lift `open-b3` where nothing is left open. The same rules as
`MO_B3_LANE.md` apply: br only, never delete, scratch on `$BUILD_SSD/tmp/brconv/b3/<LANE>/`, `python3 -I`.

## Inputs

- `python3 -I planning/tools/b3_route.py --lane <LANE>`: pending bead changes routed to your beads (bead, req_id,
  change), from any lane's decisions.
- `planning/beads/B3_DECISIONS.md`: one `### <req_id>` entry per decided request, with the decision, reason, plan edit
  and beads changed. Read the entry for every request id that your beads cite in an `OPEN-B3` line, and for every
  route row.
- The plan parts changed. Re-read the edited text when a decision names a plan edit. Assemble the current plan with
  `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/brconv/b3/<LANE>/plan_now.md`.
- br already has the patched done_whens, titles and edges (the lead mirrored them). Do not change the acceptance prefix
  except to keep it equal to br's current done_when text.

## Per bead

1. For each decided request the bead cites:
   - remove its `OPEN-B3 <req_id>` line from Considerations;
   - add `LEAD DECISION <req_id>: <the decided content>` to Pinned specifics. State the exact values, names, fields,
     codes and owners; no pointer alone.
   - Update Scope, Interfaces, Tests and the "Added by B3" acceptance items so they match the decision. A decided
     refusal code needs its test; a decided hook needs its trait signature and its implementer.
2. Apply each route row for the bead. Add a dependency only with `br dep add … --no-auto-import --no-auto-flush --json`,
   and only when the lead has not already added it (check `br show`).
3. A request that is `answered` means the plan already said it. Write the plan's answer into the bead, citing the plan
   line in Provenance.
4. Keep `OPEN-B3` lines for requests still open (no register entry yet), and keep `open-b3` while any remain.
   Otherwise remove the label: `br update <id> --remove-label open-b3 --no-auto-import --no-auto-flush --json`.
5. Keep the description within 1.5–40 KB. Apply with `br update <id> --description-file … --acceptance-criteria …`.

## Before you finish

- `br sync --flush-only --json`.
- Run `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/<LANE>/check_apply.md`,
  and confirm that no row names your beads.
- Write `planning/beads/br_lanes/B3_APPLY_<LANE>.md` (through a Python script if the harness blocks .md writes). Give:
  - one row per bead: requests folded, route rows applied, OPEN-B3 left, label state;
  - any decision you could not apply, and why. Do not improvise a different answer; flag it for the lead.
- End with exactly: `B3 APPLY <LANE> DONE planning/beads/br_lanes/B3_APPLY_<LANE>.md`
