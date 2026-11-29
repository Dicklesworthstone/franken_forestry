# R3: FrankenSim and its materials database, and what FrankenForestry should consume and add

**Survey date:** 2026-11-27.

**FrankenSim checkout read:** `~/projects/frankensim` at HEAD `fa79f7eb0550e5c0a3af63df5df5819113806056` (2026-11-27).

**franken_mining checkout read:** `~/projects/franken_mining`. Its FrankenSim pin is `20463525d9775a18c1b237d2676f364f367175ab`.

**Method:** read-only. Nothing in either repository was modified.

**How to read the claims.** Every statement here comes from one of four sources:

- a file I read, cited by path;
- a count I ran with `grep`, `awk` or `ls` in this session, marked "(counted)";
- plan text, which says what is intended, not what exists, marked "(plan)";
- my own proposal, marked **[proposal]**.

Things I could not confirm are marked **[uncertain]**.

FrankenSim's own doctrine treats a stronger-than-supported claim as a defect class. This document follows the same rule.

---

## 0. Executive summary

1. **FrankenSim is more than a solver library.** Its addendum describes it as "an epistemic engine for physical claims". It is a pure-Rust (nightly), layered system (L0 substrate to L6 helm). Every answer carries units, seeds, budgets, versions and capabilities (the "Five Explicits"). Every answer also carries a three-colour evidence label: Verified, Validated(regime) or Estimated.
   - For FrankenForestry the main import is this discipline: a typed, provenance-complete, refusal-first claim system. That matters more than any single solver.

2. **The materials database is already the most wood-rich part of FrankenSim.** `data/matdb/seed-v1/` holds 874 bundle directories and about 6,400 claim rows (counted). That includes:
   - 33 USDA FPL clear-wood species from the 2021 Wood Handbook (FPL-GTR-282);
   - sapele and teak from FPL-GTR-190;
   - 4 FPL panel bundles and 4 FPL wood models: equilibrium moisture content (EMC), dry and moist heat capacity, and cross-grain conductivity;
   - about 20 commercial engineered-wood datasheets: LVL, glulam, plywood, OSB, MDF, particleboard, acetylated wood and wood-fibre insulation;
   - about 20 FSRI fire-research thermal profiles of wood products;
   - about 70 tonewood damping packs.

   The runtime already has a working wood moisture law: `crates/fs-material/src/wood_moisture.rs` implements Wood Handbook Eq. 4-5 (Hailwood–Horrobin EMC) and Eq. 5-3 (moisture adjustment of properties).

3. **What the database lacks for forestry.** It has none of:
   - strength values for most species;
   - green-condition values for most species;
   - coefficients of variation;
   - lumber grades or design values;
   - bark, char rate, fuel value, durability or retention laws;
   - kiln schedules or diffusion coefficients;
   - pulp fibre properties;
   - biomass, carbon or allometry data;
   - soil;
   - wildland fuels.

   No ecology, biology or reinforcement-learning-style crate exists. A keyword search for `gym`, `Rothermel`, `allometr`, `ecolog`, `cellulose`, `biomass` and `Hankinson` over `crates/**/*.rs` found no relevant hits. The `gym` hits were substrings such as `MetrologyModel`.

4. **There are strong carriers for forestry physics.** Four existing crates are the most valuable:
   - `fs-porous`: a 1D ALE (arbitrary Lagrangian–Eulerian) heat, moisture and shrinkage solver with a Luikov drying benchmark. It can carry kiln drying.
   - `fs-thermal::enthalpy::pyrolysis`: a virgin-to-char decomposition with a moving-geometry slab. It can carry charring.
   - `fs-atmo`: a log-law wind profile with displacement height and roughness length. It can carry the canopy wind used in windthrow and fire.
   - `fs-system` / `fs-ports`: the component kernel with a conservation ledger. It is the natural kernel for stands as components and for carbon pools as conserved stocks.

5. **The sanctioned pattern for a downstream project is franken_mining's, and it is not a Cargo dependency.** franken_mining's posture is "lift-only until re-convergence". It copies a small number of FrankenSim files, each with a provenance header and a hash guard test (`registries/lifts.toml`, 14 lifts). It mirrors the matdb pattern in its own `fmine-materials` crate.
   - Domain data that belongs in FrankenSim is added *inside FrankenSim* as ordinary seed bundles: source TSV, a `MINING_*.md` guide, a resolver and an `xtask` test, all in one commit (`197a837fca`).
   - FrankenForestry should copy this split exactly.

6. **There is a binding sequencing constraint.** FrankenSim's `AGENTS.md` (operating rules of 2026-11-09) says this: until the `fs-ports` Component contract freezes at v1, accepted upstream work is limited to "compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws".
   - New `*Error`, `*Candidate` and trait counts in `fs-material` and `fs-couple` may not rise (`enumeration-ratchet.json`).
   - So FrankenForestry's first upstream contributions should be **card data plus oracle tests**, not new solvers.

---

## 1. Sources read

| Topic | Path(s) |
|---|---|
| Main plan | `~/projects/frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` (878 lines) |
| Extension plan | `~/projects/frankensim/COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` (3043 lines) |
| Addendum | `~/projects/frankensim/COMPREHENSIVE_ADDENDUM_TO_FRANKENSIM_PLAN.md` |
| Bridge plan | `~/projects/frankensim/COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md` |
| Downstream integration precedent | `~/projects/frankensim/docs/FRANKENTEXTILES_INTEGRATION.md` |
| Materials data | `~/projects/frankensim/data/matdb/seed-v1/` (README.md, 4,723 lines), `data/matdb/kitchen-v1/`, `data/matdb/textile-examples/` |
| Materials docs | `docs/MATERIAL_DATA_INVENTORY.md`, `docs/MATERIAL_DATA_EXPANSION_PLAN.md`, `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md` |
| Materials code | `crates/fs-matdb`, `crates/fs-matdb-store`, `crates/fs-material`, `xtask/src/matdb_pack.rs` |
| Doctrine | `docs/CLAIM_INTEGRITY.md`, `docs/DETERMINISM_CLASSES.md`, `docs/EVIDENCE_PORTFOLIO_DOCTRINE.md`, `docs/CONVENTIONS.md`, `docs/CONTRACT_TEMPLATE.md`, `docs/CERTIFICATE_REGIMES.md`, `docs/MATURITY_LEVELS.md`, `capability-maturity.json`, `AGENTS.md` |
| Instruments | `COMPREHENSIVE_PLAN_FOR_INDISTINGUISHABLE_INSTRUMENTS.md` (2929 lines) |
| Kitchen twin | `COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md` (831 lines, v1.3) |
| Mining consumption | `~/projects/franken_mining/franken-stack.lock`, `registries/lifts.toml`, `registries/lift_drift.toml`, `crates/fmine-materials/`, `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` §13.9, §13.10, §27 |

**Not read, or read only partly [uncertain]:**

- the body of the bridge plan beyond its journeys;
- the GAB internals of `fs-thermochem`;
- the full 112 KB inventory and 149 KB reality-plan documents (I read their headings and relevant sections);
- the exact `Color` variant emitted by `fs-matdb` `material_answer()` for a handbook scalar.

---

## 2. FrankenSim architecture

### 2.1 Layers

The main plan (§§2–4, Appendix A) and `docs/CONVENTIONS.md` define the layers. `cargo run -p xtask -- check-layers` enforces them.

| Layer | Name | Contents relevant to forestry |
|---|---|---|
| L0 | SUBSTRATE | `fs-exec`: two-lane executor on asupersync, `Cx` with cancel token, budgets, arenas. `fs-rand`: Philox counter RNG keyed by *logical identity*, so a per-tree random stream is a natural fit. |
| L1 | BEDROCK | `fs-la`, `fs-sparse`, `fs-fft`, `fs-ivl` (intervals), `fs-cheb`, `fs-ad`, `fs-qty` (compile-time units), **`fs-matdb`** (immutable material claims) |
| L2 | MORPH | Region and Chart, Rep Router. SDF, F-rep, NURBS, mesh, voxel and VDB charts. `fs-query`, `fs-geocon`, `fs-asbuilt`, `fs-atmo` |
| L3 | FLUX | FEEC (finite element exterior calculus), CutFEM, LBM, BEM, port-Hamiltonian coupling, adjoints, UQ. `fs-material`, `fs-porous`, `fs-thermal`, `fs-solid`, `fs-system`, `fs-scenario` |
| L4 | ASCENT | `fs-opt`, `fs-dfo`, `fs-bo`, `fs-race`, `fs-robust`, `fs-surrogate`, e-process racing, certify-or-escalate |
| L5 | LUMEN | rendering (`fs-render`, `fs-viz`, `fs-wasm`). L5 may not depend on L4. |
| L6 | HELM | FrankenScript IR (`fs-ir`), Design Ledger on FrankenSQLite (`fs-ledger`), sessions and capabilities (`fs-session`), governor (`fs-govern`), `fs-matdb-store`, `fs-cli` |

### 2.2 The Decalogue

The main plan's "Decalogue" has ten principles:

- **P1:** pure Rust with Franken-only dependencies.
- **P2:** determinism.
- **P3:** differentiable or certifiable.
- **P4:** budgets first.
- **P5:** structure preservation.
- **P6:** matrix-free.
- **P7:** cancellation-correct.
- **P8:** complexes and cochains.
- **P9:** provenance-complete.
- **P10:** agent-first.

P10 matters most for a "gym". The agent interface is specified in main plan §11.3:

- capability tokens;
- idempotency keys;
- `estimate()` dry runs;
- errors as structured JSON guidance;
- a Design Ledger with time travel, forkable worlds and `explain()` (§11.2, tables: artifacts, ops, edges, metrics, tune, events).

Forkable, replayable worlds with deterministic seeds are exactly what an episodic agent environment needs. FrankenSim does not, however, ship an environment API (reset/step/observe/reward). **[uncertain: I found none.]**

### 2.3 Ambition tags, maturity, gauntlet

**Ambition tags.** `[S]` marks solid work, `[F]` frontier and `[M]` moonshot. Frontier and moonshot work sits behind `frontier-*` and `moonshot-*` feature flags, which are off by default. `docs/CONVENTIONS.md` caps the moonshot portfolio at six.

**Capability maturity** (`docs/MATURITY_LEVELS.md`, `capability-maturity.json`) runs from L1 to L5. The JSON at HEAD contains 10 entries at L1 and 17 at L2, and **nothing at L3 or above** (counted). For example:

- the ledger and coupled multiphysics are L1;
- the bowed, reed and bar instruments are L2;
- `thermal.conduction-solve` was demoted to L2 on 2026-11-24.

FrankenForestry should not describe any FrankenSim capability as production-grade.

**The Gauntlet** (main plan §13) has six stages:

- **G0:** property tests.
- **G1:** MMS (method of manufactured solutions) convergence order. It fails if the observed slope is off by more than 0.2.
- **G2:** benchmarks.
- **G3:** metamorphic tests.
- **G4:** chaos and cancellation.
- **G5:** determinism.

Every crate ships a `CONTRACT.md` and `tests/conformance.rs` (`docs/CONVENTIONS.md`). The contract template (`docs/CONTRACT_TEMPLATE.md`) has these sections:

- Purpose and layer
- Public types
- Invariants
- Error model
- Determinism class
- Cancellation
- Unsafe boundary
- Feature flags
- Conformance tests
- No-claim boundaries
- Golden couplings

**Retired from v1** (bead q61wp.25): IGA, VPM/FMM, turbulence on a mesh, and compressible flow.

---

## 3. The extension framework for new domains

`COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` is the constitution for adding a domain. FrankenForestry needs to know its doctrine D1–D12 (§2) well. The most load-bearing items are below.

- **D2: matter is a typed constitutive graph.** A material is not a bag of numbers. Constitutive laws are typed nodes. `fs-material/src/graph.rs` implements a `ConstitutiveGraph` with an adjoint.
- **D6: correlation predictions are Validated or Estimated, and never promoted by code verification.** A perfectly verified implementation of the Rothermel spread model still yields Estimated spread rates unless a validation regime is attached.
- **D7: reduced fidelity is a lane, not a lie.** A lumped RC kiln model is a legitimate lane if it is labelled as one. This licenses fast stand-level and mill-level surrogates.
- **D8: every new domain ships its adjoint or its excuse.** A forestry law without gradients must state why.
- **D9: verification is not validation.**
- **D10: real machines age and vary.** Saw wear, kiln coil fouling and debarker wear should be modelled as state, not constants.
- **D12: one research bet per proof lane.**

### 3.1 Section templates relevant to forestry

**§5.7 `fs-thermal`.** The field lane is `M_{H_T} Tdot + ... + D0ᵀ M_k D0 T`. It has an RC network lane and treats phase change with enthalpy as the primary variable. The G1 oracle is the Stefan problem. Energy accounting goes through a `LossOwnershipReceipt`.

**§5.10 `fs-matdb` + `fs-tribo`:**

- L1 owns the immutable records: `ObservationDataset`, `PropertyClaim`, `ConstitutiveModelCard` and `ValidityDomain`. L3 adapters own the executable laws.
- The property vocabulary explicitly includes:
  - "moisture sorption, diffusion and swelling";
  - "thermal decomposition, flammability and outgassing";
  - "damping/internal friction".

  The first two are the forestry-critical families.
- An offline L6/xtask compiler does parsing, licence admission and unit normalization.
- Key sentence: "A source citation alone does not automatically make a handbook value Validated."

**§5.13 porous and capillary media:**

- anisotropic Darcy and Brinkman flow;
- Fick and Maxwell–Stefan diffusion;
- sorption with swelling;
- Richards equation and two-phase flow;
- Biot poromechanics.

It insists on distinct types for permeability `k` [m²], hydraulic conductivity and permeance. This is the planned home for wood moisture transport and for soil water. **(plan)** The shipped `fs-porous` is narrower; see §7.

**Appendix B, the Material Card Schema,** defines these Rust structs:

- `ObservationDataset`
- `PropertyClaim<K>`
- `ConstitutiveModelCard`
- `MaterialCard`
- `InterfaceSystemCard`
- `ConstitutiveRuntimeState`
- `StateCheckpointReceipt`
- `PropertyUsageReceipt`

`ConstitutiveRuntimeState` and `StateCheckpointReceipt` are the hooks for *history-dependent* material state. For wood that covers moisture history, mechanosorptive strain and char depth.

**§10 phase roadmap** runs from E0 to E8.

### 3.2 How a downstream domain is supposed to add itself

The expansion plan and the material-data plan define the same delivery loop, in `docs/MATERIAL_DATA_EXPANSION_PLAN.md`, "Delivery steps":

1. Preserve the source.
2. Compile, ingest and query, with refusal outside the validity domain.
3. Run the *existing* consumer against an independent reference.
4. Report by use case.

The same document defines completeness "by the calculation": a bundle is complete when a named calculation can run end to end, not when a table is transcribed.

Its priority table already names forestry-adjacent gaps:

