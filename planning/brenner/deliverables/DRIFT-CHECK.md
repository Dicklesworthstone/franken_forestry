DRIFT VERDICT: divergent-regression

# DRIFT-CHECK: RS-20261127-how-should-frankenforestry-be

- **Auditor:** a fresh general-purpose agent (Claude Opus 5.5, `cc` family), dispatched by the lead through the Agent
  tool. It is not a swarm pane, so AP-O11 is satisfied. It is the same model family as the lead and as 5 of the 7
  B passes; see the ∿ note in §1.2.
- **Audited:** 2026-11-29T04:17Z, from MO-10-drift-check.md, DRIFT-RUBRIC.md, OPERATORS.md and PHASES.md.
- **Scope:** methodology only. For `intake/question_of_record.md` I read only the section headings. I formed no opinion
  on the domain answer.
- **Counts:** 0 improvements credited, 22 regressions (11 operator, 11 phase, marching-order or invariant), 4
  uncredited improvement candidates. 5 lessons were appended to `references/CROSS-SESSION-DRIFT-CATALOG.md`.

**Inputs the rubric requires, and what existed**

| Input | State |
|---|---|
| `phase0_scope_decision.md` | present (roster, coordination, fallbacks, roster-change log) |
| `phase_*_complete.flag` | **none** for phases 1–9 |
| `session-logs/round-*.md`, `dispatch-*.log` | **none** (`session-logs/` holds only an empty `ntm-pipeline-runs/`) |
| `RESUME.md`, `HANDBACK.md` (+ `H_LEDGER.md`) | present, written 2026-11-29 04:03–04:06Z |
| `br list --json` | 45 beads (Q-001 + 44 H), **all closed**; 0 EV, C, T, DEBATE, assumption, anomaly or audit-finding beads |
| git history / ntm checkpoint | **no commits**; no checkpoint |

All timing comes from file birth and modify times (`stat`, converted to UTC) and from bead `created_at` and
`closed_at`. The hand-written times in `phase0_scope_decision.md` and `planning/STATE.md` disagree with those times by
−28 to +39 min:

- STATE says "~00:25Z squad spawned … B1–B5 dispatched", but the first pass bead was created at 23:57:22Z.
- STATE says "~00:50Z dispatched X1–X4", but `MO-X-cross-exam.md` was born at 01:29:35Z.

## Summary

The session produced a complete, well-cited answer quickly. Phases 1–6 took 2 h 32 min, from 23:51Z to 02:23Z. Every
hypothesis was attacked twice: once refuter-first inside its own pass, then by another model family in X1–X7.

It reached that answer by a hand-built procedure copied from the same-day franken_chemistry session, not by the
canonical phase and marching-order structure. The session records cite no Brenner `§`-anchor anywhere (0 hits in
`intake/`, `analyses/`, `distillations/`, `deliverables/` and `.brenner_workspace/`). No deviation therefore passes
Replacement Test item 1.

Four of the 15 operators never fired (𝓛, ΔE, ∿, ⊙). Seven fired only in part. Phase 7 was replaced by a plan-review
pipeline that measures a different object and had not converged when Phases 8–10 began. The bead ledger did not
carry decisions in canonical form until closeout, about 26 h after the last ruling. Even then the decisions went into
labels, not `state:` or `refuted_by:`.

The bead-invariant script reports the session clean on every H check. That is because it reads zero rows: it does not
see closed beads. The report is therefore false-clean.

The session also dropped four controls its own precedent kept:

| Control | franken_chemistry (precedent) | this session |
|---|---|---|
| Phase log | `.brenner_workspace/PHASE_LOG.md` | none |
| Adjudicators | 3, each "neither wrote the pass nor the attack" | 1 (lead) for all 7 |
| Disagreement register | `D-001…` headings, lint clean, 15 entries | `\| D-1 \|` table, lint reads 0 |
| H states in bead bodies after Phase 5 | 0 `active` | 27 `active`, 1 `proposed` |

The session is stronger than the precedent on cross-family coverage and closeout:

- All 7 of 7 passes were cross-examined by another family. The precedent covered 4 of 7.
- All 7 RESUME.md hashes verify.
- All 44 H beads carry a verdict label and an evidence-citing close reason.

These are canonical conformance, not credited deviations.

---

## 1. Operators applied vs canonical

