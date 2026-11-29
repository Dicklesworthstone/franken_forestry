# Round-4 Late-Routed Cross-Part Integration Report (`agy_1`: `lead`, `P2`, `P3C`)

- **Agent / scope:** `agy_1` covering target parts **lead** (`P01_lead.md`, `P6_lead.md`, `P7_lead.md`, `PA`–`PD`, `PG`–`PI`, plus lead-owned `planning/tools/check_types.py` and `planning/repro/appendix_d.py`), **P2** (`P2.md`), and **P3C** (`P3C.md`).
- **Sources audited:** All seven `planning/reviews/R4_CROSS_PART_from_*.md` files (`lead`, `P2`, `P3A`, `P3B`, `P3C`, `P4`, `PartV`), cross-checked against `R4_lead_integration.md` (including §7), `R4_P2_integration.md`, `R4_P3C_integration.md`, `R4_PartV_integration.md`, `P4.md` §29.4, `planning/reviews/R2_VERB_MAP.tsv`, and the current plan parts.
- **Pre-edit backups:** `$BUILD_SSD/tmp/late_agy/pre/` (all 10 lead part files, `P2.md`, `P3C.md`, `assemble_plan.py`, `check_types.py`, and `appendix_d.py` copied before the first edit). No file was deleted; no `planning/beads/` file was edited.
- **Independent repro script:** `planning/repro/r4_late_agy_checks.py` (stdlib-only, seeded `SEED = 2026112841`, read-only `git show` at `frankensim@f2cc89fb85`; `drift=0`, exit 0). `planning/repro/appendix_d.py` also updated for App. D.5 worked numbers (`drift=0`, exit 0).
- **Files edited:** `planning/plan_parts/P01_lead.md`, `P6_lead.md`, `P7_lead.md`, `PD_appendixD_lead.md`, `P2.md`, `P3C.md`, `planning/tools/check_types.py`, `planning/repro/appendix_d.py`.
- **Files created:** `planning/repro/r4_late_agy_checks.py`, `planning/reviews/R4_LATE_ROUTED_agy.md`.

---

## 1. Per-Item Dispositions (All 7 `R4_CROSS_PART_from_*.md` Files — Targets: `lead`, `P2`, `P3C`)