- "B / medium: Douglas-fir and Southern Pine lumber; plywood, OSB and pressure-treated lumber". The unchecked item reads: "Complete one lumber species/grade/moisture condition and one plywood or OSB layup".
- "MDF, particleboard, LVL, glulam and CLT: no dedicated grade/layup bundles". Since then the Kerto, STEICO, MM-HBE, EGGER and Finsa bundles have partly filled this gap.
- "Asphalt/sand/gravel/clay/soil": none.
- "Paper/cardboard": a gap.

The owning tasks are MR14–MR18 in `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md`. That plan's wood-specific items are:

- **MR10:** tensor and multiaxis payloads.
- **MR16:** oriented wood, crystal and soft-contact bundles (bead `ui2if.2.8`).
- **MR19:** spatial nonlinear total-enthalpy transport.
- **MR22:** creep.
- **MR23:** heterogeneous manufactured state.
- The line "Woods: L/R/T frames, moisture, density basis, creep, damping, charring".
- The explicit rule: "Wood must not be assigned an invented metal-like melting plateau."

---

## 4. The addendum and the bridge plan

### 4.1 The addendum

`COMPREHENSIVE_ADDENDUM_TO_FRANKENSIM_PLAN.md` describes FrankenSim as an epistemic engine. Its flywheel combines four proposals:

- certified speculation (Proposal 9);
- tolerance-aware incremental recompute (Proposal 2);
- version control for physics (Proposal 10);
- swarm memory, contracts and tombstones (Proposal E).

The proposals that matter for FrankenForestry:

| Proposal | What it is | Forestry use |
|---|---|---|
| 3: three-colour ledger | Verified / Validated(regime) / Estimated. Composition never promotes, so the weakest input wins. Validated is demoted to Estimated outside its regime tag. Discrepancy probes on fidelity ladders. Implemented as `crates/fs-evidence/src/color.rs` (`enum Color { Verified{lo,hi}, Validated{regime: ValidityDomain, ...}, Estimated }`, `ColorRank`) | Every yield, growth, carbon and price output gets a colour. A growth model fitted to FIA data and run outside its region becomes Estimated. |
| C: value of information (VOI), "the ignorance market" (`fs-voi`) | Prices which uncertainty to reduce | Cruise design: which stands to re-measure, whether to LiDAR-fly, whether to test logs |
| F: objective epistemics (`fs-robust`) | CVaR and robust objectives | Risk-aware harvest scheduling under fire and price risk |
| 6: falsifier pairing; D: Goodhart guard | Every metric has an adversary, and optimized metrics are guarded | An agent gym where the reward is NPV must be guarded against gaming, for example liquidating growing stock |
| 8: declarative queries | Ask for a QoI (quantity of interest), not a procedure | "Board-foot yield of this stand at age 35, with its colour" |
| 11: reality as another chart (`fs-asbuilt`) | Scan registration | Terrestrial and airborne LiDAR of stems and logs |
| 12: evidence packages (`fs-package`, `fs-checker`, `fs-crosswalk`) | Portable, checkable bundles. `fs-crosswalk` maps to ASME V&V and FAA | A carbon-credit or appraisal evidence package mapped onto a registry protocol **[proposal]** |
| 7: wedge / plugin (`fs-conform`) | Conformance harness for outside codes | Wrapping FVS, BehavePlus or another external model as an Oracle |

### 4.2 The bridge plan and the textiles precedent

`COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md` is organized around user journeys:

- Journey A: cooling.
- Journey B: the P2 marquee.

It does **not** describe how downstream repositories consume FrankenSim. The only documented in-repo downstream integration I found is `docs/FRANKENTEXTILES_INTEGRATION.md`. Its rules transfer directly to wood:

- **"Characterized sheet versus constituent fiber."** Fibre composition is not a licence to derive sheet properties, and a fibre modulus in Pa is not a membrane modulus in N/m. The forestry equivalent: **clear-wood properties are not a licence to derive graded-lumber or panel properties.** The seed README says the same: USDA values are "clear-specimen species averages at 12% moisture, not graded-lumber allowables".
- The importer (`scripts/import_franken_textiles.py`) uses only the standard library and runs offline. Python is not a runtime dependency. Selection is by exact ID, with optional SHA-256 source pinning.
- "No second material database, DKT solver, eigensolver, caloric chart, or heat integrator is introduced." Downstream data is lowered into the *existing* owners.
- Air permeability and vapour resistance keep their test-property units "not interpreted as Darcy permeability". The wood-panel analogue is that EN vapour-resistance factors μ are not diffusion coefficients.

---

## 5. The materials database in depth

### 5.1 Pipeline

From `docs/MATERIAL_DATA_INVENTORY.md`, `data/matdb/seed-v1/README.md` and `xtask/src/matdb_pack.rs`:

```
source TSV bundle (manifest.tsv + properties.tsv | interface.tsv | species.tsv | contact.tsv | constitutive.tsv)
   -> xtask matdb-pack   (offline, strict: parsing, licence admission, unit normalization)
   -> normalized binary pack  (FSMATPK material; FSINTPK interface; FSMCDPK v1/v2 material card;
                               FSMODPK model/constitutive; FSSPCPK species)      [not committed]
   -> fs-matdb-store     (FrankenSQLite index; ingest_bundle / ingest_pack with licence pre-pass;
                          seal_corpus / require_sealed)
   -> typed query        (fs-matdb query; Evidence<PropertySample> + PropertyUsageReceipt)
   -> fs-material::state_point resolution  (e.g. orthotropic tensor from FPL ratios)
   -> physical consumer  (fs-plate, fs-conduction, fs-porous, fs-thermal, ...)
```

The CLI entry points, from the seed README:

```
cargo run -p xtask -- matdb-pack --manifest data/matdb/seed-v1/<pack>/manifest.tsv --out x.fsmatpk
cargo run -p xtask -- matdb-catalog --pack X --property P --at axis=v --range AXIS=LOW:HIGH
cargo run -p fs-cli -- --json discover examples/material-discovery/clear-wood-12pct.json pack
```

The header of `xtask/src/matdb_pack.rs` says "This tool boundary owns source-format and redistribution decisions. The runtime fs-matdb crate only admits the normalized artifact."

It also says: "None of these artifacts authenticates chemistry, supplies an evaluator, or proves a reaction mechanism or conservation law." Note that `kinetics-v1` admits only `k(T) = A exp(-T_a/T)` (first order), and `constitutive-v1` "transports explicitly identified arbitrary constitutive laws and dimensioned coefficients" whose admissibility belongs to the runtime law registry.

### 5.2 Size of the corpus (counted at HEAD)

**`data/matdb/seed-v1/`:**

- 874 directories, 873 `manifest.tsv` files.
- Row kinds:

  | Row kind | Count |
  |---|---|
  | validity | 30,393 |
  | uncertainty | 6,321 |
  | scalar | 5,545 |
  | observation | 2,696 |
  | curve | 736 |
  | sample | 37 |
  | surface2d | 3 |

  That gives about 6,321 claim rows (scalar, curve, sample and surface2d).
- Manifest headers: v1 228, v3 637, v5 3, v6 1, v9 4.
- Source headers: `matdb-source` v1 807, v2 3, v3 4.

**Licence strings, top six:**

| Licence | Packs |
|---|---|
| `Attributed-Numerical-Facts-Only-No-Source-Document-License` | 461 |
| `Work-of-the-US-Government-Public-Use-Permitted` | 110 |
| `Published-Scientific-Facts-Attribution-Retained` | 103 |
| `NIST-Public-Information-Attribution-Requested` | 55 |
| `CC-BY-4.0` | 46 |
| `NASA-NTRS-GOV_PUBLIC_USE_PERMITTED` | 27 |

**Sibling corpora:**

- `data/matdb/kitchen-v1/`: dielectrics, foods, gases, kinetics, oils, refrigerants, surfaces.
- `data/matdb/textile-examples/`.

An older inventory snapshot (369 files, 183 manifests, 1,012 claims) is out of date. Use live counts.

### 5.3 Manifest grammar and versions

`xtask/src/matdb_pack.rs` lines 108–116 define manifest headers v1 to v9:

| Version | Name in the compiler | What it adds |
|---|---|---|
| v1 | base | frozen |
| v2 | mapped | `property` and `axis` rename records |
| v3 | typed-axis | an explicit kind per axis |
| v4 | hardness | |
| v5 | sample | sparse coordinate samples |
| v6 | tensor | |
| v7 | strain | |
| v8 | stress | |
| v9 | surface | `surface2d` with declared triangles |

The franken_mining plan says the pack schema is "v8 at 20463525d". HEAD is now at v9, which is one concrete instance of drift.

Manifest records, one each unless noted:

- `pack_id`
- `redistribution permitted <terms>`
- `citation`
- `license`
- one or more `source <id> <relpath> <profile>`, where the profile is one of `material-tsv-v1`, `interface-tsv-v1`, NASA-9, kinetics, species-v1 or `constitutive-v1`
- in v2 and later, `property <source> <canonical> <kind|dimensional>`
- in v2 and later, `axis <source> <canonical> [<kind>]`

### 5.4 Source row grammar (`material-tsv-v1`)

```
observation <obs-id> <specimen description> <source locator> <caveats>
scalar      <claim-id> <obs-id> <property> <value> <unit> constant
curve       <claim-id> <obs-id> <property> <axis> <axis-unit> <unit> <x:y,x:y,...> linear
sample      (source v2) scalar plus >=2 complete coordinates -> exact point validity
surface2d   (source v3) <claim-id> <obs-ids> <property> <axis1> 1 <axis2> 1 <unit> <x:y:z,...> + triangles
uncertainty <claim-id> unstated|<model> ...
validity    <claim-id> <axis> <lo> <hi> <unit>
frame / joint   (orientation frames; joint statistics with covariance)
```

The compiler header says "Every numeric token has a separate explicit unit field; confidence and correlation use the exact basis 1."

For example, a loblolly pine strength row reads `scalar bending-mor wh-strength bending_mor 88000 kPa constant`. Its siblings are:

- `compression_parallel_maximum` 49200 kPa
- `shear_parallel_maximum` 9600 kPa
- `tension_perpendicular_maximum` 3200 kPa
- `side_hardness` 3100 N

The kitchen corpus uses the `constitutive-v1` grammar instead (`frankensim.constitutive-source.v1`):

```
model     <model-id> <law-id> <version> ... zero bounded
parameter <model-id> <name> <value> <unit>
validity  <model-id> <axis> <lo> <hi> <unit>
```

For instance, `data/matdb/kitchen-v1/foods/beef-ribeye-steak/constitutive.tsv` carries:

- a `kitchen-food-proximate-porous` model with water, protein and fat fractions, permeability (`2.5e-16 m^2`), van Genuchten parameters and `krischer_anisotropy`;
- a `gab-sorption-isotherm` model (`x_m`, `c0`, `delta_h_c`, `k0`, `delta_h_k`).

**This is the grammar a forestry growth, allometry or Rothermel card would use.**

### 5.5 Runtime semantics: `fs-matdb` (L1) and `fs-matdb-store` (L6)

`crates/fs-matdb` is about 14.7k lines with a 1,396-line CONTRACT.md. Its main types and rules:

- **`PropertyKey`** is a name plus `Dims`.
- **`Provenance`** refuses an empty source or an empty licence.
- **`PropertyValue`** is `Scalar`, `Curve` or `Surface2D`, with tensor keys.
- **`UncertaintyModel`** is `Unstated`, `HalfWidth` or `RelativeHalfWidth`. `Unstated` is a *marked absence*, not zero.
- **`InterpolationPolicy`** is `LinearInside`, `ConstantWithinValidity` or `TabulatedOnly`. **Extrapolation is never implicit.**
- **Claims** are content-addressed.
- **`JointStatistics`** carries covariance, exposed through `query_joint`. Other query entry points: `query_path_pinned_typed`, and `PreparedSurfaceResponse` with gradients.
- **`SelectionPolicy::SingleClaimOnly`**: conflicting claims refuse rather than average.
- **No-claims:** storing a claim asserts nothing about its truth, and colours are assigned at the query boundary.

`material_answer()` in `src/query.rs` builds:

```
Evidence {
  value: PropertySample { value, dims, quantity, uncertainty },
  numerical, statistical,
  model: ModelEvidence { cards, assumptions: [provenance], validity, discrepancy_rel: 0.0, in_domain: true },
  provenance: <hash of receipt>, ...
}
```

**[uncertain]** I did not trace which `Color` this yields for a handbook scalar with `Unstated` uncertainty. Extension plan §5.10 says a citation alone does not make it Validated.

`crates/fs-matdb-store` provides the store API:

- `MaterialStore::open`, `ingest_bundle`, `ingest_pack`;
- `seal_corpus` and `require_sealed`, with error codes `FS-MATDB-STORE-CORPUS-CHANGED` and `...-NOT-SEALED`;
- queries: `packs`, `properties_of`, `materials_with(property, range)`, `valid_at`, `evaluate`, `evaluate_typed`, `discover`.

`materials_with` and `discover` already answer a common forestry question: "which species have MOE above X at 12% MC?"

### 5.6 Provenance and licensing

Every manifest must carry `redistribution`, `citation` and `license`. `ingest_pack` runs a licence pre-pass. Two postures in the corpus matter for forestry:

1. **`Work-of-the-US-Government-Public-Use-Permitted`** (110 packs). Used for USDA FPL handbook data. Its redistribution text: "public domain in the United States; retain the report number, chapter, table numbers, and URL". It covers FPL, FIA, FVS and RMRS sources.
2. **`Attributed-Numerical-Facts-Only-No-Source-Document-License`** (461 packs). Used for commercial datasheets: Metsä, STEICO, EGGER, Finsa and others. Its redistribution text: "Selected attributed numerical facts and original notes only; source document and table layout are not redistributed".

   Whether this posture can cover *standards* tables is a question for the owner and is **[uncertain]**. The tables in question are AWC NDS Supplement design values, ASTM D2555, AWPA U1 and P-standards, APA/PRG 320, EN 338 and TAPPI.

### 5.7 Uncertainty

FPL handbook averages are stored as `uncertainty <id> unstated`. The observation rows say why. Western hemlock: "The source's general shrinkage coefficient of variation of about 15 percent is not per-value uncertainty." Thermal: "actual conductivity may differ by 20 percent; this is not a statistical confidence interval."

The corpus deliberately **refuses to turn a population coefficient of variation (CV) into a per-value error bar**. FSRI packs carry explicit `*_sd` claims; Metsä Kerto carries `*_fifth_percentile` next to `*_mean`. So population variability is currently represented as *separate claims*, not as an uncertainty model on the mean.

### 5.8 Units and quantity kinds

Units are explicit per token, and the compiler normalizes them. `fs-qty` (`crates/fs-qty/src/semantic.rs`) has:

- semantic kinds, including `pub enum MoistureBasis { DryMass, WetMass, RelativeHumidity }`;
- `Composition(CompositionBasis)`, `Mass`, `MolarMass` and `MassConcentration`.

