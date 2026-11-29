# Review round 2 — integration rules (lead)

Every author applies these rules to their whole part, not only to the lines a review names. They come from the R1
validation probe (`VALIDATION_PROBE_R1.md`), the cross-reference report (`XREF_REPORT_R1b.md`) and the duplication
audit (`DEDUP_AUDIT_R1.md`).

## 1. Self-containment: the plan never needs an outside document

- **Citations to sources outside the plan.** A citation to `mining §10.4`, `B4:319`, `B6 §6.2`, a MOR pass line or a
  sibling file is lineage only. Whatever it stands for must be stated in the plan itself: the algorithm (pseudocode,
  or the formula with its terms), the data (values, or a source row in Appendix E) and the script location
  (`planning/repro/…`, or a named xtask).
- **Every type used across sections is defined.** Give its fields and field types, in one owning section. Elsewhere,
  cite that section; never redefine the type.
- **Every `done_when` asserts an outcome.** "Unit tests pass" is not an outcome. Name the planted known answer, the
  fixture and the expected value or refusal code, for each clause.
- **Every tested refusal has a code.** Use the owner's spine §S10 sub-block, or cite the existing code.
- **Every threshold has a value**, or an OPEN id with a default. Every algorithm choice is made, or is an OPEN id
  with a default.

## 2. Justification: every ADR carries its own "why"

Each ADR states, in its own text:
- the decision;
- a short paragraph of why;
- the alternatives it rejected, with one line each on why.

A verdict table elsewhere may summarise an ADR, but it never replaces this text.

## 3. One concept, one home (lead rulings on the R1 probe)

- **Price process.** `fforest-market::process::PriceProcess` (§19.9, P3B) is the only price-process type. P4 §27.4
  uses it by reference. `PriceKind` retires, and the gym's world families select `PriceProcess` variants.
- **VOI.** One engine, `VoiEstimate`, is defined in §14.7 (P3A). It works over `registries/measurements.toml`, uses
  the lifted `fs-voi` and lives in `fforest-growth::inventory` (→ `fforest-belief` at M2). `fforest decision voi`
  (§26.11) is the decision-card front end and calls the same engine. Draw counts, target SE and the stopping rule
  live in §14.7.
- **Analog mill universe.** There is one artifact, `AnalogMillUniverse`. The data lane builds it from public
  aggregates (§33.8: TPO aggregates, the closure list, anonymisation and conservation checks). §18 mills and §19.3
  basket nodes consume it, and neither builds its own.
- **Duplicates.** For each cluster in `DEDUP_AUDIT_R1.md`, the owning section keeps the content and every other
  site becomes a one-line citation.

## 4. Size

The assembled plan is about 1.17 MB, against a 1.15 MB soft cap (`assemble_plan.py` warns above it). Round 2 must
end below the cap.
- Replace text; never append it.
- Remove duplication, review history and restated tables.
- Each author's net byte change is reported in their integration report.

## 5. Checks before "done"

- `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` reports 0 problems for your part.
- `python3 -I planning/tools/assemble_plan.py --check` reports problems=0.
- Assemble to a scratch path, then run `python3 -I planning/tools/check_xrefs.py <plan>`. Your part's findings count
  must not rise, and it should fall.
- Your integration report lists the changes you agree with wholeheartedly, somewhat and not at all, each with a
  reason, plus your net byte change.
