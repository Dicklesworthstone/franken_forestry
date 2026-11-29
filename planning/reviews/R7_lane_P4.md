# Round 7 sweep lane — P4 (§27–§29)

Scope: `planning/plan_parts/P4.md` (§27 gym, §28 agency and assurance, §29 agent surface), bead files
`planning/beads/patches_R7_P4.tsv` and `planning/beads/beads_R7_P4.tsv` (new ids BD-810–BD-813), and nine appended
rows in `planning/tools/check_ownership_allow.tsv`. Backup: `$BUILD_SSD/tmp/r7_P4/pre/P4.md`. Edit and
bead scripts: `$BUILD_SSD/tmp/r7_P4/scripts/`. No file was deleted.

At lane start the checker reported 181 candidates. 38 have their owner in §27–§29, by App. H.1/H.2 section, verb
family definition (§29.4 names the roots `triage`, `next`, `capabilities`, `doctor`, `explain`, `robot-docs` and
`brief`) or the first user's work package (WP-07, WP-09, WP-12). Result: **29 fixed, 9 allowed, 0 remaining.**

## Candidates fixed (29)

| Rule | Subject | How |
|---|---|---|
| `crate.contract` | `fforest-authz` | BD-390 done_when: allowlist.toml and layers.toml (K0) rows, `fforest-authz/CONTRACT.md` with the nine §31.6 headings |
| `crate.unlock-late` | `fforest-authd` | BD-002 and BD-004 named the M2 bins in a clause the checker read as an M0 use; they now sit in the M0 rejection clause ("refuse 523 before their M2 unlock") |
| `crate.contract` | `fforest-authd` | BD-393 done_when: allowlist, layers.toml (S1, own OS user), `fforest-authd/CONTRACT.md` |
| `crate.unlock-late` | `fforest-mcp` | same BD-002/BD-004 rewording |
| `crate.contract` | `fforest-mcp` | BD-405 done_when: allowlist, layers.toml (U, own closure), `fforest-mcp/CONTRACT.md` |
| `crate.unlock`, `crate.contract` | `fforest-score` | BD-399 (its only user) unlocks it: allowlist, layers.toml (E), `fforest-score/CONTRACT.md` |
| `crate.unlock`, `crate.contract` | `fforest-effects` | §28.1 and the WP-12 row put it in §28. New BD-812 (WP-12, M2) unlocks it, following BD-581's pattern; BD-394, the first bead that reserves, gains `depends+` BD-812 |
| `verb.unregistered-family` | `job *` | No bead implemented §29.7 jobs. New BD-810 (WP-09, M1) implements and registers `job list\|status\|result\|cancel`; BD-329 `depends+`; BD-245 covers the gym-only cancel (Withdrawn, index spent) |
| `verb.unregistered-family` | `brief *` | BD-310 registers `brief stand\|tract\|basket\|portfolio\|plan\|sale` (done_when tightened to 793 chars) |
| `verb.unregistered-family` | `robot-docs *` | BD-308 registers all eight topics, including the four §11.5 first-mentions |
| `registry.schema` | `registries/verbs.toml` | §29.4 untyped field list replaced by a typed `toml` block (P4.md:1643); semantics kept in prose |
| `registry.schema` | `registries/sod_policy.toml` | §28.9 `toml` block (P4.md:1284) typing `evidence` and `worlds`, which the prose left untyped |
| `registry.schema` | FMT-TRANSCRIPT-1 | §27.4 `TranscriptEntry` (Opened, Admitted, Finalized, Closed) and `TranscriptHead` (P4.md:186), from §27.7's chain; BD-230 goldens |
| `registry.schema` | FMT-REALELIG-1 | caption comment on `EligibilityDecision` (P4.md:1032); duplicate prose clause removed |
| `registry.schema` | FMT-SCORECARD-1 | §28.10 `Scorecard`, `ScoreCounts`, `TierSwitch`, `VarianceTree` (P4.md:1298); BD-399 goldens |
| `registry.owner` | FMT-CREQ-1, FMT-RECEIPT-1, FMT-WORLDSPEC-1, FMT-TRANSCRIPT-1, `registries/tasks.toml` (FMT-TASK-1) | BD-230 title spelled them `FMT-POLICY-1/CREQ-1/…`, which matches no id; it now spells each in full and adds FMT-TASK-1 |
| `registry.owner` | `registries/truth_families.toml`, FMT-SEALED-CLASS-1 | BD-235 title names FMT-TRUTHFAM-1 and FMT-SEALED-CLASS-1 |
| `registry.owner` | `registries/attacks.toml` | BD-086 title (its done_when already owned FMT-ATTACK-1) |
| `registry.owner` | FMT-REVIEW-1 | BD-407 title |
| `registry.owner` | FMT-BRIEF-1 | BD-310 title |
| `registry.owner` | FMT-RATIFY-1 | New BD-813 (WP-01, M0, under BD-059) owns the S0 `Ratification`/`PlanLineRef` wire. Naming BD-390 instead exposed a real gap: BD-222 (WP-06) tests a binding to that S0 type with no path to WP-12. BD-813 is an ancestor of both, following BD-734 (the R6 S0 eligibility wire). BD-813 also freezes the `HumanRoot`/`AnchoredTime` DTOs that Ratification embeds, so BD-734 (whose `expires_at` is an `AnchoredTime`) gains `depends+` BD-813 |
| `layer.field` | `Charter.kpis: KpiDef` | K0 `KpiRef { key: String, def: Digest32 }` (P4.md:1271) replaces the K2 `KpiDef`, and E resolves it; BD-398 states it |