`fs-material/src/state_point/hygroscopic_expansion.rs` uses `MoistureBasis::DryMass` ("kg water/kg dry solid").

**[uncertain]** The hemlock manifest declares `axis moisture_content moisture_content dimensional`, an untyped dimensional axis expressed in `%`, not a typed `MoistureBasis` kind. The dry-basis meaning lives in the observation prose. Forestry uses wet-basis moisture for green chips and fuel and dry-basis moisture for lumber. A typed basis axis is therefore a priority addition (§11.3).

`fs-qty` needs nightly `generic_const_exprs`. That is why franken_mining marks it "Don't" and builds its own units crate on stable Rust.

### 5.9 Evidence colours at the boundary

Colours come from `fs-evidence` (`color.rs`, `claim_class.rs`, `useful_bound.rs`). The doctrine is in `docs/CLAIM_INTEGRITY.md` and `docs/EVIDENCE_PORTFOLIO_DOCTRINE.md`; see §8.

### 5.10 Axis convention: `instrument-axis-convention.tsv`

Schema: `frankensim.instrument-axis-convention.v1`.

**Axes:**

- **L** = longitudinal (grain): OrthotropicElastic axis 1, and `fs-plate` D11.
- **R** = radial: axis 2.
- **T** = tangential: axis 3.

**Ratio properties** (FPL Table 5-1): `et_over_el`, `er_over_el`, `glr_over_el`, `glt_over_el`, `grt_over_el`.

**Poisson properties** (Table 5-2): `nu_lr`, `nu_lt`, `nu_rt`, `nu_tr`, `nu_rl`, `nu_tl`. The first subscript is the stress direction.

**Derived and basis-dependent properties:**

- `modulus_of_elasticity_bending` is kept as printed (span to depth ratio 14).
- `young_modulus_longitudinal` = 1.10 × bending MOE, because the FPL tabulated bending MOE includes shear deflection and may be raised by 10%.
- `density` = 1000 × SG × 1.12, for Table 5-3a only.
- `specific_gravity` has a table-dependent basis: Table 5-3a uses oven-dry weight over volume at 12%, and Table 5-5a uses green volume.

**Consumer contract:** `fs-plate` `PlateSection::orthotropic`.

This file is the precedent for the L/R/T frame that every forestry consumer should reuse. The same frame serves sawing pattern orientation, drying distortion (cup and twist from tangential versus radial shrinkage) and log stiffness.

### 5.11 Verbatim example: `data/matdb/seed-v1/hemlock-western-fpl-gtr282/`

`manifest.tsv`, complete:

```
frankensim.matdb-manifest.v3
pack_id	hemlock-western-fpl-gtr282
redistribution	permitted	United States Government work (USDA Forest Service Forest Products Laboratory); public domain in the United States; retain the report number, chapter, table numbers, and URL
citation	Forest Products Laboratory (2021), Wood Handbook - Wood as an Engineering Material, General Technical Report FPL-GTR-282, U.S. Department of Agriculture Forest Service, Chapter 5 Mechanical Properties of Wood (C.A. Senalik and B. Kretschmann), Tables 5-1, 5-2, and 5-3a; https://www.fpl.fs.usda.gov/documnts/fplgtr/fplgtr282/chapter_05_fpl_gtr282.pdf
license	Work-of-the-US-Government-Public-Use-Permitted
source	primary	properties.tsv	material-tsv-v1
axis	temperature	temperature	absolute-temperature
property	radial_shrinkage_green_to_ovendry	radial_shrinkage_green_to_ovendry	dimensional
property	tangential_shrinkage_green_to_ovendry	tangential_shrinkage_green_to_ovendry	dimensional
property	volumetric_shrinkage_green_to_ovendry	volumetric_shrinkage_green_to_ovendry	dimensional
property	fiber_saturation_moisture_content	fiber_saturation_moisture_content	dimensional
axis	moisture_content	moisture_content	dimensional
axis	clear_specimen	clear_specimen	dimensional
axis	engineering_reference_model	engineering_reference_model	dimensional
axis	source_test_temperature_known	source_test_temperature_known	dimensional
```

`properties.tsv`, key rows. Long caveat fields are shortened with "..."; values and identifiers are exact.

```
frankensim.matdb-source.v1
observation	wood-shrinkage	Western hemlock clear wood, green-to-ovendry dimensional change	FPL-GTR-282 Chapter 4, Table 4-3, Hemlock/Western, p. 4-8; https://research.fs.usda.gov/download/treesearch/62243.pdf	Independent radial, tangential and volumetric species averages ... The source's general shrinkage coefficient of variation of about 15 percent is not per-value uncertainty. No longitudinal shrinkage, same-specimen covariance, graded-lumber qualification or temperature dependence is supplied.
observation	wood-moisture-model	... Equation (4-9) ... Fiber saturation of 30 percent is the source-authorized approximation when unknown ... S(M)=S0*(1-M/0.30) ...
scalar	shrinkage-radial	wood-shrinkage	radial_shrinkage_green_to_ovendry	4.2	%	constant
uncertainty	shrinkage-radial	unstated	-	-	-	-
validity	shrinkage-radial	moisture_content	0	30	%
validity	shrinkage-radial	clear_specimen	1	1	1
validity	shrinkage-radial	engineering_reference_model	1	1	1
validity	shrinkage-radial	source_test_temperature_known	0	0	1
scalar	shrinkage-tangential	wood-shrinkage	tangential_shrinkage_green_to_ovendry	7.8	%	constant
scalar	shrinkage-volumetric	wood-shrinkage	volumetric_shrinkage_green_to_ovendry	12.4	%	constant
scalar	fiber-saturation	wood-moisture-model	fiber_saturation_moisture_content	30	%	constant
observation	wh-clear-wood	Western hemlock (Tsuga heterophylla) clear straight-grained specimens	FPL-GTR-282 chapter 5 tabulated averages ...	... approximately 12 percent moisture content ... runtime uncertainty stays Unstated; bending MOE ... may be increased by 10 percent ... derived young_modulus_longitudinal ...; axis convention: L longitudinal (grain), R radial, T tangential, matching the instrument-axis-convention file ...; Table 5-3a specific gravity is ovendry-weight over volume-at-12-percent basis, so density = 1000 * SG * 1.12 kg/m3
scalar	et-over-el	wh-clear-wood	et_over_el	0.031	1	constant        (validity moisture_content 12 12 %)
scalar	er-over-el ... 0.058 ; glr-over-el 0.038 ; glt-over-el 0.032 ; grt-over-el 0.003
scalar	nu-lr 0.485 ; nu-lt 0.423 ; nu-rt 0.442 ; nu-tr 0.382
scalar	moe-bending	wh-clear-wood	modulus_of_elasticity_bending	11300	MPa	constant
scalar	young-modulus-longitudinal	wh-clear-wood	young_modulus_longitudinal	12430.0	MPa	constant
scalar	specific-gravity	wh-clear-wood	specific_gravity	0.45	1	constant
scalar	density-12pct	wh-clear-wood	density	504.0	kg/m3	constant
observation	wood-thermal	... equations (4-17)-(4-20) ... Cp in J/(kg K) is 1000*((0.1031+0.003867*T+4.18*0.12)/1.12+12*(-0.06191+0.000236*T-0.000133*12)) ... Transverse conductivity at 297.15 K is G12*(0.1941+0.004064*12)+0.01864 using this bundle's G12=0.45 ... actual conductivity may differ by 20 percent; this is not a statistical confidence interval.
curve	heat-capacity-12pct	wood-thermal	specific_heat_capacity	temperature	K	J/kg/K	280:1537.5487142857143,420:2417.4037142857143	linear
validity	heat-capacity-12pct	temperature 280 420 K ; moisture_content 12 12 % ; engineering_reference_model 1 1 1 ; source_pressure_known 0 0 1
scalar	conductivity-transverse-12pct	wood-thermal	thermal_conductivity_transverse	0.12793060	W/m/K	constant   (validity temperature 297.15 297.15 K ...)
```

What this example teaches:

1. **Validity is point-like where the source is point-like.** Moisture content runs 12 to 12 for elastic ratios, and 0 to 30 for shrinkage. Temperature is a single point for conductivity.
2. **Boolean selector axes** carry qualifications: `clear_specimen`, `engineering_reference_model`, `source_test_temperature_known`.
3. **Derived values show their derivation** (×1.10, ×1.12) in the observation text.
4. **The hemlock entry has no MOR, compression, shear or hardness.** FPL-GTR-282 does publish these for western hemlock **[uncertain: verify the table numbers in GTR-282]**, so it is a free, public-domain addition.

### 5.12 Runtime wood laws already shipped in `fs-material`

`crates/fs-material` is L3, about 634k lines, with 491 test files. Its CONTRACT is split into `contracts/part-NN.md`.

**`src/wood_moisture.rs`:**

- `pub fn equilibrium_moisture_content(card, temperature_k, relative_humidity)` implements Eq. 4-5 (Hailwood–Horrobin). It uses the `wood-emc-hailwood-horrobin-fpl-gtr282` coefficients (W, K, K1, K2 as quadratics in °C), valid from 271.95 to 405.35 K and from 0.05 to 0.95 relative humidity. It is desorption-averaged, with no hysteresis.
- `pub struct WoodMoistureLaw` provides `from_card(card, moisture_content)`, `modulus_factor()` and `density_factor()`. It implements Eq. 5-3: `P = P12 (P12/Pg)^((12−M)/(Mp−12))`.

  It needs per-species `moisture_law_green_*` and `moisture_law_intersection_moisture_content` claims. Only four bundles carry Mp today: maple-sugar, pine-sugar, spruce-engelmann and spruce-sitka (counted). Sitka spruce has `moisture_law_green_bending_modulus 8500 MPa` (from the Table 5-3a green row) and `moisture_law_intersection_moisture_content 27 %` (from Table 5-13).
- Also in this module: `WoodMoistureSource`, `ResolvedWoodMoisture`, `WoodMoistureState::from_card/at_moisture_content`, `moisture_adjusted_property` and `REFERENCE_MOISTURE_CONTENT = 0.12`.

**`state_point/` modules:**

- `state_point/reference_ratios.rs`: `resolve_orthotropic_elastic_state_point_from_reference_ratios` and `OrthotropicPlaneElastic`. These build the full orthotropic tensor from FPL ratios.
- `state_point/hygroscopic_expansion.rs`: `integrate_orthotropic_hygroscopic_expansion`. It integrates principal `d(epsilon)/dM` on a dry-mass moisture axis against an explicit stress-free reference.

**`strength.rs`:**

- isotropic Rankine;
- `orthotropic::{OrthotropicTensileAssessment, OrthotropicTensileLimit}`;
- `tsai_wu::{OrthotropicTsaiWu, ...}`;
- `laminate/strength/tsai_wu.rs`.

There is no Hankinson's formula and no duration-of-load or mechanosorption law; a grep found none.

**Other modules relevant to wood:**

- `creep.rs`: Norton and Arrhenius creep.
- `visco.rs`: Prony and fractional viscoelasticity.
- `laminate.rs`.
- `fiber.rs`: Mander and Menegotto–Pinto uniaxial laws.
- `porous.rs`: a JCA acoustic absorber model, *not* Darcy flow. This is a false friend.
- `adsorption`, `cohesive`, `brittle`, `fatigue`, `phase.rs`.
- `comminution` (the mining Bond law).
- `graph.rs` (`ConstitutiveGraph` with adjoint).

### 5.13 Every wood, wood-product and biological entry (seed-v1 unless noted)

Directory names are exact, from `ls` at HEAD.

**A. FPL clear wood, FPL-GTR-282.** 33 species, each `<name>-fpl-gtr282`:

- ash-white, baldcypress, balsa, basswood-american, birch-yellow
- cedar-northern-white, cedar-western-red, cherry-black, cottonwood-eastern
- douglas-fir-coast, fir-subalpine, hemlock-western, larch-western
- mahogany-african, mahogany-honduras, maple-red, maple-sugar
- oak-northern-red, oak-white
- pine-loblolly, pine-longleaf, pine-ponderosa, pine-slash, pine-sugar
- redwood-old-growth, rosewood-brazilian, rosewood-indian
- spruce-engelmann, spruce-sitka
- stick-hickory-shagbark (it also carries mockernut, pignut and shellbark values)
- sweetgum, walnut-black, yellow-poplar

FPL-GTR-190 adds two imported species: `sapele-fpl-gtr190` and `teak-fpl-gtr190`.

What the clear-wood bundles cover:

- **Full strength set** (MOR, compression parallel maximum, compression perpendicular proportional limit, shear parallel, tension perpendicular, side hardness): only loblolly, longleaf, ponderosa and slash pine (slash lacks tension perpendicular and hardness), northern red and white oak, northern white cedar and subalpine fir.
- **The rest:** elastic ratios and Poisson ratios, MOE, SG, density, shrinkage, fibre saturation point (FSP), Cp and transverse k.
- **Exceptions:** the oaks lack directional ratios. The rosewoods have SG, MOE and shrinkage only.
- **Sapele and teak:** MOE, compression parallel maximum, MOR, shear parallel maximum, side hardness, green-basis SG and work to maximum load. These five imported woods (**[uncertain]** which five) derive density as `rho12 = 1120·G_green/(1−0.6·S_v)`.
- **Shrinkage and FSP:** all 33 FPL bundles carry them. Baldcypress shrinkage comes from FPL-GTR-102.

**B. FPL models and treatments:**

- `wood-emc-hailwood-horrobin-fpl-gtr282`
- `wood-dry-heat-capacity-fpl-gtr282-model`: Cp(T), 280–420 K.
- `wood-moist-heat-capacity-fpl-gtr282-model`: Cp(T, MC), 0–20%.
- `wood-cross-grain-conductivity-fpl-gtr282-model`: manifest v9, a `surface2d` k(G, m) at 297.15 K, with G from 0.31 to 0.78 and m from 0 to 0.24. It has 325 values and 576 triangles, with a stated maximum interpolation difference of 0.0495%.
- `waterborne-preservative-treated-lumber-fpl-gtr282`. Its only scalars:
  - `waterborne_retention_low_threshold 16 kg/m3`
  - `waterborne_retention_high_reference 40 kg/m3`
  - `post_treatment_redrying_standard_temperature_limit 347.15 K`
  - `post_treatment_redrying_temperature_threshold 348.15 K`

**C. FPL panels:**

- `plywood-douglas-fir-fpl-gtr282` and `plywood-southern-pine-fpl-gtr282`: bending MOE and MOR, fibre stress at proportional limit, glue-line shear, rail shear and SG.
- `osb-aspen-pu-1992-mill7-fpl-gtr282` and `osb-southern-pine-biblis-1989-mill1-fpl-gtr282`: bending MOE and MOR parallel and perpendicular, internal bond and SG.

**D. Commercial engineered wood and panels.** These carry the "Attributed-Numerical-Facts-Only" licence unless noted. Property names were checked per pack.

