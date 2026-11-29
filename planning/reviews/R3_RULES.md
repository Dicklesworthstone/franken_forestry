# Review round 3 — rules (lead)

R2_RULES.md §1–§3 and §5 still bind. This file replaces R2_RULES §4 (size), and adds the round-3 coverage rule.
The reason: the R2 validation probe (`VALIDATION_PROBE_R2.md`) found that the size cap had collided with
justification. 5 of the 8 sampled ADRs had shrunk their *Why* to 6–8 words, and 9 of the 12 sampled beads still
needed a human or an invented algorithm.

## 1. Priority when rules collide

1. **Correctness.** Numbers are re-derived, semantics are consistent, and the layering is sound.
2. **Self-containment** (R2_RULES §1). Algorithms, types, outcome-stated done_whens, refusal codes and threshold
   values are in the plan itself.
3. **Justification** (R2_RULES §2). Each ADR has a real *Why* paragraph: two to four sentences that give the
   reason, not a pointer. Each rejected alternative gets one line on why it was rejected.
4. **Size.** Size savings come only from removing duplication, review history and restated tables. Never cut a
   *Why*, an algorithm, a type or an outcome to save bytes.

## 2. Size (replaces R2_RULES §4)

`assemble_plan.py` reports prose (the plan without §42) and §42 separately.
- **Prose.** The soft cap rises to 1,000,000 B for round 3. Prose was 915,678 B after R2. Growth spent on items
  2–3 above is expected. Growth spent on anything else is not.
- **§42 bead table.** Each done_when is at most 800 characters. When a bead needs more, its done_when points at
  the plan section that holds the fixture list.

## 3. Coverage: sweep everything you own, not a sample

Every R3 reviewer and integrator checks every ADR and every bead in its scope:
- **ADRs.** Each has the decision, a *Why* paragraph and its reasoned rejections.
- **Beads.** Could a fresh agent build the bead from the plan alone and know when it is done? Fix any algorithm
  that is cited only externally (`mining §…`, `B4:…`, sibling-repo file and line, MOR pass line). Also fix:
  - undefined types;
  - non-outcome done_whens;
  - missing refusal codes;
  - thresholds without values;
  - layering breaks, meaning a lower-layer crate that uses a higher-layer type.

Each report states its coverage as "ADRs checked n/N; beads checked n/N".

## 4. Growth budget per part (lead, after the first R3 review)

GPT's P3C review proposed +37 KB for an 86 KB chunk. If every chunk grew like that, prose would reach about
1.18 MB. Each integrator therefore keeps its part's net growth at **at most +9% of its R3 extract bytes**:

| Part | Extract | Budget |
|---|---|---|
| lead | 209 KB | +18 KB |
| P2 | 96 KB | +9 KB |
| P3A | 137 KB | +12 KB |
| P3B | 101 KB | +9 KB |
| P3C | 86 KB | +8 KB |
| P4 | 119 KB | +11 KB |
| Part V | 171 KB | +15 KB |

Inside the budget, accept the substance and write it compactly:
- one statement per rule;
- tables in place of prose;
- a type defined once and cited;
- fixtures listed in one place and pointed to.

Do not drop a correctness, self-containment or *Why* item to fit. Instead, cut duplication, history and
restatement elsewhere in the part. Report your net bytes against the budget. If it truly cannot fit, report the
overage and name the items that require it.

## 5. Budget reallocation (lead)

The Part V review needs only about +2 KB of its +15 KB. P3B's review needs about +24 KB, mostly for the 39 ADR
*Why* rewrites and the probe fixes, which §1 says must not be dropped. So P3B's ceiling rises to **+15 KB**, and
Part V's falls to +9 KB. P3B still aims for +9 KB:
- each *Why* is two to four tight sentences;
- cut duplication and restated tables elsewhere in P3B.

One home for the M0 mill types: P5B §33.8 defines the S0 DTOs `AnalogMillNode`, `AnalogMillEvent` and
`AnalogMillUniverse` in `fforest-core::data_contract`, with FMT-MILLU-1. P3B §19 projects `MarketNode` and
`MarketEvent` from them and cites §33.8. P3B does not redefine them.

P2's review needs about +26 KB. About +9 KB of that is the ADR *Why* sweep, and C1 corrects GATE-FCST-03. P2's
ceiling therefore rises to **+15 KB**, with a target of +12 KB.

The projected prose total is now about 998 KB, against the 1,000,000 B soft cap. Every integrator writes
compactly. If the cap is breached, the lead resolves it by cutting duplication across parts in R4, not by dropping
content.

GATE-FCST-03 and GATE-CAL-01 have one owner each: P2 §10 for the gate design, and P4 §27.14/§27.20 for the compute
lines. The lead aligns §2, BET-4, §36, §40.5 and App D.5 after P2 integrates.

## 6. Type-name rulings (lead)

- `MeasUnit` (P2 §8.4) is the measurement-unit type in every part, including P5A §32.8's `SurfaceAxis`,
  `SurfaceHeader` and `MaterialQty`. `UnitRef` names only §13's management-unit reference.
- The core `ValidityBox` is P2's (§8). §14's growth-specific box is `GrowthValidity`.
- Mill product classes use P2's `ProductClass`. `MillProduct` in §33.8 is either an alias of `ProductClass` or is
  removed; the lead's reconciliation pass settles which.
- `CellId` is defined once in §13 (the Landbase cell). Its S0 home is `fforest-core::ids`, next to `Digest32`.
- P3A's budget is +12 KB plus C02, so about +13.7 KB. The regime search with a holdout is owner value, and the
  overage is accepted.

Rulings on the P3B integration (lead):
- **Overage.** The +22.6 KB overage is accepted. It is spent on Whys, types and algorithms, and §1 ranks those
  above size. Round 4 opens with a cross-part de-duplication pass.
- **Infeasible CapitalProgram.** No refusal code. The result is the computed `Infeasible` with a `Blocked` card that
  names each breach (§20.4). It is a domain answer, not a refused request.
- **`registries/kpis.toml`.** Admitted. App. H.1 gains the row (owner §26, `KpiDef` with `rules_version`), and P3B
  §26 cites it.
- **`MandateCard`.** Keeps its name: P4 owns it, and a rename would only churn citations.
- **`MillProduct`.** Retired in favour of `ProductClass`. P5B §33.8 uses `ProductClass` (reconciliation pass).
- **NB-1 and NB-2.** These get ids in WP-06 during bead refresh R3b.
