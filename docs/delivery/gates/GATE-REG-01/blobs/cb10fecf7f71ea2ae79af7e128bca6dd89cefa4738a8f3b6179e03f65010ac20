## Appendix H. Registries and persisted formats

### H.1 Registries

Each owner column names a plan section that cites the exact path. §0.5 defines GATE-REG-01. Pinned franken_accounting
tables (`exit_codes.toml`, `rounding_laws.toml`, its `sod_policy.toml`) and forestry's `registries/sod_policy.toml`
(§28.9) are separate.

| Registry | Rows are | Owner | Generated or checked |
|---|---|---|---|
| `registries/verbs.toml` (FMT-VERBS-1) | BD-108 resolver, BD-285 score | §29.4 | CLI/MCP parity, GATE-PARITY-01 |
| `registries/refusals.toml` | §11.4 codes; BD-040 owns 330 | §11, App. I | refusal enum; GATE-ENV-01 |
| `registries/action_classes.toml` (FMT-ACLASS-1) | action classes with risk tier, veto window, quote life and mandate eligibility | §28.5 | `fforest-authz` |
| `registries/ids.toml` (FMT-IDS-1) | typed ids (BD-030) | §12.4 | 110 on wrong kind; §29.8 explain |
| `registries/refclass.toml` (FMT-REFCLASS-1) | reference classes (BD-048) | §7.4 | G-UU; GATE-CLAIM-02 |
| `registries/units.toml` (FMT-UNITS-1) | units and exact constants (BD-032) | §8.4 | `fforest-core::units` |
| `registries/dimensionless_params.toml` | reviewed INV-UNIT-1 exemptions: one `[[param]]` row (path, fn, param, reason) per dimensionless bare `f64`/`f32` parameter of an S0/K public fn (BD-032) | §8.6 | `xtask check-claims` |
| `registries/products.toml` (FMT-PRODUCT-1) | extensible edition-pinned product specs, grades, treatment use categories and scale rules (BD-703) | §17.4 | `fforest-market::market`; 161 |
| `registries/protocols.toml` (FMT-PROTOCOL-1) | protocol editions pinned by URL and SHA-256 (BD-477) | §22.4, §23 | renderers; 125 edition-mix |
| `registries/rights_compat.toml` (FMT-RIGHTSCOMPAT-1) | parcel right-pair compatibility defaults and instrument overrides (BD-481) | §22.5 | `check_bundle`; GATE-CARB-03; 124 |
| `registries/dialects.toml` (FMT-DIALECT-1) | source and field dialects: column → `Qty` unit, basis, support, vintage | §33, §24 | `fforest-ingest` |
| `registries/ecounit_crosswalk.toml` | OPEN-LB-6 rows: ECOMAP07 `MAP_UNIT_SYMBOL` → FVS-SN eco unit (`sn/dgf.f:1039-1112` at `5315d09e`), `admitted` (BD-126) | §13.4 | `fforest-landbase` EcoCrosswalk; committed-registry test |
| `registries/m0_week1_mirror.toml` (FMT-MIRROR-WEEK1-1) | Week-1 pins and terms | §33.8, BD-115 | GATE-DATA-02 |
| `registries/presale_headers.toml` (FMT-PRESALE-1) | pre-sale volume-table header patterns by source | §33.8, BD-104 | KILL-FCST-2 audit (BD-290) |
| `registries/card_conventions.toml` (FMT-CARDCONV-1) | card pack conventions: pack, axis, basis, citation | §32.5 | FrankenSim card lift; GATE-CARD-01b |
| `registries/mill_events.toml` (FMT-MILLEVT-1) | dated mill openings, closures and curtailments, citing mirrored primary documents by sha256 | §33.8 | `AnalogMillUniverse`; GATE-DATA-03 |
| `registries/mirror_identity.toml` (FMT-MIRROR-ID-1) | owner-set contacts | §33.7, BD-098 | GATE-DATA-02 |
| `registries/resolvers.toml` (FMT-RESOLVER-1) | stream contracts (BD-108 M0 rows; BD-296 M1 FIA rows; BD-420 M2 rows) | §33.7 | resolver leaves; WP-13 runner |
| `registries/measurements.toml` (FMT-MEAS-1) | observation-operator error models and costs (BD-161; the `scale-check` row, BD-887) | §14.4 | observation operators; VOI |
| `registries/measurement_protocols.toml` (FMT-MEASCARD-1) | WP-19 protocol cards: kind, FMT-MEAS-1 row, source, licence tier, uses, labels (BD-622) | §14.4 | `xtask check-measurement-protocols`; program C menu (BD-638) |
| `registries/elicitation_protocols.toml` (FMT-ELICIT-1) | elicitation protocols keyed by §15.4 `RuleId` (BD-171) | §15.4 | `Elicited` cards; human-only (§29.4) |
| `registries/baselines.toml` (FMT-BASELINE-1) | frozen task slate (BD-238) | §27.8 | gym admission |
| `registries/tasks.toml` (FMT-TASK-1) | frozen task and per-contrast validity witnesses | §27.4 | gym admission |
| `registries/known_answers.toml` (FMT-KA-1) | frozen known-answer fixture manifest (BD-732) | §27.12 | BD-243 `xtask check-ka`; refusals 218, 630 |
| `registries/truth_families.toml` (FMT-TRUTHFAM-1) | admitted members (BD-235) | §27.6 | BD-300; refusal 620 |
| `registries/detectors.toml` (FMT-DETECTOR-1) | §27.11 detector perturbation specs (BD-242) | §27.11 | hashed into `TaskContract.detectors`; gym admission |
| `registries/kpis.toml` (FMT-KPI-1) | KPI defs and dated `KpiRuleEdition` rows (`CashBridge`/QoE/FFO, `BD-583`) | §26.8 | `fforest-market::market`; 512 as-of check |
| `registries/gates.toml` (FMT-GATE-1) | frozen definitions/runs | §36.1, BD-007/540 | GATE-REG-01 |
| `registries/lifts.toml` (FMT-LIFT-1) | lift and analogue rows | §31.7, BD-017 | GATE-LIFT-01 |
| `registries/allowlist.toml` (FMT-ALLOW-1) | unlocks and contract inventory (§31.6) | §31.8, BD-004 | BD-003 |
| `registries/hosts.toml` | owner-set `[[host]]` rows: id (`HostId`), kind (`local` or `build`), os, arch; a receipt from any other host fails (240) | §31.10, ADR-SCOPE-05, BD-007 | `xtask gate record`; `xtask ci verify-receipt` (BD-021) |
| `registries/kernels.toml` | kernels with determinism class and cost budget | §12, §27.14 | `check-det`; cost gates |
| `registries/upstream_asks.toml` (FMT-ASK-1) | UA-* asks and fallbacks | §34.4, BD-454 | GATE-SUB-02 |
| `registries/sources.toml` (FMT-DATASRC-1) | data sources with vintage, licence tier, paywall and per-product `EvidenceMethod` | §33.7, App. E | `fforest-ingest`; `fforest data catalog` |
| `registries/crs.toml` (FMT-CRS-1) | CRS and coordinate-operation rows copied from a pinned EPSG dataset version (BD-136) | §13.4 | `fforest-geo` (ingest only); 132, 157 |
| `registries/requirements.toml` (FMT-REQSET-1) | obligation requirement sets: edition, binding, locator, applicability | §23.4 | `fforest-obligations` |
| `registries/signature_acts.toml` (FMT-SIGACT-1) | signature class, jurisdiction and approvers | §28.6 | authz |
| `registries/sod_policy.toml` | per action class: preparer and approver roles, independence, approver evidence, worlds | §28.9 | `fforest-authz`; 318 on a breach |
| `registries/noclaim_allowlist.toml` | technical phrases exempt from G-NOCLAIM-1, each naming its technical object | §11.5 | the no-claim lint; FFOREST-REF-491 |
| `registries/attacks.toml` (FMT-ATTACK-1) | synthetic sealer controls | §27.20, BD-086/252 | GATE-SEAL-01 |
| `registries/planted.toml` (FMT-PLANTED-1) | planted PX, NC and foil fixtures (BD-244) | §27.13 | GATE-GYM-PX-01, GATE-GYM-FOIL-01 |
| `registries/layers.toml` (FMT-LAYER-1) | crate/module layer edges | §31.5, BD-005 | GATE-LAYER-01; BD-013 |
| `registries/crossings.toml` (FMT-CROSS-1) | INV-SUB-1 crossings: closures, direction, formats, owner | §30.5, BD-016 | `xtask check-crossings`; G-XCHG; GATE-SUB-01 |
| `registries/tax_rules.toml` (FMT-TAXRULE-1) | tax rule editions for after-tax scores (§194, §611, §631) | §25.4 | GATE-ACCT-01 |
| `registries/acct_policy.toml` (FMT-ACCTPOL-1) | dated financial-accounting policy editions (incl. FASB ASU 2026-02 Topic 818, BD-702) | §25.4 | `fforest-acctpack`; 508 |
| `registries/distribution_targets.toml` (FMT-DISTTGT-1) | releases; empty at M0 | §30.7, BD-015 | G-RIDER |
| `registries/claim_ceiling.toml` | claim × milestone × condition gate, generated from §40.7 | §40.1 | G-CEIL-1 |
| `registries/programs.toml` | one `[[program]]` row per §5.3 expansion program (bridge stage, first experiment, evidence and authority class, target, dependencies, stop rule) and `[[outcome]]` records (program, experiment, outcome, evidence_ref) | §5.3 | `xtask check-programs` (BD-635); GATE-REG-01 |
| `registries/partners.toml` | partner, data scope, terms digest, licence tier, labels, permitted worlds, retention, erasure, expiry, each requested real-world eligibility, `granted`, `requested`, `lead_time_days` [p50, p90], `dependents` (bead or capability ids) and `ratified` | §40.8 | `xtask check-partners` (BD-620); `xtask schedule` agreement nodes (BD-627) |
| `registries/capabilities.toml` | capability specifications: inputs, outputs, authority, produced and consumed artifacts, semantics, assumptions, gate, failure states, evidence, implementing beads | §5.3 | `xtask spec` |
| `registries/schedule.toml` | owner-set schedule-model constants: seed, runs, rework probability, default p50/p90, resource caps (BD-627) | §41.2 | `xtask schedule` |
| `registries/human_keys.toml` | owner-supplied Human HumanAct signing keys (person, key_id, Ed25519 public key, worlds, window) until fforest-authd (BD-063) | §12.4 | `fforest_ledger::humanact::verify`; 247 |
| `franken-stack.lock` (FMT-STACK-1) | pins, admission and archive licences | §30.6–30.7 | BD-010/014/015 |

### H.2 Persisted formats

A persisted format is a byte- or row-level contract that is stored in the ledger, the CAS or a registry. Each one is
versioned, and a version change is an ADR, never a silent edit. The table is generated from the part registers.

<!-- GEN:FMT -->