| Product family | Pack | Properties |
|---|---|---|
| LVL | `metsa-kerto-qp-39mm-2023`, `metsa-kerto-qp-75mm-2023` | means and 5th percentiles for density, E0, flatwise bending, edgewise and flatwise shear |
| LVL | `metsa-kerto-s-lvl-2023` | |
| LVL | `steico-lvl-r-39mm-design-guide-2026` | 27 claims, including characteristic strengths and moduli |
| LVL | `steico-lvl-x-39mm-design-guide-2026` | 35 claims, including `swelling_shrinkage_strain_per_wood...` |
| Glulam | `mm-hbe-gl24h-100mm-2024` | spruce GL24h: density mean, joint conductivity, longitudinal and transverse moisture movement |
| Particleboard | `egger-p5-particleboard-18mm-2026`, `egger-p5-particleboard-22mm-2026` | bending, internal bond, surface soundness, thickness swelling, vapour resistance, k |
| Particleboard | `finsa-fimapan-af-38mm-2026` | |
| Particleboard | `kronospan-melamine-faced-p2-18mm-2024` | |
| Cement-bonded particleboard | `kronobuild-betonyp-thermal-reference` | |
| MDF/HDF | `finsa-fibrapan-bio-18mm-2026`, `finsa-fibrapan-model-30mm-2026` | |
| MDF/HDF | `medite-mr-mdf-18mm-mr-ds-en13` | includes screw holding |
| MDF/HDF | `kronobuild-dfp-thermal-reference` | |
| Plywood | `wisa-birch-plywood-18mm-upm007-2026`, `wisa-spruce-plywood-18mm-upm001-2026` | |
| OSB | `kronobuild-osb-superfinish-eco-dry`, `smartply-strongdeck-osb4-30mm-reference` | the SmartPly pack has major and minor MOE and planar shear |
| Modified wood | `accoya-radiata-pine-datasheet-2025` (acetylated) | 13 claims: EMC range, linear shrinkage, Janka, k |
| Wood-fibre insulation | `steico-flex036-v5-2026`, `steico-therm-dry-v2-2026`, `gutex-thermowall-thermal-reference` | |
| Laminates and balsa (thermal) | `beechwood-phenolic-crosslaminate-nist-thermal-reference`, `balsa-6lb-ft3-nist-thermal-reference`, `balsa-11lb-ft3-nist-thermal-reference` | |

**E. Fire-research thermal profiles.** There are 47 `fsri-*` directories in 34 families. The wood and cellulosic families, each in dried and/or unconditioned variants, are:

- basswood-panel, cellulose-insulation, composite-deck-board, engineered-flooring, homasote, mdf, osb, pallet-wood, particleboard, plywood, wood-stud

Each has 8 claims: apparent and local conductivity, specific heat, volumetric capacity, their standard deviations, and normalization density. Separately, `cellulose-insulation-cfast-sp1041` carries density, emissivity, thickness, Cp and k.

**F. Tonewood, instrument and damping packs:**

- **Spruce:**
  - spruce-engelmann-loss-bremaud2012jasa
  - spruce-norway-danihelova2022
  - spruce-norway-loss-bremaud2012
  - spruce-norway-loss-frequency-moisture-merhar2025
  - spruce-norway-loss-frequency-spycher2008
  - spruce-norway-loss-moisture-rate-bremaudgril2021
  - spruce-norway-loss-obataya2020
  - spruce-norway-loss-viala2020
  - spruce-norway-loss-yano1990
  - spruce-norway-viala2020-quarters
  - spruce-sitka-loss-bremaud2012
  - spruce-sitka-loss-moisture-qiu2026
  - spruce-sitka-loss-obataya2001
  - spruce-sitka-loss-obataya2020
  - spruce-sitka-loss-ono1993
  - spruce-sitka-loss-ono1996
  - spruce-sitka-loss-qiu2026
  - spruce-unstated-species-loss-carlier2018
  - spruce-unstated-species-loss-lammlein2020
- **Maple:**
  - maple-bridge-aubert-merhar2020
  - maple-sugar-loss-ono1996
  - maple-sycamore-bremaud2012
  - maple-sycamore-danihelova2022
  - maple-sycamore-lammlein2020-plates
  - maple-sycamore-loss-frequency-spycher2008
  - maple-sycamore-loss-lammlein2020
  - maple-sycamore-loss-moisture-rate-bremaudgril2021
  - maple-sycamore-sonderegger2013
  - maple-sycamore-spycher2008
  - maple-sycamore-wavy-loss-alkadri2018
  - maple-unstated-species-loss-carlier2018
- **Cedar and pine:** cedar-western-red-bremaud2012, cedar-western-red-loss-yano1990, pine-loss-longitudinal-bremaud2012.
- **Rosewood, padauk and Dalbergia:**
  - rosewood-brazilian-barros2019
  - rosewood-brazilian-bremaud2012
  - rosewood-honduran-plates-danihelova-app2015
  - rosewood-indian-bremaud2012
  - rosewood-indian-sprossmann2017
  - rosewood-marimba-bar-bork1999-beaton2021
  - rosewood-orff-xylophone-bars-rucz-jasa2021
  - dalbergia-sp-madagascar-brancheriau2006
  - padauk-heartwood-bremaud-wst2010
  - padouk-bar-chaigne-doutaut1997
  - padouk-ratios-bremaud2010-fpl-mahogany
  - padouk-ratios-bremaud2010-2011-fpl-mahogany
- **Guitar shells:**
  - guitar-cedar-western-red-fpl-gtr282-shell
  - guitar-mahogany-african-fpl-gtr282-laudares2023-shell
  - guitar-rosewood-brazilian-fpl-gtr282-bremaud2011-shell
  - guitar-spruce-sitka-fpl-gtr282-shell
- **Violin shells:**
  - violin-maple-sycamore-sonderegger2013-shell
  - violin-maple-sycamore-sonderegger2013-shell-bridge-merhar2020
  - violin-maple-sycamore-sonderegger2013-shell-declared-lowband
  - violin-maple-sycamore-sonderegger2013-shell-laemmlein
  - violin-maple-sycamore-sonderegger2013-shell-laemmlein-bridge-merhar2020
  - violin-spruce-norway-viala2020-shell
  - violin-spruce-norway-viala2020-shell-declared-lowband
- **Mallets and contacts:**
  - mallet-boxwood-padouk-bar-chaigne-doutaut1997
  - mallet-boxwood-rosewood-bar-doutaut-chaigne-jp4-1994
  - mallet-rubber-padouk-bar-chaigne-doutaut1997
  - contact-boxwood-mallet-on-padouk-bar-chaigne-doutaut1997
  - contact-boxwood-mallet-on-rosewood-bar-doutaut-chaigne1994

These are the corpus's only sources of moisture-, frequency- and direction-dependent loss factors for wood. They are mostly European spruce and maple, not North American timber species.

**G. Adhesives, finishes and resins used with wood:**

- titebond-original-liquid-emulsion
- West System epoxies: west-system-105-205-neat-cured(-reference), west-system-105-207-neat-cured-reference, west-system-gflex-650-neat-cured(-reference)
- 3m-2216-gray-cured-2024, 3m-dp420-black-cured
- henkel-loctite-aa326-seven-day-cure-2020, henkel-loctite-ea9394-cured-2015, henkel-loctite-ea9466-seven-day-film-2025, loctite-aa-h4500-thermtest-23c
- huntsman-araldite-2011-cured-reference
- Varnishes: varnish-mineral-ground-lammlein2021-s1/s2, varnish-oil-copal-lammlein2021-s1/s2, varnish-spirit-shellac-lammlein2021-s1/s2, varnish-stradivari-echard2010-stratigraphy
- Rosins: rosin-glass-transition-woodhouse-euphonics-9-6, rosin-smith-woodhouse-jmps2000, rosin-violin-glass-transition-woodhouse-galluzzo-2025

None of these is a panel or engineered-wood binder (UF, PF, MDI or melamine resin).

**H. Biological, non-wood:**

- **Giant cane (*Arundo*):**
  - cane-arundo-culm-tension-coppolino-unibo2020
  - cane-arundo-damping-scielo-mr20170795
  - cane-arundo-moisture-obataya-wrtn1996 (29 claims, including EMC at 60% RH and extractive effects)
  - cane-arundo-reedblank-mdpi-ma18122759
  - cane-arundo-reedheel-mdpi-ma13204566
  - cane-arundo-vandoren-v12-zener-taillard-aaua2014
  - cane-arundo-wetdry-obataya-jws1999
- bow-hair-horse-pitteroff-woodhouse-acustica1998
- string-gut-woodhouse-lynch-aird-2019, string-gut-harp-twist-lynch-aird-woodhouse-2023
- hammer-felt-abel-stulov2005
- tissue-density-stated-plos-pcbi1004907
- lip-lower-aspiration-luboz-abme2014, lip-perioral-invivo-mdpi-ma17153654, lip-resonance-human-video-newton-thesis2009, perioral-stiffness-chu-barlow-jslhr2009
- **Vocal folds:**
  - vocalfold-felid-rheometry-plos-pone0027029
  - vocalfold-human-cover-shear-chan-rodriguez-jasa-pmc2561277
  - vocalfold-human-elastic-set-alipour-jvoice-pmc3508138
  - vocalfold-human-indentation-jvoice-pmc12180296
  - vocalfold-human-indentation-layers-chhetri-jvoice-pmc2891297
  - vocalfold-human-layers-kelleher-bmmb-pmc3745772
  - vocalfold-porcine-aspiration-mdpi-s21092923
- breath-woodwind-exhaled-coltman1966-nederveen1969
- kitchen-v1 foods. These are plant and animal tissues with porous, GAB and kinetic cards.

The kitchen kinetics set includes `kitchen-v1/kinetics/surface-pyrolysis-charring`. It is a single-step Arrhenius card: A = 8.5e13 s⁻¹, Ea = 162 kJ/mol, onset 473.15 K, char yield 0.24, valid from 453.15 to 673.15 K and water activity 0–0.35. It cites Di Blasi (2008), a *biomass* pyrolysis review, as "[provenance:empirical/borrowed]". It is a food-crust card and must not be reused for wood without a wood source.

**I. Water and related:**

- water-liquid-iapws-sr6-08, water-liquid-janaf-mining, water-liquid-nbs1989-thermochemistry, water-liquid-nmk2014, water-liquid-usgs-b2131
- water-vapor, water-vapor-nasa9-mcbride2002, water-vapor-sutherland-ambient, water-vapor-transport-iapws2008-2011
- oxygen-water-henry-sander2023-rettich2000

These are directly usable for kiln psychrometrics.

### 5.14 What is absent (searched, not found)

No bundle or law exists for any of the following:

