# Round 3 — items routed between parts (lead)

Each R3 integrator reads the rows addressed to its part, applies what it agrees with, and records each item's
disposition in its integration report. Sections are copied verbatim from the reviews; later reviews append below.
Bead items go to the R3 bead refresh, not to bead files directly.

## From R3_cod_P3C.md (GPT, P3C review)

- **P2 and P5A.** Put shared DTO IDs (`EventId`, `RequirementId`, slot/authority refs where they cross), `PlanLineStaleNotice` and the dimensionless exact-ratio primitives in their lower-layer homes. P2 owns `Digest32`, `Ratio`, `DecayLaw` and `ExactQty`. Reconcile their incomplete fields under the carry-forward; no K → E/A back-edge. Record the M2 rights compatibility projection and defer `fforest-carbon` until M3. Align the M4 crate atlas with the pack and its bridge. Adopt the compact FA wire key because pinned FA enforces its byte cap.
- **P3A and P3B.** Use P3A’s exact §14 volume roll-forward and depletion's dated realized-cut feed. P3B owns the recognition-event DTO, dated disposal route, capitalization/acquisition split, FFO/AFFO basis and §26.9's one QoE lint. Keep §22 compatibility DTOs common to §20 and carbon; §20 owns the NPV calculation. Add clause-level outcomes for BD-191/370/372/518/520–522.
- **P4.** Put the stale-notice unit epoch check within the fenced dispatch claim and use the same platform occurrence and reservation authority for FA handoff, including agent role refusal, stale epoch and already-dispatched reconciliation. Use the existing sealed-truth refusal for attempts to open both carbon arms and keep protected outputs in the sealer. Register the bridge service key scope and define authorized rotation separate from HumanAct signatures. Keep G-COI-RPT and 319 canonical in P4.
- **P5A §34.2–§34.4.** Update FF-FA-00 pin cases for a signed forestry intent versus compiled FA JSON, native Workpaper certification, compact idempotency keys, each typed no-publication result, and read-only lookup. Replace blanket Unknown in bridge case 12 with phase-specific outcomes. Review positive lookup and an admitted adjustment path on named builds; until then the release stays held. Align App. H FMT-FAKEY-1 and FMT-FAINTENT-1 descriptions and App. I 513. Count native CAD translation separately. A read-only local source check is not an FA runtime test.
- **P5B/P7/lead.** Carry the rows below into the central registers and align §36 gate aliases and denominator labels. Route the CAR formula and independent oracle admission to M3 as explicit pending work. Add dependency BD-506 → BD-504 and keep §42 cells under their stated length. BD-389 and BD-499 were additionally spot-checked as closure consumers. A pending gate stays Pending in milestone reporting. Use staged admission for unverified tax, hazard fitting, the carbon renderer and unsupported consolidation cases.

| Register ID | Copy-ready question and default | Owner section |
|---|---|---|
| OPEN-RISK-7 | Fitted hazard, damage and contrast cards plus held-out CI contract. Default declared Assumed generator and registered literature/elicited modifiers (M2/M3). | §21.10 |
| OPEN-RISK-8 | CVaR materiality by fixture. Default Pending and retain dependence families (M3). | §21.10 |
| OPEN-CARB-5 | Paired-difference variance/interval admission and production budget. Default Pending (M3). | §22.9 |
| OPEN-FIELD-3 | Priors, covariance, origin likelihoods and audited alarm support. Default hold split (104) and alarm Indeterminate (M3). | §24.7 |
| OPEN-ACCT-6 | Keyed reversal and adjusting contract at the admitted FA pin. Default hold correction (508) with original receipts intact (M4). | §25.7 |
| FFOREST-REF-513 | ForestryTaxInputIneligible, exit 3, null fix command and hint to supply eligible event, dated evidence and matching quantity basis. | §25.5 |

## From R3_agy_lead.md (Gemini, lead review)

