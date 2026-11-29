# Round-4 cross-part items from Part V (P5A + P5B)

Source: Round-4 integration of `planning/reviews/R4_agy_PartV.md` (`R4-P5-01`..`R4-P5-18`), lead rulings in
`planning/reviews/MO/R4_INTEGRATE_PartV.md`, incoming routes from all six sibling handoffs
(`R4_CROSS_PART_from_{lead,P2,P3A,P3B,P3C,P4}.md`), and independent verification in
`planning/repro/r4_p5_checks.py` (`drift=0`). Part V edited only `planning/plan_parts/P5A.md` and
`planning/plan_parts/P5B.md`; each owner applies its own edits below.

---

## Lead (`planning/plan_parts/P01_lead.md` §0.5, `PH_appendixH_lead.md` H.1, `assemble_plan.py`)

1. **§0.5 (`GATE-REG-01`) — Cite `FFOREST-REF-528` directly.**
   - *Why:* P5A §30.9 and `PART-REGISTERS` now register `FFOREST-REF-528 RegistryCitationMissing (exit 8)` and §31.6
     cites it. Lead §0.5 can now replace its prose pointer to §30.9 with `FFOREST-REF-528`.
   - *Proposed text (§0.5):* Replace the prose pointer to §30.9's registry-citation refusal with `FFOREST-REF-528`.

2. **Appendix H.1 (`PH_appendixH_lead.md`) — Optional row for `registries/studies.toml`.**
   - *Why:* P5A §32.8 defines the concrete `WS-KILN`, `WS-CHAR`, and `WS-STEM` output/axis/unit table inline and
     deliberately omitted the literal path `registries/studies.toml` so `assemble_plan.py --check` (`registry_problems`)
     stays 0. If Lead adds `registries/studies.toml` to Appendix H.1, P5A §32.8 can cite it verbatim on the next pass.
   - *Proposed row (App. H.1):*
     `| \`registries/studies.toml\` | Worker study outputs, axes, and units (\`WS-KILN\`, \`WS-CHAR\`, \`WS-STEM\`) | §32.8 |`

3. **`ADR-SCOPE-02` vs `ADR-SURF-07` reconciliation note (`R4_INTEGRATE_PartV.md` parenthetical).**
   - *Why:* `R4_INTEGRATE_PartV.md` wrote `P5A owns ADR-SURF-07 (ADR-SCOPE-02 becomes its alias)`, whereas P4's
     concurrent integration already retired `ADR-SURF-07` into `P5A §31.3 ADR-SCOPE-02` (`P4.md:1666`), and `P7_lead.md`
     plus `R4_CROSS_PART_from_P4.md` cite `ADR-SCOPE-02`. Retiring `ADR-SCOPE-02` into `ADR-SURF-07` would have created
     a circular tombstone. Part V kept `ADR-SCOPE-02` live in §31.3 (absorbing `ADR-SURF-07`'s *Why* and *Rejected*
     clauses). Record `ADR-SCOPE-02` as the single live owner in the final R4 reconciliation.

4. **Re-assemble generated registers and appendices (`App. H.2`, `App. I`, `§36–§39`).**
   - *Why:* Running `assemble_plan.py` picks up P5A's new `FFOREST-REF-528`, `G-XCHG`, `UA-FA-10`, retired `ADR-SUB-05`,
     updated `KILL-FA-BRIDGE`, and P5B's new `FFOREST-REF-272`, updated `FFOREST-REF-258`, retired `OPEN-DATA-3`, and
     updated `KILL-DATA-01..03`.
   - *Bead items:* See `planning/reviews/R4_PartV_integration.md` §"Bead items for the lead" for the new P-8 canonical
     JSON bead, M0 resolver verb alignment, and 27 bead text refreshes (including `BD-160` `L-05`→`L-06` and `BD-458`
     `fs_material::ResolvedWoodMoisture`).

---

## P2 (`planning/plan_parts/P2.md`: §8.4, §12.4)

1. **§8.4 `QuantityKind` — Confirm coverage of all 57 `seed-v1` matdb properties and 8 axes.**
   - *Why:* P2 §8.4 now defines `QuantityKind` and P5A §32.5 maps every property and axis across all 35 species packs
     plus the Hailwood–Horrobin EMC bundle at `frankensim@f2cc89fb85` (57 unique properties, 8 unique axes, verified by
     `planning/repro/r4_p5_checks.py`) onto ten dimension kinds.
   - *Proposed check (§8.4):* Confirm `QuantityKind` covers (directly or via documented equivalence) `Stress` (`Pa`),
     `Density` (`kg/m³`), `Force` (`N`), `EnergyDensity` (`J/m³`), `SpecificHeat` (`J/kg/K`), `ThermalConductivity`
     (`W/m/K`), `Temperature` (`K`), `InvTemp` (`K-1`), `InvTemp2` (`K-2`), and `Dimensionless` (`1` / `%`).