- bark;
- char or charring rate for wood;
- lignin, hemicellulose or cellulose as a polymer;
- pulp, kraft yield, paper or paperboard (the expansion plan lists paper and cardboard as a gap);
- soil (franken_mining's plan notes "no rock, ore, soil or tailings bundles");
- biomass heating value or ash;
- decay or durability classes;
- preservative retention laws beyond the two FPL thresholds;
- NDS and grade design values;
- kiln schedules;
- longitudinal conductivity;
- green-condition mechanical properties for most species;
- coefficients of variation as models;
- wildland fuel models;
- stand, tree or allometric data.

---

## 6. How franken_mining consumes FrankenSim

### 6.1 Stack lock

`~/projects/franken_mining/franken-stack.lock`, row `FD-FSIM-00`:

- `posture = "lift"`
- pin `git:20463525d9775a18c1b237d2676f364f367175ab`
- `confined_to = ["fmine-core","fmine-evidence","fmine-numerics","fmine-geom"]`
- `admission_gate = "GATE-FSIM-DRIFT"`
- fallback: "KILL-3: Permanent lift-only..."

Other rows consume `asupersync =0.5.0`, `frankenscipy =0.4.0` and `frankensqlite =0.4.12`.

The mining plan names five postures: **Consume, Subprocess, Lift, Oracle, Pattern**. It records why a Cargo dependency on FrankenSim is refuted (§27.1):

1. asupersync version mismatch (0.5 against 0.6);
2. nightly `generic_const_exprs` in `fs-qty`;
3. a failing workspace check at the pin;
4. out-of-repo path dependencies (FrankenSim's `Cargo.toml` has `asupersync = { path = "../asupersync" }`).

**Gates:**

- `GATE-FSIM-DRIFT` runs quarterly.
- `GATE-FSIM-RECONV` is the precondition for any Cargo dependency. Rule R-3 allows exactly one optional `fmine-simbridge` crate after re-convergence.

**Other rules:**

- R-1: no authority type may mention a FrankenSim type.
- R-2: cancellation by closure.

### 6.2 Lifts registry

`registries/lifts.toml` (schema v2) has 14 `[[lift]]` rows. Each row has:

```
{ source, commit, sha256_at_lift, licence = "LicenseRef-MIT-OpenAI-Anthropic-Rider", target, guard_test }
```

The licence string matches FrankenSim's `LICENSE` ("MIT License (with OpenAI/Anthropic Rider)").

**Lifted sources:**

- `fs-math` `det.rs` and `eft.rs`
- `fs-blake3`
- `fs-rand` Philox
- `fs-evidence` `color.rs`, `claim_class.rs`, `useful_bound.rs`
- `fs-sparse` `lib.rs`, `direct.rs`, `precond.rs`
- `fs-ivl` expansion and predicates
- `fs-rep-mesh` `winding.rs`
- `fs-rep-sdf` `vdb.rs`

There are also five `[[analogue]]` rows: `fs-eproc`, the `fs-evidence` lib, `fs-robust`, `fs-tropical` and `fs-voi`. These are original code written to the same idea, not copies.

Each lifted file carries a header:

```
//! Provenance: frankensim <source> @ <commit>; licence <licence>; Changes: <...>; Left out: <...>
```

Two checks enforce the registry:

- `xtask check-lifts` checks every lift.
- `registries/lift_drift.toml` records re-lift or no-op decisions, checked by `xtask check-lift-drift` in a quarterly workflow.

### 6.3 The `fmine-materials` pattern

`crates/fmine-materials` (K0: `corpus.rs` 605 lines, `cards.rs`, `lib.rs` 120 lines) is a sealed, *private* geomaterial corpus in JSON compatible with `frankensim.matdb-manifest.v1` (`MATDB_MANIFEST_SCHEMA`). Its properties:

- a SHA-256 seal, with a `CorpusChanged` error;
- a confidentiality wall for material non-public information (MNPI);
- `NoClaimInDomain` refusals;
- exact `i128` `ExactQty` and no bare `f64`.

Its `MaterialClass` values are MillLinerSteel, GrindingMedia, Reagent, ProcessWater, CRM, TsfConstructionZone, Geomembrane, Explosive and DomainSummary.

It has L3 `LinearCorrelationCard` laws (for example UCS from Is50, Bond work index, Archard). These are capped at ModelledCalibrated or Uncalibrated, with no promotion.

It copies the *pattern* of `fs-matdb-store` with no `fs-*` dependency.

Mining plan §13.10 sets the boundary: "FrankenMining emits compatible bundles and never edits frankensim's corpus."

The §13.9 disposition facts that transfer to forestry:

- `fs-matdb` is "Pattern + format-compatible export".
- "fs-qty: Don't (nightly)".
- "fs-evidence needs nightly via fs-qty".
- `fs-conduction` can serve as a Darcy seepage twin through the bridge.
- `fs-lbm` has no Bingham fluid.
- `fs-solid` is J2 plasticity only.

### 6.4 How the `MINING_*` entries were added *inside* FrankenSim

This is the template FrankenForestry should copy. The example is commit `197a837fca`, "feat(material): connect published ore Bond tests to milling calculations" (2026-11-03). One commit landed all of the following:

1. **Pack directory** `data/matdb/seed-v1/joanna-hosco-sgs-bond-2011/{manifest.tsv, properties.tsv}`.
   - Licence: "Attributed-Numerical-Facts-Only-No-Source-Document-License", with the SEC EDGAR URL as source.
   - Property: `work_index` in `kW*h/Mg`.
   - Selector axes: composite selector, `temperature_known`, `pressure_known`, `preparation_known`, `operating_ore`, `historical`.
   - Each specimen is its own observation row with integer selector validity and `uncertainty unstated`, with no interpolation or averaging.
2. **Guide** `data/matdb/seed-v1/MINING_BOND_WORK_INDEX.md` (39 lines). Its structure:
   - source identity, table and page;
   - what each coordinate means;
   - units;
   - the commands to compile and use it (`matdb-pack`, the example, `cargo test -p xtask --test mining_bond_sources`);
   - what the resolver keeps and what it refuses.
3. **README** `data/matdb/seed-v1/README.md`, 6 lines added.
4. **Resolver** `crates/fs-material/src/comminution/source.rs`: `resolve_bond_ball_mill`, which requires a `BondSizeDomain`, plus tests.
5. **Example** `bond_grinding_reference.rs`.
6. **Contract** `crates/fs-material/CONTRACT.md`, 15 lines added.
7. **Integration test** `xtask/tests/mining_bond_sources.rs`.

There are now 44 `MINING_*.md` guides in `data/matdb/seed-v1/` (counted), plus `MINERAL_PROCESSING.md`, `MINERAL_THERMOCHEMISTRY.md` and many `xtask/tests/mining_*` tests.

The existing wood tests follow the same shape:

- `xtask/tests/fpl_wood_thermal_models.rs`
- `material_wood_moisture.rs`
- `wood_panel_materials_expansion.rs`
- `wood_panel_thermal_completion.rs`
- `fsri_*_thermal_profiles.rs`

`xtask/tests/` holds 132 test files in total.

---

## 7. Crate survey

Columns:

- **Lines:** raw `.rs` line counts under `src/`, including comments.
- **Tests:** files under `tests/`.
- **Maturity:** my reading of contract status, test depth and `capability-maturity.json`. FrankenSim has no capability above L2.

Every listed crate has a CONTRACT.md.

| Crate | Layer | Lines | Tests | Purpose (one line) | Maturity / forestry relevance |
|---|---|---|---|---|---|
| fs-matdb | L1 | 14.7k | 17 | Immutable material claims, packs, typed queries, joint statistics | Mature core. **The** carrier for all forestry property data |
| fs-matdb-store | L6 | — | — | FrankenSQLite index, seal, discover | Usable; licence pre-pass |
| fs-material | L3 | 634k | 491 | Constitutive laws and state-point resolution (wood moisture, orthotropic, creep, visco, Tsai-Wu) | Very large; wood laws exist. Bound by the enumeration ratchet |
| fs-porous | L3 | 12k | 2 | Conservative 1D ALE deformable multiphase reactive porous solver: heat, capillary, Darcy and Fick vapour, GAB, evaporation, freezing, ALE shrinkage, ROS2 kinetics, van Genuchten and Corey; Slab, Cylinder and Sphere | Thin tests, new (kitchen KM1). Cross-ISA deterministic. G1 includes the Luikov coupled heat-mass drying benchmark. `porous-3d` [F]: up to 4096 cells, anisotropic fibre shrinkage and curling, StageResidual jvp/vjp. **Prime kiln-drying carrier.** No wood references in code |
| fs-thermochem | L3 | 114k | 4 | Typed thermochemical laws, standard state, GAB sorption | GAB exists. Wood EMC lives in fs-material instead |
| fs-thermal | L3 | 122k | 3 | Enthalpy timelines, material birth, thermal contact, implicit networks; `enthalpy::pyrolysis` (virgin to char, slab with moving geometry) | Pyrolysis module self-describes as a reduced first-order model with no "validated PMMA/wood parameter set". **Charring carrier** |
| fs-conduction | L3 | 110k | 240 | Steady FEEC conduction, anisotropic k(T) from fs-matdb | Capability demoted to L2 (2026-11-24). Log and kiln-wall conduction |
| fs-convection | L3 | 9k | 17 | Regime-bounded correlation model cards | Kiln air-side heat and mass transfer coefficients |
| fs-airflow | L3 | 162k | — | Typed fan curves, uncertain loss networks, certified operating-point roots, convection handoffs | Kiln fan and baffle networks; chip-dryer airflow |
| fs-multiphase | L3 | 10.3k | 3 | Wall boiling, condensation, stirred vessel | Pulp digester and steam-heating analogues (weak) |
| fs-gas | L3 | 226k | 45 | Conservative gas dynamics, finite-rate reactors | Combustion of residues; compartment fire |
| fs-atmo | L2 | 15k | 6 | `FlatSiteLogLaw` mean wind (with `scenario_effective_z0`, `displacement_height`), solenoidal modal turbulence, OU evolution, Mann-class spectra | From the Wright Flyer program. **Canopy wind for windthrow and fire**; z0 and d are canopy parameters |
| fs-solid | L3 | 217k | 483 | Elasticity, hyperelasticity, B-bar, CutFEM, J2 plasticity only | Stem and lumber stress; drying stress (with fs-material) |
| fs-plate | L3 | 53k | 54 | Orthotropic DKT plates (`PlateSection::orthotropic`) | Panels; Kirchhoff only a rung for wood (low G) |
| fs-modal | L3 | 36k | 71 | Certified eigenproblems | Tree sway frequency; stress-wave log grading |
| fs-truss / fs-frame | L3 | 10k / 3.1k | 10 / 10 | Ground-structure PDHG; seismic frame flagship | Timber frames (downstream market only) |
| fs-mbd / fs-mbd-material | L3 | 148k / — | — | Rigid and articulated dynamics; material plus volume to SpatialInertia (cylinder and hollow-cylinder constructors) | Log handling, felling-head and forwarder dynamics; log mass and inertia |
| fs-system | L3 | 33k | 41 | Composition kernel: Components joined by connections, state store, interface solve, energy, mass and entropy ledger; `frankensim system <scene.json>` | Contract v0. **The agent-environment-like kernel**; stands and mills as components |
| fs-ports | L3 | 12.5k | 7 | Domain-neutral power ports, streams, conservation accounting | Carbon and mass stock-flow accounting |
| fs-couple | L3 | 1.05M | 1547 | Legacy pairings (being migrated) | Do not add to it (AGENTS.md rule 1) |
| fs-scenario | L3 | 51k | 33 | Typed BC and load-case algebra, seeded ensembles (Dryden, Kanai–Tajimi), canonical IR, entity identity with rebinding receipts | Weather, wind and fire-season scenario ensembles; stable tree IDs |
| fs-uq | L3 | 15.9k | 37 | KL random fields, PCE, QMC, MLMC | Spatial site-index and wood-density fields; growth UQ |
| fs-rand | L0 | 7.4k | 16 | Philox, Sobol | Per-tree and per-stand reproducible streams |
| fs-assimilate | L3 | 14k | 17 | Linear-Gaussian updates, EnSRF | Inventory and LiDAR updating of stand state |
| fs-voi | L4 | 1.7k | 2 | Value of information | Cruise and sampling design |
| fs-eproc / fs-race | L4 | 1.4k / 0.6k | 7 / — | Anytime-valid e-processes; e-racing | Monitoring growth-model drift; racing policies in the gym |
| fs-robust | L4 | 0.6k | 1 | Objective epistemics, CVaR | Risk-averse harvest scheduling |
| fs-opt / fs-dfo / fs-bo | L4 | 17.6k / 17.6k / 8.3k | 20 / 32 / 13 | Problem IR; CMA-ES, BIPOP, Nelder–Mead; GP Bayesian optimization | Bucking, sawing-pattern and silviculture-policy search |
| fs-surrogate | L4 | 13k | 7 | POD, DMD, EDMD in certified bands | Fast kiln and growth surrogates (D7 lanes) |
| fs-regime | L3/L4 | 2.3k | 2 | Buckingham-Pi analysis, validity cards | Regime tags for correlations (fuel moisture, kiln) |
| fs-tropical / fs-schedule-e2e | — | 0.7k / 0.5k | — / 1 | Max-plus critical path and makespan, plus VOI | Mill throughput and bottleneck; harvest logistics DAGs |
| fs-rep-sdf / fs-rep-voxel / fs-query / fs-geocon | L2 | 3.1k / 1.65k / 14k / 1.3k | 1 / 1 / 13 / 1 | SDF (dense, VDB, octree); voxel occupancy, multi-material, EDT, point cloud (`cloud.rs`); closest point, raycast, thickness; certified volume and minimum thickness (exact-distance charts, 256³ cap) | Stem and log geometry, defects as voxels, certified log volume (scaling). `fs-rep-voxel` `DensityField` is a volume fraction, a false friend for wood density |
| fs-asbuilt | L2 | 10.8k | 6 | Scan registration (2D, Kabsch 3D, Umeyama, datum, pose covariance) | LiDAR stem and log scans to model |
| fs-ledger / fs-evidence / fs-session / fs-govern | L6 / L1–L2 / L6 / L6 | 39k / 37k / 27k / 25k | 16 / 16 / 10 / 25 | Design Ledger; colours; sessions and capabilities; governor and claim router | Ledger is L1 maturity. Episodes as forkable worlds |
| fs-package / fs-checker / fs-crosswalk / fs-casebook / fs-conform / fs-vvreg | L6 | 10k / 4k / 0.7k / 1.1k / 3k / 21k | — | Evidence packages, checkers, standards crosswalk, JSON-lines cases, conformance, V&V registry | Carbon and appraisal evidence; external-model oracles |
| fs-lenia-wasm | L5 | 0.9k | — | Continuous Lenia artificial-life field for a CMA-ES explainer | The only "ecology-like" code; a demo, not ecology |

**Ecology-, biology- or agent-environment-like code: none in substance.**

- `fs-lenia-wasm` is a cellular-automaton demonstration.
- `fs-epi-e2e` is *epistemic*, not epidemiology.
- `fs-spececo` is speculation economics.
- `fs-dimine` mines power laws dimensionally.
- `fs-oed-e2e` ("SensorForge") does VOI sensor placement.
- `fs-scene` is a static robot environment (807 lines, 0 tests).

The pieces for an agent environment (fs-system, fs-ledger forking, fs-session tokens, fs-scenario seeds, fs-rand) exist, but nobody has assembled them into reset/step/reward. **[uncertain: I did not read fs-session's full API.]**

---

## 8. Doctrines a downstream project must follow

1. **Claim integrity** (`docs/CLAIM_INTEGRITY.md`).
   - Evidence order: refusal < Estimated < Validated < Verified.
   - Named gap shapes:
     - existence-as-exactness;
     - truncation-as-agreement;
     - real-arithmetic-as-bound;
     - laundering;
     - fail-open;
     - forgeable certificates;
     - domain escape;
     - misused pinning;
     - fail-open-on-unresolved.
   - The no-promotion doctrine, with the RANS example.
   - Under-claiming is never a defect.
   - Forestry traps of this kind:
     - "growth model calibrated in one ecoregion, applied in another" is domain escape;
     - "clear-wood MOR used as a grade allowable" is laundering;
     - "FIA plot means reported as stand truth" is existence-as-exactness.
2. **Evidence portfolio** (`docs/EVIDENCE_PORTFOLIO_DOCTRINE.md`).
   - Seven independent axes, never averaged: numerical verification, cross-code, controlled experimental, blind predictive, field monitoring, transferability, independent reproduction.
   - **Anti-laundering rule 1: field monitoring alone cannot support Validated.** This is decisive for forestry. FIA remeasurements, harvest scale tickets and mill tally data are field monitoring. A growth or yield model needs blind predictive evidence (held-out plots and remeasurements) to reach Validated in a regime.
3. **Determinism classes** (`docs/DETERMINISM_CLASSES.md`).
   - Classes: Deterministic (cross-ISA, transcendentals through `fs_math::det`, listed in `LIBM_DOCTRINE_CRATES`), DeterministicPerIsa, and Fast. `fs-detaudit` audits them.
   - A gym with replayable episodes needs Deterministic for state transitions.
4. **Certificate regimes** (`docs/CERTIFICATE_REGIMES.md`), routed by `fs_govern::claim_router`:

   | Regime | What it certifies | Owner or status |
   |---|---|---|
   | CR-01 | root or event time | fs-ivl |
   | CR-02 | reachability tube | staged |
   | CR-03 | conserved quantity | balance receipt |
   | CR-04 | local stability | |
   | CR-05 | long-horizon mean | fs-eproc + fs-uq |
   | CR-06 | spectrum | |
   | CR-07 | duty-cycle reliability | fs-eproc; rare-event work staged |
   | CR-08 | NoUsefulBound | for long chaotic trajectories |

   For forestry:
   - CR-03 fits carbon pools;
   - CR-05 fits long-run sustained yield;
   - CR-07 fits fire or storm return-period claims;
   - CR-08 is the honest answer for 80-year single-path price-coupled trajectories.
5. **Conventions** (`docs/CONVENTIONS.md`):
   - one crate, one contract plus `tests/conformance.rs`;
   - Franken-only dependencies;
   - unsafe capsules under 300 lines;
   - pinned nightly (`rust-toolchain.toml`: `nightly-2026-07-06`);
   - the libm doctrine;
   - schema freeze (`schema-policy.json`; fs-matdb is a product-boundary crate, so schema changes are governed).
6. **AGENTS.md operating rules of 2026-11-09:**
   - (1) Compose, do not enumerate. Capability lands as a Component, a connection or interface law, or a description plus an oracle test. Do not add `*_with_*` entry points. `check-enumeration` is a ratchet.
   - (2) Behaviour is computed, never put in. No rate or threshold may be chosen from the expected result; fitted values are named as fitted.
   - (3) Source that was never compiled does not land on `main`. A data file that a test reads is covered by that test.
   - Also: RULE 1, no file deletion; RULE 1.1, no machine-hogging runs; RULE 2, `main` only, with no branches or worktrees.
   - ADPT-2026-07: foreign tools only as quarantined out-of-process adapters with Estimate-only authority. This matters if FrankenForestry wraps FVS or BehavePlus.
7. **Errors as guidance and refusal.**
   - `fs-matdb` refuses extrapolation, conflicting claims and missing licences.
   - The kitchen plan's "No-Simulation-Overwriting-Observation" rule: only primary observations (`fs-matdb::ObservationDataset`) may feed `fs-assimilate`. Derived or simulated outputs are type-refused and stay `Color::Estimated`.
   - The forestry analogue: simulated inventories can never be assimilated as if they were cruise data.

---

## 9. The instruments plan's treatment of wood

`COMPREHENSIVE_PLAN_FOR_INDISTINGUISHABLE_INSTRUMENTS.md` is where wood mechanics has been pushed hardest.

**M0.2, passive anisotropic viscoelastic solids.** The plan records the current state:

- OrthotropicElastic exists.
- Loss is frequency-independent.
- "Wood packs store FPL ratios, while the orthotropic resolver needs E1..E3 (state_point.rs:1995)".
- "No temperature/moisture shifts. No WLF/Arrhenius or sorption models".
- Plate material loss refuses anisotropic laws.

The target is a passive Prony tensor in Mandel coordinates with WLF and moisture shift factors and certified modal damping. Work items:

- M0.2-W1: an adapter from FPL ratios to the full tensor;
- M0.2-W2a and W2b;
- M0.2-W3;
- M0.2-W4: temperature and moisture shift;
- M0.2-W5.

**[uncertain]** `state_point/reference_ratios.rs` now exists, so W1 is at least partly delivered. I did not reconcile the plan's status lines with the code.

**Related points in the plan:**

- It coordinates with MR16 wood bundles (`ui2if.2.8`).
- Kirchhoff plates are "only a rung" for wood because shear moduli are low (E_L/G_LT ≈ 15–20).
- "Wood packs carry ratios at 12% moisture only."
- M8-W2c covers wood loss against frequency, direction and moisture (Ono & Norimoto, Obataya, Brémaud), which explains the large tonewood loss set in §5.13 F.

**Transfer to forestry:**

- (a) The ratio-to-tensor adapter and the moisture shift (W4) are exactly what green-to-dry property changes need.
- (b) Stress-wave and acoustic log and stem grading (time-of-flight MOE estimates) reuses the modal and loss machinery. **[proposal]**
- (c) The plan shows that a single high-ambition consumer (instruments) can drive the materials DB forward. FrankenForestry can be that consumer for structural and process wood.

---

## 10. The kitchen twin pattern

`COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md` is version 1.3, dated 2026-11-23, written at HEAD `95a7fba8e8` when there were 193 crates. It is the clearest model of how a whole industry vertical rides on FrankenSim.

- **"Zero Kitchen Crates."** One kernel with generic modules. "Appliances... are typed descriptions (data), never hardcoded appliance solvers."
- **Modules:**

  | Module | Content |
  |---|---|
  | KM0 | sorption and thermophysics, in fs-thermochem plus `data/matdb/kitchen-v1/` |
  | KM1 | fs-porous, a new L3 crate built for this |
  | KM2 | fs-multiphase |
  | KM3 | fs-em |
  | KM4 | radiation, combustion, HVAC |
  | KM5 | cutting and comminution (`fs-solid::cutting`) |
  | KM6 | kernel hardening, the `.fsim` compiler, and EpochOrchestrator dynamic topology on fs-ports/fs-system |
  | KM7 | surrogates, assimilation, standards crosswalk |

- **Qualification ladder KQ0–KQ4**, with null baselines and a blind held-out set of at least 25%.
- **Machine-checked claims:** `kitchen-claims.json`, checked by `xtask check-kitchen-claims`, plus `unknowns.tsv` and `status.json`. `instrument-claims.json` is the instruments sibling.
- **Apps:** `apps/kitchen-explorer` and `apps/kitchen-lab`.
- **Two-plane, out-of-process integration with an external product** (FLDT / vittles.cloud), §8.1:
  - Direct Cargo linking "fails on five simultaneous workspace incompatibilities": edition, resolver, nightly date, unsafe policy, and divergent asupersync/fsqlite pins.
  - Integration goes through a hash-pinned `frankensim` binary: `system|run`, `surrogate compile`, `assimilate`, each `--json`.
  - Payloads are quantized exact-integer receipts plus a BLAKE3 provenance digest.
- **Governance firewall** (§1.4):
  - OEM brand names live only in FrankenSim data. Wire payloads carry anonymized archetype IDs.
  - No raw media or personal data is ingested.
  - Only primary observations feed assimilation.

**Lessons for FrankenForestry:**

1. **Zero forestry crates upstream** where possible. Kilns, debarkers and digesters are descriptions plus cards on generic kernels.
2. **A forestry claims file** (for example `forestry-claims.json`), a qualification ladder FQ0–FQ4 with null baselines, and blind held-out plots and mills. **[proposal]**
   - Example null baselines: "next growth = last periodic annual increment" and "kiln time = schedule nominal".
3. **Two-plane integration.** FrankenForestry's own Rust workspace (asupersync-based, likely with different pins) calls a pinned FrankenSim binary for heavy physics, and lifts small pure kernels. This combines the mining and kitchen patterns. **[proposal]**
4. **A confidentiality wall** like the OEM one: licensed price feeds, landowner data and mill-specific recovery data must not enter FrankenSim's public corpus.

---

## 11. What FrankenForestry should add to FrankenSim's materials DB and solvers

### 11.0 The placement rule

**[proposal]**, derived from §§3, 6, 8 and 10.

**Upstream into FrankenSim** go things that are *physical properties or physical laws of wood, wood products, water, air and soil*, are publicly redistributable, and are useful to more than forestry. They go in as seed bundles plus a `FORESTRY_*.md` or `WOOD_*.md` guide plus an `xtask/tests/` oracle test, exactly as in the mining commit `197a837fca`.

- **Option:** a sibling corpus `data/matdb/forestry-v1/`, like `kitchen-v1`. Seed-v1 is preferred for wood engineering data (it is already there); a sibling suits forestry-specific biological cards.

**Downstream in FrankenForestry** go:

- biological and economic models (growth, mortality, regeneration, allometric volume, prices, costs);
- proprietary or MNPI data;
- the gym API.

These use the `fmine-materials` pattern: a sealed corpus in manifest-compatible format, correlation cards capped at Estimated or ModelledCalibrated, lifts recorded in `registries/lifts.toml` with provenance headers and guard tests, and a stack lock with `posture = "lift"` until re-convergence.

**Timing.** Until the fs-ports Component contract reaches v1, upstream work is limited to *card data and oracle tests for existing leaf laws* (AGENTS.md). New laws in `fs-material` must not raise the `*Error`, `*Candidate` or trait counts (`enumeration-ratchet.json`). So items marked "new law" below are post-v1 or must reuse existing error and trait types.

### 11.1 Materials DB additions

Each item gives: what to add; source and licence posture; schema features needed; carrier.

**A. Complete the FPL clear-wood set, green and 12%, all mechanical properties.**

- *What:* for all species in FPL-GTR-282 Chapter 5 strength tables (the US-species table, Table 5-3a, which the repository already cites, and its companion tables for Canadian and imported species), add for both green and 12% conditions:
  - specific gravity, MOE, MOR;
  - work to maximum load;
  - impact bending height;
  - compression parallel (maximum crushing strength);
  - compression perpendicular (fibre stress at proportional limit);
  - shear parallel;
  - tension perpendicular;
  - side hardness.

  Today only about eight species carry strength, and almost none carry green values. Western hemlock (§5.11) carries none.
- *Also:* the green-condition `moisture_law_green_*` claims and the `moisture_law_intersection_moisture_content` (Mp) per species. `WoodMoistureLaw` already consumes these (Eq. 5-3). The Sitka spruce bundle cites the green bending MOE from the "Table 5-3a, green row" and Mp from "Table 5-13 (Spruce, Sitka)" of GTR-282. Only maple-sugar, pine-sugar, spruce-engelmann and spruce-sitka carry Mp today (counted). With them, every property becomes moisture-adjustable between green and 12% with no new code.
- *Licence:* US Government work, as in the 110 existing packs.
- *Schema:* existing material-tsv-v1 with a `moisture_content` validity axis. Green values need a validity of "≥ FSP" **[uncertain how to encode "green"; existing bundles use 0–30% for shrinkage]**. The SG basis must be explicit per row (green volume versus 12% volume, as `instrument-axis-convention.tsv` already notes).
- *Carriers:* `data/matdb/seed-v1/<species>-fpl-gtr282/` (extend the existing bundles, which keeps one pack per species and source); `fs-material::wood_moisture`; `fs-material::strength` (orthotropic tensile and Tsai-Wu); `xtask/tests/material_wood_moisture.rs`.
- *Species priority for US timberland:* add the commercially dominant species that are missing entirely: shortleaf pine, eastern white pine, red pine, jack pine, lodgepole pine, western white pine, white fir, grand fir, noble fir, Pacific silver fir, balsam fir, black spruce, white spruce, red spruce, eastern hemlock, incense-cedar, Port-Orford-cedar, Alaska yellow-cedar, red alder, quaking aspen, bigtooth aspen, paper birch, American beech, black oak, chestnut oak, southern red oak, water oak, willow oak, live oak, hackberry, American elm, black tupelo, sycamore, black cottonwood and tamarack. **[uncertain: which of these GTR-282 tabulates; GTR-190 Table 5-3 includes most of them.]**

**B. Variability as an uncertainty model, not as a per-value error bar.**

- *What:* the handbook's average coefficients of variation for clear-wood mechanical properties (Table 5-6 in GTR-190 **[uncertain number in GTR-282]**: roughly 10–25% depending on property) as *population-variability* claims. They become `JointStatistics` with covariance between MOE, MOR and SG, or separate `*_cv` claims, following the FSRI `*_sd` precedent.
- Also the handbook's SG-to-property power laws (`P = a·G^b`), which allow within-species prediction from measured density. **[uncertain: confirm they are in GTR-282 Ch. 5.]**
- *Why:* log and lumber grading, yield simulation and the gym's stochastic wood quality all need distributions, and the corpus doctrine refuses to turn a CV into an error bar on the mean (§5.7).
- *Carriers:* `fs-matdb` `JointStatistics` and `query_joint`; `fs-uq` KL random fields for within-stand and within-stem density fields; `fs-rand` for per-tree draws.
- *Schema gap:* an `UncertaintyModel` variant for "population CV with stated distribution family" may be needed. Today the variants are `Unstated`, `HalfWidth` and `RelativeHalfWidth`. Changing them touches a schema-frozen product-boundary crate (`schema-policy.json`), so it needs an owner decision.

**C. Temperature adjustment of mechanical properties.**

- *What:* Wood Handbook Ch. 5 reversible (immediate) temperature effects on MOE, MOR and compression at several moisture contents, and permanent heat-exposure strength loss (curves of strength retained against exposure time and temperature).
- *Carriers:* `curve` or `surface2d` claims (v9) on temperature × moisture. A new `WoodTemperatureLaw` beside `WoodMoistureLaw` in `fs-material/src/wood_moisture.rs` (a new law, so post-v1 or reusing existing error types). Consumers: kiln-stress and fire-exposure calculations.

**D. Thermal properties, fire and fuel value.**

- **Longitudinal conductivity.** Ch. 4 gives a ratio of about 1.5–2.8 times transverse **[uncertain range]**. Today only transverse `k` exists, and `fs-conduction` already accepts anisotropic `k(T)` tensors from fs-matdb.
- **Green and above-FSP conductivity and heat capacity**, extending the cross-grain `surface2d` (G 0.31–0.78, m 0–0.24) above m = 0.24 for green logs and kiln start. *Carrier:* the existing `wood-cross-grain-conductivity-fpl-gtr282-model` pattern.
- **Charring rate and char-depth models.** Wood Handbook Ch. 18 (Fire Safety; chapter number as in GTR-190 **[uncertain for GTR-282]**) gives a nominal charring rate of about 0.6–0.7 mm/min for many softwoods under standard fire exposure, a nonlinear char-depth model, and zero-strength-layer conventions **[uncertain exact constants: transcribe from source]**. The AWC TR10 and NDS Chapter 16 nominal char rate (1.5 in/h) has a different licence posture.
  - *Carriers:* material-tsv-v1 claims for direct use, and `fs-thermal::enthalpy::pyrolysis::slab` with a *wood* virgin-to-char card for physics-based charring. Its doc header says the base model lacks "a validated PMMA/wood parameter set", so this is exactly the missing card.
  - The FSRI wood-product thermal profiles (§5.13 E) supply the measured k and Cp inputs, with standard deviations.
  - *Caveat:* the kitchen `surface-pyrolysis-charring` card is food-domain. Do not reuse it.
- **Heat of combustion and fuel value.** Higher and lower heating value of oven-dry wood and bark by species group (about 19–21 MJ/kg for wood, oven-dry **[uncertain: transcribe from source]**). Moisture correction to as-received LHV is a *wet-basis* law, which needs the typed basis of §11.3.
  - Sources: FPL Ch. 4 or FPL fuel-value technotes (US Government), and USFS biomass energy publications.
  - *Carriers:* seed-v1 claims, plus `fs-thermochem` (standard-state enthalpies) and `fs-gas` for boiler and residue combustion.
- **Ignition and heat-release data** (cone calorimeter) for flammability by species and product, for fire liability. *Carriers:* FSRI-style bundles and `fs-thermal`. **[uncertain public sources beyond FSRI.]**

**E. Durability, decay and preservative treatment.**

- **Natural heartwood durability classes** by species (Wood Handbook Ch. 14, Biodeterioration; chapter number per GTR-190 **[uncertain]**). These are categorical claims. Encoding categories needs a selector-axis convention like the Bond pack's integer selectors.
- **Preservative systems and retentions.** Extend `waterborne-preservative-treated-lumber-fpl-gtr282` beyond its two thresholds: Ch. 15 retention ranges by system (CCA, ACQ, CA, MCA, borates, creosote, pentachlorophenol) and the redrying limits already present.
  - AWPA Use Category (U1) retention requirements are copyrighted standard tables. Their licence posture is **[uncertain]**; ask the owner whether "Attributed-Numerical-Facts-Only" applies.
  - Do not invent a retention-to-service-life law. The README already states "treated lumber still needs measured species/chemical/retention bundles".
- **Decay kinetics** (mass loss against time, temperature and moisture) are a research-grade law. Place them downstream as an Estimated correlation card until sources support otherwise.
- *Carriers:* seed-v1 claims; `constitutive-v1` for decay kinetics; `fs-material` (no current owner for biodegradation state; §11.2 L).

**F. Lumber grades and design values (graded lumber, not clear wood).**

- *What:* NDS Supplement reference design values by species group and grade for visually graded dimension lumber, timbers and MSR/MEL lumber: Fb, Ft, Fv, Fc⊥, Fc, E and Emin, with the adjustment factors CM (wet service), Ct (temperature), CF (size), CD (load duration), Cr (repetitive member) and Ci (incising).
  - The international equivalent is EN 338 strength classes (C16, C24 and others). The existing `mm-hbe-gl24h-100mm-2024` uses the EN 14080 GL24h glulam class.
- *Licence:* NDS (AWC), ASTM D245 and D1990, and EN 338 are copyrighted. **[uncertain posture; needs an owner and legal decision.]**
  - A public-domain route is FPL Ch. 7 (Stress Grades and Design Properties), which describes the ASTM D245 derivation procedure. Applying it to the FPL clear-wood data with strength-ratio and knot rules yields *derived* allowables. These must be labelled as derived (Estimated) and kept separate from published NDS values.
- *Rule:* never derive a design value from clear-wood means without an explicit, named derivation card. This is the textiles "characterized sheet versus constituent fiber" rule (§4.2) and the README's "not graded-lumber allowables".
- *Carriers:* seed-v1 bundles (one per species group, grade and size class, with selector axes for grade and size), and an `fs-material` adjustment law. This fills the expansion plan's unchecked item "Complete one lumber species/grade/moisture condition".

**G. Panels and engineered wood: complete the families and add process-relevant properties.**

- *What:* fill the gaps between FPL panels (two plywoods, two OSBs) and the commercial datasheets:
  - US performance-rated OSB and plywood (APA PRP-108, PS 1, PS 2), with span ratings and design capacities;
  - CLT (ANSI/APA PRG 320 grades, with layup and per-layer properties);
  - US glulam combinations;
  - LSL, PSL and I-joists (ASTM D5055 classes);
  - hardboard and insulation board;
  - US MDF and particleboard grades (ANSI A208.1 and A208.2).
- *Licence:* APA and ANSI documents are copyrighted. Manufacturer evaluation reports or datasheets under the "Attributed-Numerical-Facts-Only" posture, as already used for Metsä and STEICO, are the practical route.
- *Process properties FrankenForestry needs that datasheets lack:*
  - mat density profile;
  - resin content and resin type (UF, PF, MUF, pMDI);
  - press temperature and time windows;
  - flake or strand geometry;
  - linear expansion and thickness swell against relative humidity (the EGGER and Finsa packs carry 2 h and 24 h thickness-swell specifications only).

  These come from FPL Ch. 11 and 12 (Wood-Based Composite Materials and their Mechanical Properties, chapter numbers per GTR-190 **[uncertain]**) and peer-reviewed literature.
- *Resins:* no panel-binder resin bundle exists (§5.13 G). Add UF, PF and pMDI cure kinetics as `kinetics-v1` (first-order Arrhenius only) or `constitutive-v1` cards.
- *Carriers:* seed-v1; `fs-plate` (orthotropic panel bending); `fs-material::laminate` (CLT and plywood as laminates, with layer frames); `fs-porous` (panel hygrothermal response); `fs-thermal` (hot-press heat transfer as an RC or field lane).

**H. Drying: kiln schedules, diffusion and sorption completeness.**

- **Kiln schedules** from the FPL *Dry Kiln Operator's Manual* (Agriculture Handbook AH-188) and FPL-GTR-57, *Dry Kiln Schedules for Commercial Woods* (US Government works). These hold dry-bulb and wet-bulb (or EMC) steps against moisture content for each species and thickness.
  - They are *operating recipes*, not material properties. Encode them as typed `fs-scenario` load-case data (signals against moisture-content triggers), not as matdb claims. **[proposal]**
- **Moisture diffusion coefficients** below FSP, as a function of temperature, moisture and density: the transverse and longitudinal diffusion expressions of Wood Handbook Ch. 4 and Ch. 13 (Siau-type models) **[uncertain exact equations; transcribe]**.
- **Permeability** above FSP (longitudinal much greater than transverse; sapwood much greater than heartwood). Use the distinct `k` [m²] type required by extension §5.13.
- **Sorption hysteresis** (adsorption against desorption). The Hailwood–Horrobin card is "desorption-averaged, no hysteresis". Add adsorption isotherms, or a hysteresis ratio, so that rewetting in storage is modelled honestly.
- **EMC at high temperature** (above 405 K, the current validity limit) for high-temperature and superheated-steam drying **[uncertain sources]**.
- **Drying defects** (checking, collapse, honeycomb, casehardening):
  - Defect *thresholds* are research-grade. Store tension-perpendicular strength at temperature and moisture (from C) and let the stress solver compute.
  - Do not encode defect probabilities as properties (AGENTS.md rule 2: behaviour is computed).
- *Carriers:* `fs-porous` (1D Slab and Cylinder, GAB-type closures, ALE shrinkage, Luikov benchmark, `porous-3d` anisotropic shrinkage); `fs-material::wood_moisture` for EMC; `fs-convection` and `fs-airflow` for the air side; water and water-vapour packs (§5.13 I) for psychrometrics.

**I. Pulp, paper and fibre.**

- *What:*
  - tracheid and fibre length (by species; earlywood and latewood; juvenile and mature wood);
  - coarseness (mg/m);
  - cell-wall thickness;
  - fibril angle;
  - chemical composition (cellulose, hemicelluloses, lignin, extractives, ash);
  - kraft pulp yield against kappa number;
  - basic density as the pulpwood trade basis;
  - for paper and board: grammage, tensile index, burst, compression (SCT/RCT), moisture sorption and hygroexpansion.

  This fills the expansion plan's named "Paper/cardboard" gap.
- *Sources:* FPL publications on fibre properties and pulping (US Government); peer-reviewed sources for kraft yield. TAPPI test methods are copyrighted. **[uncertain posture.]**
- *Carriers:* seed-v1 (fibre and paper properties); `fs-material::sheet` (the textiles `QuadraticMembrane` and `ResolvedSheet` path, which suits paperboard); `fs-plate` (corrugated board as orthotropic plates); `constitutive-v1` cards for pulping kinetics (an H-factor or Arrhenius delignification card; kinetics-v1 is only first order, so a multi-phase delignification law is a new law).

**J. Bark, residues and bioenergy.**

- *What:*
  - bark thickness ratios and bark volume fraction by species;
  - bark density and moisture;
  - bark heating value and ash (bark ash content is much higher than wood);
  - wood-chip and hog-fuel bulk density;
  - sawdust and shavings properties;
  - pellet properties (bulk density, durability, ash), with standard-grade selectors;
  - biochar yield.
- *Sources:* Miles & Smith (2009), *Specific gravity and other properties of wood and bark for 156 tree species found in North America*, USDA FS Research Note NRS-38 (US Government); FPL fuel-value data. **[uncertain: confirm the bark property set in NRS-38.]**
- *Carriers:* seed-v1; `fs-thermochem` and `fs-gas` for combustion; `fs-porous` for chip-pile drying and self-heating (`fs-porous` ships stiff kinetics plus heat, so self-heating of chip piles is in scope as a description plus an oracle **[proposal]**).

**K. Tree-level biological cards: placement depends on the owner's choice.**

- *What:*
  - basic specific gravity by species (green volume, oven-dry mass), the basis for biomass from volume (Miles & Smith);
  - carbon fraction of dry biomass (IPCC 2006 Guidelines, Vol. 4, default about 0.47, with conifer and broadleaf values **[uncertain exact table values]**);
  - wood-to-bark and stem-to-crown ratios;
  - allometric biomass and volume equations: Jenkins et al. (2003) national-scale equations, and the USFS National Scale Volume and Biomass (NSVB) framework used by FIA **[uncertain citation details: verify]**;
  - taper equations;
  - site-index curves.
- *Placement:*
  - Basic density and carbon fraction are *material properties of wood*. They belong in seed-v1, alongside the FPL bundles, on a dedicated SG basis.
  - Allometry, taper and growth are *statistical biological correlations*. Doctrine D6 caps them at Estimated or Validated(regime). Rule 1 of the evidence portfolio (field monitoring alone cannot support Validated) means FIA-fitted equations need blind held-out evidence before any regime colour.
  - They should live in FrankenForestry's own sealed corpus as `constitutive-v1`-compatible cards (the `fmine-materials` `LinearCorrelationCard` pattern). They may be exported upstream as an Estimated "domain summary" set. **[proposal]**
- *Carriers:* seed-v1 for density and carbon fraction; downstream corpus for allometry; `fs-uq` and `fs-rand` for residual variance; `fs-assimilate` for updating from cruise or LiDAR; `fs-asbuilt` and `fs-rep-voxel` (`cloud.rs`) for LiDAR-derived stems.

**L. Soil, water and atmosphere.**

- **Soil.** No soil bundles exist anywhere (the expansion plan lists "Asphalt/sand/gravel/clay/soil" as none; franken_mining notes "no rock, ore, soil or tailings bundles"). FrankenForestry needs:
  - soil texture classes;
  - bulk density;
  - van Genuchten water-retention parameters by texture;
  - saturated hydraulic conductivity;
  - organic carbon;
  - rooting depth;
  - bearing capacity and rut-resistance proxies for harvesting trafficability and road design;
  - erodibility.

  Sources: USDA NRCS soil survey (SSURGO/STATSGO, US Government) and Rosetta-type pedotransfer parameters **[uncertain licence]**.

  *Carriers:* seed-v1 or a `soil-v1` sibling (shared with franken_mining, which also needs soil and tailings); `fs-porous` (van Genuchten and Corey closures already exist, used for food, with Richards-type flow planned in §5.13); `fs-conduction` as a Darcy seepage twin (as franken_mining proposes); `fs-solid` for rutting (J2 only, so no soil plasticity law; a Mohr–Coulomb or Drucker–Prager law is a new law).
- **Water.** The existing IAPWS, NBS and transport packs suffice for kiln psychrometrics and stream temperature.
- **Atmosphere and canopy.** Roughness length z0 and displacement height d as functions of stand height and density (the canopy aerodynamics needed by `fs-atmo::FlatSiteLogLaw`, which already takes `scenario_effective_z0` and `displacement_height`); canopy drag coefficients; crown porosity. These are correlations, so they are Estimated.
- **Climate drivers** (temperature, precipitation, vapour pressure deficit) are data, not materials. They belong in `fs-scenario` ensembles downstream.

**M. Wildland fuels.**

- *What:*
  - Rothermel surface-fire inputs: fuel-model parameter sets (Anderson's 13; Scott & Burgan's 40, RMRS-GTR-153) covering surface-area-to-volume ratio, fuel loads by size class, fuel-bed depth, moisture of extinction, heat content and particle density;
  - live and dead fuel moisture;
  - foliar moisture and crown base height for crown-fire initiation (Van Wagner).

  All are USFS publications (US Government). **[uncertain exact citations: verify.]**
- *Placement:* fuel-model parameters are physical descriptors of fuel beds (`constitutive-v1` cards). The Rothermel spread law is a semi-empirical correlation (Estimated, D6) and needs a law owner (§11.2 E).
- *Carriers:* `constitutive-v1` cards in a sibling corpus; `fs-atmo` (midflame wind via a wind-adjustment factor from the log profile); `fs-regime` validity cards.

### 11.2 Solver and law additions, each mapped to a carrier

**A. Kiln drying (heat and moisture transfer in boards).**

- *Physics:* below FSP, coupled heat and bound-water diffusion; above FSP, capillary free-water flow; EMC boundary from Hailwood–Horrobin; air-side heat and mass transfer; shrinkage.
- *Carriers:*
  - `fs-porous` already has heat conduction, capillary flow, Darcy and Fick vapour transport, sorption isotherms, evaporation, ALE shrinkage and a Luikov drying benchmark on Slab and Cylinder geometry. `porous-3d` [F] adds anisotropic fibre shrinkage and curling.
  - Missing: a wood *description* (board as Slab with L/R/T frame), the wood card set, and an oracle test against a published kiln run or an analytical diffusion solution. That is a "description plus oracle", which is permitted now.
  - `fs-convection` supplies boundary h and h_m, `fs-airflow` the fan and baffle network, and `fs-thermal` the RC lane for the kiln chamber.
  - Kiln schedules run as `fs-scenario` signals.
  - The whole kiln is an `fs-system` Component assembly.
- *Gaps:* the wood EMC law sits in `fs-material`, while `fs-porous`'s sorption uses GAB from `fs-thermochem`. One closure must be chosen per run; do not fit GAB to Hailwood–Horrobin silently. An adapter that lets `fs-porous` call `fs_material::wood_moisture::equilibrium_moisture_content` is an *adapter*, which is permitted now. **[proposal]**

**B. Drying stress, distortion and mechanosorption.**

- *Physics:* shrinkage strain (from `integrate_orthotropic_hygroscopic_expansion`), viscoelastic creep (`fs-material` `visco.rs` with Prony terms, `creep.rs`), and **mechanosorptive creep**, which has no owner today (grep found none). Plus tension-perpendicular strength at temperature and moisture.
- *Carriers:* `fs-solid` for 2D cross-section stress; `fs-material` for the laws. Mechanosorption is a new law, so it is post-v1, or uses `ConstitutiveRuntimeState`/`StateCheckpointReceipt` (extension Appendix B) for its history state. Instruments M0.2-W4 (moisture shift of viscoelasticity) is a shared prerequisite. Cup, crook, bow and twist come from L/R/T geometry in the cross-section frame (`instrument-axis-convention.tsv`).

**C. Stem and log geometry, defects and scaling.**

- *Carriers:*
  - `fs-rep-sdf` (stem as an SDF: tapered, eccentric, swept);
  - `fs-rep-voxel` (multi-material voxels for knots, rot, pith and heartwood/sapwood; `cloud.rs` for point clouds);
  - `fs-asbuilt` (registration of LiDAR or CT scans);
  - `fs-query` (raycasts for sawing-pattern intersection; thickness oracle);
  - `fs-geocon` (certified volume, which gives *certified log scale*);
  - `fs-mbd-material` (`hollow_cylinder` and others; mass and inertia for handling).
- *Gaps:*
  - Log-rule definitions (Scribner, Doyle, International ¼-inch, cubic) are *business rules*, not physics. Keep them downstream, with fs-geocon volumes as input.
  - The 256³ cap on `fs-geocon` certified volume may bind for high-resolution CT logs. **[uncertain]**
  - Knot geometry models (knot as a cone from pith, with the grain deviation around it) are a new geometry description. Grain-angle effects on strength need **Hankinson's formula**, which is absent; this is a new law in `fs-material::strength`.

**D. Bucking, sawing and merchandising optimization.**

- *Carriers:*
  - `fs-opt` (problem IR); `fs-dfo` (CMA-ES or Nelder–Mead for sawing-pattern rotation and offset); `fs-bo` (expensive simulated-sawing evaluations);
  - `fs-race` (e-racing of candidate patterns under stochastic logs, with false-discovery-rate control);
  - `fs-truss`'s PDHG solver, as a precedent for LP-like problems **[uncertain fitness for cutting-stock or dynamic-programming bucking]**;
  - `fs-tropical` and `fs-schedule-e2e` for mill line throughput (max-plus critical path and makespan).
- *Gaps:* bucking is classically dynamic programming over stem segments against a price matrix. No DP or integer-programming owner exists. FrankenForestry should own it, using FrankenSim only for geometry, quality simulation and evidence. **[proposal]**

**E. Fire: member charring, structures and wildland spread.**

- **Member-scale charring.** `fs-thermal::enthalpy::pyrolysis` (virgin to char, implicit conduction coupling, slab with moving geometry) plus a wood pyrolysis card (D above) plus an oracle against the handbook char rate. This is a description plus an oracle.
- **Compartment and structure fire:** `fs-gas` (finite-rate reactors), the FSRI profiles and the CFAST cellulose pack.
- **Wildland surface spread** (Rothermel) and **crown-fire initiation** (Van Wagner) have no owner.
  - They are semi-empirical correlations (D6: Estimated unless a regime is validated) operating on fuel-bed cards (M) and midflame wind from `fs-atmo`.
  - Under "compose, do not enumerate" the right form is a *law* evaluated by a spread Component on a landscape grid. Candidate grid owners are `fs-rep-voxel` and `fs-rep-sdf` (level-set fronts; `fs-xform` has level-set velocity), with `fs-scenario` weather ensembles and `fs-eproc` and `fs-uq` for burn-probability claims (CR-07 reliability-style).
  - `fs-lbm` canopy flow is a possible high-fidelity lane but is not validated for this. **[uncertain]**
  - Whether this belongs upstream is an owner decision. It is generic landscape physics, so upstream is defensible, but it is Estimated-only. **[proposal: start downstream as a lifted-evidence-type law, upstream later.]**

**F. Windthrow and storm risk.**

- *Physics:* critical turning moment (from tree-pulling regressions) against applied wind moment (canopy drag × log-profile wind with gust factors); stem breakage against MOR of green wood (A); natural sway frequency.
- *Carriers:* `fs-atmo` (log-law with z0 and d, turbulence, OU gust evolution); `fs-scenario` (seeded Dryden-type gust ensembles); `fs-solid` and `fs-modal` (stem as a tapered cantilever with crown mass; certified sway eigenvalues); `fs-mbd` (root-plate rotation as a rigid body on a nonlinear spring); green MOR and MOE from 11.1 A.
- *Gaps:* GALES- or HWIND-type mechanistic windthrow models are published but not encoded. Anchorage regressions are Estimated correlations; keep them downstream. Return-period claims use CR-07; long single paths use CR-08.

**G. Stand dynamics, the agent gym and risk.**

- *Carriers:*
  - `fs-system` / `fs-ports`: each stand, or each tree list, is a Component. Harvest, planting and thinning are connection events. Carbon and biomass pools are conserved stocks with an `fs-ports` mass ledger, giving CR-03 receipts for carbon accounting.
  - `fs-scenario` with `fs-rand` (Philox keyed by logical identity, so tree `t` in stand `s` in episode `e` gets a stable stream) for stochastic mortality, regeneration, weather and disturbance.
  - `fs-uq` (KL fields of site productivity and wood density); `fs-assimilate` (EnSRF updates from cruises and LiDAR, primary observations only); `fs-voi` (where to cruise next); `fs-eproc` (anytime-valid drift detection for growth-model residuals); `fs-robust` (CVaR policies); `fs-surrogate` (certified-band emulators of the stand simulator, D7 lanes).
  - `fs-ledger` (forkable worlds, so episodes are branches) and `fs-session` (capability tokens, `estimate()` dry runs, errors as guidance, the agent-first contract).
- *Gaps:*
  - Growth and yield models themselves (FVS variants, individual-tree diameter and height increment, mortality, ingrowth). These are biological correlations: downstream, Estimated or Validated(region) only after blind holdout.
  - The gym's reset/step/observe/reward API is not in FrankenSim and should be FrankenForestry's (a stack lock row with `posture = "lift"` for fs-evidence colour types, as franken_mining does).
  - Reward-hacking guards follow addendum Proposal D (Goodhart guard) and Proposal 6 (falsifier pairing).
  - FVS integration, if wanted, goes through an out-of-process adapter (ADPT-2026-07 pattern, Estimate-only authority).

**H. Pulping and panel pressing (process physics).**

- **Digesters.** `fs-multiphase` (stirred vessel, condensation) and `fs-thermal` as weak analogues; a delignification law is new. Probably downstream, as a reduced lane (D7).
- **Hot pressing of panels.** `fs-porous` (heat and vapour transport in a compressing mat; ALE deformation exists) plus resin cure cards. A description plus an oracle, if a published press-cycle dataset is found. **[uncertain data availability.]**

**I. Sawmill equipment wear and variation (D10).**

- Saw kerf and wear, and kiln coil fouling, as state with `fs-scenario` rebinding receipts. `fs-tribo` (62k lines) and `fs-contact` hold wear and contact laws, but have no wood-cutting card.
- Kitchen KM5 `fs-solid::cutting` (with `atkins-blade-food-cutting` in kitchen-v1 surfaces) is the nearest precedent for a wood-cutting force card. **[uncertain fitness.]**

**J. Carbon accounting.**

- *Physics:* stock and flow conservation in tonnes of carbon (biomass × carbon fraction), pools (live, dead, soil, harvested wood products with decay half-lives), and transfers (harvest, mill residues, combustion).
- *Carriers:* the `fs-ports` conservation ledger, plus `fs-evidence` colours, plus `fs-package` / `fs-checker` / `fs-crosswalk` for registry-protocol evidence packages (Proposal 12).
- Harvested wood product half-lives (IPCC default values) are Estimated parameters in downstream cards. **[uncertain values: transcribe from source.]**

### 11.3 Schema and infrastructure gaps to raise upstream

1. **A typed moisture-basis axis kind.** Lumber uses dry basis, fuel and chips use wet basis, and the atmosphere uses relative humidity. `fs-qty::semantic::MoistureBasis` exists, but the wood manifests declare `moisture_content ... dimensional`. Ask for a v3 axis kind that maps to `MoistureBasis`, and migrate wood bundles.
2. **Specific-gravity basis as a typed qualifier.** Green volume, 12% volume or oven-dry volume. Today it lives in observation prose and in `instrument-axis-convention.tsv`.
3. **A population-variability uncertainty model** (CV with distribution family, and percentiles) distinct from measurement uncertainty. This touches the schema-frozen `fs-matdb`.
4. **Categorical claims** (durability class, grade, fuel model, soil texture). Today these use integer selector axes, as in the Bond pack. Write a convention document for this.
5. **"Green" moisture validity** (above FSP, open-ended). Validity is `[lo, hi]`, so state how to encode "≥ FSP up to saturated" honestly.
6. **Spatially indexed observations** (plot coordinates, stand IDs) for field data. `fs-matdb` observations are specimen-level. Located measurements belong in FrankenForestry's L0, as in mining §13.10 ("L0 located measurements").

### 11.4 Consumption posture

**[proposal]**, consistent with §6:

| FrankenSim asset | Posture for FrankenForestry |
|---|---|
| `fs-evidence` `color.rs`, `claim_class.rs`, `useful_bound.rs` | **Lift**, with provenance header and guard test, as franken_mining did. Avoids the fs-qty nightly dependency |
| `fs-rand` Philox, `fs-math` det, `fs-blake3` | **Lift** (deterministic, cross-ISA; mining already lifted these) |
| `fs-eproc`, `fs-voi`, `fs-robust`, `fs-tropical` | **Analogue**: original code, as mining did |
| `fs-matdb` pack format | **Pattern plus format-compatible export.** Sealed downstream corpus in manifest-compatible TSV or JSON |
| Wood, panel, soil and fuel physical data | **Contribute upstream** into `data/matdb/seed-v1` (or a sibling) via the `197a837fca` recipe |
| `fs-porous`, `fs-thermal`, `fs-conduction`, `fs-solid`, `fs-modal`, `fs-atmo` | **Subprocess**: a pinned `frankensim` CLI with `--json`, two-plane as in the kitchen plan, until GATE-FSIM-RECONV |
| `fs-system`, `fs-ledger`, `fs-session` | **Pattern** now. Consume after re-convergence |
| `fs-qty` | **Don't** (nightly). Use a stable units crate, as mining did |

The pin must be recorded in a `franken-stack.lock` row, with a quarterly drift gate. FrankenSim moved from manifest v8 to v9 between the mining pin and HEAD, so drift is real.

### 11.5 Suggested first five upstream contributions

All are card data plus oracle tests, so they fit the current AGENTS.md menu.

1. **Complete western hemlock, Douglas-fir and loblolly pine** (green and 12% strength, Mp and green moisture-law claims), with an `xtask` test showing `WoodMoistureLaw` moving MOR from green to 12%. Guide: `data/matdb/seed-v1/FORESTRY_CLEAR_WOOD_GREEN_12.md`.
2. **Longitudinal plus green conductivity and the charring rate**, with a char-depth oracle test using `fs-thermal::enthalpy::pyrolysis::slab` and a wood pyrolysis card.
3. **One kiln drying description on `fs-porous`** (a 25 mm hemlock board as a Slab, Hailwood–Horrobin EMC boundary, one FPL schedule step) with an analytical-diffusion oracle and a Luikov cross-check.
4. **Basic density plus carbon fraction for the top US species** (Miles & Smith; IPCC), on a typed SG basis. This also forces the moisture-basis and SG-basis schema discussion (§11.3, items 1–2).
5. **One soil-texture van Genuchten set** (shared with franken_mining), consumed by `fs-porous`, with a Richards-type infiltration oracle where the existing closure supports it.

---

## 12. Uncertainty register

- Table numbers and chapter numbers in FPL-GTR-282 beyond those the repository already cites (Ch. 4 Tables 4-3; Eq. 4-5, 4-9, 4-17 to 4-20; Ch. 5 Tables 5-1, 5-2, 5-3a; Eq. 5-3). In particular: the CV table (5-6 in GTR-190), the fire chapter (18), the biodeterioration and preservation chapters (14 and 15), and the composites chapters (11 and 12).
- Numeric ranges quoted from memory: charring rate about 0.6–0.7 mm/min; HHV about 19–21 MJ/kg; IPCC carbon fraction about 0.47; longitudinal-to-transverse conductivity ratio. All must be transcribed from the sources, not from this document.
- Licence posture for NDS, ASTM, AWPA, APA, TAPPI and EN standards data: an owner decision.
- Which `Color` `fs-matdb` `material_answer()` emits for `Unstated` handbook scalars.
- Whether instruments M0.2-W1 is complete, given that `reference_ratios.rs` exists.
- Whether `fs-geocon`'s 256³ cap binds for log CT data.
- The `fs-session` API surface, and whether any reset/step abstraction exists that I missed.
- LOC and test counts are raw counts at HEAD and drift daily. The repository adds tens of thousands of lines per week, per AGENTS.md's own figures.

---

## 13. File path index

**FrankenSim plans:**

- `~/projects/frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md`
- `~/projects/frankensim/COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md`
- `~/projects/frankensim/COMPREHENSIVE_ADDENDUM_TO_FRANKENSIM_PLAN.md`
- `~/projects/frankensim/COMPREHENSIVE_BRIDGE_PLAN_FOR_FRANKENSIM.md`
- `~/projects/frankensim/COMPREHENSIVE_PLAN_FOR_INDISTINGUISHABLE_INSTRUMENTS.md`
- `~/projects/frankensim/COMPREHENSIVE_PLAN_FOR_COMMERCIAL_KITCHEN_DIGITAL_TWINS.md`

**FrankenSim rules and doctrine:**

- `~/projects/frankensim/AGENTS.md`
- `~/projects/frankensim/docs/CLAIM_INTEGRITY.md`
- `~/projects/frankensim/docs/EVIDENCE_PORTFOLIO_DOCTRINE.md`
- `~/projects/frankensim/docs/DETERMINISM_CLASSES.md`
- `~/projects/frankensim/docs/CERTIFICATE_REGIMES.md`
- `~/projects/frankensim/docs/CONVENTIONS.md`
- `~/projects/frankensim/docs/CONTRACT_TEMPLATE.md`
- `~/projects/frankensim/docs/MATURITY_LEVELS.md`
- `~/projects/frankensim/capability-maturity.json`

**Materials documents and data:**

- `~/projects/frankensim/docs/MATERIAL_DATA_INVENTORY.md`
- `~/projects/frankensim/docs/MATERIAL_DATA_EXPANSION_PLAN.md`
- `~/projects/frankensim/docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md`
- `~/projects/frankensim/docs/FRANKENTEXTILES_INTEGRATION.md`
- `~/projects/frankensim/data/matdb/seed-v1/README.md`
- `~/projects/frankensim/data/matdb/seed-v1/hemlock-western-fpl-gtr282/`
- `~/projects/frankensim/data/matdb/seed-v1/instrument-axis-convention.tsv`
- `~/projects/frankensim/data/matdb/seed-v1/MINING_BOND_WORK_INDEX.md`
- `~/projects/frankensim/data/matdb/seed-v1/joanna-hosco-sgs-bond-2011/`
- `~/projects/frankensim/data/matdb/kitchen-v1/kinetics/surface-pyrolysis-charring/`
- `~/projects/frankensim/data/matdb/kitchen-v1/foods/beef-ribeye-steak/`

**Materials code and tests:**

- `~/projects/frankensim/xtask/src/matdb_pack.rs`
- `~/projects/frankensim/crates/fs-matdb/` (CONTRACT.md, `src/query.rs`)
- `~/projects/frankensim/crates/fs-matdb-store/`
- `~/projects/frankensim/crates/fs-material/src/wood_moisture.rs`
- `~/projects/frankensim/crates/fs-material/src/state_point/reference_ratios.rs`
- `~/projects/frankensim/crates/fs-material/src/state_point/hygroscopic_expansion.rs`
- `~/projects/frankensim/crates/fs-material/src/strength.rs`
- `~/projects/frankensim/crates/fs-material/src/comminution/source.rs`
- `~/projects/frankensim/crates/fs-qty/src/semantic.rs`
- `~/projects/frankensim/xtask/tests/mining_bond_sources.rs`
- `~/projects/frankensim/xtask/tests/material_wood_moisture.rs`
- `~/projects/frankensim/xtask/tests/fpl_wood_thermal_models.rs`

**Physics carriers:**

- `~/projects/frankensim/crates/fs-porous/` (CONTRACT.md)
- `~/projects/frankensim/crates/fs-thermal/src/enthalpy/pyrolysis.rs` and `pyrolysis/slab.rs`, `pyrolysis/slab/charring.rs`
- `~/projects/frankensim/crates/fs-system/CONTRACT.md`
- `~/projects/frankensim/crates/fs-scenario/CONTRACT.md`
- `~/projects/frankensim/crates/fs-atmo/CONTRACT.md`
- `~/projects/frankensim/crates/fs-asbuilt/CONTRACT.md`
- `~/projects/frankensim/crates/fs-evidence/src/color.rs`

**franken_mining:**

- `~/projects/franken_mining/franken-stack.lock`
- `~/projects/franken_mining/registries/lifts.toml`
- `~/projects/franken_mining/registries/lift_drift.toml`
- `~/projects/franken_mining/crates/fmine-materials/` (`src/corpus.rs`, `src/cards.rs`, `src/lib.rs`)
- `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (§13.9, §13.10, §27)