| Target part / file | Item | Why / Action needed |
|---|---|---|
| **P2 (§11.4, §11.5, §12.6)** | `registries/noclaim_allowlist.toml`, `FMT-REFUSAL-1`, `BD-088` `KILL-DET-1` | Confirm `registries/noclaim_allowlist.toml` schema (pairs with **C15**); align §11.4 with **C19**'s `FMT-REFUSAL-1` row schema (`BD-006`); add `KILL-DET-1` decision-entry check to `BD-088` (`GATE-DET-01` M1). |
| **P4 (§27.6, §27.15, §27.20, §28.9, §28.17, §29.4)** | `truth_families.toml` & `sod_policy.toml` schemas; `KILL-GYM-5` milestone; `GATE-SEAL-01` rate note; `OPEN-AUTH-11` & `KILL-GYM-4` | Define row schemas for `registries/truth_families.toml` (§27.6) and forestry `registries/sod_policy.toml` (§28.9) matching **C15**/`BD-300` (and prefix `registries/` in §29.4 so `assemble_plan.py` validates them); reconcile `KILL-GYM-5` (`§27.20` says `M2` while `ARMS` and `BD-236` say `M1`); remove the contradictory `(0/20 bounds a rate only below 13.9%)` parenthetical on deterministic `GATE-SEAL-01` in §27.20 (violating App. D.6 and `BD-087`); harmonize `OPEN-AUTH-11` deadline (M2 Shadow vs post-M4 Real L1/L2) with **C16**; add `KILL-GYM-4` check to `BD-269` and M3 `KILL-CLAIM-1`/`UNIT-1`/`SURF-ERGO` checks to `BD-496`. |
| **P5A (§30.11, `BD-077`, `BD-440..442`, `BD-446`)** | `KILL-SUB-RUNTIME`, `KILL-SUB-CLOSURES`, critical-path edges | Add `KILL-SUB-RUNTIME` evaluation to `BD-077` (`GATE-SUB-01`) and `KILL-SUB-CLOSURES` check to an M2 bead under `BD-348`; re-route `BD-440..442` from `BD-029` to `BD-017` (**C13**). |
| **P5B (§33.6, §33.9, `BD-092`, `BD-432`)** | `BD-092` retired `551/552/554` & missing `265–271`; `BD-432` orchestration; LA LDAF slug | Refresh `BD-092` to match Appendix I (`251–271`, `553` only); align `BD-432` with **C18** (main-closure orchestrator over WP-08); confirm canonical `source_id` slug for LA LDAF quarterly in `registries/sources.toml` (Journey D **C04**). |
| **P3A (`BD-120`)** | M0 critical-path edge | Re-route `BD-120` (`fforest-landbase` types) from WP-01 exit `BD-059` to named interface beads `BD-021` + `BD-043` (**C13**, cutting M0 critical path 28 → 23 work beads). |
| **Repo scripts (`planning/tools/assemble_plan.py`, `planning/repro/appendix_d.py`, `r2_lead_checks.py`, `planning/beads/gate_beads.tsv`, `README.md`)** | Sync with C01, C02, C11, C12, C13, C15 | Update `assemble_plan.py` `ARMS` (**C12**) and `FA_REGISTRIES` (remove forestry `sod_policy` from FA-only exemption, **C15**); replace stale `0.8**0.25` (`n = 82` / `n = 391`) and log-ratio `GATE-OPEX-01` in `appendix_d.py` and `r2_lead_checks.py` with `r3_lead_verify.py` (**C01**, **C02**); add `GATE-SUB-02` (M0), `GATE-LIVE-01` (M2, M4), and `GATE-LIFT-01` (M2 `BD-188`) to `gate_beads.tsv` (**C11**); add `BD-017` and `BD-043` to `planning/beads/README.md` named interface beads (**C13**). |

## From R3_cc_P4.md (Claude, P4 review)

1. **P2 §11.4.**
   - Define `WorldView` (kind, instance, tenant, campaign, effects_real) with a `kind: unbound` variant, or make
     `world` an `Option` (C04).
   - Add `NonDecisionReason::Unsealed` for the KILL-GYM-SEAL label.
   - Register the `event` schema ids `job.accepted` and `batch.summary` (C06, C09).
   - §7's `WorldScope { kind, instance, tenant }` duplicates what `WorldKind`'s variants already carry; keep one.
