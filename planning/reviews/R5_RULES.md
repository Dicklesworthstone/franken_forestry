# Review round 5 — rules (lead)

R3_RULES §1–§6 and R4_RULES §2–§4 still bind. This file sets round 5's scope, which differs from rounds 1–4.

## 1. Why round 5 is narrow

- Rounds 1–4 were full-chunk reviews; the planning-workflow minimum of four is met.
- Round 4 did not converge. Churn against round 3 was 0.378 by lines and 0.249 by words, against 0.266 and 0.151
  in round 3 (`STEADY_STATE_R4.md`). Most of round 4's change was correctness and self-containment work aimed at
  defects the R3 probe found, not new architecture.
- A fifth full rewrite would keep churn high and could not show convergence. Round 5 therefore fixes known
  defects only, so its churn measures how much is still wrong.
- Capacity: Claude agents are unavailable until 2026-12-04, and Codex had 36% of its weekly quota left when R4
  closed. Round 5 runs mostly on Gemini panes.

## 2. Inputs (the only work in round 5)

1. The "Routing by part" table of `VALIDATION_PROBE_R4.md`: every row is a defect to fix in its owning part.
2. Any item from `BEADS_REFRESH_R4b.md` "lead items" that needs plan text.
3. Nothing else. A fixer who sees another defect records it in their report as a candidate for a later round and
   does not fix it, unless it is a correctness error in text they are already editing.

## 3. How each fix is made

- One fixer per part, from a different model family than the probe where possible. The fixer follows
  `planning/reviews/MO/R4_INTEGRATE_COMMON.md` (re-derive numbers; self-containment over terseness; no bead edits;
  new lines ≤ 118 characters; never delete files).
- Net bytes per part ≤ +2 KB. Round 5 adds definitions the probe found missing, so a small increase is allowed;
  pay for it from duplication where possible.
- Every fix names the probe row it closes. A row that cannot be fixed from the plan alone (it needs the owner or an
  upstream repo) becomes or updates an OPEN item with an owner, a default and a due milestone.

## 4. Exit test for round 5

After the fixes and a bead refresh, a fresh probe (different seed) and the steady-state check run again.

- **Converged:** word churn < 0.05 against `plan_after_R4.md` with every section < 0.15, and the fresh bead sample
  passes at ≥ 80% (Yes or Yes-with-gaps) with no No. Then the plan is final: assemble the root
  `COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`, close out, and offer bead conversion.
- **Converging:** word churn 0.05–0.15, or the sample passes at 60–80%. One more defect-only round, same rules.
- **Not converging:** anything worse. Stop and report to the owner what keeps failing; do not loop.

These thresholds are the lead's, set before round 5 runs, not a statistical test.

## 5. Amendment after the R4 probe (lead, before any R5 fix runs)

The R4 probe (`VALIDATION_PROBE_R4.md`) passed 2 of 16 fresh beads and found the failures are population-wide, not
local. Fixing only its 25 routing rows would leave the other ~490 beads with the same defect classes, so §2's
"Nothing else" is widened as follows. The §4 exit test is unchanged.

**Why the scope changes.** The probe's five defect classes: (1) cross-bead fixes closed on one side only; (2) new
registries, formats and gate contracts with no schema; (3) layer and milestone breaks; (4) S0 types declared but
built by no WP-01 bead; (5) verbs and crates no bead registers. R4 split fixes by part and fixed beads in a later,
separate pass, which is how one-sided seams arose. R5 is organised by defect row instead, and each row's plan and
bead sides are fixed together by the same fixer.

**Inputs, replacing §2.**
1. All 25 rows of `VALIDATION_PROBE_R4.md` §9.2, with the bead details in its §4, §5, §7.3 and §7.4.
2. `planning/reviews/R5_inputs/R5_undefined_code_names.md`: 235 names used in fenced Rust code but never defined.
   The lead's type checker now scans code blocks; until R5 it scanned only backticked prose, so it reported 0.
3. The probe's §9.3 rules 1 and 2, applied to the defect class of each row across the lane's own parts.

**Lanes.** Three fixer lanes, one pane each. agy_2 ran the R4 probe and stays out of fixing, so the R5 probe runs
on a pane that fixed nothing, from the same model family as R4's for comparability.

| Lane | Pane | Rows (§9.2 rank) | Names | Main parts | New bead ids |
|---|---|---|---|---|---|
| A, delivery and gate contracts | cod_2 | 1, 2, 3, 4, 8, 9, 15, 16, 20 | 1 type | P5A, P6_lead, PH, P5B; P4 §27.20, §29; P3A §16 | BD-540–559 |
| B, core types and ids | cod_1 | 5, 6, 7, 13, 14, 18 | 181 ids, 16 types | P2, P4 §27–§28, P01_lead | BD-560–579 |
| C, domain sections | agy_1 | 10, 11, 12, 17, 19, 21, 22, 23, 24, 25 | 37 types | P3A, P3B, P3C | BD-580–599 |

**Lead decisions binding all lanes (so the lanes do not choose differently).**
- **LD-1, S0 home.** Every typed id (a name ending `Id`, `Ref`, `Idx` or `Digest`) is an S0 `fforest-core::ids`
  newtype listed once in §12.4's typed-id table with its wrapped type: `Digest32` when content-addressed, validated
  `String` when registry or serial, an unsigned integer for an `…Idx`. BD-030 builds them. S0 cross-part DTOs
  (`TimeInterval`, `CivilDate`, `PackedDamage`, `HazardShift`, `RequirementId`, `PrincipalId`, `RegimeId`,
  `ScenarioIndexRef`, `ScenarioDrawId`, `Anchor`, `Url`, `FamilyDigest`) are listed in §8.4's S0 table with their
  fields and built by a WP-01 bead (lane B picks BD-030, BD-031 or a new WP-01 bead and records which). A consumer
  bead depends on the S0 builder bead, never on an M2+ bead for an S0 type.
- **LD-2, both ends together.** A row's fix updates, in the same pass: producer and consumer structs, the §31.5
  layer edge, the App. H.1 or H.2 row, and the done_when of every bead the row names. Bead changes go in the lane's
  own `planning/beads/patches_R5_<lane>.tsv` (columns `id field old new reason`; fields `title`, `done_when` with
  `old` an exact substring or `*`, or `depends+`, `depends-`, `depends`). New beads go in the lane's own
  `planning/beads/beads_R5_<lane>.tsv` (columns `id wp title depends done_when`), inside its id range, and are
  wired under a consumer or milestone exit bead. No lane edits `lead_patches.tsv`, `beads_WP-*.tsv` or another
  lane's files.
- **LD-3, registries and formats.** Each new or repaired `registries/*.toml` or `FMT-*` has its schema (field names
  and types, in the §30.6 TOML subset or P-8 JSON), a `derive_key` domain string when it is hashed, an App. H.1
  (registry) or H.2 (format) row, and an owning bead that names it.
- **LD-4, size.** Correctness and self-containment come first (R3 rule order). Each lane's net prose growth is at
  most +12 KB, paid from duplication where it can be. The prose soft cap is 1,040,000 B for R5 (R4's was
  1,000,000 B); this deviation is recorded because R5 mainly adds missing definitions.

**Recorded deviation in R4.** MO/R4_VALIDATION_PROBE asked for a pane that did not integrate. agy_2 ran the probe
after integrating Part V (context cleared first). The probe was strict (12.5% fresh pass), so the deviation did not
inflate the result, but R5 keeps the prober out of fixing.