| Operator | Phase fired | Evidence | Verdict |
|---|---|---|---|
| ◊ Paradox-Hunt (§95, §106, §175) | 1, 3 | `question_of_record.md` has a `## Paradox` section (line 10). H-000 `bb-2wm` is labelled `paradox` with `origin: anomaly_spawned`. 7/7 passes have "§1 The paradox in B*n*'s terms". | applied |
| ⊘ Level-Split (§45–46, §105, §147, §50) | 5 (not 3) | No triage MO was dispatched. `category:` is present on 44/44 beads, but 43/44 say `design`, which is outside {mechanistic, phenomenological, boundary, auxiliary, third_alternative}. Splits appear only in cross-exam (X4 ×5, X7 ×3 mentions) and in ADJ (DataLineage vs FormLineage). | partial |
| 𝓛 Recode (§58, §229, §161, §205) | — | 0/44 H statements carry a `## Coordinates` encoding block. The 4 "coordinates" hits are geographic, not encodings. | skipped |
| ≡ Invariant-Extract (§109, §88–89, §90) | 3+4, 6 | 0 EV beads, so `key_findings` is 0. Invariants appear in prose (B2 §6.11, B3 §6.15 "Invariants (each a test)"; `meta_synthesis.md` "Consensus", 9 items). The rule of ≥3 invariants per surviving H is not met for 13 survivors. | partial |
| ✂ Exclusion-Test (§147, §69) | 1, 3+4, 5 | `falsifier:` is present in content on 44/44. Q-001 falsifiers (a) and (b) were pre-checked. Each pass's §3 attacks every H refuter-first (44 tests). H-000 was probed at toy scale (B3 §3.7 PROBE P5). 15/44 are malformed for the validator (R-021). | applied (format defect, R-021) |
| ⟂ Object-Transpose (§91, §145–146, §221) | 3+4 | Toy and reference-card probes were used (13 scripts), but 0/7 passes have a proxy-selection step. `evidence/packs/` is empty, so no `§ Methodology § Proxy` exists. | partial |
| ↑ Amplify (§62, §94, §154) | 3+4 | 0 T-* beads, so no `expected_signal`. High-contrast results are cited in prose (B2 "180×" records, B6 ">10^8000" tail understatement, B3 P1 27% LEV). | partial |
| ⌂ Materialize (§66, §42) | 3 | `expected_evidence:` is present in content on 44/44. Each pass's §3.1 "Executions" gives commands and outputs first. 15/44 are malformed for the validator (R-021). | applied (format defect, R-021) |
| 🔧 DIY (§23, §51, §86) | 3+4 | 13 probe files in `deliverables/scripts/` (12 `.py`, 1 `.c`), covering all 7 passes. They were re-run in X1–X7. | applied (`ubs` never run: R-018) |
| ⊞ Scale-Check (§66, §100) | 3+4, 5 | Fermi and gate arithmetic appear in B1, B2 §6.12, B3 §3.3 and §3.8, and B7 T3, plus 3 gate-arithmetic scripts. ADJ X7 caught `b2_fermi.py:34` omitting the R_s = 8 multiplier. 0 `assumption` beads, so 0 `calculation:` blocks. No Phase 7 re-verification of Brenner assumptions. | partial |
| 🤝 GAN (§66, §167) | 5 | 7/7 attacks cross-family: X1 cod→B3, X2 agy→B1, X3 cc→B4, X4 cc→B5, X5 cod→B7, X6 agy→B6, X7 agy→B2. 0 rebuttal or counter-rebuttal rounds, 0 DEBATE-* beads, 0 debate threads. | partial |
| ΔE Exception-Quarantine (§110–111) | — | No `anomaly_register.md` and 0 anomaly beads. B7's "quarantine" hits are the domain sense (uploads). | skipped |
| † Theory-Kill (§229) | 3+4, 5 | 15 kills, and all 15 close reasons begin "Killed:" with evidence. 0 `state: refuted`, 0 `refuted_by:`. 8 of the 15 kill-labelled beads still say `state: active`. Labels were written 03:59–04:02Z on 11-29, about 26 h after the last ruling. | partial |
| ∿ Dephase (§143, §192, §210) | — | 0 hits for a consensus-prior check in the workspace, `planning/reviews/` or `reviews/external/`. `meta_synthesis.md` "Consensus (all three families)" records inter-family agreement, not the ∿ check against the expert prior. | skipped |
| ⊙ Productive-Ignorance (§63, §192, §65, §200, §230) | — | `phase0_scope_decision.md` names no ignorance pane. MO-PASS "Read first (all)" sends every pane to MOR_CASE.md and the digests. | skipped |

Totals: 4 applied, 7 partial, 4 skipped, 0 replaced. Each partial or skipped row has a regression entry, R-001 to
R-011.

### 1.1 Partial and skipped notes (one paragraph each, as the rubric requires)

- **⊘.** Level-splitting happened late and informally. H-B4-D and H-B4-E were the same design under two beads until
  X3 merged them in Phase 5. A Phase 3 triage would have caught that (F-302).
- **𝓛.** No pass stated its rivals in two encodings. Rival designs were compared in prose only.
- **≡.** Invariants exist as design prose and "each a test" lists, not as per-H `key_findings` that Phase 6 can count.
- **⟂.** Probes are proxies in practice, such as B3's toy reference card. No pass scored candidate proxies or recorded
  the choice, so whether the cheapest decisive surface was used first is not auditable.
- **↑.** Contrasts were reported where they existed, but no test declared an expected signal magnitude before it ran.
- **⊞.** Scale work is real and caught one error (b2_fermi). It lives in prose and scripts, not in `assumption` beads,
  and nothing re-verified it after Phase 5.
- **🤝.** Cross-family pairing is the strongest part of the session. But the GAN ran one turn: authors never answered
  their attackers, because the B authors were parked or restarted.
- **ΔE.** Surprises were folded into amended verdicts ("SURVIVE (amended)" appears on 14 beads) instead of being
  quarantined and cluster-checked.
- **†.** Kills were made on evidence and never reversed on rhetoric. The canonical kill artifact was never written,
  and the ledger lagged the decisions by a day.
- **∿.** Nothing asked whether the top answer, H-000, is the answer a domain expert would name first.
- **⊙.** Every pane was corpus-primed.

### 1.2 Phase 10 operators: ∿ and ◊ applied to the trajectory itself

- **∿ on this audit.** The dispatch pre-stated eight facts, and I re-verified each against files:
  - No flags exist.
  - `session-logs/` is empty.
  - The MO files exist and match.
  - There was no MO-07.
  - Verdict labels were written at closeout (03:59:50–04:02:50Z on 11-29).
  - git has no commits.
  - There is no checkpoint.
  - Agent Mail was not used.

  One fact was inexact. "Validation probes R2–R8" exist only for R1–R5 and R7. `VALIDATION_PROBE_R6.md` and
  `VALIDATION_PROBE_R8.md` do not exist; STATE.md says probe R8 was still running. My own family is `cc`, the same as
  the lead adjudicator, the meta-synthesizer and 5/7 passes. A `cod` or `agy` re-read of §1 and §7 would be the
  stronger ∿ check.
- **◊ P-1 (record vs ledger).** HANDBACK says "Confirmed (13 survive)" and "every H bead is closed with evidence".
  The canonical record has 0 `state: confirmed`, 0 DEBATE-* beads and 0 EV beads. The `confirmed` invariant cannot be
  evaluated at all: the claim is real, but its proof lives in labels and prose.
- **◊ P-2 ("converged" vs "Not converging").** HANDBACK's "Phase to re-enter: none; the research question has
  converged" sits beside the Phase 7 replacement's latest probe (R7 §1.4: "`Not converging`", fresh 9/20 = 45% < 60%)
  and an unwritten R8. HANDBACK separates "the plan's own convergence" as open, which is honest. But Phase 8 is
  canonically gated on Phase 7 convergence, and here it ran first.