2. **P2 §10.8 / BD-276.** An agent's investigation close should refuse 330 RoleRequired (C05), not 304 "No token".
3. **P5A §30.5.** The crossing table (`P5A.md:111`) cites FMT-ENV-1's owner as "P4 §29"; it is P2 §11.4.
4. **P5B §33.7 / BD-431.** An agent's resolver snapshot refuses 330, not 304.
5. **P3B §19.11.** 178's `fix_cmd` is "campaign author: add martingale control". With C01 the task contract owns the
   conditions, so the fix is `requires_input: Role qual:admin` on the task.
6. **Lead, Part I §3.2 Journey A.** It runs `effect execute` in Shadow, which has no outbox (C04: register a
   recommendation instead). It gives 313's `fix_cmd` as `plan request-ratification` (§28.14 says `plan status`).
   It says "about 71 loads a workday" (§28.1: 66) and "a registered VaR estimator" (§28: a CVaR95 tail ceiling).
   Journey B's `gym qualify` gains `--budget` and `--confirm` (C07).
7. **Lead, App. H.1 and App. I and PART-REGISTERS.** Add `registries/tasks.toml` (FMT-TASK-1) and FMT-RATIFY-1, and
   refusal codes 329, 330, 626 and 627.
8. **Lead, `R2_VERB_MAP.tsv`.**
   - Its `owning_section` column places `job` verbs at §29.5 (they are §29.7), and `triage` and `next` at §29.11
     (they are §29.5).
   - `brief plan|sale|company` have no rows.
   - `fforest-authd authority …` should be listed as not an `fforest` verb.
9. **P3A §14.8.** No change needed: C20 keeps the A = 6 reference, so KILL-GROW-COST's inputs (11,352 world-arms,
   27.1 core-h) stand.
10. **Beads (cod_1 refresh).** Apply §4.2, and add BD-265, BD-266 and BD-267.

## From R3_cod_PartV.md (GPT, Part V review)

- **P2.** Give S0 stable homes to `EvidenceClass`, the data-only `Label` payload, digest/time/quantity identifiers and `CellId`. Keep authorization logic in P4, project core validity for quantity conversion and retain P3A's growth-specific `ValidityBox`. Use `ResolverSourceSpec` at §10.6. P2 owns `LossSpan`, authoritative frozen-block ordering and weighting, the missing-slot bound, settlement receipts and envelope enums. Align 258 unpinned, 270 revised, 113 edition mismatch and P2 226 power. Add `FMT-SNAP-1` receipt extension, §11.4 empty-data predicate and `noclaim_allowlist.toml` plus template locations. A 27–88 d scheduling range and observed 46–72 d TTPT range may coexist only with those roles and a preserved calendar.
- **P3A.** Keep ECOMAP/ECOMAP07 version and crosswalk in §13. Oracle-lane Landbase is Transferred and supports rehearsal. Independent FVS parity remains §14's gate. In App. E add direct NWI/ECOS endpoints when compiling CON fields.
- **P3B.** Project the mill DTOs in §19, carry haul cell through §17–§19, and resolve M0 versus M2 capacity semantics in §18. Main owns projections and imports the one promoted digest. Use the known-answer capacity without silently changing to annual mill throughput. Route any no-publication assay or slot pricing to its existing domain.
- **P3C/P4.** Land §25 changes and register OPEN-ACCT-4/6 and 513 before the new FF-FA-00 checklist. Retain signed FMT-FAINTENT-1 intent, compare compact FMT-FAKEY-1, native Workpaper review, independently authenticated release and phase-specific publication receipts. Align authority for the bridge and mirror service, proof of signed roster, and Label DTO ownership. A Hold remains in the milestone report.
- **Lead / App. H / App. I / P7.** Install FMT-MILLU-1 crossing and format rows, FMT-MILLEVT-1 and FMT-SURF-1 framing updates, source/licence fields and FMT-ASK-1 UA-FA-9. Couple publication to cross-part register merge. Add BD-508 dependency on BD-504 where absent. Reconcile GATE-LIVE-01 and GATE-DATA-04 against the current §36 aliases; keep denominator eligibility distinct from release records. Add reviewed evidence links alongside Part V's defined OPEN defaults. Normalize resolver vestiges in WP-03/08/13 and correct App. H/I references to legacy FA proofs.
- **Follow-up disposition.** Accept the source/type/closure repairs and the lead's WP-08 ownership fully. Accept GTR-190, surface and CBP probe fixes with the tighter semantics above. Reject using employment brackets as establishment bounds, a gate based on regenerated equal-share conservation alone, and treating an unproven absence as permission to resend FA.