| Source file | Target | Disposition | Reason | Bytes |
|---|---|---|---|---:|
| `R4_CROSS_PART_from_lead.md` | P3C (`P3C.md` §22.9, `PART-REGISTERS`) | **Applied with changes** | Rejected arming `GATE-CARB-02` on `KILL-CARB-RENDER` (P3C §22.9 keeps `GATE-CARB-02` independent on `KILL-CARB-CFBRANCH` / `Pending`, and Lead §40.5 is aligned below); tightened `KILL-CARB-CFBRANCH` register row to `Trigger → fallback` (`§22.9 TOST-equivalent to 0 in ≥ 27/30 cases → on-demand branches`; TOST `0.965` / `0.980` / `0.050` verified in `r4_late_agy_checks.py`). | −8 |
| `R4_CROSS_PART_from_lead.md` | P3C (`P3C.md` §24.7) | **Applied** | Replaced ambiguous `"Both run at M3 (OPEN-FIELD-1/2)."` with explicit M3 closure of `GATE-FIELD-01, GATE-FIELD-02 and GATE-FIELD-03` on frozen synthetic fixtures while tenant formats wait on `OPEN-FIELD-1` and `OPEN-FIELD-2`. | +112 |
| `R4_CROSS_PART_from_lead.md` | P2 (`P2.md` §10.6, `PART-REGISTERS`) | **Already applied** | `FMT-SETTLE-1` is defined in `P2.md` §10.6 and registered in `P2.md` `PART-REGISTERS` (`R4_P2_integration.md` §Routed items). | 0 |
| `R4_CROSS_PART_from_lead.md` | P2 (`P2.md` §10.9, `PART-REGISTERS`) | **Already applied** | `GATE-FCST-01` split clock/7d SLA, `GATE-FCST-02` strict due FIA roster + addendum, `GATE-FCST-03` quarter default / conditional-null / 546 vs clip / shared study, and `OPEN-FCST-1` tombstone all present in `P2.md` §10.9 (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_lead.md` | P2 (`P2.md` §12.4) | **Already applied** | `P2.md` §12.4 cites `§35.2` for S0 `OracleId` and `§36.1` for `Milestone` and `GateRecordId` (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_lead.md` | P2 (`P2.md` §7.4, §12.4) | **Already applied** | Literal `registries/refclass.toml` (§7.4) and `registries/ids.toml` (§12.4) already cited (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_P3C.md` | P2 (`P2.md` §7.4) | **Already applied** | `pub enum AbsenceClass { A0, A1, A2, A3, A4 }` and inclusive `q ≥ q_min` (default `0.5`, §21.5) inside extent/season before decay already in `P2.md` §7.4 (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_P3C.md` | P2 (`P2.md` §8.4) | **Already applied** | `P2.md` §8.4 cites P3C S0 DTO homes at §21.6 (`TimeInterval`, `PackedDamage`, `HazardShift`), §23.4 (`RequirementId`), §24.4 (`PrincipalId`), and §25.4 (`CivilDate`) (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_P3C.md` | P2 (`P2.md` §12.4) | **Already applied (partial reject)** | `EvidenceRef` and `HumanAct` / `HumanActId` already applied in `P2.md` §12.4; 3-variant `DeterminismClass` (`Exact, DeterministicFloat, SeededStochastic`) already rejected by P2 in `R4_P2_integration.md` to preserve the 4-variant contract (`Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant`) bound by §30.8 `KernelCtl` and `BD-041`. | 0 |
| `R4_CROSS_PART_from_P3C.md` | Lead (`assemble_plan.py`, §36–§37) | **Already applied** | `assemble_plan.py` `ARMS["KILL-CARB-RENDER"] = ("GATE-CARB-01", "M3")` already generates §36 arm and §37 M3 cell (`R4_lead_integration.md`). | 0 |
| `R4_CROSS_PART_from_P3C.md` | Lead (`P7_lead.md` §40.5) | **Applied** | Updated M3 exit bullet so `GATE-CARB-01` passes or closes with recorded Fail and `KILL-CARB-RENDER` (§22.9), while `GATE-CARB-02` is checked separately under its own disposition rules and `GATE-CARB-03` is required (prevents render kill from waiving `GATE-CARB-02`; all three gate IDs remain verbatim for `gen_beads.py`). | +62 |
| `R4_CROSS_PART_from_P3C.md` | Lead (beads: M4 credit-renderer readmission) | **Recorded for bead refresh** | No bead edits in this pass; recorded M4 readmission bead requirement (downstream of `OPEN-CARB-1` and M3 `KILL-CARB-RENDER` disposition) under §4 below. | 0 |
| `R4_CROSS_PART_from_P4.md` | Lead (`P01_lead.md` §3.3 Journey B) | **Already applied** | `fforest gym receipt show <REC> --details` (610/6 pre-close, authorized effects post-close), unchanged index/α/slots/spend on 627, and exact authenticated retry already in `P01_lead.md` §3.3 (`R4_lead_integration.md` §7; verb in `R2_VERB_MAP.tsv:230` and P4 §29.4). | 0 |
| `R4_CROSS_PART_from_P4.md` | Lead (`P01_lead.md` §3.4 Journey C) | **Already applied** | `fforest-authd authority ratify --plan <draft>`, §28.15 terminal approval, `fforest plan status <draft>`, and OS denial vs 330 already in `P01_lead.md` §3.4 (`R4_lead_integration.md` §7). | 0 |
| `R4_CROSS_PART_from_P4.md` | Lead (`P6_lead.md` §36, `PD_appendixD_lead.md` D.2–D.3) | **Already applied** | Generated §36 publishes `GATE-GYM-COST-01` at `27.23 core-h` from P4's register; App. D.2 cites §27.20 without repeating stale `n`; App. D.3 distinguishes normal quantiles from §27.20's exact-t `PairedT` register (`R4_lead_integration.md` §7). | 0 |
| `R4_CROSS_PART_from_P4.md` | Lead (`PD_appendixD_lead.md` D.10) | **Already applied** | Equal-weight tier factorial, §27.15 finite-sample bias-corrected `v_S` denominator, interaction orders ≥ 2, zero denominator → `Indeterminate`, and > 25% whole-chain rule already in `PD_appendixD_lead.md` D.10 (`R4_lead_integration.md` §7). | 0 |
| `R4_CROSS_PART_from_P4.md` | P2 (`P2.md` §8.4, §12.4) | **Already applied** | `WorldKind`, `WorldId` (`W-<hex>`), `TenantId` (`TEN-<slug>`), and Replay pointer wrapping `FMT-ANCHOR-1` + as-of + optional witness already in `P2.md` §8.4 and §12.4 (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_P4.md` | P2 (`P2.md` §10.9, `PART-REGISTERS`) | **Already applied** | `OPEN-FCST-1` retired as single pointer to §28.17 `OPEN-AUTH-10` in `P2.md` §10.9 and `PART-REGISTERS` (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_P4.md` | P3C (`P3C.md` §21.3 `ADR-RISK-01`) | **Already applied** | PX-12 evidence (`+44.1` reused vs `−0.3` fresh, C080) and rejected obfuscated historical replay (retired `ADR-GYM-10`) already in `P3C.md` §21.3 (`R4_lead_integration.md` §7). | 0 |
| `R4_CROSS_PART_from_P4.md` | P3C (`P3C.md` §23.5 `INV-OBL-3`, §24.5) | **Applied (polish)** | Fence wording (`reserve, release and dispatch, including the FA Sent transition`) and §24.5 `INV-AUTH-7`/420 were already applied by lead (`R4_lead_integration.md` §7); added explicit `` `CELL-OBL` `` cell name in `INV-OBL-3` to match `P4.md:1014` verbatim. | +11 |
| `R4_CROSS_PART_from_P2.md` | Lead (`P01_lead.md` §2 BET-4) | **Applied** | Updated BET-4 falsifier to require reaching registered raw settled-sale `n_req` and passing §10.9 admission checks at the archive `ρ` limit by M4, separating the registered crossing needed for a skill claim while retaining `C062: KILL-FCST-1 is the likelier outcome`. | +111 |
| `R4_CROSS_PART_from_P2.md` | Lead (`P6_lead.md` §36, shared gate evidence) | **Applied** | Generated `GEN:GATES` already pulls P2's `GATE-FCST-03` threshold row; added §36.2 requirement binding forecast study digest, §10.6 design, raw `n` vs `n_req`, archive `ρ` bound, `≤ 38` alarms in `2,000` full-horizon null replays (`p_U(38) = 0.02483 ≤ 0.025`, `P(pass@1.5%) = 0.937` verified in `r4_late_agy_checks.py`), and separate admission/skill results in `measurements`, with distinct M3/M4 scope records citing the same study digest and spending no new `α` (covers both P2 Lead #2 and #7). | +309 |
| `R4_CROSS_PART_from_P2.md` | Lead (`P7_lead.md` §40.5, §40.6) | **Applied** | Updated §40.5 `GATE-FCST-03` disposition report to require raw `n` vs `n_req`, archive `ρ` bound, registered span, null-replay horizon/alarm count, separate skill status, and §36.1 disposition rules, plus noting M4 (`GATE-MKT-02`, §40.6) cites the same study digest with no new `α`. | +146 |
| `R4_CROSS_PART_from_P2.md` | Lead (`PD_appendixD_lead.md` D.4) | **Applied** | Clarified Kish `n_eff` is for variance planning while `GATE-FCST-03` compares raw settled-sale `n` with `n_req` estimated for the dependence and span in §10.9; preserved `GATE-CAL-01`'s one uniformly drawn hidden slot per world. | +112 |
| `R4_CROSS_PART_from_P2.md` | Lead (`PD_appendixD_lead.md` D.5, `appendix_d.py`) | **Applied** | Updated App. D.5 to one update per §10.6 unit, conditional-null + §10.9 replay screen (`≥ 8` quarters, `576` due sales), first bet zero → quarterly wealth `≤ 1.5⁷ = 17.1` after 8 quarters, live `231` study disqualification, `PerSlot` positive weighted raw difference under worst-case missingness, and `0.0064–0.0068` as a model sensitivity band (not universal cutoff). Re-derived in `r4_late_agy_checks.py` and added to `appendix_d.py` (`+199 B`). | +227 |
| `R4_CROSS_PART_from_P2.md` | Lead (`PH_appendixH_lead.md` H.2) | **Already applied (auto-generated)** | `PH_appendixH_lead.md` uses `<!-- GEN:FMT -->`; assembly confirmed `FMT-SETTLE-1` appears in App. H.2 (`plan.md:11439`). | 0 |
| `R4_CROSS_PART_from_P2.md` | Lead (beads: `BD-315` / `BD-052`) | **Recorded for bead refresh** | No bead edits in this pass; recorded `BD-315` (`registries/claim_ceiling.toml`, `G-CEIL-1`, render-time `492`) cross-link from `BD-052` under §4 below. | 0 |
| `R4_CROSS_PART_from_P2.md` | P3C (`P3C.md` §21–§22) | **Already applied** | `P3C.md` §21.7 applies P2 §7.5 `INV-CLAIM-2` to beyond-record loss (retiring `INV-RISK-3`), keeps risk triggers in §21.7, uses `DeterminismClass::Exact` in §22.3 `ADR-CARB-02`, and cites P2 §12.4 `DeterminismClass` in §22.6 with zero stale 3-variant names. | 0 |
| `R4_CROSS_PART_from_P2.md` | P3C (`P3C.md` §23–§25) | **Applied (polish)** | §23.4 already cites P2 §12.4 `HumanAct` for `HumanActId` and §25.4 consumes it cleanly without redefinition; added explicit `EvidenceRef is P2 §12.4's.` pointer in §24.4's type header comment. | +28 |
| `R4_CROSS_PART_from_P3B.md` | Lead (`P01_lead.md` §3.5 Journey D) | **Applied** | Replaced calibration negative sentence with §19.11 market consumer case `ldaf_calibration_refused` on promoted `ldaf.quarterly`, calling `fit_calibration("ldaf.quarterly")` and returning `FFOREST-REF-181` (exit 3) before fit or pruning with fit state unchanged (verified verbatim against `P3B.md` §19.11; no CLI flag added). | +177 |
| `R4_CROSS_PART_from_P3B.md` | Lead (`PD_appendixD_lead.md` D.1) | **Applied** | Updated App. D.1 to `"§20.3 owns the FS-1 DCF fixture, including the exact matched real/nominal replay."` (verified against `P3B.md` §20.3 and exact Fisher cancellation `(1.05)(1.02) − 1 = 0.071` in `r4_late_agy_checks.py`). | +51 |
| `R4_CROSS_PART_from_P3B.md` | Lead (`planning/tools/check_types.py`) | **Applied** | Hardened enum variant parser to strip Rust `//` line comments from enum bodies before splitting top-level comma-separated variants (`check_types.py`: −10 B; verified with comment-comma/unmatched-bracket test in `r4_late_agy_checks.py`). | −10 (tool) |
| `R4_CROSS_PART_from_P3B.md` | P3C (`P3C.md` §25.3–§25.5) | **Applied** | Added M4 `§26.8 CompanyPeriod.cash_bridge` resolution of same-period, same-basis `CashBridge` and `512` (exit 3) on missing or as-of-incompatible `rules_version` in `ADR-ACCT-08` (`+116 B`), and cited `§17.5's RoadCostCard.maint_per_km_yr` in card's basis in QoE class 4 (`+43 B`, shared hunk with P3A class-4 road-input home). | +159 |
| `R4_CROSS_PART_from_P3A.md` | P2 (`P2.md` §8.4) | **Already applied** | `TileId` already listed in `P2.md` §8.4 `ids` table alongside `CellId` and `UnitId`; `MeasUnit`, `UnitRef`, `ValidityBox`, and `GrowthValidity` boundaries already stated (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_P3A.md` | P2 (`P2.md` §9.5 `INV-SUP-3`) | **Already applied** | `P2.md` §9.5 `INV-SUP-3` already has zero backward citations to P3A `INV-LB-4` or `INV-GROW-8` (`R4_P2_integration.md`). | 0 |
| `R4_CROSS_PART_from_P3A.md` | P2 (`P2.md` §12.4) | **Applied** | `SpecHash`, `PolicyDigest`, and `EvidenceCutId` were in `P2.md` §12.4, but `RealizationSetId` was missing from the §12.4 `fforest-core::ids` Rust block; added `pub struct RealizationSetId(pub Digest32);` citing §14.4. | +107 |
| `R4_CROSS_PART_from_P3A.md` | P3C (`P3C.md` §25.3 QoE classes 1 & 4) | **Applied** | Aligned QoE class 1 with §16.4's `SustainedYieldClaim` interval `[lo, hi]` (`> 1.10 × hi` flags class 1 for `198` via §26.9 `G-QOE-1`; `≤ 1.10 × lo` clears; overlap or absent lower witness renders `Indeterminate`, verified in `r4_late_agy_checks.py`), and cited §17.6 as class 4 road-input home (with §14 kept free of accounting crate deps). | +207 |
| `R4_CROSS_PART_from_P3A.md` | Lead (`P7_lead.md` §40.3, `PD_appendixD_lead.md` D.1, registers) | **Applied** | Re-assembly picks up all updated P3A register rows and removal of legacy `UA-FSIM-QMC`; App. D.1 already cites §15.1 for KA-1a/KA-1b without duplicating the table; added `masked/unavailable stays Pending` on `GATE-GROW-FIAEST-01` in `P7_lead.md` §40.3 to preserve `Pending` status at M1 gate review. | +34 |
| `R4_CROSS_PART_from_PartV.md` | Lead (`P01_lead.md` §0.5) | **Applied** | Replaced prose pointer `(the §30.9 registry-citation refusal, assigned by P5A)` with `(FFOREST-REF-528, §30.9)` now that P5A registers `FFOREST-REF-528` (`RegistryCitationMissing`, exit 8; confirmed in App. I `plan.md:11739`). | −30 |
| `R4_CROSS_PART_from_PartV.md` | Lead (`PH_appendixH_lead.md` H.1 `registries/studies.toml`) | **Rejected (deferred)** | P5A §32.8 keeps the `WS-KILN`/`WS-CHAR`/`WS-STEM` table inline and deliberately omits literal `registries/studies.toml`; adding the H.1 row while P5A cannot be edited here would violate §0.5's bidirectional `GATE-REG-01` owner-citation rule (`FFOREST-REF-528`). Defer to a coordinated Lead + P5A pass if a separate registry file is desired later. | 0 |
| `R4_CROSS_PART_from_PartV.md` | Lead (`ADR-SCOPE-02` vs `ADR-SURF-07`) | **Already applied / confirmed** | Confirmed `ADR-SCOPE-02` (P5A §31.3, cited in `P7_lead.md` §40.4) is the sole live owner and `ADR-SURF-07` is retired in `P4.md`, avoiding a circular tombstone. | 0 |
| `R4_CROSS_PART_from_PartV.md` | Lead (re-assemble registers & Part V bead pointer) | **Applied** | Assembly confirmed all Part V register rows (`FFOREST-REF-528`, `FFOREST-REF-272`, `G-XCHG`, `UA-FA-10`, retired `ADR-SUB-05`, retired `OPEN-DATA-3`, updated `KILL-FA-BRIDGE` and `KILL-DATA-01..03`) generate cleanly; Part V bead pointer included in §4. | 0 |
| `R4_CROSS_PART_from_PartV.md` | P2 (`P2.md` §8.4 `QuantityKind`) | **Applied** | Added the 8 missing physical dimension kinds (`Stress`, `Force`, `EnergyDensity`, `SpecificHeat`, `ThermalConductivity`, `Temperature`, `InvTemp`, `InvTemp2`) to `QuantityKind` so all 57 unique properties and 8 unique axes across the 35 wood species + EMC packs at `frankensim@f2cc89fb85` map with 0 unmapped (independently verified in `r4_late_agy_checks.py`). | +156 |
| `R4_CROSS_PART_from_PartV.md` | P2 (`P2.md` §12.4 `DeterminismClass`) | **Already applied / confirmed** | Confirmed 4-variant `DeterminismClass` (`Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant`) remains canonical across P2 §12.4, P3C, P5A §30.8, and `BD-041`. | 0 |
| `R4_CROSS_PART_from_PartV.md` | P3C (`P3C.md` `DeterminismClass`) | **Already aligned** | Verified 0 occurrences of `DeterministicFloat` or `SeededStochastic` in `P3C.md`; §22.3 uses `DeterminismClass::Exact` and §22.6 cites P2 §12.4. | 0 |
| `R4_CROSS_PART_from_PartV.md` | P3C (confirmation of Part V routes) | **Already aligned** | Informational confirmation that `ADR-DATA-09`, `ADR-RISK-01`, and §34.3/§34.4 FA cases landed in Part V; no P3C edit needed. | 0 |

---

## 2. Net Bytes per File (Pass Delta & Whole-Round R4 Budget Check)

Every edited part file — and every part group — remains strictly negative (`≤ 0 B`) for Round 4 as a whole (`R4_RULES.md` §2):

| File | R4 Start (B) | Pre-Pass (B) | Post-Pass (B) | Pass Delta (B) | Whole-R4 Delta (B) | R4 Net ≤ 0? |
|---|---:|---:|---:|---:|---:|---|
| `planning/plan_parts/P01_lead.md` | 39,767 | 36,981 | 37,239 | +258 | **−2,528** | PASS |
| `planning/plan_parts/P6_lead.md` | 20,186 | 18,992 | 19,301 | +309 | **−885** | PASS |
| `planning/plan_parts/P7_lead.md` | 19,495 | 17,154 | 17,396 | +242 | **−2,099** | PASS |
| `planning/plan_parts/PD_appendixD_lead.md` | 11,149 | 10,657 | 11,047 | +390 | **−102** | PASS |
| Other 6 lead files (`PA`–`PC`, `PG`–`PI`) | 52,133 | 50,671 | 50,671 | 0 | **−1,462** | PASS |
| **Lead parts total (all 10 files)** | **142,730** | **134,455** | **135,654** | **+1,199** | **−7,076** | **PASS** |
| `planning/plan_parts/P2.md` | 132,590 | 129,309 | 129,572 | +263 | **−3,018** | **PASS** |
| `planning/plan_parts/P3C.md` | 128,469 | 127,855 | 128,364 | +509 | **−105** | **PASS** |
| `planning/tools/check_types.py` | — | 6,641 | 6,631 | −10 | — | tool |
| `planning/repro/appendix_d.py` | — | 5,417 | 5,616 | +199 | — | repro |

Assembled plan prose without §42: **985,546 bytes** (`11,171` lines), comfortably under the `1,000,000 B` prose cap.

---

## 3. Audit of P5A/P5B Items Against `planning/reviews/R4_PartV_integration.md`

Per `MO/R4_LATE_ROUTED.md`, P5A and P5B were left untouched and every item addressed to P5A/P5B across all six sibling handoff files (`lead` 6 items, `P2` 4 items, `P3A` 2 items, `P3B` 4 items, `P3C` 2 groups / 6 bullets, `P4` 4 items = **22 routed items total**) was checked against `planning/reviews/R4_PartV_integration.md` §3 ("Incoming Cross-Part Routes Applied"):

- **Unrecorded P5A/P5B items:** **None (0 / 22).** Every P5A and P5B cross-part route from `lead`, `P2`, `P3A`, `P3B`, `P3C`, and `P4` is explicitly recorded as applied in `planning/reviews/R4_PartV_integration.md` §3 (lines 61–84).

---

## 4. Bead Items for the Lead (No `planning/beads/` Files Edited)

Bead consequences arising from late-routed items applied or confirmed in this pass (for bead refresh pass 2):

1. **`BD-495` (`GATE-FCST-03`, M3) & `BD-526` (`GATE-MKT-02`, M4):** Current generated `beads.tsv` text still says `n_eff ≥ n_req` and hardcodes `ρ limit ≤ .0068`, `s/SD ≤ 3`, `n_req ≈ 394` / `546`, and `fcst03_registered_bet_check.py`. Align both beads with P2 §10.9, §36.2, §40.5, and App. D.4–D.5: compare **raw settled-sale `n ≥ n_req`** (reporting Kish `n_eff` as a planning diagnostic only), treat `0.0064–0.0068` as a model sensitivity band (not a universal admission cutoff), require `≤ 38/2,000` full-horizon null-replay alarms (`≥ 8` quarters and `≥ 576` due sales) at the archive's 95% upper `ρ` bound, record separate admission and skill status (with `PerSlot` positive weighted raw difference under worst-case missingness and live `231` disqualifying the study), and cite the same forecast study digest in both M3 and M4 `GateMeasurementRecord`s with zero new `α`.
2. **`BD-315` & `BD-052` (claim ceilings):** `BD-315` already owns `registries/claim_ceiling.toml` and `G-CEIL-1`; cross-link `BD-315`'s render-time `FFOREST-REF-492` fixture from `BD-052`'s summary test (`R4_CROSS_PART_from_P2.md`).
3. **M4 credit-renderer readmission bead (conditional on M3 `KILL-CARB-RENDER`):** If `KILL-CARB-RENDER` fires at M3 (`OPEN-CARB-1` unadmitted or `GATE-CARB-01` Fail), track an M4 readmission bead downstream of `OPEN-CARB-1` and the M3 disposition with outcome: `"OPEN-CARB-1 has admitted v5.1 rule rows, all §22.9 positive and negative oracle cases pass, and render is reopened for that edition alone"` (`R4_CROSS_PART_from_P3C.md`). Confirm `BD-499` / `BD-494` keep `GATE-CARB-02` independent of `KILL-CARB-RENDER` (already reflected in current `beads.tsv`).
4. **`BD-008`, `BD-026`, `BD-300` (`GATE-REG-01`):** Bind `xtask check-registries` missing-row/citation exit 8 to newly registered `FFOREST-REF-528` (`RegistryCitationMissing`, P5A §30.9, now cited directly in §0.5).
5. **`BD-515` & `BD-516` (P3C §25.3–§25.5):** Update `BD-515` to test M4 `§26.8 CompanyPeriod.cash_bridge` resolving the same-period, same-basis `CashBridge` with `FFOREST-REF-512` (exit 3) on missing or as-of-incompatible `rules_version`; update `BD-516` QoE class 1 to test the §16.4 `SustainedYieldClaim` `[lo, hi]` interval (`> 1.10 × hi` → flag/198, `≤ 1.10 × lo` → clear, overlap or absent lower witness → `Indeterminate`) and class 4 to cite `§17.5 RoadCostCard.maint_per_km_yr` in the card's basis (`§17.6` road-input home).
6. **`BD-347` / Journey D (`ldaf.quarterly` negative):** Exercise `ldaf_calibration_refused` calling `fit_calibration("ldaf.quarterly")` on the promoted `ldaf.quarterly` fixture returning `FFOREST-REF-181` (exit 3) before fit or pruning with fit state unchanged (§3.5, §19.11).
7. **`BD-449`, `BD-450`, `BD-460` (`QuantityKind`):** Confirm `P2 §8.4 QuantityKind` now defines all 10 physical dimension kinds covering all 57 `seed-v1` wood properties and 8 axes at `frankensim@f2cc89fb85`.
8. **`BD-030` / `BD-152` (`RealizationSetId`):** Confirm S0 `RealizationSetId(pub Digest32)` now lives in `P2 §12.4` alongside `SpecHash`, `PolicyDigest`, and `EvidenceCutId`.
9. **`BD-487`–`BD-490` (`GATE-FIELD-01..03`):** Keep M3 exit scope on frozen synthetic fixtures while tenant formats wait on `OPEN-FIELD-1` and `OPEN-FIELD-2` (§24.7, §40.5).
10. **Part V bead refresh list:** See `planning/reviews/R4_PartV_integration.md` §7 for the new §30.6 P-8 canonical JSON bead, M0 resolver verb alignment, and 27 Part V bead refreshes (including `BD-160` `L-05`→`L-06` and `BD-458` `fs_material::ResolvedWoodMoisture`).

---

## 5. Verification Checks (`verify_all.py --out-dir $BUILD_SSD/tmp/late_agy/`)

| Check | Result | Status |
|---|---|---|
| `assemble_plan.py --out $BUILD_SSD/tmp/late_agy/plan.md` | `problems=0` | **PASS** |
| `assemble_plan.py --check` | `problems=0`; prose w/o §42 `985,546 B` (`11,171` lines) | **PASS** |
| `gen_registers.py planning/plan_parts --out /dev/null` | `problems=0` | **PASS** |
| `check_xrefs.py --plan $BUILD_SSD/tmp/late_agy/plan.md` | `xref problems=0 (refs=0 ids=0 verbs=0 uncited=0)` | **PASS** |
| `planning/repro/r4_late_agy_checks.py` | `drift=0` (all arithmetic, seeded null-replay sensitivity, Fisher cancellation, QoE1 interval, TOST 27/30, 57/8 `seed-v1` matdb `QuantityKind` coverage, `check_types` enum-comment hardening) | **PASS** |
| `planning/repro/appendix_d.py` | `drift=0` (including new App. D.5 `1.5⁷ = 17.1` and `8 × 72 = 576` checks) | **PASS** |
| All other `r4_*_checks.py` (`lead`, `p2`, `p3a`, `p3b`, `p3c`, `p4`, `p5`, `late_cod`) | `drift=0` across all 8 scripts | **PASS** |
| `check_types.py --plan $BUILD_SSD/tmp/late_agy/plan.md` | `defined=2266 used=446 undefined=5 (in beads 5)` — **0 undefined in plan parts** | **PASS** |
| `gen_beads.py` | `exit 0; 505 beads, 1518 edges, 0 cycles; warnings 0` | **PASS** |
| `check_ancestry.py` | `candidates=15 on 12 beads; ambiguous owners=0` (expected until bead refresh pass 2) | **EXPECTED** |
| Changed line width & backticks (`P01`, `P6`, `P7`, `PD`, `P2`, `P3C`) | `fmt_issues=0` (0 lines > 118 chars, 0 split/odd backticks) | **PASS** |