## Candidates allowed (9)

| Subject | Reason (allow-file row) |
|---|---|
| `registries/baselines.toml#schema` | LD7-3 typed prose, P4.md:352 (every `[[baseline]]` field typed) |
| `registries/truth_families.toml#schema` | LD7-3 typed prose, P4.md:266 (family and nested member/condition/sealed fields typed) |
| `registries/signature_acts.toml#schema` | LD7-3 typed prose, P4.md:1162 |
| `registries/attacks.toml#schema` | LD7-3 typed prose, P4.md:785 (all strings) |
| `triage *`, `next *`, `capabilities *` | LD7-5: `check_verb` records a registration only for keys with a sub (`if k[1]`), so a bare verb can never pass. I proved this on a scratch copy of the beads, where a registering sentence still left them flagged. BD-307 registers them |
| `doctor *` | same; BD-309 registers it |
| `explain *` | same; no bead implemented `fforest explain` at all, so new BD-811 (WP-09, M1) implements and registers it |

Recommendation for the lead: have `check_verb` accept a registration sentence naming a bare `fforest <verb>`. The
five bare-verb allow rows can then be dropped.

## Sweep fixes beyond the checker (LD7-2, same class)

- `world list|show`: BD-307 (M1) implements them, but only BD-404 (M2) registered them. BD-307 now registers them.
- §28.15 M1 rows `world open`, `effect prepare|show|status`, `world score`: BD-246 (M1) implements them, but only
  BD-404 (M2) registered them. BD-246 now registers them.

## Found, not changed (lead decision)

- The bracket is the allowlist milestone (§27.19), but these [M0] tags come before BD-301, the M1 generator, and
  `xtask check-verbs` rejects hand-written verbs. So no M0 bead can deliver: §27.19 `gym tasks`,
  `gym world describe` and `gym policy check|compile`; §28.15 `world list|show` and `doctor`; §29.8 `explain`
  "[M0 codes/`LB-`]". They now register at M1 (BD-245, BD-307, BD-309, BD-811). Either retag them [M1], or give
  them an M0 path under P5's ADR-SCOPE-02.
- §28.15 [M1] `effect list` and `effect revoke`: no M1 bead implements them; BD-404 registers them at M2.

## Handed to other lanes

| Candidate | Owner | Status at lane end |
|---|---|---|
| `decision card\|inspect\|kpi\|voi`, `plan check\|diff\|draft\|list\|packet\|show\|status` | P3B (§26.11) | open; BD-404 (P4) uses `plan status` at M2 |
| FMT-DECCARD-1#owner | P3B (§26.4) | open |
| FMT-GATEREC-1#owner (first mention §28.16) | lead, P6_lead §36.1 | open |
| FMT-ORACLE-1#owner | lead, P6_lead §35.2 | open |
| FMT-ADVCASE-1#schema (BD-735 is P4's R6 bead) | lead, P6_lead §35.5 | cleared by the lead |
| FMT-GATEADD-1, `registries/gates.toml` | lead, P6_lead §36.1 | cleared by the lead |
| `registries/claim_ceiling.toml#schema` (BD-315 is in WP-09) | lead, P7_lead §40.1 | open |
| `registries/capabilities.toml` | lead (§5.3) | cleared |
| FMT-RECOVERY-1#schema, `registries/kernels.toml`, `registries/noclaim_allowlist.toml` | P2 (§12.4, §11.5) | cleared |
| `fforest-fsim-worker#unlock-late` / `#contract` | P5 | unlock-late cleared by the BD-002/BD-004 rewording; contract open |

Notes for other lanes: P4 registered `robot-docs` (all eight keys, BD-308) and `explain` (BD-811), so P2 should
not register them again. P2's R7 patches to BD-311 and BD-401 (beads in §29.8 and §28.12) do not overlap mine.

## R5 probe rows

No R5 §9.2 row routed to P4 is still open. R6 closed rows 2, 6, 7, 13, 15 and 19 (R6_register_P4). For row 13
(FMT-TRUTHFAM-1), this round adds the owner title (BD-235) and records the typed schema.

## Checks

Final run: `$BUILD_SSD/tmp/r7_P4/verify/`.

| Check | Result |
|---|---|
| assemble `--out` / `--check`, gen_registers | problems=0 |
| check_xrefs | 0 problems |
| repro scripts (r4–r6, Appendix D) | all `drift=0`; this lane adds no derived numbers (schema example values are copied from §27.18 and §29.7), so it has no repro script |
| check_types | 0 undefined |
| gen_beads | 592 beads, 1,841 edges, 0 cycles, 0 warnings |
| check_ancestry / check_edges | 0 / 0. Mid-run I created two and fixed them: BD-222 → FMT-RATIFY-1 (fixed by BD-813) and a BD-246 layer edge (FMT-VERBS-1 dropped from its text) |
| check_ownership | 82 whole plan (181 at lane start; other lanes still landing); 0 with an owner in §27–§29 |
| VERIFY | clean |
| Editing | every touched done_when ≤ 800 (max 797, BD-393); P4.md lines ≤ 118; no backtick span split |

## Net bytes

| File | Delta |
|---|---:|
| `plan_parts/P4.md` (prose) | **+3,138 B** of +12,000 |
| `beads/patches_R7_P4.tsv` (new; 25 patches on 21 beads) | 6,027 B, bead source |
| `beads/beads_R7_P4.tsv` (new; BD-810–BD-813) | 2,529 B, bead source |
| `tools/check_ownership_allow.tsv` | +9 rows |
