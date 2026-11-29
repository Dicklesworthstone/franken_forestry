# Review round 7 — deterministic structural sweep (lead, 2026-11-28)

R6_RULES §1–§3 still bind (rule order: correctness > self-containment > justification > size). R5_FIX_LANE's
Edits, Repro and Checks rules apply. R7 starts per part as soon as that part's R6 lane is done.

## 1. Why this round exists

The R5 validation probe (`planning/reviews/VALIDATION_PROBE_R5.md`) found 17 of 20 fresh beads failing while every
automated checker exited clean. Its diagnosis (§9.1) was that four structural defect classes are invisible to those
checkers, so another round of patching sampled rows would leave the next random sample near 15–30% passing. R6 added
`planning/tools/check_ownership.py`, which makes the four classes visible over all beads:

| Class | Rule ids | What it checks |
|---|---|---|
| crate | `crate.unlock`, `crate.contract`, `crate.layer` | every crate and bin target has an unlock bead no later than its first user, a CONTRACT.md owner and a §31.5 layer row |
| verb | `verb.unregistered`, `verb.unregistered-family`, `verb.early` | every `fforest` verb has a bead registering it in `registries/verbs.toml`, at the milestone of its kernel, not before |
| registry | `registry.schema`, `registry.owner` | every App. H registry and FMT format has a schema in the plan and an owning bead |
| layer | `layer.field` | no struct field embeds a type defined only in a higher §31.5 layer |

R7 sweeps those classes to zero over the whole plan and closes the R5 probe's routing rows that R6 did not fix. It
does not reopen external-review items except where the sweep touches them.

## 2. Inputs

- `python3 -I planning/tools/check_ownership.py --plan <assembled plan> --beads planning/beads --out <report>`. The
  R6 baseline was 178 candidates (crate 21, verb 39, registry 95, layer 23). Its plan line is the first mention, not
  necessarily the owner: the lane decides the owner from the plan's section ownership.
- `VALIDATION_PROBE_R5.md` §9.2 rows not yet closed. Check each lane's R6 register first: P4 closed rows 2 (its seam),
  6, 7 (its seam), 13, 15 and 19; the P3B-PROBE task covers 8, 12, 26 and 28; the P3AC lane covers 22.

## 3. Lead decisions binding all lanes

- **LD7-1, crate unlocks.** Each milestone crate wave (§31.8, §40.4 ADR-SCOPE-02) has one unlock bead per crate, in
  the work package of its first user, landing no later than that user. It writes the allowlist row, the crate's
  CONTRACT.md (§31.6) and its §31.5 `layers.toml` row. Its done_when names all three, so the checker sees them.
- **LD7-2, verb registration.** A verb family is registered in `registries/verbs.toml` by the bead that implements the
  family's first leaf, at that bead's milestone. A bead never registers a verb whose kernel lands later.
- **LD7-3, registry schemas.** A schema is a fenced `toml` block naming every table and typed field, or a field table
  (name | type | meaning | required), in the owner section; App. H.1/H.2 point to it. An untyped prose field list
  is not a schema (16 of the 17 prose `[[table]]` lists the checker flagged name fields without types). A prose
  `[[table]]` list giving every field its type, as FMT-UNITS-1 does, counts; record it as an allow row citing the
  line. Byte formats (FMT-ANCHOR-1, FMT-LB-1, FMT-CAS-1 and the like) satisfy this with their byte-layout table.
- **LD7-4, layers.** A field whose type lives in a higher layer becomes a typed id or digest reference defined in the
  lower layer, or the type moves down to the lowest layer that uses it. Never embed a higher-layer type. State the
  end of each S0 block explicitly when a section mixes S0 and higher-layer items, so the checker does not read the
  rest of the section as S0 (the known §20.8 false positive).
- **LD7-5, false positives.** A candidate the lane proves is a false positive of the checker's heuristic goes in
  `planning/tools/check_ownership_allow.tsv` with the reason and the plan line that refutes it. The lead reviews
  every allow row; an allow row that hides a real defect is reverted.
- **LD7-6, size.** Net prose growth per lane at most +12 KB. Prefer tightening existing text; R7 is mostly bead
  done_when and schema blocks.

## 4. Lanes

One lane per part file group, so no two lanes edit the same file: P2 (`P2.md`), P3A (`P3A.md`), P3B (`P3B.md`, §26
in it), P3C (`P3C.md`), P4 (`P4.md`), P5 (`P5A.md`, `P5B.md`), lead (`P01_lead.md`, `P6_lead.md`, `P7_lead.md`,
appendix parts). A candidate whose owner is another part is listed in the lane report for that part's lane, not fixed.
Bead changes go in `planning/beads/patches_R7_<lane>.tsv` and new beads in `beads_R7_<lane>.tsv`. New-id ranges:
P2 BD-770–779, P3A BD-780–789, P3B BD-790–799, P3C BD-800–809, P4 BD-810–819, P5 BD-820–829, lead BD-830–839.

Each lane reports in `planning/reviews/R7_lane_<lane>.md`: candidates fixed (rule id, subject, how), candidates
allowed (with reason), candidates handed to another lane, probe rows closed, checks table, net bytes.

## 5. Exit for R7

`check_ownership.py` reports 0 candidates outside reviewed allow rows; `verify_all.py` is clean with
`REQUIRED_OWNERSHIP = True`; every remaining R5 probe row is closed or recorded with a reason. Then a bead refresh, a
fresh validation probe (seed differs from R5's) on the post-R7 plan, and the steady-state check against
`plan_after_R5.md` (the last probed plan). R5_RULES §4 judges convergence on that probe.