## From R3_cc_P3B.md (Claude, P3B review)

| To | Item | Why |
|---|---|---|
| P5B | 1. Retype §33.8 `AnalogMillUniverse` to S0 DTOs `AnalogMillNode { id, kind, haul_cell: CellId, nameplate, practical, outlets, opened_at: Option<ForestTime> }` and `AnalogMillEvent`; update BD-105 and FMT-MILLU-1. | C1; probe BD-105 (S0 must not name K types). |
| P5B or core owner | 2. Define `enum ProductClass` (used in §12, §16, §33.8; no definition). Proposed: Sawlog, ChipNSaw, Veneer, Pole, Pulpwood, Fuelwood, Residue, Lumber, Panel, Pulp. | `ProductSpec.class` (C1). |
| P5A | §30.6 FF-NX-00: add `fforest-market::market` (M2, MinCostWelfare) as an fnx consumer beside `woodflow`. | C3, NB-1. |
| P3A | §13.4: list `RoadClass` variants (proposed Paved, AllWeather, DryWeather, Native, Closed); `CellId` for `MarketNode.haul_cell`. | C4's `--upgrade-class <from>:<to>`, C1. |
| P4 | 1. §27.4 `ScenarioIndex` has no rate or inflation path; add `rates: RatePathId` so financing (C2) and discounting draw jointly. 2. `MarketCondition::OwnImpact` should carry §19.9's `ResponseModel::OwnImpact` fields. 3. §27.12: print KA-12's toy inputs (BD-198, BD-236). 4. §28 `Mandate.tail_ceiling` ≤ the IPS `MandateCard.cvar.max_loss`. | C2, C3, C9. |
| P2 | 1. §10.3: register GATE-MKT-03's e-process parameters (λ 1.8, m₀ 0.5, threshold 20). 2. `registries/measurements.toml`: rows with `confounds_with` for check cruise, taper audit, head calibration, deck sample, moisture and SG sample, load trace, scale certificate, conversion-card audit. | C19, C5. |
| Lead | 1. Allocate FFOREST-REF-157 `CapitalProgramInfeasible` (exit 3) to P3B; its block 160–199 is full and 157 is free. 2. Allocate ids for NB-1 and NB-2. 3. Copy `r3_p3b_arith.py` into `planning/repro/`. 4. Optional: rename `MandateCard` to `IpsCard` (mentions in §0.6, §20.6, §26.1, §26.8, FMT-DECCARD-1, BD-522, BD-524, REF-199's name) to end the clash with §28's `Mandate`. | C2, §3.3, C10, C9. |

## From R3_cc_P2.md (Claude, P2 review)

- **Lead, App D.5, §36 (GATE-FCST-03 row), P1 BET-4 and P7 §40.5.**
  - Replace "n_req ≈ 370" and "deff ≤ 1.13" with C1's registered-process n_req and its archive conditions (s/SD,
    the ρ̂ bound, m_b).
  - BET-4's M3 date is now conditional on a 40-quarter archive with ρ̂ ≈ 0.
  - Upstream ask to FrankenSim: make the `BettingEProcess` cap a constructor argument. Any use must clear the same
    null replays.
- **P4 §27.20, App D and BD-293.** GATE-CAL-01 moves to R = 500 and 3,500 worlds (≈ 42 core-h). The alias
    GATE-GYM-RESTORE-01 follows.
- **P3A.**
  - Rename §14's growth `ValidityBox` (plan:2282) to `GrowthValidity`. The core `ValidityBox` is C3's.
  - §13's `UnitRef` keeps its name, because P2 renames its own unit type to `MeasUnit`.