- **◊ P-3 (precedent vs precedent's controls).** The procedure "mirrors franken_chemistry 2026-11-27" (STATE.md),
  yet it drops four of that session's own controls (table above). Two sessions now run on one procedure that no drift
  check has reviewed. This is the first row in the catalog, so F-1006 cannot fire yet, but it will if the next session
  copies this one.

---

## 2. Phase ordering vs canonical

All times are UTC. 11-27 means 2026-11-27, and so on.

| Phase | Started (evidence) | Completed (evidence) | Duration | Skipped? | Reordered? | Verdict |
|---|---|---|---|---|---|---|
| 0 | 11-27 23:51:25 (bootstrap files) | 23:51:28 (`phase0` born; edited to 11-28 01:32:54) | <1 min | no | no | normal; no tier declared |
| 1 | 23:52:05 (QoR born) | 23:52:50 (Q-001 `bb-h4y`, H-000 `bb-2wm` created) | ~1 min in workspace | no | no | compressed: framing upstream in `MOR_CASE.md` (born 23:51:06); no `corpus_index.md`; corpus unpinned (R-019) |
| 2 | ≤ 23:57:22 (first pass bead implies panes live) | no record | unknown | **in effect**: no MO-02, no acks | no | regression (R-013) |
| 3+4 (merged) | 23:53:36 (`MO-PASS-B1-B7.md` born) | 11-28 00:15:43 for 6 passes; 01:51:41 for the B2 redo after the account switch | 22 min (6 passes); 1 h 58 min with B2 | merged | merged | regression (R-014) |
| 5 | 01:29:35 (`MO-X-cross-exam.md` born) | 02:09:56 (`ADJ_lead_X1-X7.md` final) | 40 min | no | **overlaps 4**: X1–X4 started 01:36, before B2 finished at 01:51 | regression (R-015, R-016) |
| 6 | 01:57:57 (`by_cod.md` born) | 02:23:26 (`meta_synthesis.md`) | 25 min | no | **overlaps 5**: `by_cod` was final at 01:58:41, before X7 (02:07:35–02:08:59) and the ADJ final (02:09:56) | regression (R-015, R-017) |
| (plan writing) | `PLAN_SPINE.md` born 01:35:18; `MO-PLAN-WRITE.md` 01:49:12 | — | — | — | **before 6**: the answer was being written into the plan before meta-synthesis existed | regression (R-015) |
| 7 | no MO-07. Replacement: earliest R1 review mtime 11-28 02:42 | R7 probe 11-29 02:55; R8 lanes to 03:49; **R8 probe unwritten** | ~25 h | **replaced** | — | regression (R-018) |
| 8 | bead closeout 11-29 03:59:50 | `RESUME.md` 04:05:08 | 5 min | no flag | **before 7 converged** | regression (R-019) |
| 9 | `H_LEDGER.md` born 04:03:48 | `HANDBACK.md` 04:06:04 | 2 min | no flag | interleaved with 8 | partial (R-020) |
| 10 | dispatched about 04:06 | this run | — | n/a | n/a | n/a |

**Deviation notes**

- **No flags for 1–9.** There is also no PHASE_LOG, no session log and no commit. The table above is a
  reconstruction, and the hand-written times disagree with it by up to 39 min (R-012). The absence is recorded, not
  backfilled.
- **Compressed Phase 1.** QoR was born 40 s after bootstrap. The framing work was done upstream in MOR_CASE.md, which
  is defensible. Nothing pins MOR_CASE.md, though, and it was modified at 11-28 02:32:28, after all seven B passes had
  cited its E-ids (R-019, F-102).
- **Reordering.** Phases 4, 5, 6 and plan writing overlapped. The account switch (phase0 roster log) justifies
  redoing B2, but it does not justify starting the plan before Phase 6, and no rationale was recorded for that
  (R-015).
- **Total.** Phases 1–6 took 2 h 32 min (23:51:25 → 02:23:26). HANDBACK says "about 4 h research". The session
  declared no tier, so no budget comparison is possible.

---

## 3. Marching-order modifications

No dispatch logs exist, so dispatch counts below are inferred from output files and the phase0 and STATE logs. **No
canonical `MO-01`…`MO-09` template was dispatched in parameterized form.** Two custom Brenner MOs exist, both adapted
from the chemistry precedent's `MO-PASS-B1-B5.md` and `MO-X-cross-exam.md`. Phases 6, 8 and 9 have no MO file at all;
they were free-write. That breaks the cross-phase invariant "No free-write prompts mid-phase" (PHASES.md § Cross-Phase
Invariants).

- **`intake/MO-PASS-B1-B7.md`**, dispatched 7 times plus 1 re-dispatch (B2). It stands in for MO-02, MO-03a/b/c and
  MO-04a/b/c.
  - Kept: the MO-03a field set (claim, mechanism, falsifier, expected_evidence, category, origin, confidence, state,
    parent); ≥4 hypotheses per pass, including a status-quo baseline and a forced `third_alternative`.
  - Added: refuter-first testing, `[U]` marking for unverifiable literature, a no-cargo rule, and design and
    plan-ready sections.
  - Dropped: onboarding and acks (MO-02), the ⊙ variant, triage, dedupe and ranking (MO-03b), the 𝓛 Coordinates
    block, ⟂ proxy choice, ↑ `expected_signal`, EV beads with `supports/refutes`, evidence packs (MO-04c), ΔE
    anomalies, and a separate devil's advocate (MO-04b, replaced by the author's self-attack).
  - Introduced two defects:
    - (a) Step 2's `--description="claim: ...\nmechanism: ..."` keeps `\n` literal in a POSIX shell. 15/44 beads
      stored literal `\n` (R-021).
    - (b) Step 5's `state: killed|downgraded|survived` is not the canonical lifecycle {confirmed, refuted, superseded,
      deferred}. Only 3/7 passes (B2, B4, B5; 16 beads) carried it out. B1, B3, B6 and B7 left 27 beads at `active`.
  - Rationale recorded: phase0 says "Phases 3+4 merged per pass, as in the franken_chemistry precedent". It names no
    `§`-anchor and no metric. **Verdict: regression** (R-014).
