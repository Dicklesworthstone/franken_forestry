# R7 sweep lane — common instructions (lead, 2026-11-28)

You are one lane of review round 7 on the Franken Forestry plan (repo `~/projects/franken_forestry`,
planning only: no git, no cargo, no code outside `planning/`). Read `planning/reviews/R7_RULES.md` in full first;
it binds. Also read `planning/reviews/MO/R5_FIX_LANE.md` (Edits, Repro and Checks rules) and
`planning/reviews/R6_RULES.md` §1–§3.

## Hard rules

- Never delete any file or directory (not even files you create). Never run `rm`, `git clean` or similar.
- Edit only your lane's part files (R7_RULES §4) and your own bead files `planning/beads/patches_R7_<LANE>.tsv` and
  `planning/beads/beads_R7_<LANE>.tsv`. Other lanes are editing other parts at the same time.
- Append to `planning/tools/check_ownership_allow.tsv` only with one Python `open(path, "a")` write per row, and only
  for a proven false positive (R7_RULES LD7-5). Never rewrite that file.
- Scratch output goes under `$BUILD_SSD/tmp/r7_<LANE>/`, never `/tmp`.
- Use Python for in-place edits (not `sed -i`). Keep lines ≤ 118 characters, never split a backtick span, keep the
  claim labels (FACT/DESIGN/HYPOTHESIS/TARGET/OPEN/[U]/DERIVATION) and register conventions.

## Procedure

1. Assemble and check: `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/r7_<LANE>/plan.md`
   then `python3 -I planning/tools/check_ownership.py --plan $BUILD_SSD/tmp/r7_<LANE>/plan.md
   --beads planning/beads --out $BUILD_SSD/tmp/r7_<LANE>/own.md`.
2. For every candidate, find its owner from section ownership (the reported plan line is only the first mention):
   P01_lead §0–6; P2 §7–12; P3A §13–16; P3B §17–20 and §26; P3C §21–25; P4 §27–29; P5A §30, §31, §32, §34; P5B §33,
   App. E, App. F; P6_lead §35–39; P7_lead §40–42; appendix parts App. D, H, I. A verb's owner is the section that
   defines the verb family; a registry's owner is the section that defines its format; a crate's owner is the
   section of its first user bead's work package.
3. Fix the candidates you own (R7_RULES LD7-1 to LD7-4). Each fix closes both ends: the governing plan text (schema
   block, layer row, typed id) and a bead done_when that the checker can see (an unlock bead naming the crate with
   unlock wording plus its CONTRACT.md and §31.5 row; a bead registering the verb keys in `registries/verbs.toml`; a
   bead whose title names the registry or FMT id). Prefer patching an existing bead (`done_when` replace, ≤ 800
   characters, keep its meaning and fixtures) over a new bead. New beads use your id range, a real WP, and depend on
   their WP's existing beads; a new bead that closes a milestone obligation must be in that milestone's ancestry
   (add `depends+` on the WP exit or milestone closer as appropriate).
4. A candidate you prove is a checker false positive gets one allow row with the refuting plan line.
5. Re-run the checker until your owned candidates are 0, then run
   `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r7_<LANE>/verify`. Your edits must
   leave no new failure in assemble, registers, xrefs, types, gen_beads, ancestry or edges. Failures owned by other
   lanes that are still editing may appear; name them in your report but do not fix them.
6. Write `planning/reviews/R7_lane_<LANE>.md` (R7_RULES §4 contents) and finish your reply with exactly one line:
   `R7 LANE <LANE> DONE planning/reviews/R7_lane_<LANE>.md`.