- **P5A.**
  - §32.10 `CardClaim` uses C3's `QtyValue`, `BasisTag` and core `ValidityBox`.
  - §32.8 changes `UnitId` → `MeasUnit`, not to `UnitRef` as the probe said, since that name is §13's.
  - §32.8's `SurfaceHeader` "`class ≤ Estimated`" mixes a Color into an EvidenceClass. It should read "colour
    ≤ Estimated".
- **P5B.**
  - Define `pub struct DataLaneProvenance` in §33.4, which C9 cites.
  - BD-090 and BD-420 rename `ForecastStreamSpec` → `ResolverSourceSpec`.
  - BD-432 follows C8.
  - If the TTPT lag settles at 46–72 d (the open carry-forward), C6's Staleness KAT for TTPT becomes 61 + 72 =
    133 d.
- **P3B.**
  - §17's hop bound cites C12's conflict law.
  - BD-200 and BD-206 cite C10's exclusion rule.
- **App H.1.**
  - Add `registries/noclaim_allowlist.toml` and `registries/prose_templates.toml`. Both are owned by §11.
  - `units.toml` gains `MeasUnit` rows.
- **App I.**
  - Add 237 NonExchangeableStrata (3), 238 WriterFenced (6) and 239 PointForecast (3).
  - Spell 226 as §10.8 does, "LanePowerLow". App I says "LanePowerInsufficient", and the registry is the source.
- **Repro.**
  - Copy `fcst03_block_power.py` and `p2_r3_checks.py` into `planning/repro/`.
  - `cal_gates.py`'s `cost()` still uses a 22.4 core-h cap, while the current GATE-GYM-COST-01 figure is 27.12.

## From R3_P3C_integration.md (P3C integrator)

The review's list is carried forward with corrections, plus items found here.
- **P4.**
  - Name a code for G-COI-RPT, or cite P3C's FFOREST-REF-514. 319 stays "Use restriction".
  - FFOREST-REF-331 already covers the stale notice inside the fenced claim; P3C's INV-OBL-3 now cites it.
  - Keep 601 (sealed truth) as §22.4's branch-open refusal.
  - Register the bridge service key's scope and rotation under OPEN-AUTH-1, separate from HumanAct signatures.
- **P2.**
  - INV-RISK-4 and ADR-RISK-06 now cite P2 §7.4 for q ≥ q_min and `DecayLaw` expiry (G-ABS, §7.5).
  - P2 should own `Digest32`, `Ratio`, `ExactQty` and `DecayLaw`.
  - `EventId` should be exported through `fforest-core::ids`.
- **P5A.**
  - FF-FA-00 needs pin cases for the compact wire key golden, the Workpaper → `Reviewed` flow, `plan_committed`
    verification, the read-only lookup, and native CAD as its own case.
  - Bridge case 12 should give phase-specific outcomes (pre-`Sent` 504/505 versus post-`Sent` 506), not a blanket
    Unknown.
  - `fforest-core::data_contract` should carry `RightsBundle`, `PlanLineStaleNotice` and the shared DTOs, and the M4
    crate atlas should list `fforest-acctpack` and `fforest-fa-bridge`.
- **P3A / P3B.** Use P3A's §14 roll-forward and the `DepletionEpoch` feed. P3B owns the recognition-event DTO, the
  disposal route, the capitalization split and §26.9's QoE lint, plus clause-level outcomes for BD-191, 370, 372,
  518 and 520–522.
- **Lead / appendices.**
  - Mark `planning/repro/acct01_known_answers.py` superseded for KA-ACCT-1's cents, since its per-year rounding
    differs from cumulative rounding.
  - The App. H FMT-FAKEY-1 / FMT-FAINTENT-1 text and App. I's 513/514 rows are generated from the updated registers;
    check that the wording reads well.
  - The §0.3 index picks up the new ADR first clauses.
  - Leave milestone reporting Pending for GATE-CARB-01, BACKBONE and the M4 Real release until OPEN-CARB-1,
    OPEN-RISK-7 and OPEN-ACCT-4 close.

## From R3_lead_integration.md (lead integrator)