- **`intake/MO-X-cross-exam.md`**, dispatched 7 times in 2 waves (X7 assigned later). It stands in for MO-05a and
  MO-05b.
  - Kept: cross-family attacker assignment (7/7) and † / ✂ / ⊞ in the operator list.
  - Added: a locator audit of ≥12 FACT claims per target with re-run probes, and an UPHOLD / DOWNGRADE / KILL / AMEND
    / RESURRECT disposition table.
  - Dropped: champion pairs, opening → rebuttal → counter-rebuttal rounds, DEBATE-* beads, the rotating adjudicator,
    and the state flip to {confirmed, refuted, …}.
  - Rationale recorded: "The adjudicator is the lead operator, who re-checks decisive premises." No `§`-anchor, and no
    metric against the canonical format. **Verdict: regression** (R-010, R-016).
- **MO-06a/06b (Phase 6):** not dispatched, and no intake file exists. The chemistry precedent had
  `MO-06-distill-reconcile.md`. **Verdict: regression** (R-017).
- **MO-07a:** not dispatched. Replaced by `planning/reviews/` R1–R8 with their own MOs in `reviews/MO/`. **Verdict:
  regression** (R-018).
- **MO-08 and MO-09:** not dispatched. The lead wrote RESUME and HANDBACK directly. Graded by output (R-019, R-020).
- **MO-10:** dispatched to a fresh agent, parameterized, with the operator's facts stated up front. **Conforming.**

---

## 4. Convergence behavior

| Phase | Rounds run | Hard cap (6/4/4) | Converged? | Reason if not |
|---|---|---|---|---|
| 4 (merged with 3) | 1 pass per H (+ B2 redo) | 6 | **not measured**. `convergence-check.sh --phase=4` prints "no commits to .beads/ yet; not converged". Round 1: add 43, kill 15, so kill_rate < add_rate. | Single-pass design. Phase 4 was exited by fiat. If X1–X7 are read as a second round (add 0 H, 3 verdict changes), the criterion would hold, but X is Phase 5 and was never measured as a Phase 4 round. |
| 6 | 1 meta pass | 4 | **no**. `convergence-check.sh --phase=6` prints "Fewer than 2 passes; not yet converged". | No second meta pass; `by_cc.md` and `meta_synthesis.md` were born 12 s apart (02:23:14 and 02:23:26). |
| 7 (replaced) | 0 canonical trio-rounds; the replacement ran 8 plan-review rounds (R1–R8) and 6 probes (R1–R5, R7) | 4 | **no**. R7: "`Not converging`". R8 probe unwritten at Phase 8. | The replacement passed the cap (8 vs 4) without converging, which PHASES.md routes to "escalate to Phase 10 or operator hand-decision". The operator dispatched Phase 10, but only after writing Phases 8 and 9 as complete. |

Replacement-pipeline numbers, from the probe summaries. A bead passes when it is graded Yes or Yes-with-gaps. The
pipeline's own bars were ≥60% (converging) and ≥80% (converged).

| Probe | Sampled beads passing | Source |
|---|---|---|
| R1 | 3/15 (20.0%) | `VALIDATION_PROBE_R1.md` verdict table |
| R2 | 0/12 (0.0%) | R2 verdict table |
| R3 | fresh 7/16 (43.8%) | R4 §1.1, citing R3 |
| R4 | fresh 2/16 (12.5%), Wilson 3.5%–36.0% | R4 §1.1 |
| R5 | fresh 3/20 (15.0%), Wilson 5.2%–36.0% | R5 §1.1 |
| R6 | no probe file | — |
| R7 | fresh 9/20 (45.0%), Wilson 25.8%–65.8%; regression set 20/27 (74.1%) | R7 §1.1 |
| R8 | not written | STATE.md: "Probe R8 running" |

---

## 5. Evidence and bead invariants

### 5.1 `scripts/audit-bead-invariants.sh --all`, as run from the workspace

The run reported 5 violations, all `handback_open_thread_tags`:

- D-1, D-11, D-12 and D-14 are tagged `Next:`, not `next-action:`. These are format violations, because each item
  does name an action.
- D-05 is a **false positive**: the regex `D-[0-9]+` matched inside `GATE-WOOD-05`.

**The run is false-clean on every bead check.** The script queries `br list --label=hypothesis --json` without
`--all`. Here that returns 0 rows, because all 45 beads are closed. So `every_H_has_falsifier`,
`every_H_has_expected_evidence`, `every_refuted_has_refuted_by` and `every_confirmed_has_debate` passed vacuously, and
`third_alternative_present` returned early with `total=0`. The scale-physics check ran on 0 assumption beads. The
layout check was vacuous because no flags exist.

### 5.2 The same predicates re-run by hand on `br list --all --json` (44 H)

