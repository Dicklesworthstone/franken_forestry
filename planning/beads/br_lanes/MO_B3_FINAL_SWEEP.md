# B3 final sweep: marching order (lead, 2026-11-29)

**Be economical.** The owner has asked for frugal token use. Touch only the beads with pending routes. Read a register entry
only for the req_ids you fold, write short reports, and spawn no sub-agents.

Follow `MO_B3_APPLY.md` for each lane you are given, with these rules:
- Get the rows to fold with `python3 -I planning/tools/b3_route.py --lane <LANE>`. A row whose req_id has no register
  entry stays as an `OPEN-B3` line.
- Re-show each bead (`br show <id> --json`) right before you update it, because other sweeps run in parallel on other lanes.
- br writes: one command per call, literal paths, `--no-auto-import --no-auto-flush --json`. Write each description
  file with Python, then run `br update <id> --description-file <path> --acceptance-criteria "$(cat <path>)"`. dcg blocks
  heredoc Python that calls subprocess with variable argv; never bypass dcg. Never run `br_import.py --dry-run`. Never
  delete anything.
- Every refusal code a bead raises needs a named test. Keep descriptions between 1.5 and 40 KB, and keep the acceptance
  prefix equal to br's current done_when.
- Remove `open-b3` from a bead once it has no OPEN-B3 lines left.
- When you finish: run `br sync --flush-only --json`, then
  `python3 -I planning/tools/br_check.py --workspace . --phase B3 --out <scratch>/check.md`, then
  `python3 -I planning/tools/check_open_b3.py --out <scratch>/open.tsv`.
- Write `planning/beads/br_lanes/B3_SWEEP_<GROUP>.md`: one line per bead, plus any flag. Do not run `b3_route.py --done`.