- **P2.**
  - FMT-REFUSAL-1 row schema for `registries/refusals.toml` (§11.4; BD-006).
  - Name `registries/noclaim_allowlist.toml` in §11.5 and give its row schema (the H.1 row now exists).
  - A refusal code for gate-record rejection, now a generic exit 8 in §36.1 (or P5A's 515–549).
  - Confirm or define the id types §36.1 and §35.2 use: `GateId`, `KillId`, `BeadId`, `HostId`, `OracleId`,
    `SectionRef`, `Milestone`.
  - KILL-DET-1 decision-entry check in BD-088.
  - Lane remediation when ρ̂ breaks the deff bound (C14).
- **P4.**
  - Row schemas for `truth_families.toml` and `sod_policy.toml`, with the `registries/` prefix in §29.4 (BD-300).
  - KILL-GYM-5: M1 (ARMS, BD-236) vs M2 (§27.20).
  - Remove the "0/20 bounds a rate" parenthetical on deterministic GATE-SEAL-01 in §27.20 (App. D.6, BD-087).
  - KILL-GYM-4 check in BD-269.
  - M3 KILL-CLAIM-1, KILL-UNIT-1 and KILL-SURF-ERGO checks in BD-496 (now armed M1 M3).
  - Open items 3 and 4 above.
- **P5A.**
  - KILL-SUB-RUNTIME evaluation in BD-077.
  - A KILL-SUB-CLOSURES check bead under BD-348.
  - Note that the M0 critical chain now runs through WP-02 (BD-059 → BD-073 … BD-089 → BD-330), with 19 days of
    slack at day 72.
- **P5B.**
  - BD-092 vs App. I (251–271 live; in 550–559 only 553).
  - Confirm the `la-ldaf-quarterly` source id in `registries/sources.toml` (Journey D uses it).
  - BD-432 per §41.3's WP-08 row (settlement through WP-08's scorer).
- **P3A.** BD-120 is re-routed by lead patch to BD-021 + BD-044 (Landbase types no longer wait for the WP-01 exit).
- **Coordinator / bead refresh.**
  - R2_VERB_MAP.tsv corrections from R3_CROSS_PART item 8 (not a lead-owned file this round).
  - FFOREST-REF-157 is free (150–156 are used); allocate it to P3B's `CapitalProgramInfeasible` (exit 3).
  - NB-1 and NB-2 bead ids.
  - `r3_p3b_arith.py` copy.
  - FMT-RATIFY-1 and codes 329, 330, 626 and 627 reach H.2 and App. I automatically once P4 registers them.
- `planning/repro/r2_lead_checks.py`'s GATE-VALUE-01 and GATE-OPEX-01 sections are superseded by
  `r3_lead_checks.py`. The plan no longer cites r2_lead_checks.py for them, and the file was not edited.

## From R3_P4_integration.md (P4 integrator)

- **P2:**
  - §11.4: add `WorldView` with `kind: unbound`, `NonDecisionReason::Unsealed`, and the event ids `job.accepted`
    and `batch.summary`.
  - §10.8 / BD-276: an agent's investigation close refuses 330, not 304.
  - §12.6: `ledger anchor` is "operator kind", but FMT-VERBS-1's kinds are read, explain, plan, prepare, execute,
    commit and admin. Call it `admin`, or tell P4.
  - Confirm GATE-CAL-01 R = 500 (P4 §27.14 already says it).
  - Host the S0 `Label` payload that P4 §28.11 cites.
- **P3B:**
  - §19.11: 178's fix becomes `requires_input` qual:admin on the task contract (§27.10 refuses at freeze).
  - `QtyBand` is undefined, but §26's `PlanLine.qty` uses it and P4's headroom reads `qty.hi`.
  - Land `ResponseModel::OwnImpact { eta, baseline_flow, basket_volume }` (§19.9) and `RatePathId` (§20.4); P4
    cites both.
- **P3C:**
  - Use 331 (exit 6) for the stale-epoch claim, not 310.
  - §25 should match P4 §28.8's FA-handoff bullet and `ServiceKeyGrant`.
  - Say which "signed roster" needs proof. P4 has `HumanRoot` signers and service grants, but no roster object.