2. **§12.4 `DeterminismClass` — Confirm 4-variant closure across P2, P3C, and `BD-041`.**
   - *Why:* `R4_CROSS_PART_from_P2.md` keeps the 4-variant `DeterminismClass` (`Exact`, `BitwisePortable`,
     `DeterministicPerIsa`, `ThreadVariant`), matching `BD-041` and P5A §30.8 `KernelCtl.determinism`, whereas
     `R4_CROSS_PART_from_P3C.md` had proposed 3 variants (`Exact`, `DeterministicFloat`, `SeededStochastic`). Confirm
     the 4-variant enum remains canonical everywhere.

*(Note: P2's concurrent integration already resolved `KnowledgeState`, `FMT-SETTLE-1`, `SettlementReceipt`,
`UpdateUnit`, `LossSpan`, and `RecordTime` single-ownership in §8.5; Part V updated P5A §30.6/§31.5 and P5B §33.4/§33.9
to consume them directly and removed the duplicate `RecordTime` alias from P5B §33.4.)*

---

## P3A (`planning/plan_parts/P3A.md`: §14.3 / `BD-160`)

1. **`BD-160` (`WP-05`) — Lift ID typo (`L-05` → `L-06`).**
   - *Why:* `BD-160` `done_when` writes *"L-05 Sobol/Owen spans at most 10 axes"*, whereas in P5A §31.7 `L-05` is
     `fs-ivl` geometric predicates and **`L-06`** is `fs-rand/src/qmc.rs` Sobol/Owen QMC (routed to Lead for bead
     refresh; flagged here so P3A §14 prose stays strictly on `L-06`).

*(Note: P3A's concurrent integration already retired `UA-FSIM-QMC` → `UA-FSIM-13`; Part V applied both P3A routes
into P5A §31.5 `regime < schedule < value` and P5B §33.6/§33.8 `FFOREST-REF-258` + `FiaPairCorpus`.)*

---

## P3B (`planning/plan_parts/P3B.md`: §19.3, §19.14)

1. **Confirmation of applied P3B routes (no further P3B edit needed unless drift appears).**
   - P5A §30.6 `FF-NX-00` updated to *"zero traded flow when every bid < every ask; bypass carries untraded supply"*.
   - P5A §31.5 records M2 `fforest-woodflow` / `fforest-mill`, `regime < schedule < value`, `woodflow < capital`, and
     M4 `fforest-capital`.
   - P5B §33.8 keeps `residue_outlets` as S0 `AnalogMillNode.id` alias strings wrapped by §19.3 and `practical.unit`
     feeding §19.3 `CapacityTriple.per` with no rescaling.
   - P5B §33.11 and `PART-REGISTERS` retire `OPEN-DATA-3` cleanly into P3B §19.14 `OPEN-MKT-2` (`Default: see
     OPEN-MKT-2`), and Appendix E.4 routes the 2026-11-18 CVD & §232 stacking decision to `OPEN-MKT-2`.

---

## P3C (`planning/plan_parts/P3C.md`: §24.3, §25.4, §25.7)

1. **§12.4 / P3C `DeterminismClass` reconciliation.**
   - *Why:* `R4_CROSS_PART_from_P2.md` affirms the 4-variant `DeterminismClass` (`Exact`, `BitwisePortable`,
     `DeterministicPerIsa`, `ThreadVariant`) used by `KernelCtl` (§30.8) and `BD-041`; align any P3C citations that
     used the 3-variant names (`DeterministicFloat`, `SeededStochastic`).

2. **Confirmation of applied P3C routes (no further P3C edit needed unless drift appears).**
   - P5B §33.3 `ADR-DATA-09` absorbed retired `ADR-FIELD-01`'s *Why* and *Rejected* clauses, and P5B §33.5 `INV-DATA-7`
     replaced `ADR-GYM-10` with `P3C §21.3 ADR-RISK-01`.
   - P5A §34.3 Cases 3, 6, and 12 and §34.4 `UA-FA-9`/`UA-FA-10` now match P3C §25.4/§25.7 verbatim (`b91345bc`
     `external_subledger.toml` independently confirmed Original-only extension tag 30).

---

## P4 (`planning/plan_parts/P4.md`: §28 COI allocation, §28.11, §29.3, §29.9)

1. **§28 COI allocation — Uncited registered guard `G-COI-ALLOC` (observed in `check_xrefs.py`; not edited by Part V).**
   - *Why:* `planning/tools/check_xrefs.py` on the assembled plan reports `G-COI-ALLOC` (`P4.md:1711`) as the **only**
     remaining cross-reference problem across all 19 plan parts (refs=0, ids=0, verbs=0, uncited=1; P5A=0, P5B=0).
     (Also flagged in `R4_CROSS_PART_from_P2.md`.)
   - *Proposed fix (P4 §28):* Cite `G-COI-ALLOC` explicitly at its owning COI allocation check outside its definition
     line/register row.

2. **Confirmation of applied P4 routes (no further P4 edit needed unless drift appears).**
   - P5A §30.3 retired `ADR-SUB-05` into `P4 §29.3 ADR-SURF-02`, P5A §31.3 `ADR-SCOPE-02` absorbed retired
     `ADR-SURF-07`'s *Why* and *Rejected* clauses, P5A §30.9 aligned `FFOREST-REF-571`'s predicate, and P5B §33.7 kept
     `data resolver list` and `data resolver snapshot` at M0 while recording M2 `BD-431` / `G-PUBAUTH` reconciliation.
