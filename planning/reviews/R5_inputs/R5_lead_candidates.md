# R5 input: lead's extra dependency candidates (2026-11-28)

The R4 probe (§9.3 rule 3) found missing edges that `check_ancestry.py` could not see. The lead prototyped three
more checks on `planning/beads/beads.tsv` (after R4 bead pass 2) and `planning/snapshots/plan_after_R4.md`. These are
**candidates to review, not confirmed defects**: decide each one, fix it in your lane's patch file (edge, done_when
wording, or plan text), and give it one line in your report's sweep section. "No change" with a reason is a valid
decision.

**Cited bead.** The done_when names another bead that is neither an ancestor nor a descendant. Usually an edge is
missing, or the text should cite a type or gate instead of a bead id.

| Lane | Bead | Cites | Note |
|---|---|---|---|
| B | BD-043 (§9.4 `Support`) | BD-100 (§33.5 FIADB reader, WP-03) | a WP-01 type bead citing an ingest bead |
| A | BD-188 (§31.7 L-07 lift) | BD-228 (GATE-GROW-VOI-01 run) | lift bead citing the gate that uses it |
| C | BD-222 (§26.5 PlanOfRecord) | BD-390 (§28.6 authz unlock, WP-12) | |
| C | BD-226 (WP-06 M2 sub-exit) | BD-216, BD-219, BD-227 | a sub-exit that cites gate beads it does not depend on |
| B | BD-248 (§27.8 fs1-value-nipf) | BD-263 (GATE-VALUE-01) | |
| B | BD-296 (GATE-FCST-02) | BD-186 (§14.7 verbs) | already probe row 14 |
| A | BD-343 (GATE-GYM-KA-01 build match) | BD-185 (GATE-REG-KA-01) | |
| A | BD-362 (§16.8 D-11 probe) | BD-357 (§16.3 heuristics) | |
| C | BD-379 (WP-11m sub-exit) | BD-377, BD-378 | as BD-226 |
| A | BD-450 (§32.5 analogues) | BD-460 (§32.5 card reader refusal) | |

**Bare refusal number.** The done_when asserts a refusal by number; the bead whose title owns that FFOREST-REF code
is not related.

| Lane | Bead | Refusal | Owning bead |
|---|---|---|---|
| A | BD-014 (§30.6 `deny.toml`) | 518 | BD-012 (§30.6 P-1 pins) |
| A | BD-100 (§33.5 FIADB reader) | 113 | BD-046 (§7.4 `MeasurandFamily`) |
| B | BD-400 (§28.11 label axes) | 301 | BD-391 (§28.14 3xx refusal rows) |

**Layer flow.** The bead uses a name whose owning bead sits in a higher §31.5 layer. Layers are inferred from crates
named in the title, else in the cited section, else the work package, so they can be wrong: BD-184 and BD-185 are
§15 regime beads, which §31.5 puts in K2 with BD-181, and are probably not breaks.

| Lane | Bead (layer) | Uses | Owner (layer) |
|---|---|---|---|
| C | BD-171 (K1?) | `RegimeColumn` | BD-181 (K2) |
| C | BD-184, BD-185 (K1? probably K2) | `RegimeColumn` | BD-181 (K2) |
| B | BD-273 (K4, `fforest-verify::scores`) | `ForecastRecord` | BD-277 (S1, `fforest-ledger::forecast_registry`) |
| A | BD-018 (§30.10, T-layer xtask?) | FMT-VERBS-1 | BD-300 (U) |