- **P5A §30.5:** FMT-ENV-1's owner is P2 §11.4, not P4 §29.
- **P5B §33.7 / BD-431:** a resolver snapshot by an agent refuses 330, not 304.
- **Lead:**
  - §3.2 Journey A: Shadow registers a recommendation and never executes. The 313 fix is now
    `effect prepare --effect <d> --intent {intent} --dry-run`. Use 66 loads and a CVaR95 tail ceiling.
  - Journey B: `gym qualify` takes `--budget`, `--dry-run` (quote) and `--confirm <QUOTE-…>`.
  - App. I: add codes 329, 330, 331, 626 and 627, and FMT-TASK-1 and FMT-RATIFY-1.
  - `R2_VERB_MAP.tsv`: job verbs belong to §29.7, `triage` and `next` to §29.5. Add rows for `brief
    plan|sale|company`. Mark `fforest-authd authority …` as not an `fforest` verb.
  - ARMS: KILL-GYM-5 = M1 already agrees, so no change.
  - GATE-OPEX-01 and the 12-week Shadow gates run on synthetic Shadow from M2.
  - The §39.2 OPEN-AUTH-11 row is now due M2, default synthetic Shadow.

## From R3_PartV_integration.md (Part V integrator)

- **P3C.** Part V depends on these §25 names: FMT-FAINTENT-1, FMT-FAKEY-1 (golden, 52 B), `SlotState` Sent/Unknown/Refused/Replan,
  the outcome table (504/505/506/507), "no publication proven" via the pin's conformance table, OPEN-ACCT-4 ("pin:
  P5A §34.2"), OPEN-ACCT-6, the §25.7 content cases in GATE-FA-01, the GATE-FA-03 lookup stub and codes 501–514. Please
  cite UA-FA-9 (now registered in P5A) in the OPEN-ACCT-4 row.
- **P3B.**
  - Projection notes for `impl From<&AnalogMillNode> for MarketNode` (names unchanged):
    - map `MillProduct` to `ProductClass`;
    - `ExactQty` per year → `CapacityTriple` `Rate`;
    - `MillEventKind::Resume` ends a `Curtailment` span (no `MarketEvent` variant);
    - `MillOpening.ramp` has no DTO field, so use an Assumed ramp card;
    - `ResidueOutletLoss` has no M0 event source.
  - P3B C1's proposed field name `outlets` is `residue_outlets` per the lead ruling.
- **P2 / core.**
  - Define `ProductClass` (P5B no longer uses it).
  - Define the measurement `UnitRef` used undefined in §8.4/ExactQty and by FMT-SURF-1/`MaterialQty`.
  - §11.4 should cite `DataLaneProvenance` at P5B §33.4, with the fold rules in §33.7.
- **P3A.**
  - Define `CellId` (`AnalogMillNode.haul_cell`).
  - Rename the land-unit `UnitRef` enum (§13) or qualify it, since it clashes with the measurement `UnitRef`.
- **P4.**
  - Confirm `Label` (`fforest-core::authz`) is S0, since `AnalogMillUniverse.label` and `DataLaneProvenance` use it.
  - 330 RoleRequired is now cited for mirror/snapshot/promote.
- **Lead / App. H / App. I.**
  - Carry the FMT-MILLU-1 crossing, the FMT-SURF-1 framing, UA-FA-9 and 513/514 into the central registers.
  - Prose is 19 lines over the plan-wide 11,000-line cap after concurrent integrations (Part V +128 lines).

## From R3_cc_P3A.md (Claude, P3A review)