| Invariant | Result | Verdict |
|---|---|---|
| `falsifier:` (script's predicate, as written) | 29/44 pass; **15/44 fail**: H-000, H-B1-A…H, H-B7-A…F, whose descriptions hold literal `\n`, not newlines | violation (R-021) |
| `falsifier:` (content, literal `\n` treated as newline) | 44/44 | OK |
| `expected_evidence:` | as written 29/44; content 44/44 | violation (R-021) |
| `state: refuted` ⇒ `refuted_by:` | 0 beads in `state: refuted` (vocabulary drift); 0/15 kills carry `refuted_by:`. Evidence lives in close_reason (15/15). | violation (R-011) |
| `state: confirmed` ⇒ DEBATE-* and ≥2 independent EV | 0 confirmed; 13 survive-labelled with 0 DEBATE and 0 EV beads | cannot be evaluated; violation (R-010, F-507) |
| scale_physics ⇒ `calculation:` | 0 assumption beads | vacuous (R-009) |
| third alternative on the slate | 7 by origin (H-B1-F, H-B2-F, H-B3-E, H-B4-E, H-B5-E, H-B6-D, H-B7-D), 1 per pass | OK |
| Phase 5 exit: no `active` states | 27 `active`, 1 `proposed`, 7 `killed`, 5 `downgraded`, 4 `survived` in descriptions | violation (R-011) |
| Disagreement register ≥ C(3,2) = 3 | Content: 14 entries covering all 3 pairs (cc–cod 5, cc–agy 6, cod–agy 3). `disagreement-register-lint.sh`: "Entries (D-NNN): 0 … VIOLATION" because the register is a `\| D-1 \|` table, not `## D-NNN` headings. | violation by tool (R-017) |
| Bead assignees (phase0: "ntm-inbox + bead assignees") | 0/45 beads have an assignee | minor (R-013) |
| JSONL vs DB | `issues.jsonl` 45 lines = 45 beads | OK |

### 5.3 Other exit-gate checks

- **`resume-session.sh --dry-run --resume deliverables/RESUME.md` exits 1 and prints nothing.** The inline YAML
  comment on `corpus_index_path` becomes part of the path, and `corpus_index_hash` is the prose "see planning/STATE.md".
  `sha256` fails, and `set -euo pipefail` aborts before the error report prints. STATE.md contains no MOR_CASE hash
  either (R-019).
- **RESUME hashes:** I recomputed all 7 file hashes (QoR, 3 distillations, meta, register, H_LEDGER), and all match.
- **HANDBACK** is 75 lines (≤ 80: OK) with 3 risk items (OK). Its TL;DR has 6 sentences against 3. It gives a
  recommended next loop ("none", stated). Open items use `Next:`.
- **`ubs`** on `deliverables/scripts/` (13 files): no record that it was ever run, in the workspace or in
  `planning/reviews/` (R-018, F-703). I did not run it, to stay inside my allowed writes.

---

## 6. Improvements

**None credited.** No deviation in this session names the Brenner principle it modifies with a `§`-anchor (0 anchors
in the session records). None reports a metric compared against the canonical form. Under DRIFT-RUBRIC § The
Replacement Test, each therefore fails items 1 and 3. This is F-1001 discipline: speed and plausibility are not
credited without the test.

### 6.1 Improvement candidates (not credited; they fail on documentation, so re-test next session)

| ID | Candidate | What it replaced | Number available | Test items failing |
|---|---|---|---|---|
| C-1 | Refuter-first merged pass with a forced third alternative per pass | MO-03a/03c/04a/04b as separate phases (§103, §147) | 44 refuter-first tests. Authors killed 15 and downgraded 14 of 43 pass Hs (67%) in round 1. 7/7 passes have a third alternative. 6 passes finished 14–22 min after the MO was written. | 1 (no `§`); 3 (no canonical baseline); the H-B4-D/E duplicate shows a triage cost |
| C-2 | Locator audit inside cross-exam, plus lead premise re-checks | MO-05a rebuttal rounds (§66, §167) | About 151 locator-table rows across X1–X7; 30 rows record WRONG (X1 9, X2 3, X3 1, X4 3, X5 6, X6 3, X7 5). ADJ has 19 premise-verdict tokens: 17 VERIFIED, 1 PARTIAL, 1 DERIVATION, 0 WRONG. | 1; 3 (never compared with a rebuttal round) |
| C-3 | Closeout ledger: `verdict:*` labels, typed close reasons, notes and H_LEDGER.md | description `state:` + `refuted_by:` (§229) | 44/44 labelled; 15/15 kills cite evidence; 3 post-pass verdict changes traced to X, ADJ and DR | 1; 3. Written 26 h late, not at the kill. |
| C-4 | Phase 7 as a seeded, CI-reported plan-review pipeline | MO-07a trio (§143, §66) | Fresh pass 12.5% → 15.0% → 45.0%; 21 repro scripts drift 0; external review of 101 items (W 90 / S 10 / D-part 1, `AGREEMENT_FINAL.md`) | 1; 2 (rationale absent); 3 (measures the plan, not the Brenner claims; unconverged on its own bar) |

### 6.2 Canonical-conforming strengths (not deviations, so not "improvements")

- 7/7 passes were cross-examined by a different family. Chemistry managed 4/7: X3 there was same-family, and B6/B7
  were never examined.
- The cc adjudicator ruled against its own family in 6 of 9 cc-involved disputes (D-2, D-5, D-6, D-9, D-10, D-14 lost;
  D-1, D-3, D-7 won). F-502 shows no symptom.
- Every RESUME hash verifies. Q-001 has both falsifiers pre-checked. There are 13 DIY probes. The disagreement
  register covers all 3 family pairs in content.

---

## 7. Regressions

Operator-level regressions come first (R-001 to R-011), then phase, marching-order and invariant regressions
(R-012 to R-022). All 22 fail the Replacement Test or were deviations with no recorded rationale.

### R-001: ⊙ Productive-Ignorance never assigned
- **Source:** §63, §192, §65, §200, §230; OPERATORS.md ⊙; PHASES.md Phase 2.
- **Expected:** `phase0_scope_decision.md` names ≥1 ignorance pane that reads only the QoR; triage compares its slate.
- **Actual:** no ignorance pane. MO-PASS "Read first (all)" corpus-primes all 7 passes with MOR_CASE.md and digests R1–R6.
- **F-code:** F-602 (the card's failure code; single-family framing is the risk with 5/7 passes `cc`).
- **Recommendation:** in the next custom pass MO, make one pass-row (cross-family) QoR-only, and record it in phase0.

### R-002: 𝓛 Recode skipped
- **Source:** §58, §229, §161, §205.
- **Expected:** each H statement carries a `## Coordinates` block naming the encoding in which rivals diverge.
- **Actual:** 0/44.
- **F-code:** F-302.
- **Recommendation:** add `coordinates:` to the bead field list in the pass MO; the triage step rejects H without it.

### R-003: ΔE Exception-Quarantine skipped
- **Source:** §110–111.
- **Expected:** `anomaly_register.md` and anomaly beads, with a cluster check per round.
- **Actual:** none. Surprises were absorbed as "SURVIVE (amended)" (14 beads amended in-pass).
- **F-code:** F-402 (card), and F-408 (anomaly silently incorporated into H).
- **Recommendation:** the pass MO's verdict table needs an "anomalies filed" column; 0 must be justified in one line.

### R-004: ∿ Dephase never fired
- **Source:** §143, §192, §210; PHASES.md Phase 7 step 4.
- **Expected:** an audit log answers "is our top H (H-000) the consensus prior, and why is that right?"
- **Actual:** 0 hits across the workspace, `planning/reviews/` and `reviews/external/`.
- **F-code:** F-1001.
- **Recommendation:** whatever replaces Phase 7 must carry the ∿ question verbatim as a graded item (see L-005).

### R-005: ⊘ Level-Split partial
- **Source:** §45–46, §105, §147, §50.
- **Expected:** Phase 3 triage level-splits and dedupes; `category` uses the canonical set.
- **Actual:** no triage. 43/44 `category: design`. H-B4-D and H-B4-E were one design until X3 (Phase 5).
- **F-code:** F-302.
- **Recommendation:** run MO-03b once across all pass slates before cross-exam (one pane, about 15 min).

### R-006: ≡ Invariant-Extract partial
- **Source:** §109, §88–89, §90.
- **Expected:** `EV-*.key_findings`; ≥3 invariants per surviving H at Phase 6.
- **Actual:** 0 EV beads. Invariants exist only in prose (B2 §6.11, B3 §6.15, meta "Consensus" 9 items) and are not
  per H.
- **F-code:** F-401.
- **Recommendation:** Phase 6 MO requires an invariants list per survivor (13 here).

### R-007: ⟂ Object-Transpose partial
- **Source:** §91, §145–146, §221.
- **Expected:** a proxy chosen by `(cost saving) × (signal clarity)`, recorded in an evidence pack's Methodology section.
- **Actual:** probes used, but 0/7 passes record a proxy choice; `evidence/packs/` is empty.
- **F-code:** F-401.
- **Recommendation:** add a "§3.0 Proxy choice (3 candidates, scored)" heading to the pass output format.

### R-008: ↑ Amplify partial
- **Source:** §62, §94, §154.
- **Expected:** each test declares `expected_signal` ≥10× or binary before running.
- **Actual:** 0 T-* beads; contrasts are reported only after the fact.
- **F-code:** F-404.
- **Recommendation:** the "cheapest discriminating test" field in the pass MO must state the expected magnitude.

### R-009: ⊞ Scale-Check partial
- **Source:** §66, §100.
- **Expected:** load-bearing scale assumptions as `assumption` beads with `calculation:`, re-verified at Phase 7.
- **Actual:** 0 assumption beads. The scale work lives in prose and scripts. One error, `b2_fermi.py:34` missing
  R_s = 8, was caught only at ADJ X7. Nothing re-verified it after Phase 5.
- **F-code:** F-1002 (card).
- **Recommendation:** file one assumption bead per Fermi or gate-arithmetic script, with its command line as
  `calculation:`. There are 6 here: `b1_landbase_fermi`, `b2_fermi`, `b2_family_arith`, `b2_gate_arith`,
  `b5_gate_arithmetic` and `b7_gate_arithmetic`.

### R-010: 🤝 GAN ran one turn, with no debate record
- **Source:** §66, §167; PHASES.md Phase 5 step 3.
- **Expected:** champion pairs, opening → rebuttal → counter-rebuttal, a DEBATE-* bead per pair, and survivors
  "confirmed" only after rebuttals on record.
- **Actual:** 7 one-shot attacks, 0 rebuttals, 0 DEBATE beads. HANDBACK still says "Confirmed (13 survive)".
- **F-code:** F-507.
- **Recommendation:** give each B author (or a same-family stand-in) one rebuttal turn before adjudication. File the
  debate bead even when the format is custom.

### R-011: † kills recorded without the kill artifact; ledger lagged ~26 h
- **Source:** §229; PHASES.md Phase 5 exit gate.
- **Expected:** at the moment of the kill, `state: refuted` and `refuted_by:`; no `active` after Phase 5.
- **Actual:**
  - 0 `refuted`, 0 `refuted_by`.
  - 27 `active` and 1 `proposed` remain in descriptions, including 8 kill-labelled beads.
  - The verdict labels were written 03:59–04:02Z on 11-29, against an ADJ final at 02:09:56Z on 11-28.
  - MO-PASS step 5 was carried out by 3/7 passes.
- **F-code:** F-401 (symptom: H states unchanged in the ledger while evidence accumulated). The † card's F-501 does
  not apply, because kills did occur.
- **Recommendation:** the adjudicator writes the state and `refuted_by` in the same turn as the ruling, with an
  `audit-bead-invariants.sh --check=phase4_round` gate before Phase 6.

### R-012: No phase flags, session logs, dispatch logs, phase log or commits (Phases 1–9)
- **Source:** PHASES.md exit gates 1–9; WORKSPACE-LAYOUT.md `session-logs/`; DRIFT-RUBRIC § Auditor Inputs.
- **Expected:** `phase_N_complete.flag` per exit, `dispatch-*.log` per MO, and a commit per phase.
- **Actual:** none. The hand-written times disagree with file times by −28 to +39 min. `RESUME.md` says
  `last_phase_completed: 9` with no flag behind it.
- **F-code:** F-CX2, F-CX4.
- **Recommendation:** when driving phases by hand, append one line per exit to `.brenner_workspace/PHASE_LOG.md` and
  write the flag. The chemistry precedent did the former (L-004).

### R-013: Phase 2 compressed out of the record
- **Source:** PHASES.md Phase 2 steps 6–8.
- **Expected:** MO-02 per pane, an ack from each, roles recorded.
- **Actual:**
  - No MO-02 and no acks.
  - Two `cc` subagents (sub_6, sub_7) were added to the 5-pane roster, making `cc` 5/7 of the passes, with no stated
    rationale.
  - No tier was declared.
  - 0/45 bead assignees, despite phase0 promising "bead assignees".
- **F-code:** F-CX3.
- **Recommendation:** record roster additions with a reason in phase0, and keep the family mix of passes within ±1
  of the declared mix.

### R-014: Phases 3 and 4 merged into one custom pass, failing the Replacement Test
- **Source:** PHASES.md Phases 3–4; MO-03a/b/c and MO-04a/b/c.
- **Expected:** a separate propose → triage → investigate (2–6 rounds) → devil's advocate sequence, with EV beads and
  evidence packs.
- **Actual:** one pass per H with a self-attack. The merge is recorded ("as in the franken_chemistry precedent") with
  no `§`-anchor and no metric (C-1 in §6.1).
- **F-code:** F-302 (the H-B4-D/E duplicate reached Phase 5).
- **Recommendation:** keep the refuter-first pass if desired, but write it a Replacement-Test header (L-001) and add a
  15-minute cross-pass triage.

### R-015: Phases 4, 5, 6 and plan writing overlapped without a recorded reason
- **Source:** PHASES.md pre-conditions for Phases 5 and 6.
- **Expected:** Phase 5 starts after Phase 4 converges, and Phase 6 after Phase 5's adjudications.
- **Actual:**
  - X1–X4 started 01:36Z; B2 finished 01:51Z.
  - `by_cod.md` was final at 01:58:41Z, before X7 and the ADJ final.
  - Plan writing began at 01:35–01:49Z, before `meta_synthesis.md` (02:23:26Z).
- **F-code:** F-CX3 (nearest; out-of-order phases).
- **Recommendation:** if pipelining is deliberate, record which inputs each overlapping artifact could not have seen,
  and re-run the early distillation after the last ruling.

### R-016: Single, non-rotating adjudicator who also directed two of the passes
- **Source:** PHASES.md Phase 5 step 4 ("rotating Adjudicator … never the same pane two debates in a row").
- **Expected:** rotation; the adjudicator neither wrote the pass nor the attack. The precedent met both.
- **Actual:** the lead adjudicated all 7. B6 and B7 were written by the lead's own subagents. A bias check was run
  (§6.2: cc lost 6/9) and passed.
- **F-code:** F-502 (guarded, not fired).
- **Recommendation:** rotate at least the X5 and X6 adjudications to a pane of a third family.

### R-017: Phase 6 ran one pass, had a dominant-family meta-synthesizer, and failed the register lint
- **Source:** PHASES.md Phase 6 steps 3–6; MO-06a/06b.
- **Expected:**
  - a dispatched MO;
  - a meta-synthesizer from a non-dominant family;
  - two passes with only trivial edits between them;
  - `disagreement-register-lint.sh` clean.
- **Actual:**
  - No MO file.
  - The meta-synthesizer was the lead (`cc`, the dominant family).
  - `by_cc.md` and `meta_synthesis.md` were born 12 s apart, which is an F-604 risk.
  - There was one pass.
  - The lint reads 0 of 14 entries because of the table format.
- **F-code:** F-603 (by tool), F-602, F-604 (risk).
- **Recommendation:** use `## D-NNN` headings, give meta-synthesis to `cod` or `agy`, and run a second pass.

### R-018: Phase 7 replaced by the planning review pipeline, failing the Replacement Test
- **Source:** PHASES.md Phase 7; MO-07a; ∿ (§143, §192), ✂ re-verify (§147), ⊞ (§66, §100).
- **Expected:**
  - Trio-rounds until 2 are clean.
  - The four Brenner-level Phase 7 duties discharged: ∿ consensus check, ✂ falsifier re-verification, ⊞
    re-verification, and `ubs` on `deliverables/scripts/`.
  - audit-finding beads.
- **Actual:**
  - **Item 1 fails:** no session file names MO-07, "fresh-eyes", "Phase 7" or any `§`-anchor; the grep over
    deliverables, `.brenner_workspace`, intake, distillations, STATE.md, review RULES/MO and AGREEMENT_FINAL found 0
    hits.
  - **Item 2** is partial: the replacement is named in RESUME `review_record`, but no rationale is given.
  - **Item 3 fails:** the probes measure plan buildability, not the Brenner claims. They ran 8 rounds against a cap
    of 4, and the latest verdict is "`Not converging`" (45% < 60%), with R8 unwritten.
  - **Item 4** passes: the numbers are real (§4).
  - Duties discharged: 0 of 4. ⊞ is only partly covered, by 21 plan repro scripts with drift 0.
- **F-code:** F-1001, F-703.
- **Recommendation:** see L-005. Run MO-07a's ∿ and ✂ questions once on H-000 and the 13 survivors (about 30 min),
  run `ubs` on the 13 scripts, then let the plan pipeline continue.

### R-019: Phase 8 exit gate fails
- **Source:** PHASES.md Phase 8; RESUME-PROTOCOL.md; F-102 (Phase 1 corpus pin).
- **Expected:** `resume-session.sh --dry-run` clean, corpus hashed, ntm checkpoint exported, `git status` clean, flag.
- **Actual:**
  - The dry-run exits 1 silently (§5.3).
  - The corpus `MOR_CASE.md` is outside the workspace, unhashed, and was modified after the passes cited it.
  - No checkpoint and no commits.
  - `created_at: 2026-11-29T00:00:00Z` is a placeholder; the file was written at 04:05:08Z.
  - RESUME's roster (cod_2, agy_2 on panes 0–1) contradicts the phase0 roster and HANDBACK's "cc:3, cod:1, agy:1",
    and the roster change log has no entry for it.
- **F-code:** F-801, F-102, F-803.
- **Recommendation:** copy MOR_CASE.md into `corpus/ingested/` with its sha256 in `corpus/corpus_index.md`. Keep
  RESUME YAML free of inline comments, and re-run the dry-run until it prints "OK".

### R-020: Phase 9 tag format and TL;DR length
- **Source:** PHASES.md Phase 9 exit gate; MO-09.
- **Expected:** a `next-action:` tag on each open item; a TL;DR of 3 sentences.
- **Actual:** 4 items tagged `Next:` (the audit flags D-1, D-11, D-12, D-14); the TL;DR has 6 sentences. The page
  length and next-loop choice are fine.
- **F-code:** F-902.
- **Recommendation:** use the literal `next-action:` token.

### R-021: The pass MO's bead command wrote literal `\n` into 15/44 H descriptions
- **Source:** ✂ (§147) and ⌂ (§66) validators; `audit-bead-invariants.sh` `has_field` anchors `(^|\n)`.
- **Expected:** one field per line, so the validators can see `falsifier:` and `expected_evidence:`.
- **Actual:** H-000, H-B1-A…H and H-B7-A…F store literal backslash-n. The script's own predicate fails 15/44 for
  falsifier and for expected_evidence. The B2–B6 authors happened to use real newlines.
- **F-code:** F-103 (as seen by the validator).
- **Recommendation:** template commands use `$'...'` or a heredoc or description file (L-002).

### R-022: The invariant floor reported false-clean
- **Source:** DRIFT-RUBRIC §5 ("Invariants are the floor"); PHASES.md § Cross-Phase Invariants.
- **Expected:** the bead checks see every H at closeout.
- **Actual:**
  - The script's bead queries omit `--all` and return 0 rows once beads are closed.
  - `third_alternative_present` filters on `--status=open`.
  - The handback regex matched `GATE-WOOD-05` as `D-05`.
  - Separately, `resume-session.sh` dies silently under `set -e`.
- **F-code:** F-701 (nearest: "audit accepts everything").
- **Recommendation:** see L-003. Until the script is fixed, run the checks by hand on `br list --all --json`, as §5.2
  does.

---

## 8. Lessons

All five were appended verbatim, under one catalog row, to
`~/.claude/skills/brennerbot-with-ntm/references/CROSS-SESSION-DRIFT-CATALOG.md`. A backup was taken first:
`$BUILD_SSD/tmp/brenner_drift/CROSS-SESSION-DRIFT-CATALOG.md.before`. The edit is append-only, so the old
file is a byte prefix of the new one. The auditor commits nothing; the owner is the operator.

### L-001: Update MARCHING-ORDERS.md and PHASES.md so every custom MO carries a Replacement-Test header
- **Reason:** R-014, R-018 and §6. All 4 candidates (C-1…C-4) carried numbers, yet none could be credited, because no
  record named the skipped principle's `§`-anchor or a baseline (0 anchors in the session records).
- **Change:** a custom MO lists, at the top:
  - the canonical MOs it replaces;
  - the operators it drops, with `§`-anchors;
  - the metric it claims to beat, and the baseline value.

  Phase 10 reads that header.
- **Owner:** the operator commits this update before closing Phase 10.

### L-002: Update the bead-filing guidance (BEADS-WORKFLOW-CHEATSHEET.md and the pass-MO template) to forbid `--description="…\n…"`
- **Reason:** R-021. 15/44 H beads became invisible to the ✂ and ⌂ validators.
- **Change:** use `--description="$(cat <<'EOF' … EOF)"` or `$'…'`, and add an audit check for literal `\\n` in
  descriptions.
- **Owner:** the operator.

### L-003: Fix `audit-bead-invariants.sh` and DRIFT-RUBRIC §5 so a zero-row check can never read "clean"
- **Reason:** R-022. At closeout, every H check passed on 0 rows.
- **Change:**
  - add `--all` to the H queries;
  - drop `--status=open` from `third_alternative_present`;
  - print the rows checked per check, and treat 0 rows with ≥1 hypothesis bead in the DB as a violation;
  - anchor the handback regex to `(^|[^A-Z-])D-[0-9]+`;
  - make `resume-session.sh` report a failed `sha256` instead of dying.
- **Owner:** the operator.

### L-004: Update PHASES.md exit gates for manual-dispatch sessions with a one-line PHASE_LOG plus flag per exit
- **Reason:** R-012. Phase 10 had to rebuild the timeline from mtimes, and the hand-written times were off by up to
  39 min. The precedent kept a PHASE_LOG; this session dropped it.
- **Change:** "no `ntm pipeline run` ⇒ append `<ISO> phase N exit: <artifacts>` to `.brenner_workspace/PHASE_LOG.md`
  and write `phase_N_complete.flag` before dispatching N+1."
- **Owner:** the operator.

### L-005: Update PHASES.md Phase 7 (and PHASE-7-ANTI-EXAMPLES.md) so a replacement still discharges the four Brenner-level duties
- **Reason:** R-004 and R-018. The plan pipeline is valuable (fresh pass 12.5% → 45%), but it never asked ∿,
  re-verified ✂, re-checked ⊞ assumptions or ran `ubs`. Phase 8 also ran before it converged.
- **Change:** the replacement must emit a 4-row duty table (∿, ✂, ⊞, `ubs`) on the Brenner deliverables, and Phase 8
  waits for the replacement's own converged verdict, or records an operator hand-decision.
- **Owner:** the operator.

---

### Appendix: reproduce the key checks (read-only)

```bash
cd ~/projects/franken_forestry/planning/brenner
br list --label=hypothesis --json | jq '.issues|length'          # 0  (closed beads hidden)
br list --label=hypothesis --all --json | jq '.issues|length'    # 44
br list --all --json | jq -r '[.issues[]|select(.labels|index("hypothesis"))|select(.description|contains("\\n"))]|length'  # 15
~/.claude/skills/brennerbot-with-ntm/scripts/audit-bead-invariants.sh --all            # 5 handback violations only
~/.claude/skills/brennerbot-with-ntm/scripts/disagreement-register-lint.sh --workspace=.  # Entries (D-NNN): 0
bash ~/.claude/skills/brennerbot-with-ntm/scripts/resume-session.sh --dry-run --resume deliverables/RESUME.md; echo $?  # 1
stat -f '%SB|%Sm|%N' -t '%Y-%m-%dT%H:%M:%S%z' intake/* analyses/*.md distillations/* deliverables/*.md
```