| Part | Item |
|---|---|
| P2 (§7–§8) | Host `Known<T>` (C15's definition), a generic `ValidityBox` for `ConversionCard` and §17/§18/§32 (C08 renames §14's box), and `fforest-core::ids` entries for `RealizationSetId`, `EvidenceCutId`, `SpecHash`, `PolicyDigest`, `HarvestUnitId` and the `ProductClass` registry id (C08, C17). This is the carry-forward "define shared types once" item, plus `FlipMargin`, `SeasonMask` and `PhiloxKey`, which §14–§15 use. `UnitRef` stays P2's measurement unit (C15) |
| P3B §17.10 | Cite G-SEP-1 from its new §16.5 home (C14); read `RoadClass` variants (C15); `RouteClaim.from` is now `HarvestUnitId` |
| P3B §20 | Build the `ContrastEvaluator<Money>` and price `CashEvent`s (C03); compute `ObjectiveSpec` coefficients by r for §16. Carry timing in §20.3 is inconsistent (DERIVATION, `r3p3a_faustmann.py`): wait-18 is $1,739.91 with start-of-year carry and $1,741.57 with end-of-year carry, so wait − cut is $203.05 against $204.72, and $204.72 equals the no-carry difference. The convention is off by $1.67 = 35 − 35/1.05, and the linear break moves from $20.89 to $20.91/t. State the timing once |
| P3B §26.4, §26.11 | Build the `VoiProblem` (V_now, V_late, `choose`, `reads_weights`); `VoiEstimate.card` becomes `problem: Digest32`; add `--cards`, `--ownership` and `--sizes` to `fforest decision voi`; map `CardTier` onto `ScheduleTier` (C01, C03) |
| P3C §25.3 | Class (1) now has a home (C10). Class (4) cites "§16's road plan", which does not exist and is not added here: home it in §17 or reword |
| P4 §27.14, §27.20 | GATE-GYM-COST-01 and KILL-GROW-COST now use one threshold (C07). P4's own "No change needed" note (R3_CROSS_PART item 9) concerns the inputs, which stand |
| P5A §30, §31.5 | Assign layers to the M2 crates. Proposed: claim < landbase < growth < cards? (cards must not depend on growth; C08) < belief < market (with regime) < schedule < value < gym < verify. Add the `xtask deps` rules of INV-GROW-16 (C08) |
| Lead / beads | The new verbs `fforest forest regime search` and `fforest schedule yield` join their existing clusters in `registries/verbs.toml`; the new beads listed in §3.2; the bead fixes in §3.2 |

## From R3_P3B_integration.md (P3B integrator)

| To | Item |
|---|---|
| Lead | 1. P3B's 160–199 is full; no code was added. 157 is in P3A's 140–159 range, so it was not used, and an infeasible program is `Infeasible` + `Blocked` (§20.4). If the lead wants a refusal anyway, it must allocate a code in P3B's range. 2. Allocate NB-1 and NB-2 ids. 3. Optional: rename `MandateCard` to `IpsCard`. 4. App. H.1: add `registries/kpis.toml` (`KpiDef` rows) if KPIs get a registry; P3B cites no path. 5. Settle `MillProduct` vs `ProductClass` (§6); P3B uses `NodeKind::Mill(ProductClass)`. 6. Rule on P3B's +7.6 KB overage (§2). |
| P2 | 1. Define `ProductClass` (P3B `ProductSpec.class`, `NodeKind`). 2. Land C10's §10.3 exclusion test with the parameters P3B §19.13 now cites (m = ½, e ≥ K/0.05, K = 5: 100). 3. Land C12's §7.4 conflict law, which §17.7 cites. 4. In `measurements.toml`, add rows with `confounds_with` for: check cruise, taper audit, head calibration, deck sample, moisture and SG sample, load trace, scale certificate, conversion-card audit. |
| P3A | §13.4: enumerate the `RoadClass` variants that `--upgrade-class <a>:<b>` and `RoadCostCard` use. `MarketAttach` binds within the node's `haul_cell`. |
| P4 | 1. §27.12: print KA-12's inputs (BD-198, BD-236). 2. `MarketCondition::OwnImpact` already matches §19.9. 3. `Mandate.tail_ceiling` ≤ IPS already holds. No other change. |
| P5A | §30.6 FF-NX-00: list `fforest-market::market` (M2 `MinCostWelfare`) as an fnx consumer beside `woodflow`. |
| P5B | §33.8 matches P3B. Note that `MarketEvent` has no Resume variant: Resume ends a `Curtailment`. `AnalogMillEvent.evidence` stays in the digest's provenance. |
| P3C | §25 maps `SaleRoute` → `DisposalDate`/`CutTaxEvent`, and maps `PriceAllocation` → `DepletionAccount.basis`/`immature_basis`. The existing "P3B's G-QOE-1 runs all nine" and GATE-ACCT-02 count ownership are consistent. |
